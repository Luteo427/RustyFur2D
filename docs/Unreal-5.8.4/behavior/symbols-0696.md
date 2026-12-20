# Записи 695001–696000

[По модулям](README.md) · [Предыдущий том](symbols-0695.md) · [Следующий том](symbols-0697.md)

<a id="sym-695001"></a>

## UE::MVVM::FunctionGraphHelper::SetVariableNodeMember

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 29 · prototype

```
void UE::MVVM::FunctionGraphHelper::SetVariableNodeMember(UK2Node_Variable * InVarNode,const FProperty * InProperty,UBlueprint * InTargetBlueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694983)

Комментарий исходника

```
Set the UK2Node_Variable::VariableReference correctly base on the variable's owner.
```

<a id="sym-695002"></a>

## UE::MVVM::FunctionGraphHelper::AddFunctionArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 32 · prototype

```
bool UE::MVVM::FunctionGraphHelper::AddFunctionArgument(UEdGraph * FunctionGraph,TSubclassOf<UObject> Argument,FName ArgumentName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694984)

Комментарий исходника

```
Add an input argument to an existing function graph.
```

<a id="sym-695003"></a>

## UE::MVVM::FunctionGraphHelper::AddFunctionArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 35 · prototype

```
bool UE::MVVM::FunctionGraphHelper::AddFunctionArgument(UEdGraph * FunctionGraph,const FProperty * Argument,FName ArgumentName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694985)

Комментарий исходника

```
Add an input argument to an existing function graph.
```

<a id="sym-695004"></a>

## UE::MVVM::FunctionGraphHelper::GenerateViewModelSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 38 · prototype

```
bool UE::MVVM::FunctionGraphHelper::GenerateViewModelSetter(FKismetCompilerContext & Context,UEdGraph * FunctionGraph,FName ViewModelName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694986)

Комментарий исходника

```
Generate the nodes needed for to call the MVVMView::SetViewModel function.
```

<a id="sym-695005"></a>

## UE::MVVM::FunctionGraphHelper::GenerateViewModelFieldNotifySetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 41 · prototype

```
bool UE::MVVM::FunctionGraphHelper::GenerateViewModelFieldNotifySetter(FKismetCompilerContext & Context,UEdGraph * FunctionGraph,FProperty * Property,FName InputPinName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694987)

Комментарий исходника

```
Generate the nodes needed for to set the property and to call the broadcast field notify function.
```

<a id="sym-695006"></a>

## UE::MVVM::FunctionGraphHelper::GenerateViewModelFielNotifyBroadcast

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 44 · prototype

```
bool UE::MVVM::FunctionGraphHelper::GenerateViewModelFielNotifyBroadcast(FKismetCompilerContext & Context,UEdGraph * FunctionGraph,FProperty * Property)
```

[Разбор связанной реализации](symbols-0695.md#sym-694988)

Комментарий исходника

```
Generate the nodes needed to broadcast field notify function.
```

<a id="sym-695007"></a>

## UE::MVVM::FunctionGraphHelper::GenerateSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 47 · prototype

```
bool UE::MVVM::FunctionGraphHelper::GenerateSetter(UBlueprint * Blueprint,UEdGraph * FunctionGraph,TArrayView<UE::MVVM::FMVVMConstFieldVariant> SetterPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694996)

Комментарий исходника

```
Generate the nodes needed for to set a variable/function value.
```

<a id="sym-695008"></a>

## UE::MVVM::FunctionGraphHelper::GenerateIntermediateSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 50 · prototype

```
bool UE::MVVM::FunctionGraphHelper::GenerateIntermediateSetter(FKismetCompilerContext & Context,UEdGraph * FunctionGraph,TArrayView<UE::MVVM::FMVVMConstFieldVariant> SetterPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694995)

Комментарий исходника

```
Generate the nodes needed to set a variable/function value. To use while while compiling the Blueprint.
```

<a id="sym-695009"></a>

## UE::MVVM::FunctionGraphHelper::IsFunctionEntryMatchSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 53 · prototype

```
bool UE::MVVM::FunctionGraphHelper::IsFunctionEntryMatchSignature(const UEdGraph * FunctionGraph,const UFunction * FunctionSignature)
```

[Разбор связанной реализации](symbols-0695.md#sym-694997)

Комментарий исходника

```
@return true when the entry node in the graph matches the function signature.
```

<a id="sym-695010"></a>

## UE::MVVM::FunctionGraphHelper::RenameObjectToTransientPackage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMFunctionGraphHelper.h, строка 56 · prototype

```
void UE::MVVM::FunctionGraphHelper::RenameObjectToTransientPackage(UObject * ObjectToRename)
```

[Разбор связанной реализации](symbols-0695.md#sym-694998)

Комментарий исходника

```
Moves the graph object to the transient package
```

<a id="sym-695011"></a>

## FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 25 · function

```
FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath(const UBlueprint * InContext,UE::MVVM::FMVVMConstFieldVariant InField)
```

AST · строки 25–105

```
27 Если (!InField.IsValid())
29   Завершает вызов без значения
32 Объявляет — UStruct* Owner = InField.GetOwner();
33 Вызывает ensure(Owner)
34 Если (!Owner)
36   Завершает вызов без значения
40 Объявляет — UClass* OwnerClass = Cast<UClass>(Owner);
41 Объявляет — FName FieldName = InField.GetName();
42 Объявляет — FGuid MemberGuid;
43 Если (InField.IsProperty())
45   Записывает в BindingKind значение EBindingKind::Property
46   Если (OwnerClass)
48     Вызывает UBlueprint::GetGuidFromClassByFieldName<FProperty>(OwnerClass, FieldName, MemberGuid)
50   Иначе
50     Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(Owner))
52       Записывает в MemberGuid значение FStructureEditorUtils::GetGuidFromPropertyName(FieldName)
55 Иначе
55   Если (InField.IsFunction())
57     Записывает в BindingKind значение EBindingKind::Function
58     Если (OwnerClass)
60       Вызывает UBlueprint::GetGuidFromClassByFieldName<UFunction>(OwnerClass, FieldName, MemberGuid)
63   Иначе
65     Вызывает ensureAlwaysMsgf(false, TEXT("Binding to field of unknown type!"))
69 Объявляет — bool bIsSelf = (InContext->GeneratedClass && InContext->GeneratedClass->IsChildOf(Owner)) || (InContext->SkeletonGeneratedClass && InContext->SkeletonGeneratedClass->IsChildOf(Owner));
71 Если (bIsSelf)
73   Вызывает BindingReference.SetSelfMember(FieldName, MemberGuid)
75 Иначе
75   Если (OwnerClass)
77     Объявляет — FGuid Guid;
78     Если (UBlueprint* VariableOwnerBP = Cast<UBlueprint>(OwnerClass->ClassGeneratedBy))
80       Записывает в OwnerClass значение VariableOwnerBP->SkeletonGeneratedClass
83     Вызывает BindingReference.SetExternalMember(FieldName, OwnerClass, MemberGuid)
85   Иначе
85     Если (UScriptStruct* OwnerStruct = Cast<UScriptStruct>(Owner))
87       Операция — struct FMyMemberReference : public FMemberReference { void SetExternalStructMember(FName InMemberName, UStruct* InMemberParentStruct, FGuid InGuid) { MemberName = InMemberName; MemberGuid = InGuid; MemberParent = InMemberParentStruct; MemberScope.Empty(); bSelfContext = false; bWasDeprecated = false; } }
99       Вызывает static_cast<FMyMemberReference&>(BindingReference).SetExternalStructMember(FieldName, Owner, MemberGuid)
101     Иначе
103       Вызывает ensureAlwaysMsgf(false, TEXT("Local member is not supported."))
```

<a id="sym-695012"></a>

## FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath::FMyMemberReference::SetExternalStructMember

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 89 · function

```
void FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath::FMyMemberReference::SetExternalStructMember(FName InMemberName,UStruct * InMemberParentStruct,FGuid InGuid)
```

AST · строки 89–97

```
91 Записывает в MemberName значение InMemberName
92 Записывает в MemberGuid значение InGuid
93 Записывает в MemberParent значение InMemberParentStruct
94 Вызывает MemberScope.Empty()
95 Записывает в bSelfContext значение false
96 Записывает в bWasDeprecated значение false
```

<a id="sym-695013"></a>

## FMVVMBlueprintFieldPath::GetRawFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 108 · function

```
FName FMVVMBlueprintFieldPath::GetRawFieldName() const
```

Возвращает результат BindingReference.GetMemberName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает BindingReference.GetMemberName()
```

<a id="sym-695014"></a>

## FMVVMBlueprintFieldPath::GetFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 114 · function

```
FName FMVVMBlueprintFieldPath::GetFieldName(const UClass * InContext) const
```

AST · строки 114–122

```
116 Объявляет — UE::MVVM::FMVVMConstFieldVariant Result = GetField(InContext);
117 Если (Result.IsValid())
119   Возвращает Result.GetName()
121 Возвращает FName()
```

<a id="sym-695015"></a>

## FMVVMBlueprintFieldPath::GetField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 125 · function

```
UE::MVVM::FMVVMConstFieldVariant FMVVMBlueprintFieldPath::GetField(const UClass * InContext) const
```

AST · строки 125–135

```
127 Если (!FBlueprintCompilationManager::IsGeneratedClassLayoutReady())
129   Если (UClass* SkeletonClass = FBlueprintEditorUtils::GetSkeletonClass(BindingReference.GetMemberParentClass(const_cast<UClass*>(InContext))))
131     Возвращает GetFieldInternal(SkeletonClass)
134 Возвращает GetFieldInternal(InContext)
```

<a id="sym-695016"></a>

## FMVVMBlueprintFieldPath::GetFieldInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 138 · function

```
UE::MVVM::FMVVMConstFieldVariant FMVVMBlueprintFieldPath::GetFieldInternal(const UClass * InContext) const
```

AST · строки 138–201

```
141 Если (!BindingReference.GetMemberName().IsNone())
143   Если (BindingKind == EBindingKind::Property)
145     Операция — struct FMyMemberReference : public FMemberReference { UStruct* GetMemberParent() const { return Cast<UStruct>(MemberParent); } void SetMemberName(FName InMemberName) { MemberName = InMemberName; } }
156     Объявляет — UStruct* MemberParent = static_cast<const FMyMemberReference&>(BindingReference).GetMemberParent();
157     Если (UScriptStruct* OwnerStruct = Cast<UScriptStruct>(MemberParent))
159       Объявляет — const FProperty* FoundProperty = FindUFieldOrFProperty<FProperty>(OwnerStruct, BindingReference.GetMemberName(), EFieldIterationFlags::IncludeAll);
160       Если (!FoundProperty)
163         Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(OwnerStruct))
165           Записывает в FoundProperty значение FStructureEditorUtils::GetPropertyByGuid(UserDefinedStruct, BindingReference.GetMemberGuid())
166           Если (FoundProperty)
168             Вызывает const_cast<FMyMemberReference&>(static_cast<const FMyMemberReference&>(BindingReference)).SetMemberName(FoundProperty->GetFName())
173       Возвращает UE::MVVM::FMVVMConstFieldVariant(FoundProperty)
177     Если (BindingReference.IsLocalScope())
179       Если (UPackage* Package = BindingReference.GetMemberParentPackage())
181         Объявляет — UObjectBase* FoundObject = FindObjectWithOuter(Package, UScriptStruct::StaticClass(), *BindingReference.GetMemberScopeName());
182         Если (UScriptStruct* Struct = Cast<UScriptStruct>(static_cast<UObject*>(FoundObject)))
184           Если (const FProperty* FoundProperty = FindUFieldOrFProperty<FProperty>(Struct, BindingReference.GetMemberName(), EFieldIterationFlags::IncludeAll))
186             Возвращает UE::MVVM::FMVVMConstFieldVariant(FoundProperty)
192     Возвращает UE::MVVM::FMVVMConstFieldVariant(BindingReference.ResolveMember<FProperty>(const_cast<UClass*>(InContext), false))
194   Иначе
194     Если (BindingKind == EBindingKind::Function)
196       Возвращает UE::MVVM::FMVVMConstFieldVariant(BindingReference.ResolveMember<UFunction>(const_cast<UClass*>(InContext), false))
200 Возвращает UE::MVVM::FMVVMConstFieldVariant()
```

<a id="sym-695017"></a>

## FMVVMBlueprintFieldPath::GetFieldInternal::FMyMemberReference::GetMemberParent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 147 · function

```
UStruct * FMVVMBlueprintFieldPath::GetFieldInternal::FMyMemberReference::GetMemberParent() const
```

AST · строки 147–150

```
149 Возвращает Cast<UStruct>(MemberParent)
```

<a id="sym-695018"></a>

## FMVVMBlueprintFieldPath::GetFieldInternal::FMyMemberReference::SetMemberName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 151 · function

```
void FMVVMBlueprintFieldPath::GetFieldInternal::FMyMemberReference::SetMemberName(FName InMemberName)
```

Выполняет присваивание MemberName из InMemberName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в MemberName значение InMemberName
```

<a id="sym-695019"></a>

## FMVVMBlueprintFieldPath::GetParentClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 204 · function

```
UClass * FMVVMBlueprintFieldPath::GetParentClass(const UClass * InSelfContext) const
```

AST · строки 204–207

```
206 Возвращает BindingReference.GetMemberParentClass(const_cast<UClass*>(InSelfContext))
```

<a id="sym-695020"></a>

## FMVVMBlueprintFieldPath::SetDeprecatedBindingReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 211 · function

```
void FMVVMBlueprintFieldPath::SetDeprecatedBindingReference(const FMemberReference & InBindingReference,EBindingKind InBindingKind)
```

AST · строки 211–215

```
213 Записывает в BindingReference значение InBindingReference
214 Записывает в BindingKind значение InBindingKind
```

<a id="sym-695021"></a>

## FMVVMBlueprintFieldPath::SetDeprecatedSelfReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 218 · function

```
void FMVVMBlueprintFieldPath::SetDeprecatedSelfReference(const UBlueprint * InContext)
```

AST · строки 218–241

```
220 Операция — struct FMyMemberReference : public FMemberReference { void SetSelfReference() { MemberParent = nullptr; bSelfContext = true; MemberScope.Empty(); } }
230 Если (UClass* ParentClass = BindingReference.GetMemberParentClass())
232   Вызывает ParentClass->ConditionalPostLoad()
233   Объявляет — bool bIsSelf = (InContext->GeneratedClass && InContext->GeneratedClass->IsChildOf(ParentClass)) || (InContext->SkeletonGeneratedClass && InContext->SkeletonGeneratedClass->IsChildOf(ParentClass));
235   Если (bIsSelf)
237     Объявляет — FMyMemberReference& MyFieldPath = static_cast<FMyMemberReference&>(BindingReference);
238     Вызывает MyFieldPath.SetSelfReference()
```

<a id="sym-695022"></a>

## FMVVMBlueprintFieldPath::SetDeprecatedSelfReference::FMyMemberReference::SetSelfReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 222 · function

```
void FMVVMBlueprintFieldPath::SetDeprecatedSelfReference::FMyMemberReference::SetSelfReference()
```

AST · строки 222–227

```
224 Записывает в MemberParent значение nullptr
225 Записывает в bSelfContext значение true
226 Вызывает MemberScope.Empty()
```

<a id="sym-695023"></a>

## FMVVMBlueprintPropertyPath::GetFieldNames

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 245 · function

```
TArray<FName> FMVVMBlueprintPropertyPath::GetFieldNames(const UClass * InSelfContext) const
```

AST · строки 245–256

```
247 Объявляет — TArray<FName> Result;
248 Вызывает Result.Reserve(Paths.Num())
250 Перебор — for (const FMVVMBlueprintFieldPath& Path : Paths)
252   Вызывает Result.Add(Path.GetFieldName(InSelfContext))
255 Возвращает Result
```

<a id="sym-695024"></a>

## FMVVMBlueprintPropertyPath::GetFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 259 · function

```
TArray<UE::MVVM::FMVVMConstFieldVariant> FMVVMBlueprintPropertyPath::GetFields(const UClass * InSelfContext) const
```

AST · строки 259–277

```
261 Объявляет — const UWidgetBlueprintGeneratedClass* WidgetBPG = Cast<UWidgetBlueprintGeneratedClass>(InSelfContext);
262 Если (bIsComponent && WidgetBPG)
264   Возвращает GetComponentFields(InSelfContext)
266 Иначе
268   Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Result;
269   Вызывает Result.Reserve(Paths.Num())
270   Перебор — for (const FMVVMBlueprintFieldPath& Path : Paths)
272     Вызывает Result.Add(Path.GetField(InSelfContext))
275   Возвращает Result
```

<a id="sym-695025"></a>

## FMVVMBlueprintPropertyPath::GetCompleteFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 280 · function

```
TArray<UE::MVVM::FMVVMConstFieldVariant> FMVVMBlueprintPropertyPath::GetCompleteFields(const UBlueprint * InSelfContext,bool bIsForDisplay) const
```

AST · строки 280–335

```
282 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Result;
283 Вызывает Result.Reserve(Paths.Num() + 1)
285 Объявляет — UClass* ContextClass = InSelfContext->SkeletonGeneratedClass ? InSelfContext->SkeletonGeneratedClass : InSelfContext->GeneratedClass;
286 Выбор ветви — switch (GetSource(InSelfContext))
288   Ветка EMVVMBlueprintFieldPathSource::ViewModel
290     Вызывает Result.AddDefaulted()
291     Перебор — for (const TObjectPtr<UBlueprintExtension>& Extension : InSelfContext->GetExtensions())
293       Если (Extension && Extension->GetClass() == UMVVMWidgetBlueprintExtension_View::StaticClass())
295         Если (UMVVMBlueprintView* View = CastChecked<UMVVMWidgetBlueprintExtension_View>(Extension)->GetBlueprintView())
297           Если (const FMVVMBlueprintViewModelContext* Viewmodel = View->FindViewModel(GetViewModelId()))
299             Записывает в Result[0] значение UE::MVVM::FMVVMConstFieldVariant(ContextClass->FindPropertyByName(Viewmodel->GetViewModelName()))
304     Выходит из ближайшего цикла или switch — break;
306   Ветка EMVVMBlueprintFieldPathSource::SelfContext
307     Выходит из ближайшего цикла или switch — break;
308   Ветка EMVVMBlueprintFieldPathSource::Widget
310     Если (!bIsComponent || bIsForDisplay)
312       Объявляет — FProperty* WidgetProperty = ContextClass->FindPropertyByName(GetWidgetName());
313       Вызывает Result.Add(UE::MVVM::FMVVMConstFieldVariant(WidgetProperty))
315     Выходит из ближайшего цикла или switch — break;
317   Ветка default
318     Вызывает check(false)
319     Выходит из ближайшего цикла или switch — break;
322 Если (bIsForDisplay)
324   Перебор — for (const FMVVMBlueprintFieldPath& Path : Paths)
326     Вызывает Result.Add(Path.GetField(ContextClass))
329 Иначе
331   Вызывает Result.Append(GetFields(ContextClass))
334 Возвращает Result
```

<a id="sym-695026"></a>

## FMVVMBlueprintPropertyPath::GetComponentFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 337 · function

```
TArray<UE::MVVM::FMVVMConstFieldVariant> FMVVMBlueprintPropertyPath::GetComponentFields(const UClass * InSelfContext) const
```

AST · строки 337–419

```
339 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Result;
341 Если (!bIsComponent)
343   Возвращает Result
346 Объявляет — const UWidgetBlueprint* WidgetBP = Cast<UWidgetBlueprint>(InSelfContext->ClassGeneratedBy);
347 Если (!WidgetBP)
349   Возвращает Result
352 Объявляет — const FObjectPropertyBase* WidgetProperty = nullptr;
353 Если (GetSource(WidgetBP) == EMVVMBlueprintFieldPathSource::Widget)
355   Если (UClass* GeneratedClass = WidgetBP->SkeletonGeneratedClass ? WidgetBP->SkeletonGeneratedClass : WidgetBP->GeneratedClass)
357     Записывает в WidgetProperty значение CastField<const FObjectPropertyBase>(GeneratedClass->FindPropertyByName(GetWidgetName()))
361 Объявляет — const FObjectPropertyBase* OwningWidget = WidgetProperty;
363 Перебор — for (const FMVVMBlueprintFieldPath& Path : Paths)
365   Объявляет — const UE::MVVM::FMVVMConstFieldVariant Field = Path.GetField(InSelfContext);
366   Если (!Field.IsProperty())
369     Вызывает Result.Add(Field)
370     Переходит к следующей итерации — continue;
372   Если (const FProperty* PropertyPtr = Field.GetProperty())
374     Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(PropertyPtr);
375     Если (!ObjectProperty)
377       Вызывает Result.Add(Field)
378       Переходит к следующей итерации — continue;
381     Если (ObjectProperty->PropertyClass->IsChildOf(UWidget::StaticClass()))
383       Записывает в OwningWidget значение ObjectProperty
385     Иначе
385       Если (ObjectProperty->PropertyClass->IsChildOf(UUIComponent::StaticClass()))
387         Если (!OwningWidget)
389           Вызывает Result.Add(Field)
390           Переходит к следующей итерации — continue;
393         Если (UWidgetBlueprintGeneratedClass* OwnerWidgetBlueprintGeneratedClass = Cast<UWidgetBlueprintGeneratedClass>(ObjectProperty->GetOwnerClass()))
395           Объявляет — UWidgetBlueprint* OwnerWidgetBlueprint = Cast<UWidgetBlueprint>(OwnerWidgetBlueprintGeneratedClass->ClassGeneratedBy);
396           Если (UUIComponentWidgetBlueprintExtension* ComponentWidgetBlueprintExtension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(OwnerWidgetBlueprint))
398             Если (UWidget* Widget = OwnerWidgetBlueprint->WidgetTree->FindWidget(OwningWidget->GetFName()))
400               Объявляет — TArray<UUIComponent*> ComponentsList = ComponentWidgetBlueprintExtension->GetComponentsFor(Widget);
401               Перебор — for (UUIComponent* Component : ComponentsList)
403                 Объявляет — const FName ComponentPropertyName = UUIComponentContainer::GetPropertyNameForComponent(Component, Widget->GetFName());
404                 Если (Result.Num() > 0 && ObjectProperty->PropertyClass == Component->GetClass() && ObjectProperty->GetFName() == ComponentPropertyName)
406                   Вызывает Result.Pop()
407                   Переходит к следующей итерации — continue;
415   Вызывает Result.Add(Field)
418 Возвращает Result
```

<a id="sym-695027"></a>

## FMVVMBlueprintPropertyPath::GetPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 421 · function

```
FString FMVVMBlueprintPropertyPath::GetPropertyPath(const UClass * InSelfContext) const
```

AST · строки 421–433

```
423 Объявляет — TStringBuilder<512> Result;
424 Перебор — for (const FMVVMBlueprintFieldPath& Path : Paths)
426   Если (Result.Len() > 0)
428     Операция — Result << TEXT('.')
430   Операция — Result << Path.GetFieldName(InSelfContext)
432 Возвращает Result.ToString()
```

<a id="sym-695028"></a>

## FMVVMBlueprintPropertyPath::HasFieldInLocalScope

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 436 · function

```
bool FMVVMBlueprintPropertyPath::HasFieldInLocalScope() const
```

AST · строки 436–447

```
438 Перебор — for (const FMVVMBlueprintFieldPath& Path : Paths)
440   Если (Path.IsFieldLocalScope())
442     Возвращает true
446 Возвращает false
```

<a id="sym-695029"></a>

## UE::MVVM::Private::GetView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 452 · function

```
UMVVMBlueprintView * UE::MVVM::Private::GetView(const UBlueprint * Blueprint)
```

AST · строки 452–463

```
454 Объявляет — const TObjectPtr<UBlueprintExtension>* ExtensionViewPtr = Blueprint->GetExtensions().FindByPredicate([](const UBlueprintExtension* Other) { return Other && Other->GetClass() == UMVVMWidgetBlueprintExtension_View::StaticClass(); });
458 Если (ExtensionViewPtr && IsValid(*ExtensionViewPtr))
460   Возвращает CastChecked<UMVVMWidgetBlueprintExtension_View>(*ExtensionViewPtr)->GetBlueprintView()
462 Возвращает nullptr
```

<a id="sym-695030"></a>

## UE::MVVM::Private::GetView::__anon88b638ff0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 455 · function

```
UE::MVVM::Private::GetView::__anon88b638ff0102(const UBlueprintExtension* Other)
```

Лямбда AST · строки 455–457

```
454 Захват лямбды — []
456 Возвращает Other && Other->GetClass() == UMVVMWidgetBlueprintExtension_View::StaticClass()
```

<a id="sym-695031"></a>

## UE::MVVM::Private::GetViewModelName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 466 · function

```
FName UE::MVVM::Private::GetViewModelName(const UBlueprint * Blueprint,FGuid Id)
```

AST · строки 466–471

```
468 Объявляет — UMVVMBlueprintView* BlueprintView = GetView(Blueprint);
469 Объявляет — const FMVVMBlueprintViewModelContext* ViewModel = BlueprintView ? BlueprintView->FindViewModel(Id) : nullptr;
470 Возвращает ViewModel ? ViewModel->GetViewModelName() : NAME_None
```

<a id="sym-695032"></a>

## UE::MVVM::Private::GetWidgetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 474 · function

```
FText UE::MVVM::Private::GetWidgetDisplayName(const UWidgetBlueprint * WidgetBlueprint,FName WidgetName,bool bUseDisplayName,bool bIncludeMetaData)
```

AST · строки 474–488

```
476 Если (!bUseDisplayName && !bIncludeMetaData)
478   Возвращает FText::FromName(WidgetName)
481 Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint ? WidgetBlueprint->WidgetTree.Get() : nullptr;
482 Объявляет — UWidget* FoundWidget = WidgetTree ? WidgetTree->FindWidget(WidgetName) : nullptr;
483 Если (bIncludeMetaData)
485   Возвращает FoundWidget ? FoundWidget->GetLabelTextWithMetadata() : FText::FromName(WidgetName)
487 Возвращает FoundWidget ? FoundWidget->GetLabelText() : FText::FromName(WidgetName)
```

<a id="sym-695033"></a>

## UE::MVVM::Private::GetViewModelDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 491 · function

```
FText UE::MVVM::Private::GetViewModelDisplayName(const UWidgetBlueprint * WidgetBlueprint,FGuid Id,bool bUseDisplayName)
```

AST · строки 491–501

```
493 Объявляет — UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
494 Объявляет — UMVVMBlueprintView* BlueprintView = ExtensionView ? ExtensionView->GetBlueprintView() : nullptr;
495 Объявляет — const FMVVMBlueprintViewModelContext* ViewModel = BlueprintView ? BlueprintView->FindViewModel(Id) : nullptr;
496 Если (bUseDisplayName)
498   Возвращает ViewModel ? ViewModel->GetDisplayName() : LOCTEXT("None", "<None>")
500 Возвращает ViewModel ? FText::FromName(ViewModel->GetViewModelName()) : LOCTEXT("None", "<None>")
```

<a id="sym-695034"></a>

## UE::MVVM::Private::GetRootName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 504 · function

```
FText UE::MVVM::Private::GetRootName(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath,bool bUseDisplayName,bool bIncludeMetaData)
```

AST · строки 504–519

```
506 Выбор ветви — switch (PropertyPath.GetSource(WidgetBlueprint))
508   Ветка EMVVMBlueprintFieldPathSource::SelfContext
509     Возвращает bUseDisplayName ? LOCTEXT("Self", "Self") : FText::FromString(WidgetBlueprint->GetFriendlyName())
511   Ветка EMVVMBlueprintFieldPathSource::ViewModel
512     Возвращает GetViewModelDisplayName(WidgetBlueprint, PropertyPath.GetViewModelId(), bUseDisplayName)
514   Ветка EMVVMBlueprintFieldPathSource::Widget
515     Возвращает GetWidgetDisplayName(WidgetBlueprint, PropertyPath.GetWidgetName(), bUseDisplayName, bIncludeMetaData)
518 Возвращает FText::GetEmpty()
```

<a id="sym-695035"></a>

## UE::MVVM::Private::GetMostUpToDateStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 521 · function

```
const UStruct * UE::MVVM::Private::GetMostUpToDateStruct(const UStruct * Struct)
```

AST · строки 521–532

```
523 Ветка препроцессора — #if WITH_EDITOR
524   Если (const UClass* Class = Cast<UClass>(Struct))
526     Возвращает FBlueprintEditorUtils::GetMostUpToDateClass(Class)
528   Возвращает Struct
529   Ветка препроцессора — #else
530     Возвращает Struct
```

<a id="sym-695036"></a>

## FMVVMBlueprintPropertyPath::OnFieldRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 536 · function

```
bool FMVVMBlueprintPropertyPath::OnFieldRenamed(const UBlueprint * InContext,UClass * FieldOwnerClass,FName OldObjectName,FName NewObjectName)
```

AST · строки 536–660

```
538 Объявляет — bool bFoundRenamedField = false;
539 Если (InContext != nullptr)
541   Объявляет — const EMVVMBlueprintFieldPathSource PathSource = GetSource(InContext);
542   Объявляет — const UClass* SelfContext = InContext->GeneratedClass;
544   Если (SelfContext == FieldOwnerClass)
546     Если (PathSource == EMVVMBlueprintFieldPathSource::Widget && GetWidgetName() == OldObjectName)
548       Вызывает SetWidgetName(NewObjectName)
549       Записывает в bFoundRenamedField значение true
552     Иначе
552       Если (PathSource == EMVVMBlueprintFieldPathSource::ViewModel && UE::MVVM::Private::GetViewModelName(InContext, GetViewModelId()) == NewObjectName)
555         Записывает в bFoundRenamedField значение true
559   Объявляет — const UStruct* OwnerStruct = nullptr;
561   Если (PathSource == EMVVMBlueprintFieldPathSource::SelfContext)
563     Записывает в OwnerStruct значение SelfContext
565   Иначе
565     Если (PathSource == EMVVMBlueprintFieldPathSource::ViewModel || PathSource == EMVVMBlueprintFieldPathSource::Widget)
567       Объявляет — const FName OwnerName = (PathSource == EMVVMBlueprintFieldPathSource::ViewModel) ? UE::MVVM::Private::GetViewModelName(InContext, GetViewModelId()) : GetWidgetName();
568       Объявляет — const FProperty* OwnerProperty = FBlueprintEditorUtils::GetMostUpToDateClass(SelfContext)->FindPropertyByName(OwnerName);
569       Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(OwnerProperty))
571         Записывает в OwnerStruct значение ObjectProperty->PropertyClass
573       Иначе
573         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(OwnerProperty))
575           Записывает в OwnerStruct значение StructProperty->Struct
580   Перебор — for (FMVVMBlueprintFieldPath& Path : Paths)
582     Если (bFoundRenamedField && !bIsComponent)
584       Если (!Path.IsFieldSelfContext() && OwnerStruct)
586         Объявляет — FName FieldName = Path.GetFieldName(nullptr);
588         Объявляет — FProperty* UpdatedProperty = OwnerStruct->FindPropertyByName(FieldName);
589         Если (UpdatedProperty)
591           Записывает в Path значение { InContext, UE::MVVM::FMVVMConstFieldVariant(UpdatedProperty) }
593         Иначе
593           Если (const UClass* OwnerClass = Cast<UClass>(OwnerStruct))
595             Если (UFunction* UpdatedFunction = OwnerClass->FindFunctionByName(FieldName))
597               Записывает в Path значение { InContext, UE::MVVM::FMVVMConstFieldVariant(UpdatedFunction) }
600           Иначе
602             Вызывает UE_LOGFMT(LogMVVM, Error, "OnFieldRenamed: Field name '{Field}' does not exist in class '{Struct}'. Binding won't compile.", ("Field", FieldName.ToString()), ("Struct", OwnerStruct->GetName()))
608       Выходит из ближайшего цикла или switch — break;
611     Если (OwnerStruct)
613       Объявляет — const UStruct* UpToDateStruct = UE::MVVM::Private::GetMostUpToDateStruct(OwnerStruct);
614       Объявляет — const FProperty* OwnerProperty = UpToDateStruct->FindPropertyByName(Path.GetFieldName(SelfContext));
615       Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(OwnerProperty))
617         Записывает в OwnerStruct значение ObjectProperty->PropertyClass
619       Иначе
619         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(OwnerProperty))
621           Записывает в OwnerStruct значение StructProperty->Struct
625     Если (Path.GetParentClass(SelfContext) == FieldOwnerClass && Path.GetFieldName(SelfContext) == OldObjectName)
627       Вызывает Path.SetMemberName(NewObjectName)
628       Записывает в bFoundRenamedField значение true
631     Если (bIsComponent)
633       Объявляет — const UWidgetBlueprintGeneratedClass* WidgetBPG = Cast<const UWidgetBlueprintGeneratedClass>(OwnerStruct);
634       Объявляет — const UWidgetBlueprint* WidgetBP = WidgetBPG ? Cast<UWidgetBlueprint>(WidgetBPG->ClassGeneratedBy) : Cast<UWidgetBlueprint>(InContext);
635       Если (!WidgetBPG)
637         Записывает в WidgetBPG значение Cast<const UWidgetBlueprintGeneratedClass>(SelfContext)
639       Объявляет — const FProperty* ComponentProperty = WidgetBPG->FindPropertyByName(Path.GetFieldName(SelfContext));
640       Если (const FObjectPropertyBase* ComponentObjectProperty = CastField<FObjectPropertyBase>(ComponentProperty))
642         Если (ComponentObjectProperty->PropertyClass->IsChildOf(UUIComponent::StaticClass()))
644           Если (UUIComponentWidgetBlueprintExtension* ComponentWidgetBlueprintExtension = UWidgetBlueprintExtension::GetExtension<UUIComponentWidgetBlueprintExtension>(WidgetBP))
646             Если (UUIComponent* FoundComponent = ComponentWidgetBlueprintExtension->GetComponent(ComponentObjectProperty->PropertyClass, NewObjectName))
648               Объявляет — const FName ComponentPropertyName = UUIComponentContainer::GetPropertyNameForComponent(FoundComponent, NewObjectName);
649               Вызывает Path.SetMemberName(ComponentPropertyName)
650               Выходит из ближайшего цикла или switch — break;
659 Возвращает bFoundRenamedField
```

<a id="sym-695037"></a>

## FMVVMBlueprintPropertyPath::ToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 662 · function

```
FText FMVVMBlueprintPropertyPath::ToText(const UWidgetBlueprint * WidgetBlueprint,bool bUseDisplayName) const
```

AST · строки 662–693

```
664 Если (WidgetBlueprint == nullptr)
666   Возвращает FText::GetEmpty()
669 Объявляет — auto GetDisplayNameForField = [](const UE::MVVM::FMVVMConstFieldVariant& Field) -> FText { if (!Field.IsEmpty()) { if (Field.IsProperty()) { return Field.GetProperty()->GetDisplayNameText(); } else if (Field.IsFunction()) { return Field.GetFunction()->GetDisplayNameText(); } } return LOCTEXT("None", "<None>"); };
685 Объявляет — TArray<FText> JoinArgs;
686 Вызывает JoinArgs.Add(UE::MVVM::Private::GetRootName(WidgetBlueprint, *this, bUseDisplayName, false))
687 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = GetFields(WidgetBlueprint->SkeletonGeneratedClass);
688 Перебор — for (const UE::MVVM::FMVVMConstFieldVariant& Field : Fields)
690   Вызывает JoinArgs.Add(bUseDisplayName ? GetDisplayNameForField(Field) : FText::FromName(Field.GetName()))
692 Возвращает FText::Join(LOCTEXT("PathDelimiter", "."), JoinArgs)
```

<a id="sym-695038"></a>

## FMVVMBlueprintPropertyPath::ToText::__anon88b638ff0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 670 · function

```
FText FMVVMBlueprintPropertyPath::ToText::__anon88b638ff0202(const UE::MVVM::FMVVMConstFieldVariant& Field)
```

Лямбда AST · строки 670–683

```
669 Захват лямбды — []
671 Если (!Field.IsEmpty())
673   Если (Field.IsProperty())
675     Возвращает Field.GetProperty()->GetDisplayNameText()
677   Иначе
677     Если (Field.IsFunction())
679       Возвращает Field.GetFunction()->GetDisplayNameText()
682 Возвращает LOCTEXT("None", "<None>")
```

<a id="sym-695039"></a>

## FMVVMBlueprintPropertyPath::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 696 · function

```
FString FMVVMBlueprintPropertyPath::ToString(const UWidgetBlueprint * WidgetBlueprint,bool bUseDisplayName,bool bIncludeMetaData) const
```

AST · строки 696–746

```
698 Если (WidgetBlueprint == nullptr)
700   Возвращает FString()
703 Объявляет — TStringBuilder<256> Builder;
704 Операция — Builder << UE::MVVM::Private::GetRootName(WidgetBlueprint, *this, bUseDisplayName, bIncludeMetaData).ToString()
706 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> Fields = GetFields(WidgetBlueprint->SkeletonGeneratedClass);
707 Перебор — for (const UE::MVVM::FMVVMConstFieldVariant& Field : Fields)
709   Операция — Builder << '.'
710   Если (!Field.IsEmpty())
712     Если (Field.IsProperty())
714       Если (bUseDisplayName)
716         Операция — Builder << Field.GetProperty()->GetDisplayNameText().ToString()
718       Иначе
720         Операция — Builder << Field.GetProperty()->GetFName()
723     Иначе
723       Если (Field.IsFunction())
725         Если (bUseDisplayName)
727           Операция — Builder << Field.GetFunction()->GetDisplayNameText().ToString()
729         Иначе
731           Операция — Builder << Field.GetFunction()->GetFName()
733         Если (bIncludeMetaData)
735           Объявляет — const FString& FunctionKeywords = Field.GetFunction()->GetMetaData(FBlueprintMetadata::MD_FunctionKeywords);
736           Если (!FunctionKeywords.IsEmpty())
738             Операция — Builder << TEXT(".")
739             Операция — Builder << FunctionKeywords
745 Возвращает Builder.ToString()
```

<a id="sym-695040"></a>

## FMVVMBlueprintPropertyPath::DeprecationUpdateSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMPropertyPath.cpp, строка 748 · function

```
void FMVVMBlueprintPropertyPath::DeprecationUpdateSource(const UBlueprint * InContext)
```

AST · строки 748–759

```
750 Если (ContextId.IsValid())
752   Записывает в Source значение EMVVMBlueprintFieldPathSource::ViewModel
754 Иначе
754   Если (!WidgetName.IsNone())
756     Записывает в Source значение (InContext && InContext->GetFName() == WidgetName) ? EMVVMBlueprintFieldPathSource::SelfContext : EMVVMBlueprintFieldPathSource::Widget
758 Записывает в bDeprecatedSource значение true
```

<a id="sym-695041"></a>

## UE::MVVM::Private::__anon3132f4380102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 79 · function

```
UE::MVVM::Private::__anon3132f4380102(const TArray<FString>& Args)
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — []
80 Если (Args.Num() < 3)
82   Завершает вызов без значения
84 Вызывает FMVVMViewBlueprintCompiler::TestGenerateSetter(nullptr, Args[0], Args[1], Args[2])
```

<a id="sym-695042"></a>

## UE::MVVM::Private::PropertyPathToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 93 · function

```
FString UE::MVVM::Private::PropertyPathToString(const UClass * InSelfContext,const UMVVMBlueprintView * BlueprintView,const FMVVMBlueprintPropertyPath & PropertyPath)
```

AST · строки 93–131

```
95 Если (!PropertyPath.IsValid())
97   Возвращает FString()
100 Объявляет — TStringBuilder<512> Result;
101 Выбор ветви — switch (PropertyPath.GetSource(BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->GetOuterUWidgetBlueprint()))
103   Ветка EMVVMBlueprintFieldPathSource::SelfContext
104     Операция — Result << InSelfContext->ClassGeneratedBy->GetName()
105     Выходит из ближайшего цикла или switch — break;
106   Ветка EMVVMBlueprintFieldPathSource::Widget
107     Операция — Result << PropertyPath.GetWidgetName()
108     Выходит из ближайшего цикла или switch — break;
109   Ветка EMVVMBlueprintFieldPathSource::ViewModel
110     Если (const FMVVMBlueprintViewModelContext* SourceViewModelContext = BlueprintView->FindViewModel(PropertyPath.GetViewModelId()))
112       Операция — Result << SourceViewModelContext->GetViewModelName()
114     Иначе
116       Операция — Result << TEXT("<none>")
118     Выходит из ближайшего цикла или switch — break;
119   Ветка default
120     Операция — Result << TEXT("<none>")
121     Выходит из ближайшего цикла или switch — break;
124 Объявляет — FString BasePropertyPath = PropertyPath.GetPropertyPath(InSelfContext);
125 Если (BasePropertyPath.Len())
127   Операция — Result << TEXT('.')
128   Операция — Result << MoveTemp(BasePropertyPath)
130 Возвращает Result.ToString()
```

<a id="sym-695043"></a>

## UE::MVVM::Private::PropertyPathToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 133 · function

```
FText UE::MVVM::Private::PropertyPathToText(const UClass * InSelfContext,const UMVVMBlueprintView * BlueprintView,const FMVVMBlueprintPropertyPath & PropertyPath)
```

AST · строки 133–136

```
135 Возвращает FText::FromString(PropertyPathToString(InSelfContext, BlueprintView, PropertyPath))
```

<a id="sym-695044"></a>

## UE::MVVM::Private::GetViewModelIdText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 138 · function

```
FText UE::MVVM::Private::GetViewModelIdText(FGuid Id)
```

AST · строки 138–141

```
140 Возвращает FText::FromString(Id.ToString(EGuidFormats::DigitsWithHyphensInBraces))
```

<a id="sym-695045"></a>

## UE::MVVM::Private::AddObjectFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 143 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::Private::AddObjectFieldPath(FCompiledBindingLibraryCompiler & BindingLibraryCompiler,const UWidgetBlueprintGeneratedClass * Class,FStringView ObjectPath,const UClass * ExpectedType)
```

AST · строки 143–161

```
146 Объявляет — static const FText InvalidGetterFormat = LOCTEXT("ViewModelInvalidGetterWithReason", "Viewmodel has an invalid Getter. {0}");
148 Объявляет — TValueOrError<TArray<FMVVMConstFieldVariant>, FText> GeneratedField = FieldPathHelper::GenerateFieldPathList(Class, ObjectPath, true);
149 Если (GeneratedField.HasError())
151   Возвращает MakeError(FText::Format(InvalidGetterFormat, GeneratedField.GetError()))
154 Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> ReadFieldPathResult = BindingLibraryCompiler.AddObjectFieldPath(GeneratedField.GetValue(), ExpectedType, true);
155 Если (ReadFieldPathResult.HasError())
157   Возвращает MakeError(FText::Format(InvalidGetterFormat, ReadFieldPathResult.GetError()))
160 Возвращает MakeValue(ReadFieldPathResult.StealValue())
```

<a id="sym-695046"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FMVVMViewBlueprintCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 164 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::FMVVMViewBlueprintCompiler(FWidgetBlueprintCompilerContext & InCreationContext,UMVVMBlueprintView * InBlueprintView)
```

AST · строки 164–170

```
165 Инициализирует — : WidgetBlueprintCompilerContext(InCreationContext) , BlueprintView(InBlueprintView) , BindingLibraryCompiler(InCreationContext.WidgetBlueprint())
169 Вызывает check(BlueprintView)
```

<a id="sym-695047"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 173 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessage(const FText & MessageText,Compiler::EMessageType MessageType) const
```

AST · строки 173–189

```
175 Выбор ветви — switch (MessageType)
177   Ветка Compiler::EMessageType::Info
178     Вызывает WidgetBlueprintCompilerContext.MessageLog.Note(*MessageText.ToString())
179     Выходит из ближайшего цикла или switch — break;
180   Ветка Compiler::EMessageType::Warning
181     Вызывает WidgetBlueprintCompilerContext.MessageLog.Warning(*MessageText.ToString())
182     Выходит из ближайшего цикла или switch — break;
183   Ветка Compiler::EMessageType::Error
184     Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*MessageText.ToString())
185     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-695048"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 192 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessages(TArrayView<TWeakPtr<FCompilerBinding>> Bindings,TArrayView<TWeakPtr<FCompilerEvent>> Events,const FText & MessageText,Compiler::EMessageType MessageType) const
```

AST · строки 192–207

```
194 Перебор — for (TWeakPtr<FCompilerBinding>& Binding : Bindings)
196   Вызывает AddMessageForBinding(Binding.Pin(), MessageText, MessageType, FMVVMBlueprintPinId())
198 Перебор — for (TWeakPtr<FCompilerEvent>& Event : Events)
200   Вызывает AddMessageForEvent(Event.Pin(), MessageText, MessageType, FMVVMBlueprintPinId())
203 Если (Bindings.Num() == 0 && Events.Num() == 0)
205   Вызывает AddMessage(MessageText, MessageType)
```

<a id="sym-695049"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 210 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding(const TSharedPtr<FCompilerBinding> & Binding,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

AST · строки 210–221

```
212 Объявляет — const FMVVMBlueprintViewBinding* BindingPtr = Binding ? BlueprintView->GetBindingAt(Binding->Key.ViewBindingIndex) : nullptr;
213 Если (BindingPtr)
215   Вызывает AddMessageForBinding(*BindingPtr, MessageText, MessageType, PinId)
217 Иначе
219   Вызывает AddMessage(MessageText, MessageType)
```

<a id="sym-695050"></a>

## UE::MVVM::Private::GetJoinArgumentNames

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 224 · function

```
FText UE::MVVM::Private::GetJoinArgumentNames(const FMVVMBlueprintPinId & PinId)
```

AST · строки 224–233

```
226 Объявляет — TArray<FText> JoinedNames;
227 Вызывает JoinedNames.Reserve(PinId.GetNames().Num())
228 Перебор — for (FName Name : PinId.GetNames())
230   Вызывает JoinedNames.Add(FText::FromName(Name))
232 Возвращает FText::Join(LOCTEXT("NameSeperator", "."), JoinedNames)
```

<a id="sym-695051"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 236 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding(const FMVVMBlueprintViewBinding & Binding,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

AST · строки 236–254

```
238 Объявляет — const FText BindingName = FText::FromString(Binding.GetDisplayNameString(WidgetBlueprintCompilerContext.WidgetBlueprint()));
240 Объявляет — FText FormattedError;
241 Если (PinId.IsValid())
243   Записывает в FormattedError значение FText::Format(LOCTEXT("BindingFormatWithArgument", "Binding '{0}': Argument '{1}' - {2}"), BindingName, UE::MVVM::Private::GetJoinArgumentNames(PinId), MessageText)
245 Иначе
247   Записывает в FormattedError значение FText::Format(LOCTEXT("BindingFormat", "Binding '{0}': {1}"), BindingName, MessageText)
249 Вызывает AddMessage(FormattedError, MessageType)
251 Объявляет — static EBindingMessageType BindingMessageTypes[] = { EBindingMessageType ::Info, EBindingMessageType ::Warning, EBindingMessageType ::Error};
252 Объявляет — FBindingMessage NewMessage = { FormattedError, BindingMessageTypes[static_cast<int32>(MessageType)] };
253 Вызывает BlueprintView->AddMessageToBinding(Binding.BindingId, NewMessage)
```

<a id="sym-695052"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 257 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent(const TSharedPtr<FCompilerEvent> & Event,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

AST · строки 257–268

```
259 Объявляет — const UMVVMBlueprintViewEvent* EventPtr = Event ? Event->Event.Get() : nullptr;
260 Если (EventPtr)
262   Вызывает AddMessageForEvent(EventPtr, MessageText, MessageType, PinId)
264 Иначе
266   Вызывает AddMessage(MessageText, MessageType)
```

<a id="sym-695053"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 271 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent(const UMVVMBlueprintViewEvent * Event,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

AST · строки 271–289

```
273 Объявляет — const FText EventName = Event->GetDisplayName(true);
275 Объявляет — FText FormattedError;
276 Если (PinId.IsValid())
278   Записывает в FormattedError значение FText::Format(LOCTEXT("EventFormatWithArgument", "Event '{0}': Argument '{1}' - {2}"), EventName, UE::MVVM::Private::GetJoinArgumentNames(PinId), MessageText)
280 Иначе
282   Записывает в FormattedError значение FText::Format(LOCTEXT("EventFormat", "Event '{0}': {1}"), EventName, MessageText)
284 Вызывает AddMessage(FormattedError, MessageType)
286 Объявляет — static UMVVMBlueprintViewEvent::EMessageType BindingMessageTypes[] = { UMVVMBlueprintViewEvent::EMessageType::Info, UMVVMBlueprintViewEvent::EMessageType::Warning, UMVVMBlueprintViewEvent::EMessageType::Error };
287 Объявляет — UMVVMBlueprintViewEvent::FMessage NewMessage = { FormattedError, BindingMessageTypes[static_cast<int32>(MessageType)] };
288 Вызывает Event->AddCompilationToBinding(NewMessage)
```

<a id="sym-695054"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 291 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition(const TSharedPtr<FCompilerCondition> & Condition,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

AST · строки 291–302

```
293 Объявляет — const UMVVMBlueprintViewCondition* ConditionPtr = Condition ? Condition->Condition.Get() : nullptr;
294 Если (ConditionPtr)
296   Вызывает AddMessageForCondition(ConditionPtr, MessageText, MessageType, PinId)
298 Иначе
300   Вызывает AddMessage(MessageText, MessageType)
```

<a id="sym-695055"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 304 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition(const UMVVMBlueprintViewCondition * Condition,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

AST · строки 304–322

```
306 Объявляет — const FText ConditionName = Condition->GetDisplayName(true);
308 Объявляет — FText FormattedError;
309 Если (PinId.IsValid())
311   Записывает в FormattedError значение FText::Format(LOCTEXT("ConditionFormatWithArgument", "Condition '{0}': Argument '{1}' - {2}"), ConditionName, UE::MVVM::Private::GetJoinArgumentNames(PinId), MessageText)
313 Иначе
315   Записывает в FormattedError значение FText::Format(LOCTEXT("ConditionFormat", "Condition '{0}': {1}"), ConditionName, MessageText)
317 Вызывает AddMessage(FormattedError, MessageType)
319 Объявляет — static UMVVMBlueprintViewCondition::EMessageType BindingMessageTypes[] = { UMVVMBlueprintViewCondition::EMessageType::Info, UMVVMBlueprintViewCondition::EMessageType::Warning, UMVVMBlueprintViewCondition::EMessageType::Error };
320 Объявляет — UMVVMBlueprintViewCondition::FMessage NewMessage = { FormattedError, BindingMessageTypes[static_cast<int32>(MessageType)] };
321 Вызывает Condition->AddCompilationToBinding(NewMessage)
```

<a id="sym-695056"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 325 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel(const FMVVMBlueprintViewModelContext & ViewModel,const FText & Message,Compiler::EMessageType MessageType) const
```

AST · строки 325–329

```
327 Объявляет — const FText FormattedError = FText::Format(LOCTEXT("ViewModelFormat", "Viewodel '{0}': {1}"), ViewModel.GetDisplayName(), Message);
328 Вызывает AddMessage(FormattedError, MessageType)
```

<a id="sym-695057"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 332 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel(const FText & ViewModelDisplayName,const FText & Message,Compiler::EMessageType MessageType) const
```

AST · строки 332–336

```
334 Объявляет — const FText FormattedError = FText::Format(LOCTEXT("ViewModelFormat", "Viewodel '{0}': {1}"), ViewModelDisplayName, Message);
335 Вызывает AddMessage(FormattedError, MessageType)
```

<a id="sym-695058"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 339 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddExtension(UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

Передаёт управление WidgetBlueprintCompilerContext.AddExtension с аргументами Class, ViewExtension. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает WidgetBlueprintCompilerContext.AddExtension(Class, ViewExtension)
```

<a id="sym-695059"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 345 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

AST · строки 345–404

```
348 Если (!WidgetBlueprintCompilerContext.Blueprint->bIsRegeneratingOnLoad && WidgetBlueprintCompilerContext.bIsFullCompile)
350   Объявляет — TArray<UObject*> Children;
351   Вызывает ForEachObjectWithOuter(ClassToClean, [&Children](UObject* Child) { if (Cast<UMVVMViewClass>(Child)) { Children.Add(Child); } }, EGetObjectsFlags::None)
359   Перебор — for (UObject* Child : Children)
361     Вызывает FunctionGraphHelper::RenameObjectToTransientPackage(Child)
365   Объявляет — TMap<FGuid, TWeakObjectPtr<UObject>>& SavedViewModelInstances = BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->TemporaryViewModelInstances;
366   Объявляет — TArray<FGuid> DeleteViewModelInstances;
368   Цикл — for (auto It = SavedViewModelInstances.CreateIterator(); It; ++It)
370     Объявляет — uint32 ViewModelIndex = ViewModelCreatorContexts.IndexOfByPredicate([It](const FCompilerViewModelCreatorContext& SourceCreatorContext) { return SourceCreatorContext.ViewModelContext.GetViewModelId() == It->Key; });
375     Объявляет — TWeakObjectPtr<UObject> StaticViewModelInstance = nullptr;
376     Если (ViewModelIndex != INDEX_NONE)
378       Объявляет — const FMVVMBlueprintViewModelContext& ViewModelContext = ViewModelCreatorContexts[ViewModelIndex].ViewModelContext;
379       Если (It->Value.IsValid())
381         Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::CreateInstance && ViewModelContext.bExposeInstanceInEditor)
384           Записывает в StaticViewModelInstance значение It->Value
386         Иначе
388           Вызывает FunctionGraphHelper::RenameObjectToTransientPackage(It->Value.Get())
392     Если (!StaticViewModelInstance.IsValid())
394       Вызывает DeleteViewModelInstances.Add(It->Key)
395       Записывает в SavedViewModelInstances[It->Key] значение nullptr
399   Перебор — for (FGuid Guid : DeleteViewModelInstances)
401     Вызывает SavedViewModelInstances.Remove(Guid)
```

<a id="sym-695060"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData::__anon3132f4380202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 352 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData::__anon3132f4380202(UObject* Child)
```

Лямбда AST · строки 352–357

```
351 Захват лямбды — [&Children]
353 Если (Cast<UMVVMViewClass>(Child))
355   Вызывает Children.Add(Child)
```

<a id="sym-695061"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData::__anon3132f4380302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 371 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData::__anon3132f4380302(const FCompilerViewModelCreatorContext& SourceCreatorContext)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [It]
372 Возвращает SourceCreatorContext.ViewModelContext.GetViewModelId() == It->Key
```

<a id="sym-695062"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 407 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 407–573

```
409 Если (!BlueprintView)
411   Завершает вызов без значения
414 Если (!AreStepsValid())
416   Завершает вызов без значения
419 Вызывает CreateWidgetMap(Context)
420 Вызывает CreateBindingList(Context)
421 Вызывает CreateEventList(Context)
422 Вызывает CreateConditionList(Context)
423 Вызывает CreateExtensionList(Context)
424 Вызывает CreateRequiredProperties(Context)
428 Объявляет — auto AddObjectVariable = [&Context](const FCompilerUserWidgetProperty& UserWidgetProperty) { FBPVariableDescription ObjectVariableDesc; ObjectVariableDesc.VarName = UserWidgetProperty.Name; ObjectVariableDesc.VarGuid = UserWidgetProperty.Guid; ObjectVariableDesc.VarType = FEdGraphPinType(UEdGraphSchema_K2::PC_Object, NAME_None, UserWidgetProperty.AuthoritativeClass, EPinContainerType::None, false, FEdGraphTerminalType()); ObjectVariableDesc.FriendlyName = UserWidgetProperty.DisplayName.ToString(); ObjectVariableDesc.PropertyFlags = (CPF_BlueprintVisible | CPF_RepSkip); const bool bIsInstanceExposed = UserWidgetProperty.bInstanced && UserWidgetProperty.bInstanceExposed; if (bIsInstanceExposed) { ObjectVariableDesc.PropertyFlags |= (CPF_Edit | CPF_ExportObject | CPF_PersistentInstance | CPF_InstancedReference | CPF_NonNullable | CPF_NoClear); if (UserWidgetProperty.AuthoritativeClass->HasAnyClassFlags(CLASS_HasInstancedReference)) { ObjectVariableDesc.PropertyFlags |= (CPF_ContainsInstancedReference); } } else { ObjectVariableDesc.PropertyFlags |= (CPF_Transient | CPF_DuplicateTransient); } if (UserWidgetProperty.bExposeOnSpawn) { ObjectVariableDesc.PropertyFlags |= (CPF_ExposeOnSpawn); } else if (!bIsInstanceExposed) { ObjectVariableDesc.PropertyFlags |= (CPF_DisableEditOnInstance); } if (UserWidgetProperty.bReadOnly) { ObjectVariableDesc.PropertyFlags |= (CPF_BlueprintReadOnly); } #if WITH_EDITOR if (!UserWidgetProperty.BlueprintSetter.IsEmpty()) { ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_PropertySetFunction, *UserWidgetProperty.BlueprintSetter); } if (!UserWidgetProperty.DisplayName.IsEmpty()) { ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_DisplayName, *UserWidgetProperty.DisplayName.ToString()); } if (!UserWidgetProperty.CategoryName.IsEmpty()) { ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_FunctionCategory, *UserWidgetProperty.CategoryName); } if (UserWidgetProperty.bExposeOnSpawn) { ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_ExposeOnSpawn, TEXT("true")); } if (UserWidgetProperty.bPrivate) { ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_Private, TEXT("true")); } if (bIsInstanceExposed) { ObjectVariableDesc.SetMetaData(FName("EditInline"), TEXT("true")); } #endif Context.AddGeneratedVariable(MoveTemp(ObjectVariableDesc)); };
496 Перебор — for (FCompilerUserWidgetProperty& UserWidgetProperty : NeededUserWidgetProperties)
498   Вызывает check(UserWidgetProperty.AuthoritativeClass)
499   Вызывает check(!UserWidgetProperty.Name.IsNone())
502   Объявляет — FMVVMConstFieldVariant UserWidgetPropertyField = BindingHelper::FindFieldByName(Context.GetWidgetBlueprint()->ParentClass, FMVVMBindingName(UserWidgetProperty.Name));
503   Если (UserWidgetPropertyField.IsEmpty())
505     Цикл — for (FField* Field = Context.GetWidgetBlueprint()->ParentClass->ChildProperties; Field != nullptr; Field = Field->Next)
507       Если (Field->GetFName() == UserWidgetProperty.Name)
509         Если (CastField<FProperty>(Field))
511           Записывает в UserWidgetPropertyField значение FMVVMFieldVariant(CastField<FProperty>(Field))
513         Иначе
515           Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FieldIsNotProperty", "The field for source '{0}' exists but is not a property."), UserWidgetProperty.DisplayName).ToString())
516           Записывает в bIsGatherGeneratedVariablesStepValid значение false
518         Выходит из ближайшего цикла или switch — break;
521     Цикл — for (UField* Field = Context.GetWidgetBlueprint()->ParentClass->Children; Field != nullptr; Field = Field->Next)
523       Если (Field->GetFName() == UserWidgetProperty.Name)
525         Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FieldIsNotProperty", "The field for source '{0}' exists but is not a property."), UserWidgetProperty.DisplayName).ToString())
526         Записывает в bIsGatherGeneratedVariablesStepValid значение false
527         Выходит из ближайшего цикла или switch — break;
532   Объявляет — const FBPVariableDescription* ExistingGeneratedVariablePtr = Context.GetWidgetBlueprint()->GeneratedVariables.FindByPredicate([&UserWidgetProperty](const FBPVariableDescription& VariableDesc) { return VariableDesc.VarName == UserWidgetProperty.Name; });
540   Если (UserWidgetProperty.CreationType == FCompilerUserWidgetProperty::ECreationType::CreateOnlyIfDoesntExist)
542     Если (ExistingGeneratedVariablePtr != nullptr)
544       Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("VariableAlreadyExistsInBP", "There is already a variable named '{0}' in blueprint '{1}'."), UserWidgetProperty.DisplayName, FText::FromString(Context.GetWidgetBlueprint()->GetFriendlyName())).ToString())
545       Записывает в bIsGatherGeneratedVariablesStepValid значение false
546       Переходит к следующей итерации — continue;
548     Иначе
548       Если (!UserWidgetPropertyField.IsEmpty())
551         Объявляет — const UClass* OwnerClass = Cast<UClass>(UserWidgetPropertyField.GetOwner());
552         Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("PropertyAlreadyExistInParent", "There is already a property named '{0}' in scope '{1}'."), UserWidgetProperty.DisplayName, (OwnerClass ? OwnerClass->GetDisplayNameText() : FText::GetEmpty())).ToString())
553         Записывает в bIsGatherGeneratedVariablesStepValid значение false
554         Переходит к следующей итерации — continue;
558   Если (ExistingGeneratedVariablePtr != nullptr && (ExistingGeneratedVariablePtr->VarType.PinCategory != UEdGraphSchema_K2::PC_Object || ExistingGeneratedVariablePtr->VarType.PinSubCategoryObject != UserWidgetProperty.AuthoritativeClass))
560     Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("VariableExistsWithWrongType", "There is already a variable named '{0}' in blueprint '{1}' that does not have the expected type."), UserWidgetProperty.DisplayName, FText::FromString(Context.GetWidgetBlueprint()->GetFriendlyName())).ToString())
561     Записывает в bIsGatherGeneratedVariablesStepValid значение false
562     Переходит к следующей итерации — continue;
565   Объявляет — const bool bCreateVariable = UserWidgetProperty.CreationType == FCompilerUserWidgetProperty::ECreationType::CreateOnlyIfDoesntExist || (UserWidgetProperty.CreationType == FCompilerUserWidgetProperty::ECreationType::CreateIfDoesntExist && UserWidgetPropertyField.IsEmpty());
567   Если (bCreateVariable && ExistingGeneratedVariablePtr == nullptr)
569     Вызывает AddObjectVariable(UserWidgetProperty)
```

<a id="sym-695063"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables::__anon3132f4380402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 429 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables::__anon3132f4380402(const FCompilerUserWidgetProperty& UserWidgetProperty)
```

Лямбда AST · строки 429–494

```
428 Захват лямбды — [&Context]
430 Объявляет — FBPVariableDescription ObjectVariableDesc;
431 Записывает в ObjectVariableDesc.VarName значение UserWidgetProperty.Name
432 Записывает в ObjectVariableDesc.VarGuid значение UserWidgetProperty.Guid
433 Записывает в ObjectVariableDesc.VarType значение FEdGraphPinType(UEdGraphSchema_K2::PC_Object, NAME_None, UserWidgetProperty.AuthoritativeClass, EPinContainerType::None, false, FEdGraphTerminalType())
434 Записывает в ObjectVariableDesc.FriendlyName значение UserWidgetProperty.DisplayName.ToString()
435 Записывает в ObjectVariableDesc.PropertyFlags значение (CPF_BlueprintVisible | CPF_RepSkip)
437 Объявляет — const bool bIsInstanceExposed = UserWidgetProperty.bInstanced && UserWidgetProperty.bInstanceExposed;
438 Если (bIsInstanceExposed)
440   Обновляет ObjectVariableDesc.PropertyFlags операцией |= с (CPF_Edit | CPF_ExportObject | CPF_PersistentInstance | CPF_InstancedReference | CPF_NonNullable | CPF_NoClear)
442   Если (UserWidgetProperty.AuthoritativeClass->HasAnyClassFlags(CLASS_HasInstancedReference))
444     Обновляет ObjectVariableDesc.PropertyFlags операцией |= с (CPF_ContainsInstancedReference)
447 Иначе
449   Обновляет ObjectVariableDesc.PropertyFlags операцией |= с (CPF_Transient | CPF_DuplicateTransient)
452 Если (UserWidgetProperty.bExposeOnSpawn)
454   Обновляет ObjectVariableDesc.PropertyFlags операцией |= с (CPF_ExposeOnSpawn)
456 Иначе
456   Если (!bIsInstanceExposed)
458     Обновляет ObjectVariableDesc.PropertyFlags операцией |= с (CPF_DisableEditOnInstance)
461 Если (UserWidgetProperty.bReadOnly)
463   Обновляет ObjectVariableDesc.PropertyFlags операцией |= с (CPF_BlueprintReadOnly)
466 Ветка препроцессора — #if WITH_EDITOR
467   Если (!UserWidgetProperty.BlueprintSetter.IsEmpty())
469     Вызывает ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_PropertySetFunction, *UserWidgetProperty.BlueprintSetter)
471   Если (!UserWidgetProperty.DisplayName.IsEmpty())
473     Вызывает ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_DisplayName, *UserWidgetProperty.DisplayName.ToString())
475   Если (!UserWidgetProperty.CategoryName.IsEmpty())
477     Вызывает ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_FunctionCategory, *UserWidgetProperty.CategoryName)
479   Если (UserWidgetProperty.bExposeOnSpawn)
481     Вызывает ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_ExposeOnSpawn, TEXT("true"))
483   Если (UserWidgetProperty.bPrivate)
485     Вызывает ObjectVariableDesc.SetMetaData(FBlueprintMetadata::MD_Private, TEXT("true"))
487   Если (bIsInstanceExposed)
489     Вызывает ObjectVariableDesc.SetMetaData(FName("EditInline"), TEXT("true"))
493 Вызывает Context.AddGeneratedVariable(MoveTemp(ObjectVariableDesc))
```

<a id="sym-695064"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables::__anon3132f4380502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 533 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables::__anon3132f4380502(const FBPVariableDescription& VariableDesc)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — [&UserWidgetProperty]
534 Возвращает VariableDesc.VarName == UserWidgetProperty.Name
```

<a id="sym-695065"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateVariables

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 576 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateVariables(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

AST · строки 576–747

```
578 Если (!BlueprintView)
580   Завершает вызов без значения
583 Если (!AreStepsValid())
585   Завершает вызов без значения
588 Если (Context.GetCompileType() == EKismetCompileType::SkeletonOnly)
590   Вызывает CreatePublicFunctionsDeclaration(Context)
595 Перебор — for (FCompilerUserWidgetProperty& UserWidgetProperty : NeededUserWidgetProperties)
597   Вызывает check(UserWidgetProperty.AuthoritativeClass)
598   Вызывает check(!UserWidgetProperty.Name.IsNone())
599   Записывает в UserWidgetProperty.Property значение nullptr
601   Объявляет — FMVVMConstFieldVariant UserWidgetPropertyField = BindingHelper::FindFieldByName(Context.GetGeneratedClass(), FMVVMBindingName(UserWidgetProperty.Name));
604   Если (UserWidgetPropertyField.IsEmpty())
606     Цикл — for (FField* Field = Context.GetGeneratedClass()->ChildProperties; Field != nullptr; Field = Field->Next)
608       Если (Field->GetFName() == UserWidgetProperty.Name)
610         Если (CastField<FProperty>(Field))
612           Записывает в UserWidgetPropertyField значение FMVVMFieldVariant(CastField<FProperty>(Field))
614         Иначе
616           Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FieldIsNotProperty", "The field for source '{0}' exists but is not a property."), UserWidgetProperty.DisplayName).ToString())
617           Записывает в bIsCreateVariableStepValid значение false
619         Выходит из ближайшего цикла или switch — break;
622     Цикл — for (UField* Field = Context.GetGeneratedClass()->Children; Field != nullptr; Field = Field->Next)
624       Если (Field->GetFName() == UserWidgetProperty.Name)
626         Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FieldIsNotProperty", "The field for source '{0}' exists but is not a property."), UserWidgetProperty.DisplayName).ToString())
627         Записывает в bIsCreateVariableStepValid значение false
628         Выходит из ближайшего цикла или switch — break;
633   Если (UserWidgetPropertyField.IsEmpty())
635     Объявляет — UClass* ParentClass = Context.GetGeneratedClass()->GetSuperClass();
636     Если (const FProperty* Property = ParentClass->FindPropertyByName(UserWidgetProperty.Name))
638       Записывает в UserWidgetPropertyField значение FMVVMFieldVariant(Property)
642   Если (!UserWidgetPropertyField.IsEmpty())
644     Если (UserWidgetPropertyField.IsFunction())
646       Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FunctionCanBeSource", "Function can't be source. '{0}'."), UserWidgetProperty.DisplayName).ToString())
647       Записывает в bIsCreateVariableStepValid значение false
648       Переходит к следующей итерации — continue;
651     Если (!BindingHelper::IsValidForSourceBinding(UserWidgetPropertyField))
653       Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("FieldNotAccessibleAtRuntime", "The field for source '{0}' exists but is not accessible at runtime."), UserWidgetProperty.DisplayName).ToString())
654       Записывает в bIsCreateVariableStepValid значение false
655       Переходит к следующей итерации — continue;
658     Вызывает ensure(UserWidgetPropertyField.IsProperty())
659     Объявляет — const FProperty* Property = UserWidgetPropertyField.IsProperty() ? UserWidgetPropertyField.GetProperty() : nullptr;
660     Объявляет — const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(Property);
661     Объявляет — const bool bIsCompatible = ObjectProperty && UserWidgetProperty.AuthoritativeClass->IsChildOf(ObjectProperty->PropertyClass);
662     Если (!bIsCompatible)
664       Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("PropertyExistsAndNotCompatible", "There is already a property named '{0}' that is not compatible with the source of the same name."), UserWidgetProperty.DisplayName).ToString())
665       Записывает в bIsCreateVariableStepValid значение false
666       Переходит к следующей итерации — continue;
670   Если (UserWidgetPropertyField.IsProperty())
672     Записывает в UserWidgetProperty.Property значение UserWidgetPropertyField.GetProperty()
675   Если (UserWidgetProperty.Property == nullptr)
677     Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("VariableCouldNotBeCreated", "The variable for '{0}' could not be created."), UserWidgetProperty.DisplayName).ToString())
678     Записывает в bIsCreateVariableStepValid значение false
679     Переходит к следующей итерации — continue;
686 Перебор — for (const TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
688   Объявляет — FMVVMBlueprintViewBinding& Binding = *BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex);
691   Если (ValidBinding->Type == FCompilerBinding::EType::Unknown)
693     Если (UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(ValidBinding->Key.bIsForwardBinding))
695       Если (ConversionFunction->IsUbergraphPage() && !ConversionFunction->GetWrapperGraphName().IsNone())
698         Вызывает Context.CreateMulticastDelegateVariable(ConversionFunction->GetWrapperGraphName())
701         Если (Context.GetCompileType() == EKismetCompileType::Full)
703           Вызывает ConversionFunction->SetDestinationPath(Binding.DestinationPath)
704           Объявляет — UEdGraph* WrapperGraph = ConversionFunction->GetOrCreateIntermediateWrapperGraph(WidgetBlueprintCompilerContext);
706           Вызывает ensure(WrapperGraph)
707           Вызывает ensure(ConversionFunction->IsWrapperGraphTransient())
708           Вызывает ensure(!WidgetBlueprintCompilerContext.Blueprint->FunctionGraphs.Contains(WrapperGraph))
718 Объявляет — FPathPermissionList& FunctionPermissions = GetMutableDefault<UBlueprintEditorSettings>()->GetFunctionPermissions();
719 Объявляет — FPathPermissionList& GeneratedFunctionPermissions = GetMutableDefault<UMVVMDeveloperProjectSettings>()->GetGeneratedFunctionPermissions();
721 Объявляет — FName ContextName;
723 Объявляет — TStringBuilder<512> ContextNameStr;
724 Вызывает Context.GetGeneratedClass()->GetPathName(nullptr, ContextNameStr)
725 Записывает в ContextName значение ContextNameStr.ToString()
728 Вызывает FunctionPermissions.UnregisterOwner(ContextName)
729 Вызывает GeneratedFunctionPermissions.UnregisterOwner(ContextName)
731 Объявляет — const bool bHasFiltering = GetMutableDefault<UBlueprintEditorSettings>()->GetFunctionPermissions().HasFiltering();
732 Перебор — for (FName FunctionName : FunctionPermissionsToAdd)
734   Объявляет — TStringBuilder<512> FunctionPath;
735   Операция — FunctionPath << ContextName
736   Операция — FunctionPath << TEXT(':')
737   Операция — FunctionPath << FunctionName
739   Вызывает GeneratedFunctionPermissions.AddAllowListItem(ContextName, FunctionPath)
741   Если (bHasFiltering)
743     Вызывает FunctionPermissions.AddAllowListItem(ContextName, FunctionPath)
```

<a id="sym-695066"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWidgetMap

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 750 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWidgetMap(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 750–772

```
754 Вызывает WidgetNameToWidgetPointerMap.Reset()
756 Объявляет — TArray<UWidget*> Widgets;
757 Объявляет — UWidgetBlueprint* WidgetBPToScan = Context.GetWidgetBlueprint();
758 Цикл с условием — while (WidgetBPToScan != nullptr)
760   Записывает в Widgets значение WidgetBPToScan->GetAllSourceWidgets()
761   Если (Widgets.Num() != 0)
763     Выходит из ближайшего цикла или switch — break;
765   Записывает в WidgetBPToScan значение WidgetBPToScan->ParentClass && WidgetBPToScan->ParentClass->ClassGeneratedBy ? Cast<UWidgetBlueprint>(WidgetBPToScan->ParentClass->ClassGeneratedBy) : nullptr
768 Перебор — for (UWidget* Widget : Widgets)
770   Вызывает WidgetNameToWidgetPointerMap.Add(Widget->GetFName(), Widget)
```

<a id="sym-695067"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateBindingList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 775 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateBindingList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 775–823

```
777 Вызывает ValidBindings.Reset()
780 Цикл — for (int32 Index = 0; Index < BlueprintView->GetNumBindings(); ++Index)
782   Объявляет — FMVVMBlueprintViewBinding* BindingPtr = BlueprintView->GetBindingAt(Index);
783   Если (BindingPtr == nullptr)
785     Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("BindingInvalidIndex", "Internal error: Tried to fetch binding for invalid index {0}."), Index).ToString())
786     Записывает в bIsGatherGeneratedVariablesStepValid значение false
787     Переходит к следующей итерации — continue;
790   Объявляет — FMVVMBlueprintViewBinding& Binding = *BindingPtr;
791   Если (!Binding.bCompile)
793     Переходит к следующей итерации — continue;
796   Объявляет — const bool bHasConversionFunction = Binding.Conversion.GetConversionFunction(true) || Binding.Conversion.GetConversionFunction(false);
797   Если (bHasConversionFunction && Binding.BindingType == EMVVMBindingMode::TwoWay)
799     Вызывает AddMessageForBinding(Binding, LOCTEXT("TwoWayBindingsWithConversion", "Two-way bindings are not allowed to use conversion functions."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
800     Записывает в bIsGatherGeneratedVariablesStepValid значение false
801     Переходит к следующей итерации — continue;
804   Если (IsForwardBinding(Binding.BindingType))
806     Объявляет — TSharedRef<FCompilerBinding> ValidBinding = MakeShared<FCompilerBinding>();
807     Записывает в ValidBinding->Key.ViewBindingIndex значение Index
808     Записывает в ValidBinding->Key.bIsForwardBinding значение true
809     Записывает в ValidBinding->bIsOneTimeBinding значение IsOneTimeBinding(Binding.BindingType)
811     Вызывает ValidBindings.Add(ValidBinding)
813   Если (IsBackwardBinding(Binding.BindingType))
815     Объявляет — TSharedRef<FCompilerBinding> ValidBinding = MakeShared<FCompilerBinding>();
816     Записывает в ValidBinding->Key.ViewBindingIndex значение Index
817     Записывает в ValidBinding->Key.bIsForwardBinding значение false
818     Записывает в ValidBinding->bIsOneTimeBinding значение IsOneTimeBinding(Binding.BindingType)
820     Вызывает ValidBindings.Add(ValidBinding)
```

<a id="sym-695068"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateEventList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 826 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateEventList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 826–854

```
828 Перебор — for (UMVVMBlueprintViewEvent* EventPtr : BlueprintView->GetEvents())
830   Если (EventPtr == nullptr)
832     Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*LOCTEXT("EventInvalid", "Internal error: An event is invalid.").ToString())
833     Записывает в bIsGatherGeneratedVariablesStepValid значение false
834     Переходит к следующей итерации — continue;
837   Если (!EventPtr->bCompile)
839     Переходит к следующей итерации — continue;
842   Если (!EventPtr->GetEventPath().HasPaths())
844     Вызывает AddMessageForEvent(EventPtr, LOCTEXT("EventInvalidEventPath", "The event path is invalid."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
845     Записывает в bIsGatherGeneratedVariablesStepValid значение false
846     Переходит к следующей итерации — continue;
849   Объявляет — TSharedRef<FCompilerEvent> ValidEvent = MakeShared<FCompilerEvent>();
850   Записывает в ValidEvent->Event значение EventPtr
852   Вызывает ValidEvents.Add(ValidEvent)
```

<a id="sym-695069"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateConditionList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 856 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateConditionList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 856–886

```
858 Объявляет — bool bAllowConditionBinding = GetDefault<UMVVMDeveloperProjectSettings>()->bAllowConditionBinding;
860 Перебор — for (UMVVMBlueprintViewCondition* ConditionPtr : BlueprintView->GetConditions())
862   Если (ConditionPtr == nullptr)
864     Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*LOCTEXT("ConditionInvalid", "Internal error: A condition is invalid.").ToString())
865     Записывает в bIsGatherGeneratedVariablesStepValid значение false
866     Переходит к следующей итерации — continue;
869   Если (!ConditionPtr->bCompile || !bAllowConditionBinding)
871     Переходит к следующей итерации — continue;
874   Если (!ConditionPtr->GetConditionPath().HasPaths())
876     Вызывает AddMessageForCondition(ConditionPtr, LOCTEXT("ConditionInvalidConditionPath", "The condition path is invalid."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
877     Записывает в bIsGatherGeneratedVariablesStepValid значение false
878     Переходит к следующей итерации — continue;
881   Объявляет — TSharedRef<FCompilerCondition> ValidCondition = MakeShared<FCompilerCondition>();
882   Записывает в ValidCondition->Condition значение ConditionPtr
884   Вызывает ValidConditions.Add(ValidCondition)
```

<a id="sym-695070"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateExtensionList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 890 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateExtensionList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 890–906

```
892 Цикл — for (int32 Index = BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->BlueprintExtensions.Num() - 1; Index >= 0; --Index)
894   Объявляет — FMVVMExtensionItem& Extension = BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->BlueprintExtensions[Index];
895   Если (Extension.ExtensionObj == nullptr)
897     Вызывает BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->BlueprintExtensions.RemoveAtSwap(Index)
898     Выходит из ближайшего цикла или switch — break;
901   Объявляет — TSharedRef<FCompilerExtension> ValidExtension = MakeShared<FCompilerExtension>();
902   Записывает в ValidExtension->Extension значение Extension.ExtensionObj
904   Вызывает ValidExtensions.Add(ValidExtension)
```

<a id="sym-695071"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 909 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 909–1317

```
911 Вызывает NeededBindingSources.Reset()
912 Вызывает NeededUserWidgetProperties.Reset()
913 Вызывает ViewModelCreatorContexts.Reset()
914 Вызывает ViewModelSettersToGenerate.Reset()
916 Объявляет — TSet<FGuid> ViewModelGuids;
917 Перебор — for (const FMVVMBlueprintViewModelContext& ViewModelContext : BlueprintView->GetViewModels())
919   Если (!ViewModelContext.GetViewModelId().IsValid())
921     Вызывает AddMessageForViewModel(ViewModelContext, LOCTEXT("ViewmodelInvalidGuid", "GUID is invalid."), Compiler::EMessageType::Error)
922     Записывает в bIsGatherGeneratedVariablesStepValid значение false
923     Переходит к следующей итерации — continue;
926   Если (ViewModelGuids.Contains(ViewModelContext.GetViewModelId()))
928     Вызывает AddMessageForViewModel(ViewModelContext, LOCTEXT("ViewmodelAlreadyAdded", "Identical viewmodel has already been added."), Compiler::EMessageType::Error)
929     Записывает в bIsGatherGeneratedVariablesStepValid значение false
930     Переходит к следующей итерации — continue;
933   Вызывает ViewModelGuids.Add(ViewModelContext.GetViewModelId())
935   Если (ViewModelContext.GetViewModelClass() == nullptr || !ViewModelContext.IsValid())
937     Вызывает AddMessageForViewModel(ViewModelContext, LOCTEXT("ViewmodelInvalidClass", "Invalid class."), Compiler::EMessageType::Error)
938     Записывает в bIsGatherGeneratedVariablesStepValid значение false
939     Переходит к следующей итерации — continue;
942   Объявляет — FName PropertyName = ViewModelContext.GetViewModelName();
944   Объявляет — const bool bCreateSetterFunction = GetDefault<UMVVMDeveloperProjectSettings>()->bAllowGeneratedViewModelSetter && (ViewModelContext.bCreateSetterFunction || ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Manual);
946   Объявляет — FString SetterFunctionName;
947   Если (bCreateSetterFunction)
949     Записывает в SetterFunctionName значение TEXT("Set") + ViewModelContext.GetViewModelName().ToString()
951     Объявляет — FCompilerViewModelSetter& ViewModelSetter = ViewModelSettersToGenerate.AddDefaulted_GetRef();
952     Записывает в ViewModelSetter.Class значение ViewModelContext.GetViewModelClass()
953     Записывает в ViewModelSetter.PropertyName значение PropertyName
954     Записывает в ViewModelSetter.BlueprintSetter значение SetterFunctionName
955     Записывает в ViewModelSetter.DisplayName значение ViewModelContext.GetDisplayName()
958   Объявляет — TSharedRef<FCompilerBindingSource> SourceContext = MakeShared<FCompilerBindingSource>();
960   Записывает в SourceContext->AuthoritativeClass значение ViewModelContext.GetViewModelClass()
961   Записывает в SourceContext->Name значение PropertyName
962   Записывает в SourceContext->Type значение FCompilerBindingSource::EType::ViewModel
963   Записывает в SourceContext->bIsOptional значение ViewModelContext.bOptional
965   Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Manual || ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Context)
967     Записывает в SourceContext->bIsOptional значение true
969   Иначе
969     Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::CreateInstance)
971       Записывает в SourceContext->bIsOptional значение false
974   Вызывает NeededBindingSources.Add(SourceContext)
978   Объявляет — bool bIsPublicReadable = ViewModelContext.InstancedViewModel == nullptr && ViewModelContext.bCreateGetterFunction;
980   Объявляет — FCompilerUserWidgetProperty& SourceVariable = NeededUserWidgetProperties.AddDefaulted_GetRef();
981   Записывает в SourceVariable.AuthoritativeClass значение ViewModelContext.GetViewModelClass()
982   Записывает в SourceVariable.Name значение PropertyName
983   Записывает в SourceVariable.DisplayName значение ViewModelContext.GetDisplayName()
984   Записывает в SourceVariable.CategoryName значение TEXT("Viewmodel")
985   Записывает в SourceVariable.Guid значение ViewModelContext.GetViewModelId()
986   Записывает в SourceVariable.BlueprintSetter значение SetterFunctionName
987   Записывает в SourceVariable.CreationType значение FCompilerUserWidgetProperty::ECreationType::CreateOnlyIfDoesntExist
988   Записывает в SourceVariable.bExposeOnSpawn значение bCreateSetterFunction
989   Записывает в SourceVariable.bPrivate значение !bIsPublicReadable
990   Записывает в SourceVariable.bReadOnly значение !bCreateSetterFunction
991   Записывает в SourceVariable.bInstanced значение ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::CreateInstance
992   Записывает в SourceVariable.bInstanceExposed значение ViewModelContext.bExposeInstanceInEditor
996   Объявляет — FCompilerViewModelCreatorContext& CreatorContext = ViewModelCreatorContexts.AddDefaulted_GetRef();
997   Записывает в CreatorContext.ViewModelContext значение ViewModelContext
998   Записывает в CreatorContext.Source значение SourceContext
1002 Объявляет — TSet<FName> WidgetSourcesCreated;
1003 Объявляет — TSet<FName> WidgetUserPropertyCreated;
1004 Объявляет — bool bSelfBindingSourceCreated = NeededBindingSources.ContainsByPredicate([](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Type == FCompilerBindingSource::EType::Self; });
1009 Объявляет — auto GenerateCompilerContext = [Self = this, WidgetBP = Context.GetWidgetBlueprint(), &ViewModelGuids, &WidgetSourcesCreated, &WidgetUserPropertyCreated, &bSelfBindingSourceCreated](bool bInCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath) -> TValueOrError<void, FText> { auto CreateSourceForSelf = [Self, &bSelfBindingSourceCreated]() -> TSharedRef<FCompilerBindingSource> { TSharedRef<FCompilerBindingSource> SourceContext = MakeShared<FCompilerBindingSource>(); SourceContext->AuthoritativeClass = nullptr; SourceContext->Name = Self->WidgetBlueprintCompilerContext.WidgetBlueprint()->GetFName(); SourceContext->Type = FCompilerBindingSource::EType::Self; SourceContext->bIsOptional = false; if (!bSelfBindingSourceCreated) { Self->NeededBindingSources.Add(SourceContext); bSelfBindingSourceCreated = true; } return SourceContext; }; FName PropertyPathWidgetName = PropertyPath.GetWidgetName(); FGuid PropertyPathViewModelId = PropertyPath.GetViewModelId(); bool bIsComponentOnSelf = false; if (PropertyPath.IsComponent()) { const UWidgetBlueprintGeneratedClass* WidgetBPGeneratedClass = Cast<UWidgetBlueprintGeneratedClass>(WidgetBP->GeneratedClass); const UWidgetBlueprintGeneratedClass* ComponentOwningWidgetBlueprint = UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(PropertyPath.GetFields(WidgetBPGeneratedClass), WidgetBPGeneratedClass); bIsComponentOnSelf = ComponentOwningWidgetBlueprint == WidgetBPGeneratedClass; } // If the path is "self.widget.property", "self.viewmodel.property", then remove the "self". EMVVMBlueprintFieldPathSource FieldPathSource = PropertyPath.GetSource(Self->WidgetBlueprintCompilerContext.WidgetBlueprint()); if (FieldPathSource == EMVVMBlueprintFieldPathSource::SelfContext) { const TArrayView<const FMVVMBlueprintFieldPath> FieldPaths = PropertyPath.GetFieldPaths(); if (FieldPaths.Num() >= 2 && !bIsComponentOnSelf) { if (FieldPaths[0].GetBindingKind() == EBindingKind::Property && FieldPaths[0].IsFieldSelfContext()) { FName RawFieldName = FieldPaths[0].GetRawFieldName(); if (Self->WidgetNameToWidgetPointerMap.Contains(RawFieldName)) { FieldPathSource = EMVVMBlueprintFieldPathSource::Widget; PropertyPathWidgetName = RawFieldName; } else if (const FMVVMBlueprintViewModelContext* SourceViewModelContext = Self->BlueprintView->FindViewModel(RawFieldName)) { FieldPathSource = EMVVMBlueprintFieldPathSource::ViewModel; PropertyPathViewModelId = SourceViewModelContext->GetViewModelId(); } } } } switch (FieldPathSource) { case EMVVMBlueprintFieldPathSource::SelfContext: { CreateSourceForSelf(); return MakeValue(); } case EMVVMBlueprintFieldPathSource::Widget: { // Only do this once bool bNewCreateSource = !WidgetSourcesCreated.Contains(PropertyPathWidgetName) && bInCreateSource; bool bNewAddWidgetProperty = !WidgetUserPropertyCreated.Contains(PropertyPathWidgetName); if (bNewCreateSource || bNewAddWidgetProperty) { UWidget** WidgetPtr = Self->WidgetNameToWidgetPointerMap.Find(PropertyPathWidgetName); if (WidgetPtr == nullptr || *WidgetPtr == nullptr) { return MakeError(FText::Format(LOCTEXT("InvalidWidgetFormat", "Could not find the targeted widget: {0}"), FText::FromName(PropertyPathWidgetName))); } UWidget* Widget = *WidgetPtr; if (bNewCreateSource) { FName PropertyName = PropertyPathWidgetName; { TSharedRef<FCompilerBindingSource>* FoundCompilerSource = Self->NeededBindingSources.FindByPredicate([PropertyName](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Name == PropertyName; }); if (FoundCompilerSource != nullptr) { // It should be in the TSet<FName> WidgetSources return MakeError(FText::Format(LOCTEXT("ExistingWidgetSourceFormat", "Internal error. A widget source already exist: {0}"), FText::FromName(PropertyPathWidgetName))); } } TSharedRef<FCompilerBindingSource> SourceContext = MakeShared<FCompilerBindingSource>(); SourceContext->AuthoritativeClass = Widget->GetClass(); SourceContext->Name = PropertyName; SourceContext->Type = FCompilerBindingSource::EType::Widget; SourceContext->bIsOptional = false; Self->NeededBindingSources.Add(SourceContext); WidgetSourcesCreated.Add(Widget->GetFName()); } if (bNewAddWidgetProperty) { FCompilerUserWidgetProperty& SourceVariable = Self->NeededUserWidgetProperties.AddDefaulted_GetRef(); SourceVariable.AuthoritativeClass = Widget->GetClass(); SourceVariable.Name = PropertyPathWidgetName; SourceVariable.Guid = WidgetBP->WidgetVariableNameToGuidMap.FindRef(Widget->GetFName()); SourceVariable.DisplayName = Widget->IsGeneratedName() ? FText::FromString(Widget->GetName()) : Widget->GetLabelText(); SourceVariable.CategoryName = TEXT("Widget"); SourceVariable.CreationType = FCompilerUserWidgetProperty::ECreationType::CreateIfDoesntExist; SourceVariable.bExposeOnSpawn = false; SourceVariable.bPrivate = true; SourceVariable.bReadOnly = true; SourceVariable.bInstanced = false; SourceVariable.bInstanceExposed = false; WidgetUserPropertyCreated.Add(Widget->GetFName()); } if (bIsComponentOnSelf) { CreateSourceForSelf(); } } break; } case EMVVMBlueprintFieldPathSource::ViewModel: { const FMVVMBlueprintViewModelContext* SourceViewModelContext = Self->BlueprintView->FindViewModel(PropertyPathViewModelId); if (SourceViewModelContext == nullptr) { return MakeError(FText::Format(LOCTEXT("BindingViewModelNotFound", "Could not find viewmodel with GUID {0}."), GetViewModelIdText(PropertyPathViewModelId))); } if (!ViewModelGuids.Contains(SourceViewModelContext->GetViewModelId())) { return MakeError(FText::Format(LOCTEXT("BindingViewModelInvalid", "Viewmodel {0} {1} was invalid."), SourceViewModelContext->GetDisplayName(), GetViewModelIdText(PropertyPathViewModelId))); } break; } default: return MakeError(LOCTEXT("SourcePathNotSet", "A source path is required, but not set.")); } return MakeValue(); };
1154 Перебор — for (const TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
1156   Объявляет — const FMVVMBlueprintViewBinding& Binding = *(BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex));
1158   Объявляет — auto RunGenerateCompilerSourceContext = [Self = this, &GenerateCompilerContext, &Binding](bool bCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId) { TValueOrError<void, FText> SourceContextResult = GenerateCompilerContext(bCreateSource, PropertyPath); if (SourceContextResult.HasError()) { Self->AddMessageForBinding(Binding, SourceContextResult.StealError(), Compiler::EMessageType::Error, PinId); Self->bIsGatherGeneratedVariablesStepValid = false; } };
1168   Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(ValidBinding->Key.bIsForwardBinding);
1169   Если (ConversionFunction)
1172     Перебор — for (const FMVVMBlueprintPin& Pin : ConversionFunction->GetPins())
1174       Если (Pin.UsedPathAsValue())
1176         Если (!Pin.IsValid())
1178           Вызывает AddMessageForBinding(Binding , FText::Format(LOCTEXT("InvalidFunctionArgumentPathName", "The conversion function {0} has an invalid argument."), FText::FromString(Binding.GetDisplayNameString(WidgetBlueprintCompilerContext.WidgetBlueprint()))) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
1183           Записывает в bIsGatherGeneratedVariablesStepValid значение false
1184           Переходит к следующей итерации — continue;
1186         Вызывает RunGenerateCompilerSourceContext(true, Pin.GetPath(), Pin.GetId())
1191     Объявляет — const FMVVMBlueprintPropertyPath& BindingDestinationPath = ValidBinding->Key.bIsForwardBinding ? Binding.DestinationPath : Binding.SourcePath;
1192     Вызывает RunGenerateCompilerSourceContext(false, BindingDestinationPath, FMVVMBlueprintPinId())
1194   Иначе
1197     Вызывает RunGenerateCompilerSourceContext(ValidBinding->Key.bIsForwardBinding, Binding.SourcePath, FMVVMBlueprintPinId())
1198     Вызывает RunGenerateCompilerSourceContext(!ValidBinding->Key.bIsForwardBinding, Binding.DestinationPath, FMVVMBlueprintPinId())
1204 Перебор — for (TSharedRef<FCompilerEvent>& ValidEvent : ValidEvents)
1206   Объявляет — UMVVMBlueprintViewEvent* EventPtr = ValidEvent->Event.Get();
1207   Вызывает check(EventPtr)
1208   Объявляет — auto RunGenerateCompilerSourceContext = [Self = this, &GenerateCompilerContext, EventPtr](bool bCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId) { TValueOrError<void, FText> SourceContextResult = GenerateCompilerContext(bCreateSource, PropertyPath); if (SourceContextResult.HasError()) { Self->AddMessageForEvent(EventPtr, SourceContextResult.StealError(), Compiler::EMessageType::Error, PinId); Self->bIsGatherGeneratedVariablesStepValid = false; } };
1218   Вызывает RunGenerateCompilerSourceContext(false, EventPtr->GetEventPath(), FMVVMBlueprintPinId())
1219   Вызывает RunGenerateCompilerSourceContext(false, EventPtr->GetDestinationPath(), FMVVMBlueprintPinId())
1220   Перебор — for (const FMVVMBlueprintPin& Pin : EventPtr->GetPins())
1222     Если (Pin.UsedPathAsValue())
1224       Если (!Pin.IsValid())
1226         Вызывает AddMessageForEvent(EventPtr , LOCTEXT("InvalidEventArgumentPathName", "The event has an invalid argument.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
1231         Записывает в bIsGatherGeneratedVariablesStepValid значение false
1232         Переходит к следующей итерации — continue;
1234       Вызывает RunGenerateCompilerSourceContext(true, Pin.GetPath(), Pin.GetId())
1239 Перебор — for (TSharedRef<FCompilerCondition>& ValidCondition : ValidConditions)
1241   Объявляет — UMVVMBlueprintViewCondition* ConditionPtr = ValidCondition->Condition.Get();
1242   Вызывает check(ConditionPtr)
1243   Объявляет — auto RunGenerateCompilerSourceContext = [Self = this, &GenerateCompilerContext, ConditionPtr](bool bCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId) { TValueOrError<void, FText> SourceContextResult = GenerateCompilerContext(bCreateSource, PropertyPath); if (SourceContextResult.HasError()) { Self->AddMessageForCondition(ConditionPtr, SourceContextResult.StealError(), Compiler::EMessageType::Error, PinId); Self->bIsGatherGeneratedVariablesStepValid = false; } };
1253   Вызывает RunGenerateCompilerSourceContext(false, ConditionPtr->GetConditionPath(), FMVVMBlueprintPinId())
1254   Перебор — for (const FMVVMBlueprintPin& Pin : ConditionPtr->GetPins())
1256     Если (Pin.UsedPathAsValue())
1258       Если (!Pin.IsValid())
1260         Вызывает AddMessageForCondition(ConditionPtr , LOCTEXT("InvalidConditionArgumentPathName", "The condition has an invalid argument.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
1265         Записывает в bIsGatherGeneratedVariablesStepValid значение false
1266         Переходит к следующей итерации — continue;
1268       Вызывает RunGenerateCompilerSourceContext(true, Pin.GetPath(), Pin.GetId())
1274 Перебор — for (TSharedRef<FCompilerExtension>& Extension : ValidExtensions)
1276   Объявляет — UMVVMBlueprintViewExtension* ExtensionPtr = Extension->Extension.Get();
1277   Если (ensure(ExtensionPtr))
1279     Объявляет — TArray<Compiler::FBlueprintViewUserWidgetProperty> Properties = ExtensionPtr->AddProperties();
1280     Перебор — for (const Compiler::FBlueprintViewUserWidgetProperty& Property : Properties)
1282       Объявляет — FCompilerUserWidgetProperty& CompilerUserWidgetProperty = NeededUserWidgetProperties.AddDefaulted_GetRef();
1284       Записывает в CompilerUserWidgetProperty.AuthoritativeClass значение Property.AuthoritativeClass
1285       Записывает в CompilerUserWidgetProperty.Name значение Property.Name
1286       Записывает в CompilerUserWidgetProperty.DisplayName значение Property.DisplayName
1287       Записывает в CompilerUserWidgetProperty.bExposeOnSpawn значение Property.bExposeOnSpawn
1288       Записывает в CompilerUserWidgetProperty.bPrivate значение Property.bPrivate
1289       Записывает в CompilerUserWidgetProperty.bReadOnly значение Property.bReadOnly
1290       Записывает в CompilerUserWidgetProperty.CategoryName значение Property.CategoryName
1291       Записывает в CompilerUserWidgetProperty.Guid значение Property.Guid
1292       Записывает в CompilerUserWidgetProperty.CreationType значение FCompilerUserWidgetProperty::ECreationType::CreateIfDoesntExist
1295     Объявляет — TArray<Compiler::FBlueprintViewUserWidgetWidgetProperty> WidgetProperties = ExtensionPtr->AddWidgetProperties();
1296     Перебор — for (const Compiler::FBlueprintViewUserWidgetWidgetProperty& WidgetProperty : WidgetProperties)
1298       Если (WidgetNameToWidgetPointerMap.Find(WidgetProperty.WidgetName))
1300         Объявляет — FMVVMBlueprintPropertyPath WidgetPropertyPath;
1301         Вызывает WidgetPropertyPath.SetWidgetName(WidgetProperty.WidgetName)
1302         Объявляет — TValueOrError<void, FText> SourceContextResult = GenerateCompilerContext(false, WidgetPropertyPath);
1303         Если (SourceContextResult.HasError())
1305           Вызывает AddMessage(SourceContextResult.StealError(), Compiler::EMessageType::Error)
1306           Записывает в bIsGatherGeneratedVariablesStepValid значение false
1309       Иначе
1311         Вызывает AddMessage(FText::Format(LOCTEXT("InvalidWidgetPropertyRequested", "Could not find the widget : {0} in the widget tree to make the property requested by viewmodel extension."), FText::FromName(WidgetProperty.WidgetName)), Compiler::EMessageType::Error)
1312         Записывает в bIsGatherGeneratedVariablesStepValid значение false
```

<a id="sym-695072"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1005 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380602(const TSharedRef<FCompilerBindingSource>& Other)
```

Лямбда AST · строки 1005–1007

```
1004 Захват лямбды — []
1006 Возвращает Other->Type == FCompilerBindingSource::EType::Self
```

<a id="sym-695073"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1010 · function

```
TValueOrError<void,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380702(bool bInCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath)
```

Лямбда AST · строки 1010–1150

```
1009 Захват лямбды — [Self = this, WidgetBP = Context.GetWidgetBlueprint(), &ViewModelGuids, &WidgetSourcesCreated, &WidgetUserPropertyCreated, &bSelfBindingSourceCreated]
1011 Объявляет — auto CreateSourceForSelf = [Self, &bSelfBindingSourceCreated]() -> TSharedRef<FCompilerBindingSource> { TSharedRef<FCompilerBindingSource> SourceContext = MakeShared<FCompilerBindingSource>(); SourceContext->AuthoritativeClass = nullptr; SourceContext->Name = Self->WidgetBlueprintCompilerContext.WidgetBlueprint()->GetFName(); SourceContext->Type = FCompilerBindingSource::EType::Self; SourceContext->bIsOptional = false; if (!bSelfBindingSourceCreated) { Self->NeededBindingSources.Add(SourceContext); bSelfBindingSourceCreated = true; } return SourceContext; };
1026 Объявляет — FName PropertyPathWidgetName = PropertyPath.GetWidgetName();
1027 Объявляет — FGuid PropertyPathViewModelId = PropertyPath.GetViewModelId();
1029 Объявляет — bool bIsComponentOnSelf = false;
1030 Если (PropertyPath.IsComponent())
1032   Объявляет — const UWidgetBlueprintGeneratedClass* WidgetBPGeneratedClass = Cast<UWidgetBlueprintGeneratedClass>(WidgetBP->GeneratedClass);
1033   Объявляет — const UWidgetBlueprintGeneratedClass* ComponentOwningWidgetBlueprint = UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(PropertyPath.GetFields(WidgetBPGeneratedClass), WidgetBPGeneratedClass);
1034   Записывает в bIsComponentOnSelf значение ComponentOwningWidgetBlueprint == WidgetBPGeneratedClass
1038 Объявляет — EMVVMBlueprintFieldPathSource FieldPathSource = PropertyPath.GetSource(Self->WidgetBlueprintCompilerContext.WidgetBlueprint());
1039 Если (FieldPathSource == EMVVMBlueprintFieldPathSource::SelfContext)
1041   Объявляет — const TArrayView<const FMVVMBlueprintFieldPath> FieldPaths = PropertyPath.GetFieldPaths();
1042   Если (FieldPaths.Num() >= 2 && !bIsComponentOnSelf)
1044     Если (FieldPaths[0].GetBindingKind() == EBindingKind::Property && FieldPaths[0].IsFieldSelfContext())
1046       Объявляет — FName RawFieldName = FieldPaths[0].GetRawFieldName();
1047       Если (Self->WidgetNameToWidgetPointerMap.Contains(RawFieldName))
1049         Записывает в FieldPathSource значение EMVVMBlueprintFieldPathSource::Widget
1050         Записывает в PropertyPathWidgetName значение RawFieldName
1052       Иначе
1052         Если (const FMVVMBlueprintViewModelContext* SourceViewModelContext = Self->BlueprintView->FindViewModel(RawFieldName))
1054           Записывает в FieldPathSource значение EMVVMBlueprintFieldPathSource::ViewModel
1055           Записывает в PropertyPathViewModelId значение SourceViewModelContext->GetViewModelId()
1061 Выбор ветви — switch (FieldPathSource)
1063   Ветка EMVVMBlueprintFieldPathSource::SelfContext
1065     Вызывает CreateSourceForSelf()
1066     Возвращает MakeValue()
1068   Ветка EMVVMBlueprintFieldPathSource::Widget
1071     Объявляет — bool bNewCreateSource = !WidgetSourcesCreated.Contains(PropertyPathWidgetName) && bInCreateSource;
1072     Объявляет — bool bNewAddWidgetProperty = !WidgetUserPropertyCreated.Contains(PropertyPathWidgetName);
1073     Если (bNewCreateSource || bNewAddWidgetProperty)
1075       Объявляет — UWidget** WidgetPtr = Self->WidgetNameToWidgetPointerMap.Find(PropertyPathWidgetName);
1076       Если (WidgetPtr == nullptr || *WidgetPtr == nullptr)
1078         Возвращает MakeError(FText::Format(LOCTEXT("InvalidWidgetFormat", "Could not find the targeted widget: {0}"), FText::FromName(PropertyPathWidgetName)))
1080       Объявляет — UWidget* Widget = *WidgetPtr;
1082       Если (bNewCreateSource)
1084         Объявляет — FName PropertyName = PropertyPathWidgetName;
1086         Объявляет — TSharedRef<FCompilerBindingSource>* FoundCompilerSource = Self->NeededBindingSources.FindByPredicate([PropertyName](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Name == PropertyName; });
1090         Если (FoundCompilerSource != nullptr)
1093           Возвращает MakeError(FText::Format(LOCTEXT("ExistingWidgetSourceFormat", "Internal error. A widget source already exist: {0}"), FText::FromName(PropertyPathWidgetName)))
1097         Объявляет — TSharedRef<FCompilerBindingSource> SourceContext = MakeShared<FCompilerBindingSource>();
1098         Записывает в SourceContext->AuthoritativeClass значение Widget->GetClass()
1099         Записывает в SourceContext->Name значение PropertyName
1100         Записывает в SourceContext->Type значение FCompilerBindingSource::EType::Widget
1101         Записывает в SourceContext->bIsOptional значение false
1102         Вызывает Self->NeededBindingSources.Add(SourceContext)
1104         Вызывает WidgetSourcesCreated.Add(Widget->GetFName())
1107       Если (bNewAddWidgetProperty)
1109         Объявляет — FCompilerUserWidgetProperty& SourceVariable = Self->NeededUserWidgetProperties.AddDefaulted_GetRef();
1110         Записывает в SourceVariable.AuthoritativeClass значение Widget->GetClass()
1111         Записывает в SourceVariable.Name значение PropertyPathWidgetName
1112         Записывает в SourceVariable.Guid значение WidgetBP->WidgetVariableNameToGuidMap.FindRef(Widget->GetFName())
1113         Записывает в SourceVariable.DisplayName значение Widget->IsGeneratedName() ? FText::FromString(Widget->GetName()) : Widget->GetLabelText()
1114         Записывает в SourceVariable.CategoryName значение TEXT("Widget")
1115         Записывает в SourceVariable.CreationType значение FCompilerUserWidgetProperty::ECreationType::CreateIfDoesntExist
1116         Записывает в SourceVariable.bExposeOnSpawn значение false
1117         Записывает в SourceVariable.bPrivate значение true
1118         Записывает в SourceVariable.bReadOnly значение true
1119         Записывает в SourceVariable.bInstanced значение false
1120         Записывает в SourceVariable.bInstanceExposed значение false
1122         Вызывает WidgetUserPropertyCreated.Add(Widget->GetFName())
1125       Если (bIsComponentOnSelf)
1127         Вызывает CreateSourceForSelf()
1130     Выходит из ближайшего цикла или switch — break;
1132   Ветка EMVVMBlueprintFieldPathSource::ViewModel
1134     Объявляет — const FMVVMBlueprintViewModelContext* SourceViewModelContext = Self->BlueprintView->FindViewModel(PropertyPathViewModelId);
1135     Если (SourceViewModelContext == nullptr)
1137       Возвращает MakeError(FText::Format(LOCTEXT("BindingViewModelNotFound", "Could not find viewmodel with GUID {0}."), GetViewModelIdText(PropertyPathViewModelId)))
1140     Если (!ViewModelGuids.Contains(SourceViewModelContext->GetViewModelId()))
1142       Возвращает MakeError(FText::Format(LOCTEXT("BindingViewModelInvalid", "Viewmodel {0} {1} was invalid."), SourceViewModelContext->GetDisplayName(), GetViewModelIdText(PropertyPathViewModelId)))
1144     Выходит из ближайшего цикла или switch — break;
1146   Ветка default
1147     Возвращает MakeError(LOCTEXT("SourcePathNotSet", "A source path is required, but not set."))
1149 Возвращает MakeValue()
```

<a id="sym-695074"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380702::__anon3132f4380802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1012 · function

```
TSharedRef<FCompilerBindingSource> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380702::__anon3132f4380802()
```

Лямбда AST · строки 1012–1025

```
1011 Захват лямбды — [Self, &bSelfBindingSourceCreated]
1013 Объявляет — TSharedRef<FCompilerBindingSource> SourceContext = MakeShared<FCompilerBindingSource>();
1014 Записывает в SourceContext->AuthoritativeClass значение nullptr
1015 Записывает в SourceContext->Name значение Self->WidgetBlueprintCompilerContext.WidgetBlueprint()->GetFName()
1016 Записывает в SourceContext->Type значение FCompilerBindingSource::EType::Self
1017 Записывает в SourceContext->bIsOptional значение false
1019 Если (!bSelfBindingSourceCreated)
1021   Вызывает Self->NeededBindingSources.Add(SourceContext)
1022   Записывает в bSelfBindingSourceCreated значение true
1024 Возвращает SourceContext
```

<a id="sym-695075"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380702::__anon3132f4380902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1087 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380702::__anon3132f4380902(const TSharedRef<FCompilerBindingSource>& Other)
```

Лямбда AST · строки 1087–1089

```
1086 Захват лямбды — [PropertyName]
1088 Возвращает Other->Name == PropertyName
```

<a id="sym-695076"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1159 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380a02(bool bCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId)
```

Лямбда AST · строки 1159–1166

```
1158 Захват лямбды — [Self = this, &GenerateCompilerContext, &Binding]
1160 Объявляет — TValueOrError<void, FText> SourceContextResult = GenerateCompilerContext(bCreateSource, PropertyPath);
1161 Если (SourceContextResult.HasError())
1163   Вызывает Self->AddMessageForBinding(Binding, SourceContextResult.StealError(), Compiler::EMessageType::Error, PinId)
1164   Записывает в Self->bIsGatherGeneratedVariablesStepValid значение false
```

<a id="sym-695077"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1209 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380b02(bool bCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId)
```

Лямбда AST · строки 1209–1216

```
1208 Захват лямбды — [Self = this, &GenerateCompilerContext, EventPtr]
1210 Объявляет — TValueOrError<void, FText> SourceContextResult = GenerateCompilerContext(bCreateSource, PropertyPath);
1211 Если (SourceContextResult.HasError())
1213   Вызывает Self->AddMessageForEvent(EventPtr, SourceContextResult.StealError(), Compiler::EMessageType::Error, PinId)
1214   Записывает в Self->bIsGatherGeneratedVariablesStepValid значение false
```

<a id="sym-695078"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1244 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties::__anon3132f4380c02(bool bCreateSource, const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId)
```

Лямбда AST · строки 1244–1251

```
1243 Захват лямбды — [Self = this, &GenerateCompilerContext, ConditionPtr]
1245 Объявляет — TValueOrError<void, FText> SourceContextResult = GenerateCompilerContext(bCreateSource, PropertyPath);
1246 Если (SourceContextResult.HasError())
1248   Вызывает Self->AddMessageForCondition(ConditionPtr, SourceContextResult.StealError(), Compiler::EMessageType::Error, PinId)
1249   Записывает в Self->bIsGatherGeneratedVariablesStepValid значение false
```

<a id="sym-695079"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreatePublicFunctionsDeclaration

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1320 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreatePublicFunctionsDeclaration(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

AST · строки 1320–1382

```
1323 Перебор — for (UEdGraph* OldGraph : BlueprintView->TemporaryGraph)
1325   Если (OldGraph)
1327     Вызывает FunctionGraphHelper::RenameObjectToTransientPackage(OldGraph)
1332 Перебор — for (FName OldGraphName : BlueprintView->TemporaryGraphNames)
1334   Объявляет — UEdGraph* OldGraph = static_cast<UEdGraph*>(StaticFindObjectFastSafe(UEdGraph::StaticClass(), WidgetBlueprintCompilerContext.Blueprint, OldGraphName));
1335   Если (OldGraph)
1337     Вызывает FunctionGraphHelper::RenameObjectToTransientPackage(OldGraph)
1340 Вызывает BlueprintView->TemporaryGraph.Reset()
1341 Вызывает BlueprintView->TemporaryGraphNames.Reset()
1343 Если (GetDefault<UMVVMDeveloperProjectSettings>()->bAllowGeneratedViewModelSetter)
1345   Перебор — for (FCompilerViewModelSetter& Setter : ViewModelSettersToGenerate)
1347     Вызывает ensure(Setter.SetterGraph == nullptr)
1349     Записывает в Setter.SetterGraph значение UE::MVVM::FunctionGraphHelper::CreateIntermediateFunctionGraph( WidgetBlueprintCompilerContext , Setter.BlueprintSetter , (FUNC_BlueprintCallable | FUNC_Public | FUNC_Final) , TEXT("Viewmodel") , false)
1356     Если (Setter.SetterGraph == nullptr || Setter.SetterGraph->GetFName() != FName(*Setter.BlueprintSetter))
1358       Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("SetterNameAlreadyExists", "The setter name {0} already exists and could not be autogenerated."), FText::FromString(Setter.BlueprintSetter) ).ToString() )
1363       Если (Setter.SetterGraph != nullptr)
1365         Вызывает FunctionGraphHelper::RenameObjectToTransientPackage(Setter.SetterGraph)
1366         Записывает в Setter.SetterGraph значение nullptr
1368       Записывает в bIsCreateVariableStepValid значение false
1369       Переходит к следующей итерации — continue;
1372     Вызывает Setter.SetterGraph->ClearFlags(RF_Transactional)
1373     Вызывает BlueprintView->TemporaryGraph.Add(Setter.SetterGraph)
1374     Объявляет — FName GraphName = Setter.SetterGraph->GetFName();
1375     Вызывает BlueprintView->TemporaryGraphNames.Add(GraphName)
1376     Вызывает FunctionPermissionsToAdd.AddUnique(GraphName)
1377     Вызывает GeneratedFunctions.AddUnique(GraphName)
1379     Вызывает UE::MVVM::FunctionGraphHelper::AddFunctionArgument(Setter.SetterGraph, const_cast<UClass*>(Setter.Class), "Viewmodel")
```

<a id="sym-695080"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1384 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFunctions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1384–1400

```
1386 Если (!AreStepsValid())
1388   Завершает вызов без значения
1391 Вызывает SourceViewModelDynamicCreatorContexts.Reset()
1393 Вызывает CategorizeBindings(Context)
1394 Вызывает CategorizeEvents(Context)
1395 Вызывает CategorizeConditions(Context)
1396 Вызывает CreateWriteFieldContexts(Context)
1397 Вызывает CreateViewModelSetters(Context)
1398 Вызывает CreateIntermediateGraphFunctions(Context)
1399 Вызывает CategorizeAsyncFunctions(Context)
```

<a id="sym-695081"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1402 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeBindings(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1402–1528

```
1405 Перебор — for (TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
1407   Объявляет — FMVVMBlueprintViewBinding& Binding = *BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex);
1409   Вызывает check(ValidBinding->Type == FCompilerBinding::EType::Unknown)
1410   Записывает в ValidBinding->Type значение FCompilerBinding::EType::Invalid
1412   Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(ValidBinding->Key.bIsForwardBinding);
1413   Если (ConversionFunction)
1415     Объявляет — UClass* NewClass = WidgetBlueprintCompilerContext.NewClass;
1416     Если (!ConversionFunction->IsValid(WidgetBlueprintCompilerContext.WidgetBlueprint()))
1418       Вызывает AddMessageForBinding(Binding, LOCTEXT("InvalidConversionFunction", "The conversion function is invalid."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1420       Если (CVarLogInvalidBindingVerbose->GetBool())
1422         Объявляет — FText ConversionFuncInfo = FText::Format(LOCTEXT("ConversionFuncInfo", "Conversion Function Info: Is Ubergraph: {0}, Conv Type: {1}, Conv Func: {2}") , FText::FromString(ConversionFunction->IsUbergraphPage() ? "Y" : "N") , FText::FromString(ConversionFunction->GetConversionFunction().GetType() == EMVVMBlueprintFunctionReferenceType::Function ? "Function" : "Node") , FText::FromString(ConversionFunction->GetConversionFunction().ToString()) );
1427         Вызывает AddMessageForBinding(Binding, ConversionFuncInfo, Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1429         Объявляет — FText DeveloperSettingsInfo = FText::Format(LOCTEXT("DeveloperSettingsInfo", "Developer Settings Info: Filter Type: {0}") , FText::FromString(GetDefault<UMVVMDeveloperProjectSettings>()->ConversionFunctionFilter == EMVVMDeveloperConversionFunctionFilterType::AllowedList ? "AllowedList" : "BlueprintActionRegistry") );
1432         Вызывает AddMessageForBinding(Binding, DeveloperSettingsInfo, Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1434         Перебор — for (const FSoftClassPath& AllowedClassForConversionFunction : GetDefault<UMVVMDeveloperProjectSettings>()->AllowedClassForConversionFunctions)
1436           Объявляет — FText AllowedClass = FText::FromString("AllowedClass: " + AllowedClassForConversionFunction.ToString());
1437           Вызывает AddMessageForBinding(Binding, AllowedClass, Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1440         Перебор — for (const FSoftClassPath& DeniedClassForConversionFunction : GetDefault<UMVVMDeveloperProjectSettings>()->DeniedClassForConversionFunctions)
1442           Объявляет — FText DeniedClass = FText::FromString("DeniedClass: " + DeniedClassForConversionFunction.ToString());
1443           Вызывает AddMessageForBinding(Binding, DeniedClass, Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1446         Перебор — for (const FName DeniedModuleForConversionFunction : GetDefault<UMVVMDeveloperProjectSettings>()->DeniedModuleForConversionFunctions)
1448           Объявляет — FText DeniedModule = FText::FromString("DeniedModule: " + DeniedModuleForConversionFunction.ToString());
1449           Вызывает AddMessageForBinding(Binding, DeniedModule, Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1452         Если (TSubclassOf<UK2Node> InvalidNode = ConversionFunction->GetConversionFunction().GetNode())
1454           Объявляет — TStringBuilder<512> FunctionClassPath;
1455           Вызывает InvalidNode->GetPathName(nullptr, FunctionClassPath)
1457           Объявляет — FText NodeInfo = FText::Format(LOCTEXT("NodeInfo", "Conversion Node Info: FName: {0}, ClassPathName: {1}, Module: {2}, FunctionClassPath: {3}") , FText::FromString(InvalidNode->GetFName().ToString()) , FText::FromString(InvalidNode->GetClassPathName().ToString()) , FText::FromString(InvalidNode->GetClassPathName().GetPackageName().ToString()) , FText::FromString(FunctionClassPath.ToString()) );
1463           Вызывает AddMessageForBinding(Binding, NodeInfo, Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1467       Записывает в bIsCreateFunctionsStepValid значение false
1468       Переходит к следующей итерации — continue;
1472     Объявляет — UEdGraph* WrapperGraph = ConversionFunction->GetOrCreateIntermediateWrapperGraph(WidgetBlueprintCompilerContext);
1473     Если (WrapperGraph == nullptr)
1475       Вызывает AddMessageForBinding(Binding, LOCTEXT("InvalidConversionFunctionGraph", "The conversion function graph could not be generated.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
1479       Записывает в bIsCreateFunctionsStepValid значение false
1480       Переходит к следующей итерации — continue;
1483     Вызывает ConversionFunction->UpdatePinValues(WidgetBlueprintCompilerContext.WidgetBlueprint())
1485     Если (ConversionFunction->HasOrphanedPin())
1487       Вызывает AddMessageForBinding(Binding, LOCTEXT("InvalidConversionFunctionGraphOrphaned", "The conversion function has an orphaned pin.") , Compiler::EMessageType::Warning , FMVVMBlueprintPinId() )
1491       Записывает в bIsCreateFunctionsStepValid значение false
1492       Переходит к следующей итерации — continue;
1495     Если (ConversionFunction->GetPins().Num() == 0)
1497       Вызывает AddMessageForBinding(Binding , FText::Format(LOCTEXT("InvalidNumberOfFunctionPin", "The conversion function {0} has no source."), FText::FromString(Binding.GetDisplayNameString(WidgetBlueprintCompilerContext.WidgetBlueprint()))) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
1502       Записывает в bIsCreateFunctionsStepValid значение false
1503       Переходит к следующей итерации — continue;
1506     Если (ConversionFunction->NeedsWrapperGraph(WidgetBlueprintCompilerContext.WidgetBlueprint()))
1508       Записывает в ValidBinding->Type значение FCompilerBinding::EType::ComplexConversionFunction
1510     Иначе
1512       Записывает в ValidBinding->Type значение FCompilerBinding::EType::SimpleConversionFunction
1514     Записывает в ValidBinding->ConversionFunction значение ConversionFunction
1523   Иначе
1525     Записывает в ValidBinding->Type значение FCompilerBinding::EType::Assignment
```

<a id="sym-695082"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1530 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeEvents(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1530–1558

```
1532 Объявляет — TArray<TSharedRef<FCompilerEvent>> TemporaryEvent = MoveTemp(ValidEvents);
1533 Вызывает ValidEvents.Reset(TemporaryEvent.Num())
1535 Перебор — for (TSharedRef<FCompilerEvent>& Event : TemporaryEvent)
1537   Объявляет — UMVVMBlueprintViewEvent* EventPtr = Event->Event.Get();
1538   Объявляет — UEdGraph* WrapperGraph = EventPtr->GetOrCreateWrapperGraph();
1539   Если (WrapperGraph == nullptr)
1541     Вызывает AddMessageForEvent(EventPtr, LOCTEXT("InvalidEventGraph", "The event could not be generated."), Compiler::EMessageType::Warning, FMVVMBlueprintPinId())
1542     Записывает в bIsCreateFunctionsStepValid значение false
1543     Переходит к следующей итерации — continue;
1546   Вызывает EventPtr->UpdatePinValues()
1548   Если (EventPtr->HasOrphanedPin())
1550     Вызывает AddMessageForEvent(EventPtr, LOCTEXT("InvalidEventGraphOrphaned", "The event has an orphaned pin."), Compiler::EMessageType::Warning, FMVVMBlueprintPinId())
1551     Записывает в bIsCreateFunctionsStepValid значение false
1552     Переходит к следующей итерации — continue;
1555   Объявляет — int32 Index = ValidEvents.Add(Event);
1556   Вызывает EventPtr->UpdateEventKey(FMVVMViewClass_EventKey(Index))
```

<a id="sym-695083"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1560 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeConditions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1560–1588

```
1562 Объявляет — TArray<TSharedRef<FCompilerCondition>> TemporaryConditions = MoveTemp(ValidConditions);
1563 Вызывает ValidConditions.Reset(TemporaryConditions.Num())
1565 Перебор — for (TSharedRef<FCompilerCondition>& Condition : TemporaryConditions)
1567   Объявляет — UMVVMBlueprintViewCondition* ConditionPtr = Condition->Condition.Get();
1568   Объявляет — UEdGraph* WrapperGraph = ConditionPtr->GetOrCreateWrapperGraph();
1569   Если (WrapperGraph == nullptr)
1571     Вызывает AddMessageForCondition(ConditionPtr, LOCTEXT("InvalidConditionGraph", "The condition could not be generated."), Compiler::EMessageType::Warning, FMVVMBlueprintPinId())
1572     Записывает в bIsCreateFunctionsStepValid значение false
1573     Переходит к следующей итерации — continue;
1576   Вызывает ConditionPtr->UpdatePinValues()
1578   Если (ConditionPtr->HasOrphanedPin())
1580     Вызывает AddMessageForCondition(ConditionPtr, LOCTEXT("InvalidConditionGraphOrphaned", "The condition has an orphaned pin."), Compiler::EMessageType::Warning, FMVVMBlueprintPinId())
1581     Записывает в bIsCreateFunctionsStepValid значение false
1582     Переходит к следующей итерации — continue;
1585   Объявляет — int32 Index = ValidConditions.Add(Condition);
1586   Вызывает ConditionPtr->UpdateConditionKey(FMVVMViewClass_ConditionKey(Index))
```

<a id="sym-695084"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1590 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1590–1699

```
1593 Объявляет — UWidgetBlueprintGeneratedClass* NewSkeletonClass = Cast<UWidgetBlueprintGeneratedClass>(WidgetBlueprintCompilerContext.Blueprint->SkeletonGeneratedClass);
1594 Если (NewSkeletonClass == nullptr)
1596   Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*LOCTEXT("InvalidNewClass", "Internal error. The skeleton class is not valid.").ToString())
1597   Записывает в bIsCreateFunctionsStepValid значение false
1598   Завершает вызов без значения
1601 Перебор — for (TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
1603   Объявляет — const FMVVMBlueprintViewBinding& Binding = *BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex);
1605   Если (ValidBinding->Type == FCompilerBinding::EType::Assignment || ValidBinding->Type == FCompilerBinding::EType::SimpleConversionFunction || ValidBinding->Type == FCompilerBinding::EType::ComplexConversionFunction)
1609     Объявляет — const FMVVMBlueprintPropertyPath& DestinationPropertyPath = ValidBinding->Key.bIsForwardBinding ? Binding.DestinationPath : Binding.SourcePath;
1610     Объявляет — TValueOrError<FCreateFieldsResult, FText> FieldContextResult = CreateFieldContext(NewSkeletonClass, DestinationPropertyPath, false);
1611     Если (FieldContextResult.HasError())
1613       Вызывает AddMessageForBinding(Binding, FieldContextResult.StealError(), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
1614       Записывает в bIsCreateFunctionsStepValid значение false
1615       Переходит к следующей итерации — continue;
1619     Объявляет — TSharedPtr<FGeneratedWriteFieldPathContext> WriteFieldPath;
1621     Объявляет — const TArray<UE::MVVM::FMVVMConstFieldVariant>& SkeletalGeneratedFieldsResult = FieldContextResult.GetValue().SkeletalGeneratedFields;
1622     Объявляет — TSharedRef<FGeneratedWriteFieldPathContext>* Found = GeneratedWriteFieldPaths.FindByPredicate([&SkeletalGeneratedFieldsResult](const TSharedRef<FGeneratedWriteFieldPathContext>& Other) { return Other->SkeletalGeneratedFields == SkeletalGeneratedFieldsResult; });
1626     Если (Found)
1628       Записывает в WriteFieldPath значение *Found
1632       Если (ValidBinding->Key.bIsForwardBinding)
1634         Вызывает AddMessageForBinding(Binding , FText::Format(LOCTEXT("PropertyPathAlreadyUsed", "Note: the property path '{0}' is already used by another binding. Binding initialization order may not be deterministic."), PropertyPathToText(NewSkeletonClass, BlueprintView.Get(), DestinationPropertyPath)) , Compiler::EMessageType::Info , FMVVMBlueprintPinId() )
1641     Иначе
1643       Записывает в WriteFieldPath значение MakeWriteFieldPath( FieldContextResult.GetValue().GeneratedFrom , MoveTemp(FieldContextResult.GetValue().GeneratedFields) , MoveTemp(FieldContextResult.GetValue().SkeletalGeneratedFields))
1647       Вызывает GeneratedWriteFieldPaths.Add(WriteFieldPath.ToSharedRef())
1651     Вызывает WriteFieldPath->UsedByBindings.AddUnique(ValidBinding)
1652     Записывает в WriteFieldPath->bUseByNativeBinding значение true
1655     Записывает в ValidBinding->WritePath значение WriteFieldPath
1660 Перебор — for (TSharedRef<FCompilerEvent>& ValidEvent : ValidEvents)
1662   Объявляет — UMVVMBlueprintViewEvent* EventPtr = ValidEvent->Event.Get();
1663   Вызывает check(EventPtr)
1665   Объявляет — TValueOrError<FCreateFieldsResult, FText> FieldContextResult = CreateFieldContext(NewSkeletonClass, EventPtr->GetDestinationPath(), false);
1666   Если (FieldContextResult.HasError())
1668     Вызывает AddMessageForEvent(EventPtr , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(NewSkeletonClass, BlueprintView.Get(), EventPtr->GetDestinationPath())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
1673     Записывает в bIsCreateFunctionsStepValid значение false
1674     Переходит к следующей итерации — continue;
1678   Объявляет — TSharedPtr<FGeneratedWriteFieldPathContext> WriteFieldPath;
1680   Объявляет — const TArray<UE::MVVM::FMVVMConstFieldVariant>& SkeletalGeneratedFieldsResult = FieldContextResult.GetValue().SkeletalGeneratedFields;
1681   Объявляет — TSharedRef<FGeneratedWriteFieldPathContext>* Found = GeneratedWriteFieldPaths.FindByPredicate([&SkeletalGeneratedFieldsResult](const TSharedRef<FGeneratedWriteFieldPathContext>& Other) { return Other->SkeletalGeneratedFields == SkeletalGeneratedFieldsResult; });
1682   Если (Found)
1684     Записывает в WriteFieldPath значение (*Found)
1686   Иначе
1688     Записывает в WriteFieldPath значение MakeWriteFieldPath( FieldContextResult.GetValue().GeneratedFrom , MoveTemp(FieldContextResult.GetValue().GeneratedFields) , MoveTemp(FieldContextResult.GetValue().SkeletalGeneratedFields))
1692     Вызывает GeneratedWriteFieldPaths.Add(WriteFieldPath.ToSharedRef())
1696   Вызывает WriteFieldPath->UsedByEvents.AddUnique(ValidEvent)
1697   Записывает в ValidEvent->WritePath значение WriteFieldPath
```

<a id="sym-695085"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts::__anon3132f4380d02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1623 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts::__anon3132f4380d02(const TSharedRef<FGeneratedWriteFieldPathContext>& Other)
```

Лямбда AST · строки 1623–1625

```
1622 Захват лямбды — [&SkeletalGeneratedFieldsResult]
1624 Возвращает Other->SkeletalGeneratedFields == SkeletalGeneratedFieldsResult
```

<a id="sym-695086"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts::__anon3132f4380e02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1681 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts::__anon3132f4380e02(const TSharedRef<FGeneratedWriteFieldPathContext>& Other)
```

Лямбда AST · строки 1681–1681

```
1681 Захват лямбды — [&SkeletalGeneratedFieldsResult]
1681 Возвращает Other->SkeletalGeneratedFields == SkeletalGeneratedFieldsResult
```

<a id="sym-695087"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewModelSetters

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1702 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewModelSetters(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1702–1719

```
1704 Если (GetDefault<UMVVMDeveloperProjectSettings>()->bAllowGeneratedViewModelSetter)
1706   Перебор — for (FCompilerViewModelSetter& Setter : ViewModelSettersToGenerate)
1708     Если (ensure(Setter.SetterGraph != nullptr))
1710       Если (!UE::MVVM::FunctionGraphHelper::GenerateViewModelSetter(WidgetBlueprintCompilerContext, Setter.SetterGraph, Setter.PropertyName))
1712         Вызывает AddMessageForViewModel(Setter.DisplayName, LOCTEXT("SetterFunctionCouldNotBeGenerated", "The setter function could not be generated."), Compiler::EMessageType::Warning)
1713         Записывает в bIsCreateFunctionsStepValid значение false
1714         Переходит к следующей итерации — continue;
```

<a id="sym-695088"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateIntermediateGraphFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1722 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateIntermediateGraphFunctions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1722–1846

```
1725 Перебор — for (TSharedRef<FGeneratedWriteFieldPathContext>& GeneratedDestination : GeneratedWriteFieldPaths)
1728   Если (!GeneratedDestination->bCanBeSetInNative && GeneratedDestination->bUseByNativeBinding)
1730     Объявляет — auto AddErrorMessage = [Self = this, &GeneratedDestination](const FText& ErrorMsg) { Self->AddMessages(GeneratedDestination->UsedByBindings, GeneratedDestination->UsedByEvents, ErrorMsg, Compiler::EMessageType::Error); };
1735     Объявляет — const FProperty* SetterProperty = nullptr;
1736     Если (ensure(GeneratedDestination->SkeletalGeneratedFields.Num() > 0 && GeneratedDestination->SkeletalGeneratedFields.Last().IsProperty()))
1738       Записывает в SetterProperty значение GeneratedDestination->SkeletalGeneratedFields.Last().GetProperty()
1741     Если (SetterProperty == nullptr)
1743       Вызывает AddErrorMessage(FText::Format(LOCTEXT("CantGetSetter", "Internal Error. The setter function was not created. {0}"), ::UE::MVVM::FieldPathHelper::ToText(GeneratedDestination->GeneratedFields)))
1744       Записывает в bIsCreateFunctionsStepValid значение false
1745       Переходит к следующей итерации — continue;
1749     Объявляет — UEdGraph* GeneratedSetterGraph = UE::MVVM::FunctionGraphHelper::CreateIntermediateFunctionGraph(WidgetBlueprintCompilerContext, FString::Printf(TEXT("__Setter_%s"), *SetterProperty->GetName()), EFunctionFlags::FUNC_None, TEXT("AutogeneratedSetter"), false);
1750     Если (GeneratedSetterGraph == nullptr)
1752       Вызывает AddErrorMessage(FText::Format(LOCTEXT("CantCreateSetter", "Internal Error. The setter function was not created. {0}"), ::UE::MVVM::FieldPathHelper::ToText(GeneratedDestination->GeneratedFields)))
1753       Записывает в bIsCreateFunctionsStepValid значение false
1754       Переходит к следующей итерации — continue;
1757     Вызывает UE::MVVM::FunctionGraphHelper::AddFunctionArgument(GeneratedSetterGraph, SetterProperty, "NewValue")
1760     Если (!UE::MVVM::FunctionGraphHelper::GenerateIntermediateSetter(WidgetBlueprintCompilerContext, GeneratedSetterGraph, GeneratedDestination->SkeletalGeneratedFields))
1762       Вызывает AddErrorMessage(FText::Format(LOCTEXT("CantGeneratedSetter", "Internal Error. The setter function was not generated. {0}"), ::UE::MVVM::FieldPathHelper::ToText(GeneratedDestination->GeneratedFields)))
1763       Записывает в bIsCreateFunctionsStepValid значение false
1764       Переходит к следующей итерации — continue;
1768     Записывает в GeneratedDestination->GeneratedFunctionName значение GeneratedSetterGraph->GetFName()
1769     Вызывает GeneratedFunctions.Add(GeneratedSetterGraph->GetFName())
1774 Перебор — for (const TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
1776   Объявляет — FMVVMBlueprintViewBinding& Binding = *BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex);
1778   Если (ValidBinding->Type == FCompilerBinding::EType::ComplexConversionFunction)
1780     Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(ValidBinding->Key.bIsForwardBinding);
1781     Вызывает check(ConversionFunction)
1783     Объявляет — UEdGraph* WrapperGraph = ConversionFunction->GetOrCreateIntermediateWrapperGraph(WidgetBlueprintCompilerContext);
1784     Если (ensure(WrapperGraph) && ConversionFunction->IsWrapperGraphTransient())
1786       Объявляет — bool bAlreadyContained = WidgetBlueprintCompilerContext.Blueprint->FunctionGraphs.Contains(WrapperGraph);
1787       Если (ensure(!bAlreadyContained))
1789         Если (ConversionFunction->IsUbergraphPage())
1792           Вызывает WidgetBlueprintCompilerContext.MessageLog.NotifyIntermediateObjectCreation(ConversionFunction->GetWrapperNode(), ConversionFunction->GetLatentNodeUUID())
1793           Вызывает Context.AddGeneratedUbergraphPage(WrapperGraph)
1795         Иначе
1797           Вызывает Context.AddGeneratedFunctionGraph(WrapperGraph)
1801       Если (ConversionFunction->IsUbergraphPage())
1804         Вызывает GeneratedFunctions.Add(UE::MVVM::BindingHelper::GetDelegateSignatureName(WrapperGraph->GetFName()))
1806       Иначе
1808         Вызывает GeneratedFunctions.Add(WrapperGraph->GetFName())
1815 Перебор — for (TSharedRef<FCompilerEvent>& Event : ValidEvents)
1817   Объявляет — UMVVMBlueprintViewEvent* EventPtr = Event->Event.Get();
1818   Объявляет — UEdGraph* WrapperGraph = EventPtr->GetOrCreateWrapperGraph();
1819   Если (ensure(WrapperGraph))
1821     Объявляет — bool bAlreadyContained = WidgetBlueprintCompilerContext.Blueprint->FunctionGraphs.Contains(WrapperGraph);
1822     Если (ensure(!bAlreadyContained))
1824       Вызывает Context.AddGeneratedFunctionGraph(WrapperGraph)
1825       Вызывает GeneratedFunctions.Add(WrapperGraph->GetFName())
1831 Перебор — for (TSharedRef<FCompilerCondition>& Condition : ValidConditions)
1833   Объявляет — UMVVMBlueprintViewCondition* ConditionPtr = Condition->Condition.Get();
1834   Объявляет — UEdGraph* WrapperGraph = ConditionPtr->GetOrCreateWrapperGraph();
1835   Если (ensure(WrapperGraph))
1837     Объявляет — bool bAlreadyContained = WidgetBlueprintCompilerContext.Blueprint->FunctionGraphs.Contains(WrapperGraph);
1838     Если (ensure(!bAlreadyContained))
1840       Вызывает Context.AddGeneratedFunctionGraph(WrapperGraph)
1841       Вызывает GeneratedFunctions.Add(WrapperGraph->GetFName())
```

<a id="sym-695089"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateIntermediateGraphFunctions::__anon3132f4380f02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1731 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateIntermediateGraphFunctions::__anon3132f4380f02(const FText& ErrorMsg)
```

Лямбда AST · строки 1731–1733

```
1730 Захват лямбды — [Self = this, &GeneratedDestination]
1732 Вызывает Self->AddMessages(GeneratedDestination->UsedByBindings, GeneratedDestination->UsedByEvents, ErrorMsg, Compiler::EMessageType::Error)
```

<a id="sym-695090"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeAsyncFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1848 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeAsyncFunctions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 1848–1878

```
1851 Объявляет — int32 Index = 0;
1852 Перебор — for (const TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
1854   Объявляет — FMVVMBlueprintViewBinding& Binding = *BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex);
1856   Если (ValidBinding->Type == FCompilerBinding::EType::ComplexConversionFunction)
1858     Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(ValidBinding->Key.bIsForwardBinding);
1859     Если (ensure(ConversionFunction) && ConversionFunction->IsUbergraphPage())
1861       Объявляет — UEdGraph* WrapperGraph = ConversionFunction->GetOrCreateIntermediateWrapperGraph(WidgetBlueprintCompilerContext);
1862       Если (ensure(WrapperGraph))
1864         Объявляет — TArray<UMVVMK2Node_AreSourcesValidForBinding*> AreSourcesValidNodes;
1865         Вызывает WrapperGraph->GetNodesOfClass<UMVVMK2Node_AreSourcesValidForBinding>(AreSourcesValidNodes)
1868         Перебор — for (UMVVMK2Node_AreSourcesValidForBinding* AreSourcesValidNode : AreSourcesValidNodes)
1870           Записывает в AreSourcesValidNode->BindingKey значение FMVVMViewClass_BindingKey(Index)
1876   Операция — Index++
```

<a id="sym-695091"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1881 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompile(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 1881–1911

```
1883 Если (!AreStepsValid())
1885   Возвращает false
1888 Вызывает FixCompilerBindingSelfSource(Class)
1889 Вызывает AddWarningForPropertyWithMVVMAndLegacyBinding(Class)
1891 Вызывает GeneratedReadFieldPaths.Reset()
1892 Вызывает CreateReadFieldContexts(Class)
1893 Вызывает CreateCreatorContentFromBindingSource(Class)
1896 Вызывает FixFieldPathContext(Class)
1898 Если (!AreStepsValid())
1900   Возвращает false
1903 Вызывает PreCompileViewModelCreatorContexts(Class)
1904 Вызывает PreCompileBindings(Class)
1905 Вызывает PreCompileEvents(Class)
1906 Вызывает PreCompileConditions(Class)
1907 Вызывает PreCompileViewExtensions(Class)
1908 Вызывает PreCompileSourceDependencies(Class)
1910 Возвращает AreStepsValid()
```

<a id="sym-695092"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1914 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::Compile(UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 1914–1974

```
1916 Если (!AreStepsValid())
1918   Возвращает false
1921 Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FCompileResult, FText> CompileResult = BindingLibraryCompiler.Compile(BlueprintView->GetCompiledBindingLibraryId());
1922 Если (CompileResult.HasError())
1924   Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*FText::Format(LOCTEXT("BindingCompilationFailed", "The binding compilation failed. {1}"), CompileResult.GetError()).ToString())
1925   Возвращает false
1927 Вызывает CompileSources(CompileResult.GetValue(), Class, ViewExtension)
1928 Вызывает CompileBindings(CompileResult.GetValue(), Class, ViewExtension)
1929 Вызывает CompileEvaluateSources(CompileResult.GetValue(), Class, ViewExtension)
1930 Вызывает CompileEvents(CompileResult.GetValue(), Class, ViewExtension)
1931 Вызывает CompileConditions(CompileResult.GetValue(), Class, ViewExtension)
1932 Вызывает CompileViewExtensions(CompileResult.GetValue(), Class, ViewExtension)
1933 Вызывает SortSourceFields(CompileResult.GetValue(), Class, ViewExtension)
1936 Записывает в ViewExtension->bInitializeSourcesOnConstruct значение BlueprintView->GetSettings()->bInitializeSourcesOnConstruct
1937 Записывает в ViewExtension->bInitializeBindingsOnConstruct значение ViewExtension->bInitializeSourcesOnConstruct ? BlueprintView->GetSettings()->bInitializeBindingsOnConstruct : false
1938 Записывает в ViewExtension->bInitializeEventsOnConstruct значение BlueprintView->GetSettings()->bInitializeEventsOnConstruct
1939 Записывает в ViewExtension->bListenToViewModelCollectionChanged значение Algo::AnyOf(ViewExtension->Sources, [](const FMVVMViewClass_Source& Source){ return Source.RequireGlobalViewModelCollectionUpdate(); })
1940 Записывает в ViewExtension->bCreateViewWithoutBindings значение BlueprintView->GetSettings()->bCreateViewWithoutBindings
1943 Записывает в ViewExtension->OptionalSources значение 0
1944 Цикл — for (int32 Index = 0; Index < ViewExtension->Sources.Num(); ++Index)
1946   Объявляет — const FMVVMViewClass_Source& Source = ViewExtension->Sources[Index];
1947   Если (Source.IsOptional())
1949     Объявляет — FMVVMViewClass_SourceKey ClassSourceKey = FMVVMViewClass_SourceKey(Index);
1950     Обновляет ViewExtension->OptionalSources операцией |= с ClassSourceKey.GetBit()
1955 Объявляет — bool bResult = AreStepsValid();
1956 Если (bResult)
1958   Записывает в ViewExtension->BindingLibrary значение MoveTemp(CompileResult.GetValue().Library)
1960   Ветка препроцессора — #if UE_WITH_MVVM_DEBUGGING
1961     Если (CVarLogViewCompiledResult->GetBool())
1963       Объявляет — UMVVMViewClass::FToStringArgs ToStringArgs = UMVVMViewClass::FToStringArgs::All();
1964       Записывает в ToStringArgs.Source.bUseDisplayName значение false
1965       Записывает в ToStringArgs.Binding.bUseDisplayName значение false
1966       Записывает в ToStringArgs.Evaluate.bUseDisplayName значение false
1967       Записывает в ToStringArgs.Event.bUseDisplayName значение false
1968       Вызывает UE_LOGF(LogMVVM, Log, "%ls", *ViewExtension->ToString(ToStringArgs))
1973 Возвращает AreStepsValid()
```

<a id="sym-695093"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::Compile::__anon3132f4381002

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1939 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::Compile::__anon3132f4381002(const FMVVMViewClass_Source& Source)
```

Лямбда AST · строки 1939–1939

```
1939 Захват лямбды — []
1939 Возвращает Source.RequireGlobalViewModelCollectionUpdate()
```

<a id="sym-695094"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetGeneratedFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1977 · function

```
TArray<FName> UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetGeneratedFunctions() const
```

AST · строки 1977–1980

```
1979 Возвращает GeneratedFunctions
```

<a id="sym-695095"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1983 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 1983–2143

```
1985 Объявляет — TSharedRef<FCompilerBindingSource>* SelfSourcePtr = NeededBindingSources.FindByPredicate([](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Type == FCompilerBindingSource::EType::Self; });
1990 Объявляет — auto FindProperty = [](FMVVMConstFieldVariant Field) -> const FProperty* { if (Field.IsProperty()) { return Field.GetProperty(); } else if (Field.IsFunction() && Field.GetFunction()) { return BindingHelper::GetReturnProperty(Field.GetFunction()); } return nullptr; };
2003 Объявляет — auto FindDynamicCreatorContext = [Self = this, &FindProperty](TArray<UE::MVVM::FMVVMConstFieldVariant>& GeneratedFields, int32 Index, TSharedPtr<FCompilerBindingSource>& InOutSource) -> bool { bool bBreak = true; UE::MVVM::FMVVMConstFieldVariant NextField = GeneratedFields[Index]; if (const FObjectProperty* FieldObjectProperty = CastField<FObjectProperty>(FindProperty(NextField))) { const UClass* NextFieldObjectPtrClass = FieldObjectProperty->PropertyClass; for (const TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>& DynamicCreatorContext : Self->SourceViewModelDynamicCreatorContexts) { if (DynamicCreatorContext->ParentSource == InOutSource && DynamicCreatorContext->NotificationId.GetFieldName() == NextField.GetName() && DynamicCreatorContext->Source->AuthoritativeClass == NextFieldObjectPtrClass) { InOutSource = DynamicCreatorContext->Source; bBreak = false; break; } } } return bBreak; };
2072 Перебор — for (TSharedRef<FGeneratedWriteFieldPathContext>& GeneratedDestination : GeneratedWriteFieldPaths)
2081   Если (GeneratedDestination->GeneratedFields.Num() > 0)
2083     Объявляет — UE::MVVM::FMVVMConstFieldVariant NextField = GeneratedDestination->GeneratedFields[0];
2084     Если (const FObjectProperty* FieldObjectProperty = CastField<FObjectProperty>(FindProperty(NextField)))
2086       Объявляет — const UClass* NextFieldObjectPtrClass = FieldObjectProperty->PropertyClass;
2087       Объявляет — TSharedRef<FCompilerBindingSource>* BindingSource = NeededBindingSources.FindByPredicate( [NextField, NextFieldObjectPtrClass](TSharedRef<FCompilerBindingSource>& Other) { return Other->Name == NextField.GetName() && NextFieldObjectPtrClass == Other->AuthoritativeClass; } );
2095       Если (BindingSource)
2097         Если (GeneratedDestination->GeneratedFields.Num() > 1)
2099           Записывает в GeneratedDestination->OptionalSource значение *BindingSource
2100           Объявляет — int32 GeneratedFieldIndex = 1;
2101           Цикл — for (; GeneratedFieldIndex < GeneratedDestination->GeneratedFields.Num() - 1; ++GeneratedFieldIndex)
2103             Если (FindDynamicCreatorContext(GeneratedDestination->GeneratedFields, GeneratedFieldIndex, GeneratedDestination->OptionalSource))
2105               Выходит из ближайшего цикла или switch — break;
2108           Если (GeneratedFieldIndex == GeneratedDestination->GeneratedFields.Num() - 1)
2110             Вызывает FindDynamicCreatorContext(GeneratedDestination->GeneratedFields, GeneratedFieldIndex, GeneratedDestination->OptionalDependencySource)
2113         Иначе
2115           Записывает в GeneratedDestination->OptionalSource значение SelfSourcePtr ? *SelfSourcePtr : TSharedPtr<FCompilerBindingSource>()
2116           Записывает в GeneratedDestination->OptionalDependencySource значение *BindingSource
2124 Перебор — for (TSharedRef<FGeneratedWriteFieldPathContext>& GeneratedDestination : GeneratedWriteFieldPaths)
2126   Если (!GeneratedDestination->GeneratedFunctionName.IsNone())
2128     Объявляет — UFunction* GeneratedFunction = Class->FindFunctionByName(GeneratedDestination->GeneratedFunctionName);
2129     Если (GeneratedFunction == nullptr)
2131       Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*LOCTEXT("CantFindGeneratedBindingSetterFunction", "Internal Error. The setter function was not generated.").ToString())
2132       Записывает в bIsPreCompileStepValid значение false
2133       Переходит к следующей итерации — continue;
2136     Вызывает GeneratedDestination->GeneratedFields.Reset()
2137     Вызывает GeneratedDestination->GeneratedFields.Add(UE::MVVM::FMVVMConstFieldVariant(GeneratedFunction))
2139     Вызывает GeneratedDestination->SkeletalGeneratedFields.Reset()
2140     Вызывает GeneratedDestination->SkeletalGeneratedFields.Add(UE::MVVM::FMVVMConstFieldVariant(GeneratedFunction))
```

<a id="sym-695096"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1986 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381102(const TSharedRef<FCompilerBindingSource>& Other)
```

Лямбда AST · строки 1986–1988

```
1985 Захват лямбды — []
1987 Возвращает Other->Type == FCompilerBindingSource::EType::Self
```

<a id="sym-695097"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 1991 · function

```
const FProperty * UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381202(FMVVMConstFieldVariant Field)
```

Лямбда AST · строки 1991–2001

```
1990 Захват лямбды — []
1992 Если (Field.IsProperty())
1994   Возвращает Field.GetProperty()
1996 Иначе
1996   Если (Field.IsFunction() && Field.GetFunction())
1998     Возвращает BindingHelper::GetReturnProperty(Field.GetFunction())
2000 Возвращает nullptr
```

<a id="sym-695098"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2004 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381302(TArray<UE::MVVM::FMVVMConstFieldVariant>& GeneratedFields, int32 Index, TSharedPtr<FCompilerBindingSource>& InOutSource)
```

Лямбда AST · строки 2004–2025

```
2003 Захват лямбды — [Self = this, &FindProperty]
2005 Объявляет — bool bBreak = true;
2007 Объявляет — UE::MVVM::FMVVMConstFieldVariant NextField = GeneratedFields[Index];
2008 Если (const FObjectProperty* FieldObjectProperty = CastField<FObjectProperty>(FindProperty(NextField)))
2010   Объявляет — const UClass* NextFieldObjectPtrClass = FieldObjectProperty->PropertyClass;
2011   Перебор — for (const TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>& DynamicCreatorContext : Self->SourceViewModelDynamicCreatorContexts)
2013     Если (DynamicCreatorContext->ParentSource == InOutSource && DynamicCreatorContext->NotificationId.GetFieldName() == NextField.GetName() && DynamicCreatorContext->Source->AuthoritativeClass == NextFieldObjectPtrClass)
2017       Записывает в InOutSource значение DynamicCreatorContext->Source
2018       Записывает в bBreak значение false
2019       Выходит из ближайшего цикла или switch — break;
2024 Возвращает bBreak
```

<a id="sym-695099"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2089 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext::__anon3132f4381402(TSharedRef<FCompilerBindingSource>& Other)
```

Лямбда AST · строки 2089–2092

```
2088 Захват лямбды — [NextField, NextFieldObjectPtrClass]
2090 Возвращает Other->Name == NextField.GetName() && NextFieldObjectPtrClass == Other->AuthoritativeClass
```

<a id="sym-695100"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2146 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 2146–2440

```
2148 Объявляет — auto AlreadyExist = [Self = this](const TArray<UE::MVVM::FMVVMConstFieldVariant>& SkeletalGeneratedFields) -> TSharedPtr<FGeneratedReadFieldPathContext> { // Test if it already exist TSharedRef<FGeneratedReadFieldPathContext>* Found = Self->GeneratedReadFieldPaths.FindByPredicate([&SkeletalGeneratedFields](const TSharedRef<FGeneratedReadFieldPathContext>& Other) { return Other->SkeletalGeneratedFields == SkeletalGeneratedFields; }); return Found != nullptr ? *Found : TSharedPtr<FGeneratedReadFieldPathContext>(); };
2155 Перебор — for (TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
2157   Объявляет — const FMVVMBlueprintViewBinding& Binding = *BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex);
2159   Объявляет — auto CreateBindingSourceContext = [Self = this, Class, &ValidBinding, &Binding](const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId) -> TValueOrError<FCreateFieldsResult, void> { TValueOrError<FCreateFieldsResult, FText> FieldContextResult = Self->CreateFieldContext(Class, PropertyPath, true); if (FieldContextResult.HasError()) { Self->AddMessageForBinding(Binding , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, Self->BlueprintView.Get(), PropertyPath)) , Compiler::EMessageType::Error , PinId ); Self->bIsPreCompileStepValid = false; return MakeError(); } return MakeValue(FieldContextResult.StealValue()); };
2176   Объявляет — auto CreateFieldId = [Self = this, Class, &Binding](const FMVVMBlueprintPropertyPath& PropertyPath, TSharedPtr<FGeneratedReadFieldPathContext>& ReadFieldContext, const FMVVMBlueprintPinId& PinId) -> TValueOrError<void, void> { if (!ReadFieldContext->NotificationField.IsValid()) { TValueOrError<TSharedPtr<FCompilerNotifyFieldId>, FText> CreateFieldResult = Self->CreateNotifyFieldId(Class, ReadFieldContext); if (CreateFieldResult.HasError()) { Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CreateNotifyFieldIdFailedInvalidSelfContext", "The property path '{0}' is invalid. {1}"), PropertyPathToText(Class, Self->BlueprintView.Get(), PropertyPath), CreateFieldResult.StealError()) , Compiler::EMessageType::Error , PinId ); return MakeError(); } if (CreateFieldResult.GetValue()) { // Sanity check { // if there is a FieldId associated with the read property if (CreateFieldResult.GetValue()->Source) { EMVVMBlueprintFieldPathSource PathSource = ReadFieldContext->GeneratedFrom; bool bValidViewModel = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::ViewModel && PathSource == EMVVMBlueprintFieldPathSource::ViewModel; bool bValidWidget = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Widget && PathSource == EMVVMBlueprintFieldPathSource::Widget; bool bDynamic = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::DynamicViewmodel; bool bSelf = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Self && PathSource == EMVVMBlueprintFieldPathSource::SelfContext; bool bIsComponentOnSelf = false; if (ReadFieldContext->bIsComponent) { const UWidgetBlueprintGeneratedClass* ComponentOwningWidgetBlueprint = UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(ReadFieldContext->SkeletalGeneratedFields, Class); bIsComponentOnSelf = ComponentOwningWidgetBlueprint == Class; } bIsComponentOnSelf = bIsComponentOnSelf && CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Self && PathSource == EMVVMBlueprintFieldPathSource::Widget; if (!(bValidViewModel || bValidWidget || bDynamic || bSelf || bIsComponentOnSelf)) { Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CreateNotifyFieldIdFailedInvalidInvalidContext", "Internal error. The property path '{0}' is invalid. The context is invalid."), PropertyPathToText(Class, Self->BlueprintView.Get(), PropertyPath)) , Compiler::EMessageType::Error , PinId ); return MakeError(); } } } ReadFieldContext->NotificationField = CreateFieldResult.GetValue(); ReadFieldContext->Source = ReadFieldContext->NotificationField->Source; } } return MakeValue(); };
2229   Если (ValidBinding->Type == FCompilerBinding::EType::Assignment)
2231     Объявляет — const FMVVMBlueprintPropertyPath& BindingSourcePath = ValidBinding->Key.bIsForwardBinding ? Binding.SourcePath : Binding.DestinationPath;
2232     Объявляет — TValueOrError<FCreateFieldsResult, void> CreateSourceResult = CreateBindingSourceContext(BindingSourcePath, FMVVMBlueprintPinId());
2233     Если (CreateSourceResult.HasError())
2235       Переходит к следующей итерации — continue;
2238     Объявляет — TSharedPtr<FGeneratedReadFieldPathContext> Found = AlreadyExist(CreateSourceResult.GetValue().SkeletalGeneratedFields);
2239     Если (!Found)
2241       Записывает в Found значение MakeShared<FGeneratedReadFieldPathContext>()
2242       Записывает в Found->Source значение MoveTemp(CreateSourceResult.GetValue().OptionalSource)
2243       Записывает в Found->GeneratedFields значение MoveTemp(CreateSourceResult.GetValue().GeneratedFields)
2244       Записывает в Found->SkeletalGeneratedFields значение MoveTemp(CreateSourceResult.GetValue().SkeletalGeneratedFields)
2245       Записывает в Found->GeneratedFrom значение MoveTemp(CreateSourceResult.GetValue().GeneratedFrom)
2246       Записывает в Found->bIsComponent значение MoveTemp(CreateSourceResult.GetValue().bIsComponent)
2248       Если (CreateFieldId(BindingSourcePath, Found, FMVVMBlueprintPinId()).HasError())
2250         Записывает в bIsPreCompileStepValid значение false
2251         Переходит к следующей итерации — continue;
2254       Вызывает GeneratedReadFieldPaths.Add(Found.ToSharedRef())
2257     Вызывает Found->UsedByBindings.AddUnique(ValidBinding)
2258     Вызывает ValidBinding->ReadPaths.Add(Found.ToSharedRef())
2260   Иначе
2260     Если (ValidBinding->Type == FCompilerBinding::EType::SimpleConversionFunction || ValidBinding->Type == FCompilerBinding::EType::ComplexConversionFunction)
2263       Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(ValidBinding->Key.bIsForwardBinding);
2264       Если (ensure(ConversionFunction))
2266         Перебор — for (const FMVVMBlueprintPin& Pin : ConversionFunction->GetPins())
2268           Если (Pin.UsedPathAsValue())
2270             Объявляет — TValueOrError<FCreateFieldsResult, void> CreateSourceResult = CreateBindingSourceContext(Pin.GetPath(), Pin.GetId());
2271             Если (CreateSourceResult.HasError())
2273               Переходит к следующей итерации — continue;
2276             Объявляет — TSharedPtr<FGeneratedReadFieldPathContext> Found = AlreadyExist(CreateSourceResult.GetValue().SkeletalGeneratedFields);
2277             Если (!Found)
2279               Записывает в Found значение MakeShared<FGeneratedReadFieldPathContext>()
2280               Записывает в Found->Source значение MoveTemp(CreateSourceResult.GetValue().OptionalSource)
2281               Записывает в Found->GeneratedFields значение MoveTemp(CreateSourceResult.GetValue().GeneratedFields)
2282               Записывает в Found->SkeletalGeneratedFields значение MoveTemp(CreateSourceResult.GetValue().SkeletalGeneratedFields)
2283               Записывает в Found->GeneratedFrom значение MoveTemp(CreateSourceResult.GetValue().GeneratedFrom)
2284               Записывает в Found->bIsComponent значение MoveTemp(CreateSourceResult.GetValue().bIsComponent)
2286               Если (CreateFieldId(Pin.GetPath(), Found, Pin.GetId()).HasError())
2288                 Записывает в bIsPreCompileStepValid значение false
2289                 Переходит к следующей итерации — continue;
2292               Вызывает GeneratedReadFieldPaths.Add(Found.ToSharedRef())
2295             Вызывает Found->UsedByBindings.AddUnique(TWeakPtr<FCompilerBinding>(ValidBinding))
2296             Вызывает ValidBinding->ReadPaths.Add(Found.ToSharedRef())
2304 Перебор — for (TSharedRef<FCompilerEvent>& ValidEvent : ValidEvents)
2306   Объявляет — UMVVMBlueprintViewEvent* EventPtr = ValidEvent->Event.Get();
2307   Вызывает check(EventPtr)
2308   Перебор — for (const FMVVMBlueprintPin& Pin : EventPtr->GetPins())
2310     Если (Pin.UsedPathAsValue())
2312       Объявляет — TValueOrError<FCreateFieldsResult, FText> CreateSourceResult = CreateFieldContext(Class, Pin.GetPath(), true);
2313       Если (CreateSourceResult.HasError())
2315         Вызывает AddMessageForEvent(ValidEvent , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, BlueprintView.Get(), Pin.GetPath())) , Compiler::EMessageType::Error , Pin.GetId() )
2320         Записывает в bIsPreCompileStepValid значение false
2321         Переходит к следующей итерации — continue;
2324       Объявляет — TSharedPtr<FGeneratedReadFieldPathContext> Found = AlreadyExist(CreateSourceResult.GetValue().SkeletalGeneratedFields);
2325       Если (!Found)
2327         Записывает в Found значение MakeShared<FGeneratedReadFieldPathContext>()
2328         Записывает в Found->Source значение MoveTemp(CreateSourceResult.GetValue().OptionalSource)
2329         Записывает в Found->GeneratedFields значение MoveTemp(CreateSourceResult.GetValue().GeneratedFields)
2330         Записывает в Found->GeneratedFrom значение MoveTemp(CreateSourceResult.GetValue().GeneratedFrom)
2331         Записывает в Found->SkeletalGeneratedFields значение MoveTemp(CreateSourceResult.GetValue().SkeletalGeneratedFields)
2332         Записывает в Found->bIsComponent значение MoveTemp(CreateSourceResult.GetValue().bIsComponent)
2333         Вызывает GeneratedReadFieldPaths.Add(Found.ToSharedRef())
2336       Вызывает Found->UsedByEvents.AddUnique(ValidEvent)
2337       Вызывает ValidEvent->ReadPaths.Add(Found.ToSharedRef())
2343 Перебор — for (TSharedRef<FCompilerCondition>& ValidCondition : ValidConditions)
2345   Объявляет — UMVVMBlueprintViewCondition* ConditionPtr = ValidCondition->Condition.Get();
2346   Вызывает check(ConditionPtr)
2349   Объявляет — TValueOrError<FCreateFieldsResult, FText> CreateConditionSourceResult = CreateFieldContext(Class, ConditionPtr->GetConditionPath(), true);
2350   Если (CreateConditionSourceResult.HasError())
2352     Вызывает AddMessageForCondition(ValidCondition , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, BlueprintView.Get(), ConditionPtr->GetConditionPath())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId())
2356     Записывает в bIsPreCompileStepValid значение false
2357     Переходит к следующей итерации — continue;
2360   Объявляет — TSharedPtr<FGeneratedReadFieldPathContext> FoundReadFieldPath = AlreadyExist(CreateConditionSourceResult.GetValue().SkeletalGeneratedFields);
2361   Если (!FoundReadFieldPath)
2363     Записывает в FoundReadFieldPath значение MakeShared<FGeneratedReadFieldPathContext>()
2364     Записывает в FoundReadFieldPath->Source значение MoveTemp(CreateConditionSourceResult.GetValue().OptionalSource)
2365     Записывает в FoundReadFieldPath->GeneratedFrom значение MoveTemp(CreateConditionSourceResult.GetValue().GeneratedFrom)
2366     Записывает в FoundReadFieldPath->GeneratedFields значение MoveTemp(CreateConditionSourceResult.GetValue().GeneratedFields)
2367     Записывает в FoundReadFieldPath->SkeletalGeneratedFields значение MoveTemp(CreateConditionSourceResult.GetValue().SkeletalGeneratedFields)
2368     Записывает в FoundReadFieldPath->bIsComponent значение MoveTemp(CreateConditionSourceResult.GetValue().bIsComponent)
2370     Вызывает GeneratedReadFieldPaths.Add(FoundReadFieldPath.ToSharedRef())
2373   Если (!FoundReadFieldPath->NotificationField.IsValid())
2375     Объявляет — TValueOrError<TSharedPtr<FCompilerNotifyFieldId>, FText> CreateFieldResult = CreateNotifyFieldId(Class, FoundReadFieldPath);
2376     Если (CreateFieldResult.HasError())
2378       Вызывает AddMessageForCondition(ValidCondition , FText::Format(LOCTEXT("CreateNotifyFieldIdFailedInvalidSelfContext", "The property path '{0}' is invalid. {1}"), PropertyPathToText(Class, BlueprintView.Get(), ConditionPtr->GetConditionPath()), CreateFieldResult.StealError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
2383       Записывает в bIsPreCompileStepValid значение false
2384       Переходит к следующей итерации — continue;
2387     Если (CreateFieldResult.GetValue())
2392       Если (CreateFieldResult.GetValue()->Source)
2394         Объявляет — EMVVMBlueprintFieldPathSource PathSource = FoundReadFieldPath->GeneratedFrom;
2395         Объявляет — bool bValidViewModel = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::ViewModel && PathSource == EMVVMBlueprintFieldPathSource::ViewModel;
2396         Объявляет — bool bValidWidget = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Widget && PathSource == EMVVMBlueprintFieldPathSource::Widget;
2397         Объявляет — bool bDynamic = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::DynamicViewmodel;
2398         Объявляет — bool bSelf = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Self && PathSource == EMVVMBlueprintFieldPathSource::SelfContext;
2399         Если (!(bValidViewModel || bValidWidget || bDynamic || bSelf))
2401           Вызывает AddMessageForCondition(ValidCondition , FText::Format(LOCTEXT("CreateNotifyFieldIdFailedInvalidInvalidContext", "Internal error. The property path '{0}' is invalid. The context is invalid."), PropertyPathToText(Class, BlueprintView.Get(), ConditionPtr->GetConditionPath())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
2406           Записывает в bIsPreCompileStepValid значение false
2407           Переходит к следующей итерации — continue;
2412       Записывает в FoundReadFieldPath->NotificationField значение CreateFieldResult.GetValue()
2413       Записывает в FoundReadFieldPath->Source значение FoundReadFieldPath->NotificationField->Source
2418   Вызывает FoundReadFieldPath->UsedByConditions.AddUnique(ValidCondition)
2419   Вызывает ValidCondition->ReadPaths.Add(FoundReadFieldPath.ToSharedRef())
2421   Перебор — for (const FMVVMBlueprintPin& Pin : ConditionPtr->GetPins())
2423     Если (Pin.UsedPathAsValue())
2425       Объявляет — TValueOrError<FCreateFieldsResult, FText> CreateSourceResult = CreateFieldContext(Class, Pin.GetPath(), true);
2426       Если (CreateSourceResult.HasError())
2428         Вызывает AddMessageForCondition(ValidCondition , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, BlueprintView.Get(), Pin.GetPath())) , Compiler::EMessageType::Error , Pin.GetId() )
2433         Записывает в bIsPreCompileStepValid значение false
2434         Переходит к следующей итерации — continue;
```

<a id="sym-695101"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2149 · function

```
TSharedPtr<FGeneratedReadFieldPathContext> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381502(const TArray<UE::MVVM::FMVVMConstFieldVariant>& SkeletalGeneratedFields)
```

Лямбда AST · строки 2149–2153

```
2148 Захват лямбды — [Self = this]
2151 Объявляет — TSharedRef<FGeneratedReadFieldPathContext>* Found = Self->GeneratedReadFieldPaths.FindByPredicate([&SkeletalGeneratedFields](const TSharedRef<FGeneratedReadFieldPathContext>& Other) { return Other->SkeletalGeneratedFields == SkeletalGeneratedFields; });
2152 Возвращает Found != nullptr ? *Found : TSharedPtr<FGeneratedReadFieldPathContext>()
```

<a id="sym-695102"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381502::__anon3132f4381602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2151 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381502::__anon3132f4381602(const TSharedRef<FGeneratedReadFieldPathContext>& Other)
```

Лямбда AST · строки 2151–2151

```
2151 Захват лямбды — [&SkeletalGeneratedFields]
2151 Возвращает Other->SkeletalGeneratedFields == SkeletalGeneratedFields
```

<a id="sym-695103"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2160 · function

```
TValueOrError<FCreateFieldsResult,void> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381702(const FMVVMBlueprintPropertyPath& PropertyPath, const FMVVMBlueprintPinId& PinId)
```

Лямбда AST · строки 2160–2174

```
2159 Захват лямбды — [Self = this, Class, &ValidBinding, &Binding]
2161 Объявляет — TValueOrError<FCreateFieldsResult, FText> FieldContextResult = Self->CreateFieldContext(Class, PropertyPath, true);
2162 Если (FieldContextResult.HasError())
2164   Вызывает Self->AddMessageForBinding(Binding , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, Self->BlueprintView.Get(), PropertyPath)) , Compiler::EMessageType::Error , PinId )
2169   Записывает в Self->bIsPreCompileStepValid значение false
2170   Возвращает MakeError()
2173 Возвращает MakeValue(FieldContextResult.StealValue())
```

<a id="sym-695104"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2177 · function

```
TValueOrError<void,void> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts::__anon3132f4381802(const FMVVMBlueprintPropertyPath& PropertyPath, TSharedPtr<FGeneratedReadFieldPathContext>& ReadFieldContext, const FMVVMBlueprintPinId& PinId)
```

Лямбда AST · строки 2177–2227

```
2176 Захват лямбды — [Self = this, Class, &Binding]
2178 Если (!ReadFieldContext->NotificationField.IsValid())
2180   Объявляет — TValueOrError<TSharedPtr<FCompilerNotifyFieldId>, FText> CreateFieldResult = Self->CreateNotifyFieldId(Class, ReadFieldContext);
2181   Если (CreateFieldResult.HasError())
2183     Вызывает Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CreateNotifyFieldIdFailedInvalidSelfContext", "The property path '{0}' is invalid. {1}"), PropertyPathToText(Class, Self->BlueprintView.Get(), PropertyPath), CreateFieldResult.StealError()) , Compiler::EMessageType::Error , PinId )
2188     Возвращает MakeError()
2191   Если (CreateFieldResult.GetValue())
2196     Если (CreateFieldResult.GetValue()->Source)
2198       Объявляет — EMVVMBlueprintFieldPathSource PathSource = ReadFieldContext->GeneratedFrom;
2199       Объявляет — bool bValidViewModel = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::ViewModel && PathSource == EMVVMBlueprintFieldPathSource::ViewModel;
2200       Объявляет — bool bValidWidget = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Widget && PathSource == EMVVMBlueprintFieldPathSource::Widget;
2201       Объявляет — bool bDynamic = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::DynamicViewmodel;
2202       Объявляет — bool bSelf = CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Self && PathSource == EMVVMBlueprintFieldPathSource::SelfContext;
2203       Объявляет — bool bIsComponentOnSelf = false;
2204       Если (ReadFieldContext->bIsComponent)
2206         Объявляет — const UWidgetBlueprintGeneratedClass* ComponentOwningWidgetBlueprint = UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(ReadFieldContext->SkeletalGeneratedFields, Class);
2207         Записывает в bIsComponentOnSelf значение ComponentOwningWidgetBlueprint == Class
2209       Записывает в bIsComponentOnSelf значение bIsComponentOnSelf && CreateFieldResult.GetValue()->Source->Type == FCompilerBindingSource::EType::Self && PathSource == EMVVMBlueprintFieldPathSource::Widget
2210       Если (!(bValidViewModel || bValidWidget || bDynamic || bSelf || bIsComponentOnSelf))
2212         Вызывает Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CreateNotifyFieldIdFailedInvalidInvalidContext", "Internal error. The property path '{0}' is invalid. The context is invalid."), PropertyPathToText(Class, Self->BlueprintView.Get(), PropertyPath)) , Compiler::EMessageType::Error , PinId )
2217         Возвращает MakeError()
2222     Записывает в ReadFieldContext->NotificationField значение CreateFieldResult.GetValue()
2223     Записывает в ReadFieldContext->Source значение ReadFieldContext->NotificationField->Source
2226 Возвращает MakeValue()
```

<a id="sym-695105"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateCreatorContentFromBindingSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2443 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateCreatorContentFromBindingSource(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 2443–2466

```
2446 Перебор — for (const TSharedRef<FCompilerBindingSource>& Source : NeededBindingSources)
2449   Объявляет — const bool bSourceIsViewModel = (Source->Type == FCompilerBindingSource::EType::ViewModel || Source->Type == FCompilerBindingSource::EType::DynamicViewmodel);
2450   Объявляет — const FCompilerViewModelCreatorContext* FoundSourceCreator = ViewModelCreatorContexts.FindByPredicate([Source](const FCompilerViewModelCreatorContext& Other) { return Other.Source == Source; });
2451   Если (bSourceIsViewModel && FoundSourceCreator == nullptr)
2453     Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*LOCTEXT("ViewmodelSourceNotAdded", "Internal error. A viewmodel was not added to the compiled list.").ToString())
2454     Записывает в bIsPreCompileStepValid значение false
2458   Объявляет — const bool bSourceIsWidget = Source->Type == FCompilerBindingSource::EType::Widget || Source->Type == FCompilerBindingSource::EType::Self;
2459   Если (bSourceIsWidget)
2461     Объявляет — FCompilerWidgetCreatorContext& CompiledSourceCreator = WidgetCreatorContexts.AddDefaulted_GetRef();
2462     Записывает в CompiledSourceCreator.Source значение Source
2463     Записывает в CompiledSourceCreator.bSelfReference значение Source->Type == FCompilerBindingSource::EType::Self
```

<a id="sym-695106"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateCreatorContentFromBindingSource::__anon3132f4381902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2450 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateCreatorContentFromBindingSource::__anon3132f4381902(const FCompilerViewModelCreatorContext& Other)
```

Лямбда AST · строки 2450–2450

```
2450 Захват лямбды — [Source]
2450 Возвращает Other.Source == Source
```

<a id="sym-695107"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixCompilerBindingSelfSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2469 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixCompilerBindingSelfSource(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 2469–2488

```
2471 Объявляет — int32 Counter = 0;
2472 Перебор — for (TSharedRef<FCompilerBindingSource>& Source : NeededBindingSources)
2474   Если (Source->Type == FCompilerBindingSource::EType::Self)
2476     Вызывает ensure(Source->AuthoritativeClass == nullptr)
2477     Записывает в Source->AuthoritativeClass значение Class
2478     Операция — ++Counter
2482 Если (Counter > 1)
2484   Вызывает AddMessage(LOCTEXT("MoreThanSeldContext", "Internal error. There is more than self context.") , Compiler::EMessageType::Warning )
```

<a id="sym-695108"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddWarningForPropertyWithMVVMAndLegacyBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2491 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddWarningForPropertyWithMVVMAndLegacyBinding(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 2491–2530

```
2493 Объявляет — const TArray<FDelegateRuntimeBinding>& LegacyBindings = Class->Bindings;
2494 Перебор — for (const TSharedRef<FGeneratedWriteFieldPathContext>& WriteFieldPath : GeneratedWriteFieldPaths)
2496   Объявляет — FName MVVMObjectName;
2497   Объявляет — FName MVVMFieldName;
2498   Если (WriteFieldPath->GeneratedFrom == EMVVMBlueprintFieldPathSource::SelfContext)
2500     Записывает в MVVMObjectName значение Class->ClassGeneratedBy ? Class->ClassGeneratedBy->GetFName() : FName()
2501     Записывает в MVVMFieldName значение WriteFieldPath->SkeletalGeneratedFields.Num() > 0 ? WriteFieldPath->SkeletalGeneratedFields[0].GetName() : FName()
2504   Цикл — for (int32 Index = 0; Index < WriteFieldPath->SkeletalGeneratedFields.Num(); ++Index)
2506     Объявляет — const UE::MVVM::FMVVMConstFieldVariant& Field = WriteFieldPath->SkeletalGeneratedFields[Index];
2507     Объявляет — const FObjectPropertyBase* ObjectProperty = Field.IsProperty() ? CastField<const FObjectPropertyBase>(Field.GetProperty()) : nullptr;
2508     Если (ObjectProperty && ObjectProperty->PropertyClass->IsChildOf(UWidget::StaticClass()))
2510       Записывает в MVVMObjectName значение ObjectProperty->GetFName()
2511       Записывает в MVVMFieldName значение WriteFieldPath->SkeletalGeneratedFields.IsValidIndex(Index+1) ? WriteFieldPath->SkeletalGeneratedFields[Index+1].GetName() : FName()
2515   Перебор — for (const FDelegateRuntimeBinding& LegacyBinding : LegacyBindings)
2517     Если (LegacyBinding.ObjectName == MVVMObjectName && LegacyBinding.PropertyName == MVVMFieldName)
2519       Если (WriteFieldPath->UsedByBindings.Num())
2521         Вызывает AddMessages(WriteFieldPath->UsedByBindings , TArrayView<TWeakPtr<FCompilerEvent>>() , LOCTEXT("BindingConflictWithLegacy", "The binding is set on a property with legacy binding.") , Compiler::EMessageType::Warning )
```

<a id="sym-695109"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewModelCreatorContexts

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2533 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewModelCreatorContexts(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 2533–2710

```
2535 Перебор — for (FCompilerViewModelCreatorContext& SourceCreatorContext : ViewModelCreatorContexts)
2537   Объявляет — const FMVVMBlueprintViewModelContext& ViewModelContext = SourceCreatorContext.ViewModelContext;
2538   Вызывает checkf(ViewModelContext.GetViewModelClass(), TEXT("The viewmodel class is invalid. It was checked in CreateSourceList"))
2540   Если (ViewModelContext.GetViewModelClass()->HasAllClassFlags(CLASS_Deprecated))
2542     Вызывает AddMessageForViewModel(ViewModelContext , FText::Format(LOCTEXT("ViewModelTypeDeprecated", "Viewmodel class '{0}' is deprecated and should not be used. Please update it in the View Models panel."), ViewModelContext.GetViewModelClass()->GetDisplayNameText()) , Compiler::EMessageType::Warning )
2548   Если (!ViewModelContext.GetViewModelClass()->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
2550     Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewmodelInvalidInterface", "The class doesn't implement the interface NotifyFieldValueChanged.") , Compiler::EMessageType::Error )
2554     Записывает в bIsPreCompileStepValid значение false
2555     Переходит к следующей итерации — continue;
2559   Если (SourceCreatorContext.DynamicContext == nullptr)
2561     Если (!GetAllowedContextCreationType(ViewModelContext.GetViewModelClass()).Contains(ViewModelContext.CreationType))
2563       Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewModelContextCreationTypeInvalid", "It has an invalidate creation type. You can change it in the View Models panel.") , Compiler::EMessageType::Error )
2567       Записывает в bIsPreCompileStepValid значение false
2568       Переходит к следующей итерации — continue;
2572   Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Manual || ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Context)
2575   Иначе
2575     Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::CreateInstance)
2577       Если (ViewModelContext.GetViewModelClass()->HasAllClassFlags(CLASS_Abstract))
2579         Вызывает AddMessageForViewModel(ViewModelContext , FText::Format(LOCTEXT("ViewModelTypeAbstract", "Viewmodel class '{0}' is abstract and can't be created. You can change it in the View Models panel."), ViewModelContext.GetViewModelClass()->GetDisplayNameText()) , Compiler::EMessageType::Error )
2583         Записывает в bIsPreCompileStepValid значение false
2584         Переходит к следующей итерации — continue;
2587       Объявляет — UObject* CDOInstance = Class->GetDefaultObject(true);
2590       Если (ViewModelContext.bExposeInstanceInEditor)
2592         Объявляет — FObjectPropertyBase* ViewModelProperty = FindFProperty<FObjectPropertyBase>(Class, ViewModelContext.GetViewModelName());
2593         Если (!ViewModelProperty->GetObjectPropertyValue_InContainer(CDOInstance))
2595           Объявляет — UObject* StaticInstance = NewObject<UObject>(CDOInstance, ViewModelContext.GetViewModelClass(), NAME_None, RF_Transactional | RF_Public);
2596           Вызывает BlueprintView->GetOuterUMVVMWidgetBlueprintExtension_View()->TemporaryViewModelInstances.Add(ViewModelContext.GetViewModelId(), StaticInstance)
2597           Если (ensure(StaticInstance->GetClass()->IsChildOf(ViewModelProperty->PropertyClass)))
2599             Вызывает ViewModelProperty->SetObjectPropertyValue_InContainer(CDOInstance, StaticInstance)
2603         Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> ReadFieldPathResult = AddObjectFieldPath(BindingLibraryCompiler, Class, ViewModelContext.GetViewModelName().ToString(), ViewModelContext.GetViewModelClass());
2604         Если (ReadFieldPathResult.HasError())
2606           Вызывает AddMessageForViewModel(ViewModelContext , ReadFieldPathResult.GetError() , Compiler::EMessageType::Error )
2610           Записывает в bIsPreCompileStepValid значение false
2611           Переходит к следующей итерации — continue;
2614         Записывает в SourceCreatorContext.ReadPropertyPathHandle значение ReadFieldPathResult.StealValue()
2616       Иначе
2618         Объявляет — FObjectPropertyBase* ViewModelProperty = FindFProperty<FObjectPropertyBase>(Class, ViewModelContext.GetViewModelName());
2619         Вызывает ViewModelProperty->SetObjectPropertyValue_InContainer(CDOInstance, nullptr)
2622     Иначе
2622       Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::PropertyPath)
2624         Если (ViewModelContext.ViewModelPropertyPath.IsEmpty())
2626           Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewModelInvalidGetter", "Viewmodel has an invalid Getter. You can select a new one in the View Models panel.") , Compiler::EMessageType::Error )
2630           Записывает в bIsPreCompileStepValid значение true
2631           Переходит к следующей итерации — continue;
2634         Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> ReadFieldPathResult = AddObjectFieldPath(BindingLibraryCompiler, Class, ViewModelContext.ViewModelPropertyPath, ViewModelContext.GetViewModelClass());
2635         Если (ReadFieldPathResult.HasError())
2637           Вызывает AddMessageForViewModel(ViewModelContext , ReadFieldPathResult.GetError() , Compiler::EMessageType::Error )
2641           Записывает в bIsPreCompileStepValid значение false
2642           Переходит к следующей итерации — continue;
2645         Записывает в SourceCreatorContext.ReadPropertyPathHandle значение ReadFieldPathResult.StealValue()
2647       Иначе
2647         Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection)
2649           Если (ViewModelContext.GlobalViewModelIdentifier.IsNone())
2651             Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewmodelInvalidGlobalIdentifier", "Viewmodel doesn't have a valid Global identifier. You can specify a new one in the Viewmodels panel.") , Compiler::EMessageType::Error )
2655             Записывает в bIsPreCompileStepValid значение false
2656             Переходит к следующей итерации — continue;
2659         Иначе
2659           Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver)
2661             Если (!ViewModelContext.Resolver)
2663               Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewmodelInvalidResolver", "Viewmodel doesn't have a valid Resolver. You can specify a new one in the Viewmodels panel.") , Compiler::EMessageType::Error )
2667               Записывает в bIsPreCompileStepValid значение false
2668               Переходит к следующей итерации — continue;
2671           Иначе
2673             Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewmodelInvalidCreationType", "Viewmodel doesn't have a valid creation type. You can select one in the Viewmodels panel.") , Compiler::EMessageType::Error )
2677             Записывает в bIsPreCompileStepValid значение false
2678             Переходит к следующей итерации — continue;
2682 Перебор — for (FCompilerWidgetCreatorContext& WidgetCreator : WidgetCreatorContexts)
2684   Если (!WidgetCreator.Source->AuthoritativeClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
2686     Вызывает AddMessage(FText::Format(LOCTEXT("WidgetInvalidInterface", "The widget {0} class doesn't implement the interface NotifyFieldValueChanged."), FText::FromName(WidgetCreator.Source->Name)) , Compiler::EMessageType::Error )
2689     Записывает в bIsPreCompileStepValid значение false
2690     Переходит к следующей итерации — continue;
2693   Если (!WidgetCreator.bSelfReference)
2695     Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> ReadFieldPathResult = AddObjectFieldPath(BindingLibraryCompiler, Class, WidgetCreator.Source->Name.ToString(), WidgetCreator.Source->AuthoritativeClass);
2696     Если (ReadFieldPathResult.HasError())
2698       Вызывает AddMessage(FText::Format(LOCTEXT("WidgetAddObjectFieldPathFailFormat", "The widget {0} creator failed. {1}") , FText::FromName(WidgetCreator.Source->Name) , ReadFieldPathResult.GetError() ) , Compiler::EMessageType::Error )
2704       Записывает в bIsPreCompileStepValid значение false
2705       Переходит к следующей итерации — continue;
2707     Записывает в WidgetCreator.ReadPropertyPathHandle значение ReadFieldPathResult.StealValue()
```

<a id="sym-695110"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2713 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 2713–3011

```
2715 Операция — struct FSortData { FSortData() = default; TSharedPtr<FCompilerBindingSource> Source; TArray<FName, TInlineAllocator<8>> Errors; int32 SortIndex = -1; bool bCalculating = false; int32 CalculateSortIndex(FName RequestedBy, TMap<FName, FSortData>& Map) { if (SortIndex < 0) { if (bCalculating) { SortIndex = 0; Errors.Add(RequestedBy); } else { bCalculating = true; if (Source->Dependencies.Num() == 0) { SortIndex = 0; } else { for (TWeakPtr<FCompilerBindingSource> WeakDependency : Source->Dependencies) { TSharedPtr<FCompilerBindingSource> Dependency = WeakDependency.Pin(); if (ensure(Dependency)) { SortIndex = FMath::Max(Map[Dependency->Name].CalculateSortIndex(Source->Name, Map) + 1, SortIndex); } } } bCalculating = false; } } return SortIndex; } }
2757 Объявляет — TMap<FName, FSortData> SortDatas;
2758 Вызывает SortDatas.Reserve(ViewModelCreatorContexts.Num() + WidgetCreatorContexts.Num())
2759 Объявляет — TArray<FMVVMViewClass_Source> UnsortedSourceCreators;
2760 Вызывает UnsortedSourceCreators.Reserve(ViewModelCreatorContexts.Num() + WidgetCreatorContexts.Num())
2762 Перебор — for (FCompilerViewModelCreatorContext& SourceCreatorContext : ViewModelCreatorContexts)
2764   Объявляет — const FMVVMBlueprintViewModelContext& ViewModelContext = SourceCreatorContext.ViewModelContext;
2765   Объявляет — FMVVMViewClass_Source CompiledSourceCreator;
2767   Вызывает ensure(ViewModelContext.GetViewModelClass() && ViewModelContext.GetViewModelClass()->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
2768   Записывает в CompiledSourceCreator.ExpectedSourceType значение ViewModelContext.GetViewModelClass()
2769   Записывает в CompiledSourceCreator.PropertyName значение ViewModelContext.GetViewModelName()
2771   Объявляет — bool bCanBeSet = ViewModelContext.bCreateSetterFunction;
2772   Объявляет — bool bCanBeEvaluated = SourceCreatorContext.DynamicContext.IsValid();
2773   Объявляет — bool bIsOptional = SourceCreatorContext.Source->bIsOptional;
2774   Объявляет — bool bCreateInstance = false;
2775   Объявляет — bool bIsUserWidgetProperty = !SourceCreatorContext.DynamicContext.IsValid();
2776   Объявляет — bool bExposeInstanceInEditor = false;
2777   Объявляет — bool bGlobalViewModelCollectionUpdate = false;
2778   Объявляет — bool bAlwaysExecuteBindingsOnSetSource = GetDefault<UMVVMDeveloperProjectSettings>()->bForceExecuteBindingsOnSetSource;
2779   Объявляет — bool bParentContextReference = false;
2781   Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Manual)
2783     Записывает в bCanBeSet значение true
2784     Вызывает ensure(bIsOptional == true)
2786   Иначе
2786     Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::CreateInstance)
2788       Записывает в bCreateInstance значение true
2789       Записывает в bExposeInstanceInEditor значение ViewModelContext.bExposeInstanceInEditor
2791       Если (bExposeInstanceInEditor)
2793         Объявляет — const FMVVMVCompiledFieldPath* CompiledFieldPath = CompileResult.FieldPaths.Find(SourceCreatorContext.ReadPropertyPathHandle);
2794         Если (CompiledFieldPath == nullptr)
2796           Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewModelInvalidInstanceNotFound", "The path for the created viewmodel instance was not found.") , Compiler::EMessageType::Error )
2800           Записывает в bIsCompileStepValid значение false
2801           Переходит к следующей итерации — continue;
2804         Записывает в CompiledSourceCreator.FieldPath значение *CompiledFieldPath
2806       Вызывает ensure(bIsOptional == false)
2808     Иначе
2808       Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::PropertyPath)
2810         Объявляет — const FMVVMVCompiledFieldPath* CompiledFieldPath = CompileResult.FieldPaths.Find(SourceCreatorContext.ReadPropertyPathHandle);
2811         Если (CompiledFieldPath == nullptr)
2813           Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewModelInvalidInitializationBindingNotGenerated", "The viewmodel initialization binding was not generated.") , Compiler::EMessageType::Error )
2817           Записывает в bIsCompileStepValid значение false
2818           Переходит к следующей итерации — continue;
2821         Записывает в CompiledSourceCreator.FieldPath значение *CompiledFieldPath
2822         Вызывает ensure(bIsOptional == ViewModelContext.bOptional)
2824       Иначе
2824         Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::GlobalViewModelCollection)
2826           Вызывает ensure(!ViewModelContext.GlobalViewModelIdentifier.IsNone())
2828           Объявляет — FMVVMViewModelContext GlobalViewModelInstance;
2829           Записывает в GlobalViewModelInstance.ContextClass значение ViewModelContext.GetViewModelClass()
2830           Записывает в GlobalViewModelInstance.ContextName значение ViewModelContext.GlobalViewModelIdentifier
2831           Если (!GlobalViewModelInstance.IsValid())
2833             Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewmodelGlobalContextIdentifier", "The context for viewmodel could not be created. Change the identifier.") , Compiler::EMessageType::Warning )
2839           Записывает в CompiledSourceCreator.GlobalViewModelInstance значение MoveTemp(GlobalViewModelInstance)
2840           Записывает в bGlobalViewModelCollectionUpdate значение ViewModelContext.bGlobalViewModelCollectionUpdate
2841           Вызывает ensure(bIsOptional == ViewModelContext.bOptional)
2843         Иначе
2843           Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Resolver)
2845             Объявляет — UMVVMViewModelContextResolver* Resolver = DuplicateObject(ViewModelContext.Resolver.Get(), ViewExtension);
2846             Если (!Resolver)
2848               Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewmodelFailedResolverDuplicate", "Internal error. The resolver could not be dupliated.") , Compiler::EMessageType::Error )
2852               Записывает в bIsCompileStepValid значение false
2853               Переходит к следующей итерации — continue;
2856             Записывает в CompiledSourceCreator.Resolver значение Resolver
2857             Вызывает ensure(bIsOptional == ViewModelContext.bOptional)
2859           Иначе
2859             Если (ViewModelContext.CreationType == EMVVMBlueprintViewModelContextCreationType::Context)
2861               Вызывает ensure(bCanBeSet == false)
2862               Вызывает ensure(bIsOptional == true)
2863               Записывает в bParentContextReference значение true
2865             Иначе
2867               Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewModelWithoutValidCreationType", "The viewmodel doesn't have a valid creation type.") , Compiler::EMessageType::Error )
2871               Записывает в bIsCompileStepValid значение false
2872               Переходит к следующей итерации — continue;
2875   Если (SourceCreatorContext.DynamicContext)
2877     Если (!SourceCreatorContext.DynamicContext->ParentSource)
2879       Вызывает AddMessageForViewModel(ViewModelContext , LOCTEXT("ViewModelWithoutValidDyanmicParentSource", "The viewmodel doesn't have a valid parent source.") , Compiler::EMessageType::Error )
2883       Записывает в bIsCompileStepValid значение false
2884       Переходит к следующей итерации — continue;
2888   Если (ViewModelContext.bOverrideForceExecuteBindingsOnSetSource)
2890     Записывает в bAlwaysExecuteBindingsOnSetSource значение ViewModelContext.bForceExecuteBindingsOnSetSource
2892   Записывает в bAlwaysExecuteBindingsOnSetSource значение bCanBeSet && bAlwaysExecuteBindingsOnSetSource
2894   Записывает в CompiledSourceCreator.Flags значение 0
2895   Обновляет CompiledSourceCreator.Flags операцией |= с bCreateInstance ? (uint16)FMVVMViewClass_Source::EFlags::TypeCreateInstance : 0
2896   Обновляет CompiledSourceCreator.Flags операцией |= с bIsUserWidgetProperty ? (uint16)FMVVMViewClass_Source::EFlags::IsUserWidgetProperty : 0
2897   Обновляет CompiledSourceCreator.Flags операцией |= с bIsUserWidgetProperty ? (uint16)FMVVMViewClass_Source::EFlags::SetUserWidgetProperty : 0
2898   Обновляет CompiledSourceCreator.Flags операцией |= с bIsOptional ? (uint16)FMVVMViewClass_Source::EFlags::IsOptional : 0
2899   Обновляет CompiledSourceCreator.Flags операцией |= с bCanBeSet ? (uint16)FMVVMViewClass_Source::EFlags::CanBeSet : 0
2900   Обновляет CompiledSourceCreator.Flags операцией |= с bCanBeEvaluated || bGlobalViewModelCollectionUpdate ? (uint16)FMVVMViewClass_Source::EFlags::CanBeEvaluated : 0
2901   Обновляет CompiledSourceCreator.Flags операцией |= с (uint16)FMVVMViewClass_Source::EFlags::IsViewModel
2902   Обновляет CompiledSourceCreator.Flags операцией |= с bExposeInstanceInEditor ? (uint16)FMVVMViewClass_Source::EFlags::IsViewModelInstanceExposed : 0
2903   Обновляет CompiledSourceCreator.Flags операцией |= с bGlobalViewModelCollectionUpdate ? (uint16)FMVVMViewClass_Source::EFlags::GlobalViewModelCollectionUpdate : 0
2904   Обновляет CompiledSourceCreator.Flags операцией |= с bAlwaysExecuteBindingsOnSetSource ? (uint16)FMVVMViewClass_Source::EFlags::AlwaysExecuteBindingsOnSetSource : 0
2905   Обновляет CompiledSourceCreator.Flags операцией |= с bParentContextReference ? (uint16)FMVVMViewClass_Source::EFlags::ParentContextReference : 0
2908   Объявляет — FSortData SortData;
2909   Записывает в SortData.Source значение SourceCreatorContext.Source.ToSharedRef()
2910   Вызывает SortDatas.Add(CompiledSourceCreator.GetName(), SortData)
2912   Вызывает ensure(SortData.Source->Name == CompiledSourceCreator.GetName())
2915   Вызывает UnsortedSourceCreators.Add(MoveTemp(CompiledSourceCreator))
2919 Перебор — for (FCompilerWidgetCreatorContext& WidgetCreator : WidgetCreatorContexts)
2921   Объявляет — FMVVMViewClass_Source CompiledSourceCreator;
2922   Вызывает ensure(WidgetCreator.Source->AuthoritativeClass && WidgetCreator.Source->AuthoritativeClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
2923   Записывает в CompiledSourceCreator.ExpectedSourceType значение const_cast<UClass*>(WidgetCreator.Source->AuthoritativeClass)
2924   Записывает в CompiledSourceCreator.PropertyName значение WidgetCreator.Source->Name
2925   Записывает в CompiledSourceCreator.Flags значение 0
2926   Обновляет CompiledSourceCreator.Flags операцией |= с WidgetCreator.bSelfReference ? (uint16)FMVVMViewClass_Source::EFlags::SelfReference : 0
2928   Если (!WidgetCreator.bSelfReference)
2930     Объявляет — const FMVVMVCompiledFieldPath* CompiledFieldPath = CompileResult.FieldPaths.Find(WidgetCreator.ReadPropertyPathHandle);
2931     Если (CompiledFieldPath == nullptr)
2933       Вызывает AddMessage(FText::Format(LOCTEXT("WidgetInvalidInitializationBindingNotGenerated", "The widget {0} initialization binding was not generated."), FText::FromName(WidgetCreator.Source->Name)) , Compiler::EMessageType::Error )
2936       Записывает в bIsCompileStepValid значение false
2937       Переходит к следующей итерации — continue;
2939     Записывает в CompiledSourceCreator.FieldPath значение *CompiledFieldPath
2943   Объявляет — FSortData SortData;
2944   Записывает в SortData.Source значение WidgetCreator.Source
2945   Вызывает SortDatas.Add(CompiledSourceCreator.GetName(), SortData)
2948   Вызывает UnsortedSourceCreators.Add(MoveTemp(CompiledSourceCreator))
2954 Перебор — for (const TSharedRef<FCompilerBindingSource>& BindingSource : NeededBindingSources)
2956   Объявляет — const FMVVMViewClass_Source* FoundClassSource = UnsortedSourceCreators.FindByPredicate([ToFindName = BindingSource->Name](const FMVVMViewClass_Source& Other){ return Other.GetName() == ToFindName; });
2957   Если (FoundClassSource == nullptr)
2959     Вызывает AddMessage(FText::Format(LOCTEXT("CompileSources_MissingSources", "Internal error. The source {0} was not compiled."), FText::FromName(BindingSource->Name)) , Compiler::EMessageType::Warning )
2965 Вызывает ensure(SortDatas.Num() == UnsortedSourceCreators.Num())
2969 Если (UnsortedSourceCreators.Num() > 1)
2972   Перебор — for (auto& SortDataPair : SortDatas)
2974     Вызывает SortDataPair.Value.CalculateSortIndex(SortDataPair.Key, SortDatas)
2978   Перебор — for (const auto& SortDataPair : SortDatas)
2980     Перебор — for (FName OtherSource : SortDataPair.Value.Errors)
2982       Вызывает AddMessage( FText::Format(LOCTEXT("CompileSources_Dependencies", "The source {0} circularly depends on the source {1}"), FText::FromName(SortDataPair.Key), FText::FromName(OtherSource)) , Compiler::EMessageType::Info )
2990   Вызывает UnsortedSourceCreators.Sort([&SortDatas](const FMVVMViewClass_Source& A, const FMVVMViewClass_Source& B) { int32 ASortIndex = SortDatas[A.GetName()].SortIndex; int32 BSortIndex = SortDatas[B.GetName()].SortIndex; if (ASortIndex == BSortIndex) { return A.GetName().LexicalLess(B.GetName()); } return ASortIndex < BSortIndex; })
3003 Записывает в ViewExtension->Sources значение MoveTemp(UnsortedSourceCreators)
3005 Если (ViewExtension->Sources.Num() > 64)
3009   Вызывает AddMessage(LOCTEXT("TooManySources", "There is too many sources for the view. Try spliting your widget into other widgets."), Compiler::EMessageType::Error)
```

<a id="sym-695111"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::FSortData::FSortData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2717 · prototype

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::FSortData::FSortData()
```

Явное объявление · строки 2717–2717

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695112"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::FSortData::CalculateSortIndex

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2723 · function

```
int32 UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::FSortData::CalculateSortIndex(FName RequestedBy,TMap<FName,FSortData> & Map)
```

AST · строки 2723–2754

```
2725 Если (SortIndex < 0)
2727   Если (bCalculating)
2729     Записывает в SortIndex значение 0
2730     Вызывает Errors.Add(RequestedBy)
2732   Иначе
2734     Записывает в bCalculating значение true
2735     Если (Source->Dependencies.Num() == 0)
2737       Записывает в SortIndex значение 0
2739     Иначе
2741       Перебор — for (TWeakPtr<FCompilerBindingSource> WeakDependency : Source->Dependencies)
2743         Объявляет — TSharedPtr<FCompilerBindingSource> Dependency = WeakDependency.Pin();
2744         Если (ensure(Dependency))
2746           Записывает в SortIndex значение FMath::Max(Map[Dependency->Name].CalculateSortIndex(Source->Name, Map) + 1, SortIndex)
2750     Записывает в bCalculating значение false
2753 Возвращает SortIndex
```

<a id="sym-695113"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::__anon3132f4381a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2956 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::__anon3132f4381a02(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 2956–2956

```
2956 Захват лямбды — [ToFindName = BindingSource->Name]
2956 Возвращает Other.GetName() == ToFindName
```

<a id="sym-695114"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::__anon3132f4381b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 2991 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources::__anon3132f4381b02(const FMVVMViewClass_Source& A, const FMVVMViewClass_Source& B)
```

Лямбда AST · строки 2991–2999

```
2990 Захват лямбды — [&SortDatas]
2992 Объявляет — int32 ASortIndex = SortDatas[A.GetName()].SortIndex;
2993 Объявляет — int32 BSortIndex = SortDatas[B.GetName()].SortIndex;
2994 Если (ASortIndex == BSortIndex)
2996   Возвращает A.GetName().LexicalLess(B.GetName())
2998 Возвращает ASortIndex < BSortIndex
```

<a id="sym-695115"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3014 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 3014–3329

```
3016 Объявляет — auto TestExecutionMode = [Self = this](const FMVVMBlueprintViewBinding& Binding) -> bool { if (Binding.bOverrideExecutionMode) { if (!GetDefault<UMVVMDeveloperProjectSettings>()->IsExecutionModeAllowed(Binding.OverrideExecutionMode)) { Self->AddMessageForBinding(Binding , LOCTEXT("NotAllowedExecutionMode", "The binding has a restricted execution mode.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } } return true; };
3033 Объявляет — auto AddFieldIds = [Self = this, Class](FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding) -> bool { // Add FieldId bool bHasFieldId = false; if (!ValidBinding.bIsOneTimeBinding) { for (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath : ValidBinding.ReadPaths) { if (ReadPath->NotificationField) { if (ReadPath->NotificationField->LibraryCompilerHandle.IsValid()) { bHasFieldId = true; } else if (ReadPath->NotificationField->Source) // it is maybe OneTIme { const UClass* SourceContextClass = ReadPath->NotificationField->Source->AuthoritativeClass; TValueOrError<FCompiledBindingLibraryCompiler::FFieldIdHandle, FText> FieldIdResult = Self->BindingLibraryCompiler.AddFieldId(SourceContextClass, ReadPath->NotificationField->NotificationId.GetFieldName()); if (FieldIdResult.HasError() || !FieldIdResult.GetValue().IsValid()) { Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CouldNotCreateFieldId", "Could not create Field. {0}"), FieldIdResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } ReadPath->NotificationField->LibraryCompilerHandle = FieldIdResult.StealValue(); bHasFieldId = ReadPath->NotificationField->LibraryCompilerHandle.IsValid(); } } } } // Test correct numbers of FieldIds bool bRequiresValidFieldId = !ValidBinding.bIsOneTimeBinding; if (bRequiresValidFieldId && !bHasFieldId) { Self->AddMessageForBinding(Binding , LOCTEXT("CouldNotCreateSourceFields", "This binding will only trigger ONCE whenever the value updates (typically when the value is first initialized).\n To ensure it triggers EVERY time the value updates, turn on Field Notify on this variable.") , Compiler::EMessageType::Info , FMVVMBlueprintPinId() ); } return true; };
3082 Объявляет — auto AddReadPaths = [Self = this, Class](FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding) -> bool { bool bHasValidReadHandle = false; if (ValidBinding.Type != FCompilerBinding::EType::ComplexConversionFunction) { for (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath : ValidBinding.ReadPaths) { if (ReadPath->LibraryCompilerHandle.IsValid()) { bHasValidReadHandle = true; } else { TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = Self->BindingLibraryCompiler.AddFieldPath(ReadPath->SkeletalGeneratedFields, true); if (FieldPathResult.HasError() || !FieldPathResult.GetValue().IsValid()) { Self->AddMessageForBinding(Binding , FText::Format(Private::CouldNotCreateSourceFieldPathFormat, ::UE::MVVM::FieldPathHelper::ToText(ReadPath->GeneratedFields), FieldPathResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } ReadPath->LibraryCompilerHandle = FieldPathResult.StealValue(); bHasValidReadHandle = ReadPath->LibraryCompilerHandle.IsValid(); } } } // Test read bool bRequiresReadHandle = ValidBinding.Type != FCompilerBinding::EType::ComplexConversionFunction; if (bRequiresReadHandle && !bHasValidReadHandle) { Self->AddMessageForBinding(Binding , LOCTEXT("CouldNotCreateSourceReadIsPresent", "Internal error. There should be no property to read from.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } return true; };
3127 Объявляет — auto AddWritePaths = [Self = this, Class](FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding) -> bool { if (ValidBinding.WritePath->LibraryCompilerHandle.IsValid()) { return true; } if (!ValidBinding.WritePath) { Self->AddMessageForBinding(Binding , LOCTEXT("InvalidWritePath", "Internal Error. The write path is invalid.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = Self->BindingLibraryCompiler.AddFieldPath(ValidBinding.WritePath->SkeletalGeneratedFields, false); if (FieldPathResult.HasError()) { Self->AddMessageForBinding(Binding , FText::Format(Private::CouldNotCreateDestinationFieldPathFormat, ::UE::MVVM::FieldPathHelper::ToText(ValidBinding.WritePath->GeneratedFields), FieldPathResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } ValidBinding.WritePath->LibraryCompilerHandle = FieldPathResult.StealValue(); // test write return true; };
3161 Объявляет — auto AddConversionFunction = [Self = this, Class](FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding) -> bool { const UFunction* ConversionFunction = nullptr; UMVVMBlueprintViewConversionFunction* ViewConversionFunction = ValidBinding.ConversionFunction.Get(); { if (ViewConversionFunction) { ConversionFunction = ViewConversionFunction->GetCompiledFunction(Class); if (ConversionFunction == nullptr) { Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("ConversionFunctionNotFound", "The conversion function '{0}' could not be found."), FText::FromName(ViewConversionFunction->GetCompiledFunctionName(Class))) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } FMVVMBlueprintFunctionReference FunctionOrWrapperFunction = ViewConversionFunction->GetConversionFunction(); if (FunctionOrWrapperFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function) { const UFunction* WrapperFunction = FunctionOrWrapperFunction.GetFunction(Self->WidgetBlueprintCompilerContext.WidgetBlueprint()); if (!GetDefault<UMVVMDeveloperProjectSettings>()->IsConversionFunctionAllowed(Self->WidgetBlueprintCompilerContext.WidgetBlueprint(), WrapperFunction)) { Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("ConversionFunctionNotAllow", "The conversion function {0} is not allowed."), FText::FromName(WrapperFunction ? WrapperFunction->GetFName() : FName())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } } else if (FunctionOrWrapperFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node) { if (!GetDefault<UMVVMDeveloperProjectSettings>()->IsConversionFunctionAllowed(Self->WidgetBlueprintCompilerContext.WidgetBlueprint(), FunctionOrWrapperFunction.GetNode())) { Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("ConversionFunctionNotAllow", "The conversion function {0} is not allowed."), FText::FromName(FunctionOrWrapperFunction.GetNode().Get() ? FunctionOrWrapperFunction.GetNode()->GetFName() : FName())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } } else { Self->AddMessageForBinding(Binding , LOCTEXT("ConversionFunctionNodeNotAllow", "The conversion function node is not allowed.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } } } bool bIsUbergraphPage = ViewConversionFunction && ViewConversionFunction->IsUbergraphPage(); if (ConversionFunction != nullptr) { TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = bIsUbergraphPage ? Self->BindingLibraryCompiler.AddDelegateSignatureFieldPath(Class, ConversionFunction) : Self->BindingLibraryCompiler.AddConversionFunctionFieldPath(Class, ConversionFunction); if (FieldPathResult.HasError()) { Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CouldNotCreateConversionFunctionFieldPath", "Couldn't create the conversion function field path '{0}'. {1}") , FText::FromString(ConversionFunction->GetPathName()) , FieldPathResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() ); return false; } ValidBinding.ConversionFunctionHandle = FieldPathResult.StealValue(); } // Sanity check if (!bIsUbergraphPage) { const bool bShouldHaveConversionFunction = ValidBinding.Type == FCompilerBinding::EType::ComplexConversionFunction || ValidBinding.Type == FCompilerBinding::EType::SimpleConversionFunction; if ((ConversionFunction != nullptr) != bShouldHaveConversionFunction) { Self->AddMessageForBinding(Binding, LOCTEXT("ConversionFunctionShouldExist", "Internal error. The conversion function should exist."), Compiler::EMessageType::Error, FMVVMBlueprintPinId()); return false; } const bool bShouldHaveComplexConversionFunction = ValidBinding.Type == FCompilerBinding::EType::ComplexConversionFunction; if (bShouldHaveComplexConversionFunction != BindingHelper::IsValidForComplexRuntimeConversion(ConversionFunction)) { Self->AddMessageForBinding(Binding, LOCTEXT("ConversionFunctionIsNotComplex", "Internal Error. The complex conversion function does not respect the prerequisite."), Compiler::EMessageType::Error, FMVVMBlueprintPinId()); return false; } } return true; };
3259 Перебор — for (TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
3261   Объявляет — const FMVVMBlueprintViewBinding& Binding = *(BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex));
3262   Если (ValidBinding->Type != FCompilerBinding::EType::Assignment && ValidBinding->Type != FCompilerBinding::EType::ComplexConversionFunction && ValidBinding->Type != FCompilerBinding::EType::SimpleConversionFunction)
3266     Вызывает AddMessageForBinding(Binding, LOCTEXT("UnsupportedBindingType", "The binding is invalid."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3267     Записывает в bIsPreCompileStepValid значение false
3268     Переходит к следующей итерации — continue;
3271   Если (!TestExecutionMode(Binding))
3273     Записывает в bIsPreCompileStepValid значение false
3274     Переходит к следующей итерации — continue;
3277   Если (!AddFieldIds(ValidBinding.Get(), Binding) || !AddReadPaths(ValidBinding.Get(), Binding) || !AddWritePaths(ValidBinding.Get(), Binding) || !AddConversionFunction(ValidBinding.Get(), Binding))
3282     Записывает в bIsPreCompileStepValid значение false
3283     Переходит к следующей итерации — continue;
3287   Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FBindingHandle, FText> BindingResult = ValidBinding->Type == FCompilerBinding::EType::ComplexConversionFunction ? BindingLibraryCompiler.AddComplexBinding(ValidBinding->WritePath->LibraryCompilerHandle, ValidBinding->ConversionFunctionHandle) : BindingLibraryCompiler.AddBinding(ValidBinding->ReadPaths[0]->LibraryCompilerHandle, ValidBinding->WritePath->LibraryCompilerHandle, ValidBinding->ConversionFunctionHandle);
3291   Если (BindingResult.HasError())
3293     Вызывает AddMessageForBinding(Binding , FText::Format(LOCTEXT("CouldNotCreateBinding", "Could not create binding. {0}"), BindingResult.StealError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3298     Записывает в bIsPreCompileStepValid значение false
3299     Переходит к следующей итерации — continue;
3301   Записывает в ValidBinding->BindingHandle значение BindingResult.StealValue()
3302   Записывает в ValidBinding->CompilerBindingHandle значение Compiler::FCompilerBindingHandle::MakeHandle()
3306 Перебор — for (TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>& ViewModelDynamic : SourceViewModelDynamicCreatorContexts)
3308   Если (ensure(ViewModelDynamic->Source.IsValid() && ViewModelDynamic->ParentSource.IsValid()))
3310     Если (!ViewModelDynamic->NotificationId.IsValid())
3312       Вызывает AddMessage(FText::Format(LOCTEXT("InvalidNotificationFieldId", "{0} doesn't have a field Id."), FText::FromName(ViewModelDynamic->Source->Name)), Compiler::EMessageType::Error)
3313       Записывает в bIsPreCompileStepValid значение false
3314       Переходит к следующей итерации — continue;
3317     Объявляет — const UClass* SourceContextClass = ViewModelDynamic->ParentSource->AuthoritativeClass;
3318     Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldIdHandle, FText> FieldIdResult = BindingLibraryCompiler.AddFieldId(SourceContextClass, ViewModelDynamic->NotificationId.GetFieldName());
3319     Если (FieldIdResult.HasError() || !FieldIdResult.GetValue().IsValid())
3321       Вызывает AddMessage(FText::Format(LOCTEXT("CouldNotCreateFieldIdForDynamic", "Could not create Field for {0}. {1}"), FText::FromName(ViewModelDynamic->Source->Name), FieldIdResult.GetError()), Compiler::EMessageType::Error)
3322       Записывает в bIsPreCompileStepValid значение false
3323       Переходит к следующей итерации — continue;
3326     Записывает в ViewModelDynamic->NotificationIdLibraryCompilerHandle значение FieldIdResult.GetValue()
```

<a id="sym-695116"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3017 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381c02(const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 3017–3031

```
3016 Захват лямбды — [Self = this]
3018 Если (Binding.bOverrideExecutionMode)
3020   Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsExecutionModeAllowed(Binding.OverrideExecutionMode))
3022     Вызывает Self->AddMessageForBinding(Binding , LOCTEXT("NotAllowedExecutionMode", "The binding has a restricted execution mode.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3027     Возвращает false
3030 Возвращает true
```

<a id="sym-695117"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381d02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3034 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381d02(FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 3034–3080

```
3033 Захват лямбды — [Self = this, Class]
3036 Объявляет — bool bHasFieldId = false;
3037 Если (!ValidBinding.bIsOneTimeBinding)
3039   Перебор — for (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath : ValidBinding.ReadPaths)
3041     Если (ReadPath->NotificationField)
3043       Если (ReadPath->NotificationField->LibraryCompilerHandle.IsValid())
3045         Записывает в bHasFieldId значение true
3047       Иначе
3047         Если (ReadPath->NotificationField->Source)
3049           Объявляет — const UClass* SourceContextClass = ReadPath->NotificationField->Source->AuthoritativeClass;
3050           Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldIdHandle, FText> FieldIdResult = Self->BindingLibraryCompiler.AddFieldId(SourceContextClass, ReadPath->NotificationField->NotificationId.GetFieldName());
3051           Если (FieldIdResult.HasError() || !FieldIdResult.GetValue().IsValid())
3053             Вызывает Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CouldNotCreateFieldId", "Could not create Field. {0}"), FieldIdResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3058             Возвращает false
3061           Записывает в ReadPath->NotificationField->LibraryCompilerHandle значение FieldIdResult.StealValue()
3062           Записывает в bHasFieldId значение ReadPath->NotificationField->LibraryCompilerHandle.IsValid()
3069 Объявляет — bool bRequiresValidFieldId = !ValidBinding.bIsOneTimeBinding;
3070 Если (bRequiresValidFieldId && !bHasFieldId)
3072   Вызывает Self->AddMessageForBinding(Binding , LOCTEXT("CouldNotCreateSourceFields", "This binding will only trigger ONCE whenever the value updates (typically when the value is first initialized).\n To ensure it triggers EVERY time the value updates, turn on Field Notify on this variable.") , Compiler::EMessageType::Info , FMVVMBlueprintPinId() )
3079 Возвращает true
```

<a id="sym-695118"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381e02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3083 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381e02(FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 3083–3125

```
3082 Захват лямбды — [Self = this, Class]
3084 Объявляет — bool bHasValidReadHandle = false;
3085 Если (ValidBinding.Type != FCompilerBinding::EType::ComplexConversionFunction)
3087   Перебор — for (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath : ValidBinding.ReadPaths)
3089     Если (ReadPath->LibraryCompilerHandle.IsValid())
3091       Записывает в bHasValidReadHandle значение true
3093     Иначе
3095       Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = Self->BindingLibraryCompiler.AddFieldPath(ReadPath->SkeletalGeneratedFields, true);
3096       Если (FieldPathResult.HasError() || !FieldPathResult.GetValue().IsValid())
3098         Вызывает Self->AddMessageForBinding(Binding , FText::Format(Private::CouldNotCreateSourceFieldPathFormat, ::UE::MVVM::FieldPathHelper::ToText(ReadPath->GeneratedFields), FieldPathResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3103         Возвращает false
3106       Записывает в ReadPath->LibraryCompilerHandle значение FieldPathResult.StealValue()
3107       Записывает в bHasValidReadHandle значение ReadPath->LibraryCompilerHandle.IsValid()
3113 Объявляет — bool bRequiresReadHandle = ValidBinding.Type != FCompilerBinding::EType::ComplexConversionFunction;
3114 Если (bRequiresReadHandle && !bHasValidReadHandle)
3116   Вызывает Self->AddMessageForBinding(Binding , LOCTEXT("CouldNotCreateSourceReadIsPresent", "Internal error. There should be no property to read from.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3121   Возвращает false
3124 Возвращает true
```

<a id="sym-695119"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381f02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3128 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4381f02(FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 3128–3159

```
3127 Захват лямбды — [Self = this, Class]
3129 Если (ValidBinding.WritePath->LibraryCompilerHandle.IsValid())
3131   Возвращает true
3134 Если (!ValidBinding.WritePath)
3136   Вызывает Self->AddMessageForBinding(Binding , LOCTEXT("InvalidWritePath", "Internal Error. The write path is invalid.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3141   Возвращает false
3144 Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = Self->BindingLibraryCompiler.AddFieldPath(ValidBinding.WritePath->SkeletalGeneratedFields, false);
3145 Если (FieldPathResult.HasError())
3147   Вызывает Self->AddMessageForBinding(Binding , FText::Format(Private::CouldNotCreateDestinationFieldPathFormat, ::UE::MVVM::FieldPathHelper::ToText(ValidBinding.WritePath->GeneratedFields), FieldPathResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3152   Возвращает false
3154 Записывает в ValidBinding.WritePath->LibraryCompilerHandle значение FieldPathResult.StealValue()
3158 Возвращает true
```

<a id="sym-695120"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4382002

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3162 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings::__anon3132f4382002(FCompilerBinding& ValidBinding, const FMVVMBlueprintViewBinding& Binding)
```

Лямбда AST · строки 3162–3257

```
3161 Захват лямбды — [Self = this, Class]
3163 Объявляет — const UFunction* ConversionFunction = nullptr;
3164 Объявляет — UMVVMBlueprintViewConversionFunction* ViewConversionFunction = ValidBinding.ConversionFunction.Get();
3166 Если (ViewConversionFunction)
3168   Записывает в ConversionFunction значение ViewConversionFunction->GetCompiledFunction(Class)
3169   Если (ConversionFunction == nullptr)
3171     Вызывает Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("ConversionFunctionNotFound", "The conversion function '{0}' could not be found."), FText::FromName(ViewConversionFunction->GetCompiledFunctionName(Class))) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3176     Возвращает false
3179   Объявляет — FMVVMBlueprintFunctionReference FunctionOrWrapperFunction = ViewConversionFunction->GetConversionFunction();
3180   Если (FunctionOrWrapperFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Function)
3182     Объявляет — const UFunction* WrapperFunction = FunctionOrWrapperFunction.GetFunction(Self->WidgetBlueprintCompilerContext.WidgetBlueprint());
3183     Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsConversionFunctionAllowed(Self->WidgetBlueprintCompilerContext.WidgetBlueprint(), WrapperFunction))
3185       Вызывает Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("ConversionFunctionNotAllow", "The conversion function {0} is not allowed."), FText::FromName(WrapperFunction ? WrapperFunction->GetFName() : FName())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3190       Возвращает false
3193   Иначе
3193     Если (FunctionOrWrapperFunction.GetType() == EMVVMBlueprintFunctionReferenceType::Node)
3195       Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsConversionFunctionAllowed(Self->WidgetBlueprintCompilerContext.WidgetBlueprint(), FunctionOrWrapperFunction.GetNode()))
3197         Вызывает Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("ConversionFunctionNotAllow", "The conversion function {0} is not allowed."), FText::FromName(FunctionOrWrapperFunction.GetNode().Get() ? FunctionOrWrapperFunction.GetNode()->GetFName() : FName())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3202         Возвращает false
3205     Иначе
3207       Вызывает Self->AddMessageForBinding(Binding , LOCTEXT("ConversionFunctionNodeNotAllow", "The conversion function node is not allowed.") , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3212       Возвращает false
3217 Объявляет — bool bIsUbergraphPage = ViewConversionFunction && ViewConversionFunction->IsUbergraphPage();
3218 Если (ConversionFunction != nullptr)
3220   Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> FieldPathResult = bIsUbergraphPage ? Self->BindingLibraryCompiler.AddDelegateSignatureFieldPath(Class, ConversionFunction) : Self->BindingLibraryCompiler.AddConversionFunctionFieldPath(Class, ConversionFunction);
3223   Если (FieldPathResult.HasError())
3225     Вызывает Self->AddMessageForBinding(Binding , FText::Format(LOCTEXT("CouldNotCreateConversionFunctionFieldPath", "Couldn't create the conversion function field path '{0}'. {1}") , FText::FromString(ConversionFunction->GetPathName()) , FieldPathResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3232     Возвращает false
3235   Записывает в ValidBinding.ConversionFunctionHandle значение FieldPathResult.StealValue()
3239 Если (!bIsUbergraphPage)
3241   Объявляет — const bool bShouldHaveConversionFunction = ValidBinding.Type == FCompilerBinding::EType::ComplexConversionFunction || ValidBinding.Type == FCompilerBinding::EType::SimpleConversionFunction;
3242   Если ((ConversionFunction != nullptr) != bShouldHaveConversionFunction)
3244     Вызывает Self->AddMessageForBinding(Binding, LOCTEXT("ConversionFunctionShouldExist", "Internal error. The conversion function should exist."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3245     Возвращает false
3248   Объявляет — const bool bShouldHaveComplexConversionFunction = ValidBinding.Type == FCompilerBinding::EType::ComplexConversionFunction;
3249   Если (bShouldHaveComplexConversionFunction != BindingHelper::IsValidForComplexRuntimeConversion(ConversionFunction))
3251     Вызывает Self->AddMessageForBinding(Binding, LOCTEXT("ConversionFunctionIsNotComplex", "Internal Error. The complex conversion function does not respect the prerequisite."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3252     Возвращает false
3256 Возвращает true
```

<a id="sym-695121"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3332 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 3332–3523

```
3334 Объявляет — static IConsoleVariable* CVarDefaultExecutionMode = IConsoleManager::Get().FindConsoleVariable(TEXT("MVVM.DefaultExecutionMode"));
3335 Вызывает ensure(CVarDefaultExecutionMode)
3336 Если (!CVarDefaultExecutionMode)
3338   Вызывает WidgetBlueprintCompilerContext.MessageLog.Error(*LOCTEXT("CantFindDefaultExecutioMode", "The default execution mode cannot be found.").ToString())
3339   Завершает вызов без значения
3344 Объявляет — UMVVMBlueprintView* LocalBlueprintView = BlueprintView.Get();
3345 Вызывает ValidBindings.StableSort([LocalBlueprintView](const TSharedRef<FCompilerBinding>& A, const TSharedRef<FCompilerBinding>& B) { const FMVVMBlueprintViewBinding& BindingA = *(LocalBlueprintView->GetBindingAt(A->Key.ViewBindingIndex)); const FMVVMBlueprintViewBinding& BindingB = *(LocalBlueprintView->GetBindingAt(B->Key.ViewBindingIndex)); return BindingA.BindingId < BindingB.BindingId; })
3353 Вызывает ensure(ViewExtension->Bindings.Num() == 0)
3354 Вызывает ViewExtension->Bindings.Reset(ValidBindings.Num())
3355 Цикл — for (int32 ValidBindingIndex = 0; ValidBindingIndex < ValidBindings.Num(); ++ValidBindingIndex)
3357   Объявляет — const TSharedRef<FCompilerBinding>& ValidBinding = ValidBindings[ValidBindingIndex];
3358   Объявляет — const FMVVMBlueprintViewBinding& Binding = *(BlueprintView->GetBindingAt(ValidBinding->Key.ViewBindingIndex));
3360   Объявляет — const FMVVMVCompiledBinding* CompiledBinding = CompileResult.Bindings.Find(ValidBinding->BindingHandle);
3361   Если (CompiledBinding == nullptr)
3363     Вызывает AddMessageForBinding(Binding, LOCTEXT("CompiledBindingNotGenerated", "Could not generate compiled binding."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3364     Записывает в bIsCompileStepValid значение false
3365     Переходит к следующей итерации — continue;
3368   Объявляет — FMVVMViewClass_BindingKey BindingKey = FMVVMViewClass_BindingKey(ViewExtension->Bindings.AddDefaulted());
3369   Объявляет — FMVVMViewClass_Binding& NewBinding = ViewExtension->Bindings[BindingKey.GetIndex()];
3370   Записывает в NewBinding.Binding значение CompiledBinding ? *CompiledBinding : FMVVMVCompiledBinding()
3371   Записывает в NewBinding.Flags значение 0
3372   Записывает в NewBinding.ExecutionMode значение Binding.bOverrideExecutionMode ? Binding.OverrideExecutionMode : (EMVVMExecutionMode)CVarDefaultExecutionMode->GetInt()
3373   Записывает в NewBinding.SourceBitField значение 0
3374   Записывает в NewBinding.EditorId значение Binding.BindingId
3377   Если (ValidBinding->WritePath && ValidBinding->WritePath->OptionalSource)
3379     Объявляет — int32 ViewExtensionSourceCreatorsIndex = ViewExtension->Sources.IndexOfByPredicate([LookFor = ValidBinding->WritePath->OptionalSource->Name](const FMVVMViewClass_Source& Other) { return Other.GetName() == LookFor; });
3383     Если (ViewExtension->Sources.IsValidIndex(ViewExtensionSourceCreatorsIndex))
3386       Объявляет — FMVVMViewClass_SourceKey FieldClassSourceKey = FMVVMViewClass_SourceKey(ViewExtensionSourceCreatorsIndex);
3387       Обновляет NewBinding.SourceBitField операцией |= с FieldClassSourceKey.GetBit()
3391   Объявляет — TArray<FMVVMViewClass_SourceKey, TInlineAllocator<16>> SharedExecuteAtInitializationBindings;
3392   Объявляет — int32 SharedBindingsCount = 0;
3394   Перебор — for (TSharedPtr<FGeneratedReadFieldPathContext> ReadPath : ValidBinding->ReadPaths)
3396     Если (ReadPath->Source == nullptr)
3398       Вызывает AddMessageForBinding(Binding, LOCTEXT("InvalidSourceInternal", "Internal error. The binding has an invalid source."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3399       Записывает в bIsCompileStepValid значение false
3400       Переходит к следующей итерации — continue;
3403     Объявляет — int32 ViewExtensionSourceCreatorsIndex = ViewExtension->Sources.IndexOfByPredicate([LookFor = ReadPath->Source->Name](const FMVVMViewClass_Source& Other) { return Other.GetName() == LookFor; });
3407     Если (!ViewExtension->Sources.IsValidIndex(ViewExtensionSourceCreatorsIndex))
3409       Вызывает AddMessageForBinding(Binding, LOCTEXT("CompiledSourceCreatorNotGenerated", "Internal error. The source creator was not generated."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3410       Записывает в bIsCompileStepValid значение false
3411       Переходит к следующей итерации — continue;
3415     Объявляет — FMVVMViewClass_SourceKey FieldClassSourceKey = FMVVMViewClass_SourceKey(ViewExtensionSourceCreatorsIndex);
3416     Обновляет NewBinding.SourceBitField операцией |= с FieldClassSourceKey.GetBit()
3419     Объявляет — const bool bHasField = (ReadPath->NotificationField && !ValidBinding->bIsOneTimeBinding);
3420     Объявляет — const UE::FieldNotification::FFieldId* CompiledFieldId = bHasField ? CompileResult.FieldIds.Find(ReadPath->NotificationField->LibraryCompilerHandle) : nullptr;
3421     Если (CompiledFieldId == nullptr && bHasField)
3423       Вызывает AddMessageForBinding(Binding, LOCTEXT("CompiledFieldNotGenerated", "Internal error. The FieldId was not generated."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3424       Записывает в bIsCompileStepValid значение false
3425       Переходит к следующей итерации — continue;
3428     Объявляет — bool bExecuteAtInitialization = ValidBinding->Key.bIsForwardBinding;
3430     Объявляет — FMVVMViewClass_Source& ClassSource = ViewExtension->Sources[ViewExtensionSourceCreatorsIndex];
3431     Объявляет — FMVVMViewClass_SourceBinding& NewSourceBinding = ClassSource.Bindings.AddDefaulted_GetRef();
3432     Записывает в NewSourceBinding.BindingKey значение BindingKey
3434     Записывает в NewSourceBinding.Flags значение 0
3436     Обновляет NewSourceBinding.Flags операцией |= с (bExecuteAtInitialization) ? (uint8)FMVVMViewClass_SourceBinding::EFlags::ExecuteAtInitialization : 0
3438     Если (CompiledFieldId)
3440       Записывает в NewSourceBinding.FieldId значение FFieldNotificationId(CompiledFieldId->GetName())
3441       Вызывает ClassSource.FieldToRegisterTo.AddUnique(FMVVMViewClass_FieldId(*CompiledFieldId))
3446       Операция — ++SharedBindingsCount
3449     Если (bExecuteAtInitialization)
3451       Вызывает SharedExecuteAtInitializationBindings.Add(FieldClassSourceKey)
3456   Обновляет NewBinding.Flags операцией |= с (!ValidBinding->bIsOneTimeBinding) ? (uint8)FMVVMViewClass_Binding::EFlags::OneWay : 0
3457   Обновляет NewBinding.Flags операцией |= с (SharedBindingsCount > 1) ? (uint8)FMVVMViewClass_Binding::EFlags::Shared : 0
3458   Обновляет NewBinding.Flags операцией |= с (Binding.bOverrideExecutionMode) ? (uint8)FMVVMViewClass_Binding::EFlags::OverrideExecuteMode : 0
3459   Обновляет NewBinding.Flags операцией |= с (Binding.bEnabled) ? (uint8)FMVVMViewClass_Binding::EFlags::EnabledByDefault : 0
3462   Если (SharedExecuteAtInitializationBindings.Num() > 1)
3464     Вызывает SharedExecuteAtInitializationBindings.Sort([](const FMVVMViewClass_SourceKey& A, const FMVVMViewClass_SourceKey&B) { return A.GetIndex() < B.GetIndex(); })
3470     Цикл — for (int32 Index = 0; Index < SharedExecuteAtInitializationBindings.Num() - 1; ++Index)
3472       Если (SharedExecuteAtInitializationBindings[Index] != SharedExecuteAtInitializationBindings.Last())
3474         Объявляет — FMVVMViewClass_Source& ClassSource = ViewExtension->Sources[SharedExecuteAtInitializationBindings[Index].GetIndex()];
3475         Перебор — for (FMVVMViewClass_SourceBinding& SourceBinding : ClassSource.Bindings)
3477           Если (SourceBinding.GetBindingKey() == BindingKey)
3479             Обновляет SourceBinding.Flags операцией &= с ~(uint8)FMVVMViewClass_SourceBinding::EFlags::ExecuteAtInitialization
3486     Объявляет — FMVVMViewClass_Source& ClassSource = ViewExtension->Sources[SharedExecuteAtInitializationBindings.Last().GetIndex()];
3487     Объявляет — bool bFound = false;
3488     Цикл — for (int32 Index = ClassSource.Bindings.Num() - 1; Index >= 0; --Index)
3490       Объявляет — FMVVMViewClass_SourceBinding& SourceBinding = ClassSource.Bindings[Index];
3491       Если (SourceBinding.GetBindingKey() == BindingKey)
3493         Если (bFound)
3495           Обновляет SourceBinding.Flags операцией &= с ~(uint8)FMVVMViewClass_SourceBinding::EFlags::ExecuteAtInitialization
3497         Записывает в bFound значение true
3504   Если (ValidBinding->Type == FCompilerBinding::EType::ComplexConversionFunction)
3506     Объявляет — UMVVMBlueprintViewConversionFunction* ConversionFunction = Binding.Conversion.GetConversionFunction(ValidBinding->Key.bIsForwardBinding);
3507     Если (ensure(ConversionFunction) && ConversionFunction->IsUbergraphPage())
3509       Объявляет — UEdGraph* WrapperGraph = ConversionFunction->GetOrCreateIntermediateWrapperGraph(WidgetBlueprintCompilerContext);
3510       Если (ensure(WrapperGraph))
3512         Объявляет — TArray<UMVVMK2Node_AreSourcesValidForBinding*> AreSourcesValidNodes;
3513         Вызывает WrapperGraph->GetNodesOfClass<UMVVMK2Node_AreSourcesValidForBinding>(AreSourcesValidNodes)
3515         Перебор — for (UMVVMK2Node_AreSourcesValidForBinding* AreSourcesValidNode : AreSourcesValidNodes)
3517           Записывает в AreSourcesValidNode->BindingKey значение BindingKey
```

<a id="sym-695122"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3346 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382102(const TSharedRef<FCompilerBinding>& A, const TSharedRef<FCompilerBinding>& B)
```

Лямбда AST · строки 3346–3350

```
3345 Захват лямбды — [LocalBlueprintView]
3347 Объявляет — const FMVVMBlueprintViewBinding& BindingA = *(LocalBlueprintView->GetBindingAt(A->Key.ViewBindingIndex));
3348 Объявляет — const FMVVMBlueprintViewBinding& BindingB = *(LocalBlueprintView->GetBindingAt(B->Key.ViewBindingIndex));
3349 Возвращает BindingA.BindingId < BindingB.BindingId
```

<a id="sym-695123"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3380 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382202(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3380–3382

```
3379 Захват лямбды — [LookFor = ValidBinding->WritePath->OptionalSource->Name]
3381 Возвращает Other.GetName() == LookFor
```

<a id="sym-695124"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3404 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382302(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3404–3406

```
3403 Захват лямбды — [LookFor = ReadPath->Source->Name]
3405 Возвращает Other.GetName() == LookFor
```

<a id="sym-695125"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3465 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings::__anon3132f4382402(const FMVVMViewClass_SourceKey& A, const FMVVMViewClass_SourceKey&B)
```

Лямбда AST · строки 3465–3467

```
3464 Захват лямбды — []
3466 Возвращает A.GetIndex() < B.GetIndex()
```

<a id="sym-695126"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3526 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 3526–3578

```
3528 Перебор — for (const TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>& ViewModelDynamic : SourceViewModelDynamicCreatorContexts)
3530   Объявляет — int32 ViewExtensionSourceCreatorsIndex = ViewExtension->Sources.IndexOfByPredicate([LookFor = ViewModelDynamic->Source->Name](const FMVVMViewClass_Source& Other) { return Other.GetName() == LookFor; });
3534   Если (!ViewExtension->Sources.IsValidIndex(ViewExtensionSourceCreatorsIndex))
3536     Вызывает AddMessage(LOCTEXT("CompiledSourceCreatorNotGenerated", "Internal error. The source creator was not generated."), Compiler::EMessageType::Error)
3537     Записывает в bIsCompileStepValid значение false
3538     Переходит к следующей итерации — continue;
3540   Объявляет — int32 ViewExtensionParentCreatorsIndex = ViewExtension->Sources.IndexOfByPredicate([LookFor = ViewModelDynamic->ParentSource->Name](const FMVVMViewClass_Source& Other) { return Other.GetName() == LookFor; });
3544   Если (!ViewExtension->Sources.IsValidIndex(ViewExtensionParentCreatorsIndex))
3546     Вызывает AddMessage(LOCTEXT("CompiledParentSourceCreatorNotGenerated", "Internal error. The parent source creator was not generated."), Compiler::EMessageType::Error)
3547     Записывает в bIsCompileStepValid значение false
3548     Переходит к следующей итерации — continue;
3551   Объявляет — const UE::FieldNotification::FFieldId* CompiledFieldId = CompileResult.FieldIds.Find(ViewModelDynamic->NotificationIdLibraryCompilerHandle);
3552   Если (CompiledFieldId == nullptr)
3554     Вызывает AddMessage(LOCTEXT("CompiledFieldNotifyNotGenerated", "Internal error. The field notify was not generated."), Compiler::EMessageType::Error)
3555     Записывает в bIsCompileStepValid значение false
3556     Переходит к следующей итерации — continue;
3559   Объявляет — FMVVMViewClass_EvaluateSource& NewBinding = ViewExtension->EvaluateSources.AddDefaulted_GetRef();
3560   Записывает в NewBinding.ParentFieldId значение FFieldNotificationId(CompiledFieldId->GetName())
3561   Записывает в NewBinding.ParentSource значение FMVVMViewClass_SourceKey(ViewExtensionParentCreatorsIndex)
3562   Записывает в NewBinding.ToEvaluate значение FMVVMViewClass_SourceKey(ViewExtensionSourceCreatorsIndex)
3564   Объявляет — FMVVMViewClass_Source& ClassSource = ViewExtension->Sources[ViewExtensionParentCreatorsIndex];
3565   Вызывает ClassSource.FieldToRegisterTo.AddUnique(FMVVMViewClass_FieldId(*CompiledFieldId))
3567   Обновляет ClassSource.Flags операцией |= с (uint16)FMVVMViewClass_Source::EFlags::HasEvaluatedBindings
3570 Вызывает ViewExtension->EvaluateSources.StableSort([](const FMVVMViewClass_EvaluateSource& A, const FMVVMViewClass_EvaluateSource& B) { if (A.GetParentSource() == B.GetParentSource()) { return A.GetFieldId().GetFieldName().Compare(B.GetFieldId().GetFieldName()) < 0; } return A.GetParentSource().GetIndex() < B.GetParentSource().GetIndex(); })
```

<a id="sym-695127"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources::__anon3132f4382502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3531 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources::__anon3132f4382502(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3531–3533

```
3530 Захват лямбды — [LookFor = ViewModelDynamic->Source->Name]
3532 Возвращает Other.GetName() == LookFor
```

<a id="sym-695128"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources::__anon3132f4382602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3541 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources::__anon3132f4382602(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3541–3543

```
3540 Захват лямбды — [LookFor = ViewModelDynamic->ParentSource->Name]
3542 Возвращает Other.GetName() == LookFor
```

<a id="sym-695129"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources::__anon3132f4382702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3571 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources::__anon3132f4382702(const FMVVMViewClass_EvaluateSource& A, const FMVVMViewClass_EvaluateSource& B)
```

Лямбда AST · строки 3571–3577

```
3570 Захват лямбды — []
3572 Если (A.GetParentSource() == B.GetParentSource())
3574   Возвращает A.GetFieldId().GetFieldName().Compare(B.GetFieldId().GetFieldName()) < 0
3576 Возвращает A.GetParentSource().GetIndex() < B.GetParentSource().GetIndex()
```

<a id="sym-695130"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3581 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileEvents(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 3581–3679

```
3583 Если (!GetDefault<UMVVMDeveloperProjectSettings>()->bAllowBindingEvent && BlueprintView->GetEvents().Num() > 0)
3585   Вызывает WidgetBlueprintCompilerContext.MessageLog.Warning(*LOCTEXT("EventsAreNotAllowed", "Binding events are not allowed in your project settings.").ToString())
3588 Перебор — for (TSharedRef<FCompilerEvent>& ValidEvent : ValidEvents)
3590   Объявляет — UMVVMBlueprintViewEvent* EventPtr = ValidEvent->Event.Get();
3591   Вызывает check(EventPtr)
3592   Объявляет — UEdGraph* GeneratedGraph = EventPtr->GetOrCreateWrapperGraph();
3593   Вызывает check(GeneratedGraph)
3596   Объявляет — TValueOrError<FCreateFieldsResult, FText> EventPathResult = CreateFieldContext(Class, EventPtr->GetEventPath(), true);
3597   Если (EventPathResult.HasError())
3599     Вызывает AddMessageForEvent(EventPtr , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, BlueprintView.Get(), EventPtr->GetEventPath())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId())
3603     Записывает в bIsPreCompileStepValid значение false
3604     Переходит к следующей итерации — continue;
3608   Объявляет — const FMulticastDelegateProperty* DelegateProperty = EventPathResult.GetValue().SkeletalGeneratedFields.Last().IsProperty() ? CastField<const FMulticastDelegateProperty>(EventPathResult.GetValue().SkeletalGeneratedFields.Last().GetProperty()) : nullptr;
3609   Если (DelegateProperty == nullptr)
3611     Вызывает AddMessageForEvent(EventPtr , FText::Format(LOCTEXT("EventPathIsNotMulticastDelegate", "The event {0} is not a multicast delegate."), PropertyPathToText(Class, BlueprintView.Get(), EventPtr->GetEventPath())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId())
3615     Записывает в bIsPreCompileStepValid значение false
3616     Переходит к следующей итерации — continue;
3620   Если (!UE::MVVM::FunctionGraphHelper::IsFunctionEntryMatchSignature(GeneratedGraph, DelegateProperty->SignatureFunction))
3622     Вызывает AddMessageForEvent(EventPtr , FText::Format(LOCTEXT("EventPathFunctionSignatureError", "The event {0} doesn't match the function signature."), DelegateProperty->GetDisplayNameText()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId())
3626     Записывает в bIsPreCompileStepValid значение false
3627     Переходит к следующей итерации — continue;
3631   Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> EventFieldPathResult = BindingLibraryCompiler.AddFieldPath(EventPathResult.GetValue().SkeletalGeneratedFields, true);
3632   Если (EventFieldPathResult.HasError())
3634     Вызывает AddMessageForEvent(EventPtr , FText::Format(Private::CouldNotCreateSourceFieldPathFormat, PropertyPathToText(Class, BlueprintView.Get(), EventPtr->GetEventPath()), EventFieldPathResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId())
3638     Записывает в bIsPreCompileStepValid значение false
3639     Переходит к следующей итерации — continue;
3644   Объявляет — FName SourceName;
3645   Выбор ветви — switch (EventPtr->GetEventPath().GetSource(WidgetBlueprintCompilerContext.WidgetBlueprint()))
3647     Ветка EMVVMBlueprintFieldPathSource::SelfContext
3648       Записывает в SourceName значение WidgetBlueprintCompilerContext.WidgetBlueprint()->GetFName()
3649       Выходит из ближайшего цикла или switch — break;
3650     Ветка EMVVMBlueprintFieldPathSource::Widget
3652       Объявляет — FName WidgetName = EventPtr->GetEventPath().GetWidgetName();
3653       Вызывает checkf(!WidgetName.IsNone(), TEXT("The destination should have been checked and set bAreSourceContextsValid."))
3654       Объявляет — const bool bSourceIsUserWidget = WidgetName == Class->ClassGeneratedBy->GetFName();
3655       Вызывает ensure(!bSourceIsUserWidget)
3657       Записывает в SourceName значение WidgetName
3658       Выходит из ближайшего цикла или switch — break;
3660     Ветка EMVVMBlueprintFieldPathSource::ViewModel
3662       Объявляет — const FMVVMBlueprintViewModelContext* SourceViewModelContext = BlueprintView->FindViewModel(EventPtr->GetEventPath().GetViewModelId());
3663       Вызывает check(SourceViewModelContext)
3664       Объявляет — FName ViewModelName = SourceViewModelContext->GetViewModelName();
3665       Записывает в SourceName значение ViewModelName
3666       Выходит из ближайшего цикла или switch — break;
3668     Ветка default
3669       Вызывает ensureAlwaysMsgf(false, TEXT("An EMVVMBlueprintFieldPathSource case was not checked."))
3675   Записывает в ValidEvent->DelegateFieldPathHandle значение EventFieldPathResult.StealValue()
3676   Записывает в ValidEvent->GeneratedGraphName значение EventPtr->GetWrapperGraphName()
3677   Записывает в ValidEvent->SourceName значение SourceName
```

<a id="sym-695131"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3681 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 3681–3757

```
3684 Перебор — for (const TSharedRef<FCompilerEvent>& ValidEvent : ValidEvents)
3686   Объявляет — const FMVVMVCompiledFieldPath* CompiledFieldPath = CompileResult.FieldPaths.Find(ValidEvent->DelegateFieldPathHandle);
3687   Если (CompiledFieldPath == nullptr)
3689     Вызывает AddMessageForEvent(ValidEvent->Event.Get(), LOCTEXT("CompiledEventFieldPathNotGenerated", "Could not generate the event path."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3690     Записывает в bIsCompileStepValid значение false
3691     Переходит к следующей итерации — continue;
3694   Если (ValidEvent->GeneratedGraphName.IsNone() || Class->FindFunctionByName(ValidEvent->GeneratedGraphName) == nullptr)
3696     Вызывает AddMessageForEvent(ValidEvent->Event.Get(), LOCTEXT("CompiledEventFieldPathNotGenerated", "Could not generate the event path."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3697     Записывает в bIsCompileStepValid значение false
3698     Переходит к следующей итерации — continue;
3701   Объявляет — int32 FoundSourceIndex = INDEX_NONE;
3702   Если (!ValidEvent->SourceName.IsNone())
3704     Записывает в FoundSourceIndex значение ViewExtension->Sources.IndexOfByPredicate([ToFind = ValidEvent->SourceName](const FMVVMViewClass_Source& Other) { return Other.GetName() == ToFind; })
3710   Объявляет — uint64 SourceBitField = 0;
3712   Если (ValidEvent->WritePath && ValidEvent->WritePath->OptionalSource)
3714     Объявляет — int32 ViewExtensionSourceCreatorsIndex = ViewExtension->Sources.IndexOfByPredicate([LookFor = ValidEvent->WritePath->OptionalSource->Name](const FMVVMViewClass_Source& Other) { return Other.GetName() == LookFor; });
3718     Если (ViewExtension->Sources.IsValidIndex(ViewExtensionSourceCreatorsIndex))
3721       Объявляет — FMVVMViewClass_SourceKey FieldClassSourceKey = FMVVMViewClass_SourceKey(ViewExtensionSourceCreatorsIndex);
3722       Обновляет SourceBitField операцией |= с FieldClassSourceKey.GetBit()
3725   Перебор — for (TSharedPtr<FGeneratedReadFieldPathContext> ReadPath : ValidEvent->ReadPaths)
3727     Если (ReadPath->Source == nullptr)
3729       Вызывает AddMessageForEvent(ValidEvent->Event.Get(), LOCTEXT("InvalidEventSourceInternal", "Internal error. The event has an invalid source."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3730       Записывает в bIsCompileStepValid значение false
3731       Переходит к следующей итерации — continue;
3734     Объявляет — int32 ViewExtensionSourceCreatorsIndex = ViewExtension->Sources.IndexOfByPredicate([LookFor = ReadPath->Source->Name](const FMVVMViewClass_Source& Other) { return Other.GetName() == LookFor; });
3738     Если (!ViewExtension->Sources.IsValidIndex(ViewExtensionSourceCreatorsIndex))
3740       Вызывает AddMessageForEvent(ValidEvent->Event.Get(), LOCTEXT("CompiledEventSourceCreatorNotGenerated", "Internal error. The source creator was not generated."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3741       Записывает в bIsCompileStepValid значение false
3742       Переходит к следующей итерации — continue;
3746     Объявляет — FMVVMViewClass_SourceKey FieldClassSourceKey = FMVVMViewClass_SourceKey(ViewExtensionSourceCreatorsIndex);
3747     Обновляет SourceBitField операцией |= с FieldClassSourceKey.GetBit()
3751   Объявляет — FMVVMViewClass_Event& NewBinding = ViewExtension->Events.AddDefaulted_GetRef();
3752   Записывает в NewBinding.FieldPath значение *CompiledFieldPath
3753   Записывает в NewBinding.UserWidgetFunctionName значение ValidEvent->GeneratedGraphName
3754   Записывает в NewBinding.SourceToReevaluate значение FoundSourceIndex != INDEX_NONE ? FMVVMViewClass_SourceKey(FoundSourceIndex) : FMVVMViewClass_SourceKey()
3755   Записывает в NewBinding.SourceBitField значение SourceBitField
```

<a id="sym-695132"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents::__anon3132f4382802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3705 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents::__anon3132f4382802(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3705–3707

```
3704 Захват лямбды — [ToFind = ValidEvent->SourceName]
3706 Возвращает Other.GetName() == ToFind
```

<a id="sym-695133"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents::__anon3132f4382902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3715 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents::__anon3132f4382902(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3715–3717

```
3714 Захват лямбды — [LookFor = ValidEvent->WritePath->OptionalSource->Name]
3716 Возвращает Other.GetName() == LookFor
```

<a id="sym-695134"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents::__anon3132f4382a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3735 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents::__anon3132f4382a02(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3735–3737

```
3734 Захват лямбды — [LookFor = ReadPath->Source->Name]
3736 Возвращает Other.GetName() == LookFor
```

<a id="sym-695135"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3759 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileConditions(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 3759–3843

```
3761 Если (!GetDefault<UMVVMDeveloperProjectSettings>()->bAllowConditionBinding && BlueprintView->GetConditions().Num() > 0)
3763   Вызывает WidgetBlueprintCompilerContext.MessageLog.Warning(*LOCTEXT("ConditionsAreNotAllowed", "Condition bindings are not allowed in your project settings.").ToString())
3766 Перебор — for (TSharedRef<FCompilerCondition>& ValidCondition : ValidConditions)
3768   Объявляет — UMVVMBlueprintViewCondition* ConditionPtr = ValidCondition->Condition.Get();
3769   Вызывает check(ConditionPtr)
3770   Объявляет — UEdGraph* GeneratedGraph = ConditionPtr->GetOrCreateWrapperGraph();
3771   Вызывает check(GeneratedGraph)
3774   Объявляет — TValueOrError<FCreateFieldsResult, FText> ConditionPathResult = CreateFieldContext(Class, ConditionPtr->GetConditionPath(), true);
3775   Если (ConditionPathResult.HasError())
3777     Вызывает AddMessageForCondition(ConditionPtr , FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, BlueprintView.Get(), ConditionPtr->GetConditionPath())) , Compiler::EMessageType::Error , FMVVMBlueprintPinId())
3781     Записывает в bIsPreCompileStepValid значение false
3782     Переходит к следующей итерации — continue;
3785   Объявляет — FName SourceName;
3786   Выбор ветви — switch (ConditionPtr->GetConditionPath().GetSource(WidgetBlueprintCompilerContext.WidgetBlueprint()))
3788     Ветка EMVVMBlueprintFieldPathSource::SelfContext
3789       Записывает в SourceName значение WidgetBlueprintCompilerContext.WidgetBlueprint()->GetFName()
3790       Выходит из ближайшего цикла или switch — break;
3791     Ветка EMVVMBlueprintFieldPathSource::Widget
3793       Объявляет — FName WidgetName = ConditionPtr->GetConditionPath().GetWidgetName();
3794       Вызывает checkf(!WidgetName.IsNone(), TEXT("The destination should have been checked and set bAreSourceContextsValid."))
3795       Объявляет — const bool bSourceIsUserWidget = WidgetName == Class->ClassGeneratedBy->GetFName();
3796       Вызывает ensure(!bSourceIsUserWidget)
3798       Записывает в SourceName значение WidgetName
3799       Выходит из ближайшего цикла или switch — break;
3801     Ветка EMVVMBlueprintFieldPathSource::ViewModel
3803       Объявляет — const FMVVMBlueprintViewModelContext* SourceViewModelContext = BlueprintView->FindViewModel(ConditionPtr->GetConditionPath().GetViewModelId());
3804       Вызывает check(SourceViewModelContext)
3805       Объявляет — FName ViewModelName = SourceViewModelContext->GetViewModelName();
3806       Записывает в SourceName значение ViewModelName
3807       Выходит из ближайшего цикла или switch — break;
3809     Ветка default
3810       Вызывает ensureAlwaysMsgf(false, TEXT("An EMVVMBlueprintFieldPathSource case was not checked."))
3813   Перебор — for (TSharedPtr<FGeneratedReadFieldPathContext> ReadPath : ValidCondition->ReadPaths)
3815     Если (ReadPath->NotificationField)
3817       Если (ReadPath->NotificationField->Source)
3819         Объявляет — const UClass* SourceContextClass = ReadPath->NotificationField->Source->AuthoritativeClass;
3820         Объявляет — TValueOrError<FCompiledBindingLibraryCompiler::FFieldIdHandle, FText> FieldIdResult = BindingLibraryCompiler.AddFieldId(SourceContextClass, ReadPath->NotificationField->NotificationId.GetFieldName());
3821         Если (FieldIdResult.HasError() || !FieldIdResult.GetValue().IsValid())
3823           Вызывает AddMessageForCondition(ValidCondition , FText::Format(LOCTEXT("CouldNotCreateFieldId", "Could not create Field. {0}"), FieldIdResult.GetError()) , Compiler::EMessageType::Error , FMVVMBlueprintPinId() )
3828           Записывает в bIsPreCompileStepValid значение false
3829           Переходит к следующей итерации — continue;
3832         Записывает в ReadPath->NotificationField->LibraryCompilerHandle значение FieldIdResult.StealValue()
3840   Записывает в ValidCondition->GeneratedGraphName значение ConditionPtr->GetWrapperGraphName()
3841   Записывает в ValidCondition->SourceName значение SourceName
```

<a id="sym-695136"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3845 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 3845–3921

```
3848 Перебор — for (const TSharedRef<FCompilerCondition>& ValidCondition : ValidConditions)
3850   Если (ValidCondition->GeneratedGraphName.IsNone() || Class->FindFunctionByName(ValidCondition->GeneratedGraphName) == nullptr)
3852     Вызывает AddMessageForCondition(ValidCondition->Condition.Get(), LOCTEXT("CompiledConditionFieldPathNotGenerated", "Could not generate the condition path."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3853     Записывает в bIsCompileStepValid значение false
3854     Переходит к следующей итерации — continue;
3857   Объявляет — int32 FoundSourceIndex = INDEX_NONE;
3858   Если (!ValidCondition->SourceName.IsNone())
3860     Записывает в FoundSourceIndex значение ViewExtension->Sources.IndexOfByPredicate([ToFind = ValidCondition->SourceName](const FMVVMViewClass_Source& Other) { return Other.GetName() == ToFind; })
3867   Объявляет — FMVVMViewClass_ConditionKey ConditionKey = FMVVMViewClass_ConditionKey(ViewExtension->Conditions.AddDefaulted());
3868   Объявляет — FMVVMViewClass_Condition& NewCondition = ViewExtension->Conditions[ConditionKey.GetIndex()];
3870   Объявляет — uint64 SourceBitField = 0;
3872   Перебор — for (TSharedPtr<FGeneratedReadFieldPathContext> ReadPath : ValidCondition->ReadPaths)
3874     Если (ReadPath->Source == nullptr)
3876       Вызывает AddMessageForCondition(ValidCondition->Condition.Get(), LOCTEXT("InvalidConditionSourceInternal", "Internal error. The condition has an invalid source."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3877       Записывает в bIsCompileStepValid значение false
3878       Переходит к следующей итерации — continue;
3881     Объявляет — int32 ViewExtensionSourceCreatorsIndex = ViewExtension->Sources.IndexOfByPredicate([LookFor = ReadPath->Source->Name](const FMVVMViewClass_Source& Other) { return Other.GetName() == LookFor; });
3885     Если (!ViewExtension->Sources.IsValidIndex(ViewExtensionSourceCreatorsIndex))
3887       Вызывает AddMessageForCondition(ValidCondition->Condition.Get(), LOCTEXT("CompiledConditionSourceCreatorNotGenerated", "Internal error. The source creator was not generated."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3888       Записывает в bIsCompileStepValid значение false
3889       Переходит к следующей итерации — continue;
3893     Объявляет — FMVVMViewClass_SourceKey FieldClassSourceKey = FMVVMViewClass_SourceKey(ViewExtensionSourceCreatorsIndex);
3894     Обновляет SourceBitField операцией |= с FieldClassSourceKey.GetBit()
3896     Объявляет — const bool bHasField = ReadPath->NotificationField != nullptr;
3897     Объявляет — const UE::FieldNotification::FFieldId* CompiledFieldId = ReadPath->NotificationField != nullptr ? CompileResult.FieldIds.Find(ReadPath->NotificationField->LibraryCompilerHandle) : nullptr;
3898     Если (CompiledFieldId == nullptr && bHasField)
3900       Вызывает AddMessageForCondition(ValidCondition, LOCTEXT("CompiledFieldNotGenerated", "Internal error. The FieldId was not generated."), Compiler::EMessageType::Error, FMVVMBlueprintPinId())
3901       Записывает в bIsCompileStepValid значение false
3902       Переходит к следующей итерации — continue;
3905     Объявляет — FMVVMViewClass_Source& ClassSource = ViewExtension->Sources[ViewExtensionSourceCreatorsIndex];
3906     Объявляет — FMVVMViewClass_SourceCondition& NewSourceCondition = ClassSource.Conditions.AddDefaulted_GetRef();
3907     Записывает в NewSourceCondition.ConditionKey значение ConditionKey
3909     Если (CompiledFieldId != nullptr)
3911       Записывает в NewSourceCondition.FieldId значение FFieldNotificationId(CompiledFieldId->GetName())
3912       Вызывает ClassSource.FieldToRegisterTo.AddUnique(FMVVMViewClass_FieldId(*CompiledFieldId))
3917   Записывает в NewCondition.UserWidgetFunctionName значение ValidCondition->GeneratedGraphName
3918   Записывает в NewCondition.SourceToReevaluate значение FoundSourceIndex != INDEX_NONE ? FMVVMViewClass_SourceKey(FoundSourceIndex) : FMVVMViewClass_SourceKey()
3919   Записывает в NewCondition.SourceBitField значение SourceBitField
```

<a id="sym-695137"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions::__anon3132f4382b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3861 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions::__anon3132f4382b02(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3861–3863

```
3860 Захват лямбды — [ToFind = ValidCondition->SourceName]
3862 Возвращает Other.GetName() == ToFind
```

<a id="sym-695138"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions::__anon3132f4382c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3882 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions::__anon3132f4382c02(const FMVVMViewClass_Source& Other)
```

Лямбда AST · строки 3882–3884

```
3881 Захват лямбды — [LookFor = ReadPath->Source->Name]
3883 Возвращает Other.GetName() == LookFor
```

<a id="sym-695139"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3923 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 3923–4071

```
3925 Операция — struct FExposedCompiler : Compiler::IMVVMBlueprintViewPrecompile { FExposedCompiler(FMVVMViewBlueprintCompiler* InSelf, UWidgetBlueprintGeneratedClass* InClass) : Self(InSelf), Class(InClass) {} virtual const UMVVMBlueprintView* GetBlueprintView() const override { return Self->BlueprintView.Get(); } virtual const TMap<FName, UWidget*>& GetWidgetNameToWidgetPointerMap() const override { return Self->WidgetNameToWidgetPointerMap; } virtual TArray<Compiler::FCompilerBindingHandle> GetAllBindings() const override { TArray<Compiler::FCompilerBindingHandle> BindingHandles; for (const TSharedRef<FCompilerBinding>& Binding : Self->ValidBindings) { BindingHandles.Add(Binding->CompilerBindingHandle); } return BindingHandles; } virtual TArray<TArray<UE::MVVM::FMVVMConstFieldVariant>> GetBindingReadFields(Compiler::FCompilerBindingHandle BindingHandle) override { TArray<TArray<UE::MVVM::FMVVMConstFieldVariant>> BindingReadFields; const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; }); if (Binding) { for (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath : Binding->Get().ReadPaths) { BindingReadFields.Add(ReadPath->SkeletalGeneratedFields); } } return BindingReadFields; } virtual TArray<UE::MVVM::FMVVMConstFieldVariant> GetBindingWriteFields(Compiler::FCompilerBindingHandle BindingHandle) override { const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; }); if (Binding) { if (Binding->Get().WritePath) { return Binding->Get().WritePath->SkeletalGeneratedFields; } } return TArray<UE::MVVM::FMVVMConstFieldVariant>(); } virtual const FProperty* GetBindingSourceProperty(Compiler::FCompilerBindingHandle BindingHandle) override { const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; }); if (Binding) { if (Binding->Get().Type == FCompilerBinding::EType::ComplexConversionFunction || Binding->Get().Type == FCompilerBinding::EType::SimpleConversionFunction) { if (const UFunction* CompiledFunction = Binding->Get().ConversionFunction->GetCompiledFunction(Class)) { TValueOrError<const FProperty*, FText> ReturnProperty = UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(CompiledFunction); if (ReturnProperty.HasValue()) { return ReturnProperty.GetValue(); } } } else if (Binding->Get().Type == FCompilerBinding::EType::Assignment) { if (Binding->Get().ReadPaths.Num() > 0) { if (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath = Binding->Get().ReadPaths[0]) { if (ReadPath->SkeletalGeneratedFields.Num() > 0) { UE::MVVM::FMVVMConstFieldVariant LastSourceField = ReadPath->SkeletalGeneratedFields.Last(); if (LastSourceField.IsProperty()) { return LastSourceField.GetProperty(); } else if (LastSourceField.IsFunction()) { return BindingHelper::GetReturnProperty(LastSourceField.GetFunction()); } } } } } } return nullptr; } virtual TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> AddObjectFieldPath(const UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::FObjectFieldPathArgs& Args) override { return UE::MVVM::Private::AddObjectFieldPath(Self->BindingLibraryCompiler, Args.Class, Args.ObjectPath, Args.ExpectedType); } virtual TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle, FText> AddFieldPath(TArrayView<const FMVVMConstFieldVariant> InFieldPath, bool bInRead) override { return Self->BindingLibraryCompiler.AddFieldPath(InFieldPath, bInRead); } virtual void AddMessageForBinding(Compiler::FCompilerBindingHandle BindingHandle, const FText& MessageText, Compiler::EMessageType MessageType) const override { const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; }); if (Binding) { Self->AddMessageForBinding(*Binding, MessageText, MessageType, FMVVMBlueprintPinId()); } } virtual void AddMessage(const FText& MessageText, Compiler::EMessageType MessageType) override { Self->AddMessage(MessageText, MessageType); } virtual void MarkPrecompileStepInvalid() override { Self->bIsPreCompileStepValid = false; } virtual ~FExposedCompiler() {}; private: FMVVMViewBlueprintCompiler* Self = nullptr; UWidgetBlueprintGeneratedClass* Class = nullptr; }
4061 Объявляет — FExposedCompiler ExposedCompiler(this, Class);
4063 Перебор — for (TSharedRef<FCompilerExtension>& Extension : ValidExtensions)
4065   Объявляет — UMVVMBlueprintViewExtension* ExtensionPtr = Extension->Extension.Get();
4066   Если (ensure(ExtensionPtr))
4068     Вызывает ExtensionPtr->Precompile(&ExposedCompiler, Class)
```

<a id="sym-695140"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::FExposedCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3927 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::FExposedCompiler(FMVVMViewBlueprintCompiler * InSelf,UWidgetBlueprintGeneratedClass * InClass)
```

AST · строки 3927–3930

```
3928 Инициализирует — : Self(InSelf), Class(InClass)
3930 Пустое тело функции.
```

<a id="sym-695141"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3932 · function

```
const UMVVMBlueprintView * UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBlueprintView() const
```

Возвращает результат Self->BlueprintView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3932–3935

```
3934 Возвращает Self->BlueprintView.Get()
```

<a id="sym-695142"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetWidgetNameToWidgetPointerMap

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3937 · function

```
const TMap<FName,UWidget * > & UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetWidgetNameToWidgetPointerMap() const
```

Границы Ctags · строки 3937–3940

```
3939 Возвращает Self->WidgetNameToWidgetPointerMap
```

<a id="sym-695143"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetAllBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3942 · function

```
TArray<Compiler::FCompilerBindingHandle> UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetAllBindings() const
```

AST · строки 3942–3951

```
3944 Объявляет — TArray<Compiler::FCompilerBindingHandle> BindingHandles;
3945 Перебор — for (const TSharedRef<FCompilerBinding>& Binding : Self->ValidBindings)
3947   Вызывает BindingHandles.Add(Binding->CompilerBindingHandle)
3950 Возвращает BindingHandles
```

<a id="sym-695144"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingReadFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3953 · function

```
TArray<TArray<UE::MVVM::FMVVMConstFieldVariant>> UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingReadFields(Compiler::FCompilerBindingHandle BindingHandle)
```

AST · строки 3953–3966

```
3955 Объявляет — TArray<TArray<UE::MVVM::FMVVMConstFieldVariant>> BindingReadFields;
3956 Объявляет — const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; });
3957 Если (Binding)
3959   Перебор — for (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath : Binding->Get().ReadPaths)
3961     Вызывает BindingReadFields.Add(ReadPath->SkeletalGeneratedFields)
3965 Возвращает BindingReadFields
```

<a id="sym-695145"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingReadFields::__anon3132f4382d02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3956 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingReadFields::__anon3132f4382d02(const TSharedRef<FCompilerBinding>& OtherBinding)
```

Лямбда AST · строки 3956–3956

```
3956 Захват лямбды — [BindingHandle]
3956 Возвращает OtherBinding->CompilerBindingHandle == BindingHandle
```

<a id="sym-695146"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingWriteFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3968 · function

```
TArray<UE::MVVM::FMVVMConstFieldVariant> UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingWriteFields(Compiler::FCompilerBindingHandle BindingHandle)
```

AST · строки 3968–3980

```
3970 Объявляет — const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; });
3971 Если (Binding)
3973   Если (Binding->Get().WritePath)
3975     Возвращает Binding->Get().WritePath->SkeletalGeneratedFields
3979 Возвращает TArray<UE::MVVM::FMVVMConstFieldVariant>()
```

<a id="sym-695147"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingWriteFields::__anon3132f4382e02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3970 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingWriteFields::__anon3132f4382e02(const TSharedRef<FCompilerBinding>& OtherBinding)
```

Лямбда AST · строки 3970–3970

```
3970 Захват лямбды — [BindingHandle]
3970 Возвращает OtherBinding->CompilerBindingHandle == BindingHandle
```

<a id="sym-695148"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingSourceProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3982 · function

```
const FProperty * UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingSourceProperty(Compiler::FCompilerBindingHandle BindingHandle)
```

AST · строки 3982–4023

```
3984 Объявляет — const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; });
3985 Если (Binding)
3987   Если (Binding->Get().Type == FCompilerBinding::EType::ComplexConversionFunction || Binding->Get().Type == FCompilerBinding::EType::SimpleConversionFunction)
3990     Если (const UFunction* CompiledFunction = Binding->Get().ConversionFunction->GetCompiledFunction(Class))
3992       Объявляет — TValueOrError<const FProperty*, FText> ReturnProperty = UE::MVVM::BindingHelper::TryGetReturnTypeForConversionFunction(CompiledFunction);
3993       Если (ReturnProperty.HasValue())
3995         Возвращает ReturnProperty.GetValue()
3999   Иначе
3999     Если (Binding->Get().Type == FCompilerBinding::EType::Assignment)
4001       Если (Binding->Get().ReadPaths.Num() > 0)
4003         Если (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath = Binding->Get().ReadPaths[0])
4005           Если (ReadPath->SkeletalGeneratedFields.Num() > 0)
4007             Объявляет — UE::MVVM::FMVVMConstFieldVariant LastSourceField = ReadPath->SkeletalGeneratedFields.Last();
4008             Если (LastSourceField.IsProperty())
4010               Возвращает LastSourceField.GetProperty()
4012             Иначе
4012               Если (LastSourceField.IsFunction())
4014                 Возвращает BindingHelper::GetReturnProperty(LastSourceField.GetFunction())
4022 Возвращает nullptr
```

<a id="sym-695149"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingSourceProperty::__anon3132f4382f02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 3984 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::GetBindingSourceProperty::__anon3132f4382f02(const TSharedRef<FCompilerBinding>& OtherBinding)
```

Лямбда AST · строки 3984–3984

```
3984 Захват лямбды — [BindingHandle]
3984 Возвращает OtherBinding->CompilerBindingHandle == BindingHandle
```

<a id="sym-695150"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddObjectFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4025 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddObjectFieldPath(const UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::FObjectFieldPathArgs & Args)
```

Возвращает результат UE::MVVM::Private::AddObjectFieldPath с аргументами Self->BindingLibraryCompiler, Args.Class, Args.ObjectPath, Args.ExpectedType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4025–4028

```
4027 Возвращает UE::MVVM::Private::AddObjectFieldPath(Self->BindingLibraryCompiler, Args.Class, Args.ObjectPath, Args.ExpectedType)
```

<a id="sym-695151"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4030 · function

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddFieldPath(TArrayView<const FMVVMConstFieldVariant> InFieldPath,bool bInRead)
```

Возвращает результат Self->BindingLibraryCompiler.AddFieldPath с аргументами InFieldPath, bInRead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4030–4033

```
4032 Возвращает Self->BindingLibraryCompiler.AddFieldPath(InFieldPath, bInRead)
```

<a id="sym-695152"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4035 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddMessageForBinding(Compiler::FCompilerBindingHandle BindingHandle,const FText & MessageText,Compiler::EMessageType MessageType) const
```

AST · строки 4035–4042

```
4037 Объявляет — const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; });
4038 Если (Binding)
4040   Вызывает Self->AddMessageForBinding(*Binding, MessageText, MessageType, FMVVMBlueprintPinId())
```

<a id="sym-695153"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddMessageForBinding::__anon3132f4383002

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4037 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddMessageForBinding::__anon3132f4383002(const TSharedRef<FCompilerBinding>& OtherBinding)
```

Лямбда AST · строки 4037–4037

```
4037 Захват лямбды — [BindingHandle]
4037 Возвращает OtherBinding->CompilerBindingHandle == BindingHandle
```

<a id="sym-695154"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4044 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::AddMessage(const FText & MessageText,Compiler::EMessageType MessageType)
```

Передаёт управление Self->AddMessage с аргументами MessageText, MessageType. Сам вызов записан как отдельная инструкция.

AST · строки 4044–4047

```
4046 Вызывает Self->AddMessage(MessageText, MessageType)
```

<a id="sym-695155"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::MarkPrecompileStepInvalid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4049 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::MarkPrecompileStepInvalid()
```

Выполняет присваивание Self->bIsPreCompileStepValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4049–4052

```
4051 Записывает в Self->bIsPreCompileStepValid значение false
```

<a id="sym-695156"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::~FExposedCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4054 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions::FExposedCompiler::~FExposedCompiler()
```

AST · строки 4054–4054

```
4054 Пустое тело функции.
```

<a id="sym-695157"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4073 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 4073–4147

```
4075 Операция — struct FExposedCompiler : Compiler::IMVVMBlueprintViewCompile { FExposedCompiler(FMVVMViewBlueprintCompiler* InSelf, const FCompiledBindingLibraryCompiler::FCompileResult& InCompileResult, UMVVMViewClass* InViewExtension) : Self(InSelf) , CompileResult(InCompileResult) , ViewClass(InViewExtension) {} virtual const UMVVMBlueprintView* GetBlueprintView() const override { return Self->BlueprintView.Get(); } virtual const TMap<FName, UWidget*>& GetWidgetNameToWidgetPointerMap() const override { return Self->WidgetNameToWidgetPointerMap; } virtual TValueOrError<FMVVMVCompiledFieldPath, void> GetFieldPath(FCompiledBindingLibraryCompiler::FFieldPathHandle FieldPath) override { if (FMVVMVCompiledFieldPath* CompiledPath = CompileResult.FieldPaths.Find(FieldPath)) { return MakeValue(*CompiledPath); } else { return MakeError(); } } virtual void AddMessageForBinding(Compiler::FCompilerBindingHandle BindingHandle, const FText& MessageText, Compiler::EMessageType MessageType) const override { const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; }); if (Binding) { Self->AddMessageForBinding(*Binding, MessageText, MessageType, FMVVMBlueprintPinId()); } } virtual void AddMessage(const FText& MessageText, Compiler::EMessageType MessageType) override { Self->AddMessage(MessageText, MessageType); } virtual void MarkCompileStepInvalid() override { Self->bIsCompileStepValid = false; } virtual UMVVMViewClassExtension* CreateViewClassExtension(TSubclassOf<UMVVMViewClassExtension> ExtensionClass) { return Self->CreateViewClassExtension(ExtensionClass, ViewClass); } virtual ~FExposedCompiler() {}; private: FMVVMViewBlueprintCompiler* Self = nullptr; FCompiledBindingLibraryCompiler::FCompileResult CompileResult; UMVVMViewClass* ViewClass = nullptr; }
4137 Объявляет — FExposedCompiler ExposedCompiler(this, CompileResult, ViewExtension);
4139 Перебор — for (TSharedRef<FCompilerExtension>& Extension : ValidExtensions)
4141   Объявляет — UMVVMBlueprintViewExtension* ExtensionPtr = Extension->Extension.Get();
4142   Если (ensure(ExtensionPtr))
4144     Вызывает ExtensionPtr->Compile(&ExposedCompiler, Class, ViewExtension)
```

<a id="sym-695158"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::FExposedCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4077 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::FExposedCompiler(FMVVMViewBlueprintCompiler * InSelf,const FCompiledBindingLibraryCompiler::FCompileResult & InCompileResult,UMVVMViewClass * InViewExtension)
```

AST · строки 4077–4081

```
4078 Инициализирует — : Self(InSelf) , CompileResult(InCompileResult) , ViewClass(InViewExtension)
4081 Пустое тело функции.
```

<a id="sym-695159"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4083 · function

```
const UMVVMBlueprintView * UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::GetBlueprintView() const
```

Возвращает результат Self->BlueprintView.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4083–4086

```
4085 Возвращает Self->BlueprintView.Get()
```

<a id="sym-695160"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::GetWidgetNameToWidgetPointerMap

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4088 · function

```
const TMap<FName,UWidget * > & UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::GetWidgetNameToWidgetPointerMap() const
```

Границы Ctags · строки 4088–4091

```
4090 Возвращает Self->WidgetNameToWidgetPointerMap
```

<a id="sym-695161"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::GetFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4093 · function

```
TValueOrError<FMVVMVCompiledFieldPath,void> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::GetFieldPath(FCompiledBindingLibraryCompiler::FFieldPathHandle FieldPath)
```

AST · строки 4093–4103

```
4095 Если (FMVVMVCompiledFieldPath* CompiledPath = CompileResult.FieldPaths.Find(FieldPath))
4097   Возвращает MakeValue(*CompiledPath)
4099 Иначе
4101   Возвращает MakeError()
```

<a id="sym-695162"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4105 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::AddMessageForBinding(Compiler::FCompilerBindingHandle BindingHandle,const FText & MessageText,Compiler::EMessageType MessageType) const
```

AST · строки 4105–4112

```
4107 Объявляет — const TSharedRef<FCompilerBinding>* Binding = Self->ValidBindings.FindByPredicate([BindingHandle](const TSharedRef<FCompilerBinding>& OtherBinding) { return OtherBinding->CompilerBindingHandle == BindingHandle; });
4108 Если (Binding)
4110   Вызывает Self->AddMessageForBinding(*Binding, MessageText, MessageType, FMVVMBlueprintPinId())
```

<a id="sym-695163"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::AddMessageForBinding::__anon3132f4383102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4107 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::AddMessageForBinding::__anon3132f4383102(const TSharedRef<FCompilerBinding>& OtherBinding)
```

Лямбда AST · строки 4107–4107

```
4107 Захват лямбды — [BindingHandle]
4107 Возвращает OtherBinding->CompilerBindingHandle == BindingHandle
```

<a id="sym-695164"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::AddMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4114 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::AddMessage(const FText & MessageText,Compiler::EMessageType MessageType)
```

Передаёт управление Self->AddMessage с аргументами MessageText, MessageType. Сам вызов записан как отдельная инструкция.

AST · строки 4114–4117

```
4116 Вызывает Self->AddMessage(MessageText, MessageType)
```

<a id="sym-695165"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::MarkCompileStepInvalid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4119 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::MarkCompileStepInvalid()
```

Выполняет присваивание Self->bIsCompileStepValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4119–4122

```
4121 Записывает в Self->bIsCompileStepValid значение false
```

<a id="sym-695166"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::CreateViewClassExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4124 · function

```
UMVVMViewClassExtension * UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::CreateViewClassExtension(TSubclassOf<UMVVMViewClassExtension> ExtensionClass)
```

Возвращает результат Self->CreateViewClassExtension с аргументами ExtensionClass, ViewClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4124–4127

```
4126 Возвращает Self->CreateViewClassExtension(ExtensionClass, ViewClass)
```

<a id="sym-695167"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::~FExposedCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4129 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions::FExposedCompiler::~FExposedCompiler()
```

AST · строки 4129–4129

```
4129 Пустое тело функции.
```

<a id="sym-695168"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileSourceDependencies

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4149 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileSourceDependencies(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 4149–4187

```
4155 Перебор — for (const TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>& DynamicContext : SourceViewModelDynamicCreatorContexts)
4157   Вызывает ensure(DynamicContext->Source)
4158   Вызывает ensure(DynamicContext->ParentSource)
4159   Вызывает DynamicContext->Source->Dependencies.AddUnique(DynamicContext->ParentSource)
4162 Перебор — for (const TSharedRef<FCompilerBinding>& ValidBinding : ValidBindings)
4164   Если (ValidBinding->WritePath)
4166     Перебор — for (const TSharedPtr<FGeneratedReadFieldPathContext>& ReadPath : ValidBinding->ReadPaths)
4169       Если (ensure(ReadPath->Source))
4171         Если (ValidBinding->WritePath->OptionalSource)
4173           Вызывает ReadPath->Source->Dependencies.AddUnique(ValidBinding->WritePath->OptionalSource)
4177         Если (ValidBinding->WritePath->OptionalDependencySource)
4179           Вызывает ValidBinding->WritePath->OptionalDependencySource->Dependencies.AddUnique(ReadPath->Source)
```

<a id="sym-695169"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::SortSourceFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4190 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::SortSourceFields(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 4190–4209

```
4192 Перебор — for (FMVVMViewClass_Source& Source : ViewExtension->Sources)
4194   Перебор — for (const FMVVMViewClass_FieldId& Field : Source.FieldToRegisterTo)
4196     Если (Field.GetFieldId().GetIndex() == INDEX_NONE)
4198       Вызывает AddMessage(LOCTEXT("SortSourceFieldsInvalidId", "Internal error. The id is invalid."), Compiler::EMessageType::Error)
4199       Записывает в bIsCompileStepValid значение false
4200       Переходит к следующей итерации — continue;
4204   Вызывает Source.FieldToRegisterTo.StableSort([](const FMVVMViewClass_FieldId& A, const FMVVMViewClass_FieldId& B) { return A.GetFieldId().GetIndex() < B.GetFieldId().GetIndex(); })
```

<a id="sym-695170"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::SortSourceFields::__anon3132f4383202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4205 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::SortSourceFields::__anon3132f4383202(const FMVVMViewClass_FieldId& A, const FMVVMViewClass_FieldId& B)
```

Лямбда AST · строки 4205–4207

```
4204 Захват лямбды — []
4206 Возвращает A.GetFieldId().GetIndex() < B.GetFieldId().GetIndex()
```

<a id="sym-695171"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4212 · function

```
TValueOrError<FMVVMViewBlueprintCompiler::FGetFieldsResult,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields(const UWidgetBlueprintGeneratedClass * Class,const FMVVMBlueprintPropertyPath & PropertyPath) const
```

AST · строки 4212–4337

```
4214 Объявляет — FGetFieldsResult Result;
4215 Если (!PropertyPath.IsValid())
4217   Вызывает ensureAlwaysMsgf(false, TEXT("Empty property path found. It should have been catch before."))
4218   Возвращает MakeError(FText::GetEmpty())
4221 Объявляет — auto FindSource = [Self = this](const FName PropertyName, FCompilerBindingSource::EType ExpectedType) -> TValueOrError<TSharedPtr<FCompilerBindingSource>, FText> { const TSharedRef<FCompilerBindingSource>* Found = Self->NeededBindingSources.FindByPredicate([PropertyName](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Name == PropertyName; }); if (Found) { if ((*Found)->Type != ExpectedType) { return MakeError(LOCTEXT("NotExpectedSourceType", "Internal error. The source of the path is not of the expected type.")); } return MakeValue(*Found); } // It can be valid to not have a BindingSource, if it's a widget in a WritePath return MakeValue(TSharedPtr<FCompilerBindingSource>()); };
4237 Объявляет — EMVVMBlueprintFieldPathSource FieldPathSource = PropertyPath.GetSource(WidgetBlueprintCompilerContext.WidgetBlueprint());
4238 Объявляет — TArray<UE::MVVM::FMVVMConstFieldVariant> PropertyPathFields = PropertyPath.GetFields(Class);
4239 Объявляет — FGuid ViewModelId = PropertyPath.GetViewModelId();
4240 Объявляет — FName DestinationWidgetName = PropertyPath.GetWidgetName();
4241 Объявляет — bool bIsComponentOnSelf = false;
4242 Если (PropertyPath.IsComponent())
4244   Объявляет — const UWidgetBlueprintGeneratedClass* ComponentOwningWidgetBlueprint = UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(PropertyPath.GetFields(Class), Class);
4245   Записывает в bIsComponentOnSelf значение ComponentOwningWidgetBlueprint == Class
4248 Если (FieldPathSource == EMVVMBlueprintFieldPathSource::SelfContext)
4250   Если (PropertyPathFields.Num() >= 2 && PropertyPathFields[0].IsProperty() && !bIsComponentOnSelf)
4252     Объявляет — FName FieldName = PropertyPathFields[0].GetName();
4253     Если (WidgetNameToWidgetPointerMap.Contains(FieldName))
4255       Записывает в FieldPathSource значение EMVVMBlueprintFieldPathSource::Widget
4256       Записывает в DestinationWidgetName значение FieldName
4257       Вызывает PropertyPathFields.RemoveAt(0)
4259     Иначе
4259       Если (const FMVVMBlueprintViewModelContext* SourceViewModelContext = BlueprintView->FindViewModel(FieldName))
4261         Записывает в FieldPathSource значение EMVVMBlueprintFieldPathSource::ViewModel
4262         Записывает в ViewModelId значение SourceViewModelContext->GetViewModelId()
4263         Вызывает PropertyPathFields.RemoveAt(0)
4269 Выбор ветви — switch (FieldPathSource)
4271   Ветка EMVVMBlueprintFieldPathSource::ViewModel
4273     Объявляет — const FCompilerViewModelCreatorContext* FoundViewModelCreator = ViewModelCreatorContexts.FindByPredicate([ViewModelId](const FCompilerViewModelCreatorContext& Other){ return Other.ViewModelContext.GetViewModelId() == ViewModelId; });
4274     Вызывает check(FoundViewModelCreator)
4275     Объявляет — const FName PropertyName = FoundViewModelCreator->ViewModelContext.GetViewModelName();
4276     Объявляет — const FCompilerUserWidgetProperty* FoundUserWidgetProperty = NeededUserWidgetProperties.FindByPredicate([PropertyName](const FCompilerUserWidgetProperty& Other){ return Other.Name == PropertyName; });
4277     Вызывает check(FoundUserWidgetProperty)
4278     Вызывает check(FoundViewModelCreator->ViewModelContext.GetViewModelClass())
4279     Вызывает check(FoundUserWidgetProperty->AuthoritativeClass == FoundViewModelCreator->ViewModelContext.GetViewModelClass())
4281     Объявляет — TValueOrError<TSharedPtr<FCompilerBindingSource>, FText> FindSourceResult = FindSource(PropertyName, FCompilerBindingSource::EType::ViewModel);
4282     Если (FindSourceResult.HasError())
4284       Возвращает MakeError(FindSourceResult.StealError())
4286     Если (!FindSourceResult.GetValue().IsValid())
4288       Возвращает MakeError(LOCTEXT("ViewModelShouldHaveSource", "Internal error. Viewmodel should have a source."))
4291     Записывает в Result.GeneratedFields значение AppendBaseField(Class, PropertyName, PropertyPathFields)
4292     Записывает в Result.OptionalSource значение FindSourceResult.StealValue()
4293     Выходит из ближайшего цикла или switch — break;
4295   Ветка EMVVMBlueprintFieldPathSource::SelfContext
4297     Объявляет — TValueOrError<TSharedPtr<FCompilerBindingSource>, FText> FindSourceResult = FindSource(WidgetBlueprintCompilerContext.WidgetBlueprint()->GetFName(), FCompilerBindingSource::EType::Self);
4298     Если (FindSourceResult.HasError())
4300       Возвращает MakeError(FindSourceResult.StealError())
4302     Если (!FindSourceResult.GetValue().IsValid())
4304       Возвращает MakeError(LOCTEXT("WidgetBlueprintShouldHaveSource", "Internal error. The blueprint should have a source."))
4307     Записывает в Result.GeneratedFields значение AppendBaseField(Class, FName(), PropertyPathFields)
4308     Записывает в Result.OptionalSource значение FindSourceResult.StealValue()
4309     Выходит из ближайшего цикла или switch — break;
4311   Ветка EMVVMBlueprintFieldPathSource::Widget
4313     Вызывает check(WidgetNameToWidgetPointerMap.Contains(DestinationWidgetName))
4314     Вызывает checkf(!DestinationWidgetName.IsNone(), TEXT("The destination should have been checked and set bAreSourceContextsValid."))
4316     Объявляет — const FCompilerUserWidgetProperty* FoundUserWidgetProperty = NeededUserWidgetProperties.FindByPredicate([DestinationWidgetName](const FCompilerUserWidgetProperty& Other) { return Other.Name == DestinationWidgetName; });
4317     Вызывает check(FoundUserWidgetProperty)
4319     Объявляет — TValueOrError<TSharedPtr<FCompilerBindingSource>, FText> FindSourceResult = bIsComponentOnSelf ? FindSource(WidgetBlueprintCompilerContext.WidgetBlueprint()->GetFName(), FCompilerBindingSource::EType::Self) : FindSource(DestinationWidgetName, FCompilerBindingSource::EType::Widget);
4320     Если (FindSourceResult.HasError())
4322       Возвращает MakeError(FindSourceResult.StealError())
4325     Записывает в Result.GeneratedFields значение bIsComponentOnSelf ? AppendBaseField(Class, FName(), PropertyPathFields) : AppendBaseField(Class, DestinationWidgetName, PropertyPathFields)
4326     Записывает в Result.OptionalSource значение FindSourceResult.StealValue()
4327     Выходит из ближайшего цикла или switch — break;
4329   Ветка default
4330     Вызывает ensureAlwaysMsgf(false, TEXT("Not supported."))
4331     Записывает в Result.GeneratedFields значение AppendBaseField(Class, FName(), PropertyPathFields)
4332     Выходит из ближайшего цикла или switch — break;
4335 Записывает в Result.GeneratedFrom значение FieldPathSource
4336 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-695172"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4222 · function

```
TValueOrError<TSharedPtr<FCompilerBindingSource>,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383302(const FName PropertyName, FCompilerBindingSource::EType ExpectedType)
```

Лямбда AST · строки 4222–4234

```
4221 Захват лямбды — [Self = this]
4223 Объявляет — const TSharedRef<FCompilerBindingSource>* Found = Self->NeededBindingSources.FindByPredicate([PropertyName](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Name == PropertyName; });
4224 Если (Found)
4226   Если ((*Found)->Type != ExpectedType)
4228     Возвращает MakeError(LOCTEXT("NotExpectedSourceType", "Internal error. The source of the path is not of the expected type."))
4230   Возвращает MakeValue(*Found)
4233 Возвращает MakeValue(TSharedPtr<FCompilerBindingSource>())
```

<a id="sym-695173"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383302::__anon3132f4383402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4223 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383302::__anon3132f4383402(const TSharedRef<FCompilerBindingSource>& Other)
```

Лямбда AST · строки 4223–4223

```
4223 Захват лямбды — [PropertyName]
4223 Возвращает Other->Name == PropertyName
```

<a id="sym-695174"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383502

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4273 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383502(const FCompilerViewModelCreatorContext& Other)
```

Лямбда AST · строки 4273–4273

```
4273 Захват лямбды — [ViewModelId]
4273 Возвращает Other.ViewModelContext.GetViewModelId() == ViewModelId
```

<a id="sym-695175"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383602

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4276 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383602(const FCompilerUserWidgetProperty& Other)
```

Лямбда AST · строки 4276–4276

```
4276 Захват лямбды — [PropertyName]
4276 Возвращает Other.Name == PropertyName
```

<a id="sym-695176"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383702

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4316 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields::__anon3132f4383702(const FCompilerUserWidgetProperty& Other)
```

Лямбда AST · строки 4316–4316

```
4316 Захват лямбды — [DestinationWidgetName]
4316 Возвращает Other.Name == DestinationWidgetName
```

<a id="sym-695177"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AppendBaseField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4340 · function

```
TArray<FMVVMConstFieldVariant> UE::MVVM::Private::FMVVMViewBlueprintCompiler::AppendBaseField(const UClass * Class,FName PropertyName,TArray<FMVVMConstFieldVariant> Properties)
```

AST · строки 4340–4351

```
4342 Если (PropertyName.IsNone())
4344   Возвращает Properties
4347 Вызывает check(Class)
4348 Объявляет — FMVVMConstFieldVariant NewProperty = BindingHelper::FindFieldByName(Class, FMVVMBindingName(PropertyName));
4349 Вызывает Properties.Insert(NewProperty, 0)
4350 Возвращает Properties
```

<a id="sym-695178"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFieldContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4354 · function

```
TValueOrError<FMVVMViewBlueprintCompiler::FCreateFieldsResult,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFieldContext(const UWidgetBlueprintGeneratedClass * Class,const FMVVMBlueprintPropertyPath & PropertyPath,bool bForSourceReading) const
```

AST · строки 4354–4390

```
4356 Объявляет — FMVVMViewBlueprintCompiler::FCreateFieldsResult Result;
4360 Объявляет — TValueOrError<FGetFieldsResult, FText> GetFieldResult = GetFields(Class, PropertyPath);
4361 Если (GetFieldResult.HasError())
4363   Возвращает MakeError(GetFieldResult.StealError())
4366 Записывает в Result.GeneratedFrom значение MoveTemp(GetFieldResult.GetValue().GeneratedFrom)
4367 Записывает в Result.OptionalSource значение MoveTemp(GetFieldResult.GetValue().OptionalSource)
4368 Записывает в Result.GeneratedFields значение MoveTemp(GetFieldResult.GetValue().GeneratedFields)
4369 Записывает в Result.bIsComponent значение PropertyPath.IsComponent()
4372 Если (!IsPropertyPathValid(WidgetBlueprintCompilerContext.WidgetBlueprint(), Result.GeneratedFields))
4374   Возвращает MakeError(FText::Format(Private::PropertyPathIsInvalidFormat, PropertyPathToText(Class, BlueprintView.Get(), PropertyPath)))
4378 Объявляет — TValueOrError<TArray<FMVVMConstFieldVariant>, FText> SkeletalGeneratedFieldsResult = FieldPathHelper::GenerateFieldPathList(Result.GeneratedFields, bForSourceReading);
4379 Если (SkeletalGeneratedFieldsResult.HasError())
4381   Возвращает MakeError(FText::Format(Private::CouldNotCreateSourceFieldPathFormat, PropertyPathToText(Class, BlueprintView.Get(), PropertyPath), SkeletalGeneratedFieldsResult.GetError()))
4383 Если (!IsPropertyPathValid(WidgetBlueprintCompilerContext.WidgetBlueprint(), SkeletalGeneratedFieldsResult.GetValue()))
4385   Возвращает MakeError(FText::Format(Private::CouldNotCreateSourceFieldPathFormat, PropertyPathToText(Class, BlueprintView.Get(), PropertyPath), LOCTEXT("NotAValidPropertyPath", "The path is not valid.")))
4387 Записывает в Result.SkeletalGeneratedFields значение SkeletalGeneratedFieldsResult.StealValue()
4389 Возвращает MakeValue(Result)
```

<a id="sym-695179"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4393 · function

```
TValueOrError<TSharedPtr<FMVVMViewBlueprintCompiler::FCompilerNotifyFieldId>,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId(const UWidgetBlueprintGeneratedClass * Class,const TSharedPtr<FGeneratedReadFieldPathContext> & ReadFieldContext)
```

AST · строки 4393–4659

```
4395 Вызывает check(ReadFieldContext->SkeletalGeneratedFields.Num() > 0)
4398 Объявляет — TValueOrError<FieldPathHelper::FParsedNotifyBindingInfo, FText> BindingInfoResult = FieldPathHelper::GetNotifyBindingInfoFromFieldPath(Class, ReadFieldContext->SkeletalGeneratedFields);
4399 Если (BindingInfoResult.HasError())
4401   Возвращает MakeError(BindingInfoResult.StealError())
4404 Объявляет — const FieldPathHelper::FParsedNotifyBindingInfo& BindingInfo = BindingInfoResult.GetValue();
4405 Если (!BindingInfo.NotifyFieldId.IsValid() || ReadFieldContext->Source == nullptr)
4407   Возвращает MakeValue(TSharedPtr<FCompilerNotifyFieldId>())
4411 Объявляет — FCompilerNotifyFieldId Result;
4412 Записывает в Result.NotificationId значение BindingInfo.NotifyFieldId
4413 Записывает в Result.Source значение ReadFieldContext->Source
4414 Вызывает Result.ViewModelDynamic.Reset()
4416 Объявляет — auto GetClassFromField = [](UE::MVVM::FMVVMConstFieldVariant Field) -> const UClass* { if (Field.IsProperty()) { const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Field.GetProperty()); if (ObjectProperty) { return ObjectProperty->PropertyClass; } } else if (Field.IsFunction()) { const FObjectPropertyBase* ReturnValue = CastField<const FObjectPropertyBase>(BindingHelper::GetReturnProperty(Field.GetFunction())); if (ReturnValue) { return ReturnValue->PropertyClass; } } return nullptr; };
4439 Объявляет — bool bIsSelf = ReadFieldContext->Source->Type == FCompilerBindingSource::EType::Self && ReadFieldContext->SkeletalGeneratedFields.Num() > 1;
4440 Объявляет — bool bIsComponentOnSelf = false;
4441 Если (ReadFieldContext->bIsComponent)
4443   Объявляет — const UWidgetBlueprintGeneratedClass* ComponentOwningWidgetBlueprint = UE::MVVM::FieldPathHelper::GetComponentPropertyPathSource(ReadFieldContext->SkeletalGeneratedFields, Class);
4444   Записывает в bIsComponentOnSelf значение ComponentOwningWidgetBlueprint == Class
4447 Объявляет — int32 ViewModelIndexIncludingSource = (bIsSelf || bIsComponentOnSelf) ? BindingInfo.ViewModelIndex + 1 : BindingInfo.ViewModelIndex;
4450 Объявляет — const UClass* ExpectedClass = nullptr;
4451 Если (ViewModelIndexIncludingSource < 1 && BindingInfo.NotifyFieldClass)
4453   Записывает в ExpectedClass значение ReadFieldContext->Source->AuthoritativeClass
4455 Иначе
4455   Если (ViewModelIndexIncludingSource >= 0 && BindingInfo.ViewModelIndex != INDEX_NONE)
4457     Записывает в ExpectedClass значение GetClassFromField(ReadFieldContext->SkeletalGeneratedFields[BindingInfo.ViewModelIndex])
4460 Если (ExpectedClass == nullptr || BindingInfo.NotifyFieldClass == nullptr || !ExpectedClass->IsChildOf(BindingInfo.NotifyFieldClass))
4462   Возвращает MakeError(LOCTEXT("InvalidNotifyFieldClassInternal", "Internal error. The viewmodel class doesn't matches."))
4469 Если (ViewModelIndexIncludingSource >= 1)
4471   Если (!GetDefault<UMVVMDeveloperProjectSettings>()->bAllowLongSourcePath)
4473     Возвращает MakeError(LOCTEXT("DynamicSourceEntryNotSupport", "Long source entry is not supported. Add the viewmodel manually."))
4476   Цикл — for (int32 DynamicIndex = (bIsSelf || bIsComponentOnSelf) && BindingInfo.ViewModelIndex == 0 ? 0 : 1 ; DynamicIndex <= BindingInfo.ViewModelIndex; ++DynamicIndex)
4478     Если (!ReadFieldContext->SkeletalGeneratedFields.IsValidIndex(DynamicIndex))
4480       Возвращает MakeError(LOCTEXT("DynamicSourceEntryInternalIndex", "Internal error. The source index is not valid."))
4483     Объявляет — FName NewSourceName;
4484     Объявляет — FName NewParentSourceName;
4485     Объявляет — FString NewSourcePropertyPath;
4486     Объявляет — const UClass* NewSourceAuthoritativeClass = nullptr;
4488     Объявляет — TStringBuilder<512> PropertyPathBuilder;
4489     Объявляет — TStringBuilder<512> DynamicNameBuilder;
4490     Цикл — for (int32 Index = 0; Index <= DynamicIndex; ++Index)
4492       Если (Index > 0)
4494         Операция — PropertyPathBuilder << TEXT('.')
4495         Операция — DynamicNameBuilder << TEXT('_')
4497       Операция — PropertyPathBuilder << ReadFieldContext->SkeletalGeneratedFields[Index].GetName()
4498       Операция — DynamicNameBuilder << ReadFieldContext->SkeletalGeneratedFields[Index].GetName()
4500       Если (Index == DynamicIndex - 1)
4502         Записывает в NewParentSourceName значение FName(DynamicNameBuilder.ToString())
4506     Записывает в NewSourceName значение FName(DynamicNameBuilder.ToString())
4507     Записывает в NewSourcePropertyPath значение PropertyPathBuilder.ToString()
4509     Объявляет — const UClass* OwnerSkeletalClass = GetClassFromField(ReadFieldContext->SkeletalGeneratedFields[DynamicIndex]);
4510     Если (OwnerSkeletalClass == nullptr)
4512       Возвращает MakeError(LOCTEXT("DVM_GeneratedFieldInvalid", "Internal error. The GeneratedFiled is invalid."))
4514     Записывает в NewSourceAuthoritativeClass значение OwnerSkeletalClass->GetAuthoritativeClass()
4515     Если (NewSourceAuthoritativeClass == nullptr)
4517       Возвращает MakeError(LOCTEXT("DVM_AuthoritativeClassInvalid", "Internal error. No authoritative class."))
4521     Если (bIsComponentOnSelf || bIsSelf)
4523       Записывает в NewParentSourceName значение NewParentSourceName.IsNone() ? Class->ClassGeneratedBy->GetFName() : NewParentSourceName
4527     Объявляет — TSharedPtr<FCompilerBindingSource> ParentBindingSource;
4529     Объявляет — const TSharedRef<FCompilerBindingSource>* FoundParentBindingSource = NeededBindingSources.FindByPredicate([NewParentSourceName](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Name == NewParentSourceName; });
4533     Если (FoundParentBindingSource == nullptr)
4535       Возвращает MakeError(LOCTEXT("DVM_InvalidParentBindingSource", "Internal error. Can't find the parent binding source."))
4537     Записывает в ParentBindingSource значение *FoundParentBindingSource
4542     Объявляет — const TSharedRef<FCompilerBindingSource>* FoundBindingSource = NeededBindingSources.FindByPredicate([NewSourceName](const TSharedRef<FCompilerBindingSource>& Other) { return Other->Name == NewSourceName; });
4546     Если (FoundBindingSource)
4548       Если ((*FoundBindingSource)->Type != FCompilerBindingSource::EType::DynamicViewmodel)
4550         Возвращает MakeError(LOCTEXT("DVM_ViewmodelOfSameName", "The dynamic viewmodel cannot be added. There is already a source with that name."))
4553       Если (!(*FoundBindingSource)->AuthoritativeClass->IsChildOf(NewSourceAuthoritativeClass))
4555         Возвращает MakeError(LOCTEXT("DVM_ExistingNotSameClass", "Internal error. The viewmodel was already added and is not the same type."))
4559     Объявляет — const TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>* FoundViewModelDynamicCreatorContext = SourceViewModelDynamicCreatorContexts.FindByPredicate([NewSourceName](const TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>& Other) { return Other->Source->Name == NewSourceName; });
4563     Если (FoundViewModelDynamicCreatorContext)
4565       Если (FoundBindingSource == nullptr)
4567         Возвращает MakeError(LOCTEXT("DVM_BindingSourceShouldExist", "Internal error. The binding source should exist."))
4569       Если ((*FoundViewModelDynamicCreatorContext)->Source != *FoundBindingSource)
4571         Возвращает MakeError(LOCTEXT("DVM_BindingSourceShouldBeTheSame", "Internal error. The source should be the same."))
4573       Если ((*FoundViewModelDynamicCreatorContext)->ParentSource->Name != NewParentSourceName)
4575         Возвращает MakeError(LOCTEXT("DVM_BindingSourceParentSameName", "Internal error. The parent name should be the same."))
4579     Объявляет — const FCompilerViewModelCreatorContext* FoundViewModelCreatorContext = ViewModelCreatorContexts.FindByPredicate([NewSourceName](const FCompilerViewModelCreatorContext& Other) { return Other.ViewModelContext.GetViewModelName() == NewSourceName; });
4583     Если (FoundViewModelCreatorContext)
4585       Если (FoundBindingSource == nullptr)
4587         Возвращает MakeError(LOCTEXT("DVM_BindingSourceShouldExist", "Internal error. The binding source should exist."))
4589       Если (FoundViewModelCreatorContext->Source != *FoundBindingSource)
4591         Возвращает MakeError(LOCTEXT("DVM_BindingSourceShouldBeTheSame", "Internal error. The source should be the same."))
4593       Если (FoundViewModelDynamicCreatorContext == nullptr)
4595         Возвращает MakeError(LOCTEXT("DVM_DynamicCreatorContextShouldExit", "Internal error. The creator context should exist."))
4597       Если (FoundViewModelCreatorContext->DynamicContext != *FoundViewModelDynamicCreatorContext)
4599         Возвращает MakeError(LOCTEXT("DVM_DynamicContextSHouldBeSame", "Internal error. The creator context should be the same."))
4601       Если (FoundViewModelCreatorContext->ViewModelContext.CreationType != EMVVMBlueprintViewModelContextCreationType::PropertyPath)
4603         Возвращает MakeError(LOCTEXT("DVM_DynamicContextShouldBePropertyPath", "Internal error. The existing creator context should use a property path."))
4605       Если (FoundViewModelCreatorContext->ViewModelContext.ViewModelPropertyPath != NewSourcePropertyPath)
4607         Возвращает MakeError(LOCTEXT("DVM_DynamicContextSamePropertyPath", "Internal error. The existing creator context use the same property path."))
4611     Если (FoundBindingSource && FoundViewModelCreatorContext == nullptr && FoundViewModelDynamicCreatorContext == nullptr)
4613       Возвращает MakeError(LOCTEXT("DVM_MissingDefinition", "Internal error. There are missing definition for the dynamic viewmodel."))
4616     Если (FoundBindingSource)
4618       Записывает в Result.Source значение *FoundBindingSource
4619       Записывает в Result.ViewModelDynamic значение *FoundViewModelDynamicCreatorContext
4620       Переходит к следующей итерации — continue;
4624     Если (!NewSourceAuthoritativeClass->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
4626       Возвращает MakeError(LOCTEXT("DVM_NewDynamicNotViewmodel", "The dynamic viewmodel is not an actual viewmodel."))
4630     Объявляет — TSharedRef<FCompilerBindingSource> NewBindingSource = MakeShared<FCompilerBindingSource>();
4631     Записывает в NewBindingSource->AuthoritativeClass значение NewSourceAuthoritativeClass
4632     Записывает в NewBindingSource->Name значение NewSourceName
4633     Записывает в NewBindingSource->Type значение FCompilerBindingSource::EType::DynamicViewmodel
4634     Записывает в NewBindingSource->bIsOptional значение ParentBindingSource->bIsOptional
4635     Вызывает NeededBindingSources.Add(NewBindingSource)
4637     Записывает в Result.Source значение NewBindingSource
4639     Объявляет — TSharedRef<FCompilerSourceViewModelDynamicCreatorContext> NewViewModelDynamic = MakeShared<FCompilerSourceViewModelDynamicCreatorContext>();
4640     Записывает в NewViewModelDynamic->Source значение NewBindingSource
4641     Записывает в NewViewModelDynamic->ParentSource значение ParentBindingSource
4642     Записывает в NewViewModelDynamic->NotificationId значение FFieldNotificationId(ReadFieldContext->SkeletalGeneratedFields[DynamicIndex].GetName())
4643     Вызывает SourceViewModelDynamicCreatorContexts.Add(NewViewModelDynamic)
4645     Записывает в Result.ViewModelDynamic значение NewViewModelDynamic
4647     Объявляет — FCompilerViewModelCreatorContext& NewViewModelCreatorContext = ViewModelCreatorContexts.AddDefaulted_GetRef();
4648     Записывает в NewViewModelCreatorContext.ViewModelContext значение FMVVMBlueprintViewModelContext(NewSourceAuthoritativeClass, NewSourceName)
4649     Записывает в NewViewModelCreatorContext.ViewModelContext.bCreateSetterFunction значение false
4650     Записывает в NewViewModelCreatorContext.ViewModelContext.bOptional значение NewBindingSource->bIsOptional
4651     Записывает в NewViewModelCreatorContext.ViewModelContext.CreationType значение EMVVMBlueprintViewModelContextCreationType::PropertyPath
4652     Записывает в NewViewModelCreatorContext.ViewModelContext.ViewModelPropertyPath значение NewSourcePropertyPath
4653     Записывает в NewViewModelCreatorContext.Source значение NewBindingSource
4654     Записывает в NewViewModelCreatorContext.DynamicContext значение NewViewModelDynamic
4658 Возвращает MakeValue(MakeShared<FCompilerNotifyFieldId>(Result))
```

<a id="sym-695180"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383802

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4417 · function

```
const UClass * UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383802(UE::MVVM::FMVVMConstFieldVariant Field)
```

Лямбда AST · строки 4417–4435

```
4416 Захват лямбды — []
4418 Если (Field.IsProperty())
4420   Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Field.GetProperty());
4421   Если (ObjectProperty)
4423     Возвращает ObjectProperty->PropertyClass
4426 Иначе
4426   Если (Field.IsFunction())
4428     Объявляет — const FObjectPropertyBase* ReturnValue = CastField<const FObjectPropertyBase>(BindingHelper::GetReturnProperty(Field.GetFunction()));
4429     Если (ReturnValue)
4431       Возвращает ReturnValue->PropertyClass
4434 Возвращает nullptr
```

<a id="sym-695181"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383902

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4530 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383902(const TSharedRef<FCompilerBindingSource>& Other)
```

Лямбда AST · строки 4530–4532

```
4529 Захват лямбды — [NewParentSourceName]
4531 Возвращает Other->Name == NewParentSourceName
```

<a id="sym-695182"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383a02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4543 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383a02(const TSharedRef<FCompilerBindingSource>& Other)
```

Лямбда AST · строки 4543–4545

```
4542 Захват лямбды — [NewSourceName]
4544 Возвращает Other->Name == NewSourceName
```

<a id="sym-695183"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383b02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4560 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383b02(const TSharedRef<FCompilerSourceViewModelDynamicCreatorContext>& Other)
```

Лямбда AST · строки 4560–4562

```
4559 Захват лямбды — [NewSourceName]
4561 Возвращает Other->Source->Name == NewSourceName
```

<a id="sym-695184"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383c02

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4580 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId::__anon3132f4383c02(const FCompilerViewModelCreatorContext& Other)
```

Лямбда AST · строки 4580–4582

```
4579 Захват лямбды — [NewSourceName]
4581 Возвращает Other.ViewModelContext.GetViewModelName() == NewSourceName
```

<a id="sym-695185"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewClassExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4661 · function

```
UMVVMViewClassExtension * UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewClassExtension(TSubclassOf<UMVVMViewClassExtension> ExtensionClass,UMVVMViewClass * ViewClass)
```

AST · строки 4661–4671

```
4663 Если (ensure(ExtensionClass.Get()))
4665   Объявляет — UObject* ExtensionObj = NewObject<UObject>(ViewClass, ExtensionClass.Get(), NAME_None);
4666   Объявляет — UMVVMViewClassExtension* Extension = CastChecked<UMVVMViewClassExtension>(ExtensionObj);
4667   Вызывает ViewClass->ViewClassExtensions.Add(Extension)
4668   Возвращает Extension
4670 Возвращает nullptr
```

<a id="sym-695186"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::IsPropertyPathValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4673 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::IsPropertyPathValid(const UBlueprint * Context,TArrayView<const FMVVMConstFieldVariant> PropertyPath)
```

AST · строки 4673–4722

```
4675 Объявляет — const UStruct* CurrentContainer = Context->GeneratedClass ? Context->GeneratedClass : Context->SkeletonGeneratedClass;
4676 Объявляет — int32 PathLength = PropertyPath.Num();
4677 Цикл — for (int32 Index = 0; Index < PathLength; Index++)
4679   Объявляет — const FMVVMConstFieldVariant& Field = PropertyPath[Index];
4681   Если (CurrentContainer == nullptr)
4683     Возвращает false
4685   Если (Field.IsEmpty())
4687     Возвращает false
4689   Если (Field.IsProperty())
4691     Если (Field.GetProperty() == nullptr)
4693       Возвращает false
4696     Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsPropertyAllowed(Context, CurrentContainer, Field.GetProperty()))
4698       Возвращает false
4701   Если (Field.IsFunction())
4703     Если (Field.GetFunction() == nullptr)
4705       Возвращает false
4707     Объявляет — const UClass* CurrentContainerAsClass = Cast<const UClass>(CurrentContainer);
4708     Если (CurrentContainerAsClass == nullptr)
4710       Возвращает false
4712     Если (!GetDefault<UMVVMDeveloperProjectSettings>()->IsFunctionAllowed(Context, CurrentContainerAsClass, Field.GetFunction()))
4714       Возвращает false
4718   Объявляет — TValueOrError<const UStruct*, void> FieldAsContainerResult = UE::MVVM::FieldPathHelper::GetFieldAsContainer(Field);
4719   Записывает в CurrentContainer значение FieldAsContainerResult.HasValue() ? FieldAsContainerResult.GetValue() : nullptr
4721 Возвращает true
```

<a id="sym-695187"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CanBeSetInNative

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4724 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::CanBeSetInNative(TArrayView<const FMVVMConstFieldVariant> PropertyPath)
```

AST · строки 4724–4758

```
4726 Цикл — for (int32 Index = PropertyPath.Num() - 1; Index >= 0; --Index)
4728   Объявляет — const FMVVMConstFieldVariant& Variant = PropertyPath[Index];
4730   Если (Variant.IsFunction())
4732     Возвращает true
4736   Если (Variant.IsProperty())
4739     Если (const FObjectPropertyBase* PropertyBase = CastField<const FObjectPropertyBase>(Variant.GetProperty()))
4741       Объявляет — bool bLastPath = Index >= PropertyPath.Num() - 1;
4742       Если (!bLastPath)
4744         Возвращает true
4748     Если (Cast<UBlueprintGeneratedClass>(Variant.GetProperty()->GetOwnerStruct()))
4750       Если (Variant.GetProperty()->HasMetaData(FName("FieldNotify")) || Variant.GetProperty()->HasAnyPropertyFlags(CPF_Net))
4752         Возвращает false
4757 Возвращает true
```

<a id="sym-695188"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::MakeWriteFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4760 · function

```
TSharedRef<FMVVMViewBlueprintCompiler::FGeneratedWriteFieldPathContext> UE::MVVM::Private::FMVVMViewBlueprintCompiler::MakeWriteFieldPath(EMVVMBlueprintFieldPathSource GeneratedFrom,TArray<UE::MVVM::FMVVMConstFieldVariant> && GeneratedFields,TArray<UE::MVVM::FMVVMConstFieldVariant> && SkeletalGeneratedFields)
```

AST · строки 4760–4769

```
4762 Объявляет — TSharedRef<FGeneratedWriteFieldPathContext> WriteFieldPath = MakeShared<FGeneratedWriteFieldPathContext>();
4764 Записывает в WriteFieldPath->GeneratedFields значение MoveTemp(GeneratedFields)
4765 Записывает в WriteFieldPath->SkeletalGeneratedFields значение MoveTemp(SkeletalGeneratedFields)
4766 Записывает в WriteFieldPath->GeneratedFrom значение GeneratedFrom
4767 Записывает в WriteFieldPath->bCanBeSetInNative значение CanBeSetInNative(WriteFieldPath->SkeletalGeneratedFields)
4768 Возвращает WriteFieldPath
```

<a id="sym-695189"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::TestGenerateSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.cpp, строка 4771 · function

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::TestGenerateSetter(const UBlueprint * Context,FStringView ObjectName,FStringView FieldPath,FStringView FunctionName)
```

AST · строки 4771–4815

```
4773 Ветка препроцессора — #if UE_BUILD_DEVELOPMENT || UE_BUILD_DEBUG
4774   Объявляет — UWidgetBlueprint* WidgetBlueprint = nullptr;
4776   Объявляет — UObject* FoundObject = FindObject<UObject>(nullptr, ObjectName.GetData(), EFindObjectFlags::None);
4777   Записывает в WidgetBlueprint значение Cast<UWidgetBlueprint>(FoundObject)
4780   Если (WidgetBlueprint == nullptr)
4782     Завершает вызов без значения
4785   Объявляет — UWidgetBlueprintGeneratedClass* NewSkeletonClass = Cast<UWidgetBlueprintGeneratedClass>(WidgetBlueprint->SkeletonGeneratedClass);
4786   Объявляет — TValueOrError<TArray<FMVVMConstFieldVariant>, FText> SkeletalSetterPathResult = FieldPathHelper::GenerateFieldPathList(NewSkeletonClass, FieldPath, false);
4787   Если (SkeletalSetterPathResult.HasError())
4789     Завершает вызов без значения
4791   Если (!IsPropertyPathValid(Context, SkeletalSetterPathResult.GetValue()))
4793     Завершает вызов без значения
4796   Объявляет — UEdGraph* GeneratedSetterGraph = UE::MVVM::FunctionGraphHelper::CreateFunctionGraph(WidgetBlueprint, FunctionName, EFunctionFlags::FUNC_None, TEXT(""), false);
4797   Если (GeneratedSetterGraph == nullptr)
4799     Завершает вызов без значения
4802   Объявляет — const FProperty* SetterProperty = nullptr;
4803   Если (SkeletalSetterPathResult.GetValue().Num() > 0 && ensure(SkeletalSetterPathResult.GetValue().Last().IsProperty()))
4805     Записывает в SetterProperty значение SkeletalSetterPathResult.GetValue().Last().GetProperty()
4807   Если (SetterProperty == nullptr)
4809     Завершает вызов без значения
4812   Вызывает UE::MVVM::FunctionGraphHelper::AddFunctionArgument(GeneratedSetterGraph, SetterProperty, "NewValue")
4813   Вызывает UE::MVVM::FunctionGraphHelper::GenerateSetter(WidgetBlueprint, GeneratedSetterGraph, SkeletalSetterPathResult.GetValue())
```

<a id="sym-695190"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FMVVMViewBlueprintCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 53 · prototype

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::FMVVMViewBlueprintCompiler(FWidgetBlueprintCompilerContext & InCreationContext,UMVVMBlueprintView * BlueprintView)
```

[Разбор связанной реализации](symbols-0696.md#sym-695046)

<a id="sym-695191"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetCompilerContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 55 · function

```
FWidgetBlueprintCompilerContext & UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetCompilerContext()
```

Границы Ctags · строки 55–58

```
57 Возвращает WidgetBlueprintCompilerContext
```

<a id="sym-695192"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 60 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddExtension(UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695058)

<a id="sym-695193"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 61 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CleanOldData(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

[Разбор связанной реализации](symbols-0696.md#sym-695059)

<a id="sym-695194"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 64 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::GatherGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695062)

Комментарий исходника

```
Update the list of compiler generated variables to be created by the kismet compiler
```

<a id="sym-695195"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateVariables

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 67 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateVariables(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695065)

Комментарий исходника

```
Generate variable and public function in the Skeleton class and the generated class
```

<a id="sym-695196"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 69 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFunctions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695080)

Комментарий исходника

```
Generate function that are hidden from the user (not on the Skeleton class).
```

<a id="sym-695197"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 72 · prototype

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompile(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695091)

Комментарий исходника

```
Add all the field path and the bindings to the library compiler.
```

<a id="sym-695198"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 74 · prototype

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::Compile(UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695092)

Комментарий исходника

```
Compile the library and fill the view and viewclass
```

<a id="sym-695199"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetGeneratedFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 77 · prototype

```
TArray<FName> UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetGeneratedFunctions() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695094)

Комментарий исходника

```
Get the list of generated function during the compilation process.
```

<a id="sym-695200"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::TestGenerateSetter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 79 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::TestGenerateSetter(const UBlueprint * Context,FStringView ObjectName,FStringView FieldPath,FStringView FunctionName)
```

[Разбор связанной реализации](symbols-0696.md#sym-695189)

<a id="sym-695201"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AreStepsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 82 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::AreStepsValid() const
```

AST · строки 82–85

```
84 Возвращает bIsGatherGeneratedVariablesStepValid && bIsCreateVariableStepValid && bIsCreateFunctionsStepValid && bIsPreCompileStepValid && bIsCompileStepValid
```

<a id="sym-695202"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWidgetMap

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 88 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWidgetMap(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695066)

Комментарий исходника

```
GatherGeneratedVariables
```

<a id="sym-695203"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateBindingList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 89 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateBindingList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695067)

<a id="sym-695204"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateEventList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 90 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateEventList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695068)

<a id="sym-695205"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateConditionList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 91 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateConditionList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695069)

<a id="sym-695206"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateExtensionList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 92 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateExtensionList(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695070)

<a id="sym-695207"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 93 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateRequiredProperties(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695071)

<a id="sym-695208"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreatePublicFunctionsDeclaration

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 96 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreatePublicFunctionsDeclaration(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695079)

Комментарий исходника

```
CreateVariables
```

<a id="sym-695209"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 99 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeBindings(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695081)

Комментарий исходника

```
CreateFuntions
```

<a id="sym-695210"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 100 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeEvents(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695082)

<a id="sym-695211"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 101 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeConditions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695083)

<a id="sym-695212"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 102 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateWriteFieldContexts(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695084)

<a id="sym-695213"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewModelSetters

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 103 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewModelSetters(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695087)

<a id="sym-695214"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateIntermediateGraphFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 104 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateIntermediateGraphFunctions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695088)

<a id="sym-695215"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeAsyncFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 105 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CategorizeAsyncFunctions(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695090)

<a id="sym-695216"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixCompilerBindingSelfSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 108 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixCompilerBindingSelfSource(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695107)

Комментарий исходника

```
PreCompile
```

<a id="sym-695217"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddWarningForPropertyWithMVVMAndLegacyBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 109 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddWarningForPropertyWithMVVMAndLegacyBinding(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695108)

<a id="sym-695218"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 110 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::FixFieldPathContext(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695095)

<a id="sym-695219"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 111 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateReadFieldContexts(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695100)

<a id="sym-695220"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateCreatorContentFromBindingSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 112 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateCreatorContentFromBindingSource(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695105)

<a id="sym-695221"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewModelCreatorContexts

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 113 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewModelCreatorContexts(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695109)

<a id="sym-695222"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 114 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileBindings(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695115)

<a id="sym-695223"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 115 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileEvents(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695130)

<a id="sym-695224"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 116 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileConditions(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695135)

<a id="sym-695225"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 117 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileViewExtensions(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695139)

<a id="sym-695226"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileSourceDependencies

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 118 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::PreCompileSourceDependencies(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695168)

<a id="sym-695227"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 121 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileSources(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695110)

Комментарий исходника

```
Compile
```

<a id="sym-695228"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 122 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileBindings(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695121)

<a id="sym-695229"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 123 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvaluateSources(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695126)

<a id="sym-695230"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 124 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileEvents(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695131)

<a id="sym-695231"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 125 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileConditions(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695136)

<a id="sym-695232"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 126 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::CompileViewExtensions(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695157)

<a id="sym-695233"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::SortSourceFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 127 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::SortSourceFields(const FCompiledBindingLibraryCompiler::FCompileResult & CompileResult,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0696.md#sym-695169)

<a id="sym-695234"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FCompilerBinding::FKey::FKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 303 · prototype

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::FCompilerBinding::FKey::FKey()
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695235"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FCompilerBinding::FKey::FKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 304 · function

```
UE::MVVM::Private::FMVVMViewBlueprintCompiler::FCompilerBinding::FKey::FKey(int32 InIndex,bool bInForward)
```

AST · строки 304–307

```
305 Инициализирует — : ViewBindingIndex(InIndex) , bIsForwardBinding(bInForward)
307 Пустое тело функции.
```

<a id="sym-695236"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::FCompilerBinding::FKey::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 308 · function

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::FCompilerBinding::FKey::operator ==(const FKey & Other) const
```

AST · строки 308–311

```
310 Возвращает ViewBindingIndex == Other.ViewBindingIndex && bIsForwardBinding == Other.bIsForwardBinding
```

<a id="sym-695237"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 398 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessage(const FText & MessageText,Compiler::EMessageType MessageType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695047)

<a id="sym-695238"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 399 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessages(TArrayView<TWeakPtr<FCompilerBinding>> Bindings,TArrayView<TWeakPtr<FCompilerEvent>> Events,const FText & MessageText,Compiler::EMessageType MessageType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695048)

<a id="sym-695239"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 400 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding(const TSharedPtr<FCompilerBinding> & Binding,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695049)

<a id="sym-695240"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 401 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForBinding(const FMVVMBlueprintViewBinding & Binding,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695051)

<a id="sym-695241"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 402 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent(const TSharedPtr<FCompilerEvent> & Event,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695052)

<a id="sym-695242"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 403 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForEvent(const UMVVMBlueprintViewEvent * Event,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695053)

<a id="sym-695243"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 404 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition(const TSharedPtr<FCompilerCondition> & Condition,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695054)

<a id="sym-695244"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 405 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForCondition(const UMVVMBlueprintViewCondition * Condition,const FText & MessageText,Compiler::EMessageType MessageType,const FMVVMBlueprintPinId & PinId) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695055)

<a id="sym-695245"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 406 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel(const FMVVMBlueprintViewModelContext & ViewModel,const FText & Message,Compiler::EMessageType MessageType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695056)

<a id="sym-695246"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 407 · prototype

```
void UE::MVVM::Private::FMVVMViewBlueprintCompiler::AddMessageForViewModel(const FText & ViewModelDisplayName,const FText & Message,Compiler::EMessageType MessageType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695057)

<a id="sym-695247"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 423 · prototype

```
TValueOrError<FGetFieldsResult,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::GetFields(const UWidgetBlueprintGeneratedClass * Class,const FMVVMBlueprintPropertyPath & PropertyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-695248"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFieldContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 424 · prototype

```
TValueOrError<FCreateFieldsResult,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateFieldContext(const UWidgetBlueprintGeneratedClass * Class,const FMVVMBlueprintPropertyPath & PropertyPath,bool bForSourceReading) const
```

Реализация для этой записи пока не установлена.

<a id="sym-695249"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 425 · prototype

```
TValueOrError<TSharedPtr<FCompilerNotifyFieldId>,FText> UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateNotifyFieldId(const UWidgetBlueprintGeneratedClass * Class,const TSharedPtr<FGeneratedReadFieldPathContext> & ReadFieldContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-695250"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewClassExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 427 · prototype

```
UMVVMViewClassExtension * UE::MVVM::Private::FMVVMViewBlueprintCompiler::CreateViewClassExtension(TSubclassOf<UMVVMViewClassExtension> ExtensionClass,UMVVMViewClass * ViewClass)
```

[Разбор связанной реализации](symbols-0696.md#sym-695185)

<a id="sym-695251"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::AppendBaseField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 429 · prototype

```
TArray<FMVVMConstFieldVariant> UE::MVVM::Private::FMVVMViewBlueprintCompiler::AppendBaseField(const UClass * Class,FName PropertyName,TArray<FMVVMConstFieldVariant> Properties)
```

[Разбор связанной реализации](symbols-0696.md#sym-695177)

<a id="sym-695252"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::IsPropertyPathValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 430 · prototype

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::IsPropertyPathValid(const UBlueprint * Context,TArrayView<const FMVVMConstFieldVariant> PropertyPath)
```

[Разбор связанной реализации](symbols-0696.md#sym-695186)

<a id="sym-695253"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::CanBeSetInNative

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 431 · prototype

```
bool UE::MVVM::Private::FMVVMViewBlueprintCompiler::CanBeSetInNative(TArrayView<const FMVVMConstFieldVariant> PropertyPath)
```

[Разбор связанной реализации](symbols-0696.md#sym-695187)

<a id="sym-695254"></a>

## UE::MVVM::Private::FMVVMViewBlueprintCompiler::MakeWriteFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMViewBlueprintCompiler.h, строка 432 · prototype

```
TSharedRef<FGeneratedWriteFieldPathContext> UE::MVVM::Private::FMVVMViewBlueprintCompiler::MakeWriteFieldPath(EMVVMBlueprintFieldPathSource GeneratedFrom,TArray<UE::MVVM::FMVVMConstFieldVariant> && GeneratedFields,TArray<UE::MVVM::FMVVMConstFieldVariant> && SkeletalGeneratedFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-695255"></a>

## UE::MVVM::Private::GetPathSourceText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 46 · function

```
FText UE::MVVM::Private::GetPathSourceText(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & Path)
```

AST · строки 46–69

```
48 Выбор ветви — switch (Path.GetSource(WidgetBlueprint))
50   Ветка EMVVMBlueprintFieldPathSource::SelfContext
52     Возвращает FText::FromString(WidgetBlueprint->GetFriendlyName())
54   Ветка EMVVMBlueprintFieldPathSource::ViewModel
56     Объявляет — UMVVMWidgetBlueprintExtension_View* ExtensionView = UMVVMWidgetBlueprintExtension_View::GetExtension<UMVVMWidgetBlueprintExtension_View>(WidgetBlueprint);
57     Объявляет — UMVVMBlueprintView* BlueprintView = ExtensionView ? ExtensionView->GetBlueprintView() : nullptr;
58     Объявляет — const FMVVMBlueprintViewModelContext* ViewModel = BlueprintView ? BlueprintView->FindViewModel(Path.GetViewModelId()) : nullptr;
59     Возвращает ViewModel ? ViewModel->GetDisplayName() : LOCTEXT("None", "<None>")
61   Ветка EMVVMBlueprintFieldPathSource::Widget
63     Объявляет — UWidgetTree* WidgetTree = WidgetBlueprint ? WidgetBlueprint->WidgetTree.Get() : nullptr;
64     Объявляет — UWidget* FoundWidget = WidgetTree ? WidgetTree->FindWidget(Path.GetWidgetName()) : nullptr;
65     Возвращает FoundWidget ? FoundWidget->GetLabelText() : FText::FromName(Path.GetWidgetName())
68 Возвращает FText::GetEmpty()
```

<a id="sym-695256"></a>

## UE::MVVM::Private::GetContextText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 72 · function

```
FText UE::MVVM::Private::GetContextText(const FMVVMBlueprintViewDiffDetails & Details,TViewProperty NewProperty,TViewProperty OldProperty)
```

AST · строки 72–105

```
74 Объявляет — FText NewContext;
75 Объявляет — FText OldContext;
77 Если (std::is_same_v<TViewProperty, FMVVMBlueprintViewBinding*>)
79   Записывает в NewContext значение NewProperty != nullptr ? GetPathSourceText(Details.NewBlueprint, NewProperty->DestinationPath) : FText::GetEmpty()
80   Записывает в OldContext значение OldProperty != nullptr ? GetPathSourceText(Details.OldBlueprint, OldProperty->DestinationPath) : FText::GetEmpty()
82 Иначе
82   Если (std::is_same_v<TViewProperty, const UMVVMBlueprintViewCondition*>)
84     Записывает в NewContext значение NewProperty != nullptr ? GetPathSourceText(Details.NewBlueprint, NewProperty->GetConditionPath()) : FText::GetEmpty()
85     Записывает в OldContext значение OldProperty != nullptr ? GetPathSourceText(Details.OldBlueprint, OldProperty->GetConditionPath()) : FText::GetEmpty()
87   Иначе
87     Если (std::is_same_v<TViewProperty, const UMVVMBlueprintViewEvent*>)
89       Записывает в NewContext значение NewProperty != nullptr ? GetPathSourceText(Details.NewBlueprint, NewProperty->GetEventPath()) : FText::GetEmpty()
90       Записывает в OldContext значение OldProperty != nullptr ? GetPathSourceText(Details.OldBlueprint, OldProperty->GetEventPath()) : FText::GetEmpty()
95 Если (NewContext.IsEmpty())
97   Возвращает OldContext
99 Иначе
99   Если (OldContext.IsEmpty() || NewContext.EqualTo(OldContext))
101     Возвращает NewContext
104 Возвращает FText::GetEmpty()
```

<a id="sym-695257"></a>

## UE::MVVM::Private::ApplyDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 108 · function

```
void UE::MVVM::Private::ApplyDiff(const FMVVMBlueprintViewDiffDetails & Details,TViewProperty NewProperty,TViewProperty OldProperty,EDiffType::Category Category,const FText & DisplayString)
```

AST · строки 108–145

```
110 Объявляет — FDiffSingleResult Diff;
111 Записывает в Diff.Category значение Category
112 Записывает в Diff.Object1 значение Details.NewBlueprintView
113 Записывает в Diff.Object2 значение Details.OldBlueprintView
114 Записывает в Diff.DisplayString значение DisplayString
116 Если (!DiffCustomObjectProvider.IsValid())
118   Записывает в Diff.Diff значение EDiffType::OBJECT_PROPERTY
120 Иначе
122   Записывает в Diff.Diff значение EDiffType::CUSTOM_OBJECT
124   Если (std::is_same_v<TViewProperty, FMVVMBlueprintViewBinding*>)
126     Объявляет — const FGuid NewId = NewProperty ? NewProperty->BindingId : FGuid();
127     Объявляет — const FGuid OldId = OldProperty ? OldProperty->BindingId : FGuid();
128     Записывает в Diff.CustomProperty значение DiffCustomObjectProvider->CreatePropertyBindingDiff(NewId, OldId)
130   Иначе
130     Если (std::is_same_v<TViewProperty, FMVVMBlueprintPin>)
132       Записывает в Diff.CustomProperty значение DiffCustomObjectProvider->CreatePropertyParameterDiff(NewProperty.GetId(), OldProperty.GetId())
134     Иначе
134       Если (std::is_same_v<TViewProperty, const UMVVMBlueprintViewCondition*>)
136         Записывает в Diff.CustomProperty значение DiffCustomObjectProvider->CreatePropertyConditionDiff(NewProperty, OldProperty)
138       Иначе
138         Если (std::is_same_v<TViewProperty, const UMVVMBlueprintViewEvent*>)
140           Записывает в Diff.CustomProperty значение DiffCustomObjectProvider->CreatePropertyEventDiff(NewProperty, OldProperty)
144 Вызывает Details.ResultsPtr->Add(Diff)
```

<a id="sym-695258"></a>

## UE::MVVM::Private::DiffPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 148 · function

```
bool UE::MVVM::Private::DiffPropertyPath(FMVVMBlueprintViewDiffDetails & Details,TViewProperty NewProperty,TViewProperty OldProperty,const FMVVMBlueprintPropertyPath & OldPath,const FMVVMBlueprintPropertyPath & NewPath,EMVVMBindingPropertyPathType Type)
```

AST · строки 148–179

```
150 Если (OldPath == NewPath)
152   Возвращает false
154 Объявляет — FText TypeText;
155 Выбор ветви — switch (Type)
157   Ветка EMVVMBindingPropertyPathType::Source
158     Записывает в TypeText значение FText::FromString(TEXT("Source"))
159     Выходит из ближайшего цикла или switch — break;
160   Ветка EMVVMBindingPropertyPathType::Destination
161     Записывает в TypeText значение FText::FromString(TEXT("Destination"))
162     Выходит из ближайшего цикла или switch — break;
163   Ветка EMVVMBindingPropertyPathType::Event
164     Записывает в TypeText значение FText::FromString(TEXT("Event"))
165     Выходит из ближайшего цикла или switch — break;
166   Ветка EMVVMBindingPropertyPathType::Condition
167     Записывает в TypeText значение FText::FromString(TEXT("Condition"))
168     Выходит из ближайшего цикла или switch — break;
171 Объявляет — FFormatNamedArguments Args;
172 Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewProperty, OldProperty))
173 Вызывает Args.Add(TEXT("Type"), TypeText)
174 Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_ChangedPathDisplay", "[{Context}] {Type} changed"), Args);
176 Вызывает ApplyDiff(Details, NewProperty, OldProperty, EDiffType::MODIFICATION, DisplayString)
178 Возвращает true
```

<a id="sym-695259"></a>

## UE::MVVM::Private::DiffPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 182 · function

```
void UE::MVVM::Private::DiffPins(FMVVMBlueprintViewDiffDetails & Details,const TMap<FString,FPinPair> & OldPins,const TMap<FString,FPinPair> & NewPins,const FText & ContextText)
```

AST · строки 182–245

```
186 Перебор — for (TPair<FString, FPinPair> Pair : OldPins)
188   Объявляет — const FPinPair* NewPinPairPtr = NewPins.Find(Pair.Key);
191   Если (NewPinPairPtr == nullptr)
193     Переходит к следующей итерации — continue;
196   Объявляет — const FPinPair& OldPinPair = Pair.Value;
197   Объявляет — const FPinPair& NewPinPair = *NewPinPairPtr;
199   Объявляет — const FMVVMBlueprintPin& OldPin = OldPinPair.Key;
200   Объявляет — const FMVVMBlueprintPin& NewPin = NewPinPair.Key;
202   Объявляет — UEdGraphPin* OldGraphPin = OldPinPair.Value;
203   Объявляет — UEdGraphPin* NewGraphPin = NewPinPair.Value;
205   Объявляет — FString OldPinValue;
206   Если (OldPin.UsedPathAsValue())
208     Записывает в OldPinValue значение OldPin.GetPath().ToString(Details.OldBlueprint, true, false)
210   Иначе
212     Записывает в OldPinValue значение OldPin.GetValueAsString(Details.OldBlueprint ? Details.OldBlueprint->SkeletonGeneratedClass : nullptr)
215   Объявляет — FString NewPinValue;
216   Если (NewPin.UsedPathAsValue())
218     Записывает в NewPinValue значение NewPin.GetPath().ToString(Details.NewBlueprint, true, false)
220   Иначе
222     Записывает в NewPinValue значение NewPin.GetValueAsString(Details.NewBlueprint ? Details.NewBlueprint->SkeletonGeneratedClass : nullptr)
225   Если (OldPinValue != NewPinValue)
227     Объявляет — FText PinDisplayName;
228     Если (OldGraphPin != nullptr)
230       Записывает в PinDisplayName значение OldGraphPin->GetDisplayName()
232     Иначе
234       Записывает в PinDisplayName значение FText::FromString(OldPin.GetId().ToString())
237     Объявляет — FFormatNamedArguments Args;
238     Вызывает Args.Add(TEXT("Context"), ContextText)
239     Вызывает Args.Add(TEXT("PinName"), PinDisplayName)
240     Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_ChangedPinDisplay", "[{Context}] Pin \"{PinName}\" changed"), Args);
242     Вызывает ApplyDiff(Details, NewPin, OldPin, EDiffType::MODIFICATION, DisplayString)
```

<a id="sym-695260"></a>

## UE::MVVM::Private::DiffBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 247 · function

```
void UE::MVVM::Private::DiffBindings(FMVVMBlueprintViewDiffDetails & Details)
```

AST · строки 247–388

```
249 Объявляет — TSet<FGuid> OldBindings;
250 Объявляет — TSet<FGuid> NewBindings;
251 Объявляет — TMap<FGuid, FMVVMBlueprintViewBinding> OldBindingMap;
252 Объявляет — TMap<FGuid, FMVVMBlueprintViewBinding> NewBindingMap;
254 Если (Details.OldBlueprintView != nullptr)
256   Перебор — for (const FMVVMBlueprintViewBinding& OldBinding : Details.OldBlueprintView->GetBindings())
258     Вызывает OldBindings.Add(OldBinding.BindingId)
259     Вызывает OldBindingMap.Add(OldBinding.BindingId, OldBinding)
263 Если (Details.NewBlueprintView != nullptr)
265   Перебор — for (const FMVVMBlueprintViewBinding& NewBinding : Details.NewBlueprintView->GetBindings())
267     Вызывает NewBindings.Add(NewBinding.BindingId)
268     Вызывает NewBindingMap.Add(NewBinding.BindingId, NewBinding)
272 Объявляет — const TSet<FGuid> SharedBindings = OldBindings.Intersect(NewBindings);
273 Объявляет — const TSet<FGuid> AddedBindings = NewBindings.Difference(OldBindings);
274 Объявляет — const TSet<FGuid> RemovedBindings = OldBindings.Difference(NewBindings);
276 Перебор — for (const FGuid& Id: AddedBindings)
278   Объявляет — FMVVMBlueprintViewBinding* NewBinding = NewBindingMap.Find(Id);
279   Объявляет — FMVVMBlueprintViewBinding* OldBinding = nullptr;
280   Если (!ensure(NewBinding != nullptr))
282     Переходит к следующей итерации — continue;
285   Объявляет — FFormatNamedArguments Args;
286   Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewBinding, OldBinding))
287   Вызывает Args.Add(TEXT("BindingName"), Details.NewBlueprint ? FText::FromString(NewBinding->GetDisplayNameString(Details.NewBlueprint, true)) : FText::GetEmpty())
288   Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_AddedBindingDisplay", "[{Context}] Added Binding \"{BindingName}\""), Args);
290   Вызывает ApplyDiff(Details, NewBinding, OldBinding, EDiffType::ADDITION, DisplayString)
293 Перебор — for (const FGuid& Id: RemovedBindings)
295   Объявляет — FMVVMBlueprintViewBinding* OldBinding = OldBindingMap.Find(Id);
296   Объявляет — FMVVMBlueprintViewBinding* NewBinding = nullptr;
297   Если (!ensure(OldBinding != nullptr))
299     Переходит к следующей итерации — continue;
302   Объявляет — FFormatNamedArguments Args;
303   Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewBinding, OldBinding))
304   Вызывает Args.Add(TEXT("BindingName"), Details.OldBlueprint ? FText::FromString(OldBinding->GetDisplayNameString(Details.OldBlueprint, true)) : FText::GetEmpty())
305   Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_RemovedBindingDisplay", "[{Context}] Removed Binding \"{BindingName}\""), Args);
307   Вызывает ApplyDiff(Details, NewBinding, OldBinding, EDiffType::SUBTRACTION, DisplayString)
310 Перебор — for (const FGuid& Id: SharedBindings)
312   Объявляет — FMVVMBlueprintViewBinding* OldBinding = OldBindingMap.Find(Id);
313   Объявляет — FMVVMBlueprintViewBinding* NewBinding = NewBindingMap.Find(Id);
314   Если (!ensure(OldBinding != nullptr && NewBinding != nullptr))
316     Переходит к следующей итерации — continue;
320   Объявляет — const bool bSourcePathChanged = DiffPropertyPath(Details, NewBinding, OldBinding, OldBinding->SourcePath, NewBinding->SourcePath, EMVVMBindingPropertyPathType::Source);
321   Объявляет — const bool bDestinationPathChanged = DiffPropertyPath(Details, NewBinding, OldBinding, OldBinding->DestinationPath, NewBinding->DestinationPath, EMVVMBindingPropertyPathType::Destination);
324   Если (OldBinding->BindingType != NewBinding->BindingType)
326     Объявляет — UEnum* BindingModeEnum = StaticEnum<EMVVMBindingMode>();
328     Объявляет — FFormatNamedArguments Args;
329     Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewBinding, OldBinding))
330     Вызывает Args.Add(TEXT("NewMode"), BindingModeEnum->GetDisplayValueAsText(NewBinding->BindingType))
332     Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_ChangedModeDisplay", "[{Context}] Binding Mode changed to \"{NewMode}\""), Args);
334     Вызывает ApplyDiff(Details, NewBinding, OldBinding, EDiffType::MODIFICATION, DisplayString)
338   Объявляет — TMap<FString, FPinPair> OldPins;
339   Объявляет — TMap<FString, FPinPair> NewPins;
342   Если (!bSourcePathChanged)
344     Если (UMVVMBlueprintViewConversionFunction* OldSourceFunction = OldBinding->Conversion.GetConversionFunction(true))
346       Перебор — for (const FMVVMBlueprintPin& Pin : OldSourceFunction->GetPins())
348         Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(OldSourceFunction->GetWrapperGraph(), Pin.GetId().GetNames());
349         Вызывает OldPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
353     Если (UMVVMBlueprintViewConversionFunction* NewSourceFunction = NewBinding->Conversion.GetConversionFunction(true))
355       Перебор — for (const FMVVMBlueprintPin& Pin : NewSourceFunction->GetPins())
357         Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(NewSourceFunction->GetWrapperGraph(), Pin.GetId().GetNames());
358         Вызывает NewPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
364   Если (!bDestinationPathChanged)
366     Если (UMVVMBlueprintViewConversionFunction* OldDestinationFunction = OldBinding->Conversion.GetConversionFunction(false))
368       Перебор — for (const FMVVMBlueprintPin& Pin : OldDestinationFunction->GetPins())
370         Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(OldDestinationFunction->GetWrapperGraph(), Pin.GetId().GetNames());
371         Вызывает OldPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
375     Если (UMVVMBlueprintViewConversionFunction* NewDestinationFunction = NewBinding->Conversion.GetConversionFunction(false))
377       Перебор — for (const FMVVMBlueprintPin& Pin : NewDestinationFunction->GetPins())
379         Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(NewDestinationFunction->GetWrapperGraph(), Pin.GetId().GetNames());
380         Вызывает NewPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
385   Объявляет — const FText ContextText = GetContextText(Details, NewBinding, OldBinding);
386   Вызывает DiffPins(Details, OldPins, NewPins, ContextText)
```

<a id="sym-695261"></a>

## UE::MVVM::Private::DiffEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 390 · function

```
void UE::MVVM::Private::DiffEvents(FMVVMBlueprintViewDiffDetails & Details)
```

AST · строки 390–499

```
392 Объявляет — TSet<FName> OldEvents;
393 Объявляет — TSet<FName> NewEvents;
394 Объявляет — TMap<FName, const UMVVMBlueprintViewEvent*> OldEventMap;
395 Объявляет — TMap<FName, const UMVVMBlueprintViewEvent*> NewEventMap;
397 Если (Details.OldBlueprintView != nullptr )
399   Перебор — for (const UMVVMBlueprintViewEvent* OldEvent : Details.OldBlueprintView->GetEvents())
401     Вызывает OldEvents.Add(OldEvent->GetFName())
402     Вызывает OldEventMap.Add(OldEvent->GetFName(), OldEvent)
406 Если (Details.NewBlueprintView != nullptr )
408   Перебор — for (const UMVVMBlueprintViewEvent* NewEvent : Details.NewBlueprintView->GetEvents())
410     Вызывает NewEvents.Add(NewEvent->GetFName())
411     Вызывает NewEventMap.Add(NewEvent->GetFName(), NewEvent)
415 Объявляет — const TSet<FName> SharedEvents = OldEvents.Intersect(NewEvents);
416 Объявляет — const TSet<FName> AddedEvents = NewEvents.Difference(OldEvents);
417 Объявляет — const TSet<FName> RemovedEvents = OldEvents.Difference(NewEvents);
419 Перебор — for (const FName& Id: AddedEvents)
421   Объявляет — const UMVVMBlueprintViewEvent** EventPtr = NewEventMap.Find(Id);
422   Если (!ensure(EventPtr != nullptr && *EventPtr != nullptr))
424     Переходит к следующей итерации — continue;
427   Объявляет — const UMVVMBlueprintViewEvent* NewEvent = *EventPtr;
428   Объявляет — const UMVVMBlueprintViewEvent* OldEvent = nullptr;
430   Объявляет — FFormatNamedArguments Args;
431   Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewEvent, OldEvent))
432   Вызывает Args.Add(TEXT("EventName"), NewEvent->GetDisplayName(true))
433   Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_AddedEventDisplay", "[{Context}] Added Event {EventName}"), Args);
435   Вызывает ApplyDiff(Details, NewEvent, OldEvent, EDiffType::ADDITION, DisplayString)
438 Перебор — for (const FName& Id: RemovedEvents)
440   Объявляет — const UMVVMBlueprintViewEvent** EventPtr = OldEventMap.Find(Id);
441   Если (!ensure(EventPtr != nullptr && *EventPtr != nullptr))
443     Переходит к следующей итерации — continue;
446   Объявляет — const UMVVMBlueprintViewEvent* NewEvent = nullptr;
447   Объявляет — const UMVVMBlueprintViewEvent* OldEvent = *EventPtr;
449   Объявляет — FFormatNamedArguments Args;
450   Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewEvent, OldEvent))
451   Вызывает Args.Add(TEXT("EventName"), OldEvent->GetDisplayName(true))
452   Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_RemovedEventDisplay", "[{Context}] Removed Event {EventName}"), Args);
454   Вызывает ApplyDiff(Details, NewEvent, OldEvent, EDiffType::SUBTRACTION, DisplayString)
457 Перебор — for (const FName& Id: SharedEvents)
459   Объявляет — const UMVVMBlueprintViewEvent** OldEventPtr = OldEventMap.Find(Id);
460   Объявляет — const UMVVMBlueprintViewEvent** NewEventPtr = NewEventMap.Find(Id);
461   Если (!ensure(OldEventPtr != nullptr && NewEventPtr != nullptr))
463     Переходит к следующей итерации — continue;
466   Объявляет — const UMVVMBlueprintViewEvent* OldEvent = *OldEventPtr;
467   Объявляет — const UMVVMBlueprintViewEvent* NewEvent = *NewEventPtr;
468   Если (!ensure(OldEvent != nullptr && NewEvent != nullptr))
470     Переходит к следующей итерации — continue;
474   Объявляет — const bool bEventPathChanged = DiffPropertyPath(Details, NewEvent, OldEvent, OldEvent->GetEventPath(), NewEvent->GetEventPath(), EMVVMBindingPropertyPathType::Event);
475   Объявляет — const bool bDestinationPathChanged = DiffPropertyPath(Details, NewEvent, OldEvent, OldEvent->GetDestinationPath(), NewEvent->GetDestinationPath(), EMVVMBindingPropertyPathType::Destination);
477   Объявляет — TMap<FString, FPinPair> OldPins;
478   Объявляет — TMap<FString, FPinPair> NewPins;
481   Если (!bDestinationPathChanged)
483     Перебор — for (const FMVVMBlueprintPin& Pin : OldEvent->GetPins())
485       Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(OldEvent->GetWrapperGraph(), Pin.GetId().GetNames());
486       Вызывает OldPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
489     Перебор — for (const FMVVMBlueprintPin& Pin : NewEvent->GetPins())
491       Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(OldEvent->GetWrapperGraph(), Pin.GetId().GetNames());
492       Вызывает NewPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
496   Объявляет — const FText ContextText = GetContextText(Details, NewEvent, OldEvent);
497   Вызывает DiffPins(Details, OldPins, NewPins, ContextText)
```

<a id="sym-695262"></a>

## UE::MVVM::Private::DiffConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 501 · function

```
void UE::MVVM::Private::DiffConditions(FMVVMBlueprintViewDiffDetails & Details)
```

AST · строки 501–643

```
503 Объявляет — TSet<FName> OldConditions;
504 Объявляет — TSet<FName> NewConditions;
505 Объявляет — TMap<FName, const UMVVMBlueprintViewCondition*> OldConditionMap;
506 Объявляет — TMap<FName, const UMVVMBlueprintViewCondition*> NewConditionMap;
509 Если (Details.OldBlueprintView != nullptr)
511   Перебор — for (const UMVVMBlueprintViewCondition* OldCondition : Details.OldBlueprintView->GetConditions())
513     Вызывает OldConditions.Add(OldCondition->GetFName())
514     Вызывает OldConditionMap.Add(OldCondition->GetFName(), OldCondition)
518 Если (Details.NewBlueprintView != nullptr)
520   Перебор — for (const UMVVMBlueprintViewCondition* NewCondition : Details.NewBlueprintView->GetConditions())
522     Вызывает NewConditions.Add(NewCondition->GetFName())
523     Вызывает NewConditionMap.Add(NewCondition->GetFName(), NewCondition)
527 Объявляет — const TSet<FName> SharedConditions = OldConditions.Intersect(NewConditions);
528 Объявляет — const TSet<FName> AddedConditions = NewConditions.Difference(OldConditions);
529 Объявляет — const TSet<FName> RemovedConditions = OldConditions.Difference(NewConditions);
531 Перебор — for (const FName& Id: AddedConditions)
533   Объявляет — const UMVVMBlueprintViewCondition** ConditionPtr = NewConditionMap.Find(Id);
534   Если (!ensure(ConditionPtr != nullptr && *ConditionPtr != nullptr))
536     Переходит к следующей итерации — continue;
539   Объявляет — const UMVVMBlueprintViewCondition* NewCondition = *ConditionPtr;
540   Объявляет — const UMVVMBlueprintViewCondition* OldCondition = nullptr;
542   Объявляет — FFormatNamedArguments Args;
543   Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewCondition, OldCondition))
544   Вызывает Args.Add(TEXT("ConditionName"), NewCondition->GetDisplayName(true))
545   Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_AddedConditionDisplay", "[{Context}] Added Condition {ConditionName}"), Args);
547   Вызывает ApplyDiff(Details, NewCondition, OldCondition, EDiffType::ADDITION, DisplayString)
550 Перебор — for (const FName& Id: RemovedConditions)
552   Объявляет — const UMVVMBlueprintViewCondition** ConditionPtr = OldConditionMap.Find(Id);
553   Если (!ensure(ConditionPtr != nullptr && *ConditionPtr != nullptr))
555     Переходит к следующей итерации — continue;
558   Объявляет — const UMVVMBlueprintViewCondition* OldCondition = *ConditionPtr;
559   Объявляет — const UMVVMBlueprintViewCondition* NewCondition = nullptr;
561   Объявляет — FFormatNamedArguments Args;
562   Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewCondition, OldCondition))
563   Вызывает Args.Add(TEXT("ConditionName"), OldCondition->GetDisplayName(true))
564   Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_RemovedConditionDisplay", "[{Context}] Removed Condition {ConditionName}"), Args);
566   Вызывает ApplyDiff(Details, NewCondition, OldCondition, EDiffType::SUBTRACTION, DisplayString)
569 Перебор — for (const FName& Id: SharedConditions)
571   Объявляет — const UMVVMBlueprintViewCondition** OldConditionPtr = OldConditionMap.Find(Id);
572   Объявляет — const UMVVMBlueprintViewCondition** NewConditionPtr = NewConditionMap.Find(Id);
573   Если (!ensure(OldConditionPtr != nullptr && NewConditionPtr != nullptr))
575     Переходит к следующей итерации — continue;
578   Объявляет — const UMVVMBlueprintViewCondition* OldCondition = * OldConditionPtr;
579   Объявляет — const UMVVMBlueprintViewCondition* NewCondition = *NewConditionPtr;
580   Если (!ensure(OldCondition != nullptr && NewCondition != nullptr))
582     Переходит к следующей итерации — continue;
586   Объявляет — const bool bConditionPathChanged = DiffPropertyPath(Details, NewCondition, OldCondition, OldCondition->GetConditionPath(), NewCondition->GetConditionPath(), EMVVMBindingPropertyPathType::Condition);
587   Объявляет — const bool bDestinationPathChanged = DiffPropertyPath(Details, NewCondition, OldCondition, OldCondition->GetDestinationPath(), NewCondition->GetDestinationPath(), EMVVMBindingPropertyPathType::Destination);
589   Если (OldCondition->GetOperation() != NewCondition->GetOperation())
591     Объявляет — UEnum* OperationEnum = StaticEnum<EMVVMConditionOperation>();
593     Объявляет — FFormatNamedArguments Args;
594     Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewCondition, OldCondition))
595     Вызывает Args.Add(TEXT("NewOperation"), OperationEnum->GetDisplayValueAsText(NewCondition->GetOperation()))
596     Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_ChangedOperationDisplay", "[{Context}] Condition operation changed to \"{NewOperation}\""), Args);
598     Вызывает ApplyDiff(Details, NewCondition, OldCondition, EDiffType::MODIFICATION, DisplayString)
601   Если (OldCondition->GetOperationValue() != NewCondition->GetOperationValue())
603     Объявляет — FFormatNamedArguments Args;
604     Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewCondition, OldCondition))
605     Вызывает Args.Add(TEXT("NewValue"), FText::AsNumber(NewCondition->GetOperationValue()))
606     Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_ChangedOperationValueDisplay", "[{Context}] Condition value changed to \"{NewValue}\""), Args);
608     Вызывает ApplyDiff(Details, NewCondition, OldCondition, EDiffType::MODIFICATION, DisplayString)
611   Если (OldCondition->GetOperationMaxValue() != NewCondition->GetOperationMaxValue())
613     Объявляет — FFormatNamedArguments Args;
614     Вызывает Args.Add(TEXT("Context"), GetContextText(Details, NewCondition, OldCondition))
615     Вызывает Args.Add(TEXT("NewValue"), FText::AsNumber(NewCondition->GetOperationMaxValue()))
616     Объявляет — const FText DisplayString = FText::Format(LOCTEXT("MVVM_ChangedOperationMaxValueDisplay", "[{Context}] Condition max value changed to \"{NewValue}\""), Args);
618     Вызывает ApplyDiff(Details, NewCondition, OldCondition, EDiffType::MODIFICATION, DisplayString)
621   Объявляет — TMap<FString, FPinPair> OldPins;
622   Объявляет — TMap<FString, FPinPair> NewPins;
625   Если (!bDestinationPathChanged)
627     Перебор — for (const FMVVMBlueprintPin& Pin : OldCondition->GetPins())
629       Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(OldCondition->GetWrapperGraph(), Pin.GetId().GetNames());
630       Вызывает OldPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
633     Перебор — for (const FMVVMBlueprintPin& Pin : NewCondition->GetPins())
635       Объявляет — UEdGraphPin* GraphPin = UE::MVVM::ConversionFunctionHelper::FindPin(OldCondition->GetWrapperGraph(), Pin.GetId().GetNames());
636       Вызывает NewPins.Add(Pin.GetId().ToString(), MakeTuple(Pin, GraphPin))
640   Объявляет — const FText ContextText = GetContextText(Details, NewCondition, OldCondition);
641   Вызывает DiffPins(Details, OldPins, NewPins, ContextText)
```

<a id="sym-695263"></a>

## UE::MVVM::FMVVMWidgetBlueprintDiff::FindDiffs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 651 · function

```
void UE::MVVM::FMVVMWidgetBlueprintDiff::FindDiffs(const UWidgetBlueprint * NewBlueprint,const UWidgetBlueprint * OldBlueprint,FDiffResults & OutResults)
```

AST · строки 651–682

```
654 Ветка препроцессора — #if WITH_EDITOR
655   Объявляет — UMVVMWidgetBlueprintExtension_View* NewExtension = NewBlueprint != nullptr ? UWidgetBlueprintExtension::GetExtension<UMVVMWidgetBlueprintExtension_View>(NewBlueprint) : nullptr;
656   Объявляет — UMVVMWidgetBlueprintExtension_View* OldExtension = OldBlueprint != nullptr ? UWidgetBlueprintExtension::GetExtension<UMVVMWidgetBlueprintExtension_View>(OldBlueprint) : nullptr;
658   Объявляет — UE::MVVM::Private::FMVVMBlueprintViewDiffDetails Details;
659   Записывает в Details.NewBlueprint значение NewBlueprint
660   Записывает в Details.NewBlueprintView значение NewExtension != nullptr ? NewExtension->GetBlueprintView() : nullptr
661   Записывает в Details.OldBlueprint значение OldBlueprint
662   Записывает в Details.OldBlueprintView значение OldExtension != nullptr ? OldExtension->GetBlueprintView() : nullptr
663   Записывает в Details.ResultsPtr значение &OutResults
665   Если (UE::MVVM::Private::DiffCustomObjectProvider.IsValid())
667     Объявляет — FDiffSingleResult Diff;
668     Записывает в Diff.Diff значение EDiffType::CUSTOM_OBJECT
669     Записывает в Diff.Category значение EDiffType::MODIFICATION
670     Записывает в Diff.Object1 значение Details.NewBlueprintView
671     Записывает в Diff.Object2 значение Details.OldBlueprintView
672     Записывает в Diff.DisplayString значение LOCTEXT("MVVM_Bindings", "ViewModel Bindings")
673     Записывает в Diff.CustomObject значение UE::MVVM::Private::DiffCustomObjectProvider->CreateObjectDiff(Details.NewBlueprint, Details.OldBlueprint)
674     Вызывает Details.ResultsPtr->Add(Diff)
677   Вызывает UE::MVVM::Private::DiffBindings(Details)
678   Вызывает UE::MVVM::Private::DiffConditions(Details)
679   Вызывает UE::MVVM::Private::DiffEvents(Details)
```

<a id="sym-695264"></a>

## UE::MVVM::FMVVMWidgetBlueprintDiff::RegisterCustomDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 684 · function

```
void UE::MVVM::FMVVMWidgetBlueprintDiff::RegisterCustomDiff(TSharedPtr<FMVVMDiffCustomObjectProvider> DiffCustomObjectProvider)
```

Выполняет присваивание UE::MVVM::Private::DiffCustomObjectProvider из DiffCustomObjectProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 684–687

```
686 Записывает в UE::MVVM::Private::DiffCustomObjectProvider значение DiffCustomObjectProvider
```

<a id="sym-695265"></a>

## UE::MVVM::FMVVMWidgetBlueprintDiff::UnregisterCustomDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintDiff.cpp, строка 689 · function

```
void UE::MVVM::FMVVMWidgetBlueprintDiff::UnregisterCustomDiff()
```

Передаёт управление UE::MVVM::Private::DiffCustomObjectProvider.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает UE::MVVM::Private::DiffCustomObjectProvider.Reset()
```

<a id="sym-695266"></a>

## UMVVMWidgetBlueprintExtension_View::CreateBlueprintViewInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 48 · function

```
void UMVVMWidgetBlueprintExtension_View::CreateBlueprintViewInstance()
```

AST · строки 48–53

```
50 Записывает в BlueprintView значение NewObject<UMVVMBlueprintView>(this, FName(), RF_Transactional)
51 Вызывает BlueprintViewChangedDelegate.Broadcast()
52 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(GetWidgetBlueprint())
```

<a id="sym-695267"></a>

## UMVVMWidgetBlueprintExtension_View::DestroyBlueprintViewInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 56 · function

```
void UMVVMWidgetBlueprintExtension_View::DestroyBlueprintViewInstance()
```

AST · строки 56–60

```
58 Записывает в BlueprintView значение nullptr
59 Вызывает BlueprintViewChangedDelegate.Broadcast()
```

<a id="sym-695268"></a>

## UMVVMWidgetBlueprintExtension_View::PostLoad

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 63 · function

```
void UMVVMWidgetBlueprintExtension_View::PostLoad()
```

AST · строки 63–71

```
65 Вызывает Super::PostLoad()
67 Если (!HasAnyFlags(RF_Transactional))
69   Вызывает SetFlags(RF_Transactional)
```

<a id="sym-695269"></a>

## UMVVMWidgetBlueprintExtension_View::CreateBlueprintWidgetExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 73 · function

```
UMVVMBlueprintViewExtension * UMVVMWidgetBlueprintExtension_View::CreateBlueprintWidgetExtension(TSubclassOf<UMVVMBlueprintViewExtension> ExtensionClass,FName WidgetName)
```

AST · строки 73–92

```
75 Если (ensure(ExtensionClass.Get()))
77   Объявляет — UObject* ExtensionObj = NewObject<UObject>(this, ExtensionClass.Get(), NAME_None, RF_Transactional);
78   Объявляет — UMVVMBlueprintViewExtension* NewExtension = CastChecked<UMVVMBlueprintViewExtension>(ExtensionObj);
80   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddViewModelExtension", "Add viewmodel extension"));
81   Вызывает NewExtension->Modify()
82   Вызывает Modify()
83   Объявляет — FMVVMExtensionItem ExtensionToAdd;
84   Записывает в ExtensionToAdd.WidgetName значение WidgetName
85   Записывает в ExtensionToAdd.ExtensionObj значение NewExtension
86   Вызывает BlueprintExtensions.Add(ExtensionToAdd)
88   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetWidgetBlueprint())
89   Возвращает NewExtension
91 Возвращает nullptr
```

<a id="sym-695270"></a>

## UMVVMWidgetBlueprintExtension_View::RemoveBlueprintWidgetExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 94 · function

```
void UMVVMWidgetBlueprintExtension_View::RemoveBlueprintWidgetExtension(UMVVMBlueprintViewExtension * ExtensionToRemove,FName WidgetName)
```

AST · строки 94–104

```
96 Объявляет — FMVVMExtensionItem Extension;
97 Записывает в Extension.WidgetName значение WidgetName
98 Записывает в Extension.ExtensionObj значение ExtensionToRemove
100 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveViewModelExtension", "Remove viewmodel extension"));
101 Вызывает Modify()
102 Вызывает BlueprintExtensions.RemoveSingle(Extension)
103 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetWidgetBlueprint())
```

<a id="sym-695271"></a>

## UMVVMWidgetBlueprintExtension_View::GetBlueprintExtensionsForWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 106 · function

```
TArray<UMVVMBlueprintViewExtension * > UMVVMWidgetBlueprintExtension_View::GetBlueprintExtensionsForWidget(FName WidgetName) const
```

AST · строки 106–117

```
108 Объявляет — TArray<UMVVMBlueprintViewExtension*> ThisWidgetExtensions;
109 Перебор — for (const FMVVMExtensionItem& Extension : BlueprintExtensions)
111   Если (Extension.WidgetName == WidgetName && Extension.ExtensionObj)
113     Вызывает ThisWidgetExtensions.Add(Extension.ExtensionObj)
116 Возвращает ThisWidgetExtensions
```

<a id="sym-695272"></a>

## UMVVMWidgetBlueprintExtension_View::GetAllBlueprintExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 119 · function

```
TArray<UMVVMBlueprintViewExtension * > UMVVMWidgetBlueprintExtension_View::GetAllBlueprintExtensions() const
```

AST · строки 119–134

```
121 Объявляет — TArray<UMVVMBlueprintViewExtension*> AllExtensions;
122 Вызывает AllExtensions.Reset(BlueprintExtensions.Num())
124 Перебор — for (const FMVVMExtensionItem& Extension : BlueprintExtensions)
126   Если (Extension.ExtensionObj)
128     Вызывает AllExtensions.Add(Extension.ExtensionObj)
132 Вызывает AllExtensions.Shrink()
133 Возвращает AllExtensions
```

<a id="sym-695273"></a>

## UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 136 · function

```
void UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions()
```

AST · строки 136–197

```
138 Если (const UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprint())
140   Если (const UWidgetTree* WidgetTree = WidgetBlueprint->WidgetTree)
142     Объявляет — bool bModified = false;
143     Объявляет — auto UpdateModify = [&bModified, Self=this]() { if (!bModified) { bModified = true; Self->Modify(); } };
152     Объявляет — TArray <FName, TInlineAllocator<4>> WidgetNamesToRemove;
153     Цикл — for (int32 Index = BlueprintExtensions.Num() - 1; Index >= 0; --Index)
155       Если (BlueprintExtensions[Index].ExtensionObj == nullptr)
157         Вызывает UpdateModify()
158         Вызывает BlueprintExtensions.RemoveAtSwap(Index)
160       Иначе
160         Если (!BlueprintExtensions[Index].WidgetName.IsNone())
162           Вызывает WidgetNamesToRemove.Add(BlueprintExtensions[Index].WidgetName)
167     Если (WidgetNamesToRemove.Num() > 0)
169       Вызывает WidgetTree->ForEachWidget([&WidgetNamesToRemove, this](TObjectPtr<UWidget> Widget) { if (Widget) { for (int32 Index = WidgetNamesToRemove.Num() - 1; Index >= 0; Index--) { const FName WidgetName = WidgetNamesToRemove[Index]; if (WidgetName == Widget->GetFName()) { WidgetNamesToRemove.RemoveSingleSwap(WidgetName); } } } })
184     Если (WidgetNamesToRemove.Num() > 0)
186       Вызывает UpdateModify()
187       Цикл — for (int32 Index = BlueprintExtensions.Num() - 1; Index >= 0; --Index)
189         Если (WidgetNamesToRemove.Contains(BlueprintExtensions[Index].WidgetName))
191           Вызывает BlueprintExtensions.RemoveAtSwap(Index)
```

<a id="sym-695274"></a>

## UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions::__anonaad6099d0102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 144 · function

```
UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions::__anonaad6099d0102()
```

Лямбда AST · строки 144–150

```
143 Захват лямбды — [&bModified, Self=this]
145 Если (!bModified)
147   Записывает в bModified значение true
148   Вызывает Self->Modify()
```

<a id="sym-695275"></a>

## UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions::__anonaad6099d0202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 169 · function

```
UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions::__anonaad6099d0202(TObjectPtr<UWidget> Widget)
```

Лямбда AST · строки 169–181

```
169 Захват лямбды — [&WidgetNamesToRemove, this]
170 Если (Widget)
172   Цикл — for (int32 Index = WidgetNamesToRemove.Num() - 1; Index >= 0; Index--)
174     Объявляет — const FName WidgetName = WidgetNamesToRemove[Index];
175     Если (WidgetName == Widget->GetFName())
177       Вызывает WidgetNamesToRemove.RemoveSingleSwap(WidgetName)
```

<a id="sym-695276"></a>

## UMVVMWidgetBlueprintExtension_View::OnFieldRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 199 · function

```
void UMVVMWidgetBlueprintExtension_View::OnFieldRenamed(UClass * FieldOwnerClass,FName OldName,FName NewName)
```

AST · строки 199–206

```
201 Объявляет — const UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprint();
202 Если (WidgetBlueprint != nullptr && WidgetBlueprint->GeneratedClass == FieldOwnerClass)
204   Вызывает RenameWidgetExtensions(OldName, NewName)
```

<a id="sym-695277"></a>

## UMVVMWidgetBlueprintExtension_View::RenameWidgetExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 208 · function

```
void UMVVMWidgetBlueprintExtension_View::RenameWidgetExtensions(FName OldWidgetName,FName NewWidgetName)
```

AST · строки 208–222

```
210 Перебор — for (FMVVMExtensionItem& Extension : BlueprintExtensions)
212   Если (Extension.WidgetName == OldWidgetName)
214     Вызывает Modify()
215     Записывает в Extension.WidgetName значение NewWidgetName
216     Если (Extension.ExtensionObj)
218       Вызывает Extension.ExtensionObj->WidgetRenamed(OldWidgetName, NewWidgetName)
```

<a id="sym-695278"></a>

## UMVVMWidgetBlueprintExtension_View::HandlePreloadObjectsForCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 224 · function

```
void UMVVMWidgetBlueprintExtension_View::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

AST · строки 224–254

```
226 Если (IsInGameThread() && BlueprintView)
228   Вызывает BlueprintView->ConditionalPostLoad()
230   Перебор — for (const FMVVMBlueprintViewModelContext& AvailableViewModel : BlueprintView->GetViewModels())
232     Если (AvailableViewModel.InstancedViewModel)
234       Вызывает UBlueprint::ForceLoad(AvailableViewModel.InstancedViewModel)
235       Вызывает AvailableViewModel.InstancedViewModel->GenerateClass(true)
237     Если (AvailableViewModel.GetViewModelClass())
239       Вызывает UBlueprint::ForceLoad(AvailableViewModel.GetViewModelClass())
242   Перебор — for (FMVVMBlueprintViewBinding& Binding : BlueprintView->GetBindings())
244     Если (Binding.Conversion.DestinationToSourceConversion)
246       Вызывает UBlueprint::ForceLoad(Binding.Conversion.DestinationToSourceConversion)
248     Если (Binding.Conversion.SourceToDestinationConversion)
250       Вызывает UBlueprint::ForceLoad(Binding.Conversion.SourceToDestinationConversion)
```

<a id="sym-695279"></a>

## UMVVMWidgetBlueprintExtension_View::HandleBeginCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 257 · function

```
void UMVVMWidgetBlueprintExtension_View::HandleBeginCompilation(FWidgetBlueprintCompilerContext & InCreationContext)
```

AST · строки 257–296

```
259 Вызывает VerifyWidgetExtensions()
261 Перебор — for (const FMVVMBlueprintViewModelContext& AvailableViewModel : BlueprintView->GetViewModels())
263   Ветка препроцессора — #if WITH_EDITORONLY_DATA
264     Объявляет — UWidgetBlueprint* WidgetBlueprint = GetWidgetBlueprint();
265     Объявляет — UClass* ViewModelClass = AvailableViewModel.GetViewModelClass();
266     Если (WidgetBlueprint && ViewModelClass)
268       Если (UBlueprint* ViewModelBP = Cast<UBlueprint>(ViewModelClass->ClassGeneratedBy))
270         Вызывает ViewModelBP->CachedDependents.Add(WidgetBlueprint)
271         Вызывает WidgetBlueprint->CachedDependencies.Add(ViewModelBP)
276   Если (AvailableViewModel.InstancedViewModel)
278     Вызывает AvailableViewModel.InstancedViewModel->GenerateClass(false)
282 Вызывает CurrentCompilerContext.Reset()
283 Вызывает GeneratedFunctions.Reset()
284 Если (BlueprintView)
286   Вызывает BlueprintView->ResetBindingMessages()
287   Перебор — for (UMVVMBlueprintViewEvent* ViewEvent : BlueprintView->GetEvents())
289     Если (ViewEvent)
291       Вызывает ViewEvent->ResetCompilationMessages()
294   Записывает в CurrentCompilerContext значение MakePimpl<UE::MVVM::Private::FMVVMViewBlueprintCompiler>(InCreationContext, GetBlueprintView())
```

<a id="sym-695280"></a>

## UMVVMWidgetBlueprintExtension_View::HandleEndCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 299 · function

```
void UMVVMWidgetBlueprintExtension_View::HandleEndCompilation()
```

Передаёт управление CurrentCompilerContext.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает CurrentCompilerContext.Reset()
```

<a id="sym-695281"></a>

## UMVVMWidgetBlueprintExtension_View::HandleCleanAndSanitizeClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 305 · function

```
void UMVVMWidgetBlueprintExtension_View::HandleCleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

AST · строки 305–313

```
307 Вызывает Super::HandleCleanAndSanitizeClass(ClassToClean, OldCDO)
309 Если (CurrentCompilerContext)
311   Вызывает CurrentCompilerContext->CleanOldData(ClassToClean, OldCDO)
```

<a id="sym-695282"></a>

## UMVVMWidgetBlueprintExtension_View::HandlePopulateGeneratedVariables

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 316 · function

```
void UMVVMWidgetBlueprintExtension_View::HandlePopulateGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

AST · строки 316–321

```
318 Вызывает Super::HandlePopulateGeneratedVariables(Context)
320 Вызывает CurrentCompilerContext->GatherGeneratedVariables(Context)
```

<a id="sym-695283"></a>

## UMVVMWidgetBlueprintExtension_View::HandleCreateClassVariablesFromBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 324 · function

```
void UMVVMWidgetBlueprintExtension_View::HandleCreateClassVariablesFromBlueprint(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

AST · строки 324–329

```
326 Вызывает Super::HandleCreateClassVariablesFromBlueprint(Context)
328 Вызывает CurrentCompilerContext->CreateVariables(Context)
```

<a id="sym-695284"></a>

## UMVVMWidgetBlueprintExtension_View::HandleCreateFunctionList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 332 · function

```
void UMVVMWidgetBlueprintExtension_View::HandleCreateFunctionList(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

AST · строки 332–340

```
334 Вызывает Super::HandleCreateFunctionList(Context)
336 Если (CurrentCompilerContext)
338   Вызывает CurrentCompilerContext->CreateFunctions(Context)
```

<a id="sym-695285"></a>

## UMVVMWidgetBlueprintExtension_View::HandleFinishCompilingClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 343 · function

```
void UMVVMWidgetBlueprintExtension_View::HandleFinishCompilingClass(UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 343–401

```
345 Вызывает Super::HandleFinishCompilingClass(Class)
347 Вызывает check(CurrentCompilerContext)
349 Если (CurrentCompilerContext->GetCompilerContext().bIsFullCompile)
351   Объявляет — UMVVMViewClass* ViewExtension = nullptr;
352   Объявляет — bool bCompiled = false;
353   Если (CurrentCompilerContext->PreCompile(Class))
355     Объявляет — FName ClassName = "ViewClass";
356     Если (UObject* PreviousObj = StaticFindObjectFastInternal(nullptr, Class, ClassName, EFindObjectFlags::ExactClass))
359       Объявляет — ERenameFlags RenameFlags = REN_NonTransactional | REN_DoNotDirty | REN_DontCreateRedirectors;
360       Объявляет — FName TrashName = MakeUniqueObjectName(GetTransientPackage(), PreviousObj->GetClass(), *FString::Printf(TEXT("TRASH_%s"), *PreviousObj->GetName()));
361       Вызывает PreviousObj->Rename(*TrashName.ToString(), GetTransientPackage(), RenameFlags)
363     Записывает в ViewExtension значение NewObject<UMVVMViewClass>(Class)
364     Записывает в bCompiled значение CurrentCompilerContext->Compile(Class, ViewExtension)
367   Если (bCompiled)
369     Вызывает check(ViewExtension)
372     Если (ViewExtension->GetBindings().Num() > 0 || ViewExtension->GetEvents().Num() > 0 || ViewExtension->GetConditions().Num() > 0 || (GetBlueprintView()->GetViewModels().Num() > 0 && ViewExtension->IsCreatedWithoutBindings()))
375       Если (Class->GetExtension<UMVVMViewClass>(true))
377         Вызывает CurrentCompilerContext->GetCompilerContext().MessageLog.Warning(*LOCTEXT("MoreThanOneViewWarning", "There is more than one view. This can happen when inheriting from a widget blueprint that also contains a view. Please be aware that the parent view model is not available to the child widget.").ToString())
381       Если (UE::MVVM::Private::GAllowViewClass)
383         Вызывает CurrentCompilerContext->AddExtension(Class, ViewExtension)
389 Записывает в GeneratedFunctions значение CurrentCompilerContext->GetGeneratedFunctions()
392 Если (UE::MVVM::Private::GAutogeneratedFunctionsAreTransient)
395   Цикл — for (TFieldIterator<UFunction> FunctionIter(Class, EFieldIteratorFlags::ExcludeSuper); FunctionIter; ++FunctionIter)
397     Объявляет — UFunction* Function = *FunctionIter;
398     Вызывает Function->SetFlags(RF_Transient)
```

<a id="sym-695286"></a>

## UMVVMWidgetBlueprintExtension_View::HandleGatherSearchData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 404 · function

```
UMVVMWidgetBlueprintExtension_View::FSearchData UMVVMWidgetBlueprintExtension_View::HandleGatherSearchData(const UBlueprint * OwningBlueprint) const
```

AST · строки 404–434

```
406 Объявляет — UMVVMWidgetBlueprintExtension_View::FSearchData SearchData;
407 Если (GetBlueprintView())
410   Объявляет — TUniquePtr<FSearchArrayData> ViewModelContextSearchData = MakeUnique<FSearchArrayData>();
411   Записывает в ViewModelContextSearchData->Identifier значение LOCTEXT("ViewmodelSearchTag", "Viewmodels")
412   Перебор — for (const FMVVMBlueprintViewModelContext& ViewModelContext : GetBlueprintView()->GetViewModels())
414     Объявляет — FSearchData& ViewModelSearchData = ViewModelContextSearchData->SearchSubList.AddDefaulted_GetRef();
415     Вызывает ViewModelSearchData.Datas.Emplace(LOCTEXT("ViewmodelGuidSearchTag", "Guid"), FText::FromString(ViewModelContext.GetViewModelId().ToString(EGuidFormats::Digits)))
416     Вызывает ViewModelSearchData.Datas.Emplace(FFindInBlueprintSearchTags::FiB_Name, ViewModelContext.GetDisplayName())
417     Вызывает ViewModelSearchData.Datas.Emplace(FFindInBlueprintSearchTags::FiB_ClassName, ViewModelContext.GetViewModelClass() ? ViewModelContext.GetViewModelClass()->GetDisplayNameText() : FText::GetEmpty())
418     Вызывает ViewModelSearchData.Datas.Emplace(LOCTEXT("ViewmodelCreationTypeSearchTag", "CreationType"), StaticEnum<EMVVMBlueprintViewModelContextCreationType>()->GetDisplayNameTextByValue((int64)ViewModelContext.CreationType))
420   Вызывает SearchData.SearchArrayDatas.Add(MoveTemp(ViewModelContextSearchData))
423   Объявляет — TUniquePtr<FSearchArrayData> BindingContextSearchData = MakeUnique<FSearchArrayData>();
424   Записывает в BindingContextSearchData->Identifier значение LOCTEXT("BindingSearchTag", "Bindings")
425   Перебор — for (const FMVVMBlueprintViewBinding& Binding : GetBlueprintView()->GetBindings())
427     Объявляет — FSearchData& BindingSearchData = BindingContextSearchData->SearchSubList.AddDefaulted_GetRef();
428     Вызывает BindingSearchData.Datas.Emplace(LOCTEXT("ViewBindingSearchTag", "Binding"), FText::FromString(Binding.GetDisplayNameString(GetWidgetBlueprint())))
430   Вызывает SearchData.SearchArrayDatas.Add(MoveTemp(BindingContextSearchData))
433 Возвращает SearchData
```

<a id="sym-695287"></a>

## UMVVMWidgetBlueprintExtension_View::FindDiffs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 438 · function

```
void UMVVMWidgetBlueprintExtension_View::FindDiffs(const UWidgetBlueprint * OwningBlueprint,const UWidgetBlueprint * OtherBlueprint,FDiffResults & Results) const
```

Передаёт управление UE::MVVM::FMVVMWidgetBlueprintDiff::FindDiffs с аргументами OwningBlueprint, OtherBlueprint, Results. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает UE::MVVM::FMVVMWidgetBlueprintDiff::FindDiffs(OwningBlueprint, OtherBlueprint, Results)
```

<a id="sym-695288"></a>

## UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 443 · function

```
void UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences(FName WidgetVariableName,const UClass * WidgetClass,TSet<FName> & OutReferencedProperties,TSet<FName> & OutReferencedFunctions) const
```

AST · строки 443–534

```
445 Если (!BlueprintView || !WidgetClass || WidgetVariableName.IsNone())
447   Завершает вызов без значения
452 Объявляет — auto VisitPath = [&](const FMVVMBlueprintPropertyPath& Path) { if (Path.GetWidgetName() != WidgetVariableName) { return; } for (const FMVVMBlueprintFieldPath& FieldPath : Path.GetFieldPaths()) { const UClass* ParentClass = FieldPath.GetParentClass(WidgetClass); if (!ParentClass || !WidgetClass->IsChildOf(ParentClass)) { continue; } const FName MemberName = FieldPath.GetFieldName(WidgetClass); if (MemberName.IsNone()) { continue; } if (FieldPath.GetBindingKind() == EBindingKind::Function) { OutReferencedFunctions.Add(MemberName); } else { OutReferencedProperties.Add(MemberName); } } };
481 Объявляет — auto VisitConversionFunction = [&](const UMVVMBlueprintViewConversionFunction* ConversionFunction) { if (!ConversionFunction) { return; } VisitPath(ConversionFunction->GetDestinationPath()); // Each saved pin is a conversion function argument whose value can be a widget property // path; surface those as references just like the binding's main paths. for (const FMVVMBlueprintPin& Pin : ConversionFunction->GetPins()) { VisitPath(Pin.GetPath()); } };
497 Перебор — for (const FMVVMBlueprintViewBinding& Binding : BlueprintView->GetBindings())
499   Вызывает VisitPath(Binding.SourcePath)
500   Вызывает VisitPath(Binding.DestinationPath)
501   Вызывает VisitConversionFunction(Binding.Conversion.GetConversionFunction(/*bSourceToDestination=*/ true))
502   Вызывает VisitConversionFunction(Binding.Conversion.GetConversionFunction(/*bSourceToDestination=*/ false))
506 Перебор — for (const UMVVMBlueprintViewEvent* Event : BlueprintView->GetEvents())
508   Если (!Event)
510     Переходит к следующей итерации — continue;
512   Вызывает VisitPath(Event->GetEventPath())
513   Вызывает VisitPath(Event->GetDestinationPath())
514   Перебор — for (const FMVVMBlueprintPin& Pin : Event->GetPins())
516     Вызывает VisitPath(Pin.GetPath())
521 Перебор — for (const UMVVMBlueprintViewCondition* Condition : BlueprintView->GetConditions())
523   Если (!Condition)
525     Переходит к следующей итерации — continue;
527   Вызывает VisitPath(Condition->GetConditionPath())
528   Вызывает VisitPath(Condition->GetDestinationPath())
529   Перебор — for (const FMVVMBlueprintPin& Pin : Condition->GetPins())
531     Вызывает VisitPath(Pin.GetPath())
```

<a id="sym-695289"></a>

## UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences::__anonaad6099d0302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 453 · function

```
UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences::__anonaad6099d0302(const FMVVMBlueprintPropertyPath& Path)
```

Лямбда AST · строки 453–479

```
452 Захват лямбды — [&]
454 Если (Path.GetWidgetName() != WidgetVariableName)
456   Завершает вызов без значения
458 Перебор — for (const FMVVMBlueprintFieldPath& FieldPath : Path.GetFieldPaths())
460   Объявляет — const UClass* ParentClass = FieldPath.GetParentClass(WidgetClass);
461   Если (!ParentClass || !WidgetClass->IsChildOf(ParentClass))
463     Переходит к следующей итерации — continue;
465   Объявляет — const FName MemberName = FieldPath.GetFieldName(WidgetClass);
466   Если (MemberName.IsNone())
468     Переходит к следующей итерации — continue;
470   Если (FieldPath.GetBindingKind() == EBindingKind::Function)
472     Вызывает OutReferencedFunctions.Add(MemberName)
474   Иначе
476     Вызывает OutReferencedProperties.Add(MemberName)
```

<a id="sym-695290"></a>

## UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences::__anonaad6099d0402

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 482 · function

```
UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences::__anonaad6099d0402(const UMVVMBlueprintViewConversionFunction* ConversionFunction)
```

Лямбда AST · строки 482–495

```
481 Захват лямбды — [&]
483 Если (!ConversionFunction)
485   Завершает вызов без значения
488 Вызывает VisitPath(ConversionFunction->GetDestinationPath())
491 Перебор — for (const FMVVMBlueprintPin& Pin : ConversionFunction->GetPins())
493   Вызывает VisitPath(Pin.GetPath())
```

<a id="sym-695291"></a>

## UMVVMWidgetBlueprintExtension_View::SetFilterSettings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 538 · function

```
void UMVVMWidgetBlueprintExtension_View::SetFilterSettings(FMVVMViewBindingFilterSettings InFilterSettings)
```

Выполняет присваивание FilterSettings из InFilterSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 538–541

```
540 Записывает в FilterSettings значение InFilterSettings
```

<a id="sym-695292"></a>

## UMVVMWidgetBlueprintExtension_View::PostInitProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/MVVMWidgetBlueprintExtension_View.cpp, строка 544 · function

```
void UMVVMWidgetBlueprintExtension_View::PostInitProperties()
```

AST · строки 544–552

```
546 Вызывает Super::PostInitProperties()
548 Если (!IsTemplate())
550   Вызывает SetFilterSettings(GetDefault<UMVVMDeveloperProjectSettings>()->FilterSettings)
```

<a id="sym-695293"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/ModelViewViewModelBlueprintModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ModelViewViewModelBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-695294"></a>

## UMVVMK2Node_AreSourcesValidForBinding::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.cpp, строка 26 · function

```
void UMVVMK2Node_AreSourcesValidForBinding::AllocateDefaultPins()
```

AST · строки 26–39

```
28 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
30 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
32 Объявляет — UEdGraphPin* TruePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
33 Записывает в TruePin->PinFriendlyName значение LOCTEXT("true", "true")
35 Объявляет — UEdGraphPin* FalsePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Else);
36 Записывает в FalsePin->PinFriendlyName значение LOCTEXT("false", "false")
38 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-695295"></a>

## UMVVMK2Node_AreSourcesValidForBinding::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.cpp, строка 41 · function

```
void UMVVMK2Node_AreSourcesValidForBinding::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 41–103

```
43 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
45 Если (!BindingKey.IsValid())
47   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoBindingKey", "Node @@ doesn't have a valid event key.").ToString(), this)
48   Вызывает BreakAllNodeLinks()
49   Завершает вызов без значения
52 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
54 Объявляет — UK2Node_CallFunction* CallGetSubsystemNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
56 Вызывает CallGetSubsystemNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(USubsystemBlueprintLibrary, GetEngineSubsystem), USubsystemBlueprintLibrary::StaticClass())
57 Вызывает CallGetSubsystemNode->AllocateDefaultPins()
58 Объявляет — UEdGraphPin* CallCreateClassTypePin = CallGetSubsystemNode->FindPinChecked(FName("Class"));
59 Записывает в CallCreateClassTypePin->DefaultObject значение UMVVMSubsystem::StaticClass()
62 Объявляет — UK2Node_CallFunction* CallGetViewNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
64 Вызывает CallGetViewNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UMVVMSubsystem, K2_GetViewFromUserWidget), UMVVMSubsystem::StaticClass())
65 Вызывает CallGetViewNode->AllocateDefaultPins()
68 Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
70 Вызывает SelfNode->AllocateDefaultPins()
73 Объявляет — UK2Node_CallFunction* CallAreSourcesValidForBindingNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
75 Вызывает CallAreSourcesValidForBindingNode->FunctionReference.SetExternalMember(FName("AreSourcesValidForBinding"), UMVVMView::StaticClass())
76 Вызывает CallAreSourcesValidForBindingNode->AllocateDefaultPins()
78 Объявляет — UEdGraphPin* BindingKeyPin = CallAreSourcesValidForBindingNode->FindPinChecked(FName("BindingKey"));
79 Вызывает Schema->TrySetDefaultValue(*BindingKeyPin, LexToString(BindingKey.GetIndex()))
82 Объявляет — UK2Node_IfThenElse* BranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
84 Вызывает BranchNode->AllocateDefaultPins()
88 Записывает в CallGetSubsystemNode->GetReturnValuePin()->PinType значение CallGetViewNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)->PinType
90 Вызывает ensure(Schema->TryCreateConnection(CallGetSubsystemNode->GetReturnValuePin(), CallGetViewNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
92 Вызывает ensure(Schema->TryCreateConnection(SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), CallGetViewNode->FindPinChecked(FName("UserWidget"))))
94 Вызывает ensure(Schema->TryCreateConnection(CallGetViewNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue), CallAreSourcesValidForBindingNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
96 Вызывает ensure(Schema->TryCreateConnection(CallAreSourcesValidForBindingNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue), BranchNode->GetConditionPin()))
98 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *BranchNode->GetExecPin())
100 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *BranchNode->GetThenPin())
102 Вызывает BreakAllNodeLinks()
```

<a id="sym-695296"></a>

## UMVVMK2Node_AreSourcesValidForBinding::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.cpp, строка 105 · function

```
UEdGraphPin * UMVVMK2Node_AreSourcesValidForBinding::GetThenPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Then. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Then)
```

<a id="sym-695297"></a>

## UMVVMK2Node_AreSourcesValidForBinding::GetElsePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.cpp, строка 110 · function

```
UEdGraphPin * UMVVMK2Node_AreSourcesValidForBinding::GetElsePin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Else. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Else)
```

<a id="sym-695298"></a>

## UMVVMK2Node_AreSourcesValidForBinding::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.h, строка 21 · prototype

```
void UMVVMK2Node_AreSourcesValidForBinding::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0696.md#sym-695295)

Комментарий исходника

```
~ Begin K2Node Interface.
```

<a id="sym-695299"></a>

## UMVVMK2Node_AreSourcesValidForBinding::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.h, строка 22 · prototype

```
void UMVVMK2Node_AreSourcesValidForBinding::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0696.md#sym-695294)

<a id="sym-695300"></a>

## UMVVMK2Node_AreSourcesValidForBinding::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.h, строка 26 · prototype

```
UEdGraphPin * UMVVMK2Node_AreSourcesValidForBinding::GetThenPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695296)

Комментарий исходника

```
Get the then output pin
```

<a id="sym-695301"></a>

## UMVVMK2Node_AreSourcesValidForBinding::GetElsePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForBinding.h, строка 28 · prototype

```
UEdGraphPin * UMVVMK2Node_AreSourcesValidForBinding::GetElsePin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695297)

Комментарий исходника

```
Get the else output pin
```

<a id="sym-695302"></a>

## UMVVMK2Node_AreSourcesValidForEvent::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForEvent.cpp, строка 26 · function

```
void UMVVMK2Node_AreSourcesValidForEvent::AllocateDefaultPins()
```

AST · строки 26–39

```
28 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
30 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
32 Объявляет — UEdGraphPin* TruePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
33 Записывает в TruePin->PinFriendlyName значение LOCTEXT("true", "true")
35 Объявляет — UEdGraphPin* FalsePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Else);
36 Записывает в FalsePin->PinFriendlyName значение LOCTEXT("false", "false")
38 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-695303"></a>

## UMVVMK2Node_AreSourcesValidForEvent::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForEvent.cpp, строка 41 · function

```
void UMVVMK2Node_AreSourcesValidForEvent::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 41–103

```
43 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
45 Если (!EventKey.IsValid())
47   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoEventKey", "Node @@ doesn't have a valid event key.").ToString(), this)
48   Вызывает BreakAllNodeLinks()
49   Завершает вызов без значения
52 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
54 Объявляет — UK2Node_CallFunction* CallGetSubsystemNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
56 Вызывает CallGetSubsystemNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(USubsystemBlueprintLibrary, GetEngineSubsystem), USubsystemBlueprintLibrary::StaticClass())
57 Вызывает CallGetSubsystemNode->AllocateDefaultPins()
58 Объявляет — UEdGraphPin* CallCreateClassTypePin = CallGetSubsystemNode->FindPinChecked(FName("Class"));
59 Записывает в CallCreateClassTypePin->DefaultObject значение UMVVMSubsystem::StaticClass()
62 Объявляет — UK2Node_CallFunction* CallGetViewNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
64 Вызывает CallGetViewNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UMVVMSubsystem, K2_GetViewFromUserWidget), UMVVMSubsystem::StaticClass())
65 Вызывает CallGetViewNode->AllocateDefaultPins()
68 Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
70 Вызывает SelfNode->AllocateDefaultPins()
73 Объявляет — UK2Node_CallFunction* CallAreSourcesValidForEventNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
75 Вызывает CallAreSourcesValidForEventNode->FunctionReference.SetExternalMember(FName("AreSourcesValidForEvent"), UMVVMView::StaticClass())
76 Вызывает CallAreSourcesValidForEventNode->AllocateDefaultPins()
78 Объявляет — UEdGraphPin* EventKeyPin = CallAreSourcesValidForEventNode->FindPinChecked(FName("EventKey"));
79 Вызывает Schema->TrySetDefaultValue(*EventKeyPin, LexToString(EventKey.GetIndex()))
82 Объявляет — UK2Node_IfThenElse* BranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
84 Вызывает BranchNode->AllocateDefaultPins()
88 Записывает в CallGetSubsystemNode->GetReturnValuePin()->PinType значение CallGetViewNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)->PinType
90 Вызывает ensure(Schema->TryCreateConnection(CallGetSubsystemNode->GetReturnValuePin(), CallGetViewNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
92 Вызывает ensure(Schema->TryCreateConnection(SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), CallGetViewNode->FindPinChecked(FName("UserWidget"))))
94 Вызывает ensure(Schema->TryCreateConnection(CallGetViewNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue), CallAreSourcesValidForEventNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
96 Вызывает ensure(Schema->TryCreateConnection(CallAreSourcesValidForEventNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue), BranchNode->GetConditionPin()))
98 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *BranchNode->GetExecPin())
100 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *BranchNode->GetThenPin())
102 Вызывает BreakAllNodeLinks()
```

<a id="sym-695304"></a>

## UMVVMK2Node_AreSourcesValidForEvent::GetElsePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForEvent.cpp, строка 105 · function

```
UEdGraphPin * UMVVMK2Node_AreSourcesValidForEvent::GetElsePin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Else. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Else)
```

<a id="sym-695305"></a>

## UMVVMK2Node_AreSourcesValidForEvent::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForEvent.h, строка 21 · prototype

```
void UMVVMK2Node_AreSourcesValidForEvent::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0696.md#sym-695303)

Комментарий исходника

```
~ Begin K2Node Interface.
```

<a id="sym-695306"></a>

## UMVVMK2Node_AreSourcesValidForEvent::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForEvent.h, строка 22 · prototype

```
void UMVVMK2Node_AreSourcesValidForEvent::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0696.md#sym-695302)

<a id="sym-695307"></a>

## UMVVMK2Node_AreSourcesValidForEvent::GetElsePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_AreSourcesValidForEvent.h, строка 26 · prototype

```
UEdGraphPin * UMVVMK2Node_AreSourcesValidForEvent::GetElsePin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695304)

Комментарий исходника

```
Get the else output pin
```

<a id="sym-695308"></a>

## UMVVMK2Node_IsConditionValid::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 31 · function

```
void UMVVMK2Node_IsConditionValid::AllocateDefaultPins()
```

AST · строки 31–48

```
33 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
35 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
36 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Byte, StaticEnum<EMVVMConditionOperation>(), PN_Operation)
37 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, PN_Value)
38 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, PN_CompareValue)
39 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, PN_CompareMaxValue)
41 Объявляет — UEdGraphPin* TruePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
42 Записывает в TruePin->PinFriendlyName значение LOCTEXT("true", "true")
44 Объявляет — UEdGraphPin* FalsePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Else);
45 Записывает в FalsePin->PinFriendlyName значение LOCTEXT("false", "false")
47 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-695309"></a>

## UMVVMK2Node_IsConditionValid::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 50 · function

```
void UMVVMK2Node_IsConditionValid::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 50–106

```
52 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
54 Если (!ConditionKey.IsValid())
56   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("NoConditionKey", "Node @@ doesn't have a valid condition key.").ToString(), this)
57   Вызывает BreakAllNodeLinks()
58   Завершает вызов без значения
61 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
63 Объявляет — UK2Node_CallFunction* CallGetSubsystemNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
65 Вызывает CallGetSubsystemNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(USubsystemBlueprintLibrary, GetEngineSubsystem), USubsystemBlueprintLibrary::StaticClass())
66 Вызывает CallGetSubsystemNode->AllocateDefaultPins()
67 Объявляет — UEdGraphPin* CallCreateClassTypePin = CallGetSubsystemNode->FindPinChecked(FName("Class"));
68 Записывает в CallCreateClassTypePin->DefaultObject значение UMVVMSubsystem::StaticClass()
71 Объявляет — UK2Node_CallFunction* CallCompareFloatValuesNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
73 Вызывает CallCompareFloatValuesNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UMVVMSubsystem, K2_CompareFloatValues), UMVVMSubsystem::StaticClass())
74 Вызывает CallCompareFloatValuesNode->AllocateDefaultPins()
77 Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
79 Вызывает SelfNode->AllocateDefaultPins()
82 Объявляет — UK2Node_IfThenElse* BranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
84 Вызывает BranchNode->AllocateDefaultPins()
88 Записывает в CallGetSubsystemNode->GetReturnValuePin()->PinType значение CallCompareFloatValuesNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)->PinType
90 Вызывает ensure(Schema->TryCreateConnection(CallGetSubsystemNode->GetReturnValuePin(), CallCompareFloatValuesNode->FindPinChecked(UEdGraphSchema_K2::PN_Self)))
92 Вызывает ensure(Schema->TryCreateConnection(CallCompareFloatValuesNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue), BranchNode->GetConditionPin()))
93 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOperationPin(), *CallCompareFloatValuesNode->FindPinChecked(FName("Operation")))
94 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetValuePin(), *CallCompareFloatValuesNode->FindPinChecked(FName("Value")))
95 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetCompareValuePin(), *CallCompareFloatValuesNode->FindPinChecked(FName("CompareValue")))
96 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetCompareMaxValuePin(), *CallCompareFloatValuesNode->FindPinChecked(FName("CompareMaxValue")))
98 Вызывает ensure(Schema->TryCreateConnection(CallCompareFloatValuesNode->GetThenPin(), BranchNode->GetExecPin()))
101 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *CallCompareFloatValuesNode->GetExecPin())
103 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *BranchNode->GetThenPin())
105 Вызывает BreakAllNodeLinks()
```

<a id="sym-695310"></a>

## UMVVMK2Node_IsConditionValid::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 108 · function

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetThenPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Then. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Then)
```

<a id="sym-695311"></a>

## UMVVMK2Node_IsConditionValid::GetElsePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 113 · function

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetElsePin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Else. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Else)
```

<a id="sym-695312"></a>

## UMVVMK2Node_IsConditionValid::GetOperationPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 118 · function

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetOperationPin() const
```

Возвращает результат FindPinChecked с аргументами PN_Operation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FindPinChecked(PN_Operation)
```

<a id="sym-695313"></a>

## UMVVMK2Node_IsConditionValid::GetValuePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 123 · function

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetValuePin() const
```

Возвращает результат FindPinChecked с аргументами PN_Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FindPinChecked(PN_Value)
```

<a id="sym-695314"></a>

## UMVVMK2Node_IsConditionValid::GetCompareValuePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 128 · function

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetCompareValuePin() const
```

Возвращает результат FindPinChecked с аргументами PN_CompareValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FindPinChecked(PN_CompareValue)
```

<a id="sym-695315"></a>

## UMVVMK2Node_IsConditionValid::GetCompareMaxValuePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.cpp, строка 133 · function

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetCompareMaxValuePin() const
```

Возвращает результат FindPinChecked с аргументами PN_CompareMaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает FindPinChecked(PN_CompareMaxValue)
```

<a id="sym-695316"></a>

## UMVVMK2Node_IsConditionValid::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 21 · prototype

```
void UMVVMK2Node_IsConditionValid::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0696.md#sym-695309)

Комментарий исходника

```
~ Begin K2Node Interface.
```

<a id="sym-695317"></a>

## UMVVMK2Node_IsConditionValid::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 22 · prototype

```
void UMVVMK2Node_IsConditionValid::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0696.md#sym-695308)

<a id="sym-695318"></a>

## UMVVMK2Node_IsConditionValid::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 26 · prototype

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetThenPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695310)

Комментарий исходника

```
Get the then output pin
```

<a id="sym-695319"></a>

## UMVVMK2Node_IsConditionValid::GetElsePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 28 · prototype

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetElsePin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695311)

Комментарий исходника

```
Get the else output pin
```

<a id="sym-695320"></a>

## UMVVMK2Node_IsConditionValid::GetOperationPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 30 · prototype

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetOperationPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695312)

<a id="sym-695321"></a>

## UMVVMK2Node_IsConditionValid::GetValuePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 31 · prototype

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetValuePin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695313)

<a id="sym-695322"></a>

## UMVVMK2Node_IsConditionValid::GetCompareValuePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 32 · prototype

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetCompareValuePin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695314)

<a id="sym-695323"></a>

## UMVVMK2Node_IsConditionValid::GetCompareMaxValuePin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_IsConditionValid.h, строка 33 · prototype

```
UEdGraphPin * UMVVMK2Node_IsConditionValid::GetCompareMaxValuePin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695315)

<a id="sym-695324"></a>

## UMVVMK2Node_LoadSoftResource::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 33 · function

```
void UMVVMK2Node_LoadSoftResource::AllocateDefaultPins()
```

AST · строки 33–49

```
35 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
37 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
40 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
43 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Completed)
45 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_SoftObject, GetInputResourceClass(), GetInputPinName())
46 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, GetInputResourceClass(), GetOutputPinName())
48 Вызывает UK2Node::AllocateDefaultPins()
```

<a id="sym-695325"></a>

## UMVVMK2Node_LoadSoftResource::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 51 · function

```
void UMVVMK2Node_LoadSoftResource::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 51–89

```
53 Вызывает UK2Node::ExpandNode(CompilerContext, SourceGraph)
55 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
57 Объявляет — UK2Node_LoadAsset* CallLoadAssetNode = CompilerContext.SpawnIntermediateNode<UK2Node_LoadAsset>(this, SourceGraph);
59 Вызывает CallLoadAssetNode->AllocateDefaultPins()
61 Объявляет — UEdGraphPin* LoadAssetInput = CallLoadAssetNode->FindPinChecked(CallLoadAssetNode->GetInputPinName());
62 Объявляет — UEdGraphPin* LoadAssetOutput = CallLoadAssetNode->FindPinChecked(CallLoadAssetNode->GetOutputPinName());
64 Объявляет — UK2Node_DynamicCast* CastNode = CompilerContext.SpawnIntermediateNode<UK2Node_DynamicCast>(this, SourceGraph);
66 Записывает в CastNode->TargetType значение GetInputResourceClass()
67 Вызывает CastNode->AllocateDefaultPins()
69 Объявляет — UEdGraphPin* CastInput = CastNode->GetCastSourcePin();
70 Объявляет — UEdGraphPin* CastOutput = CastNode->GetCastResultPin();
73 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *CallLoadAssetNode->GetExecPin())
75 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *CallLoadAssetNode->GetThenPin())
77 Вызывает ensure(Schema->TryCreateConnection(CallLoadAssetNode->FindPinChecked(UEdGraphSchema_K2::PN_Completed), CastNode->GetExecPin()))
79 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetCompletedPin(), *CastNode->GetThenPin())
82 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(GetInputPinName()), *LoadAssetInput)
84 Вызывает ensure(Schema->TryCreateConnection(LoadAssetOutput, CastInput))
86 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(GetOutputPinName()), *CastOutput)
88 Вызывает BreakAllNodeLinks()
```

<a id="sym-695326"></a>

## UMVVMK2Node_LoadSoftResource::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 91 · function

```
UEdGraphPin * UMVVMK2Node_LoadSoftResource::GetThenPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Then. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Then)
```

<a id="sym-695327"></a>

## UMVVMK2Node_LoadSoftResource::GetCompletedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 96 · function

```
UEdGraphPin * UMVVMK2Node_LoadSoftResource::GetCompletedPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Completed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Completed)
```

<a id="sym-695328"></a>

## UMVVMK2Node_LoadSoftResource::GetOutputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 101 · function

```
const FName & UMVVMK2Node_LoadSoftResource::GetOutputPinName() const
```

Границы Ctags · строки 101–105

```
103 Объявляет — static const FName OutputPinName("Result");
104 Возвращает OutputPinName
```

<a id="sym-695329"></a>

## UMVVMK2Node_LoadSoftResource::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 107 · function

```
UClass * UMVVMK2Node_LoadSoftResource::GetInputResourceClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 107–110

```
109 Возвращает nullptr
```

<a id="sym-695330"></a>

## UMVVMK2Node_LoadSoftTexture::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 116 · function

```
FText UMVVMK2Node_LoadSoftTexture::GetTooltipText() const
```

AST · строки 116–119

```
118 Возвращает FText(LOCTEXT("UMVVMK2Node_LoadSoftTextureGetTooltipText", "Asynchronously loads a Soft Texture Reference and returns that texture on successful load"))
```

<a id="sym-695331"></a>

## UMVVMK2Node_LoadSoftTexture::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 121 · function

```
FText UMVVMK2Node_LoadSoftTexture::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 121–124

```
123 Возвращает FText(LOCTEXT("UMVVMK2Node_LoadSoftTextureGetNodeTitle", "Load From Soft Texture"))
```

<a id="sym-695332"></a>

## UMVVMK2Node_LoadSoftTexture::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 126 · function

```
const FName & UMVVMK2Node_LoadSoftTexture::GetInputPinName() const
```

Границы Ctags · строки 126–131

```
129 Объявляет — static const FName InputPinName("Texture");
130 Возвращает InputPinName
```

<a id="sym-695333"></a>

## UMVVMK2Node_LoadSoftTexture::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 133 · function

```
UClass * UMVVMK2Node_LoadSoftTexture::GetInputResourceClass() const
```

Возвращает результат UTexture2D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает UTexture2D::StaticClass()
```

<a id="sym-695334"></a>

## UMVVMK2Node_LoadSoftMaterial::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 142 · function

```
FText UMVVMK2Node_LoadSoftMaterial::GetTooltipText() const
```

AST · строки 142–145

```
144 Возвращает FText(LOCTEXT("UMVVMK2Node_LoadSoftMaterialGetTooltipText", "Asynchronously loads a Soft Material Reference and returns that material on successful load"))
```

<a id="sym-695335"></a>

## UMVVMK2Node_LoadSoftMaterial::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 147 · function

```
FText UMVVMK2Node_LoadSoftMaterial::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 147–150

```
149 Возвращает FText(LOCTEXT("UMVVMK2Node_LoadSoftMaterialGetNodeTitle", "Load From Soft Material"))
```

<a id="sym-695336"></a>

## UMVVMK2Node_LoadSoftMaterial::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 152 · function

```
const FName & UMVVMK2Node_LoadSoftMaterial::GetInputPinName() const
```

Границы Ctags · строки 152–157

```
155 Объявляет — static const FName InputPinName("Material");
156 Возвращает InputPinName
```

<a id="sym-695337"></a>

## UMVVMK2Node_LoadSoftMaterial::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 159 · function

```
UClass * UMVVMK2Node_LoadSoftMaterial::GetInputResourceClass() const
```

Возвращает результат UMaterialInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает UMaterialInterface::StaticClass()
```

<a id="sym-695338"></a>

## UMVVMK2Node_LoadSoftInputAction::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 168 · function

```
FText UMVVMK2Node_LoadSoftInputAction::GetTooltipText() const
```

AST · строки 168–171

```
170 Возвращает FText(LOCTEXT("UMVVMK2Node_LoadSoftInputActionGetTooltipText", "Asynchronously loads a Soft Input Action Reference and returns that Input Action on successful load"))
```

<a id="sym-695339"></a>

## UMVVMK2Node_LoadSoftInputAction::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 173 · function

```
FText UMVVMK2Node_LoadSoftInputAction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 173–176

```
175 Возвращает FText(LOCTEXT("UMVVMK2Node_LoadSoftInputActionGetNodeTitle", "Load From Soft Input Action"))
```

<a id="sym-695340"></a>

## UMVVMK2Node_LoadSoftInputAction::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 178 · function

```
const FName & UMVVMK2Node_LoadSoftInputAction::GetInputPinName() const
```

Границы Ctags · строки 178–182

```
180 Объявляет — static const FName InputPinName("InputAction");
181 Возвращает InputPinName
```

<a id="sym-695341"></a>

## UMVVMK2Node_LoadSoftInputAction::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.cpp, строка 184 · function

```
UClass * UMVVMK2Node_LoadSoftInputAction::GetInputResourceClass() const
```

Возвращает результат UInputAction::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает UInputAction::StaticClass()
```

<a id="sym-695342"></a>

## UMVVMK2Node_LoadSoftResource::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 27 · prototype

```
void UMVVMK2Node_LoadSoftResource::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0696.md#sym-695324)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695343"></a>

## UMVVMK2Node_LoadSoftResource::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 31 · prototype

```
void UMVVMK2Node_LoadSoftResource::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0696.md#sym-695325)

Комментарий исходника

```
~ Begin K2Node Interface.
```

<a id="sym-695344"></a>

## UMVVMK2Node_LoadSoftResource::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 35 · prototype

```
UEdGraphPin * UMVVMK2Node_LoadSoftResource::GetThenPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695326)

Комментарий исходника

```
Get the then output pin
```

<a id="sym-695345"></a>

## UMVVMK2Node_LoadSoftResource::GetCompletedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 38 · prototype

```
UEdGraphPin * UMVVMK2Node_LoadSoftResource::GetCompletedPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695327)

Комментарий исходника

```
Get the then output pin
```

<a id="sym-695346"></a>

## UMVVMK2Node_LoadSoftResource::GetOutputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 43 · prototype

```
const FName & UMVVMK2Node_LoadSoftResource::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695328)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695347"></a>

## UMVVMK2Node_LoadSoftResource::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 47 · prototype

```
UClass * UMVVMK2Node_LoadSoftResource::GetInputResourceClass() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695329)

Комментарий исходника

```
Get the type of the input arg pin
```

<a id="sym-695348"></a>

## UMVVMK2Node_LoadSoftTexture::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 61 · prototype

```
FText UMVVMK2Node_LoadSoftTexture::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695330)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695349"></a>

## UMVVMK2Node_LoadSoftTexture::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 62 · prototype

```
FText UMVVMK2Node_LoadSoftTexture::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695331)

<a id="sym-695350"></a>

## UMVVMK2Node_LoadSoftTexture::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 67 · prototype

```
const FName & UMVVMK2Node_LoadSoftTexture::GetInputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695332)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695351"></a>

## UMVVMK2Node_LoadSoftTexture::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 71 · prototype

```
UClass * UMVVMK2Node_LoadSoftTexture::GetInputResourceClass() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695333)

Комментарий исходника

```
~ Begin UMVVMK2Node_LoadSoftResource Interface.
```

<a id="sym-695352"></a>

## UMVVMK2Node_LoadSoftMaterial::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 86 · prototype

```
FText UMVVMK2Node_LoadSoftMaterial::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695334)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695353"></a>

## UMVVMK2Node_LoadSoftMaterial::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 87 · prototype

```
FText UMVVMK2Node_LoadSoftMaterial::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695335)

<a id="sym-695354"></a>

## UMVVMK2Node_LoadSoftMaterial::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 92 · prototype

```
const FName & UMVVMK2Node_LoadSoftMaterial::GetInputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695336)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695355"></a>

## UMVVMK2Node_LoadSoftMaterial::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 96 · prototype

```
UClass * UMVVMK2Node_LoadSoftMaterial::GetInputResourceClass() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695337)

Комментарий исходника

```
~ Begin UMVVMK2Node_LoadSoftResource Interface.
```

<a id="sym-695356"></a>

## UMVVMK2Node_LoadSoftInputAction::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 107 · prototype

```
FText UMVVMK2Node_LoadSoftInputAction::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695338)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695357"></a>

## UMVVMK2Node_LoadSoftInputAction::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 108 · prototype

```
FText UMVVMK2Node_LoadSoftInputAction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695339)

<a id="sym-695358"></a>

## UMVVMK2Node_LoadSoftInputAction::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 113 · prototype

```
const FName & UMVVMK2Node_LoadSoftInputAction::GetInputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695340)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695359"></a>

## UMVVMK2Node_LoadSoftInputAction::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_LoadSoftResource.h, строка 117 · prototype

```
UClass * UMVVMK2Node_LoadSoftInputAction::GetInputResourceClass() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695341)

Комментарий исходника

```
~ Begin UMVVMK2Node_LoadSoftResource Interface.
```

<a id="sym-695360"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 41 · function

```
void UMVVMK2Node_MakeBrushFromSoftResource::AllocateDefaultPins()
```

AST · строки 41–59

```
43 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
45 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
48 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
51 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Completed)
53 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_SoftObject, GetInputResourceClass(), GetInputPinName())
54 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Int, nullptr, UE::MVVM::Private::PinNames::Width)
55 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Int, nullptr, UE::MVVM::Private::PinNames::Height)
56 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FSlateBrush::StaticStruct(), GetOutputPinName())
58 Вызывает UK2Node::AllocateDefaultPins()
```

<a id="sym-695361"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 61 · function

```
void UMVVMK2Node_MakeBrushFromSoftResource::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 61–116

```
63 Вызывает UK2Node::ExpandNode(CompilerContext, SourceGraph)
65 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
67 Объявляет — UK2Node_LoadAsset* CallLoadAssetNode = CompilerContext.SpawnIntermediateNode<UK2Node_LoadAsset>(this, SourceGraph);
69 Вызывает CallLoadAssetNode->AllocateDefaultPins()
71 Объявляет — UEdGraphPin* LoadAssetInput = CallLoadAssetNode->FindPinChecked(CallLoadAssetNode->GetInputPinName());
72 Объявляет — UEdGraphPin* LoadAssetOutput = CallLoadAssetNode->FindPinChecked(CallLoadAssetNode->GetOutputPinName());
74 Объявляет — UK2Node_CallFunction* CallMakeBrushFrom = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
76 Вызывает CallMakeBrushFrom->FunctionReference.SetExternalMember(GetMakeBrushFunctionName(), UWidgetBlueprintLibrary::StaticClass())
77 Вызывает CallMakeBrushFrom->AllocateDefaultPins()
80 Объявляет — UEdGraphPin* CallMakeBrushFromResourcePin = CallMakeBrushFrom->FindPinChecked(GetInputPinName());
81 Объявляет — UEdGraphPin* CallMakeBrushFromWidthPin = CallMakeBrushFrom->FindPinChecked(UE::MVVM::Private::PinNames::Width);
82 Объявляет — UEdGraphPin* CallMakeBrushFromHeightPin = CallMakeBrushFrom->FindPinChecked(UE::MVVM::Private::PinNames::Height);
83 Объявляет — UEdGraphPin* CallMakeBrushFromResultPin = CallMakeBrushFrom->GetReturnValuePin();
85 Объявляет — UK2Node_DynamicCast* CastNode = CompilerContext.SpawnIntermediateNode<UK2Node_DynamicCast>(this, SourceGraph);
87 Записывает в CastNode->TargetType значение GetInputResourceClass()
88 Вызывает CastNode->AllocateDefaultPins()
90 Объявляет — UEdGraphPin* CastInput = CastNode->GetCastSourcePin();
91 Объявляет — UEdGraphPin* CastOutput = CastNode->GetCastResultPin();
94 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *CallLoadAssetNode->GetExecPin())
96 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *CallLoadAssetNode->GetThenPin())
98 Вызывает ensure(Schema->TryCreateConnection(CallLoadAssetNode->FindPinChecked(UEdGraphSchema_K2::PN_Completed), CastNode->GetExecPin()))
100 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetCompletedPin(), *CastNode->GetThenPin())
103 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(GetInputPinName()), *LoadAssetInput)
105 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UE::MVVM::Private::PinNames::Width), *CallMakeBrushFromWidthPin)
107 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UE::MVVM::Private::PinNames::Height), *CallMakeBrushFromHeightPin)
109 Вызывает ensure(Schema->TryCreateConnection(LoadAssetOutput, CastInput))
111 Вызывает ensure(Schema->TryCreateConnection(CastOutput, CallMakeBrushFromResourcePin))
113 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(GetOutputPinName()), *CallMakeBrushFromResultPin)
115 Вызывает BreakAllNodeLinks()
```

<a id="sym-695362"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 118 · function

```
UEdGraphPin * UMVVMK2Node_MakeBrushFromSoftResource::GetThenPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Then. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Then)
```

<a id="sym-695363"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetCompletedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 123 · function

```
UEdGraphPin * UMVVMK2Node_MakeBrushFromSoftResource::GetCompletedPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Completed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Completed)
```

<a id="sym-695364"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetOutputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 128 · function

```
const FName & UMVVMK2Node_MakeBrushFromSoftResource::GetOutputPinName() const
```

Границы Ctags · строки 128–132

```
130 Объявляет — static const FName OutputPinName("SlateBrush");
131 Возвращает OutputPinName
```

<a id="sym-695365"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 134 · function

```
UClass * UMVVMK2Node_MakeBrushFromSoftResource::GetInputResourceClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 134–137

```
136 Возвращает nullptr
```

<a id="sym-695366"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetMakeBrushFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 139 · function

```
FName UMVVMK2Node_MakeBrushFromSoftResource::GetMakeBrushFunctionName() const
```

AST · строки 139–142

```
141 Возвращает NAME_None
```

<a id="sym-695367"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 148 · function

```
FText UMVVMK2Node_MakeBrushFromSoftTexture::GetTooltipText() const
```

AST · строки 148–151

```
150 Возвращает FText(LOCTEXT("UMVVMK2Node_MakeBrushFromSoftTextureGetTooltipText", "Asynchronously loads a Soft Texture Reference and returns a slate brush using that texture on successful load"))
```

<a id="sym-695368"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 153 · function

```
FText UMVVMK2Node_MakeBrushFromSoftTexture::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 153–156

```
155 Возвращает FText(LOCTEXT("UMVVMK2Node_MakeBrushFromSoftTextureGetNodeTitle", "Make Brush From Soft Texture"))
```

<a id="sym-695369"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 158 · function

```
const FName & UMVVMK2Node_MakeBrushFromSoftTexture::GetInputPinName() const
```

Границы Ctags · строки 158–163

```
161 Объявляет — static const FName InputPinName("Texture");
162 Возвращает InputPinName
```

<a id="sym-695370"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 165 · function

```
UClass * UMVVMK2Node_MakeBrushFromSoftTexture::GetInputResourceClass() const
```

Возвращает результат UTexture2D::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает UTexture2D::StaticClass()
```

<a id="sym-695371"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetMakeBrushFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 170 · function

```
FName UMVVMK2Node_MakeBrushFromSoftTexture::GetMakeBrushFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UWidgetBlueprintLibrary, MakeBrushFromTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает GET_FUNCTION_NAME_CHECKED(UWidgetBlueprintLibrary, MakeBrushFromTexture)
```

<a id="sym-695372"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 179 · function

```
FText UMVVMK2Node_MakeBrushFromSoftMaterial::GetTooltipText() const
```

AST · строки 179–182

```
181 Возвращает FText(LOCTEXT("UMVVMK2Node_MakeBrushFromSoftMaterialGetTooltipText", "Asynchronously loads a Soft Material Reference and returns a slate brush using that material on successful load"))
```

<a id="sym-695373"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 184 · function

```
FText UMVVMK2Node_MakeBrushFromSoftMaterial::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 184–187

```
186 Возвращает FText(LOCTEXT("UMVVMK2Node_MakeBrushFromSoftMaterialGetNodeTitle", "Make Brush From Soft Material"))
```

<a id="sym-695374"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 189 · function

```
const FName & UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputPinName() const
```

Границы Ctags · строки 189–194

```
192 Объявляет — static const FName InputPinName("Material");
193 Возвращает InputPinName
```

<a id="sym-695375"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 196 · function

```
UClass * UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputResourceClass() const
```

Возвращает результат UMaterialInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает UMaterialInterface::StaticClass()
```

<a id="sym-695376"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetMakeBrushFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.cpp, строка 201 · function

```
FName UMVVMK2Node_MakeBrushFromSoftMaterial::GetMakeBrushFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами UWidgetBlueprintLibrary, MakeBrushFromMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает GET_FUNCTION_NAME_CHECKED(UWidgetBlueprintLibrary, MakeBrushFromMaterial)
```

<a id="sym-695377"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 27 · prototype

```
void UMVVMK2Node_MakeBrushFromSoftResource::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0696.md#sym-695360)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695378"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 31 · prototype

```
void UMVVMK2Node_MakeBrushFromSoftResource::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0696.md#sym-695361)

Комментарий исходника

```
~ Begin K2Node Interface.
```

<a id="sym-695379"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 35 · prototype

```
UEdGraphPin * UMVVMK2Node_MakeBrushFromSoftResource::GetThenPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695362)

Комментарий исходника

```
Get the then output pin
```

<a id="sym-695380"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetCompletedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 38 · prototype

```
UEdGraphPin * UMVVMK2Node_MakeBrushFromSoftResource::GetCompletedPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695363)

Комментарий исходника

```
Get the completed output pin
```

<a id="sym-695381"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetOutputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 43 · prototype

```
const FName & UMVVMK2Node_MakeBrushFromSoftResource::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695364)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695382"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 47 · prototype

```
UClass * UMVVMK2Node_MakeBrushFromSoftResource::GetInputResourceClass() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695365)

Комментарий исходника

```
Get the type of the input arg pin
```

<a id="sym-695383"></a>

## UMVVMK2Node_MakeBrushFromSoftResource::GetMakeBrushFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 50 · prototype

```
FName UMVVMK2Node_MakeBrushFromSoftResource::GetMakeBrushFunctionName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695366)

Комментарий исходника

```
Get the name of the function
```

<a id="sym-695384"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 64 · prototype

```
FText UMVVMK2Node_MakeBrushFromSoftTexture::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695367)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695385"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 65 · prototype

```
FText UMVVMK2Node_MakeBrushFromSoftTexture::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695368)

<a id="sym-695386"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 70 · prototype

```
const FName & UMVVMK2Node_MakeBrushFromSoftTexture::GetInputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695369)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695387"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 74 · prototype

```
UClass * UMVVMK2Node_MakeBrushFromSoftTexture::GetInputResourceClass() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695370)

Комментарий исходника

```
~ Begin UMVVMK2Node_MakeBrushFromSoftResource Interface.
```

<a id="sym-695388"></a>

## UMVVMK2Node_MakeBrushFromSoftTexture::GetMakeBrushFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 75 · prototype

```
FName UMVVMK2Node_MakeBrushFromSoftTexture::GetMakeBrushFunctionName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695371)

<a id="sym-695389"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 90 · prototype

```
FText UMVVMK2Node_MakeBrushFromSoftMaterial::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695372)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695390"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 91 · prototype

```
FText UMVVMK2Node_MakeBrushFromSoftMaterial::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695373)

<a id="sym-695391"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 96 · prototype

```
const FName & UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695374)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695392"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputResourceClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 100 · prototype

```
UClass * UMVVMK2Node_MakeBrushFromSoftMaterial::GetInputResourceClass() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695375)

Комментарий исходника

```
~ Begin UMVVMK2Node_MakeBrushFromSoftResource Interface.
```

<a id="sym-695393"></a>

## UMVVMK2Node_MakeBrushFromSoftMaterial::GetMakeBrushFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_MakeBrushFromSoftResource.h, строка 101 · prototype

```
FName UMVVMK2Node_MakeBrushFromSoftMaterial::GetMakeBrushFunctionName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695376)

<a id="sym-695394"></a>

## UMVVMK2Node_SetSoftTextureParameter::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 29 · function

```
void UMVVMK2Node_SetSoftTextureParameter::AllocateDefaultPins()
```

AST · строки 29–47

```
31 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
33 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
36 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
39 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Completed)
41 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FSlateBrush::StaticStruct(), UE::MVVM::Private::PinNames::TargetBrushName)
42 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Name, nullptr, UE::MVVM::Private::PinNames::ParamName)
43 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_SoftObject, UTexture2D::StaticClass(), UE::MVVM::Private::PinNames::InputPinName)
44 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FSlateBrush::StaticStruct(), UE::MVVM::Private::PinNames::OutputPinName)
46 Вызывает UK2Node::AllocateDefaultPins()
```

<a id="sym-695395"></a>

## UMVVMK2Node_SetSoftTextureParameter::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 49 · function

```
void UMVVMK2Node_SetSoftTextureParameter::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 49–104

```
51 Вызывает UK2Node::ExpandNode(CompilerContext, SourceGraph)
53 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
55 Объявляет — UK2Node_LoadAsset* CallLoadAssetNode = CompilerContext.SpawnIntermediateNode<UK2Node_LoadAsset>(this, SourceGraph);
57 Вызывает CallLoadAssetNode->AllocateDefaultPins()
59 Объявляет — UEdGraphPin* LoadAssetInput = CallLoadAssetNode->FindPinChecked(CallLoadAssetNode->GetInputPinName());
60 Объявляет — UEdGraphPin* LoadAssetOutput = CallLoadAssetNode->FindPinChecked(CallLoadAssetNode->GetOutputPinName());
62 Объявляет — UK2Node_CallFunction* CallSetTextureParameter = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
64 Вызывает CallSetTextureParameter->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UMVVMSlateBrushConversionLibrary, Conv_SetTextureParameter), UMVVMSlateBrushConversionLibrary::StaticClass())
65 Вызывает CallSetTextureParameter->AllocateDefaultPins()
68 Объявляет — UEdGraphPin* CallSetTextureParameterTexturePin = CallSetTextureParameter->FindPinChecked(FName("Value"));
69 Объявляет — UEdGraphPin* CallSetTextureParameterBrushPin = CallSetTextureParameter->FindPinChecked(FName("Brush"));
70 Объявляет — UEdGraphPin* CallSetTextureParameterParameterPin = CallSetTextureParameter->FindPinChecked(FName("ParameterName"));
71 Объявляет — UEdGraphPin* CallSetTextureParameterResultPin = CallSetTextureParameter->GetReturnValuePin();
73 Объявляет — UK2Node_DynamicCast* CastNode = CompilerContext.SpawnIntermediateNode<UK2Node_DynamicCast>(this, SourceGraph);
75 Записывает в CastNode->TargetType значение UTexture2D::StaticClass()
76 Вызывает CastNode->AllocateDefaultPins()
78 Объявляет — UEdGraphPin* CastInput = CastNode->GetCastSourcePin();
79 Объявляет — UEdGraphPin* CastOutput = CastNode->GetCastResultPin();
82 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *CallLoadAssetNode->GetExecPin())
84 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *CallLoadAssetNode->GetThenPin())
86 Вызывает ensure(Schema->TryCreateConnection(CallLoadAssetNode->FindPinChecked(UEdGraphSchema_K2::PN_Completed), CastNode->GetExecPin()))
88 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetCompletedPin(), *CastNode->GetThenPin())
91 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UE::MVVM::Private::PinNames::InputPinName), *LoadAssetInput)
93 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UE::MVVM::Private::PinNames::TargetBrushName), *CallSetTextureParameterBrushPin)
95 Записывает в CallSetTextureParameterParameterPin->DefaultValue значение FindPinChecked(UE::MVVM::Private::PinNames::ParamName)->DefaultValue
97 Вызывает ensure(Schema->TryCreateConnection(LoadAssetOutput, CastInput))
99 Вызывает ensure(Schema->TryCreateConnection(CastOutput, CallSetTextureParameterTexturePin))
101 Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(GetOutputPinName()), *CallSetTextureParameterResultPin)
103 Вызывает BreakAllNodeLinks()
```

<a id="sym-695396"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 106 · function

```
UEdGraphPin * UMVVMK2Node_SetSoftTextureParameter::GetThenPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Then. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Then)
```

<a id="sym-695397"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetCompletedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 111 · function

```
UEdGraphPin * UMVVMK2Node_SetSoftTextureParameter::GetCompletedPin() const
```

Возвращает результат FindPinChecked с аргументами UEdGraphSchema_K2::PN_Completed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает FindPinChecked(UEdGraphSchema_K2::PN_Completed)
```

<a id="sym-695398"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetOutputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 116 · function

```
const FName & UMVVMK2Node_SetSoftTextureParameter::GetOutputPinName() const
```

Границы Ctags · строки 116–119

```
118 Возвращает UE::MVVM::Private::PinNames::OutputPinName
```

<a id="sym-695399"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 121 · function

```
const FName & UMVVMK2Node_SetSoftTextureParameter::GetInputPinName() const
```

Границы Ctags · строки 121–124

```
123 Возвращает UE::MVVM::Private::PinNames::InputPinName
```

<a id="sym-695400"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 126 · function

```
FText UMVVMK2Node_SetSoftTextureParameter::GetTooltipText() const
```

AST · строки 126–129

```
128 Возвращает FText(LOCTEXT("UMVVMK2Node_SetSoftTextureParameterGetTooltipText", "Asynchronously loads a Soft Texture Reference and sets the texture property on the slate brush"))
```

<a id="sym-695401"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.cpp, строка 131 · function

```
FText UMVVMK2Node_SetSoftTextureParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 131–134

```
133 Возвращает FText(LOCTEXT("UMVVMK2Node_SetSoftTextureParameterGetNodeTitle", "Set Soft Texture Parameter"))
```

<a id="sym-695402"></a>

## UMVVMK2Node_SetSoftTextureParameter::AllocateDefaultPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 27 · prototype

```
void UMVVMK2Node_SetSoftTextureParameter::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0696.md#sym-695394)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695403"></a>

## UMVVMK2Node_SetSoftTextureParameter::ExpandNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 31 · prototype

```
void UMVVMK2Node_SetSoftTextureParameter::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0696.md#sym-695395)

Комментарий исходника

```
~ Begin K2Node Interface.
```

<a id="sym-695404"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetThenPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 35 · prototype

```
UEdGraphPin * UMVVMK2Node_SetSoftTextureParameter::GetThenPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695396)

Комментарий исходника

```
Get the then output pin
```

<a id="sym-695405"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetCompletedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 38 · prototype

```
UEdGraphPin * UMVVMK2Node_SetSoftTextureParameter::GetCompletedPin() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695397)

Комментарий исходника

```
Get the completed output pin
```

<a id="sym-695406"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetOutputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 43 · prototype

```
const FName & UMVVMK2Node_SetSoftTextureParameter::GetOutputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695398)

Комментарий исходника

```
~ Begin UK2Node_LoadAsset Interface.
```

<a id="sym-695407"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetInputPinName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 44 · prototype

```
const FName & UMVVMK2Node_SetSoftTextureParameter::GetInputPinName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695399)

<a id="sym-695408"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetTooltipText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 49 · prototype

```
FText UMVVMK2Node_SetSoftTextureParameter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695400)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-695409"></a>

## UMVVMK2Node_SetSoftTextureParameter::GetNodeTitle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Private/Node/MVVMK2Node_SetSoftTextureParameter.h, строка 50 · prototype

```
FText UMVVMK2Node_SetSoftTextureParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695401)

<a id="sym-695410"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::FFieldPathHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 30 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::FFieldPathHandle()
```

AST · строки 30–33

```
31 Инициализирует — : Id(0)
32 Пустое тело функции.
```

<a id="sym-695411"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::MakeHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 35 · function

```
FFieldPathHandle UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::MakeHandle()
```

AST · строки 35–41

```
37 Объявляет — FFieldPathHandle Handle;
38 Операция — ++IdGenerator
39 Записывает в Handle.Id значение IdGenerator
40 Возвращает Handle
```

<a id="sym-695412"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 43 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 43–46

```
45 Возвращает Id != 0
```

<a id="sym-695413"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 48 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::operator ==(const FFieldPathHandle & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 48–51

```
50 Возвращает Id == Other.Id
```

<a id="sym-695414"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 53 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FFieldPathHandle::operator !=(const FFieldPathHandle & Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 53–56

```
55 Возвращает Id != Other.Id
```

<a id="sym-695415"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 58 · function

```
uint32 UE::MVVM::FCompiledBindingLibraryCompiler::GetTypeHash(const FFieldPathHandle & Handle)
```

AST · строки 58–61

```
60 Возвращает ::GetTypeHash(Handle.Id)
```

<a id="sym-695416"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::FBindingHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 72 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::FBindingHandle()
```

AST · строки 72–75

```
73 Инициализирует — : Id(0)
74 Пустое тело функции.
```

<a id="sym-695417"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::MakeHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 77 · function

```
FBindingHandle UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::MakeHandle()
```

AST · строки 77–83

```
79 Объявляет — FBindingHandle Handle;
80 Операция — ++IdGenerator
81 Записывает в Handle.Id значение IdGenerator
82 Возвращает Handle
```

<a id="sym-695418"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 85 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 85–88

```
87 Возвращает Id != 0
```

<a id="sym-695419"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 90 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::operator ==(const FBindingHandle & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 90–93

```
92 Возвращает Id == Other.Id
```

<a id="sym-695420"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 95 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FBindingHandle::operator !=(const FBindingHandle & Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 95–98

```
97 Возвращает Id != Other.Id
```

<a id="sym-695421"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 100 · function

```
uint32 UE::MVVM::FCompiledBindingLibraryCompiler::GetTypeHash(const FBindingHandle & Handle)
```

AST · строки 100–103

```
102 Возвращает ::GetTypeHash(Handle.Id)
```

<a id="sym-695422"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::FFieldIdHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 114 · function

```
UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::FFieldIdHandle()
```

AST · строки 114–117

```
115 Инициализирует — : Id(0)
116 Пустое тело функции.
```

<a id="sym-695423"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::MakeHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 119 · function

```
FFieldIdHandle UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::MakeHandle()
```

AST · строки 119–125

```
121 Объявляет — FFieldIdHandle Handle;
122 Операция — ++IdGenerator
123 Записывает в Handle.Id значение IdGenerator
124 Возвращает Handle
```

<a id="sym-695424"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 127 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 127–130

```
129 Возвращает Id != 0
```

<a id="sym-695425"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 132 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::operator ==(const FFieldIdHandle & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 132–135

```
134 Возвращает Id == Other.Id
```

<a id="sym-695426"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 137 · function

```
bool UE::MVVM::FCompiledBindingLibraryCompiler::FFieldIdHandle::operator !=(const FFieldIdHandle & Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 137–140

```
139 Возвращает Id != Other.Id
```

<a id="sym-695427"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 142 · function

```
uint32 UE::MVVM::FCompiledBindingLibraryCompiler::GetTypeHash(const FFieldIdHandle & Handle)
```

AST · строки 142–145

```
144 Возвращает ::GetTypeHash(Handle.Id)
```

<a id="sym-695428"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FCompiledBindingLibraryCompiler

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 153 · prototype

```
UE_API UE::MVVM::FCompiledBindingLibraryCompiler::FCompiledBindingLibraryCompiler(UBlueprint * Context)
```

[Разбор связанной реализации](symbols-0695.md#sym-694600)

<a id="sym-695429"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 157 · prototype

```
UE_API TValueOrError<FFieldIdHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldId(const UClass * SourceClass,FName FieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-695430"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 160 · prototype

```
UE_API TValueOrError<FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPath(TArrayView<const UE::MVVM::FMVVMConstFieldVariant> FieldPath,bool bRead)
```

Реализация для этой записи пока не установлена.

<a id="sym-695431"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddObjectFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 163 · prototype

```
UE_API TValueOrError<FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddObjectFieldPath(TArrayView<const UE::MVVM::FMVVMConstFieldVariant> FieldPath,const UClass * ExpectedType,bool bRead)
```

Реализация для этой записи пока не установлена.

<a id="sym-695432"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddConversionFunctionFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 166 · prototype

```
UE_API TValueOrError<FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddConversionFunctionFieldPath(const UClass * SourceClass,const UFunction * Function)
```

Реализация для этой записи пока не установлена.

<a id="sym-695433"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddDelegateSignatureFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 169 · prototype

```
UE_API TValueOrError<FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddDelegateSignatureFieldPath(const UClass * SourceClass,const UFunction * Function)
```

Реализация для этой записи пока не установлена.

<a id="sym-695434"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 172 · prototype

```
UE_API TValueOrError<FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding(FFieldPathHandle Source,FFieldPathHandle Destination)
```

Реализация для этой записи пока не установлена.

<a id="sym-695435"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 175 · prototype

```
UE_API TValueOrError<FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddBinding(FFieldPathHandle Source,FFieldPathHandle Destination,FFieldPathHandle ConversionFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-695436"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddComplexBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 178 · prototype

```
UE_API TValueOrError<FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddComplexBinding(FFieldPathHandle Destination,FFieldPathHandle ConversionFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-695437"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::FCompileResult::FCompileResult

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 182 · prototype

```
UE::MVVM::FCompiledBindingLibraryCompiler::FCompileResult::FCompileResult(FGuid LibraryId)
```

[Разбор связанной реализации](symbols-0695.md#sym-694599)

<a id="sym-695438"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 190 · prototype

```
UE_API TValueOrError<FCompileResult,FText> UE::MVVM::FCompiledBindingLibraryCompiler::Compile(FGuid LibraryId)
```

Реализация для этой записи пока не установлена.

<a id="sym-695439"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 194 · prototype

```
UE_API TValueOrError<FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFieldPathImpl(TArrayView<const UE::MVVM::FMVVMConstFieldVariant> FieldPath,bool bRead)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 269](symbols-0695.md#sym-694603) · [строка 468](symbols-0695.md#sym-694607)

<a id="sym-695440"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 195 · prototype

```
UE_API TValueOrError<FBindingHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddBindingImpl(FFieldPathHandle Source,FFieldPathHandle Destination,FFieldPathHandle ConversionFunction,bool bIsComplexBinding)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 508](symbols-0695.md#sym-694612) · [строка 514](symbols-0695.md#sym-694613) · [строка 520](symbols-0695.md#sym-694614)

<a id="sym-695441"></a>

## UE::MVVM::FCompiledBindingLibraryCompiler::AddFunctionFieldPathImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMCompiledBindingLibraryCompiler.h, строка 196 · prototype

```
UE_API TValueOrError<FFieldPathHandle,FText> UE::MVVM::FCompiledBindingLibraryCompiler::AddFunctionFieldPathImpl(const UClass * InSourceClass,const UFunction * InFunction,TFunctionRef<FText (const UFunction *)> ValidateFunctionCallback)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 486](symbols-0695.md#sym-694608) · [строка 502](symbols-0695.md#sym-694610)

<a id="sym-695442"></a>

## UE::MVVM::ConversionFunctionHelper::RequiresWrapper

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 28 · prototype

```
bool UE::MVVM::ConversionFunctionHelper::RequiresWrapper(const UFunction * Function)
```

[Разбор связанной реализации](symbols-0695.md#sym-694652)

Комментарий исходника

```
Conversion function requires a wrapper.
```

<a id="sym-695443"></a>

## UE::MVVM::ConversionFunctionHelper::IsInputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 31 · prototype

```
bool UE::MVVM::ConversionFunctionHelper::IsInputPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0695.md#sym-694653)

Комментарий исходника

```
The pin is valid to use with a PropertyPath.
```

<a id="sym-695444"></a>

## UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 34 · prototype

```
FMVVMBlueprintPropertyPath UE::MVVM::ConversionFunctionHelper::GetPropertyPathForPin(const UBlueprint * WidgetBlueprint,const UEdGraphPin * Pin,bool bSkipResolve)
```

[Разбор связанной реализации](symbols-0695.md#sym-694666)

Комментарий исходника

```
Find the property path of a given argument in the conversion function.
```

<a id="sym-695445"></a>

## UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 37 · prototype

```
void UE::MVVM::ConversionFunctionHelper::SetPropertyPathForPin(const UBlueprint * Blueprint,const FMVVMBlueprintPropertyPath & PropertyPath,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0695.md#sym-694667)

Комментарий исходника

```
Set the property path of a given argument in the conversion function.
```

<a id="sym-695446"></a>

## UE::MVVM::ConversionFunctionHelper::GetPropertyPathForArgument

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 40 · prototype

```
FMVVMBlueprintPropertyPath UE::MVVM::ConversionFunctionHelper::GetPropertyPathForArgument(const UBlueprint * WidgetBlueprint,const UK2Node_CallFunction * Function,FName ArgumentName,bool bSkipResolve)
```

[Разбор связанной реализации](symbols-0695.md#sym-694670)

Комментарий исходника

```
Find the property path of a given argument in the conversion function.
```

<a id="sym-695447"></a>

## UE::MVVM::ConversionFunctionHelper::CreateWrapperName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 43 · prototype

```
FName UE::MVVM::ConversionFunctionHelper::CreateWrapperName(const FMVVMBlueprintViewBinding & Binding,bool bSourceToDestination)
```

[Разбор связанной реализации](symbols-0695.md#sym-694654)

Комментарий исходника

```
Create the name of the conversion function wrapper this binding should have.
```

<a id="sym-695448"></a>

## UE::MVVM::ConversionFunctionHelper::CanCreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 48 · prototype

```
TValueOrError<void,FText> UE::MVVM::ConversionFunctionHelper::CanCreateSetterGraph(UBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694655)

Комментарий исходника

```
If we can create a graph to set a property/function.
```

<a id="sym-695449"></a>

## UE::MVVM::ConversionFunctionHelper::CreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 75 · prototype

```
TValueOrError<FCreateGraphResult,FText> UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const FMVVMBlueprintPropertyPath & PropertyPath,FCreateGraphParams InParams)
```

[Разбор связанной реализации](symbols-0695.md#sym-694656)

Комментарий исходника

```
Create a graph to set a property/function. Used by Event Bindings
```

<a id="sym-695450"></a>

## UE::MVVM::ConversionFunctionHelper::CreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 80 · prototype

```
TValueOrError<FCreateGraphResult,FText> UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(UBlueprint * WidgetBlueprint,FName GraphName,const TSubclassOf<UK2Node> Node,const FMVVMBlueprintPropertyPath & PropertyPath,FCreateGraphParams InParams)
```

[Разбор связанной реализации](symbols-0695.md#sym-694657)

Комментарий исходника

```
Create a graph to set a property/function. Used by conversion functions for async K2 Nodes.
```

<a id="sym-695451"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 83 · prototype

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const UFunction * FunctionToWrap,FCreateGraphParams FCreateGraInParamsphParams)
```

[Разбор связанной реализации](symbols-0695.md#sym-694659)

Комментарий исходника

```
Create a graph, used by conversion functions for UFunctions
```

<a id="sym-695452"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 86 · prototype

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const TSubclassOf<UK2Node> Node,FCreateGraphParams InParams,TFunctionRef<void (UK2Node *)> InitNodeCallback)
```

[Разбор связанной реализации](symbols-0695.md#sym-694660)

Комментарий исходника

```
Create a graph, used by conversion functions for K2 Nodes
```

<a id="sym-695453"></a>

## UE::MVVM::ConversionFunctionHelper::CreateSetterGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 89 · prototype

```
TValueOrError<FCreateGraphResult,FText> UE::MVVM::ConversionFunctionHelper::CreateSetterGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const FMVVMBlueprintPropertyPath & PropertyPath,bool bIsConst,bool bTransient,const bool bIsForEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694661)

<a id="sym-695454"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 91 · prototype

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const UFunction * FunctionToWrap,bool bIsConst,bool bTransient)
```

[Разбор связанной реализации](symbols-0695.md#sym-694662)

<a id="sym-695455"></a>

## UE::MVVM::ConversionFunctionHelper::CreateGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 93 · prototype

```
FCreateGraphResult UE::MVVM::ConversionFunctionHelper::CreateGraph(UBlueprint * WidgetBlueprint,FName GraphName,const UFunction * Signature,const TSubclassOf<UK2Node> Node,bool bIsConst,bool bTransient,TFunctionRef<void (UK2Node *)> InitNodeCallback)
```

[Разбор связанной реализации](symbols-0695.md#sym-694663)

<a id="sym-695456"></a>

## UE::MVVM::ConversionFunctionHelper::InsertEarlyExitBranchNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 96 · prototype

```
UK2Node * UE::MVVM::ConversionFunctionHelper::InsertEarlyExitBranchNode(UEdGraph * Graph,TSubclassOf<UK2Node> BranchNode)
```

[Разбор связанной реализации](symbols-0695.md#sym-694664)

Комментарий исходника

```
Insert a branch node to the existing graph to test before executing the rest of the .
```

<a id="sym-695457"></a>

## UE::MVVM::ConversionFunctionHelper::GetWrapperNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 99 · prototype

```
UK2Node * UE::MVVM::ConversionFunctionHelper::GetWrapperNode(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0695.md#sym-694665)

Комментарий исходника

```
Find the main conversion function node from the given graph.
```

<a id="sym-695458"></a>

## UE::MVVM::ConversionFunctionHelper::FindPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 102 · prototype

```
UEdGraphPin * UE::MVVM::ConversionFunctionHelper::FindPin(const UEdGraph * Graph,const TArrayView<const FName> PinNames)
```

[Разбор связанной реализации](symbols-0695.md#sym-694671)

Комментарий исходника

```
Find the conversion function node from the given graph.
```

<a id="sym-695459"></a>

## UE::MVVM::ConversionFunctionHelper::FindPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 105 · prototype

```
UEdGraphPin * UE::MVVM::ConversionFunctionHelper::FindPin(const UEdGraphNode * Node,const TArrayView<const FName> PinNames)
```

[Разбор связанной реализации](symbols-0695.md#sym-694672)

Комментарий исходника

```
Find the conversion function node from the given graph.
```

<a id="sym-695460"></a>

## UE::MVVM::ConversionFunctionHelper::FindPinId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 108 · prototype

```
TArray<FName> UE::MVVM::ConversionFunctionHelper::FindPinId(const UEdGraphPin * GraphPin)
```

[Разбор связанной реализации](symbols-0695.md#sym-694673)

Комментарий исходника

```
Find the conversion function node from the given graph.
```

<a id="sym-695461"></a>

## UE::MVVM::ConversionFunctionHelper::FindInputPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 111 · prototype

```
TArray<UEdGraphPin * > UE::MVVM::ConversionFunctionHelper::FindInputPins(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-0695.md#sym-694674)

Комментарий исходника

```
Return the pin used for arguments.
```

<a id="sym-695462"></a>

## UE::MVVM::ConversionFunctionHelper::FindOutputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 114 · prototype

```
UEdGraphPin * UE::MVVM::ConversionFunctionHelper::FindOutputPin(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-0695.md#sym-694675)

Комментарий исходника

```
Return the pin used as the return value.
```

<a id="sym-695463"></a>

## UE::MVVM::ConversionFunctionHelper::SetMetaData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 117 · prototype

```
void UE::MVVM::ConversionFunctionHelper::SetMetaData(UEdGraph * NewGraph,FName MetaData,FStringView Value)
```

[Разбор связанной реализации](symbols-0695.md#sym-694676)

Комментарий исходника

```
Add metadata to the Graph/Function.
```

<a id="sym-695464"></a>

## UE::MVVM::ConversionFunctionHelper::MarkNodeAsAutoPromote

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 120 · prototype

```
void UE::MVVM::ConversionFunctionHelper::MarkNodeAsAutoPromote(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0695.md#sym-694677)

Комментарий исходника

```
Mark the node a auto promote. We try to hide those node in the editor.
```

<a id="sym-695465"></a>

## UE::MVVM::ConversionFunctionHelper::IsAutoPromoteNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 123 · prototype

```
bool UE::MVVM::ConversionFunctionHelper::IsAutoPromoteNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0695.md#sym-694678)

Комментарий исходника

```
Is the node an auto promote node.
```

<a id="sym-695466"></a>

## UE::MVVM::ConversionFunctionHelper::IsAsyncNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 126 · prototype

```
bool UE::MVVM::ConversionFunctionHelper::IsAsyncNode(const TSubclassOf<UK2Node> Node)
```

[Разбор связанной реализации](symbols-0695.md#sym-694679)

Комментарий исходника

```
Is the node an async node.
```

<a id="sym-695467"></a>

## UE::MVVM::ConversionFunctionHelper::IsNodeMarkedToKeepConnections

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 129 · prototype

```
bool UE::MVVM::ConversionFunctionHelper::IsNodeMarkedToKeepConnections(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-0695.md#sym-694681)

<a id="sym-695468"></a>

## UE::MVVM::ConversionFunctionHelper::MarkNodeToKeepConnections

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Bindings/MVVMConversionFunctionHelper.h, строка 131 · prototype

```
void UE::MVVM::ConversionFunctionHelper::MarkNodeToKeepConnections(const UK2Node * Node)
```

[Разбор связанной реализации](symbols-0695.md#sym-694680)

<a id="sym-695469"></a>

## UMVVMBlueprintViewExtension::AddProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMBlueprintViewExtension.h, строка 25 · function

```
TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetProperty> UMVVMBlueprintViewExtension::AddProperties()
```

AST · строки 25–28

```
27 Возвращает TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetProperty>()
```

<a id="sym-695470"></a>

## UMVVMBlueprintViewExtension::AddWidgetProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMBlueprintViewExtension.h, строка 30 · function

```
TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetWidgetProperty> UMVVMBlueprintViewExtension::AddWidgetProperties()
```

AST · строки 30–33

```
32 Возвращает TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetWidgetProperty>()
```

<a id="sym-695471"></a>

## UMVVMBlueprintViewExtension::Precompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMBlueprintViewExtension.h, строка 35 · function

```
void UMVVMBlueprintViewExtension::Precompile(UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile * Compiler,UWidgetBlueprintGeneratedClass * Class)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-695472"></a>

## UMVVMBlueprintViewExtension::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMBlueprintViewExtension.h, строка 36 · function

```
void UMVVMBlueprintViewExtension::Compile(UE::MVVM::Compiler::IMVVMBlueprintViewCompile * Compiler,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-695473"></a>

## UMVVMBlueprintViewExtension::WidgetRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMBlueprintViewExtension.h, строка 37 · function

```
bool UMVVMBlueprintViewExtension::WidgetRenamed(FName OldName,FName NewName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-695474"></a>

## UMVVMBlueprintViewExtension::OnPreviewContentChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMBlueprintViewExtension.h, строка 42 · function

```
void UMVVMBlueprintViewExtension::OnPreviewContentChanged(TSharedRef<SWidget> NewContent)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-695475"></a>

## UMVVMBlueprintViewExtension_ListViewBase::Precompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintListViewBaseExtension.h, строка 35 · prototype

```
UE_API void UMVVMBlueprintViewExtension_ListViewBase::Precompile(UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile * Compiler,UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0695.md#sym-694682)

Комментарий исходника

```
~ Begin UMVVMBlueprintViewExtension overrides
```

<a id="sym-695476"></a>

## UMVVMBlueprintViewExtension_ListViewBase::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintListViewBaseExtension.h, строка 36 · prototype

```
UE_API void UMVVMBlueprintViewExtension_ListViewBase::Compile(UE::MVVM::Compiler::IMVVMBlueprintViewCompile * Compiler,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0695.md#sym-694684)

<a id="sym-695477"></a>

## UMVVMBlueprintViewExtension_ListViewBase::WidgetRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintListViewBaseExtension.h, строка 37 · prototype

```
UE_API bool UMVVMBlueprintViewExtension_ListViewBase::WidgetRenamed(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694686)

<a id="sym-695478"></a>

## UMVVMBlueprintViewExtension_ListViewBase::GetEntryViewModelId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintListViewBaseExtension.h, строка 40 · function

```
FGuid UMVVMBlueprintViewExtension_ListViewBase::GetEntryViewModelId() const
```

AST · строки 40–43

```
42 Возвращает EntryViewModelId
```

<a id="sym-695479"></a>

## UMVVMBlueprintViewExtension_ListViewBase::GetEntryWidgetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintListViewBaseExtension.h, строка 46 · prototype

```
UE_API const UMVVMBlueprintView * UMVVMBlueprintViewExtension_ListViewBase::GetEntryWidgetBlueprintView(const UWidgetBlueprint * EntryWidgetBlueprint) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694685)

<a id="sym-695480"></a>

## UMVVMBlueprintViewExtension_PanelWidget::AddProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 39 · prototype

```
UE_API TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetProperty> UMVVMBlueprintViewExtension_PanelWidget::AddProperties()
```

[Разбор связанной реализации](symbols-0695.md#sym-694687)

Комментарий исходника

```
~ Begin UMVVMBlueprintViewExtension overrides
```

<a id="sym-695481"></a>

## UMVVMBlueprintViewExtension_PanelWidget::AddWidgetProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 40 · prototype

```
UE_API TArray<UE::MVVM::Compiler::FBlueprintViewUserWidgetWidgetProperty> UMVVMBlueprintViewExtension_PanelWidget::AddWidgetProperties()
```

[Разбор связанной реализации](symbols-0695.md#sym-694688)

<a id="sym-695482"></a>

## UMVVMBlueprintViewExtension_PanelWidget::Precompile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 41 · prototype

```
UE_API void UMVVMBlueprintViewExtension_PanelWidget::Precompile(UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile * Compiler,UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0695.md#sym-694689)

<a id="sym-695483"></a>

## UMVVMBlueprintViewExtension_PanelWidget::Compile

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 42 · prototype

```
UE_API void UMVVMBlueprintViewExtension_PanelWidget::Compile(UE::MVVM::Compiler::IMVVMBlueprintViewCompile * Compiler,UWidgetBlueprintGeneratedClass * Class,UMVVMViewClass * ViewExtension)
```

[Разбор связанной реализации](symbols-0695.md#sym-694691)

<a id="sym-695484"></a>

## UMVVMBlueprintViewExtension_PanelWidget::WidgetRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 43 · prototype

```
UE_API bool UMVVMBlueprintViewExtension_PanelWidget::WidgetRenamed(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694694)

<a id="sym-695485"></a>

## UMVVMBlueprintViewExtension_PanelWidget::OnPreviewContentChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 44 · prototype

```
UE_API void UMVVMBlueprintViewExtension_PanelWidget::OnPreviewContentChanged(TSharedRef<SWidget> NewContent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694695)

<a id="sym-695486"></a>

## UMVVMBlueprintViewExtension_PanelWidget::GetEntryViewModelId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 47 · function

```
FGuid UMVVMBlueprintViewExtension_PanelWidget::GetEntryViewModelId() const
```

AST · строки 47–50

```
49 Возвращает EntryViewModelId
```

<a id="sym-695487"></a>

## UMVVMBlueprintViewExtension_PanelWidget::GetEntryWidgetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 53 · prototype

```
UE_API const UMVVMBlueprintView * UMVVMBlueprintViewExtension_PanelWidget::GetEntryWidgetBlueprintView(const UWidgetBlueprint * EntryWidgetBlueprint) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694692)

<a id="sym-695488"></a>

## UMVVMBlueprintViewExtension_PanelWidget::RefreshDesignerPreviewEntries

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/Extensions/MVVMViewBlueprintPanelWidgetExtension.h, строка 55 · prototype

```
UE_API void UMVVMBlueprintViewExtension_PanelWidget::RefreshDesignerPreviewEntries(UPanelWidget * PanelWidget,TSubclassOf<UUserWidget> EntryWidgetClass,UPanelSlot * SlotTemplate,int32 NumDesignerPreviewEntries,bool bFullRebuild)
```

[Разбор связанной реализации](symbols-0695.md#sym-694693)

<a id="sym-695489"></a>

## FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 33 · prototype

```
FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695490"></a>

## FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 34 · prototype

```
FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference(const UBlueprint * InContext,const UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0695.md#sym-694696)

<a id="sym-695491"></a>

## FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 35 · prototype

```
FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference(FMemberReference InFunctionReference)
```

[Разбор связанной реализации](symbols-0695.md#sym-694697)

<a id="sym-695492"></a>

## FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 36 · prototype

```
FMVVMBlueprintFunctionReference::FMVVMBlueprintFunctionReference(TSubclassOf<UK2Node> InNode)
```

[Разбор связанной реализации](symbols-0695.md#sym-694698)

<a id="sym-695493"></a>

## FMVVMBlueprintFunctionReference::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 39 · prototype

```
const UFunction * FMVVMBlueprintFunctionReference::GetFunction(const UBlueprint * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694699)

Комментарий исходника

```
If the node is of type Function, resolves the function. Uses the blueprint, if the function is defined on the BP itself.
```

<a id="sym-695494"></a>

## FMVVMBlueprintFunctionReference::GetFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 41 · prototype

```
const UFunction * FMVVMBlueprintFunctionReference::GetFunction(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694700)

Комментарий исходника

```
If the node is of type Function, resolves the function. Uses the blueprint, if the function is defined on the BP itself.
```

<a id="sym-695495"></a>

## FMVVMBlueprintFunctionReference::GetNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 43 · prototype

```
TSubclassOf<UK2Node> FMVVMBlueprintFunctionReference::GetNode() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694701)

Комментарий исходника

```
If the node is of type Node, return the node class.
```

<a id="sym-695496"></a>

## FMVVMBlueprintFunctionReference::GetType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 45 · function

```
EMVVMBlueprintFunctionReferenceType FMVVMBlueprintFunctionReference::GetType() const
```

AST · строки 45–48

```
47 Возвращает Type
```

<a id="sym-695497"></a>

## FMVVMBlueprintFunctionReference::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 51 · prototype

```
FString FMVVMBlueprintFunctionReference::ToString() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694705)

Комментарий исходника

```
return a string representation of the reference.
```

<a id="sym-695498"></a>

## FMVVMBlueprintFunctionReference::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 54 · prototype

```
FName FMVVMBlueprintFunctionReference::GetName() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694706)

Комментарий исходника

```
return a name of the reference.
```

<a id="sym-695499"></a>

## FMVVMBlueprintFunctionReference::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 57 · prototype

```
bool FMVVMBlueprintFunctionReference::IsValid(const UBlueprint * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694702)

Комментарий исходника

```
The reference is a valid UFunction or a valid Node.
```

<a id="sym-695500"></a>

## FMVVMBlueprintFunctionReference::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 59 · prototype

```
bool FMVVMBlueprintFunctionReference::IsValid(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694703)

Комментарий исходника

```
The reference is a valid UFunction or a valid Node.
```

<a id="sym-695501"></a>

## FMVVMBlueprintFunctionReference::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 61 · prototype

```
bool FMVVMBlueprintFunctionReference::operator ==(const FMVVMBlueprintFunctionReference & Other) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694704)

<a id="sym-695502"></a>

## GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintFunctionReference.h, строка 63 · function

```
uint32 GetTypeHash(const FMVVMBlueprintFunctionReference & Value)
```

AST · строки 63–69

```
65 Объявляет — uint32 Hash = GetTypeHash(static_cast<uint8>(Value.Type));
66 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value.FunctionReference.GetMemberName()))
67 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value.Node))
68 Возвращает Hash
```

<a id="sym-695503"></a>

## UMVVMBlueprintInstancedViewModelBase::UMVVMBlueprintInstancedViewModelBase

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 23 · prototype

```
UE_API UMVVMBlueprintInstancedViewModelBase::UMVVMBlueprintInstancedViewModelBase()
```

[Разбор связанной реализации](symbols-0695.md#sym-694707)

<a id="sym-695504"></a>

## UMVVMBlueprintInstancedViewModelBase::GenerateClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 25 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::GenerateClass(bool bForceGeneration)
```

[Разбор связанной реализации](symbols-0695.md#sym-694708)

<a id="sym-695505"></a>

## UMVVMBlueprintInstancedViewModelBase::GetGeneratedClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 27 · function

```
UClass * UMVVMBlueprintInstancedViewModelBase::GetGeneratedClass() const
```

AST · строки 27–30

```
29 Возвращает GeneratedClass
```

<a id="sym-695506"></a>

## UMVVMBlueprintInstancedViewModelBase::PreloadObjectsForCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 33 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::PreloadObjectsForCompilation()
```

[Разбор связанной реализации](symbols-0695.md#sym-694709)

<a id="sym-695507"></a>

## UMVVMBlueprintInstancedViewModelBase::IsClassDirty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 34 · prototype

```
UE_API bool UMVVMBlueprintInstancedViewModelBase::IsClassDirty() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694710)

<a id="sym-695508"></a>

## UMVVMBlueprintInstancedViewModelBase::CleanClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 35 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::CleanClass()
```

[Разбор связанной реализации](symbols-0695.md#sym-694711)

<a id="sym-695509"></a>

## UMVVMBlueprintInstancedViewModelBase::AddProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 36 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::AddProperties()
```

[Разбор связанной реализации](symbols-0695.md#sym-694712)

<a id="sym-695510"></a>

## UMVVMBlueprintInstancedViewModelBase::ConstructClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 37 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::ConstructClass()
```

[Разбор связанной реализации](symbols-0695.md#sym-694713)

<a id="sym-695511"></a>

## UMVVMBlueprintInstancedViewModelBase::SetDefaultValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 38 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::SetDefaultValues()
```

[Разбор связанной реализации](symbols-0695.md#sym-694714)

<a id="sym-695512"></a>

## UMVVMBlueprintInstancedViewModelBase::ClassGenerated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 39 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::ClassGenerated()
```

[Разбор связанной реализации](symbols-0695.md#sym-694715)

<a id="sym-695513"></a>

## UMVVMBlueprintInstancedViewModelBase::IsValidFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 50 · prototype

```
UE_API bool UMVVMBlueprintInstancedViewModelBase::IsValidFieldName(const FName NewPropertyName) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694716)

<a id="sym-695514"></a>

## UMVVMBlueprintInstancedViewModelBase::IsValidFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 51 · prototype

```
UE_API bool UMVVMBlueprintInstancedViewModelBase::IsValidFieldName(const FName NewPropertyName,UStruct * NewOwner) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694717)

<a id="sym-695515"></a>

## UMVVMBlueprintInstancedViewModelBase::CreateProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 52 · prototype

```
UE_API FProperty * UMVVMBlueprintInstancedViewModelBase::CreateProperty(const FProperty * FromProperty,UStruct * NewOwner)
```

[Разбор связанной реализации](symbols-0695.md#sym-694718)

<a id="sym-695516"></a>

## UMVVMBlueprintInstancedViewModelBase::CreateProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 53 · prototype

```
UE_API FProperty * UMVVMBlueprintInstancedViewModelBase::CreateProperty(const FProperty * FromProperty,UStruct * NewOwner,FName NewPropertyName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694719)

<a id="sym-695517"></a>

## UMVVMBlueprintInstancedViewModelBase::InitializeProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 54 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::InitializeProperty(FProperty * NewProperty,FInitializePropertyArgs & Args)
```

[Разбор связанной реализации](symbols-0695.md#sym-694720)

<a id="sym-695518"></a>

## UMVVMBlueprintInstancedViewModelBase::LinkProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 55 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::LinkProperty(FProperty * NewProperty) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694721)

<a id="sym-695519"></a>

## UMVVMBlueprintInstancedViewModelBase::LinkProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 56 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::LinkProperty(FProperty * NewProperty,UStruct * NewOwner) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694722)

<a id="sym-695520"></a>

## UMVVMBlueprintInstancedViewModelBase::AddOnRepFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 57 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::AddOnRepFunction(FProperty * NewProperty)
```

[Разбор связанной реализации](symbols-0695.md#sym-694723)

<a id="sym-695521"></a>

## UMVVMBlueprintInstancedViewModelBase::SafeRename

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 58 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::SafeRename(UObject * Object)
```

[Разбор связанной реализации](symbols-0695.md#sym-694724)

<a id="sym-695522"></a>

## UMVVMBlueprintInstancedViewModelBase::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 59 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModelBase::SetDefaultValue(const FProperty * SourceProperty,void const * SourceValuePtr,const FProperty * DestinationProperty)
```

[Разбор связанной реализации](symbols-0695.md#sym-694725)

<a id="sym-695523"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::GetSourceStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 84 · function

```
const UStruct * UMVVMBlueprintInstancedViewModel_PropertyBag::GetSourceStruct() const
```

AST · строки 84–87

```
86 Возвращает Variables.GetValue().GetScriptStruct()
```

<a id="sym-695524"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::GetSourceDefaults

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 89 · function

```
const uint8 * UMVVMBlueprintInstancedViewModel_PropertyBag::GetSourceDefaults() const
```

AST · строки 89–92

```
91 Возвращает Variables.GetValue().GetMemory()
```

<a id="sym-695525"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::IsClassDirty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 95 · prototype

```
UE_API bool UMVVMBlueprintInstancedViewModel_PropertyBag::IsClassDirty() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694729)

<a id="sym-695526"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::CleanClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 96 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModel_PropertyBag::CleanClass()
```

[Разбор связанной реализации](symbols-0695.md#sym-694730)

<a id="sym-695527"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::AddProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 97 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModel_PropertyBag::AddProperties()
```

[Разбор связанной реализации](symbols-0695.md#sym-694731)

<a id="sym-695528"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::SetDefaultValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 98 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModel_PropertyBag::SetDefaultValues()
```

[Разбор связанной реализации](symbols-0695.md#sym-694732)

<a id="sym-695529"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::ClassGenerated

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 99 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModel_PropertyBag::ClassGenerated()
```

[Разбор связанной реализации](symbols-0695.md#sym-694733)

<a id="sym-695530"></a>

## UMVVMBlueprintInstancedViewModel_PropertyBag::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintInstancedViewModel.h, строка 112 · prototype

```
UE_API void UMVVMBlueprintInstancedViewModel_PropertyBag::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694734)

<a id="sym-695531"></a>

## FMVVMBlueprintPinId::FMVVMBlueprintPinId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 33 · prototype

```
FMVVMBlueprintPinId::FMVVMBlueprintPinId()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695532"></a>

## FMVVMBlueprintPinId::FMVVMBlueprintPinId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 34 · prototype

```
UE_API FMVVMBlueprintPinId::FMVVMBlueprintPinId(const TArrayView<const FName> Names)
```

[Разбор связанной реализации](symbols-0695.md#sym-694735)

<a id="sym-695533"></a>

## FMVVMBlueprintPinId::FMVVMBlueprintPinId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 35 · prototype

```
UE_API FMVVMBlueprintPinId::FMVVMBlueprintPinId(TArray<FName> && Names)
```

[Разбор связанной реализации](symbols-0695.md#sym-694736)

<a id="sym-695534"></a>

## FMVVMBlueprintPinId::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 37 · prototype

```
UE_API bool FMVVMBlueprintPinId::IsValid() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694737)

<a id="sym-695535"></a>

## FMVVMBlueprintPinId::GetNames

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 39 · function

```
const TArrayView<const FName> FMVVMBlueprintPinId::GetNames() const
```

AST · строки 39–42

```
41 Возвращает PinNames
```

<a id="sym-695536"></a>

## FMVVMBlueprintPinId::IsChildOf

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 45 · prototype

```
UE_API bool FMVVMBlueprintPinId::IsChildOf(const FMVVMBlueprintPinId & Other) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694738)

Комментарий исходника

```
return true if the Pin is part of the Other pin. It can be a grand child.
```

<a id="sym-695537"></a>

## FMVVMBlueprintPinId::IsDirectChildOf

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 48 · prototype

```
UE_API bool FMVVMBlueprintPinId::IsDirectChildOf(const FMVVMBlueprintPinId & Other) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694739)

Комментарий исходника

```
return true if the Pin is the directly child of the Other pin. It can be a child but not a grand child.
```

<a id="sym-695538"></a>

## FMVVMBlueprintPinId::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 50 · prototype

```
UE_API bool FMVVMBlueprintPinId::operator ==(const FMVVMBlueprintPinId & Other) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694740)

<a id="sym-695539"></a>

## FMVVMBlueprintPinId::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 51 · prototype

```
UE_API bool FMVVMBlueprintPinId::operator ==(const TArrayView<const FName> Other) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694741)

<a id="sym-695540"></a>

## FMVVMBlueprintPinId::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 53 · prototype

```
UE_API FString FMVVMBlueprintPinId::ToString() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694742)

<a id="sym-695541"></a>

## FMVVMBlueprintPin::FMVVMBlueprintPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 102 · prototype

```
FMVVMBlueprintPin::FMVVMBlueprintPin()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695542"></a>

## FMVVMBlueprintPin::FMVVMBlueprintPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 104 · prototype

```
UE_API FMVVMBlueprintPin::FMVVMBlueprintPin(FName PinName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694743)

<a id="sym-695543"></a>

## FMVVMBlueprintPin::FMVVMBlueprintPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 105 · prototype

```
UE_API FMVVMBlueprintPin::FMVVMBlueprintPin(FMVVMBlueprintPinId PinId)
```

[Разбор связанной реализации](symbols-0695.md#sym-694744)

<a id="sym-695544"></a>

## FMVVMBlueprintPin::FMVVMBlueprintPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 106 · prototype

```
UE_API FMVVMBlueprintPin::FMVVMBlueprintPin(const TArrayView<const FName> PinName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694745)

<a id="sym-695545"></a>

## FMVVMBlueprintPin::GetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 109 · function

```
FName FMVVMBlueprintPin::GetName() const
```

AST · строки 109–112

```
111 Возвращает Id.GetNames().Num() > 0 ? Id.GetNames().Last() : FName()
```

<a id="sym-695546"></a>

## FMVVMBlueprintPin::GetId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 114 · function

```
const FMVVMBlueprintPinId & FMVVMBlueprintPin::GetId() const
```

Границы Ctags · строки 114–117

```
116 Возвращает Id
```

<a id="sym-695547"></a>

## FMVVMBlueprintPin::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 119 · function

```
bool FMVVMBlueprintPin::IsValid() const
```

Возвращает результат Id.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает Id.IsValid()
```

<a id="sym-695548"></a>

## FMVVMBlueprintPin::IsSplit

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 125 · function

```
bool FMVVMBlueprintPin::IsSplit() const
```

AST · строки 125–128

```
127 Возвращает bSplit
```

<a id="sym-695549"></a>

## FMVVMBlueprintPin::GetStatus

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 131 · function

```
EMVVMBlueprintPinStatus FMVVMBlueprintPin::GetStatus() const
```

AST · строки 131–134

```
133 Возвращает Status
```

<a id="sym-695550"></a>

## FMVVMBlueprintPin::UsedPathAsValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 137 · function

```
bool FMVVMBlueprintPin::UsedPathAsValue() const
```

AST · строки 137–140

```
139 Возвращает !bSplit && Path.IsValid()
```

<a id="sym-695551"></a>

## FMVVMBlueprintPin::GetPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 143 · function

```
const FMVVMBlueprintPropertyPath & FMVVMBlueprintPin::GetPath() const
```

Границы Ctags · строки 143–146

```
145 Возвращает Path
```

<a id="sym-695552"></a>

## FMVVMBlueprintPin::GetValueAsString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 148 · prototype

```
UE_API FString FMVVMBlueprintPin::GetValueAsString(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694751)

<a id="sym-695553"></a>

## FMVVMBlueprintPin::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 150 · prototype

```
UE_API void FMVVMBlueprintPin::SetDefaultValue(UObject * Value)
```

[Разбор связанной реализации](symbols-0695.md#sym-694747)

<a id="sym-695554"></a>

## FMVVMBlueprintPin::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 151 · prototype

```
UE_API void FMVVMBlueprintPin::SetDefaultValue(const FText & Value)
```

[Разбор связанной реализации](symbols-0695.md#sym-694748)

<a id="sym-695555"></a>

## FMVVMBlueprintPin::SetDefaultValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 152 · prototype

```
UE_API void FMVVMBlueprintPin::SetDefaultValue(const FString & Value)
```

[Разбор связанной реализации](symbols-0695.md#sym-694749)

<a id="sym-695556"></a>

## FMVVMBlueprintPin::SetPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 153 · prototype

```
UE_API void FMVVMBlueprintPin::SetPath(const FMVVMBlueprintPropertyPath & Value)
```

[Разбор связанной реализации](symbols-0695.md#sym-694750)

<a id="sym-695557"></a>

## FMVVMBlueprintPin::PostSerialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 156 · prototype

```
UE_API void FMVVMBlueprintPin::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0695.md#sym-694758)

<a id="sym-695558"></a>

## FMVVMBlueprintPin::IsInputPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 159 · prototype

```
UE_API bool FMVVMBlueprintPin::IsInputPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0695.md#sym-694752)

<a id="sym-695559"></a>

## FMVVMBlueprintPin::CopyAndReturnMissingPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 160 · prototype

```
UE_API TArray<FMVVMBlueprintPin> FMVVMBlueprintPin::CopyAndReturnMissingPins(UBlueprint * Blueprint,UEdGraphNode * GraphNode,const TArray<FMVVMBlueprintPin> & Pins)
```

[Разбор связанной реализации](symbols-0695.md#sym-694753)

<a id="sym-695560"></a>

## FMVVMBlueprintPin::CreateFromNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 161 · prototype

```
UE_API TArray<FMVVMBlueprintPin> FMVVMBlueprintPin::CreateFromNode(UBlueprint * Blueprint,UEdGraphNode * GraphNode)
```

[Разбор связанной реализации](symbols-0695.md#sym-694755)

<a id="sym-695561"></a>

## FMVVMBlueprintPin::CreateFromPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 162 · prototype

```
UE_API FMVVMBlueprintPin FMVVMBlueprintPin::CreateFromPin(const UBlueprint * Blueprint,const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0695.md#sym-694746)

<a id="sym-695562"></a>

## FMVVMBlueprintPin::CopyTo

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 164 · prototype

```
UE_API void FMVVMBlueprintPin::CopyTo(const UBlueprint * WidgetBlueprint,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694754)

<a id="sym-695563"></a>

## FMVVMBlueprintPin::FindGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 165 · prototype

```
UE_API UEdGraphPin * FMVVMBlueprintPin::FindGraphPin(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694756)

<a id="sym-695564"></a>

## FMVVMBlueprintPin::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintPin.h, строка 167 · prototype

```
UE_API void FMVVMBlueprintPin::Reset()
```

[Разбор связанной реализации](symbols-0695.md#sym-694757)

<a id="sym-695565"></a>

## UMVVMBlueprintView::UMVVMBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 87 · prototype

```
UE_API UMVVMBlueprintView::UMVVMBlueprintView()
```

[Разбор связанной реализации](symbols-0695.md#sym-694759)

<a id="sym-695566"></a>

## UMVVMBlueprintView::GetSettings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 90 · function

```
UMVVMBlueprintViewSettings * UMVVMBlueprintView::GetSettings()
```

AST · строки 90–93

```
92 Возвращает Settings
```

<a id="sym-695567"></a>

## UMVVMBlueprintView::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 95 · prototype

```
UE_API FMVVMBlueprintViewModelContext * UMVVMBlueprintView::FindViewModel(FGuid ViewModelId)
```

[Разбор связанной реализации](symbols-0695.md#sym-694760)

<a id="sym-695568"></a>

## UMVVMBlueprintView::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 96 · prototype

```
UE_API const FMVVMBlueprintViewModelContext * UMVVMBlueprintView::FindViewModel(FGuid ViewModelId) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694762)

<a id="sym-695569"></a>

## UMVVMBlueprintView::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 97 · prototype

```
UE_API const FMVVMBlueprintViewModelContext * UMVVMBlueprintView::FindViewModel(FName ViewModelName) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694763)

<a id="sym-695570"></a>

## UMVVMBlueprintView::AddViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 99 · prototype

```
UE_API void UMVVMBlueprintView::AddViewModel(const FMVVMBlueprintViewModelContext & NewContext)
```

[Разбор связанной реализации](symbols-0695.md#sym-694765)

<a id="sym-695571"></a>

## UMVVMBlueprintView::RemoveViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 100 · prototype

```
UE_API bool UMVVMBlueprintView::RemoveViewModel(FGuid ViewModelId)
```

[Разбор связанной реализации](symbols-0695.md#sym-694768)

<a id="sym-695572"></a>

## UMVVMBlueprintView::RemoveViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 101 · prototype

```
UE_API int32 UMVVMBlueprintView::RemoveViewModels(const TArrayView<FGuid> ViewModelIds)
```

[Разбор связанной реализации](symbols-0695.md#sym-694769)

<a id="sym-695573"></a>

## UMVVMBlueprintView::RenameViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 102 · prototype

```
UE_API bool UMVVMBlueprintView::RenameViewModel(FName OldViewModelName,FName NewViewModelName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694770)

<a id="sym-695574"></a>

## UMVVMBlueprintView::ReparentViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 103 · prototype

```
UE_API bool UMVVMBlueprintView::ReparentViewModel(FGuid ViewModelId,const UClass * ViewModelClass)
```

[Разбор связанной реализации](symbols-0695.md#sym-694772)

<a id="sym-695575"></a>

## UMVVMBlueprintView::GetViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 105 · function

```
const TArrayView<const FMVVMBlueprintViewModelContext> UMVVMBlueprintView::GetViewModels() const
```

AST · строки 105–108

```
107 Возвращает AvailableViewModels
```

<a id="sym-695576"></a>

## UMVVMBlueprintView::FindBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 110 · prototype

```
UE_API const FMVVMBlueprintViewBinding * UMVVMBlueprintView::FindBinding(const UWidget * Widget,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694774)

<a id="sym-695577"></a>

## UMVVMBlueprintView::FindBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 111 · prototype

```
UE_API FMVVMBlueprintViewBinding * UMVVMBlueprintView::FindBinding(const UWidget * Widget,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0695.md#sym-694775)

<a id="sym-695578"></a>

## UMVVMBlueprintView::RemoveBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 113 · prototype

```
UE_API void UMVVMBlueprintView::RemoveBinding(const FMVVMBlueprintViewBinding * Binding)
```

[Разбор связанной реализации](symbols-0695.md#sym-694778)

<a id="sym-695579"></a>

## UMVVMBlueprintView::DuplicateBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 114 · prototype

```
UE_API const FMVVMBlueprintViewBinding * UMVVMBlueprintView::DuplicateBinding(const FMVVMBlueprintViewBinding * Binding)
```

[Разбор связанной реализации](symbols-0695.md#sym-694779)

<a id="sym-695580"></a>

## UMVVMBlueprintView::RemoveBindingAt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 116 · prototype

```
UE_API void UMVVMBlueprintView::RemoveBindingAt(int32 Index)
```

[Разбор связанной реализации](symbols-0695.md#sym-694777)

<a id="sym-695581"></a>

## UMVVMBlueprintView::AddDefaultBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 118 · prototype

```
UE_API FMVVMBlueprintViewBinding & UMVVMBlueprintView::AddDefaultBinding()
```

[Разбор связанной реализации](symbols-0695.md#sym-694780)

<a id="sym-695582"></a>

## UMVVMBlueprintView::GetNumBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 120 · function

```
int32 UMVVMBlueprintView::GetNumBindings() const
```

Возвращает результат Bindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Bindings.Num()
```

<a id="sym-695583"></a>

## UMVVMBlueprintView::GetBindingAt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 125 · prototype

```
UE_API FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBindingAt(int32 Index)
```

[Разбор связанной реализации](symbols-0695.md#sym-694781)

<a id="sym-695584"></a>

## UMVVMBlueprintView::GetBindingAt

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 126 · prototype

```
UE_API const FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBindingAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694782)

<a id="sym-695585"></a>

## UMVVMBlueprintView::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 127 · prototype

```
UE_API FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBinding(FGuid Id)
```

[Разбор связанной реализации](symbols-0695.md#sym-694783)

<a id="sym-695586"></a>

## UMVVMBlueprintView::GetBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 128 · prototype

```
UE_API const FMVVMBlueprintViewBinding * UMVVMBlueprintView::GetBinding(FGuid Id) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694785)

<a id="sym-695587"></a>

## UMVVMBlueprintView::GetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 130 · function

```
TArrayView<FMVVMBlueprintViewBinding> UMVVMBlueprintView::GetBindings()
```

AST · строки 130–133

```
132 Возвращает Bindings
```

<a id="sym-695588"></a>

## UMVVMBlueprintView::GetBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 135 · function

```
const TArrayView<const FMVVMBlueprintViewBinding> UMVVMBlueprintView::GetBindings() const
```

AST · строки 135–138

```
137 Возвращает Bindings
```

<a id="sym-695589"></a>

## UMVVMBlueprintView::AddDefaultEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 140 · prototype

```
UE_API UMVVMBlueprintViewEvent * UMVVMBlueprintView::AddDefaultEvent()
```

[Разбор связанной реализации](symbols-0695.md#sym-694787)

<a id="sym-695590"></a>

## UMVVMBlueprintView::AddEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 141 · prototype

```
UE_API void UMVVMBlueprintView::AddEvent(UMVVMBlueprintViewEvent * Event)
```

[Разбор связанной реализации](symbols-0695.md#sym-694788)

<a id="sym-695591"></a>

## UMVVMBlueprintView::RemoveEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 142 · prototype

```
UE_API void UMVVMBlueprintView::RemoveEvent(UMVVMBlueprintViewEvent * Event)
```

[Разбор связанной реализации](symbols-0695.md#sym-694789)

<a id="sym-695592"></a>

## UMVVMBlueprintView::ReplaceEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 143 · prototype

```
UE_API void UMVVMBlueprintView::ReplaceEvent(UMVVMBlueprintViewEvent * OldEvent,UMVVMBlueprintViewEvent * NewEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694791)

<a id="sym-695593"></a>

## UMVVMBlueprintView::DuplicateEvent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 144 · prototype

```
UE_API UMVVMBlueprintViewEvent * UMVVMBlueprintView::DuplicateEvent(UMVVMBlueprintViewEvent * Event)
```

[Разбор связанной реализации](symbols-0695.md#sym-694792)

<a id="sym-695594"></a>

## UMVVMBlueprintView::GetEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 146 · function

```
TArrayView<TObjectPtr<UMVVMBlueprintViewEvent>> UMVVMBlueprintView::GetEvents()
```

AST · строки 146–149

```
148 Возвращает Events
```

<a id="sym-695595"></a>

## UMVVMBlueprintView::GetEvents

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 151 · function

```
const TArrayView<const TObjectPtr<UMVVMBlueprintViewEvent>> UMVVMBlueprintView::GetEvents() const
```

AST · строки 151–154

```
153 Возвращает Events
```

<a id="sym-695596"></a>

## UMVVMBlueprintView::AddDefaultCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 156 · prototype

```
UE_API UMVVMBlueprintViewCondition * UMVVMBlueprintView::AddDefaultCondition()
```

[Разбор связанной реализации](symbols-0695.md#sym-694793)

<a id="sym-695597"></a>

## UMVVMBlueprintView::AddCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 157 · prototype

```
UE_API void UMVVMBlueprintView::AddCondition(UMVVMBlueprintViewCondition * Condition)
```

[Разбор связанной реализации](symbols-0695.md#sym-694794)

<a id="sym-695598"></a>

## UMVVMBlueprintView::RemoveCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 158 · prototype

```
UE_API void UMVVMBlueprintView::RemoveCondition(UMVVMBlueprintViewCondition * Condition)
```

[Разбор связанной реализации](symbols-0695.md#sym-694795)

<a id="sym-695599"></a>

## UMVVMBlueprintView::ReplaceCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 159 · prototype

```
UE_API void UMVVMBlueprintView::ReplaceCondition(UMVVMBlueprintViewCondition * OldCondition,UMVVMBlueprintViewCondition * NewCondition)
```

[Разбор связанной реализации](symbols-0695.md#sym-694797)

<a id="sym-695600"></a>

## UMVVMBlueprintView::DuplicateCondition

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 160 · prototype

```
UE_API UMVVMBlueprintViewCondition * UMVVMBlueprintView::DuplicateCondition(UMVVMBlueprintViewCondition * Condition)
```

[Разбор связанной реализации](symbols-0695.md#sym-694798)

<a id="sym-695601"></a>

## UMVVMBlueprintView::GetConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 162 · function

```
TArrayView<TObjectPtr<UMVVMBlueprintViewCondition>> UMVVMBlueprintView::GetConditions()
```

AST · строки 162–165

```
164 Возвращает Conditions
```

<a id="sym-695602"></a>

## UMVVMBlueprintView::GetConditions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 167 · function

```
const TArrayView<const TObjectPtr<UMVVMBlueprintViewCondition>> UMVVMBlueprintView::GetConditions() const
```

AST · строки 167–170

```
169 Возвращает Conditions
```

<a id="sym-695603"></a>

## UMVVMBlueprintView::HasAnyTypeOfBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 172 · function

```
bool UMVVMBlueprintView::HasAnyTypeOfBinding()
```

AST · строки 172–175

```
174 Возвращает !Bindings.IsEmpty() || !Events.IsEmpty() || !Conditions.IsEmpty()
```

<a id="sym-695604"></a>

## UMVVMBlueprintView::GetBindingMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 177 · prototype

```
UE_API TArray<FText> UMVVMBlueprintView::GetBindingMessages(FGuid Id,UE::MVVM::EBindingMessageType InMessageType) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694799)

<a id="sym-695605"></a>

## UMVVMBlueprintView::HasBindingMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 178 · prototype

```
UE_API bool UMVVMBlueprintView::HasBindingMessage(FGuid Id) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694800)

<a id="sym-695606"></a>

## UMVVMBlueprintView::HasBindingMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 179 · prototype

```
UE_API bool UMVVMBlueprintView::HasBindingMessage(FGuid Id,UE::MVVM::EBindingMessageType InMessageType) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694801)

<a id="sym-695607"></a>

## UMVVMBlueprintView::AddMessageToBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 180 · prototype

```
UE_API void UMVVMBlueprintView::AddMessageToBinding(FGuid Id,UE::MVVM::FBindingMessage MessageToAdd)
```

[Разбор связанной реализации](symbols-0695.md#sym-694802)

<a id="sym-695608"></a>

## UMVVMBlueprintView::ResetBindingMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 181 · prototype

```
UE_API void UMVVMBlueprintView::ResetBindingMessages()
```

[Разбор связанной реализации](symbols-0695.md#sym-694803)

<a id="sym-695609"></a>

## UMVVMBlueprintView::GetCompiledBindingLibraryId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 183 · function

```
FGuid UMVVMBlueprintView::GetCompiledBindingLibraryId() const
```

AST · строки 183–186

```
185 Возвращает CompiledBindingLibraryId
```

<a id="sym-695610"></a>

## UMVVMBlueprintView::PostLoad

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 189 · prototype

```
UE_API void UMVVMBlueprintView::PostLoad()
```

[Разбор связанной реализации](symbols-0695.md#sym-694809)

<a id="sym-695611"></a>

## UMVVMBlueprintView::PreSave

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 190 · prototype

```
UE_API void UMVVMBlueprintView::PreSave(FObjectPreSaveContext Context)
```

[Разбор связанной реализации](symbols-0695.md#sym-694812)

<a id="sym-695612"></a>

## UMVVMBlueprintView::PostEditChangeProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 191 · prototype

```
UE_API void UMVVMBlueprintView::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694813)

<a id="sym-695613"></a>

## UMVVMBlueprintView::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 192 · prototype

```
UE_API void UMVVMBlueprintView::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694814)

<a id="sym-695614"></a>

## UMVVMBlueprintView::PostEditUndo

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 193 · prototype

```
UE_API void UMVVMBlueprintView::PostEditUndo()
```

[Разбор связанной реализации](symbols-0695.md#sym-694815)

<a id="sym-695615"></a>

## UMVVMBlueprintView::AddAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 195 · prototype

```
UE_API void UMVVMBlueprintView::AddAssetTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694817)

<a id="sym-695616"></a>

## UMVVMBlueprintView::AddAssetTags

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 197 · prototype

```
UE_API void UMVVMBlueprintView::AddAssetTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694816)

<a id="sym-695617"></a>

## UMVVMBlueprintView::OnFieldRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 198 · prototype

```
UE_API void UMVVMBlueprintView::OnFieldRenamed(UClass * FieldOwnerClass,FName OldObjectName,FName NewObjectName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694818)

<a id="sym-695618"></a>

## UMVVMBlueprintView::Serialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 201 · prototype

```
UE_API void UMVVMBlueprintView::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0695.md#sym-694804)

<a id="sym-695619"></a>

## UMVVMBlueprintView::DECLARE_EVENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 203 · prototype

```
UMVVMBlueprintView::DECLARE_EVENT(UMVVMBlueprintView,FOnBindingsUpdated)
```

Явное объявление · строки 203–203

```
Объявляет событие. Аргументы объявления — (UMVVMBlueprintView,FOnBindingsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-695620"></a>

## UMVVMBlueprintView::DECLARE_EVENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 206 · prototype

```
UMVVMBlueprintView::DECLARE_EVENT(UMVVMBlueprintView,FOnBindingsAdded)
```

Явное объявление · строки 206–206

```
Объявляет событие. Аргументы объявления — (UMVVMBlueprintView,FOnBindingsAdded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-695621"></a>

## UMVVMBlueprintView::DECLARE_EVENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 209 · prototype

```
UMVVMBlueprintView::DECLARE_EVENT(UMVVMBlueprintView,FOnEventsUpdated)
```

Явное объявление · строки 209–209

```
Объявляет событие. Аргументы объявления — (UMVVMBlueprintView,FOnEventsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-695622"></a>

## UMVVMBlueprintView::DECLARE_EVENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 212 · prototype

```
UMVVMBlueprintView::DECLARE_EVENT(UMVVMBlueprintView,FOnConditionsUpdated)
```

Явное объявление · строки 212–212

```
Объявляет событие. Аргументы объявления — (UMVVMBlueprintView,FOnConditionsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-695623"></a>

## UMVVMBlueprintView::DECLARE_EVENT_OneParam

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 215 · prototype

```
UMVVMBlueprintView::DECLARE_EVENT_OneParam(UMVVMBlueprintView,FOnEventParametersRegenerate,UMVVMBlueprintViewEvent *)
```

Явное объявление · строки 215–215

```
Объявляет событие. Аргументы объявления — (UMVVMBlueprintView,FOnEventParametersRegenerate,UMVVMBlueprintViewEvent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-695624"></a>

## UMVVMBlueprintView::DECLARE_EVENT_OneParam

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 218 · prototype

```
UMVVMBlueprintView::DECLARE_EVENT_OneParam(UMVVMBlueprintView,FOnConditionParametersRegenerate,UMVVMBlueprintViewCondition *)
```

Явное объявление · строки 218–218

```
Объявляет событие. Аргументы объявления — (UMVVMBlueprintView,FOnConditionParametersRegenerate,UMVVMBlueprintViewCondition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-695625"></a>

## UMVVMBlueprintView::DECLARE_EVENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintView.h, строка 221 · prototype

```
UMVVMBlueprintView::DECLARE_EVENT(UMVVMBlueprintView,FOnViewModelsUpdated)
```

Явное объявление · строки 221–221

```
Объявляет событие. Аргументы объявления — (UMVVMBlueprintView,FOnViewModelsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-695626"></a>

## FMVVMBlueprintViewConversionPath::GetConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 72 · function

```
UMVVMBlueprintViewConversionFunction * FMVVMBlueprintViewConversionPath::GetConversionFunction(bool bSourceToDestination) const
```

Выбирает возвращаемое выражение по условию bSourceToDestination. При истинном условии вычисляется SourceToDestinationConversion, при ложном — DestinationToSourceConversion.

AST · строки 72–75

```
74 Возвращает bSourceToDestination ? SourceToDestinationConversion : DestinationToSourceConversion
```

<a id="sym-695627"></a>

## FMVVMBlueprintViewConversionPath::GenerateWrapper

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 77 · prototype

```
UE_API void FMVVMBlueprintViewConversionPath::GenerateWrapper(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694820)

<a id="sym-695628"></a>

## FMVVMBlueprintViewConversionPath::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 78 · prototype

```
UE_API void FMVVMBlueprintViewConversionPath::SavePinValues(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694821)

<a id="sym-695629"></a>

## FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 79 · prototype

```
UE_API void FMVVMBlueprintViewConversionPath::DeprecateViewConversionFunction(UBlueprint * Blueprint,FMVVMBlueprintViewBinding & Owner)
```

[Разбор связанной реализации](symbols-0695.md#sym-694822)

<a id="sym-695630"></a>

## FMVVMBlueprintViewConversionPath::FMVVMBlueprintViewConversionPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 83 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMVVMBlueprintViewConversionPath::FMVVMBlueprintViewConversionPath()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695631"></a>

## FMVVMBlueprintViewConversionPath::FMVVMBlueprintViewConversionPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 84 · prototype

```
FMVVMBlueprintViewConversionPath::FMVVMBlueprintViewConversionPath(const FMVVMBlueprintViewConversionPath &)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695632"></a>

## FMVVMBlueprintViewConversionPath::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 85 · prototype

```
FMVVMBlueprintViewConversionPath & FMVVMBlueprintViewConversionPath::operator =(const FMVVMBlueprintViewConversionPath &)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-695633"></a>

## FMVVMBlueprintViewBinding::GetFName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 132 · prototype

```
UE_API FName FMVVMBlueprintViewBinding::GetFName() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694825)

Комментарий исходника

```
Get an internal name. For use in the UI, use GetDisplayNameString()
```

<a id="sym-695634"></a>

## FMVVMBlueprintViewBinding::GetDisplayNameString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 138 · prototype

```
UE_API FString FMVVMBlueprintViewBinding::GetDisplayNameString(const UWidgetBlueprint * WidgetBlueprint,bool bUseDisplayName=false) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694828)

Комментарий исходника

```
Get a string that identifies this binding. 
This is of the form: Widget.Property <- ViewModel.Property
```

<a id="sym-695635"></a>

## FMVVMBlueprintViewBinding::GetSearchableString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewBinding.h, строка 145 · prototype

```
UE_API FString FMVVMBlueprintViewBinding::GetSearchableString(const UWidgetBlueprint * WidgetBlueprint) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694829)

Комментарий исходника

```
Get a string that identifies this binding and is specifically formatted for search. 
This includes the display name and variable name of all fields and widgets, as well as all function keywords.
For use in the UI, use GetDisplayNameString()
```

<a id="sym-695636"></a>

## UE::MVVM::Compiler::FCompilerBindingHandle::FCompilerBindingHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 19 · function

```
UE::MVVM::Compiler::FCompilerBindingHandle::FCompilerBindingHandle()
```

AST · строки 19–22

```
20 Инициализирует — : Id(0)
21 Пустое тело функции.
```

<a id="sym-695637"></a>

## UE::MVVM::Compiler::FCompilerBindingHandle::MakeHandle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 24 · function

```
FCompilerBindingHandle UE::MVVM::Compiler::FCompilerBindingHandle::MakeHandle()
```

AST · строки 24–30

```
26 Объявляет — FCompilerBindingHandle Handle;
27 Операция — ++IdGenerator
28 Записывает в Handle.Id значение IdGenerator
29 Возвращает Handle
```

<a id="sym-695638"></a>

## UE::MVVM::Compiler::FCompilerBindingHandle::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 32 · function

```
bool UE::MVVM::Compiler::FCompilerBindingHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 32–35

```
34 Возвращает Id != 0
```

<a id="sym-695639"></a>

## UE::MVVM::Compiler::FCompilerBindingHandle::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 37 · function

```
bool UE::MVVM::Compiler::FCompilerBindingHandle::operator ==(const FCompilerBindingHandle & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 37–40

```
39 Возвращает Id == Other.Id
```

<a id="sym-695640"></a>

## UE::MVVM::Compiler::FCompilerBindingHandle::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 42 · function

```
bool UE::MVVM::Compiler::FCompilerBindingHandle::operator !=(const FCompilerBindingHandle & Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 42–45

```
44 Возвращает Id != Other.Id
```

<a id="sym-695641"></a>

## UE::MVVM::Compiler::GetTypeHash

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 47 · function

```
uint32 UE::MVVM::Compiler::GetTypeHash(const FCompilerBindingHandle & Handle)
```

AST · строки 47–50

```
49 Возвращает ::GetTypeHash(Handle.Id)
```

<a id="sym-695642"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::FObjectFieldPathArgs::FObjectFieldPathArgs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 97 · function

```
UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::FObjectFieldPathArgs::FObjectFieldPathArgs(UWidgetBlueprintGeneratedClass * InClass,const FString & InObjectPath,UClass * InExpectedType)
```

AST · строки 97–102

```
98 Инициализирует — : Class(InClass) , ObjectPath(InObjectPath) , ExpectedType(InExpectedType)
101 Пустое тело функции.
```

<a id="sym-695643"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 109 · prototype

```
const UMVVMBlueprintView * UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBlueprintView() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695644"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetWidgetNameToWidgetPointerMap

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 112 · prototype

```
const TMap<FName,UWidget * > & UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetWidgetNameToWidgetPointerMap() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695645"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetAllBindings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 115 · prototype

```
TArray<Compiler::FCompilerBindingHandle> UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetAllBindings() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695646"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBindingReadFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 118 · prototype

```
TArray<TArray<UE::MVVM::FMVVMConstFieldVariant>> UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBindingReadFields(Compiler::FCompilerBindingHandle BindingHandle)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695647"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBindingWriteFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 121 · prototype

```
TArray<UE::MVVM::FMVVMConstFieldVariant> UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBindingWriteFields(Compiler::FCompilerBindingHandle BindingHandle)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695648"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBindingSourceProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 124 · prototype

```
const FProperty * UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::GetBindingSourceProperty(Compiler::FCompilerBindingHandle BindingHandle)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695649"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddObjectFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 130 · prototype

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddObjectFieldPath(const FObjectFieldPathArgs & Args)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695650"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 136 · prototype

```
TValueOrError<FCompiledBindingLibraryCompiler::FFieldPathHandle,FText> UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddFieldPath(TArrayView<const FMVVMConstFieldVariant> InFieldPath,bool bInRead)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695651"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 142 · prototype

```
void UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddMessageForBinding(Compiler::FCompilerBindingHandle BindingHandle,const FText & MessageText,EMessageType MessageType) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695652"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 148 · prototype

```
void UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::AddMessage(const FText & MessageText,EMessageType MessageType)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695653"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::MarkPrecompileStepInvalid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 154 · prototype

```
void UE::MVVM::Compiler::IMVVMBlueprintViewPrecompile::MarkPrecompileStepInvalid()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695654"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewCompile::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 163 · prototype

```
const UMVVMBlueprintView * UE::MVVM::Compiler::IMVVMBlueprintViewCompile::GetBlueprintView() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695655"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewCompile::GetWidgetNameToWidgetPointerMap

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 166 · prototype

```
const TMap<FName,UWidget * > & UE::MVVM::Compiler::IMVVMBlueprintViewCompile::GetWidgetNameToWidgetPointerMap() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695656"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewCompile::GetFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 172 · prototype

```
TValueOrError<FMVVMVCompiledFieldPath,void> UE::MVVM::Compiler::IMVVMBlueprintViewCompile::GetFieldPath(FCompiledBindingLibraryCompiler::FFieldPathHandle FieldPath)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695657"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewCompile::AddMessageForBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 178 · prototype

```
void UE::MVVM::Compiler::IMVVMBlueprintViewCompile::AddMessageForBinding(Compiler::FCompilerBindingHandle BindingHandle,const FText & MessageText,EMessageType MessageType) const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695658"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewCompile::AddMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 184 · prototype

```
void UE::MVVM::Compiler::IMVVMBlueprintViewCompile::AddMessage(const FText & MessageText,EMessageType MessageType)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695659"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewCompile::MarkCompileStepInvalid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 190 · prototype

```
void UE::MVVM::Compiler::IMVVMBlueprintViewCompile::MarkCompileStepInvalid()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695660"></a>

## UE::MVVM::Compiler::IMVVMBlueprintViewCompile::CreateViewClassExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCompilerInterface.h, строка 193 · prototype

```
UMVVMViewClassExtension * UE::MVVM::Compiler::IMVVMBlueprintViewCompile::CreateViewClassExtension(TSubclassOf<UMVVMViewClassExtension> ExtensionClass)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695661"></a>

## UMVVMBlueprintViewCondition::GetConditionPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 55 · function

```
const FMVVMBlueprintPropertyPath & UMVVMBlueprintViewCondition::GetConditionPath() const
```

Границы Ctags · строки 55–58

```
57 Возвращает ConditionPath
```

<a id="sym-695662"></a>

## UMVVMBlueprintViewCondition::SetConditionPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 59 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetConditionPath(FMVVMBlueprintPropertyPath ConditionPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694830)

<a id="sym-695663"></a>

## UMVVMBlueprintViewCondition::GetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 61 · function

```
const FMVVMBlueprintPropertyPath & UMVVMBlueprintViewCondition::GetDestinationPath() const
```

Границы Ctags · строки 61–64

```
63 Возвращает DestinationPath
```

<a id="sym-695664"></a>

## UMVVMBlueprintViewCondition::SetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 65 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetDestinationPath(FMVVMBlueprintPropertyPath DestinationPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694831)

<a id="sym-695665"></a>

## UMVVMBlueprintViewCondition::GetOperation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 67 · function

```
EMVVMConditionOperation UMVVMBlueprintViewCondition::GetOperation() const
```

AST · строки 67–70

```
69 Возвращает ConditionOperation
```

<a id="sym-695666"></a>

## UMVVMBlueprintViewCondition::SetOperation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 72 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetOperation(EMVVMConditionOperation Operation)
```

[Разбор связанной реализации](symbols-0695.md#sym-694832)

<a id="sym-695667"></a>

## UMVVMBlueprintViewCondition::GetOperationValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 74 · function

```
float UMVVMBlueprintViewCondition::GetOperationValue() const
```

AST · строки 74–77

```
76 Возвращает Value
```

<a id="sym-695668"></a>

## UMVVMBlueprintViewCondition::SetOperationValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 78 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetOperationValue(float NewValue)
```

[Разбор связанной реализации](symbols-0695.md#sym-694833)

<a id="sym-695669"></a>

## UMVVMBlueprintViewCondition::GetOperationMaxValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 80 · function

```
float UMVVMBlueprintViewCondition::GetOperationMaxValue() const
```

AST · строки 80–83

```
82 Возвращает MaxValue
```

<a id="sym-695670"></a>

## UMVVMBlueprintViewCondition::SetOperationMaxValue

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 84 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetOperationMaxValue(float NewMaxValue)
```

[Разбор связанной реализации](symbols-0695.md#sym-694834)

<a id="sym-695671"></a>

## UMVVMBlueprintViewCondition::GetWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 87 · function

```
UEdGraph * UMVVMBlueprintViewCondition::GetWrapperGraph() const
```

AST · строки 87–90

```
89 Возвращает CachedWrapperGraph
```

<a id="sym-695672"></a>

## UMVVMBlueprintViewCondition::GetWrapperGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 92 · function

```
FName UMVVMBlueprintViewCondition::GetWrapperGraphName() const
```

AST · строки 92–95

```
94 Возвращает GraphName
```

<a id="sym-695673"></a>

## UMVVMBlueprintViewCondition::RemoveWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 102 · prototype

```
UE_API void UMVVMBlueprintViewCondition::RemoveWrapperGraph(ERemoveWrapperGraphParam ActionForCurrentValues=RemoveConversionFunctionCurrentValues)
```

[Разбор связанной реализации](symbols-0695.md#sym-694838)

<a id="sym-695674"></a>

## UMVVMBlueprintViewCondition::GetWrapperDestinationNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 104 · function

```
UK2Node * UMVVMBlueprintViewCondition::GetWrapperDestinationNode() const
```

AST · строки 104–107

```
106 Возвращает CachedWrapperDestinationNode
```

<a id="sym-695675"></a>

## UMVVMBlueprintViewCondition::GetOrCreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 109 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewCondition::GetOrCreateWrapperGraph()
```

[Разбор связанной реализации](symbols-0695.md#sym-694836)

<a id="sym-695676"></a>

## UMVVMBlueprintViewCondition::RecreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 111 · prototype

```
UE_API void UMVVMBlueprintViewCondition::RecreateWrapperGraph()
```

[Разбор связанной реализации](symbols-0695.md#sym-694837)

<a id="sym-695677"></a>

## UMVVMBlueprintViewCondition::GetPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 114 · function

```
TArrayView<const FMVVMBlueprintPin> UMVVMBlueprintViewCondition::GetPins() const
```

AST · строки 114–117

```
116 Возвращает SavedPins
```

<a id="sym-695678"></a>

## UMVVMBlueprintViewCondition::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 120 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SavePinValues()
```

[Разбор связанной реализации](symbols-0695.md#sym-694840)

Комментарий исходника

```
Generates SavedPins from the wrapper graph, if it exists.
```

<a id="sym-695679"></a>

## UMVVMBlueprintViewCondition::UpdatePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 122 · prototype

```
UE_API void UMVVMBlueprintViewCondition::UpdatePinValues()
```

[Разбор связанной реализации](symbols-0695.md#sym-694841)

Комментарий исходника

```
Keep the orphaned pins. Add the missing pins.
```

<a id="sym-695680"></a>

## UMVVMBlueprintViewCondition::HasOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 124 · prototype

```
UE_API bool UMVVMBlueprintViewCondition::HasOrphanedPin() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694843)

Комментарий исходника

```
Keep the orphaned pins. Add the missing pins.
```

<a id="sym-695681"></a>

## UMVVMBlueprintViewCondition::UpdateConditionKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 126 · prototype

```
UE_API void UMVVMBlueprintViewCondition::UpdateConditionKey(FMVVMViewClass_ConditionKey ConditionKey)
```

[Разбор связанной реализации](symbols-0695.md#sym-694845)

Комментарий исходника

```
Condition sources are tested at runtime to check if they are valid.
```

<a id="sym-695682"></a>

## UMVVMBlueprintViewCondition::GetOrCreateGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 128 · prototype

```
UE_API UEdGraphPin * UMVVMBlueprintViewCondition::GetOrCreateGraphPin(const FMVVMBlueprintPinId & Pin)
```

[Разбор связанной реализации](symbols-0695.md#sym-694839)

<a id="sym-695683"></a>

## UMVVMBlueprintViewCondition::GetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 130 · prototype

```
UE_API FMVVMBlueprintPropertyPath UMVVMBlueprintViewCondition::GetPinPath(const FMVVMBlueprintPinId & Pin) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694846)

<a id="sym-695684"></a>

## UMVVMBlueprintViewCondition::SetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 131 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetPinPath(const FMVVMBlueprintPinId & Pin,const FMVVMBlueprintPropertyPath & Path)
```

[Разбор связанной реализации](symbols-0695.md#sym-694848)

<a id="sym-695685"></a>

## UMVVMBlueprintViewCondition::SetPinPathNoGraphGeneration

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 133 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetPinPathNoGraphGeneration(const FMVVMBlueprintPinId & Pin,const FMVVMBlueprintPropertyPath & Path)
```

[Разбор связанной реализации](symbols-0695.md#sym-694850)

Комментарий исходника

```
To set a pin when loading the asset (no graph generation)
```

<a id="sym-695686"></a>

## UMVVMBlueprintViewCondition::GetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 138 · prototype

```
UE_API TArray<FText> UMVVMBlueprintViewCondition::GetCompilationMessages(EMessageType InMessageType) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694856)

<a id="sym-695687"></a>

## UMVVMBlueprintViewCondition::HasCompilationMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 139 · prototype

```
UE_API bool UMVVMBlueprintViewCondition::HasCompilationMessage(EMessageType InMessageType) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694857)

<a id="sym-695688"></a>

## UMVVMBlueprintViewCondition::AddCompilationToBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 140 · prototype

```
UE_API void UMVVMBlueprintViewCondition::AddCompilationToBinding(FMessage MessageToAdd) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694859)

<a id="sym-695689"></a>

## UMVVMBlueprintViewCondition::ResetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 141 · prototype

```
UE_API void UMVVMBlueprintViewCondition::ResetCompilationMessages()
```

[Разбор связанной реализации](symbols-0695.md#sym-694860)

<a id="sym-695690"></a>

## UMVVMBlueprintViewCondition::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 147 · prototype

```
UE_API FText UMVVMBlueprintViewCondition::GetDisplayName(bool bUseDisplayName) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694861)

Комментарий исходника

```
Get a string that identifies this event.
```

<a id="sym-695691"></a>

## UMVVMBlueprintViewCondition::GetSearchableString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 154 · prototype

```
UE_API FString UMVVMBlueprintViewCondition::GetSearchableString() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694862)

Комментарий исходника

```
Get a string that identifies this event and is specifically formatted for search. 
This includes the display name and variable name of all fields and widgets, as well as all function keywords.
For use in the UI, use GetDisplayNameString()
```

<a id="sym-695692"></a>

## UMVVMBlueprintViewCondition::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 157 · prototype

```
UE_API void UMVVMBlueprintViewCondition::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694865)

<a id="sym-695693"></a>

## UMVVMBlueprintViewCondition::GetDestinationSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 160 · prototype

```
UE_API const UFunction * UMVVMBlueprintViewCondition::GetDestinationSignature() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694853)

<a id="sym-695694"></a>

## UMVVMBlueprintViewCondition::HandleGraphChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 161 · prototype

```
UE_API void UMVVMBlueprintViewCondition::HandleGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-0695.md#sym-694863)

<a id="sym-695695"></a>

## UMVVMBlueprintViewCondition::HandleUserDefinedPinRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 162 · prototype

```
UE_API void UMVVMBlueprintViewCondition::HandleUserDefinedPinRenamed(UK2Node * InNode,FName OldPinName,FName NewPinName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694864)

<a id="sym-695696"></a>

## UMVVMBlueprintViewCondition::GetWidgetBlueprintInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 163 · prototype

```
UE_API UWidgetBlueprint * UMVVMBlueprintViewCondition::GetWidgetBlueprintInternal() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694852)

<a id="sym-695697"></a>

## UMVVMBlueprintViewCondition::SetCachedWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 164 · prototype

```
UE_API void UMVVMBlueprintViewCondition::SetCachedWrapperGraphInternal(UEdGraph * Graph,UK2Node * Node,UMVVMK2Node_IsConditionValid * SourceNode)
```

[Разбор связанной реализации](symbols-0695.md#sym-694835)

<a id="sym-695698"></a>

## UMVVMBlueprintViewCondition::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 165 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewCondition::CreateWrapperGraphInternal()
```

[Разбор связанной реализации](symbols-0695.md#sym-694854)

<a id="sym-695699"></a>

## UMVVMBlueprintViewCondition::LoadPinValuesInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 166 · prototype

```
UE_API void UMVVMBlueprintViewCondition::LoadPinValuesInternal()
```

[Разбор связанной реализации](symbols-0695.md#sym-694855)

<a id="sym-695700"></a>

## UMVVMBlueprintViewCondition::UpdateConditionKeyInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewCondition.h, строка 167 · prototype

```
UE_API void UMVVMBlueprintViewCondition::UpdateConditionKeyInternal()
```

[Разбор связанной реализации](symbols-0695.md#sym-694844)

<a id="sym-695701"></a>

## UMVVMBlueprintViewConversionFunction::IsValidConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 32 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::IsValidConversionFunction(const UBlueprint * WidgetBlueprint,const UFunction * Function)
```

[Разбор связанной реализации](symbols-0695.md#sym-694866)

<a id="sym-695702"></a>

## UMVVMBlueprintViewConversionFunction::IsValidConversionNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 33 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::IsValidConversionNode(const UBlueprint * WidgetBlueprint,const TSubclassOf<UK2Node> Function)
```

[Разбор связанной реализации](symbols-0695.md#sym-694867)

<a id="sym-695703"></a>

## UMVVMBlueprintViewConversionFunction::GetCompiledFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 37 · prototype

```
UE_API const UFunction * UMVVMBlueprintViewConversionFunction::GetCompiledFunction(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694874)

Комментарий исходника

```
@return the conversion function uses at runtime. The wrapper function if complex or GetFunction is simple.
```

<a id="sym-695704"></a>

## UMVVMBlueprintViewConversionFunction::GetCompiledFunctionName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 40 · prototype

```
UE_API FName UMVVMBlueprintViewConversionFunction::GetCompiledFunctionName(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694875)

Комментарий исходника

```
@return the conversion function uses at runtime. The wrapper function if complex or GetFunction is simple.
```

<a id="sym-695705"></a>

## UMVVMBlueprintViewConversionFunction::GetConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 44 · prototype

```
UE_API TVariant<const UFunction *,TSubclassOf<UK2Node>> UMVVMBlueprintViewConversionFunction::GetConversionFunction(const UBlueprint * SelfContext) const
```

Комментарий исходника

```
@return the conversion function.
```

<a id="sym-695706"></a>

## UMVVMBlueprintViewConversionFunction::GetConversionFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 47 · prototype

```
UE_API FMVVMBlueprintFunctionReference UMVVMBlueprintViewConversionFunction::GetConversionFunction() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694876)

Комментарий исходника

```
@return the conversion function.
```

<a id="sym-695707"></a>

## UMVVMBlueprintViewConversionFunction::Initialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 50 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::Initialize(UBlueprint * SelfContext,FName GraphName,FMVVMBlueprintFunctionReference Function)
```

[Разбор связанной реализации](symbols-0695.md#sym-694878)

Комментарий исходника

```
Set the function. Generate a Graph.
```

<a id="sym-695708"></a>

## UMVVMBlueprintViewConversionFunction::InitializeFromFunction

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 53 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::InitializeFromFunction(UBlueprint * SelfContext,FName GraphName,const UFunction * Function)
```

[Разбор связанной реализации](symbols-0695.md#sym-694879)

Комментарий исходника

```
Set the function. Generate a Graph.
```

<a id="sym-695709"></a>

## UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 56 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromWrapperGraph(UBlueprint * SelfContext,UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0695.md#sym-694880)

Комментарий исходника

```
For deprecation
```

<a id="sym-695710"></a>

## UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromMemberReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 59 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::Deprecation_InitializeFromMemberReference(UBlueprint * SelfContext,FName GraphName,FMemberReference MemberReference,const FMVVMBlueprintPropertyPath & Source)
```

[Разбор связанной реализации](symbols-0695.md#sym-694881)

Комментарий исходника

```
For deprecation
```

<a id="sym-695711"></a>

## UMVVMBlueprintViewConversionFunction::Deprecation_SetWrapperGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 62 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::Deprecation_SetWrapperGraphName(UBlueprint * Context,FName GraphName,const FMVVMBlueprintPropertyPath & Source)
```

[Разбор связанной реализации](symbols-0695.md#sym-694882)

Комментарий исходника

```
For deprecation
```

<a id="sym-695712"></a>

## UMVVMBlueprintViewConversionFunction::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 69 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::IsValid(const UBlueprint * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694868)

Комментарий исходника

```
The conversion is valid.
The function was valid when created but may not be anymore.
It doesn't check if the source and destination are valid.
```

<a id="sym-695713"></a>

## UMVVMBlueprintViewConversionFunction::NeedsWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 72 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::NeedsWrapperGraph(const UBlueprint * SelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694869)

Комментарий исходника

```
The function has more than one argument and requires a wrapper or it uses a FunctionNode.
```

<a id="sym-695714"></a>

## UMVVMBlueprintViewConversionFunction::IsWrapperGraphTransient

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 75 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::IsWrapperGraphTransient() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694871)

Комментарий исходника

```
The wrapper Graph is generated on load/compile and is not saved.
```

<a id="sym-695715"></a>

## UMVVMBlueprintViewConversionFunction::IsUbergraphPage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 78 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::IsUbergraphPage() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694872)

Комментарий исходника

```
True if the graph is going to be used for an ubergraph page.
```

<a id="sym-695716"></a>

## UMVVMBlueprintViewConversionFunction::GetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 80 · function

```
const FMVVMBlueprintPropertyPath & UMVVMBlueprintViewConversionFunction::GetDestinationPath() const
```

Границы Ctags · строки 80–83

```
82 Возвращает DestinationPath
```

<a id="sym-695717"></a>

## UMVVMBlueprintViewConversionFunction::SetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 84 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::SetDestinationPath(FMVVMBlueprintPropertyPath DestinationPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694873)

<a id="sym-695718"></a>

## UMVVMBlueprintViewConversionFunction::GetWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 87 · function

```
UEdGraph * UMVVMBlueprintViewConversionFunction::GetWrapperGraph() const
```

AST · строки 87–90

```
89 Возвращает CachedWrapperGraph
```

<a id="sym-695719"></a>

## UMVVMBlueprintViewConversionFunction::GetWrapperGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 92 · function

```
FName UMVVMBlueprintViewConversionFunction::GetWrapperGraphName() const
```

AST · строки 92–95

```
94 Возвращает GraphName
```

<a id="sym-695720"></a>

## UMVVMBlueprintViewConversionFunction::GetWrapperNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 98 · function

```
UK2Node * UMVVMBlueprintViewConversionFunction::GetWrapperNode() const
```

AST · строки 98–101

```
100 Возвращает CachedWrapperNode
```

<a id="sym-695721"></a>

## UMVVMBlueprintViewConversionFunction::GetLatentNodeUUID

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 104 · function

```
UEdGraphNode * UMVVMBlueprintViewConversionFunction::GetLatentNodeUUID() const
```

AST · строки 104–107

```
106 Возвращает LatentEventNodeUUID
```

<a id="sym-695722"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateIntermediateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 113 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewConversionFunction::GetOrCreateIntermediateWrapperGraph(FKismetCompilerContext & Context)
```

[Разбор связанной реализации](symbols-0695.md#sym-694886)

Комментарий исходника

```
If needed, create the graph and all the nodes for that graph when compiling.
Returns the existing one, if one was created from GetOrCreateWrapperGraph.
```

<a id="sym-695723"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 116 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewConversionFunction::GetOrCreateWrapperGraph(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694888)

Комментарий исходника

```
If needed, create the graph and all the nodes for that graph.
```

<a id="sym-695724"></a>

## UMVVMBlueprintViewConversionFunction::RecreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 118 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::RecreateWrapperGraph(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694890)

<a id="sym-695725"></a>

## UMVVMBlueprintViewConversionFunction::RemoveWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 124 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::RemoveWrapperGraph(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694895)

Комментарий исходника

```
The conversion function is going to be removed from the Blueprint.
Do any cleanup that is needed.
```

<a id="sym-695726"></a>

## UMVVMBlueprintViewConversionFunction::GetOrCreateGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 130 · prototype

```
UE_API UEdGraphPin * UMVVMBlueprintViewConversionFunction::GetOrCreateGraphPin(UBlueprint * Blueprint,const FMVVMBlueprintPinId & PinId)
```

[Разбор связанной реализации](symbols-0695.md#sym-694891)

Комментарий исходника

```
Returns the pin from the graph.
Create the graph and all the nodes for that graph if the graph doesn't exist and it's needed.
```

<a id="sym-695727"></a>

## UMVVMBlueprintViewConversionFunction::GetPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 132 · function

```
const TArrayView<const FMVVMBlueprintPin> UMVVMBlueprintViewConversionFunction::GetPins() const
```

AST · строки 132–135

```
134 Возвращает SavedPins
```

<a id="sym-695728"></a>

## UMVVMBlueprintViewConversionFunction::SetGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 138 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::SetGraphPin(UBlueprint * Blueprint,const FMVVMBlueprintPinId & PinId,const FMVVMBlueprintPropertyPath & Value)
```

[Разбор связанной реализации](symbols-0695.md#sym-694897)

<a id="sym-695729"></a>

## UMVVMBlueprintViewConversionFunction::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 141 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::SavePinValues(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694900)

Комментарий исходника

```
Generates SavedPins from the wrapper graph, if it exists.
```

<a id="sym-695730"></a>

## UMVVMBlueprintViewConversionFunction::UpdatePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 143 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::UpdatePinValues(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694901)

Комментарий исходника

```
Keep the orphaned pins. Add the missing pins.
```

<a id="sym-695731"></a>

## UMVVMBlueprintViewConversionFunction::HasOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 145 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::HasOrphanedPin() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694903)

Комментарий исходника

```
Keep the orphaned pins. Add the missing pins.
```

<a id="sym-695732"></a>

## UMVVMBlueprintViewConversionFunction::PostLoad

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 149 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::PostLoad()
```

[Разбор связанной реализации](symbols-0695.md#sym-694907)

<a id="sym-695733"></a>

## UMVVMBlueprintViewConversionFunction::HandleGraphChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 152 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::HandleGraphChanged(const FEdGraphEditAction & Action,TWeakObjectPtr<UBlueprint> Context)
```

[Разбор связанной реализации](symbols-0695.md#sym-694905)

<a id="sym-695734"></a>

## UMVVMBlueprintViewConversionFunction::HandleUserDefinedPinRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 153 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::HandleUserDefinedPinRenamed(UK2Node * InNode,FName OldPinName,FName NewPinName,TWeakObjectPtr<UBlueprint> WeakBlueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694906)

<a id="sym-695735"></a>

## UMVVMBlueprintViewConversionFunction::SetCachedWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 154 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::SetCachedWrapperGraph(UBlueprint * Blueprint,UEdGraph * CachedGraph,UK2Node * CachedNode)
```

[Разбор связанной реализации](symbols-0695.md#sym-694883)

<a id="sym-695736"></a>

## UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 155 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal(FKismetCompilerContext & Context)
```

[Разбор связанной реализации](symbols-0695.md#sym-694892)

<a id="sym-695737"></a>

## UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 156 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewConversionFunction::CreateWrapperGraphInternal(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694893)

<a id="sym-695738"></a>

## UMVVMBlueprintViewConversionFunction::NeedsWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 157 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::NeedsWrapperGraphInternal(const UClass * SkeletalSelfContext) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694870)

<a id="sym-695739"></a>

## UMVVMBlueprintViewConversionFunction::LoadPinValuesInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 158 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::LoadPinValuesInternal(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0695.md#sym-694904)

<a id="sym-695740"></a>

## UMVVMBlueprintViewConversionFunction::GenerateUniqueGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 159 · prototype

```
UE_API FName UMVVMBlueprintViewConversionFunction::GenerateUniqueGraphName() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694884)

<a id="sym-695741"></a>

## UMVVMBlueprintViewConversionFunction::CreateWrapperGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 160 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::CreateWrapperGraphName()
```

[Разбор связанной реализации](symbols-0695.md#sym-694885)

<a id="sym-695742"></a>

## UMVVMBlueprintViewConversionFunction::Reset

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 161 · prototype

```
UE_API void UMVVMBlueprintViewConversionFunction::Reset()
```

[Разбор связанной реализации](symbols-0695.md#sym-694877)

<a id="sym-695743"></a>

## UMVVMBlueprintViewConversionFunction::IsConversionFunctionAsyncNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewConversionFunction.h, строка 163 · prototype

```
UE_API bool UMVVMBlueprintViewConversionFunction::IsConversionFunctionAsyncNode()
```

[Разбор связанной реализации](symbols-0695.md#sym-694899)

<a id="sym-695744"></a>

## UMVVMBlueprintViewEvent::Supports

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 45 · prototype

```
UE_API bool UMVVMBlueprintViewEvent::Supports(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694928)

Комментарий исходника

```
@return true if the property path contains a multicast delegate property.
```

<a id="sym-695745"></a>

## UMVVMBlueprintViewEvent::GetEventPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 57 · function

```
const FMVVMBlueprintPropertyPath & UMVVMBlueprintViewEvent::GetEventPath() const
```

Границы Ctags · строки 57–60

```
59 Возвращает EventPath
```

<a id="sym-695746"></a>

## UMVVMBlueprintViewEvent::SetEventPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 61 · prototype

```
UE_API void UMVVMBlueprintViewEvent::SetEventPath(FMVVMBlueprintPropertyPath EventPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694908)

<a id="sym-695747"></a>

## UMVVMBlueprintViewEvent::GetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 63 · function

```
const FMVVMBlueprintPropertyPath & UMVVMBlueprintViewEvent::GetDestinationPath() const
```

Границы Ctags · строки 63–66

```
65 Возвращает DestinationPath
```

<a id="sym-695748"></a>

## UMVVMBlueprintViewEvent::SetDestinationPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 67 · prototype

```
UE_API void UMVVMBlueprintViewEvent::SetDestinationPath(FMVVMBlueprintPropertyPath DestinationPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694909)

<a id="sym-695749"></a>

## UMVVMBlueprintViewEvent::GetWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 70 · function

```
UEdGraph * UMVVMBlueprintViewEvent::GetWrapperGraph() const
```

AST · строки 70–73

```
72 Возвращает CachedWrapperGraph
```

<a id="sym-695750"></a>

## UMVVMBlueprintViewEvent::GetWrapperGraphName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 75 · function

```
FName UMVVMBlueprintViewEvent::GetWrapperGraphName() const
```

AST · строки 75–78

```
77 Возвращает GraphName
```

<a id="sym-695751"></a>

## UMVVMBlueprintViewEvent::RemoveWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 85 · prototype

```
UE_API void UMVVMBlueprintViewEvent::RemoveWrapperGraph(ERemoveWrapperGraphParam ActionForCurrentValues=RemoveConversionFunctionCurrentValues)
```

[Разбор связанной реализации](symbols-0695.md#sym-694913)

<a id="sym-695752"></a>

## UMVVMBlueprintViewEvent::GetWrapperNode

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 87 · function

```
UK2Node * UMVVMBlueprintViewEvent::GetWrapperNode() const
```

AST · строки 87–90

```
89 Возвращает CachedWrapperNode
```

<a id="sym-695753"></a>

## UMVVMBlueprintViewEvent::GetOrCreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 92 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewEvent::GetOrCreateWrapperGraph()
```

[Разбор связанной реализации](symbols-0695.md#sym-694911)

<a id="sym-695754"></a>

## UMVVMBlueprintViewEvent::RecreateWrapperGraph

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 94 · prototype

```
UE_API void UMVVMBlueprintViewEvent::RecreateWrapperGraph()
```

[Разбор связанной реализации](symbols-0695.md#sym-694912)

<a id="sym-695755"></a>

## UMVVMBlueprintViewEvent::GetPins

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 97 · function

```
TArrayView<const FMVVMBlueprintPin> UMVVMBlueprintViewEvent::GetPins() const
```

AST · строки 97–100

```
99 Возвращает SavedPins
```

<a id="sym-695756"></a>

## UMVVMBlueprintViewEvent::SavePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 103 · prototype

```
UE_API void UMVVMBlueprintViewEvent::SavePinValues()
```

[Разбор связанной реализации](symbols-0695.md#sym-694915)

Комментарий исходника

```
Generates SavedPins from the wrapper graph, if it exists.
```

<a id="sym-695757"></a>

## UMVVMBlueprintViewEvent::UpdatePinValues

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 105 · prototype

```
UE_API void UMVVMBlueprintViewEvent::UpdatePinValues()
```

[Разбор связанной реализации](symbols-0695.md#sym-694916)

Комментарий исходника

```
Keep the orphaned pins. Add the missing pins.
```

<a id="sym-695758"></a>

## UMVVMBlueprintViewEvent::HasOrphanedPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 107 · prototype

```
UE_API bool UMVVMBlueprintViewEvent::HasOrphanedPin() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694918)

Комментарий исходника

```
Keep the orphaned pins. Add the missing pins.
```

<a id="sym-695759"></a>

## UMVVMBlueprintViewEvent::UpdateEventKey

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 109 · prototype

```
UE_API void UMVVMBlueprintViewEvent::UpdateEventKey(FMVVMViewClass_EventKey EventKey)
```

[Разбор связанной реализации](symbols-0695.md#sym-694919)

Комментарий исходника

```
Event sources are tested at runtime to check if they are valid.
```

<a id="sym-695760"></a>

## UMVVMBlueprintViewEvent::GetOrCreateGraphPin

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 111 · prototype

```
UE_API UEdGraphPin * UMVVMBlueprintViewEvent::GetOrCreateGraphPin(const FMVVMBlueprintPinId & Pin)
```

[Разбор связанной реализации](symbols-0695.md#sym-694914)

<a id="sym-695761"></a>

## UMVVMBlueprintViewEvent::GetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 113 · prototype

```
UE_API FMVVMBlueprintPropertyPath UMVVMBlueprintViewEvent::GetPinPath(const FMVVMBlueprintPinId & Pin) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694921)

<a id="sym-695762"></a>

## UMVVMBlueprintViewEvent::SetPinPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 114 · prototype

```
UE_API void UMVVMBlueprintViewEvent::SetPinPath(const FMVVMBlueprintPinId & Pin,const FMVVMBlueprintPropertyPath & Path)
```

[Разбор связанной реализации](symbols-0695.md#sym-694923)

<a id="sym-695763"></a>

## UMVVMBlueprintViewEvent::SetPinPathNoGraphGeneration

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 116 · prototype

```
UE_API void UMVVMBlueprintViewEvent::SetPinPathNoGraphGeneration(const FMVVMBlueprintPinId & Pin,const FMVVMBlueprintPropertyPath & Path)
```

[Разбор связанной реализации](symbols-0695.md#sym-694925)

Комментарий исходника

```
To set a pin when loading the asset (no graph generation)
```

<a id="sym-695764"></a>

## UMVVMBlueprintViewEvent::GetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 121 · prototype

```
UE_API TArray<FText> UMVVMBlueprintViewEvent::GetCompilationMessages(EMessageType InMessageType) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694933)

<a id="sym-695765"></a>

## UMVVMBlueprintViewEvent::HasCompilationMessage

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 122 · prototype

```
UE_API bool UMVVMBlueprintViewEvent::HasCompilationMessage(EMessageType InMessageType) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694934)

<a id="sym-695766"></a>

## UMVVMBlueprintViewEvent::AddCompilationToBinding

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 123 · prototype

```
UE_API void UMVVMBlueprintViewEvent::AddCompilationToBinding(FMessage MessageToAdd) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694936)

<a id="sym-695767"></a>

## UMVVMBlueprintViewEvent::ResetCompilationMessages

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 124 · prototype

```
UE_API void UMVVMBlueprintViewEvent::ResetCompilationMessages()
```

[Разбор связанной реализации](symbols-0695.md#sym-694937)

<a id="sym-695768"></a>

## UMVVMBlueprintViewEvent::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 130 · prototype

```
UE_API FText UMVVMBlueprintViewEvent::GetDisplayName(bool bUseDisplayName) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694938)

Комментарий исходника

```
Get a string that identifies this event.
```

<a id="sym-695769"></a>

## UMVVMBlueprintViewEvent::GetSearchableString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 137 · prototype

```
UE_API FString UMVVMBlueprintViewEvent::GetSearchableString() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694939)

Комментарий исходника

```
Get a string that identifies this event and is specifically formatted for search. 
This includes the display name and variable name of all fields and widgets, as well as all function keywords.
For use in the UI, use GetDisplayNameString()
```

<a id="sym-695770"></a>

## UMVVMBlueprintViewEvent::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 140 · prototype

```
UE_API void UMVVMBlueprintViewEvent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChainEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694942)

<a id="sym-695771"></a>

## UMVVMBlueprintViewEvent::GetEventSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 143 · prototype

```
UE_API const UFunction * UMVVMBlueprintViewEvent::GetEventSignature(const UWidgetBlueprint * WidgetBlueprint,const FMVVMBlueprintPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-0695.md#sym-694930)

<a id="sym-695772"></a>

## UMVVMBlueprintViewEvent::GetEventSignature

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 144 · prototype

```
UE_API const UFunction * UMVVMBlueprintViewEvent::GetEventSignature() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694929)

<a id="sym-695773"></a>

## UMVVMBlueprintViewEvent::HandleGraphChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 145 · prototype

```
UE_API void UMVVMBlueprintViewEvent::HandleGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-0695.md#sym-694940)

<a id="sym-695774"></a>

## UMVVMBlueprintViewEvent::HandleUserDefinedPinRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 146 · prototype

```
UE_API void UMVVMBlueprintViewEvent::HandleUserDefinedPinRenamed(UK2Node * InNode,FName OldPinName,FName NewPinName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694941)

<a id="sym-695775"></a>

## UMVVMBlueprintViewEvent::GetWidgetBlueprintInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 147 · prototype

```
UE_API UWidgetBlueprint * UMVVMBlueprintViewEvent::GetWidgetBlueprintInternal() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694927)

<a id="sym-695776"></a>

## UMVVMBlueprintViewEvent::SetCachedWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 148 · prototype

```
UE_API void UMVVMBlueprintViewEvent::SetCachedWrapperGraphInternal(UEdGraph * Graph,UK2Node * Node,UMVVMK2Node_AreSourcesValidForEvent * SourceNode)
```

[Разбор связанной реализации](symbols-0695.md#sym-694910)

<a id="sym-695777"></a>

## UMVVMBlueprintViewEvent::CreateWrapperGraphInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 149 · prototype

```
UE_API UEdGraph * UMVVMBlueprintViewEvent::CreateWrapperGraphInternal()
```

[Разбор связанной реализации](symbols-0695.md#sym-694931)

<a id="sym-695778"></a>

## UMVVMBlueprintViewEvent::LoadPinValuesInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 150 · prototype

```
UE_API void UMVVMBlueprintViewEvent::LoadPinValuesInternal()
```

[Разбор связанной реализации](symbols-0695.md#sym-694932)

<a id="sym-695779"></a>

## UMVVMBlueprintViewEvent::UpdateEventKeyInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewEvent.h, строка 151 · prototype

```
UE_API void UMVVMBlueprintViewEvent::UpdateEventKeyInternal()
```

[Разбор связанной реализации](symbols-0695.md#sym-694920)

<a id="sym-695780"></a>

## UE::MVVM::GetAllowedContextCreationType

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 38 · prototype

```
TArray<EMVVMBlueprintViewModelContextCreationType> UE::MVVM::GetAllowedContextCreationType(const UClass * Class)
```

[Разбор связанной реализации](symbols-0695.md#sym-694950)

<a id="sym-695781"></a>

## FMVVMBlueprintViewModelContext::FMVVMBlueprintViewModelContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 51 · prototype

```
FMVVMBlueprintViewModelContext::FMVVMBlueprintViewModelContext()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695782"></a>

## FMVVMBlueprintViewModelContext::FMVVMBlueprintViewModelContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 52 · prototype

```
UE_API FMVVMBlueprintViewModelContext::FMVVMBlueprintViewModelContext(const UClass * InClass,FName InViewModelName)
```

[Разбор связанной реализации](symbols-0695.md#sym-694943)

<a id="sym-695783"></a>

## FMVVMBlueprintViewModelContext::GetViewModelId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 54 · function

```
FGuid FMVVMBlueprintViewModelContext::GetViewModelId() const
```

AST · строки 54–57

```
56 Возвращает ViewModelContextId
```

<a id="sym-695784"></a>

## FMVVMBlueprintViewModelContext::GetViewModelName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 59 · function

```
FName FMVVMBlueprintViewModelContext::GetViewModelName() const
```

AST · строки 59–62

```
61 Возвращает ViewModelName
```

<a id="sym-695785"></a>

## FMVVMBlueprintViewModelContext::GetDisplayName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 64 · prototype

```
UE_API FText FMVVMBlueprintViewModelContext::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694944)

<a id="sym-695786"></a>

## FMVVMBlueprintViewModelContext::GetViewModelClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 66 · function

```
UClass * FMVVMBlueprintViewModelContext::GetViewModelClass() const
```

AST · строки 66–69

```
68 Возвращает NotifyFieldValueClass
```

<a id="sym-695787"></a>

## FMVVMBlueprintViewModelContext::PostSerialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 71 · function

```
void FMVVMBlueprintViewModelContext::PostSerialize(const FArchive & Ar)
```

AST · строки 71–97

```
73 Если (Ar.IsLoading())
75   Если (ViewModelName.IsNone())
77     Записывает в ViewModelName значение *OverrideDisplayName_DEPRECATED.ToString()
79   Если (ViewModelName.IsNone() )
81     Записывает в ViewModelName значение *ViewModelContextId.ToString()
83   Если (ViewModelClass_DEPRECATED.Get())
85     Записывает в NotifyFieldValueClass значение ViewModelClass_DEPRECATED.Get()
87   Если (!bCreateSetterFunction_Deprecation)
89     Записывает в bCreateSetterFunction_Deprecation значение true
90     Если (CreationType == EMVVMBlueprintViewModelContextCreationType::Manual)
92       Записывает в bOptional значение true
93       Записывает в bCreateSetterFunction значение true
```

<a id="sym-695788"></a>

## FMVVMBlueprintViewModelContext::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 99 · function

```
bool FMVVMBlueprintViewModelContext::IsValid() const
```

Результат определяет оператор != для левого операнда NotifyFieldValueClass и правого операнда nullptr.

AST · строки 99–102

```
101 Возвращает NotifyFieldValueClass != nullptr
```

<a id="sym-695789"></a>

## FMVVMBlueprintViewModelContext::CanRename

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 104 · function

```
bool FMVVMBlueprintViewModelContext::CanRename() const
```

AST · строки 104–107

```
106 Возвращает bCanRename && !bUseAsInterface
```

<a id="sym-695790"></a>

## FMVVMBlueprintViewModelContext::CreateDefaultResolver

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMBlueprintViewModelContext.h, строка 110 · prototype

```
UE_API TObjectPtr<UMVVMViewModelContextResolver> FMVVMBlueprintViewModelContext::CreateDefaultResolver(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694945)

<a id="sym-695791"></a>

## UMVVMDeveloperProjectSettings::UMVVMDeveloperProjectSettings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 74 · prototype

```
UE_API UMVVMDeveloperProjectSettings::UMVVMDeveloperProjectSettings()
```

[Разбор связанной реализации](symbols-0695.md#sym-694965)

<a id="sym-695792"></a>

## UMVVMDeveloperProjectSettings::GetCategoryName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 76 · prototype

```
UE_API FName UMVVMDeveloperProjectSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694966)

<a id="sym-695793"></a>

## UMVVMDeveloperProjectSettings::GetSectionText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 77 · prototype

```
UE_API FText UMVVMDeveloperProjectSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694967)

<a id="sym-695794"></a>

## UMVVMDeveloperProjectSettings::PostEditChangeChainProperty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 79 · prototype

```
UE_API void UMVVMDeveloperProjectSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0695.md#sym-694968)

<a id="sym-695795"></a>

## UMVVMDeveloperProjectSettings::PropertyHasFiltering

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 82 · prototype

```
UE_API bool UMVVMDeveloperProjectSettings::PropertyHasFiltering(const UStruct * ObjectStruct,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694969)

<a id="sym-695796"></a>

## UMVVMDeveloperProjectSettings::IsPropertyAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 83 · prototype

```
UE_API bool UMVVMDeveloperProjectSettings::IsPropertyAllowed(const UBlueprint * Context,const UStruct * ObjectStruct,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694971)

<a id="sym-695797"></a>

## UMVVMDeveloperProjectSettings::IsFunctionAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 84 · prototype

```
UE_API bool UMVVMDeveloperProjectSettings::IsFunctionAllowed(const UBlueprint * Context,const UClass * ObjectClass,const UFunction * Function) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694972)

<a id="sym-695798"></a>

## UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 85 · prototype

```
UE_API bool UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed(const UBlueprint * Context,const UFunction * Function) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694974)

<a id="sym-695799"></a>

## UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 86 · prototype

```
UE_API bool UMVVMDeveloperProjectSettings::IsConversionFunctionAllowed(const UBlueprint * Context,const TSubclassOf<UK2Node> Function) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694975)

<a id="sym-695800"></a>

## UMVVMDeveloperProjectSettings::IsExecutionModeAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 88 · function

```
bool UMVVMDeveloperProjectSettings::IsExecutionModeAllowed(EMVVMExecutionMode ExecutionMode) const
```

Возвращает результат AllowedExecutionMode.Contains с аргументами ExecutionMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает AllowedExecutionMode.Contains(ExecutionMode)
```

<a id="sym-695801"></a>

## UMVVMDeveloperProjectSettings::IsContextCreationTypeAllowed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 93 · function

```
bool UMVVMDeveloperProjectSettings::IsContextCreationTypeAllowed(EMVVMBlueprintViewModelContextCreationType ContextCreationType) const
```

Возвращает результат AllowedContextCreationType.Contains с аргументами ContextCreationType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает AllowedContextCreationType.Contains(ContextCreationType)
```

<a id="sym-695802"></a>

## UMVVMDeveloperProjectSettings::GetConversionFunctionFilter

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 98 · function

```
EMVVMDeveloperConversionFunctionFilterType UMVVMDeveloperProjectSettings::GetConversionFunctionFilter() const
```

AST · строки 98–101

```
100 Возвращает ConversionFunctionFilter
```

<a id="sym-695803"></a>

## UMVVMDeveloperProjectSettings::GetAllowedConversionFunctionClasses

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 103 · prototype

```
UE_API TArray<const UClass * > UMVVMDeveloperProjectSettings::GetAllowedConversionFunctionClasses() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694976)

<a id="sym-695804"></a>

## UMVVMDeveloperProjectSettings::GetDeniedConversionFunctionClasses

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 104 · prototype

```
UE_API TArray<const UClass * > UMVVMDeveloperProjectSettings::GetDeniedConversionFunctionClasses() const
```

[Разбор связанной реализации](symbols-0695.md#sym-694977)

<a id="sym-695805"></a>

## UMVVMDeveloperProjectSettings::IsExtensionSupportedForPanelClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 106 · prototype

```
UE_API bool UMVVMDeveloperProjectSettings::IsExtensionSupportedForPanelClass(TSubclassOf<UPanelWidget> ClassToSupport) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694978)

<a id="sym-695806"></a>

## UMVVMDeveloperProjectSettings::IsExtensionSupportedForListViewBaseClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 107 · prototype

```
UE_API bool UMVVMDeveloperProjectSettings::IsExtensionSupportedForListViewBaseClass(TSubclassOf<UListViewBase> ClassToSupport) const
```

[Разбор связанной реализации](symbols-0695.md#sym-694979)

<a id="sym-695807"></a>

## UMVVMDeveloperProjectSettings::GetGeneratedFunctionPermissions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMDeveloperProjectSettings.h, строка 110 · function

```
FPathPermissionList & UMVVMDeveloperProjectSettings::GetGeneratedFunctionPermissions()
```

Границы Ctags · строки 110–110

```
110 Возвращает GeneratedFunctionPermissions
```

<a id="sym-695808"></a>

## FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 32 · prototype

```
FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695809"></a>

## FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 34 · prototype

```
FMVVMBlueprintFieldPath::FMVVMBlueprintFieldPath(const UBlueprint * InContext,UE::MVVM::FMVVMConstFieldVariant InField)
```

[Разбор связанной реализации](symbols-0696.md#sym-695011)

<a id="sym-695810"></a>

## FMVVMBlueprintFieldPath::GetRawFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 40 · prototype

```
FName FMVVMBlueprintFieldPath::GetRawFieldName() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695013)

Комментарий исходника

```
Get the binding name. It won't resolve the field.
That should only be used while compiling the skeletal class.
```

<a id="sym-695811"></a>

## FMVVMBlueprintFieldPath::GetFieldName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 43 · prototype

```
FName FMVVMBlueprintFieldPath::GetFieldName(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695014)

Комментарий исходника

```
Get the binding name, resolves reference deprecation / redirectors / etc before returning
```

<a id="sym-695812"></a>

## FMVVMBlueprintFieldPath::GetField

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 46 · prototype

```
UE::MVVM::FMVVMConstFieldVariant FMVVMBlueprintFieldPath::GetField(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695015)

<a id="sym-695813"></a>

## FMVVMBlueprintFieldPath::IsFieldLocalScope

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 48 · function

```
bool FMVVMBlueprintFieldPath::IsFieldLocalScope() const
```

Возвращает результат BindingReference.IsLocalScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает BindingReference.IsLocalScope()
```

<a id="sym-695814"></a>

## FMVVMBlueprintFieldPath::IsFieldSelfContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 53 · function

```
bool FMVVMBlueprintFieldPath::IsFieldSelfContext() const
```

Возвращает результат BindingReference.IsSelfContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает BindingReference.IsSelfContext()
```

<a id="sym-695815"></a>

## FMVVMBlueprintFieldPath::GetParentClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 58 · prototype

```
UClass * FMVVMBlueprintFieldPath::GetParentClass(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695019)

<a id="sym-695816"></a>

## FMVVMBlueprintFieldPath::GetBindingKind

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 60 · function

```
EBindingKind FMVVMBlueprintFieldPath::GetBindingKind() const
```

AST · строки 60–63

```
62 Возвращает BindingKind
```

<a id="sym-695817"></a>

## FMVVMBlueprintFieldPath::SetDeprecatedBindingReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 67 · prototype

```
void FMVVMBlueprintFieldPath::SetDeprecatedBindingReference(const FMemberReference & InBindingReference,EBindingKind InBindingKind)
```

[Разбор связанной реализации](symbols-0696.md#sym-695020)

<a id="sym-695818"></a>

## FMVVMBlueprintFieldPath::SetDeprecatedSelfReference

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 69 · prototype

```
void FMVVMBlueprintFieldPath::SetDeprecatedSelfReference(const UBlueprint * Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695021)

<a id="sym-695819"></a>

## FMVVMBlueprintFieldPath::SetMemberName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 71 · function

```
void FMVVMBlueprintFieldPath::SetMemberName(FName NewName)
```

Передаёт управление BindingReference.SetMemberName с аргументами NewName. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает BindingReference.SetMemberName(NewName)
```

<a id="sym-695820"></a>

## FMVVMBlueprintFieldPath::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 78 · function

```
bool FMVVMBlueprintFieldPath::operator ==(const FMVVMBlueprintFieldPath & Other) const
```

AST · строки 78–82

```
80 Возвращает BindingReference.IsSameReference(Other.BindingReference) && BindingKind == Other.BindingKind
```

<a id="sym-695821"></a>

## FMVVMBlueprintFieldPath::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 83 · function

```
bool FMVVMBlueprintFieldPath::operator !=(const FMVVMBlueprintFieldPath & Other) const
```

AST · строки 83–86

```
85 Возвращает !operator==(Other)
```

<a id="sym-695822"></a>

## FMVVMBlueprintFieldPath::GetFieldInternal

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 89 · prototype

```
UE::MVVM::FMVVMConstFieldVariant FMVVMBlueprintFieldPath::GetFieldInternal(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695016)

<a id="sym-695823"></a>

## FMVVMBlueprintPropertyPath::HasPaths

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 144 · function

```
bool FMVVMBlueprintPropertyPath::HasPaths() const
```

AST · строки 144–147

```
146 Возвращает Paths.Num() > 0
```

<a id="sym-695824"></a>

## FMVVMBlueprintPropertyPath::GetFieldPaths

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 149 · function

```
const TArrayView<const FMVVMBlueprintFieldPath> FMVVMBlueprintPropertyPath::GetFieldPaths() const
```

AST · строки 149–152

```
151 Возвращает Paths
```

<a id="sym-695825"></a>

## FMVVMBlueprintPropertyPath::GetFieldNames

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 158 · prototype

```
TArray<FName> FMVVMBlueprintPropertyPath::GetFieldNames(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695023)

Комментарий исходника

```
Get the binding names. Resolves reference deprecation / redirectors.
Returns Field.SubProperty.SubProperty from ViewModel.Field.SubProperty.SubProperty
```

<a id="sym-695826"></a>

## FMVVMBlueprintPropertyPath::GetFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 164 · prototype

```
TArray<UE::MVVM::FMVVMConstFieldVariant> FMVVMBlueprintPropertyPath::GetFields(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695024)

Комментарий исходника

```
Get the binding fields. Resolves reference deprecation / redirectors.
Returns Field.SubProperty.SubProperty from ViewModel.Field.SubProperty.SubProperty
```

<a id="sym-695827"></a>

## FMVVMBlueprintPropertyPath::GetCompleteFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 170 · prototype

```
TArray<UE::MVVM::FMVVMConstFieldVariant> FMVVMBlueprintPropertyPath::GetCompleteFields(const UBlueprint * SelfContext,bool bIsForDisplay=false) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695025)

Комментарий исходника

```
Get the binding fields. Resolves reference deprecation / redirectors.
Returns Viewmodel.Field.SubProperty.SubProperty from ViewModel.Field.SubProperty.SubProperty
```

<a id="sym-695828"></a>

## FMVVMBlueprintPropertyPath::GetPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 176 · prototype

```
FString FMVVMBlueprintPropertyPath::GetPropertyPath(const UClass * SelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695027)

Комментарий исходника

```
Get the full path without the first property name.
Returns Field.SubProperty.SubProperty from ViewModel.Field.SubProeprty.SubProperty
```

<a id="sym-695829"></a>

## FMVVMBlueprintPropertyPath::HasFieldInLocalScope

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 178 · prototype

```
bool FMVVMBlueprintPropertyPath::HasFieldInLocalScope() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695028)

<a id="sym-695830"></a>

## FMVVMBlueprintPropertyPath::PropertyPathContains

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 180 · function

```
bool FMVVMBlueprintPropertyPath::PropertyPathContains(const UClass * InSelfContext,UE::MVVM::FMVVMConstFieldVariant Field) const
```

AST · строки 180–183

```
182 Возвращает Paths.ContainsByPredicate([InSelfContext, Field](const FMVVMBlueprintFieldPath& FieldPath) { return FieldPath.GetField(InSelfContext) == Field; })
```

<a id="sym-695831"></a>

## FMVVMBlueprintPropertyPath::PropertyPathContains::__anon4b93e4880102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 182 · function

```
FMVVMBlueprintPropertyPath::PropertyPathContains::__anon4b93e4880102(const FMVVMBlueprintFieldPath& FieldPath)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [InSelfContext, Field]
182 Возвращает FieldPath.GetField(InSelfContext) == Field
```

<a id="sym-695832"></a>

## FMVVMBlueprintPropertyPath::SetPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 185 · function

```
void FMVVMBlueprintPropertyPath::SetPropertyPath(const UBlueprint * InContext,UE::MVVM::FMVVMConstFieldVariant InField)
```

AST · строки 185–189

```
187 Вызывает ResetPropertyPath()
188 Вызывает AppendPropertyPath(InContext, InField)
```

<a id="sym-695833"></a>

## FMVVMBlueprintPropertyPath::AppendPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 191 · function

```
void FMVVMBlueprintPropertyPath::AppendPropertyPath(const UBlueprint * InContext,UE::MVVM::FMVVMConstFieldVariant InField)
```

AST · строки 191–197

```
193 Если (!InField.IsEmpty() && !InField.GetName().IsNone())
195   Вызывает Paths.Emplace(InContext, InField)
```

<a id="sym-695834"></a>

## FMVVMBlueprintPropertyPath::ResetPropertyPath

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 199 · function

```
void FMVVMBlueprintPropertyPath::ResetPropertyPath()
```

Передаёт управление Paths.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает Paths.Reset()
```

<a id="sym-695835"></a>

## FMVVMBlueprintPropertyPath::ResetSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 204 · function

```
void FMVVMBlueprintPropertyPath::ResetSource()
```

AST · строки 204–210

```
206 Записывает в Source значение EMVVMBlueprintFieldPathSource::None
207 Записывает в ContextId значение FGuid()
208 Записывает в WidgetName значение FName()
209 Записывает в bDeprecatedSource значение true
```

<a id="sym-695836"></a>

## FMVVMBlueprintPropertyPath::GetSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 212 · function

```
EMVVMBlueprintFieldPathSource FMVVMBlueprintPropertyPath::GetSource(const UBlueprint * InContext) const
```

AST · строки 212–219

```
214 Если (!bDeprecatedSource)
216   Вызывает const_cast<FMVVMBlueprintPropertyPath*>(this)->DeprecationUpdateSource(InContext)
218 Возвращает Source
```

<a id="sym-695837"></a>

## FMVVMBlueprintPropertyPath::IsFromWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 222 · function

```
bool FMVVMBlueprintPropertyPath::IsFromWidget() const
```

AST · строки 222–225

```
224 Возвращает !WidgetName.IsNone()
```

<a id="sym-695838"></a>

## FMVVMBlueprintPropertyPath::IsFromViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 228 · function

```
bool FMVVMBlueprintPropertyPath::IsFromViewModel() const
```

Возвращает результат ContextId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает ContextId.IsValid()
```

<a id="sym-695839"></a>

## FMVVMBlueprintPropertyPath::GetViewModelId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 233 · function

```
FGuid FMVVMBlueprintPropertyPath::GetViewModelId() const
```

AST · строки 233–236

```
235 Возвращает ContextId
```

<a id="sym-695840"></a>

## FMVVMBlueprintPropertyPath::SetViewModelId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 238 · function

```
void FMVVMBlueprintPropertyPath::SetViewModelId(FGuid InViewModelId)
```

AST · строки 238–243

```
240 Вызывает ResetSource()
241 Записывает в ContextId значение InViewModelId
242 Записывает в Source значение EMVVMBlueprintFieldPathSource::ViewModel
```

<a id="sym-695841"></a>

## FMVVMBlueprintPropertyPath::GetWidgetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 245 · function

```
FName FMVVMBlueprintPropertyPath::GetWidgetName() const
```

AST · строки 245–248

```
247 Возвращает WidgetName
```

<a id="sym-695842"></a>

## FMVVMBlueprintPropertyPath::SetWidgetName

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 250 · function

```
void FMVVMBlueprintPropertyPath::SetWidgetName(FName InWidgetName)
```

AST · строки 250–255

```
252 Вызывает ResetSource()
253 Записывает в WidgetName значение InWidgetName
254 Записывает в Source значение EMVVMBlueprintFieldPathSource::Widget
```

<a id="sym-695843"></a>

## FMVVMBlueprintPropertyPath::SetSelfContext

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 257 · function

```
void FMVVMBlueprintPropertyPath::SetSelfContext()
```

AST · строки 257–261

```
259 Вызывает ResetSource()
260 Записывает в Source значение EMVVMBlueprintFieldPathSource::SelfContext
```

<a id="sym-695844"></a>

## FMVVMBlueprintPropertyPath::SetIsComponent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 263 · function

```
void FMVVMBlueprintPropertyPath::SetIsComponent(bool InIsComponent)
```

Выполняет присваивание bIsComponent из InIsComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в bIsComponent значение InIsComponent
```

<a id="sym-695845"></a>

## FMVVMBlueprintPropertyPath::IsComponent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 268 · function

```
bool FMVVMBlueprintPropertyPath::IsComponent() const
```

AST · строки 268–271

```
270 Возвращает bIsComponent
```

<a id="sym-695846"></a>

## FMVVMBlueprintPropertyPath::OnFieldRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 277 · prototype

```
bool FMVVMBlueprintPropertyPath::OnFieldRenamed(const UBlueprint * InContext,UClass * FieldClass,FName OldObjectName,FName NewObjectName)
```

[Разбор связанной реализации](symbols-0696.md#sym-695036)

Комментарий исходника

```
Handle when a field that is part of the path is renamed
Returns true if the renamed field was part of the path
```

<a id="sym-695847"></a>

## FMVVMBlueprintPropertyPath::IsValid

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 279 · function

```
bool FMVVMBlueprintPropertyPath::IsValid() const
```

AST · строки 279–284

```
281 Объявляет — bool bHasValidSource = bDeprecatedSource && Source != EMVVMBlueprintFieldPathSource::None;
282 Объявляет — bool bHasValidDeprecatedSource = !bDeprecatedSource && (!WidgetName.IsNone() || ContextId.IsValid());
283 Возвращает bHasValidSource || bHasValidDeprecatedSource
```

<a id="sym-695848"></a>

## FMVVMBlueprintPropertyPath::IsEmpty

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 287 · function

```
bool FMVVMBlueprintPropertyPath::IsEmpty() const
```

AST · строки 287–290

```
289 Возвращает !IsValid()
```

<a id="sym-695849"></a>

## FMVVMBlueprintPropertyPath::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 292 · function

```
bool FMVVMBlueprintPropertyPath::operator ==(const FMVVMBlueprintPropertyPath & Other) const
```

AST · строки 292–299

```
294 Возвращает WidgetName == Other.WidgetName && ContextId == Other.ContextId && Source == Other.Source && Paths == Other.Paths && bIsComponent == Other.bIsComponent
```

<a id="sym-695850"></a>

## FMVVMBlueprintPropertyPath::operator !=

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 301 · function

```
bool FMVVMBlueprintPropertyPath::operator !=(const FMVVMBlueprintPropertyPath & Other) const
```

AST · строки 301–304

```
303 Возвращает !operator==(Other)
```

<a id="sym-695851"></a>

## FMVVMBlueprintPropertyPath::PostSerialize

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 306 · function

```
void FMVVMBlueprintPropertyPath::PostSerialize(const FArchive & Ar)
```

AST · строки 306–316

```
308 Если (Ar.IsLoading())
310   Если (!BindingReference_DEPRECATED.GetMemberName().IsNone())
312     Вызывает Paths.AddDefaulted_GetRef().SetDeprecatedBindingReference(BindingReference_DEPRECATED, BindingKind_DEPRECATED)
313     Записывает в BindingReference_DEPRECATED значение FMemberReference()
```

<a id="sym-695852"></a>

## FMVVMBlueprintPropertyPath::ToText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 319 · prototype

```
FText FMVVMBlueprintPropertyPath::ToText(const UWidgetBlueprint * Blueprint,bool bUseDisplayName) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695037)

<a id="sym-695853"></a>

## FMVVMBlueprintPropertyPath::ToString

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 320 · prototype

```
FString FMVVMBlueprintPropertyPath::ToString(const UWidgetBlueprint * Blueprint,bool bUseDisplayName,bool bIncludeMetaData) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695039)

<a id="sym-695854"></a>

## FMVVMBlueprintPropertyPath::DeprecationUpdateSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 323 · prototype

```
void FMVVMBlueprintPropertyPath::DeprecationUpdateSource(const UBlueprint * InContext)
```

[Разбор связанной реализации](symbols-0696.md#sym-695040)

<a id="sym-695855"></a>

## FMVVMBlueprintPropertyPath::GetComponentFields

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMPropertyPath.h, строка 324 · prototype

```
TArray<UE::MVVM::FMVVMConstFieldVariant> FMVVMBlueprintPropertyPath::GetComponentFields(const UClass * InSelfContext) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695026)

<a id="sym-695856"></a>

## UE::MVVM::FMVVMDiffCustomObjectProvider::~FMVVMDiffCustomObjectProvider

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 19 · prototype

```
UE::MVVM::FMVVMDiffCustomObjectProvider::~FMVVMDiffCustomObjectProvider()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695857"></a>

## UE::MVVM::FMVVMDiffCustomObjectProvider::CreateObjectDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 20 · function

```
TSharedPtr<IDiffCustomObject> UE::MVVM::FMVVMDiffCustomObjectProvider::CreateObjectDiff(const UWidgetBlueprint * NewBlueprint,const UWidgetBlueprint * OldBlueprint)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-695858"></a>

## UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyBindingDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 21 · function

```
TSharedPtr<IDiffCustomProperty> UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyBindingDiff(FGuid NewBinding,FGuid OldBinding)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–21

```
21 Возвращает nullptr
```

<a id="sym-695859"></a>

## UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyConditionDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 22 · function

```
TSharedPtr<IDiffCustomProperty> UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyConditionDiff(const UMVVMBlueprintViewCondition * NewCondition,const UMVVMBlueprintViewCondition * OldCondition)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 22–22

```
22 Возвращает nullptr
```

<a id="sym-695860"></a>

## UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyEventDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 23 · function

```
TSharedPtr<IDiffCustomProperty> UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyEventDiff(const UMVVMBlueprintViewEvent * NewEvent,const UMVVMBlueprintViewEvent * OldEvent)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-695861"></a>

## UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyParameterDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 24 · function

```
TSharedPtr<IDiffCustomProperty> UE::MVVM::FMVVMDiffCustomObjectProvider::CreatePropertyParameterDiff(const FMVVMBlueprintPinId & NewParameter,const FMVVMBlueprintPinId & OldParameter)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-695862"></a>

## UE::MVVM::FMVVMWidgetBlueprintDiff::FindDiffs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 29 · prototype

```
void UE::MVVM::FMVVMWidgetBlueprintDiff::FindDiffs(const UWidgetBlueprint * NewBlueprint,const UWidgetBlueprint * OldBlueprint,FDiffResults & Results)
```

[Разбор связанной реализации](symbols-0696.md#sym-695263)

<a id="sym-695863"></a>

## UE::MVVM::FMVVMWidgetBlueprintDiff::RegisterCustomDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 30 · prototype

```
void UE::MVVM::FMVVMWidgetBlueprintDiff::RegisterCustomDiff(TSharedPtr<FMVVMDiffCustomObjectProvider> DiffCustomObject)
```

[Разбор связанной реализации](symbols-0696.md#sym-695264)

<a id="sym-695864"></a>

## UE::MVVM::FMVVMWidgetBlueprintDiff::UnregisterCustomDiff

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintDiff.h, строка 31 · prototype

```
void UE::MVVM::FMVVMWidgetBlueprintDiff::UnregisterCustomDiff()
```

[Разбор связанной реализации](symbols-0696.md#sym-695265)

<a id="sym-695865"></a>

## FMVVMExtensionItem::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 41 · function

```
bool FMVVMExtensionItem::operator ==(const FMVVMExtensionItem & OtherExt) const
```

AST · строки 41–46

```
43 Возвращает OtherExt.WidgetName == WidgetName && OtherExt.ExtensionObj == ExtensionObj && OtherExt.ViewmodelId == ViewmodelId
```

<a id="sym-695866"></a>

## UMVVMWidgetBlueprintExtension_View::CreateBlueprintViewInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 58 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::CreateBlueprintViewInstance()
```

[Разбор связанной реализации](symbols-0696.md#sym-695266)

<a id="sym-695867"></a>

## UMVVMWidgetBlueprintExtension_View::DestroyBlueprintViewInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 59 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::DestroyBlueprintViewInstance()
```

[Разбор связанной реализации](symbols-0696.md#sym-695267)

<a id="sym-695868"></a>

## UMVVMWidgetBlueprintExtension_View::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 61 · function

```
UMVVMBlueprintView * UMVVMWidgetBlueprintExtension_View::GetBlueprintView()
```

AST · строки 61–64

```
63 Возвращает BlueprintView
```

<a id="sym-695869"></a>

## UMVVMWidgetBlueprintExtension_View::GetBlueprintView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 66 · function

```
const UMVVMBlueprintView * UMVVMWidgetBlueprintExtension_View::GetBlueprintView() const
```

AST · строки 66–69

```
68 Возвращает BlueprintView
```

<a id="sym-695870"></a>

## UMVVMWidgetBlueprintExtension_View::OnBlueprintViewChangedDelegate

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 71 · function

```
FSimpleMulticastDelegate & UMVVMWidgetBlueprintExtension_View::OnBlueprintViewChangedDelegate()
```

Границы Ctags · строки 71–74

```
73 Возвращает BlueprintViewChangedDelegate
```

<a id="sym-695871"></a>

## UMVVMWidgetBlueprintExtension_View::GetGeneratedFunctions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 76 · function

```
const TArrayView<const FName> UMVVMWidgetBlueprintExtension_View::GetGeneratedFunctions() const
```

AST · строки 76–79

```
78 Возвращает GeneratedFunctions
```

<a id="sym-695872"></a>

## UMVVMWidgetBlueprintExtension_View::PostLoad

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 83 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::PostLoad()
```

[Разбор связанной реализации](symbols-0696.md#sym-695268)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-695873"></a>

## UMVVMWidgetBlueprintExtension_View::PostInitProperties

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 85 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::PostInitProperties()
```

[Разбор связанной реализации](symbols-0696.md#sym-695292)

<a id="sym-695874"></a>

## UMVVMWidgetBlueprintExtension_View::HandlePreloadObjectsForCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 90 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

[Разбор связанной реализации](symbols-0696.md#sym-695278)

Комментарий исходника

```
~ Begin UWidgetBlueprintExtension interface
```

<a id="sym-695875"></a>

## UMVVMWidgetBlueprintExtension_View::HandleBeginCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 91 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandleBeginCompilation(FWidgetBlueprintCompilerContext & InCreationContext)
```

[Разбор связанной реализации](symbols-0696.md#sym-695279)

<a id="sym-695876"></a>

## UMVVMWidgetBlueprintExtension_View::HandleCleanAndSanitizeClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 92 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandleCleanAndSanitizeClass(UWidgetBlueprintGeneratedClass * ClassToClean,UObject * OldCDO)
```

[Разбор связанной реализации](symbols-0696.md#sym-695281)

<a id="sym-695877"></a>

## UMVVMWidgetBlueprintExtension_View::HandlePopulateGeneratedVariables

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 93 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandlePopulateGeneratedVariables(const FWidgetBlueprintCompilerContext::FPopulateGeneratedVariablesContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695282)

<a id="sym-695878"></a>

## UMVVMWidgetBlueprintExtension_View::HandleCreateClassVariablesFromBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 94 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandleCreateClassVariablesFromBlueprint(const FWidgetBlueprintCompilerContext::FCreateVariableContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695283)

<a id="sym-695879"></a>

## UMVVMWidgetBlueprintExtension_View::HandleCreateFunctionList

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 95 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandleCreateFunctionList(const FWidgetBlueprintCompilerContext::FCreateFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0696.md#sym-695284)

<a id="sym-695880"></a>

## UMVVMWidgetBlueprintExtension_View::HandleFinishCompilingClass

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 96 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandleFinishCompilingClass(UWidgetBlueprintGeneratedClass * Class)
```

[Разбор связанной реализации](symbols-0696.md#sym-695285)

<a id="sym-695881"></a>

## UMVVMWidgetBlueprintExtension_View::HandleEndCompilation

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 97 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::HandleEndCompilation()
```

[Разбор связанной реализации](symbols-0696.md#sym-695280)

<a id="sym-695882"></a>

## UMVVMWidgetBlueprintExtension_View::HandleGatherSearchData

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 98 · prototype

```
UE_API FSearchData UMVVMWidgetBlueprintExtension_View::HandleGatherSearchData(const UBlueprint * OwningBlueprint) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695286)

<a id="sym-695883"></a>

## UMVVMWidgetBlueprintExtension_View::FindDiffs

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 101 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::FindDiffs(const UWidgetBlueprint * OwningBlueprint,const UWidgetBlueprint * OtherBlueprint,FDiffResults & Results) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695287)

<a id="sym-695884"></a>

## UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 102 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::GatherWidgetMemberReferences(FName WidgetVariableName,const UClass * WidgetClass,TSet<FName> & OutReferencedProperties,TSet<FName> & OutReferencedFunctions) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695288)

<a id="sym-695885"></a>

## UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 106 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::VerifyWidgetExtensions()
```

[Разбор связанной реализации](symbols-0696.md#sym-695273)

<a id="sym-695886"></a>

## UMVVMWidgetBlueprintExtension_View::OnFieldRenamed

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 107 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::OnFieldRenamed(UClass * FieldOwnerClass,FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0696.md#sym-695276)

<a id="sym-695887"></a>

## UMVVMWidgetBlueprintExtension_View::RenameWidgetExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 108 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::RenameWidgetExtensions(FName OldWidgetName,FName NewWidgetName)
```

[Разбор связанной реализации](symbols-0696.md#sym-695277)

<a id="sym-695888"></a>

## UMVVMWidgetBlueprintExtension_View::CreateBlueprintWidgetExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 109 · prototype

```
UE_API UMVVMBlueprintViewExtension * UMVVMWidgetBlueprintExtension_View::CreateBlueprintWidgetExtension(TSubclassOf<UMVVMBlueprintViewExtension> ExtensionClass,FName WidgetName)
```

[Разбор связанной реализации](symbols-0696.md#sym-695269)

<a id="sym-695889"></a>

## UMVVMWidgetBlueprintExtension_View::RemoveBlueprintWidgetExtension

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 110 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::RemoveBlueprintWidgetExtension(UMVVMBlueprintViewExtension * ExtensionToRemove,FName WidgetName)
```

[Разбор связанной реализации](symbols-0696.md#sym-695270)

<a id="sym-695890"></a>

## UMVVMWidgetBlueprintExtension_View::GetBlueprintExtensionsForWidget

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 111 · prototype

```
UE_API TArray<UMVVMBlueprintViewExtension * > UMVVMWidgetBlueprintExtension_View::GetBlueprintExtensionsForWidget(FName WidgetName) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695271)

<a id="sym-695891"></a>

## UMVVMWidgetBlueprintExtension_View::GetAllBlueprintExtensions

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 112 · prototype

```
UE_API TArray<UMVVMBlueprintViewExtension * > UMVVMWidgetBlueprintExtension_View::GetAllBlueprintExtensions() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695272)

<a id="sym-695892"></a>

## UMVVMWidgetBlueprintExtension_View::SetFilterSettings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 114 · prototype

```
UE_API void UMVVMWidgetBlueprintExtension_View::SetFilterSettings(FMVVMViewBindingFilterSettings InFilterSettings)
```

[Разбор связанной реализации](symbols-0696.md#sym-695291)

<a id="sym-695893"></a>

## UMVVMWidgetBlueprintExtension_View::GetFilterSettings

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/Public/MVVMWidgetBlueprintExtension_View.h, строка 115 · function

```
FMVVMViewBindingFilterSettings UMVVMWidgetBlueprintExtension_View::GetFilterSettings() const
```

AST · строки 115–118

```
117 Возвращает FilterSettings
```

<a id="sym-695894"></a>

## UE::MVVM::Private::CreateSourceInstanceEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 24 · function

```
FMVVMViewSourceDebugEntry UE::MVVM::Private::CreateSourceInstanceEntry(const UMVVMView * View,const FMVVMView_Source & ViewSource)
```

AST · строки 24–32

```
26 Объявляет — FMVVMViewSourceDebugEntry Result;
27 Записывает в Result.SourceInstanceName значение View->GetViewClass()->GetSource(ViewSource.ClassKey).GetName()
28 Записывает в Result.SourceAsset значение ViewSource.Source ? FAssetData(ViewSource.Source->GetClass()) : FAssetData()
29 Записывает в Result.ViewModelDebugId значение FGuid::NewGuid()
30 Записывает в Result.LiveSource значение ViewSource.Source
31 Возвращает Result
```

<a id="sym-695895"></a>

## UE::MVVM::Private::CreateViewBindingDebugEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 34 · function

```
FMVVMViewBindingDebugEntry UE::MVVM::Private::CreateViewBindingDebugEntry(const UMVVMViewClass * ViewClass,const FMVVMViewClass_Binding & Binding,int32 Index)
```

AST · строки 34–60

```
36 Объявляет — FMVVMViewBindingDebugEntry Result;
37 Ветка препроцессора — #if WITH_EDITOR
38   Записывает в Result.BlueprintViewBindingId значение Binding.GetEditorId()
40 Если (ViewClass->GetBindingLibrary().IsLoaded())
42   Если (Binding.GetBinding().GetSourceFieldPath().IsValid())
44     Объявляет — TValueOrError<FString, FString> SourceFieldPathValue = ViewClass->GetBindingLibrary().FieldPathToString(Binding.GetBinding().GetSourceFieldPath(), false);
45     Записывает в Result.SourceFieldPath значение SourceFieldPathValue.HasValue() ? SourceFieldPathValue.StealValue() : SourceFieldPathValue.StealError()
47   Если (Binding.GetBinding().GetDestinationFieldPath().IsValid())
49     Объявляет — TValueOrError<FString, FString> DestinationFieldPathValue = ViewClass->GetBindingLibrary().FieldPathToString(Binding.GetBinding().GetDestinationFieldPath(), false);
50     Записывает в Result.DestinationFieldPath значение DestinationFieldPathValue.HasValue() ? DestinationFieldPathValue.StealValue() : DestinationFieldPathValue.StealError()
52   Если (Binding.GetBinding().GetConversionFunctionFieldPath().IsValid())
54     Объявляет — TValueOrError<FString, FString> ConversionFieldPathValue = ViewClass->GetBindingLibrary().FieldPathToString(Binding.GetBinding().GetConversionFunctionFieldPath(), false);
55     Записывает в Result.ConversionFunctionFieldPath значение ConversionFieldPathValue.HasValue() ? ConversionFieldPathValue.StealValue() : ConversionFieldPathValue.StealError()
58 Записывает в Result.CompiledBindingIndex значение Index
59 Возвращает Result
```

<a id="sym-695896"></a>

## UE::MVVM::Private::CreateViewModelFieldBoundDebugEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 62 · function

```
FMVVMViewModelFieldBoundDebugEntry UE::MVVM::Private::CreateViewModelFieldBoundDebugEntry(const UE::FieldNotification::FFieldMulticastDelegate::FDelegateView & DelegateView)
```

AST · строки 62–72

```
64 Объявляет — FMVVMViewModelFieldBoundDebugEntry Result;
65 Записывает в Result.KeyObjectName значение DelegateView.KeyObject ? DelegateView.KeyObject->GetFName() : FName()
66 Записывает в Result.KeyFieldId значение FFieldNotificationId(DelegateView.KeyField.GetName())
67 Записывает в Result.BindingFunctionName значение DelegateView.BindingFunctionName
68 Записывает в Result.BindingObjectPathName значение DelegateView.BindingObject ? DelegateView.BindingObject->GetPathName() : FString()
69 Записывает в Result.LiveInstanceKeyObject значение DelegateView.KeyObject
70 Записывает в Result.LiveInstanceBindingObject значение DelegateView.BindingObject
71 Возвращает Result
```

<a id="sym-695897"></a>

## UE::MVVM::FDebugSnapshot::FindView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 76 · function

```
TSharedPtr<FMVVMViewDebugEntry> UE::MVVM::FDebugSnapshot::FindView(FGuid Id) const
```

AST · строки 76–80

```
78 Объявляет — const TSharedPtr<FMVVMViewDebugEntry>* Result = Views.FindByPredicate([Id](const TSharedPtr<FMVVMViewDebugEntry>& Other){ return Other->ViewInstanceDebugId == Id; });
79 Возвращает Result ? *Result : TSharedPtr<FMVVMViewDebugEntry>()
```

<a id="sym-695898"></a>

## UE::MVVM::FDebugSnapshot::FindView::__anonf1164f540102

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 78 · function

```
UE::MVVM::FDebugSnapshot::FindView::__anonf1164f540102(const TSharedPtr<FMVVMViewDebugEntry>& Other)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [Id]
78 Возвращает Other->ViewInstanceDebugId == Id
```

<a id="sym-695899"></a>

## UE::MVVM::FDebugSnapshot::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 83 · function

```
TSharedPtr<FMVVMViewModelDebugEntry> UE::MVVM::FDebugSnapshot::FindViewModel(FGuid Id) const
```

AST · строки 83–87

```
85 Объявляет — const TSharedPtr<FMVVMViewModelDebugEntry>* Result = ViewModels.FindByPredicate([Id](const TSharedPtr<FMVVMViewModelDebugEntry>& Other) { return Other->ViewModelDebugId == Id; });
86 Возвращает Result ? *Result : TSharedPtr<FMVVMViewModelDebugEntry>()
```

<a id="sym-695900"></a>

## UE::MVVM::FDebugSnapshot::FindViewModel::__anonf1164f540202

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 85 · function

```
UE::MVVM::FDebugSnapshot::FindViewModel::__anonf1164f540202(const TSharedPtr<FMVVMViewModelDebugEntry>& Other)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [Id]
85 Возвращает Other->ViewModelDebugId == Id
```

<a id="sym-695901"></a>

## UE::MVVM::FDebugSnapshot::CreateSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 90 · function

```
TSharedPtr<FDebugSnapshot> UE::MVVM::FDebugSnapshot::CreateSnapshot()
```

AST · строки 90–151

```
92 Объявляет — TSharedPtr<FDebugSnapshot> Snapshot = MakeShared<FDebugSnapshot>();
94 Цикл — for (FThreadSafeObjectIterator It(UMVVMView::StaticClass()); It; ++It)
96   Если (It->IsTemplate(RF_ClassDefaultObject))
98     Переходит к следующей итерации — continue;
101   Объявляет — UMVVMView* View = CastChecked<UMVVMView>(*It);
102   Объявляет — UUserWidget* UserWidget = View->GetOuterUUserWidget();
104   Объявляет — TSharedPtr<FMVVMViewDebugEntry> DebugEntry = MakeShared<FMVVMViewDebugEntry>();
105   Если (UserWidget)
107     Записывает в DebugEntry->UserWidgetInstanceName значение UserWidget->GetFName()
108     Объявляет — ULocalPlayer* LocalPlayer = UserWidget->GetOwningLocalPlayer();
109     Записывает в DebugEntry->LocalPlayerName значение LocalPlayer ? LocalPlayer->GetFName() : FName()
110     Объявляет — UWorld* World = UserWidget->GetWorld();
111     Записывает в DebugEntry->WorldName значение World ? World->GetFName() : FName()
112     Записывает в DebugEntry->UserWidgetAsset значение FAssetData(UserWidget->GetClass())
115   Перебор — for (const FMVVMView_Source& ViewSource : View->GetSources())
117     Вызывает DebugEntry->Sources.Add(Private::CreateSourceInstanceEntry(View, ViewSource))
119   Записывает в DebugEntry->ViewClassDebugId значение Snapshot->FindOrAddViewClassEntry(View->GetViewClass())->ViewClassDebugId
120   Записывает в DebugEntry->ViewInstanceDebugId значение FGuid::NewGuid()
121   Записывает в DebugEntry->LiveView значение View
123   Вызывает Snapshot->Views.Add(DebugEntry)
126 Цикл — for (FThreadSafeObjectIterator It(UMVVMViewModelBase::StaticClass()); It; ++It)
128   Если (It->IsTemplate(RF_ClassDefaultObject))
130     Переходит к следующей итерации — continue;
133   Объявляет — UMVVMViewModelBase* ViewModel = CastChecked<UMVVMViewModelBase>(*It);
135   Объявляет — TSharedPtr<FMVVMViewModelDebugEntry> DebugEntry = MakeShared<FMVVMViewModelDebugEntry>();
136   Записывает в DebugEntry->Name значение ViewModel->GetFName()
137   Записывает в DebugEntry->PathName значение ViewModel->GetPathName()
138   Записывает в DebugEntry->ViewModelAsset значение FAssetData(ViewModel->GetClass())
139   Перебор — for (const UE::FieldNotification::FFieldMulticastDelegate::FDelegateView& DelegateView : ViewModel->GetNotificationDelegateView())
141     Вызывает DebugEntry->FieldBound.Add(Private::CreateViewModelFieldBoundDebugEntry(DelegateView))
144   Записывает в DebugEntry->ViewModelDebugId значение FGuid::NewGuid()
145   Записывает в DebugEntry->LiveViewModel значение ViewModel
147   Вызывает Snapshot->ViewModels.Add(DebugEntry)
150 Возвращает Snapshot
```

<a id="sym-695902"></a>

## UE::MVVM::FDebugSnapshot::FindOrAddViewClassEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 154 · function

```
TSharedRef<FMVVMViewClassDebugEntry> UE::MVVM::FDebugSnapshot::FindOrAddViewClassEntry(const UMVVMViewClass * ViewClass)
```

AST · строки 154–174

```
156 Объявляет — TSharedPtr<FMVVMViewClassDebugEntry>* Entry = ViewClasses.FindByPredicate([ViewClass](const TSharedPtr<FMVVMViewClassDebugEntry>& Entry) { return Entry->LiveViewClass == ViewClass; });
157 Если (Entry)
159   Возвращает Entry->ToSharedRef()
162 Объявляет — TSharedRef<FMVVMViewClassDebugEntry> NewEntry = MakeShared<FMVVMViewClassDebugEntry>();
163 Вызывает ViewClasses.Add(NewEntry)
164 Записывает в NewEntry->ViewClassDebugId значение FGuid::NewGuid()
165 Записывает в NewEntry->LiveViewClass значение ViewClass
167 Объявляет — int32 Index = 0;
168 Перебор — for (const FMVVMViewClass_Binding& Binding : ViewClass->GetBindings())
170   Вызывает NewEntry->Bindings.Add(Private::CreateViewBindingDebugEntry(ViewClass, Binding, Index))
171   Операция — ++Index
173 Возвращает NewEntry
```

<a id="sym-695903"></a>

## UE::MVVM::FDebugSnapshot::FindOrAddViewClassEntry::__anonf1164f540302

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/MVVMDebugSnapshot.cpp, строка 156 · function

```
UE::MVVM::FDebugSnapshot::FindOrAddViewClassEntry::__anonf1164f540302(const TSharedPtr<FMVVMViewClassDebugEntry>& Entry)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [ViewClass]
156 Возвращает Entry->LiveViewClass == ViewClass
```

<a id="sym-695904"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Private/ModelViewViewModelDebuggerModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ModelViewViewModelDebugger)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-695905"></a>

## UE::MVVM::FDebugItemId::FDebugItemId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugItemId.h, строка 21 · prototype

```
UE::MVVM::FDebugItemId::FDebugItemId()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-695906"></a>

## UE::MVVM::FDebugItemId::FDebugItemId

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugItemId.h, строка 22 · function

```
UE::MVVM::FDebugItemId::FDebugItemId(EType InType,FGuid InId)
```

AST · строки 22–24

```
23 Инициализирует — : Type(InType), Id(InId)
24 Пустое тело функции.
```

<a id="sym-695907"></a>

## UE::MVVM::FDebugItemId::operator ==

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugItemId.h, строка 26 · function

```
bool UE::MVVM::FDebugItemId::operator ==(const FDebugItemId & Other) const
```

AST · строки 26–29

```
28 Возвращает Other.Type == Type && Other.Id == Id
```

<a id="sym-695908"></a>

## UE::MVVM::FDebugSnapshot::GetViews

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugSnapshot.h, строка 28 · function

```
TArrayView<TSharedPtr<FMVVMViewDebugEntry>> UE::MVVM::FDebugSnapshot::GetViews()
```

AST · строки 28–31

```
30 Возвращает Views
```

<a id="sym-695909"></a>

## UE::MVVM::FDebugSnapshot::GetViewModels

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugSnapshot.h, строка 32 · function

```
TArrayView<TSharedPtr<FMVVMViewModelDebugEntry>> UE::MVVM::FDebugSnapshot::GetViewModels()
```

AST · строки 32–35

```
34 Возвращает ViewModels
```

<a id="sym-695910"></a>

## UE::MVVM::FDebugSnapshot::FindView

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugSnapshot.h, строка 37 · prototype

```
UE_API TSharedPtr<FMVVMViewDebugEntry> UE::MVVM::FDebugSnapshot::FindView(FGuid Id) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695897)

<a id="sym-695911"></a>

## UE::MVVM::FDebugSnapshot::FindViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugSnapshot.h, строка 38 · prototype

```
UE_API TSharedPtr<FMVVMViewModelDebugEntry> UE::MVVM::FDebugSnapshot::FindViewModel(FGuid Id) const
```

[Разбор связанной реализации](symbols-0696.md#sym-695899)

<a id="sym-695912"></a>

## UE::MVVM::FDebugSnapshot::CreateSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugSnapshot.h, строка 40 · prototype

```
UE_API TSharedPtr<FDebugSnapshot> UE::MVVM::FDebugSnapshot::CreateSnapshot()
```

[Разбор связанной реализации](symbols-0696.md#sym-695901)

<a id="sym-695913"></a>

## UE::MVVM::FDebugSnapshot::FindOrAddViewClassEntry

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/Public/MVVMDebugSnapshot.h, строка 43 · prototype

```
UE_API TSharedRef<FMVVMViewClassDebugEntry> UE::MVVM::FDebugSnapshot::FindOrAddViewClassEntry(const UMVVMViewClass * ViewClass)
```

[Разбор связанной реализации](symbols-0696.md#sym-695902)

<a id="sym-695914"></a>

## FMVVMDebuggerEditorModule::StartupModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/ModelViewViewModelDebuggerEditorModule.cpp, строка 26 · function

```
void FMVVMDebuggerEditorModule::StartupModule()
```

AST · строки 26–39

```
28 Вызывает UE::MVVM::FMVVMDebuggerEditorStyle::CreateInstance()
30 Объявляет — UToolMenu* ModesToolbar = UToolMenus::Get()->RegisterMenu("ModelViewViewModel.Debug.Toolbar", FName(), EMultiBoxType::ToolBar);
31 Записывает в ModesToolbar->StyleName значение "AssetEditorToolbar"
33 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( UE::MVVM::Private::MainTabName, FOnSpawnTab::CreateRaw(this, &FMVVMDebuggerEditorModule::SpawnDebugTab)) .SetDisplayName(LOCTEXT("TabTitle", "Viewmodel Debugger")) .SetIcon(FSlateIcon("MVVMDebuggerEditorStyle", "Viewmodel.TabIcon")) .SetTooltipText(LOCTEXT("TooltipText", "Opens Viewmodel Debugger.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory())
```

<a id="sym-695915"></a>

## FMVVMDebuggerEditorModule::ShutdownModule

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/ModelViewViewModelDebuggerEditorModule.cpp, строка 41 · function

```
void FMVVMDebuggerEditorModule::ShutdownModule()
```

AST · строки 41–45

```
43 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(UE::MVVM::Private::MainTabName)
44 Вызывает UE::MVVM::FMVVMDebuggerEditorStyle::DestroyInstance()
```

<a id="sym-695916"></a>

## FMVVMDebuggerEditorModule::SpawnDebugTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/ModelViewViewModelDebuggerEditorModule.cpp, строка 48 · function

```
TSharedRef<SDockTab> FMVVMDebuggerEditorModule::SpawnDebugTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 48–54

```
50 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
52 Вызывает MajorTab->SetContent(SNew(UE::MVVM::SMainDebug, MajorTab))
53 Возвращает MajorTab
```

<a id="sym-695917"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/ModelViewViewModelDebuggerEditorModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FMVVMDebuggerEditorModule,ModelViewViewModelDebuggerEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-695918"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::FMVVMDebuggerEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.cpp, строка 20 · function

```
UE::MVVM::FMVVMDebuggerEditorStyle::FMVVMDebuggerEditorStyle()
```

AST · строки 20–42

```
21 Инициализирует — : FSlateStyleSet("MVVMDebuggerEditorStyle")
23 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
24 Объявляет — const FVector2D Icon14x14(14.0f, 14.0f);
25 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
26 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
27 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
28 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
29 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
31 Объявляет — TSharedPtr<IPlugin> MVVMPlugin = IPluginManager::Get().FindPlugin("ModelViewViewModel");
32 Если (ensure(MVVMPlugin))
34   Вызывает SetContentRoot(MVVMPlugin->GetContentDir() / TEXT("Editor"))
37 Вызывает Set("Viewmodel.TabIcon", new IMAGE_BRUSH_SVG("Slate/ViewModel", Icon16x16))
38 Вызывает Set("Icon.TakeSnapshot", new IMAGE_BRUSH_SVG("Starship/Common/SaveThumbnail", Icon24x24))
41 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-695919"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::~FMVVMDebuggerEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.cpp, строка 45 · function

```
UE::MVVM::FMVVMDebuggerEditorStyle::~FMVVMDebuggerEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-695920"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::CreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.cpp, строка 51 · function

```
void UE::MVVM::FMVVMDebuggerEditorStyle::CreateInstance()
```

Передаёт управление Instance.Reset с аргументами new FMVVMDebuggerEditorStyle. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Instance.Reset(new FMVVMDebuggerEditorStyle)
```

<a id="sym-695921"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::DestroyInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.cpp, строка 57 · function

```
void UE::MVVM::FMVVMDebuggerEditorStyle::DestroyInstance()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Instance.Reset()
```

<a id="sym-695922"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::CreateInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 17 · prototype

```
void UE::MVVM::FMVVMDebuggerEditorStyle::CreateInstance()
```

[Разбор связанной реализации](symbols-0696.md#sym-695920)

<a id="sym-695923"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::DestroyInstance

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 18 · prototype

```
void UE::MVVM::FMVVMDebuggerEditorStyle::DestroyInstance()
```

[Разбор связанной реализации](symbols-0696.md#sym-695921)

<a id="sym-695924"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::Get

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 20 · function

```
FMVVMDebuggerEditorStyle & UE::MVVM::FMVVMDebuggerEditorStyle::Get()
```

Границы Ctags · строки 20–24

```
22 Вызывает check(Instance)
23 Возвращает *Instance
```

<a id="sym-695925"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::FMVVMDebuggerEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 27 · prototype

```
UE::MVVM::FMVVMDebuggerEditorStyle::FMVVMDebuggerEditorStyle()
```

[Разбор связанной реализации](symbols-0696.md#sym-695918)

<a id="sym-695926"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::FMVVMDebuggerEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 28 · prototype

```
UE::MVVM::FMVVMDebuggerEditorStyle::FMVVMDebuggerEditorStyle(const FMVVMDebuggerEditorStyle &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-695927"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::operator =

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 29 · prototype

```
FMVVMDebuggerEditorStyle & UE::MVVM::FMVVMDebuggerEditorStyle::operator =(const FMVVMDebuggerEditorStyle &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-695928"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::~FMVVMDebuggerEditorStyle

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 30 · prototype

```
UE::MVVM::FMVVMDebuggerEditorStyle::~FMVVMDebuggerEditorStyle()
```

[Разбор связанной реализации](symbols-0696.md#sym-695919)

<a id="sym-695929"></a>

## UE::MVVM::FMVVMDebuggerEditorStyle::FCustomDeleter::operator ()

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Styling/MVVMDebuggerEditorStyle.h, строка 33 · function

```
void UE::MVVM::FMVVMDebuggerEditorStyle::FCustomDeleter::operator ()(FMVVMDebuggerEditorStyle * Ptr) const
```

AST · строки 33–36

```
35 Операция — delete Ptr
```

<a id="sym-695930"></a>

## UE::MVVM::SDetailsTab::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.cpp, строка 17 · function

```
void UE::MVVM::SDetailsTab::Construct(const FArguments & InArgs)
```

AST · строки 17–57

```
19 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Объявляет — FDetailsViewArgs DetailsViewArgs;
22 Записывает в DetailsViewArgs.bAllowSearch значение true
23 Записывает в DetailsViewArgs.bShowOptions значение true
24 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
25 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение true
26 Записывает в DetailsViewArgs.bShowObjectLabel значение false
27 Записывает в DetailsViewArgs.bHideSelectionTip значение true
30 Если (InArgs._UseStructDetailView)
32   Объявляет — FStructureDetailsViewArgs StructureViewArgs;
34   Записывает в StructureViewArgs.bShowObjects значение true
35   Записывает в StructureViewArgs.bShowAssets значение true
36   Записывает в StructureViewArgs.bShowClasses значение true
37   Записывает в StructureViewArgs.bShowInterfaces значение true
40   Объявляет — TSharedRef<IStructureDetailsView> PropertyView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, TSharedPtr<FStructOnScope>());
41   Записывает в StructDetailView значение PropertyView
42   Операция — ChildSlot [ PropertyView->GetWidget().ToSharedRef() ]
47 Иначе
49   Объявляет — TSharedRef<IDetailsView> PropertyView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
50   Записывает в DetailView значение PropertyView
52   Операция — ChildSlot [ PropertyView ]
```

<a id="sym-695931"></a>

## UE::MVVM::SDetailsTab::SetObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.cpp, строка 59 · function

```
void UE::MVVM::SDetailsTab::SetObjects(const TArray<UObject * > & InObjects)
```

AST · строки 59–65

```
61 Если (DetailView)
63   Вызывает DetailView->SetObjects(InObjects)
```

<a id="sym-695932"></a>

## UE::MVVM::SDetailsTab::SetStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.cpp, строка 67 · function

```
void UE::MVVM::SDetailsTab::SetStruct(TSharedPtr<FStructOnScope> InStructData)
```

AST · строки 67–73

```
69 Если (StructDetailView)
71   Вызывает StructDetailView->SetStructureData(InStructData)
```

<a id="sym-695933"></a>

## UE::MVVM::SDetailsTab::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.h, строка 17 · function

```
UE::MVVM::SDetailsTab::SLATE_BEGIN_ARGS(SDetailsTab)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-695934"></a>

## UE::MVVM::SDetailsTab::SLATE_ARGUMENT_DEFAULT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.h, строка 18 · prototype

```
UE::MVVM::SDetailsTab::SLATE_ARGUMENT_DEFAULT(bool,UseStructDetailView)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-695935"></a>

## UE::MVVM::SDetailsTab::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.h, строка 22 · prototype

```
void UE::MVVM::SDetailsTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0696.md#sym-695930)

<a id="sym-695936"></a>

## UE::MVVM::SDetailsTab::SetObjects

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.h, строка 23 · prototype

```
void UE::MVVM::SDetailsTab::SetObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0696.md#sym-695931)

<a id="sym-695937"></a>

## UE::MVVM::SDetailsTab::SetStruct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SDetailsTab.h, строка 24 · prototype

```
void UE::MVVM::SDetailsTab::SetStruct(TSharedPtr<FStructOnScope> InStructData)
```

[Разбор связанной реализации](symbols-0696.md#sym-695932)

<a id="sym-695938"></a>

## UE::MVVM::SMainDebug::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 42 · function

```
void UE::MVVM::SMainDebug::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & InParentTab)
```

AST · строки 42–88

```
46 Объявляет — FToolMenuContext MenuContext;
47 Вызывает BuildToolMenu()
49 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
50 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SMainDebug::HandlePullDownWindowMenu), "Window" )
57 Объявляет — const TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
59 Объявляет — TSharedRef<SWidget> DockingArea = CreateDockingArea(InParentTab);
60 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
62 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenuWidget ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) .AutoHeight() [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) [ UToolMenus::Get()->GenerateWidget("ModelViewViewModel.Debug.Toolbar", MenuContext) ] ] + SVerticalBox::Slot() .Padding(4.0f, 2.f, 4.f, 2.f) .FillHeight(1.0f) [ DockingArea ] ]
```

<a id="sym-695939"></a>

## UE::MVVM::SMainDebug::HandlePullDownWindowMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 91 · function

```
void UE::MVVM::SMainDebug::HandlePullDownWindowMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 91–99

```
93 Если (!TabManager.IsValid())
95   Завершает вызов без значения
98 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-695940"></a>

## UE::MVVM::SMainDebug::BuildToolMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 102 · function

```
void UE::MVVM::SMainDebug::BuildToolMenu()
```

AST · строки 102–154

```
104 Объявляет — UToolMenu* ModesToolbar = UToolMenus::Get()->ExtendMenu("ModelViewViewModel.Debug.Toolbar");
105 Вызывает check(ModesToolbar)
108 Объявляет — FToolMenuSection& Section = ModesToolbar->AddSection("Snapshot");
110 Объявляет — FToolMenuEntry TakeSnapshotButtonEntry = FToolMenuEntry::InitToolBarButton( "TakeSnapshot", FUIAction( FExecuteAction::CreateSP(this, &SMainDebug::HandleTakeSnapshot) ), LOCTEXT("TakesnapshotLabel", "Take snapshot"), LOCTEXT("TakesnapshotTooltip", "Take snapshot"), FSlateIcon("MVVMDebuggerEditorStyle", "Viewmodel.TabIcon") );
119 Вызывает Section.AddEntry(TakeSnapshotButtonEntry)
121 Объявляет — FToolMenuEntry ConfigureSnapshotMenuEntry = FToolMenuEntry::InitComboButton( "ConfigureSnapshot", FUIAction(), FOnGetContent::CreateSP(this, &SMainDebug::HandleSnapshotMenuContent), LOCTEXT("ConfigureSnapshotLabel", "Configure snapshot"), LOCTEXT("ConfigureSnapshotTooltip", "Configure snapshot"), FSlateIcon(), true //bInSimpleComboBox );
130 Записывает в ConfigureSnapshotMenuEntry.StyleNameOverride значение "CalloutToolbar"
131 Вызывает Section.AddEntry(ConfigureSnapshotMenuEntry)
```

<a id="sym-695941"></a>

## UE::MVVM::SMainDebug::HandleSnapshotMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 157 · function

```
TSharedRef<SWidget> UE::MVVM::SMainDebug::HandleSnapshotMenuContent()
```

AST · строки 157–174

```
159 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
160 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
162 Вызывает MenuBuilder.BeginSection("Profile", LOCTEXT("SnapshotContextMenuSectionName", "Snapshot"))
171 Вызывает MenuBuilder.EndSection()
173 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-695942"></a>

## UE::MVVM::SMainDebug::HandleTakeSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 177 · function

```
void UE::MVVM::SMainDebug::HandleTakeSnapshot()
```

AST · строки 177–191

```
179 Записывает в CurrentSelection значение ESelection::None
180 Вызывает Selection()
182 Записывает в Snapshot значение FDebugSnapshot::CreateSnapshot()
183 Если (TSharedPtr<SViewSelection> SelectionViewPtr = ViewSelection.Pin())
185   Вызывает SelectionViewPtr->SetSnapshot(Snapshot)
187 Если (TSharedPtr<SViewModelSelection> SelectionViewModelPtr = ViewModelSelection.Pin())
189   Вызывает SelectionViewModelPtr->SetSnapshot(Snapshot)
```

<a id="sym-695943"></a>

## UE::MVVM::SMainDebug::HandleLoadSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 194 · function

```
void UE::MVVM::SMainDebug::HandleLoadSnapshot()
```

AST · строки 194–199

```
195 Пустое тело функции.
```

<a id="sym-695944"></a>

## UE::MVVM::SMainDebug::HandleSaveSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 202 · function

```
void UE::MVVM::SMainDebug::HandleSaveSnapshot()
```

AST · строки 202–203

```
203 Пустое тело функции.
```

<a id="sym-695945"></a>

## UE::MVVM::SMainDebug::HasValidSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 206 · function

```
bool UE::MVVM::SMainDebug::HasValidSnapshot() const
```

Возвращает результат Snapshot.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает Snapshot.IsValid()
```

<a id="sym-695946"></a>

## UE::MVVM::SMainDebug::HandleViewSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 212 · function

```
void UE::MVVM::SMainDebug::HandleViewSelectionChanged()
```

AST · строки 212–220

```
214 Записывает в CurrentSelection значение ESelection::View
215 Вызывает Selection()
216 Если (TSharedPtr<SViewModelSelection> ViewModelSelectionPtr = ViewModelSelection.Pin())
218   Вызывает ViewModelSelectionPtr->SetSelection(FGuid())
```

<a id="sym-695947"></a>

## UE::MVVM::SMainDebug::HandleViewModleSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 223 · function

```
void UE::MVVM::SMainDebug::HandleViewModleSelectionChanged()
```

AST · строки 223–231

```
225 Записывает в CurrentSelection значение ESelection::ViewModel
226 Вызывает Selection()
227 Если (TSharedPtr<SViewSelection> ViewSelectionPtr = ViewSelection.Pin())
229   Вызывает ViewSelectionPtr->SetSelection(FGuid())
```

<a id="sym-695948"></a>

## UE::MVVM::SMainDebug::Selection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 234 · function

```
void UE::MVVM::SMainDebug::Selection()
```

AST · строки 234–331

```
236 Если (Snapshot == nullptr)
238   Если (TSharedPtr<SDetailsTab> DetailViewPtr = LiveDetailView.Pin())
240     Вызывает DetailViewPtr->SetObjects(TArray<UObject*>())
242   Если (TSharedPtr<SDetailsTab> DetailViewPtr = EntryDetailView.Pin())
244     Вызывает DetailViewPtr->SetStruct(TSharedPtr<FStructOnScope>())
246   Если (TSharedPtr<SViewModelBindingDetail> ViewModelBindingDetailPtr = ViewModelBindingDetail.Pin())
248     Вызывает ViewModelBindingDetailPtr->SetViewModels(TArray<TSharedPtr<FMVVMViewModelDebugEntry>>())
251 Иначе
253   Объявляет — TArray<UObject*> SelectedObjects;
254   Объявляет — TSharedPtr<FStructOnScope> SelectedStruct;
255   Если (CurrentSelection == ESelection::View)
257     Если (TSharedPtr<SViewSelection> ViewSelectionPtr = ViewSelection.Pin())
259       Перебор — for (TSharedPtr<FMVVMViewDebugEntry>& Selection : ViewSelectionPtr->GetSelectedItems())
261         Вызывает SelectedObjects.Add(Selection->LiveView.Get())
262         Если (!SelectedStruct.IsValid())
264           Записывает в SelectedStruct значение MakeShared<FStructOnScope>(FMVVMViewDebugEntry::StaticStruct(), reinterpret_cast<uint8*>(Selection.Get()))
269   Иначе
269     Если (CurrentSelection == ESelection::ViewModel)
271       Если (TSharedPtr<SViewModelSelection> ViewModelSelectionPtr = ViewModelSelection.Pin())
273         Перебор — for (TSharedPtr<FMVVMViewModelDebugEntry>& Selection : ViewModelSelectionPtr->GetSelectedItems())
275           Вызывает SelectedObjects.Add(Selection->LiveViewModel.Get())
276           Если (!SelectedStruct.IsValid())
278             Записывает в SelectedStruct значение MakeShared<FStructOnScope>(FMVVMViewModelDebugEntry::StaticStruct(), reinterpret_cast<uint8*>(Selection.Get()))
284   Объявляет — TArray<FDebugItemId> SelectedItems;
285   Если (CurrentSelection == ESelection::View)
287     Если (TSharedPtr<SViewSelection> ViewSelectionPtr = ViewSelection.Pin())
289       Перебор — for (const TSharedPtr<FMVVMViewDebugEntry>& Selection : ViewSelectionPtr->GetSelectedItems())
291         Вызывает SelectedItems.Add(FDebugItemId(FDebugItemId::EType::View, Selection->ViewInstanceDebugId))
295   Иначе
295     Если (CurrentSelection == ESelection::ViewModel)
297       Если (TSharedPtr<SViewModelSelection> ViewModelSelectionPtr = ViewModelSelection.Pin())
299         Перебор — for (const TSharedPtr<FMVVMViewModelDebugEntry>& Selection : ViewModelSelectionPtr->GetSelectedItems())
301           Вызывает SelectedItems.Add(FDebugItemId(FDebugItemId::EType::ViewModel, Selection->ViewModelDebugId))
306   Если (TSharedPtr<SDetailsTab> DetailViewPtr = LiveDetailView.Pin())
308     Вызывает DetailViewPtr->SetObjects(SelectedObjects)
310   Если (TSharedPtr<SDetailsTab> DetailViewPtr = EntryDetailView.Pin())
312     Вызывает DetailViewPtr->SetStruct(SelectedStruct)
315   Если (TSharedPtr<SViewModelBindingDetail> ViewModelBindingDetailPtr = ViewModelBindingDetail.Pin())
317     Объявляет — TArray<TSharedPtr<FMVVMViewModelDebugEntry>> ViewModels;
318     Перебор — for (FDebugItemId DebugItem : SelectedItems)
320       Если (DebugItem.Type == FDebugItemId::EType::ViewModel)
322         Если (TSharedPtr<FMVVMViewModelDebugEntry> Found = Snapshot->FindViewModel(DebugItem.Id))
324           Вызывает ViewModels.Add(Found)
328     Вызывает ViewModelBindingDetailPtr->SetViewModels(ViewModels)
```

<a id="sym-695949"></a>

## UE::MVVM::SMainDebug::CreateDockingArea

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 334 · function

```
TSharedRef<SWidget> UE::MVVM::SMainDebug::CreateDockingArea(const TSharedRef<SDockTab> & InParentTab)
```

AST · строки 334–421

```
336 Объявляет — const FName LayoutName = TEXT("MVVMDebugger_Layout_v1.0");
337 Объявляет — TSharedRef<FTabManager::FLayout> DefaultLayer = FTabManager::NewLayout(LayoutName) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->SetHideTabWell(true) ->AddTab(Private::Stack_ViewSelection, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->SetHideTabWell(true) ->AddTab(Private::Stack_ViewmodelSelection, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(Private::Stack_Binding, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->SetHideTabWell(true) ->AddTab(Private::Stack_LiveDetail, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->SetHideTabWell(true) ->AddTab(Private::Stack_EntryDetail, ETabState::OpenedTab) ) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->SetHideTabWell(true) ->AddTab(Private::Stack_Messages, ETabState::OpenedTab) ) );
401 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, DefaultLayer);
402 Объявляет — FLayoutExtender LayoutExtender;
403 Вызывает Layout->ProcessExtensions(LayoutExtender)
405 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InParentTab)
407 Вызывает TabManager->RegisterTabSpawner(Private::Stack_ViewSelection, FOnSpawnTab::CreateSP(this, &SMainDebug::SpawnViewSelectionTab)) .SetDisplayName(LOCTEXT("SelectionTab", "Selection"))
409 Вызывает TabManager->RegisterTabSpawner(Private::Stack_ViewmodelSelection, FOnSpawnTab::CreateSP(this, &SMainDebug::SpawnViewModelSelectionTab)) .SetDisplayName(LOCTEXT("SelectionTab", "Selection"))
411 Вызывает TabManager->RegisterTabSpawner(Private::Stack_Binding, FOnSpawnTab::CreateSP(this, &SMainDebug::SpawnBindingTab)) .SetDisplayName(LOCTEXT("BindingTab", "Bindings"))
413 Вызывает TabManager->RegisterTabSpawner(Private::Stack_LiveDetail, FOnSpawnTab::CreateSP(this, &SMainDebug::SpawnLiveDetailTab)) .SetDisplayName(LOCTEXT("LiveDetailTab", "Live Object Details"))
415 Вызывает TabManager->RegisterTabSpawner(Private::Stack_EntryDetail, FOnSpawnTab::CreateSP(this, &SMainDebug::SpawnEntryDetailTab)) .SetDisplayName(LOCTEXT("EntryDetailTab", "Entry Details"))
417 Вызывает TabManager->RegisterTabSpawner(Private::Stack_Messages, FOnSpawnTab::CreateSP(this, &SMainDebug::SpawnMessagesTab)) .SetDisplayName(LOCTEXT("MessageLogTab", "Messages Log"))
420 Возвращает TabManager->RestoreFrom(Layout, nullptr).ToSharedRef()
```

<a id="sym-695950"></a>

## UE::MVVM::SMainDebug::SpawnViewSelectionTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 424 · function

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnViewSelectionTab(const FSpawnTabArgs & Args)
```

AST · строки 424–435

```
426 Объявляет — TSharedRef<SViewSelection> LocalSelectionView = SNew(SViewSelection) .OnSelectionChanged(this, &SMainDebug::HandleViewSelectionChanged);
428 Записывает в ViewSelection значение LocalSelectionView
429 Вызывает LocalSelectionView->SetSnapshot(Snapshot)
430 Возвращает SNew(SDockTab) .Label(LOCTEXT("ViewTab", "View")) [ LocalSelectionView ]
```

<a id="sym-695951"></a>

## UE::MVVM::SMainDebug::SpawnViewModelSelectionTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 437 · function

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnViewModelSelectionTab(const FSpawnTabArgs & Args)
```

AST · строки 437–448

```
439 Объявляет — TSharedRef<SViewModelSelection> LocalSelectionView = SNew(SViewModelSelection) .OnSelectionChanged(this, &SMainDebug::HandleViewModleSelectionChanged);
441 Записывает в ViewModelSelection значение LocalSelectionView
442 Вызывает LocalSelectionView->SetSnapshot(Snapshot)
443 Возвращает SNew(SDockTab) .Label(LOCTEXT("ViewmodelTab", "Viewmodel")) [ LocalSelectionView ]
```

<a id="sym-695952"></a>

## UE::MVVM::SMainDebug::SpawnBindingTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 451 · function

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnBindingTab(const FSpawnTabArgs & Args)
```

AST · строки 451–458

```
453 Возвращает SNew(SDockTab) .Label(LOCTEXT("BindingTab", "Bindings")) [ SAssignNew(ViewModelBindingDetail, SViewModelBindingDetail) ]
```

<a id="sym-695953"></a>

## UE::MVVM::SMainDebug::SpawnLiveDetailTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 461 · function

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnLiveDetailTab(const FSpawnTabArgs & Args)
```

AST · строки 461–469

```
463 Возвращает SNew(SDockTab) .Label(LOCTEXT("LiveDetailTab", "Live Object Details")) [ SAssignNew(LiveDetailView, SDetailsTab) .UseStructDetailView(false) ]
```

<a id="sym-695954"></a>

## UE::MVVM::SMainDebug::SpawnEntryDetailTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 472 · function

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnEntryDetailTab(const FSpawnTabArgs & Args)
```

AST · строки 472–480

```
474 Возвращает SNew(SDockTab) .Label(LOCTEXT("EntryDetailTab", "Entry Details")) [ SAssignNew(EntryDetailView, SDetailsTab) .UseStructDetailView(true) ]
```

<a id="sym-695955"></a>

## UE::MVVM::SMainDebug::SpawnMessagesTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.cpp, строка 483 · function

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnMessagesTab(const FSpawnTabArgs & Args)
```

AST · строки 483–491

```
485 Возвращает SNew(SDockTab) .Label(LOCTEXT("MessageLogTab", "Messages Log")) .ShouldAutosize(true) [ SAssignNew(MessageLog, SMessagesLog) ]
```

<a id="sym-695956"></a>

## UE::MVVM::SMainDebug::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 28 · function

```
UE::MVVM::SMainDebug::SLATE_BEGIN_ARGS(SMainDebug)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-695957"></a>

## UE::MVVM::SMainDebug::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 32 · prototype

```
void UE::MVVM::SMainDebug::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & InParentTab)
```

[Разбор связанной реализации](symbols-0696.md#sym-695938)

<a id="sym-695958"></a>

## UE::MVVM::SMainDebug::BuildToolMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 35 · prototype

```
void UE::MVVM::SMainDebug::BuildToolMenu()
```

[Разбор связанной реализации](symbols-0696.md#sym-695940)

<a id="sym-695959"></a>

## UE::MVVM::SMainDebug::HandlePullDownWindowMenu

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 36 · prototype

```
void UE::MVVM::SMainDebug::HandlePullDownWindowMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0696.md#sym-695939)

<a id="sym-695960"></a>

## UE::MVVM::SMainDebug::HandleSnapshotMenuContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::MVVM::SMainDebug::HandleSnapshotMenuContent()
```

[Разбор связанной реализации](symbols-0696.md#sym-695941)

<a id="sym-695961"></a>

## UE::MVVM::SMainDebug::HandleTakeSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 39 · prototype

```
void UE::MVVM::SMainDebug::HandleTakeSnapshot()
```

[Разбор связанной реализации](symbols-0696.md#sym-695942)

<a id="sym-695962"></a>

## UE::MVVM::SMainDebug::HandleLoadSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 40 · prototype

```
void UE::MVVM::SMainDebug::HandleLoadSnapshot()
```

[Разбор связанной реализации](symbols-0696.md#sym-695943)

<a id="sym-695963"></a>

## UE::MVVM::SMainDebug::HandleSaveSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 41 · prototype

```
void UE::MVVM::SMainDebug::HandleSaveSnapshot()
```

[Разбор связанной реализации](symbols-0696.md#sym-695944)

<a id="sym-695964"></a>

## UE::MVVM::SMainDebug::HasValidSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 42 · prototype

```
bool UE::MVVM::SMainDebug::HasValidSnapshot() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695945)

<a id="sym-695965"></a>

## UE::MVVM::SMainDebug::HandleViewSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 44 · prototype

```
void UE::MVVM::SMainDebug::HandleViewSelectionChanged()
```

[Разбор связанной реализации](symbols-0696.md#sym-695946)

<a id="sym-695966"></a>

## UE::MVVM::SMainDebug::HandleViewModleSelectionChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 45 · prototype

```
void UE::MVVM::SMainDebug::HandleViewModleSelectionChanged()
```

[Разбор связанной реализации](symbols-0696.md#sym-695947)

<a id="sym-695967"></a>

## UE::MVVM::SMainDebug::Selection

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 46 · prototype

```
void UE::MVVM::SMainDebug::Selection()
```

[Разбор связанной реализации](symbols-0696.md#sym-695948)

<a id="sym-695968"></a>

## UE::MVVM::SMainDebug::CreateDockingArea

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::MVVM::SMainDebug::CreateDockingArea(const TSharedRef<SDockTab> & InParentTab)
```

[Разбор связанной реализации](symbols-0696.md#sym-695949)

<a id="sym-695969"></a>

## UE::MVVM::SMainDebug::SpawnViewSelectionTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 49 · prototype

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnViewSelectionTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0696.md#sym-695950)

<a id="sym-695970"></a>

## UE::MVVM::SMainDebug::SpawnViewModelSelectionTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 50 · prototype

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnViewModelSelectionTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0696.md#sym-695951)

<a id="sym-695971"></a>

## UE::MVVM::SMainDebug::SpawnBindingTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 51 · prototype

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnBindingTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0696.md#sym-695952)

<a id="sym-695972"></a>

## UE::MVVM::SMainDebug::SpawnLiveDetailTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 52 · prototype

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnLiveDetailTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0696.md#sym-695953)

<a id="sym-695973"></a>

## UE::MVVM::SMainDebug::SpawnEntryDetailTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 53 · prototype

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnEntryDetailTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0696.md#sym-695954)

<a id="sym-695974"></a>

## UE::MVVM::SMainDebug::SpawnMessagesTab

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMainDebugTab.h, строка 54 · prototype

```
TSharedRef<SDockTab> UE::MVVM::SMainDebug::SpawnMessagesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0696.md#sym-695955)

<a id="sym-695975"></a>

## UE::MVVM::SMessagesLog::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMessagesLog.cpp, строка 19 · function

```
void UE::MVVM::SMessagesLog::Construct(const FArguments & InArgs)
```

AST · строки 19–52

```
21 Объявляет — const FName LogName = UE::MVVM::FMessageLog::LogName;
22 Объявляет — TSharedPtr<IMessageLogListing> MessageLogListing;
24 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
25 Если (MessageLogModule.IsRegisteredLogListing(LogName))
27   Записывает в MessageLogListing значение MessageLogModule.GetLogListing(LogName)
29 Объявляет — TSharedRef<class SWidget> MessageLogListingWidget = MessageLogListing.IsValid() ? MessageLogModule.CreateLogListingWidget(MessageLogListing.ToSharedRef()) : SNullWidget::NullWidget;
31 Операция — ChildSlot [ //SNew(SOverlay) //+SOverlay::Slot() //[ MessageLogListingWidget //] //+SOverlay::Slot() //.HAlign(HAlign_Left) //.VAlign(VAlign_Bottom) //[ // SNew(SHorizontalBox) // +SHorizontalBox::Slot() // .AutoWidth() // .Padding(10, 4, 4, 10) // [ // SNew(STextBlock) // .Text(this, &SMessagesLog::GetMessageCountText) // ] //] ]
```

<a id="sym-695976"></a>

## UE::MVVM::SMessagesLog::GetMessageCountText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMessagesLog.cpp, строка 54 · function

```
FText UE::MVVM::SMessagesLog::GetMessageCountText() const
```

AST · строки 54–61

```
56 Объявляет — int32 ErrorCount = 0;
57 Объявляет — int32 WarningCount = 0;
58 Объявляет — int32 InfoCount = 0;
60 Возвращает FText::Format(LOCTEXT("MessageCountText", "{0} Error(s)  {1} Warning(s)"), FText::AsNumber(ErrorCount), FText::AsNumber(WarningCount))
```

<a id="sym-695977"></a>

## UE::MVVM::SMessagesLog::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMessagesLog.h, строка 14 · function

```
UE::MVVM::SMessagesLog::SLATE_BEGIN_ARGS(SMessagesLog)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-695978"></a>

## UE::MVVM::SMessagesLog::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMessagesLog.h, строка 18 · prototype

```
void UE::MVVM::SMessagesLog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0696.md#sym-695975)

<a id="sym-695979"></a>

## UE::MVVM::SMessagesLog::GetMessageCountText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SMessagesLog.h, строка 21 · prototype

```
FText UE::MVVM::SMessagesLog::GetMessageCountText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695976)

<a id="sym-695980"></a>

## UE::MVVM::Private::SSelectionBase::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.cpp, строка 21 · function

```
void UE::MVVM::Private::SSelectionBase::Construct(const FArguments & InArgs)
```

AST · строки 21–157

```
49 Объявляет — TSharedRef<SHorizontalBox> Toolbar = SNew(SHorizontalBox) //+SHorizontalBox::Slot().VAlign(VAlign_Center) //.Padding(0.0f, 0.0f, 2.0f, 0.0f) //.AutoWidth() //[ // SSceneOutlinerFilterBar::MakeAddFilterButton(FilterBar.ToSharedRef()) //] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SFilterSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search (pressing enter selects the results)")) .OnTextChanged(this, &SSelectionBase::HandleFilterTextChanged) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") // Use the tool bar item style for this button .OnGetMenuContent(this, &SSelectionBase::GetViewButtonContent) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ];
98 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 4.0f) [ Toolbar ];
114 Операция — VerticalBox->AddSlot() .FillHeight(1.0) [ SNew(SOverlay) //+ SOverlay::Slot() //.HAlign(HAlign_Center) //[ // SNew(STextBlock) // .Visibility(this, &SSceneOutliner::GetEmptyLabelVisibility) // .Text(LOCTEXT("EmptyLabel", "Empty")) // .ColorAndOpacity(FLinearColor(0.4f, 1.0f, 0.4f)) //] + SOverlay::Slot() [ SNew(SBorder).BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) ] + SOverlay::Slot() [ BuildListImpl() ] ]
153 Операция — ChildSlot [ VerticalBox ]
```

<a id="sym-695981"></a>

## UE::MVVM::Private::SSelectionBase::SetSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.cpp, строка 160 · function

```
void UE::MVVM::Private::SSelectionBase::SetSnapshot(const TSharedPtr<FDebugSnapshot> InSnapshot)
```

AST · строки 160–164

```
162 Записывает в Snapshot значение InSnapshot
163 Вызывает UpdateSource()
```

<a id="sym-695982"></a>

## UE::MVVM::Private::SSelectionBase::HandleFilterTextChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.cpp, строка 167 · function

```
void UE::MVVM::Private::SSelectionBase::HandleFilterTextChanged(const FText & InFilterText)
```

AST · строки 167–180

```
174 Объявляет — FText ErrorText = FilterTextChangedImpl(InFilterText);
175 Если (SearchBox)
177   Вызывает SearchBox->SetError(ErrorText)
179 Вызывает UpdateSource()
```

<a id="sym-695983"></a>

## UE::MVVM::Private::SSelectionBase::GetViewButtonContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.cpp, строка 183 · function

```
TSharedRef<SWidget> UE::MVVM::Private::SSelectionBase::GetViewButtonContent() const
```

AST · строки 183–232

```
186 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
231 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-695984"></a>

## UE::MVVM::Private::SSelectionBase::GetFilterStatusText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.cpp, строка 235 · function

```
FText UE::MVVM::Private::SSelectionBase::GetFilterStatusText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает FText::GetEmpty()
```

<a id="sym-695985"></a>

## UE::MVVM::Private::SSelectionBase::GetFilterStatusTextColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.cpp, строка 241 · function

```
FSlateColor UE::MVVM::Private::SSelectionBase::GetFilterStatusTextColor() const
```

Возвращает результат FSlateColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FSlateColor()
```

<a id="sym-695986"></a>

## UE::MVVM::Private::SSelectionBase::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 27 · function

```
UE::MVVM::Private::SSelectionBase::SLATE_BEGIN_ARGS(SSelectionBase)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-695987"></a>

## UE::MVVM::Private::SSelectionBase::SLATE_EVENT

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 28 · prototype

```
UE::MVVM::Private::SSelectionBase::SLATE_EVENT(FSimpleDelegate,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-695988"></a>

## UE::MVVM::Private::SSelectionBase::SetSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 33 · prototype

```
void UE::MVVM::Private::SSelectionBase::SetSnapshot(const TSharedPtr<FDebugSnapshot> Snapshot)
```

[Разбор связанной реализации](symbols-0696.md#sym-695981)

<a id="sym-695989"></a>

## UE::MVVM::Private::SSelectionBase::GetSnapshot

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 34 · function

```
TSharedPtr<FDebugSnapshot> UE::MVVM::Private::SSelectionBase::GetSnapshot() const
```

AST · строки 34–37

```
36 Возвращает Snapshot
```

<a id="sym-695990"></a>

## UE::MVVM::Private::SSelectionBase::UpdateSource

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 46 · prototype

```
void UE::MVVM::Private::SSelectionBase::UpdateSource()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695991"></a>

## UE::MVVM::Private::SSelectionBase::BuildListImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 47 · prototype

```
TSharedRef<STableViewBase> UE::MVVM::Private::SSelectionBase::BuildListImpl()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695992"></a>

## UE::MVVM::Private::SSelectionBase::FilterTextChangedImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 48 · prototype

```
FText UE::MVVM::Private::SSelectionBase::FilterTextChangedImpl(const FText & InFilterText)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-695993"></a>

## UE::MVVM::Private::SSelectionBase::HandleFilterTextChanged

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 51 · prototype

```
void UE::MVVM::Private::SSelectionBase::HandleFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0696.md#sym-695982)

<a id="sym-695994"></a>

## UE::MVVM::Private::SSelectionBase::GetViewButtonContent

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 52 · prototype

```
TSharedRef<SWidget> UE::MVVM::Private::SSelectionBase::GetViewButtonContent() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695983)

<a id="sym-695995"></a>

## UE::MVVM::Private::SSelectionBase::GetFilterStatusText

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 53 · prototype

```
FText UE::MVVM::Private::SSelectionBase::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695984)

<a id="sym-695996"></a>

## UE::MVVM::Private::SSelectionBase::GetFilterStatusTextColor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 54 · prototype

```
FSlateColor UE::MVVM::Private::SSelectionBase::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-0696.md#sym-695985)

<a id="sym-695997"></a>

## UE::MVVM::SSelectionBase::SLATE_BEGIN_ARGS

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 62 · function

```
UE::MVVM::SSelectionBase::SLATE_BEGIN_ARGS(SSelectionBase)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-695998"></a>

## UE::MVVM::SSelectionBase::Construct

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 67 · function

```
void UE::MVVM::SSelectionBase::Construct(const FArguments & InArgs)
```

AST · строки 67–72

```
69 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
70 Записывает в SearchFilter значение MakeShared<FTextFilter>(FTextFilter::FItemToStringArray::CreateSP(this, &SSelectionBase::HandleGetFilterStrings))
71 Вызывает Private::SSelectionBase::Construct(Private::SSelectionBase::FArguments())
```

<a id="sym-695999"></a>

## UE::MVVM::SSelectionBase::GetSelectedItems

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 74 · function

```
TArray<ItemType> UE::MVVM::SSelectionBase::GetSelectedItems() const
```

AST · строки 74–79

```
76 Объявляет — TArray<ItemType> Result;
77 Вызывает ListView->GetSelectedItems(Result)
78 Возвращает Result
```

<a id="sym-696000"></a>

## UE::MVVM::SSelectionBase::GatherFilterStringsImpl

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/Private/Widgets/SSelectionBase.h, строка 82 · prototype

```
void UE::MVVM::SSelectionBase::GatherFilterStringsImpl(ItemType Item,TArray<FString> & OutStrings) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

