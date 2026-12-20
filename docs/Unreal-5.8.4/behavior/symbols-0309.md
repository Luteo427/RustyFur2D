# Записи 308001–309000

[По модулям](README.md) · [Предыдущий том](symbols-0308.md) · [Следующий том](symbols-0310.md)

<a id="sym-308001"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 51 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(void (void *)const,GDestroyPropertyValue,FProperty,DestroyValueInternal)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308002"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 52 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(uint32 (const void *)const,GHashPropertyValue,FProperty,GetValueTypeHashInternal)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308003"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 53 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(TArray<FName>,GFieldPathPath,FFieldPath,Path)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308004"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 54 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(TWeakObjectPtr<UStruct>,GFieldPathOwner,FFieldPath,ResolvedOwner)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308005"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 55 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FWeakObjectPtr,GDelegateObject,FScriptDelegate,Object)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308006"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 56 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FName,GDelegateFunctionName,FScriptDelegate,FunctionName)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308007"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 57 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FWeakObjectPtr,GUnicastDelegateObject,FUnicastScriptDelegate,Object)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308008"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 58 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FName,GUnicastDelegateFunctionName,FUnicastScriptDelegate,FunctionName)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308009"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 59 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FMulticastInvocationList,GMulticastDelegateInvocationList,FMulticastScriptDelegate,InvocationList)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308010"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 60 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(bool,GSparseDelegateIsBound,FSparseDelegate,bIsBound)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308011"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 63 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FMRSWRecursiveAccessDetector,GDelegateAccessDetector,FDelegateBase,AccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308012"></a>

## FDelegateAccess::FReadScope::FReadScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 68 · function

```
FDelegateAccess::FReadScope::FReadScope(const FDelegateBase & In)
```

AST · строки 68–68

```
68 Инициализирует — : FDelegateBase::FReadAccessScope(In.*GDelegateAccessDetector)
68 Пустое тело функции.
```

<a id="sym-308013"></a>

## FDelegateAccess::FWriteScope::FWriteScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 72 · function

```
FDelegateAccess::FWriteScope::FWriteScope(FDelegateBase & In)
```

AST · строки 72–72

```
72 Инициализирует — : FDelegateBase::FWriteAccessScope(In.*GDelegateAccessDetector)
72 Пустое тело функции.
```

<a id="sym-308014"></a>

## FDelegateAccess::FReadScope::FReadScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 78 · function

```
FDelegateAccess::FReadScope::FReadScope(const FDelegateBase & In)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-308015"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 84 · prototype

```
DEFINE_LOG_CATEGORY(LogPlainPropsUObject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-308016"></a>

## PlainProps::UE::WidthOfEnum

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 91 · function

```
ELeafWidth PlainProps::UE::WidthOfEnum(const UEnum * Enum)
```

AST · строки 91–104

```
93 Операция — using UnderlyingType = std::underlying_type_t<UEnum::EUnderlyingType>;
94 Операция — static_assert(static_cast<UnderlyingType>(UEnum::EUnderlyingType::int8) == 0);
95 Операция — static_assert(static_cast<UnderlyingType>(UEnum::EUnderlyingType::int64) == 3);
96 Операция — static_assert(static_cast<UnderlyingType>(UEnum::EUnderlyingType::uint8) == 4);
97 Операция — static_assert(static_cast<UnderlyingType>(UEnum::EUnderlyingType::uint64) == 7);
99 Объявляет — using enum ELeafWidth;
100 Объявляет — static constexpr ELeafWidth Widths[8] = { B8, B16, B32, B64, B8, B16, B32, B64 };
101 Объявляет — UnderlyingType Value = static_cast<UnderlyingType>(Enum->GetUnderlyingType());
102 Вызывает check(0 <= Value && Value < 8)
103 Возвращает Widths[Value]
```

<a id="sym-308017"></a>

## PlainProps::UE::IsSigned

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 106 · function

```
bool PlainProps::UE::IsSigned(const UEnum * Enum)
```

AST · строки 106–109

```
108 Возвращает Enum->GetUnderlyingType() < UEnum::EUnderlyingType::uint8
```

<a id="sym-308018"></a>

## PlainProps::UE::NewDefaultStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 119 · function

```
FDefaultStruct * PlainProps::UE::NewDefaultStruct(UScriptStruct::ICppStructOps & Ops)
```

AST · строки 119–131

```
121 Вызывает check(Ops.GetAlignment() <= 16)
122 Объявляет — uint32 Size = sizeof(FDefaultStruct) + Ops.GetSize();
123 Объявляет — FDefaultStruct Header = {Ops};
124 Объявляет — FDefaultStruct* Out = new (FMemory::MallocZeroed(Size)) FDefaultStruct(Header);
125 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
126 Операция — ThreadContext.IsInConstructor++
127 Вызывает Ops.Construct(Out->Instance)
128 Операция — ThreadContext.IsInConstructor--
129 Вызывает check(ThreadContext.IsInConstructor >= 0)
130 Возвращает Out
```

<a id="sym-308019"></a>

## PlainProps::UE::DeleteDefaultStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 133 · function

```
void PlainProps::UE::DeleteDefaultStruct(uint8 * Instance)
```

AST · строки 133–141

```
135 Объявляет — FDefaultStruct* Struct = reinterpret_cast<FDefaultStruct*>(Instance - offsetof(FDefaultStruct, Instance));
136 Если (Struct->Ops.HasDestructor())
138   Вызывает Struct->Ops.Destruct(Instance)
140 Вызывает FMemory::Free(Struct)
```

<a id="sym-308020"></a>

## PlainProps::UE::MakeStaticInstance

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 144 · function

```
FDefaultInstance PlainProps::UE::MakeStaticInstance(const void * Static)
```

AST · строки 144–144

```
144 Возвращает { reinterpret_cast<uint64>(Static) | DefaultInstanceStaticMask }
```

<a id="sym-308021"></a>

## PlainProps::UE::MakeDefaultInstance

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 145 · function

```
FDefaultInstance PlainProps::UE::MakeDefaultInstance(FDefaultStruct * Default)
```

AST · строки 145–145

```
145 Возвращает { reinterpret_cast<uint64>(Default->Instance) }
```

<a id="sym-308022"></a>

## PlainProps::UE::GetInstance

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 146 · function

```
uint8 * PlainProps::UE::GetInstance(FDefaultInstance Instance)
```

AST · строки 146–146

```
146 Возвращает reinterpret_cast<uint8*>(Instance.Ptr & ~DefaultInstanceStaticMask)
```

<a id="sym-308023"></a>

## PlainProps::UE::DeleteInstance

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 147 · function

```
void PlainProps::UE::DeleteInstance(FDefaultInstance Instance)
```

AST · строки 147–153

```
149 Если (!(Instance.Ptr & DefaultInstanceStaticMask))
151   Вызывает DeleteDefaultStruct(reinterpret_cast<uint8*>(Instance.Ptr))
```

<a id="sym-308024"></a>

## PlainProps::UE::ReserveZeroes

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 155 · function

```
void PlainProps::UE::ReserveZeroes(FMutableMemoryView & Zeroes,SIZE_T Size,uint32 Alignment)
```

AST · строки 155–164

```
157 Обновляет Size операцией += с FMath::Max<int32>(0, Alignment - 16)
158 Записывает в Size значение Align(Size, 4096)
159 Если (Zeroes.GetSize() < Size)
161   Вызывает FMemory::Free(Zeroes.GetData())
162   Записывает в Zeroes значение FMutableMemoryView(FMemory::MallocZeroed(Size, 16), Size)
```

<a id="sym-308025"></a>

## PlainProps::UE::FDefaultStructs::~FDefaultStructs

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 166 · function

```
PlainProps::UE::FDefaultStructs::~FDefaultStructs()
```

AST · строки 166–172

```
168 Перебор — for (TPair<FBindId, FDefaultInstance> Instance : Instances)
170   Вызывает DeleteInstance(Instance.Value)
```

<a id="sym-308026"></a>

## PlainProps::UE::Flip

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 174 · function

```
bool PlainProps::UE::Flip(FBitReference Bit)
```

AST · строки 174–178

```
176 Записывает в Bit значение !Bit
177 Возвращает Bit
```

<a id="sym-308027"></a>

## PlainProps::UE::FDefaultStructs::ReserveFlags

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 180 · function

```
void PlainProps::UE::FDefaultStructs::ReserveFlags(uint32 Idx)
```

AST · строки 180–189

```
182 Если (Idx >= static_cast<uint32>(Instanced.Num()))
184   Вызывает Instanced.SetNum(FMath::RoundUpToPowerOfTwo64(Idx + 1), false)
185   Ветка препроцессора — #if DO_CHECK
186     Вызывает Bound.SetNum(Instanced.Num(), false)
```

<a id="sym-308028"></a>

## PlainProps::UE::FDefaultStructs::Bind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 191 · function

```
void PlainProps::UE::FDefaultStructs::Bind(FBindId Id,const UScriptStruct * Struct)
```

AST · строки 191–236

```
193 Объявляет — const EStructFlags Flags = Struct->StructFlags;
194 Объявляет — const SIZE_T Size = Struct->GetStructureSize();
195 Объявляет — const uint32 Alignment = Struct->GetMinAlignment();
196 Объявляет — UScriptStruct::ICppStructOps* Ops = Struct->GetCppStructOps();
198 Вызывает ReserveFlags(Id.Idx)
199 Ветка препроцессора — #if DO_CHECK
200   Вызывает checkf(Flip(Bound[Id.Idx]), TEXT("'%s' already bound"), *GUE.Debug.Print(Id))
203 Если (const UUserDefinedStruct* UserStruct = Cast<UUserDefinedStruct>(Struct))
205   Объявляет — const void* DefaultInstance = UserStruct->GetDefaultInstance();
206   Вызывает check(DefaultInstance)
207   Если (FMemory::MemIsZero(DefaultInstance, Size))
209     Вызывает ReserveZeroes(Zeroes, Size, Alignment)
211   Иначе
213     Записывает в Instanced[Id.Idx] значение true
214     Вызывает Instances.Emplace(Id, MakeStaticInstance(DefaultInstance))
217 Иначе
217   Если (!!(Flags & STRUCT_ZeroConstructor) || Ops == nullptr)
219     Вызывает ReserveZeroes(Zeroes, Size, Alignment)
221   Иначе
223     Вызывает check(Ops->GetSize() == Size)
224     Объявляет — FDefaultStruct* Default = NewDefaultStruct(*Ops);
225     Если (FMemory::MemIsZero(Default->Instance, Size))
227       Вызывает DeleteDefaultStruct(Default->Instance)
228       Вызывает ReserveZeroes(Zeroes, Size, Alignment)
230     Иначе
232       Записывает в Instanced[Id.Idx] значение true
233       Вызывает Instances.Add(Id, MakeDefaultInstance(Default))
```

<a id="sym-308029"></a>

## PlainProps::UE::FDefaultStructs::BindZeroes

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 238 · function

```
void PlainProps::UE::FDefaultStructs::BindZeroes(FBindId Id,SIZE_T Size,uint32 Alignment)
```

AST · строки 238–245

```
240 Вызывает ReserveFlags(Id.Idx)
241 Ветка препроцессора — #if DO_CHECK
242   Вызывает checkf(Flip(Bound[Id.Idx]), TEXT("'%s' already bound"), *GUE.Debug.Print(Id))
244 Вызывает ReserveZeroes(Zeroes, Size, Alignment)
```

<a id="sym-308030"></a>

## PlainProps::UE::FDefaultStructs::BindStatic

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 247 · function

```
void PlainProps::UE::FDefaultStructs::BindStatic(FBindId Id,const void * Struct)
```

AST · строки 247–258

```
249 Вызывает ReserveFlags(Id.Idx)
250 Ветка препроцессора — #if DO_CHECK
251   Вызывает checkf(Flip(Bound[Id.Idx]), TEXT("'%s' already bound"), *GUE.Debug.Print(Id))
253 Вызывает check(!Instanced[Id.Idx])
254 Вызывает check(GetInstance(MakeStaticInstance(Struct)) == Struct)
256 Записывает в Instanced[Id.Idx] значение true
257 Вызывает Instances.Add(Id, MakeStaticInstance(Struct))
```

<a id="sym-308031"></a>

## PlainProps::UE::FDefaultStructs::Drop

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 260 · function

```
void PlainProps::UE::FDefaultStructs::Drop(FBindId Id)
```

AST · строки 260–270

```
262 Ветка препроцессора — #if DO_CHECK
263   Вызывает checkf(!Flip(Bound[Id.Idx]), TEXT("'%s' isn't bound"), *GUE.Debug.Print(Id))
265 Если (Instanced[Id.Idx])
267   Записывает в Instanced[Id.Idx] значение false
268   Вызывает DeleteInstance(Instances.FindAndRemoveChecked(Id))
```

<a id="sym-308032"></a>

## PlainProps::UE::FDefaultStructs::Get

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 272 · function

```
const void * PlainProps::UE::FDefaultStructs::Get(FBindId Id)
```

AST · строки 272–278

```
274 Ветка препроцессора — #if DO_CHECK
275   Вызывает checkf(Bound[Id.Idx], TEXT("'%s' lack default"), *GUE.Debug.Print(Id))
277 Возвращает Instanced[Id.Idx] ? GetInstance(Instances.FindChecked(Id)) : Zeroes.GetData()
```

<a id="sym-308033"></a>

## PlainProps::UE::FCommonScopeIds::FCommonScopeIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 282 · function

```
PlainProps::UE::FCommonScopeIds::FCommonScopeIds(TIdIndexer<FSensitiveName> & Names)
```

AST · строки 282–285

```
283 Инициализирует — : CoreUObject( Names.MakeScope("/Script/CoreUObject")) , Engine( Names.MakeScope("/Script/Engine"))
285 Пустое тело функции.
```

<a id="sym-308034"></a>

## PlainProps::UE::FCommonTypenameIds::FCommonTypenameIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 287 · function

```
PlainProps::UE::FCommonTypenameIds::FCommonTypenameIds(TIdIndexer<FSensitiveName> & Names)
```

AST · строки 287–303

```
288 Инициализирует — : Optional( Names.NameType("Optional")) , Map( Names.NameType("Map")) , Set( Names.NameType("Set")) , Pair( Names.NameType("Pair")) , LeafArray( Names.NameType("LeafArray")) , TrivialArray( Names.NameType("TrivialArray")) , NonTrivialArray( Names.NameType("NonTrivialArray")) , StaticArray( Names.NameType("StaticArray")) , TrivialOptional( Names.NameType("TrivialOptional")) , IntrusiveOptional( Names.NameType("IntrusiveOptional")) , NonIntrusiveOptional( Names.NameType("NonIntrusiveOptional")) , String( Names.NameType("String")) , Utf8String( Names.NameType("Utf8String")) , AnsiString( Names.NameType("AnsiString")) , VerseString( Names.NameType("VerseString"))
303 Пустое тело функции.
```

<a id="sym-308035"></a>

## PlainProps::UE::FCommonEnumIds::FCommonEnumIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 305 · function

```
PlainProps::UE::FCommonEnumIds::FCommonEnumIds(const FCommonScopeIds & Scopes,TIdIndexer<FSensitiveName> & Names)
```

AST · строки 305–307

```
306 Инициализирует — : PixelFormat(Names.IndexEnum({Scopes.CoreUObject, Names.MakeTypename("PixelFormat")}))
307 Пустое тело функции.
```

<a id="sym-308036"></a>

## PlainProps::UE::FCommonPropertyStructIds::FCommonPropertyStructIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 309 · function

```
PlainProps::UE::FCommonPropertyStructIds::FCommonPropertyStructIds(const FCommonScopeIds & Scopes,TIdIndexer<FSensitiveName> & Names)
```

AST · строки 309–321

```
310 Инициализирует — : Property( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FProperty")})) , EnumProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FEnumProperty")})) , BoolProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FBoolProperty")})) , ByteProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FByteProperty") })) , StructProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FStructProperty")})) , ClassProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FClassProperty")})) , ObjectPropertyBase( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FObjectPropertyBase")})) , ArrayProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FArrayProperty")})) , SetProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FSetProperty")})) , MapProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FMapProperty")})) , OptionalProperty( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FOptionalProperty")}))
321 Пустое тело функции.
```

<a id="sym-308037"></a>

## PlainProps::UE::FCommonStructIds::FCommonStructIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 323 · function

```
PlainProps::UE::FCommonStructIds::FCommonStructIds(const FCommonScopeIds & Scopes,TIdIndexer<FSensitiveName> & Names)
```

AST · строки 323–348

```
324 Инициализирует — : Name( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("Name")})) , Text( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("Text")})) , Guid( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("Guid")})) , FieldPath( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("FieldPath")})) , Struct( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("Struct")})) , Class( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("Class")})) , Function( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("Function")})) , ScriptStruct( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("ScriptStruct")})) , SoftObjectPath( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("SoftObjectPath")})) , ClassPtr( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("ClassPtr")})) , ObjectPtr( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("ObjectPtr")})) , WeakObjectPtr( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("WeakObjectPtr")})) , LazyObjectPtr( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("LazyObjectPtr")})) , SoftObjectPtr( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("SoftObjectPtr")})) , ScriptInterface( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("ScriptInterface")})) , Delegate( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("Delegate")})) , MulticastDelegate( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("MulticastDelegate")})) , MulticastInlineDelegate( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("MulticastInlineDelegate")})) , MulticastSparseDelegate( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("MulticastSparseDelegate")})) , VerseFunction( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("VerseFunction")})) , DynamicallyTypedValue( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("DynamicallyTypedValue")})) , ReferencePropertyValue( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("ReferencePropertyValue")})) , PropertyBag( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("PropertyBag")})) , InstancedStruct( Names.IndexStruct({Scopes.CoreUObject, Names.MakeTypename("InstancedStruct")}))
348 Пустое тело функции.
```

<a id="sym-308038"></a>

## PlainProps::UE::FCommonMemberIds::FCommonMemberIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 350 · function

```
PlainProps::UE::FCommonMemberIds::FCommonMemberIds(TIdIndexer<FSensitiveName> & Names)
```

AST · строки 350–363

```
351 Инициализирует — : Key( Names.NameMember("Key")) , Value( Names.NameMember("Value")) , Assign( Names.NameMember("Assign")) , Remove( Names.NameMember("Remove")) , Insert( Names.NameMember("Insert")) , Modify( Names.NameMember("Modify")) , Id( Names.NameMember("Id")) , Object( Names.NameMember("Object")) , Function( Names.NameMember("Function")) , Invocations( Names.NameMember("Invocations")) , Path( Names.NameMember("Path")) , Owner( Names.NameMember("Owner"))
363 Пустое тело функции.
```

<a id="sym-308039"></a>

## PlainProps::UE::FGlobals::FGlobals

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 367 · function

```
PlainProps::UE::FGlobals::FGlobals()
```

AST · строки 367–380

```
368 Инициализирует — : Enums(FDebugIds(Names)) , Schemas(FDebugIds(Names)) , Metadatas(FDebugIds(Names)) , Customs(FDebugIds(Names)) , Scopes(Names) , EnumIds(Scopes, Names) , Structs(Scopes, Names) , Properties(Scopes, Names) , Typenames(Names) , Members(Names) , Numerals(Names) , Debug(Names)
380 Пустое тело функции.
```

<a id="sym-308040"></a>

## PlainProps::UE::FlagsToCommonBindId

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 396 · function

```
FBindId PlainProps::UE::FlagsToCommonBindId(uint64 MaskedCastFlags)
```

AST · строки 396–418

```
398 Выбор ветви — switch (MaskedCastFlags)
400   Ветка CASTCLASS_FNameProperty
400     Возвращает GUE.Structs.Name
401   Ветка CASTCLASS_FClassProperty | CASTCLASS_FObjectProperty
401     Возвращает GUE.Structs.ClassPtr
402   Ветка CASTCLASS_FObjectProperty
402     Возвращает GUE.Structs.ObjectPtr
403   Ветка CASTCLASS_FWeakObjectProperty
403     Возвращает GUE.Structs.WeakObjectPtr
404   Ветка CASTCLASS_FSoftObjectProperty
404     Возвращает GUE.Structs.SoftObjectPtr
405   Ветка CASTCLASS_FLazyObjectProperty
405     Возвращает GUE.Structs.LazyObjectPtr
406   Ветка CASTCLASS_FDelegateProperty
406     Возвращает GUE.Structs.Delegate
407   Ветка CASTCLASS_FMulticastInlineDelegateProperty
407     Возвращает GUE.Structs.MulticastInlineDelegate
408   Ветка CASTCLASS_FTextProperty
408     Возвращает GUE.Structs.Text
409   Ветка CASTCLASS_FFieldPathProperty
409     Возвращает GUE.Structs.FieldPath
410   Ветка default
410     Выходит из ближайшего цикла или switch — break;
413 Вызывает check(MaskedCastFlags)
414 Вызывает check((MaskedCastFlags & CommonStructMask) == MaskedCastFlags)
415 Вызывает checkf(FMath::CountBits64(MaskedCastFlags) == 1, TEXT("Masked CASTCLASS flags %llx match more than one common property type"), MaskedCastFlags)
416 Вызывает check(false)
417 Возвращает {}
```

<a id="sym-308041"></a>

## PlainProps::UE::HasAny

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 421 · function

```
bool PlainProps::UE::HasAny(uint64 Flags)
```

AST · строки 421–424

```
423 Возвращает (Mask & Flags) != 0
```

<a id="sym-308042"></a>

## PlainProps::UE::IndexScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 428 · function

```
FScopeId PlainProps::UE::IndexScope(const UField * Field)
```

AST · строки 428–437

```
431 Объявляет — TArray<FFlatScopeId, TInlineAllocator<64>> ReversedOuters;
432 Цикл — for (const UObject* Outer = Field->GetOuter(); Outer; Outer = Outer->GetOuter())
434   Вызывает ReversedOuters.Add(GUE.Names.NameScope(Outer->GetFName()))
436 Возвращает GUE.Names.NestReversedScopes(ReversedOuters)
```

<a id="sym-308043"></a>

## PlainProps::UE::IndexType

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 439 · function

```
FType PlainProps::UE::IndexType(const UField * Field)
```

AST · строки 439–442

```
441 Возвращает { IndexScope(Field), GUE.Names.MakeTypename(Field->GetFName()) }
```

<a id="sym-308044"></a>

## PlainProps::UE::IndexType

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 444 · function

```
FType PlainProps::UE::IndexType(const UField * Field,const char * Suffix)
```

AST · строки 444–451

```
446 Объявляет — TUtf8StringBuilder<64> Str;
447 Вызывает Field->GetFName().AppendString(Str)
448 Вызывает Str.Append(Suffix)
449 Объявляет — FTypenameId Typename = GUE.Names.MakeTypename(*Str);
450 Возвращает { IndexScope(Field), Typename }
```

<a id="sym-308045"></a>

## PlainProps::UE::IndexStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 453 · function

```
FType PlainProps::UE::IndexStruct(const UStruct * Struct)
```

Возвращает результат IndexType с аргументами Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает IndexType(Struct)
```

<a id="sym-308046"></a>

## PlainProps::UE::IndexStructMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 458 · function

```
FType PlainProps::UE::IndexStructMeta(const UStruct * Struct)
```

Возвращает результат IndexType с аргументами Struct, "_Meta". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает IndexType(Struct, "_Meta")
```

<a id="sym-308047"></a>

## PlainProps::UE::GetOccupancy

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 463 · function

```
EMemberPresence PlainProps::UE::GetOccupancy(const UStruct * Struct)
```

AST · строки 463–471

```
465 Если (Struct->HasAnyCastFlags(CASTCLASS_UScriptStruct))
467   Объявляет — EStructFlags Flags = static_cast<const UScriptStruct*>(Struct)->StructFlags;
468   Возвращает (Flags & (STRUCT_Immutable | STRUCT_Atomic)) ? EMemberPresence::RequireAll : EMemberPresence::AllowSparse
470 Возвращает EMemberPresence::AllowSparse
```

<a id="sym-308048"></a>

## PlainProps::UE::SaveNames

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 475 · function

```
FTypedRange PlainProps::UE::SaveNames(TConstArrayView<FName> Names,const FSaveContext & Ctx)
```

AST · строки 475–484

```
477 Объявляет — FBindId Id = GUE.Structs.Name;
478 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Names.Num());
479 Перебор — for (FName Name : Names)
481   Вызывает Out.AddItem(SaveStruct(&Name, Id, Ctx))
483 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-308049"></a>

## PlainProps::UE::LoadNames

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 486 · function

```
void PlainProps::UE::LoadNames(TArray<FName> & Dst,FStructRangeLoadView Src)
```

AST · строки 486–494

```
488 Вызывает Dst.SetNumUninitialized(static_cast<int32>(Src.Num()))
489 Объявляет — FName* DstIt = Dst.GetData();
490 Перебор — for (FStructLoadView Name : Src)
492   Вызывает LoadStruct(DstIt++, Name)
```

<a id="sym-308050"></a>

## PlainProps::UE::FFieldPathBinding::FFieldPathBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 496 · function

```
PlainProps::UE::FFieldPathBinding::FFieldPathBinding(TPropertySpecifier<2> & Spec)
```

AST · строки 496–501

```
497 Инициализирует — : MemberIds{GUE.Members.Path, GUE.Members.Owner}
499 Записывает в Spec.Members[0] значение DefaultRangeOf(GUE.Structs.Name)
500 Записывает в Spec.Members[1] значение GUE.Structs.WeakObjectPtr
```

<a id="sym-308051"></a>

## PlainProps::UE::FFieldPathBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 503 · function

```
void PlainProps::UE::FFieldPathBinding::Save(FMemberBuilder & Dst,const FFieldPath & Src,const FFieldPath *,const FSaveContext & Ctx) const
```

AST · строки 503–507

```
505 Вызывает Dst.AddRange(GUE.Members.Path, SaveNames(Src.*GFieldPathPath, Ctx))
506 Вызывает Dst.AddStruct(GUE.Members.Owner, GUE.Structs.WeakObjectPtr, SaveStruct(&(Src.*GFieldPathOwner), GUE.Structs.WeakObjectPtr, Ctx))
```

<a id="sym-308052"></a>

## PlainProps::UE::FFieldPathBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 509 · function

```
void PlainProps::UE::FFieldPathBinding::Load(FFieldPath & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 509–515

```
511 Объявляет — FMemberLoader Members(Src);
512 Вызывает Dst.Reset()
513 Вызывает LoadNames(Dst.*GFieldPathPath, Members.GrabRange().AsStructs())
514 Вызывает LoadStruct(&(Dst.*GFieldPathOwner), Members.GrabStruct())
```

<a id="sym-308053"></a>

## PlainProps::UE::FFieldPathBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 517 · function

```
bool PlainProps::UE::FFieldPathBinding::Diff(const FFieldPath & A,const FFieldPath & B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 517–520

```
519 Возвращает A != B
```

<a id="sym-308054"></a>

## PlainProps::UE::FDelegateBinding::FDelegateBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 524 · function

```
PlainProps::UE::FDelegateBinding::FDelegateBinding(TPropertySpecifier<2> & Out)
```

AST · строки 524–528

```
525 Инициализирует — : MemberIds{GUE.Members.Object, GUE.Members.Function}
527 Вызывает Out.SetMembers(GUE.Structs.WeakObjectPtr, GUE.Structs.Name)
```

<a id="sym-308055"></a>

## PlainProps::UE::FDelegateBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 530 · function

```
void PlainProps::UE::FDelegateBinding::Save(FMemberBuilder & Dst,const FScriptDelegate & Src,const FScriptDelegate * Default,const FSaveContext & Ctx) const
```

AST · строки 530–538

```
532 Объявляет — FDelegateAccess::FReadScope Scope(Src);
533 Если (FName Function = Src.*GDelegateFunctionName; Function != FName())
535   Вызывает Dst.AddStruct(GUE.Members.Object, GUE.Structs.WeakObjectPtr, SaveStruct(&(Src.*GDelegateObject), GUE.Structs.WeakObjectPtr, Ctx))
536   Вызывает Dst.AddStruct(GUE.Members.Function, GUE.Structs.Name, SaveStruct(&Function, GUE.Structs.Name, Ctx))
```

<a id="sym-308056"></a>

## PlainProps::UE::FDelegateBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 540 · function

```
void PlainProps::UE::FDelegateBinding::Load(FScriptDelegate & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 540–553

```
542 Объявляет — FMemberLoader Members(Src);
543 Если (Members.HasMore())
545   Объявляет — FDelegateAccess::FWriteScope Scope(Dst);
546   Вызывает LoadStruct(&(Dst.*GDelegateObject), Members.GrabStruct())
547   Вызывает LoadStruct(&(Dst.*GDelegateFunctionName), Members.GrabStruct())
549 Иначе
551   Вызывает Dst.Clear()
```

<a id="sym-308057"></a>

## PlainProps::UE::FDelegateBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 555 · function

```
bool PlainProps::UE::FDelegateBinding::Diff(const FScriptDelegate & A,const FScriptDelegate & B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 555–558

```
557 Возвращает A != B
```

<a id="sym-308058"></a>

## PlainProps::UE::SaveUnicastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 562 · function

```
void PlainProps::UE::SaveUnicastDelegate(FMemberBuilder & Dst,const FUnicastScriptDelegate & Src,const FSaveContext & Ctx)
```

AST · строки 562–566

```
564 Вызывает Dst.AddStruct(GUE.Members.Object, GUE.Structs.WeakObjectPtr, SaveStruct(&(Src.*GUnicastDelegateObject), GUE.Structs.WeakObjectPtr, Ctx))
565 Вызывает Dst.AddStruct(GUE.Members.Function, GUE.Structs.Name, SaveStruct(&(Src.*GUnicastDelegateFunctionName), GUE.Structs.Name, Ctx))
```

<a id="sym-308059"></a>

## PlainProps::UE::LoadUnicastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 568 · function

```
void PlainProps::UE::LoadUnicastDelegate(FUnicastScriptDelegate & Dst,FStructLoadView Src)
```

AST · строки 568–573

```
570 Объявляет — FMemberLoader Members(Src);
571 Вызывает LoadStruct(&(Dst.*GUnicastDelegateObject), Members.GrabStruct())
572 Вызывает LoadStruct(&(Dst.*GUnicastDelegateFunctionName), Members.GrabStruct())
```

<a id="sym-308060"></a>

## PlainProps::UE::SaveInvocations

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 575 · function

```
FTypedRange PlainProps::UE::SaveInvocations(const FMulticastInvocationList & In,const FSaveContext & Ctx)
```

AST · строки 575–607

```
577 Объявляет — FBindId ItemId = GUE.Structs.Delegate;
578 Объявляет — FMemberSchema Schema = MakeStructRangeSchema(DefaultRangeMax, ItemId);
579 Если (int32 NumTotal = In.Num())
581   Объявляет — TBitArray<> Keep;
582   Вызывает Keep.Reserve(NumTotal)
583   Перебор — for (const FUnicastScriptDelegate& Invocation : In)
585     Вызывает Keep.Add(!Invocation.IsCompactable())
588   Если (int32 NumKept = Keep.CountSetBits())
590     Объявляет — const FStructDeclaration& ItemDecl = Ctx.GetDeclaration(ItemId);
591     Объявляет — const FUnicastScriptDelegate* Src = In.GetData();
592     Объявляет — FStructRangeSaver Dst(Ctx.Scratch, static_cast<uint64>(NumKept));
593     Объявляет — FMemberBuilder Tmp;
594     Цикл — for (int32 Idx = 0; Idx < NumTotal; ++Idx)
596       Если (Keep[Idx])
598         Вызывает SaveUnicastDelegate(/* out */ Tmp, Src[Idx], Ctx)
599         Вызывает Dst.AddItem(Tmp.BuildAndReset(Ctx.Scratch, ItemDecl, GUE.Debug))
602     Возвращает Dst.Finalize(Schema)
606 Возвращает {Schema, nullptr}
```

<a id="sym-308061"></a>

## PlainProps::UE::DeclareMulticastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 609 · function

```
FStructDeclarationPtr PlainProps::UE::DeclareMulticastDelegate()
```

AST · строки 609–612

```
611 Возвращает Declare({GUE.Structs.MulticastDelegate, NoId, 0, EMemberPresence::RequireAll, {GUE.Members.Invocations}, {DefaultRangeOf(GUE.Structs.Delegate)}})
```

<a id="sym-308062"></a>

## PlainProps::UE::SaveMulticastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 614 · function

```
void PlainProps::UE::SaveMulticastDelegate(FMemberBuilder & Dst,const FMulticastScriptDelegate & Src,const FSaveContext & Ctx)
```

AST · строки 614–618

```
616 Объявляет — FDelegateAccess::FReadScope Scope(Src);
617 Вызывает Dst.AddRange(GUE.Members.Invocations, SaveInvocations(Src.*GMulticastDelegateInvocationList, Ctx))
```

<a id="sym-308063"></a>

## PlainProps::UE::SaveEmptyMulticastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 620 · function

```
void PlainProps::UE::SaveEmptyMulticastDelegate(FMemberBuilder & Dst)
```

AST · строки 620–623

```
622 Вызывает Dst.AddRange(GUE.Members.Invocations, { MakeStructRangeSchema(DefaultRangeMax, GUE.Structs.Delegate), nullptr })
```

<a id="sym-308064"></a>

## PlainProps::UE::LoadInvocations

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 625 · function

```
void PlainProps::UE::LoadInvocations(FMulticastInvocationList & Dst,FStructRangeLoadView Src)
```

AST · строки 625–632

```
627 Вызывает Dst.Reset(static_cast<int32>(Src.Num()))
628 Перебор — for (FStructLoadView Invocation : Src)
630   Вызывает LoadUnicastDelegate(Dst.AddDefaulted_GetRef(), Invocation)
```

<a id="sym-308065"></a>

## PlainProps::UE::LoadMulticastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 634 · function

```
void PlainProps::UE::LoadMulticastDelegate(FMulticastScriptDelegate & Dst,FMemberLoader & Src)
```

AST · строки 634–638

```
636 Объявляет — FDelegateAccess::FWriteScope Scope(Dst);
637 Вызывает LoadInvocations(Dst.*GMulticastDelegateInvocationList, Src.GrabRange().AsStructs())
```

<a id="sym-308066"></a>

## PlainProps::UE::DiffInvocations

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 640 · function

```
bool PlainProps::UE::DiffInvocations(TConstArrayView<FUnicastScriptDelegate> A,TConstArrayView<FUnicastScriptDelegate> B)
```

AST · строки 640–663

```
642 Если (A.Num() + B.Num() == 0)
644   Возвращает false
647 Объявляет — const FUnicastScriptDelegate* EndA = A.GetData() + A.Num();
648 Объявляет — const FUnicastScriptDelegate* EndB = B.GetData() + B.Num();
649 Цикл — for (const FUnicastScriptDelegate* ItA = A.GetData(), *ItB = B.GetData(); true; ++ItA, ++ItB)
651   Цикл — for (; ItA != EndA && ItA->IsCompactable(); ++ItA)
652   Цикл — for (; ItB != EndB && ItB->IsCompactable(); ++ItB)
654   Если (ItA == EndA || ItB == EndB)
656     Возвращает ItA != EndA || ItB != EndB
658   Иначе
658     Если (*ItA != *ItB)
660       Возвращает true
```

<a id="sym-308067"></a>

## PlainProps::UE::DiffMulticastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 665 · function

```
bool PlainProps::UE::DiffMulticastDelegate(const FMulticastScriptDelegate & A,const FMulticastScriptDelegate & B)
```

Возвращает результат DiffInvocations с аргументами A.*GMulticastDelegateInvocationList, B.*GMulticastDelegateInvocationList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает DiffInvocations(A.*GMulticastDelegateInvocationList, B.*GMulticastDelegateInvocationList)
```

<a id="sym-308068"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::FMulticastInlineDelegateBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 670 · function

```
PlainProps::UE::FMulticastInlineDelegateBinding::FMulticastInlineDelegateBinding(TPropertySpecifier<1> & Spec)
```

AST · строки 670–674

```
671 Инициализирует — : MemberIds{GUE.Members.Invocations}
673 Записывает в Spec.Members[0] значение DefaultRangeOf(GUE.Structs.Delegate)
```

<a id="sym-308069"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 676 · function

```
void PlainProps::UE::FMulticastInlineDelegateBinding::Save(FMemberBuilder & Dst,const FMulticastScriptDelegate & Src,const FMulticastScriptDelegate * Default,const FSaveContext & Ctx) const
```

Передаёт управление SaveMulticastDelegate с аргументами Dst, Src, Ctx. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает SaveMulticastDelegate(Dst, Src, Ctx)
```

<a id="sym-308070"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 681 · function

```
void PlainProps::UE::FMulticastInlineDelegateBinding::Load(FMulticastScriptDelegate & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 681–686

```
683 Вызывает check(Method == ECustomLoadMethod::Assign)
684 Объявляет — FMemberLoader Members(Src);
685 Вызывает LoadMulticastDelegate(Dst, Members)
```

<a id="sym-308071"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 688 · function

```
bool PlainProps::UE::FMulticastInlineDelegateBinding::Diff(const FMulticastScriptDelegate & A,const FMulticastScriptDelegate & B,const FBindContext &)
```

Возвращает результат DiffMulticastDelegate с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает DiffMulticastDelegate(A, B)
```

<a id="sym-308072"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::FMulticastSparseDelegateBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 697 · function

```
PlainProps::UE::FMulticastSparseDelegateBinding::FMulticastSparseDelegateBinding(const USparseDelegateFunction * SignatureFunction)
```

AST · строки 697–700

```
698 Инициализирует — : OwningClassName(SignatureFunction->OwningClassName) , DelegateName(SignatureFunction->DelegateName)
700 Пустое тело функции.
```

<a id="sym-308073"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 705 · function

```
void PlainProps::UE::FMulticastSparseDelegateBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 705–712

```
707 Объявляет — const void* Default = Base.Get();
708 Если (!Default || DiffCustom(Src, Default, Ctx))
710   Вызывает Save(Dst, *static_cast<const FSparseDelegate*>(Src), Ctx)
```

<a id="sym-308074"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 714 · function

```
void PlainProps::UE::FMulticastSparseDelegateBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 714–718

```
716 Вызывает check(Method == ECustomLoadMethod::Assign)
717 Вызывает Load(*static_cast<FSparseDelegate*>(Dst), Src)
```

<a id="sym-308075"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 720 · function

```
bool PlainProps::UE::FMulticastSparseDelegateBinding::DiffCustom(const void * A,const void * B,const FBindContext &) const
```

AST · строки 720–723

```
722 Возвращает Diff(*static_cast<const FSparseDelegate*>(A), *static_cast<const FSparseDelegate*>(B))
```

<a id="sym-308076"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::GetMulticastDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 725 · function

```
const FMulticastScriptDelegate * PlainProps::UE::FMulticastSparseDelegateBinding::GetMulticastDelegate(const FSparseDelegate & Sparse) const
```

AST · строки 725–733

```
727 Если (Sparse.IsBound())
729   Объявляет — const UObject* Owner = FSparseDelegateStorage::ResolveSparseOwner(Sparse, OwningClassName, DelegateName);
730   Возвращает FSparseDelegateStorage::GetMulticastDelegate(Owner, DelegateName)
732 Возвращает nullptr
```

<a id="sym-308077"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 735 · function

```
void PlainProps::UE::FMulticastSparseDelegateBinding::Save(FMemberBuilder & Dst,const FSparseDelegate & Src,const FSaveContext & Ctx) const
```

AST · строки 735–745

```
737 Если (const FMulticastScriptDelegate* Delegate = GetMulticastDelegate(Src))
739   Вызывает SaveMulticastDelegate(Dst, *Delegate, Ctx)
741 Иначе
743   Вызывает SaveEmptyMulticastDelegate(Dst)
```

<a id="sym-308078"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 747 · function

```
void PlainProps::UE::FMulticastSparseDelegateBinding::Load(FSparseDelegate & Dst,FStructLoadView Src) const
```

AST · строки 747–765

```
749 Если (Dst.IsBound())
751   Объявляет — UObject* Owner = FSparseDelegateStorage::ResolveSparseOwner(Dst, OwningClassName, DelegateName);
752   Вызывает FSparseDelegateStorage::Clear(Owner, DelegateName)
753   Записывает в Dst.*GSparseDelegateIsBound значение false
756 Объявляет — FMemberLoader Members(Src);
757 Если (Members.HasMore())
759   Объявляет — UObject* Owner = FSparseDelegateStorage::ResolveSparseOwner(Dst, OwningClassName, DelegateName);
760   Объявляет — FMulticastScriptDelegate Tmp;
761   Вызывает LoadMulticastDelegate(Tmp, Members)
762   Вызывает FSparseDelegateStorage::SetMulticastDelegate(Owner, DelegateName, MoveTemp(Tmp))
763   Записывает в Dst.*GSparseDelegateIsBound значение true
```

<a id="sym-308079"></a>

## PlainProps::UE::FMulticastSparseDelegateBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 767 · function

```
bool PlainProps::UE::FMulticastSparseDelegateBinding::Diff(const FSparseDelegate & SparseA,const FSparseDelegate & SparseB) const
```

AST · строки 767–776

```
769 Объявляет — const FMulticastScriptDelegate* A = GetMulticastDelegate(SparseA);
770 Объявляет — const FMulticastScriptDelegate* B = GetMulticastDelegate(SparseB);
771 Если (A && B)
773   Возвращает DiffMulticastDelegate(*A, *B)
775 Возвращает !!A != !!B
```

<a id="sym-308080"></a>

## PlainProps::UE::BindSparseDelegate

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 779 · function

```
FBindId PlainProps::UE::BindSparseDelegate(FBindId Owner,FMulticastSparseDelegateProperty * Property)
```

AST · строки 779–794

```
782 Объявляет — ICustomBinding* Leak = new FMulticastSparseDelegateBinding(CastChecked<USparseDelegateFunction>(Property->SignatureFunction));
784 Объявляет — FType MulticastSparseDelegate = GUE.Names.Resolve(GUE.Structs.MulticastSparseDelegate);
785 Объявляет — FType OwnerParam = GUE.Names.Resolve(Owner);
786 Объявляет — FType PropertyParam = { GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.NameType(Property->GetFName())) };
787 Объявляет — FType UniqueBindName = GUE.Names.MakeParametricType(MulticastSparseDelegate, {OwnerParam, PropertyParam});
788 Объявляет — FBindId Id = GUE.Names.IndexBindId(UniqueBindName);
790 Объявляет — static FStructDeclarationPtr Declaration = DeclareMulticastDelegate();
791 Вызывает GUE.Customs.BindStruct(Id, *Leak, FStructDeclarationPtr(Declaration), {})
793 Возвращает Id
```

<a id="sym-308081"></a>

## PlainProps::UE::FindPropertyWithData

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 801 · function

```
void PlainProps::UE::FindPropertyWithData(UObject * Owner,const void * PropertyData,const TFunctionRef<void (const FPropertyVisitorContext &)> PropertyMatchFunc)
```

AST · строки 801–836

```
804 Объявляет — TSet<const FProperty*> VisitedProperties;
806 Вызывает Owner->GetClass()->Visit(Owner, [&VisitedProperties, PropertyData, &PropertyMatchFunc](const FPropertyVisitorContext& Context)->EPropertyVisitorControlFlow { const FPropertyVisitorPath& PropertyPath = Context.Path; const FPropertyVisitorData& Data = Context.Data; const FProperty* Property = PropertyPath.Top().Property; if (!Property || VisitedProperties.Contains(Property)) { return EPropertyVisitorControlFlow::StepOver; } if (Data.PropertyData == PropertyData) { // We don't stop the visit here because we want to find the innermost matching property.
			PropertyMatchFunc(Context);
		}

		VisitedProperties.Emplace(Property);

		// Don't step into references to other objects to avoid cycles. if (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property)) { return EPropertyVisitorControlFlow::StepOver; } else { return EPropertyVisitorControlFlow::StepInto; } })
```

<a id="sym-308082"></a>

## PlainProps::UE::FindPropertyWithData::__anoncd4b99730102

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 807 · function

```
EPropertyVisitorControlFlow PlainProps::UE::FindPropertyWithData::__anoncd4b99730102(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 807–835

```
806 Захват лямбды — [&VisitedProperties, PropertyData, &PropertyMatchFunc]
808 Объявляет — const FPropertyVisitorPath& PropertyPath = Context.Path;
809 Объявляет — const FPropertyVisitorData& Data = Context.Data;
811 Объявляет — const FProperty* Property = PropertyPath.Top().Property;
813 Если (!Property || VisitedProperties.Contains(Property))
815   Возвращает EPropertyVisitorControlFlow::StepOver
818 Если (Data.PropertyData == PropertyData)
821   Вызывает PropertyMatchFunc(Context)
824 Вызывает VisitedProperties.Emplace(Property)
827 Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
829   Возвращает EPropertyVisitorControlFlow::StepOver
831 Иначе
833   Возвращает EPropertyVisitorControlFlow::StepInto
```

<a id="sym-308083"></a>

## PlainProps::UE::GetOverriddenNode

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 838 · function

```
const FOverriddenPropertyNode * PlainProps::UE::GetOverriddenNode(const FOverriddenPropertySet & Overrides,const void * PropertyData)
```

AST · строки 838–855

```
840 Объявляет — const FOverriddenPropertyNode* CurrentNode = nullptr;
842 Вызывает FindPropertyWithData(Overrides.GetOwner(), PropertyData, [&CurrentNode, &Overrides](const FPropertyVisitorContext& Context) { const FPropertyVisitorPath& PropertyPath = Context.Path; FArchiveSerializedPropertyChain PropertyChain = PropertyPath.ToSerializedPropertyChain(); if (const FOverriddenPropertyNode* Node = Overrides.GetOverriddenPropertyNode(&PropertyChain)) { CurrentNode = Node; } })
854 Возвращает CurrentNode
```

<a id="sym-308084"></a>

## PlainProps::UE::GetOverriddenNode::__anoncd4b99730202

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 843 · function

```
PlainProps::UE::GetOverriddenNode::__anoncd4b99730202(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 843–852

```
842 Захват лямбды — [&CurrentNode, &Overrides]
844 Объявляет — const FPropertyVisitorPath& PropertyPath = Context.Path;
846 Объявляет — FArchiveSerializedPropertyChain PropertyChain = PropertyPath.ToSerializedPropertyChain();
848 Если (const FOverriddenPropertyNode* Node = Overrides.GetOverriddenPropertyNode(&PropertyChain))
850   Записывает в CurrentNode значение Node
```

<a id="sym-308085"></a>

## PlainProps::UE::GetOverriddenOperation

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 857 · function

```
EOverriddenPropertyOperation PlainProps::UE::GetOverriddenOperation(const FOverriddenPropertySet & Overrides,const void * PropertyData)
```

AST · строки 857–874

```
859 Объявляет — FPropertyVisitorPath FoundPath;
861 Вызывает FindPropertyWithData(Overrides.GetOwner(), PropertyData, [&FoundPath](const FPropertyVisitorContext& Context) { FoundPath = Context.Path; })
866 Объявляет — EOverriddenPropertyOperation Operation = EOverriddenPropertyOperation::None;
868 Если (FoundPath.Num() > 0)
870   Записывает в Operation значение Overrides.GetOverriddenPropertyOperation(FoundPath.GetRootIterator())
873 Возвращает Operation
```

<a id="sym-308086"></a>

## PlainProps::UE::GetOverriddenOperation::__anoncd4b99730302

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 862 · function

```
PlainProps::UE::GetOverriddenOperation::__anoncd4b99730302(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [&FoundPath]
863 Записывает в FoundPath значение Context.Path
```

<a id="sym-308087"></a>

## PlainProps::UE::RestoreOverriddenOperation

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 876 · function

```
FOverriddenPropertyNode * PlainProps::UE::RestoreOverriddenOperation(FOverriddenPropertySet & Overrides,EOverriddenPropertyOperation Operation,const void * PropertyData)
```

AST · строки 876–895

```
878 Объявляет — FPropertyVisitorPath FoundPath;
880 Вызывает FindPropertyWithData(Overrides.GetOwner(), PropertyData, [&FoundPath](const FPropertyVisitorContext& Context) { FoundPath = Context.Path; })
885 Объявляет — FOverriddenPropertyNode* OverriddenNode = nullptr;
887 Если (FoundPath.Num() > 0)
889   Объявляет — FArchiveSerializedPropertyChain PropertyChain = FoundPath.ToSerializedPropertyChain();
890   Записывает в OverriddenNode значение Overrides.RestoreOverriddenPropertyOperation(Operation, &PropertyChain, /*Property*/nullptr)
894 Возвращает OverriddenNode
```

<a id="sym-308088"></a>

## PlainProps::UE::RestoreOverriddenOperation::__anoncd4b99730402

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 881 · function

```
PlainProps::UE::RestoreOverriddenOperation::__anoncd4b99730402(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 881–883

```
880 Захват лямбды — [&FoundPath]
882 Записывает в FoundPath значение Context.Path
```

<a id="sym-308089"></a>

## PlainProps::UE::FVerseFunctionBinding::FVerseFunctionBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 899 · function

```
PlainProps::UE::FVerseFunctionBinding::FVerseFunctionBinding(TPropertySpecifier<1> & Spec)
```

AST · строки 899–903

```
900 Инициализирует — : MemberIds{GUE.Members.Value}
902 Записывает в Spec.Members[0] значение SpecDynamicStruct
```

<a id="sym-308090"></a>

## PlainProps::UE::FVerseFunctionBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 905 · function

```
void PlainProps::UE::FVerseFunctionBinding::Save(FMemberBuilder & Dst,const FVerseFunction & Src,const FVerseFunction * Default,const FSaveContext & Ctx) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 905–908

```
907 Вызывает unimplemented()
```

<a id="sym-308091"></a>

## PlainProps::UE::FVerseFunctionBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 910 · function

```
void PlainProps::UE::FVerseFunctionBinding::Load(FVerseFunction & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает unimplemented()
```

<a id="sym-308092"></a>

## PlainProps::UE::FVerseFunctionBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 915 · function

```
bool PlainProps::UE::FVerseFunctionBinding::Diff(const FVerseFunction & A,const FVerseFunction & B,const FBindContext &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 915–919

```
918 Возвращает false
```

<a id="sym-308093"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::FDynamicallyTypedValueBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 923 · function

```
PlainProps::UE::FDynamicallyTypedValueBinding::FDynamicallyTypedValueBinding(TPropertySpecifier<1> & Spec)
```

AST · строки 923–927

```
924 Инициализирует — : MemberIds{GUE.Members.Value}
926 Записывает в Spec.Members[0] значение SpecDynamicStruct
```

<a id="sym-308094"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 929 · function

```
void PlainProps::UE::FDynamicallyTypedValueBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 929–932

```
931 Вызывает unimplemented()
```

<a id="sym-308095"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 934 · function

```
void PlainProps::UE::FDynamicallyTypedValueBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 934–937

```
936 Вызывает unimplemented()
```

<a id="sym-308096"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 939 · function

```
bool PlainProps::UE::FDynamicallyTypedValueBinding::Diff(const::UE::FDynamicallyTypedValue & A,const::UE::FDynamicallyTypedValue & B,const FBindContext &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 939–943

```
942 Возвращает false
```

<a id="sym-308097"></a>

## PlainProps::UE::FReferencePropertyBinding::FReferencePropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 947 · function

```
PlainProps::UE::FReferencePropertyBinding::FReferencePropertyBinding(TPropertySpecifier<1> & Spec)
```

AST · строки 947–951

```
948 Инициализирует — : MemberIds{GUE.Members.Value}
950 Записывает в Spec.Members[0] значение SpecDynamicStruct
```

<a id="sym-308098"></a>

## PlainProps::UE::FReferencePropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 953 · function

```
void PlainProps::UE::FReferencePropertyBinding::Save(FMemberBuilder & Dst,const FReferencePropertyValue & Src,const FReferencePropertyValue * Default,const FSaveContext & Ctx) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 953–956

```
955 Вызывает unimplemented()
```

<a id="sym-308099"></a>

## PlainProps::UE::FReferencePropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 958 · function

```
void PlainProps::UE::FReferencePropertyBinding::Load(FReferencePropertyValue & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 958–961

```
960 Вызывает unimplemented()
```

<a id="sym-308100"></a>

## PlainProps::UE::FReferencePropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 963 · function

```
bool PlainProps::UE::FReferencePropertyBinding::Diff(const FReferencePropertyValue & A,const FReferencePropertyValue & B,const FBindContext &)
```

AST · строки 963–967

```
965 Вызывает unimplemented()
966 Возвращает false
```

<a id="sym-308101"></a>

## PlainProps::UE::FInstancedStructBinding::FInstancedStructBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 971 · function

```
PlainProps::UE::FInstancedStructBinding::FInstancedStructBinding(TPropertySpecifier<2> & Spec)
```

AST · строки 971–976

```
972 Инициализирует — : MemberIds{ GUE.Names.NameMember("ScriptStruct"), GUE.Names.NameMember("ScriptMemory")}
974 Записывает в Spec.Members[0] значение GUE.Structs.ObjectPtr
975 Записывает в Spec.Members[1] значение SpecDynamicStruct
```

<a id="sym-308102"></a>

## PlainProps::UE::FInstancedStructBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 978 · function

```
void PlainProps::UE::FInstancedStructBinding::Save(FMemberBuilder & Dst,const FInstancedStruct & Src,const FInstancedStruct * Default,const FSaveContext & Ctx) const
```

AST · строки 978–1004

```
980 Объявляет — const TObjectPtr<const UScriptStruct> StructRef(Src.GetScriptStruct());
983 Если (StructRef && StructRef->IsA<UPropertyBag>())
985   Завершает вызов без значения
988 Вызывает Dst.AddStruct(MemberIds[0], GUE.Structs.ObjectPtr, SaveStruct(&StructRef, GUE.Structs.ObjectPtr, Ctx))
990 Если (!StructRef)
992   Завершает вызов без значения
995 Объявляет — const FBindId BindId = GUE.DynamicIds.GetStruct(StructRef);
996 Если (Default && Default->GetScriptStruct() == StructRef)
998   Вызывает Dst.AddStruct(MemberIds[1], BindId, SaveStructDelta(Src.GetMemory(), FBaseline(Default->GetMemory()), BindId, Ctx))
1000 Иначе
1002   Вызывает Dst.AddStruct(MemberIds[1], BindId, SaveStructDelta(Src.GetMemory(), GUE.Defaults.Get(BindId), BindId, Ctx))
```

<a id="sym-308103"></a>

## PlainProps::UE::FInstancedStructBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1006 · function

```
void PlainProps::UE::FInstancedStructBinding::Load(FInstancedStruct & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 1006–1032

```
1008 Объявляет — FMemberLoader It(Src);
1011 Если (!It.HasMore())
1013   Завершает вызов без значения
1016 Объявляет — TObjectPtr<UObject> StructRef;
1017 Вызывает LoadStruct(&StructRef, It.GrabStruct())
1019 Объявляет — const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(StructRef);
1020 Если (!ScriptStruct)
1022   Вызывает Dst.Reset()
1023   Завершает вызов без значения
1026 Если (Dst.GetScriptStruct() != ScriptStruct)
1028   Вызывает Dst.InitializeAs(ScriptStruct)
1031 Вызывает LoadStruct(Dst.GetMutableMemory(), It.GrabStruct())
```

<a id="sym-308104"></a>

## PlainProps::UE::FInstancedStructBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1034 · function

```
bool PlainProps::UE::FInstancedStructBinding::Diff(const FInstancedStruct & A,const FInstancedStruct & B,const FBindContext & Ctx)
```

AST · строки 1034–1052

```
1036 Если (A.GetScriptStruct() != B.GetScriptStruct())
1038   Возвращает true
1040 Иначе
1040   Если (!A.GetScriptStruct())
1042     Возвращает false
1045   Иначе
1045     Если (A.GetScriptStruct()->IsA<UPropertyBag>())
1047       Возвращает false
1050 Объявляет — const FBindId BindId = GUE.DynamicIds.GetStruct(A.GetScriptStruct());
1051 Возвращает DiffStructs(A.GetMemory(), B.GetMemory(), BindId, Ctx)
```

<a id="sym-308105"></a>

## PlainProps::UE::FInterfaceBinding::FInterfaceBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1058 · function

```
PlainProps::UE::FInterfaceBinding::FInterfaceBinding(UClass * Class)
```

AST · строки 1058–1058

```
1058 Инициализирует — : InterfaceClass(Class)
1058 Пустое тело функции.
```

<a id="sym-308106"></a>

## PlainProps::UE::FInterfaceBinding::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1062 · function

```
void PlainProps::UE::FInterfaceBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 1062–1069

```
1064 Объявляет — const void* Default = Base.Get();
1065 Если (!Default || DiffCustom(Src, Default, Ctx))
1067   Вызывает Save(Dst, *static_cast<const FScriptInterface*>(Src), Ctx)
```

<a id="sym-308107"></a>

## PlainProps::UE::FInterfaceBinding::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1071 · function

```
void PlainProps::UE::FInterfaceBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 1071–1075

```
1073 Вызывает check(Method == ECustomLoadMethod::Assign)
1074 Вызывает Load(*static_cast<FScriptInterface*>(Dst), Src)
```

<a id="sym-308108"></a>

## PlainProps::UE::FInterfaceBinding::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1077 · function

```
bool PlainProps::UE::FInterfaceBinding::DiffCustom(const void * A,const void * B,const FBindContext &) const
```

AST · строки 1077–1080

```
1079 Возвращает *static_cast<const FScriptInterface*>(A) != *static_cast<const FScriptInterface*>(B)
```

<a id="sym-308109"></a>

## PlainProps::UE::FInterfaceBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1082 · function

```
void PlainProps::UE::FInterfaceBinding::Save(FMemberBuilder & Dst,const FScriptInterface & Src,const FSaveContext & Ctx) const
```

AST · строки 1082–1086

```
1084 Объявляет — const TObjectPtr<UObject>& ObjectRef = const_cast<FScriptInterface&>(Src).GetObjectRef();
1085 Вызывает Dst.AddStruct(GUE.Members.Object, GUE.Structs.ObjectPtr, SaveStruct(&ObjectRef, GUE.Structs.ObjectPtr, Ctx))
```

<a id="sym-308110"></a>

## PlainProps::UE::FInterfaceBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1088 · function

```
void PlainProps::UE::FInterfaceBinding::Load(FScriptInterface & Dst,FStructLoadView Src) const
```

AST · строки 1088–1093

```
1090 Вызывает LoadSoleStruct(&Dst.GetObjectRef(), Src)
1091 Объявляет — UObject* Object = Dst.GetObject();
1092 Вызывает Dst.SetInterface(Object ? Object->GetInterfaceAddress(InterfaceClass) : nullptr)
```

<a id="sym-308111"></a>

## PlainProps::UE::FInterfaceBindings::FInterfaceBindings

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1104 · function

```
PlainProps::UE::FInterfaceBindings::FInterfaceBindings()
```

AST · строки 1104–1107

```
1105 Инициализирует — : ScriptInterface(GUE.Names.Resolve(GUE.Structs.ScriptInterface)) , Declaration(Declare({GUE.Structs.ScriptInterface, NoId, 0, EMemberPresence::RequireAll, {GUE.Members.Object}, {FMemberSpec(GUE.Structs.ObjectPtr)}}))
1107 Пустое тело функции.
```

<a id="sym-308112"></a>

## PlainProps::UE::FInterfaceBindings::Bind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1109 · function

```
FBindId PlainProps::UE::FInterfaceBindings::Bind(FInterfaceProperty * Property)
```

AST · строки 1109–1126

```
1111 Объявляет — FType Class = IndexType(Property->InterfaceClass);
1112 Если (const FBindId* BindId = BoundClasses.Find(Class))
1114   Возвращает *BindId
1117 Объявляет — FType UniqueBindName = GUE.Names.MakeParametricType(ScriptInterface, {Class});
1118 Объявляет — FBindId BindId = GUE.Names.IndexBindId(UniqueBindName);
1119 Вызывает BoundClasses.Emplace(Class, BindId)
1122 Объявляет — ICustomBinding* Leak = new FInterfaceBinding(Property->InterfaceClass);
1123 Вызывает GUE.Customs.BindStruct(BindId, *Leak, FStructDeclarationPtr(Declaration), {})
1125 Возвращает BindId
```

<a id="sym-308113"></a>

## PlainProps::UE::BindInterface

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1129 · function

```
FBindId PlainProps::UE::BindInterface(FInterfaceProperty * Property)
```

AST · строки 1129–1133

```
1131 Объявляет — static FInterfaceBindings Bindings;
1132 Возвращает Bindings.Bind(Property)
```

<a id="sym-308114"></a>

## PlainProps::UE::HashRangeBindings

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1137 · function

```
uint32 PlainProps::UE::HashRangeBindings(TConstArrayView<FRangeBinding> In)
```

AST · строки 1137–1140

```
1139 Возвращает static_cast<uint32>(FXxHash64::HashBuffer(In.GetData(), In.NumBytes()).Hash)
```

<a id="sym-308115"></a>

## PlainProps::UE::HashSkipOffset

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1142 · function

```
uint32 PlainProps::UE::HashSkipOffset(FMemberBinding In)
```

AST · строки 1142–1146

```
1144 Объявляет — uint32 Out = HashCombineFast(GetTypeHash(In.InnermostId), GetTypeHash(In.InnermostType));
1145 Возвращает In.RangeBindings.IsEmpty() ? Out : HashCombineFast(Out, HashRangeBindings(In.RangeBindings))
```

<a id="sym-308116"></a>

## PlainProps::UE::EqSkipOffset

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1148 · function

```
bool PlainProps::UE::EqSkipOffset(FMemberBinding A,FMemberBinding B)
```

AST · строки 1148–1151

```
1150 Возвращает A.InnermostType == B.InnermostType && A.InnermostId == B.InnermostId && Algo::Compare(A.RangeBindings, B.RangeBindings)
```

<a id="sym-308117"></a>

## PlainProps::UE::GetTypeHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1156 · function

```
uint32 PlainProps::UE::GetTypeHash(FParameterBinding In)
```

Возвращает результат HashSkipOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1156

```
1156 Возвращает HashSkipOffset(In)
```

<a id="sym-308118"></a>

## PlainProps::UE::FParameterBinding::operator ==

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1157 · function

```
bool PlainProps::UE::FParameterBinding::operator ==(FParameterBinding O) const
```

Возвращает результат EqSkipOffset с аргументами *this, O. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1157–1157

```
1157 Возвращает EqSkipOffset(*this, O)
```

<a id="sym-308119"></a>

## PlainProps::UE::EndsWithDelimitedSuffix

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1163 · function

```
bool PlainProps::UE::EndsWithDelimitedSuffix(FName EnumName,FName ValueName)
```

AST · строки 1163–1181

```
1165 Если (ValueName.GetNumber() != NAME_NO_NUMBER_INTERNAL)
1167   Возвращает false
1171 Объявляет — ANSICHAR Buffer[NAME_SIZE];
1172 Вызывает ValueName.GetComparisonNameEntry()->GetAnsiName(Buffer)
1173 Объявляет — FAnsiStringView Value(Buffer);
1174 Если (Value.Len() >= Suffix.size() + 2 && Value.EndsWith(ToAnsiView(Suffix)))
1177   Объявляет — char Delimiter = Value[Value.Len() - Suffix.size() - 1];
1178   Возвращает Delimiter == ':' || Delimiter == '_'
1180 Возвращает false
```

<a id="sym-308120"></a>

## PlainProps::UE::DenyMaxValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1183 · function

```
bool PlainProps::UE::DenyMaxValue(FName Enum)
```

AST · строки 1183–1190

```
1185 Объявляет — static const FName AllowsMax[] = { "ESlateBrushMirrorType", "EFortFeedbackAddressee", "ECameraFocusMethod" };
1189 Возвращает !Algo::Find(AllowsMax, Enum)
```

<a id="sym-308121"></a>

## PlainProps::UE::FitsInWidth

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1192 · function

```
bool PlainProps::UE::FitsInWidth(int64 Value,ELeafWidth Width)
```

AST · строки 1192–1199

```
1194 Объявляет — const uint32 Bits = 8u << (uint32)Width;
1195 Объявляет — const uint32 Shift = 64 - Bits;
1198 Возвращает (Value >> Bits) == 0 || Value == (static_cast<int64>(static_cast<uint64>(Value) << Shift) >> Shift)
```

<a id="sym-308122"></a>

## PlainProps::UE::DeclareEnum

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1201 · function

```
FEnumId PlainProps::UE::DeclareEnum(UEnum * Enum)
```

AST · строки 1201–1245

```
1203 Объявляет — FType Type = IndexType(Enum);
1204 Объявляет — FEnumId Id = GUE.Names.IndexEnum(Type);
1205 Если (GUE.Enums.Find(Id))
1207   Возвращает Id
1210 Объявляет — EEnumMode Mode = Enum->HasAnyEnumFlags(EEnumFlags::Flags) ? EEnumMode::Flag : EEnumMode::Flat;
1213 Объявляет — FName EnumName = Enum->GetFName();
1214 Объявляет — int32 Num = Enum->NumEnums();
1215 Если (Num > 0 && DenyMaxValue(EnumName))
1217   Объявляет — static constexpr std::string_view Max = "MAX";
1218   Объявляет — static constexpr std::string_view All = "All";
1219   Обновляет Num операцией -= с EndsWithDelimitedSuffix<Max>(EnumName, Enum->GetNameByIndex(Num - 1))
1220   Обновляет Num операцией -= с Num > 0 && Mode == EEnumMode::Flag && EndsWithDelimitedSuffix<All>(EnumName, Enum->GetNameByIndex(Num - 1))
1224 Объявляет — const ELeafWidth Width = WidthOfEnum(Enum);
1225 Объявляет — const uint64 ValueMasks[4] = { uint8(~0), uint16(~0), uint32(~0), ~uint64(0) };
1226 Объявляет — const uint64 ValueMask = ValueMasks[(uint8)Width];
1227 Объявляет — TArray<FEnumerator, TInlineAllocator<64>> Enumerators;
1228 Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
1230   Объявляет — FName ValueName = Enum->GetNameByIndex(Idx);
1231   Объявляет — int64 Value = Enum->GetValueByIndex(Idx);
1232   Вызывает Enumerators.Emplace(GUE.Names.MakeName(ValueName), static_cast<uint64>(Value) & ValueMask)
1233   Вызывает checkf(FitsInWidth(Value, Width), TEXT("Enumerator constant %s=%llx doesn't fit in declared width"), *ValueName.ToString(), Value)
1237 Ветка препроцессора — #if WITH_METADATA
1239   Вызывает checkSlow(Enumerators.Num() == Num || Enum->ContainsExistingMax() || Enum->HasMetaData(TEXT("Hidden"), Num))
1242 Вызывает GUE.Enums.Declare(Id, Type, Mode, Width, Enumerators, EEnumAliases::Strip)
1243 Вызывает GUE.DynamicIds.AddEnum(Enum, Id)
1244 Возвращает Id
```

<a id="sym-308123"></a>

## PlainProps::UE::NumBytes

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1249 · function

```
uint64 PlainProps::UE::NumBytes(int32 NumItems,SIZE_T ItemSize)
```

AST · строки 1249–1252

```
1251 Возвращает static_cast<uint64>(NumItems) * ItemSize
```

<a id="sym-308124"></a>

## PlainProps::UE::HasConstructor

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1254 · function

```
bool PlainProps::UE::HasConstructor(const FProperty * Property)
```

AST · строки 1254–1257

```
1256 Возвращает !(Property->PropertyFlags & CPF_ZeroConstructor)
```

<a id="sym-308125"></a>

## PlainProps::UE::HasDestructor

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1259 · function

```
bool PlainProps::UE::HasDestructor(const FProperty * Property)
```

AST · строки 1259–1262

```
1261 Возвращает !(Property->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))
```

<a id="sym-308126"></a>

## PlainProps::UE::HasHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1264 · function

```
bool PlainProps::UE::HasHash(const FProperty * Property)
```

AST · строки 1264–1267

```
1266 Возвращает !!(Property->PropertyFlags & CPF_HasGetValueTypeHash)
```

<a id="sym-308127"></a>

## PlainProps::UE::ConstructValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1269 · function

```
void PlainProps::UE::ConstructValue(const FProperty * Property,void * Value)
```

AST · строки 1269–1272

```
1271 Вызывает ((*Property).*GInitPropertyValue)(Value)
```

<a id="sym-308128"></a>

## PlainProps::UE::DestroyValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1274 · function

```
void PlainProps::UE::DestroyValue(const FProperty * Property,void * Value)
```

AST · строки 1274–1277

```
1276 Вызывает ((*Property).*GDestroyPropertyValue)(Value)
```

<a id="sym-308129"></a>

## PlainProps::UE::HashValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1279 · function

```
uint32 PlainProps::UE::HashValue(const FProperty * Property,const void * Item)
```

AST · строки 1279–1282

```
1281 Возвращает ((*Property).*GHashPropertyValue)(Item)
```

<a id="sym-308130"></a>

## PlainProps::UE::ConstructValues

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1284 · function

```
void PlainProps::UE::ConstructValues(const FProperty * Property,uint8 * Values,int32 Num,SIZE_T Stride)
```

AST · строки 1284–1290

```
1286 Цикл — for (uint8* It = Values, *End = Values + Num*Stride; It != End; It += Stride)
1288   Вызывает ((*Property).*GInitPropertyValue)(It)
```

<a id="sym-308131"></a>

## PlainProps::UE::MemzeroStrided

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1292 · function

```
void PlainProps::UE::MemzeroStrided(uint8 * Values,int32 Num,SIZE_T Size,SIZE_T Stride)
```

AST · строки 1292–1298

```
1294 Цикл — for (uint8* It = Values, *End = Values + Num*Stride; It != End; It += Stride)
1296   Вызывает FMemory::Memzero(It, Size)
```

<a id="sym-308132"></a>

## PlainProps::UE::DestroyValues

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1300 · function

```
void PlainProps::UE::DestroyValues(const FProperty * Property,uint8 * Values,int32 Num,SIZE_T Stride)
```

AST · строки 1300–1306

```
1302 Цикл — for (uint8* It = Values, *End = Values + Num*Stride; It != End; It += Stride)
1304   Вызывает ((*Property).*GDestroyPropertyValue)(It)
```

<a id="sym-308133"></a>

## PlainProps::UE::FArrayPropertyInfo::FArrayPropertyInfo

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1313 · function

```
PlainProps::UE::FArrayPropertyInfo::FArrayPropertyInfo(FArrayProperty * Property)
```

AST · строки 1313–1319

```
1314 Инициализирует — : bFreezable(!!(Property->ArrayFlags & EArrayPropertyFlags::UsesMemoryImageAllocator)) , bDestructor(HasDestructor(Property->Inner)) , bConstructor(HasConstructor(Property->Inner)) , ItemAlign(Property->Inner->GetMinAlignment()) , ItemSize(Property->Inner->GetElementSize())
1319 Пустое тело функции.
```

<a id="sym-308134"></a>

## PlainProps::UE::FArrayPropertyInfo::IsTrivial

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1334 · function

```
bool PlainProps::UE::FArrayPropertyInfo::IsTrivial() const
```

AST · строки 1334–1334

```
1334 Возвращает !bDestructor && !bConstructor
```

<a id="sym-308135"></a>

## PlainProps::UE::FArrayPropertyInfo::operator ==

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1335 · function

```
bool PlainProps::UE::FArrayPropertyInfo::operator ==(FArrayPropertyInfo O) const
```

AST · строки 1335–1335

```
1335 Возвращает Int == O.Int && ItemSize == O.ItemSize
```

<a id="sym-308136"></a>

## PlainProps::UE::GetTypeHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1336 · function

```
uint32 PlainProps::UE::GetTypeHash(FArrayPropertyInfo I)
```

Возвращает результат HashCombineFast с аргументами I.Int, I.ItemSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1336–1336

```
1336 Возвращает HashCombineFast(I.Int, I.ItemSize)
```

<a id="sym-308137"></a>

## PlainProps::UE::TTrivialArrayBinding::TTrivialArrayBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1346 · function

```
PlainProps::UE::TTrivialArrayBinding::TTrivialArrayBinding(FArrayPropertyInfo InFo,FConcreteTypenameId BindName=GUE.Typenames.TrivialArray)
```

AST · строки 1346–1348

```
1347 Инициализирует — : IItemRangeBinding(BindName) , Info(InFo)
1348 Пустое тело функции.
```

<a id="sym-308138"></a>

## PlainProps::UE::TTrivialArrayBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1350 · function

```
void PlainProps::UE::TTrivialArrayBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 1350–1354

```
1352 Объявляет — const ScriptArray& Array = Ctx.Request.GetRange<ScriptArray>();
1353 Вызывает Ctx.Items.SetAll(Array.GetData(), static_cast<uint64>(Array.Num()), Info.ItemSize)
```

<a id="sym-308139"></a>

## PlainProps::UE::TTrivialArrayBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1356 · function

```
void PlainProps::UE::TTrivialArrayBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 1356–1368

```
1358 Объявляет — ScriptArray& Array = Ctx.Request.GetRange<ScriptArray>();
1360 Объявляет — int32 NewNum = static_cast<int32>(Ctx.Request.NumTotal());
1361 Вызывает Array.SetNumUninitialized(NewNum, Info.ItemSize, Info.ItemAlign)
1362 Если (NewNum)
1364   Вызывает FMemory::Memzero(Array.GetData(), NumBytes(NewNum, Info.ItemSize))
1367 Вызывает Ctx.Items.Set(Array.GetData(), static_cast<uint64>(NewNum), Info.ItemSize)
```

<a id="sym-308140"></a>

## PlainProps::UE::TNonTrivialArrayBinding::TNonTrivialArrayBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1380 · function

```
PlainProps::UE::TNonTrivialArrayBinding::TNonTrivialArrayBinding(FArrayPropertyInfo InFo,const FProperty * InNer)
```

AST · строки 1380–1383

```
1381 Инициализирует — : TTrivialArrayBinding<ScriptArray>(InFo, GUE.Typenames.NonTrivialArray) , Inner(InNer)
1383 Пустое тело функции.
```

<a id="sym-308141"></a>

## PlainProps::UE::TNonTrivialArrayBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1385 · function

```
void PlainProps::UE::TNonTrivialArrayBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 1385–1397

```
1387 Объявляет — ScriptArray& Array = Ctx.Request.GetRange<ScriptArray>();
1389 Объявляет — int32 NumDestroy = Info.bDestructor * Array.Num();
1390 Вызывает DestroyValues(Inner, static_cast<uint8*>(Array.GetData()), NumDestroy, Info.ItemSize)
1392 Объявляет — uint64 NewNum = Ctx.Request.NumTotal();
1393 Вызывает Array.SetNumUninitialized(static_cast<int32>(NewNum), Info.ItemSize, Info.ItemAlign)
1394 Вызывает InitItems(NewNum, Array.GetData())
1396 Вызывает Ctx.Items.Set(Array.GetData(), NewNum, Info.ItemSize)
```

<a id="sym-308142"></a>

## PlainProps::UE::TNonTrivialArrayBinding::InitItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1399 · function

```
void PlainProps::UE::TNonTrivialArrayBinding::InitItems(uint64 Num,void * Items) const
```

AST · строки 1399–1409

```
1401 Если (Info.bConstructor)
1403   Вызывает ConstructValues(Inner, static_cast<uint8*>(Items), Num, Info.ItemSize)
1405 Иначе
1405   Если (Num)
1407     Вызывает FMemory::Memzero(Items, Num * Info.ItemSize)
```

<a id="sym-308143"></a>

## PlainProps::UE::TLeafArrayBinding::TLeafArrayBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1416 · function

```
PlainProps::UE::TLeafArrayBinding::TLeafArrayBinding()
```

AST · строки 1416–1416

```
1416 Инициализирует — : ILeafRangeBinding(GUE.Typenames.LeafArray)
1416 Пустое тело функции.
```

<a id="sym-308144"></a>

## PlainProps::UE::TLeafArrayBinding::SaveLeaves

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1418 · function

```
void PlainProps::UE::TLeafArrayBinding::SaveLeaves(const void * Range,FLeafRangeAllocator & Out) const
```

AST · строки 1418–1426

```
1420 Объявляет — const FScriptArray& Array = *static_cast<const FScriptArray*>(Range);
1421 Если (int32 Num = Array.Num())
1423   Объявляет — void* Dst = Out.AllocateNonEmptyRange(Num, Width);
1424   Вызывает FMemory::Memcpy(Dst, Array.GetData(), NumBytes(Num))
```

<a id="sym-308145"></a>

## PlainProps::UE::TLeafArrayBinding::LoadLeaves

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1428 · function

```
void PlainProps::UE::TLeafArrayBinding::LoadLeaves(void * Range,FLeafRangeLoadView Leaves) const
```

AST · строки 1428–1433

```
1430 Объявляет — FScriptArray& Array = *static_cast<FScriptArray*>(Range);
1431 Вызывает Array.SetNumUninitialized(static_cast<int32>(Leaves.Num()), LeafSize, LeafSize)
1432 Вызывает Leaves.AsBitCast<Type, Width>().Copy(Array.GetData(), NumBytes(Array.Num()))
```

<a id="sym-308146"></a>

## PlainProps::UE::TLeafArrayBinding::DiffLeaves

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1435 · function

```
bool PlainProps::UE::TLeafArrayBinding::DiffLeaves(const void * RangeA,const void * RangeB) const
```

AST · строки 1435–1440

```
1437 Объявляет — const FScriptArray& A = *static_cast<const FScriptArray*>(RangeA);
1438 Объявляет — const FScriptArray& B = *static_cast<const FScriptArray*>(RangeB);
1439 Возвращает Diff(A.Num(), B.Num(), A.GetData(), B.GetData(), LeafSize)
```

<a id="sym-308147"></a>

## PlainProps::UE::TLeafArrayBinding::NumBytes

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1442 · function

```
uint64 PlainProps::UE::TLeafArrayBinding::NumBytes(int32 NumItems) const
```

AST · строки 1442–1445

```
1444 Возвращает static_cast<uint64>(NumItems) * LeafSize
```

<a id="sym-308148"></a>

## PlainProps::UE::CreateAndLeakOverridableArrayBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1449 · prototype

```
FOverridableArrayPropertyBinding * PlainProps::UE::CreateAndLeakOverridableArrayBinding(FArrayProperty * ArrayProperty,FMemberBinding InnerBinding,FBindId BindId,FDeclId DeclId)
```

[Разбор связанной реализации](symbols-0309.md#sym-308331)

<a id="sym-308149"></a>

## PlainProps::UE::FArrayPropertyBindings::DownCast

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1472 · function

```
const ILeafRangeBinding & PlainProps::UE::FArrayPropertyBindings::DownCast(const ILeafRangeBinding & In)
```

Границы Ctags · строки 1472–1472

```
1472 Возвращает In
```

<a id="sym-308150"></a>

## PlainProps::UE::FArrayPropertyBindings::FArrayPropertyBindings

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1475 · function

```
PlainProps::UE::FArrayPropertyBindings::FArrayPropertyBindings()
```

AST · строки 1475–1478

```
1476 Инициализирует — : Integers{{FRangeBinding(IntU8, SizeType), FRangeBinding(IntU16, SizeType), FRangeBinding(IntU32, SizeType), FRangeBinding(IntU64, SizeType)}, {FRangeBinding(IntS8, SizeType), FRangeBinding(IntS16, SizeType), FRangeBinding(IntS32, SizeType), FRangeBinding(IntS64, SizeType)}}
1478 Пустое тело функции.
```

<a id="sym-308151"></a>

## PlainProps::UE::FArrayPropertyBindings::~FArrayPropertyBindings

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1480 · function

```
PlainProps::UE::FArrayPropertyBindings::~FArrayPropertyBindings()
```

AST · строки 1480–1486

```
1482 Перебор — for (TPair<FArrayPropertyInfo, IItemRangeBinding*>& Cached : Others)
1484   Вызывает FMemory::Free(Cached.Value)
```

<a id="sym-308152"></a>

## PlainProps::UE::FArrayPropertyBindings::RangeBind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1488 · function

```
FRangeBinding PlainProps::UE::FArrayPropertyBindings::RangeBind(FArrayPropertyInfo Info,uint64 InnerCastFlags)
```

AST · строки 1488–1514

```
1490 Если (HasAny<LeafMask>(InnerCastFlags) && !Info.bFreezable)
1492   Объявляет — uint32 SizeIdx = FMath::FloorLog2NonZero(Info.ItemSize);
1493   Вызывает check(SizeIdx < 4)
1496   Если (HasAny<IntSMask | IntUMask | CASTCLASS_FEnumProperty>(InnerCastFlags))
1498     Возвращает Integers[HasAny<IntSMask>(InnerCastFlags)][SizeIdx]
1501   Вызывает check(HasAny<CASTCLASS_FFloatProperty | CASTCLASS_FDoubleProperty | CASTCLASS_FBoolProperty >(InnerCastFlags))
1502   Объявляет — const ILeafRangeBinding& Binding = HasAny<CASTCLASS_FBoolProperty>(InnerCastFlags) ? DownCast(Bool) : (HasAny<CASTCLASS_FFloatProperty>(InnerCastFlags) ? DownCast(Float) : Double);
1504   Возвращает FRangeBinding(Binding, SizeType)
1506 Иначе
1506   Если (IItemRangeBinding** Cached = Others.Find(Info))
1508     Возвращает FRangeBinding(**Cached, SizeType)
1511 Объявляет — IItemRangeBinding* New = Info.bFreezable ? CreateAndCache<FFreezableScriptArray>(Info) : CreateAndCache<FScriptArray>(Info);
1513 Возвращает FRangeBinding(*New, SizeType)
```

<a id="sym-308153"></a>

## PlainProps::UE::FArrayPropertyBindings::BindOverridableArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1516 · function

```
FBindId PlainProps::UE::FArrayPropertyBindings::BindOverridableArray(FArrayProperty * Property,FMemberBinding InnerBinding)
```

AST · строки 1516–1539

```
1518 Объявляет — FProperty* Inner = Property->Inner;
1519 Объявляет — FArrayPropertyInfo Info(Property);
1521 Вызывает check(Info.IsTrivial())
1523 Если (const FBindId* BindId = OverridableBindings.Find(FParameterBinding(InnerBinding)))
1525   Возвращает *BindId
1528 Объявляет — FBothType Param = InnerBinding.IndexParameterName(GUE.Names);
1529 Объявляет — FType BindType = FType{ GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.TrivialArray, MakeArrayView(&Param.BindType, 1))) };
1530 Объявляет — FType DeclType = Param.IsLowered() ? FType{ GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.TrivialArray, MakeArrayView(&Param.DeclType, 1))) } : BindType;
1533 Объявляет — FBindId BindId = GUE.Names.IndexBindId(BindType);
1534 Объявляет — FDeclId DeclId = Param.IsLowered() ? GUE.Names.IndexDeclId(DeclType) : LowerCast(BindId);
1536 Вызывает CreateAndLeakOverridableArrayBinding(Property, InnerBinding, BindId, DeclId)
1538 Возвращает OverridableBindings.Emplace(InnerBinding, BindId)
```

<a id="sym-308154"></a>

## PlainProps::UE::FArrayPropertyBindings::CreateAndCache

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1542 · function

```
IItemRangeBinding * PlainProps::UE::FArrayPropertyBindings::CreateAndCache(FArrayPropertyInfo Info)
```

AST · строки 1542–1546

```
1544 Операция — static_assert(std::is_trivially_destructible_v<TTrivialArrayBinding<ScriptArray>>);
1545 Возвращает Others.Emplace(Info, new TTrivialArrayBinding<ScriptArray>(Info))
```

<a id="sym-308155"></a>

## PlainProps::UE::CreateAndLeak

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1552 · function

```
IItemRangeBinding * PlainProps::UE::CreateAndLeak(FArrayPropertyInfo Info,FProperty * Inner)
```

AST · строки 1552–1555

```
1554 Возвращает new TNonTrivialArrayBinding<ScriptArray>(Info, Inner)
```

<a id="sym-308156"></a>

## PlainProps::UE::AllocateArrayBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1557 · function

```
FRangeBinding PlainProps::UE::AllocateArrayBinding(FArrayProperty * Property)
```

AST · строки 1557–1570

```
1559 Объявляет — FProperty* Inner = Property->Inner;
1560 Объявляет — FArrayPropertyInfo Info(Property);
1561 Если (Info.IsTrivial())
1563   Возвращает GCachedArrayBindings.RangeBind(Info, Inner->GetCastFlags())
1567 Объявляет — IItemRangeBinding* Out = Info.bFreezable ? CreateAndLeak<FFreezableScriptArray>(Info, Inner) : CreateAndLeak<FScriptArray>(Info, Inner);
1569 Возвращает FRangeBinding(*Out, ESizeType::S32)
```

<a id="sym-308157"></a>

## PlainProps::UE::FRangeBindingAllocator::Clone

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1575 · function

```
TConstArrayView<FRangeBinding> PlainProps::UE::FRangeBindingAllocator::Clone(FRangeBinding Head,TConstArrayView<FRangeBinding> Tail)
```

AST · строки 1575–1597

```
1577 Если (Tail.Num() == 0)
1579   Возвращает MakeArrayView(&Ranges.Add_GetRef(Head), 1)
1583 Объявляет — static constexpr uint32 PageMax = decltype(Ranges)::MaxPerPage();
1584 Объявляет — const int32 OutNum = 1 + Tail.Num();
1585 Вызывает check(OutNum <= PageMax)
1586 Объявляет — const int32 NewPages = Align(Ranges.Num() + OutNum, PageMax) / PageMax;
1587 Если (NewPages > Ranges.NumPages() && !Ranges.IsEmpty())
1589   Объявляет — int32 NumPad = Align(Ranges.Num(), PageMax) - Ranges.Num();
1590   Вызывает Ranges.Append(Tail.Slice(0, NumPad))
1591   Вызывает check(Ranges.Num() % PageMax == 0)
1594 Объявляет — const FRangeBinding* OutData = &Ranges.Add_GetRef(Head);
1595 Вызывает Ranges.Append(Tail)
1596 Возвращает MakeArrayView(OutData, OutNum)
```

<a id="sym-308158"></a>

## PlainProps::UE::FRangeBindingAllocator::Clone

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1599 · function

```
TConstArrayView<FRangeBinding> PlainProps::UE::FRangeBindingAllocator::Clone(TConstArrayView<FRangeBinding> Src)
```

AST · строки 1599–1606

```
1601 Если (Src.Num())
1603   Возвращает Clone(Src[0], Src.RightChop(1))
1605 Возвращает {}
```

<a id="sym-308159"></a>

## PlainProps::UE::FRangeBindingAllocator::Reset

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1608 · function

```
void PlainProps::UE::FRangeBindingAllocator::Reset()
```

Передаёт управление Ranges.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1608–1611

```
1610 Вызывает Ranges.Reset()
```

<a id="sym-308160"></a>

## PlainProps::UE::FRangeBindingAllocator::Empty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1613 · function

```
void PlainProps::UE::FRangeBindingAllocator::Empty()
```

Передаёт управление Ranges.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1613–1616

```
1615 Вызывает Ranges.Empty()
```

<a id="sym-308161"></a>

## PlainProps::UE::LeafPropertyHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1631 · function

```
uint32 PlainProps::UE::LeafPropertyHash(float In)
```

AST · строки 1631–1631

```
1631 Возвращает ::UE::PreciseFPHash(In)
```

<a id="sym-308162"></a>

## PlainProps::UE::LeafPropertyHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1632 · function

```
uint32 PlainProps::UE::LeafPropertyHash(double In)
```

AST · строки 1632–1632

```
1632 Возвращает ::UE::PreciseFPHash(In)
```

<a id="sym-308163"></a>

## PlainProps::UE::LeafPropertyIdentical

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1633 · function

```
bool PlainProps::UE::LeafPropertyIdentical(float A,float B)
```

AST · строки 1633–1633

```
1633 Возвращает ::UE::PreciseFPEqual(A, B)
```

<a id="sym-308164"></a>

## PlainProps::UE::LeafPropertyIdentical

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1634 · function

```
bool PlainProps::UE::LeafPropertyIdentical(double A,double B)
```

AST · строки 1634–1634

```
1634 Возвращает ::UE::PreciseFPEqual(A, B)
```

<a id="sym-308165"></a>

## PlainProps::UE::LeafPropertyHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1636 · function

```
uint32 PlainProps::UE::LeafPropertyHash(T In)
```

AST · строки 1636–1636

```
1636 Возвращает ::GetTypeHash(In)
```

<a id="sym-308166"></a>

## PlainProps::UE::LeafPropertyIdentical

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1638 · function

```
bool PlainProps::UE::LeafPropertyIdentical(T A,T B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1638–1638

```
1638 Возвращает A == B
```

<a id="sym-308167"></a>

## PlainProps::UE::LeafHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1657 · function

```
uint32 PlainProps::UE::LeafHash(const void * In)
```

AST · строки 1657–1660

```
1659 Возвращает LeafPropertyHash(*static_cast<const LeafType*>(In))
```

<a id="sym-308168"></a>

## PlainProps::UE::LeafIdentical

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1663 · function

```
bool PlainProps::UE::LeafIdentical(const void * A,const void * B)
```

AST · строки 1663–1666

```
1665 Возвращает LeafPropertyIdentical(*static_cast<const LeafType*>(A), *static_cast<const LeafType*>(B))
```

<a id="sym-308169"></a>

## PlainProps::UE::CastAs

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1669 · function

```
auto PlainProps::UE::CastAs(FLeafRangeLoadView In)
```

AST · строки 1669–1679

```
1671 Если (std::is_floating_point_v<LeafType>)
1673   Возвращает In.As<LeafType>()
1675 Иначе
1677   Возвращает In.AsBitCast<LeafType>()
```

<a id="sym-308170"></a>

## PlainProps::UE::GetPropertyKind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1681 · function

```
EPropertyKind PlainProps::UE::GetPropertyKind(FLeafBindType In)
```

AST · строки 1681–1701

```
1683 Объявляет — ELeafType Type = ToLeafType(In.Bind.Type);
1684 Объявляет — ELeafWidth Width = In.Basic.Width;
1686 Если (Type == ELeafType::Float)
1688   Возвращает Width == ELeafWidth::B32 ? EPropertyKind::F32 : EPropertyKind::F64
1690 Иначе
1690   Если (Type == ELeafType::Bool)
1692     Возвращает EPropertyKind::Bool
1694   Иначе
1694     Выбор ветви — switch (Width)
1696       Ветка ELeafWidth::B8
1696         Возвращает EPropertyKind::U8
1697       Ветка ELeafWidth::B16
1697         Возвращает EPropertyKind::U16
1698       Ветка ELeafWidth::B32
1698         Возвращает EPropertyKind::U32
1699       Ветка default
1699         Возвращает EPropertyKind::U64
```

<a id="sym-308171"></a>

## PlainProps::UE::GetPropertyKind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1703 · function

```
EPropertyKind PlainProps::UE::GetPropertyKind(FMemberBinding In)
```

AST · строки 1703–1709

```
1705 Возвращает (In.RangeBindings.Num() > 0) ? EPropertyKind::Range : In.InnermostType.IsStruct() ? EPropertyKind::Struct : GetPropertyKind(In.InnermostType.AsLeaf())
```

<a id="sym-308172"></a>

## PlainProps::UE::TInnerLeafProperty::TInnerLeafProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1723 · function

```
PlainProps::UE::TInnerLeafProperty::TInnerLeafProperty(FProperty * In)
```

AST · строки 1723–1723

```
1723 Вызывает check(Size == In->GetElementSize())
```

<a id="sym-308173"></a>

## PlainProps::UE::TInnerLeafProperty::InitItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1725 · function

```
void PlainProps::UE::TInnerLeafProperty::InitItem(void * In)
```

AST · строки 1725–1725

```
1725 Пустое тело функции.
```

<a id="sym-308174"></a>

## PlainProps::UE::TInnerLeafProperty::DestroyItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1726 · function

```
void PlainProps::UE::TInnerLeafProperty::DestroyItem(void * In)
```

AST · строки 1726–1726

```
1726 Пустое тело функции.
```

<a id="sym-308175"></a>

## PlainProps::UE::TInnerLeafProperty::Cast

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1727 · function

```
EquivalentType PlainProps::UE::TInnerLeafProperty::Cast(const void * In)
```

AST · строки 1727–1727

```
1727 Возвращает *static_cast<const EquivalentType*>(In)
```

<a id="sym-308176"></a>

## PlainProps::UE::TInnerLeafProperty::Hash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1728 · function

```
uint32 PlainProps::UE::TInnerLeafProperty::Hash(const void * In)
```

AST · строки 1728–1728

```
1728 Возвращает LeafPropertyHash(Cast(In))
```

<a id="sym-308177"></a>

## PlainProps::UE::TInnerLeafProperty::Identical

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1729 · function

```
bool PlainProps::UE::TInnerLeafProperty::Identical(const void * A,const void * B)
```

AST · строки 1729–1729

```
1729 Возвращает LeafPropertyIdentical(Cast(A), Cast(B))
```

<a id="sym-308178"></a>

## PlainProps::UE::FInnerRangeProperty::FInnerRangeProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1743 · function

```
PlainProps::UE::FInnerRangeProperty::FInnerRangeProperty(FProperty * In)
```

AST · строки 1743–1750

```
1744 Инициализирует — : Property(In) , Size(In->GetElementSize()) , bHashable(HasHash(In))
1748 Вызывает check(!HasConstructor(In))
1749 Вызывает check(HasDestructor(In))
```

<a id="sym-308179"></a>

## PlainProps::UE::FInnerRangeProperty::InitItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1752 · function

```
void PlainProps::UE::FInnerRangeProperty::InitItem(void * In) const
```

Передаёт управление FMemory::Memzero с аргументами In, Size. Сам вызов записан как отдельная инструкция.

AST · строки 1752–1752

```
1752 Вызывает FMemory::Memzero(In, Size)
```

<a id="sym-308180"></a>

## PlainProps::UE::FInnerRangeProperty::DestroyItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1753 · function

```
void PlainProps::UE::FInnerRangeProperty::DestroyItem(void * In) const
```

Передаёт управление DestroyValue с аргументами Property, In. Сам вызов записан как отдельная инструкция.

AST · строки 1753–1753

```
1753 Вызывает DestroyValue(Property, In)
```

<a id="sym-308181"></a>

## PlainProps::UE::FInnerStructProperty::FInnerStructProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1767 · function

```
PlainProps::UE::FInnerStructProperty::FInnerStructProperty(FProperty * In)
```

AST · строки 1767–1773

```
1768 Инициализирует — : Property(In) , Size(In->GetElementSize()) , bConstruct(HasConstructor(In)) , bDestruct(HasDestructor(In)) , bHashable(HasHash(In))
1773 Пустое тело функции.
```

<a id="sym-308182"></a>

## PlainProps::UE::FInnerStructProperty::InitItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1775 · function

```
void PlainProps::UE::FInnerStructProperty::InitItem(void * Item) const
```

AST · строки 1775–1785

```
1777 Если (bConstruct)
1779   Вызывает ConstructValue(Property, Item)
1781 Иначе
1783   Вызывает FMemory::Memzero(Item, Size)
```

<a id="sym-308183"></a>

## PlainProps::UE::FInnerStructProperty::DestroyItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1787 · function

```
void PlainProps::UE::FInnerStructProperty::DestroyItem(void * Item) const
```

AST · строки 1787–1793

```
1789 Если (bDestruct)
1791   Вызывает DestroyValue(Property, Item)
```

<a id="sym-308184"></a>

## PlainProps::UE::MakeHashFn

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1804 · function

```
auto PlainProps::UE::MakeHashFn(const InnerPropertyType & Inner)
```

AST · строки 1804–1814

```
1806 Если (InnerPropertyType::Kind == EMemberKind::Leaf)
1808   Возвращает &InnerPropertyType::Hash
1810 Иначе
1812   Возвращает [P = Inner.Property](const void* In) { return HashValue(P, In); }
```

<a id="sym-308185"></a>

## PlainProps::UE::MakeHashFn::__anoncd4b99730702

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1812 · function

```
PlainProps::UE::MakeHashFn::__anoncd4b99730702(const void* In)
```

Лямбда AST · строки 1812–1812

```
1812 Захват лямбды — [P = Inner.Property]
1812 Возвращает HashValue(P, In)
```

<a id="sym-308186"></a>

## PlainProps::UE::MakeIdenticalFn

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1817 · function

```
auto PlainProps::UE::MakeIdenticalFn(const InnerPropertyType & Inner)
```

AST · строки 1817–1827

```
1819 Если (InnerPropertyType::Kind == EMemberKind::Leaf)
1821   Возвращает &InnerPropertyType::Identical
1823 Иначе
1825   Возвращает [P = Inner.Property](const void* A, const void* B) { return P->Identical(A, B); }
```

<a id="sym-308187"></a>

## PlainProps::UE::MakeIdenticalFn::__anoncd4b99730802

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1825 · function

```
PlainProps::UE::MakeIdenticalFn::__anoncd4b99730802(const void* A, const void* B)
```

Лямбда AST · строки 1825–1825

```
1825 Захват лямбды — [P = Inner.Property]
1825 Возвращает P->Identical(A, B)
```

<a id="sym-308188"></a>

## PlainProps::UE::InitStridedItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1830 · function

```
void PlainProps::UE::InitStridedItems(const InnerPropertyType & Inner,void * Items,uint64 Num,SIZE_T Stride)
```

AST · строки 1830–1842

```
1832 Если (InnerPropertyType::Kind == EMemberKind::Leaf)
1834 Иначе
1834   Если (Inner.bConstruct)
1836     Вызывает ConstructValues(Inner.Property, static_cast<uint8*>(Items), Num, Stride)
1838   Иначе
1840     Вызывает MemzeroStrided(static_cast<uint8*>(Items), Num, Inner.Size, Stride)
```

<a id="sym-308189"></a>

## PlainProps::UE::DestroyStridedItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1845 · function

```
void PlainProps::UE::DestroyStridedItems(const InnerPropertyType & Inner,void * Items,uint64 Num,SIZE_T Stride)
```

AST · строки 1845–1853

```
1847 Если (InnerPropertyType::Kind == EMemberKind::Leaf)
1849 Иначе
1849   Если (Inner.bDestruct)
1851     Вызывает DestroyValues(Inner.Property, static_cast<uint8*>(Items), Num, Stride)
```

<a id="sym-308190"></a>

## PlainProps::UE::TLeafRangeSerializer::TLeafRangeSerializer

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1866 · function

```
PlainProps::UE::TLeafRangeSerializer::TLeafRangeSerializer(FMemberBinding In)
```

AST · строки 1866–1872

```
1867 Инициализирует — : InnerType(ToLeafType(In.InnermostType.AsLeaf())) , EnumId(In.InnermostId)
1870 Вызывает check(In.RangeBindings.IsEmpty())
1871 Вызывает check(InnerType.AsLeaf().Width == WidthOf(Size))
```

<a id="sym-308191"></a>

## PlainProps::UE::TLeafRangeSerializer::Cast

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1874 · function

```
EquivalentType PlainProps::UE::TLeafRangeSerializer::Cast(const void * In)
```

AST · строки 1874–1877

```
1876 Возвращает *static_cast<const EquivalentType*>(In)
```

<a id="sym-308192"></a>

## PlainProps::UE::TLeafRangeSerializer::MakeMemberSchema

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1879 · function

```
FMemberSchema PlainProps::UE::TLeafRangeSerializer::MakeMemberSchema() const
```

AST · строки 1879–1882

```
1881 Возвращает { FMemberType(DefaultRangeMax), InnerType, 1, EnumId, nullptr }
```

<a id="sym-308193"></a>

## PlainProps::UE::TLeafRangeSerializer::SpecMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1884 · function

```
FMemberSpec PlainProps::UE::TLeafRangeSerializer::SpecMember() const
```

AST · строки 1884–1887

```
1886 Возвращает DefaultRangeOf(FMemberSpec(InnerType, FOptionalInnerId(EnumId)))
```

<a id="sym-308194"></a>

## PlainProps::UE::TLeafRangeSerializer::SaveItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1889 · function

```
EquivalentType PlainProps::UE::TLeafRangeSerializer::SaveItem(const void * In,const FSaveContext &)
```

Возвращает результат Cast с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1889–1892

```
1891 Возвращает Cast(In)
```

<a id="sym-308195"></a>

## PlainProps::UE::TLeafRangeSerializer::LoadItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1894 · function

```
void PlainProps::UE::TLeafRangeSerializer::LoadItem(void * Dst,FByteReader & SrcBytes,FBitCacheReader & SrcBits,FOptionalSchemaId,const FLoadBatch &)
```

AST · строки 1894–1897

```
1896 Записывает в *static_cast<bool*>(Dst) значение SrcBits.GrabNext(SrcBytes)
```

<a id="sym-308196"></a>

## PlainProps::UE::TLeafRangeSerializer::LoadItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1899 · function

```
void PlainProps::UE::TLeafRangeSerializer::LoadItem(void * Dst,FByteReader & SrcBytes,FBitCacheReader &,FOptionalSchemaId,const FLoadBatch &)
```

AST · строки 1899–1902

```
1901 Записывает в *static_cast<EquivalentType*>(Dst) значение Cast(SrcBytes.GrabBytes(Size))
```

<a id="sym-308197"></a>

## PlainProps::UE::FStructRangeSerializer::FStructRangeSerializer

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1912 · function

```
PlainProps::UE::FStructRangeSerializer::FStructRangeSerializer(FMemberBinding Item)
```

AST · строки 1912–1917

```
1913 Инициализирует — : InnerType(Item.InnermostType.AsStruct()) , SaveId(Item.InnermostId.Get().AsStruct())
1916 Вызывает check(Item.RangeBindings.IsEmpty())
```

<a id="sym-308198"></a>

## PlainProps::UE::FStructRangeSerializer::MakeMemberSchema

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1919 · function

```
FMemberSchema PlainProps::UE::FStructRangeSerializer::MakeMemberSchema() const
```

AST · строки 1919–1922

```
1921 Возвращает { FMemberType(DefaultRangeMax), InnerType, 1, FInnerId(SaveId), nullptr }
```

<a id="sym-308199"></a>

## PlainProps::UE::FStructRangeSerializer::SpecMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1924 · function

```
FMemberSpec PlainProps::UE::FStructRangeSerializer::SpecMember() const
```

AST · строки 1924–1928

```
1927 Возвращает DefaultRangeOf(LowerCast(SaveId))
```

<a id="sym-308200"></a>

## PlainProps::UE::FStructRangeSerializer::SaveItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1930 · function

```
FBuiltStruct * PlainProps::UE::FStructRangeSerializer::SaveItem(const void * In,const FSaveContext & Ctx) const
```

Возвращает результат SaveStruct с аргументами In, SaveId, Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1930–1933

```
1932 Возвращает SaveStruct(In, SaveId, Ctx)
```

<a id="sym-308201"></a>

## PlainProps::UE::FStructRangeSerializer::LoadItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1935 · function

```
void PlainProps::UE::FStructRangeSerializer::LoadItem(void * Dst,FByteReader & SrcBytes,FBitCacheReader &,FOptionalSchemaId LoadId,const FLoadBatch & Batch) const
```

AST · строки 1935–1938

```
1937 Вызывает LoadStruct(Dst, FByteReader(SrcBytes.GrabSkippableSlice()), static_cast<FStructSchemaId>(LoadId.Get()), Batch)
```

<a id="sym-308202"></a>

## PlainProps::UE::FNestedRangeSerializer::FNestedRangeSerializer

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1951 · function

```
PlainProps::UE::FNestedRangeSerializer::FNestedRangeSerializer(FMemberBinding Item)
```

AST · строки 1951–1965

```
1952 Инициализирует — : InnermostSaveId(Item.InnermostId) , NumInners(IntCastChecked<uint16>(1 + Item.RangeBindings.Num())) , InnerBindings(Item.RangeBindings)
1956 Вызывает check(NumInners >= 2)
1957 Перебор — for (FRangeBinding Inner : Item.RangeBindings)
1959   Вызывает InnerTypes.Emplace(Inner.GetSizeType())
1960   Вызывает InnerBindTypes.Emplace(Inner.GetSizeType())
1962 Вызывает InnerTypes.Emplace(Item.InnermostType.IsStruct() ? FMemberType(Item.InnermostType.AsStruct()) : FMemberType(ToLeafType(Item.InnermostType.AsLeaf())))
1964 Вызывает InnerBindTypes.Emplace(Item.InnermostType)
```

<a id="sym-308203"></a>

## PlainProps::UE::FNestedRangeSerializer::MakeMemberSchema

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1967 · function

```
FMemberSchema PlainProps::UE::FNestedRangeSerializer::MakeMemberSchema() const
```

AST · строки 1967–1970

```
1969 Возвращает { FMemberType(DefaultRangeMax), InnerTypes[0], NumInners, InnermostSaveId, InnerTypes.GetData() }
```

<a id="sym-308204"></a>

## PlainProps::UE::FNestedRangeSerializer::SpecMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1972 · function

```
FMemberSpec PlainProps::UE::FNestedRangeSerializer::SpecMember() const
```

AST · строки 1972–1976

```
1975 Возвращает DefaultRangeOf(FMemberSpec(InnerTypes, InnermostSaveId))
```

<a id="sym-308205"></a>

## PlainProps::UE::FNestedRangeSerializer::SaveItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1978 · function

```
FBuiltRange * PlainProps::UE::FNestedRangeSerializer::SaveItem(const void * In,const FSaveContext & Ctx) const
```

AST · строки 1978–1982

```
1980 Объявляет — FRangeMemberBinding Member = { InnerBindTypes.GetData() + 1, InnerBindings.GetData(), NumInners - 1, InnermostSaveId, 0 };
1981 Возвращает SaveRange(In, Member, Ctx)
```

<a id="sym-308206"></a>

## PlainProps::UE::FNestedRangeSerializer::LoadItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 1984 · function

```
void PlainProps::UE::FNestedRangeSerializer::LoadItem(void * Dst,FByteReader & SrcBytes,FBitCacheReader & SrcBits,FOptionalSchemaId InnermostLoadId,const FLoadBatch & Batch) const
```

AST · строки 1984–1988

```
1986 Объявляет — FRangeLoadSchema Schema = { InnerTypes[1], InnermostLoadId, InnerTypes.GetData() + 2, Batch};
1987 Вызывает LoadRange(Dst, SrcBytes, SrcBits, DefaultRangeMax, Schema, InnerBindings)
```

<a id="sym-308207"></a>

## PlainProps::UE::AsSparseArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2001 · function

```
FScriptSparseArray & PlainProps::UE::AsSparseArray(FScriptSet & In)
```

Границы Ctags · строки 2001–2001

```
2001 Возвращает reinterpret_cast<FScriptSparseArray&>(In)
```

<a id="sym-308208"></a>

## PlainProps::UE::AsSparseArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2002 · function

```
FScriptSparseArray & PlainProps::UE::AsSparseArray(FScriptMap & In)
```

Границы Ctags · строки 2002–2002

```
2002 Возвращает reinterpret_cast<FScriptSparseArray&>(In)
```

<a id="sym-308209"></a>

## PlainProps::UE::GetContiguousSlice

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2005 · function

```
FExistingItemSlice PlainProps::UE::GetContiguousSlice(int32 Idx,const FScriptSparseArray & Elems,const uint8 * Data,SIZE_T Stride)
```

AST · строки 2005–2012

```
2007 Вызывает checkSlow(!Elems.IsEmpty())
2008 Объявляет — int32 Num = 1;
2009 Цикл — for (;!Elems.IsValidIndex(Idx); ++Idx)
2009   Вызывает checkSlow(Idx < Elems.GetMaxIndex())
2010 Цикл — for (; Elems.IsValidIndex(Idx + Num); ++Num)
2011 Возвращает { Data + NumBytes(Idx, Stride), static_cast<uint64>(Num) }
```

<a id="sym-308210"></a>

## PlainProps::UE::ReadSparseItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2015 · function

```
void PlainProps::UE::ReadSparseItems(FExistingItems & Dst,const FScriptSparseArray & Src,const FScriptSparseArrayLayout & Layout)
```

AST · строки 2015–2044

```
2017 Объявляет — const uint8* Data = static_cast<const uint8*>(Src.GetData(0, Layout));
2019 Если (Src.IsEmpty())
2021   Вызывает Dst.SetAll(nullptr, 0, Layout.Size)
2023 Иначе
2023   Если (FExistingItemSlice LastRead = Dst.Slice)
2026     Объявляет — int64 PriorBytesRead = static_cast<const uint8*>(LastRead.Data) - Data;
2027     Вызывает check(PriorBytesRead % Layout.Size == 0)
2028     Объявляет — int32 LastIdx = PriorBytesRead / Layout.Size;
2029     Объявляет — int32 NextIdx = LastIdx + LastRead.Num + /* skip one known invalid */ 1;
2030     Вызывает check(NextIdx < Src.GetMaxIndex())
2031     Записывает в Dst.Slice значение GetContiguousSlice(NextIdx, Src, Data, Layout.Size)
2033   Иначе
2033     Если (Src.IsCompact())
2035       Вызывает Dst.SetAll(Data, static_cast<uint64>(Src.Num()), Layout.Size)
2037     Иначе
2040       Записывает в Dst.NumTotal значение Src.Num()
2041       Записывает в Dst.Stride значение Layout.Size
2042       Записывает в Dst.Slice значение GetContiguousSlice(0, Src, Data, Layout.Size)
```

<a id="sym-308211"></a>

## PlainProps::UE::IsCompact

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2048 · function

```
bool PlainProps::UE::IsCompact(const ScriptSet & Set)
```

AST · строки 2048–2051

```
2050 Возвращает Set.NumUnchecked() == Set.GetMaxIndex()
```

<a id="sym-308212"></a>

## PlainProps::UE::SetNumUninitialized

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2056 · function

```
uint8 * PlainProps::UE::SetNumUninitialized(ScriptType & Dst,const LayoutType & Layout,uint64 Num)
```

AST · строки 2056–2067

```
2058 Вызывает check(Dst.IsEmpty())
2059 Вызывает Dst.Empty(static_cast<int32>(Num), Layout)
2060 Цикл — for (uint64 Idx = 0; Idx < Num; ++Idx)
2062   Вызывает Dst.AddUninitialized(Layout)
2064 Вызывает check(IsCompact(Dst))
2066 Возвращает static_cast<uint8*>(Dst.GetData(0, Layout))
```

<a id="sym-308213"></a>

## PlainProps::UE::TSubSetIterator::TSubSetIterator

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2081 · function

```
PlainProps::UE::TSubSetIterator::TSubSetIterator(const LayoutType & InLayout,const ScriptType & InSet,const TBitArray<> & InSubset)
```

AST · строки 2081–2087

```
2082 Инициализирует — : Layout(InLayout) , Set(InSet) , Subset(InSubset) , Max(InSet.GetMaxIndex()) , Idx(Max > 0 ? Subset.Find(true) : INDEX_NONE)
2087 Пустое тело функции.
```

<a id="sym-308214"></a>

## PlainProps::UE::TSubSetIterator::operator bool

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2089 · function

```
PlainProps::UE::TSubSetIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Idx и правого операнда INDEX_NONE.

Границы Ctags · строки 2089–2089

```
2089 Возвращает Idx != INDEX_NONE
```

<a id="sym-308215"></a>

## PlainProps::UE::TSubSetIterator::operator *

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2090 · function

```
const void * PlainProps::UE::TSubSetIterator::operator *() const
```

Возвращает результат Set.GetData с аргументами Idx, Layout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2090–2090

```
2090 Возвращает Set.GetData(Idx, Layout)
```

<a id="sym-308216"></a>

## PlainProps::UE::TSubSetIterator::operator ++

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2091 · function

```
void PlainProps::UE::TSubSetIterator::operator ++()
```

AST · строки 2091–2091

```
2091 Записывает в Idx значение ++Idx < Max ? Subset.FindFrom(true, Idx) : INDEX_NONE
```

<a id="sym-308217"></a>

## PlainProps::UE::TSubSetIterator::CountNum

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2092 · function

```
uint32 PlainProps::UE::TSubSetIterator::CountNum() const
```

Возвращает результат Subset.CountSetBits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2092–2092

```
2092 Возвращает Subset.CountSetBits()
```

<a id="sym-308218"></a>

## PlainProps::UE::SaveAll

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2097 · function

```
FTypedRange PlainProps::UE::SaveAll(const ScriptType & Set,const LayoutType & Layout,const SerializerType & Serializer,const FSaveContext & Ctx)
```

AST · строки 2097–2113

```
2099 Если (Set.IsEmpty())
2101   Возвращает { Serializer.MakeMemberSchema(), nullptr }
2104 Объявляет — typename SerializerType::RangeSaver Range(Ctx.Scratch, static_cast<uint64>(Set.Num()));
2105 Цикл — for (int32 Idx = 0, Max = Set.GetMaxIndex(); Idx < Max; ++Idx)
2107   Если (Set.IsValidIndex(Idx))
2109     Вызывает Range.AddItem(Serializer.SaveItem(Set.GetData(Idx, Layout), Ctx))
2112 Возвращает Range.Finalize(Serializer.MakeMemberSchema())
```

<a id="sym-308219"></a>

## PlainProps::UE::SaveSome

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2117 · function

```
FTypedRange PlainProps::UE::SaveSome(SubSetIteratorType & It,const SerializerType & Serializer,const FSaveContext & Ctx)
```

AST · строки 2117–2125

```
2119 Объявляет — typename SerializerType::RangeSaver Range(Ctx.Scratch, It.CountNum());
2120 Цикл — for (; It; ++It)
2122   Вызывает Range.AddItem(Serializer.SaveItem(*It, Ctx))
2124 Возвращает Range.Finalize(Serializer.MakeMemberSchema())
```

<a id="sym-308220"></a>

## PlainProps::UE::SaveSetDelta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2128 · function

```
void PlainProps::UE::SaveSetDelta(const BindingType & Binding,FMemberBuilder & Dst,const ScriptType & Src,const ScriptType * Default,const FSaveContext & Ctx)
```

AST · строки 2128–2167

```
2130 Если (!Default)
2132   Вызывает Dst.AddRange(GUE.Members.Assign, SaveAll(Src, Binding.Layout, Binding.GetItemRange(), Ctx))
2134 Иначе
2134   Если (Default->IsEmpty())
2136     Если (!Src.IsEmpty())
2138       Вызывает Dst.AddRange(GUE.Members.Insert, SaveAll(Src, Binding.Layout, Binding.GetItemRange(), Ctx))
2141   Иначе
2141     Если (Src.IsEmpty())
2143       Вызывает Dst.AddRange(GUE.Members.Remove, SaveAll(*Default, Binding.Layout, Binding.GetKeyRange(), Ctx))
2145     Иначе
2147       Объявляет — TBitArray<> RemoveIds(false, Default->GetMaxIndex());
2148       Цикл — for (int32 Idx = 0, Max = Default->GetMaxIndex(); Idx < Max; ++Idx)
2150         Записывает в RemoveIds[Idx] значение Default->IsValidIndex(Idx) && !Binding.HasKey(Src, Default->GetData(Idx, Binding.Layout))
2152       Если (typename BindingType::SubSetIterator Removed{Binding.Layout, *Default, RemoveIds})
2154         Вызывает Dst.AddRange(GUE.Members.Remove, SaveSome(Removed, Binding.GetKeyRange(), Ctx))
2157       Объявляет — TBitArray<> InsertIds(false, Src.GetMaxIndex());
2158       Цикл — for (int32 Idx = 0, Max = Src.GetMaxIndex(); Idx < Max; ++Idx)
2160         Записывает в InsertIds[Idx] значение Src.IsValidIndex(Idx) && !Binding.HasItem(*Default, Src.GetData(Idx, Binding.Layout))
2162       Если (typename BindingType::SubSetIterator Inserted{Binding.Layout, Src, InsertIds})
2164         Вызывает Dst.AddRange(GUE.Members.Insert, SaveSome(Inserted, Binding.GetItemRange(), Ctx))
```

<a id="sym-308221"></a>

## PlainProps::UE::SaveSetOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2170 · function

```
void PlainProps::UE::SaveSetOverrides(const BindingType & Binding,FMemberBuilder & Dst,const ScriptType & Src,const ScriptType * Default,const FSaveContext & Ctx,const FOverriddenPropertySet * Overrides)
```

AST · строки 2170–2206

```
2173 Если (Overrides && Default)
2175   Объявляет — TBitArray<> RemoveIds(false, Default->GetMaxIndex());
2176   Объявляет — TBitArray<> InsertIds(false, Src.GetMaxIndex());
2177   Объявляет — TBitArray<> ModifyIds(false, Src.GetMaxIndex());
2178   Объявляет — bool bIsFullyReplaced = false;
2180   Вызывает Binding.SaveOverrides(Dst, Src, *Default, *Overrides, RemoveIds, InsertIds, ModifyIds, bIsFullyReplaced)
2182   Если (bIsFullyReplaced)
2184     Вызывает Dst.AddRange(GUE.Members.Assign, SaveAll(Src, Binding.Layout, Binding.GetItemRange(), Ctx))
2186   Иначе
2188     Если (typename BindingType::SubSetIterator Removed{ Binding.Layout, *Default, RemoveIds })
2190       Вызывает Dst.AddRange(GUE.Members.Remove, SaveSome(Removed, Binding.GetKeyRange(), Ctx))
2192     Если (typename BindingType::SubSetIterator Inserted{ Binding.Layout, Src, InsertIds })
2194       Вызывает Dst.AddRange(GUE.Members.Insert, SaveSome(Inserted, Binding.GetItemRange(), Ctx))
2196     Если (typename BindingType::SubSetIterator Modified{ Binding.Layout, Src, ModifyIds })
2198       Вызывает Dst.AddRange(GUE.Members.Modify, SaveSome(Modified, Binding.GetItemRange(), Ctx))
2202 Иначе
2204   Вызывает SaveSetDelta(Binding, Dst, Src, Default, Ctx)
```

<a id="sym-308222"></a>

## PlainProps::UE::InsertSetItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2209 · function

```
void PlainProps::UE::InsertSetItems(const BindingType & Binding,ScriptType & Dst,FRangeLoadView Items)
```

AST · строки 2209–2220

```
2212 Если (Dst.IsEmpty())
2214   Вызывает Binding.AssignEmpty(Dst, Items)
2216 Иначе
2218   Вызывает Binding.InsertNonEmpty(Dst, Items)
```

<a id="sym-308223"></a>

## PlainProps::UE::LoadSetDelta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2223 · function

```
void PlainProps::UE::LoadSetDelta(const BindingType & Binding,ScriptType & Dst,FStructLoadView Src,FOverriddenPropertySet * Overrides=nullptr)
```

AST · строки 2223–2261

```
2225 Объявляет — FMemberLoader Members(Src);
2226 Объявляет — FOptionalMemberId Name = Members.PeekName();
2227 Объявляет — FRangeLoadView Range = Members.GrabRange();
2228 Если (Name == GUE.Members.Insert)
2230   Вызывает InsertSetItems(Binding, Dst, Range)
2232   Вызывает Binding.RestoreOverrides(Dst, Range, Overrides, EOverriddenPropertyOperation::Add)
2234 Иначе
2234   Если (Name == GUE.Members.Assign)
2236     Вызывает Binding.DestroyAll(Dst)
2237     Вызывает Dst.Empty(Dst.Max(), Binding.Layout)
2238     Вызывает Binding.AssignEmpty(Dst, Range)
2240     Вызывает Binding.RestoreOverrides(Dst, Range, Overrides, EOverriddenPropertyOperation::Replace)
2242   Иначе
2242     Если (Name == GUE.Members.Remove)
2244       Вызывает Binding.RestoreOverrides(Dst, Range, Overrides, EOverriddenPropertyOperation::Remove)
2246       Вызывает Binding.Remove(Dst, Range)
2247       Если (Members.HasMore())
2249         Вызывает checkSlow(Members.PeekNameUnchecked() == GUE.Members.Insert)
2250         Вызывает InsertSetItems(Binding, Dst, Members.GrabRange())
2253     Иначе
2255       Вызывает checkSlow(Name == GUE.Members.Modify)
2257       Вызывает Binding.RestoreOverrides(Dst, Range, Overrides, EOverriddenPropertyOperation::Modified)
2260 Вызывает checkSlow(!Members.HasMore())
```

<a id="sym-308224"></a>

## PlainProps::UE::DiffSet

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2264 · function

```
bool PlainProps::UE::DiffSet(const BindingType & Binding,const ScriptType & A,const ScriptType & B)
```

AST · строки 2264–2283

```
2266 Если (A.NumUnchecked() != B.NumUnchecked())
2268   Возвращает true
2271 Если (A.NumUnchecked() > 0)
2273   Цикл — for (int32 IdxA = 0, MaxA = A.GetMaxIndex(); IdxA < MaxA; ++IdxA)
2275     Если (A.IsValidIndex(IdxA) && !Binding.HasItem(B, A.GetData(IdxA, Binding.Layout)))
2277       Возвращает true
2282 Возвращает false
```

<a id="sym-308225"></a>

## PlainProps::UE::DiffMap

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2287 · function

```
bool PlainProps::UE::DiffMap(const BindingType & Binding,const ScriptType & A,const ScriptType & B,FDiffContext & Ctx)
```

AST · строки 2287–2339

```
2289 Объявляет — auto VerifyDebugDiff = [&Binding, &A, &B](bool bDebugDiff) -> bool { #if DO_CHECK bool bActualDiff = DiffSet<BindingType, ScriptType>(Binding, A, B); check(bDebugDiff == bActualDiff); return bActualDiff; #else return bDebugDiff; #endif };
2300 Если (A.NumUnchecked() != B.NumUnchecked())
2302   Возвращает VerifyDebugDiff(true)
2305 Если (A.NumUnchecked() > 0)
2307   Цикл — for (int32 IdxA = 0, MaxA = A.GetMaxIndex(); IdxA < MaxA; ++IdxA)
2309     Если (!A.IsValidIndex(IdxA))
2311       Переходит к следующей итерации — continue;
2313     Объявляет — const void* KeyA = A.GetData(IdxA, Binding.Layout);
2314     Объявляет — int32 IdxB = Binding.FindKey(B, KeyA);
2315     Если (IdxB == INDEX_NONE)
2317       Возвращает VerifyDebugDiff(true)
2320     Объявляет — const void* PairA = KeyA;
2321     Объявляет — const void* PairB = B.GetData(IdxB, Binding.Layout);
2322     Объявляет — FBindId ValueId = Binding.PairRange.SaveId;
2324     Если (DiffStructs(PairA, PairB, ValueId, Ctx))
2326       Возвращает VerifyDebugDiff(true)
2331     Если (!Binding.HasItem(B, PairA))
2333       Возвращает VerifyDebugDiff(true)
2338 Возвращает VerifyDebugDiff(false)
```

<a id="sym-308226"></a>

## PlainProps::UE::DiffMap::__anoncd4b99730902

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2290 · function

```
bool PlainProps::UE::DiffMap::__anoncd4b99730902(bool bDebugDiff)
```

Лямбда AST · строки 2290–2298

```
2289 Захват лямбды — [&Binding, &A, &B]
2291 Ветка препроцессора — #if DO_CHECK
2292   Объявляет — bool bActualDiff = DiffSet<BindingType, ScriptType>(Binding, A, B);
2293   Вызывает check(bDebugDiff == bActualDiff)
2294   Возвращает bActualDiff
2295   Ветка препроцессора — #else
2296     Возвращает bDebugDiff
```

<a id="sym-308227"></a>

## PlainProps::UE::TSetPropertyBinding::GetKeyRange

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2355 · function

```
const TPropertyRangeSerializer<ElemKind> & PlainProps::UE::TSetPropertyBinding::GetKeyRange() const
```

Границы Ctags · строки 2355–2355

```
2355 Возвращает Range
```

<a id="sym-308228"></a>

## PlainProps::UE::TSetPropertyBinding::GetItemRange

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2356 · function

```
const TPropertyRangeSerializer<ElemKind> & PlainProps::UE::TSetPropertyBinding::GetItemRange() const
```

Границы Ctags · строки 2356–2356

```
2356 Возвращает Range
```

<a id="sym-308229"></a>

## PlainProps::UE::TSetPropertyBinding::TSetPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2358 · function

```
PlainProps::UE::TSetPropertyBinding::TSetPropertyBinding(FSetProperty * In,FMemberBinding Elem)
```

AST · строки 2358–2366

```
2359 Инициализирует — : IItemRangeBinding(GUE.Typenames.Set) , Layout(In->SetLayout) , Inner(In->ElementProp) , Range(Elem)
2364 Вызывает check(Layout.Size == GetStride())
2365 Вызывает check(Inner.bHashable)
```

<a id="sym-308230"></a>

## PlainProps::UE::TSetPropertyBinding::DeclareCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2368 · function

```
FStructDeclarationPtr PlainProps::UE::TSetPropertyBinding::DeclareCustom(FDeclId Id) const
```

AST · строки 2368–2373

```
2370 Объявляет — FMemberId Members[] = { GUE.Members.Assign, GUE.Members.Remove, GUE.Members.Insert };
2371 Объявляет — FMemberSpec RangeSpec = Range.SpecMember();
2372 Возвращает Declare({Id, NoId, 0, EMemberPresence::AllowSparse, Members, {RangeSpec, RangeSpec, RangeSpec}})
```

<a id="sym-308231"></a>

## PlainProps::UE::TSetPropertyBinding::GetStride

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2376 · function

```
SIZE_T PlainProps::UE::TSetPropertyBinding::GetStride() const
```

Возвращает результат sizeof с аргументами LeafType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2376–2376

```
2376 Возвращает sizeof(LeafType)
```

<a id="sym-308232"></a>

## PlainProps::UE::TSetPropertyBinding::GetStride

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2378 · function

```
SIZE_T PlainProps::UE::TSetPropertyBinding::GetStride() const
```

Возвращает результат sizeof с аргументами TSparseSetElement<LeafType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2378–2378

```
2378 Возвращает sizeof(TSparseSetElement<LeafType>)
```

<a id="sym-308233"></a>

## PlainProps::UE::TSetPropertyBinding::GetStride

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2380 · function

```
SIZE_T PlainProps::UE::TSetPropertyBinding::GetStride() const
```

AST · строки 2380–2380

```
2380 Возвращает Layout.Size
```

<a id="sym-308234"></a>

## PlainProps::UE::TSetPropertyBinding::FindIndex

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2382 · function

```
int32 PlainProps::UE::TSetPropertyBinding::FindIndex(const FScriptSet & Set,const void * Elem) const
```

AST · строки 2382–2385

```
2384 Возвращает Set.FindIndex(Elem, Layout, MakeHashFn(Inner), MakeIdenticalFn(Inner))
```

<a id="sym-308235"></a>

## PlainProps::UE::TSetPropertyBinding::RemoveElem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2388 · function

```
void PlainProps::UE::TSetPropertyBinding::RemoveElem(FScriptSet & Set,const void * Elem) const
```

AST · строки 2388–2397

```
2390 Если (int32 Idx = FindIndex(Set, Elem); Idx != INDEX_NONE)
2392   Вызывает Set.RemoveAt(Idx, Layout, MakeHashFn(Inner), [this](void* Data) { Inner.DestroyItem(Data); })
```

<a id="sym-308236"></a>

## PlainProps::UE::TSetPropertyBinding::RemoveElem::__anoncd4b99730a02

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2393 · function

```
PlainProps::UE::TSetPropertyBinding::RemoveElem::__anoncd4b99730a02(void* Data)
```

Лямбда AST · строки 2393–2395

```
2392 Захват лямбды — [this]
2394 Вызывает Inner.DestroyItem(Data)
```

<a id="sym-308237"></a>

## PlainProps::UE::TSetPropertyBinding::DestroyElem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2399 · function

```
void PlainProps::UE::TSetPropertyBinding::DestroyElem(FScriptSet & Set,int32 Idx) const
```

AST · строки 2399–2402

```
2401 Вызывает Inner.DestroyItem(Set.GetData(Idx, Layout))
```

<a id="sym-308238"></a>

## PlainProps::UE::TSetPropertyBinding::RemoveElem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2404 · function

```
void PlainProps::UE::TSetPropertyBinding::RemoveElem(FScriptSet & Set,const void * Elem) const
```

AST · строки 2404–2411

```
2406 Если (int32 Idx = FindIndex(Set, Elem); Idx != INDEX_NONE)
2408   Вызывает DestroyElem(Set, Idx)
2409   Вызывает Set.RemoveAt(Idx, Layout)
```

<a id="sym-308239"></a>

## PlainProps::UE::TSetPropertyBinding::HasItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2414 · function

```
bool PlainProps::UE::TSetPropertyBinding::HasItem(const FScriptSet & Set,const void * Elem) const
```

AST · строки 2414–2417

```
2416 Возвращает FindIndex(Set, Elem) != INDEX_NONE
```

<a id="sym-308240"></a>

## PlainProps::UE::TSetPropertyBinding::HasKey

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2419 · function

```
bool PlainProps::UE::TSetPropertyBinding::HasKey(const FScriptSet & Set,const void * Elem) const
```

Возвращает результат HasItem с аргументами Set, Elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2419–2422

```
2421 Возвращает HasItem(Set, Elem)
```

<a id="sym-308241"></a>

## PlainProps::UE::TSetPropertyBinding::DestroyAll

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2424 · function

```
void PlainProps::UE::TSetPropertyBinding::DestroyAll(FScriptSet & Set) const
```

AST · строки 2424–2424

```
2424 Пустое тело функции.
```

<a id="sym-308242"></a>

## PlainProps::UE::TSetPropertyBinding::DestroyAll

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2425 · function

```
void PlainProps::UE::TSetPropertyBinding::DestroyAll(FScriptSet & Set) const
```

AST · строки 2425–2444

```
2427 Объявляет — uint8* It = static_cast<uint8*>(Set.GetData(0, Layout));
2428 Объявляет — SIZE_T Stride = GetStride();
2429 Если (IsCompact(Set))
2431   Вызывает DestroyStridedItems(Inner, It, Set.NumUnchecked(), Stride)
2433 Иначе
2435   Цикл — for (int32 Idx = 0, Max = Set.GetMaxIndex(); Idx < Max; ++Idx)
2437     Если (Set.IsValidIndex(Idx))
2439       Вызывает DestroyValue(Inner.Property, It)
2441     Обновляет It операцией += с Stride
```

<a id="sym-308243"></a>

## PlainProps::UE::TSetPropertyBinding::RestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2446 · function

```
void PlainProps::UE::TSetPropertyBinding::RestoreOverrides(const FScriptSet & Set,FRangeLoadView Items,FOverriddenPropertySet * Overrides,EOverriddenPropertyOperation Operation) const
```

AST · строки 2446–2448

```
2447 Пустое тело функции.
```

<a id="sym-308244"></a>

## PlainProps::UE::TSetPropertyBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2450 · function

```
void PlainProps::UE::TSetPropertyBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 2450–2458

```
2452 Ветка препроцессора — #if UE_USE_COMPACT_SET_AS_DEFAULT
2453   Объявляет — const FScriptSet& Set = Ctx.Request.GetRange<FScriptSet>();
2454   Вызывает Ctx.Items.SetAll(Set.GetData(0, Layout), Set.Num(), Layout.Size)
2455   Ветка препроцессора — #else
2456     Вызывает ReadSparseItems(/* out */ Ctx.Items, Ctx.Request.GetRange<FScriptSparseArray>(), Layout.SparseArrayLayout)
```

<a id="sym-308245"></a>

## PlainProps::UE::TSetPropertyBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2460 · function

```
void PlainProps::UE::TSetPropertyBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 2460–2482

```
2462 Объявляет — FScriptSet& Set = Ctx.Request.GetRange<FScriptSet>();
2463 Объявляет — int32 NewNum = static_cast<int32>(Ctx.Request.NumTotal());
2465 Если (Ctx.Request.IsFirstCall())
2467   Вызывает DestroyAll(Set)
2468   Вызывает Set.Empty(NewNum, Layout)
2469   Если (NewNum)
2471     Объявляет — uint8* Items = SetNumUninitialized(Set, Layout, NewNum);
2472     Вызывает InitStridedItems(Inner, Items, NewNum, GetStride())
2473     Вызывает Ctx.Items.Set(Items, Ctx.Request.NumTotal(), GetStride())
2474     Вызывает Ctx.Items.RequestFinalCall()
2477 Иначе
2479   Вызывает check(Ctx.Request.IsFinalCall())
2480   Вызывает Set.Rehash(Layout, MakeHashFn(Inner))
```

<a id="sym-308246"></a>

## PlainProps::UE::TSetPropertyBinding::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2484 · function

```
void PlainProps::UE::TSetPropertyBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 2484–2487

```
2486 Вызывает SaveSetDelta(*this, Dst, *static_cast<const FScriptSet*>(Src), static_cast<const FScriptSet*>(Base.Get()), Ctx)
```

<a id="sym-308247"></a>

## PlainProps::UE::TSetPropertyBinding::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2489 · function

```
void PlainProps::UE::TSetPropertyBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 2489–2493

```
2491 Вызывает check(Method == ECustomLoadMethod::Assign)
2492 Вызывает LoadSetDelta(*this, *static_cast<FScriptSet*>(Dst), Src)
```

<a id="sym-308248"></a>

## PlainProps::UE::TSetPropertyBinding::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2495 · function

```
bool PlainProps::UE::TSetPropertyBinding::DiffCustom(const void * A,const void * B,const FBindContext &) const
```

AST · строки 2495–2498

```
2497 Возвращает DiffSet(*this, *static_cast<const FScriptSet*>(A), *static_cast<const FScriptSet*>(B))
```

<a id="sym-308249"></a>

## PlainProps::UE::TSetPropertyBinding::AssignEmpty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2501 · function

```
void PlainProps::UE::TSetPropertyBinding::AssignEmpty(FScriptSet & Dst,FRangeLoadView Src) const
```

AST · строки 2501–2534

```
2503 Объявляет — SIZE_T Stride = GetStride();
2504 Объявляет — uint8* It = SetNumUninitialized(Dst, Layout, Src.Num());
2505 Вызывает InitStridedItems(Inner, It, Src.Num(), Stride)
2507 Если (bLeaves)
2509   Перебор — for (LeafType Item : CastAs<LeafType>(Src.AsLeaves()))
2511     Записывает в *reinterpret_cast<LeafType*>(It) значение Item
2512     Обновляет It операцией += с Stride
2515 Иначе
2515   Если (ElemKind == EPropertyKind::Range)
2517     Объявляет — TConstArrayView<FRangeBinding> InnerBindings = Range.InnerBindings;
2518     Перебор — for (FRangeLoadView Item : Src.AsRanges())
2520       Вызывает LoadRange(It, Item, InnerBindings)
2521       Обновляет It операцией += с Stride
2524   Иначе
2526     Перебор — for (FStructLoadView Item : Src.AsStructs())
2528       Вызывает LoadStruct(It, Item)
2529       Обновляет It операцией += с Stride
2533 Вызывает Dst.Rehash(Layout, MakeHashFn(Inner))
```

<a id="sym-308250"></a>

## PlainProps::UE::TSetPropertyBinding::InsertNonEmpty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2537 · function

```
void PlainProps::UE::TSetPropertyBinding::InsertNonEmpty(FScriptSet & Dst,FRangeLoadView Src) const
```

AST · строки 2537–2552

```
2539 Объявляет — auto HashFn = MakeHashFn(Inner);
2541 Перебор — for (LeafType Item : CastAs<LeafType>(Src.AsLeaves()))
2543   Если (!HasItem(Dst, &Item))
2545     Объявляет — void* Elem = Dst.GetData(Dst.AddUninitialized(Layout), Layout);
2546     Записывает в *static_cast<LeafType*>(Elem) значение Item
2547     Вызывает Dst.CommitLastUninitialized(Layout, HashFn)
2551 Вызывает Dst.CommitAllUninitialized(Layout, HashFn)
```

<a id="sym-308251"></a>

## PlainProps::UE::TSetPropertyBinding::AddItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2554 · function

```
void * PlainProps::UE::TSetPropertyBinding::AddItem(FScriptSet & Dst,int32 & OutIdx) const
```

AST · строки 2554–2560

```
2556 Записывает в OutIdx значение Dst.AddUninitialized(Layout)
2557 Объявляет — void* Out = Dst.GetData(OutIdx, Layout);
2558 Вызывает Inner.InitItem(Out)
2559 Возвращает Out
```

<a id="sym-308252"></a>

## PlainProps::UE::TSetPropertyBinding::InsertNonEmpty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2563 · function

```
void PlainProps::UE::TSetPropertyBinding::InsertNonEmpty(FScriptSet & Dst,FRangeLoadView Src) const
```

AST · строки 2563–2605

```
2565 Объявляет — auto HashFn = MakeHashFn(Inner);
2569 Объявляет — const int32 OldNum = Dst.NumUnchecked();
2570 Объявляет — int32 TmpIdx;
2571 Объявляет — void* Tmp = AddItem(Dst, /* out */ TmpIdx);
2572 Если (ElemKind == EPropertyKind::Range)
2574   Объявляет — TConstArrayView<FRangeBinding> InnerBindings = Range.InnerBindings;
2575   Перебор — for (FRangeLoadView Item : Src.AsRanges())
2577     Вызывает LoadRange(Tmp, Item, InnerBindings)
2578     Если (!HasItem(Dst, Tmp))
2580       Вызывает Dst.CommitLastUninitialized(Layout, HashFn)
2581       Записывает в Tmp значение AddItem(Dst, /* out */ TmpIdx)
2585 Иначе
2587   Перебор — for (FStructLoadView Item : Src.AsStructs())
2589     Вызывает LoadStruct(Tmp, Item)
2590     Если (!HasItem(Dst, Tmp))
2592       Вызывает Dst.CommitLastUninitialized(Layout, HashFn)
2593       Записывает в Tmp значение AddItem(Dst, /* out */ TmpIdx)
2598 Вызывает Inner.DestroyItem(Tmp)
2599 Вызывает Dst.RemoveAtUninitialized(Layout, TmpIdx)
2601 Если (Dst.NumUnchecked() != OldNum)
2603   Вызывает Dst.CommitAllUninitialized(Layout, HashFn)
```

<a id="sym-308253"></a>

## PlainProps::UE::TSetPropertyBinding::Remove

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2607 · function

```
void PlainProps::UE::TSetPropertyBinding::Remove(FScriptSet & Dst,FRangeLoadView Src) const
```

AST · строки 2607–2613

```
2609 Перебор — for (LeafType Item : CastAs<LeafType>(Src.AsLeaves()))
2611   Вызывает RemoveElem(Dst, &Item)
```

<a id="sym-308254"></a>

## PlainProps::UE::TSetPropertyBinding::Remove

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2615 · function

```
void PlainProps::UE::TSetPropertyBinding::Remove(FScriptSet & Dst,FRangeLoadView Src) const
```

AST · строки 2615–2641

```
2617 Объявляет — TArray<uint8, TInlineAllocator<64>> Buffer;
2618 Вызывает Buffer.SetNumUninitialized(Inner.Size)
2619 Вызывает Inner.InitItem(Buffer.GetData())
2620 Объявляет — void* Tmp = Buffer.GetData();
2622 Если (ElemKind == EPropertyKind::Range)
2624   Объявляет — TConstArrayView<FRangeBinding> Inners = Range.InnerBindings;
2625   Перебор — for (FRangeLoadView Item : Src.AsRanges())
2627     Вызывает LoadRange(Tmp, Item, Inners)
2628     Вызывает RemoveElem(Dst, Tmp)
2631 Иначе
2633   Перебор — for (FStructLoadView Item : Src.AsStructs())
2635     Вызывает LoadStruct(Tmp, Item)
2636     Вызывает RemoveElem(Dst, Tmp)
2640 Вызывает Inner.DestroyItem(Tmp)
```

<a id="sym-308255"></a>

## PlainProps::UE::TSetPropertyBinding::DestroyRemoved

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2643 · function

```
void PlainProps::UE::TSetPropertyBinding::DestroyRemoved(FScriptSet & Dst,int32 Idx) const
```

AST · строки 2643–2649

```
2645 Вызывает checkSlow(Idx < Dst.GetMaxIndex())
2646 Вызывает checkSlow(!Dst.IsValidIndex(Idx))
2647 Объявляет — void* Elem = Dst.GetData(Idx, Layout);
2648 Вызывает Inner.DestroyItem(Elem)
```

<a id="sym-308256"></a>

## PlainProps::UE::FSetBindings::BindNew

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2659 · function

```
void PlainProps::UE::FSetBindings::BindNew(FSetProperty * Property,FMemberBinding Elem,FBothStructId Both)
```

AST · строки 2659–2664

```
2662 Объявляет — TSetPropertyBinding<ItemKind>* Leak = new TSetPropertyBinding<ItemKind>(Property, Elem);
2663 Вызывает GUE.Customs.BindStruct(Both.BindId, *Leak, Leak->DeclareCustom(Both.DeclId), {})
```

<a id="sym-308257"></a>

## PlainProps::UE::FSetBindings::DeltaBindNew

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2666 · function

```
void PlainProps::UE::FSetBindings::DeltaBindNew(FSetProperty * Property,FMemberBinding Elem,FBothStructId Both)
```

AST · строки 2666–2681

```
2668 Выбор ветви — switch (GetPropertyKind(Elem))
2670   Ветка EPropertyKind::Range
2670     Вызывает BindNew<EPropertyKind::Range >(Property, Elem, Both)
2670     Выходит из ближайшего цикла или switch — break;
2671   Ветка EPropertyKind::Struct
2671     Вызывает BindNew<EPropertyKind::Struct>(Property, Elem, Both)
2671     Выходит из ближайшего цикла или switch — break;
2672   Ветка EPropertyKind::Bool
2672     Вызывает BindNew<EPropertyKind::Bool >(Property, Elem, Both)
2672     Выходит из ближайшего цикла или switch — break;
2673   Ветка EPropertyKind::U8
2673     Вызывает BindNew<EPropertyKind::U8 >(Property, Elem, Both)
2673     Выходит из ближайшего цикла или switch — break;
2674   Ветка EPropertyKind::U16
2674     Вызывает BindNew<EPropertyKind::U16 >(Property, Elem, Both)
2674     Выходит из ближайшего цикла или switch — break;
2675   Ветка EPropertyKind::U32
2675     Вызывает BindNew<EPropertyKind::U32 >(Property, Elem, Both)
2675     Выходит из ближайшего цикла или switch — break;
2676   Ветка EPropertyKind::U64
2676     Вызывает BindNew<EPropertyKind::U64 >(Property, Elem, Both)
2676     Выходит из ближайшего цикла или switch — break;
2677   Ветка EPropertyKind::F32
2677     Вызывает BindNew<EPropertyKind::F32 >(Property, Elem, Both)
2677     Выходит из ближайшего цикла или switch — break;
2678   Ветка EPropertyKind::F64
2678     Вызывает BindNew<EPropertyKind::F64 >(Property, Elem, Both)
2678     Выходит из ближайшего цикла или switch — break;
2679   Ветка default
2679     Вызывает check(false)
2679     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-308258"></a>

## PlainProps::UE::FSetBindings::Bind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2684 · function

```
FBindId PlainProps::UE::FSetBindings::Bind(FSetProperty * Property,FMemberBinding Elem)
```

AST · строки 2684–2707

```
2686 Вызывает check(Elem.Offset == 0)
2687 Если (const FBindId* BindId = Bindings.Find(FParameterBinding(Elem)))
2689   Возвращает *BindId
2693 Объявляет — FBothType Param = Elem.IndexParameterName(GUE.Names);
2694 Объявляет — FType BindType = FType{ GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.Set, MakeArrayView(&Param.BindType, 1))) };
2695 Объявляет — FType DeclType = Param.IsLowered() ? FType{ GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.Set, MakeArrayView(&Param.DeclType, 1))) } : BindType;
2698 Объявляет — FBindId BindId = GUE.Names.IndexBindId(BindType);
2699 Объявляет — FDeclId DeclId = Param.IsLowered() ? GUE.Names.IndexDeclId(DeclType) : LowerCast(BindId);
2701 Вызывает DeltaBindNew(Property, Elem, {BindId, DeclId})
2702 Если (Elem.RangeBindings.Num())
2704   Записывает в Elem.RangeBindings значение GRanges.Clone(Elem.RangeBindings)
2706 Возвращает Bindings.Emplace(Elem, BindId)
```

<a id="sym-308259"></a>

## PlainProps::UE::TMapPropertyItemBinding::TMapPropertyItemBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2721 · function

```
PlainProps::UE::TMapPropertyItemBinding::TMapPropertyItemBinding(FMapProperty * In)
```

AST · строки 2721–2729

```
2722 Инициализирует — : IItemRangeBinding(GUE.Typenames.Map) , Layout(In->MapLayout) , InnerKey(In->KeyProp) , InnerValue(In->ValueProp)
2727 Вызывает check(InnerKey.Size <= static_cast<uint64>(Layout.ValueOffset))
2728 Вызывает check(InnerValue.Size <= static_cast<uint64>(Layout.SetLayout.Size - Layout.ValueOffset))
```

<a id="sym-308260"></a>

## PlainProps::UE::TMapPropertyItemBinding::GetStride

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2731 · function

```
SIZE_T PlainProps::UE::TMapPropertyItemBinding::GetStride() const
```

AST · строки 2731–2731

```
2731 Возвращает Layout.SetLayout.Size
```

<a id="sym-308261"></a>

## PlainProps::UE::TMapPropertyItemBinding::InitMap

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2733 · function

```
uint8 * PlainProps::UE::TMapPropertyItemBinding::InitMap(ScriptMap & Map,int32 Num) const
```

AST · строки 2733–2739

```
2735 Объявляет — uint8* It = SetNumUninitialized(Map, Layout, Num);
2736 Вызывает InitStridedItems(InnerKey, It, Num, GetStride())
2737 Вызывает InitStridedItems(InnerValue, It + Layout.ValueOffset, Num, GetStride())
2738 Возвращает It
```

<a id="sym-308262"></a>

## PlainProps::UE::TMapPropertyItemBinding::Rehash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2741 · function

```
void PlainProps::UE::TMapPropertyItemBinding::Rehash(ScriptMap & Map) const
```

AST · строки 2741–2744

```
2743 Вызывает Map.Rehash(Layout, MakeHashFn(InnerKey))
```

<a id="sym-308263"></a>

## PlainProps::UE::TMapPropertyItemBinding::DestroyAll

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2746 · function

```
void PlainProps::UE::TMapPropertyItemBinding::DestroyAll(ScriptMap & Map) const
```

AST · строки 2746–2772

```
2748 Если (InnerKey.bDestruct || InnerValue.bDestruct)
2750   Объявляет — const SIZE_T Stride = GetStride();
2751   Объявляет — const int32 ValueOffset = Layout.ValueOffset;
2752   Объявляет — const int32 Num = Map.NumUnchecked();
2753   Объявляет — uint8* It = static_cast<uint8*>(Map.GetData(0, Layout));
2754   Если (IsCompact(Map))
2756     Вызывает DestroyStridedItems(InnerKey, It, Num, Stride)
2757     Вызывает DestroyStridedItems(InnerValue, It + ValueOffset, Num, Stride)
2759   Иначе
2761     Цикл — for (int32 Idx = 0, Max = Map.GetMaxIndex(); Idx < Max; ++Idx)
2763       Если (Map.IsValidIndex(Idx))
2765         Вызывает InnerKey.DestroyItem(It)
2766         Вызывает InnerValue.DestroyItem(It + ValueOffset)
2768       Обновляет It операцией += с Stride
```

<a id="sym-308264"></a>

## PlainProps::UE::TMapPropertyItemBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2774 · function

```
void PlainProps::UE::TMapPropertyItemBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 2774–2782

```
2776 Ветка препроцессора — #if UE_USE_COMPACT_SET_AS_DEFAULT
2777   Объявляет — const FScriptMap& Set = Ctx.Request.GetRange<FScriptMap>();
2778   Вызывает Ctx.Items.SetAll(Set.GetData(0, Layout), Set.Num(), Layout.SetLayout.Size)
2779   Ветка препроцессора — #else
2780     Вызывает ReadSparseItems(/* out */ Ctx.Items, Ctx.Request.GetRange<FScriptSparseArray>(), Layout.SetLayout.SparseArrayLayout)
```

<a id="sym-308265"></a>

## PlainProps::UE::TMapPropertyItemBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2784 · function

```
void PlainProps::UE::TMapPropertyItemBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 2784–2805

```
2786 Объявляет — ScriptMap& Map = Ctx.Request.GetRange<ScriptMap>();
2787 Объявляет — int32 NewNum = static_cast<int32>(Ctx.Request.NumTotal());
2789 Если (Ctx.Request.IsFirstCall())
2791   Вызывает DestroyAll(Map)
2792   Вызывает Map.Empty(NewNum, Layout)
2793   Если (NewNum)
2795     Объявляет — void* Items = InitMap(Map, NewNum);
2796     Вызывает Ctx.Items.Set(Items, Ctx.Request.NumTotal(), GetStride())
2797     Вызывает Ctx.Items.RequestFinalCall()
2800 Иначе
2802   Вызывает check(Ctx.Request.IsFinalCall())
2803   Вызывает Rehash(Map)
```

<a id="sym-308266"></a>

## PlainProps::UE::TMapPropertyCustomBinding::GetKeyRange

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2833 · function

```
const TPropertyRangeSerializer<KeyKind> & PlainProps::UE::TMapPropertyCustomBinding::GetKeyRange() const
```

Границы Ctags · строки 2833–2833

```
2833 Возвращает KeyRange
```

<a id="sym-308267"></a>

## PlainProps::UE::TMapPropertyCustomBinding::GetItemRange

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2834 · function

```
const FStructRangeSerializer & PlainProps::UE::TMapPropertyCustomBinding::GetItemRange() const
```

Границы Ctags · строки 2834–2834

```
2834 Возвращает PairRange
```

<a id="sym-308268"></a>

## PlainProps::UE::TMapPropertyCustomBinding::TMapPropertyCustomBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2836 · function

```
PlainProps::UE::TMapPropertyCustomBinding::TMapPropertyCustomBinding(FMapProperty * Map,FMapMemberBindings Members)
```

AST · строки 2836–2841

```
2837 Инициализирует — : Super(Map) , KeyRange(Members.Key) , ValueRange(Members.Value) , PairRange(Members.Pair)
2841 Пустое тело функции.
```

<a id="sym-308269"></a>

## PlainProps::UE::TMapPropertyCustomBinding::Declare

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2843 · function

```
FStructDeclarationPtr PlainProps::UE::TMapPropertyCustomBinding::Declare(FDeclId Id) const
```

AST · строки 2843–2849

```
2845 Объявляет — FMemberId Members[] = { GUE.Members.Assign, GUE.Members.Remove, GUE.Members.Insert };
2846 Объявляет — FMemberSpec KeysSpec = KeyRange.SpecMember();
2847 Объявляет — FMemberSpec PairsSpec = PairRange.SpecMember();
2848 Возвращает PlainProps::Declare({Id, NoId, 0, EMemberPresence::AllowSparse, Members, {PairsSpec, KeysSpec, PairsSpec}})
```

<a id="sym-308270"></a>

## PlainProps::UE::TMapPropertyCustomBinding::GetValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2851 · function

```
const void * PlainProps::UE::TMapPropertyCustomBinding::GetValue(const void * Pair) const
```

AST · строки 2851–2854

```
2853 Возвращает static_cast<const uint8*>(Pair) + Layout.ValueOffset
```

<a id="sym-308271"></a>

## PlainProps::UE::TMapPropertyCustomBinding::FindKey

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2856 · function

```
int32 PlainProps::UE::TMapPropertyCustomBinding::FindKey(const FScriptMap & Map,const void * Key) const
```

AST · строки 2856–2859

```
2858 Возвращает Map.FindPairIndex(Key, Layout, MakeHashFn(InnerKey), MakeIdenticalFn(InnerKey))
```

<a id="sym-308272"></a>

## PlainProps::UE::TMapPropertyCustomBinding::HasKey

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2861 · function

```
bool PlainProps::UE::TMapPropertyCustomBinding::HasKey(const FScriptMap & Map,const void * Key) const
```

AST · строки 2861–2864

```
2863 Возвращает FindKey(Map, Key) != INDEX_NONE
```

<a id="sym-308273"></a>

## PlainProps::UE::TMapPropertyCustomBinding::HasItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2866 · function

```
bool PlainProps::UE::TMapPropertyCustomBinding::HasItem(const FScriptMap & Map,const void * Pair) const
```

AST · строки 2866–2875

```
2868 Объявляет — const void* Key = Pair;
2869 Если (int32 Idx = FindKey(Map, Key); Idx != INDEX_NONE)
2871   Объявляет — const void* FoundPair = Map.GetData(Idx, Layout);
2872   Возвращает MakeIdenticalFn(InnerValue)(GetValue(Pair), GetValue(FoundPair))
2874 Возвращает false
```

<a id="sym-308274"></a>

## PlainProps::UE::TMapPropertyCustomBinding::RestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2877 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::RestoreOverrides(const FScriptMap & Map,FRangeLoadView Src,FOverriddenPropertySet * Overrides,EOverriddenPropertyOperation Operation) const
```

AST · строки 2877–2879

```
2878 Пустое тело функции.
```

<a id="sym-308275"></a>

## PlainProps::UE::TMapPropertyCustomBinding::AddPair

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2881 · function

```
uint8 * PlainProps::UE::TMapPropertyCustomBinding::AddPair(FScriptMap & Dst,int32 & OutIdx) const
```

AST · строки 2881–2888

```
2883 Записывает в OutIdx значение Dst.AddUninitialized(Layout)
2884 Объявляет — uint8* Out = static_cast<uint8*>(Dst.GetData(OutIdx, Layout));
2885 Вызывает InnerKey.InitItem(Out)
2886 Вызывает InnerValue.InitItem(Out + Layout.ValueOffset)
2887 Возвращает Out
```

<a id="sym-308276"></a>

## PlainProps::UE::TMapPropertyCustomBinding::RemoveKey

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2891 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::RemoveKey(FScriptMap & Map,const void * Key) const
```

AST · строки 2891–2901

```
2893 Если (int32 Idx = FindKey(Map, Key); Idx != INDEX_NONE)
2895   Вызывает Map.RemoveAt(Idx, Layout, MakeHashFn(InnerKey), [this](void* Pair) { InnerKey.DestroyItem(Pair); InnerValue.DestroyItem(static_cast<uint8*>(Pair) + Layout.ValueOffset); })
```

<a id="sym-308277"></a>

## PlainProps::UE::TMapPropertyCustomBinding::RemoveKey::__anoncd4b99730b02

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2896 · function

```
PlainProps::UE::TMapPropertyCustomBinding::RemoveKey::__anoncd4b99730b02(void* Pair)
```

Лямбда AST · строки 2896–2899

```
2895 Захват лямбды — [this]
2897 Вызывает InnerKey.DestroyItem(Pair)
2898 Вызывает InnerValue.DestroyItem(static_cast<uint8*>(Pair) + Layout.ValueOffset)
```

<a id="sym-308278"></a>

## PlainProps::UE::TMapPropertyCustomBinding::DestroyPair

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2903 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::DestroyPair(FScriptMap & Map,int32 Idx) const
```

AST · строки 2903–2911

```
2905 Если (InnerKey.bDestruct || InnerValue.bDestruct)
2907   Объявляет — void* Pair = Map.GetData(Idx, Layout);
2908   Вызывает InnerKey.DestroyItem(Pair)
2909   Вызывает InnerValue.DestroyItem(static_cast<uint8*>(Pair) + Layout.ValueOffset)
```

<a id="sym-308279"></a>

## PlainProps::UE::TMapPropertyCustomBinding::RemoveKey

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2913 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::RemoveKey(FScriptMap & Map,const void * Key) const
```

AST · строки 2913–2920

```
2915 Если (int32 Idx = FindKey(Map, Key); Idx != INDEX_NONE)
2917   Вызывает DestroyPair(Map, Idx)
2918   Вызывает Map.RemoveAt(Idx, Layout)
```

<a id="sym-308280"></a>

## PlainProps::UE::TMapPropertyCustomBinding::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2923 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 2923–2926

```
2925 Вызывает SaveSetDelta(*this, Dst, *static_cast<const FScriptMap*>(Src), static_cast<const FScriptMap*>(Base.Get()), Ctx)
```

<a id="sym-308281"></a>

## PlainProps::UE::TMapPropertyCustomBinding::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2928 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 2928–2932

```
2930 Вызывает check(Method == ECustomLoadMethod::Assign)
2931 Вызывает LoadSetDelta(*this, *static_cast<FScriptMap*>(Dst), Src)
```

<a id="sym-308282"></a>

## PlainProps::UE::TMapPropertyCustomBinding::AssignEmpty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2935 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::AssignEmpty(FScriptMap & Dst,FRangeLoadView Src) const
```

AST · строки 2935–2958

```
2937 Объявляет — const int32 ValueOffset = Layout.ValueOffset;
2938 Объявляет — const SIZE_T Stride = GetStride();
2940 Объявляет — uint8* It = InitMap(Dst, Src.Num());
2942 Если (!Src.IsEmpty())
2944   Объявляет — FOptionalSchemaId InnerLoadIds[2];
2945   Объявляет — FStructRangeLoadView Structs = Src.AsStructs();
2946   Вызывает Structs.GetSchema().GetInnerLoadIds(/* out */ MakeArrayView(InnerLoadIds))
2947   Перебор — for (FStructLoadView Struct : Structs)
2950     Объявляет — FBitCacheReader Bits;
2951     Вызывает KeyRange.LoadItem(It, /* in-out */ Struct.Values, /* in-out */ Bits, InnerLoadIds[0], Struct.Schema.Batch)
2952     Вызывает ValueRange.LoadItem(It + ValueOffset, /* in-out */ Struct.Values, /* in-out */ Bits, InnerLoadIds[1], Struct.Schema.Batch)
2953     Обновляет It операцией += с Stride
2957 Вызывает Rehash(Dst)
```

<a id="sym-308283"></a>

## PlainProps::UE::TMapPropertyCustomBinding::InsertNonEmpty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2961 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::InsertNonEmpty(FScriptMap & Dst,FRangeLoadView Src) const
```

AST · строки 2961–2989

```
2964 Объявляет — TArray<uint8, TInlineAllocator<32>> TmpData;
2965 Вызывает TmpData.SetNumUninitialized(InnerKey.Size)
2966 Объявляет — void* TmpKey = TmpData.GetData();
2967 Вызывает InnerKey.InitItem(TmpKey)
2969 Объявляет — FOptionalSchemaId InnerLoadIds[2];
2970 Объявляет — FStructRangeLoadView Structs = Src.AsStructs();
2971 Вызывает Structs.GetSchema().GetInnerLoadIds(/* out */ MakeArrayView(InnerLoadIds))
2972 Перебор — for (FStructLoadView Struct : Structs)
2975   Объявляет — FBitCacheReader Bits;
2976   Вызывает KeyRange.LoadItem(/* out*/ TmpKey, /* in-out */ Struct.Values, /* in-out */ Bits, InnerLoadIds[0], Struct.Schema.Batch)
2978   Объявляет — void* Value = Dst.FindOrAdd(TmpKey, Layout, MakeHashFn(InnerKey), MakeIdenticalFn(InnerKey), [this, TmpKey](void* K, void* V) { FMemory::Memcpy(K, TmpKey, InnerKey.Size); // Move construct K (assuming trivial relocatability) InnerKey.InitItem(TmpKey); // Reinit moved from tmp key InnerValue.InitItem(V); // Default construct V });
2985   Вызывает ValueRange.LoadItem(/* out */ Value, /* in-out */ Struct.Values, /* in-out */ Bits, InnerLoadIds[1], Struct.Schema.Batch)
2988 Вызывает InnerKey.DestroyItem(TmpKey)
```

<a id="sym-308284"></a>

## PlainProps::UE::TMapPropertyCustomBinding::InsertNonEmpty::__anoncd4b99730c02

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2979 · function

```
PlainProps::UE::TMapPropertyCustomBinding::InsertNonEmpty::__anoncd4b99730c02(void* K, void* V)
```

Лямбда AST · строки 2979–2983

```
2978 Захват лямбды — [this, TmpKey]
2980 Вызывает FMemory::Memcpy(K, TmpKey, InnerKey.Size)
2981 Вызывает InnerKey.InitItem(TmpKey)
2982 Вызывает InnerValue.InitItem(V)
```

<a id="sym-308285"></a>

## PlainProps::UE::TMapPropertyCustomBinding::Remove

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 2991 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::Remove(FScriptMap & Dst,FRangeLoadView Src) const
```

AST · строки 2991–2998

```
2993 Операция — using LeafType = EquivalentLeafType<KeyKind>;
2994 Перебор — for (LeafType Item : CastAs<LeafType>(Src.AsLeaves()))
2996   Вызывает RemoveKey(Dst, &Item)
```

<a id="sym-308286"></a>

## PlainProps::UE::TMapPropertyCustomBinding::Remove

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3000 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::Remove(FScriptMap & Dst,FRangeLoadView Src) const
```

AST · строки 3000–3013

```
3002 Объявляет — TArray<uint8, TInlineAllocator<64>> Buffer;
3003 Вызывает Buffer.SetNumUninitialized(InnerKey.Size)
3004 Объявляет — void* Tmp = Buffer.GetData();
3006 Вызывает InnerKey.InitItem(Tmp)
3007 Перебор — for (FRangeLoadView Item : Src.AsRanges())
3009   Вызывает LoadRange(Tmp, Item, KeyRange.InnerBindings)
3010   Вызывает RemoveKey(Dst, Tmp)
3012 Вызывает InnerKey.DestroyItem(Tmp)
```

<a id="sym-308287"></a>

## PlainProps::UE::TMapPropertyCustomBinding::Remove

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3015 · function

```
void PlainProps::UE::TMapPropertyCustomBinding::Remove(FScriptMap & Dst,FRangeLoadView Src) const
```

AST · строки 3015–3028

```
3017 Объявляет — TArray<uint8, TInlineAllocator<64>> Buffer;
3018 Вызывает Buffer.SetNumUninitialized(InnerKey.Size)
3019 Объявляет — void* Tmp = Buffer.GetData();
3021 Вызывает InnerKey.InitItem(Tmp)
3022 Перебор — for (FStructLoadView Item : Src.AsStructs())
3024   Вызывает LoadStruct(Tmp, Item)
3025   Вызывает RemoveKey(Dst, Tmp)
3027 Вызывает InnerKey.DestroyItem(Tmp)
```

<a id="sym-308288"></a>

## PlainProps::UE::TMapPropertyCustomBinding::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3030 · function

```
bool PlainProps::UE::TMapPropertyCustomBinding::DiffCustom(const void * A,const void * B,const FBindContext &) const
```

AST · строки 3030–3033

```
3032 Возвращает DiffSet(*this, *static_cast<const FScriptMap*>(A), *static_cast<const FScriptMap*>(B))
```

<a id="sym-308289"></a>

## PlainProps::UE::TMapPropertyCustomBinding::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3035 · function

```
bool PlainProps::UE::TMapPropertyCustomBinding::DiffCustom(const void * A,const void * B,FDiffContext & Ctx) const
```

AST · строки 3035–3038

```
3037 Возвращает DiffMap(*this, *static_cast<const FScriptMap*>(A), *static_cast<const FScriptMap*>(B), Ctx)
```

<a id="sym-308290"></a>

## PlainProps::UE::TOverridableMapBinding::TOverridableMapBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3053 · function

```
PlainProps::UE::TOverridableMapBinding::TOverridableMapBinding(FMapProperty * Map,FMapMemberBindings Members)
```

AST · строки 3053–3057

```
3054 Инициализирует — : Super(Map, Members) , MapProperty(Map)
3056 Пустое тело функции.
```

<a id="sym-308291"></a>

## PlainProps::UE::TOverridableMapBinding::Declare

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3059 · function

```
FStructDeclarationPtr PlainProps::UE::TOverridableMapBinding::Declare(FDeclId Id) const
```

AST · строки 3059–3065

```
3061 Объявляет — FMemberId Members[] = { GUE.Members.Assign, GUE.Members.Remove, GUE.Members.Insert, GUE.Members.Modify };
3062 Объявляет — FMemberSpec KeysSpec = KeyRange.SpecMember();
3063 Объявляет — FMemberSpec PairsSpec = PairRange.SpecMember();
3064 Возвращает PlainProps::Declare({ Id, NoId, 0, EMemberPresence::AllowSparse, Members, {PairsSpec, KeysSpec, PairsSpec, PairsSpec} })
```

<a id="sym-308292"></a>

## PlainProps::UE::TOverridableMapBinding::SaveOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3067 · function

```
void PlainProps::UE::TOverridableMapBinding::SaveOverrides(FMemberBuilder & Dst,const FScriptMap & Map,const FScriptMap & Default,const FOverriddenPropertySet & Overrides,TBitArray<> & RemoveIds,TBitArray<> & InsertIds,TBitArray<> & ModifyIds,bool & bIsFullyReplaced) const
```

AST · строки 3067–3130

```
3071 Записывает в bIsFullyReplaced значение false
3073 Если (const FOverriddenPropertyNode* MapNode = GetOverriddenNode(Overrides, &Map))
3075   Если (MapNode->GetOperation() == EOverriddenPropertyOperation::Replace)
3077     Записывает в bIsFullyReplaced значение true
3079   Иначе
3081     Объявляет — FScriptMapHelper MapHelper(MapProperty, &Map);
3082     Объявляет — FScriptMapHelper DefaultMapHelper(MapProperty, &Default);
3084     Перебор — for (const FOverriddenPropertyNode& SubNode : MapNode->GetSubPropertyNodes())
3086       Выбор ветви — switch (SubNode.GetOperation())
3088         Ветка EOverriddenPropertyOperation::Remove
3090           Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(DefaultMapHelper);
3091           Если (InternalIndex != INDEX_NONE)
3093             Вызывает check(InternalIndex < Default.GetMaxIndex())
3094             Записывает в RemoveIds[InternalIndex] значение 1
3096           Выходит из ближайшего цикла или switch — break;
3098         Ветка EOverriddenPropertyOperation::Add
3100           Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(MapHelper);
3101           Если (InternalIndex != INDEX_NONE)
3103             Вызывает check(InternalIndex < Map.GetMaxIndex())
3104             Записывает в InsertIds[InternalIndex] значение 1
3106           Выходит из ближайшего цикла или switch — break;
3108         Ветка EOverriddenPropertyOperation::Modified
3110           Объявляет — const int32 InternalIndex = SubNode.GetNodeID().ToMapInternalIndex(MapHelper);
3111           Если (InternalIndex != INDEX_NONE)
3113             Вызывает check(InternalIndex < Map.GetMaxIndex())
3114             Записывает в ModifyIds[InternalIndex] значение 1
3116           Выходит из ближайшего цикла или switch — break;
3118         Ветка EOverriddenPropertyOperation::Externalized
3121           Выходит из ближайшего цикла или switch — break;
3123         Ветка default
3124           Вызывает checkf(false, TEXT("Unsupported map operation"))
3125           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-308293"></a>

## PlainProps::UE::TOverridableMapBinding::RestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3132 · function

```
void PlainProps::UE::TOverridableMapBinding::RestoreOverrides(const FScriptMap & Map,FRangeLoadView Src,FOverriddenPropertySet * Overrides,EOverriddenPropertyOperation Operation) const
```

AST · строки 3132–3178

```
3135 Если (Overrides)
3137   Если (Operation == EOverriddenPropertyOperation::Replace)
3139     Вызывает RestoreOverriddenOperation(*Overrides, EOverriddenPropertyOperation::Replace, &Map)
3141   Иначе
3141     Если (Operation == EOverriddenPropertyOperation::Add || Operation == EOverriddenPropertyOperation::Remove || Operation == EOverriddenPropertyOperation::Modified)
3145       Объявляет — TArray<uint8, TInlineAllocator<64>> Buffer;
3146       Вызывает Buffer.SetNumUninitialized(Layout.SetLayout.Size)
3147       Объявляет — void* Tmp = Buffer.GetData();
3149       Вызывает InnerKey.InitItem(Tmp)
3150       Вызывает InnerValue.InitItem(static_cast<uint8*>(Tmp) + Layout.ValueOffset)
3152       Если (!Src.IsEmpty())
3154         Объявляет — FOptionalSchemaId InnerLoadIds[2];
3155         Объявляет — FStructRangeLoadView Structs = Src.AsStructs();
3156         Вызывает Structs.GetSchema().GetInnerLoadIds(/* out */ MakeArrayView(InnerLoadIds))
3157         Перебор — for (FStructLoadView Struct : Structs)
3159           Вызывает LoadStruct(Tmp, Struct)
3162           Если (FOverriddenPropertyNode* MapNode = RestoreOverriddenOperation(*Overrides, EOverriddenPropertyOperation::Modified, &Map))
3164             Объявляет — FOverriddenPropertyNodeID KeyID = FOverriddenPropertyNodeID::FromMapKey(MapProperty->GetKeyProperty(), Tmp);
3165             Вызывает Overrides->RestoreSubPropertyOperation(Operation, *MapNode, KeyID)
3170       Вызывает InnerKey.DestroyItem(Tmp)
3171       Вызывает InnerValue.DestroyItem(static_cast<uint8*>(Tmp) + Layout.ValueOffset)
3173     Иначе
3175       Вызывает checkf(false, TEXT("Unsupported override operation for maps"))
```

<a id="sym-308294"></a>

## PlainProps::UE::TOverridableMapBinding::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3180 · function

```
void PlainProps::UE::TOverridableMapBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 3180–3183

```
3182 Вызывает SaveSetOverrides(*this, Dst, *static_cast<const FScriptMap*>(Src), static_cast<const FScriptMap*>(Base.Get()), Ctx, GetSaveOverrides())
```

<a id="sym-308295"></a>

## PlainProps::UE::TOverridableMapBinding::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3185 · function

```
void PlainProps::UE::TOverridableMapBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 3185–3189

```
3187 Вызывает check(Method == ECustomLoadMethod::Assign)
3188 Вызывает LoadSetDelta(*this, *static_cast<FScriptMap*>(Dst), Src, GetRestoreOverrides())
```

<a id="sym-308296"></a>

## PlainProps::UE::FMapBindings::New3

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3200 · function

```
IItemRangeBinding * PlainProps::UE::FMapBindings::New3(FMapProperty * Property,FMapMemberBindings Members,FBindId * OutCustomId)
```

AST · строки 3200–3272

```
3202 Если (OutCustomId == nullptr)
3204   Возвращает new TMapPropertyItemBinding<FFreezableScriptMap, KeyKind, ValueKind>(Property)
3207 Объявляет — const bool bIsOverridable = Property->HasAnyPropertyFlags(CPF_ExperimentalOverridableLogic);
3210 Объявляет — FBothStructId BothPair;
3211 Объявляет — TArray<FInnerStruct, TInlineAllocator<3>> Inners;
3212 Если (Members.Key.RangeBindings.Num() + Members.Value.RangeBindings.Num() > 0)
3214   Объявляет — FBothType BothKey = Members.Key.IndexParameterName(GUE.Names);
3215   Объявляет — FBothType BothValue = Members.Value.IndexParameterName(GUE.Names);
3216   Вызывает checkf(BothKey.IsLowered() || BothValue.IsLowered(), TEXT("Key or Value is range-bound and should be type-erased / lowered"))
3217   Объявляет — FType BindParams[2] = {BothKey.BindType, BothValue.BindType};
3218   Объявляет — FType DeclParams[2] = {BothKey.DeclType, BothValue.DeclType};
3219   Объявляет — FType BindType = { GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.Map, BindParams)) };
3220   Объявляет — FType DeclType = { GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.Map, DeclParams)) };
3221   Записывает в BothPair значение { GUE.Names.IndexBindId(BindType), GUE.Names.IndexDeclId(DeclType) }
3223   Объявляет — FBindId PairId = Members.Pair.InnermostId.Get().AsStructBindId();
3224   Если (BothKey.IsLowered())
3226     Объявляет — FBindId KeyId = GUE.Names.IndexBindId(BothKey.BindType);
3227     Вызывает Inners.Emplace(GUE.Members.Assign, PairId)
3228     Вызывает Inners.Emplace(GUE.Members.Remove, KeyId)
3229     Вызывает Inners.Emplace(GUE.Members.Insert, PairId)
3231   Иначе
3233     Вызывает Inners.Emplace(GUE.Members.Assign, PairId)
3234     Вызывает Inners.Emplace(GUE.Members.Insert, PairId)
3237   Если (bIsOverridable)
3239     Вызывает Inners.Emplace(GUE.Members.Modify, PairId)
3242 Иначе
3244   Вызывает checkf(!Members.Key.IndexParameterName(GUE.Names).IsLowered(), TEXT("Only range-bound keys or values should be type-erased / lowered"))
3245   Вызывает checkf(!Members.Value.IndexParameterName(GUE.Names).IsLowered(), TEXT("Only range-bound keys or values should be type-erased / lowered"))
3247   Объявляет — FParametricTypeId PairTypename = GUE.Names.Resolve(Members.Pair.InnermostId.Get().AsStruct()).Name.AsParametric();
3248   Объявляет — TConstArrayView<FType> PairParams = GUE.Names.Resolve(PairTypename).GetParameters();
3249   Объявляет — FType MapParams[2] = { PairParams[0], PairParams[1] };
3250   Объявляет — FType Type = { GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.Map, MapParams)) };
3251   Объявляет — FDualStructId Dual{GUE.Names.IndexStruct(Type)};
3252   Записывает в BothPair значение { Dual, Dual }
3256 Объявляет — TMapPropertyCustomBinding<KeyKind, ValueKind>* Out = nullptr;
3258 Если (bIsOverridable)
3260   Объявляет — auto Binding = new TOverridableMapBinding<KeyKind, ValueKind>(Property, Members);
3261   Вызывает GUE.Customs.BindStruct(BothPair.BindId, *Binding, Binding->Declare(BothPair.DeclId), Inners)
3262   Записывает в Out значение Binding
3264 Иначе
3266   Записывает в Out значение new TMapPropertyCustomBinding<KeyKind, ValueKind>(Property, Members)
3267   Вызывает GUE.Customs.BindStruct(BothPair.BindId, *Out, Out->Declare(BothPair.DeclId), Inners)
3270 Записывает в *OutCustomId значение BothPair.BindId
3271 Возвращает Out
```

<a id="sym-308297"></a>

## PlainProps::UE::FMapBindings::New2

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3275 · function

```
IItemRangeBinding * PlainProps::UE::FMapBindings::New2(FMapProperty * Property,FMapMemberBindings Members,FBindId * OutCustomId)
```

AST · строки 3275–3290

```
3277 Выбор ветви — switch (GetPropertyKind(Members.Value))
3279   Ветка EPropertyKind::Range
3279     Возвращает New3<KeyKind, EPropertyKind::Range>(Property, Members, OutCustomId)
3280   Ветка EPropertyKind::Struct
3280     Возвращает New3<KeyKind, EPropertyKind::Struct>(Property, Members, OutCustomId)
3281   Ветка EPropertyKind::Bool
3281     Возвращает New3<KeyKind, EPropertyKind::Bool>(Property, Members, OutCustomId)
3282   Ветка EPropertyKind::U8
3282     Возвращает New3<KeyKind, EPropertyKind::U8>(Property, Members, OutCustomId)
3283   Ветка EPropertyKind::U16
3283     Возвращает New3<KeyKind, EPropertyKind::U16>(Property, Members, OutCustomId)
3284   Ветка EPropertyKind::U32
3284     Возвращает New3<KeyKind, EPropertyKind::U32>(Property, Members, OutCustomId)
3285   Ветка EPropertyKind::U64
3285     Возвращает New3<KeyKind, EPropertyKind::U64>(Property, Members, OutCustomId)
3286   Ветка EPropertyKind::F32
3286     Возвращает New3<KeyKind, EPropertyKind::F32>(Property, Members, OutCustomId)
3287   Ветка EPropertyKind::F64
3287     Возвращает New3<KeyKind, EPropertyKind::F64>(Property, Members, OutCustomId)
3288   Ветка default
3288     Вызывает check(false)
3288     Возвращает nullptr
```

<a id="sym-308298"></a>

## PlainProps::UE::FMapBindings::New

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3292 · function

```
IItemRangeBinding * PlainProps::UE::FMapBindings::New(FMapProperty * Property,FMapMemberBindings Members,FBindId * OutCustomId)
```

AST · строки 3292–3307

```
3294 Выбор ветви — switch (GetPropertyKind(Members.Key))
3296   Ветка EPropertyKind::Range
3296     Возвращает New2<EPropertyKind::Range>(Property, Members, OutCustomId)
3297   Ветка EPropertyKind::Struct
3297     Возвращает New2<EPropertyKind::Struct>(Property, Members, OutCustomId)
3298   Ветка EPropertyKind::Bool
3298     Возвращает New2<EPropertyKind::Bool>(Property, Members, OutCustomId)
3299   Ветка EPropertyKind::U8
3299     Возвращает New2<EPropertyKind::U8>(Property, Members, OutCustomId)
3300   Ветка EPropertyKind::U16
3300     Возвращает New2<EPropertyKind::U16>(Property, Members, OutCustomId)
3301   Ветка EPropertyKind::U32
3301     Возвращает New2<EPropertyKind::U32>(Property, Members, OutCustomId)
3302   Ветка EPropertyKind::U64
3302     Возвращает New2<EPropertyKind::U64>(Property, Members, OutCustomId)
3303   Ветка EPropertyKind::F32
3303     Возвращает New2<EPropertyKind::F32>(Property, Members, OutCustomId)
3304   Ветка EPropertyKind::F64
3304     Возвращает New2<EPropertyKind::F64>(Property, Members, OutCustomId)
3305   Ветка default
3305     Вызывает check(false)
3305     Возвращает nullptr
```

<a id="sym-308299"></a>

## PlainProps::UE::FMapBindings::BindNormal

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3310 · function

```
FBindId PlainProps::UE::FMapBindings::BindNormal(FMapProperty * Property,FBindId PairId,FMapMemberBindings Members)
```

AST · строки 3310–3320

```
3312 Если (const FBindId* CustomId = NormalBindings.Find(PairId))
3314   Возвращает *CustomId
3317 Объявляет — FBindId CustomId;
3318 Вызывает New(Property, Members, /* out */ &CustomId)
3319 Возвращает NormalBindings.Emplace(PairId, CustomId)
```

<a id="sym-308300"></a>

## PlainProps::UE::FMapBindings::BindFreezable

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3322 · function

```
FRangeBinding PlainProps::UE::FMapBindings::BindFreezable(FMapProperty * Property,FBindId PairId,FMapMemberBindings Members)
```

AST · строки 3322–3331

```
3324 Если (const FRangeBinding* RangeBinding = FrozenBindings.Find(PairId))
3326   Возвращает *RangeBinding
3329 Объявляет — IItemRangeBinding* Leak = New(Property, Members, nullptr);
3330 Возвращает FrozenBindings.Emplace(PairId, FRangeBinding(*Leak, DefaultRangeMax))
```

<a id="sym-308301"></a>

## PlainProps::UE::FOverridableScriptArray::GetMaxIndex

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3350 · function

```
int32 PlainProps::UE::FOverridableScriptArray::GetMaxIndex() const
```

Возвращает результат Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3350–3353

```
3352 Возвращает Num()
```

<a id="sym-308302"></a>

## PlainProps::UE::FOverridableScriptArray::GetData

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3354 · function

```
void * PlainProps::UE::FOverridableScriptArray::GetData(int32 Index,const FOverridableScriptArrayLayout & Layout)
```

AST · строки 3354–3358

```
3356 Объявляет — void* Elems = FScriptArray::GetData();
3357 Возвращает static_cast<uint8*>(Elems) + (Index * Layout.NumBytesPerElement)
```

<a id="sym-308303"></a>

## PlainProps::UE::FOverridableScriptArray::GetData

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3359 · function

```
const void * PlainProps::UE::FOverridableScriptArray::GetData(int32 Index,const FOverridableScriptArrayLayout & Layout) const
```

AST · строки 3359–3363

```
3361 Объявляет — const void* Elems = FScriptArray::GetData();
3362 Возвращает static_cast<const uint8*>(Elems) + (Index * Layout.NumBytesPerElement)
```

<a id="sym-308304"></a>

## PlainProps::UE::FOverridableScriptArray::Empty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3364 · function

```
void PlainProps::UE::FOverridableScriptArray::Empty(int32 Slack,const FOverridableScriptArrayLayout & Layout)
```

Передаёт управление FScriptArray::Empty с аргументами Slack, Layout.NumBytesPerElement, Layout.AlignmentOfElement. Сам вызов записан как отдельная инструкция.

AST · строки 3364–3367

```
3366 Вызывает FScriptArray::Empty(Slack, Layout.NumBytesPerElement, Layout.AlignmentOfElement)
```

<a id="sym-308305"></a>

## PlainProps::UE::FOverridableScriptArray::AddUninitialized

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3368 · function

```
int32 PlainProps::UE::FOverridableScriptArray::AddUninitialized(const FOverridableScriptArrayLayout & Layout)
```

Возвращает результат Add с аргументами 1, Layout.NumBytesPerElement, Layout.AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3368–3371

```
3370 Возвращает Add(1, Layout.NumBytesPerElement, Layout.AlignmentOfElement)
```

<a id="sym-308306"></a>

## PlainProps::UE::FOverridableScriptArray::RemoveAtUninitialized

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3372 · function

```
void PlainProps::UE::FOverridableScriptArray::RemoveAtUninitialized(const FOverridableScriptArrayLayout & Layout,int32 Index)
```

Передаёт управление FScriptArray::Remove с аргументами Index, /*Count*/1, Layout.NumBytesPerElement, Layout.AlignmentOfElement. Сам вызов записан как отдельная инструкция.

AST · строки 3372–3375

```
3374 Вызывает FScriptArray::Remove(Index, /*Count*/1, Layout.NumBytesPerElement, Layout.AlignmentOfElement)
```

<a id="sym-308307"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::GetKeyRange

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3386 · function

```
const TPropertyRangeSerializer<EPropertyKind::Struct> & PlainProps::UE::FOverridableArrayPropertyBinding::GetKeyRange() const
```

Границы Ctags · строки 3386–3386

```
3386 Возвращает Range
```

<a id="sym-308308"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::GetItemRange

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3387 · function

```
const TPropertyRangeSerializer<EPropertyKind::Struct> & PlainProps::UE::FOverridableArrayPropertyBinding::GetItemRange() const
```

Границы Ctags · строки 3387–3387

```
3387 Возвращает Range
```

<a id="sym-308309"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::FOverridableArrayPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3389 · function

```
PlainProps::UE::FOverridableArrayPropertyBinding::FOverridableArrayPropertyBinding(FArrayProperty * In,FMemberBinding Elem)
```

AST · строки 3389–3398

```
3390 Инициализирует — : IItemRangeBinding(GUE.Typenames.TrivialArray) , Layout(In->Inner->GetElementSize(), In->Inner->GetMinAlignment()) , Inner(In->Inner) , Range(Elem)
3395 Вызывает check(Inner.bHashable)
3396 Вызывает checkf(CastField<FObjectProperty>(Inner.Property) && Inner.Property->HasAnyPropertyFlags(CPF_PersistentInstance), TEXT("Only instanced sub-object arrays can be overridable"))
```

<a id="sym-308310"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::DeclareCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3400 · function

```
FStructDeclarationPtr PlainProps::UE::FOverridableArrayPropertyBinding::DeclareCustom(FDeclId Id) const
```

AST · строки 3400–3405

```
3402 Объявляет — FMemberId Members[] = { GUE.Members.Assign, GUE.Members.Remove, GUE.Members.Insert, GUE.Members.Modify };
3403 Объявляет — FMemberSpec RangeSpec = Range.SpecMember();
3404 Возвращает Declare({ Id, NoId, 0, EMemberPresence::AllowSparse, Members, {RangeSpec, RangeSpec, RangeSpec, RangeSpec} })
```

<a id="sym-308311"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::GetStride

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3407 · function

```
SIZE_T PlainProps::UE::FOverridableArrayPropertyBinding::GetStride() const
```

AST · строки 3407–3407

```
3407 Возвращает Layout.NumBytesPerElement
```

<a id="sym-308312"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::FindIndex

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3409 · function

```
int32 PlainProps::UE::FOverridableArrayPropertyBinding::FindIndex(const FOverridableScriptArray & Array,const void * Elem) const
```

AST · строки 3409–3429

```
3411 Объявляет — int32 Num = Array.Num();
3412 Объявляет — int32 Result = INDEX_NONE;
3414 Если (const UObject** Obj = (const UObject**)Elem)
3416   Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
3418     Объявляет — UObject** TestObj = (UObject**)Array.GetData(Idx, Layout);
3420     Если (TestObj && *TestObj == *Obj)
3422       Записывает в Result значение Idx
3423       Выходит из ближайшего цикла или switch — break;
3428 Возвращает Result
```

<a id="sym-308313"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::FindIndexFromNode

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3431 · function

```
int32 PlainProps::UE::FOverridableArrayPropertyBinding::FindIndexFromNode(const FOverriddenPropertyNodeID & Node,const FOverridableScriptArray & Array) const
```

AST · строки 3431–3446

```
3433 Объявляет — int32 Num = Array.Num();
3435 Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
3437   Объявляет — UObject** Item = (UObject**)Array.GetData(Idx, Layout);
3439   Если (Node == FOverriddenPropertyNodeID(*Item))
3441     Возвращает Idx
3445 Возвращает INDEX_NONE
```

<a id="sym-308314"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::SaveOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3448 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::SaveOverrides(FMemberBuilder & Dst,const FOverridableScriptArray & Array,const FOverridableScriptArray & Default,const FOverriddenPropertySet & Overrides,TBitArray<> & RemoveIds,TBitArray<> & InsertIds,TBitArray<> & ModifyIds,bool & bIsFullyReplaced) const
```

AST · строки 3448–3519

```
3452 Записывает в bIsFullyReplaced значение false
3454 Если (const FOverriddenPropertyNode* ArrayNode = GetOverriddenNode(Overrides, &Array))
3456   Если (ArrayNode->GetOperation() == EOverriddenPropertyOperation::Replace)
3458     Записывает в bIsFullyReplaced значение true
3460   Иначе
3462     Перебор — for (const FOverriddenPropertyNode& SubNode : ArrayNode->GetSubPropertyNodes())
3464       Объявляет — EOverriddenPropertyOperation Op = SubNode.GetOperation();
3466       Выбор ветви — switch (Op)
3468         Ветка EOverriddenPropertyOperation::Remove
3470           Объявляет — const int32 DefaultIdx = FindIndexFromNode(SubNode.GetNodeID(), Default);
3471           Если (DefaultIdx != INDEX_NONE)
3473             Записывает в RemoveIds[DefaultIdx] значение 1
3475           Иначе
3477             Вызывает UE_LOGFMT(LogPlainPropsUObject, VeryVerbose, "Unable to save deleted item '{Item}'.", *SubNode.GetNodeID().ToDebugString())
3479           Выходит из ближайшего цикла или switch — break;
3481         Ветка EOverriddenPropertyOperation::Add
3483           Объявляет — const int32 Idx = FindIndexFromNode(SubNode.GetNodeID(), Array);
3484           Если (Idx != INDEX_NONE)
3486             Записывает в InsertIds[Idx] значение 1
3488           Иначе
3490             Вызывает UE_LOGFMT(LogPlainPropsUObject, VeryVerbose, "Unable to save added item '{Item}'.", *SubNode.GetNodeID().ToDebugString())
3492           Выходит из ближайшего цикла или switch — break;
3494         Ветка EOverriddenPropertyOperation::Modified
3496           Объявляет — const int32 Idx = FindIndexFromNode(SubNode.GetNodeID(), Array);
3497           Если (Idx != INDEX_NONE)
3499             Записывает в ModifyIds[Idx] значение 1
3501           Иначе
3503             Вызывает UE_LOGFMT(LogPlainPropsUObject, VeryVerbose, "Unable to save modified item '{Item}'.", *SubNode.GetNodeID().ToDebugString())
3505           Выходит из ближайшего цикла или switch — break;
3507         Ветка EOverriddenPropertyOperation::Externalized
3510           Выходит из ближайшего цикла или switch — break;
3512         Ветка default
3513           Вызывает checkf(false, TEXT("Unsupported operation type"))
3514           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-308315"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::RestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3521 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::RestoreOverrides(const FOverridableScriptArray & Array,FRangeLoadView Items,FOverriddenPropertySet * Overrides,EOverriddenPropertyOperation Operation) const
```

AST · строки 3521–3569

```
3524 Если (Overrides)
3526   Если (Operation == EOverriddenPropertyOperation::Replace)
3528     Вызывает RestoreOverriddenOperation(*Overrides, EOverriddenPropertyOperation::Replace, &Array)
3530   Иначе
3530     Если (Operation == EOverriddenPropertyOperation::Add || Operation == EOverriddenPropertyOperation::Remove || Operation == EOverriddenPropertyOperation::Modified)
3536       Объявляет — FOverridableScriptArray& MutArray = const_cast<FOverridableScriptArray&>(Array);
3538       Объявляет — int32 TmpIdx;
3539       Объявляет — void* Tmp = AddItem(MutArray, /* out */ TmpIdx);
3540       Перебор — for (FStructLoadView Item : Items.AsStructs())
3542         Вызывает LoadStruct(Tmp, Item)
3543         Объявляет — int32 Idx = FindIndex(Array, Tmp);
3545         Если (Idx != INDEX_NONE && Idx != TmpIdx)
3547           Объявляет — UObject** SubObject = (UObject**)Array.GetData(Idx, Layout);
3549           Если (*SubObject)
3552             Если (FOverriddenPropertyNode* ArrayNode = RestoreOverriddenOperation(*Overrides, EOverriddenPropertyOperation::Modified, &Array))
3555               Вызывает Overrides->RestoreSubObjectOperation(Operation, *ArrayNode, *SubObject)
3561       Вызывает Inner.DestroyItem(Tmp)
3562       Вызывает MutArray.RemoveAtUninitialized(Layout, TmpIdx)
3564     Иначе
3566       Вызывает checkf(false, TEXT("Unsupported override operation for arrays"))
```

<a id="sym-308316"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::DestroyElem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3571 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::DestroyElem(FOverridableScriptArray & Array,int32 Idx) const
```

AST · строки 3571–3577

```
3573 Если (Idx < Array.Num())
3575   Вызывает Inner.DestroyItem(Array.GetData(Idx, Layout))
```

<a id="sym-308317"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::RemoveElem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3579 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::RemoveElem(FOverridableScriptArray & Array,const void * Elem) const
```

AST · строки 3579–3586

```
3581 Если (int32 Idx = FindIndex(Array, Elem); Idx != INDEX_NONE)
3583   Вызывает DestroyElem(Array, Idx)
3584   Вызывает Array.Remove(Idx, 1, 8, 16)
```

<a id="sym-308318"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::HasItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3588 · function

```
bool PlainProps::UE::FOverridableArrayPropertyBinding::HasItem(const FOverridableScriptArray & Array,const void * Elem) const
```

AST · строки 3588–3591

```
3590 Возвращает FindIndex(Array, Elem) != INDEX_NONE
```

<a id="sym-308319"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::HasKey

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3593 · function

```
bool PlainProps::UE::FOverridableArrayPropertyBinding::HasKey(const FOverridableScriptArray & Array,const void * Elem) const
```

Возвращает результат HasItem с аргументами Array, Elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3593–3596

```
3595 Возвращает HasItem(Array, Elem)
```

<a id="sym-308320"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::DestroyAll

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3598 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::DestroyAll(FOverridableScriptArray & Array) const
```

AST · строки 3598–3605

```
3600 Цикл — for (int32 Idx = 0; Idx < Array.Num(); ++Idx)
3602   Объявляет — void* Item = Array.GetData(Idx, Layout);
3603   Вызывает DestroyValue(Inner.Property, Item)
```

<a id="sym-308321"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3607 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 3607–3611

```
3609 Объявляет — const FScriptArray& Array = Ctx.Request.GetRange<FScriptArray>();
3610 Вызывает Ctx.Items.SetAll(Array.GetData(), static_cast<uint64>(Array.Num()), GetStride())
```

<a id="sym-308322"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3613 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 3613–3627

```
3615 Объявляет — FScriptArray& Array = Ctx.Request.GetRange<FScriptArray>();
3617 Объявляет — SIZE_T Stride = GetStride();
3619 Объявляет — int32 NewNum = static_cast<int32>(Ctx.Request.NumTotal());
3620 Вызывает Array.SetNumUninitialized(NewNum, Stride, Layout.AlignmentOfElement)
3621 Если (NewNum)
3623   Вызывает FMemory::Memzero(Array.GetData(), NumBytes(NewNum, Stride))
3626 Вызывает Ctx.Items.Set(Array.GetData(), static_cast<uint64>(NewNum), Stride)
```

<a id="sym-308323"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3629 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 3629–3633

```
3631 Вызывает SaveSetOverrides(*this, Dst, *static_cast<const FOverridableScriptArray*>(Src), static_cast<const FOverridableScriptArray*>(Base.Get()), Ctx, GetSaveOverrides())
```

<a id="sym-308324"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3635 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 3635–3639

```
3637 Вызывает check(Method == ECustomLoadMethod::Assign)
3638 Вызывает LoadSetDelta(*this, *static_cast<FOverridableScriptArray*>(Dst), Src, GetRestoreOverrides())
```

<a id="sym-308325"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3641 · function

```
bool PlainProps::UE::FOverridableArrayPropertyBinding::DiffCustom(const void * A,const void * B,const FBindContext &) const
```

AST · строки 3641–3644

```
3643 Возвращает DiffSet(*this, *static_cast<const FOverridableScriptArray*>(A), *static_cast<const FOverridableScriptArray*>(B))
```

<a id="sym-308326"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::AssignEmpty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3647 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::AssignEmpty(FOverridableScriptArray & Dst,FRangeLoadView Src) const
```

AST · строки 3647–3658

```
3649 Объявляет — SIZE_T Stride = GetStride();
3650 Объявляет — uint8* It = SetNumUninitialized(Dst, Layout, Src.Num());
3651 Вызывает InitStridedItems(Inner, It, Src.Num(), Stride)
3653 Перебор — for (FStructLoadView Item : Src.AsStructs())
3655   Вызывает LoadStruct(It, Item)
3656   Обновляет It операцией += с Stride
```

<a id="sym-308327"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::AddItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3660 · function

```
void * PlainProps::UE::FOverridableArrayPropertyBinding::AddItem(FOverridableScriptArray & Dst,int32 & OutIdx) const
```

AST · строки 3660–3666

```
3662 Записывает в OutIdx значение Dst.AddUninitialized(Layout)
3663 Объявляет — void* Out = Dst.GetData(OutIdx, Layout);
3664 Вызывает Inner.InitItem(Out)
3665 Возвращает Out
```

<a id="sym-308328"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::InsertNonEmpty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3669 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::InsertNonEmpty(FOverridableScriptArray & Dst,FRangeLoadView Src) const
```

AST · строки 3669–3692

```
3675 Объявляет — int32 TmpIdx;
3676 Объявляет — void* Tmp = AddItem(Dst, /* out */ TmpIdx);
3677 Перебор — for (FStructLoadView Item : Src.AsStructs())
3679   Вызывает LoadStruct(Tmp, Item)
3680   Объявляет — int32 FoundIdx = FindIndex(Dst, Tmp);
3682   Если (FoundIdx == TmpIdx)
3684     Записывает в Tmp значение AddItem(Dst, /* out */ TmpIdx)
3688 Вызывает Inner.DestroyItem(Tmp)
3689 Вызывает Dst.RemoveAtUninitialized(Layout, TmpIdx)
3691 Вызывает check(Dst.NumUnchecked() >= Src.Num())
```

<a id="sym-308329"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::Remove

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3694 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::Remove(FOverridableScriptArray & Dst,FRangeLoadView Src) const
```

AST · строки 3694–3708

```
3696 Объявляет — TArray<uint8, TInlineAllocator<64>> Buffer;
3697 Вызывает Buffer.SetNumUninitialized(Inner.Size)
3698 Вызывает Inner.InitItem(Buffer.GetData())
3699 Объявляет — void* Tmp = Buffer.GetData();
3701 Перебор — for (FStructLoadView Item : Src.AsStructs())
3703   Вызывает LoadStruct(Tmp, Item)
3704   Вызывает RemoveElem(Dst, Tmp)
3707 Вызывает Inner.DestroyItem(Tmp)
```

<a id="sym-308330"></a>

## PlainProps::UE::FOverridableArrayPropertyBinding::DestroyRemoved

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3710 · function

```
void PlainProps::UE::FOverridableArrayPropertyBinding::DestroyRemoved(FOverridableScriptArray & Dst,int32 Idx) const
```

AST · строки 3710–3716

```
3712 Вызывает checkSlow(Idx < Dst.GetMaxIndex())
3713 Вызывает checkSlow(!Dst.IsValidIndex(Idx))
3714 Объявляет — void* Elem = Dst.GetData(Idx, Layout);
3715 Вызывает Inner.DestroyItem(Elem)
```

<a id="sym-308331"></a>

## PlainProps::UE::CreateAndLeakOverridableArrayBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3720 · function

```
FOverridableArrayPropertyBinding * PlainProps::UE::CreateAndLeakOverridableArrayBinding(FArrayProperty * Property,FMemberBinding InnerBinding,FBindId BindId,FDeclId DeclId)
```

AST · строки 3720–3726

```
3723 Объявляет — FOverridableArrayPropertyBinding* New = new FOverridableArrayPropertyBinding(Property, InnerBinding);
3724 Вызывает GUE.Customs.BindStruct(BindId, *New, New->DeclareCustom(DeclId), {})
3725 Возвращает New
```

<a id="sym-308332"></a>

## PlainProps::UE::ToSpec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3731 · function

```
FMemberSpec PlainProps::UE::ToSpec(FMemberBinding Binding)
```

AST · строки 3731–3743

```
3733 Объявляет — FMemberSpec Out = Binding.InnermostType.IsLeaf() ? FMemberSpec(ToLeafType(Binding.InnermostType.AsLeaf()), ToOptionalEnum(Binding.InnermostId)) : FMemberSpec(Binding.InnermostId.Get().AsStructDeclId());
3737 Перебор — for (FRangeBinding RangeBinding : ReverseIterate(Binding.RangeBindings))
3739   Вызывает Out.RangeWrap(RangeBinding.GetSizeType())
3742 Возвращает Out
```

<a id="sym-308333"></a>

## PlainProps::UE::FPairBindings::GetTypeHash

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3750 · function

```
uint32 PlainProps::UE::FPairBindings::GetTypeHash(FPair In)
```

AST · строки 3750–3750

```
3750 Возвращает HashCombineFast(HashSkipOffset(In.KV[0]), HashSkipOffset(In.KV[1]))
```

<a id="sym-308334"></a>

## PlainProps::UE::FPairBindings::FPair::operator ==

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3751 · function

```
bool PlainProps::UE::FPairBindings::FPair::operator ==(const FPair & O) const
```

AST · строки 3751–3751

```
3751 Возвращает EqSkipOffset(KV[0], O.KV[0]) && EqSkipOffset(KV[1], O.KV[1])
```

<a id="sym-308335"></a>

## PlainProps::UE::FPairBindings::BindImpl

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3756 · function

```
FBindId PlainProps::UE::FPairBindings::BindImpl(FPair Pair)
```

AST · строки 3756–3784

```
3758 Вызывает check(Pair.KV[0].Offset == 0 && Pair.KV[1].Offset > 0)
3759 Если (const FBindId* BindId = Bindings.Find(Pair))
3761   Возвращает *BindId
3766 Объявляет — FBothType KeyParam = Pair.KV[0].IndexParameterName(GUE.Names);
3767 Объявляет — FBothType ValueParam = Pair.KV[1].IndexParameterName(GUE.Names);
3768 Объявляет — FType BindParams[2] = { KeyParam.BindType, ValueParam.BindType };
3769 Объявляет — FType DeclParams[2] = { KeyParam.DeclType, ValueParam.DeclType };
3770 Объявляет — FType BindType = { GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.Pair, BindParams)) };
3771 Объявляет — FType DeclType = { GUE.Scopes.CoreUObject, FTypenameId(GUE.Names.MakeParametricTypeId(GUE.Typenames.Pair, DeclParams)) };
3772 Объявляет — FBindId BindId = GUE.Names.IndexBindId(BindType);
3773 Объявляет — FDeclId DeclId = GUE.Names.IndexDeclId(DeclType);
3775 Объявляет — FMemberId Members[2] = { GUE.Members.Key, GUE.Members.Value };
3776 Объявляет — FMemberSpec Specs[2] = { ToSpec(Pair.KV[0]), ToSpec(Pair.KV[1]) };
3779 Вызывает GUE.Schemas.BindStruct(BindId, Pair.KV, {DeclId, NoId, 0, EMemberPresence::RequireAll, Members, {Specs}})
3781 Вызывает Bindings.Emplace(Pair, BindId)
3783 Возвращает BindId
```

<a id="sym-308336"></a>

## PlainProps::UE::FPairBindings::Bind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3787 · function

```
FMemberBinding PlainProps::UE::FPairBindings::Bind(FMemberBinding Key,FMemberBinding Value)
```

AST · строки 3787–3793

```
3789 Объявляет — FMemberBinding Out(0);
3790 Записывает в Out.InnermostId значение FInnerId(BindImpl(FPair{Key, Value}))
3791 Записывает в Out.InnermostType значение DefaultStructBindType
3792 Возвращает Out
```

<a id="sym-308337"></a>

## PlainProps::UE::ReadBoolOptionalItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3799 · function

```
void PlainProps::UE::ReadBoolOptionalItem(FSaveRangeContext & Ctx,uint32 ItemSize)
```

AST · строки 3799–3805

```
3801 Вызывает checkf((&Ctx.Request.GetRange<uint8>())[ItemSize] <= uint8(true), TEXT("Non-intrusive TOptional::bIsSet should be true or false, but byte at offset %d was %d"), ItemSize, (&Ctx.Request.GetRange<uint8>())[ItemSize])
3803 Объявляет — bool bSet = (&Ctx.Request.GetRange<bool>())[ItemSize];
3804 Вызывает Ctx.Items.SetAll(bSet ? Ctx.Request.Range : nullptr, uint64(bSet), ItemSize)
```

<a id="sym-308338"></a>

## PlainProps::UE::MakeBoolOptionalItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3807 · function

```
void PlainProps::UE::MakeBoolOptionalItem(FLoadRangeContext & Ctx,uint32 ItemSize)
```

AST · строки 3807–3813

```
3809 Вызывает check((&Ctx.Request.GetRange<uint8>())[ItemSize] <= 1)
3810 Объявляет — bool& bSet = (&Ctx.Request.GetRange<bool>())[ItemSize];
3811 Записывает в bSet значение Ctx.Request.NumTotal() > 0
3812 Вызывает Ctx.Items.Set(&Ctx.Request.GetRange<uint8>(), uint64(bSet), ItemSize)
```

<a id="sym-308339"></a>

## PlainProps::UE::TTrivialOptionalBinding::TTrivialOptionalBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3819 · function

```
PlainProps::UE::TTrivialOptionalBinding::TTrivialOptionalBinding()
```

AST · строки 3819–3819

```
3819 Инициализирует — : IItemRangeBinding(GUE.Names.IndexRangeBindName(ToAnsiView(Concat<TrivialOptionalName, HexString<ItemSize>>)))
3819 Пустое тело функции.
```

<a id="sym-308340"></a>

## PlainProps::UE::TTrivialOptionalBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3821 · function

```
void PlainProps::UE::TTrivialOptionalBinding::ReadItems(FSaveRangeContext & Ctx) const
```

Передаёт управление ReadBoolOptionalItem с аргументами Ctx, ItemSize. Сам вызов записан как отдельная инструкция.

AST · строки 3821–3821

```
3821 Вызывает ReadBoolOptionalItem(Ctx, ItemSize)
```

<a id="sym-308341"></a>

## PlainProps::UE::TTrivialOptionalBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3822 · function

```
void PlainProps::UE::TTrivialOptionalBinding::MakeItems(FLoadRangeContext & Ctx) const
```

Передаёт управление MakeBoolOptionalItem с аргументами Ctx, ItemSize. Сам вызов записан как отдельная инструкция.

AST · строки 3822–3822

```
3822 Вызывает MakeBoolOptionalItem(Ctx, ItemSize)
```

<a id="sym-308342"></a>

## PlainProps::UE::FTrivialOptionalBinding::FTrivialOptionalBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3828 · function

```
PlainProps::UE::FTrivialOptionalBinding::FTrivialOptionalBinding(uint32 Size)
```

AST · строки 3828–3828

```
3828 Инициализирует — : IItemRangeBinding(GUE.Typenames.TrivialOptional), ItemSize(Size)
3828 Пустое тело функции.
```

<a id="sym-308343"></a>

## PlainProps::UE::FTrivialOptionalBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3830 · function

```
void PlainProps::UE::FTrivialOptionalBinding::ReadItems(FSaveRangeContext & Ctx) const
```

Передаёт управление ReadBoolOptionalItem с аргументами Ctx, ItemSize. Сам вызов записан как отдельная инструкция.

AST · строки 3830–3830

```
3830 Вызывает ReadBoolOptionalItem(Ctx, ItemSize)
```

<a id="sym-308344"></a>

## PlainProps::UE::FTrivialOptionalBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3831 · function

```
void PlainProps::UE::FTrivialOptionalBinding::MakeItems(FLoadRangeContext & Ctx) const
```

Передаёт управление MakeBoolOptionalItem с аргументами Ctx, ItemSize. Сам вызов записан как отдельная инструкция.

AST · строки 3831–3831

```
3831 Вызывает MakeBoolOptionalItem(Ctx, ItemSize)
```

<a id="sym-308345"></a>

## PlainProps::UE::FOptionalBindingBase::FOptionalBindingBase

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3841 · function

```
PlainProps::UE::FOptionalBindingBase::FOptionalBindingBase(const FProperty * In,FConcreteTypenameId BindName)
```

AST · строки 3841–3847

```
3842 Инициализирует — : IItemRangeBinding(BindName) , Inner(In) , ItemSize(In->GetElementSize()) , bConstructor(HasConstructor(In)) , bDestructor(HasDestructor(In))
3847 Пустое тело функции.
```

<a id="sym-308346"></a>

## PlainProps::UE::FOptionalBindingBase::InitItem

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3849 · function

```
void PlainProps::UE::FOptionalBindingBase::InitItem(void * Value) const
```

AST · строки 3849–3859

```
3851 Если (bConstructor)
3853   Вызывает ConstructValue(Inner, Value)
3855 Иначе
3857   Вызывает FMemory::Memzero(Value, ItemSize)
```

<a id="sym-308347"></a>

## PlainProps::UE::FIntrusiveOptionalBinding::FIntrusiveOptionalBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3864 · function

```
PlainProps::UE::FIntrusiveOptionalBinding::FIntrusiveOptionalBinding(const FProperty * In)
```

AST · строки 3864–3866

```
3865 Инициализирует — : FOptionalBindingBase(In, GUE.Typenames.IntrusiveOptional)
3866 Пустое тело функции.
```

<a id="sym-308348"></a>

## PlainProps::UE::FIntrusiveOptionalBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3868 · function

```
void PlainProps::UE::FIntrusiveOptionalBinding::ReadItems(FSaveRangeContext & Ctx) const
```

AST · строки 3868–3872

```
3870 Объявляет — bool bSet = Inner->IsIntrusiveOptionalValueSet(Ctx.Request.Range);
3871 Вызывает Ctx.Items.SetAll(bSet ? Ctx.Request.Range : nullptr, uint64(bSet), ItemSize)
```

<a id="sym-308349"></a>

## PlainProps::UE::FIntrusiveOptionalBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3874 · function

```
void PlainProps::UE::FIntrusiveOptionalBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 3874–3888

```
3876 Объявляет — uint8* Value = &Ctx.Request.GetRange<uint8>();
3877 Вызывает Inner->ClearIntrusiveOptionalValue(Value)
3879 Если (Ctx.Request.NumTotal() > 0)
3881   Вызывает InitItem(Value)
3882   Вызывает Ctx.Items.Set(Value, 1, ItemSize)
3884 Иначе
3886   Вызывает Ctx.Items.Set(nullptr, 0, ItemSize)
```

<a id="sym-308350"></a>

## PlainProps::UE::FNonIntrusiveOptionalBinding::FNonIntrusiveOptionalBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3893 · function

```
PlainProps::UE::FNonIntrusiveOptionalBinding::FNonIntrusiveOptionalBinding(const FProperty * In)
```

AST · строки 3893–3895

```
3894 Инициализирует — : FOptionalBindingBase(In, GUE.Typenames.NonIntrusiveOptional)
3895 Пустое тело функции.
```

<a id="sym-308351"></a>

## PlainProps::UE::FNonIntrusiveOptionalBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3897 · function

```
void PlainProps::UE::FNonIntrusiveOptionalBinding::ReadItems(FSaveRangeContext & Ctx) const
```

Передаёт управление ReadBoolOptionalItem с аргументами Ctx, ItemSize. Сам вызов записан как отдельная инструкция.

AST · строки 3897–3900

```
3899 Вызывает ReadBoolOptionalItem(Ctx, ItemSize)
```

<a id="sym-308352"></a>

## PlainProps::UE::FNonIntrusiveOptionalBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3902 · function

```
void PlainProps::UE::FNonIntrusiveOptionalBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 3902–3917

```
3904 Объявляет — uint8* Value = &Ctx.Request.GetRange<uint8>();
3905 Объявляет — bool& bSet = reinterpret_cast<bool&>(Value[ItemSize]);
3906 Если (bDestructor && bSet)
3908   Вызывает DestroyValue(Inner, Value)
3911 Записывает в bSet значение Ctx.Request.NumTotal() > 0
3912 Вызывает Ctx.Items.Set(bSet ? Value : nullptr , 1, ItemSize)
3913 Если (bSet)
3915   Вызывает InitItem(Value)
```

<a id="sym-308353"></a>

## PlainProps::UE::FOptionalBindings::BindNew

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3934 · function

```
const IItemRangeBinding * PlainProps::UE::FOptionalBindings::BindNew(FProperty * Inner)
```

AST · строки 3934–3952

```
3936 Если (HasConstructor(Inner) || HasDestructor(Inner))
3938   Возвращает new FNonIntrusiveOptionalBinding(Inner)
3940 Иначе
3940   Выбор ветви — switch (Inner->GetElementSize())
3942     Ветка 1
3942       Возвращает &Trivial1
3943     Ветка 2
3943       Возвращает &Trivial2
3944     Ветка 4
3944       Возвращает &Trivial4
3945     Ветка 8
3945       Возвращает &Trivial8
3946     Ветка 12
3946       Возвращает &Trivial12
3947     Ветка 16
3947       Возвращает &Trivial16
3948     Ветка 24
3948       Возвращает &Trivial24
3949     Ветка 32
3949       Возвращает &Trivial32
3950     Ветка default
3950       Возвращает new FTrivialOptionalBinding(Inner->GetElementSize())
```

<a id="sym-308354"></a>

## PlainProps::UE::FOptionalBindings::Bind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3955 · function

```
FRangeBinding PlainProps::UE::FOptionalBindings::Bind(FProperty * Inner,FMemberBinding Key)
```

AST · строки 3955–3973

```
3957 Вызывает check(Key.Offset == 0)
3959 Объявляет — bool bIntrusive = Inner->HasIntrusiveUnsetOptionalState();
3960 Объявляет — TMap<FParameterBinding, FRangeBinding>& Bindings = bIntrusive ? IntrusiveBindings : NormalBindings;
3961 Если (const FRangeBinding* Binding = Bindings.Find(FParameterBinding(Key)))
3963   Возвращает *Binding
3967 Объявляет — const IItemRangeBinding* Out = bIntrusive ? new FIntrusiveOptionalBinding(Inner) : BindNew(Inner);
3968 Если (Key.RangeBindings.Num())
3970   Записывает в Key.RangeBindings значение GRanges.Clone(Key.RangeBindings)
3972 Возвращает Bindings.Emplace(Key, FRangeBinding(*Out, ESizeType::Uni))
```

<a id="sym-308355"></a>

## PlainProps::UE::FVerseStringBinding::SaveLeaves

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3985 · function

```
void PlainProps::UE::FVerseStringBinding::SaveLeaves(const void * Range,FLeafRangeAllocator & Out) const
```

AST · строки 3985–3989

```
3987 Объявляет — const void** Ptr = reinterpret_cast<const void**>(const_cast<void*>(Range));
3988 Вызывает TStringBinding<FUtf8String>::SaveLeaves(*Ptr, Out)
```

<a id="sym-308356"></a>

## PlainProps::UE::FVerseStringBinding::LoadLeaves

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3991 · function

```
void PlainProps::UE::FVerseStringBinding::LoadLeaves(void * Range,FLeafRangeLoadView Items) const
```

AST · строки 3991–3996

```
3993 Объявляет — FUtf8String Str;
3994 Вызывает TStringBinding<FUtf8String>::LoadLeaves(&Str, Items)
3995 Записывает в *static_cast<Verse::FNativeString*>(Range) значение MoveTemp(Str)
```

<a id="sym-308357"></a>

## PlainProps::UE::FVerseStringBinding::DiffLeaves

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 3998 · function

```
bool PlainProps::UE::FVerseStringBinding::DiffLeaves(const void * RangeA,const void * RangeB) const
```

AST · строки 3998–4003

```
4000 Объявляет — const void** A = reinterpret_cast<const void**>(const_cast<void*>(RangeA));
4001 Объявляет — const void** B = reinterpret_cast<const void**>(const_cast<void*>(RangeB));
4002 Возвращает TStringBinding<FUtf8String>::DiffLeaves(*A, *B)
```

<a id="sym-308358"></a>

## PlainProps::UE::FStringBindings::SelectBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4017 · function

```
const FRangeBinding & PlainProps::UE::FStringBindings::SelectBinding(uint64 CastFlags) const
```

Границы Ctags · строки 4017–4030

```
4019 Выбор ветви — switch (CastFlags & StringMask)
4021   Ветка CASTCLASS_FStrProperty
4021     Возвращает TChar
4022   Ветка CASTCLASS_FUtf8StrProperty
4022     Возвращает Utf8
4023   Ветка CASTCLASS_FAnsiStrProperty
4023     Возвращает Ansi
4024   Ветка CASTCLASS_FVerseStringProperty
4024     Возвращает Verse
4025   Ветка default
4025     Выходит из ближайшего цикла или switch — break;
4027 Вызывает check(FMath::CountBits64(CastFlags & StringMask) == 1)
4028 Вызывает check(false)
4029 Возвращает TChar
```

<a id="sym-308359"></a>

## PlainProps::UE::FStringBindings::Bind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4032 · function

```
FMemberBinding PlainProps::UE::FStringBindings::Bind(FProperty * Property,uint64 CastFlags) const
```

AST · строки 4032–4040

```
4034 Объявляет — const FRangeBinding& Binding = SelectBinding(CastFlags);
4036 Объявляет — FMemberBinding Out(Property->GetOffset_ForInternal());
4037 Записывает в Out.InnermostType значение FMemberBindType(ReflectLeaf<char8_t>)
4038 Записывает в Out.RangeBindings значение MakeArrayView(&Binding, 1)
4039 Возвращает Out
```

<a id="sym-308360"></a>

## PlainProps::UE::FStaticArrayBinding::FStaticArrayBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4051 · function

```
PlainProps::UE::FStaticArrayBinding::FStaticArrayBinding(uint32 InNum,uint32 InStride)
```

AST · строки 4051–4055

```
4052 Инициализирует — : IItemRangeBinding(GUE.Typenames.StaticArray) , Num(InNum) , Stride(InStride)
4055 Пустое тело функции.
```

<a id="sym-308361"></a>

## PlainProps::UE::FStaticArrayBinding::ReadItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4057 · function

```
void PlainProps::UE::FStaticArrayBinding::ReadItems(FSaveRangeContext & Ctx) const
```

Передаёт управление Ctx.Items.SetAll с аргументами Ctx.Request.Range, Num, Stride. Сам вызов записан как отдельная инструкция.

AST · строки 4057–4057

```
4057 Вызывает Ctx.Items.SetAll(Ctx.Request.Range, Num, Stride)
```

<a id="sym-308362"></a>

## PlainProps::UE::FStaticArrayBinding::MakeItems

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4058 · function

```
void PlainProps::UE::FStaticArrayBinding::MakeItems(FLoadRangeContext & Ctx) const
```

AST · строки 4058–4058

```
4058 Вызывает Ctx.Items.Set(&Ctx.Request.GetRange<uint8>(), Num, Stride)
```

<a id="sym-308363"></a>

## PlainProps::UE::SkipEmptyBases

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4071 · function

```
const UStruct * PlainProps::UE::SkipEmptyBases(const UStruct * In)
```

AST · строки 4071–4087

```
4073 Объявляет — const UStruct* FirstOwner = In->PropertyLink ? In->PropertyLink->GetOwnerChecked<UStruct>() : In;
4074 Если (In != FirstOwner)
4076   Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(In))
4078     Если (!(Struct->StructFlags & STRUCT_ZeroConstructor))
4080       Возвращает In
4084   Возвращает FirstOwner
4086 Возвращает In
```

<a id="sym-308364"></a>

## PlainProps::UE::FPropertyBinder::FPropertyBinder

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4094 · function

```
PlainProps::UE::FPropertyBinder::FPropertyBinder(FBindId Id,EMemberPresence InOccupancy)
```

AST · строки 4094–4097

```
4095 Инициализирует — : Owner(Id) , Occupancy(InOccupancy)
4097 Пустое тело функции.
```

<a id="sym-308365"></a>

## PlainProps::UE::FPropertyBinder::BindSuper

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4099 · prototype

```
void PlainProps::UE::FPropertyBinder::BindSuper(FDeclId SuperId)
```

[Разбор связанной реализации](symbols-0309.md#sym-308391)

<a id="sym-308366"></a>

## PlainProps::UE::FPropertyBinder::BindMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4100 · prototype

```
void PlainProps::UE::FPropertyBinder::BindMember(FProperty * Property)
```

[Разбор связанной реализации](symbols-0309.md#sym-308392)

<a id="sym-308367"></a>

## PlainProps::UE::FPropertyBinder::Interlace

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4101 · prototype

```
void PlainProps::UE::FPropertyBinder::Interlace(TConstArrayView<FAuxMember> Members)
```

Реализация для этой записи пока не установлена.

<a id="sym-308368"></a>

## PlainProps::UE::FPropertyBinder::GetMembers

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4102 · function

```
TConstArrayView<FMemberBinding> PlainProps::UE::FPropertyBinder::GetMembers() const
```

AST · строки 4102–4102

```
4102 Возвращает Members
```

<a id="sym-308369"></a>

## PlainProps::UE::FPropertyBinder::GetMembersFlags

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4103 · function

```
TConstArrayView<EPropertyFlags> PlainProps::UE::FPropertyBinder::GetMembersFlags() const
```

AST · строки 4103–4103

```
4103 Возвращает MemberFlags
```

<a id="sym-308370"></a>

## PlainProps::UE::FPropertyBinder::Declare

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4105 · prototype

```
FStructDeclarationPtr PlainProps::UE::FPropertyBinder::Declare() const
```

[Разбор связанной реализации](symbols-0309.md#sym-308393)

<a id="sym-308371"></a>

## PlainProps::UE::FPropertyBinder::IsDense

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4108 · function

```
bool PlainProps::UE::FPropertyBinder::IsDense()
```

Результат определяет оператор == для левого операнда Occupancy и правого операнда EMemberPresence::RequireAll.

AST · строки 4108–4108

```
4108 Возвращает Occupancy == EMemberPresence::RequireAll
```

<a id="sym-308372"></a>

## PlainProps::UE::FPropertyBinder::Todo

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4125 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::Todo(FProperty * Property)
```

AST · строки 4125–4128

```
4127 Возвращает FMemberBinding(Property->GetOffset_ForInternal())
```

<a id="sym-308373"></a>

## PlainProps::UE::FPropertyBinder::GetOwnerScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4130 · function

```
FScopeId PlainProps::UE::FPropertyBinder::GetOwnerScope()
```

AST · строки 4130–4139

```
4132 Если (!OwnerScope)
4134   Объявляет — FType OwnerType = GUE.Names.Resolve(Owner);
4135   Записывает в OwnerScope значение GUE.Names.NestFlatScope(OwnerType.Scope, {OwnerType.Name.AsConcrete().Id})
4138 Возвращает OwnerScope.GetValue()
```

<a id="sym-308374"></a>

## PlainProps::UE::FPropertyBinder::BindAsRange

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4141 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindAsRange(FProperty * Property,FRangeBinding RangeBinding,FMemberBinding Inner)
```

AST · строки 4141–4156

```
4143 Если (Inner.InnermostType.IsLeaf() && Inner.InnermostType.AsLeaf().Bind.Type == ELeafBindType::BitfieldBool)
4145   Вызывает UE_LOGFMT(LogPlainPropsUObject, Warning, "Property '{Property}' in '{Owner}' is a '{Container}' of bitfield bools, which make no sense. Binding as range of bools.", Property->GetFName(), *Property->GetOwnerStruct()->GetPathName(), GUE.Debug.Print(RangeBinding.GetBindName()))
4148   Записывает в Inner.InnermostType значение FMemberBindType(ReflectArithmetic<bool>)
4151 Объявляет — FMemberBinding Out(Property->GetOffset_ForInternal());
4152 Записывает в Out.InnermostType значение Inner.InnermostType
4153 Записывает в Out.InnermostId значение Inner.InnermostId
4154 Записывает в Out.RangeBindings значение GScratchRanges.Clone(RangeBinding, Inner.RangeBindings)
4155 Возвращает Out
```

<a id="sym-308375"></a>

## PlainProps::UE::FPropertyBinder::BindAsStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4158 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindAsStruct(FProperty * Property,FBindId Id)
```

AST · строки 4158–4164

```
4160 Объявляет — FMemberBinding Out(Property->GetOffset_ForInternal());
4161 Записывает в Out.InnermostId значение FInnerId(Id)
4162 Записывает в Out.InnermostType значение DefaultStructBindType
4163 Возвращает Out
```

<a id="sym-308376"></a>

## PlainProps::UE::FPropertyBinder::BindAsStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4166 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindAsStruct(FProperty * Property,UStruct * Struct)
```

AST · строки 4166–4170

```
4168 Объявляет — FType Type = IndexType(SkipEmptyBases(Struct));
4169 Возвращает BindAsStruct(Property, GUE.Names.IndexBindId(Type))
```

<a id="sym-308377"></a>

## PlainProps::UE::FPropertyBinder::MakeBitfieldBool

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4172 · function

```
FBitfieldBoolBindType PlainProps::UE::FPropertyBinder::MakeBitfieldBool(uint8 BitIdx)
```

AST · строки 4172–4175

```
4174 Возвращает {EMemberKind::Leaf, ELeafBindType::BitfieldBool, BitIdx}
```

<a id="sym-308378"></a>

## PlainProps::UE::FPropertyBinder::BindBool

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4177 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindBool(FBoolProperty * Property)
```

AST · строки 4177–4186

```
4179 Вызывает check(Property->GetByteOffset() == 0)
4180 Объявляет — FMemberBinding Out(Property->GetOffset_ForInternal());
4181 Объявляет — uint8 BitIdx = static_cast<uint8>(FMath::FloorLog2NonZero(Property->GetFieldMask()));
4182 Объявляет — FLeafBindType Type = Property->IsNativeBool() ? FLeafBindType(ELeafBindType::Bool, ELeafWidth::B8) : FLeafBindType(MakeBitfieldBool(BitIdx));
4184 Записывает в Out.InnermostType значение FMemberBindType(Type)
4185 Возвращает Out
```

<a id="sym-308379"></a>

## PlainProps::UE::FPropertyBinder::BindEnum

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4188 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindEnum(FEnumProperty * Property)
```

AST · строки 4188–4196

```
4190 Объявляет — FMemberBinding Out(Property->GetOffset_ForInternal());
4191 Объявляет — FEnumId Id = GUE.Names.IndexEnum(IndexType(Property->GetEnum()));
4192 Записывает в Out.InnermostId значение FInnerId(Id)
4193 Объявляет — FUnpackedLeafType Leaf = {ELeafType::Enum, WidthOfEnum(Property->GetEnum())};
4194 Записывает в Out.InnermostType значение FMemberBindType(Leaf)
4195 Возвращает Out
```

<a id="sym-308380"></a>

## PlainProps::UE::FPropertyBinder::BindByte

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4198 · function

```
FLeafBindType PlainProps::UE::FPropertyBinder::BindByte(FByteProperty * Property,FOptionalInnerId & OutEnumId)
```

AST · строки 4198–4206

```
4200 Если (const UEnum* Enum = Property->GetIntPropertyEnum())
4202   Записывает в OutEnumId значение FInnerId(GUE.Names.IndexEnum(IndexType(Enum)))
4203   Возвращает FLeafBindType(ELeafBindType::Enum, ELeafWidth::B8)
4205 Возвращает FLeafBindType(ELeafBindType::IntU, ELeafWidth::B8)
```

<a id="sym-308381"></a>

## PlainProps::UE::FPropertyBinder::BindNumeric

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4208 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindNumeric(FNumericProperty * Property,uint64 Flags)
```

AST · строки 4208–4226

```
4210 Объявляет — FMemberBinding Out(Property->GetOffset_ForInternal());
4211 Объявляет — bool bFloat = HasAny<CASTCLASS_FFloatProperty | CASTCLASS_FDoubleProperty>(Flags);
4212 Объявляет — bool bIntS = HasAny<CASTCLASS_FInt8Property | CASTCLASS_FInt16Property | CASTCLASS_FIntProperty | CASTCLASS_FInt64Property>(Flags);
4213 Если (HasAny<CASTCLASS_FByteProperty>(Flags))
4215   Объявляет — FLeafBindType Leaf = BindByte(static_cast<FByteProperty*>(Property), /* out enum */ Out.InnermostId);
4216   Записывает в Out.InnermostType значение FMemberBindType(Leaf)
4218 Иначе
4220   Объявляет — ELeafType Type = bFloat ? ELeafType::Float : (bIntS ? ELeafType::IntS : ELeafType::IntU);
4221   Объявляет — FUnpackedLeafType Leaf = {Type, WidthOf(Property->GetElementSize())};
4222   Записывает в Out.InnermostType значение FMemberBindType(Leaf)
4225 Возвращает Out
```

<a id="sym-308382"></a>

## PlainProps::UE::FPropertyBinder::BindArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4228 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindArray(FArrayProperty * Property)
```

AST · строки 4228–4242

```
4230 Объявляет — FMemberBinding Inner = BindSingleProperty(Property->Inner);
4232 Объявляет — const bool bIsOverridable = Property->HasAnyPropertyFlags(CPF_ExperimentalOverridableLogic);
4234 Если (bIsOverridable)
4236   Возвращает BindAsStruct(Property, GCachedArrayBindings.BindOverridableArray(Property, Inner))
4238 Иначе
4240   Возвращает BindAsRange(Property, AllocateArrayBinding(Property), Inner)
```

<a id="sym-308383"></a>

## PlainProps::UE::FPropertyBinder::BindMap

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4243 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindMap(FMapProperty * Property)
```

AST · строки 4243–4253

```
4245 Объявляет — FMemberBinding Key = BindSingleProperty(Property->KeyProp);
4246 Объявляет — FMemberBinding Value = BindSingleProperty(Property->ValueProp);
4247 Объявляет — FMemberBinding Pair = GPairs.Bind(Key, Value);
4248 Объявляет — FBindId PairId = Pair.InnermostId.Get().AsStructBindId();
4250 Объявляет — bool bFreezable = EnumHasAnyFlags(Property->MapFlags, EMapPropertyFlags::UsesMemoryImageAllocator);
4251 Возвращает bFreezable ? BindAsRange(Property, GMaps.BindFreezable(Property, PairId, {Key, Value, Pair}), Pair) : BindAsStruct(Property, GMaps.BindNormal(Property, PairId, {Key, Value, Pair}))
```

<a id="sym-308384"></a>

## PlainProps::UE::FPropertyBinder::BindSet

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4254 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindSet(FSetProperty * Property)
```

AST · строки 4254–4258

```
4256 Объявляет — FMemberBinding Elem = BindSingleProperty(Property->ElementProp);
4257 Возвращает BindAsStruct(Property, GSets.Bind(Property, Elem))
```

<a id="sym-308385"></a>

## PlainProps::UE::FPropertyBinder::BindOptional

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4259 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindOptional(FOptionalProperty * Property)
```

AST · строки 4259–4263

```
4261 Объявляет — FMemberBinding Inner = BindSingleProperty(Property->GetValueProperty());
4262 Возвращает BindAsRange(Property, GOptionals.Bind(Property->GetValueProperty(), Inner), Inner)
```

<a id="sym-308386"></a>

## PlainProps::UE::FPropertyBinder::BindVValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4266 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindVValue(FVValueProperty * Property)
```

Возвращает результат Todo с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4266–4266

```
4266 Возвращает Todo(Property)
```

<a id="sym-308387"></a>

## PlainProps::UE::FPropertyBinder::BindVRestValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4267 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindVRestValue(FVRestValueProperty * Property)
```

Возвращает результат Todo с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4267–4267

```
4267 Возвращает Todo(Property)
```

<a id="sym-308388"></a>

## PlainProps::UE::FPropertyBinder::BindSingleProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4270 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindSingleProperty(FProperty * Property)
```

AST с фрагментами · строки 4270–4344

```
4272 Объявляет — FName PropertyTypename = Property->GetClass()->GetFName();
4273 Объявляет — uint64 Flags = Property->GetCastFlags();
4274 Если (HasAny<LeafMask>(Flags))
4276   Если (HasAny<CASTCLASS_FNumericProperty>(Flags))
4278     Возвращает BindNumeric(static_cast<FNumericProperty*>(Property), Flags)
4280   Возвращает HasAny<CASTCLASS_FEnumProperty>(Flags) ? BindEnum(static_cast<FEnumProperty*>(Property)) : BindBool(static_cast<FBoolProperty*>(Property))
4284 Иначе
4284   Если (HasAny<CommonStructMask>(Flags))
4286     Возвращает BindAsStruct(Property, FlagsToCommonBindId(Flags & CommonStructMask))
4288   Иначе
4288     Если (HasAny<CASTCLASS_FStructProperty>(Flags))
4290       Возвращает BindAsStruct(Property, static_cast<FStructProperty*>(Property)->Struct)
4292     Иначе
4292       Если (HasAny<ContainerMask>(Flags))
4294         Если (HasAny<CASTCLASS_FArrayProperty>(Flags))
4296           Возвращает BindArray(static_cast<FArrayProperty*>(Property))
4298         Если (HasAny<CASTCLASS_FMapProperty>(Flags))
4300           Возвращает BindMap(static_cast<FMapProperty*>(Property))
4302         Возвращает HasAny<CASTCLASS_FSetProperty>(Flags) ? BindSet(static_cast<FSetProperty*>(Property)) : BindOptional(static_cast<FOptionalProperty*>(Property))
4306       Иначе
4306         Если (HasAny<StringMask>(Flags))
4308           Возвращает GStrings.Bind(Property, Flags)
4310         Иначе
4310           Если (HasAny<MiscMask>(Flags))
4312             Объявляет — FBindId BindId = HasAny<CASTCLASS_FInterfaceProperty>(Flags) ? BindInterface(static_cast<FInterfaceProperty*>(Property)) : BindSparseDelegate(Owner, static_cast<FMulticastSparseDelegateProperty*>(Property));
4315             Возвращает BindAsStruct(Property, BindId)
4317 Ветка препроцессора — #if WITH_VERSE_VM
4318   Вложенное определение — else if (HasAny<CASTCLASS_FVValueProperty | CASTCLASS_FVRestValueProperty>(Flags))
4324   Ветка препроцессора — #else // Verse BPVM
4325     Фрагмент с неоднозначным синтаксисом — else { if (PropertyTypename == VerseFunctionProperty) // FVerseFunctionProperty {
4329     Возвращает BindAsStruct(Property, GUE.Structs.VerseFunction)
```

<a id="sym-308389"></a>

## PlainProps::UE::FPropertyBinder::MakeStaticArrayTypename

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4346 · function

```
FType PlainProps::UE::FPropertyBinder::MakeStaticArrayTypename(FName PropertyName)
```

AST · строки 4346–4349

```
4348 Возвращает { GetOwnerScope(), GUE.Names.MakeTypename(PropertyName) }
```

<a id="sym-308390"></a>

## PlainProps::UE::FPropertyBinder::BindProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4351 · function

```
FMemberBinding PlainProps::UE::FPropertyBinder::BindProperty(FProperty * Property)
```

AST · строки 4351–4408

```
4353 Объявляет — FMemberBinding Out = BindSingleProperty(Property);
4354 Если (Property->GetSize() == Property->GetElementSize())
4356   Возвращает Out
4360 Объявляет — uint32 TotalSize = static_cast<uint32>(Property->GetSize());
4361 Объявляет — uint32 ElementSize = static_cast<uint32>(Property->GetElementSize());
4362 Объявляет — uint32 ArrayDim = TotalSize / ElementSize;
4363 Вызывает check(ArrayDim * ElementSize == TotalSize)
4364 Если (Occupancy == EMemberPresence::RequireAll || ArrayDim > FStructDeclaration::MaxMembers)
4375   Объявляет — const FStaticArrayBinding& ItemBinding = *new FStaticArrayBinding(ArrayDim, ElementSize);
4376   Объявляет — ESizeType SizeType = ArrayDim < 256 ? ESizeType::U8 : ((ArrayDim < 65536) ? ESizeType::U16 : ESizeType::U32);
4377   Записывает в Out.RangeBindings значение GScratchRanges.Clone(FRangeBinding(ItemBinding, SizeType), Out.RangeBindings)
4379 Иначе
4382   Объявляет — FType StaticArrayType = MakeStaticArrayTypename(Property->GetFName());
4383   Объявляет — FDualStructId StaticArrayId{GUE.Names.IndexStruct(StaticArrayType)};
4385   Объявляет — TArray<FMemberBinding, TInlineAllocator<64>> ElemBindings;
4386   Вызывает ElemBindings.Init(Out, ArrayDim)
4387   Объявляет — uint64 Offset = 0;
4388   Перебор — for (FMemberBinding& Element : ElemBindings)
4390     Записывает в Element.Offset значение Offset
4391     Обновляет Offset операцией += с ElementSize
4394   Объявляет — TConstArrayView<FMemberId> Numerals = GUE.Numerals.MakeRange(IntCastChecked<uint16>(ArrayDim));
4395   Объявляет — TArray<FMemberSpec, TInlineAllocator<64>> ElemSpecs;
4396   Вызывает ElemSpecs.Init(ToSpec(Out), ArrayDim)
4397   Объявляет — FStructSpec Spec = {StaticArrayId, NoId, 0, EMemberPresence::AllowSparse, Numerals, { ElemSpecs }};
4400   Вызывает GUE.Schemas.BindStruct(StaticArrayId, ElemBindings, Spec)
4402   Записывает в Out.InnermostType значение DefaultStructBindType
4403   Записывает в Out.InnermostId значение FInnerId(StaticArrayId)
4404   Записывает в Out.RangeBindings значение {}
4407 Возвращает Out
```

<a id="sym-308391"></a>

## PlainProps::UE::FPropertyBinder::BindSuper

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4411 · function

```
void PlainProps::UE::FPropertyBinder::BindSuper(FDeclId SuperId)
```

AST · строки 4411–4421

```
4413 Вызывает check(!IsDense())
4415 Записывает в Super значение SuperId
4417 Объявляет — FMemberBinding Member;
4418 Записывает в Member.InnermostType значение SuperStructBindType
4419 Записывает в Member.InnermostId значение FInnerId(SuperId)
4420 Вызывает Members.Emplace(Member)
```

<a id="sym-308392"></a>

## PlainProps::UE::FPropertyBinder::BindMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4423 · function

```
void PlainProps::UE::FPropertyBinder::BindMember(FProperty * Property)
```

AST · строки 4423–4429

```
4425 Вызывает Members.Emplace(BindProperty(Property))
4426 Вызывает Specs.Emplace(ToSpec(Members.Last()))
4427 Вызывает Names.Emplace(GUE.Names.NameMember(Property->GetFName()))
4428 Вызывает MemberFlags.Emplace(Property->PropertyFlags)
```

<a id="sym-308393"></a>

## PlainProps::UE::FPropertyBinder::Declare

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4431 · function

```
FStructDeclarationPtr PlainProps::UE::FPropertyBinder::Declare() const
```

AST · строки 4431–4434

```
4433 Возвращает PlainProps::Declare({LowerCast(Owner), Super, 0, Occupancy, Names, {Specs}})
```

<a id="sym-308394"></a>

## PlainProps::UE::FMetadataBindings::BindMetadata

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4436 · function

```
void PlainProps::UE::FMetadataBindings::BindMetadata(FBindId Id,TConstArrayView<EPropertyFlags> Members)
```

AST · строки 4436–4444

```
4438 Если (Id.Idx >= static_cast<uint32>(Metadatas.Num()))
4440   Вызывает Metadatas.SetNum(Id.Idx + 1)
4442 Вызывает checkf(!Metadatas[Id.Idx].IsValid(), TEXT("'%s' metadata already bound"), *Debug.Print(Id))
4443 Записывает в Metadatas[Id.Idx] значение FMemberMetadata { .Flags = TArray<EPropertyFlags>(Members) }
```

<a id="sym-308395"></a>

## PlainProps::UE::FMetadataBindings::DropMetadata

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4446 · function

```
void PlainProps::UE::FMetadataBindings::DropMetadata(FBindId Id)
```

AST · строки 4446–4450

```
4448 Вызывает checkf(Id.Idx < (uint32)Metadatas.Num(), TEXT("'%s' is unbound"), *Debug.Print(Id))
4449 Вызывает Metadatas[Id.Idx].Reset()
```

<a id="sym-308396"></a>

## PlainProps::UE::FMetadataBindings::GetMemberFlags

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4452 · function

```
TConstArrayView<EPropertyFlags> PlainProps::UE::FMetadataBindings::GetMemberFlags(FBindId Id) const
```

AST · строки 4452–4456

```
4454 Вызывает checkf(Id.Idx < (uint32)Metadatas.Num(), TEXT("'%s' is unbound"), *Debug.Print(Id))
4455 Возвращает Metadatas[Id.Idx].Flags
```

<a id="sym-308397"></a>

## PlainProps::UE::IndexPropertyMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4461 · function

```
FDualStructId PlainProps::UE::IndexPropertyMeta(const FField * Property)
```

AST · строки 4461–4510

```
4463 Объявляет — FName MemberTypename = Property->GetFName();
4464 Объявляет — uint64 Flags = Property->GetCastFlags();
4465 Если (HasAny<LeafMask>(Flags))
4467   Если (HasAny<CASTCLASS_FNumericProperty>(Flags))
4469     Если (HasAny<CASTCLASS_FByteProperty>(Flags))
4471       Возвращает GUE.Properties.ByteProperty
4474     Возвращает GUE.Properties.Property
4476   Возвращает HasAny<CASTCLASS_FEnumProperty>(Flags) ? GUE.Properties.EnumProperty : GUE.Properties.BoolProperty
4480 Иначе
4480   Если (HasAny<CASTCLASS_FStructProperty>(Flags))
4482     Возвращает GUE.Properties.StructProperty
4484   Иначе
4484     Если (HasAny<CASTCLASS_FClassProperty>(Flags))
4486       Возвращает GUE.Properties.ClassProperty
4488     Иначе
4488       Если (HasAny<CASTCLASS_FObjectPropertyBase>(Flags))
4490         Возвращает GUE.Properties.ObjectPropertyBase
4492       Иначе
4492         Если (HasAny<ContainerMask>(Flags))
4494           Если (HasAny<CASTCLASS_FArrayProperty>(Flags))
4496             Возвращает GUE.Properties.ArrayProperty
4498           Если (HasAny<CASTCLASS_FMapProperty>(Flags))
4500             Возвращает GUE.Properties.MapProperty
4502           Возвращает HasAny<CASTCLASS_FSetProperty>(Flags) ? GUE.Properties.SetProperty : GUE.Properties.OptionalProperty
4509 Возвращает GUE.Properties.Property
```

<a id="sym-308398"></a>

## PlainProps::UE::ShouldBind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4516 · function

```
bool PlainProps::UE::ShouldBind(const FProperty * Property)
```

AST · строки 4516–4529

```
4518 Если (Property->PropertyFlags & GDontBind)
4520   Возвращает false
4523 Если (HasAny<CASTCLASS_FStructProperty>(Property->GetCastFlags()))
4525   Возвращает ShouldBind(static_cast<const FStructProperty*>(Property)->Struct)
4528 Возвращает true
```

<a id="sym-308399"></a>

## PlainProps::UE::ShouldBind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4531 · function

```
bool PlainProps::UE::ShouldBind(const UStruct * Struct)
```

AST · строки 4531–4557

```
4533 Цикл — for (FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
4535   Если (ShouldBind(Property))
4537     Возвращает true
4540 Если (Struct->HasAnyCastFlags(CASTCLASS_UScriptStruct))
4542   Возвращает !!(static_cast<const UScriptStruct*>(Struct)->StructFlags & STRUCT_SerializeNative)
4544 Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
4550   Объявляет — FBindId Id = GUE.Names.IndexBindId(IndexType(Struct));
4551   Если (GUE.Customs.FindStruct(Id))
4553     Возвращает true
4556 Возвращает false
```

<a id="sym-308400"></a>

## PlainProps::UE::BindMembers

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4559 · function

```
void PlainProps::UE::BindMembers(FPropertyBinder & Out,const UStruct * Struct)
```

AST · строки 4559–4568

```
4561 Цикл — for (FProperty* It = Struct->PropertyLink; It && It->GetOwner<UStruct>() == Struct; It = It->PropertyLinkNext)
4563   Если (ShouldBind(It))
4565     Вызывает Out.BindMember(It)
```

<a id="sym-308401"></a>

## PlainProps::UE::BindSuperMembers

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4570 · function

```
void PlainProps::UE::BindSuperMembers(FPropertyBinder & Out,const UStruct * Struct)
```

AST · строки 4570–4580

```
4572 Если (const UStruct* Super = Struct->GetInheritanceSuper())
4574   Вызывает BindSuperMembers(Out, Super)
4575   Если (ShouldBind(Super))
4577     Вызывает BindMembers(Out, Super)
```

<a id="sym-308402"></a>

## PlainProps::UE::GetSuperToBind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4582 · function

```
const UStruct * PlainProps::UE::GetSuperToBind(const UStruct * Struct)
```

AST · строки 4582–4594

```
4584 Объявляет — const UStruct* Super = Struct->GetInheritanceSuper();
4585 Цикл с условием — while (Super)
4587   Если (ShouldBind(Super))
4589     Возвращает SkipEmptyBases(Super)
4591   Записывает в Super значение Super->GetInheritanceSuper()
4593 Возвращает nullptr
```

<a id="sym-308403"></a>

## PlainProps::UE::BindStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4596 · function

```
void PlainProps::UE::BindStruct(FBindId Id,const UStruct * Struct)
```

AST · строки 4596–4637

```
4598 Если (GUE.Customs.FindStruct(Id))
4600   Завершает вызов без значения
4603 Если (GUE.Schemas.FindStruct(Id))
4605   Завершает вызов без значения
4608 Объявляет — FPropertyBinder Binder(Id, GetOccupancy(Struct));
4609 Если (const UStruct* Super = GetSuperToBind(Struct))
4611   Если (Binder.IsDense())
4614     Цикл — for (; Super; Super = GetSuperToBind(Super))
4616       Вызывает BindMembers(/* out */ Binder, Super)
4619   Иначе
4621     Объявляет — FDeclId SuperId = GUE.Names.IndexDeclId(IndexType(Super));
4622     Вызывает Binder.BindSuper(SuperId)
4626 Вызывает BindMembers(/* out */ Binder, Struct)
4628 Вызывает GUE.Schemas.BindStruct(Id, Binder.GetMembers(), Binder.Declare())
4629 Вызывает GUE.Metadatas.BindMetadata(Id, Binder.GetMembersFlags())
4630 Вызывает GUE.DynamicIds.AddStruct(Struct, Id)
4633 Если (Struct->HasAnyCastFlags(CASTCLASS_UScriptStruct))
4635   Вызывает GUE.Defaults.Bind(Id, static_cast<const UScriptStruct*>(Struct))
```

<a id="sym-308404"></a>

## PlainProps::UE::GetPropertiesToSkip

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4639 · function

```
EPropertyFlags PlainProps::UE::GetPropertiesToSkip(EBindMode Mode)
```

AST · строки 4639–4647

```
4641 Выбор ветви — switch (Mode)
4643   Ветка EBindMode::Source
4643     Возвращает CPF_Transient | CPF_Deprecated | CPF_SkipSerialization
4644   Ветка EBindMode::Runtime
4644     Возвращает CPF_Transient | CPF_Deprecated | CPF_SkipSerialization | CPF_EditorOnly
4645   Ветка default
4645     Возвращает CPF_None
```

<a id="sym-308405"></a>

## PlainProps::UE::GetStructsToSkip

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4649 · function

```
TArray<FBindId> PlainProps::UE::GetStructsToSkip(EBatchType BatchType)
```

AST · строки 4649–4657

```
4651 Выбор ветви — switch (BatchType)
4653   Ветка EBatchType::Plain
4653     Возвращает { GUE.Structs.VerseFunction }
4654   Ветка EBatchType::Linker
4654     Возвращает { GUE.Structs.VerseFunction, GUE.Structs.SoftObjectPath, GUE.Structs.PropertyBag }
4655   Ветка default
4655     Возвращает {}
```

<a id="sym-308406"></a>

## PlainProps::UE::InitPropertiesMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4659 · function

```
void PlainProps::UE::InitPropertiesMeta()
```

AST · строки 4659–4672

```
4661 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.Property, sizeof(FProperty), alignof(FProperty))
4662 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.EnumProperty, sizeof(FEnumProperty), alignof(FEnumProperty))
4663 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.BoolProperty, sizeof(FBoolProperty), alignof(FBoolProperty))
4664 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.ByteProperty, sizeof(FByteProperty), alignof(FByteProperty))
4665 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.StructProperty, sizeof(FStructProperty), alignof(FStructProperty))
4666 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.ClassProperty, sizeof(FClassProperty), alignof(FClassProperty))
4667 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.ObjectPropertyBase, sizeof(FObjectPropertyBase), alignof(FObjectPropertyBase))
4668 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.ArrayProperty, sizeof(FArrayProperty), alignof(FArrayProperty))
4669 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.SetProperty, sizeof(FSetProperty), alignof(FSetProperty))
4670 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.MapProperty, sizeof(FMapProperty), alignof(FMapProperty))
4671 Вызывает GUE.Defaults.BindZeroes(GUE.Properties.OptionalProperty, sizeof(FOptionalProperty), alignof(FOptionalProperty))
```

<a id="sym-308407"></a>

## PlainProps::UE::InitBatchedProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4674 · function

```
void PlainProps::UE::InitBatchedProperties(EBatchType BatchType)
```

AST · строки 4674–4688

```
4676 Вызывает GUE.Defaults.BindZeroes(GUE.Structs.FieldPath, sizeof(FFieldPath), alignof(FFieldPath))
4677 Вызывает GUE.Defaults.BindZeroes(GUE.Structs.Name, sizeof(FName), alignof(FName))
4678 Вызывает GUE.Defaults.BindStatic(GUE.Structs.Text, &FText::GetEmpty())
4679 Вызывает GUE.Defaults.BindZeroes(GUE.Structs.ClassPtr, sizeof(TSubclassOf<UClass>), alignof(TSubclassOf<UClass>))
4680 Вызывает GUE.Defaults.BindZeroes(GUE.Structs.ObjectPtr, sizeof(FObjectPtr), alignof(FObjectPtr))
4681 Вызывает GUE.Defaults.BindZeroes(GUE.Structs.WeakObjectPtr, sizeof(FWeakObjectPtr), alignof(FWeakObjectPtr))
4682 Вызывает GUE.Defaults.BindZeroes(GUE.Structs.SoftObjectPtr, sizeof(FSoftObjectPtr), alignof(FSoftObjectPtr))
4683 Вызывает GUE.Defaults.BindZeroes(GUE.Structs.LazyObjectPtr, sizeof(FLazyObjectPtr), alignof(FLazyObjectPtr))
4684 Если (BatchType == EBatchType::Linker)
4686   Вызывает GUE.Defaults.BindZeroes(GUE.Structs.SoftObjectPath, sizeof(FSoftObjectPath), alignof(FSoftObjectPath))
```

<a id="sym-308408"></a>

## PlainProps::UE::SchemaBindAllTypes

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4690 · function

```
void PlainProps::UE::SchemaBindAllTypes(EBindMode Mode,EBatchType BatchType)
```

AST · строки 4690–4739

```
4692 Вызывает InitPropertiesMeta()
4693 Вызывает InitBatchedProperties(BatchType)
4695 Записывает в GDontBind значение GetPropertiesToSkip(Mode)
4698 Цикл — for (TObjectIterator<UEnum> It; It; ++It)
4700   Вызывает DeclareEnum(*It)
4704 Объявляет — TArray<FBindId> SkipStructs = GetStructsToSkip(BatchType);
4705 Цикл — for (TObjectIterator<UStruct> It; It; ++It)
4707   Объявляет — const UStruct* Struct = *It;
4708   Объявляет — FBindId Id = GUE.Names.IndexBindId(IndexType(Struct));
4709   Если (Algo::Find(SkipStructs, Id))
4711     Переходит к следующей итерации — continue;
4715   Объявляет — bool bSkipStruct = false;
4716   Перебор — for (const UStruct* Base : UStruct::FConstSuperStructIterator(Struct->GetClass()))
4718     Объявляет — FBindId BaseId = GUE.Names.IndexBindId(IndexType(Base));
4719     Если (Algo::Find(SkipStructs, BaseId))
4721       Записывает в bSkipStruct значение true
4722       Выходит из ближайшего цикла или switch — break;
4726   Если (bSkipStruct)
4728     Переходит к следующей итерации — continue;
4731   Вызывает BindStruct(Id, Struct)
4732   Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
4733     Вызывает BindStructMeta(GUE.Names.IndexBindId(IndexStructMeta(Struct)), Struct)
4736   Вызывает GScratchRanges.Reset()
4738 Вызывает GScratchRanges.Empty()
```

<a id="sym-308409"></a>

## PlainProps::UE::FPlainPropsBindingScope::FPlainPropsBindingScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4747 · function

```
PlainProps::UE::FPlainPropsBindingScope::FPlainPropsBindingScope()
```

AST · строки 4747–4787

```
4748 Инициализирует — : Transform() , Guid() , Color() , LinearColor() , FieldPath(GUE.Structs.FieldPath) , Delegate(GUE.Structs.Delegate) , InstancedStruct(GUE.Structs.InstancedStruct) , InlineMulticast({ GUE.Structs.MulticastInlineDelegate, GUE.Structs.MulticastDelegate }) , VerseFunction(GUE.Structs.VerseFunction) , DynamicallyTypedValue(GUE.Structs.DynamicallyTypedValue) , ReferencePropertyValue(GUE.Structs.ReferencePropertyValue) #if PP_OVERRIDE_OBJECT_LOADING , ClassFlags() , FunctionFlags() , StructFlags() , PropertyFlags() , Property(GUE.Properties.Property) , EnumProperty(GUE.Properties.EnumProperty) , BoolProperty(GUE.Properties.BoolProperty) , ByteProperty(GUE.Properties.ByteProperty) , StructProperty(GUE.Properties.StructProperty) , ClassProperty(GUE.Properties.ClassProperty) , ArrayProperty(GUE.Properties.ArrayProperty) , SetProperty(GUE.Properties.SetProperty) , MapProperty(GUE.Properties.MapProperty) , OptionalProperty(GUE.Properties.OptionalProperty) , ObjectPropertyBase(GUE.Properties.ObjectPropertyBase) , Struct(GUE.Structs.Struct) , Class(GUE.Structs.Class) , Function(GUE.Structs.Function) , ScriptStruct(GUE.Structs.ScriptStruct) , ImplementedInterface()
4782 Вызывает GUE.Defaults.BindStatic(Transform.BindId, &DefaultTransform)
4783 Вызывает GUE.Defaults.BindZeroes<FGuid>(Guid.BindId)
4784 Вызывает GUE.Defaults.BindZeroes<FColor>(Color.BindId)
4785 Вызывает GUE.Defaults.BindZeroes<FLinearColor>(LinearColor.BindId)
4786 Вызывает GUE.Defaults.BindZeroes<FInstancedStruct>(InstancedStruct.BindId)
```

<a id="sym-308410"></a>

## PlainProps::UE::FPlainPropsBindingScope::~FPlainPropsBindingScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4789 · function

```
PlainProps::UE::FPlainPropsBindingScope::~FPlainPropsBindingScope()
```

AST · строки 4789–4796

```
4791 Вызывает GUE.Defaults.Drop(Transform.BindId)
4792 Вызывает GUE.Defaults.Drop(Guid.BindId)
4793 Вызывает GUE.Defaults.Drop(Color.BindId)
4794 Вызывает GUE.Defaults.Drop(LinearColor.BindId)
4795 Вызывает GUE.Defaults.Drop(InstancedStruct.BindId)
```

<a id="sym-308411"></a>

## FPlainPropsUObjectModule::StartupModule

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4843 · function

```
void FPlainPropsUObjectModule::StartupModule()
```

AST · строки 4843–4849

```
4845 Объявляет — using namespace PlainProps;
4846 Объявляет — using namespace PlainProps::UE;
4847 Записывает в DebugIdScopePtr значение MakeUnique<DbgVis::FIdScope>(GUE.Names, "SensName")
4848 Записывает в BindingScopePtr значение MakeUnique<FPlainPropsBindingScope>()
```

<a id="sym-308412"></a>

## FPlainPropsUObjectModule::ShutdownModule

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 4851 · function

```
void FPlainPropsUObjectModule::ShutdownModule()
```

AST · строки 4851–4855

```
4853 Вызывает BindingScopePtr.Reset()
4854 Вызывает DebugIdScopePtr.Reset()
```

<a id="sym-308413"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindingsInternal.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlainPropsUObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-308414"></a>

## PlainProps::UE::IndexStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindingsInternal.h, строка 19 · prototype

```
FType PlainProps::UE::IndexStruct(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308045)

<a id="sym-308415"></a>

## PlainProps::UE::ShouldBind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindingsInternal.h, строка 20 · prototype

```
bool PlainProps::UE::ShouldBind(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308399)

<a id="sym-308416"></a>

## PlainProps::UE::SkipEmptyBases

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindingsInternal.h, строка 21 · prototype

```
const UStruct * PlainProps::UE::SkipEmptyBases(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308363)

<a id="sym-308417"></a>

## PlainProps::UE::IndexStructMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindingsInternal.h, строка 24 · prototype

```
FType PlainProps::UE::IndexStructMeta(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308046)

Комментарий исходника

```
Helpers for native UField and FProperty meta bindings
```

<a id="sym-308418"></a>

## PlainProps::UE::BindStructMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindingsInternal.h, строка 25 · prototype

```
void PlainProps::UE::BindStructMeta(FBindId Id,const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308538)

<a id="sym-308419"></a>

## PlainProps::UE::IndexPropertyMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindingsInternal.h, строка 26 · prototype

```
FDualStructId PlainProps::UE::IndexPropertyMeta(const FField * Property)
```

[Разбор связанной реализации](symbols-0309.md#sym-308397)

<a id="sym-308420"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 17 · prototype

```
FFieldPath_Private PP_DEFINE_PRIVATE_MEMBER_PTR(FFieldPath,ResolvedOwner,TWeakObjectPtr<UStruct>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308421"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 18 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FFieldPath,Path,TArray<FName>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308422"></a>

## PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 21 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END () PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN(FOverriddenPropertyNodeIdDiff_Private)
```

[Одноимённые определения макроса](macros.md#macro-1647)

<a id="sym-308423"></a>

## PlainProps::UE::HasAnyCastClassFlags

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 29 · function

```
bool PlainProps::UE::HasAnyCastClassFlags(uint64 Flags)
```

AST · строки 29–32

```
31 Возвращает (Mask & Flags) != 0
```

<a id="sym-308424"></a>

## PlainProps::UE::GetRelativePathName

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 36 · function

```
void PlainProps::UE::GetRelativePathName(const UObject * Object,FStringBuilderBase & Out)
```

AST · строки 36–57

```
38 Объявляет — const UObject* Outer = Object->GetOuter();
39 Если (Outer)
41   Если (const UObject* NextOuter = Outer->GetOuter())
43     Вызывает GetRelativePathName(Outer, Out)
46     Если (Outer->GetClass() != UPackage::StaticClass() && NextOuter->GetClass() == UPackage::StaticClass())
48       Операция — Out << SUBOBJECT_DELIMITER_CHAR
50     Иначе
52       Операция — Out << TEXT('.')
55   Вызывает Object->GetFName().AppendString(Out)
```

<a id="sym-308425"></a>

## PlainProps::UE::GetRelativePathName

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 59 · function

```
FString PlainProps::UE::GetRelativePathName(const UObject * Object)
```

AST · строки 59–64

```
61 Объявляет — TStringBuilder<256> Out;
62 Вызывает GetRelativePathName(Object, Out)
63 Возвращает FString(FStringView(Out))
```

<a id="sym-308426"></a>

## PlainProps::UE::ToString

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 66 · function

```
FAnsiStringView PlainProps::UE::ToString(EDiffObjectNodeType Type)
```

AST · строки 66–70

```
68 Объявляет — FAnsiStringView Types[5] = { ("NotInA"), ("NotInB"), ("Class"), ("Object"), ("Property") };
69 Возвращает Types[(uint8)Type]
```

<a id="sym-308427"></a>

## PlainProps::UE::IsChildOf

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 73 · function

```
bool PlainProps::UE::IsChildOf(const UStruct * Struct,FName BaseName)
```

AST · строки 73–83

```
75 Перебор — for (const UStruct* It : Struct->GetSuperStructIterator())
77   Если (It->GetFName() == BaseName)
79     Возвращает true
82 Возвращает false
```

<a id="sym-308428"></a>

## PlainProps::UE::IgnoreDiff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 85 · function

```
bool PlainProps::UE::IgnoreDiff(const void * A,const void * B,const FProperty * Property,FDiffObjectContext & Ctx)
```

AST с фрагментами · строки 85–163

```
87 Объявляет — const FDiffObjectFilter& Flt = Ctx.Filter;
88 Объявляет — const uint64 CastFlags = Property->GetCastFlags();
89 Объявляет — const FName PropertyName = Property->GetFName();
90 Объявляет — const UStruct* OwnerStruct = Property->GetOwnerStruct();
92 Объявляет — auto ReturnDiff = [&Ctx](bool bDiff) FORCENOINLINE { // place breakpoint(s) here if (bDiff) { ++Ctx.NumIgnoredDiffs; return true; } return false; };
105 Если (CastFlags & Flt.IgnoreCastFlags)
107   Возвращает ReturnDiff(true)
112 Если (Flt.IgnoreStructs.Contains(OwnerStruct->GetFName()))
114   Возвращает ReturnDiff(true)
117 Если (Flt.IgnorePropertiesForStructs.Contains(TPair<FName, FName>{ PropertyName, OwnerStruct->GetFName() }))
119   Возвращает ReturnDiff(true)
124 Если (const FName* BaseName = Flt.IgnorePropertiesForBases.Find(PropertyName))
126   Возвращает ReturnDiff(IsChildOf(OwnerStruct, *BaseName))
131 Объявляет — TArray<FName, TInlineAllocator<2>> StructNames;
132 Если (const FStructProperty* StructProp = CastField<FStructProperty>(Property))
134   Вызывает StructNames.Add(StructProp->Struct->GetFName())
136 Иначе
136   Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
138     Если (const FStructProperty* InnerProp = CastField<FStructProperty>(ArrayProp->Inner))
140       Вызывает StructNames.Add(InnerProp->Struct->GetFName())
143   Иначе
143     Если (const FMapProperty* MapProp = CastField<FMapProperty>(Property))
145       Если (const FStructProperty* KeyProp = CastField<FStructProperty>(MapProp->GetKeyProperty()))
147         Вызывает StructNames.Add(KeyProp->Struct->GetFName())
149       Если (const FStructProperty* ValueProp = CastField<FStructProperty>(MapProp->GetValueProperty()))
151         Вызывает StructNames.Add(ValueProp->Struct->GetFName())
154 Перебор — for (FName StructName : StructNames)
156   Если (Flt.IgnoreStructs.Contains(StructName))
158     Возвращает ReturnDiff(true)
162 Возвращает ReturnDiff(false)
```

<a id="sym-308429"></a>

## PlainProps::UE::IgnoreDiff::__anon41e508be0102

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 93 · function

```
PlainProps::UE::IgnoreDiff::__anon41e508be0102(bool bDiff)
```

Лямбда AST · строки 93–101

```
92 Захват лямбды — [&Ctx]
95 Если (bDiff)
97   Операция — ++Ctx.NumIgnoredDiffs
98   Возвращает true
100 Возвращает false
```

<a id="sym-308430"></a>

## PlainProps::UE::DiffStructs

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 167 · prototype

```
bool PlainProps::UE::DiffStructs(const void * A,const void * B,const UStruct * Struct,FDiffObjectContext & Ctx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308445)

<a id="sym-308431"></a>

## PlainProps::UE::DiffProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 168 · prototype

```
bool PlainProps::UE::DiffProperties(const void * A,const void * B,const FProperty * Property,FDiffObjectContext & Ctx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308444)

<a id="sym-308432"></a>

## PlainProps::UE::DiffObjectReferences

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 170 · function

```
bool PlainProps::UE::DiffObjectReferences(const UObject * A,const UObject * B,FDiffObjectContext & Ctx)
```

AST · строки 170–226

```
172 Если (A == B)
174   Возвращает false
177 Объявляет — const UClass* Class = A ? A->GetClass() : B->GetClass();
178 Если (!A || !B)
181   Вызывает Ctx.Diffs.Emplace(!A ? EDiffObjectNodeType::NotInA : EDiffObjectNodeType::NotInB, A, B, Class)
182   Возвращает true
185 Объявляет — bool bAlreadyInSet;
186 Вызывает Ctx.Visited.Add({A, B}, &bAlreadyInSet)
187 Если (bAlreadyInSet)
189   Возвращает false
192 Если (Class != B->GetClass())
195   Если (Class->HasAnyClassFlags(CLASS_Native) || B->GetClass()->HasAnyClassFlags(CLASS_Native) || DiffObjectReferences(Class, B->GetClass(), Ctx))
199     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Class, A, B, Class)
200     Возвращает true
204 Объявляет — bool bIsInA = A->IsIn(Ctx.RootA);
205 Объявляет — bool bIsInB = B->IsIn(Ctx.RootB);
206 Если (bIsInA & bIsInB)
208   Объявляет — TStringBuilder<256> PathA;
209   Объявляет — TStringBuilder<256> PathB;
210   Вызывает GetRelativePathName(A, PathA)
211   Вызывает GetRelativePathName(B, PathB)
212   Объявляет — bool bDiff = FStringView(PathA) != FStringView(PathB);
213   Если (bDiff)
216     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Object, A, B, Class)
218   Возвращает bDiff
220 Иначе
220   Если (bIsInA | bIsInB)
222     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Object, A, B, Class)
223     Возвращает true
225 Возвращает DiffStructs(A, B, Class, Ctx)
```

<a id="sym-308433"></a>

## PlainProps::UE::DiffInstancedStructs

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 228 · function

```
bool PlainProps::UE::DiffInstancedStructs(const FInstancedStruct * A,const FInstancedStruct * B,const FStructProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 228–246

```
230 Если (A == B)
232   Возвращает false
235 Если (!A || !B || A->GetScriptStruct() != B->GetScriptStruct())
237   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
238   Возвращает true
240 Иначе
240   Если (!A->GetScriptStruct())
242     Возвращает false
245 Возвращает DiffStructs(A->GetMemory(), B->GetMemory(), A->GetScriptStruct(), Ctx)
```

<a id="sym-308434"></a>

## PlainProps::UE::DiffSoftObjectPaths

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 248 · function

```
bool PlainProps::UE::DiffSoftObjectPaths(const FSoftObjectPath * A,const FSoftObjectPath * B,const FStructProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 248–281

```
250 Если (A == B)
252   Возвращает false
255 Если (!A || !B)
257   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
258   Возвращает true
261 Объявляет — bool bDiff;
262 Объявляет — bool bIsInA = A->GetLongPackageFName() == Ctx.RootA->GetFName();
263 Объявляет — bool bIsInB = B->GetLongPackageFName() == Ctx.RootB->GetFName();
264 Если (bIsInA & bIsInB)
266   Записывает в bDiff значение A->GetAssetFName() != B->GetAssetFName() || A->GetSubPathUtf8String() != B->GetSubPathUtf8String()
268 Иначе
268   Если (bIsInA | bIsInB)
270     Записывает в bDiff значение true
272   Иначе
274     Записывает в bDiff значение *A != *B
276 Если (bDiff)
278   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
280 Возвращает bDiff
```

<a id="sym-308435"></a>

## PlainProps::UE::DiffObjects

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 283 · function

```
bool PlainProps::UE::DiffObjects(const UObject * A,const UObject * B,FDiffObjectContext & Ctx)
```

AST · строки 283–316

```
285 Если (A == B)
287   Возвращает false
290 Объявляет — const UClass* Class = A ? A->GetClass() : B->GetClass();
291 Если (!A || !B)
293   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Object, A, B, Class)
294   Возвращает true
297 Если (Class != B->GetClass())
300   Если (Class->HasAnyClassFlags(CLASS_Native) || B->GetClass()->HasAnyClassFlags(CLASS_Native) || DiffObjectReferences(Class, B->GetClass(), Ctx))
304     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Class, A, B, Class)
305     Возвращает true
309 Если (DiffStructs(A, B, Class, Ctx))
311   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Object, A, B, Class)
312   Возвращает true
315 Возвращает false
```

<a id="sym-308436"></a>

## PlainProps::UE::DiffStructProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 318 · function

```
bool PlainProps::UE::DiffStructProperties(const void * A,const void * B,const FStructProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 318–370

```
320 Объявляет — static const FName SoftObjectPath{"SoftObjectPath"};
322 Объявляет — const UScriptStruct* ScriptStruct = Property->Struct;
323 Если (ScriptStruct->GetFName() == SoftObjectPath)
325   Возвращает DiffSoftObjectPaths(static_cast<const FSoftObjectPath*>(A), static_cast<const FSoftObjectPath*>(B), Property, Ctx)
328 Объявляет — static const FName InstancedStruct{"InstancedStruct"};
329 Если (ScriptStruct->GetFName() == InstancedStruct)
331   Возвращает DiffInstancedStructs(static_cast<const FInstancedStruct*>(A), static_cast<const FInstancedStruct*>(B), Property, Ctx)
335 Если (ScriptStruct->StructFlags & STRUCT_IdenticalNative)
337   Если (Ctx.Filter.BypassNativeIdenticalStructs.Contains(ScriptStruct->GetFName()))
339     Операция — ;
341   Иначе
343     Объявляет — bool bResult;
344     Если (ScriptStruct->GetCppStructOps()->Identical(A, B, /*PortFlags*/0, bResult))
346       Если (!bResult)
348         Если (IgnoreDiff(A, B, Property, Ctx))
350           Возвращает false
352         Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
354       Возвращает !bResult
358 Если (DiffStructs(A, B, ScriptStruct, Ctx))
360   Если (IgnoreDiff(A, B, Property, Ctx))
362     Вызывает Ctx.Diffs.Reset()
363     Возвращает false
366   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
367   Возвращает true
369 Возвращает false
```

<a id="sym-308437"></a>

## PlainProps::UE::DiffObjectProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 372 · function

```
bool PlainProps::UE::DiffObjectProperties(const void * A,const void * B,const FObjectPropertyBase * Property,FDiffObjectContext & Ctx)
```

AST · строки 372–382

```
374 Объявляет — const UObject* ValueA = Property->GetObjectPropertyValue(A);
375 Объявляет — const UObject* ValueB = Property->GetObjectPropertyValue(B);
376 Если (DiffObjectReferences(ValueA, ValueB, Ctx))
378   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
379   Возвращает true
381 Возвращает false
```

<a id="sym-308438"></a>

## PlainProps::UE::DiffArrayProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 384 · function

```
bool PlainProps::UE::DiffArrayProperties(const void * A,const void * B,const FArrayProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 384–411

```
386 Объявляет — FScriptArrayHelper ArrayA(Property, A);
387 Объявляет — FScriptArrayHelper ArrayB(Property, B);
389 Если (ArrayA.Num() != ArrayB.Num())
391   Если (IgnoreDiff(A, B, Property, Ctx))
393     Возвращает false
395   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
396   Возвращает true
399 Цикл — for (int32 I = 0; I < ArrayA.Num(); I++)
401   Объявляет — const void* ValueA = ArrayA.GetRawPtr(I);
402   Объявляет — const void* ValueB = ArrayB.GetRawPtr(I);
403   Если (DiffProperties(ValueA, ValueB, Property->Inner, Ctx))
405     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property, I)
406     Возвращает true
410 Возвращает false
```

<a id="sym-308439"></a>

## PlainProps::UE::DiffSetProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 413 · function

```
bool PlainProps::UE::DiffSetProperties(const void * A,const void * B,const FSetProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 413–441

```
415 Объявляет — FScriptSetHelper SetA(Property, A);
416 Объявляет — FScriptSetHelper SetB(Property, B);
417 Если (SetA.Num() != SetB.Num())
419   Если (IgnoreDiff(A, B, Property, Ctx))
421     Возвращает false
423   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
424   Возвращает true
427 Объявляет — FScriptSetHelper::FIterator ItA(SetA);
428 Объявляет — FScriptSetHelper::FIterator ItB(SetB);
429 Объявляет — uint64 Idx = 0;
430 Цикл — for (; ItA && ItB; ++ItA, ++ItB, ++Idx)
432   Объявляет — const void* ValueA = SetA.GetElementPtr(ItA);
433   Объявляет — const void* ValueB = SetB.GetElementPtr(ItB);
434   Если (DiffProperties(ValueA, ValueB, Property->ElementProp, Ctx))
436     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property, Idx)
437     Возвращает true
440 Возвращает false
```

<a id="sym-308440"></a>

## PlainProps::UE::DiffMapProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 443 · function

```
bool PlainProps::UE::DiffMapProperties(const void * A,const void * B,const FMapProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 443–477

```
445 Объявляет — FScriptMapHelper MapA(Property, A);
446 Объявляет — FScriptMapHelper MapB(Property, B);
447 Если (MapA.Num() != MapB.Num())
449   Если (IgnoreDiff(A, B, Property, Ctx))
451     Возвращает false
453   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
454   Возвращает true
456 Объявляет — FScriptMapHelper::FIterator ItA(MapA);
457 Объявляет — FScriptMapHelper::FIterator ItB(MapB);
458 Объявляет — uint64 Idx = 0;
459 Цикл — for (; ItA && ItB; ++ItA, ++ItB, ++Idx)
461   Объявляет — const void* KeyA = MapA.GetKeyPtr(ItA);
462   Объявляет — const void* KeyB = MapB.GetKeyPtr(ItB);
463   Если (DiffProperties(KeyA, KeyB, Property->KeyProp, Ctx))
465     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property, Idx)
466     Возвращает true
468   Объявляет — const void* ValA = MapA.GetValuePtr(ItA);
469   Объявляет — const void* ValB = MapB.GetValuePtr(ItB);
470   Если (DiffProperties(ValA, ValB, Property->ValueProp, Ctx))
472     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property, Idx)
473     Возвращает true
476 Возвращает false
```

<a id="sym-308441"></a>

## PlainProps::UE::DiffInterfaceProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 479 · function

```
bool PlainProps::UE::DiffInterfaceProperties(const void * A,const void * B,const FInterfaceProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 479–491

```
481 Объявляет — const FScriptInterface* InterfaceA = (FScriptInterface*)A;
482 Объявляет — const FScriptInterface* InterfaceB = (FScriptInterface*)B;
483 Объявляет — const UObject* ObjectA = InterfaceA->GetObject();
484 Объявляет — const UObject* ObjectB = InterfaceB->GetObject();
485 Если (DiffObjectReferences(ObjectA, ObjectB, Ctx))
487   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
488   Возвращает true
490 Возвращает false
```

<a id="sym-308442"></a>

## PlainProps::UE::DiffDelegateProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 493 · function

```
bool PlainProps::UE::DiffDelegateProperties(const void * A,const void * B,const FDelegateProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 493–504

```
495 Объявляет — const FScriptDelegate* DelegateA = (const FScriptDelegate*)A;
496 Объявляет — const FScriptDelegate* DelegateB = (const FScriptDelegate*)B;
497 Если (DelegateA->GetFunctionName() != DelegateB->GetFunctionName() || DiffObjectReferences(DelegateA->GetUObject(), DelegateB->GetUObject(), Ctx))
500   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
501   Возвращает true
503 Возвращает false
```

<a id="sym-308443"></a>

## PlainProps::UE::DiffFieldPathProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 506 · function

```
bool PlainProps::UE::DiffFieldPathProperties(const void * A,const void * B,const FFieldPathProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 506–529

```
508 Объявляет — using namespace FFieldPath_Private;
509 Объявляет — const FFieldPath& ValueA = FFieldPathProperty::GetPropertyValue(A);
510 Объявляет — const FFieldPath& ValueB = FFieldPathProperty::GetPropertyValue(B);
511 Если (ValueA.*_Path != ValueB.*_Path)
513   Если (IgnoreDiff(A, B, Property, Ctx))
515     Возвращает false
517   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
518   Возвращает true
521 Объявляет — const UObject* OwnerA = (ValueA.*_ResolvedOwner).Get();
522 Объявляет — const UObject* OwnerB = (ValueB.*_ResolvedOwner).Get();
523 Если (DiffObjectReferences(OwnerA, OwnerB, Ctx))
525   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
526   Возвращает true
528 Возвращает false
```

<a id="sym-308444"></a>

## PlainProps::UE::DiffProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 531 · function

```
bool PlainProps::UE::DiffProperties(const void * A,const void * B,const FProperty * Property,FDiffObjectContext & Ctx)
```

AST · строки 531–604

```
533 Объявляет — uint64 Flags = Property->GetCastFlags();
535 Если (HasAnyCastClassFlags<CASTCLASS_FStructProperty>(Flags))
537   Если (DiffStructProperties(A, B, static_cast<const FStructProperty*>(Property), Ctx))
539     Возвращает true
542 Иначе
542   Если (HasAnyCastClassFlags<CASTCLASS_FObjectPropertyBase>(Flags))
544     Если (DiffObjectProperties(A, B, static_cast<const FObjectPropertyBase*>(Property), Ctx))
546       Возвращает true
549   Иначе
549     Если (HasAnyCastClassFlags<CASTCLASS_FArrayProperty>(Flags))
551       Если (DiffArrayProperties(A, B, static_cast<const FArrayProperty*>(Property), Ctx))
553         Возвращает true
556     Иначе
556       Если (HasAnyCastClassFlags<CASTCLASS_FSetProperty>(Flags))
558         Если (DiffSetProperties(A, B, static_cast<const FSetProperty*>(Property), Ctx))
560           Возвращает true
563       Иначе
563         Если (HasAnyCastClassFlags<CASTCLASS_FMapProperty>(Flags))
565           Если (DiffMapProperties(A, B, static_cast<const FMapProperty*>(Property), Ctx))
567             Возвращает true
570         Иначе
570           Если (HasAnyCastClassFlags<CASTCLASS_FInterfaceProperty>(Flags))
572             Если (DiffInterfaceProperties(A, B, static_cast<const FInterfaceProperty*>(Property), Ctx))
574               Возвращает true
577           Иначе
577             Если (HasAnyCastClassFlags<CASTCLASS_FDelegateProperty>(Flags))
579               Если (DiffDelegateProperties(A, B, static_cast<const FDelegateProperty*>(Property), Ctx))
581                 Возвращает true
584             Иначе
584               Если (HasAnyCastClassFlags<CASTCLASS_FFieldPathProperty>(Flags))
586                 Если (DiffFieldPathProperties(A, B, static_cast<const FFieldPathProperty*>(Property), Ctx))
588                   Возвращает true
591               Иначе
593                 Если (!Property->Identical(A, B, PPF_DeepComparison))
595                   Если (IgnoreDiff(A, B, Property, Ctx))
597                     Возвращает false
599                   Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::Property, A, B, Property)
600                   Возвращает true
603 Возвращает false
```

<a id="sym-308445"></a>

## PlainProps::UE::DiffStructs

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 606 · function

```
bool PlainProps::UE::DiffStructs(const void * A,const void * B,const UStruct * Struct,FDiffObjectContext & Ctx)
```

AST · строки 606–628

```
608 Объявляет — const static FName ClassDefaultObject{"ClassDefaultObject"};
609 Цикл — for (FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
611   Если (!Property->ShouldDuplicateValue())
613     Переходит к следующей итерации — continue;
616   Если (Property->GetFName() == ClassDefaultObject && Struct->IsChildOf<UClass>())
618     Переходит к следующей итерации — continue;
620   Объявляет — const void* ValueA = Property->ContainerPtrToValuePtr<void>(A);
621   Объявляет — const void* ValueB = Property->ContainerPtrToValuePtr<void>(B);
622   Если (DiffProperties(ValueA, ValueB, Property, Ctx))
624     Возвращает true
627 Возвращает false
```

<a id="sym-308446"></a>

## PlainProps::UE::EqualOverrideIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 630 · function

```
bool PlainProps::UE::EqualOverrideIds(const FOverriddenPropertyNodeID & A,const FOverriddenPropertyNodeID & B)
```

AST · строки 630–656

```
632 Объявляет — using namespace FOverriddenPropertyNodeIdDiff_Private;
633 Объявляет — const UObject* ObjectA = (A.*_Object).Get();
634 Объявляет — const UObject* ObjectB = (B.*_Object).Get();
636 Если (ObjectA || ObjectB)
638   Объявляет — TStringBuilder<256> PathA;
639   Если (ObjectA)
641     Вызывает GetRelativePathName(ObjectA, PathA)
644   Объявляет — TStringBuilder<256> PathB;
645   Если (ObjectB)
647     Вызывает GetRelativePathName(ObjectB, PathB)
650   Возвращает PathA.ToView() == PathB.ToView()
652 Иначе
654   Возвращает A == B
```

<a id="sym-308447"></a>

## PlainProps::UE::FDiffNodeContext::FDiffNodeContext

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 660 · function

```
PlainProps::UE::FDiffNodeContext::FDiffNodeContext(const UObject * A)
```

AST · строки 660–663

```
661 Инициализирует — : ObjectA(A) , CurrentStruct(A->GetClass())
663 Пустое тело функции.
```

<a id="sym-308448"></a>

## PlainProps::UE::MakeNewContext

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 670 · function

```
FDiffNodeContext PlainProps::UE::MakeNewContext(const FOverriddenPropertyNode & SubNodeA,const FDiffNodeContext & Ctx)
```

AST · строки 670–691

```
672 Объявляет — const UObject* SubA = Ctx.ObjectA;
674 Объявляет — using namespace FOverriddenPropertyNodeIdDiff_Private;
675 Записывает в SubA значение (SubNodeA.GetNodeID().*_Object).Get()
677 Объявляет — FDiffNodeContext NewCtx(SubA ? SubA : Ctx.ObjectA);
678 Записывает в NewCtx.VisitorPath значение Ctx.VisitorPath
679 Объявляет — FName PropertyName = GetOverridePropertyName(SubNodeA);
680 Объявляет — FProperty* Prop = Ctx.CurrentStruct->FindPropertyByName(PropertyName);
681 Если (Prop)
683   Объявляет — FPropertyVisitorInfo PropInfo(Prop, Ctx.CurrentStruct);
684   Вызывает NewCtx.VisitorPath.Push(PropInfo)
685   Если (FStructProperty* StructProp = CastField<FStructProperty>(Prop))
687     Записывает в NewCtx.CurrentStruct значение StructProp->Struct
690 Возвращает NewCtx
```

<a id="sym-308449"></a>

## PlainProps::UE::DiffOverrideNodes

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 693 · function

```
bool PlainProps::UE::DiffOverrideNodes(const FOverriddenPropertyNode & A,const FOverriddenPropertyNode & B,FDiffNodeContext & Ctx)
```

AST · строки 693–772

```
695 Объявляет — EOverriddenPropertyOperation OpA = A.GetOperation();
696 Объявляет — EOverriddenPropertyOperation OpB = B.GetOperation();
698 Если (EqualOverrideIds(A.GetNodeID(), B.GetNodeID()))
700   Объявляет — const TArray<FOverriddenPropertyNode>& SubNodesA = A.GetSubPropertyNodes();
701   Объявляет — const TArray<FOverriddenPropertyNode>& SubNodesB = B.GetSubPropertyNodes();
703   Если (OpA == OpB)
705     Если (SubNodesA.Num() == SubNodesB.Num())
707       Объявляет — int Index = 0;
709       Перебор — for (const FOverriddenPropertyNode& SubNodeA : SubNodesA)
713         Объявляет — const FOverriddenPropertyNode* SubNodeB = nullptr;
714         Перебор — for (const FOverriddenPropertyNode& Test : SubNodesB)
716           Если (EqualOverrideIds(Test.GetNodeID(), SubNodeA.GetNodeID()))
718             Записывает в SubNodeB значение &Test
719             Выходит из ближайшего цикла или switch — break;
723         Если (SubNodeB)
725           Объявляет — FDiffNodeContext NewCtx = MakeNewContext(SubNodeA, Ctx);
726           Если (DiffOverrideNodes(SubNodeA, *SubNodeB, NewCtx))
728             Возвращает true
731         Иначе
733           Возвращает true
737     Иначе
739       Возвращает true
745   Иначе
745     Если (OpA == EOverriddenPropertyOperation::Modified && OpB == EOverriddenPropertyOperation::Replace)
748       Объявляет — EOverriddenState State = FOverridableManager::Get().GetOverriddenState( const_cast<UObject*>(Ctx.ObjectA), {}, // consider all properties Ctx.VisitorPath, nullptr, true, // ignore added [](TNotNull<const UObject*>) { return false; } // ignore subobjects );
756       Если (State != EOverriddenState::AllOverridden)
758         Возвращает true
761     Иначе
763       Возвращает true
766 Иначе
768   Возвращает true
771 Возвращает false
```

<a id="sym-308450"></a>

## PlainProps::UE::DiffOverrideNodes::__anon41e508be0202

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 754 · function

```
PlainProps::UE::DiffOverrideNodes::__anon41e508be0202(TNotNull<const UObject*>)
```

Лямбда AST · строки 754–754

```
754 Захват лямбды — []
754 Возвращает false
```

<a id="sym-308451"></a>

## PlainProps::UE::DiffOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 774 · function

```
bool PlainProps::UE::DiffOverrides(const FOverriddenPropertySet * A,const FOverriddenPropertySet * B,FDiffNodeContext & Ctx)
```

AST · строки 774–784

```
776 Если (A && B)
778   Возвращает DiffOverrideNodes(A->GetRootOverriddenPropertyNode(), B->GetRootOverriddenPropertyNode(), Ctx)
783 Возвращает A != B
```

<a id="sym-308452"></a>

## PlainProps::UE::DiffObjects

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 786 · function

```
bool PlainProps::UE::DiffObjects(FDiffObjectContext & Ctx)
```

AST · строки 786–841

```
788 Объявляет — TMap<FString, const UObject*> ObjectsA;
789 Объявляет — TMap<FString, const UObject*> ObjectsB;
791 Объявляет — auto FillObjectMap = [](const UObject* Root, TMap<FString, const UObject*>& OutObjects) { OutObjects.Reserve(256); ForEachObjectWithOuter(Root, [Root,&OutObjects](UObject* Obj) { // const UObject* StopOuter = Obj->HasAnyFlags(RF_HasExternalPackage) ? Obj->GetOutermostObject()->GetOuter() : Root; OutObjects.Emplace(GetRelativePathName(Obj), Obj); return true; }); };
801 Вызывает FillObjectMap(Ctx.RootA, ObjectsA)
802 Вызывает FillObjectMap(Ctx.RootB, ObjectsB)
804 Объявляет — FOverridableManager& OverrideManager = FOverridableManager::Get();
806 Перебор — for (const TPair<FString, const UObject*>& PairA : ObjectsA)
808   Объявляет — const UObject* A = PairA.Value;
809   Объявляет — const UObject** B = ObjectsB.Find(PairA.Key);
810   Если (!B)
812     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::NotInB, A, nullptr, A->GetClass())
813     Возвращает true
816   Вызывает Ctx.Visited.Reset()
818   Объявляет — FDiffNodeContext NodeCtx(A);
819   Если (DiffOverrides(OverrideManager.GetOverriddenProperties(A), OverrideManager.GetOverriddenProperties(*B), NodeCtx))
821     Вызывает Ctx.OverrideDiffs.Emplace(A, *B)
824   Если (DiffObjects(A, *B, Ctx))
826     Возвращает true
830 Перебор — for (const TPair<FString, const UObject*>& PairB : ObjectsB)
832   Объявляет — const UObject* B = PairB.Value;
833   Объявляет — const UObject** A = ObjectsA.Find(PairB.Key);
834   Если (!A)
836     Вызывает Ctx.Diffs.Emplace(EDiffObjectNodeType::NotInA, nullptr, B, B->GetClass())
837     Возвращает true
840 Возвращает false
```

<a id="sym-308453"></a>

## PlainProps::UE::DiffObjects::__anon41e508be0302

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 792 · function

```
PlainProps::UE::DiffObjects::__anon41e508be0302(const UObject* Root, TMap<FString, const UObject*>& OutObjects)
```

Лямбда AST · строки 792–800

```
791 Захват лямбды — []
793 Вызывает OutObjects.Reserve(256)
794 Вызывает ForEachObjectWithOuter(Root, [Root,&OutObjects](UObject* Obj) { // const UObject* StopOuter = Obj->HasAnyFlags(RF_HasExternalPackage) ? Obj->GetOutermostObject()->GetOuter() : Root; OutObjects.Emplace(GetRelativePathName(Obj), Obj); return true; })
```

<a id="sym-308454"></a>

## PlainProps::UE::DiffObjects::__anon41e508be0302::__anon41e508be0402

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 795 · function

```
PlainProps::UE::DiffObjects::__anon41e508be0302::__anon41e508be0402(UObject* Obj)
```

Лямбда AST · строки 795–799

```
794 Захват лямбды — [Root,&OutObjects]
797 Вызывает OutObjects.Emplace(GetRelativePathName(Obj), Obj)
798 Возвращает true
```

<a id="sym-308455"></a>

## PlainProps::UE::PrintDiff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiff.cpp, строка 845 · function

```
void PlainProps::UE::PrintDiff(FUtf8StringBuilderBase & Out,FDiffObjectContext & Ctx)
```

AST · строки 845–934

```
847 Вызывает check(Ctx.Diffs.Num())
848 Объявляет — const FDiffObjectNode& LeafNode = Ctx.Diffs[0];
849 Объявляет — const FDiffObjectNode& RootNode = Ctx.Diffs.Last();
852 Если (LeafNode.Type == EDiffObjectNodeType::Property)
854   Объявляет — const FProperty* Property = LeafNode.GetProperty();
855   Объявляет — FString A;
856   Объявляет — FString B;
857   Вызывает Property->ExportTextItem_Direct(A, LeafNode.A, nullptr, (UObject*)Ctx.RootA, PPF_None, nullptr)
858   Вызывает Property->ExportTextItem_Direct(B, LeafNode.B, nullptr, (UObject*)Ctx.RootB, PPF_None, nullptr)
859   Операция — Out << Property->GetClass()->GetFName()
860   Операция — Out << ": ('"
861   Вызывает A.ReplaceInline(TEXT("\r\n"), TEXT(" "))
862   Вызывает B.ReplaceInline(TEXT("\r\n"), TEXT(" "))
863   Операция — Out << A << "' != '" << B
865 Иначе
868   Операция — Out << ToString(LeafNode.Type)
869   Операция — Out << ": ('"
870   Объявляет — const UObject* A = static_cast<const UObject*>(LeafNode.A);
871   Объявляет — const UObject* B = static_cast<const UObject*>(LeafNode.B);
872   Операция — Out << (A ? A->GetFullName() : "<null>")
873   Операция — Out << "' != '"
874   Операция — Out << (B ? B->GetFullName() : "<null>")
876 Операция — Out << "') in "
879 Вызывает check(RootNode.Type != EDiffObjectNodeType::Property)
880 Если (&LeafNode != &RootNode)
882   Объявляет — const UObject* A = static_cast<const UObject*>(RootNode.A);
883   Объявляет — const UObject* B = static_cast<const UObject*>(RootNode.B);
884   Если (const UClass* Class = RootNode.GetClass())
886     Операция — Out << (A ? A->GetName() : B->GetName())
887     Операция — Out << ':'
888     Операция — Out << Class->GetPrefixCPP() << Class->GetName()
893 Объявляет — bool bPrintPropertyPath = true;
894 Перебор — for (const FDiffObjectNode& Diff : ReverseIterate(Ctx.Diffs))
896   Если (Diff.Type != EDiffObjectNodeType::Property && Diff.Type != EDiffObjectNodeType::Class)
899     Вызывает check(&Diff == &LeafNode || &Diff == &RootNode)
900     Переходит к следующей итерации — continue;
904   Если (bPrintPropertyPath)
906     Если (Diff.Type == EDiffObjectNodeType::Property)
908       Объявляет — const FProperty* Property = Diff.GetProperty();
909       Объявляет — FString ExtendedTypeText;
910       Объявляет — FString TypeText = Property->GetCPPType(&ExtendedTypeText);
911       Операция — Out << '.'
912       Операция — Out << Property->GetFName()
913       Операция — Out << ':'
914       Операция — Out << TypeText << ExtendedTypeText
916     Иначе
918       Вызывает check(Diff.Type == EDiffObjectNodeType::Class)
919       Операция — Out << ".Class:"
920       Операция — Out << Diff.GetClass()->GetFName()
924   Если (Diff.Idx != ~0ull)
926     Операция — Out << "[" << Diff.Idx << "]"
927     Записывает в bPrintPropertyPath значение false
929   Иначе
931     Записывает в bPrintPropertyPath значение true
```

<a id="sym-308456"></a>

## PlainProps::UE::FDiffObjectNode::GetProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiffInternal.h, строка 45 · function

```
const FProperty * PlainProps::UE::FDiffObjectNode::GetProperty() const
```

AST · строки 45–48

```
47 Возвращает Type == EDiffObjectNodeType::Property ? (FProperty*)TypePtr : nullptr
```

<a id="sym-308457"></a>

## PlainProps::UE::FDiffObjectNode::GetClass

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiffInternal.h, строка 50 · function

```
const UClass * PlainProps::UE::FDiffObjectNode::GetClass() const
```

AST · строки 50–53

```
52 Возвращает Type != EDiffObjectNodeType::Property ? (UClass*)TypePtr : nullptr
```

<a id="sym-308458"></a>

## PlainProps::UE::DiffObjects

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiffInternal.h, строка 92 · prototype

```
bool PlainProps::UE::DiffObjects(FDiffObjectContext & Ctx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308452)

<a id="sym-308459"></a>

## PlainProps::UE::PrintDiff

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectDiffInternal.h, строка 94 · prototype

```
void PlainProps::UE::PrintDiff(FUtf8StringBuilderBase & Out,FDiffObjectContext & Ctx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308455)

<a id="sym-308460"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 20 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(TObjectPtr<UStruct>,GSuperStruct,UStruct,SuperStruct)
```

[Одноимённые определения макроса](macros.md#macro-1934)

<a id="sym-308461"></a>

## PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 23 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN(UClass_Private)
```

[Одноимённые определения макроса](macros.md#macro-1647)

<a id="sym-308462"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 27 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(UStruct,ReinitializeBaseChainArray,void ())
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308463"></a>

## PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 32 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END () PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN(FProperty_Private)
```

[Одноимённые определения макроса](macros.md#macro-1647)

<a id="sym-308464"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 34 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FProperty,BlueprintReplicationCondition,TEnumAsByte<ELifetimeCondition>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308465"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 35 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FProperty,Offset_Internal,int32)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308466"></a>

## PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 38 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END () PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN(FBoolProperty_Private)
```

[Одноимённые определения макроса](macros.md#macro-1647)

<a id="sym-308467"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 40 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FBoolProperty,ByteOffset,uint8)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308468"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 41 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FBoolProperty,ByteMask,uint8)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308469"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 42 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FBoolProperty,FieldMask,uint8)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308470"></a>

## PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 45 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END () PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN(FEnumProperty_Private)
```

[Одноимённые определения макроса](macros.md#macro-1647)

<a id="sym-308471"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 47 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FEnumProperty,Enum,TObjectPtr<UEnum>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-308472"></a>

## PlainProps::UE::SaveSingleProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 58 · function

```
void PlainProps::UE::SaveSingleProperty(FMemberBuilder & Dst,const FMemberId & TypeNameMemberId,const FMemberId & PropertyMemberId,FProperty * InProperty,const FSaveContext & Ctx)
```

AST · строки 58–68

```
60 Объявляет — const FName PropertyTypeName = InProperty ? InProperty->GetClass()->GetFName() : FName();
61 Вызывает Dst.AddStruct(TypeNameMemberId, GUE.Structs.Name, SaveStruct(&PropertyTypeName, GUE.Structs.Name, Ctx))
63 Если (InProperty)
65   Объявляет — FBindId Id = IndexPropertyMeta(InProperty);
66   Вызывает Dst.AddStruct(PropertyMemberId, Id, SaveStruct(InProperty, Id, Ctx))
```

<a id="sym-308473"></a>

## PlainProps::UE::LoadSingleProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 70 · function

```
void PlainProps::UE::LoadSingleProperty(FMemberLoader & Members,FProperty * & Dst,const FProperty & Owner)
```

AST · строки 70–81

```
72 Объявляет — FName PropertyTypeName;
73 Вызывает LoadStruct(&PropertyTypeName, Members.GrabStruct())
75 Если (!PropertyTypeName.IsNone())
77   Записывает в Dst значение CastField<FProperty>(FField::Construct(PropertyTypeName, &Owner, FName()))
78   Объявляет — FBindId Id = IndexPropertyMeta(Dst);
79   Вызывает LoadStruct(Dst, Members.GrabStruct())
```

<a id="sym-308474"></a>

## PlainProps::UE::FPropertyBinding::FPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 83 · function

```
PlainProps::UE::FPropertyBinding::FPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 83–97

```
84 Инициализирует — : PropertyFlagsId(GetEnumId<Ids, EPropertyFlags>()) , LifetimeConditionId(Ids::IndexEnum(GUE.Scopes.CoreUObject, "ELifetimeCondition"))
88 Записывает в Spec.Members[M::NamePrivate] значение GUE.Structs.Name
89 Записывает в Spec.Members[M::ArrayDim] значение Specify<int32>()
90 Записывает в Spec.Members[M::ElementSize] значение Specify<int32>()
91 Записывает в Spec.Members[M::PropertyFlags] значение Specify<EPropertyFlags>(PropertyFlagsId)
92 Записывает в Spec.Members[M::RepIndex] значение Specify<uint16>()
94 Записывает в Spec.Members[M::BlueprintReplicationCondition] значение FMemberSpec(ELeafType::Enum, ELeafWidth::B8, LifetimeConditionId)
```

<a id="sym-308475"></a>

## PlainProps::UE::FPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 99 · function

```
void PlainProps::UE::FPropertyBinding::Save(FMemberBuilder & Dst,const FProperty & Src,const FProperty *,const FSaveContext & Ctx) const
```

AST · строки 99–110

```
101 Объявляет — using namespace FProperty_Private;
102 Вызывает Dst.AddStruct(MemberIds[M::NamePrivate], GUE.Structs.Name, SaveStruct(&Src.NamePrivate, GUE.Structs.Name, Ctx))
103 Вызывает Dst.Add(MemberIds[M::ArrayDim], Src.ArrayDim)
104 Вызывает Dst.Add(MemberIds[M::ElementSize], Src.*_ElementSize)
105 Объявляет — EPropertyFlags SaveFlags = Src.PropertyFlags & ~CPF_ComputedFlags;
106 Вызывает Dst.AddEnum(MemberIds[M::PropertyFlags], PropertyFlagsId, SaveFlags)
107 Вызывает Dst.Add(MemberIds[M::RepIndex], Src.RepIndex)
108 Вызывает Dst.AddEnum<uint8>(MemberIds[M::BlueprintReplicationCondition], LifetimeConditionId, (Src.*_BlueprintReplicationCondition).GetIntValue())
```

<a id="sym-308476"></a>

## PlainProps::UE::FPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 112 · function

```
void PlainProps::UE::FPropertyBinding::Load(FProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 112–127

```
114 Объявляет — using namespace FProperty_Private;
115 Объявляет — FMemberLoader Members(Src);
116 Вызывает LoadStruct(&Dst.NamePrivate, Members.GrabStruct())
117 Записывает в Dst.ArrayDim значение Members.GrabLeaf().As<int32>()
118 Записывает в Dst.*_ElementSize значение Members.GrabLeaf().As<int32>()
119 Объявляет — EPropertyFlags LoadFlags = Members.GrabLeaf().As<EPropertyFlags>();
120 Записывает в Dst.PropertyFlags значение (LoadFlags & ~CPF_ComputedFlags) | (Dst.PropertyFlags & CPF_ComputedFlags)
121 Записывает в Dst.RepIndex значение Members.GrabLeaf().As<uint16>()
122 Записывает в Dst.*_BlueprintReplicationCondition значение TEnumAsByte<ELifetimeCondition>(Members.GrabLeaf().AsUnderlyingValue<uint8>())
124 Записывает в Dst.*_Offset_Internal значение 0
125 Записывает в Dst.DestructorLinkNext значение nullptr
126 Вызывает check(!Members.HasMore())
```

<a id="sym-308477"></a>

## PlainProps::UE::FBoolPropertyBinding::FBoolPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 129 · function

```
PlainProps::UE::FBoolPropertyBinding::FBoolPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 129–136

```
131 Записывает в Spec.Super значение GUE.Properties.Property
132 Записывает в Spec.Members[M::FieldSize] значение Specify<uint8>()
133 Записывает в Spec.Members[M::ByteOffset] значение Specify<uint8>()
134 Записывает в Spec.Members[M::ByteMask] значение Specify<uint8>()
135 Записывает в Spec.Members[M::FieldMask] значение Specify<uint8>()
```

<a id="sym-308478"></a>

## PlainProps::UE::FBoolPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 138 · function

```
void PlainProps::UE::FBoolPropertyBinding::Save(FMemberBuilder & Dst,const FBoolProperty & Src,const FBoolProperty *,const FSaveContext & Ctx) const
```

AST · строки 138–146

```
140 Объявляет — using namespace FBoolProperty_Private;
141 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
142 Вызывает Dst.Add(MemberIds[M::FieldSize], Src.*_FieldSize)
143 Вызывает Dst.Add(MemberIds[M::ByteOffset], Src.*_ByteOffset)
144 Вызывает Dst.Add(MemberIds[M::ByteMask], Src.*_ByteMask)
145 Вызывает Dst.Add(MemberIds[M::FieldMask], Src.*_FieldMask)
```

<a id="sym-308479"></a>

## PlainProps::UE::FBoolPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 148 · function

```
void PlainProps::UE::FBoolPropertyBinding::Load(FBoolProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 148–158

```
150 Объявляет — using namespace FBoolProperty_Private;
151 Объявляет — FMemberLoader Members(Src);
152 Вызывает TryLoadSuper(&Dst, Members)
153 Записывает в Dst.*_FieldSize значение Members.GrabLeaf().As<uint8>()
154 Записывает в Dst.*_ByteOffset значение Members.GrabLeaf().As<uint8>()
155 Записывает в Dst.*_ByteMask значение Members.GrabLeaf().As<uint8>()
156 Записывает в Dst.*_FieldMask значение Members.GrabLeaf().As<uint8>()
157 Вызывает check(!Members.HasMore())
```

<a id="sym-308480"></a>

## PlainProps::UE::FStructPropertyBinding::FStructPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 160 · function

```
PlainProps::UE::FStructPropertyBinding::FStructPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 160–164

```
162 Записывает в Spec.Super значение GUE.Properties.Property
163 Записывает в Spec.Members[M::Struct] значение GUE.Structs.ObjectPtr
```

<a id="sym-308481"></a>

## PlainProps::UE::FStructPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 166 · function

```
void PlainProps::UE::FStructPropertyBinding::Save(FMemberBuilder & Dst,const FStructProperty & Src,const FStructProperty *,const FSaveContext & Ctx) const
```

AST · строки 166–170

```
168 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
169 Вызывает Dst.AddStruct(MemberIds[M::Struct], GUE.Structs.ObjectPtr, SaveStruct(&Src.Struct, GUE.Structs.ObjectPtr, Ctx))
```

<a id="sym-308482"></a>

## PlainProps::UE::FStructPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 172 · function

```
void PlainProps::UE::FStructPropertyBinding::Load(FStructProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 172–178

```
174 Объявляет — FMemberLoader Members(Src);
175 Вызывает TryLoadSuper(&Dst, Members)
176 Вызывает LoadStruct(&Dst.Struct, Members.GrabStruct())
177 Вызывает check(!Members.HasMore())
```

<a id="sym-308483"></a>

## PlainProps::UE::FClassPropertyBinding::FClassPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 180 · function

```
PlainProps::UE::FClassPropertyBinding::FClassPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 180–184

```
182 Записывает в Spec.Super значение GUE.Properties.Property
183 Записывает в Spec.Members[M::MetaClass] значение GUE.Structs.ObjectPtr
```

<a id="sym-308484"></a>

## PlainProps::UE::FClassPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 186 · function

```
void PlainProps::UE::FClassPropertyBinding::Save(FMemberBuilder & Dst,const FClassProperty & Src,const FClassProperty *,const FSaveContext & Ctx) const
```

AST · строки 186–190

```
188 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
189 Вызывает Dst.AddStruct(MemberIds[M::MetaClass], GUE.Structs.ObjectPtr, SaveStruct(&Src.MetaClass, GUE.Structs.ObjectPtr, Ctx))
```

<a id="sym-308485"></a>

## PlainProps::UE::FClassPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 192 · function

```
void PlainProps::UE::FClassPropertyBinding::Load(FClassProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 192–205

```
194 Объявляет — FMemberLoader Members(Src);
195 Вызывает TryLoadSuper(&Dst, Members)
196 Вызывает LoadStruct(&Dst.MetaClass, Members.GrabStruct())
204 Вызывает check(!Members.HasMore())
```

<a id="sym-308486"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::FObjectPropertyBaseBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 207 · function

```
PlainProps::UE::FObjectPropertyBaseBinding::FObjectPropertyBaseBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 207–211

```
209 Записывает в Spec.Super значение GUE.Properties.Property
210 Записывает в Spec.Members[M::PropertyClass] значение GUE.Structs.ObjectPtr
```

<a id="sym-308487"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 213 · function

```
void PlainProps::UE::FObjectPropertyBaseBinding::Save(FMemberBuilder & Dst,const FObjectPropertyBase & Src,const FObjectPropertyBase *,const FSaveContext & Ctx) const
```

AST · строки 213–217

```
215 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
216 Вызывает Dst.AddStruct(MemberIds[M::PropertyClass], GUE.Structs.ObjectPtr, SaveStruct(&Src.PropertyClass, GUE.Structs.ObjectPtr, Ctx))
```

<a id="sym-308488"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 219 · function

```
void PlainProps::UE::FObjectPropertyBaseBinding::Load(FObjectPropertyBase & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 219–225

```
221 Объявляет — FMemberLoader Members(Src);
222 Вызывает TryLoadSuper(&Dst, Members)
223 Вызывает LoadStruct(&Dst.PropertyClass, Members.GrabStruct())
224 Вызывает check(!Members.HasMore())
```

<a id="sym-308489"></a>

## PlainProps::UE::FArrayPropertyBinding::FArrayPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 227 · function

```
PlainProps::UE::FArrayPropertyBinding::FArrayPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 227–233

```
229 Записывает в Spec.Super значение GUE.Properties.Property
231 Записывает в Spec.Members[M::InnerPropertyTypeName] значение GUE.Structs.Name
232 Записывает в Spec.Members[M::InnerProperty] значение SpecDynamicStruct
```

<a id="sym-308490"></a>

## PlainProps::UE::FArrayPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 235 · function

```
void PlainProps::UE::FArrayPropertyBinding::Save(FMemberBuilder & Dst,const FArrayProperty & Src,const FArrayProperty *,const FSaveContext & Ctx) const
```

AST · строки 235–240

```
237 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
239 Вызывает SaveSingleProperty(Dst, MemberIds[M::InnerPropertyTypeName], MemberIds[M::InnerProperty], Src.Inner, Ctx)
```

<a id="sym-308491"></a>

## PlainProps::UE::FArrayPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 242 · function

```
void PlainProps::UE::FArrayPropertyBinding::Load(FArrayProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 242–250

```
244 Объявляет — FMemberLoader Members(Src);
245 Вызывает TryLoadSuper(&Dst, Members)
247 Вызывает LoadSingleProperty(Members, Dst.Inner, Dst)
249 Вызывает check(!Members.HasMore())
```

<a id="sym-308492"></a>

## PlainProps::UE::FSetPropertyBinding::FSetPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 252 · function

```
PlainProps::UE::FSetPropertyBinding::FSetPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 252–257

```
254 Записывает в Spec.Super значение GUE.Properties.Property
255 Записывает в Spec.Members[M::InnerPropertyTypeName] значение GUE.Structs.Name
256 Записывает в Spec.Members[M::InnerProperty] значение SpecDynamicStruct
```

<a id="sym-308493"></a>

## PlainProps::UE::FSetPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 259 · function

```
void PlainProps::UE::FSetPropertyBinding::Save(FMemberBuilder & Dst,const FSetProperty & Src,const FSetProperty *,const FSaveContext & Ctx) const
```

AST · строки 259–264

```
261 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
263 Вызывает SaveSingleProperty(Dst, MemberIds[M::InnerPropertyTypeName], MemberIds[M::InnerProperty], Src.ElementProp, Ctx)
```

<a id="sym-308494"></a>

## PlainProps::UE::FSetPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 266 · function

```
void PlainProps::UE::FSetPropertyBinding::Load(FSetProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 266–274

```
268 Объявляет — FMemberLoader Members(Src);
269 Вызывает TryLoadSuper(&Dst, Members)
271 Вызывает LoadSingleProperty(Members, Dst.ElementProp, Dst)
273 Вызывает check(!Members.HasMore())
```

<a id="sym-308495"></a>

## PlainProps::UE::FMapPropertyBinding::FMapPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 276 · function

```
PlainProps::UE::FMapPropertyBinding::FMapPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 276–283

```
278 Записывает в Spec.Super значение GUE.Properties.Property
279 Записывает в Spec.Members[M::KeyPropertyTypeName] значение GUE.Structs.Name
280 Записывает в Spec.Members[M::KeyProperty] значение SpecDynamicStruct
281 Записывает в Spec.Members[M::ValuePropertyTypeName] значение GUE.Structs.Name
282 Записывает в Spec.Members[M::ValueProperty] значение SpecDynamicStruct
```

<a id="sym-308496"></a>

## PlainProps::UE::FMapPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 285 · function

```
void PlainProps::UE::FMapPropertyBinding::Save(FMemberBuilder & Dst,const FMapProperty & Src,const FMapProperty *,const FSaveContext & Ctx) const
```

AST · строки 285–291

```
287 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
289 Вызывает SaveSingleProperty(Dst, MemberIds[M::KeyPropertyTypeName], MemberIds[M::KeyProperty], Src.KeyProp, Ctx)
290 Вызывает SaveSingleProperty(Dst, MemberIds[M::ValuePropertyTypeName], MemberIds[M::ValueProperty], Src.ValueProp, Ctx)
```

<a id="sym-308497"></a>

## PlainProps::UE::FMapPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 293 · function

```
void PlainProps::UE::FMapPropertyBinding::Load(FMapProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 293–302

```
295 Объявляет — FMemberLoader Members(Src);
296 Вызывает TryLoadSuper(&Dst, Members)
298 Вызывает LoadSingleProperty(Members, Dst.KeyProp, Dst)
299 Вызывает LoadSingleProperty(Members, Dst.ValueProp, Dst)
301 Вызывает check(!Members.HasMore())
```

<a id="sym-308498"></a>

## PlainProps::UE::FOptionalPropertyBinding::FOptionalPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 304 · function

```
PlainProps::UE::FOptionalPropertyBinding::FOptionalPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 304–309

```
306 Записывает в Spec.Super значение GUE.Properties.Property
307 Записывает в Spec.Members[M::ValuePropertyTypeName] значение GUE.Structs.Name
308 Записывает в Spec.Members[M::ValueProperty] значение SpecDynamicStruct
```

<a id="sym-308499"></a>

## PlainProps::UE::FOptionalPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 311 · function

```
void PlainProps::UE::FOptionalPropertyBinding::Save(FMemberBuilder & Dst,const FOptionalProperty & Src,const FOptionalProperty * Default,const FSaveContext & Ctx) const
```

AST · строки 311–315

```
313 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
314 Вызывает SaveSingleProperty(Dst, MemberIds[M::ValuePropertyTypeName], MemberIds[M::ValueProperty], Src.GetValueProperty(), Ctx)
```

<a id="sym-308500"></a>

## PlainProps::UE::FOptionalPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 317 · function

```
void PlainProps::UE::FOptionalPropertyBinding::Load(FOptionalProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 317–327

```
319 Объявляет — FMemberLoader Members(Src);
320 Вызывает TryLoadSuper(&Dst, Members)
322 Объявляет — FProperty* ValueProperty = nullptr;
323 Вызывает LoadSingleProperty(Members, ValueProperty, Dst)
324 Вызывает Dst.SetValueProperty(ValueProperty)
326 Вызывает check(!Members.HasMore())
```

<a id="sym-308501"></a>

## PlainProps::UE::FBytePropertyBinding::FBytePropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 329 · function

```
PlainProps::UE::FBytePropertyBinding::FBytePropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 329–333

```
331 Записывает в Spec.Super значение GUE.Properties.Property
332 Записывает в Spec.Members[M::Enum] значение GUE.Structs.ObjectPtr
```

<a id="sym-308502"></a>

## PlainProps::UE::FBytePropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 335 · function

```
void PlainProps::UE::FBytePropertyBinding::Save(FMemberBuilder & Dst,const FByteProperty & Src,const FByteProperty * Default,const FSaveContext & Ctx) const
```

AST · строки 335–339

```
337 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
338 Вызывает Dst.AddStruct(MemberIds[M::Enum], GUE.Structs.ObjectPtr, SaveStruct(&Src.Enum, GUE.Structs.ObjectPtr, Ctx))
```

<a id="sym-308503"></a>

## PlainProps::UE::FBytePropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 341 · function

```
void PlainProps::UE::FBytePropertyBinding::Load(FByteProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 341–347

```
343 Объявляет — FMemberLoader Members(Src);
344 Вызывает TryLoadSuper(&Dst, Members)
345 Вызывает LoadStruct(&Dst.Enum, Members.GrabStruct())
346 Вызывает check(!Members.HasMore())
```

<a id="sym-308504"></a>

## PlainProps::UE::FEnumPropertyBinding::FEnumPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 349 · function

```
PlainProps::UE::FEnumPropertyBinding::FEnumPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 349–355

```
351 Записывает в Spec.Super значение GUE.Properties.Property
352 Записывает в Spec.Members[M::UnderlyingPropertyTypeName] значение GUE.Structs.Name
353 Записывает в Spec.Members[M::UnderlyingProperty] значение SpecDynamicStruct
354 Записывает в Spec.Members[M::Enum] значение GUE.Structs.ObjectPtr
```

<a id="sym-308505"></a>

## PlainProps::UE::FEnumPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 357 · function

```
void PlainProps::UE::FEnumPropertyBinding::Save(FMemberBuilder & Dst,const FEnumProperty & Src,const FEnumProperty * Default,const FSaveContext & Ctx) const
```

AST · строки 357–365

```
359 Объявляет — using namespace FEnumProperty_Private;
360 Вызывает SaveSuper(Dst, &Src, GUE.Properties.Property, Ctx)
362 Вызывает SaveSingleProperty(Dst, MemberIds[M::UnderlyingPropertyTypeName], MemberIds[M::UnderlyingProperty], Src.*_UnderlyingProp, Ctx)
364 Вызывает Dst.AddStruct(MemberIds[M::Enum], GUE.Structs.ObjectPtr, SaveStruct(&(Src.*_Enum), GUE.Structs.ObjectPtr, Ctx))
```

<a id="sym-308506"></a>

## PlainProps::UE::FEnumPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 367 · function

```
void PlainProps::UE::FEnumPropertyBinding::Load(FEnumProperty & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 367–379

```
369 Объявляет — using namespace FEnumProperty_Private;
370 Объявляет — FMemberLoader Members(Src);
371 Вызывает TryLoadSuper(&Dst, Members)
373 Объявляет — FProperty* UnderlyingProp = nullptr;
374 Вызывает LoadSingleProperty(Members, UnderlyingProp, Dst)
375 Записывает в Dst.*_UnderlyingProp значение CastField<FNumericProperty>(UnderlyingProp)
377 Вызывает LoadStruct(&(Dst.*_Enum), Members.GrabStruct())
378 Вызывает check(!Members.HasMore())
```

<a id="sym-308507"></a>

## PlainProps::UE::UStructBinding::UStructBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 383 · function

```
PlainProps::UE::UStructBinding::UStructBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 383–391

```
385 Записывает в Spec.Members[M::SuperStruct] значение GUE.Structs.ObjectPtr
387 Записывает в Spec.Members[M::Children] значение DefaultRangeOf(GUE.Structs.ObjectPtr)
390 Записывает в Spec.Members[M::ChildPropertyClasses] значение DefaultRangeOf(GUE.Structs.Name)
```

<a id="sym-308508"></a>

## PlainProps::UE::UStructBinding::SaveChildrenStatic

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 393 · function

```
FTypedRange PlainProps::UE::UStructBinding::SaveChildrenStatic(const UField * Children,int32 Num,const FSaveContext & Ctx)
```

AST · строки 393–402

```
395 Объявляет — FBindId Id = GUE.Structs.ObjectPtr;
396 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Num);
397 Цикл — for (const UField* Child = Children; Child; Child = Child->Next)
399   Вызывает Out.AddItem(SaveStruct(&Child, Id, Ctx))
401 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-308509"></a>

## PlainProps::UE::UStructBinding::SaveChildPropertyClassesStatic

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 404 · function

```
FTypedRange PlainProps::UE::UStructBinding::SaveChildPropertyClassesStatic(const FField * ChildProperties,int32 Num,const FSaveContext & Ctx)
```

AST · строки 404–414

```
406 Объявляет — FBindId Id = GUE.Structs.Name;
407 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Num);
408 Цикл — for (const FField* Child = ChildProperties; Child; Child = Child->Next)
410   Объявляет — FName ClassName = Child->GetClass()->GetFName();
411   Вызывает Out.AddItem(SaveStruct(&ClassName, Id, Ctx))
413 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-308510"></a>

## PlainProps::UE::UStructBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 416 · function

```
void PlainProps::UE::UStructBinding::Save(FMemberBuilder & Dst,const UStruct & Src,const UStruct *,const FSaveContext & Ctx) const
```

AST · строки 416–433

```
418 Вызывает Dst.AddStruct(MemberIds[M::SuperStruct], GUE.Structs.ObjectPtr, SaveStruct(&(Src.*GSuperStruct), GUE.Structs.ObjectPtr, Ctx))
419 Если (Src.Children)
421   Объявляет — int32 Num = 0;
422   Цикл — for (const UField* Child = Src.Children; Child; Child = Child->Next, ++Num)
422     Операция — ;
424   Вызывает Dst.AddRange(MemberIds[M::Children], SaveChildrenStatic(Src.Children, Num, Ctx))
426 Если (Src.ChildProperties)
428   Объявляет — int32 Num = 0;
429   Цикл — for (const FField* Child = Src.ChildProperties; Child; Child = Child->Next, ++Num)
429     Операция — ;
431   Вызывает Dst.AddRange(MemberIds[M::ChildPropertyClasses], SaveChildPropertyClassesStatic(Src.ChildProperties, Num, Ctx))
```

<a id="sym-308511"></a>

## PlainProps::UE::UStructBinding::LoadChildrenStatic

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 435 · function

```
void PlainProps::UE::UStructBinding::LoadChildrenStatic(TObjectPtr<UField> & Children,FStructRangeLoadView Src)
```

AST · строки 435–460

```
437 Записывает в Children значение nullptr
438 Объявляет — UField* Previous = nullptr;
439 Перебор — for (FStructLoadView SrcIt : Src)
441   Объявляет — TObjectPtr<UField> Current;
442   Вызывает LoadStruct(&Current, SrcIt)
443   Если (Current)
445     Если (!Children)
447       Записывает в Children значение Current
449     Если (Previous)
451       Записывает в Previous->Next значение Current
453     Записывает в Previous значение Current
456 Если (Previous)
458   Записывает в Previous->Next значение nullptr
```

<a id="sym-308512"></a>

## PlainProps::UE::UStructBinding::LoadChildPropertyClassesStatic

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 462 · function

```
void PlainProps::UE::UStructBinding::LoadChildPropertyClassesStatic(UStruct & Dst,FStructRangeLoadView Src)
```

AST · строки 462–486

```
464 Записывает в Dst.ChildProperties значение nullptr
465 Объявляет — FField* Previous = nullptr;
466 Перебор — for (FStructLoadView SrcIt : Src)
468   Объявляет — FName PropertyTypeName;
469   Вызывает LoadStruct(&PropertyTypeName, SrcIt)
470   Объявляет — FField* Current = FField::Construct(PropertyTypeName, &Dst, NAME_None);
471   Вызывает check(Current)
472   Если (!Dst.ChildProperties)
474     Записывает в Dst.ChildProperties значение Current
476   Если (Previous)
478     Записывает в Previous->Next значение Current
480   Записывает в Previous значение Current
482 Если (Previous)
484   Записывает в Previous->Next значение nullptr
```

<a id="sym-308513"></a>

## PlainProps::UE::UStructBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 488 · function

```
void PlainProps::UE::UStructBinding::Load(UStruct & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 488–517

```
490 Объявляет — using namespace UClass_Private;
492 Объявляет — FMemberLoader Members(Src);
493 Вызывает LoadStruct(&(Dst.*GSuperStruct), Members.GrabStruct())
494 Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
495   Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
496     Вызывает (Dst.*_ReinitializeBaseChainArray)()
499 Если (Members.HasMore())
501   Вызывает check(Members.PeekKind() == EMemberKind::Range)
502   Если (Members.PeekName() == MemberIds[M::Children])
504     Вызывает LoadChildrenStatic(Dst.Children, Members.GrabRange().AsStructs())
507 Если (Members.HasMore())
509   Вызывает check(Members.PeekKind() == EMemberKind::Range)
510   Вызывает check(Members.PeekName() == MemberIds[M::ChildPropertyClasses])
511   Вызывает LoadChildPropertyClassesStatic(Dst, Members.GrabRange().AsStructs())
516 Вызывает check(!Members.HasMore())
```

<a id="sym-308514"></a>

## PlainProps::UE::UClassBinding::UClassBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 519 · function

```
PlainProps::UE::UClassBinding::UClassBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 519–531

```
520 Инициализирует — : ClassFlagsId(GetEnumId<Ids, EClassFlags>()) , ImplementedInterfaceId(GetStructDualId<Ids, FImplementedInterface>())
523 Записывает в Spec.Super значение GUE.Structs.Struct
524 Записывает в Spec.Members[M::ClassFlags] значение Specify<EClassFlags>(ClassFlagsId)
525 Записывает в Spec.Members[M::ClassWithin] значение GUE.Structs.ObjectPtr
526 Записывает в Spec.Members[M::ClassConfigName] значение GUE.Structs.Name
527 Ветка препроцессора — #if WITH_EDITORONLY_DATA
528   Записывает в Spec.Members[M::ClassGeneratedBy] значение GUE.Structs.ObjectPtr
530 Записывает в Spec.Members[M::Interfaces] значение DefaultRangeOf(ImplementedInterfaceId)
```

<a id="sym-308515"></a>

## PlainProps::UE::UClassBinding::SaveInterfacesStatic

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 533 · function

```
FTypedRange PlainProps::UE::UClassBinding::SaveInterfacesStatic(FBindId Id,TConstArrayView<FImplementedInterface> Interfaces,const FSaveContext & Ctx)
```

AST · строки 533–541

```
535 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Interfaces.Num());
536 Перебор — for (const FImplementedInterface& Interface : Interfaces)
538   Вызывает Out.AddItem(SaveStruct(&Interface, Id, Ctx))
540 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-308516"></a>

## PlainProps::UE::UClassBinding::LoadInterfacesStatic

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 543 · function

```
void PlainProps::UE::UClassBinding::LoadInterfacesStatic(TArray<FImplementedInterface> & Interfaces,FStructRangeLoadView Src)
```

AST · строки 543–551

```
545 Вызывает Interfaces.SetNum(static_cast<int32>(Src.Num()))
546 Объявляет — FImplementedInterface* DstIt = Interfaces.GetData();
547 Перебор — for (FStructLoadView SrcIt : Src)
549   Вызывает LoadStruct(DstIt++, SrcIt)
```

<a id="sym-308517"></a>

## PlainProps::UE::UClassBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 553 · function

```
void PlainProps::UE::UClassBinding::Save(FMemberBuilder & Dst,const UClass & Src,const UClass *,const FSaveContext & Ctx) const
```

AST · строки 553–567

```
555 Вызывает SaveSuper(Dst, &Src, GUE.Structs.Struct, Ctx)
556 Объявляет — EClassFlags SavedClassFlags = Src.ClassFlags & ~CLASS_ShouldNeverBeLoaded;
557 Вызывает Dst.AddEnum(MemberIds[M::ClassFlags], ClassFlagsId, SavedClassFlags)
558 Вызывает Dst.AddStruct(MemberIds[M::ClassWithin], GUE.Structs.ObjectPtr, SaveStruct(&Src.ClassWithin, GUE.Structs.ObjectPtr, Ctx))
559 Вызывает Dst.AddStruct(MemberIds[M::ClassConfigName], GUE.Structs.Name, SaveStruct(&Src.ClassConfigName, GUE.Structs.Name, Ctx))
560 Ветка препроцессора — #if WITH_EDITORONLY_DATA
561   Вызывает Dst.AddStruct(MemberIds[M::ClassGeneratedBy], GUE.Structs.ObjectPtr, SaveStruct(&Src.ClassGeneratedBy, GUE.Structs.ObjectPtr, Ctx))
563 Если (Src.Interfaces.Num())
565   Вызывает Dst.AddRange(MemberIds[M::Interfaces], SaveInterfacesStatic(ImplementedInterfaceId, Src.Interfaces, Ctx))
```

<a id="sym-308518"></a>

## PlainProps::UE::UClassBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 569 · function

```
void PlainProps::UE::UClassBinding::Load(UClass & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 569–622

```
571 Объявляет — FMemberLoader Members(Src);
573 Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
574   Вызывает UnhashObject(&Dst)
575   Вызывает TryLoadSuper(&Dst, Members)
576   Вызывает HashObject(&Dst)
581 Объявляет — EClassFlags LoadedClassFlags = Members.GrabLeaf().As<EClassFlags>();
582 Записывает в Dst.ClassFlags значение LoadedClassFlags & ~CLASS_ShouldNeverBeLoaded
583 Вызывает LoadStruct(&Dst.ClassWithin, Members.GrabStruct())
584 Вызывает LoadStruct(&Dst.ClassConfigName, Members.GrabStruct())
585 Ветка препроцессора — #if WITH_EDITORONLY_DATA
586   Вызывает LoadStruct(&Dst.ClassGeneratedBy, Members.GrabStruct())
592 Цикл — for (UField* Child = Dst.Children; Child; Child = Child->Next)
594   Объявляет — UFunction* Function = CastChecked<UFunction>(Child);
595   Вызывает Dst.AddFunctionToFunctionMap(Function, Function->GetFName())
610 Если (Members.HasMore())
612   Вызывает check(Members.PeekKind() == EMemberKind::Range)
613   Если (Members.PeekName() == MemberIds[M::Interfaces])
615     Вызывает LoadInterfacesStatic(Dst.Interfaces, Members.GrabRange().AsStructs())
621 Записывает в Dst.bCooked значение false
```

<a id="sym-308519"></a>

## PlainProps::UE::UFunctionBinding::UFunctionBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 624 · function

```
PlainProps::UE::UFunctionBinding::UFunctionBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 624–631

```
625 Инициализирует — : FunctionFlagsId(GetEnumId<Ids, EFunctionFlags>())
627 Записывает в Spec.Super значение GUE.Structs.Struct
628 Записывает в Spec.Members[M::FunctionFlags] значение Specify<EFunctionFlags>(FunctionFlagsId)
629 Записывает в Spec.Members[M::EventGraphFunction] значение GUE.Structs.ObjectPtr
630 Записывает в Spec.Members[M::EventGraphCallOffset] значение Specify<int32>()
```

<a id="sym-308520"></a>

## PlainProps::UE::UFunctionBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 633 · function

```
void PlainProps::UE::UFunctionBinding::Save(FMemberBuilder & Dst,const UFunction & Src,const UFunction *,const FSaveContext & Ctx) const
```

AST · строки 633–639

```
635 Вызывает SaveSuper(Dst, &Src, GUE.Structs.Struct, Ctx)
636 Вызывает Dst.AddEnum(MemberIds[M::FunctionFlags], FunctionFlagsId, Src.FunctionFlags)
637 Вызывает Dst.AddStruct(MemberIds[M::EventGraphFunction], GUE.Structs.ObjectPtr, SaveStruct(&Src.EventGraphFunction, GUE.Structs.ObjectPtr, Ctx))
638 Вызывает Dst.Add(MemberIds[M::EventGraphCallOffset], Src.EventGraphCallOffset)
```

<a id="sym-308521"></a>

## PlainProps::UE::UFunctionBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 641 · function

```
void PlainProps::UE::UFunctionBinding::Load(UFunction & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 641–650

```
643 Объявляет — FMemberLoader Members(Src);
644 Вызывает TryLoadSuper(&Dst, Members)
645 Записывает в Dst.FunctionFlags значение Members.GrabLeaf().As<EFunctionFlags>()
646 Вызывает LoadStruct(&Dst.EventGraphFunction, Members.GrabStruct())
647 Записывает в Dst.EventGraphCallOffset значение Members.GrabLeaf().As<int32>()
649 Вызывает check(!Members.HasMore())
```

<a id="sym-308522"></a>

## PlainProps::UE::UScriptStructBinding::UScriptStructBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 652 · function

```
PlainProps::UE::UScriptStructBinding::UScriptStructBinding(TPropertySpecifier<NumMembers> & Spec)
```

AST · строки 652–657

```
653 Инициализирует — : StructFlagsId(GetEnumId<Ids, EStructFlags>())
655 Записывает в Spec.Super значение GUE.Structs.Struct
656 Записывает в Spec.Members[M::StructFlags] значение Specify<EStructFlags>(StructFlagsId)
```

<a id="sym-308523"></a>

## PlainProps::UE::UScriptStructBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 659 · function

```
void PlainProps::UE::UScriptStructBinding::Save(FMemberBuilder & Dst,const UScriptStruct & Src,const UScriptStruct *,const FSaveContext & Ctx) const
```

AST · строки 659–664

```
661 Вызывает SaveSuper(Dst, &Src, GUE.Structs.Struct, Ctx)
662 Объявляет — EStructFlags SavedStructFlags = EStructFlags(Src.StructFlags & ~STRUCT_ComputedFlags);
663 Вызывает Dst.AddEnum(MemberIds[M::StructFlags], StructFlagsId, SavedStructFlags)
```

<a id="sym-308524"></a>

## PlainProps::UE::UScriptStructBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 666 · function

```
void PlainProps::UE::UScriptStructBinding::Load(UScriptStruct & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 666–674

```
668 Объявляет — FMemberLoader Members(Src);
669 Вызывает TryLoadSuper(&Dst, Members)
670 Объявляет — EStructFlags LoadedStructFlags = Members.GrabLeaf().As<EStructFlags>();
671 Записывает в Dst.StructFlags значение EStructFlags((LoadedStructFlags & ~STRUCT_ComputedFlags) | (Dst.StructFlags & STRUCT_ComputedFlags))
673 Вызывает check(!Members.HasMore())
```

<a id="sym-308525"></a>

## PlainProps::UE::IsNativeOrTransientStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 678 · function

```
bool PlainProps::UE::IsNativeOrTransientStruct(const UStruct * Struct)
```

AST · строки 678–715

```
680 Вызывает check(!Struct->HasAnyFlags(RF_MarkAsNative))
681 Если (Struct->HasAnyCastFlags(CASTCLASS_UClass))
683   Объявляет — EClassFlags Flags = static_cast<const UClass*>(Struct)->ClassFlags;
684   Если (Flags & (CLASS_Native))
686     Возвращает true
689 Иначе
689   Если (Struct->HasAnyCastFlags(CASTCLASS_UScriptStruct))
691     Объявляет — EStructFlags Flags = static_cast<const UScriptStruct*>(Struct)->StructFlags;
692     Если (Flags & (STRUCT_NoExport | STRUCT_Native))
694       Возвращает true
697   Иначе
697     Если (Struct->HasAnyCastFlags(CASTCLASS_UFunction))
699       Объявляет — EFunctionFlags Flags = static_cast<const UFunction*>(Struct)->FunctionFlags;
700       Если (Flags & (FUNC_Native))
702         Возвращает true
705 Объявляет — const UPackage* Package = Struct->GetPackage();
706 Если (Package->HasAnyPackageFlags(PKG_CompiledIn))
708   Возвращает true
710 Если (Package == GetTransientPackage())
712   Возвращает true
714 Возвращает false
```

<a id="sym-308526"></a>

## PlainProps::UE::FStructBindingMeta::FStructBindingMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 719 · function

```
PlainProps::UE::FStructBindingMeta::FStructBindingMeta(FBindId InSuper,TConstArrayView<FMemberId> InMemberIds,TConstArrayView<FBindId> InBindIds)
```

AST · строки 719–724

```
720 Инициализирует — : Super(InSuper) , MemberIds(InMemberIds) , BindIds(InBindIds)
723 Пустое тело функции.
```

<a id="sym-308527"></a>

## PlainProps::UE::FStructBindingMeta::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 726 · function

```
void PlainProps::UE::FStructBindingMeta::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 726–733

```
728 Объявляет — const void* Default = Base.Get();
729 Если (!Default || DiffCustom(Src, Default, Ctx))
731   Вызывает Save(Dst, *static_cast<const UStruct*>(Src), static_cast<const UStruct*>(Default), Ctx)
```

<a id="sym-308528"></a>

## PlainProps::UE::FStructBindingMeta::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 735 · function

```
void PlainProps::UE::FStructBindingMeta::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 735–739

```
737 Вызывает check(Method == ECustomLoadMethod::Assign)
738 Вызывает Load(*static_cast<UStruct*>(Dst), Src)
```

<a id="sym-308529"></a>

## PlainProps::UE::FStructBindingMeta::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 741 · function

```
bool PlainProps::UE::FStructBindingMeta::DiffCustom(const void * A,const void * B,const FBindContext &) const
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 741–744

```
743 Возвращает A != B
```

<a id="sym-308530"></a>

## PlainProps::UE::FStructBindingMeta::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 746 · function

```
void PlainProps::UE::FStructBindingMeta::Save(FMemberBuilder & Dst,const UStruct & Src,const UStruct *,const FSaveContext & Ctx) const
```

AST · строки 746–764

```
748 Вызывает SaveSuper(Dst, &Src, Super, Ctx)
749 Объявляет — using namespace UClass_Private;
750 Если (Src.ChildProperties)
752   Объявляет — const FMemberId* MemberId = &MemberIds[0];
753   Объявляет — const FBindId* BindId = &BindIds[0];
754   Цикл — for (const FField* Child = Src.ChildProperties; Child; Child = Child->Next)
756     Вызывает Dst.AddStruct(*MemberId++, *BindId++, SaveStruct(Child, IndexPropertyMeta(Child), Ctx))
759 Если (const UClass* Class = Cast<UClass>(&Src))
762   Вызывает Dst.AddStruct(MemberIds.Last(), GUE.Structs.ObjectPtr, SaveStruct(&((*Class).*_ClassDefaultObject), GUE.Structs.ObjectPtr, Ctx))
```

<a id="sym-308531"></a>

## PlainProps::UE::FStructBindingMeta::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 766 · function

```
void PlainProps::UE::FStructBindingMeta::Load(UStruct & Dst,FStructLoadView Src) const
```

AST · строки 766–795

```
768 Объявляет — using namespace UClass_Private;
769 Объявляет — FMemberLoader Members(Src);
772 Вызывает TryLoadSuper(&Dst, Members)
774 Объявляет — UClass* Class = Cast<UClass>(&Dst);
775 Объявляет — const int32 NumChildren = MemberIds.Num() - !!Class;
777 Объявляет — FField* Child = Dst.ChildProperties;
778 Цикл — for (int32 I = 0; I < NumChildren; ++I)
780   Вызывает check(Child)
781   Вызывает check(Members.HasMore())
782   Вызывает LoadStruct(Child, Members.GrabStruct())
783   Записывает в Child значение Child->Next
786 Вызывает Dst.Link(*Dst.GetLinker(), true)
787 Если (Class)
791   Вызывает check(Members.HasMore())
792   Вызывает LoadStruct(&((*Class).*_ClassDefaultObject), Members.GrabStruct())
794 Вызывает check(!Members.HasMore())
```

<a id="sym-308532"></a>

## PlainProps::UE::FPropertyBinderMeta::FPropertyBinderMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 805 · function

```
PlainProps::UE::FPropertyBinderMeta::FPropertyBinderMeta(FBindId Id)
```

AST · строки 805–808

```
806 Инициализирует — : Owner(Id)
807 Пустое тело функции.
```

<a id="sym-308533"></a>

## PlainProps::UE::FPropertyBinderMeta::DeclareAndBind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 810 · function

```
void PlainProps::UE::FPropertyBinderMeta::DeclareAndBind(const UStruct * Struct)
```

AST · строки 810–818

```
812 Объявляет — FDualStructId Super = GetSuper(Struct);
813 Вызывает BindAllMembers(Struct)
814 Объявляет — FStructDeclarationPtr Declaration = Declare(Super);
816 Объявляет — ICustomBinding* Leak = new FStructBindingMeta(Super, Names, Members);
817 Вызывает GUE.Customs.BindStruct(Owner, *Leak, FStructDeclarationPtr(Declaration), {})
```

<a id="sym-308534"></a>

## PlainProps::UE::FPropertyBinderMeta::GetSuper

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 820 · function

```
FDualStructId PlainProps::UE::FPropertyBinderMeta::GetSuper(const UStruct * Struct)
```

AST · строки 820–836

```
822 Если (Struct->HasAnyCastFlags(CASTCLASS_UFunction))
824   Возвращает GUE.Structs.Function
826 Иначе
826   Если (Struct->HasAnyCastFlags(CASTCLASS_UClass))
828     Объявляет — FType Type = IndexStruct(Struct->GetClass());
829     Возвращает FDualStructId(GUE.Names.IndexDeclId(Type))
831   Иначе
831     Если (Struct->HasAnyCastFlags(CASTCLASS_UScriptStruct))
833       Возвращает GUE.Structs.ScriptStruct
835 Возвращает GUE.Structs.Struct
```

<a id="sym-308535"></a>

## PlainProps::UE::FPropertyBinderMeta::BindAllMembers

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 838 · function

```
void PlainProps::UE::FPropertyBinderMeta::BindAllMembers(const UStruct * Struct)
```

AST · строки 838–852

```
840 Цикл — for (const FField* Child = Struct->ChildProperties; Child; Child = Child->Next)
842   Вызывает BindMember(static_cast<const FProperty*>(Child))
844 Если (const UClass* Class = Cast<UClass>(Struct))
847   Объявляет — FDualStructId Id = GUE.Structs.ObjectPtr;
848   Вызывает Members.Emplace(Id)
849   Вызывает Specs.Emplace(Id)
850   Вызывает Names.Emplace(GUE.Names.NameMember("ClassDefaultObject"))
```

<a id="sym-308536"></a>

## PlainProps::UE::FPropertyBinderMeta::BindMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 854 · function

```
void PlainProps::UE::FPropertyBinderMeta::BindMember(const FProperty * Property)
```

AST · строки 854–860

```
856 Объявляет — FDualStructId Id = IndexPropertyMeta(Property);
857 Вызывает Members.Emplace(Id)
858 Вызывает Specs.Emplace(Id)
859 Вызывает Names.Emplace(GUE.Names.NameMember(Property->GetFName()))
```

<a id="sym-308537"></a>

## PlainProps::UE::FPropertyBinderMeta::Declare

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 862 · function

```
FStructDeclarationPtr PlainProps::UE::FPropertyBinderMeta::Declare(FDeclId Super) const
```

AST · строки 862–865

```
864 Возвращает PlainProps::Declare({LowerCast(Owner), Super, 0, EMemberPresence::AllowSparse, Names, {Specs}})
```

<a id="sym-308538"></a>

## PlainProps::UE::BindStructMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 875 · function

```
void PlainProps::UE::BindStructMeta(FBindId Id,const UStruct * Struct)
```

AST · строки 875–882

```
877 Если (!IsNativeOrTransientStruct(Struct))
879   Объявляет — FPropertyBinderMeta Binder(Id);
880   Вызывает Binder.DeclareAndBind(Struct)
```

<a id="sym-308539"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 891 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 891–891

```
891 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308540"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 892 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 892–892

```
892 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308541"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 893 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 893–893

```
893 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308542"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectMetaBindings.cpp, строка 894 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 894–894

```
894 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308543"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FPlainPropsUObjectModule,PlainPropsUObject)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-308544"></a>

## PlainProps::UE::ENUM_CLASS_FLAGS

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsRoundtripTest.h, строка 31 · prototype

```
PlainProps::UE::ENUM_CLASS_FLAGS(ERoundtrip)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-308545"></a>

## PlainProps::UE::SchemaBindAllTypes

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsRoundtripTest.h, строка 49 · prototype

```
void PlainProps::UE::SchemaBindAllTypes(EBindMode Mode,EBatchType BatchType)
```

[Разбор связанной реализации](symbols-0309.md#sym-308408)

<a id="sym-308546"></a>

## PlainProps::UE::RoundtripViaPlainBatch

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsRoundtripTest.h, строка 50 · prototype

```
int32 PlainProps::UE::RoundtripViaPlainBatch(TConstArrayView<UObject * > Objects,ERoundtrip Options)
```

[Разбор связанной реализации](symbols-0308.md#sym-307964)

<a id="sym-308547"></a>

## PlainProps::UE::RoundtripViaLinkerBatch

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsRoundtripTest.h, строка 51 · prototype

```
int32 PlainProps::UE::RoundtripViaLinkerBatch(TConstArrayView<UObject * > Objects,ERoundtrip Options,const FLinkerDiffFilter & DiffFilter,FDropPackagesFunc DropPackagesFunc)
```

[Разбор связанной реализации](symbols-0308.md#sym-307977)

<a id="sym-308548"></a>

## PlainProps::UE::SaveTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsRoundtripTest.h, строка 57 · prototype

```
bool PlainProps::UE::SaveTestPackage(UPackage * Package,const FString & Filename,const FSavePackageArgs & SaveArgs)
```

[Разбор связанной реализации](symbols-0308.md#sym-307979)

<a id="sym-308549"></a>

## PlainProps::UE::LoadTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsRoundtripTest.h, строка 58 · prototype

```
UPackage * PlainProps::UE::LoadTestPackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-0308.md#sym-307980)

<a id="sym-308550"></a>

## FPlainPropsUObjectModule::StartupModule

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectModule.h, строка 9 · prototype

```
void FPlainPropsUObjectModule::StartupModule()
```

[Разбор связанной реализации](symbols-0309.md#sym-308411)

<a id="sym-308551"></a>

## FPlainPropsUObjectModule::ShutdownModule

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectModule.h, строка 10 · prototype

```
void FPlainPropsUObjectModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0309.md#sym-308412)

<a id="sym-308552"></a>

## PlainProps::UE::FDefaultStructs::~FDefaultStructs

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 29 · prototype

```
PlainProps::UE::FDefaultStructs::~FDefaultStructs()
```

[Разбор связанной реализации](symbols-0309.md#sym-308025)

<a id="sym-308553"></a>

## PlainProps::UE::FDefaultStructs::Bind

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 30 · prototype

```
void PlainProps::UE::FDefaultStructs::Bind(FBindId Id,const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308028)

<a id="sym-308554"></a>

## PlainProps::UE::FDefaultStructs::BindZeroes

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 31 · prototype

```
void PlainProps::UE::FDefaultStructs::BindZeroes(FBindId Id,SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-0309.md#sym-308029)

<a id="sym-308555"></a>

## PlainProps::UE::FDefaultStructs::BindStatic

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 32 · prototype

```
void PlainProps::UE::FDefaultStructs::BindStatic(FBindId Id,const void * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308030)

<a id="sym-308556"></a>

## PlainProps::UE::FDefaultStructs::Drop

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 33 · prototype

```
void PlainProps::UE::FDefaultStructs::Drop(FBindId Id)
```

[Разбор связанной реализации](symbols-0309.md#sym-308031)

<a id="sym-308557"></a>

## PlainProps::UE::FDefaultStructs::Get

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 34 · prototype

```
const void * PlainProps::UE::FDefaultStructs::Get(FBindId Id)
```

[Разбор связанной реализации](symbols-0309.md#sym-308032)

<a id="sym-308558"></a>

## PlainProps::UE::FDefaultStructs::BindZeroes

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 37 · function

```
void PlainProps::UE::FDefaultStructs::BindZeroes(FBindId Id)
```

AST · строки 37–37

```
37 Вызывает BindZeroes(Id, sizeof(T), alignof(T))
```

<a id="sym-308559"></a>

## PlainProps::UE::FDefaultStructs::ReserveFlags

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 47 · prototype

```
void PlainProps::UE::FDefaultStructs::ReserveFlags(uint32 Idx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308027)

<a id="sym-308560"></a>

## PlainProps::UE::FCommonScopeIds::FCommonScopeIds

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 52 · prototype

```
PlainProps::UE::FCommonScopeIds::FCommonScopeIds(TIdIndexer<FSensitiveName> & Names)
```

[Разбор связанной реализации](symbols-0309.md#sym-308033)

<a id="sym-308561"></a>

## PlainProps::UE::FCommonTypenameIds::FCommonTypenameIds

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 60 · prototype

```
PlainProps::UE::FCommonTypenameIds::FCommonTypenameIds(TIdIndexer<FSensitiveName> & Names)
```

[Разбор связанной реализации](symbols-0309.md#sym-308034)

<a id="sym-308562"></a>

## PlainProps::UE::FCommonEnumIds::FCommonEnumIds

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 81 · prototype

```
PlainProps::UE::FCommonEnumIds::FCommonEnumIds(const FCommonScopeIds & Scopes,TIdIndexer<FSensitiveName> & Names)
```

[Разбор связанной реализации](symbols-0309.md#sym-308035)

<a id="sym-308563"></a>

## PlainProps::UE::FCommonPropertyStructIds::FCommonPropertyStructIds

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 88 · prototype

```
PlainProps::UE::FCommonPropertyStructIds::FCommonPropertyStructIds(const FCommonScopeIds & Scopes,TIdIndexer<FSensitiveName> & Names)
```

[Разбор связанной реализации](symbols-0309.md#sym-308036)

<a id="sym-308564"></a>

## PlainProps::UE::FCommonStructIds::FCommonStructIds

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 105 · prototype

```
PlainProps::UE::FCommonStructIds::FCommonStructIds(const FCommonScopeIds & Scopes,TIdIndexer<FSensitiveName> & Names)
```

[Разбор связанной реализации](symbols-0309.md#sym-308037)

<a id="sym-308565"></a>

## PlainProps::UE::FCommonMemberIds::FCommonMemberIds

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 135 · prototype

```
PlainProps::UE::FCommonMemberIds::FCommonMemberIds(TIdIndexer<FSensitiveName> & Names)
```

[Разбор связанной реализации](symbols-0309.md#sym-308038)

<a id="sym-308566"></a>

## PlainProps::UE::FDynamicIds::AddEnum

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 155 · function

```
void PlainProps::UE::FDynamicIds::AddEnum(const UEnum * Enum,FEnumId Id)
```

Передаёт управление Enums.Add с аргументами Enum, Id. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает Enums.Add(Enum, Id)
```

<a id="sym-308567"></a>

## PlainProps::UE::FDynamicIds::AddStruct

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 156 · function

```
void PlainProps::UE::FDynamicIds::AddStruct(const UStruct * Struct,FBindId Id)
```

AST · строки 156–164

```
160 Если (!Structs.Contains(Struct))
162   Вызывает Structs.Add(Struct, FDualStructId(Id))
```

<a id="sym-308568"></a>

## PlainProps::UE::FDynamicIds::GetEnum

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 166 · function

```
FEnumId PlainProps::UE::FDynamicIds::GetEnum(const UEnum * Enum) const
```

Возвращает результат Enums.FindChecked с аргументами Enum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает Enums.FindChecked(Enum)
```

<a id="sym-308569"></a>

## PlainProps::UE::FDynamicIds::GetStruct

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 167 · function

```
FDualStructId PlainProps::UE::FDynamicIds::GetStruct(const UStruct * Struct) const
```

Возвращает результат Structs.FindChecked с аргументами Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает Structs.FindChecked(Struct)
```

<a id="sym-308570"></a>

## PlainProps::UE::FMemberMetadata::IsValid

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 176 · function

```
bool PlainProps::UE::FMemberMetadata::IsValid() const
```

AST · строки 176–176

```
176 Возвращает !Flags.IsEmpty()
```

<a id="sym-308571"></a>

## PlainProps::UE::FMemberMetadata::Reset

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 177 · function

```
void PlainProps::UE::FMemberMetadata::Reset()
```

Передаёт управление Flags.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает Flags.Empty()
```

<a id="sym-308572"></a>

## PlainProps::UE::FMetadataBindings::FMetadataBindings

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 184 · function

```
PlainProps::UE::FMetadataBindings::FMetadataBindings(FDebugIds In)
```

AST · строки 184–184

```
184 Инициализирует — : Debug(In)
184 Пустое тело функции.
```

<a id="sym-308573"></a>

## PlainProps::UE::FMetadataBindings::BindMetadata

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 186 · prototype

```
void PlainProps::UE::FMetadataBindings::BindMetadata(FBindId Id,TConstArrayView<EPropertyFlags> Members)
```

[Разбор связанной реализации](symbols-0309.md#sym-308394)

<a id="sym-308574"></a>

## PlainProps::UE::FMetadataBindings::DropMetadata

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 187 · prototype

```
void PlainProps::UE::FMetadataBindings::DropMetadata(FBindId Id)
```

[Разбор связанной реализации](symbols-0309.md#sym-308395)

<a id="sym-308575"></a>

## PlainProps::UE::FMetadataBindings::GetMemberFlags

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 189 · prototype

```
TConstArrayView<EPropertyFlags> PlainProps::UE::FMetadataBindings::GetMemberFlags(FBindId Id) const
```

[Разбор связанной реализации](symbols-0309.md#sym-308396)

<a id="sym-308576"></a>

## PlainProps::UE::FGlobals::FGlobals

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 198 · prototype

```
PlainProps::UE::FGlobals::FGlobals()
```

[Разбор связанной реализации](symbols-0309.md#sym-308039)

<a id="sym-308577"></a>

## PlainProps::UE::FRuntimeIds::IndexName

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 221 · function

```
FNameId PlainProps::UE::FRuntimeIds::IndexName(FAnsiStringView Name)
```

AST · строки 221–221

```
221 Возвращает GUE.Names.MakeName(FName(Name))
```

<a id="sym-308578"></a>

## PlainProps::UE::FRuntimeIds::IndexMember

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 222 · function

```
FMemberId PlainProps::UE::FRuntimeIds::IndexMember(FAnsiStringView Name)
```

AST · строки 222–222

```
222 Возвращает GUE.Names.NameMember(FName(Name))
```

<a id="sym-308579"></a>

## PlainProps::UE::FRuntimeIds::IndexTypename

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 223 · function

```
FConcreteTypenameId PlainProps::UE::FRuntimeIds::IndexTypename(FAnsiStringView Name)
```

AST · строки 223–223

```
223 Возвращает GUE.Names.NameType(FName(Name))
```

<a id="sym-308580"></a>

## PlainProps::UE::FRuntimeIds::IndexScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 224 · function

```
FFlatScopeId PlainProps::UE::FRuntimeIds::IndexScope(FAnsiStringView Name)
```

AST · строки 224–224

```
224 Возвращает GUE.Names.NameScope(FName(Name))
```

<a id="sym-308581"></a>

## PlainProps::UE::FRuntimeIds::IndexEnum

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 225 · function

```
FEnumId PlainProps::UE::FRuntimeIds::IndexEnum(FScopeId Scope,FAnsiStringView Name)
```

AST · строки 225–225

```
225 Возвращает GUE.Names.IndexEnum({Scope, GUE.Names.MakeTypename(Name)})
```

<a id="sym-308582"></a>

## PlainProps::UE::FRuntimeIds::IndexStruct

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 226 · function

```
FStructId PlainProps::UE::FRuntimeIds::IndexStruct(FScopeId Scope,FAnsiStringView Name)
```

AST · строки 226–226

```
226 Возвращает GUE.Names.IndexStruct({Scope, GUE.Names.MakeTypename(Name)})
```

<a id="sym-308583"></a>

## PlainProps::UE::FRuntimeIds::IndexEnum

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 227 · function

```
FEnumId PlainProps::UE::FRuntimeIds::IndexEnum(FType Type)
```

Возвращает результат GUE.Names.IndexEnum с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает GUE.Names.IndexEnum(Type)
```

<a id="sym-308584"></a>

## PlainProps::UE::FRuntimeIds::IndexStruct

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 228 · function

```
FStructId PlainProps::UE::FRuntimeIds::IndexStruct(FType Type)
```

Возвращает результат GUE.Names.IndexStruct с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает GUE.Names.IndexStruct(Type)
```

<a id="sym-308585"></a>

## PlainProps::UE::FRuntimeIds::GetIndexer

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 231 · function

```
FIdIndexerBase & PlainProps::UE::FRuntimeIds::GetIndexer()
```

Границы Ctags · строки 231–231

```
231 Возвращает GUE.Names
```

<a id="sym-308586"></a>

## PlainProps::UE::FDefaultRuntime::GetEnums

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 239 · function

```
FEnumDeclarations & PlainProps::UE::FDefaultRuntime::GetEnums()
```

Границы Ctags · строки 239–239

```
239 Возвращает GUE.Enums
```

<a id="sym-308587"></a>

## PlainProps::UE::FDefaultRuntime::GetSchemas

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 240 · function

```
FSchemaBindings & PlainProps::UE::FDefaultRuntime::GetSchemas()
```

Границы Ctags · строки 240–240

```
240 Возвращает GUE.Schemas
```

<a id="sym-308588"></a>

## PlainProps::UE::FDefaultRuntime::GetCustoms

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 241 · function

```
FCustomBindings & PlainProps::UE::FDefaultRuntime::GetCustoms()
```

Границы Ctags · строки 241–241

```
241 Возвращает GUE.Customs
```

<a id="sym-308589"></a>

## PlainProps::UE::FDefaultRuntime::GetDefaults

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 242 · function

```
IDefaultStructs * PlainProps::UE::FDefaultRuntime::GetDefaults()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–242

```
242 Возвращает nullptr
```

<a id="sym-308590"></a>

## PlainProps::UE::FDeltaRuntime::GetDefaults

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 249 · function

```
IDefaultStructs * PlainProps::UE::FDeltaRuntime::GetDefaults()
```

Применяет унарный оператор & к GUE.Defaults и возвращает результат.

AST · строки 249–249

```
249 Возвращает &GUE.Defaults
```

<a id="sym-308591"></a>

## PlainProps::UE::DefaultRangeOf

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 256 · function

```
FMemberSpec PlainProps::UE::DefaultRangeOf(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами DefaultRangeMax, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает FMemberSpec(DefaultRangeMax, Item)
```

<a id="sym-308592"></a>

## PlainProps::UE::TScopedUStructBinding::TScopedUStructBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 269 · function

```
PlainProps::UE::TScopedUStructBinding::TScopedUStructBinding()
```

AST · строки 269–271

```
270 Инициализирует — : TScopedStructBinding<T, Runtime, CustomBinding>(GUE.DynamicIds.GetStruct(T::StaticStruct()))
271 Пустое тело функции.
```

<a id="sym-308593"></a>

## PlainProps::UE::TScopedUClassBinding::TScopedUClassBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 278 · function

```
PlainProps::UE::TScopedUClassBinding::TScopedUClassBinding()
```

AST · строки 278–280

```
279 Инициализирует — : TScopedStructBinding<T, Runtime, CustomBinding>(GUE.DynamicIds.GetStruct(T::StaticClass()))
280 Пустое тело функции.
```

<a id="sym-308594"></a>

## PlainProps::UE::TUEnumAsByteBinding::TUEnumAsByteBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 301 · function

```
PlainProps::UE::TUEnumAsByteBinding::TUEnumAsByteBinding(TPropertySpecifier<1> & Spec)
```

AST · строки 301–307

```
302 Инициализирует — : MemberIds{GUE.Members.Value} , EnumId(GetEnumId<FRuntimeIds, E>())
305 Операция — static_assert(sizeof(Type) == 1);
306 Записывает в Spec.Members[0] значение FMemberSpec(ELeafType::Enum, ELeafWidth::B8, EnumId)
```

<a id="sym-308595"></a>

## PlainProps::UE::TUEnumAsByteBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 309 · function

```
void PlainProps::UE::TUEnumAsByteBinding::Save(FMemberBuilder & Dst,const TEnumAsByte<E> & Src,const TEnumAsByte<E> * Default,const FSaveContext & Ctx) const
```

AST · строки 309–312

```
311 Вызывает Dst.AddEnum(MemberIds[0], EnumId, Src.GetIntValue())
```

<a id="sym-308596"></a>

## PlainProps::UE::TUEnumAsByteBinding::Plan

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 313 · function

```
void PlainProps::UE::TUEnumAsByteBinding::Plan(FMemcpyLoadPlan & Out)
```

AST · строки 313–313

```
313 Записывает в Out.Size значение sizeof(Type)
```

<a id="sym-308597"></a>

## PlainProps::UE::TUEnumAsByteBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 314 · function

```
bool PlainProps::UE::TUEnumAsByteBinding::Diff(TEnumAsByte<E> A,TEnumAsByte<E> B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 314–314

```
314 Возвращает A != B
```

<a id="sym-308598"></a>

## PlainProps::UE::FFieldPathBinding::FFieldPathBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 323 · prototype

```
PlainProps::UE::FFieldPathBinding::FFieldPathBinding(TPropertySpecifier<2> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308050)

<a id="sym-308599"></a>

## PlainProps::UE::FFieldPathBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 325 · prototype

```
void PlainProps::UE::FFieldPathBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308600"></a>

## PlainProps::UE::FFieldPathBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 326 · prototype

```
void PlainProps::UE::FFieldPathBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308601"></a>

## PlainProps::UE::FFieldPathBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 327 · prototype

```
bool PlainProps::UE::FFieldPathBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-308602"></a>

## PlainProps::UE::FDelegateBinding::FDelegateBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 335 · prototype

```
PlainProps::UE::FDelegateBinding::FDelegateBinding(TPropertySpecifier<2> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308054)

<a id="sym-308603"></a>

## PlainProps::UE::FDelegateBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 337 · prototype

```
void PlainProps::UE::FDelegateBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308604"></a>

## PlainProps::UE::FDelegateBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 338 · prototype

```
void PlainProps::UE::FDelegateBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308605"></a>

## PlainProps::UE::FDelegateBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 339 · prototype

```
bool PlainProps::UE::FDelegateBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-308606"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::FMulticastInlineDelegateBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 347 · prototype

```
PlainProps::UE::FMulticastInlineDelegateBinding::FMulticastInlineDelegateBinding(TPropertySpecifier<1> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308068)

<a id="sym-308607"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 349 · prototype

```
void PlainProps::UE::FMulticastInlineDelegateBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308608"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 350 · prototype

```
void PlainProps::UE::FMulticastInlineDelegateBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308609"></a>

## PlainProps::UE::FMulticastInlineDelegateBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 351 · prototype

```
bool PlainProps::UE::FMulticastInlineDelegateBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-308610"></a>

## PlainProps::UE::FVerseFunctionBinding::FVerseFunctionBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 361 · prototype

```
PlainProps::UE::FVerseFunctionBinding::FVerseFunctionBinding(TPropertySpecifier<1> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308089)

<a id="sym-308611"></a>

## PlainProps::UE::FVerseFunctionBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 363 · prototype

```
void PlainProps::UE::FVerseFunctionBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308612"></a>

## PlainProps::UE::FVerseFunctionBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 364 · prototype

```
void PlainProps::UE::FVerseFunctionBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308613"></a>

## PlainProps::UE::FVerseFunctionBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 365 · prototype

```
bool PlainProps::UE::FVerseFunctionBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-308614"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::FDynamicallyTypedValueBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 373 · prototype

```
PlainProps::UE::FDynamicallyTypedValueBinding::FDynamicallyTypedValueBinding(TPropertySpecifier<1> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308093)

<a id="sym-308615"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 375 · prototype

```
void PlainProps::UE::FDynamicallyTypedValueBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext &) const
```

[Разбор связанной реализации](symbols-0309.md#sym-308094)

<a id="sym-308616"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 376 · prototype

```
void PlainProps::UE::FDynamicallyTypedValueBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

[Разбор связанной реализации](symbols-0309.md#sym-308095)

<a id="sym-308617"></a>

## PlainProps::UE::FDynamicallyTypedValueBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 377 · prototype

```
bool PlainProps::UE::FDynamicallyTypedValueBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-308618"></a>

## PlainProps::UE::FReferencePropertyBinding::FReferencePropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 385 · prototype

```
PlainProps::UE::FReferencePropertyBinding::FReferencePropertyBinding(TPropertySpecifier<1> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308097)

<a id="sym-308619"></a>

## PlainProps::UE::FReferencePropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 387 · prototype

```
void PlainProps::UE::FReferencePropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308620"></a>

## PlainProps::UE::FReferencePropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 388 · prototype

```
void PlainProps::UE::FReferencePropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308621"></a>

## PlainProps::UE::FReferencePropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 389 · prototype

```
bool PlainProps::UE::FReferencePropertyBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-308622"></a>

## PlainProps::UE::FInstancedStructBinding::FInstancedStructBinding

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 397 · prototype

```
PlainProps::UE::FInstancedStructBinding::FInstancedStructBinding(TPropertySpecifier<2> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308101)

<a id="sym-308623"></a>

## PlainProps::UE::FInstancedStructBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 399 · prototype

```
void PlainProps::UE::FInstancedStructBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308624"></a>

## PlainProps::UE::FInstancedStructBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 400 · prototype

```
void PlainProps::UE::FInstancedStructBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-308625"></a>

## PlainProps::UE::FInstancedStructBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 401 · prototype

```
bool PlainProps::UE::FInstancedStructBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-308626"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 420 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 420–420

```
420 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308627"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 421 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 421–421

```
421 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308628"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 433 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 433–433

```
433 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308629"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 434 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 434–434

```
434 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308630"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 435 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 435–435

```
435 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308631"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 436 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 436–436

```
436 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308632"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 437 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 437–437

```
437 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308633"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 438 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 438–438

```
438 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308634"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 439 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 439–439

```
439 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308635"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 440 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 440–440

```
440 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308636"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 441 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 441–441

```
441 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308637"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Public/PlainPropsUObjectRuntime.h, строка 442 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 442–442

```
442 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-308638"></a>

## UE::UVPacking::__anon6f759b6f0102

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 58 · function

```
UE::UVPacking::__anon6f759b6f0102(int32)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Возвращает true
```

<a id="sym-308639"></a>

## UE::UVPacking::CreateUVIslandsFromMeshTopology

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 55 · function

```
void UE::UVPacking::CreateUVIslandsFromMeshTopology(TriangleMeshType & Mesh,TArray<TArray<int>> & IslandsOut,TFunctionRef<bool (int32)> IncludeTri=[](int32){})
```

AST · строки 55–102

```
62 Объявляет — FDisjointSet VertComponents(Mesh.MaxVertexID());
64 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); TID++)
66   Если (!Mesh.IsTriangle(TID) || !IncludeTri(TID))
68     Переходит к следующей итерации — continue;
71   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
72   Цикл — for (int32 First = 2, Second = 0; Second < 3; First = Second++)
74     Вызывает VertComponents.Union(Tri[First], Tri[Second])
78 Вызывает IslandsOut.Reset()
79 Объявляет — TMap<uint32, int32> IslandIDToIdx;
80 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); TID++)
82   Если (!Mesh.IsTriangle(TID) || !IncludeTri(TID))
84     Переходит к следующей итерации — continue;
87   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
88   Объявляет — uint32 IslandID = VertComponents.Find(Tri.A);
89   Объявляет — int32 Idx = -1;
90   Объявляет — int32* FoundIdx = IslandIDToIdx.Find(IslandID);
91   Если (!FoundIdx)
93     Записывает в Idx значение IslandsOut.Emplace()
94     Вызывает IslandIDToIdx.Add(IslandID, Idx)
96   Иначе
98     Записывает в Idx значение *FoundIdx
100   Вызывает IslandsOut[Idx].Add(TID)
```

<a id="sym-308640"></a>

## UE::PrivateUVHelpers::ApplyDynamicMeshBasedUVProcessing

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 109 · function

```
bool UE::PrivateUVHelpers::ApplyDynamicMeshBasedUVProcessing(int32 TargetUVLayer,FGeometryCollection & Collection,TArrayView<const int32> TransformIndices,TFunctionRef<bool (FDynamicMesh3 &,int32 TransformIndex)> ProcessMesh,bool bWeldUVs=true,bool bSaveIsolatedVertices=true,bool bNeedsSplitAttributes=true)
```

AST · строки 109–161

```
114 Объявляет — using namespace UE::PlanarCut;
116 Объявляет — int32 NumUVLayers = Collection.NumUVLayers();
117 Если (TargetUVLayer < 0 || TargetUVLayer >= NumUVLayers)
119   Возвращает false
122 Объявляет — FDynamicMeshCollection CollectionMeshes(&Collection, TransformIndices, FTransform::Identity, bSaveIsolatedVertices);
124 Объявляет — bool bAnyUpdate = false;
126 Цикл — for (int MeshIdx = 0; MeshIdx < CollectionMeshes.Meshes.Num(); MeshIdx++)
128   Объявляет — int32 TransformIdx = CollectionMeshes.Meshes[MeshIdx].TransformIndex;
129   Объявляет — FDynamicMesh3& Mesh = CollectionMeshes.Meshes[MeshIdx].AugMesh;
131   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(Mesh.Attributes()->PrimaryNormals(), true)
132   Вызывает AugmentedDynamicMesh::InitializeOverlayToPerVertexTangents(Mesh)
133   Вызывает AugmentedDynamicMesh::InitializeOverlayToPerVertexUVs(Mesh, NumUVLayers, 0)
136   Если (bWeldUVs)
138     Объявляет — FMergeCoincidentMeshEdges EdgeWelder(&Mesh);
139     Вызывает EdgeWelder.Apply()
142   Если (ProcessMesh(Mesh, TransformIdx))
144     Записывает в bAnyUpdate значение true
145     Вызывает Mesh.CompactInPlace()
148     Если (bWeldUVs || bNeedsSplitAttributes)
150       Вызывает AugmentedDynamicMesh::SplitOverlayAttributesToPerVertex(Mesh, true, true)
155 Если (bAnyUpdate)
157   Вызывает CollectionMeshes.UpdateAllCollections(Collection)
160 Возвращает bAnyUpdate
```

<a id="sym-308641"></a>

## UE::PlanarCut::__anon6f759b6f0211::IsTriActive

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 167 · function

```
bool UE::PlanarCut::__anon6f759b6f0211::IsTriActive(bool bIsVisible,bool bIsInternal,int32 MaterialID,const TSet<int32> & InsideMaterials,bool bActivateInsideTriangles,ETargetFaces TargetFaces)
```

AST · строки 167–191

```
169 Если (!bIsVisible)
171   Возвращает false
174 Если (TargetFaces == ETargetFaces::AllFaces && bActivateInsideTriangles)
176   Возвращает true
178 Если ( (TargetFaces == ETargetFaces::InternalFaces && (bIsInternal == bActivateInsideTriangles)) || (TargetFaces == ETargetFaces::ExternalFaces && (bIsInternal != bActivateInsideTriangles)) )
183   Возвращает true
185 Если (InsideMaterials.Num() > 0 && (InsideMaterials.Contains(MaterialID) == bActivateInsideTriangles))
187   Возвращает true
190 Возвращает false
```

<a id="sym-308642"></a>

## UE::PlanarCut::SetActiveTriangles

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 198 · function

```
int32 UE::PlanarCut::SetActiveTriangles(const FGeometryCollection * Collection,TArray<bool> & ActiveTrianglesOut,bool bActivateInsideTriangles,ETargetFaces TargetFaces,TArrayView<int32> WhichMaterialsAreInside)
```

AST · строки 198–220

```
201 Объявляет — TSet<int32> InsideMaterials;
202 Перебор — for (int32 MatID : WhichMaterialsAreInside)
204   Вызывает InsideMaterials.Add(MatID)
207 Вызывает ActiveTrianglesOut.Init(false, Collection->Indices.Num())
208 Объявляет — int32 NumTriangles = 0;
209 Цикл — for (int TID = 0; TID < Collection->Indices.Num(); TID++)
211   Объявляет — bool bIsActive = IsTriActive(Collection->Visible[TID], Collection->Internal[TID], Collection->MaterialID[TID], InsideMaterials, bActivateInsideTriangles, TargetFaces);
212   Если (bIsActive)
214     Записывает в ActiveTrianglesOut[TID] значение true
215     Операция — NumTriangles++
219 Возвращает NumTriangles
```

<a id="sym-308643"></a>

## UE::PlanarCut::FGeomMesh::FGeomMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 235 · function

```
UE::PlanarCut::FGeomMesh::FGeomMesh(int32 UVLayer,FGeometryCollection * Collection,TArrayView<bool> ActiveTriangles,int32 NumTriangles)
```

AST · строки 235–241

```
236 Инициализирует — : Collection(Collection), ActiveTriangles(ActiveTriangles), NumTriangles(NumTriangles), UVLayer(UVLayer), CollectionUVs(Collection->FindUVLayer(UVLayer))
239 Вызывает ValidateUVLayer()
240 Вызывает InitVertices()
```

<a id="sym-308644"></a>

## UE::PlanarCut::FGeomMesh::FGeomMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 244 · function

```
UE::PlanarCut::FGeomMesh::FGeomMesh(const FGeomMesh & OtherMesh,TArrayView<bool> ActiveTriangles,int32 NumTriangles)
```

AST · строки 244–250

```
245 Инициализирует — : Collection(OtherMesh.Collection), ActiveTriangles(ActiveTriangles), NumTriangles(NumTriangles), UVLayer(OtherMesh.UVLayer), CollectionUVs(OtherMesh.Collection->FindUVLayer(OtherMesh.UVLayer))
248 Вызывает ValidateUVLayer()
249 Записывает в GlobalVertices значение OtherMesh.GlobalVertices
```

<a id="sym-308645"></a>

## UE::PlanarCut::FGeomMesh::ValidateUVLayer

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 252 · function

```
void UE::PlanarCut::FGeomMesh::ValidateUVLayer()
```

AST · строки 252–260

```
254 Если (!ensure(UVLayer >= 0 && UVLayer < Collection->NumUVLayers()))
256   Записывает в UVLayer значение FMath::Clamp(UVLayer, 0, Collection->NumUVLayers() - 1)
257   Записывает в CollectionUVs значение Collection->FindUVLayer(UVLayer)
259 Вызывает check(CollectionUVs)
```

<a id="sym-308646"></a>

## UE::PlanarCut::FGeomMesh::InitVertices

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 262 · function

```
void UE::PlanarCut::FGeomMesh::InitVertices()
```

AST · строки 262–274

```
265 Объявляет — TArray<FTransform> GlobalTransformArray;
266 Вызывает GeometryCollectionAlgo::GlobalMatrices(Collection->Transform, Collection->Parent, GlobalTransformArray)
267 Вызывает GlobalVertices.SetNum(Collection->Vertex.Num())
268 Вызывает GlobalNormals.SetNum(Collection->Vertex.Num())
269 Цикл — for (int32 Idx = 0; Idx < GlobalVertices.Num(); Idx++)
271   Записывает в GlobalNormals[Idx] значение (FVector3f)GlobalTransformArray[Collection->BoneMap[Idx]].TransformVectorNoScale(FVector(Collection->Normal[Idx]))
272   Записывает в GlobalVertices[Idx] значение (FVector3d)GlobalTransformArray[Collection->BoneMap[Idx]].TransformPosition(FVector(Collection->Vertex[Idx]))
```

<a id="sym-308647"></a>

## UE::PlanarCut::FGeomMesh::GetTriangle

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 280 · function

```
FIndex3i UE::PlanarCut::FGeomMesh::GetTriangle(int32 TID) const
```

Возвращает результат FIndex3i с аргументами Collection->Indices[TID]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает FIndex3i(Collection->Indices[TID])
```

<a id="sym-308648"></a>

## UE::PlanarCut::FGeomMesh::GetUVTriangle

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 285 · function

```
FIndex3i UE::PlanarCut::FGeomMesh::GetUVTriangle(int32 TID) const
```

Возвращает результат FIndex3i с аргументами Collection->Indices[TID]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает FIndex3i(Collection->Indices[TID])
```

<a id="sym-308649"></a>

## UE::PlanarCut::FGeomMesh::GetVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 290 · function

```
FVector3d UE::PlanarCut::FGeomMesh::GetVertex(int32 VID) const
```

Возвращает результат индексирования GlobalVertices значением VID. Проверка допустимости индекса внутри оператора [] зависит от типа GlobalVertices.

AST · строки 290–293

```
292 Возвращает GlobalVertices[VID]
```

<a id="sym-308650"></a>

## UE::PlanarCut::FGeomMesh::GetUV

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 295 · function

```
FVector2f UE::PlanarCut::FGeomMesh::GetUV(int32 VID) const
```

AST · строки 295–298

```
297 Возвращает (*CollectionUVs)[VID]
```

<a id="sym-308651"></a>

## UE::PlanarCut::FGeomMesh::SetUV

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 300 · function

```
void UE::PlanarCut::FGeomMesh::SetUV(int32 VID,FVector2f UVIn)
```

AST · строки 300–305

```
302 Объявляет — FVector2f& UV = (*CollectionUVs)[VID];
303 Записывает в UV.X значение UVIn.X
304 Записывает в UV.Y значение UVIn.Y
```

<a id="sym-308652"></a>

## UE::PlanarCut::FGeomMesh::IsTriangle

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 312 · function

```
bool UE::PlanarCut::FGeomMesh::IsTriangle(int32 TID) const
```

Возвращает результат индексирования ActiveTriangles значением TID. Проверка допустимости индекса внутри оператора [] зависит от типа ActiveTriangles.

AST · строки 312–315

```
314 Возвращает ActiveTriangles[TID]
```

<a id="sym-308653"></a>

## UE::PlanarCut::FGeomMesh::IsVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 316 · function

```
bool UE::PlanarCut::FGeomMesh::IsVertex(int32 VID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 316–319

```
318 Возвращает true
```

<a id="sym-308654"></a>

## UE::PlanarCut::FGeomMesh::MaxTriangleID

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 320 · function

```
int32 UE::PlanarCut::FGeomMesh::MaxTriangleID() const
```

Возвращает результат Collection->Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает Collection->Indices.Num()
```

<a id="sym-308655"></a>

## UE::PlanarCut::FGeomMesh::MaxVertexID

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 324 · function

```
int32 UE::PlanarCut::FGeomMesh::MaxVertexID() const
```

Возвращает результат GlobalVertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает GlobalVertices.Num()
```

<a id="sym-308656"></a>

## UE::PlanarCut::FGeomMesh::TriangleCount

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 328 · function

```
int32 UE::PlanarCut::FGeomMesh::TriangleCount() const
```

AST · строки 328–331

```
330 Возвращает NumTriangles
```

<a id="sym-308657"></a>

## UE::PlanarCut::FGeomMesh::VertexCount

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 332 · function

```
int32 UE::PlanarCut::FGeomMesh::VertexCount() const
```

Возвращает результат GlobalVertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает GlobalVertices.Num()
```

<a id="sym-308658"></a>

## UE::PlanarCut::FGeomMesh::GetChangeStamp

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 336 · function

```
uint64 UE::PlanarCut::FGeomMesh::GetChangeStamp() const
```

AST · строки 336–339

```
338 Возвращает 1
```

<a id="sym-308659"></a>

## UE::PlanarCut::FGeomMesh::GetTriVertices

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 341 · function

```
void UE::PlanarCut::FGeomMesh::GetTriVertices(int TID,UE::Math::TVector<double> & V0,UE::Math::TVector<double> & V1,UE::Math::TVector<double> & V2) const
```

AST · строки 341–348

```
343 Объявляет — FIntVector TriRaw = Collection->Indices[TID];
345 Записывает в V0 значение GlobalVertices[TriRaw.X]
346 Записывает в V1 значение GlobalVertices[TriRaw.Y]
347 Записывает в V2 значение GlobalVertices[TriRaw.Z]
```

<a id="sym-308660"></a>

## UE::PlanarCut::FGeomMesh::GetInterpolatedNormal

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 352 · function

```
FVector3f UE::PlanarCut::FGeomMesh::GetInterpolatedNormal(int TID,const FVector3d & Bary)
```

AST · строки 352–357

```
354 Объявляет — FIntVector TriRaw = Collection->Indices[TID];
355 Объявляет — FVector3f Normal = (FVector3f) (Bary.X * GlobalNormals[TriRaw.X] + Bary.Y * GlobalNormals[TriRaw.Y] + Bary.Z * GlobalNormals[TriRaw.Z]);
356 Возвращает Normalized(Normal)
```

<a id="sym-308661"></a>

## UE::PlanarCut::FGeomFlatUVMesh::FGeomFlatUVMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 370 · function

```
UE::PlanarCut::FGeomFlatUVMesh::FGeomFlatUVMesh(int32 UVLayer,FGeometryCollection * Collection,TArrayView<bool> ActiveTriangles,int32 NumTriangles)
```

AST · строки 370–374

```
371 Инициализирует — : Collection(Collection), ActiveTriangles(ActiveTriangles), NumTriangles(NumTriangles), UVLayer(UVLayer), CollectionUVs(Collection->FindUVLayer(UVLayer))
373 Вызывает ValidateUVLayer()
```

<a id="sym-308662"></a>

## UE::PlanarCut::FGeomFlatUVMesh::ValidateUVLayer

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 376 · function

```
void UE::PlanarCut::FGeomFlatUVMesh::ValidateUVLayer()
```

AST · строки 376–384

```
378 Если (!ensure(UVLayer >= 0 && UVLayer < Collection->NumUVLayers()))
380   Записывает в UVLayer значение FMath::Clamp(UVLayer, 0, Collection->NumUVLayers())
381   Записывает в CollectionUVs значение Collection->FindUVLayer(UVLayer)
383 Вызывает check(CollectionUVs)
```

<a id="sym-308663"></a>

## UE::PlanarCut::FGeomFlatUVMesh::GetTriangle

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 386 · function

```
FIndex3i UE::PlanarCut::FGeomFlatUVMesh::GetTriangle(int32 TID) const
```

Возвращает результат FIndex3i с аргументами Collection->Indices[TID]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает FIndex3i(Collection->Indices[TID])
```

<a id="sym-308664"></a>

## UE::PlanarCut::FGeomFlatUVMesh::GetVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 391 · function

```
FVector3d UE::PlanarCut::FGeomFlatUVMesh::GetVertex(int32 VID) const
```

AST · строки 391–395

```
393 Объявляет — const FVector2f& UV = (*CollectionUVs)[VID];
394 Возвращает FVector3d(UV.X, UV.Y, 0)
```

<a id="sym-308665"></a>

## UE::PlanarCut::FGeomFlatUVMesh::IsTriangle

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 397 · function

```
bool UE::PlanarCut::FGeomFlatUVMesh::IsTriangle(int32 TID) const
```

Возвращает результат индексирования ActiveTriangles значением TID. Проверка допустимости индекса внутри оператора [] зависит от типа ActiveTriangles.

AST · строки 397–400

```
399 Возвращает ActiveTriangles[TID]
```

<a id="sym-308666"></a>

## UE::PlanarCut::FGeomFlatUVMesh::IsVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 401 · function

```
bool UE::PlanarCut::FGeomFlatUVMesh::IsVertex(int32 VID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 401–404

```
403 Возвращает true
```

<a id="sym-308667"></a>

## UE::PlanarCut::FGeomFlatUVMesh::MaxTriangleID

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 405 · function

```
int32 UE::PlanarCut::FGeomFlatUVMesh::MaxTriangleID() const
```

Возвращает результат Collection->Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает Collection->Indices.Num()
```

<a id="sym-308668"></a>

## UE::PlanarCut::FGeomFlatUVMesh::MaxVertexID

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 409 · function

```
int32 UE::PlanarCut::FGeomFlatUVMesh::MaxVertexID() const
```

AST · строки 409–412

```
411 Возвращает (*CollectionUVs).Num()
```

<a id="sym-308669"></a>

## UE::PlanarCut::FGeomFlatUVMesh::TriangleCount

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 413 · function

```
int32 UE::PlanarCut::FGeomFlatUVMesh::TriangleCount() const
```

AST · строки 413–416

```
415 Возвращает NumTriangles
```

<a id="sym-308670"></a>

## UE::PlanarCut::FGeomFlatUVMesh::VertexCount

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 417 · function

```
int32 UE::PlanarCut::FGeomFlatUVMesh::VertexCount() const
```

AST · строки 417–420

```
419 Возвращает (*CollectionUVs).Num()
```

<a id="sym-308671"></a>

## UE::PlanarCut::FGeomFlatUVMesh::GetChangeStamp

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 421 · function

```
uint64 UE::PlanarCut::FGeomFlatUVMesh::GetChangeStamp() const
```

AST · строки 421–424

```
423 Возвращает 1
```

<a id="sym-308672"></a>

## UE::PlanarCut::FGeomFlatUVMesh::GetTriVertices

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 426 · function

```
void UE::PlanarCut::FGeomFlatUVMesh::GetTriVertices(int TID,UE::Math::TVector<double> & V0,UE::Math::TVector<double> & V1,UE::Math::TVector<double> & V2) const
```

AST · строки 426–433

```
428 Объявляет — FIntVector TriRaw = Collection->Indices[TID];
430 Записывает в V0 значение GetVertex(TriRaw.X)
431 Записывает в V1 значение GetVertex(TriRaw.Y)
432 Записывает в V2 значение GetVertex(TriRaw.Z)
```

<a id="sym-308673"></a>

## UE::PlanarCut::MergeUVIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 437 · function

```
bool UE::PlanarCut::MergeUVIslands(int32 TargetUVLayer,FGeometryCollection & Collection,FMergeIslandSettings MergeIslandSettings,TArrayView<bool> FaceSelection,FProgressCancel * Progress)
```

AST · строки 437–542

```
445 Объявляет — TSet<int32> ActiveTransformIndexSet;
446 Цикл — for (int32 FaceIdx = 0; FaceIdx < FaceSelection.Num(); ++FaceIdx)
448   Вызывает ActiveTransformIndexSet.Add(Collection.BoneMap[Collection.Indices[FaceIdx].X])
450 Объявляет — TArray<int32> TransformIndices = ActiveTransformIndexSet.Array();
452 Возвращает UE::PrivateUVHelpers::ApplyDynamicMeshBasedUVProcessing( TargetUVLayer, Collection, TransformIndices, [&MergeIslandSettings, &FaceSelection, &Collection, TargetUVLayer](FDynamicMesh3& Mesh, int32 TransformIndex) -> bool { FDynamicMeshUVOverlay* UVLayer = Mesh.Attributes()->GetUVLayer(TargetUVLayer); if (!ensure(UVLayer)) { return false; } // Pull the selected faces for the current mesh from the overall FaceSelection, via the mesh TransformIndex int32 GeometryIndex = Collection.TransformToGeometryIndex[TransformIndex]; int32 FaceStart = Collection.FaceStart[GeometryIndex]; // Note: Mesh must have the same triangle count as the corresponding geometry, and the triangles must be compact if (!ensure(Collection.FaceCount[GeometryIndex] == Mesh.TriangleCount() && Mesh.IsCompactT())) { return false; } TArray<int32> TargetTris; for (int TID : Mesh.TriangleIndicesItr()) { if (FaceSelection[TID + FaceStart]) { TargetTris.Add(TID); } } if (TargetTris.IsEmpty()) { return false; } FPatchBasedMeshUVGenerator PatchUVGen; PatchUVGen.MergingThreshold = MergeIslandSettings.AreaDistortionThreshold; PatchUVGen.MaxNormalDeviationDeg = MergeIslandSettings.MaxNormalDeviationDeg; PatchUVGen.NormalSmoothingAlpha = MergeIslandSettings.NormalSmoothingAlpha; PatchUVGen.NormalSmoothingRounds = MergeIslandSettings.NormalSmoothingRounds; FMeshConnectedComponents InitialComponents(&Mesh); InitialComponents.FindConnectedTriangles(TargetTris, [&Mesh, &UVLayer](int32 TA, int32 TB) -> bool { return UVLayer->AreTrianglesConnected(TA, TB); } ); TArray<TArray<int32>> MergedIslands; PatchUVGen.ComputeIslandsByRegionMerging(Mesh, *UVLayer, InitialComponents, true, MergedIslands); if (MergedIslands.IsEmpty()) { // nothing merged, no need update return false; } TArray<double> OriginalUVAreas; TArray<FVector2f> RefUVPos; OriginalUVAreas.SetNumZeroed(MergedIslands.Num()); RefUVPos.SetNumZeroed(MergedIslands.Num()); for (int32 IslandIdx = 0; IslandIdx < MergedIslands.Num(); ++IslandIdx) { OriginalUVAreas[IslandIdx] = FDynamicMeshUVEditor::DetermineAreaFromUVs(*UVLayer, MergedIslands[IslandIdx]); // Find any valid UV as a reference position for (int32 TID : MergedIslands[IslandIdx]) { FIndex3i ElTri = UVLayer->GetTriangle(TID); if (ElTri.A != INDEX_NONE) { RefUVPos[IslandIdx] = UVLayer->GetElement(ElTri.A); break; } } } TArray<bool> ValidUVsComputed; int32 NumSolvesFailed = PatchUVGen.ComputeUVsFromTriangleSets(Mesh, *UVLayer, MergedIslands, ValidUVsComputed); for (int32 IslandIdx = 0; IslandIdx < MergedIslands.Num(); ++IslandIdx) { double NewAreaSum = FDynamicMeshUVEditor::DetermineAreaFromUVs(*UVLayer, MergedIslands[IslandIdx]); if (OriginalUVAreas[IslandIdx] > 0 && NewAreaSum > 0) { float Scale = (float)FMath::Sqrt(OriginalUVAreas[IslandIdx] / NewAreaSum); FVector2f Origin = RefUVPos[IslandIdx]; FDynamicMeshUVEditor::TransformTriangleSelectionUVs(*UVLayer, MergedIslands[IslandIdx], [Scale, Origin](const FVector2f& UV) { return (UV - Origin) * Scale + Origin; }); } } return true; }, true )
```

<a id="sym-308674"></a>

## UE::PlanarCut::MergeUVIslands::__anon6f759b6f0302

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 455 · function

```
bool UE::PlanarCut::MergeUVIslands::__anon6f759b6f0302(FDynamicMesh3& Mesh, int32 TransformIndex)
```

Лямбда AST · строки 455–539

```
454 Захват лямбды — [&MergeIslandSettings, &FaceSelection, &Collection, TargetUVLayer]
457 Объявляет — FDynamicMeshUVOverlay* UVLayer = Mesh.Attributes()->GetUVLayer(TargetUVLayer);
458 Если (!ensure(UVLayer))
460   Возвращает false
464 Объявляет — int32 GeometryIndex = Collection.TransformToGeometryIndex[TransformIndex];
465 Объявляет — int32 FaceStart = Collection.FaceStart[GeometryIndex];
467 Если (!ensure(Collection.FaceCount[GeometryIndex] == Mesh.TriangleCount() && Mesh.IsCompactT()))
469   Возвращает false
471 Объявляет — TArray<int32> TargetTris;
472 Перебор — for (int TID : Mesh.TriangleIndicesItr())
474   Если (FaceSelection[TID + FaceStart])
476     Вызывает TargetTris.Add(TID)
479 Если (TargetTris.IsEmpty())
481   Возвращает false
483 Объявляет — FPatchBasedMeshUVGenerator PatchUVGen;
484 Записывает в PatchUVGen.MergingThreshold значение MergeIslandSettings.AreaDistortionThreshold
485 Записывает в PatchUVGen.MaxNormalDeviationDeg значение MergeIslandSettings.MaxNormalDeviationDeg
486 Записывает в PatchUVGen.NormalSmoothingAlpha значение MergeIslandSettings.NormalSmoothingAlpha
487 Записывает в PatchUVGen.NormalSmoothingRounds значение MergeIslandSettings.NormalSmoothingRounds
488 Объявляет — FMeshConnectedComponents InitialComponents(&Mesh);
489 Вызывает InitialComponents.FindConnectedTriangles(TargetTris, [&Mesh, &UVLayer](int32 TA, int32 TB) -> bool { return UVLayer->AreTrianglesConnected(TA, TB); } )
494 Объявляет — TArray<TArray<int32>> MergedIslands;
495 Вызывает PatchUVGen.ComputeIslandsByRegionMerging(Mesh, *UVLayer, InitialComponents, true, MergedIslands)
496 Если (MergedIslands.IsEmpty())
499   Возвращает false
502 Объявляет — TArray<double> OriginalUVAreas;
503 Объявляет — TArray<FVector2f> RefUVPos;
504 Вызывает OriginalUVAreas.SetNumZeroed(MergedIslands.Num())
505 Вызывает RefUVPos.SetNumZeroed(MergedIslands.Num())
506 Цикл — for (int32 IslandIdx = 0; IslandIdx < MergedIslands.Num(); ++IslandIdx)
508   Записывает в OriginalUVAreas[IslandIdx] значение FDynamicMeshUVEditor::DetermineAreaFromUVs(*UVLayer, MergedIslands[IslandIdx])
510   Перебор — for (int32 TID : MergedIslands[IslandIdx])
512     Объявляет — FIndex3i ElTri = UVLayer->GetTriangle(TID);
513     Если (ElTri.A != INDEX_NONE)
515       Записывает в RefUVPos[IslandIdx] значение UVLayer->GetElement(ElTri.A)
516       Выходит из ближайшего цикла или switch — break;
521 Объявляет — TArray<bool> ValidUVsComputed;
522 Объявляет — int32 NumSolvesFailed = PatchUVGen.ComputeUVsFromTriangleSets(Mesh, *UVLayer, MergedIslands, ValidUVsComputed);
524 Цикл — for (int32 IslandIdx = 0; IslandIdx < MergedIslands.Num(); ++IslandIdx)
526   Объявляет — double NewAreaSum = FDynamicMeshUVEditor::DetermineAreaFromUVs(*UVLayer, MergedIslands[IslandIdx]);
527   Если (OriginalUVAreas[IslandIdx] > 0 && NewAreaSum > 0)
529     Объявляет — float Scale = (float)FMath::Sqrt(OriginalUVAreas[IslandIdx] / NewAreaSum);
530     Объявляет — FVector2f Origin = RefUVPos[IslandIdx];
531     Вызывает FDynamicMeshUVEditor::TransformTriangleSelectionUVs(*UVLayer, MergedIslands[IslandIdx], [Scale, Origin](const FVector2f& UV) { return (UV - Origin) * Scale + Origin; })
538 Возвращает true
```

<a id="sym-308675"></a>

## UE::PlanarCut::MergeUVIslands::__anon6f759b6f0302::__anon6f759b6f0402

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 490 · function

```
bool UE::PlanarCut::MergeUVIslands::__anon6f759b6f0302::__anon6f759b6f0402(int32 TA, int32 TB)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — [&Mesh, &UVLayer]
491 Возвращает UVLayer->AreTrianglesConnected(TA, TB)
```

<a id="sym-308676"></a>

## UE::PlanarCut::MergeUVIslands::__anon6f759b6f0302::__anon6f759b6f0502

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 532 · function

```
UE::PlanarCut::MergeUVIslands::__anon6f759b6f0302::__anon6f759b6f0502(const FVector2f& UV)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [Scale, Origin]
533 Возвращает (UV - Origin) * Scale + Origin
```

<a id="sym-308677"></a>

## UE::PlanarCut::BoxProjectUVs

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 545 · function

```
bool UE::PlanarCut::BoxProjectUVs(int32 TargetUVLayer,FGeometryCollection & Collection,const FVector3d & BoxDimensions,ETargetFaces TargetFaces,TArrayView<int32> WhichMaterials,FVector2f OffsetUVs,bool bOverrideBoxDimensionsWithBounds,bool bCenterBoxAtPivot,bool bUniformProjectionScale)
```

AST · строки 545–614

```
557 Объявляет — TArray<int32> TransformIndices;
558 Цикл — for (int32 GeomIdx = 0; GeomIdx < Collection.TransformIndex.Num(); GeomIdx++)
560   Вызывает TransformIndices.Add(Collection.TransformIndex[GeomIdx])
562 Объявляет — TSet<int32> TargetMaterials;
563 Вызывает TargetMaterials.Append(WhichMaterials)
565 Возвращает UE::PrivateUVHelpers::ApplyDynamicMeshBasedUVProcessing( TargetUVLayer, Collection, TransformIndices, [&TargetMaterials, TargetUVLayer, &BoxDimensions, TargetFaces, &WhichMaterials, &OffsetUVs, bOverrideBoxDimensionsWithBounds, bCenterBoxAtPivot, bUniformProjectionScale] (FDynamicMesh3& Mesh, int32 TransformIndex) -> bool { TArray<int32> TargetTris; for (int TID : Mesh.TriangleIndicesItr()) { bool bIsTextureTri = IsTriActive( AugmentedDynamicMesh::GetVisibility(Mesh, TID), AugmentedDynamicMesh::GetInternal(Mesh, TID), Mesh.Attributes()->GetMaterialID()->GetValue(TID), TargetMaterials, true, TargetFaces); if (bIsTextureTri) { TargetTris.Add(TID); } } if (TargetTris.IsEmpty()) { return false; } FDynamicMeshUVEditor UVEd(&Mesh, TargetUVLayer, false); FFrame3d BoxFrame; // defaults to origin / no rotation FVector3d UseBoxDimensions = bUniformProjectionScale ? FVector3d(BoxDimensions.X) : BoxDimensions; if (!bCenterBoxAtPivot || bOverrideBoxDimensionsWithBounds) { FAxisAlignedBox3d Bounds = Mesh.GetBounds(true); if (!bCenterBoxAtPivot) { BoxFrame.Origin = Bounds.Center(); } if (bOverrideBoxDimensionsWithBounds) { UseBoxDimensions = bUniformProjectionScale ? FVector3d(Bounds.MaxDim()) : Bounds.Max - Bounds.Min; } } UVEd.SetTriangleUVsFromBoxProjection(TargetTris, [](const FVector3d& Pos) { return Pos; }, BoxFrame, UseBoxDimensions, 1); // apply offset to UV space FDynamicMeshUVOverlay* Overlap = UVEd.GetOverlay(); for (int ElemID : Overlap->ElementIndicesItr()) { Overlap->SetElement(ElemID, OffsetUVs + Overlap->GetElement(ElemID)); } return true; }, true)
```

<a id="sym-308678"></a>

## UE::PlanarCut::BoxProjectUVs::__anon6f759b6f0602

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 571 · function

```
bool UE::PlanarCut::BoxProjectUVs::__anon6f759b6f0602(FDynamicMesh3& Mesh, int32 TransformIndex)
```

Лямбда AST · строки 571–612

```
568 Захват лямбды — [&TargetMaterials, TargetUVLayer, &BoxDimensions, TargetFaces, &WhichMaterials, &OffsetUVs, bOverrideBoxDimensionsWithBounds, bCenterBoxAtPivot, bUniformProjectionScale]
572 Объявляет — TArray<int32> TargetTris;
573 Перебор — for (int TID : Mesh.TriangleIndicesItr())
575   Объявляет — bool bIsTextureTri = IsTriActive( AugmentedDynamicMesh::GetVisibility(Mesh, TID), AugmentedDynamicMesh::GetInternal(Mesh, TID), Mesh.Attributes()->GetMaterialID()->GetValue(TID), TargetMaterials, true, TargetFaces);
578   Если (bIsTextureTri)
580     Вызывает TargetTris.Add(TID)
583 Если (TargetTris.IsEmpty())
585   Возвращает false
588 Объявляет — FDynamicMeshUVEditor UVEd(&Mesh, TargetUVLayer, false);
589 Объявляет — FFrame3d BoxFrame;
590 Объявляет — FVector3d UseBoxDimensions = bUniformProjectionScale ? FVector3d(BoxDimensions.X) : BoxDimensions;
591 Если (!bCenterBoxAtPivot || bOverrideBoxDimensionsWithBounds)
593   Объявляет — FAxisAlignedBox3d Bounds = Mesh.GetBounds(true);
594   Если (!bCenterBoxAtPivot)
596     Записывает в BoxFrame.Origin значение Bounds.Center()
598   Если (bOverrideBoxDimensionsWithBounds)
600     Записывает в UseBoxDimensions значение bUniformProjectionScale ? FVector3d(Bounds.MaxDim()) : Bounds.Max - Bounds.Min
603 Вызывает UVEd.SetTriangleUVsFromBoxProjection(TargetTris, [](const FVector3d& Pos) { return Pos; }, BoxFrame, UseBoxDimensions, 1)
606 Объявляет — FDynamicMeshUVOverlay* Overlap = UVEd.GetOverlay();
607 Перебор — for (int ElemID : Overlap->ElementIndicesItr())
609   Вызывает Overlap->SetElement(ElemID, OffsetUVs + Overlap->GetElement(ElemID))
611 Возвращает true
```

<a id="sym-308679"></a>

## UE::PlanarCut::BoxProjectUVs::__anon6f759b6f0602::__anon6f759b6f0702

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 603 · function

```
UE::PlanarCut::BoxProjectUVs::__anon6f759b6f0602::__anon6f759b6f0702(const FVector3d& Pos)
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — []
603 Возвращает Pos
```

<a id="sym-308680"></a>

## UE::PlanarCut::UVLayout

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 617 · function

```
bool UE::PlanarCut::UVLayout(int32 TargetUVLayer,FGeometryCollection & Collection,int32 UVRes,float GutterSize,ETargetFaces TargetFaces,TArrayView<int32> WhichMaterials,bool bRecreateUVsForDegenerateIslands,FProgressCancel * Progress)
```

AST · строки 617–631

```
628 Объявляет — TArray<bool> FaceSelection;
629 Объявляет — int32 NumActive = SetActiveTriangles(&Collection, FaceSelection, true, TargetFaces, WhichMaterials);
630 Возвращает UVLayout(TargetUVLayer, Collection, UVRes, GutterSize, FaceSelection, bRecreateUVsForDegenerateIslands, Progress)
```

<a id="sym-308681"></a>

## UE::PlanarCut::UVLayout

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 634 · function

```
bool UE::PlanarCut::UVLayout(int32 TargetUVLayer,FGeometryCollection & Collection,int32 UVRes,float GutterSize,TArrayView<bool> FaceSelection,bool bRecreateUVsForDegenerateIslands,FProgressCancel * Progress)
```

AST · строки 634–793

```
645 Если (TargetUVLayer < 0 || TargetUVLayer >= GeometryCollectionUV::MAX_NUM_UV_CHANNELS || !Collection.FindUVLayer(TargetUVLayer))
647   Вызывает UE_LOGF(LogPlanarCut, Error, "UV Layout failed: Target UV Channel (%d) not found on collection", TargetUVLayer)
648   Возвращает false
651 Если (Collection.Indices.Num() != FaceSelection.Num())
653   Вызывает UE_LOGF(LogPlanarCut, Error, "UV Layout failed: Mismatch between collection face count (%d) and selection face count (%d)", Collection.Indices.Num(), FaceSelection.Num())
654   Возвращает false
657 Объявляет — FProgressCancel::FProgressScope InitScope = FProgressCancel::CreateScopeTo(Progress, .2f);
659 Объявляет — int32 NumActive = 0;
660 Перебор — for (const bool& bSelected : FaceSelection)
662   Обновляет NumActive операцией += с (bSelected) ? 1 : 0
664 Объявляет — FGeomMesh UVMesh(TargetUVLayer, &Collection, FaceSelection, NumActive);
666 Объявляет — TArray<TArray<int32>> UVIslands;
667 Вызывает UE::UVPacking::CreateUVIslandsFromMeshTopology<FGeomMesh>(UVMesh, UVIslands)
669 Вызывает InitScope.Done()
671 Если (Progress && Progress->Cancelled())
673   Возвращает false
676 Если (bRecreateUVsForDegenerateIslands)
678   Объявляет — FProgressCancel::FProgressScope ForDegenerateIslandsScope = FProgressCancel::CreateScopeTo(Progress, .5);
680   Объявляет — TArray<int> IslandVert;
680   Вызывает IslandVert.SetNumUninitialized(UVMesh.MaxVertexID())
682   Объявляет — const int32 NumIslands = UVIslands.Num();
683   Цикл — for (int IslandIdx = 0; IslandIdx < NumIslands; IslandIdx++)
685     Объявляет — double UVArea = 0;
686     Объявляет — FVector3d AvgNormal(0, 0, 0);
687     Объявляет — FVector3d AnyPt(0, 0, 0);
688     Перебор — for (int TID : UVIslands[IslandIdx])
690       Объявляет — FIndex3i UVInds = UVMesh.GetUVTriangle(TID);
691       Объявляет — FVector2f UVA = UVMesh.GetUV(UVInds.A), UVB = UVMesh.GetUV(UVInds.B), UVC = UVMesh.GetUV(UVInds.C);
692       Обновляет UVArea операцией += с (double)VectorUtil::Area(UVA, UVB, UVC)
693       Объявляет — FVector3d VA, VB, VC;
694       Вызывает UVMesh.GetTriVertices(TID, VA, VB, VC)
695       Объявляет — double Area;
696       Записывает в AnyPt значение VA
697       Объявляет — FVector3d Normal = VectorUtil::NormalArea(VA, VB, VC, Area);
698       Обновляет AvgNormal операцией += с Area * Normal
700     Объявляет — double AvgNormalLen = Normalize(AvgNormal);
701     Объявляет — bool bHasValidNormal = AvgNormalLen > 0;
702     Объявляет — bool bDoProjection = FMathd::Abs(UVArea) < FMathd::ZeroTolerance;
703     Если (bDoProjection)
706       Цикл — for (int VID = 0; VID < IslandVert.Num(); ++VID)
708         Записывает в IslandVert[VID] значение -1
710       Объявляет — TArray<int> InvIslandVert;
710       Вызывает InvIslandVert.Reserve(3 * UVIslands[IslandIdx].Num())
711       Объявляет — FDynamicMesh3 IslandMesh;
712       Перебор — for (int TID : UVIslands[IslandIdx])
714         Объявляет — FIndex3i Tri = UVMesh.GetUVTriangle(TID);
715         Объявляет — FIndex3i NewTri = FIndex3i::Invalid();
716         Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
718           Объявляет — int SrcVID = Tri[SubIdx];
719           Объявляет — int& VID = IslandVert[SrcVID];
720           Если (VID == -1)
722             Записывает в VID значение IslandMesh.AppendVertex(UVMesh.GetVertex(SrcVID))
723             Вызывает check(InvIslandVert.Num() == VID)
724             Вызывает InvIslandVert.Add(SrcVID)
726           Записывает в NewTri[SubIdx] значение VID
728         Вызывает IslandMesh.AppendTriangle(NewTri)
730       Объявляет — FDynamicMeshUVEditor UVEditor(&IslandMesh, 0, true);
731       Объявляет — TArray<int> Tris;
731       Вызывает Tris.Reserve(IslandMesh.TriangleCount())
732       Перебор — for (int TID : IslandMesh.TriangleIndicesItr())
734         Вызывает Tris.Add(TID)
736       Объявляет — bool bExpMapSuccess = UVEditor.SetTriangleUVsFromExpMap(Tris);
737       Если (bExpMapSuccess)
740         Объявляет — FDynamicMeshUVOverlay* UVOverlay = IslandMesh.Attributes()->PrimaryUV();
741         Перебор — for (int IslandTID : IslandMesh.TriangleIndicesItr())
743           Объявляет — FIndex3i Tri = IslandMesh.GetTriangle(IslandTID);
744           Объявляет — FIndex3i UVTri = UVOverlay->GetTriangle(IslandTID);
745           Если (!ensure(UVTri != FIndex3i::Invalid()))
748             Записывает в bExpMapSuccess значение false
749             Выходит из ближайшего цикла или switch — break;
751           Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
753             Объявляет — int VID = InvIslandVert[Tri[SubIdx]];
754             Объявляет — FVector2f UV = UVOverlay->GetElement(UVTri[SubIdx]);
755             Вызывает UVMesh.SetUV(VID, UV)
759       Если (!bExpMapSuccess && bHasValidNormal)
762         Объявляет — FFrame3d Frame(AnyPt, AvgNormal);
763         Перебор — for (int TID : UVIslands[IslandIdx])
765           Объявляет — FIndex3i Tri = UVMesh.GetUVTriangle(TID);
766           Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
768             Объявляет — int VID = Tri[SubIdx];
769             Объявляет — FVector2f UV = (FVector2f)Frame.ToPlaneUV(UVMesh.GetVertex(VID));
770             Вызывает UVMesh.SetUV(VID, UV)
778 Если (Progress && Progress->Cancelled())
780   Возвращает false
782 Объявляет — FProgressCancel::FProgressScope FinalScope = FProgressCancel::CreateScopeTo(Progress, 1);
784 Объявляет — UE::Geometry::FUVPacker Packer;
785 Записывает в Packer.bScaleIslandsByWorldSpaceTexelRatio значение true
786 Записывает в Packer.bAllowFlips значение false
791 Записывает в Packer.TextureResolution значение static_cast<int32>( UVRes / FMathf::Max(1.f, GutterSize) )
792 Возвращает Packer.StandardPack(&UVMesh, UVIslands)
```

<a id="sym-308682"></a>

## UE::PlanarCut::TextureInternalSurfaces

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 796 · function

```
bool UE::PlanarCut::TextureInternalSurfaces(int32 TargetUVLayer,FGeometryCollection & Collection,int32 GutterSize,UE::Geometry::FIndex4i BakeAttributes,const FTextureAttributeSettings & AttributeSettings,UE::Geometry::TImageBuilder<FVector4f> & TextureOut,EUseMaterials MaterialsPattern,TArrayView<int32> WhichMaterials,FProgressCancel * Progress)
```

AST · строки 796–812

```
808 Объявляет — ETargetFaces TargetFaces = MaterialsPattern == EUseMaterials::AllMaterials ? ETargetFaces::AllFaces : MaterialsPattern == EUseMaterials::OddMaterials ? ETargetFaces::InternalFaces : ETargetFaces::CustomFaces;
811 Возвращает TextureSpecifiedFaces(TargetUVLayer, Collection, GutterSize, BakeAttributes, AttributeSettings, TextureOut, TargetFaces, WhichMaterials, Progress)
```

<a id="sym-308683"></a>

## UE::PlanarCut::TextureSpecifiedFaces

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 816 · function

```
bool UE::PlanarCut::TextureSpecifiedFaces(int32 TargetUVLayer,FGeometryCollection & Collection,int32 GutterSize,FIndex4i BakeAttributes,const FTextureAttributeSettings & AttributeSettings,TImageBuilder<FVector4f> & TextureOut,ETargetFaces TargetFaces,TArrayView<int32> WhichMaterials,FProgressCancel * Progress)
```

AST · строки 816–840

```
828 Объявляет — TArray<bool> ToTextureTriangles;
829 Вызывает SetActiveTriangles(&Collection, ToTextureTriangles, true, TargetFaces, WhichMaterials)
831 Возвращает TextureSpecifiedFaces( TargetUVLayer, Collection, GutterSize, BakeAttributes, AttributeSettings, TextureOut, ToTextureTriangles, Progress)
```

<a id="sym-308684"></a>

## UE::PlanarCut::TextureSpecifiedFaces

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 842 · function

```
bool UE::PlanarCut::TextureSpecifiedFaces(int32 TargetUVLayer,FGeometryCollection & Collection,int32 GutterSize,FIndex4i BakeAttributes,const FTextureAttributeSettings & AttributeSettings,TImageBuilder<FVector4f> & TextureOut,TArrayView<bool> ToTextureTriangles,FProgressCancel * Progress)
```

AST · строки 842–1194

```
853 Объявляет — int32 NumTextureTris = 0;
854 Перебор — for (const bool& bSelected : ToTextureTriangles)
856   Обновляет NumTextureTris операцией += с (bSelected) ? 1 : 0
859 Объявляет — FGeomFlatUVMesh UVMesh(TargetUVLayer, &Collection, ToTextureTriangles, NumTextureTris);
861 Объявляет — FImageOccupancyMap OccupancyMap;
862 Записывает в OccupancyMap.GutterSize значение GutterSize
863 Вызывает OccupancyMap.Initialize(TextureOut.GetDimensions())
864 Вызывает OccupancyMap.ComputeFromUVSpaceMesh(UVMesh, [](int32 TriangleID) { return TriangleID; })
866 Объявляет — FGeomMesh ToTextureMesh(TargetUVLayer, &Collection, ToTextureTriangles, NumTextureTris);
869 Объявляет — TArray<bool> OutsideTriangles;
870 Объявляет — int32 NumOutsideTris = SetActiveTriangles(&Collection, OutsideTriangles, true, ETargetFaces::ExternalFaces, {});
871 Объявляет — FGeomMesh OutsideMesh(ToTextureMesh, OutsideTriangles, NumOutsideTris);
872 Объявляет — TMeshAABBTree3<FGeomMesh> OutsideSpatial(&OutsideMesh);
874 Объявляет — int DistanceToExternalIdx = BakeAttributes.IndexOf((int)EBakeAttributes::DistanceToExternal);
875 Объявляет — int AmbientIdx = BakeAttributes.IndexOf((int)EBakeAttributes::AmbientOcclusion);
876 Объявляет — int CurvatureIdx = BakeAttributes.IndexOf((int)EBakeAttributes::Curvature);
877 Объявляет — int NormalXIdx = BakeAttributes.IndexOf((int)EBakeAttributes::NormalX);
878 Объявляет — int NormalYIdx = BakeAttributes.IndexOf((int)EBakeAttributes::NormalY);
879 Объявляет — int NormalZIdx = BakeAttributes.IndexOf((int)EBakeAttributes::NormalZ);
881 Объявляет — FAxisAlignedBox3d Box = OutsideSpatial.GetBoundingBox();
882 Объявляет — int PosXIdx = Box.Width() > 0 ? BakeAttributes.IndexOf((int)EBakeAttributes::PositionX) : -1;
883 Объявляет — int PosYIdx = Box.Height() > 0 ? BakeAttributes.IndexOf((int)EBakeAttributes::PositionY) : -1;
884 Объявляет — int PosZIdx = Box.Depth() > 0 ? BakeAttributes.IndexOf((int)EBakeAttributes::PositionZ) : -1;
886 Объявляет — bool bNeedsDynamicMeshes = AmbientIdx > -1 || CurvatureIdx > -1;
888 Объявляет — TArray<int32> TransformIndices;
889 Если (bNeedsDynamicMeshes)
891   Цикл — for (int32 GeomIdx = 0; GeomIdx < Collection.TransformIndex.Num(); GeomIdx++)
893     Объявляет — int32 TransformIdx = Collection.TransformIndex[GeomIdx];
894     Если (Collection.IsVisible(TransformIdx))
896       Вызывает TransformIndices.Add(TransformIdx)
901 Объявляет — const float AmbientWorkPer = 1, CurvatureWorkPer = 10;
902 Объявляет — const int32 NumMeshes = TransformIndices.Num();
903 Объявляет — const float AmountOfWork = float(AmbientIdx > -1) * AmbientWorkPer * NumMeshes + float(CurvatureIdx > -1) * CurvatureWorkPer * NumMeshes;
906 Объявляет — const float WorkIncr = AmountOfWork > 0 ? 0.9f / AmountOfWork : 0.f;
908 Объявляет — FDynamicMeshCollection CollectionMeshes;
909 Записывает в CollectionMeshes.bGenerateMeshToCollectionFaceMapping значение true
910 Вызывает CollectionMeshes.Init(&Collection, TransformIndices, FTransform::Identity, false)
911 Если (bNeedsDynamicMeshes)
914   Цикл — for (int MeshIdx = 0; MeshIdx < CollectionMeshes.Meshes.Num(); MeshIdx++)
916     Объявляет — FDynamicMeshCollection::FMeshData& MeshData = CollectionMeshes.Meshes[MeshIdx];
917     Объявляет — int32 TransformIdx = MeshData.TransformIndex;
918     Объявляет — FDynamicMesh3& Mesh = MeshData.AugMesh;
919     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(Mesh.Attributes()->PrimaryNormals(), true)
920     Вызывает AugmentedDynamicMesh::InitializeOverlayToPerVertexUVs(Mesh, 1, TargetUVLayer)
921     Объявляет — FDynamicMeshUVOverlay* UV = Mesh.Attributes()->PrimaryUV();
922     Перебор — for (int TID : Mesh.TriangleIndicesItr())
924       Объявляет — const int32 CollectionFaceIndex = MeshData.GetCollectionFaceFromMeshFace(TID);
925       Если (ensure(CollectionFaceIndex != INDEX_NONE && ToTextureTriangles.IsValidIndex(CollectionFaceIndex)))
927         Если (ToTextureTriangles[CollectionFaceIndex] == false)
929           Вызывает UV->UnsetTriangle(TID)
936 Если (Progress && Progress->Cancelled())
938   Возвращает false
944 Объявляет — const int32 PartialBakeGutterSize = 1;
946 Объявляет — TArray64<float> CurvatureValues;
947 Если (CurvatureIdx > -1)
949   Объявляет — int UseVoxRes = FMath::Max(8, AttributeSettings.Curvature_VoxelRes);
950   Объявляет — FImageDimensions Dimensions = TextureOut.GetDimensions();
951   Объявляет — int64 TexelsNum = Dimensions.Num();
952   Вызывает CurvatureValues.SetNumZeroed(TexelsNum)
953   Цикл — for (int MeshIdx = 0; MeshIdx < CollectionMeshes.Meshes.Num(); MeshIdx++)
955     Если (Progress && Progress->Cancelled())
957       Возвращает false
959     Объявляет — FProgressCancel::FProgressScope CurvatureScope(Progress, CurvatureWorkPer * WorkIncr);
961     Объявляет — int32 TransformIdx = CollectionMeshes.Meshes[MeshIdx].TransformIndex;
962     Объявляет — FDynamicMesh3& Mesh = CollectionMeshes.Meshes[MeshIdx].AugMesh;
964     Объявляет — FDynamicMeshAABBTree3 Spatial(&Mesh);
965     Объявляет — TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial);
966     Объявляет — double ExtendBounds = Spatial.GetBoundingBox().MaxDim() * .01;
968     Объявляет — TImplicitSolidify<FDynamicMesh3> Solidify(&Mesh, &Spatial, &FastWinding);
969     Вызывает Solidify.SetCellSizeAndExtendBounds(Spatial.GetBoundingBox(), ExtendBounds, UseVoxRes)
970     Записывает в Solidify.WindingThreshold значение AttributeSettings.Curvature_Winding
971     Записывает в Solidify.SurfaceSearchSteps значение 3
972     Записывает в Solidify.bSolidAtBoundaries значение true
973     Записывает в Solidify.ExtendBounds значение ExtendBounds
975     Объявляет — FDynamicMesh3 SolidMesh(&Solidify.Generate());
978     Объявляет — double SmoothAlpha = AttributeSettings.Curvature_SmoothingPerStep;
979     Объявляет — TArray<FVector3d> PositionBuffer;
980     Вызывает PositionBuffer.SetNumUninitialized(SolidMesh.MaxVertexID())
981     Перебор — for (int VID : SolidMesh.VertexIndicesItr())
983       Записывает в PositionBuffer[VID] значение SolidMesh.GetVertex(VID)
985     Вызывает UE::MeshDeformation::ComputeSmoothing_Forward(true, false, SolidMesh, [SmoothAlpha](int VID, bool bIsBoundary) { return SmoothAlpha; }, AttributeSettings.Curvature_SmoothingSteps, PositionBuffer)
987     Перебор — for (int VID : SolidMesh.VertexIndicesItr())
989       Вызывает SolidMesh.SetVertex(VID, PositionBuffer[VID])
992     Объявляет — FDynamicMeshAABBTree3 SolidSpatial(&SolidMesh);
994     Объявляет — FMeshImageBakingCache BakeCache;
995     Вызывает BakeCache.SetGutterSize(PartialBakeGutterSize)
996     Вызывает BakeCache.SetDetailMesh(&SolidMesh, &SolidSpatial)
997     Вызывает BakeCache.SetBakeTargetMesh(&Mesh)
998     Вызывает BakeCache.SetDimensions(Dimensions)
999     Вызывает BakeCache.SetUVLayer(0)
1001     Объявляет — double Thickness = AttributeSettings.Curvature_ThicknessFactor * Spatial.GetBoundingBox().MaxDim() / (float)UseVoxRes;
1002     Вызывает BakeCache.SetThickness(Thickness)
1003     Вызывает BakeCache.ValidateCache()
1005     Объявляет — FMeshCurvatureMapBaker CurvatureBaker;
1006     Записывает в CurvatureBaker.bOverrideCurvatureRange значение true
1007     Записывает в CurvatureBaker.OverrideRangeMax значение AttributeSettings.Curvature_MaxValue
1008     Записывает в CurvatureBaker.UseColorMode значение FMeshCurvatureMapBaker::EColorMode::BlackGrayWhite
1009     Вызывает CurvatureBaker.SetCache(&BakeCache)
1011     Записывает в CurvatureBaker.BlurRadius значение AttributeSettings.bCurvature_Blur ? AttributeSettings.Curvature_BlurRadius : 0.0
1013     Вызывает CurvatureBaker.Bake()
1015     Объявляет — const TUniquePtr<TImageBuilder<FVector3f>>& Result = CurvatureBaker.GetResult();
1017     Цикл — for (int64 LinearIdx = 0; LinearIdx < TexelsNum; LinearIdx++)
1019       Объявляет — float& CurvatureOut = CurvatureValues[LinearIdx];
1020       Записывает в CurvatureOut значение FMathf::Max(CurvatureOut, Result->GetPixel(LinearIdx).X)
1025 Объявляет — TArray64<float> AmbientValues;
1026 Если (AmbientIdx > -1)
1028   Объявляет — FImageDimensions Dimensions = TextureOut.GetDimensions();
1029   Объявляет — int64 TexelsNum = Dimensions.Num();
1030   Вызывает AmbientValues.Init(1.0f, TexelsNum)
1031   Цикл — for (int MeshIdx = 0; MeshIdx < CollectionMeshes.Meshes.Num(); MeshIdx++)
1033     Если (Progress && Progress->Cancelled())
1035       Возвращает false
1037     Объявляет — FProgressCancel::FProgressScope CurvatureScope(Progress, AmbientWorkPer * WorkIncr);
1039     Объявляет — int32 TransformIdx = CollectionMeshes.Meshes[MeshIdx].TransformIndex;
1040     Объявляет — FDynamicMesh3& Mesh = CollectionMeshes.Meshes[MeshIdx].AugMesh;
1042     Объявляет — FDynamicMeshAABBTree3 Spatial(&Mesh);
1044     Объявляет — FMeshImageBakingCache BakeCache;
1045     Вызывает BakeCache.SetGutterSize(PartialBakeGutterSize)
1046     Вызывает BakeCache.SetDetailMesh(&Mesh, &Spatial)
1047     Вызывает BakeCache.SetBakeTargetMesh(&Mesh)
1048     Вызывает BakeCache.SetDimensions(Dimensions)
1049     Вызывает BakeCache.SetUVLayer(0)
1050     Вызывает BakeCache.SetCorrespondenceStrategy(FMeshImageBakingCache::ECorrespondenceStrategy::Identity)
1052     Вызывает BakeCache.SetThickness(KINDA_SMALL_NUMBER)
1053     Вызывает BakeCache.ValidateCache()
1055     Объявляет — FMeshOcclusionMapBaker OcclusionBaker;
1056     Вызывает OcclusionBaker.SetCache(&BakeCache)
1058     Записывает в OcclusionBaker.OcclusionType значение EOcclusionMapType::AmbientOcclusion
1059     Записывает в OcclusionBaker.NumOcclusionRays значение AttributeSettings.AO_Rays
1060     Записывает в OcclusionBaker.MaxDistance значение AttributeSettings.AO_MaxDistance == 0 ? TNumericLimits<double>::Max() : AttributeSettings.AO_MaxDistance
1061     Записывает в OcclusionBaker.BiasAngleDeg значение AttributeSettings.AO_BiasAngleDeg
1062     Записывает в OcclusionBaker.BlurRadius значение AttributeSettings.bAO_Blur ? AttributeSettings.AO_BlurRadius : 0.0
1064     Вызывает OcclusionBaker.Bake()
1066     Объявляет — const TUniquePtr<TImageBuilder<FVector3f>>& Result = OcclusionBaker.GetResult(FMeshOcclusionMapBaker::EResult::AmbientOcclusion);
1068     Цикл — for (int64 LinearIdx = 0; LinearIdx < TexelsNum; LinearIdx++)
1070       Объявляет — float& AmbientOut = AmbientValues[LinearIdx];
1071       Записывает в AmbientOut значение FMathf::Min(AmbientOut, Result->GetPixel(LinearIdx).X)
1076 Если (Progress && Progress->Cancelled())
1078   Возвращает false
1080 Объявляет — FProgressCancel::FProgressScope EndBake = FProgressCancel::CreateScopeTo(Progress, 1);
1082 Вызывает ParallelFor(OccupancyMap.Dimensions.GetHeight(), [&AttributeSettings, &TextureOut, &UVMesh, &OccupancyMap, &ToTextureMesh, &OutsideSpatial, &DistanceToExternalIdx, &AmbientIdx, &NormalXIdx, &NormalYIdx, &NormalZIdx, &PosXIdx, &PosYIdx, &PosZIdx](int32 Y) { for (int32 X = 0; X < OccupancyMap.Dimensions.GetWidth(); X++) { int64 LinearCoord = OccupancyMap.Dimensions.GetIndex(X, Y); if (OccupancyMap.IsInterior(LinearCoord)) { FVector4f OutColor = FVector4f::One(); int32 TID = OccupancyMap.TexelQueryTriangle[LinearCoord]; FVector2f UV = OccupancyMap.TexelQueryUV[LinearCoord]; // Note this is the slowest way to get barycentric coordinates out of a point and a 2D triangle, // ... but it's the one we currently have that's robust to (and gives good answers on) degenerate triangles FDistPoint3Triangle3d DistQuery = TMeshQueries<FGeomFlatUVMesh>::TriangleDistance(UVMesh, TID, FVector3d(UV.X, UV.Y, 0)); FVector3d Bary = DistQuery.TriangleBaryCoords; FVector3f Normal(0, 0, 1); bool bNeedsNormal = NormalXIdx > -1 || NormalYIdx > -1 || NormalZIdx > -1 || AmbientIdx > -1; if (bNeedsNormal) { Normal = ToTextureMesh.GetInterpolatedNormal(TID, Bary); } if (DistanceToExternalIdx > -1 || PosXIdx > -1 || PosYIdx > -1 || PosZIdx > -1) { FTriangle3d Tri; ToTextureMesh.GetTriVertices(TID, Tri.V[0], Tri.V[1], Tri.V[2]); FVector3d InsidePoint = Tri.BarycentricPoint(Bary); if (DistanceToExternalIdx > -1) { double DistanceSq; OutsideSpatial.FindNearestTriangle(InsidePoint, DistanceSq, AttributeSettings.ToExternal_MaxDistance); float PercentDistance = FMathf::Min(1.0f, static_cast<float>(FMathd::Sqrt(DistanceSq) / AttributeSettings.ToExternal_MaxDistance)); checkSlow(FMath::IsFinite(PercentDistance)); OutColor[DistanceToExternalIdx] = PercentDistance; } auto SetSpatial = [&OutsideSpatial, &InsidePoint, &OutColor](int TargetIdx, int Dim) { if (TargetIdx > -1) { double Min = OutsideSpatial.GetBoundingBox().Min[Dim], Max = OutsideSpatial.GetBoundingBox().Max[Dim]; checkSlow(Min != Max); float PercentAlong = static_cast<float>( (InsidePoint[Dim] - Min) / (Max - Min) ); OutColor[TargetIdx] = PercentAlong; } }; SetSpatial(PosXIdx, 0); SetSpatial(PosYIdx, 1); SetSpatial(PosZIdx, 2); } auto SetNormal = [&Normal, &OutColor](int TargetIdx, int Dim) { if (TargetIdx > -1) { float NormalVal = Normal[Dim]; { NormalVal = (1 + NormalVal) * .5f; // compress from [-1,1] to [0,1] range } OutColor[TargetIdx] = NormalVal; } }; SetNormal(NormalXIdx, 0); SetNormal(NormalYIdx, 1); SetNormal(NormalZIdx, 2); TextureOut.SetPixel(LinearCoord, OutColor); } } })
1154 Если (Progress && Progress->Cancelled())
1156   Возвращает false
1159 Объявляет — auto CopyValuesToChannel = [&TextureOut, &OccupancyMap](int ChannelIdx, TArray64<float>& Values) { if (ChannelIdx > -1) { int64 TexelsNum = OccupancyMap.Dimensions.Num(); for (int64 LinearIdx = 0; LinearIdx < TexelsNum; LinearIdx++) { FVector4f Pixel = TextureOut.GetPixel(LinearIdx); Pixel[ChannelIdx] = Values[LinearIdx]; TextureOut.SetPixel(LinearIdx, Pixel); } } };
1173 Вызывает CopyValuesToChannel(AmbientIdx, AmbientValues)
1174 Вызывает CopyValuesToChannel(CurvatureIdx, CurvatureValues)
1176 Если (AttributeSettings.ClearGutterChannel > -1 && AttributeSettings.ClearGutterChannel < 4)
1178   Перебор — for (TTuple<int64, int64>& GutterToInside : OccupancyMap.GutterTexels)
1180     Объявляет — FVector4f Pixel = TextureOut.GetPixel(GutterToInside.Value);
1181     Записывает в Pixel[AttributeSettings.ClearGutterChannel] значение 0.0f
1182     Вызывает TextureOut.SetPixel(GutterToInside.Key, Pixel)
1185 Иначе
1187   Перебор — for (TTuple<int64, int64>& GutterToInside : OccupancyMap.GutterTexels)
1189     Вызывает TextureOut.CopyPixel(GutterToInside.Value, GutterToInside.Key)
1193 Возвращает true
```

<a id="sym-308685"></a>

## UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0802

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 864 · function

```
UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0802(int32 TriangleID)
```

Лямбда AST · строки 864–864

```
864 Захват лямбды — []
864 Возвращает TriangleID
```

<a id="sym-308686"></a>

## UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0902

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 985 · function

```
UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0902(int VID, bool bIsBoundary)
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — [SmoothAlpha]
985 Возвращает SmoothAlpha
```

<a id="sym-308687"></a>

## UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0a02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 1085 · function

```
UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0a02(int32 Y)
```

Лямбда AST · строки 1085–1152

```
1083 Захват лямбды — [&AttributeSettings, &TextureOut, &UVMesh, &OccupancyMap, &ToTextureMesh, &OutsideSpatial, &DistanceToExternalIdx, &AmbientIdx, &NormalXIdx, &NormalYIdx, &NormalZIdx, &PosXIdx, &PosYIdx, &PosZIdx]
1086 Цикл — for (int32 X = 0; X < OccupancyMap.Dimensions.GetWidth(); X++)
1088   Объявляет — int64 LinearCoord = OccupancyMap.Dimensions.GetIndex(X, Y);
1089   Если (OccupancyMap.IsInterior(LinearCoord))
1091     Объявляет — FVector4f OutColor = FVector4f::One();
1093     Объявляет — int32 TID = OccupancyMap.TexelQueryTriangle[LinearCoord];
1094     Объявляет — FVector2f UV = OccupancyMap.TexelQueryUV[LinearCoord];
1097     Объявляет — FDistPoint3Triangle3d DistQuery = TMeshQueries<FGeomFlatUVMesh>::TriangleDistance(UVMesh, TID, FVector3d(UV.X, UV.Y, 0));
1098     Объявляет — FVector3d Bary = DistQuery.TriangleBaryCoords;
1099     Объявляет — FVector3f Normal(0, 0, 1);
1100     Объявляет — bool bNeedsNormal = NormalXIdx > -1 || NormalYIdx > -1 || NormalZIdx > -1 || AmbientIdx > -1;
1101     Если (bNeedsNormal)
1103       Записывает в Normal значение ToTextureMesh.GetInterpolatedNormal(TID, Bary)
1106     Если (DistanceToExternalIdx > -1 || PosXIdx > -1 || PosYIdx > -1 || PosZIdx > -1)
1108       Объявляет — FTriangle3d Tri;
1109       Вызывает ToTextureMesh.GetTriVertices(TID, Tri.V[0], Tri.V[1], Tri.V[2])
1110       Объявляет — FVector3d InsidePoint = Tri.BarycentricPoint(Bary);
1112       Если (DistanceToExternalIdx > -1)
1114         Объявляет — double DistanceSq;
1115         Вызывает OutsideSpatial.FindNearestTriangle(InsidePoint, DistanceSq, AttributeSettings.ToExternal_MaxDistance)
1116         Объявляет — float PercentDistance = FMathf::Min(1.0f, static_cast<float>(FMathd::Sqrt(DistanceSq) / AttributeSettings.ToExternal_MaxDistance));
1117         Вызывает checkSlow(FMath::IsFinite(PercentDistance))
1118         Записывает в OutColor[DistanceToExternalIdx] значение PercentDistance
1120       Объявляет — auto SetSpatial = [&OutsideSpatial, &InsidePoint, &OutColor](int TargetIdx, int Dim) { if (TargetIdx > -1) { double Min = OutsideSpatial.GetBoundingBox().Min[Dim], Max = OutsideSpatial.GetBoundingBox().Max[Dim]; checkSlow(Min != Max); float PercentAlong = static_cast<float>( (InsidePoint[Dim] - Min) / (Max - Min) ); OutColor[TargetIdx] = PercentAlong; } };
1130       Вызывает SetSpatial(PosXIdx, 0)
1131       Вызывает SetSpatial(PosYIdx, 1)
1132       Вызывает SetSpatial(PosZIdx, 2)
1134     Объявляет — auto SetNormal = [&Normal, &OutColor](int TargetIdx, int Dim) { if (TargetIdx > -1) { float NormalVal = Normal[Dim]; { NormalVal = (1 + NormalVal) * .5f; // compress from [-1,1] to [0,1] range } OutColor[TargetIdx] = NormalVal; } };
1145     Вызывает SetNormal(NormalXIdx, 0)
1146     Вызывает SetNormal(NormalYIdx, 1)
1147     Вызывает SetNormal(NormalZIdx, 2)
1149     Вызывает TextureOut.SetPixel(LinearCoord, OutColor)
```

<a id="sym-308688"></a>

## UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0a02::__anon6f759b6f0b02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 1121 · function

```
UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0a02::__anon6f759b6f0b02(int TargetIdx, int Dim)
```

Лямбда AST · строки 1121–1129

```
1120 Захват лямбды — [&OutsideSpatial, &InsidePoint, &OutColor]
1122 Если (TargetIdx > -1)
1124   Объявляет — double Min = OutsideSpatial.GetBoundingBox().Min[Dim], Max = OutsideSpatial.GetBoundingBox().Max[Dim];
1125   Вызывает checkSlow(Min != Max)
1126   Объявляет — float PercentAlong = static_cast<float>( (InsidePoint[Dim] - Min) / (Max - Min) );
1127   Записывает в OutColor[TargetIdx] значение PercentAlong
```

<a id="sym-308689"></a>

## UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0a02::__anon6f759b6f0c02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 1135 · function

```
UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0a02::__anon6f759b6f0c02(int TargetIdx, int Dim)
```

Лямбда AST · строки 1135–1144

```
1134 Захват лямбды — [&Normal, &OutColor]
1136 Если (TargetIdx > -1)
1138   Объявляет — float NormalVal = Normal[Dim];
1140   Записывает в NormalVal значение (1 + NormalVal) * .5f
1142   Записывает в OutColor[TargetIdx] значение NormalVal
```

<a id="sym-308690"></a>

## UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0d02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/FractureAutoUV.cpp, строка 1160 · function

```
UE::PlanarCut::TextureSpecifiedFaces::__anon6f759b6f0d02(int ChannelIdx, TArray64<float>& Values)
```

Лямбда AST · строки 1160–1171

```
1159 Захват лямбды — [&TextureOut, &OccupancyMap]
1161 Если (ChannelIdx > -1)
1163   Объявляет — int64 TexelsNum = OccupancyMap.Dimensions.Num();
1164   Цикл — for (int64 LinearIdx = 0; LinearIdx < TexelsNum; LinearIdx++)
1166     Объявляет — FVector4f Pixel = TextureOut.GetPixel(LinearIdx);
1167     Записывает в Pixel[ChannelIdx] значение Values[LinearIdx]
1168     Вызывает TextureOut.SetPixel(LinearIdx, Pixel)
```

<a id="sym-308691"></a>

## UE::PlanarCut::AugmentedDynamicMesh::EnableUVChannels

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 94 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::EnableUVChannels(FDynamicMesh3 & Mesh,int32 NumUVChannels,bool bResetExisting=false,bool bDisablePrevious=true)
```

AST · строки 94–116

```
96 Вызывает Mesh.EnableAttributes()
97 Если (!ensure(NumUVChannels <= MAX_NUM_UV_CHANNELS))
99   Записывает в NumUVChannels значение MAX_NUM_UV_CHANNELS
101 Цикл — for (int32 UVIdx = 0; UVIdx < NumUVChannels; UVIdx++)
103   Если (!bResetExisting && Mesh.Attributes()->HasAttachedAttribute(UVChannelNames[UVIdx]))
105     Переходит к следующей итерации — continue;
107   Вызывает Mesh.Attributes()->AttachAttribute(UVChannelNames[UVIdx], new TDynamicMeshVertexAttribute<float, 2>(&Mesh))
109 Если (bDisablePrevious)
111   Цикл — for (int32 UVIdx = NumUVChannels; UVIdx < MAX_NUM_UV_CHANNELS; UVIdx++)
113     Вызывает Mesh.Attributes()->RemoveAttribute(UVChannelNames[UVIdx])
```

<a id="sym-308692"></a>

## UE::PlanarCut::AugmentedDynamicMesh::NumEnabledUVChannels

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 118 · function

```
int32 UE::PlanarCut::AugmentedDynamicMesh::NumEnabledUVChannels(FDynamicMesh3 & Mesh)
```

AST · строки 118–132

```
120 Если (!Mesh.Attributes())
122   Возвращает 0
124 Цикл — for (int32 UVIdx = 0; UVIdx < MAX_NUM_UV_CHANNELS; UVIdx++)
126   Если (!Mesh.Attributes()->HasAttachedAttribute(UVChannelNames[UVIdx]))
128     Возвращает UVIdx
131 Возвращает MAX_NUM_UV_CHANNELS
```

<a id="sym-308693"></a>

## UE::PlanarCut::AugmentedDynamicMesh::Augment

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 134 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::Augment(FDynamicMesh3 & Mesh,int32 NumUVChannels)
```

AST · строки 134–150

```
136 Вызывает Mesh.EnableVertexNormals(FVector3f::UnitZ())
137 Вызывает Mesh.EnableAttributes()
138 Вызывает Mesh.Attributes()->EnableMaterialID()
139 Вызывает Mesh.Attributes()->AttachAttribute(ColorAttribName, new TDynamicMeshVertexAttribute<float, 4>(&Mesh))
140 Вызывает Mesh.Attributes()->AttachAttribute(TangentUAttribName, new TDynamicMeshVertexAttribute<float, 3>(&Mesh))
141 Вызывает Mesh.Attributes()->AttachAttribute(TangentVAttribName, new TDynamicMeshVertexAttribute<float, 3>(&Mesh))
142 Объявляет — TDynamicMeshScalarTriangleAttribute<bool>* VisAttrib = new TDynamicMeshScalarTriangleAttribute<bool>(&Mesh);
143 Вызывает VisAttrib->Initialize(true)
144 Вызывает Mesh.Attributes()->AttachAttribute(VisibleAttribName, VisAttrib)
145 Объявляет — TDynamicMeshScalarTriangleAttribute<bool>* InternalAttrib = new TDynamicMeshScalarTriangleAttribute<bool>(&Mesh);
146 Вызывает InternalAttrib->Initialize(true)
147 Вызывает Mesh.Attributes()->AttachAttribute(InternalAttribName, InternalAttrib)
149 Вызывает EnableUVChannels(Mesh, NumUVChannels)
```

<a id="sym-308694"></a>

## UE::PlanarCut::AugmentedDynamicMesh::AddVertexColorAttribute

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 152 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::AddVertexColorAttribute(FDynamicMesh3 & Mesh)
```

AST · строки 152–155

```
154 Вызывает Mesh.Attributes()->AttachAttribute(ColorAttribName, new TDynamicMeshVertexAttribute<float, 4>(&Mesh))
```

<a id="sym-308695"></a>

## UE::PlanarCut::AugmentedDynamicMesh::IsAugmented

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 157 · function

```
bool UE::PlanarCut::AugmentedDynamicMesh::IsAugmented(const FDynamicMesh3 & Mesh)
```

AST · строки 157–166

```
159 Возвращает Mesh.HasAttributes() && Mesh.Attributes()->HasAttachedAttribute(ColorAttribName) && Mesh.Attributes()->HasAttachedAttribute(TangentUAttribName) && Mesh.Attributes()->HasAttachedAttribute(TangentVAttribName) && Mesh.Attributes()->HasAttachedAttribute(VisibleAttribName) && Mesh.Attributes()->HasMaterialID() && Mesh.HasVertexNormals()
```

<a id="sym-308696"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetDefaultAttributes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 168 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SetDefaultAttributes(FDynamicMesh3 & Mesh,bool bGlobalVisibility)
```

AST · строки 168–194

```
170 Вызывает checkSlow(IsAugmented(Mesh))
171 Объявляет — TDynamicMeshVertexAttribute<float, 4>* Colors = static_cast<TDynamicMeshVertexAttribute<float, 4>*>(Mesh.Attributes()->GetAttachedAttribute(ColorAttribName));
173 Объявляет — TDynamicMeshVertexAttribute<float, 3>* Us = static_cast<TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentUAttribName));
175 Объявляет — TDynamicMeshVertexAttribute<float, 3>* Vs = static_cast<TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentVAttribName));
178 Перебор — for (int VID : Mesh.VertexIndicesItr())
180   Объявляет — FVector3f N = Mesh.GetVertexNormal(VID);
181   Объявляет — FVector3f U, V;
182   Вызывает VectorUtil::MakePerpVectors(N, U, V)
183   Вызывает Us->SetValue(VID, U)
184   Вызывает Vs->SetValue(VID, V)
185   Вызывает Colors->SetValue(VID, UnsetVertexColor)
188 Объявляет — TDynamicMeshScalarTriangleAttribute<bool>* Visible = static_cast<TDynamicMeshScalarTriangleAttribute<bool>*>(Mesh.Attributes()->GetAttachedAttribute(VisibleAttribName));
190 Перебор — for (int TID : Mesh.TriangleIndicesItr())
192   Вызывает Visible->SetNewValue(TID, bGlobalVisibility)
```

<a id="sym-308697"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetVisibility

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 196 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SetVisibility(FDynamicMesh3 & Mesh,int TID,bool bIsVisible)
```

AST · строки 196–202

```
198 Вызывает checkSlow(IsAugmented(Mesh))
199 Объявляет — TDynamicMeshScalarTriangleAttribute<bool>* Visible = static_cast<TDynamicMeshScalarTriangleAttribute<bool>*>(Mesh.Attributes()->GetAttachedAttribute(VisibleAttribName));
201 Вызывает Visible->SetValue(TID, bIsVisible)
```

<a id="sym-308698"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetVisibility

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 204 · function

```
bool UE::PlanarCut::AugmentedDynamicMesh::GetVisibility(const FDynamicMesh3 & Mesh,int TID)
```

AST · строки 204–210

```
206 Вызывает checkSlow(IsAugmented(Mesh))
207 Объявляет — const TDynamicMeshScalarTriangleAttribute<bool>* Visible = static_cast<const TDynamicMeshScalarTriangleAttribute<bool>*>(Mesh.Attributes()->GetAttachedAttribute(VisibleAttribName));
209 Возвращает Visible->GetValue(TID)
```

<a id="sym-308699"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetInternal

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 212 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SetInternal(FDynamicMesh3 & Mesh,int TID,bool bIsInternal)
```

AST · строки 212–218

```
214 Вызывает checkSlow(IsAugmented(Mesh))
215 Объявляет — TDynamicMeshScalarTriangleAttribute<bool>* Internal = static_cast<TDynamicMeshScalarTriangleAttribute<bool>*>(Mesh.Attributes()->GetAttachedAttribute(InternalAttribName));
217 Вызывает Internal->SetValue(TID, bIsInternal)
```

<a id="sym-308700"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetInternal

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 220 · function

```
bool UE::PlanarCut::AugmentedDynamicMesh::GetInternal(const FDynamicMesh3 & Mesh,int TID)
```

AST · строки 220–226

```
222 Вызывает checkSlow(IsAugmented(Mesh))
223 Объявляет — const TDynamicMeshScalarTriangleAttribute<bool>* Internal = static_cast<const TDynamicMeshScalarTriangleAttribute<bool>*>(Mesh.Attributes()->GetAttachedAttribute(InternalAttribName));
225 Возвращает Internal->GetValue(TID)
```

<a id="sym-308701"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetUV

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 228 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SetUV(FDynamicMesh3 & Mesh,int VID,FVector2f UV,int UVLayer)
```

AST · строки 228–240

```
230 Если (!ensure(UVLayer < MAX_NUM_UV_CHANNELS))
232   Завершает вызов без значения
234 Объявляет — TDynamicMeshVertexAttribute<float, 2>* UVs = static_cast<TDynamicMeshVertexAttribute<float, 2>*>(Mesh.Attributes()->GetAttachedAttribute(UVChannelNames[UVLayer]));
236 Если (ensure(UVs))
238   Вызывает UVs->SetValue(VID, UV)
```

<a id="sym-308702"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetAllUV

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 242 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SetAllUV(FDynamicMesh3 & Mesh,int VID,FVector2f UV,int NumUVLayers)
```

AST · строки 242–257

```
244 Если (!ensure(NumUVLayers <= MAX_NUM_UV_CHANNELS))
246   Записывает в NumUVLayers значение MAX_NUM_UV_CHANNELS
248 Цикл — for (int32 Layer = 0; Layer < NumUVLayers; Layer++)
250   Объявляет — TDynamicMeshVertexAttribute<float, 2>* UVs = static_cast<TDynamicMeshVertexAttribute<float, 2>*>(Mesh.Attributes()->GetAttachedAttribute(UVChannelNames[Layer]));
252   Если (ensure(UVs))
254     Вызывает UVs->SetValue(VID, UV)
```

<a id="sym-308703"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetUV

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 259 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::GetUV(const FDynamicMesh3 & Mesh,int VID,FVector2f & UV,int UVLayer)
```

AST · строки 259–272

```
261 Если (!ensure(UVLayer < MAX_NUM_UV_CHANNELS))
263   Записывает в UV значение FVector2f::Zero()
264   Завершает вызов без значения
266 Объявляет — const TDynamicMeshVertexAttribute<float, 2>* UVs = static_cast<const TDynamicMeshVertexAttribute<float, 2>*>(Mesh.Attributes()->GetAttachedAttribute(UVChannelNames[UVLayer]));
268 Если (ensure(UVs))
270   Вызывает UVs->GetValue(VID, UV)
```

<a id="sym-308704"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetTangent

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 274 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SetTangent(FDynamicMesh3 & Mesh,int VID,FVector3f Normal,FVector3f TangentU,FVector3f TangentV)
```

AST · строки 274–283

```
276 Вызывает checkSlow(IsAugmented(Mesh))
277 Объявляет — TDynamicMeshVertexAttribute<float, 3>* Us = static_cast<TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentUAttribName));
279 Объявляет — TDynamicMeshVertexAttribute<float, 3>* Vs = static_cast<TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentVAttribName));
281 Вызывает Us->SetValue(VID, TangentU)
282 Вызывает Vs->SetValue(VID, TangentV)
```

<a id="sym-308705"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetTangent

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 285 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::GetTangent(const FDynamicMesh3 & Mesh,int VID,FVector3f & U,FVector3f & V)
```

AST · строки 285–295

```
287 Вызывает checkSlow(IsAugmented(Mesh))
288 Объявляет — const TDynamicMeshVertexAttribute<float, 3>* Us = static_cast<const TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentUAttribName));
290 Объявляет — const TDynamicMeshVertexAttribute<float, 3>* Vs = static_cast<const TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentVAttribName));
292 Объявляет — FVector3f Normal = Mesh.GetVertexNormal(VID);
293 Вызывает Us->GetValue(VID, U)
294 Вызывает Vs->GetValue(VID, V)
```

<a id="sym-308706"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetVertexColor

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 297 · function

```
FVector4f UE::PlanarCut::AugmentedDynamicMesh::GetVertexColor(const FDynamicMesh3 & Mesh,int VID)
```

AST · строки 297–305

```
299 Вызывает checkSlow(IsAugmented(Mesh))
300 Объявляет — const TDynamicMeshVertexAttribute<float, 4>* Colors = static_cast<const TDynamicMeshVertexAttribute<float, 4>*>(Mesh.Attributes()->GetAttachedAttribute(ColorAttribName));
302 Объявляет — FVector4f Color;
303 Вызывает Colors->GetValue(VID, Color)
304 Возвращает Color
```

<a id="sym-308707"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetVertexColor

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 307 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SetVertexColor(FDynamicMesh3 & Mesh,int VID,FVector4f Color)
```

AST · строки 307–313

```
309 Вызывает checkSlow(IsAugmented(Mesh))
310 Объявляет — TDynamicMeshVertexAttribute<float, 4>* Colors = static_cast<TDynamicMeshVertexAttribute<float, 4>*>(Mesh.Attributes()->GetAttachedAttribute(ColorAttribName));
312 Вызывает Colors->SetValue(VID, Color)
```

<a id="sym-308708"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayHelper

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 316 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayHelper(UE::Geometry::FDynamicMesh3 & Mesh,FOverlay * Overlay)
```

AST · строки 316–387

```
318 Объявляет — TArray<int32> ContigTris, ContigGroupLens;
319 Объявляет — TArray<int32> ToSplitTris;
320 Объявляет — TArray<bool> GroupIsLoop;
322 Объявляет — auto GetEID = [&Mesh, &Overlay](int32 VID, int32 TID) -> int32 { FIndex3i Tri = Mesh.GetTriangle(TID); int32 SubIdx = Tri.IndexOf(VID); check(SubIdx >= 0); return Overlay->GetTriangle(TID)[SubIdx]; };
331 Объявляет — auto GetElement = [&Overlay](int32 EID) { return EID > -1 ? Overlay->GetElement(EID) : VecType(EForceInit::ForceInitToZero); };
336 Цикл — for (int32 VID = 0, OrigMax = Mesh.MaxVertexID(); VID < OrigMax; VID++)
338   Если (!Mesh.IsVertex(VID))
340     Переходит к следующей итерации — continue;
342   Вызывает Mesh.GetVtxContiguousTriangles(VID, ContigTris, ContigGroupLens, GroupIsLoop)
343   Объявляет — int32 TriStartIdx = 0;
344   Цикл — for (int32 GroupIdx = 0; GroupIdx < ContigGroupLens.Num(); GroupIdx++)
346     Объявляет — int32 GroupLen = ContigGroupLens[GroupIdx];
347     Объявляет — bool bIsLoop = GroupIsLoop[GroupIdx];
348     Вызывает checkSlow(TriStartIdx < ContigTris.Num())
349     Объявляет — int32 TID0 = ContigTris[TriStartIdx];
350     Объявляет — int32 EID0 = GetEID(VID, TID0);
351     Объявляет — VecType LastElData = GetElement(EID0);
352     Объявляет — int32 LastEID = EID0;
353     Объявляет — bool bPastEID0 = false;
354     Вызывает ToSplitTris.Reset()
355     Цикл — for (int32 Idx = TriStartIdx + 1, EndIdx = TriStartIdx + GroupLen; Idx < EndIdx; Idx++)
357       Объявляет — int32 TID = ContigTris[Idx];
358       Объявляет — int32 EID = GetEID(VID, TID);
359       Объявляет — VecType ElData;
360       Если (EID != LastEID && !VectorUtil::EpsilonEqual(ElData = GetElement(EID), LastElData, FMathf::ZeroTolerance))
363         Если (ToSplitTris.Num() > 0)
365           Объявляет — FDynamicMesh3::FVertexSplitInfo SplitInfo;
366           Вызывает Mesh.SplitVertex(VID, ToSplitTris, SplitInfo)
367           Вызывает ToSplitTris.Reset()
369         Записывает в LastEID значение EID
370         Записывает в LastElData значение ElData
371         Записывает в bPastEID0 значение true
373       Если (bPastEID0)
375         Вызывает ToSplitTris.Add(TID)
378     Если (bPastEID0 && ToSplitTris.Num() > 0 && (!bIsLoop || LastEID != EID0))
381       Объявляет — FDynamicMesh3::FVertexSplitInfo SplitInfo;
382       Вызывает Mesh.SplitVertex(VID, ToSplitTris, SplitInfo)
384     Обновляет TriStartIdx операцией += с GroupLen
```

<a id="sym-308709"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayHelper::__anonf7cab1ae0202

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 323 · function

```
int32 UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayHelper::__anonf7cab1ae0202(int32 VID, int32 TID)
```

Лямбда AST · строки 323–328

```
322 Захват лямбды — [&Mesh, &Overlay]
324 Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
325 Объявляет — int32 SubIdx = Tri.IndexOf(VID);
326 Вызывает check(SubIdx >= 0)
327 Возвращает Overlay->GetTriangle(TID)[SubIdx]
```

<a id="sym-308710"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayHelper::__anonf7cab1ae0302

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 332 · function

```
UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayHelper::__anonf7cab1ae0302(int32 EID)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [&Overlay]
333 Возвращает EID > -1 ? Overlay->GetElement(EID) : VecType(EForceInit::ForceInitToZero)
```

<a id="sym-308711"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayAttributesToPerVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 389 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayAttributesToPerVertex(UE::Geometry::FDynamicMesh3 & Mesh,bool bSplitUVs,bool bSplitNormalsTangents)
```

AST · строки 389–466

```
391 Если (!ensure(Mesh.HasAttributes()))
393   Завершает вызов без значения
396 Объявляет — int32 NumUVLayers = FMath::Min(NumEnabledUVChannels(Mesh), Mesh.Attributes()->NumUVLayers());
397 Если (bSplitUVs)
399   Цикл — for (int32 LayerIdx = 0; LayerIdx < NumUVLayers; LayerIdx++)
401     Объявляет — FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(LayerIdx);
402     Вызывает SplitOverlayHelper<FDynamicMeshUVOverlay, FVector2f>(Mesh, UVOverlay)
406 Если (bSplitNormalsTangents)
408   Цикл — for (int32 LayerIdx = 0; LayerIdx < Mesh.Attributes()->NumNormalLayers(); LayerIdx++)
410     Вызывает SplitOverlayHelper<FDynamicMeshNormalOverlay, FVector3f>(Mesh, Mesh.Attributes()->GetNormalLayer(LayerIdx))
414 Объявляет — FDynamicMeshEditor Editor(&Mesh);
415 Объявляет — FDynamicMeshEditResult EditResult;
416 Вызывает Editor.SplitBowties(EditResult)
419 Цикл — for (int32 LayerIdx = 0; LayerIdx < NumUVLayers; LayerIdx++)
421   Объявляет — FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(LayerIdx);
422   Объявляет — TDynamicMeshVertexAttribute<float, 2>* UVs = static_cast<TDynamicMeshVertexAttribute<float, 2>*>(Mesh.Attributes()->GetAttachedAttribute(UVChannelNames[LayerIdx]));
424   Перебор — for (int32 EID : UVOverlay->ElementIndicesItr())
426     Объявляет — int32 ParentVID = UVOverlay->GetParentVertex(EID);
427     Если (ParentVID != INDEX_NONE)
429       Вызывает UVs->SetValue(ParentVID, UVOverlay->GetElement(EID))
433 Если (Mesh.Attributes()->NumNormalLayers() > 0)
435   Объявляет — FDynamicMeshNormalOverlay* Overlay = Mesh.Attributes()->GetNormalLayer(0);
436   Перебор — for (int32 EID : Overlay->ElementIndicesItr())
438     Объявляет — int32 ParentVID = Overlay->GetParentVertex(EID);
439     Если (ParentVID != INDEX_NONE)
441       Вызывает Mesh.SetVertexNormal(ParentVID, Overlay->GetElement(EID))
445 Если (Mesh.Attributes()->HasTangentSpace())
447   Объявляет — TDynamicMeshVertexAttribute<float, 3>* Us = static_cast<TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentUAttribName));
449   Объявляет — TDynamicMeshVertexAttribute<float, 3>* Vs = static_cast<TDynamicMeshVertexAttribute<float, 3>*>(Mesh.Attributes()->GetAttachedAttribute(TangentVAttribName));
451   Объявляет — TDynamicMeshVertexAttribute<float, 3>* Tangents[] = { Us, Vs };
452   Цикл — for (int Idx = 1; Idx < 3; Idx++)
454     Объявляет — FDynamicMeshNormalOverlay* Overlay = Mesh.Attributes()->GetNormalLayer(Idx);
455     Объявляет — TDynamicMeshVertexAttribute<float, 3>* Tangent = Tangents[Idx - 1];
456     Перебор — for (int32 EID : Overlay->ElementIndicesItr())
458       Объявляет — int32 ParentVID = Overlay->GetParentVertex(EID);
459       Если (ParentVID != INDEX_NONE)
461         Вызывает Tangent->SetValue(ParentVID, Overlay->GetElement(EID))
```

<a id="sym-308712"></a>

## UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexColors

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 468 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexColors(FDynamicMesh3 & Mesh)
```

AST · строки 468–492

```
470 Если (!ensure(Mesh.HasAttributes()))
472   Завершает вызов без значения
474 Вызывает Mesh.Attributes()->EnablePrimaryColors()
475 Вызывает Mesh.Attributes()->PrimaryColors()->CreatePerVertex(0.f)
476 Вызывает Mesh.EnableVertexColors(FVector3f::Zero())
478 Если (Mesh.Attributes())
480   Объявляет — FDynamicMeshColorOverlay* const ColorOverlay = Mesh.Attributes()->PrimaryColors();
481   Перебор — for (const int TriangleID : Mesh.TriangleIndicesItr())
483     Объявляет — const FIndex3i Tri = Mesh.GetTriangle(TriangleID);
484     Объявляет — const FIndex3i ColorElementTri = ColorOverlay->GetTriangle(TriangleID);
485     Цикл — for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
487       Вызывает ColorOverlay->SetElement(ColorElementTri[TriVertIndex], AugmentedDynamicMesh::GetVertexColor(Mesh, Tri[TriVertIndex]))
```

<a id="sym-308713"></a>

## UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexUVs

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 494 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexUVs(FDynamicMesh3 & Mesh,int32 NumUVLayers,int32 FirstUVLayer)
```

AST · строки 494–519

```
496 Вызывает Mesh.Attributes()->SetNumUVLayers(NumUVLayers)
497 Цикл — for (int UVLayer = 0; UVLayer < NumUVLayers; ++UVLayer)
499   Объявляет — FDynamicMeshUVOverlay* UVs = Mesh.Attributes()->GetUVLayer(UVLayer);
500   Вызывает UVs->ClearElements()
501   Объявляет — TArray<int> VertToUVMap;
502   Вызывает VertToUVMap.SetNumUninitialized(Mesh.MaxVertexID())
503   Перебор — for (int VID : Mesh.VertexIndicesItr())
505     Объявляет — FVector2f UV;
506     Вызывает GetUV(Mesh, VID, UV, UVLayer + FirstUVLayer)
507     Объявляет — int UVID = UVs->AppendElement(UV);
508     Записывает в VertToUVMap[VID] значение UVID
510   Перебор — for (int TID : Mesh.TriangleIndicesItr())
512     Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
513     Записывает в Tri.A значение VertToUVMap[Tri.A]
514     Записывает в Tri.B значение VertToUVMap[Tri.B]
515     Записывает в Tri.C значение VertToUVMap[Tri.C]
516     Вызывает UVs->SetTriangle(TID, Tri)
```

<a id="sym-308714"></a>

## UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexTangents

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 521 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexTangents(FDynamicMesh3 & Mesh)
```

AST · строки 521–547

```
523 Вызывает Mesh.Attributes()->EnableTangents()
524 Объявляет — FDynamicMeshNormalOverlay* TangentOverlays[2] = { Mesh.Attributes()->PrimaryTangents(), Mesh.Attributes()->PrimaryBiTangents() };
525 Вызывает TangentOverlays[0]->ClearElements()
526 Вызывает TangentOverlays[1]->ClearElements()
527 Объявляет — TArray<int> VertToTangentMap;
528 Вызывает VertToTangentMap.SetNumUninitialized(Mesh.MaxVertexID())
529 Перебор — for (int VID : Mesh.VertexIndicesItr())
531   Объявляет — FVector3f Tangents[2];
532   Вызывает GetTangent(Mesh, VID, Tangents[0], Tangents[1])
533   Объявляет — int TID = TangentOverlays[0]->AppendElement(&Tangents[0].X);
534   Объявляет — int TID2 = TangentOverlays[1]->AppendElement(&Tangents[1].X);
535   Вызывает check(TID == TID2)
536   Записывает в VertToTangentMap[VID] значение TID
538 Перебор — for (int TID : Mesh.TriangleIndicesItr())
540   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
541   Записывает в Tri.A значение VertToTangentMap[Tri.A]
542   Записывает в Tri.B значение VertToTangentMap[Tri.B]
543   Записывает в Tri.C значение VertToTangentMap[Tri.C]
544   Вызывает TangentOverlays[0]->SetTriangle(TID, Tri)
545   Вызывает TangentOverlays[1]->SetTriangle(TID, Tri)
```

<a id="sym-308715"></a>

## UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 549 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents(FDynamicMesh3 & Mesh,bool bOnlyInternalSurfaces,bool bRecomputeNormals,bool bMakeSharpEdges,float SharpAngleDegrees)
```

AST · строки 549–671

```
552 Записывает в bMakeSharpEdges значение bMakeSharpEdges && bRecomputeNormals
554 Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals();
555 Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(Normals, !bRecomputeNormals || bMakeSharpEdges)
560 Объявляет — int32 NeedNumUVLayers = bMakeSharpEdges ? NumEnabledUVChannels(Mesh) : 1;
561 Вызывает InitializeOverlayToPerVertexUVs(Mesh, NeedNumUVLayers, 0)
562 Объявляет — FDynamicMeshUVOverlay* UVs = Mesh.Attributes()->PrimaryUV();
563 Объявляет — TDynamicMeshScalarTriangleAttribute<bool>* InternalAttrib = static_cast<TDynamicMeshScalarTriangleAttribute<bool>*>(Mesh.Attributes()->GetAttachedAttribute(AugmentedDynamicMesh::InternalAttribName));
566 Объявляет — auto ShouldUpdateInternal = [&InternalAttrib, bOnlyInternalSurfaces](int TID) { return !bOnlyInternalSurfaces || InternalAttrib->GetValue(TID); };
572 Если (bMakeSharpEdges)
574   Объявляет — FDynamicMeshNormalOverlay NormalsOverlayCopy(&Mesh);
577   Вызывает AugmentedDynamicMesh::InitializeOverlayToPerVertexTangents(Mesh)
578   Объявляет — FMergeCoincidentMeshEdges EdgeWelder(&Mesh);
579   Вызывает EdgeWelder.Apply()
581   Вызывает NormalsOverlayCopy.Copy(*Normals)
583   Объявляет — double NormalDotProdThreshold = FMathd::Cos(SharpAngleDegrees * FMathd::DegToRad);
585   Объявляет — FMeshNormals FaceNormals(&Mesh);
586   Вызывает FaceNormals.ComputeTriangleNormals()
587   Вызывает Normals->CreateFromPredicate([&](int VID, int TA, int TB) { bool IA = InternalAttrib->GetValue(TA), IB = InternalAttrib->GetValue(TB); if (IA != IB) { return false; // always split at an internal/external face boundary } bool bShouldUpdateTopo = !bOnlyInternalSurfaces || (IA && IB); if (bShouldUpdateTopo) // in the region we're updating, don't split above dot threshold { return FaceNormals[TA].Dot(FaceNormals[TB]) > NormalDotProdThreshold; } else // in the region we're not updating, keep the original connectivity { return NormalsOverlayCopy.AreTrianglesConnected(TA, TB); } }, 0)
605   Объявляет — FMeshNormals RecomputedNormals(&Mesh);
606   Вызывает RecomputedNormals.RecomputeOverlayNormals(Normals)
607   Перебор — for (int TID : Mesh.TriangleIndicesItr())
609     Объявляет — FIndex3i OverlayTri = Normals->GetTriangle(TID);
610     Если (ShouldUpdateInternal(TID))
612       Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
614         Объявляет — int ElementID = OverlayTri[SubIdx];
615         Вызывает Normals->SetElement(ElementID, (FVector3f)RecomputedNormals[ElementID])
618     Иначе
620       Объявляет — FIndex3i OldOverlayTri = NormalsOverlayCopy.GetTriangle(TID);
621       Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
623         Объявляет — int NewElementID = OverlayTri[SubIdx];
624         Объявляет — int OldElementID = OldOverlayTri[SubIdx];
625         Вызывает Normals->SetElement(NewElementID, NormalsOverlayCopy.GetElement(OldElementID))
630   Вызывает Mesh.CompactInPlace()
633   Вызывает AugmentedDynamicMesh::SplitOverlayAttributesToPerVertex(Mesh, true, true)
636 Объявляет — FComputeTangentsOptions Options;
637 Записывает в Options.bAngleWeighted значение true
638 Записывает в Options.bAveraged значение true
639 Объявляет — FMeshTangentsf Tangents(&Mesh);
640 Вызывает Tangents.ComputeTriVertexTangents(Normals, UVs, Options)
642 Объявляет — const TArray<FVector3f>& TanU = Tangents.GetTangents();
643 Объявляет — const TArray<FVector3f>& TanV = Tangents.GetBitangents();
644 Перебор — for (int TID : Mesh.TriangleIndicesItr())
646   Если (!ShouldUpdateInternal(TID))
648     Переходит к следующей итерации — continue;
651   Объявляет — int TanIdxBase = TID * 3;
652   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
654   Объявляет — FIndex3i NormalElTri;
655   Если (!bMakeSharpEdges)
657     Записывает в NormalElTri значение Normals->GetTriangle(TID)
659   Цикл — for (int Idx = 0; Idx < 3; Idx++)
661     Объявляет — int VID = Tri[Idx];
662     Объявляет — int TanIdx = TanIdxBase + Idx;
663     Объявляет — FVector3f VertexNormal = bMakeSharpEdges ? Mesh.GetVertexNormal(VID) : Normals->GetElement(NormalElTri[Idx]);
664     Если (!bMakeSharpEdges && bRecomputeNormals)
666       Вызывает Mesh.SetVertexNormal(VID, VertexNormal)
668     Вызывает SetTangent(Mesh, VID, VertexNormal, TanU[TanIdx], TanV[TanIdx])
```

<a id="sym-308716"></a>

## UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents::__anonf7cab1ae0402

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 567 · function

```
UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents::__anonf7cab1ae0402(int TID)
```

Лямбда AST · строки 567–569

```
566 Захват лямбды — [&InternalAttrib, bOnlyInternalSurfaces]
568 Возвращает !bOnlyInternalSurfaces || InternalAttrib->GetValue(TID)
```

<a id="sym-308717"></a>

## UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents::__anonf7cab1ae0502

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 587 · function

```
UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents::__anonf7cab1ae0502(int VID, int TA, int TB)
```

Лямбда AST · строки 587–602

```
587 Захват лямбды — [&]
588 Объявляет — bool IA = InternalAttrib->GetValue(TA), IB = InternalAttrib->GetValue(TB);
589 Если (IA != IB)
591   Возвращает false
593 Объявляет — bool bShouldUpdateTopo = !bOnlyInternalSurfaces || (IA && IB);
594 Если (bShouldUpdateTopo)
596   Возвращает FaceNormals[TA].Dot(FaceNormals[TB]) > NormalDotProdThreshold
598 Иначе
600   Возвращает NormalsOverlayCopy.AreTrianglesConnected(TA, TB)
```

<a id="sym-308718"></a>

## UE::PlanarCut::AugmentedDynamicMesh::AddCollisionSamplesPerComponent

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 674 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::AddCollisionSamplesPerComponent(FDynamicMesh3 & Mesh,double Spacing)
```

AST · строки 674–807

```
676 Вызывает checkSlow(IsAugmented(Mesh))
679 Если (Spacing <= 0)
681   Завершает вызов без значения
685 Объявляет — constexpr int32 MaxCollisionSampleCount = 10000;
686 Объявляет — double UseSpacing = Spacing;
687 Объявляет — const double TotalArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(Mesh).Y;
688 Объявляет — const double MinSpacing = FMathd::Sqrt(2.0 * TotalArea / double(MaxCollisionSampleCount));
689 Если (MinSpacing > Spacing)
691   Записывает в UseSpacing значение MinSpacing
692   Вызывает UE_LOG(LogPlanarCut, Warning, TEXT("Collision sample spacing of %g is too small for this geometry (would generate an excessive number of vertices); clamping to %g."), Spacing, UseSpacing)
697 Объявляет — FMeshConnectedComponents Components(&Mesh);
699 Вызывает Components.FindConnectedTriangles()
700 Объявляет — TArray<TPointHashGrid3d<int>> KnownSamples;
700 Вызывает KnownSamples.Reserve(Components.Num())
701 Цикл — for (int ComponentIdx = 0; ComponentIdx < Components.Num(); ComponentIdx++)
703   Вызывает KnownSamples.Emplace(.5 * UseSpacing / FMathd::InvSqrt3, -1)
706 Объявляет — TArray<int> AlreadySeen;
706 Вызывает AlreadySeen.Init(-1, Mesh.MaxVertexID())
707 Цикл — for (int ComponentIdx = 0; ComponentIdx < Components.Num(); ComponentIdx++)
709   Объявляет — FMeshConnectedComponents::FComponent& Component = Components.GetComponent(ComponentIdx);
710   Перебор — for (int TID : Component.Indices)
712     Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
713     Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
715       Объявляет — int VID = Tri[SubIdx];
716       Если (AlreadySeen[VID] != ComponentIdx)
718         Записывает в AlreadySeen[VID] значение ComponentIdx
719         Вызывает KnownSamples[ComponentIdx].InsertPointUnsafe(VID, Mesh.GetVertex(VID))
724 Вызывает AlreadySeen.Empty()
726 Объявляет — double SpacingThreshSq = UseSpacing * UseSpacing;
727 Цикл — for (int ComponentIdx = 0; ComponentIdx < Components.Num(); ComponentIdx++)
729   Объявляет — FMeshConnectedComponents::FComponent& Component = Components.GetComponent(ComponentIdx);
730   Перебор — for (int TID : Component.Indices)
732     Объявляет — FIndex3i TriVIDs = Mesh.GetTriangle(TID);
733     Объявляет — FTriangle3d Triangle;
734     Вызывает Mesh.GetTriVertices(TID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
735     Объявляет — double EdgeLensSq[3];
736     Объявляет — int MaxEdgeIdx = 0;
737     Объявляет — double MaxEdgeLenSq = 0;
738     Цикл — for (int i = 2, j = 0; j < 3; i = j++)
740       Объявляет — double EdgeLenSq = DistanceSquared(Triangle.V[i], Triangle.V[j]);
741       Если (EdgeLenSq > MaxEdgeLenSq)
743         Записывает в MaxEdgeIdx значение i
744         Записывает в MaxEdgeLenSq значение EdgeLenSq
746       Записывает в EdgeLensSq[i] значение EdgeLenSq
749     Если (MaxEdgeLenSq > SpacingThreshSq)
751       Объявляет — FVector3f Normal = (FVector3f)VectorUtil::Normal(Triangle.V[0], Triangle.V[1], Triangle.V[2]);
754       Объявляет — double LongEdgeLen = FMathd::Sqrt(MaxEdgeLenSq);
755       Объявляет — int Divisions = FMath::FloorToInt32(LongEdgeLen / UseSpacing);
756       Объявляет — double Factor = 1.0 / double(Divisions + 1);
757       Объявляет — int SecondEdgeIdx = (MaxEdgeIdx + 1) % 3;
758       Объявляет — int ThirdEdgeIdx = (MaxEdgeIdx + 2) % 3;
760       Объявляет — int SecondLongestEdgeIdx = SecondEdgeIdx;
761       Если (EdgeLensSq[SecondEdgeIdx] < EdgeLensSq[ThirdEdgeIdx])
763         Записывает в SecondLongestEdgeIdx значение ThirdEdgeIdx
765       Объявляет — int SecondLongestSecondEdgeIdx = (SecondLongestEdgeIdx + 1) % 3;
766       Цикл — for (int DivI = 0; DivI < Divisions; DivI++)
768         Объявляет — double Along = (DivI + 1) * Factor;
769         Объявляет — FVector3d E1Bary(0, 0, 0), E2Bary(0, 0, 0);
770         Записывает в E1Bary[MaxEdgeIdx] значение Along
771         Записывает в E1Bary[SecondEdgeIdx] значение 1 - Along
772         Записывает в E2Bary[SecondLongestEdgeIdx] значение 1 - Along
773         Записывает в E2Bary[SecondLongestSecondEdgeIdx] значение Along
776         Объявляет — double AcrossDist = Distance( Triangle.BarycentricPoint(E1Bary), Triangle.BarycentricPoint(E2Bary) );
777         Объявляет — int DivisionsAcross = FMath::CeilToInt32(AcrossDist / UseSpacing);
778         Объявляет — double FactorAcross = 1.0 / double(DivisionsAcross + 1);
779         Цикл — for (int DivJ = 0; DivJ < DivisionsAcross; DivJ++)
781           Объявляет — double AlongAcross = (DivJ + 1) * FactorAcross;
782           Объявляет — FVector3d Bary = UE::Geometry::Lerp(E1Bary, E2Bary, AlongAcross);
783           Объявляет — FVector3d SamplePos = Triangle.BarycentricPoint(Bary);
784           Если (!KnownSamples[ComponentIdx].IsCellEmptyUnsafe(SamplePos))
786             Переходит к следующей итерации — continue;
788           Объявляет — TPair<int, double> VIDDist = KnownSamples[ComponentIdx].FindNearestInRadius(SamplePos, UseSpacing * .5, [&Mesh, SamplePos](int VID) { return DistanceSquared(Mesh.GetVertex(VID), SamplePos); });
793           Если (VIDDist.Key == -1)
796             Объявляет — FVertexInfo Info(SamplePos, Normal);
798             Объявляет — int AddedVID = Mesh.AppendVertex(Info);
799             Вызывает SetVertexColor(Mesh, AddedVID, DefaultVertexColor)
800             Вызывает KnownSamples[ComponentIdx].InsertPointUnsafe(AddedVID, SamplePos)
```

<a id="sym-308719"></a>

## UE::PlanarCut::AugmentedDynamicMesh::AddCollisionSamplesPerComponent::__anonf7cab1ae0602

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 789 · function

```
UE::PlanarCut::AugmentedDynamicMesh::AddCollisionSamplesPerComponent::__anonf7cab1ae0602(int VID)
```

Лямбда AST · строки 789–791

```
788 Захват лямбды — [&Mesh, SamplePos]
790 Возвращает DistanceSquared(Mesh.GetVertex(VID), SamplePos)
```

<a id="sym-308720"></a>

## UE::PlanarCut::AugmentedDynamicMesh::FillHoles

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 822 · function

```
void UE::PlanarCut::AugmentedDynamicMesh::FillHoles(FDynamicMesh3 & Mesh,const TSet<int32> & CandidateEdges,double MinHoleArea=DOUBLE_KINDA_SMALL_NUMBER)
```

AST · строки 822–1268

```
826 Объявляет — double SnapDistance = 1e-03;
827 Объявляет — TPointHashGrid3d<int32> VertHash(SnapDistance * 10, -1);
828 Объявляет — TMap<int32, int32> CoincidentVerticesMap;
829 Объявляет — TSet<int32> HashedVertices;
831 Объявляет — auto AddVertexToHash = [&Mesh, SnapDistance, &VertHash, &CoincidentVerticesMap, &HashedVertices](int32 VID) { if (HashedVertices.Contains(VID)) { return; } HashedVertices.Add(VID); FVector3d VPos = Mesh.GetVertex(VID); TPair<int32, double> Res = VertHash.FindNearestInRadius(VPos, SnapDistance, [&Mesh, &VPos](const int& VID)->double { return FVector3d::DistSquared(VPos, Mesh.GetVertex(VID)); }); if (Res.Key != INDEX_NONE) { int32 MapTo = Res.Key; int32* WasMapped = CoincidentVerticesMap.Find(MapTo); if (WasMapped) { MapTo = *WasMapped; } CoincidentVerticesMap.Add(VID, MapTo); } VertHash.InsertPointUnsafe(VID, VPos); };
856 Перебор — for (int32 EID : CandidateEdges)
858   Объявляет — FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EID);
859   Если (Edge.Tri.B == -1)
861     Вызывает AddVertexToHash(Edge.Vert.A)
862     Вызывает AddVertexToHash(Edge.Vert.B)
868 Операция — using FPair = TPair<int32, int32>;
869 Объявляет — TMultiMap<int32, FPair> OpenEdges;
870 Объявляет — auto CanonicalVID = [&CoincidentVerticesMap](int32 VID) { int32* Mapped = CoincidentVerticesMap.Find(VID); return Mapped ? *Mapped : VID; };
876 Объявляет — auto RemoveCanonEdge = [&OpenEdges](int32 A, int32 B) { int32 NumRemovedPairs = 0; for (TMultiMap<int32, FPair>::TKeyIterator It = OpenEdges.CreateKeyIterator(A); It; ++It) { if (It.Value().Key == B) { It.RemoveCurrent(); return true; } } return false; };
889 Объявляет — auto AddEdge = [&OpenEdges, &CanonicalVID, &RemoveCanonEdge](int32 A, int32 B, int32 EID) { A = CanonicalVID(A); B = CanonicalVID(B); if (A == B) // skip edges where the vertices were too close { return; } if (!RemoveCanonEdge(B, A)) { OpenEdges.Add(A, FPair(B, EID)); } };
902 Перебор — for (int32 CandEID : CandidateEdges)
904   Объявляет — FDynamicMesh3::FEdge Edge = Mesh.GetEdge(CandEID);
905   Если (Edge.Tri[1] == FDynamicMesh3::InvalidID)
907     Объявляет — int32 TID = Edge.Tri[0];
908     Объявляет — FIndex2i EdgeV = Mesh.GetOrientedBoundaryEdgeV(CandEID);
909     Вызывает AddEdge(EdgeV.A, EdgeV.B, CandEID)
913 Если (OpenEdges.Num() < 3)
915   Завершает вызов без значения
920 Объявляет — TArray<int32> AllBoundaryVerts;
921 Объявляет — TArray<int32> AllBoundaryEdges;
922 Объявляет — int32 NumHoles = 0;
923 Цикл с условием — while (true)
925   Объявляет — const auto& EdgeItr = OpenEdges.CreateConstIterator();
926   Если (!EdgeItr)
928     Выходит из ближайшего цикла или switch — break;
930   Объявляет — int32 Start = EdgeItr.Key();
931   Объявляет — FPair WalkPair = EdgeItr.Value();
932   Объявляет — int32 Walk = WalkPair.Key;
933   Объявляет — int32 BdryStartIdx = AllBoundaryVerts.Add(-1);
934   Объявляет — int32 BdryEdgeStartIdx = AllBoundaryEdges.Add(-1);
935   Вызывает checkSlow(BdryEdgeStartIdx == BdryStartIdx)
936   Вызывает AllBoundaryVerts.Add(Start)
937   Вызывает AllBoundaryEdges.Add(WalkPair.Value)
938   Вызывает RemoveCanonEdge(Start, Walk)
939   Цикл с условием — while (Walk != Start) // this will either loop back to start or dead end (note every non-dead-end iter removes an edge from OpenEdges)
941     Вызывает AllBoundaryVerts.Add(Walk)
942     Объявляет — FPair* Next = OpenEdges.Find(Walk);
943     Если (!Next)
946       Вызывает AllBoundaryVerts.SetNum(BdryStartIdx)
947       Вызывает AllBoundaryEdges.SetNum(BdryStartIdx)
948       Выходит из ближайшего цикла или switch — break;
950     Объявляет — int32 NextVal = Next->Key;
951     Вызывает AllBoundaryEdges.Add(Next->Value)
952     Вызывает RemoveCanonEdge(Walk, NextVal)
953     Записывает в Walk значение NextVal
955   Объявляет — int32 Count = AllBoundaryVerts.Num() - BdryStartIdx - 1;
956   Если (Count < 3)
958     Вызывает AllBoundaryVerts.SetNum(BdryStartIdx)
959     Вызывает AllBoundaryEdges.SetNum(BdryStartIdx)
960     Переходит к следующей итерации — continue;
963   Записывает в AllBoundaryVerts[BdryStartIdx] значение Count
964   Записывает в AllBoundaryEdges[BdryStartIdx] значение Count
965   Операция — NumHoles++
967 Если (NumHoles == 0)
969   Завершает вызов без значения
971 Вызывает check(AllBoundaryVerts.Num() == AllBoundaryEdges.Num())
975 Объявляет — FDisjointSet VertComponents(Mesh.MaxVertexID());
976 Перебор — for (FIndex3i Tri : Mesh.TrianglesItr())
978   Вызывает VertComponents.Union(Tri.A, Tri.B)
979   Вызывает VertComponents.Union(Tri.B, Tri.C)
982 Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = Mesh.Attributes()->GetMaterialID();
986 Объявляет — TArray<int32> HoleComponents;
987 Вызывает HoleComponents.Init(-1, NumHoles)
988 Объявляет — TArray<FVector3d> HoleNormals;
989 Вызывает HoleNormals.Init(FVector3d::ZeroVector, NumHoles)
990 Цикл — for (int32 BIdx = 0, CurBdry = 0; BIdx < AllBoundaryVerts.Num(); BIdx += AllBoundaryVerts[BIdx] + 1, CurBdry++)
992   Объявляет — int32 ChainLen = AllBoundaryVerts[BIdx];
993   Объявляет — int32 EndIdx = BIdx + ChainLen + 1;
994   Вызывает check(ChainLen > 2 && EndIdx <= AllBoundaryVerts.Num())
996   Объявляет — TMap<int32, FVector3d> ComponentToNormalMap;
997   Объявляет — FVector3d HoleNormal(0, 0, 0);
998   Объявляет — FVector3d POrigin = Mesh.GetVertex(AllBoundaryVerts[BIdx + 1]);
1000   Цикл — for (int32 LastIdx = EndIdx - 1, Idx = BIdx + 1; Idx < EndIdx; LastIdx = Idx++)
1002     Если (LastIdx != BIdx + 1 && Idx != BIdx + 1)
1004       Объявляет — int32 V0 = AllBoundaryVerts[LastIdx];
1005       Объявляет — int32 V1 = AllBoundaryVerts[Idx];
1006       Объявляет — FVector3d P0 = Mesh.GetVertex(V0);
1007       Объявляет — FVector3d P1 = Mesh.GetVertex(V1);
1008       Объявляет — FVector3d Edge = P1 - P0;
1009       Объявляет — FVector3d HoleTriNormal = Edge.Cross(P0 - POrigin);
1010       Обновляет HoleNormal операцией += с HoleTriNormal
1013     Объявляет — int32 EID01 = AllBoundaryEdges[LastIdx];
1014     Объявляет — FDynamicMesh3::FEdge Edge01 = Mesh.GetEdge(EID01);
1015     Объявляет — int32 TID01 = Edge01.Tri.A;
1016     Объявляет — int32 MID01 = MaterialIDs->GetValue(TID01);
1017     Если (MID01 >= 0 && (MID01 % 2) == 0)
1019       Переходит к следующей итерации — continue;
1021     Объявляет — int32 Component = (int32)VertComponents.Find(Edge01.Vert.A);
1022     Объявляет — FVector3d Normal = Mesh.GetTriNormal(TID01);
1023     Объявляет — FVector3d* AccNormal = ComponentToNormalMap.Find(Component);
1024     Если (AccNormal)
1026       Обновляет (*AccNormal) операцией += с Normal
1028     Иначе
1030       Вызывает ComponentToNormalMap.Add(Component, Normal)
1033   Объявляет — int32 BestComponent = -1;
1034   Объявляет — double BestScore = -2;
1035   Объявляет — bool bHasNormal = HoleNormal.Normalize(DBL_EPSILON);
1036   Перебор — for (TPair<int32, FVector3d>& IDNormal : ComponentToNormalMap)
1038     Объявляет — double Score;
1039     Если (IDNormal.Value.Normalize(DBL_EPSILON))
1041       Записывает в Score значение HoleNormal.Dot(IDNormal.Value)
1043     Иначе
1045       Записывает в Score значение -1
1047     Если (Score > BestScore)
1049       Записывает в BestScore значение Score
1050       Записывает в BestComponent значение IDNormal.Key
1054   Если (!bHasNormal && BestComponent > -1)
1056     Записывает в HoleNormal значение ComponentToNormalMap[BestComponent]
1066   Записывает в HoleComponents[CurBdry] значение BestComponent
1067   Записывает в HoleNormals[CurBdry] значение HoleNormal
1072 Объявляет — int32 NumUVs = NumEnabledUVChannels(Mesh);
1074 Объявляет — TArray<int32> UseVIDs;
1075 Цикл — for (int32 BIdx = 0, CurBdry = 0; BIdx < AllBoundaryVerts.Num(); BIdx += AllBoundaryVerts[BIdx] + 1, CurBdry++)
1077   Если (HoleComponents[CurBdry] == -1)
1081     Переходит к следующей итерации — continue;
1084   Объявляет — int32 ChainLen = AllBoundaryVerts[BIdx];
1085   Объявляет — int32 EndIdx = BIdx + ChainLen + 1;
1086   Вызывает check(ChainLen > 2 && EndIdx <= AllBoundaryVerts.Num())
1088   Объявляет — TArray<FIndex3i> Triangles;
1089   Объявляет — TArray<FVector3d> VertexPositions;
1090   Цикл — for (int Idx = BIdx + 1; Idx < EndIdx; Idx++)
1092     Вызывает VertexPositions.Add(Mesh.GetVertex(AllBoundaryVerts[Idx]))
1094   Вызывает PolygonTriangulation::TriangulateSimplePolygon(VertexPositions, Triangles, true)
1095   Объявляет — double HoleArea = 0;
1096   Объявляет — FVector3d LastNormal(0, 0, 0);
1097   Объявляет — const double FlippedThreshold = -.5;
1098   Объявляет — bool bHoleTriangulationIsFolded = false;
1099   Перебор — for (FIndex3i Tri : Triangles)
1101     Объявляет — double TriArea;
1102     Объявляет — FVector3d TriNormal = VectorUtil::NormalArea(VertexPositions[Tri.A], VertexPositions[Tri.B], VertexPositions[Tri.C], TriArea);
1103     Обновляет HoleArea операцией += с TriArea
1104     Если (LastNormal.Dot(TriNormal) < FlippedThreshold)
1106       Записывает в bHoleTriangulationIsFolded значение true
1107       Выходит из ближайшего цикла или switch — break;
1109     Если (TriArea != 0.0)
1111       Записывает в LastNormal значение TriNormal
1114   Если (HoleArea < MinHoleArea || bHoleTriangulationIsFolded)
1116     Переходит к следующей итерации — continue;
1120   Объявляет — int32 HoleMaterial = -1;
1121   Объявляет — FIndex2i HoleEdgeV;
1122   Цикл — for (int32 LastIdx = EndIdx - 1, Idx = BIdx + 1; Idx < EndIdx; LastIdx = Idx++)
1124     Объявляет — int32 V0 = AllBoundaryVerts[LastIdx];
1125     Объявляет — int32 V1 = AllBoundaryVerts[Idx];
1126     Объявляет — int32 EID01 = AllBoundaryEdges[LastIdx];
1127     Объявляет — FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EID01);
1128     Объявляет — int32 Component01 = (int32)VertComponents.Find((uint32)Edge.Vert.A);
1129     Если (Edge.Tri.B == -1 && Component01 == HoleComponents[CurBdry])
1131       Вызывает check(Edge.Vert.A != INDEX_NONE)
1132       Записывает в HoleMaterial значение MaterialIDs->GetValue(Edge.Tri.A)
1133       Записывает в HoleEdgeV значение Mesh.GetOrientedBoundaryEdgeV(EID01)
1134       Выходит из ближайшего цикла или switch — break;
1139   Если (HoleEdgeV.A == INDEX_NONE)
1141     Переходит к следующей итерации — continue;
1145   Объявляет — FVector3d N = HoleNormals[CurBdry];
1146   Объявляет — FVector3d Origin = Mesh.GetVertex(HoleEdgeV.A);
1147   Объявляет — FVector3d T[8], B[8];
1149   Объявляет — FVector3d Edge = Mesh.GetVertex(HoleEdgeV.B) - Origin;
1150   Объявляет — float EdgeLen = (float)Edge.Length();
1151   Цикл — for (int32 UVIdx = 0; UVIdx < NumUVs; UVIdx++)
1153     Объявляет — FVector2f UVA, UVB;
1154     Вызывает GetUV(Mesh, HoleEdgeV.A, UVA, UVIdx)
1155     Вызывает GetUV(Mesh, HoleEdgeV.B, UVB, UVIdx)
1156     Объявляет — FVector2f UVEdge = UVB - UVA;
1157     Объявляет — float UVEdgeLen = UVEdge.Length();
1158     Объявляет — float UVScale = UVEdgeLen / EdgeLen;
1159     Объявляет — double Angle = (double)FMath::Atan2(UVEdge.Y, UVEdge.X);
1160     Объявляет — UE::Geometry::FQuaterniond RotT(N, -Angle, false);
1161     Объявляет — UE::Geometry::FQuaterniond RotB(N, FMathd::HalfPi - Angle, false);
1162     Записывает в T[UVIdx] значение RotT * Edge * UVScale
1163     Записывает в B[UVIdx] значение RotB * Edge * UVScale
1169   Вызывает UseVIDs.Init(-1, ChainLen)
1172   Цикл — for (int32 LastIdx = EndIdx - 1, Idx = BIdx + 1; Idx < EndIdx; LastIdx = Idx++)
1174     Объявляет — int32 V0 = AllBoundaryVerts[LastIdx];
1175     Объявляет — int32 V1 = AllBoundaryVerts[Idx];
1177     Объявляет — int32 EID01 = AllBoundaryEdges[LastIdx];
1178     Если (!Mesh.IsBoundaryEdge(EID01))
1180       Переходит к следующей итерации — continue;
1183     Объявляет — int32 C0 = LastIdx - BIdx - 1;
1184     Объявляет — int32 C1 = Idx - BIdx - 1;
1185     Объявляет — FIndex2i EdgeV = Mesh.GetOrientedBoundaryEdgeV(EID01);
1186     Если (EdgeV.A >= 0 && HoleComponents[CurBdry] == (int32)VertComponents.Find(EdgeV.A))
1188       Записывает в UseVIDs[C0] значение EdgeV.A
1189       Записывает в UseVIDs[C1] значение EdgeV.B
1194   Объявляет — FVector4f HoleColor;
1195   Объявляет — FVector3f HoleTanU, HoleTanV;
1196   Вызывает GetTangent(Mesh, HoleEdgeV.A, HoleTanU, HoleTanV)
1197   Записывает в HoleColor значение GetVertexColor(Mesh, HoleEdgeV.A)
1199   Объявляет — int32 PrevMaxVID = Mesh.MaxVertexID();
1201   Цикл — for (int32 Idx = BIdx + 1; Idx < EndIdx; Idx++)
1203     Объявляет — int32 C = Idx - BIdx - 1;
1204     Если (UseVIDs[C] != -1)
1206       Переходит к следующей итерации — continue;
1209     Объявляет — int32 V = AllBoundaryVerts[Idx];
1210     Объявляет — FVector3d P = Mesh.GetVertex(V);
1211     Объявляет — UE::Geometry::FVertexInfo Info(P, (FVector3f)HoleNormals[CurBdry]);
1212     Объявляет — int32 NewV = Mesh.AppendVertex(Info);
1213     Вызывает SetVertexColor(Mesh, NewV, HoleColor)
1214     Вызывает SetTangent(Mesh, NewV, (FVector3f)HoleNormals[CurBdry], HoleTanU, HoleTanV)
1215     Цикл — for (int32 UVIdx = 0; UVIdx < NumUVs; UVIdx++)
1217       Объявляет — FVector3d Diff = P - Origin;
1218       Объявляет — FVector2f UV((float)Diff.Dot(T[UVIdx]), (float)Diff.Dot(B[UVIdx]));
1219       Вызывает SetUV(Mesh, NewV, UV, UVIdx)
1221     Записывает в UseVIDs[C] значение NewV
1224   Перебор — for (FIndex3i Tri : Triangles)
1226     Объявляет — int32 V0 = UseVIDs[Tri.A];
1227     Объявляет — int32 V1 = UseVIDs[Tri.B];
1228     Объявляет — int32 V2 = UseVIDs[Tri.C];
1229     Если (V0 == V1 || V1 == V2 || V0 == V2)
1231       Переходит к следующей итерации — continue;
1233     Объявляет — FVector3d P0 = Mesh.GetVertex(V0);
1234     Объявляет — FVector3d P1 = Mesh.GetVertex(V1);
1235     Объявляет — FVector3d P2 = Mesh.GetVertex(V2);
1237     Объявляет — int32 TID = Mesh.AppendTriangle(V0, V1, V2);
1239     Если (TID == FDynamicMesh3::NonManifoldID)
1241       Объявляет — int32 SeparatedVIDs[]{ V0, V1, V2 };
1242       Цикл — for (int32 SubIdx = 0; SubIdx < 3; SubIdx++)
1244         Если (SeparatedVIDs[SubIdx] < PrevMaxVID)
1246           Объявляет — int32 OrigV = SeparatedVIDs[SubIdx];
1247           Объявляет — int32 NewV = Mesh.AppendVertex(Mesh, OrigV);
1248           Вызывает SetTangent(Mesh, NewV, (FVector3f)HoleNormals[CurBdry], HoleTanU, HoleTanV)
1249           Цикл — for (int32 UVIdx = 0; UVIdx < NumUVs; UVIdx++)
1251             Объявляет — FVector2f UV;
1252             Вызывает GetUV(Mesh, OrigV, UV, UVIdx)
1253             Вызывает SetUV(Mesh, NewV, UV, UVIdx)
1255           Записывает в SeparatedVIDs[SubIdx] значение NewV
1258       Записывает в TID значение Mesh.AppendTriangle(SeparatedVIDs[0], SeparatedVIDs[1], SeparatedVIDs[2])
1260     Если (TID > -1)
1262       Вызывает MaterialIDs->SetValue(TID, HoleMaterial)
1263       Вызывает SetVisibility(Mesh, TID, true)
1264       Вызывает SetInternal(Mesh, TID, true)
```

<a id="sym-308721"></a>

## UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0702

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 832 · function

```
UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0702(int32 VID)
```

Лямбда AST · строки 832–854

```
831 Захват лямбды — [&Mesh, SnapDistance, &VertHash, &CoincidentVerticesMap, &HashedVertices]
833 Если (HashedVertices.Contains(VID))
835   Завершает вызов без значения
838 Вызывает HashedVertices.Add(VID)
840 Объявляет — FVector3d VPos = Mesh.GetVertex(VID);
841 Объявляет — TPair<int32, double> Res = VertHash.FindNearestInRadius(VPos, SnapDistance, [&Mesh, &VPos](const int& VID)->double { return FVector3d::DistSquared(VPos, Mesh.GetVertex(VID)); });
842 Если (Res.Key != INDEX_NONE)
844   Объявляет — int32 MapTo = Res.Key;
845   Объявляет — int32* WasMapped = CoincidentVerticesMap.Find(MapTo);
846   Если (WasMapped)
848     Записывает в MapTo значение *WasMapped
850   Вызывает CoincidentVerticesMap.Add(VID, MapTo)
853 Вызывает VertHash.InsertPointUnsafe(VID, VPos)
```

<a id="sym-308722"></a>

## UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0702::__anonf7cab1ae0802

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 841 · function

```
double UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0702::__anonf7cab1ae0802(const int& VID)
```

Лямбда AST · строки 841–841

```
841 Захват лямбды — [&Mesh, &VPos]
841 Возвращает FVector3d::DistSquared(VPos, Mesh.GetVertex(VID))
```

<a id="sym-308723"></a>

## UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0902

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 871 · function

```
UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0902(int32 VID)
```

Лямбда AST · строки 871–874

```
870 Захват лямбды — [&CoincidentVerticesMap]
872 Объявляет — int32* Mapped = CoincidentVerticesMap.Find(VID);
873 Возвращает Mapped ? *Mapped : VID
```

<a id="sym-308724"></a>

## UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0a02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 877 · function

```
UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0a02(int32 A, int32 B)
```

Лямбда AST · строки 877–888

```
876 Захват лямбды — [&OpenEdges]
878 Объявляет — int32 NumRemovedPairs = 0;
879 Цикл — for (TMultiMap<int32, FPair>::TKeyIterator It = OpenEdges.CreateKeyIterator(A); It; ++It)
881   Если (It.Value().Key == B)
883     Вызывает It.RemoveCurrent()
884     Возвращает true
887 Возвращает false
```

<a id="sym-308725"></a>

## UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0b02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 890 · function

```
UE::PlanarCut::AugmentedDynamicMesh::FillHoles::__anonf7cab1ae0b02(int32 A, int32 B, int32 EID)
```

Лямбда AST · строки 890–901

```
889 Захват лямбды — [&OpenEdges, &CanonicalVID, &RemoveCanonEdge]
891 Записывает в A значение CanonicalVID(A)
892 Записывает в B значение CanonicalVID(B)
893 Если (A == B)
895   Завершает вызов без значения
897 Если (!RemoveCanonEdge(B, A))
899   Вызывает OpenEdges.Add(A, FPair(B, EID))
```

<a id="sym-308726"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::AxisAlignedFrame

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1277 · function

```
FFrame3d UE::PlanarCut::__anonf7cab1ae0c11::AxisAlignedFrame(const FPlane & Plane)
```

AST · строки 1277–1287

```
1279 Объявляет — FVector3d Origin = (FVector3d)Plane.GetOrigin();
1280 Объявляет — FVector3d Normal = (FVector3d)Plane.GetNormal();
1281 Объявляет — int32 MinIdx = UE::Geometry::MinAbsElementIndex(Normal);
1282 Объявляет — FFrame3d Frame(Origin, Normal);
1283 Объявляет — FVector3d Target(0, 0, 0);
1284 Записывает в Target[MinIdx] значение 1
1285 Вызывает Frame.ConstrainedAlignAxis(0, Target, Normal)
1286 Возвращает Frame
```

<a id="sym-308727"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1291 · function

```
void UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors(FGeometryCollection * Collection,int32 FirstGeometryIndex,bool bPropagateFromNeighbors=true)
```

AST · строки 1291–1626

```
1293 Если (FirstGeometryIndex == INDEX_NONE)
1295   Завершает вызов без значения
1298 Объявляет — auto IsUnset = [](const FLinearColor& Color) -> bool { return Color.R < 0 || Color.G < 0 || Color.B < 0 || Color.A < 0; };
1302 Объявляет — constexpr float CopyColorDistance = 1e-03f;
1304 Объявляет — int32 NumGeo = Collection->NumElements(FGeometryCollection::GeometryGroup);
1306 Если (bPropagateFromNeighbors)
1311   Объявляет — int32 StartV = Collection->VertexStart[FirstGeometryIndex];
1312   Объявляет — int32 EndV = Collection->VertexCount[FirstGeometryIndex] + StartV;
1313   Цикл — for (int32 GeoIdx = FirstGeometryIndex + 1; GeoIdx < NumGeo; ++GeoIdx)
1315     Объявляет — int32 GeoStart = Collection->VertexStart[GeoIdx];
1316     Если (GeoStart < StartV)
1318       Записывает в StartV значение GeoStart
1320     Иначе
1322       Объявляет — int32 GeoEnd = GeoStart + Collection->VertexCount[GeoIdx];
1323       Записывает в EndV значение FMath::Max(GeoEnd, EndV)
1326   Объявляет — int32 NumV = EndV - StartV;
1330   Операция — struct FLink { int32 V[2]{ -1, -1 }; float Wt = 1; FLink() {} FLink(int32 A, int32 B, float Wt) : V{ A, B }, Wt(Wt) {} static FLink Edge(int32 A, int32 B) { // Note: Currently just using constant weight (per half-edge) constexpr float EdgeWt = .5; return FLink(A, B, EdgeWt); } }
1348   Объявляет — TArray<FLink> Links;
1349   Вызывает Links.Reserve(NumV * 3)
1351   Объявляет — TArray<FVector4f> FixedColors;
1352   Объявляет — TArray<float> FixedColorWts;
1353   Вызывает FixedColors.SetNumZeroed(NumV)
1354   Вызывает FixedColorWts.SetNumZeroed(NumV)
1356   Объявляет — FVertexConnectedComponents Components(NumV);
1357   Объявляет — FVertexConnectedComponents VtxComps(NumV);
1359   Цикл — for (int32 GeoIdx = FirstGeometryIndex; GeoIdx < NumGeo; ++GeoIdx)
1361     Объявляет — int32 FStart = Collection->FaceStart[GeoIdx];
1362     Объявляет — int32 FEnd = FStart + Collection->FaceCount[GeoIdx];
1363     Цикл — for (int32 FIdx = FStart; FIdx < FEnd; ++FIdx)
1365       Объявляет — const FIntVector& Tri = Collection->Indices[FIdx];
1367       Если (IsUnset(Collection->Color[Tri[0]]))
1369         Вызывает Components.ConnectVertices(Tri.X - StartV, Tri.Y - StartV)
1370         Вызывает Components.ConnectVertices(Tri.Y - StartV, Tri.Z - StartV)
1371         Вызывает Links.Add(FLink::Edge(Tri.X - StartV, Tri.Y - StartV))
1372         Вызывает Links.Add(FLink::Edge(Tri.Y - StartV, Tri.Z - StartV))
1373         Вызывает Links.Add(FLink::Edge(Tri.Z - StartV, Tri.X - StartV))
1379   Объявляет — TArray<FTransform> GlobalTransformArray;
1380   Вызывает GeometryCollectionAlgo::GlobalMatrices(Collection->Transform, Collection->Parent, GlobalTransformArray)
1381   Объявляет — TArray<FVector3f> GlobalVertices;
1382   Вызывает GlobalVertices.SetNum(NumV)
1383   Цикл — for (int32 Idx = StartV; Idx < EndV; Idx++)
1385     Записывает в GlobalVertices[Idx - StartV] значение (FVector3f)GlobalTransformArray[Collection->BoneMap[Idx]].TransformPosition(FVector(Collection->Vertex[Idx]))
1389   Объявляет — TPointHashGrid3f<int32> VertexHash(CopyColorDistance * 4.0f, INDEX_NONE);
1390   Объявляет — TArray<int32> Neighbors;
1392   Цикл — for (int32 GeoIdx = FirstGeometryIndex; GeoIdx < NumGeo; ++GeoIdx)
1394     Объявляет — int32 GeoStart = Collection->VertexStart[GeoIdx];
1395     Объявляет — int32 GeoEnd = GeoStart + Collection->VertexCount[GeoIdx];
1396     Цикл — for (int32 Idx = GeoStart; Idx < GeoEnd; ++Idx)
1398       Объявляет — FLinearColor Color = Collection->Color[Idx];
1399       Если (IsUnset(Color))
1401         Если (Components.GetComponentSize(Idx - StartV) == 1)
1403           Записывает в Collection->Color[Idx] значение FLinearColor(AugmentedDynamicMesh::DefaultVertexColor)
1404           Переходит к следующей итерации — continue;
1406         Объявляет — FVector3f Pt = GlobalVertices[Idx - StartV];
1408         Объявляет — int32 SetID = Components.GetComponent(Idx - StartV);
1410         Вызывает Neighbors.Reset()
1411         Вызывает VertexHash.FindPointsInBall(Pt, CopyColorDistance, [&GlobalVertices, &Pt, StartV](int32 OtherIdx) { return DistanceSquared(Pt, GlobalVertices[OtherIdx - StartV]); }, Neighbors)
1415         Перебор — for (int32 NbrIdx : Neighbors)
1417           Вызывает VtxComps.ConnectVertices(Idx - StartV, NbrIdx - StartV)
1418           Вызывает Components.ConnectVertices(SetID, NbrIdx - StartV)
1420         Вызывает VertexHash.InsertPointUnsafe(Idx, Pt)
1425   Объявляет — TSet<int32> CanSolveComponents;
1428   Цикл — for (int32 GeoIdx = FirstGeometryIndex; GeoIdx < NumGeo; ++GeoIdx)
1430     Объявляет — int32 GeoStart = Collection->VertexStart[GeoIdx];
1431     Объявляет — int32 GeoEnd = GeoStart + Collection->VertexCount[GeoIdx];
1432     Цикл — for (int32 Idx = GeoStart; Idx < GeoEnd; ++Idx)
1434       Объявляет — FLinearColor Color = Collection->Color[Idx];
1435       Если (!IsUnset(Color))
1437         Объявляет — FVector3f Pt = GlobalVertices[Idx - StartV];
1438         Вызывает Neighbors.Reset()
1439         Вызывает VertexHash.FindPointsInBall(Pt, CopyColorDistance, [&GlobalVertices, &Pt, StartV](int32 OtherIdx) { return DistanceSquared(Pt, GlobalVertices[OtherIdx - StartV]); }, Neighbors)
1443         Перебор — for (int32 NbrIdx : Neighbors)
1445           Объявляет — int32 Component = Components.GetComponent(NbrIdx - StartV);
1446           Объявляет — int32 ComponentSize = Components.GetComponentSize(NbrIdx - StartV);
1447           Если (ComponentSize == 1)
1449             Записывает в Collection->Color[NbrIdx] значение Color
1451           Вызывает CanSolveComponents.Add(Component)
1452           Объявляет — int32 SharedVtx = VtxComps.GetComponent(NbrIdx - StartV);
1453           Обновляет FixedColors[SharedVtx] операцией += с FVector4f(Color.R, Color.G, Color.B, Color.A)
1454           Обновляет FixedColorWts[SharedVtx] операцией += с 1.0f
1461   Цикл — for (int32 ColorIdx = 0; ColorIdx < FixedColors.Num(); ++ColorIdx)
1463     Объявляет — float& Wt = FixedColorWts[ColorIdx];
1464     Если (Wt > 0.0f)
1466       Обновляет FixedColors[ColorIdx] операцией /= с Wt
1467       Записывает в Wt значение 1.0f
1471   Объявляет — TArray<int32> ToComponentMap;
1472   Вызывает ToComponentMap.Reserve(NumV)
1473   Объявляет — TArray<float> DiagonalWts;
1475   Объявляет — TArray<int32> ContigComponentVertices = Components.MakeContiguousComponentsArray(NumV);
1478   Цикл — for (int32 ContigStart = 0, NextStart = -1; ContigStart < NumV; ContigStart = NextStart)
1480     Объявляет — int32 ComponentID = Components.GetComponent(ContigComponentVertices[ContigStart]);
1481     Объявляет — int32 ComponentSize = Components.GetComponentSize(ComponentID);
1482     Записывает в NextStart значение ContigStart + ComponentSize
1484     Если (ComponentSize == 1)
1486       Переходит к следующей итерации — continue;
1488     Если (!CanSolveComponents.Contains(ComponentID))
1490       Переходит к следующей итерации — continue;
1493     Операция — using FSparseMatf = Eigen::SparseMatrix<float, Eigen::ColMajor>;
1494     Операция — using FMatrixTripletf = Eigen::Triplet<float>;
1495     Объявляет — std::vector<FMatrixTripletf> EntryTriplets;
1498     Вызывает ToComponentMap.Init(-1, NumV)
1499     Объявляет — int32 NumToSolve = 0;
1500     Цикл — for (int32 ContigIdx = ContigStart; ContigIdx < NextStart; ++ContigIdx)
1502       Объявляет — int32 LocalIdx = ContigComponentVertices[ContigIdx];
1503       Объявляет — int32 GlobalIdx = LocalIdx + StartV;
1504       Объявляет — int32 SharedIdx = VtxComps.GetComponent(LocalIdx);
1505       Если (FixedColorWts[SharedIdx] > 0)
1507         Объявляет — FLinearColor Color(FixedColors[SharedIdx]);
1508         Записывает в Collection->Color[GlobalIdx] значение Color
1509         Переходит к следующей итерации — continue;
1511       Если (ToComponentMap[SharedIdx] != -1)
1513         Переходит к следующей итерации — continue;
1516       Записывает в ToComponentMap[SharedIdx] значение NumToSolve
1518       Операция — ++NumToSolve
1521     Если (NumToSolve == 0)
1523       Переходит к следующей итерации — continue;
1526     Объявляет — FSparseMatf SparseMatrix(NumToSolve, NumToSolve);
1527     Объявляет — Eigen::VectorXf X[4]{ Eigen::VectorXf(NumToSolve), Eigen::VectorXf(NumToSolve), Eigen::VectorXf(NumToSolve), Eigen::VectorXf(NumToSolve) };
1528     Объявляет — Eigen::VectorXf B[4]{ Eigen::VectorXf(NumToSolve), Eigen::VectorXf(NumToSolve), Eigen::VectorXf(NumToSolve), Eigen::VectorXf(NumToSolve) };
1529     Цикл — for (int32 SubIdx = 0; SubIdx < 4; ++SubIdx)
1531       Вызывает B[SubIdx].setZero()
1533     Вызывает DiagonalWts.Reset(NumToSolve)
1534     Вызывает DiagonalWts.SetNumZeroed(NumToSolve, EAllowShrinking::No)
1537     Перебор — for (const FLink& Link : Links)
1539       Объявляет — int32 SharedA = VtxComps.GetComponent(Link.V[0]);
1540       Объявляет — int32 SharedB = VtxComps.GetComponent(Link.V[1]);
1541       Объявляет — int32 LocalA = ToComponentMap[SharedA];
1542       Объявляет — int32 LocalB = ToComponentMap[SharedB];
1543       Если (LocalA == INDEX_NONE)
1545         Если (LocalB == INDEX_NONE)
1547           Переходит к следующей итерации — continue;
1549         Вызывает Swap(SharedA, SharedB)
1550         Вызывает Swap(LocalA, LocalB)
1552       Если (LocalB == INDEX_NONE)
1554         Если (FixedColorWts[SharedB] > 0)
1556           Объявляет — FVector4f BVal = FixedColors[SharedB] * Link.Wt;
1557           Цикл — for (int32 SubIdx = 0; SubIdx < 4; ++SubIdx)
1559             Обновляет B[SubIdx][LocalA] операцией += с BVal[SubIdx]
1561           Обновляет DiagonalWts[LocalA] операцией += с Link.Wt
1564       Иначе
1566         Вызывает EntryTriplets.push_back(FMatrixTripletf(LocalA, LocalB, -Link.Wt))
1567         Вызывает EntryTriplets.push_back(FMatrixTripletf(LocalB, LocalA, -Link.Wt))
1568         Обновляет DiagonalWts[LocalA] операцией += с Link.Wt
1569         Обновляет DiagonalWts[LocalB] операцией += с Link.Wt
1572     Цикл — for (int32 Idx = 0; Idx < NumToSolve; ++Idx)
1574       Вызывает EntryTriplets.push_back(FMatrixTripletf(Idx, Idx, DiagonalWts[Idx]))
1578     Вызывает SparseMatrix.setFromTriplets(EntryTriplets.begin(), EntryTriplets.end())
1579     Вызывает SparseMatrix.makeCompressed()
1581     Объявляет — Eigen::SparseLU<FSparseMatf, Eigen::COLAMDOrdering<int>> MatrixSolver;
1582     Вызывает MatrixSolver.isSymmetric(true)
1583     Вызывает MatrixSolver.analyzePattern(SparseMatrix)
1584     Вызывает MatrixSolver.factorize(SparseMatrix)
1586     Вызывает ParallelFor(4, [&](int32 Idx) { X[Idx] = MatrixSolver.solve(B[Idx]); })
1592     Цикл — for (int32 ContigIdx = ContigStart; ContigIdx < NextStart; ++ContigIdx)
1594       Объявляет — int32 LocalIdx = ContigComponentVertices[ContigIdx];
1595       Объявляет — int32 GlobalIdx = LocalIdx + StartV;
1596       Объявляет — int32 SharedIdx = VtxComps.GetComponent(LocalIdx);
1597       Объявляет — int32 CompIdx = ToComponentMap[SharedIdx];
1598       Если (CompIdx != INDEX_NONE)
1600         Объявляет — FVector4f SolvedColor;
1601         Цикл — for (int32 SubIdx = 0; SubIdx < 4; ++SubIdx)
1604           Записывает в SolvedColor[SubIdx] значение FMath::Max(X[SubIdx][CompIdx], 0.f)
1607         Записывает в Collection->Color[GlobalIdx] значение FLinearColor(SolvedColor)
1614 Цикл — for (int32 GeoIdx = FirstGeometryIndex; GeoIdx < NumGeo; ++GeoIdx)
1616   Объявляет — int32 VStart = Collection->VertexStart[GeoIdx];
1617   Объявляет — int32 VEnd = VStart + Collection->VertexCount[GeoIdx];
1618   Цикл — for (int32 Idx = VStart; Idx < VEnd; ++Idx)
1620     Если (IsUnset(Collection->Color[Idx]))
1622       Записывает в Collection->Color[Idx] значение FLinearColor(AugmentedDynamicMesh::DefaultVertexColor)
```

<a id="sym-308728"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae0d02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1299 · function

```
bool UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae0d02(const FLinearColor& Color)
```

Лямбда AST · строки 1299–1301

```
1298 Захват лямбды — []
1300 Возвращает Color.R < 0 || Color.G < 0 || Color.B < 0 || Color.A < 0
```

<a id="sym-308729"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::FLink::FLink

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1335 · function

```
UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::FLink::FLink()
```

AST · строки 1335–1336

```
1336 Пустое тело функции.
```

<a id="sym-308730"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::FLink::FLink

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1338 · function

```
UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::FLink::FLink(int32 A,int32 B,float Wt)
```

AST · строки 1338–1339

```
1338 Инициализирует — : V{ A, B }, Wt(Wt)
1339 Пустое тело функции.
```

<a id="sym-308731"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::FLink::Edge

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1341 · function

```
FLink UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::FLink::Edge(int32 A,int32 B)
```

AST · строки 1341–1346

```
1344 Объявляет — constexpr float EdgeWt = .5;
1345 Возвращает FLink(A, B, EdgeWt)
```

<a id="sym-308732"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae0e02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1412 · function

```
UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae0e02(int32 OtherIdx)
```

Лямбда AST · строки 1412–1414

```
1411 Захват лямбды — [&GlobalVertices, &Pt, StartV]
1413 Возвращает DistanceSquared(Pt, GlobalVertices[OtherIdx - StartV])
```

<a id="sym-308733"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae0f02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1440 · function

```
UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae0f02(int32 OtherIdx)
```

Лямбда AST · строки 1440–1442

```
1439 Захват лямбды — [&GlobalVertices, &Pt, StartV]
1441 Возвращает DistanceSquared(Pt, GlobalVertices[OtherIdx - StartV])
```

<a id="sym-308734"></a>

## UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae1002

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1587 · function

```
UE::PlanarCut::__anonf7cab1ae0c11::SetUnsetColors::__anonf7cab1ae1002(int32 Idx)
```

Лямбда AST · строки 1587–1589

```
1586 Захват лямбды — [&]
1588 Записывает в X[Idx] значение MatrixSolver.solve(B[Idx])
```

<a id="sym-308735"></a>

## UE::PlanarCut::SetGeometryCollectionAttributes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1630 · function

```
void UE::PlanarCut::SetGeometryCollectionAttributes(FDynamicMesh3 & Mesh,int32 NumUVLayers)
```

Передаёт управление AugmentedDynamicMesh::Augment с аргументами Mesh, NumUVLayers. Сам вызов записан как отдельная инструкция.

AST · строки 1630–1633

```
1632 Вызывает AugmentedDynamicMesh::Augment(Mesh, NumUVLayers)
```

<a id="sym-308736"></a>

## UE::PlanarCut::ClearCustomGeometryCollectionAttributes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1635 · function

```
void UE::PlanarCut::ClearCustomGeometryCollectionAttributes(UE::Geometry::FDynamicMesh3 & Mesh)
```

AST · строки 1635–1646

```
1637 Вызывает Mesh.DiscardVertexNormals()
1639 Вызывает Mesh.Attributes()->RemoveAttribute(AugmentedDynamicMesh::ColorAttribName)
1640 Вызывает Mesh.Attributes()->RemoveAttribute(AugmentedDynamicMesh::TangentUAttribName)
1641 Вызывает Mesh.Attributes()->RemoveAttribute(AugmentedDynamicMesh::TangentVAttribName)
1642 Вызывает Mesh.Attributes()->RemoveAttribute(AugmentedDynamicMesh::VisibleAttribName)
1643 Вызывает Mesh.Attributes()->RemoveAttribute(AugmentedDynamicMesh::InternalAttribName)
1645 Вызывает AugmentedDynamicMesh::EnableUVChannels(Mesh, 0, false, true)
```

<a id="sym-308737"></a>

## UE::PlanarCut::FCellMeshes::FCellMeshes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1649 · function

```
UE::PlanarCut::FCellMeshes::FCellMeshes(int32 NumUVLayersIn,FRandomStream & RandomStream,const FPlanarCells & Cells,FAxisAlignedBox3d DomainBounds,double Grout,double ExtendDomain,bool bIncludeOutsideCell)
```

Передаёт управление Init с аргументами NumUVLayersIn, RandomStream, Cells, DomainBounds, Grout, ExtendDomain, bIncludeOutsideCell. Сам вызов записан как отдельная инструкция.

AST · строки 1649–1652

```
1651 Вызывает Init(NumUVLayersIn, RandomStream, Cells, DomainBounds, Grout, ExtendDomain, bIncludeOutsideCell)
```

<a id="sym-308738"></a>

## UE::PlanarCut::FCellMeshes::FCellMeshes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1655 · function

```
UE::PlanarCut::FCellMeshes::FCellMeshes(int32 NumUVLayersIn,const FDynamicMesh3 & SingleCutter,const FInternalSurfaceMaterials & Materials,TOptional<FTransform> Transform)
```

AST · строки 1655–1686

```
1657 Записывает в NumUVLayers значение NumUVLayersIn
1658 Вызывает SetNumCells(2)
1660 Записывает в CellMeshes[0].AugMesh значение SingleCutter
1662 Если (Transform.IsSet())
1664   Вызывает MeshTransforms::ApplyTransform(CellMeshes[0].AugMesh, FTransformSRT3d(Transform.GetValue()), true)
1668 Если (!AugmentedDynamicMesh::IsAugmented(CellMeshes[0].AugMesh))
1670   Вызывает AugmentedDynamicMesh::Augment(CellMeshes[0].AugMesh, NumUVLayers)
1672   Вызывает AugmentedDynamicMesh::SplitOverlayAttributesToPerVertex(CellMeshes[0].AugMesh)
1676 Перебор — for (int VID : CellMeshes[0].AugMesh.VertexIndicesItr())
1678   Вызывает AugmentedDynamicMesh::SetVertexColor(CellMeshes[0].AugMesh, VID, AugmentedDynamicMesh::UnsetVertexColor)
1683 Записывает в CellMeshes[1].AugMesh значение CellMeshes[0].AugMesh
1684 Записывает в OutsideCellIndex значение 1
```

<a id="sym-308739"></a>

## UE::PlanarCut::FCellMeshes::MakeOnlyPlanarGroutCell

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1691 · function

```
void UE::PlanarCut::FCellMeshes::MakeOnlyPlanarGroutCell(const FPlanarCells & Cells,FAxisAlignedBox3d DomainBounds,double Grout)
```

AST · строки 1691–1719

```
1693 Вызывает CellMeshes.Reset()
1695 Если (!ensure(Grout > 0) || !ensure(Cells.IsInfinitePlane()))
1697   Завершает вызов без значения
1700 Объявляет — float GlobalUVScale = Cells.InternalSurfaceMaterials.GlobalUVScale;
1701 Если (!ensure(GlobalUVScale > 0))
1703   Записывает в GlobalUVScale значение 1
1706 Вызывает SetNumCells(1)
1708 Объявляет — bool bNoise = Cells.InternalSurfaceMaterials.NoiseSettings.IsSet();
1710 Объявляет — double ExtendDomain = bNoise ? Cells.InternalSurfaceMaterials.NoiseSettings->Amplitude : 0;
1711 Вызывает DomainBounds.Expand(ExtendDomain)
1713 Вызывает CreateMeshesForSinglePlane(Cells, DomainBounds, bNoise, GlobalUVScale, Grout, true)
1715 Перебор — for (FCellInfo& CellInfo : CellMeshes)
1717   Вызывает AugmentedDynamicMesh::SetDefaultAttributes(CellInfo.AugMesh, Cells.InternalSurfaceMaterials.bGlobalVisibility)
```

<a id="sym-308740"></a>

## UE::PlanarCut::FCellMeshes::RemeshForNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1722 · function

```
void UE::PlanarCut::FCellMeshes::RemeshForNoise(FDynamicMesh3 & Mesh,EEdgeRefineFlags EdgeFlags,double TargetEdgeLen)
```

AST · строки 1722–1745

```
1724 Объявляет — FQueueRemesher Remesh(&Mesh);
1725 Записывает в Remesh.bPreventNormalFlips значение true
1726 Объявляет — FMeshConstraints Constraints;
1728 Перебор — for (int VID : Mesh.VertexIndicesItr())
1730   Объявляет — FVertexConstraint FullyConstrain(true, false, VID);
1731   Вызывает Constraints.SetOrUpdateVertexConstraint(VID, FullyConstrain)
1736 Объявляет — FEdgeConstraint EdgeConstraint(EdgeFlags);
1737 Перебор — for (int EID : Mesh.BoundaryEdgeIndicesItr())
1739   Вызывает Constraints.SetOrUpdateEdgeConstraint(EID, EdgeConstraint)
1741 Вызывает Remesh.SetExternalConstraints(Constraints)
1742 Вызывает Remesh.SetTargetEdgeLength(TargetEdgeLen)
1743 Вызывает Remesh.Precompute()
1744 Вызывает Remesh.FastestRemesh()
```

<a id="sym-308741"></a>

## UE::PlanarCut::FCellMeshes::NoiseDisplacement

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1748 · function

```
FVector3d UE::PlanarCut::FCellMeshes::NoiseDisplacement(const FVector3d & Pos,const FNoiseSettings & Settings)
```

AST · строки 1748–1751

```
1750 Возвращает FVector3d(Settings.NoiseVector(FVector(Pos), NoiseOffsets))
```

<a id="sym-308742"></a>

## UE::PlanarCut::FCellMeshes::ApplyNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1754 · function

```
void UE::PlanarCut::FCellMeshes::ApplyNoise(FDynamicMesh3 & Mesh,FVector3d Normal,const FNoiseSettings & Settings,bool bProjectBoundariesToNormal)
```

AST · строки 1754–1774

```
1756 Объявляет — double Amplitude = (double)Settings.Amplitude;
1757 Объявляет — double Frequency = (double)Settings.Frequency;
1758 Объявляет — int32 Octaves = Settings.Octaves;
1759 Объявляет — FVector3d Z = Normal * Amplitude;
1761 Перебор — for (int VID : Mesh.VertexIndicesItr())
1763   Объявляет — FVector3d Pos = Mesh.GetVertex(VID);
1764   Объявляет — FVector3d Displacement = NoiseDisplacement(Pos, Settings);
1765   Если (bProjectBoundariesToNormal || !Mesh.IsBoundaryVertex(VID))
1768     Записывает в Displacement значение Normal * Displacement.Dot(Normal)
1772   Вызывает Mesh.SetVertex(VID, Pos + Displacement)
```

<a id="sym-308743"></a>

## UE::PlanarCut::FCellMeshes::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1777 · function

```
void UE::PlanarCut::FCellMeshes::Init(int32 NumUVLayersIn,FRandomStream & RandomStream,const FPlanarCells & Cells,FAxisAlignedBox3d DomainBounds,double Grout,double ExtendDomain,bool bIncludeOutsideCell)
```

AST · строки 1777–1835

```
1779 Записывает в NumUVLayers значение NumUVLayersIn
1780 Вызывает InitEmpty(RandomStream)
1782 Объявляет — float GlobalUVScale = Cells.InternalSurfaceMaterials.GlobalUVScale;
1783 Если (!ensure(GlobalUVScale > 0))
1785   Записывает в GlobalUVScale значение 1
1788 Объявляет — int NumCells = Cells.NumCells;
1789 Объявляет — bool bHasGroutCell = Grout > 0;
1790 Если (bIncludeOutsideCell && !Cells.IsInfinitePlane())
1792   Записывает в OutsideCellIndex значение NumCells
1793   Операция — NumCells++
1796 Вызывает SetNumCells(NumCells)
1798 Объявляет — bool bNoise = Cells.InternalSurfaceMaterials.NoiseSettings.IsSet();
1799 Если (bNoise)
1801   Обновляет ExtendDomain операцией += с Cells.InternalSurfaceMaterials.NoiseSettings->Amplitude
1803 Вызывает DomainBounds.Expand(ExtendDomain)
1806 Если (Cells.IsInfinitePlane())
1808   Вызывает CreateMeshesForSinglePlane(Cells, DomainBounds, bNoise, GlobalUVScale, Grout, false)
1810 Иначе
1812   Если (!bNoise)
1814     Вызывает CreateMeshesForBoundedPlanesWithoutNoise(NumCells, Cells, DomainBounds, bNoise, GlobalUVScale)
1816   Иначе
1818     Вызывает CreateMeshesForBoundedPlanesWithNoise(NumCells, Cells, DomainBounds, bNoise, GlobalUVScale)
1820   Вызывает ApplyGeneralGrout(Grout)
1831 Перебор — for (FCellInfo& CellInfo : CellMeshes)
1833   Вызывает AugmentedDynamicMesh::SetDefaultAttributes(CellInfo.AugMesh, Cells.InternalSurfaceMaterials.bGlobalVisibility)
```

<a id="sym-308744"></a>

## UE::PlanarCut::FCellMeshes::ApplyGeneralGrout

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1838 · function

```
void UE::PlanarCut::FCellMeshes::ApplyGeneralGrout(double Grout)
```

AST · строки 1838–1897

```
1840 Если (Grout <= 0)
1842   Завершает вызов без значения
1846 Цикл — for (int MeshIdx = 0; MeshIdx < CellMeshes.Num(); MeshIdx++)
1848   Если (MeshIdx == OutsideCellIndex)
1850     Переходит к следующей итерации — continue;
1853   Объявляет — FDynamicMesh3& Mesh = CellMeshes[MeshIdx].AugMesh;
1855   Объявляет — FVector3d VertexCentroid(0, 0, 0);
1856   Перебор — for (FVector3d V : Mesh.VerticesItr())
1858     Обновляет VertexCentroid операцией += с V
1860   Обновляет VertexCentroid операцией /= с (double)Mesh.VertexCount()
1861   Объявляет — FAxisAlignedBox3d Bounds = Mesh.GetBounds(true);
1862   Объявляет — double BoundsSize = Bounds.MaxDim();
1867   Объявляет — double ScaleFactor = (BoundsSize - Grout * .5) / BoundsSize;
1868   Если (ScaleFactor < FMathd::ZeroTolerance * 1000)
1871     Вызывает Mesh.Clear()
1872     Вызывает AugmentedDynamicMesh::Augment(Mesh, NumUVLayers)
1874   Иначе
1876     Вызывает MeshTransforms::Scale(Mesh, FVector3d::One() * ScaleFactor, VertexCentroid)
1881 Если (OutsideCellIndex != -1)
1883   Объявляет — FDynamicMesh3& OutsideMesh = CellMeshes[OutsideCellIndex].AugMesh;
1884   Вызывает OutsideMesh.Clear()
1885   Вызывает AugmentedDynamicMesh::Augment(OutsideMesh, NumUVLayers)
1886   Объявляет — FDynamicMeshEditor OutsideMeshEditor(&OutsideMesh);
1887   Цикл — for (int MeshIdx = 0; MeshIdx < CellMeshes.Num(); MeshIdx++)
1889     Если (MeshIdx == OutsideCellIndex)
1891       Переходит к следующей итерации — continue;
1893     Объявляет — FMeshIndexMappings IndexMaps;
1894     Вызывает OutsideMeshEditor.AppendMesh(&CellMeshes[MeshIdx].AugMesh, IndexMaps)
```

<a id="sym-308745"></a>

## UE::PlanarCut::FCellMeshes::AppendMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1900 · function

```
void UE::PlanarCut::FCellMeshes::AppendMesh(FDynamicMesh3 & Base,FDynamicMesh3 & ToAppend,bool bFlipped)
```

AST · строки 1900–1917

```
1902 Объявляет — FDynamicMeshEditor Editor(&Base);
1903 Объявляет — FMeshIndexMappings Mapping;
1904 Вызывает Editor.AppendMesh(&ToAppend, Mapping)
1905 Если (bFlipped)
1907   Перебор — for (int TID : ToAppend.TriangleIndicesItr())
1909     Вызывает Base.ReverseTriOrientation(Mapping.GetNewTriangle(TID))
1911   Перебор — for (int VID : ToAppend.VertexIndicesItr())
1913     Объявляет — int BaseVID = Mapping.GetNewVertex(VID);
1914     Вызывает Base.SetVertexNormal(BaseVID, -Base.GetVertexNormal(BaseVID))
```

<a id="sym-308746"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithoutNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 1922 · function

```
void UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithoutNoise(int NumCells,const FPlanarCells & Cells,const FAxisAlignedBox3d & DomainBounds,bool bNoise,double GlobalUVScale)
```

AST · строки 1922–2029

```
1924 Цикл — for (int32 PlaneIdx = 0; PlaneIdx < Cells.PlaneCells.Num(); PlaneIdx++)
1926   Объявляет — const TPair<int32, int32>& CellPair = Cells.PlaneCells[PlaneIdx];
1927   Объявляет — FDynamicMesh3* Meshes[2]{ &CellMeshes[CellPair.Key].AugMesh, nullptr };
1928   Объявляет — int32 OtherCell = CellPair.Value < 0 ? OutsideCellIndex : CellPair.Value;
1929   Объявляет — int NumMeshes = OtherCell < 0 ? 1 : 2;
1930   Если (NumMeshes == 2)
1932     Записывает в Meshes[1] значение &CellMeshes[OtherCell].AugMesh
1935   Объявляет — const TArray<int>& PlaneBoundary = Cells.PlaneBoundaries[PlaneIdx];
1936   Объявляет — FVector3f Normal(Cells.Planes[PlaneIdx].GetNormal());
1937   Объявляет — FFrame3d PlaneFrame = AxisAlignedFrame(Cells.Planes[PlaneIdx]);
1938   Объявляет — FVertexInfo PlaneVertInfo;
1939   Записывает в PlaneVertInfo.bHaveC значение true
1940   Записывает в PlaneVertInfo.bHaveUV значение false
1941   Записывает в PlaneVertInfo.bHaveN значение true
1942   Объявляет — int VertStart[2]{ -1, -1 };
1943   Цикл — for (int MeshIdx = 0; MeshIdx < NumMeshes; MeshIdx++)
1945     Записывает в PlaneVertInfo.Normal значение Normal
1946     Если (MeshIdx == 1 && OtherCell != OutsideCellIndex)
1948       Обновляет PlaneVertInfo.Normal операцией *= с -1.0f
1950     Записывает в VertStart[MeshIdx] значение Meshes[MeshIdx]->MaxVertexID()
1951     Объявляет — FVector2f MinUV(FMathf::MaxReal, FMathf::MaxReal);
1952     Перебор — for (int BoundaryVertex : PlaneBoundary)
1954       Объявляет — FVector3d Position = FVector3d(Cells.PlaneBoundaryVertices[BoundaryVertex]);
1955       Объявляет — FVector2f UV = FVector2f(PlaneFrame.ToPlaneUV(Position));
1956       Записывает в MinUV.X значение FMathf::Min(UV.X, MinUV.X)
1957       Записывает в MinUV.Y значение FMathf::Min(UV.Y, MinUV.Y)
1959     Перебор — for (int BoundaryVertex : PlaneBoundary)
1961       Записывает в PlaneVertInfo.Position значение FVector3d(Cells.PlaneBoundaryVertices[BoundaryVertex])
1962       Объявляет — FVector2f UV = (FVector2f(PlaneFrame.ToPlaneUV(PlaneVertInfo.Position)) - MinUV) * static_cast<float>(GlobalUVScale);
1963       Объявляет — int VID = Meshes[MeshIdx]->AppendVertex(PlaneVertInfo);
1964       Вызывает AugmentedDynamicMesh::SetVertexColor(*Meshes[MeshIdx], VID, AugmentedDynamicMesh::UnsetVertexColor)
1965       Вызывает AugmentedDynamicMesh::SetAllUV(*Meshes[MeshIdx], VID, UV, NumUVLayers)
1969   Объявляет — int MID = PlaneToMaterial(PlaneIdx);
1970   Если (Cells.AssumeConvexCells)
1973     Цикл — for (int V0 = 0, V1 = 1, V2 = 2; V2 < PlaneBoundary.Num(); V1 = V2++)
1975       Цикл — for (int MeshIdx = 0; MeshIdx < NumMeshes; MeshIdx++)
1977         Объявляет — int Offset = VertStart[MeshIdx];
1978         Объявляет — FIndex3i Tri(V0 + Offset, V1 + Offset, V2 + Offset);
1979         Если (MeshIdx == 1 && OtherCell != OutsideCellIndex)
1981           Вызывает Swap(Tri.B, Tri.C)
1983         Объявляет — int TID = Meshes[MeshIdx]->AppendTriangle(Tri);
1984         Если (ensure(TID > -1))
1986           Вызывает Meshes[MeshIdx]->Attributes()->GetMaterialID()->SetNewValue(TID, MID)
1991   Иначе
1994     Объявляет — FPolygon2f Polygon;
1995     Цикл — for (int V = 0; V < PlaneBoundary.Num(); V++)
1997       Объявляет — FVector2f UV;
1998       Вызывает AugmentedDynamicMesh::GetUV(*Meshes[0], VertStart[0] + V, UV, 0)
1999       Вызывает Polygon.AppendVertex(UV)
2002     Объявляет — FGeneralPolygon2f GeneralPolygon(Polygon);
2003     Объявляет — FConstrainedDelaunay2f Triangulation;
2004     Записывает в Triangulation.FillRule значение FConstrainedDelaunay2f::EFillRule::NonZero
2005     Вызывает Triangulation.Add(GeneralPolygon)
2006     Вызывает Triangulation.Triangulate()
2008     Цикл — for (int MeshIdx = 0; MeshIdx < NumMeshes; MeshIdx++)
2010       Объявляет — int Offset = VertStart[MeshIdx];
2011       Перебор — for (FIndex3i Triangle : Triangulation.Triangles)
2013         Обновляет Triangle.A операцией += с Offset
2014         Обновляет Triangle.B операцией += с Offset
2015         Обновляет Triangle.C операцией += с Offset
2016         Если (MeshIdx == 1 && OtherCell != OutsideCellIndex)
2018           Вызывает Swap(Triangle.B, Triangle.C)
2020         Объявляет — int TID = Meshes[MeshIdx]->AppendTriangle(Triangle);
2021         Если (ensure(TID > -1))
2023           Вызывает Meshes[MeshIdx]->Attributes()->GetMaterialID()->SetNewValue(TID, MID)
```

<a id="sym-308747"></a>

## UE::PlanarCut::FCellMeshes::GetSafeNoiseSpacing

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2032 · function

```
double UE::PlanarCut::FCellMeshes::GetSafeNoiseSpacing(float SurfaceArea,float TargetSpacing)
```

AST · строки 2032–2044

```
2034 Объявляет — double MaxVerts = 1000000;
2035 Объявляет — double MinEdgeLen = FMathd::Sqrt((double)SurfaceArea / MaxVerts);
2036 Объявляет — double Spacing = FMath::Max3(.001, MinEdgeLen, (double)TargetSpacing);
2037 Если (Spacing > TargetSpacing)
2039   Вызывает UE_LOGF(LogPlanarCut, Warning, "Requested spacing of noise points (surface resolution) of %f would require too many added vertices; Using %f instead.", TargetSpacing, Spacing)
2043 Возвращает Spacing
```

<a id="sym-308748"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2046 · function

```
void UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise(int NumCells,const FPlanarCells & Cells,const FAxisAlignedBox3d & DomainBounds,bool bNoise,double GlobalUVScale)
```

AST · строки 2046–2399

```
2048 Объявляет — TArray<FDynamicMesh3> PlaneMeshes;
2049 Вызывает PlaneMeshes.SetNum(Cells.Planes.Num())
2050 Объявляет — FName OriginalPositionAttribute = "OriginalPosition";
2051 Перебор — for (FDynamicMesh3& PlaneMesh : PlaneMeshes)
2053   Вызывает AugmentedDynamicMesh::EnableUVChannels(PlaneMesh, NumUVLayers)
2054   Вызывает PlaneMesh.EnableVertexNormals(FVector3f::UnitZ())
2055   Вызывает PlaneMesh.EnableAttributes()
2056   Вызывает PlaneMesh.Attributes()->EnableMaterialID()
2057   Вызывает PlaneMesh.Attributes()->AttachAttribute(OriginalPositionAttribute, new TDynamicMeshVertexAttribute<double, 3>(&PlaneMesh))
2060 Операция — struct FPlaneIdxAndFlip { int32 PlaneIdx; bool bIsFlipped; }
2065 Объявляет — TArray<TArray<FPlaneIdxAndFlip>> CellPlanes;
2066 Вызывает CellPlanes.SetNum(NumCells)
2068 Цикл — for (int32 PlaneIdx = 0; PlaneIdx < Cells.PlaneCells.Num(); PlaneIdx++)
2070   Объявляет — const TPair<int32, int32>& CellPair = Cells.PlaneCells[PlaneIdx];
2071   Объявляет — int32 OtherCell = CellPair.Value < 0 ? OutsideCellIndex : CellPair.Value;
2072   Если (ensure(CellPlanes.IsValidIndex(CellPair.Key)))
2074     Вызывает CellPlanes[CellPair.Key].Add({ PlaneIdx, false })
2076   Если (CellPlanes.IsValidIndex(OtherCell))
2078     Вызывает CellPlanes[OtherCell].Add({ PlaneIdx, true })
2083 Объявляет — float TotalArea = 0;
2084 Цикл — for (int32 PlaneIdx = 0; PlaneIdx < Cells.Planes.Num(); PlaneIdx++)
2086   Объявляет — const TArray<int>& PlaneBoundary = Cells.PlaneBoundaries[PlaneIdx];
2087   Объявляет — const FVector& V0 = Cells.PlaneBoundaryVertices[PlaneBoundary[0]];
2088   Объявляет — FVector AreaVec = FVector::ZeroVector;
2089   Цикл — for (int32 V1Idx = 1, V2Idx = 2; V2Idx < PlaneBoundary.Num(); V1Idx = V2Idx++)
2091     Объявляет — const FVector& V1 = Cells.PlaneBoundaryVertices[PlaneBoundary[V1Idx]];
2092     Объявляет — const FVector& V2 = Cells.PlaneBoundaryVertices[PlaneBoundary[V2Idx]];
2093     Обновляет AreaVec операцией += с (V1 - V0) ^ (V2 - V1)
2095   Обновляет TotalArea операцией += с static_cast<float>(AreaVec.Size())
2097 Объявляет — double Spacing = GetSafeNoiseSpacing(TotalArea, Cells.InternalSurfaceMaterials.NoiseSettings->PointSpacing);
2099 Вызывает ParallelFor(Cells.Planes.Num(), [this, OriginalPositionAttribute, &PlaneMeshes, &Cells, GlobalUVScale, Spacing](int32 PlaneIdx) { FDynamicMesh3& Mesh = PlaneMeshes[PlaneIdx]; const TArray<int>& PlaneBoundary = Cells.PlaneBoundaries[PlaneIdx]; FVector3f Normal(Cells.Planes[PlaneIdx].GetNormal()); FFrame3d PlaneFrame(Cells.Planes[PlaneIdx]); FVertexInfo PlaneVertInfo; PlaneVertInfo.bHaveC = true; PlaneVertInfo.bHaveUV = false; PlaneVertInfo.bHaveN = true; PlaneVertInfo.Normal = Normal; // UVs will be set below, after noise is added // UnsetVertexColor will be set below FPolygon2d Polygon; for (int BoundaryVertex : PlaneBoundary) { PlaneVertInfo.Position = FVector3d(Cells.PlaneBoundaryVertices[BoundaryVertex]); Polygon.AppendVertex(PlaneFrame.ToPlaneUV(PlaneVertInfo.Position)); Mesh.AppendVertex(PlaneVertInfo); } // we do a CDT here to give a slightly better start to remeshing; we could try simple ear clipping instead FGeneralPolygon2d GeneralPolygon(Polygon); FConstrainedDelaunay2d Triangulation; Triangulation.FillRule = FConstrainedDelaunay2d::EFillRule::NonZero; Triangulation.Add(GeneralPolygon); Triangulation.Triangulate(); if (Triangulation.Triangles.Num() == 0) // fall back to ear clipping if the triangulation came back empty { PolygonTriangulation::TriangulateSimplePolygon(Polygon.GetVertices(), Triangulation.Triangles, false); } if (ensure(Triangulation.Triangles.Num() > 0)) { int MID = PlaneToMaterial(PlaneIdx); for (FIndex3i Triangle : Triangulation.Triangles) { int TID = Mesh.AppendTriangle(Triangle); if (ensure(TID > -1)) { Mesh.Attributes()->GetMaterialID()->SetNewValue(TID, MID); } } RemeshForNoise(Mesh, EEdgeRefineFlags::SplitsOnly, Spacing); TDynamicMeshVertexAttribute<double, 3>* OriginalPosns = static_cast<TDynamicMeshVertexAttribute<double, 3>*>(Mesh.Attributes()->GetAttachedAttribute(OriginalPositionAttribute)); for (int VID : Mesh.VertexIndicesItr()) { OriginalPosns->SetValue(VID, Mesh.GetVertex(VID)); } ApplyNoise(Mesh, FVector3d(Normal), Cells.InternalSurfaceMaterials.NoiseSettings.GetValue()); FMeshNormals::QuickComputeVertexNormals(Mesh); } }, EParallelForFlags::None)
2156 Цикл — for (int CellIdx = 0; CellIdx < NumCells; CellIdx++)
2158   Объявляет — FCellInfo& CellInfo = CellMeshes[CellIdx];
2159   Объявляет — FDynamicMesh3& Mesh = CellInfo.AugMesh;
2160   Вызывает Mesh.Attributes()->AttachAttribute(OriginalPositionAttribute, new TDynamicMeshVertexAttribute<double, 3>(&Mesh))
2161   Объявляет — bool bFlipForOutsideCell = CellIdx == OutsideCellIndex;
2162   Перебор — for (FPlaneIdxAndFlip PlaneInfo : CellPlanes[CellIdx])
2164     Вызывает AppendMesh(Mesh, PlaneMeshes[PlaneInfo.PlaneIdx], PlaneInfo.bIsFlipped ^ bFlipForOutsideCell)
2171 Объявляет — TPointHashGrid3d<FIndex2i> MeshesVertices(FMathd::ZeroTolerance * 1000, FIndex2i::Invalid());
2172 Цикл — for (int CellIdx = 0; CellIdx < NumCells; CellIdx++)
2174   Объявляет — FCellInfo& CellInfo = CellMeshes[CellIdx];
2175   Объявляет — FDynamicMesh3& Mesh = CellInfo.AugMesh;
2176   Перебор — for (int VID : Mesh.VertexIndicesItr())
2178     Вызывает MeshesVertices.InsertPointUnsafe(FIndex2i(CellIdx, VID), Mesh.GetVertex(VID))
2183 Объявляет — TArray<bool> CellUnmoved;
2183 Вызывает CellUnmoved.Init(false, NumCells)
2184 Объявляет — const int MaxIters = 10;
2185 Цикл — for (int Iters = 0; Iters < MaxIters; Iters++)
2187   Операция — struct FUpdate { FIndex2i Tris; TArray<FIndex2i> IDs; FUpdate(int TriA = -1, int TriB = -1) : Tris(TriA, TriB) {} }
2196   Объявляет — TArray<TArray<FUpdate>> Updates;
2196   Вызывает Updates.SetNum(NumCells)
2197   Объявляет — bool bAnyUpdatesNeeded = false;
2198   Цикл — for (int CellIdx = 0; CellIdx < NumCells; CellIdx++)
2200     Если (CellUnmoved[CellIdx])
2203       Переходит к следующей итерации — continue;
2205     Объявляет — FDynamicMesh3& Mesh = CellMeshes[CellIdx].AugMesh;
2206     Объявляет — FDynamicMeshAABBTree3 CellTree(&Mesh, true);
2207     Объявляет — MeshIntersection::FIntersectionsQueryResult Intersections = CellTree.FindAllSelfIntersections(true);
2208     Перебор — for (MeshIntersection::FSegmentIntersection& Seg : Intersections.Segments)
2211       Объявляет — FIndex3i Tri[2]{ Mesh.GetTriangle(Seg.TriangleID[0]), Mesh.GetTriangle(Seg.TriangleID[1]) };
2212       Объявляет — int MatchedVertices = 0;
2213       Цикл — for (int T0SubIdx = 0; T0SubIdx < 3; T0SubIdx++)
2215         Объявляет — FVector3d V0 = Mesh.GetVertex(Tri[0][T0SubIdx]);
2216         Цикл — for (int T1SubIdx = 0; T1SubIdx < 3; T1SubIdx++)
2218           Объявляет — FVector3d V1 = Mesh.GetVertex(Tri[1][T1SubIdx]);
2219           Если (DistanceSquared(V0, V1) < FMathd::ZeroTolerance)
2221             Операция — MatchedVertices++
2222             Выходит из ближайшего цикла или switch — break;
2228       Если (MatchedVertices < 1)
2230         Записывает в bAnyUpdatesNeeded значение true
2231         Объявляет — FUpdate& Update = Updates[CellIdx].Emplace_GetRef(Seg.TriangleID[0], Seg.TriangleID[1]);
2232         Цикл — for (int TriIdx = 0; TriIdx < 2; TriIdx++)
2234           Цикл — for (int VSubIdx = 0; VSubIdx < 3; VSubIdx++)
2236             Объявляет — int VIdx = Tri[TriIdx][VSubIdx];
2237             Объявляет — FVector3d P = Mesh.GetVertex(VIdx);
2238             Объявляет — FIndex2i IDs(CellIdx, VIdx);
2239             Вызывает MeshesVertices.FindPointsInBall(P, FMathd::ZeroTolerance, [this, P](FIndex2i IDs) { FVector3d Pos = CellMeshes[IDs.A].AugMesh.GetVertex(IDs.B); return DistanceSquared(P, Pos); }, Update.IDs)
2249   Если (!bAnyUpdatesNeeded)
2251     Выходит из ближайшего цикла или switch — break;
2253   Цикл — for (int CellIdx = 0; CellIdx < NumCells; CellIdx++)
2255     Записывает в CellUnmoved[CellIdx] значение true
2259   Цикл — for (int CellIdx = 0; CellIdx < NumCells; CellIdx++)
2261     Объявляет — FDynamicMesh3& Mesh = CellMeshes[CellIdx].AugMesh;
2262     Объявляет — TDynamicMeshVertexAttribute<double, 3>* OriginalPosns = static_cast<TDynamicMeshVertexAttribute<double, 3>*>(Mesh.Attributes()->GetAttachedAttribute(OriginalPositionAttribute));
2264     Объявляет — auto InterpVert = [&Mesh, &OriginalPosns](int VID, double t) { FVector3d OrigPos, NoisePos; OriginalPosns->GetValue(VID, OrigPos); NoisePos = Mesh.GetVertex(VID); return UE::Geometry::Lerp(OrigPos, NoisePos, t); };
2271     Объявляет — auto InterpTri = [&Mesh, &InterpVert](int TID, double t) { FIndex3i TriVIDs = Mesh.GetTriangle(TID); FTriangle3d Tri; for (int i = 0; i < 3; i++) { Tri.V[i] = InterpVert(TriVIDs[i], t); } return Tri; };
2281     Объявляет — auto TestIntersection = [&InterpTri](int TIDA, int TIDB, double t) { FIntrTriangle3Triangle3d TriTri(InterpTri(TIDA, t), InterpTri(TIDB, t)); return TriTri.Find(); };
2287     Перебор — for (FUpdate& Update : Updates[CellIdx])
2289       Объявляет — double tsafe = 0;
2290       Объявляет — double tbad = 1;
2291       Если (!TestIntersection(Update.Tris.A, Update.Tris.B, tbad))
2293         Переходит к следующей итерации — continue;
2295       Цикл — for (int SearchSteps = 0; SearchSteps < 4; SearchSteps++)
2297         Объявляет — double tmid = (tsafe + tbad) * .5;
2298         Если (TestIntersection(Update.Tris.A, Update.Tris.B, tmid))
2300           Записывает в tbad значение tmid
2302         Иначе
2304           Записывает в tsafe значение tmid
2307       Записывает в CellUnmoved[CellIdx] значение false
2308       Перебор — for (FIndex2i IDs : Update.IDs)
2310         Объявляет — FVector3d OldPos = CellMeshes[IDs.A].AugMesh.GetVertex(IDs.B);
2311         Объявляет — FVector3d NewPos;
2312         Если (IDs.A == CellIdx)
2314           Записывает в NewPos значение InterpVert(IDs.B, tsafe)
2315           Вызывает Mesh.SetVertex(IDs.B, NewPos)
2317         Иначе
2319           Записывает в CellUnmoved[IDs.A] значение false
2320           Объявляет — FDynamicMesh3& OtherMesh = CellMeshes[IDs.A].AugMesh;
2321           Объявляет — TDynamicMeshVertexAttribute<double, 3>* OtherOriginalPosns = static_cast<TDynamicMeshVertexAttribute<double, 3>*>(OtherMesh.Attributes()->GetAttachedAttribute(OriginalPositionAttribute));
2323           Объявляет — FVector3d OrigPos;
2324           Вызывает OtherOriginalPosns->GetValue(IDs.B, OrigPos)
2325           Записывает в NewPos значение UE::Geometry::Lerp(OrigPos, OldPos, tsafe)
2326           Вызывает OtherMesh.SetVertex(IDs.B, NewPos)
2328         Вызывает MeshesVertices.UpdatePoint(IDs, OldPos, NewPos)
2336 Цикл — for (int CellIdx = 0; CellIdx < NumCells; CellIdx++)
2338   Объявляет — FCellInfo& CellInfo = CellMeshes[CellIdx];
2339   Объявляет — FDynamicMesh3& Mesh = CellInfo.AugMesh;
2340   Вызывает Mesh.Attributes()->RemoveAttribute(OriginalPositionAttribute)
2341   Перебор — for (int VID : Mesh.VertexIndicesItr())
2343     Вызывает AugmentedDynamicMesh::SetVertexColor(Mesh, VID, AugmentedDynamicMesh::UnsetVertexColor)
2348 Объявляет — TArray<FVector2f> PlaneMinUVs;
2348 Вызывает PlaneMinUVs.Init(FVector2f(FMathf::MaxReal, FMathf::MaxReal), Cells.Planes.Num())
2349 Объявляет — TArray<FFrame3d> PlaneFrames;
2349 Вызывает PlaneFrames.Reserve(Cells.Planes.Num())
2350 Цикл — for (int PlaneIdx = 0; PlaneIdx < Cells.Planes.Num(); PlaneIdx++)
2352   Вызывает PlaneFrames.Add(AxisAlignedFrame(Cells.Planes[PlaneIdx]))
2355 Перебор — for (FCellInfo& CellInfo : CellMeshes)
2357   Объявляет — FDynamicMesh3& Mesh = CellInfo.AugMesh;
2358   Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = Mesh.Attributes()->GetMaterialID();
2360   Перебор — for (int TID : Mesh.TriangleIndicesItr())
2362     Объявляет — int PlaneIdx = MaterialToPlane(MaterialIDs->GetValue(TID));
2363     Если (PlaneIdx > -1)
2365       Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
2366       Цикл — for (int Idx = 0; Idx < 3; Idx++)
2368         Объявляет — FVector2f UV = FVector2f(PlaneFrames[PlaneIdx].ToPlaneUV(Mesh.GetVertex(Tri[Idx])));
2369         Объявляет — FVector2f& MinUV = PlaneMinUVs[PlaneIdx];
2370         Записывает в MinUV.X значение FMathf::Min(UV.X, MinUV.X)
2371         Записывает в MinUV.Y значение FMathf::Min(UV.Y, MinUV.Y)
2377 Перебор — for (FCellInfo& CellInfo : CellMeshes)
2379   Объявляет — FDynamicMesh3& Mesh = CellInfo.AugMesh;
2380   Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = Mesh.Attributes()->GetMaterialID();
2382   Перебор — for (int TID : Mesh.TriangleIndicesItr())
2384     Объявляет — int PlaneIdx = MaterialToPlane(MaterialIDs->GetValue(TID));
2385     Если (PlaneIdx > -1)
2387       Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
2388       Цикл — for (int Idx = 0; Idx < 3; Idx++)
2390         Объявляет — FVector2f UV = ((FVector2f)PlaneFrames[PlaneIdx].ToPlaneUV(Mesh.GetVertex(Tri[Idx])) - PlaneMinUVs[PlaneIdx]) * static_cast<float>(GlobalUVScale);
2391         Цикл — for (int UVLayerIdx = 0; UVLayerIdx < NumUVLayers; UVLayerIdx++)
2393           Вызывает AugmentedDynamicMesh::SetUV(Mesh, Tri[Idx], UV, UVLayerIdx)
```

<a id="sym-308749"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1102

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2100 · function

```
UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1102(int32 PlaneIdx)
```

Лямбда AST · строки 2100–2154

```
2099 Захват лямбды — [this, OriginalPositionAttribute, &PlaneMeshes, &Cells, GlobalUVScale, Spacing]
2101 Объявляет — FDynamicMesh3& Mesh = PlaneMeshes[PlaneIdx];
2102 Объявляет — const TArray<int>& PlaneBoundary = Cells.PlaneBoundaries[PlaneIdx];
2103 Объявляет — FVector3f Normal(Cells.Planes[PlaneIdx].GetNormal());
2104 Объявляет — FFrame3d PlaneFrame(Cells.Planes[PlaneIdx]);
2105 Объявляет — FVertexInfo PlaneVertInfo;
2106 Записывает в PlaneVertInfo.bHaveC значение true
2107 Записывает в PlaneVertInfo.bHaveUV значение false
2108 Записывает в PlaneVertInfo.bHaveN значение true
2109 Записывает в PlaneVertInfo.Normal значение Normal
2113 Объявляет — FPolygon2d Polygon;
2114 Перебор — for (int BoundaryVertex : PlaneBoundary)
2116   Записывает в PlaneVertInfo.Position значение FVector3d(Cells.PlaneBoundaryVertices[BoundaryVertex])
2117   Вызывает Polygon.AppendVertex(PlaneFrame.ToPlaneUV(PlaneVertInfo.Position))
2118   Вызывает Mesh.AppendVertex(PlaneVertInfo)
2122 Объявляет — FGeneralPolygon2d GeneralPolygon(Polygon);
2123 Объявляет — FConstrainedDelaunay2d Triangulation;
2124 Записывает в Triangulation.FillRule значение FConstrainedDelaunay2d::EFillRule::NonZero
2125 Вызывает Triangulation.Add(GeneralPolygon)
2126 Вызывает Triangulation.Triangulate()
2127 Если (Triangulation.Triangles.Num() == 0)
2129   Вызывает PolygonTriangulation::TriangulateSimplePolygon(Polygon.GetVertices(), Triangulation.Triangles, false)
2131 Если (ensure(Triangulation.Triangles.Num() > 0))
2133   Объявляет — int MID = PlaneToMaterial(PlaneIdx);
2134   Перебор — for (FIndex3i Triangle : Triangulation.Triangles)
2136     Объявляет — int TID = Mesh.AppendTriangle(Triangle);
2137     Если (ensure(TID > -1))
2139       Вызывает Mesh.Attributes()->GetMaterialID()->SetNewValue(TID, MID)
2143   Вызывает RemeshForNoise(Mesh, EEdgeRefineFlags::SplitsOnly, Spacing)
2144   Объявляет — TDynamicMeshVertexAttribute<double, 3>* OriginalPosns = static_cast<TDynamicMeshVertexAttribute<double, 3>*>(Mesh.Attributes()->GetAttachedAttribute(OriginalPositionAttribute));
2146   Перебор — for (int VID : Mesh.VertexIndicesItr())
2148     Вызывает OriginalPosns->SetValue(VID, Mesh.GetVertex(VID))
2150   Вызывает ApplyNoise(Mesh, FVector3d(Normal), Cells.InternalSurfaceMaterials.NoiseSettings.GetValue())
2152   Вызывает FMeshNormals::QuickComputeVertexNormals(Mesh)
```

<a id="sym-308750"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::FUpdate::FUpdate

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2191 · function

```
UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::FUpdate::FUpdate(int TriA=-1,int TriB=-1)
```

AST · строки 2191–2192

```
2191 Инициализирует — : Tris(TriA, TriB)
2192 Пустое тело функции.
```

<a id="sym-308751"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1202

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2240 · function

```
UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1202(FIndex2i IDs)
```

Лямбда AST · строки 2240–2243

```
2239 Захват лямбды — [this, P]
2241 Объявляет — FVector3d Pos = CellMeshes[IDs.A].AugMesh.GetVertex(IDs.B);
2242 Возвращает DistanceSquared(P, Pos)
```

<a id="sym-308752"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1302

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2265 · function

```
UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1302(int VID, double t)
```

Лямбда AST · строки 2265–2270

```
2264 Захват лямбды — [&Mesh, &OriginalPosns]
2266 Объявляет — FVector3d OrigPos, NoisePos;
2267 Вызывает OriginalPosns->GetValue(VID, OrigPos)
2268 Записывает в NoisePos значение Mesh.GetVertex(VID)
2269 Возвращает UE::Geometry::Lerp(OrigPos, NoisePos, t)
```

<a id="sym-308753"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1402

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2272 · function

```
UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1402(int TID, double t)
```

Лямбда AST · строки 2272–2280

```
2271 Захват лямбды — [&Mesh, &InterpVert]
2273 Объявляет — FIndex3i TriVIDs = Mesh.GetTriangle(TID);
2274 Объявляет — FTriangle3d Tri;
2275 Цикл — for (int i = 0; i < 3; i++)
2277   Записывает в Tri.V[i] значение InterpVert(TriVIDs[i], t)
2279 Возвращает Tri
```

<a id="sym-308754"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1502

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2282 · function

```
UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise::__anonf7cab1ae1502(int TIDA, int TIDB, double t)
```

Лямбда AST · строки 2282–2285

```
2281 Захват лямбды — [&InterpTri]
2283 Объявляет — FIntrTriangle3Triangle3d TriTri(InterpTri(TIDA, t), InterpTri(TIDB, t));
2284 Возвращает TriTri.Find()
```

<a id="sym-308755"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForSinglePlane

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2402 · function

```
void UE::PlanarCut::FCellMeshes::CreateMeshesForSinglePlane(const FPlanarCells & Cells,const FAxisAlignedBox3d & DomainBounds,bool bNoise,double GlobalUVScale,double Grout,bool bOnlyGrout)
```

AST · строки 2402–2561

```
2404 Объявляет — bool bHasGrout = Grout > 0;
2406 Объявляет — int MID = PlaneToMaterial(0);
2407 Объявляет — FPlane Plane = Cells.Planes[0];
2409 Объявляет — FFrame3d PlaneFrame = AxisAlignedFrame(Plane);
2410 Объявляет — FInterval1d ZRange;
2411 Объявляет — FAxisAlignedBox2d XYRange;
2412 Цикл — for (int CornerIdx = 0; CornerIdx < 8; CornerIdx++)
2414   Объявляет — FVector3d Corner = DomainBounds.GetCorner(CornerIdx);
2415   Вызывает XYRange.Contain(PlaneFrame.ToPlaneUV(Corner))
2416   Вызывает ZRange.Contain(Plane.PlaneDot(FVector(Corner)))
2423 Объявляет — FDynamicMesh3 PlaneMesh(true, true, false, false);
2424 Вызывает AugmentedDynamicMesh::EnableUVChannels(PlaneMesh, NumUVLayers)
2425 Объявляет — FVertexInfo PlaneVertInfo;
2426 Записывает в PlaneVertInfo.bHaveC значение true
2427 Записывает в PlaneVertInfo.bHaveN значение true
2428 Записывает в PlaneVertInfo.Normal значение -FVector3f(Plane.GetNormal())
2430 Цикл — for (int CornerIdx = 0; CornerIdx < 4; CornerIdx++)
2432   Записывает в PlaneVertInfo.Position значение PlaneFrame.FromPlaneUV(XYRange.GetCorner(CornerIdx))
2433   Объявляет — FVector2f UV = FVector2f(XYRange.GetCorner(CornerIdx) - XYRange.Min) * static_cast<float>(GlobalUVScale);
2434   Объявляет — int VID = PlaneMesh.AppendVertex(PlaneVertInfo);
2435   Вызывает AugmentedDynamicMesh::SetAllUV(PlaneMesh, VID, UV, NumUVLayers)
2437 Вызывает PlaneMesh.AppendTriangle(0, 1, 2)
2438 Вызывает PlaneMesh.AppendTriangle(0, 2, 3)
2440 Если (bNoise)
2442   Объявляет — double Spacing = GetSafeNoiseSpacing(static_cast<float>(XYRange.Area()), Cells.InternalSurfaceMaterials.NoiseSettings->PointSpacing);
2443   Вызывает RemeshForNoise(PlaneMesh, EEdgeRefineFlags::SplitsOnly, Spacing)
2444   Вызывает ApplyNoise(PlaneMesh, PlaneFrame.GetAxis(2), Cells.InternalSurfaceMaterials.NoiseSettings.GetValue(), true)
2445   Вызывает FMeshNormals::QuickComputeVertexNormals(PlaneMesh)
2447 Объявляет — TArray<int> PlaneBoundary, // loop of vertex IDs on the boundary of PlaneMesh (starting with vertex 0) PlaneBoundaryCornerIndices;
2450 Объявляет — double Offset = ZRange.Max;
2451 Объявляет — FMeshBoundaryLoops Boundary(&PlaneMesh);
2452 Вызывает checkSlow(Boundary.GetLoopCount() == 1)
2453 Объявляет — int FirstIdx;
2454 Объявляет — bool bFound = Boundary[0].Vertices.Find(0, FirstIdx);
2455 Вызывает checkSlow(bFound)
2456 Записывает в PlaneBoundary значение Boundary[0].Vertices
2457 Если (FirstIdx != 0)
2459   Вызывает Algo::Rotate(PlaneBoundary, FirstIdx)
2461 Вызывает checkSlow(PlaneBoundary[0] == 0)
2463 Вызывает PlaneBoundaryCornerIndices.Add(0)
2464 Объявляет — int FoundIndices = 1;
2465 Цикл — for (int VIDIdx = 0; VIDIdx < PlaneBoundary.Num(); VIDIdx++)
2467   Объявляет — int VID = PlaneBoundary[VIDIdx];
2468   Если (VID == FoundIndices)
2470     Операция — FoundIndices++
2471     Вызывает PlaneBoundaryCornerIndices.Add(VIDIdx)
2475 Объявляет — FDynamicMesh3* Meshes[2];
2476 Если (!bOnlyGrout)
2478   Цикл — for (int Side = 0; Side < 2; Side++)
2480     Записывает в Meshes[Side] значение &CellMeshes[Side].AugMesh
2481     Записывает в *Meshes[Side] значение PlaneMesh
2483     Объявляет — double Offset = ZRange.Max;
2484     Объявляет — TArray<int> CapBoundary, CapBoundaryCornerIndices;
2486     Если (Side == 0)
2488       Вызывает Meshes[Side]->ReverseOrientation(true)
2489       Записывает в Offset значение ZRange.Min
2491     Записывает в PlaneVertInfo.Normal значение FVector3f(Plane.GetNormal()) * (-1.0f + (float)Side * 2.0f)
2492     Объявляет — FVector3d OffsetVec = FVector3d(Plane.GetNormal()) * Offset;
2494     Цикл — for (int CornerIdx = 0; CornerIdx < 4; CornerIdx++)
2496       Записывает в PlaneVertInfo.Position значение Meshes[Side]->GetVertex(CornerIdx) + OffsetVec
2498       Вызывает CapBoundary.Add(Meshes[Side]->AppendVertex(PlaneVertInfo))
2499       Вызывает CapBoundaryCornerIndices.Add(CornerIdx)
2501     Объявляет — int NewTris[2]{ Meshes[Side]->AppendTriangle(CapBoundary[0], CapBoundary[1], CapBoundary[2]), Meshes[Side]->AppendTriangle(CapBoundary[0], CapBoundary[2], CapBoundary[3]) };
2505     Если (Side == 1)
2507       Вызывает Meshes[Side]->ReverseTriOrientation(NewTris[0])
2508       Вызывает Meshes[Side]->ReverseTriOrientation(NewTris[1])
2510     Объявляет — FDynamicMeshEditor Editor(Meshes[Side]);
2511     Объявляет — FDynamicMeshEditResult ResultOut;
2512     Вызывает Editor.StitchSparselyCorrespondedVertexLoops(PlaneBoundary, PlaneBoundaryCornerIndices, CapBoundary, CapBoundaryCornerIndices, ResultOut, Side == 0)
2515 Если (bHasGrout)
2517   Объявляет — int GroutIdx = bOnlyGrout ? 0 : 2;
2518   Объявляет — FDynamicMesh3* GroutMesh = &CellMeshes[GroutIdx].AugMesh;
2519   Объявляет — FVector3d GroutOffset = (FVector3d)Plane.GetNormal() * (Grout * .5);
2520   Если (!bOnlyGrout)
2522     Цикл — for (int Side = 0; Side < 2; Side++)
2525       Вызывает MeshTransforms::Translate(*Meshes[Side], GroutOffset * (-1.0 + (double)Side * 2.0))
2530   Записывает в *GroutMesh значение PlaneMesh
2531   Вызывает GroutMesh->ReverseOrientation(true)
2532   Вызывает MeshTransforms::Translate(*GroutMesh, GroutOffset)
2533   Объявляет — FMeshIndexMappings IndexMaps;
2534   Объявляет — FDynamicMeshEditor Editor(GroutMesh);
2535   Вызывает Editor.AppendMesh(&PlaneMesh, IndexMaps, [GroutOffset](int VID, const FVector3d& PosIn) {return PosIn - GroutOffset; })
2536   Объявляет — TArray<int> AppendPlaneBoundary;
2536   Вызывает AppendPlaneBoundary.Reserve(PlaneBoundary.Num())
2537   Объявляет — TArray<int> RevBoundary = PlaneBoundary;
2538   Вызывает Algo::Reverse(RevBoundary)
2539   Перебор — for (int VID : RevBoundary)
2541     Вызывает AppendPlaneBoundary.Add(IndexMaps.GetNewVertex(VID))
2543   Объявляет — FDynamicMeshEditResult ResultOut;
2544   Вызывает Editor.StitchVertexLoopsMinimal(RevBoundary, AppendPlaneBoundary, ResultOut)
2548 Цикл — for (int CellIdx = 0; CellIdx < CellMeshes.Num(); CellIdx++)
2550   Объявляет — FDynamicMesh3& Mesh = CellMeshes[CellIdx].AugMesh;
2553   Вызывает AugmentedDynamicMesh::Augment(Mesh, NumUVLayers)
2556   Перебор — for (int TID : Mesh.TriangleIndicesItr())
2558     Вызывает Mesh.Attributes()->GetMaterialID()->SetNewValue(TID, MID)
```

<a id="sym-308756"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForSinglePlane::__anonf7cab1ae1602

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2535 · function

```
UE::PlanarCut::FCellMeshes::CreateMeshesForSinglePlane::__anonf7cab1ae1602(int VID, const FVector3d& PosIn)
```

Лямбда AST · строки 2535–2535

```
2535 Захват лямбды — [GroutOffset]
2535 Возвращает PosIn - GroutOffset
```

<a id="sym-308757"></a>

## UE::PlanarCut::FDynamicMeshCollection::InitTemplate

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2564 · function

```
void UE::PlanarCut::FDynamicMeshCollection::InitTemplate(const FGeometryCollection * Collection,TArrayView<const TransformType> Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices)
```

AST · строки 2564–2681

```
2566 Объявляет — GeometryCollection::UV::FConstUVLayers UVLayers = GeometryCollection::UV::FindActiveUVLayers(*Collection);
2567 Объявляет — int32 NumUVLayers = UVLayers.Num();
2568 Вызывает Meshes.Reset()
2569 Записывает в Bounds значение FAxisAlignedBox3d::Empty()
2571 Перебор — for (int32 TransformIdx : TransformIndices)
2573   Объявляет — int32 GeometryIdx = Collection->TransformToGeometryIndex[TransformIdx];
2574   Если (GeometryIdx == INDEX_NONE)
2577     Переходит к следующей итерации — continue;
2580   Объявляет — FTransformSRT3d CollectionToLocal;
2581   Если (bComponentSpaceTransforms)
2583     Записывает в CollectionToLocal значение FTransformSRT3d(FTransform(Transforms[TransformIdx]) * TransformCollection)
2585   Иначе
2587     Записывает в CollectionToLocal значение FTransformSRT3d(GeometryCollectionAlgo::GlobalMatrix(Transforms, TArrayView<const int32>(Collection->Parent.GetConstArray()), TransformIdx) * TransformCollection)
2590   Объявляет — int32 AddedMeshIdx = Meshes.Add(new FMeshData(NumUVLayers));
2591   Объявляет — FMeshData& MeshData = Meshes[AddedMeshIdx];
2592   Записывает в MeshData.TransformIndex значение TransformIdx
2593   Записывает в MeshData.FromCollection значение FTransform(CollectionToLocal)
2594   Объявляет — FDynamicMesh3& Mesh = MeshData.AugMesh;
2596   Вызывает Mesh.EnableAttributes()
2597   Вызывает Mesh.Attributes()->EnableMaterialID()
2599   Объявляет — int32 VertexStart = Collection->VertexStart[GeometryIdx];
2600   Объявляет — int32 VertexCount = Collection->VertexCount[GeometryIdx];
2601   Объявляет — int32 FaceCount = Collection->FaceCount[GeometryIdx];
2603   Объявляет — FVertexInfo VertexInfo;
2604   Записывает в VertexInfo.bHaveC значение true
2605   Записывает в VertexInfo.bHaveN значение true
2606   Записывает в VertexInfo.bHaveUV значение false
2607   Цикл — for (int32 Idx = VertexStart, N = VertexStart + VertexCount; Idx < N; Idx++)
2609     Записывает в VertexInfo.Position значение CollectionToLocal.TransformPosition(FVector3d(Collection->Vertex[Idx]))
2610     Записывает в VertexInfo.Color значение FVector3f(Collection->Color[Idx])
2611     Записывает в VertexInfo.Normal значение (FVector3f)CollectionToLocal.TransformVectorNoScale(FVector3d(Collection->Normal[Idx]))
2612     Объявляет — int VID = Mesh.AppendVertex(VertexInfo);
2613     Вызывает AugmentedDynamicMesh::SetVertexColor(Mesh, VID, FVector4f(Collection->Color[Idx]))
2614     Вызывает AugmentedDynamicMesh::SetTangent(Mesh, VID, VertexInfo.Normal, (FVector3f)CollectionToLocal.TransformVectorNoScale(FVector3d(Collection->TangentU[Idx])), (FVector3f)CollectionToLocal.TransformVectorNoScale(FVector3d(Collection->TangentV[Idx])))
2618     Цикл — for (int32 UVLayer = 0; UVLayer < NumUVLayers; ++UVLayer)
2620       Вызывает AugmentedDynamicMesh::SetUV(Mesh, VID, UVLayers[UVLayer][Idx], UVLayer)
2623   Объявляет — FIntVector VertexOffset(VertexStart, VertexStart, VertexStart);
2624   Цикл — for (int32 Idx = Collection->FaceStart[GeometryIdx], N = Collection->FaceStart[GeometryIdx] + FaceCount; Idx < N; Idx++)
2626     Если (bSkipInvisible && !Collection->Visible[Idx])
2628       Переходит к следующей итерации — continue;
2630     Объявляет — FIndex3i AddTri = FIndex3i(Collection->Indices[Idx] - VertexOffset);
2631     Объявляет — int TID = Mesh.AppendTriangle(AddTri, 0);
2632     Если (TID == FDynamicMesh3::NonManifoldID)
2635       Объявляет — FIndex3i NewTri(-1, -1, -1);
2636       Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
2638         Объявляет — int NewVID = Mesh.AppendVertex(Mesh, AddTri[SubIdx]);
2639         Объявляет — int32 SrcIdx = AddTri[SubIdx] + VertexStart;
2640         Вызывает AugmentedDynamicMesh::SetTangent(Mesh, NewVID, Mesh.GetVertexNormal(NewVID), // TODO: we don't actually use the vertex normal; consider removing this arg from the function entirely (FVector3f)CollectionToLocal.TransformVectorNoScale(FVector3d(Collection->TangentU[SrcIdx])), (FVector3f)CollectionToLocal.TransformVectorNoScale(FVector3d(Collection->TangentV[SrcIdx])))
2645         Цикл — for (int32 UVLayer = 0; UVLayer < NumUVLayers; ++UVLayer)
2647           Вызывает AugmentedDynamicMesh::SetUV(Mesh, NewVID, UVLayers[UVLayer][SrcIdx], UVLayer)
2650         Записывает в NewTri[SubIdx] значение NewVID
2652       Записывает в TID значение Mesh.AppendTriangle(NewTri, 0)
2654     Если (TID < 0)
2656       Переходит к следующей итерации — continue;
2659     Если (bGenerateMeshToCollectionFaceMapping)
2661       Вызывает MeshData.AddMeshToCollectionFaceMapping(TID, Idx)
2664     Вызывает Mesh.Attributes()->GetMaterialID()->SetValue(TID, Collection->MaterialID[Idx])
2665     Вызывает AugmentedDynamicMesh::SetVisibility(Mesh, TID, Collection->Visible[Idx])
2666     Вызывает AugmentedDynamicMesh::SetInternal(Mesh, TID, Collection->Internal[Idx])
2670   Если (!bSaveIsolatedVertices)
2672     Объявляет — FDynamicMeshEditor Editor(&Mesh);
2673     Вызывает Editor.RemoveIsolatedVertices()
2676   Вызывает Bounds.Contain(MeshData.GetCachedBounds())
```

<a id="sym-308758"></a>

## UE::PlanarCut::FDynamicMeshCollection::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2684 · function

```
void UE::PlanarCut::FDynamicMeshCollection::Init(const FGeometryCollection * Collection,TArrayView<const FTransform> Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices)
```

Передаёт управление InitTemplate с аргументами Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices. Сам вызов записан как отдельная инструкция.

AST · строки 2684–2687

```
2686 Вызывает InitTemplate(Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308759"></a>

## UE::PlanarCut::FDynamicMeshCollection::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2689 · function

```
void UE::PlanarCut::FDynamicMeshCollection::Init(const FGeometryCollection * Collection,TArrayView<const FTransform3f> Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices)
```

Передаёт управление InitTemplate с аргументами Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices. Сам вызов записан как отдельная инструкция.

AST · строки 2689–2692

```
2691 Вызывает InitTemplate(Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308760"></a>

## UE::PlanarCut::FDynamicMeshCollection::SetGeometryVisibility

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2694 · function

```
void UE::PlanarCut::FDynamicMeshCollection::SetGeometryVisibility(FGeometryCollection * Collection,const TArray<int32> & GeometryIndices,bool bVisible)
```

AST · строки 2694–2706

```
2696 Объявляет — TManagedArray<bool>& Visible = Collection->Visible;
2697 Перебор — for (int32 GeoIdx : GeometryIndices)
2699   Объявляет — int32 FaceStart = Collection->FaceStart[GeoIdx];
2700   Объявляет — int32 FaceEnd = FaceStart + Collection->FaceCount[GeoIdx];
2701   Цикл — for (int32 FaceIdx = FaceStart; FaceIdx < FaceEnd; FaceIdx++)
2703     Записывает в Visible[FaceIdx] значение bVisible
```

<a id="sym-308761"></a>

## UE::PlanarCut::FDynamicMeshCollection::CutWithMultiplePlanes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2709 · function

```
int32 UE::PlanarCut::FDynamicMeshCollection::CutWithMultiplePlanes(const TArrayView<const FPlane> & Planes,double Grout,double CollisionSampleSpacing,const FIslandSplitSettings & IslandSplitSettings,int32 RandomSeed,FGeometryCollection * Collection,FInternalSurfaceMaterials & InternalSurfaceMaterials,bool bSetDefaultInternalMaterialsFromCollection,FProgressCancel * Progress)
```

AST · строки 2709–2954

```
2721 Объявляет — bool bHasGrout = Grout > 0;
2723 Объявляет — int32 NumUVLayers = Collection->NumUVLayers();
2725 Объявляет — FRandomStream RandomStream(RandomSeed);
2727 Объявляет — const float PerPlaneWorkFrac = 1.0f / Planes.Num();
2729 Если (bHasGrout)
2737   Объявляет — FCellMeshes GroutCells(NumUVLayers, RandomStream);
2738   Вызывает GroutCells.SetNumCells(2)
2739   Объявляет — FDynamicMesh3& GroutMesh = GroutCells.CellMeshes[0].AugMesh;
2740   Объявляет — FDynamicMeshEditor GroutAppender(&GroutMesh);
2741   Объявляет — FMeshIndexMappings IndexMaps;
2742   Цикл — for (int32 PlaneIdx = 0; PlaneIdx < Planes.Num(); PlaneIdx++)
2744     Объявляет — FProgressCancel::FProgressScope MakeMeshScope(Progress, .1f * PerPlaneWorkFrac);
2745     Объявляет — FPlanarCells PlaneCells(Planes[PlaneIdx]);
2746     Записывает в PlaneCells.InternalSurfaceMaterials значение InternalSurfaceMaterials
2747     Объявляет — FCellMeshes PlaneGroutMesh(NumUVLayers, RandomStream);
2748     Вызывает PlaneGroutMesh.MakeOnlyPlanarGroutCell(PlaneCells, Bounds, Grout)
2749     Вызывает GroutAppender.AppendMesh(&PlaneGroutMesh.CellMeshes[0].AugMesh, IndexMaps)
2750     Если (Progress && Progress->Cancelled())
2752       Возвращает INDEX_NONE
2756   Объявляет — FProgressCancel::FProgressScope GroutUnionScope(Progress, .3f);
2757   Объявляет — FMeshSelfUnion GroutUnion(&GroutMesh);
2758   Записывает в GroutUnion.bSimplifyAlongNewEdges значение true
2759   Записывает в GroutUnion.bWeldSharedEdges значение false
2760   Вызывает GroutUnion.Compute()
2761   Вызывает GroutUnionScope.Done()
2762   Если (Progress && Progress->Cancelled())
2764     Возвращает INDEX_NONE
2767   Объявляет — FProgressCancel::FProgressScope GroutCutScope = FProgressCancel::CreateScopeTo(Progress, 1);
2769   Записывает в GroutCells.CellMeshes[1].AugMesh значение GroutMesh
2770   Записывает в GroutCells.OutsideCellIndex значение 1
2772   Объявляет — TArray<TPair<int32, int32>> CellConnectivity;
2773   Вызывает CellConnectivity.Add(TPair<int32, int32>(0, -1))
2775   Возвращает CutWithCellMeshes(InternalSurfaceMaterials, CellConnectivity, GroutCells, IslandSplitSettings, Collection, bSetDefaultInternalMaterialsFromCollection, CollisionSampleSpacing)
2778 Объявляет — TArray<TUniquePtr<FMeshData>> ToCut;
2780 Перебор — for (FMeshData& MeshData : Meshes)
2782   Вызывает ToCut.Add(MakeUnique<FMeshData>(MeshData))
2784 Цикл — for (int32 PlaneIdx = 0; PlaneIdx < Planes.Num(); PlaneIdx++)
2786   Если (Progress && Progress->Cancelled())
2788     Возвращает INDEX_NONE
2790   Объявляет — FProgressCancel::FProgressScope OnePlaneScope(Progress, PerPlaneWorkFrac);
2791   Объявляет — FPlanarCells PlaneCells(Planes[PlaneIdx]);
2792   Записывает в PlaneCells.InternalSurfaceMaterials значение InternalSurfaceMaterials
2793   Объявляет — double OnePercentExtend = Bounds.MaxDim() * .01;
2794   Объявляет — FCellMeshes CellMeshes(NumUVLayers, RandomStream, PlaneCells, Bounds, 0, OnePercentExtend, false);
2797   Цикл — for (int32 ToCutIdx = 0, ToCutNum = ToCut.Num(); ToCutIdx < ToCutNum; ToCutIdx++)
2799     Объявляет — FMeshData& Surface = *ToCut[ToCutIdx];
2800     Объявляет — int32 TransformIndex = Surface.TransformIndex;
2801     Объявляет — FTransform FromCollection = Surface.FromCollection;
2803     Объявляет — FAxisAlignedBox3d Box = Surface.GetCachedBounds();
2804     Если (InternalSurfaceMaterials.NoiseSettings.IsSet())
2806       Вызывает Box.Expand(InternalSurfaceMaterials.NoiseSettings->Amplitude)
2808     Если (!FMath::PlaneAABBIntersection(Planes[PlaneIdx], FBox(Box)))
2810       Переходит к следующей итерации — continue;
2813     Объявляет — TArray<TUniquePtr<FMeshData>> BoolResults;
2814     Цикл — for (int ResultIdx = 0; ResultIdx < 2; ResultIdx++)
2816       Вызывает BoolResults.Add(MakeUnique<FMeshData>(NumUVLayers))
2817       Записывает в BoolResults[ResultIdx]->TransformIndex значение TransformIndex
2818       Записывает в BoolResults[ResultIdx]->FromCollection значение FromCollection
2820     Вызывает check(CellMeshes.CellMeshes.Num() == 2)
2821     Объявляет — bool bKeepResults = true;
2822     Цикл — for (int32 CellIdx = 0; CellIdx < 2; CellIdx++)
2824       Объявляет — FCellMeshes::FCellInfo& Cell = CellMeshes.CellMeshes[CellIdx];
2826       Объявляет — FMeshBoolean::EBooleanOp Op = FMeshBoolean::EBooleanOp::Intersect;
2827       Если (CellIdx == CellMeshes.OutsideCellIndex)
2829         Записывает в Op значение FMeshBoolean::EBooleanOp::Difference
2831       Объявляет — FMeshBoolean Boolean(&Surface.AugMesh, &Cell.AugMesh, &BoolResults[CellIdx]->AugMesh, Op);
2832       Записывает в Boolean.bSimplifyAlongNewEdges значение true
2833       Записывает в Boolean.PreserveUVsOnlyForMesh значение 0
2834       Записывает в Boolean.bWeldSharedEdges значение false
2835       Записывает в Boolean.bTrackAllNewEdges значение true
2836       Если (!Boolean.Compute())
2842       Если (BoolResults[CellIdx]->AugMesh.TriangleCount() == 0)
2844         Записывает в bKeepResults значение false
2845         Выходит из ближайшего цикла или switch — break;
2847       Объявляет — constexpr bool bFillHoles = false;
2848       Если (bFillHoles)
2850         Вызывает AugmentedDynamicMesh::FillHoles(BoolResults[CellIdx]->AugMesh, Boolean.AllNewEdges)
2854     Если (bKeepResults)
2856       Записывает в ToCut[ToCutIdx] значение MoveTemp(BoolResults[0])
2857       Объявляет — int32 NewIdx = ToCut.Add(MoveTemp(BoolResults[1]));
2859       Объявляет — TArray<int32, TInlineAllocator<4>> ResultIndices = { ToCutIdx, NewIdx };
2861       Объявляет — TArray<int32, TInlineAllocator<4>> ParentIndices = { 0, 1 };
2862       Объявляет — TArray<TUniquePtr<FDynamicMesh3>> SplitMeshes;
2863       Цикл — for (int UnsplitIdx = 0; UnsplitIdx < 2; UnsplitIdx++)
2865         Если (IslandSplitSettings.bSplitIslands && SplitIslands(ToCut[ResultIndices[UnsplitIdx]]->AugMesh, SplitMeshes, IslandSplitSettings))
2868           Вызывает ToCut[ResultIndices[UnsplitIdx]]->SetMesh(*SplitMeshes[0])
2869           Цикл — for (int32 Idx = 1; Idx < SplitMeshes.Num(); Idx++)
2871             Объявляет — const FDynamicMesh3& Mesh = *SplitMeshes[Idx];
2873             Вызывает ResultIndices.Add(ToCut.Add(MakeUnique<FMeshData>(Mesh, TransformIndex, FromCollection)))
2874             Вызывает ParentIndices.Add(UnsplitIdx)
2883 Объявляет — TMultiMap<int32, int32> ParentTransformToChildren;
2884 Цикл — for (int32 ToCutIdx = 0; ToCutIdx < ToCut.Num(); ToCutIdx++)
2886   Вызывает ParentTransformToChildren.Add(ToCut[ToCutIdx]->TransformIndex, ToCutIdx)
2889 Объявляет — TArray<int32> ToCutIdxToGeometryIdx;
2889 Вызывает ToCutIdxToGeometryIdx.Init(-1, ToCut.Num())
2890 Объявляет — TArray<int32> ToCutIndices;
2891 Объявляет — int32 FirstCreatedIndex = -1;
2892 Объявляет — TArray<int32> GeometryForRemoval;
2893 Перебор — for (FMeshData& MeshData : Meshes)
2895   Объявляет — int32 GeometryIdx = Collection->TransformToGeometryIndex[MeshData.TransformIndex];
2896   Объявляет — int32 InternalMaterialID = bSetDefaultInternalMaterialsFromCollection ? InternalSurfaceMaterials.GetDefaultMaterialIDForGeometry(*Collection, GeometryIdx) : InternalSurfaceMaterials.GlobalMaterialID;
2897   Вызывает ToCutIndices.Reset()
2898   Вызывает ParentTransformToChildren.MultiFind(MeshData.TransformIndex, ToCutIndices)
2901   Если (ToCutIndices.Num() <= 1)
2903     Переходит к следующей итерации — continue;
2907   Вызывает GeometryForRemoval.Add(GeometryIdx)
2910   Объявляет — int32 SubPartIdx = 0;
2911   Перебор — for (int32 ToCutIdx : ToCutIndices)
2913     Объявляет — FDynamicMesh3& Mesh = ToCut[ToCutIdx]->AugMesh;
2915     Объявляет — FString BoneName = GetBoneName(*Collection, ToCut[ToCutIdx]->TransformIndex, SubPartIdx++);
2916     Объявляет — int32 CreatedGeometryIdx = AppendToCollection(ToCut[ToCutIdx]->FromCollection, Mesh, CollisionSampleSpacing, ToCut[ToCutIdx]->TransformIndex, BoneName, *Collection, InternalMaterialID);
2917     Записывает в ToCutIdxToGeometryIdx[ToCutIdx] значение CreatedGeometryIdx
2918     Если (FirstCreatedIndex == -1)
2920       Записывает в FirstCreatedIndex значение CreatedGeometryIdx
2925 Если (Progress && Progress->Cancelled())
2927   Возвращает INDEX_NONE
2930 Вызывает SetUnsetColors(Collection, FirstCreatedIndex)
2932 Объявляет — int32 NewFirstIndex = FirstCreatedIndex;
2934 Объявляет — constexpr bool bRemoveOldGeometry = false;
2935 Если (GeometryForRemoval.Num() > 0)
2937   Если (bRemoveOldGeometry)
2939     Вызывает GeometryForRemoval.Sort()
2940     Объявляет — FManagedArrayCollection::FProcessingParameters ProcessingParams;
2941     Ветка препроцессора — #if !UE_BUILD_DEBUG
2942       Записывает в ProcessingParams.bDoValidation значение false
2944     Вызывает Collection->RemoveElements(FGeometryCollection::GeometryGroup, GeometryForRemoval, ProcessingParams)
2945     Обновляет NewFirstIndex операцией -= с GeometryForRemoval.Num()
2947   Иначе
2949     Вызывает SetGeometryVisibility(Collection, GeometryForRemoval, false)
2953 Возвращает NewFirstIndex
```

<a id="sym-308762"></a>

## UE::PlanarCut::FDynamicMeshCollection::SplitAllIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 2957 · function

```
int32 UE::PlanarCut::FDynamicMeshCollection::SplitAllIslands(FGeometryCollection * Collection,double CollisionSampleSpacing,const FIslandSplitSettings & IslandSplitSettings)
```

AST · строки 2957–3011

```
2959 Объявляет — int32 FirstIdx = -1;
2960 Объявляет — TArray<int32> GeometryForRemoval;
2962 Перебор — for (FMeshData& Surface : Meshes)
2964   Объявляет — int32 SrcGeometryIdx = Collection->TransformToGeometryIndex[Surface.TransformIndex];
2966   Объявляет — int32 CreatedGeometryIdx = -1;
2967   Объявляет — TArray<TUniquePtr<FDynamicMesh3>> Islands;
2968   Если (SplitIslands(Surface.AugMesh, Islands, IslandSplitSettings))
2970     Цикл — for (int32 i = 0; i < Islands.Num(); i++)
2972       Объявляет — FDynamicMesh3& Island = *Islands[i];
2973       Объявляет — FString BoneName = GetBoneName(*Collection, Surface.TransformIndex, i);
2974       Объявляет — constexpr int32 InternalMaterialID = 0;
2975       Записывает в CreatedGeometryIdx значение AppendToCollection(Surface.FromCollection, Island, CollisionSampleSpacing, Surface.TransformIndex, BoneName, *Collection, InternalMaterialID)
2977       Если (FirstIdx == -1)
2979         Записывает в FirstIdx значение CreatedGeometryIdx
2983     Вызывает GeometryForRemoval.Add(SrcGeometryIdx)
2987 Объявляет — int32 NewFirstIdx = FirstIdx;
2990 Объявляет — constexpr bool bRemoveOldGeometry = false;
2991 Если (GeometryForRemoval.Num() > 0)
2993   Если (bRemoveOldGeometry)
2995     Вызывает GeometryForRemoval.Sort()
2996     Объявляет — FManagedArrayCollection::FProcessingParameters ProcessingParams;
2997     Ветка препроцессора — #if !UE_BUILD_DEBUG
2998       Записывает в ProcessingParams.bDoValidation значение false
3000     Вызывает Collection->RemoveElements(FGeometryCollection::GeometryGroup, GeometryForRemoval, ProcessingParams)
3001     Обновляет NewFirstIdx операцией -= с GeometryForRemoval.Num()
3003   Иначе
3005     Вызывает SetGeometryVisibility(Collection, GeometryForRemoval, false)
3010 Возвращает NewFirstIdx
```

<a id="sym-308763"></a>

## UE::PlanarCut::FDynamicMeshCollection::CutWithCellMeshes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3015 · function

```
int32 UE::PlanarCut::FDynamicMeshCollection::CutWithCellMeshes(const FInternalSurfaceMaterials & InternalSurfaceMaterials,const TArray<TPair<int32,int32>> & CellConnectivity,FCellMeshes & CellMeshes,const FIslandSplitSettings & IslandSplitSettings,FGeometryCollection * Collection,bool bSetDefaultInternalMaterialsFromCollection,double CollisionSampleSpacing)
```

AST · строки 3015–3165

```
3018 Объявляет — int32 FirstIdx = -1;
3019 Объявляет — int BadCount = 0;
3020 Объявляет — TArray<int32> GeometryForRemoval;
3021 Объявляет — TArray<FAxisAlignedBox3d> CellBounds;
3021 Вызывает CellBounds.Reserve(CellMeshes.CellMeshes.Num())
3022 Цикл — for (int CellIdx = 0; CellIdx < CellMeshes.CellMeshes.Num(); CellIdx++)
3024   Вызывает CellBounds.Add(CellMeshes.CellMeshes[CellIdx].AugMesh.GetBounds(true))
3026 Перебор — for (FMeshData& Surface : Meshes)
3028   Объявляет — int32 GeometryIdx = Collection->TransformToGeometryIndex[Surface.TransformIndex];
3029   Объявляет — TArray<TUniquePtr<FDynamicMesh3>> BooleanResults;
3029   Вызывает BooleanResults.SetNum(CellMeshes.CellMeshes.Num())
3030   Объявляет — FAxisAlignedBox3d SurfaceBounds = Surface.GetCachedBounds();
3032   Вызывает ParallelFor(CellMeshes.CellMeshes.Num(), [&BooleanResults, &CellMeshes, &CellBounds, &Surface, &SurfaceBounds](int32 CellIdx) { FCellMeshes::FCellInfo& Cell = CellMeshes.CellMeshes[CellIdx]; if (CellBounds[CellIdx].Intersects(SurfaceBounds)) { BooleanResults[CellIdx] = MakeUnique<FDynamicMesh3>(); FDynamicMesh3& AugBoolResult = *BooleanResults[CellIdx]; FMeshBoolean::EBooleanOp Op = FMeshBoolean::EBooleanOp::Intersect; if (CellIdx == CellMeshes.OutsideCellIndex) { Op = FMeshBoolean::EBooleanOp::Difference; } FMeshBoolean Boolean(&Surface.AugMesh, &Cell.AugMesh, &AugBoolResult, Op); Boolean.bSimplifyAlongNewEdges = true; Boolean.PreserveUVsOnlyForMesh = 0; // slight warping of the autogenerated cell UVs generally doesn't matter
					Boolean.bWeldSharedEdges = false;
					Boolean.bTrackAllNewEdges = true;
					if (!Boolean.Compute())
					{
						// TODO: do something about failure cases?  e.g. try auto-filling small holes?
						// note: failure cases won't be detected at all unless we weld edges, // which will require re-working how tangents are carried through } constexpr bool bFillHoles = false; // TODO: consider enabling hole filler optionally, or improving the hole filler and enabling it all the time if (bFillHoles) { AugmentedDynamicMesh::FillHoles(AugBoolResult, Boolean.AllNewEdges); } } }, EParallelForFlags::None)
3063   Объявляет — int32 NonEmptyResults = 0;
3064   Перебор — for (const TUniquePtr<FDynamicMesh3>& AugBoolResult : BooleanResults)
3066     Если (AugBoolResult.IsValid() && AugBoolResult->TriangleCount() > 0)
3068       Операция — NonEmptyResults++
3072   Если (NonEmptyResults > 1)
3074     Объявляет — TSet<int32> PlanesInOutput;
3075     Объявляет — TMultiMap<int32, int32> CellToGeometry;
3076     Объявляет — TMap<int32, int32> GeometryToResultMesh;
3077     Объявляет — int32 SubPartIndex = 0;
3078     Объявляет — int32 InternalMaterialID = bSetDefaultInternalMaterialsFromCollection ? InternalSurfaceMaterials.GetDefaultMaterialIDForGeometry(*Collection, GeometryIdx) : InternalSurfaceMaterials.GlobalMaterialID;
3080     Цикл — for (int32 CellIdx = 0; CellIdx < CellMeshes.CellMeshes.Num(); CellIdx++)
3082       Если (BooleanResults[CellIdx].IsValid() && BooleanResults[CellIdx]->TriangleCount() > 0)
3084         Объявляет — FDynamicMesh3& AugBoolResult = *BooleanResults[CellIdx];
3085         Перебор — for (int TID : AugBoolResult.TriangleIndicesItr())
3087           Объявляет — int MID = AugBoolResult.Attributes()->GetMaterialID()->GetValue(TID);
3088           Объявляет — int32 PlaneIdx = CellMeshes.MaterialToPlane(MID);
3089           Если (PlaneIdx >= 0)
3091             Вызывает PlanesInOutput.Add(PlaneIdx)
3094         Объявляет — int32 CreatedGeometryIdx = -1;
3095         Объявляет — TArray<TUniquePtr<FDynamicMesh3>> Islands;
3096         Если (IslandSplitSettings.bSplitIslands && SplitIslands(AugBoolResult, Islands, IslandSplitSettings))
3098           Цикл — for (int32 i = 0; i < Islands.Num(); i++)
3100             Объявляет — FDynamicMesh3& Island = *Islands[i];
3101             Объявляет — FString BoneName = GetBoneName(*Collection, Surface.TransformIndex, SubPartIndex++);
3102             Записывает в CreatedGeometryIdx значение AppendToCollection(Surface.FromCollection, Island, CollisionSampleSpacing, Surface.TransformIndex, BoneName, *Collection, InternalMaterialID)
3103             Вызывает CellToGeometry.Add(CellIdx, CreatedGeometryIdx)
3104             Если (i > 0)
3106               Вызывает GeometryToResultMesh.Add(CreatedGeometryIdx, BooleanResults.Add(MakeUnique<FDynamicMesh3>(Island)))
3108             Иначе
3110               Записывает в *BooleanResults[CellIdx] значение Island
3111               Вызывает GeometryToResultMesh.Add(CreatedGeometryIdx, CellIdx)
3114             Если (FirstIdx == -1)
3116               Записывает в FirstIdx значение CreatedGeometryIdx
3120         Иначе
3122           Объявляет — FString BoneName = GetBoneName(*Collection, Surface.TransformIndex, SubPartIndex++);
3123           Записывает в CreatedGeometryIdx значение AppendToCollection(Surface.FromCollection, AugBoolResult, CollisionSampleSpacing, Surface.TransformIndex, BoneName, *Collection, InternalMaterialID)
3124           Вызывает CellToGeometry.Add(CellIdx, CreatedGeometryIdx)
3125           Вызывает GeometryToResultMesh.Add(CreatedGeometryIdx, CellIdx)
3127           Если (FirstIdx == -1)
3129             Записывает в FirstIdx значение CreatedGeometryIdx
3136     Вызывает GeometryForRemoval.Add(GeometryIdx)
3140 Вызывает SetUnsetColors(Collection, FirstIdx)
3142 Объявляет — int32 NewFirstIdx = FirstIdx;
3145 Объявляет — constexpr bool bRemoveOldGeometry = false;
3146 Если (GeometryForRemoval.Num() > 0)
3148   Если (bRemoveOldGeometry)
3150     Вызывает GeometryForRemoval.Sort()
3151     Объявляет — FManagedArrayCollection::FProcessingParameters ProcessingParams;
3152     Ветка препроцессора — #if !UE_BUILD_DEBUG
3153       Записывает в ProcessingParams.bDoValidation значение false
3155     Вызывает Collection->RemoveElements(FGeometryCollection::GeometryGroup, GeometryForRemoval, ProcessingParams)
3156     Обновляет NewFirstIdx операцией -= с GeometryForRemoval.Num()
3158   Иначе
3160     Вызывает SetGeometryVisibility(Collection, GeometryForRemoval, false)
3164 Возвращает NewFirstIdx
```

<a id="sym-308764"></a>

## UE::PlanarCut::FDynamicMeshCollection::CutWithCellMeshes::__anonf7cab1ae1702

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3033 · function

```
UE::PlanarCut::FDynamicMeshCollection::CutWithCellMeshes::__anonf7cab1ae1702(int32 CellIdx)
```

Лямбда AST · строки 3033–3061

```
3032 Захват лямбды — [&BooleanResults, &CellMeshes, &CellBounds, &Surface, &SurfaceBounds]
3034 Объявляет — FCellMeshes::FCellInfo& Cell = CellMeshes.CellMeshes[CellIdx];
3035 Если (CellBounds[CellIdx].Intersects(SurfaceBounds))
3037   Записывает в BooleanResults[CellIdx] значение MakeUnique<FDynamicMesh3>()
3038   Объявляет — FDynamicMesh3& AugBoolResult = *BooleanResults[CellIdx];
3039   Объявляет — FMeshBoolean::EBooleanOp Op = FMeshBoolean::EBooleanOp::Intersect;
3040   Если (CellIdx == CellMeshes.OutsideCellIndex)
3042     Записывает в Op значение FMeshBoolean::EBooleanOp::Difference
3044   Объявляет — FMeshBoolean Boolean(&Surface.AugMesh, &Cell.AugMesh, &AugBoolResult, Op);
3045   Записывает в Boolean.bSimplifyAlongNewEdges значение true
3046   Записывает в Boolean.PreserveUVsOnlyForMesh значение 0
3047   Записывает в Boolean.bWeldSharedEdges значение false
3048   Записывает в Boolean.bTrackAllNewEdges значение true
3049   Если (!Boolean.Compute())
3055   Объявляет — constexpr bool bFillHoles = false;
3056   Если (bFillHoles)
3058     Вызывает AugmentedDynamicMesh::FillHoles(AugBoolResult, Boolean.AllNewEdges)
```

<a id="sym-308765"></a>

## UE::PlanarCut::FDynamicMeshCollection::FillVertexHash

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3168 · function

```
void UE::PlanarCut::FDynamicMeshCollection::FillVertexHash(const FDynamicMesh3 & Mesh,TPointHashGrid3d<int> & VertHash)
```

AST · строки 3168–3175

```
3170 Перебор — for (int VID : Mesh.VertexIndicesItr())
3172   Объявляет — FVector3d V = Mesh.GetVertex(VID);
3173   Вызывает VertHash.InsertPointUnsafe(VID, V)
```

<a id="sym-308766"></a>

## UE::PlanarCut::FDynamicMeshCollection::IsNeighboring

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3177 · function

```
bool UE::PlanarCut::FDynamicMeshCollection::IsNeighboring(UE::Geometry::FDynamicMesh3 & MeshA,const UE::Geometry::TPointHashGrid3d<int> & VertHashA,const UE::Geometry::FAxisAlignedBox3d & BoundsA,UE::Geometry::FDynamicMesh3 & MeshB,const UE::Geometry::TPointHashGrid3d<int> & VertHashB,const UE::Geometry::FAxisAlignedBox3d & BoundsB)
```

AST · строки 3177–3211

```
3181 Объявляет — UE::Geometry::FDynamicMesh3* Mesh[2]{ &MeshA, &MeshB };
3182 Объявляет — const UE::Geometry::TPointHashGrid3d<int>* VertHash[2]{ &VertHashA, &VertHashB };
3184 Если (!ensure(Mesh[0] && Mesh[1] && VertHash[0] && VertHash[1]))
3186   Возвращает false
3188 Если (!BoundsA.Intersects(BoundsB))
3190   Возвращает false
3193 Объявляет — int A = 0, B = 1;
3194 Если (Mesh[0]->VertexCount() > Mesh[1]->VertexCount())
3196   Вызывает Swap(A, B)
3198 Объявляет — FDynamicMesh3& RefMesh = *Mesh[B];
3199 Перебор — for (const FVector3d& V : Mesh[A]->VerticesItr())
3201   Объявляет — TPair<int, double> Nearest = VertHash[B]->FindNearestInRadius(V, FMathd::ZeroTolerance * 10, [&RefMesh, &V](int VID) { return DistanceSquared(RefMesh.GetVertex(VID), V); });
3205   Если (Nearest.Key != -1)
3207     Возвращает true
3210 Возвращает false
```

<a id="sym-308767"></a>

## UE::PlanarCut::FDynamicMeshCollection::IsNeighboring::__anonf7cab1ae1802

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3202 · function

```
UE::PlanarCut::FDynamicMeshCollection::IsNeighboring::__anonf7cab1ae1802(int VID)
```

Лямбда AST · строки 3202–3204

```
3201 Захват лямбды — [&RefMesh, &V]
3203 Возвращает DistanceSquared(RefMesh.GetVertex(VID), V)
```

<a id="sym-308768"></a>

## UE::PlanarCut::FDynamicMeshCollection::SplitIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3214 · function

```
bool UE::PlanarCut::FDynamicMeshCollection::SplitIslands(FDynamicMesh3 & Source,TArray<TUniquePtr<FDynamicMesh3>> & SeparatedMeshes,const FIslandSplitSettings & Settings)
```

AST · строки 3214–3268

```
3216 Вызывает SeparatedMeshes.Reset()
3218 Объявляет — FVertexConnectedComponents VertComponents;
3219 Вызывает VertComponents.Init(Source)
3220 Вызывает VertComponents.ConnectTriangles(Source)
3222 Если (Settings.CloseVertexDistance > 0.)
3224   Вызывает VertComponents.ConnectCloseVertices(Source, Settings.CloseVertexDistance)
3227 Если (Settings.VertexToSurfaceBridgeDistance > 0.)
3229   Объявляет — TMeshAABBTree3<FDynamicMesh3> Spatial(&Source);
3230   Вызывает VertComponents.ConnectVerticesToNearestDifferentComponent(Spatial, Settings.VertexToSurfaceBridgeDistance)
3233 Объявляет — bool bWasSplit = FDynamicMeshEditor::SplitMesh(&Source, SeparatedMeshes, false, [&Source, &VertComponents](int TID) { return VertComponents.GetComponent(Source.GetTriangle(TID).A); });
3238 Если (bWasSplit)
3241   Объявляет — TMeshSpatialSort<FDynamicMesh3> SpatialSort;
3242   Записывает в SpatialSort.NestingMethod значение TMeshSpatialSort<FDynamicMesh3>::ENestingMethod::InLargestParent
3243   Записывает в SpatialSort.bOnlyNestNegativeVolumes значение false
3244   Записывает в SpatialSort.bOnlyParentPostiveVolumes значение true
3245   Вызывает SpatialSort.Compute(SeparatedMeshes)
3246   Объявляет — TArray<bool> KeepMeshes;
3246   Вызывает KeepMeshes.Init(true, SeparatedMeshes.Num())
3247   Перебор — for (TMeshSpatialSort<FDynamicMesh3>::FMeshNesting& Nest : SpatialSort.Nests)
3249     Объявляет — FDynamicMeshEditor Editor(SeparatedMeshes[Nest.OuterIndex].Get());
3250     Объявляет — FMeshIndexMappings Mappings;
3251     Перебор — for (int Inner : Nest.InnerIndices)
3253       Вызывает Editor.AppendMesh(SeparatedMeshes[Inner].Get(), Mappings)
3254       Записывает в KeepMeshes[Inner] значение false
3257   Цикл — for (int Idx = 0; Idx < SeparatedMeshes.Num(); Idx++)
3259     Если (!KeepMeshes[Idx])
3261       Вызывает SeparatedMeshes.RemoveAtSwap(Idx, EAllowShrinking::No)
3262       Вызывает KeepMeshes.RemoveAtSwap(Idx, EAllowShrinking::No)
3263       Операция — Idx--
3267 Возвращает bWasSplit
```

<a id="sym-308769"></a>

## UE::PlanarCut::FDynamicMeshCollection::SplitIslands::__anonf7cab1ae1902

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3234 · function

```
UE::PlanarCut::FDynamicMeshCollection::SplitIslands::__anonf7cab1ae1902(int TID)
```

Лямбда AST · строки 3234–3236

```
3233 Захват лямбды — [&Source, &VertComponents]
3235 Возвращает VertComponents.GetComponent(Source.GetTriangle(TID).A)
```

<a id="sym-308770"></a>

## UE::PlanarCut::FDynamicMeshCollection::AddCollisionSamples

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3271 · function

```
void UE::PlanarCut::FDynamicMeshCollection::AddCollisionSamples(double CollisionSampleSpacing)
```

AST · строки 3271–3277

```
3273 Цикл — for (int32 MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
3275   Вызывает AugmentedDynamicMesh::AddCollisionSamplesPerComponent(Meshes[MeshIdx].AugMesh, CollisionSampleSpacing)
```

<a id="sym-308771"></a>

## UE::PlanarCut::FDynamicMeshCollection::UpdateAllCollections

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3282 · function

```
bool UE::PlanarCut::FDynamicMeshCollection::UpdateAllCollections(FGeometryCollection & Collection)
```

AST · строки 3282–3320

```
3284 Объявляет — bool bAllSucceeded = true;
3286 Объявляет — int32 NumGeometry = Collection.NumElements(FGeometryCollection::GeometryGroup);
3287 Объявляет — TArray<int32> NewFaceCounts, NewVertexCounts;
3288 Вызывает NewFaceCounts.SetNumUninitialized(NumGeometry)
3289 Вызывает NewVertexCounts.SetNumUninitialized(NumGeometry)
3290 Цикл — for (int32 GeomIdx = 0; GeomIdx < Collection.FaceCount.Num(); GeomIdx++)
3292   Записывает в NewFaceCounts[GeomIdx] значение Collection.FaceCount[GeomIdx]
3293   Записывает в NewVertexCounts[GeomIdx] значение Collection.VertexCount[GeomIdx]
3295 Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
3297   Объявляет — FDynamicMeshCollection::FMeshData& MeshData = Meshes[MeshIdx];
3298   Объявляет — int32 GeomIdx = Collection.TransformToGeometryIndex[MeshData.TransformIndex];
3299   Записывает в NewFaceCounts[GeomIdx] значение MeshData.AugMesh.TriangleCount()
3300   Записывает в NewVertexCounts[GeomIdx] значение MeshData.AugMesh.VertexCount()
3302 Объявляет — bool bDoValidation = false;
3303 Ветка препроцессора — #if UE_BUILD_DEBUG
3304   Записывает в bDoValidation значение true
3306 Вызывает GeometryCollectionAlgo::ResizeGeometries(&Collection, NewFaceCounts, NewVertexCounts, bDoValidation)
3308 Цикл — for (int MeshIdx = 0; MeshIdx < Meshes.Num(); MeshIdx++)
3310   Объявляет — FDynamicMeshCollection::FMeshData& MeshData = Meshes[MeshIdx];
3311   Объявляет — FDynamicMesh3& Mesh = MeshData.AugMesh;
3312   Объявляет — int32 GeometryIdx = Collection.TransformToGeometryIndex[MeshData.TransformIndex];
3313   Объявляет — bool bSucceeded = UpdateCollection(MeshData.FromCollection, Mesh, GeometryIdx, Collection, -1);
3314   Обновляет bAllSucceeded операцией &= с bSucceeded
3317 Вызывает SetUnsetColors(&Collection, 0, false)
3319 Возвращает bAllSucceeded
```

<a id="sym-308772"></a>

## UE::PlanarCut::FDynamicMeshCollection::UpdateCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3324 · function

```
bool UE::PlanarCut::FDynamicMeshCollection::UpdateCollection(const FTransform & FromCollection,FDynamicMesh3 & Mesh,int32 GeometryIdx,FGeometryCollection & Output,int32 InternalMaterialID)
```

AST · строки 3324–3397

```
3326 Если (!Mesh.IsCompact())
3328   Вызывает Mesh.CompactInPlace(nullptr)
3331 Объявляет — int32 OldVertexCount = Output.VertexCount[GeometryIdx];
3332 Объявляет — int32 OldTriangleCount = Output.FaceCount[GeometryIdx];
3334 Объявляет — int32 UVLayerCount = AugmentedDynamicMesh::NumEnabledUVChannels(Mesh);
3335 Вызывает Output.SetNumUVLayers(UVLayerCount)
3336 Объявляет — GeometryCollection::UV::FUVLayers OutputUVLayers = GeometryCollection::UV::FindActiveUVLayers(Output);
3338 Объявляет — int32 NewVertexCount = Mesh.VertexCount();
3339 Объявляет — int32 NewTriangleCount = Mesh.TriangleCount();
3341 Если (!ensure(OldVertexCount == NewVertexCount) || !ensure(OldTriangleCount == NewTriangleCount))
3343   Возвращает false
3346 Объявляет — int32 VerticesStart = Output.VertexStart[GeometryIdx];
3347 Объявляет — int32 FacesStart = Output.FaceStart[GeometryIdx];
3348 Объявляет — int32 TransformIdx = Output.TransformIndex[GeometryIdx];
3350 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); VID++)
3352   Вызывает checkSlow(Mesh.IsVertex(VID))
3353   Объявляет — int32 CopyToIdx = VerticesStart + VID;
3354   Записывает в Output.Vertex[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformPosition(FVector(Mesh.GetVertex(VID)))
3355   Записывает в Output.Normal[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(Mesh.GetVertexNormal(VID)))
3357   Цикл — for (int32 UVLayer = 0; UVLayer < UVLayerCount; ++UVLayer)
3359     Объявляет — FVector2f UV;
3360     Вызывает AugmentedDynamicMesh::GetUV(Mesh, VID, UV, UVLayer)
3361     Записывает в OutputUVLayers[UVLayer][CopyToIdx] значение UV
3364   Объявляет — FVector3f TangentU, TangentV;
3365   Вызывает AugmentedDynamicMesh::GetTangent(Mesh, VID, TangentU, TangentV)
3366   Записывает в Output.TangentU[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(TangentU))
3367   Записывает в Output.TangentV[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(TangentV))
3368   Записывает в Output.Color[CopyToIdx] значение FLinearColor(AugmentedDynamicMesh::GetVertexColor(Mesh, VID))
3371   Записывает в Output.BoneMap[CopyToIdx] значение TransformIdx
3374 Объявляет — FIntVector VertexStartOffset(VerticesStart);
3375 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); TID++)
3377   Вызывает checkSlow(Mesh.IsTriangle(TID))
3378   Объявляет — int32 CopyToIdx = FacesStart + TID;
3379   Записывает в Output.Visible[CopyToIdx] значение AugmentedDynamicMesh::GetVisibility(Mesh, TID)
3380   Объявляет — int MaterialID = Mesh.Attributes()->GetMaterialID()->GetValue(TID);
3382   Записывает в Output.Internal[CopyToIdx] значение MaterialID < 0 ? true : AugmentedDynamicMesh::GetInternal(Mesh, TID)
3383   Записывает в Output.MaterialID[CopyToIdx] значение MaterialID < 0 ? InternalMaterialID : MaterialID
3384   Записывает в Output.Indices[CopyToIdx] значение FIntVector(Mesh.GetTriangle(TID)) + VertexStartOffset
3387 Если (Output.BoundingBox.Num())
3389   Вызывает Output.BoundingBox[GeometryIdx].Init()
3390   Цикл — for (int32 Idx = VerticesStart; Idx < VerticesStart + Output.VertexCount[GeometryIdx]; ++Idx)
3392     Обновляет Output.BoundingBox[GeometryIdx] операцией += с (FVector)Output.Vertex[Idx]
3396 Возвращает true
```

<a id="sym-308773"></a>

## UE::PlanarCut::FDynamicMeshCollection::AppendToCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.cpp, строка 3400 · function

```
int32 UE::PlanarCut::FDynamicMeshCollection::AppendToCollection(const FTransform & FromCollection,FDynamicMesh3 & Mesh,double CollisionSampleSpacing,int32 TransformParent,FString BoneName,FGeometryCollection & Output,int32 InternalMaterialID)
```

AST · строки 3400–3503

```
3402 Если (Mesh.TriangleCount() == 0)
3404   Возвращает -1
3407 Если (!Mesh.IsCompact())
3409   Вызывает Mesh.CompactInPlace(nullptr)
3412 Если (CollisionSampleSpacing > 0)
3414   Вызывает AugmentedDynamicMesh::AddCollisionSamplesPerComponent(Mesh, CollisionSampleSpacing)
3417 Объявляет — int32 NewGeometryStartIdx = Output.FaceStart.Num();
3418 Объявляет — int32 OriginalVertexNum = Output.Vertex.Num();
3419 Объявляет — int32 OriginalFaceNum = Output.Indices.Num();
3420 Объявляет — int32 UVLayerCount = AugmentedDynamicMesh::NumEnabledUVChannels(Mesh);
3421 Если (!ensure(UVLayerCount > 0))
3423   Записывает в UVLayerCount значение 1
3426 Объявляет — int32 GeometryIdx = Output.AddElements(1, FGeometryCollection::GeometryGroup);
3427 Объявляет — int32 TransformIdx = Output.AddElements(1, FGeometryCollection::TransformGroup);
3429 Объявляет — int32 NumTriangles = Mesh.TriangleCount();
3430 Объявляет — int32 NumVertices = Mesh.VertexCount();
3431 Вызывает check(NumTriangles > 0)
3432 Вызывает check(Mesh.IsCompact())
3433 Записывает в Output.FaceCount[GeometryIdx] значение NumTriangles
3434 Записывает в Output.FaceStart[GeometryIdx] значение OriginalFaceNum
3435 Записывает в Output.VertexCount[GeometryIdx] значение NumVertices
3436 Записывает в Output.VertexStart[GeometryIdx] значение OriginalVertexNum
3437 Записывает в Output.TransformIndex[GeometryIdx] значение TransformIdx
3438 Записывает в Output.TransformToGeometryIndex[TransformIdx] значение GeometryIdx
3439 Если (TransformParent > -1)
3441   Записывает в Output.BoneName[TransformIdx] значение BoneName
3442   Записывает в Output.BoneColor[TransformIdx] значение Output.BoneColor[TransformParent]
3443   Записывает в Output.Parent[TransformIdx] значение TransformParent
3444   Вызывает Output.Children[TransformParent].Add(TransformIdx)
3445   Записывает в Output.SimulationType[TransformParent] значение FGeometryCollection::ESimulationTypes::FST_Clustered
3447 Записывает в Output.Transform[TransformIdx] значение FTransform3f::Identity
3448 Записывает в Output.SimulationType[TransformIdx] значение FGeometryCollection::ESimulationTypes::FST_Rigid
3450 Объявляет — int32 FacesStart = Output.AddElements(NumTriangles, FGeometryCollection::FacesGroup);
3451 Объявляет — int32 VerticesStart = Output.AddElements(NumVertices, FGeometryCollection::VerticesGroup);
3453 Вызывает Output.SetNumUVLayers(UVLayerCount)
3454 Объявляет — GeometryCollection::UV::FUVLayers OutputUVLayers = GeometryCollection::UV::FindActiveUVLayers(Output);
3456 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); VID++)
3458   Вызывает checkSlow(Mesh.IsVertex(VID))
3459   Объявляет — int32 CopyToIdx = VerticesStart + VID;
3460   Записывает в Output.Vertex[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformPosition(FVector(Mesh.GetVertex(VID)))
3461   Записывает в Output.Normal[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(Mesh.GetVertexNormal(VID)))
3463   Цикл — for (int32 UVLayer = 0; UVLayer < UVLayerCount; ++UVLayer)
3465     Объявляет — FVector2f UV;
3466     Вызывает AugmentedDynamicMesh::GetUV(Mesh, VID, UV, UVLayer)
3467     Записывает в OutputUVLayers[UVLayer][CopyToIdx] значение UV
3470   Объявляет — FVector3f TangentU, TangentV;
3471   Вызывает AugmentedDynamicMesh::GetTangent(Mesh, VID, TangentU, TangentV)
3472   Записывает в Output.TangentU[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(TangentU))
3473   Записывает в Output.TangentV[CopyToIdx] значение (FVector3f)FromCollection.InverseTransformVectorNoScale(FVector(TangentV))
3474   Записывает в Output.Color[CopyToIdx] значение FLinearColor(AugmentedDynamicMesh::GetVertexColor(Mesh, VID))
3477   Записывает в Output.BoneMap[CopyToIdx] значение TransformIdx
3480 Объявляет — FIntVector VertexStartOffset(VerticesStart);
3481 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); TID++)
3483   Вызывает checkSlow(Mesh.IsTriangle(TID))
3484   Объявляет — int32 CopyToIdx = FacesStart + TID;
3485   Записывает в Output.Visible[CopyToIdx] значение AugmentedDynamicMesh::GetVisibility(Mesh, TID)
3486   Объявляет — int MaterialID = Mesh.Attributes()->GetMaterialID()->GetValue(TID);
3488   Записывает в Output.Internal[CopyToIdx] значение MaterialID < 0 ? true : AugmentedDynamicMesh::GetInternal(Mesh, TID)
3489   Записывает в Output.MaterialID[CopyToIdx] значение MaterialID < 0 ? InternalMaterialID : MaterialID
3490   Записывает в Output.Indices[CopyToIdx] значение FIntVector(Mesh.GetTriangle(TID)) + VertexStartOffset
3493 Если (Output.BoundingBox.Num())
3495   Вызывает Output.BoundingBox[GeometryIdx].Init()
3496   Цикл — for (int32 Idx = OriginalVertexNum; Idx < Output.Vertex.Num(); ++Idx)
3498     Обновляет Output.BoundingBox[GeometryIdx] операцией += с (FVector)Output.Vertex[Idx]
3502 Возвращает GeometryIdx
```

<a id="sym-308774"></a>

## UE::PlanarCut::SetGeometryCollectionAttributes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 25 · prototype

```
void UE::PlanarCut::SetGeometryCollectionAttributes(UE::Geometry::FDynamicMesh3 & Mesh,int32 NumUVLayers)
```

Комментарий исходника

```
Add attributes necessary for a dynamic mesh to represent geometry from an FGeometryCollection
```

<a id="sym-308775"></a>

## UE::PlanarCut::ClearCustomGeometryCollectionAttributes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 31 · prototype

```
void UE::PlanarCut::ClearCustomGeometryCollectionAttributes(UE::Geometry::FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0309.md#sym-308736)

Комментарий исходника

```
Clear custom FGeometryCollection-specific attributes from a FDynamicMesh3
Note: Does not remove the general attribute layer and MaterialID attributes, as these are not specific to geometry collections
```

<a id="sym-308776"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetVisibility

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 36 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::SetVisibility(UE::Geometry::FDynamicMesh3 & Mesh,int TID,bool bIsVisible)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1263](symbols-0309.md#sym-308720)

<a id="sym-308777"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetVisibility

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 37 · prototype

```
bool UE::PlanarCut::AugmentedDynamicMesh::GetVisibility(const UE::Geometry::FDynamicMesh3 & Mesh,int TID)
```

Реализация для этой записи пока не установлена.

<a id="sym-308778"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetInternal

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 38 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::SetInternal(UE::Geometry::FDynamicMesh3 & Mesh,int TID,bool bIsInternal)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1264](symbols-0309.md#sym-308720)

<a id="sym-308779"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetInternal

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 39 · prototype

```
bool UE::PlanarCut::AugmentedDynamicMesh::GetInternal(const UE::Geometry::FDynamicMesh3 & Mesh,int TID)
```

Реализация для этой записи пока не установлена.

<a id="sym-308780"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetUV

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 40 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::SetUV(UE::Geometry::FDynamicMesh3 & Mesh,int VID,FVector2f UV,int UVLayer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1219](symbols-0309.md#sym-308720)

<a id="sym-308781"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetUV

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 41 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::GetUV(const UE::Geometry::FDynamicMesh3 & Mesh,int VID,FVector2f & UV,int UVLayer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 506](symbols-0309.md#sym-308713) · [строка 1154](symbols-0309.md#sym-308720)

<a id="sym-308782"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SetTangent

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 42 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::SetTangent(UE::Geometry::FDynamicMesh3 & Mesh,int VID,FVector3f Normal,FVector3f TangentU,FVector3f TangentV)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 668](symbols-0309.md#sym-308715) · [строка 1214](symbols-0309.md#sym-308720)

<a id="sym-308783"></a>

## UE::PlanarCut::AugmentedDynamicMesh::GetTangent

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 43 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::GetTangent(const UE::Geometry::FDynamicMesh3 & Mesh,int VID,FVector3f & U,FVector3f & V)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 532](symbols-0309.md#sym-308714) · [строка 1196](symbols-0309.md#sym-308720)

<a id="sym-308784"></a>

## UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexUVs

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 45 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexUVs(UE::Geometry::FDynamicMesh3 & Mesh,int32 NumUVLayers,int32 FirstUVLayer=0)
```

Комментарий исходника

```
Initialize UV overlays based on the custom AugmentedDynamicMesh per-vertex UV attributes.  Optionally use FirstUVLayer to skip layers
```

<a id="sym-308785"></a>

## UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexTangents

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 46 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexTangents(UE::Geometry::FDynamicMesh3 & Mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-308786"></a>

## UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexColors

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 47 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::InitializeOverlayToPerVertexColors(UE::Geometry::FDynamicMesh3 & Mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-308787"></a>

## UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 48 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::ComputeTangents(UE::Geometry::FDynamicMesh3 & Mesh,bool bOnlyInternalSurfaces,bool bRecomputeNormals=true,bool bMakeSharpEdges=false,float SharpAngleDegrees=60)
```

Реализация для этой записи пока не установлена.

<a id="sym-308788"></a>

## UE::PlanarCut::AugmentedDynamicMesh::AddCollisionSamplesPerComponent

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 50 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::AddCollisionSamplesPerComponent(UE::Geometry::FDynamicMesh3 & Mesh,double Spacing)
```

Реализация для этой записи пока не установлена.

<a id="sym-308789"></a>

## UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayAttributesToPerVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 51 · prototype

```
void UE::PlanarCut::AugmentedDynamicMesh::SplitOverlayAttributesToPerVertex(UE::Geometry::FDynamicMesh3 & Mesh,bool bSplitUVs=true,bool bSplitTangents=true)
```

[Разбор связанной реализации](symbols-0309.md#sym-308711)

<a id="sym-308790"></a>

## UE::PlanarCut::FCellMeshes::FCellInfo::FCellInfo

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 64 · function

```
UE::PlanarCut::FCellMeshes::FCellInfo::FCellInfo(int32 NumUVLayers=1)
```

Передаёт управление SetGeometryCollectionAttributes с аргументами AugMesh, NumUVLayers. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SetGeometryCollectionAttributes(AugMesh, NumUVLayers)
```

<a id="sym-308791"></a>

## UE::PlanarCut::FCellMeshes::SetNumCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 80 · function

```
void UE::PlanarCut::FCellMeshes::SetNumCells(int32 NumMeshes)
```

AST · строки 80–87

```
82 Вызывает CellMeshes.Reset()
83 Цикл — for (int32 Idx = 0; Idx < NumMeshes; Idx++)
85   Вызывает CellMeshes.Add(new FCellInfo(NumUVLayers))
```

<a id="sym-308792"></a>

## UE::PlanarCut::FCellMeshes::FCellMeshes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 89 · function

```
UE::PlanarCut::FCellMeshes::FCellMeshes(int32 NumUVLayers,FRandomStream & RandomStream)
```

Передаёт управление InitEmpty с аргументами RandomStream. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает InitEmpty(RandomStream)
```

<a id="sym-308793"></a>

## UE::PlanarCut::FCellMeshes::FCellMeshes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 94 · prototype

```
UE::PlanarCut::FCellMeshes::FCellMeshes(int32 NumUVLayers,FRandomStream & RandomStream,const FPlanarCells & Cells,UE::Geometry::FAxisAlignedBox3d DomainBounds,double Grout,double ExtendDomain,bool bIncludeOutsideCell)
```

Реализация для этой записи пока не установлена.

<a id="sym-308794"></a>

## UE::PlanarCut::FCellMeshes::FCellMeshes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 97 · prototype

```
UE::PlanarCut::FCellMeshes::FCellMeshes(int32 NumUVLayers,const UE::Geometry::FDynamicMesh3 & SingleCutter,const FInternalSurfaceMaterials & Materials,TOptional<FTransform> Transform)
```

Комментарий исходника

```
Note: RandomStream not required for this constructor because noise is not supported in this case
```

<a id="sym-308795"></a>

## UE::PlanarCut::FCellMeshes::MakeOnlyPlanarGroutCell

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 101 · prototype

```
void UE::PlanarCut::FCellMeshes::MakeOnlyPlanarGroutCell(const FPlanarCells & Cells,UE::Geometry::FAxisAlignedBox3d DomainBounds,double Grout)
```

Комментарий исходника

```
Special function to just make the "grout" part of the planar mesh cells
Used to make the multi-plane cuts with grout easier to implement
```

<a id="sym-308796"></a>

## UE::PlanarCut::FCellMeshes::RemeshForNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 103 · prototype

```
void UE::PlanarCut::FCellMeshes::RemeshForNoise(UE::Geometry::FDynamicMesh3 & Mesh,UE::Geometry::EEdgeRefineFlags EdgeFlags,double TargetEdgeLen)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2443](symbols-0309.md#sym-308755)

<a id="sym-308797"></a>

## UE::PlanarCut::FCellMeshes::NoiseDisplacement

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 105 · prototype

```
FVector3d UE::PlanarCut::FCellMeshes::NoiseDisplacement(const FVector3d & Pos,const FNoiseSettings & Settings)
```

[Разбор связанной реализации](symbols-0309.md#sym-308741)

<a id="sym-308798"></a>

## UE::PlanarCut::FCellMeshes::ApplyNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 107 · prototype

```
void UE::PlanarCut::FCellMeshes::ApplyNoise(UE::Geometry::FDynamicMesh3 & Mesh,FVector3d Normal,const FNoiseSettings & Settings,bool bProjectBoundariesToNormal=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2444](symbols-0309.md#sym-308755)

<a id="sym-308799"></a>

## UE::PlanarCut::FCellMeshes::PlaneToMaterial

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 113 · function

```
int UE::PlanarCut::FCellMeshes::PlaneToMaterial(int Plane)
```

AST · строки 113–116

```
115 Возвращает -(Plane + 1)
```

<a id="sym-308800"></a>

## UE::PlanarCut::FCellMeshes::MaterialToPlane

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 122 · function

```
int UE::PlanarCut::FCellMeshes::MaterialToPlane(int MaterialID)
```

AST · строки 122–125

```
124 Возвращает MaterialID >= 0 ? -1 : -(MaterialID + 1)
```

<a id="sym-308801"></a>

## UE::PlanarCut::FCellMeshes::InitEmpty

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 127 · function

```
void UE::PlanarCut::FCellMeshes::InitEmpty(FRandomStream & RandomStream)
```

AST · строки 127–131

```
129 Вызывает NoiseOffsets.SetOffsets(RandomStream)
130 Записывает в OutsideCellIndex значение -1
```

<a id="sym-308802"></a>

## UE::PlanarCut::FCellMeshes::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 133 · prototype

```
void UE::PlanarCut::FCellMeshes::Init(int32 NumUVLayersIn,FRandomStream & RandomStream,const FPlanarCells & Cells,UE::Geometry::FAxisAlignedBox3d DomainBounds,double Grout,double ExtendDomain,bool bIncludeOutsideCell)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1651](symbols-0309.md#sym-308737)

<a id="sym-308803"></a>

## UE::PlanarCut::FCellMeshes::ApplyGeneralGrout

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 135 · prototype

```
void UE::PlanarCut::FCellMeshes::ApplyGeneralGrout(double Grout)
```

[Разбор связанной реализации](symbols-0309.md#sym-308744)

<a id="sym-308804"></a>

## UE::PlanarCut::FCellMeshes::AppendMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 137 · prototype

```
void UE::PlanarCut::FCellMeshes::AppendMesh(UE::Geometry::FDynamicMesh3 & Base,UE::Geometry::FDynamicMesh3 & ToAppend,bool bFlipped)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2164](symbols-0309.md#sym-308748)

<a id="sym-308805"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithoutNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 141 · prototype

```
void UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithoutNoise(int NumCells,const FPlanarCells & Cells,const UE::Geometry::FAxisAlignedBox3d & DomainBounds,bool bNoise,double GlobalUVScale)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1814](symbols-0309.md#sym-308743)

<a id="sym-308806"></a>

## UE::PlanarCut::FCellMeshes::GetSafeNoiseSpacing

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 144 · prototype

```
double UE::PlanarCut::FCellMeshes::GetSafeNoiseSpacing(float SurfaceArea,float TargetSpacing)
```

[Разбор связанной реализации](symbols-0309.md#sym-308747)

Комментарий исходника

```
Approximately calculate a "safe" spacing that would not require the remesher to create more than a million new vertices
```

<a id="sym-308807"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 146 · prototype

```
void UE::PlanarCut::FCellMeshes::CreateMeshesForBoundedPlanesWithNoise(int NumCells,const FPlanarCells & Cells,const UE::Geometry::FAxisAlignedBox3d & DomainBounds,bool bNoise,double GlobalUVScale)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1818](symbols-0309.md#sym-308743)

<a id="sym-308808"></a>

## UE::PlanarCut::FCellMeshes::CreateMeshesForSinglePlane

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 147 · prototype

```
void UE::PlanarCut::FCellMeshes::CreateMeshesForSinglePlane(const FPlanarCells & Cells,const UE::Geometry::FAxisAlignedBox3d & DomainBounds,bool bNoise,double GlobalUVScale,double Grout,bool bOnlyGrout)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1713](symbols-0309.md#sym-308739) · [строка 1808](symbols-0309.md#sym-308743)

<a id="sym-308809"></a>

## UE::PlanarCut::FDynamicMeshCollection::FMeshData::FMeshData

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 164 · function

```
UE::PlanarCut::FDynamicMeshCollection::FMeshData::FMeshData(int32 NumUVLayers)
```

Передаёт управление SetGeometryCollectionAttributes с аргументами AugMesh, NumUVLayers. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает SetGeometryCollectionAttributes(AugMesh, NumUVLayers)
```

<a id="sym-308810"></a>

## UE::PlanarCut::FDynamicMeshCollection::FMeshData::FMeshData

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 169 · function

```
UE::PlanarCut::FDynamicMeshCollection::FMeshData::FMeshData(const UE::Geometry::FDynamicMesh3 & Mesh,int32 TransformIndex,FTransform FromCollection)
```

AST · строки 169–170

```
169 Инициализирует — : AugMesh(Mesh), TransformIndex(TransformIndex), FromCollection(FromCollection)
170 Пустое тело функции.
```

<a id="sym-308811"></a>

## UE::PlanarCut::FDynamicMeshCollection::FMeshData::SetMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 172 · function

```
void UE::PlanarCut::FDynamicMeshCollection::FMeshData::SetMesh(const UE::Geometry::FDynamicMesh3 & NewAugMesh)
```

AST · строки 172–176

```
174 Вызывает ClearCachedBounds()
175 Записывает в AugMesh значение NewAugMesh
```

<a id="sym-308812"></a>

## UE::PlanarCut::FDynamicMeshCollection::FMeshData::GetCachedBounds

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 179 · function

```
const UE::Geometry::FAxisAlignedBox3d & UE::PlanarCut::FDynamicMeshCollection::FMeshData::GetCachedBounds()
```

Границы Ctags · строки 179–187

```
181 Если (!bHasBounds)
183   Записывает в Bounds значение AugMesh.GetBounds(true)
184   Записывает в bHasBounds значение true
186 Возвращает Bounds
```

<a id="sym-308813"></a>

## UE::PlanarCut::FDynamicMeshCollection::FMeshData::ClearCachedBounds

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 189 · function

```
void UE::PlanarCut::FDynamicMeshCollection::FMeshData::ClearCachedBounds()
```

Выполняет присваивание bHasBounds из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в bHasBounds значение false
```

<a id="sym-308814"></a>

## UE::PlanarCut::FDynamicMeshCollection::FMeshData::AddMeshToCollectionFaceMapping

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 194 · function

```
void UE::PlanarCut::FDynamicMeshCollection::FMeshData::AddMeshToCollectionFaceMapping(int32 MeshFaceIndex,int32 CollectionFaceIndex)
```

Передаёт управление MeshToCollectionFaceMapping.Add с аргументами MeshFaceIndex, CollectionFaceIndex. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает MeshToCollectionFaceMapping.Add(MeshFaceIndex, CollectionFaceIndex)
```

<a id="sym-308815"></a>

## UE::PlanarCut::FDynamicMeshCollection::FMeshData::GetCollectionFaceFromMeshFace

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 199 · function

```
int32 UE::PlanarCut::FDynamicMeshCollection::FMeshData::GetCollectionFaceFromMeshFace(int32 MeshFaceIndex) const
```

Возвращает результат MeshToCollectionFaceMapping.FindRef с аргументами MeshFaceIndex, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает MeshToCollectionFaceMapping.FindRef(MeshFaceIndex, INDEX_NONE)
```

<a id="sym-308816"></a>

## UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 221 · function

```
UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-308817"></a>

## UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 223 · function

```
UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection(const FGeometryCollection * Collection,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

Передаёт управление Init с аргументами Collection, TransformIndices, TransformCollection, bSaveIsolatedVertices. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Init(Collection, TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308818"></a>

## UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 228 · function

```
UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection(const FGeometryCollection * Collection,const TManagedArray<FTransform> & Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

Передаёт управление Init с аргументами Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает Init(Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308819"></a>

## UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 233 · function

```
UE::PlanarCut::FDynamicMeshCollection::FDynamicMeshCollection(const FGeometryCollection * Collection,const TManagedArray<FTransform3f> & Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

Передаёт управление Init с аргументами Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает Init(Collection, Transforms, TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308820"></a>

## UE::PlanarCut::FDynamicMeshCollection::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 238 · function

```
void UE::PlanarCut::FDynamicMeshCollection::Init(const FGeometryCollection * Collection,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

Передаёт управление Init с аргументами Collection, Collection->Transform, TransformIndices, TransformCollection, bSaveIsolatedVertices. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Init(Collection, Collection->Transform, TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308821"></a>

## UE::PlanarCut::FDynamicMeshCollection::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 243 · function

```
void UE::PlanarCut::FDynamicMeshCollection::Init(const FGeometryCollection * Collection,const TManagedArray<FTransform> & Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

AST · строки 243–246

```
245 Вызывает Init(Collection, TArrayView<const FTransform>(Transforms.GetConstArray()), TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308822"></a>

## UE::PlanarCut::FDynamicMeshCollection::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 247 · function

```
void UE::PlanarCut::FDynamicMeshCollection::Init(const FGeometryCollection * Collection,const TManagedArray<FTransform3f> & Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

AST · строки 247–250

```
249 Вызывает Init(Collection, TArrayView<const FTransform3f>(Transforms.GetConstArray()), TransformIndices, TransformCollection, bSaveIsolatedVertices)
```

<a id="sym-308823"></a>

## UE::PlanarCut::FDynamicMeshCollection::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 252 · prototype

```
void UE::PlanarCut::FDynamicMeshCollection::Init(const FGeometryCollection * Collection,TArrayView<const FTransform> Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308758)

<a id="sym-308824"></a>

## UE::PlanarCut::FDynamicMeshCollection::Init

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 253 · prototype

```
void UE::PlanarCut::FDynamicMeshCollection::Init(const FGeometryCollection * Collection,TArrayView<const FTransform3f> Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308759)

<a id="sym-308825"></a>

## UE::PlanarCut::FDynamicMeshCollection::CutWithMultiplePlanes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 255 · prototype

```
int32 UE::PlanarCut::FDynamicMeshCollection::CutWithMultiplePlanes(const TArrayView<const FPlane> & Planes,double Grout,double CollisionSampleSpacing,const FIslandSplitSettings & IslandSplitSettings,int32 RandomSeed,FGeometryCollection * Collection,FInternalSurfaceMaterials & InternalSurfaceMaterials,bool bSetDefaultInternalMaterialsFromCollection,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308761)

<a id="sym-308826"></a>

## UE::PlanarCut::FDynamicMeshCollection::CutWithCellMeshes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 278 · prototype

```
int32 UE::PlanarCut::FDynamicMeshCollection::CutWithCellMeshes(const FInternalSurfaceMaterials & InternalSurfaceMaterials,const TArray<TPair<int32,int32>> & CellConnectivity,FCellMeshes & CellMeshes,const FIslandSplitSettings & IslandSplitSettings,FGeometryCollection * Collection,bool bSetDefaultInternalMaterialsFromCollection,double CollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0309.md#sym-308763)

Комментарий исходника

```
Cut collection meshes with cell meshes, and append results to a geometry collection

@param InternalSurfaceMaterials Internal material info (used for material ID)
@param CellConnectivity The connectivity between cells: PlaneTag -> The two cells separated by triangles with this tag
@param CellsMeshes Meshed versions of the cells, with noise and material properties baked in
@param Collection Results will be stored in this
@param bSetDefaultInternalMaterialsFromCollection If true, set internal materials to the most common external material + 1, following a convenient artist convention
@param CollisionSampleSpacing If > 0, new geometry will have collision samples added (vertices not on any triangles) to fill any gaps greater than the this size
@return Index of the first created geometry
```

<a id="sym-308827"></a>

## UE::PlanarCut::FDynamicMeshCollection::SplitAllIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 288 · prototype

```
int32 UE::PlanarCut::FDynamicMeshCollection::SplitAllIslands(FGeometryCollection * Collection,double CollisionSampleSpacing,const FIslandSplitSettings & IslandSplitSettings=FIslandSplitSettings ())
```

[Разбор связанной реализации](symbols-0309.md#sym-308762)

Комментарий исходника

```
Split islands for all collection meshes, and append results to a geometry collection

@param Collection Results will be stored in this
@param CollisionSampleSpacing If > 0, new geometry will have collision samples added (vertices not on any triangles) to fill any gaps greater than the this size
@return Index of the first created geometry, or -1 if nothing was split
```

<a id="sym-308828"></a>

## UE::PlanarCut::FDynamicMeshCollection::SetVisibility

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 290 · function

```
void UE::PlanarCut::FDynamicMeshCollection::SetVisibility(FGeometryCollection & Collection,int32 GeometryIdx,bool bVisible)
```

AST · строки 290–297

```
292 Объявляет — int32 FaceEnd = Collection.FaceCount[GeometryIdx] + Collection.FaceStart[GeometryIdx];
293 Цикл — for (int32 FaceIdx = Collection.FaceStart[GeometryIdx]; FaceIdx < FaceEnd; FaceIdx++)
295   Записывает в Collection.Visible[FaceIdx] значение bVisible
```

<a id="sym-308829"></a>

## UE::PlanarCut::FDynamicMeshCollection::SplitIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 300 · prototype

```
bool UE::PlanarCut::FDynamicMeshCollection::SplitIslands(UE::Geometry::FDynamicMesh3 & Source,TArray<TUniquePtr<UE::Geometry::FDynamicMesh3>> & SeparatedMeshes,const FIslandSplitSettings & IslandSplitSettings=FIslandSplitSettings ())
```

Комментарий исходника

```
Split mesh into connected components, including implicit connections by co-located vertices
```

<a id="sym-308830"></a>

## UE::PlanarCut::FDynamicMeshCollection::GetBoneName

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 302 · function

```
FString UE::PlanarCut::FDynamicMeshCollection::GetBoneName(FGeometryCollection & Output,int TransformParent,int SubPartIndex)
```

AST · строки 302–305

```
304 Возвращает Output.BoneName[TransformParent] + "_" + FString::FromInt(SubPartIndex)
```

<a id="sym-308831"></a>

## UE::PlanarCut::FDynamicMeshCollection::AddCollisionSamples

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 307 · prototype

```
void UE::PlanarCut::FDynamicMeshCollection::AddCollisionSamples(double CollisionSampleSpacing)
```

[Разбор связанной реализации](symbols-0309.md#sym-308770)

<a id="sym-308832"></a>

## UE::PlanarCut::FDynamicMeshCollection::UpdateAllCollections

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 311 · prototype

```
bool UE::PlanarCut::FDynamicMeshCollection::UpdateAllCollections(FGeometryCollection & Collection)
```

[Разбор связанной реализации](symbols-0309.md#sym-308771)

Комментарий исходника

```
Update all geometry in a GeometryCollection w/ the meshes in the MeshCollection
Resizes the GeometryCollection as needed
```

<a id="sym-308833"></a>

## UE::PlanarCut::FDynamicMeshCollection::AppendToCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 313 · prototype

```
int32 UE::PlanarCut::FDynamicMeshCollection::AppendToCollection(const FTransform & FromCollection,UE::Geometry::FDynamicMesh3 & Mesh,double CollisionSampleSpacing,int32 TransformParent,FString BoneName,FGeometryCollection & Output,int32 InternalMaterialID)
```

Реализация для этой записи пока не установлена.

<a id="sym-308834"></a>

## UE::PlanarCut::FDynamicMeshCollection::InitTemplate

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 318 · prototype

```
void UE::PlanarCut::FDynamicMeshCollection::InitTemplate(const FGeometryCollection * Collection,TArrayView<const TransformType> Transforms,const TArrayView<const int32> & TransformIndices,FTransform TransformCollection,bool bSaveIsolatedVertices)
```

[Разбор связанной реализации](symbols-0309.md#sym-308757)

<a id="sym-308835"></a>

## UE::PlanarCut::FDynamicMeshCollection::SetGeometryVisibility

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 321 · prototype

```
void UE::PlanarCut::FDynamicMeshCollection::SetGeometryVisibility(FGeometryCollection * Collection,const TArray<int32> & GeometryIndices,bool bVisible)
```

[Разбор связанной реализации](symbols-0309.md#sym-308760)

<a id="sym-308836"></a>

## UE::PlanarCut::FDynamicMeshCollection::UpdateCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 324 · prototype

```
bool UE::PlanarCut::FDynamicMeshCollection::UpdateCollection(const FTransform & FromCollection,UE::Geometry::FDynamicMesh3 & Mesh,int32 GeometryIdx,FGeometryCollection & Output,int32 InternalMaterialID)
```

Комментарий исходника

```
Update an existing geometry in a collection w/ a new mesh (w/ the same number of faces and vertices!)
```

<a id="sym-308837"></a>

## UE::PlanarCut::FDynamicMeshCollection::FillVertexHash

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 326 · prototype

```
void UE::PlanarCut::FDynamicMeshCollection::FillVertexHash(const UE::Geometry::FDynamicMesh3 & Mesh,UE::Geometry::TPointHashGrid3d<int> & VertHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-308838"></a>

## UE::PlanarCut::FDynamicMeshCollection::IsNeighboring

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/GeometryMeshConversion.h, строка 328 · prototype

```
bool UE::PlanarCut::FDynamicMeshCollection::IsNeighboring(UE::Geometry::FDynamicMesh3 & MeshA,const UE::Geometry::TPointHashGrid3d<int> & VertHashA,const UE::Geometry::FAxisAlignedBox3d & BoundsA,UE::Geometry::FDynamicMesh3 & MeshB,const UE::Geometry::TPointHashGrid3d<int> & VertHashB,const UE::Geometry::FAxisAlignedBox3d & BoundsB)
```

[Разбор связанной реализации](symbols-0309.md#sym-308766)

<a id="sym-308839"></a>

## PlanarCut_Locals::SeparateTranslation

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 41 · function

```
FVector PlanarCut_Locals::SeparateTranslation(const FTransform & Transform,FTransform & OutCenteredTransform)
```

AST · строки 41–46

```
43 Объявляет — FVector Translation = Transform.GetTranslation();
44 Записывает в OutCenteredTransform значение FTransform(Transform.GetRotation(), FVector::ZeroVector, Transform.GetScale3D())
45 Возвращает Translation
```

<a id="sym-308840"></a>

## FInternalSurfaceMaterials::GetDefaultMaterialIDForGeometry

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 50 · function

```
int32 FInternalSurfaceMaterials::GetDefaultMaterialIDForGeometry(const FGeometryCollection & Collection,int32 GeometryIdx) const
```

AST · строки 50–100

```
52 Объявляет — auto FindMostCommonInternalMaterial = [](const FGeometryCollection& InCollection, int32 InFaceStart, int32 InFaceEnd) -> int32 { // find most common internal material TMap<int32, int32> MaterialIDCount; int32 MaxCount = 0; int32 MostCommonMaterialID = INDEX_NONE; const TManagedArray<int32>& MaterialID = InCollection.MaterialID; const TManagedArray<bool>& Internal = InCollection.Internal; for (int i = InFaceStart; i < InFaceEnd; ++i) { if (!Internal[i]) { continue; } int32 CurrID = MaterialID[i]; int32& CurrCount = MaterialIDCount.FindOrAdd(CurrID); CurrCount++; if (CurrCount > MaxCount) { MaxCount = CurrCount; MostCommonMaterialID = CurrID; } } return MostCommonMaterialID; };
79 Объявляет — int32 MostCommonMaterialID = INDEX_NONE;
80 Объявляет — int32 AllFaceStart = 0;
81 Объявляет — int32 AllFaceEnd = Collection.Indices.Num();
82 Если (GeometryIdx > -1)
84   Объявляет — int32 GeoFaceStart = Collection.FaceStart[GeometryIdx];
85   Объявляет — int32 GeoFaceEnd = Collection.FaceCount[GeometryIdx] + Collection.FaceStart[GeometryIdx];
86   Записывает в MostCommonMaterialID значение FindMostCommonInternalMaterial(Collection, GeoFaceStart, GeoFaceEnd)
88 Если (MostCommonMaterialID == INDEX_NONE)
90   Записывает в MostCommonMaterialID значение FindMostCommonInternalMaterial(Collection, AllFaceStart, AllFaceEnd)
93   Если (MostCommonMaterialID == INDEX_NONE)
95     Записывает в MostCommonMaterialID значение 0
99 Возвращает MostCommonMaterialID
```

<a id="sym-308841"></a>

## FInternalSurfaceMaterials::GetDefaultMaterialIDForGeometry::__anon45ebc0790102

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 53 · function

```
int32 FInternalSurfaceMaterials::GetDefaultMaterialIDForGeometry::__anon45ebc0790102(const FGeometryCollection& InCollection, int32 InFaceStart, int32 InFaceEnd)
```

Лямбда AST · строки 53–77

```
52 Захват лямбды — []
55 Объявляет — TMap<int32, int32> MaterialIDCount;
56 Объявляет — int32 MaxCount = 0;
57 Объявляет — int32 MostCommonMaterialID = INDEX_NONE;
58 Объявляет — const TManagedArray<int32>& MaterialID = InCollection.MaterialID;
59 Объявляет — const TManagedArray<bool>& Internal = InCollection.Internal;
60 Цикл — for (int i = InFaceStart; i < InFaceEnd; ++i)
62   Если (!Internal[i])
64     Переходит к следующей итерации — continue;
66   Объявляет — int32 CurrID = MaterialID[i];
67   Объявляет — int32& CurrCount = MaterialIDCount.FindOrAdd(CurrID);
68   Операция — CurrCount++
70   Если (CurrCount > MaxCount)
72     Записывает в MaxCount значение CurrCount
73     Записывает в MostCommonMaterialID значение CurrID
76 Возвращает MostCommonMaterialID
```

<a id="sym-308842"></a>

## FInternalSurfaceMaterials::SetUVScaleFromCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 102 · function

```
void FInternalSurfaceMaterials::SetUVScaleFromCollection(const GeometryCollection::Facades::FCollectionMeshFacade & CollectionMesh,int32 GeometryIdx)
```

AST · строки 102–141

```
104 Объявляет — const auto& VertexArray = CollectionMesh.VertexAttribute.Get();
105 Объявляет — const auto& UV0Array = CollectionMesh.GetUVLayer(0);
106 Объявляет — const auto& IndicesArray = CollectionMesh.IndicesAttribute.Get();
107 Объявляет — const auto& FaceStartArray = CollectionMesh.FaceStartAttribute.Get();
108 Объявляет — const auto& FaceCountArray = CollectionMesh.FaceCountAttribute.Get();
110 Объявляет — int32 FaceStart = 0;
111 Объявляет — int32 FaceEnd = IndicesArray.Num();
112 Если (GeometryIdx > -1)
114   Записывает в FaceStart значение FaceStartArray[GeometryIdx]
115   Записывает в FaceEnd значение FaceCountArray[GeometryIdx] + FaceStartArray[GeometryIdx]
117 Объявляет — double UVDistance = 0;
118 Объявляет — float WorldDistance = 0;
119 Цикл — for (int32 FaceIdx = FaceStart; FaceIdx < FaceEnd; FaceIdx++)
121   Объявляет — const FIntVector& Tri = IndicesArray[FaceIdx];
122   Обновляет WorldDistance операцией += с FVector3f::Distance(VertexArray[Tri.X], VertexArray[Tri.Y])
123   Обновляет UVDistance операцией += с FVector2D::Distance(FVector2D(UV0Array[Tri.X]), FVector2D(UV0Array[Tri.Y]))
124   Обновляет WorldDistance операцией += с FVector3f::Distance(VertexArray[Tri.Z], VertexArray[Tri.Y])
125   Обновляет UVDistance операцией += с FVector2D::Distance(FVector2D(UV0Array[Tri.Z]), FVector2D(UV0Array[Tri.Y]))
126   Обновляет WorldDistance операцией += с FVector3f::Distance(VertexArray[Tri.X], VertexArray[Tri.Z])
127   Обновляет UVDistance операцией += с FVector2D::Distance(FVector2D(UV0Array[Tri.X]), FVector2D(UV0Array[Tri.Z]))
130 Вызывает ensure(FMath::IsFinite(GlobalUVScale))
131 Если (WorldDistance > 0)
133   Записывает в GlobalUVScale значение static_cast<float>(UVDistance) / WorldDistance
135 Вызывает ensure(FMath::IsFinite(GlobalUVScale))
136 Если (GlobalUVScale <= 0)
138   Записывает в GlobalUVScale значение 1
140 Вызывает ensure(FMath::IsFinite(GlobalUVScale))
```

<a id="sym-308843"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 145 · function

```
FPlanarCells::FPlanarCells(const FPlane & P)
```

AST · строки 145–149

```
147 Записывает в NumCells значение 2
148 Вызывает AddPlane(P, 0, 1)
```

<a id="sym-308844"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 151 · function

```
FPlanarCells::FPlanarCells(const TArrayView<const FVector> Sites,FVoronoiDiagram & Voronoi)
```

AST · строки 151–204

```
153 Объявляет — TArray<FVoronoiCellInfo> VoronoiCells;
154 Вызывает Voronoi.ComputeAllCells(VoronoiCells)
156 Записывает в AssumeConvexCells значение true
157 Записывает в NumCells значение VoronoiCells.Num()
158 Цикл — for (int32 CellIdx = 0; CellIdx < NumCells; CellIdx++)
160   Объявляет — int32 LocalVertexStart = -1;
162   Объявляет — const FVoronoiCellInfo& CellInfo = VoronoiCells[CellIdx];
163   Объявляет — int32 CellFaceVertexIndexStart = 0;
164   Цикл — for (int32 CellFaceIdx = 0; CellFaceIdx < CellInfo.Neighbors.Num(); CellFaceIdx++, CellFaceVertexIndexStart += 1 + CellInfo.Faces[CellFaceVertexIndexStart])
166     Объявляет — int32 NeighborIdx = CellInfo.Neighbors[CellFaceIdx];
167     Если (CellIdx < NeighborIdx)
169       Переходит к следующей итерации — continue;
172     Объявляет — FVector Normal = CellInfo.Normals[CellFaceIdx];
173     Если (Normal.IsZero())
175       Если (NeighborIdx > -1)
177         Записывает в Normal значение Sites[NeighborIdx] - Sites[CellIdx]
178         Объявляет — bool bNormalizeSucceeded = Normal.Normalize();
179         Вызывает ensureMsgf(bNormalizeSucceeded, TEXT("Voronoi diagram should not have Voronoi sites so close together!"))
181       Иначе
184         Переходит к следующей итерации — continue;
187     Объявляет — FPlane P(Normal, FVector::DotProduct(Normal, CellInfo.Vertices[CellInfo.Faces[CellFaceVertexIndexStart + 1]]));
188     Если (LocalVertexStart < 0)
190       Записывает в LocalVertexStart значение PlaneBoundaryVertices.Num()
191       Вызывает PlaneBoundaryVertices.Append(CellInfo.Vertices)
193     Объявляет — TArray<int32> PlaneBoundary;
194     Объявляет — int32 FaceSize = CellInfo.Faces[CellFaceVertexIndexStart];
195     Цикл — for (int32 i = 0; i < FaceSize; i++)
197       Объявляет — int32 CellVertexIdx = CellInfo.Faces[CellFaceVertexIndexStart + 1 + i];
198       Вызывает PlaneBoundary.Add(LocalVertexStart + CellVertexIdx)
201     Вызывает AddPlane(P, CellIdx, NeighborIdx, PlaneBoundary)
```

<a id="sym-308845"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 206 · function

```
FPlanarCells::FPlanarCells(const TArrayView<const FBox> Boxes,bool bResolveAdjacencies)
```

AST · строки 206–406

```
208 Записывает в AssumeConvexCells значение true
209 Записывает в NumCells значение Boxes.Num()
210 Объявляет — TArray<FBox> BoxesCopy(Boxes);
212 Если (!bResolveAdjacencies)
214   Цикл — for (int32 BoxIdx = 0; BoxIdx < NumCells; BoxIdx++)
216     Объявляет — const FBox& Box = Boxes[BoxIdx];
217     Объявляет — const FVector& Min = Box.Min;
218     Объявляет — const FVector& Max = Box.Max;
220     Объявляет — int32 VIdx = PlaneBoundaryVertices.Num();
221     Вызывает PlaneBoundaryVertices.Add(Min)
222     Вызывает PlaneBoundaryVertices.Add(FVector(Max.X, Min.Y, Min.Z))
223     Вызывает PlaneBoundaryVertices.Add(FVector(Max.X, Max.Y, Min.Z))
224     Вызывает PlaneBoundaryVertices.Add(FVector(Min.X, Max.Y, Min.Z))
226     Вызывает PlaneBoundaryVertices.Add(FVector(Min.X, Min.Y, Max.Z))
227     Вызывает PlaneBoundaryVertices.Add(FVector(Max.X, Min.Y, Max.Z))
228     Вызывает PlaneBoundaryVertices.Add(Max)
229     Вызывает PlaneBoundaryVertices.Add(FVector(Min.X, Max.Y, Max.Z))
231     Вызывает AddPlane(FPlane(FVector(0, 0, -1), -Min.Z), BoxIdx, -1, { VIdx + 0, VIdx + 1, VIdx + 2, VIdx + 3 })
232     Вызывает AddPlane(FPlane(FVector(0, 0, 1), Max.Z), BoxIdx, -1, { VIdx + 4, VIdx + 7, VIdx + 6, VIdx + 5 })
233     Вызывает AddPlane(FPlane(FVector(0, -1, 0), -Min.Y), BoxIdx, -1, { VIdx + 0, VIdx + 4, VIdx + 5, VIdx + 1 })
234     Вызывает AddPlane(FPlane(FVector(0, 1, 0), Max.Y), BoxIdx, -1, { VIdx + 3, VIdx + 2, VIdx + 6, VIdx + 7 })
235     Вызывает AddPlane(FPlane(FVector(-1, 0, 0), -Min.X), BoxIdx, -1, { VIdx + 0, VIdx + 3, VIdx + 7, VIdx + 4 })
236     Вызывает AddPlane(FPlane(FVector(1, 0, 0), Max.X), BoxIdx, -1, { VIdx + 1, VIdx + 5, VIdx + 6, VIdx + 2 })
239   Завершает вызов без значения
246 Объявляет — FSparseDynamicOctree3 BoxTree;
247 Объявляет — double BoxMaxDim = 0;
248 Перебор — for (const FBox& Box : Boxes)
250   Записывает в BoxMaxDim значение FMath::Max(BoxMaxDim, Box.GetSize().GetMax())
252 Записывает в BoxTree.RootDimension значение BoxMaxDim * 4
253 Цикл — for (int32 BoxIdx = 0; BoxIdx < NumCells; BoxIdx++)
255   Вызывает BoxTree.InsertObject(BoxIdx, Boxes[BoxIdx])
259 Объявляет — constexpr double AddVertTolerance = UE_DOUBLE_KINDA_SMALL_NUMBER;
260 Объявляет — TPointHashGrid3d<int32> PosToVert(AddVertTolerance * 10, INDEX_NONE);
261 Объявляет — TMap<FIntVector4, int32> VertsToPlane;
264 Объявляет — TArray<int32> OverlapIndices;
265 Объявляет — TArray<double> Overlaps[3];
266 Цикл — for (int32 BoxIdx = 0; BoxIdx < NumCells; BoxIdx++)
268   Объявляет — const FBox& Box = Boxes[BoxIdx];
269   Объявляет — const FVector& Min = Box.Min;
270   Объявляет — const FVector& Max = Box.Max;
272   Вызывает Overlaps[0].Reset()
273   Вызывает Overlaps[1].Reset()
274   Вызывает Overlaps[2].Reset()
275   Вызывает OverlapIndices.Reset()
277   Объявляет — constexpr double QueryExpandTolerance = AddVertTolerance;
279   Объявляет — FBox ExpandedBox = Box.ExpandBy(QueryExpandTolerance);
280   Вызывает BoxTree.RangeQuery(ExpandedBox, OverlapIndices)
281   Перебор — for (int32 OverlapIdx : OverlapIndices)
284     Объявляет — const FBox& OtherBox = Boxes[OverlapIdx];
285     Если (BoxIdx == OverlapIdx || !ExpandedBox.Intersect(OtherBox))
287       Переходит к следующей итерации — continue;
290     Объявляет — auto AddIfInRange = [AddVertTolerance](double Val, double RangeMin, double RangeMax, TArray<double>& AddTo) { if (Val > RangeMin + AddVertTolerance && Val < RangeMax - AddVertTolerance) { AddTo.Add(Val); } };
298     Цикл — for (int32 Dim = 0; Dim < 3; ++Dim)
300       Вызывает AddIfInRange(OtherBox.Min[Dim], Box.Min[Dim], Box.Max[Dim], Overlaps[Dim])
301       Вызывает AddIfInRange(OtherBox.Max[Dim], Box.Min[Dim], Box.Max[Dim], Overlaps[Dim])
305   Цикл — for (int32 Dim = 0; Dim < 3; ++Dim)
307     Вызывает Overlaps[Dim].Add(Box.Min[Dim])
308     Вызывает Overlaps[Dim].Add(Box.Max[Dim])
309     Вызывает Overlaps[Dim].Sort()
311     Объявляет — double Last = Overlaps[Dim][0];
312     Объявляет — int32 FillIdx = 1;
313     Цикл — for (int32 Idx = 1; Idx < Overlaps[Dim].Num(); ++Idx)
315       Если (Overlaps[Dim][Idx] - Last >= AddVertTolerance)
317         Записывает в Overlaps[Dim][FillIdx] значение Overlaps[Dim][Idx]
318         Записывает в Last значение Overlaps[Dim][Idx]
319         Операция — ++FillIdx
323     Вызывает Overlaps[Dim].SetNum(FillIdx, EAllowShrinking::No)
324     Если (Overlaps[Dim].Num() == 1)
326       Вызывает Overlaps[Dim].Add(Box.Max[Dim])
328     Иначе
331       Записывает в Overlaps[Dim].Last() значение Box.Max[Dim]
336   Объявляет — TMap<FIndex3i, int32> GridToVert;
337   Объявляет — auto GetVertex = [this, &Overlaps, &GridToVert, &PosToVert, AddVertTolerance](int32 FaceDim, int32 UDim, int32 VDim, int32 FaceCoord, int32 U, int32 V) { FIndex3i Coord; Coord[FaceDim] = FaceCoord; Coord[UDim] = U; Coord[VDim] = V; int32* FoundV = GridToVert.Find(Coord); if (FoundV) { return *FoundV; } FVector Pos(Overlaps[0][Coord.A], Overlaps[1][Coord.B], Overlaps[2][Coord.C]); TPair<int32, double> Found = PosToVert.FindNearestInRadius(Pos, AddVertTolerance, [&](const int32& Idx) {return FVector::DistSquared(Pos, PlaneBoundaryVertices[Idx]);}); if (Found.Key != INDEX_NONE) { return Found.Key; } int32 NewV = PlaneBoundaryVertices.Add(Pos); GridToVert.Add(Coord, NewV); PosToVert.InsertPointUnsafe(NewV, Pos); return NewV; };
362   Цикл — for (int32 FaceDim = 0; FaceDim < 3; ++FaceDim)
364     Цикл — for (int32 Side = 0; Side < 2; ++Side)
366       Объявляет — int32 UDim = (FaceDim + 1) % 3;
367       Объявляет — int32 VDim = (FaceDim + 2) % 3;
368       Объявляет — int32 FaceCoord = (Side == 1) ? (Overlaps[FaceDim].Num() - 1) : 0;
369       Объявляет — double FaceSign = double(Side * 2 - 1);
370       Объявляет — FVector Normal(0, 0, 0);
371       Записывает в Normal[FaceDim] значение FaceSign
372       Объявляет — double PlaneW = FaceSign * (Side == 0 ? Min[FaceDim] : Max[FaceDim]);
373       Цикл — for (int32 U = 0; U + 1 < Overlaps[UDim].Num(); ++U)
375         Цикл — for (int32 V = 0; V + 1 < Overlaps[VDim].Num(); ++V)
377           Объявляет — int32 V00 = GetVertex(FaceDim, UDim, VDim, FaceCoord, U, V);
378           Объявляет — int32 V10 = GetVertex(FaceDim, UDim, VDim, FaceCoord, U + 1, V);
379           Объявляет — int32 V11 = GetVertex(FaceDim, UDim, VDim, FaceCoord, U + 1, V + 1);
380           Объявляет — int32 V01 = GetVertex(FaceDim, UDim, VDim, FaceCoord, U, V + 1);
382           Объявляет — FIntVector4 FaceKey(V00, V10, V11, V01);
383           Объявляет — int32* FoundPlane = VertsToPlane.Find(FaceKey);
384           Если (FoundPlane)
386             Записывает в PlaneCells[*FoundPlane].Value значение BoxIdx
387             Переходит к следующей итерации — continue;
390           Объявляет — TArray<int32> BoundaryVerts;
391           Если (Side == 0)
393             Записывает в BoundaryVerts значение { V00, V10, V11, V01 }
395           Иначе
397             Записывает в BoundaryVerts значение { V10, V00, V01, V11 }
399           Вызывает VertsToPlane.Add(FaceKey, AddPlane(FPlane(Normal, PlaneW), BoxIdx, -1, BoundaryVerts))
```

<a id="sym-308846"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790202

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 291 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790202(double Val, double RangeMin, double RangeMax, TArray<double>& AddTo)
```

Лямбда AST · строки 291–296

```
290 Захват лямбды — [AddVertTolerance]
292 Если (Val > RangeMin + AddVertTolerance && Val < RangeMax - AddVertTolerance)
294   Вызывает AddTo.Add(Val)
```

<a id="sym-308847"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790302

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 338 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790302(int32 FaceDim, int32 UDim, int32 VDim, int32 FaceCoord, int32 U, int32 V)
```

Лямбда AST · строки 338–359

```
337 Захват лямбды — [this, &Overlaps, &GridToVert, &PosToVert, AddVertTolerance]
339 Объявляет — FIndex3i Coord;
340 Записывает в Coord[FaceDim] значение FaceCoord
341 Записывает в Coord[UDim] значение U
342 Записывает в Coord[VDim] значение V
343 Объявляет — int32* FoundV = GridToVert.Find(Coord);
344 Если (FoundV)
346   Возвращает *FoundV
348 Объявляет — FVector Pos(Overlaps[0][Coord.A], Overlaps[1][Coord.B], Overlaps[2][Coord.C]);
349 Объявляет — TPair<int32, double> Found = PosToVert.FindNearestInRadius(Pos, AddVertTolerance, [&](const int32& Idx) {return FVector::DistSquared(Pos, PlaneBoundaryVertices[Idx]);});
350 Если (Found.Key != INDEX_NONE)
352   Возвращает Found.Key
355 Объявляет — int32 NewV = PlaneBoundaryVertices.Add(Pos);
356 Вызывает GridToVert.Add(Coord, NewV)
357 Вызывает PosToVert.InsertPointUnsafe(NewV, Pos)
358 Возвращает NewV
```

<a id="sym-308848"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790302::__anon45ebc0790402

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 349 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790302::__anon45ebc0790402(const int32& Idx)
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [&]
349 Возвращает FVector::DistSquared(Pos, PlaneBoundaryVertices[Idx])
```

<a id="sym-308849"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 408 · function

```
FPlanarCells::FPlanarCells(const FBox & Region,const FIntVector & CubesPerAxis)
```

AST · строки 408–479

```
410 Записывает в AssumeConvexCells значение true
411 Записывает в NumCells значение CubesPerAxis.X * CubesPerAxis.Y * CubesPerAxis.Z
414 Объявляет — auto ToIdx = [](const FIntVector &PerAxis, int32 Xi, int32 Yi, int32 Zi) { if (Xi < 0 || Xi >= PerAxis.X || Yi < 0 || Yi >= PerAxis.Y || Zi < 0 || Zi >= PerAxis.Z) { return -1; } else { return Xi + Yi * (PerAxis.X) + Zi * (PerAxis.X * PerAxis.Y); } };
426 Объявляет — auto ToIdxUnsafe = [](const FIntVector &PerAxis, int32 Xi, int32 Yi, int32 Zi) { return Xi + Yi * (PerAxis.X) + Zi * (PerAxis.X * PerAxis.Y); };
431 Объявляет — FIntVector VertsPerAxis = CubesPerAxis + FIntVector(1);
432 Вызывает PlaneBoundaryVertices.SetNum(VertsPerAxis.X * VertsPerAxis.Y * VertsPerAxis.Z)
434 Объявляет — FVector Diagonal = Region.Max - Region.Min;
435 Объявляет — FVector CellSizes( Diagonal.X / CubesPerAxis.X, Diagonal.Y / CubesPerAxis.Y, Diagonal.Z / CubesPerAxis.Z );
440 Объявляет — int32 VertIdx = 0;
441 Цикл — for (int32 Zi = 0; Zi < VertsPerAxis.Z; Zi++)
443   Цикл — for (int32 Yi = 0; Yi < VertsPerAxis.Y; Yi++)
445     Цикл — for (int32 Xi = 0; Xi < VertsPerAxis.X; Xi++)
447       Записывает в PlaneBoundaryVertices[VertIdx] значение Region.Min + FVector(Xi * CellSizes.X, Yi * CellSizes.Y, Zi * CellSizes.Z)
448       Вызывает ensure(VertIdx == ToIdxUnsafe(VertsPerAxis, Xi, Yi, Zi))
449       Операция — VertIdx++
453 Объявляет — float Z = static_cast<float>( Region.Min.Z );
454 Объявляет — int32 ZSliceSize = VertsPerAxis.X * VertsPerAxis.Y;
455 Объявляет — int32 VIdxOffs[8] = { 0, 1, VertsPerAxis.X + 1, VertsPerAxis.X, ZSliceSize, ZSliceSize + 1, ZSliceSize + VertsPerAxis.X + 1, ZSliceSize + VertsPerAxis.X };
456 Цикл — for (int32 Zi = 0; Zi < CubesPerAxis.Z; Zi++, Z += static_cast<float>(CellSizes.Z))
458   Объявляет — float Y = static_cast<float>( Region.Min.Y );
459   Объявляет — float ZN = Z + static_cast<float>(CellSizes.Z);
460   Цикл — for (int32 Yi = 0; Yi < CubesPerAxis.Y; Yi++, Y += static_cast<float>(CellSizes.Y))
462     Объявляет — float X = static_cast<float>(Region.Min.X);
463     Объявляет — float YN = Y + static_cast<float>(CellSizes.Y);
464     Цикл — for (int32 Xi = 0; Xi < CubesPerAxis.X; Xi++, X += static_cast<float>(CellSizes.X))
466       Объявляет — float XN = X + static_cast<float>( CellSizes.X );
467       Объявляет — int VIdx = ToIdxUnsafe(VertsPerAxis, Xi, Yi, Zi);
468       Объявляет — int BoxIdx = ToIdxUnsafe(CubesPerAxis, Xi, Yi, Zi);
470       Вызывает AddPlane(FPlane(FVector(0, 0, -1), -Z), BoxIdx, ToIdx(CubesPerAxis, Xi, Yi, Zi-1), { VIdx + VIdxOffs[0], VIdx + VIdxOffs[1], VIdx + VIdxOffs[2], VIdx + VIdxOffs[3] })
471       Вызывает AddPlane(FPlane(FVector(0, 0, 1), ZN), BoxIdx, ToIdx(CubesPerAxis, Xi, Yi, Zi+1), { VIdx + VIdxOffs[4], VIdx + VIdxOffs[7], VIdx + VIdxOffs[6], VIdx + VIdxOffs[5] })
472       Вызывает AddPlane(FPlane(FVector(0, -1, 0), -Y), BoxIdx, ToIdx(CubesPerAxis, Xi, Yi-1, Zi), { VIdx + VIdxOffs[0], VIdx + VIdxOffs[4], VIdx + VIdxOffs[5], VIdx + VIdxOffs[1] })
473       Вызывает AddPlane(FPlane(FVector(0, 1, 0), YN), BoxIdx, ToIdx(CubesPerAxis, Xi, Yi+1, Zi), { VIdx + VIdxOffs[3], VIdx + VIdxOffs[2], VIdx + VIdxOffs[6], VIdx + VIdxOffs[7] })
474       Вызывает AddPlane(FPlane(FVector(-1, 0, 0), -X), BoxIdx, ToIdx(CubesPerAxis, Xi-1, Yi, Zi), { VIdx + VIdxOffs[0], VIdx + VIdxOffs[3], VIdx + VIdxOffs[7], VIdx + VIdxOffs[4] })
475       Вызывает AddPlane(FPlane(FVector(1, 0, 0), XN), BoxIdx, ToIdx(CubesPerAxis, Xi+1, Yi, Zi), { VIdx + VIdxOffs[1], VIdx + VIdxOffs[5], VIdx + VIdxOffs[6], VIdx + VIdxOffs[2] })
```

<a id="sym-308850"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790502

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 415 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790502(const FIntVector &PerAxis, int32 Xi, int32 Yi, int32 Zi)
```

Лямбда AST · строки 415–424

```
414 Захват лямбды — []
416 Если (Xi < 0 || Xi >= PerAxis.X || Yi < 0 || Yi >= PerAxis.Y || Zi < 0 || Zi >= PerAxis.Z)
418   Возвращает -1
420 Иначе
422   Возвращает Xi + Yi * (PerAxis.X) + Zi * (PerAxis.X * PerAxis.Y)
```

<a id="sym-308851"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790602

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 427 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790602(const FIntVector &PerAxis, int32 Xi, int32 Yi, int32 Zi)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — []
428 Возвращает Xi + Yi * (PerAxis.X) + Zi * (PerAxis.X * PerAxis.Y)
```

<a id="sym-308852"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 481 · function

```
FPlanarCells::FPlanarCells(const FBox & Region,const TArrayView<const FColor> Image,int32 Width,int32 Height)
```

AST · строки 481–715

```
483 Объявляет — const double SimplificationTolerance = 0.0;
485 Объявляет — const FColor OutsideColor(0, 0, 0);
487 Объявляет — int32 NumPix = Width * Height;
488 Вызывает check(Image.Num() == NumPix)
491 Операция — struct UnionFindInfo { int32 GroupIdx; int32 Size; }
497 Объявляет — TArray<UnionFindInfo> PixCellUnions;
498 Объявляет — TArray<int32> PixCells;
500 Вызывает PixCellUnions.SetNumUninitialized(NumPix)
501 Вызывает PixCells.SetNumUninitialized(NumPix)
502 Цикл — for (int32 i = 0; i < NumPix; ++i)
504   Если (Image[i] == OutsideColor)
506     Записывает в PixCellUnions[i].GroupIdx значение -1
507     Записывает в PixCellUnions[i].Size значение 0
508     Записывает в PixCells[i] значение -1
510   Иначе
512     Записывает в PixCellUnions[i].GroupIdx значение i
513     Записывает в PixCellUnions[i].Size значение 1
514     Записывает в PixCells[i] значение -2
517 Объявляет — auto FindGroup = [&](int Idx) { int GroupIdx = Idx; int findIters = 0; while (PixCellUnions[GroupIdx].GroupIdx != GroupIdx) { ensure(findIters++ < 10); // if this while loop iterates more than a few times, there's probably a bug in the unionfind PixCellUnions[GroupIdx].GroupIdx = PixCellUnions[PixCellUnions[GroupIdx].GroupIdx].GroupIdx; GroupIdx = PixCellUnions[GroupIdx].GroupIdx; } return GroupIdx; };
530 Объявляет — auto MergeGroup = [&](int A, int B) { int GroupA = FindGroup(A); int GroupB = FindGroup(B); if (GroupA == GroupB) { return; } if (PixCellUnions[GroupA].Size > PixCellUnions[GroupB].Size) { Swap(GroupA, GroupB); } PixCellUnions[GroupA].GroupIdx = GroupB; PixCellUnions[GroupB].Size += PixCellUnions[GroupA].Size; };
545 Объявляет — int32 YOffs[4] = { -1, 0, 0, 1 };
546 Объявляет — int32 XOffs[4] = { 0, -1, 1, 0 };
547 Цикл — for (int32 Yi = 0; Yi < Height; Yi++)
549   Цикл — for (int32 Xi = 0; Xi < Width; Xi++)
551     Объявляет — int32 Pi = Xi + Yi * Width;
552     Если (PixCells[Pi] == -1)
554       Переходит к следующей итерации — continue;
556     Цикл — for (int Oi = 0; Oi < 4; Oi++)
558       Объявляет — int32 Yn = Yi + YOffs[Oi];
559       Объявляет — int32 Xn = Xi + XOffs[Oi];
560       Объявляет — int32 Pn = Xn + Yn * Width;
561       Если (Xn < 0 || Xn >= Width || Yn < 0 || Yn >= Height || PixCells[Pn] == -1)
563         Переходит к следующей итерации — continue;
566       Вызывает MergeGroup(Pi, Pn)
571 Записывает в NumCells значение 0
572 Цикл — for (int32 Pi = 0; Pi < NumPix; Pi++)
574   Если (PixCells[Pi] == -1)
576     Переходит к следующей итерации — continue;
578   Объявляет — int32 GroupID = FindGroup(Pi);
579   Если (PixCells[GroupID] == -2)
581     Записывает в PixCells[GroupID] значение NumCells++
583   Записывает в PixCells[Pi] значение PixCells[GroupID]
587 Объявляет — int32 CWidth = Width + 1;
588 Объявляет — int32 CHeight = Height + 1;
589 Объявляет — int32 NumCorners = CWidth * CHeight;
590 Объявляет — TArray<int32> CornerIndices;
591 Вызывает CornerIndices.SetNumZeroed(NumCorners)
593 Объявляет — TArray<TMap<int32, TArray<int32>>> PerCellBoundaryEdgeArrays;
594 Объявляет — TArray<TArray<TArray<int32>>> CellBoundaryCorners;
595 Вызывает PerCellBoundaryEdgeArrays.SetNum(NumCells)
596 Вызывает CellBoundaryCorners.SetNum(NumCells)
598 Объявляет — int32 COffX1[4] = { 1,0,1,0 };
599 Объявляет — int32 COffX0[4] = { 0,0,1,1 };
600 Объявляет — int32 COffY1[4] = { 0,0,1,1 };
601 Объявляет — int32 COffY0[4] = { 0,1,0,1 };
602 Цикл — for (int32 Yi = 0; Yi < Height; Yi++)
604   Цикл — for (int32 Xi = 0; Xi < Width; Xi++)
606     Объявляет — int32 Pi = Xi + Yi * Width;
607     Объявляет — int32 Cell = PixCells[Pi];
608     Если (Cell == -1)
610       Переходит к следующей итерации — continue;
612     Цикл — for (int Oi = 0; Oi < 4; Oi++)
614       Объявляет — int32 Yn = Yi + YOffs[Oi];
615       Объявляет — int32 Xn = Xi + XOffs[Oi];
616       Объявляет — int32 Pn = Xn + Yn * Width;
619       Если (Xn < 0 || Xn >= Width || Yn < 0 || Yn >= Height || PixCells[Pn] != PixCells[Pi])
621         Объявляет — int32 C0 = Xi + COffX0[Oi] + CWidth * (Yi + COffY0[Oi]);
622         Объявляет — int32 C1 = Xi + COffX1[Oi] + CWidth * (Yi + COffY1[Oi]);
623         Объявляет — TArray<int32> Chain = { C0, C1 };
624         Объявляет — int32 Last;
625         Цикл с условием — while (PerCellBoundaryEdgeArrays[Cell].Contains(Last = Chain.Last()))
627           Вызывает Chain.Pop(EAllowShrinking::No)
628           Вызывает Chain.Append(PerCellBoundaryEdgeArrays[Cell][Last])
629           Вызывает PerCellBoundaryEdgeArrays[Cell].Remove(Last)
631         Если (Last == C0)
633           Вызывает CellBoundaryCorners[Cell].Add(Chain)
635         Иначе
637           Вызывает PerCellBoundaryEdgeArrays[Cell].Add(Chain[0], Chain)
644 Объявляет — FVector RegionDiagonal = Region.Max - Region.Min;
646 Цикл — for (int32 CellIdx = 0; CellIdx < NumCells; CellIdx++)
648   Вызывает ensure(CellBoundaryCorners[CellIdx].Num() > 0)
649   Вызывает ensure(PerCellBoundaryEdgeArrays[CellIdx].Num() == 0)
650   Вызывает ensureMsgf(CellBoundaryCorners[CellIdx].Num() == 1, TEXT("Have not implemented support for regions with holes!"))
652   Объявляет — int32 BoundaryStart = PlaneBoundaryVertices.Num();
653   Объявляет — const TArray<int32>& Bounds = CellBoundaryCorners[CellIdx][0];
654   Объявляет — int32 Dx = 0, Dy = 0;
655   Объявляет — auto CornerIdxToPos = [&](int32 CornerID) { int32 Xi = CornerID % CWidth; int32 Yi = CornerID / CWidth; return FVector2D( Region.Min.X + Xi * RegionDiagonal.X / float(Width), Region.Min.Y + Yi * RegionDiagonal.Y / float(Height) ); };
665   Объявляет — FVector2D LastP = CornerIdxToPos(Bounds[0]);
666   Объявляет — int32 NumBoundVerts = 0;
667   Объявляет — TArray<int32> FrontBound;
668   Цикл — for (int32 BoundIdx = 1; BoundIdx < Bounds.Num(); BoundIdx++)
670     Объявляет — FVector2D NextP = CornerIdxToPos(Bounds[BoundIdx]);
671     Объявляет — FVector2D Dir = NextP - LastP;
672     Вызывает Dir.Normalize()
673     Объявляет — int BoundSkip = BoundIdx;
674     Цикл с условием — while (++BoundSkip < Bounds.Num())
676       Объявляет — FVector2D SkipP = CornerIdxToPos(Bounds[BoundSkip]);
677       Если (FVector2D::DotProduct(SkipP - NextP, Dir) < 1e-6)
679         Выходит из ближайшего цикла или switch — break;
681       Записывает в NextP значение SkipP
682       Записывает в BoundIdx значение BoundSkip
684     Вызывает PlaneBoundaryVertices.Add(FVector(NextP.X, NextP.Y, Region.Min.Z))
685     Вызывает PlaneBoundaryVertices.Add(FVector(NextP.X, NextP.Y, Region.Max.Z))
686     Объявляет — int32 Front = BoundaryStart + NumBoundVerts * 2;
687     Объявляет — int32 Back = Front + 1;
688     Вызывает FrontBound.Add(Front)
689     Если (NumBoundVerts > 0)
691       Вызывает AddPlane(FPlane(PlaneBoundaryVertices.Last(), FVector(Dir.Y, -Dir.X, 0)), CellIdx, -1, {Back, Front, Front - 2, Back - 2})
694     Операция — NumBoundVerts++
695     Записывает в LastP значение NextP
699   Объявляет — FVector2D Dir = CornerIdxToPos(Bounds[1]) - LastP;
700   Вызывает Dir.Normalize()
701   Вызывает AddPlane(FPlane(PlaneBoundaryVertices.Last(), FVector(Dir.Y, -Dir.X, 0)), CellIdx, -1, {BoundaryStart+1, BoundaryStart, BoundaryStart+NumBoundVerts*2-2, BoundaryStart+NumBoundVerts*2-1})
704   Вызывает AddPlane(FPlane(Region.Min, FVector(0, 0, -1)), CellIdx, -1, FrontBound)
705   Объявляет — TArray<int32> BackBound;
705   Вызывает BackBound.SetNum(FrontBound.Num())
706   Цикл — for (int32 Idx = 0, N = BackBound.Num(); Idx < N; Idx++)
708     Записывает в BackBound[Idx] значение FrontBound[N - 1 - Idx] + 1
710   Вызывает AddPlane(FPlane(Region.Max, FVector(0, 0, 1)), CellIdx, -1, BackBound)
714 Записывает в AssumeConvexCells значение false
```

<a id="sym-308853"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790702

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 517 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790702(int Idx)
```

Лямбда AST · строки 517–529

```
517 Захват лямбды — [&]
518 Объявляет — int GroupIdx = Idx;
520 Объявляет — int findIters = 0;
521 Цикл с условием — while (PixCellUnions[GroupIdx].GroupIdx != GroupIdx)
523   Вызывает ensure(findIters++ < 10)
524   Записывает в PixCellUnions[GroupIdx].GroupIdx значение PixCellUnions[PixCellUnions[GroupIdx].GroupIdx].GroupIdx
525   Записывает в GroupIdx значение PixCellUnions[GroupIdx].GroupIdx
528 Возвращает GroupIdx
```

<a id="sym-308854"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790802

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 530 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790802(int A, int B)
```

Лямбда AST · строки 530–543

```
530 Захват лямбды — [&]
531 Объявляет — int GroupA = FindGroup(A);
532 Объявляет — int GroupB = FindGroup(B);
533 Если (GroupA == GroupB)
535   Завершает вызов без значения
537 Если (PixCellUnions[GroupA].Size > PixCellUnions[GroupB].Size)
539   Вызывает Swap(GroupA, GroupB)
541 Записывает в PixCellUnions[GroupA].GroupIdx значение GroupB
542 Обновляет PixCellUnions[GroupB].Size операцией += с PixCellUnions[GroupA].Size
```

<a id="sym-308855"></a>

## FPlanarCells::FPlanarCells::__anon45ebc0790902

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 656 · function

```
FPlanarCells::FPlanarCells::__anon45ebc0790902(int32 CornerID)
```

Лямбда AST · строки 656–663

```
655 Захват лямбды — [&]
657 Объявляет — int32 Xi = CornerID % CWidth;
658 Объявляет — int32 Yi = CornerID / CWidth;
659 Возвращает FVector2D( Region.Min.X + Xi * RegionDiagonal.X / float(Width), Region.Min.Y + Yi * RegionDiagonal.Y / float(Height) )
```

<a id="sym-308856"></a>

## FPlanarCells::DiscardCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 718 · function

```
void FPlanarCells::DiscardCells(TFunctionRef<bool (int32)> KeepFunc,bool bKeepNeighbors)
```

AST · строки 718–799

```
720 Объявляет — TArray<int32> OldToNew;
721 Вызывает OldToNew.Init(-1, NumCells)
722 Объявляет — int32 KeptCells = 0;
723 Цикл — for (int32 CellIdx = 0; CellIdx < NumCells; ++CellIdx)
725   Если (KeepFunc(CellIdx))
727     Записывает в OldToNew[CellIdx] значение KeptCells++
730 Если (bKeepNeighbors && KeptCells < NumCells)
732   Перебор — for (const TPair<int32, int32>& Neighbors : PlaneCells)
734     Если (Neighbors.Key < 0 || Neighbors.Value < 0)
736       Переходит к следующей итерации — continue;
738     Объявляет — bool bKeptKey = KeepFunc(Neighbors.Key);
739     Объявляет — bool bKeptValue = KeepFunc(Neighbors.Value);
740     Если (bKeptKey != bKeptValue)
742       Объявляет — int32 Nbr = bKeptKey ? Neighbors.Value : Neighbors.Key;
743       Если (OldToNew[Nbr] < 0)
745         Записывает в OldToNew[Nbr] значение KeptCells++
750 Если (KeptCells == NumCells)
752   Завершает вызов без значения
755 Записывает в NumCells значение KeptCells
756 Цикл — for (int32 PlaneIdx = 0; PlaneIdx < Planes.Num(); ++PlaneIdx)
758   Объявляет — TPair<int32, int32> Cells = PlaneCells[PlaneIdx];
759   Записывает в Cells.Key значение Cells.Key > -1 ? OldToNew[Cells.Key] : -1
760   Записывает в Cells.Value значение Cells.Value > -1 ? OldToNew[Cells.Value] : -1
761   Если (Cells.Key == Cells.Value && Cells.Key == -1)
763     Вызывает PlaneCells.RemoveAtSwap(PlaneIdx, EAllowShrinking::No)
764     Вызывает Planes.RemoveAtSwap(PlaneIdx, EAllowShrinking::No)
765     Вызывает PlaneBoundaries.RemoveAtSwap(PlaneIdx, EAllowShrinking::No)
766     Операция — PlaneIdx--
768   Иначе
772     Если (Cells.Key < 0)
774       Вызывает Swap(Cells.Key, Cells.Value)
775       Вызывает Algo::Reverse(PlaneBoundaries[PlaneIdx])
776       Записывает в Planes[PlaneIdx] значение Planes[PlaneIdx].Flip()
778     Записывает в PlaneCells[PlaneIdx] значение Cells
783 Объявляет — TArray<int32> OldToNewVertex;
784 Вызывает OldToNewVertex.Init(-1, PlaneBoundaryVertices.Num())
785 Объявляет — TArray<FVector> NewBoundaryVertices;
786 Перебор — for (TArray<int32>& PlaneBoundary : PlaneBoundaries)
788   Перебор — for (int32& VID : PlaneBoundary)
790     Объявляет — int32& NewVID = OldToNewVertex[VID];
791     Если (NewVID < 0)
793       Записывает в NewVID значение NewBoundaryVertices.Add(PlaneBoundaryVertices[VID])
795     Записывает в VID значение NewVID
798 Записывает в PlaneBoundaryVertices значение MoveTemp(NewBoundaryVertices)
```

<a id="sym-308857"></a>

## CutWithPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 804 · function

```
int32 CutWithPlanarCells(FPlanarCells & Cells,FGeometryCollection & Source,int32 TransformIdx,double Grout,double CollisionSampleSpacing,int32 RandomSeed,const TOptional<FTransform> & TransformCollection,bool bIncludeOutsideCellInOutput,bool bSetDefaultInternalMaterialsFromCollection,FProgressCancel * Progress,FVector CellsOrigin,FIslandSplitSettings IslandSplitSettings)
```

AST · строки 804–821

```
819 Объявляет — TArray<int32> TransformIndices { TransformIdx };
820 Возвращает CutMultipleWithPlanarCells(Cells, Source, TransformIndices, Grout, CollisionSampleSpacing, RandomSeed, TransformCollection, bIncludeOutsideCellInOutput, bSetDefaultInternalMaterialsFromCollection, Progress, CellsOrigin, IslandSplitSettings)
```

<a id="sym-308858"></a>

## CutMultipleWithMultiplePlanes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 824 · function

```
int32 CutMultipleWithMultiplePlanes(const TArrayView<const FPlane> & Planes,FInternalSurfaceMaterials & InternalSurfaceMaterials,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double Grout,double CollisionSampleSpacing,int32 RandomSeed,const TOptional<FTransform> & TransformCollection,bool bSetDefaultInternalMaterialsFromCollection,FProgressCancel * Progress,FIslandSplitSettings IslandSplitSettings)
```

AST · строки 824–890

```
838 Объявляет — FProgressCancel::FProgressScope PrepareScope = FProgressCancel::CreateScopeTo(Progress, .1f, LOCTEXT("CutWithMultiplePlanesInit", "Preparing to cut with planes"));
839 Объявляет — int32 OrigNumGeom = Collection.FaceCount.Num();
840 Объявляет — int32 CurNumGeom = OrigNumGeom;
842 Объявляет — GeometryCollection::Facades::FCollectionMeshFacade CollectionMesh(Collection);
843 Если (!CollectionMesh.IsValid())
845   Возвращает -1
848 Если (bSetDefaultInternalMaterialsFromCollection)
850   Вызывает InternalSurfaceMaterials.SetUVScaleFromCollection(CollectionMesh)
854 Объявляет — FTransform CollectionToWorld = TransformCollection.Get(FTransform::Identity);
855 Объявляет — FTransform CollectionToWorldCentered;
856 Объявляет — FVector Origin = PlanarCut_Locals::SeparateTranslation(CollectionToWorld, CollectionToWorldCentered);
859 Объявляет — TArray<FPlane> CenteredPlanes;
860 Вызывает CenteredPlanes.Reserve(Planes.Num())
861 Перебор — for (const FPlane& Plane : Planes)
863   Вызывает CenteredPlanes.Add(Plane.TranslateBy(-Origin))
866 Объявляет — FDynamicMeshCollection MeshCollection(&Collection, TransformIndices, CollectionToWorldCentered);
868 Вызывает PrepareScope.Done()
869 Если (Progress && Progress->Cancelled())
871   Возвращает -1
873 Объявляет — FProgressCancel::FProgressScope CutScope = FProgressCancel::CreateScopeTo(Progress, .99f, LOCTEXT("CutWithMultiplePlanesBody", "Cutting with planes"));
875 Объявляет — int32 NewGeomStartIdx = -1;
876 Записывает в NewGeomStartIdx значение MeshCollection.CutWithMultiplePlanes(CenteredPlanes, Grout, CollisionSampleSpacing, IslandSplitSettings, RandomSeed, &Collection, InternalSurfaceMaterials, bSetDefaultInternalMaterialsFromCollection, Progress)
878 Вызывает CutScope.Done()
879 Если (Progress && Progress->Cancelled())
881   Возвращает -1
883 Объявляет — FProgressCancel::FProgressScope ReindexScope = FProgressCancel::CreateScopeTo(Progress, 1);
885 Вызывает Collection.ReindexMaterials()
887 Вызывает ReindexScope.Done()
889 Возвращает NewGeomStartIdx
```

<a id="sym-308859"></a>

## CreateCuttingSurfacePreview

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 892 · function

```
void CreateCuttingSurfacePreview(const FPlanarCells & Cells,const FBox & Bounds,double Grout,int32 RandomSeed,FDynamicMesh3 & OutCuttingMeshes,TFunctionRef<bool (int)> FilterCellsFunc,const TOptional<FTransform> & TransformCollection,FProgressCancel * Progress,FVector CellsOrigin)
```

AST · строки 892–935

```
904 Объявляет — FTransform CollectionToWorld = TransformCollection.Get(FTransform::Identity);
906 Объявляет — FTransform CollectionToWorldCentered = CollectionToWorld * FTransform(-CellsOrigin);
908 Объявляет — FProgressCancel::FProgressScope SurfaceScope = FProgressCancel::CreateScopeTo(Progress, .99f);
909 Объявляет — UE::Geometry::FAxisAlignedBox3d GeoBounds(Bounds);
910 Объявляет — double OnePercentExtend = GeoBounds.MaxDim() * .01;
911 Объявляет — FRandomStream RandomStream(RandomSeed);
912 Объявляет — FCellMeshes CellMeshes(0, RandomStream, Cells, GeoBounds, Grout, OnePercentExtend, false);
913 Вызывает SurfaceScope.Done()
915 Если (Progress && Progress->Cancelled())
917   Завершает вызов без значения
920 Объявляет — FProgressCancel::FProgressScope AppendScope = FProgressCancel::CreateScopeTo(Progress, 1.0);
921 Вызывает OutCuttingMeshes.Clear()
922 Вызывает OutCuttingMeshes.EnableAttributes()
923 Объявляет — FDynamicMeshEditor Editor(&OutCuttingMeshes);
925 Объявляет — FMeshIndexMappings IndexMaps;
926 Цикл — for (int32 CellIdx = 0; CellIdx < CellMeshes.CellMeshes.Num(); ++CellIdx)
928   Если (FilterCellsFunc(CellIdx))
930     Вызывает Editor.AppendMesh(&CellMeshes.CellMeshes[CellIdx].AugMesh, IndexMaps)
934 Вызывает AppendScope.Done()
```

<a id="sym-308860"></a>

## CutMultipleWithPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 938 · function

```
int32 CutMultipleWithPlanarCells(FPlanarCells & Cells,FGeometryCollection & Source,const TArrayView<const int32> & TransformIndices,double Grout,double CollisionSampleSpacing,int32 RandomSeed,const TOptional<FTransform> & TransformCollection,bool bIncludeOutsideCellInOutput,bool bSetDefaultInternalMaterialsFromCollection,FProgressCancel * Progress,FVector CellsOrigin,FIslandSplitSettings IslandSplitSettings)
```

AST · строки 938–996

```
953 Объявляет — FProgressCancel::FProgressScope CreateMeshCollectionScope = FProgressCancel::CreateScopeTo(Progress, .1f);
954 Если (bSetDefaultInternalMaterialsFromCollection)
956   Вызывает Cells.InternalSurfaceMaterials.SetUVScaleFromCollection(Source)
959 Объявляет — FTransform CollectionToWorld = TransformCollection.Get(FTransform::Identity);
961 Объявляет — FTransform CollectionToWorldCentered = CollectionToWorld * FTransform(-CellsOrigin);
963 Объявляет — FDynamicMeshCollection MeshCollection(&Source, TransformIndices, CollectionToWorldCentered);
964 Вызывает CreateMeshCollectionScope.Done()
966 Если (Progress && Progress->Cancelled())
968   Возвращает -1
971 Объявляет — FProgressCancel::FProgressScope CellMeshScope = FProgressCancel::CreateScopeTo(Progress, .1f);
972 Объявляет — double OnePercentExtend = MeshCollection.Bounds.MaxDim() * .01;
973 Объявляет — FRandomStream RandomStream(RandomSeed);
974 Объявляет — FCellMeshes CellMeshes(Source.NumUVLayers(), RandomStream, Cells, MeshCollection.Bounds, Grout, OnePercentExtend, bIncludeOutsideCellInOutput);
975 Вызывает CellMeshScope.Done()
977 Если (Progress && Progress->Cancelled())
979   Возвращает -1
982 Объявляет — FProgressCancel::FProgressScope CutScope = FProgressCancel::CreateScopeTo(Progress, .99f);
983 Объявляет — int32 NewGeomStartIdx = -1;
984 Записывает в NewGeomStartIdx значение MeshCollection.CutWithCellMeshes(Cells.InternalSurfaceMaterials, Cells.PlaneCells, CellMeshes, IslandSplitSettings, &Source, bSetDefaultInternalMaterialsFromCollection, CollisionSampleSpacing)
985 Вызывает CutScope.Done()
987 Если (Progress && Progress->Cancelled())
989   Возвращает -1
992 Объявляет — FProgressCancel::FProgressScope ReindexScope = FProgressCancel::CreateScopeTo(Progress, 1);
993 Вызывает Source.ReindexMaterials()
994 Вызывает ReindexScope.Done()
995 Возвращает NewGeomStartIdx
```

<a id="sym-308861"></a>

## SplitIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 998 · function

```
int32 SplitIslands(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double CollisionSampleSpacing,FProgressCancel * Progress,FIslandSplitSettings IslandSplitSettings)
```

AST · строки 998–1032

```
1006 Объявляет — FProgressCancel::FProgressScope CreateMeshCollectionScope = FProgressCancel::CreateScopeTo(Progress, .1f);
1008 Объявляет — FTransform CollectionToWorld = FTransform::Identity;
1010 Объявляет — FDynamicMeshCollection MeshCollection(&Collection, TransformIndices, CollectionToWorld);
1011 Вызывает CreateMeshCollectionScope.Done()
1013 Если (Progress && Progress->Cancelled())
1015   Возвращает -1
1018 Объявляет — FProgressCancel::FProgressScope SplitScope = FProgressCancel::CreateScopeTo(Progress, .99f);
1019 Объявляет — int32 NewGeomStartIdx = -1;
1020 Записывает в NewGeomStartIdx значение MeshCollection.SplitAllIslands(&Collection, CollisionSampleSpacing, IslandSplitSettings)
1021 Вызывает SplitScope.Done()
1023 Если (Progress && Progress->Cancelled())
1025   Возвращает -1
1028 Объявляет — FProgressCancel::FProgressScope ReindexScope = FProgressCancel::CreateScopeTo(Progress, 1);
1029 Вызывает Collection.ReindexMaterials()
1030 Вызывает ReindexScope.Done()
1031 Возвращает NewGeomStartIdx
```

<a id="sym-308862"></a>

## ConvertMeshDescriptionToCuttingDynamicMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1034 · function

```
FDynamicMesh3 ConvertMeshDescriptionToCuttingDynamicMesh(const FMeshDescription * CuttingMesh,int32 NumUVLayers,FProgressCancel * Progress)
```

AST · строки 1034–1137

```
1037 Объявляет — FMeshDescriptionToDynamicMesh Converter;
1038 Объявляет — FDynamicMesh3 FullMesh;
1039 Вызывает Converter.Convert(CuttingMesh, FullMesh, true)
1040 Объявляет — bool bHasInvalidNormals, bHasInvalidTangents;
1041 Вызывает FStaticMeshOperations::HasInvalidVertexInstanceNormalsOrTangents(*CuttingMesh, bHasInvalidNormals, bHasInvalidTangents)
1042 Если (bHasInvalidNormals || bHasInvalidTangents)
1044   Объявляет — FDynamicMeshAttributeSet& Attribs = *FullMesh.Attributes();
1045   Объявляет — FDynamicMeshNormalOverlay* NTB[3]{ Attribs.PrimaryNormals(), Attribs.PrimaryTangents(), Attribs.PrimaryBiTangents() };
1046   Если (bHasInvalidNormals)
1048     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(NTB[0], false)
1050   Объявляет — FMeshTangentsf Tangents(&FullMesh);
1051   Вызывает Tangents.ComputeTriVertexTangents(NTB[0], Attribs.PrimaryUV(), { true, true })
1052   Вызывает Tangents.CopyToOverlays(FullMesh)
1055 Если (Progress && Progress->Cancelled())
1057   Возвращает FDynamicMesh3()
1060 Объявляет — FDynamicMesh3 DynamicCuttingMesh;
1061 Вызывает SetGeometryCollectionAttributes(DynamicCuttingMesh, NumUVLayers)
1063 Если (Progress && Progress->Cancelled())
1065   Возвращает FDynamicMesh3()
1070 Если (ensure(FullMesh.HasAttributes() && FullMesh.Attributes()->NumUVLayers() >= 1 && FullMesh.Attributes()->NumNormalLayers() == 3))
1072   Если (!ensure(FullMesh.IsCompact()))
1074     Вызывает FullMesh.CompactInPlace()
1077   Объявляет — TArray<FIndex3i> Triangles;
1077   Вызывает Triangles.Init(FIndex3i::Invalid(), FullMesh.TriangleCount())
1079   Объявляет — FDynamicMesh3& OutMesh = DynamicCuttingMesh;
1080   Объявляет — FDynamicMeshAttributeSet& Attribs = *FullMesh.Attributes();
1081   Объявляет — FDynamicMeshNormalOverlay* NTB[3]{ Attribs.PrimaryNormals(), Attribs.PrimaryTangents(), Attribs.PrimaryBiTangents() };
1082   Объявляет — FDynamicMeshUVOverlay* UV = Attribs.PrimaryUV();
1083   Объявляет — TMap<FIndex4i, int> ElIDsToVID;
1084   Объявляет — int OrigMaxVID = FullMesh.MaxVertexID();
1085   Цикл — for (int VID = 0; VID < OrigMaxVID; VID++)
1087     Вызывает check(FullMesh.IsVertex(VID))
1088     Объявляет — FVector3d Pos = FullMesh.GetVertex(VID);
1090     Вызывает ElIDsToVID.Reset()
1091     Вызывает FullMesh.EnumerateVertexTriangles(VID, [&FullMesh, &Triangles, &OutMesh, &NTB, &UV, &ElIDsToVID, Pos, VID, NumUVLayers](int32 TID) { FIndex3i InTri = FullMesh.GetTriangle(TID); int VOnT = IndexUtil::FindTriIndex(VID, InTri); FIndex4i ElIDs( NTB[0]->GetTriangle(TID)[VOnT], NTB[1]->GetTriangle(TID)[VOnT], NTB[2]->GetTriangle(TID)[VOnT], UV->GetTriangle(TID)[VOnT]); const int* FoundVID = ElIDsToVID.Find(ElIDs); FIndex3i& OutTri = Triangles[TID]; if (FoundVID) { OutTri[VOnT] = *FoundVID; } else { FVector3f Normal = NTB[0]->GetElement(ElIDs.A); FVertexInfo Info(Pos, Normal, FVector3f(1, 1, 1)); int OutVID = OutMesh.AppendVertex(Info); OutTri[VOnT] = OutVID; AugmentedDynamicMesh::SetTangent(OutMesh, OutVID, Normal, NTB[1]->GetElement(ElIDs.B), NTB[2]->GetElement(ElIDs.C)); for (int32 UVLayerIdx = 0; UVLayerIdx < NumUVLayers; UVLayerIdx++) { AugmentedDynamicMesh::SetUV(OutMesh, OutVID, UV->GetElement(ElIDs.D), UVLayerIdx); } ElIDsToVID.Add(ElIDs, OutVID); } })
1124   Объявляет — FDynamicMeshMaterialAttribute* OutMaterialID = OutMesh.Attributes()->GetMaterialID();
1125   Цикл — for (int TID = 0; TID < Triangles.Num(); TID++)
1127     Объявляет — FIndex3i& Tri = Triangles[TID];
1128     Объявляет — int AddedTID = OutMesh.AppendTriangle(Tri);
1129     Если (ensure(AddedTID > -1))
1131       Вызывает OutMaterialID->SetValue(AddedTID, -1)
1132       Вызывает AugmentedDynamicMesh::SetVisibility(OutMesh, AddedTID, true)
1136 Возвращает DynamicCuttingMesh
```

<a id="sym-308863"></a>

## ConvertMeshDescriptionToCuttingDynamicMesh::__anon45ebc0790a02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1092 · function

```
ConvertMeshDescriptionToCuttingDynamicMesh::__anon45ebc0790a02(int32 TID)
```

Лямбда AST · строки 1092–1121

```
1091 Захват лямбды — [&FullMesh, &Triangles, &OutMesh, &NTB, &UV, &ElIDsToVID, Pos, VID, NumUVLayers]
1093 Объявляет — FIndex3i InTri = FullMesh.GetTriangle(TID);
1094 Объявляет — int VOnT = IndexUtil::FindTriIndex(VID, InTri);
1095 Объявляет — FIndex4i ElIDs( NTB[0]->GetTriangle(TID)[VOnT], NTB[1]->GetTriangle(TID)[VOnT], NTB[2]->GetTriangle(TID)[VOnT], UV->GetTriangle(TID)[VOnT]);
1100 Объявляет — const int* FoundVID = ElIDsToVID.Find(ElIDs);
1102 Объявляет — FIndex3i& OutTri = Triangles[TID];
1103 Если (FoundVID)
1105   Записывает в OutTri[VOnT] значение *FoundVID
1107 Иначе
1109   Объявляет — FVector3f Normal = NTB[0]->GetElement(ElIDs.A);
1110   Объявляет — FVertexInfo Info(Pos, Normal, FVector3f(1, 1, 1));
1112   Объявляет — int OutVID = OutMesh.AppendVertex(Info);
1113   Записывает в OutTri[VOnT] значение OutVID
1114   Вызывает AugmentedDynamicMesh::SetTangent(OutMesh, OutVID, Normal, NTB[1]->GetElement(ElIDs.B), NTB[2]->GetElement(ElIDs.C))
1115   Цикл — for (int32 UVLayerIdx = 0; UVLayerIdx < NumUVLayers; UVLayerIdx++)
1117     Вызывает AugmentedDynamicMesh::SetUV(OutMesh, OutVID, UV->GetElement(ElIDs.D), UVLayerIdx)
1119   Вызывает ElIDsToVID.Add(ElIDs, OutVID)
```

<a id="sym-308864"></a>

## CutWithMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1139 · function

```
int32 CutWithMesh(const FDynamicMesh3 & DynamicCuttingMesh,FTransform CuttingMeshTransform,FInternalSurfaceMaterials & InternalSurfaceMaterials,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double CollisionSampleSpacing,const TOptional<FTransform> & TransformCollection,bool bSetDefaultInternalMaterialsFromCollection,FProgressCancel * Progress,FIslandSplitSettings IslandSplitSettings)
```

AST · строки 1139–1202

```
1152 Объявляет — FProgressCancel::FProgressScope PrepareScope = FProgressCancel::CreateScopeTo(Progress, .1f);
1154 Объявляет — int32 NewGeomStartIdx = -1;
1156 Если (bSetDefaultInternalMaterialsFromCollection)
1158   Вызывает InternalSurfaceMaterials.SetUVScaleFromCollection(Collection)
1161 Вызывает ensureMsgf(!InternalSurfaceMaterials.NoiseSettings.IsSet(), TEXT("Noise settings not yet supported for mesh-based fracture"))
1163 Объявляет — FTransform CollectionToWorld = TransformCollection.Get(FTransform::Identity);
1164 Объявляет — FTransform CollectionToWorldCentered;
1165 Объявляет — FVector Origin = PlanarCut_Locals::SeparateTranslation(CollectionToWorld, CollectionToWorldCentered);
1167 Объявляет — FTransform CuttingMeshTransformCentered = CuttingMeshTransform;
1168 Вызывает CuttingMeshTransformCentered.SetTranslation(CuttingMeshTransform.GetTranslation() - Origin)
1170 Если (Progress && Progress->Cancelled())
1172   Возвращает -1
1175 Объявляет — FDynamicMeshCollection MeshCollection(&Collection, TransformIndices, CollectionToWorldCentered);
1176 Объявляет — int32 NumUVLayers = Collection.NumUVLayers();
1177 Объявляет — FCellMeshes CellMeshes(NumUVLayers, DynamicCuttingMesh, InternalSurfaceMaterials, CuttingMeshTransformCentered);
1179 Объявляет — TArray<TPair<int32, int32>> CellConnectivity;
1180 Вызывает CellConnectivity.Add(TPair<int32, int32>(0, -1))
1182 Вызывает PrepareScope.Done()
1183 Если (Progress && Progress->Cancelled())
1185   Возвращает -1
1187 Объявляет — FProgressCancel::FProgressScope CutScope = FProgressCancel::CreateScopeTo(Progress, .99f);
1189 Записывает в NewGeomStartIdx значение MeshCollection.CutWithCellMeshes(InternalSurfaceMaterials, CellConnectivity, CellMeshes, IslandSplitSettings, &Collection, bSetDefaultInternalMaterialsFromCollection, CollisionSampleSpacing)
1191 Вызывает CutScope.Done()
1192 Если (Progress && Progress->Cancelled())
1194   Возвращает -1
1196 Объявляет — FProgressCancel::FProgressScope ReindexScope = FProgressCancel::CreateScopeTo(Progress, 1);
1198 Вызывает Collection.ReindexMaterials()
1199 Вызывает ReindexScope.Done()
1201 Возвращает NewGeomStartIdx
```

<a id="sym-308865"></a>

## FindBoneVolumes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1205 · function

```
void FindBoneVolumes(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,TArray<double> & OutVolumes,double ScalePerDimension,bool bIncludeClusters)
```

AST · строки 1205–1245

```
1213 Вызывает OutVolumes.Reset()
1216 Вызывает FGeometryCollectionConvexUtility::SetVolumeAttributes(&Collection)
1217 Объявляет — const TManagedArray<float>& VolumesAttrib = Collection.GetAttribute<float>("Volume", FTransformCollection::TransformGroup);
1219 Объявляет — TArray<FTransform> Transforms;
1220 Объявляет — TArray<int32> TransformIndicesArray(TransformIndices);
1221 Если (TransformIndicesArray.Num() == 0)
1223   Цикл — for (int32 TransformIdx = 0; TransformIdx < Collection.TransformToGeometryIndex.Num(); TransformIdx++)
1225     Вызывает TransformIndicesArray.Add(TransformIdx)
1229 Объявляет — double VolumeScale = ScalePerDimension * ScalePerDimension * ScalePerDimension;
1231 Вызывает OutVolumes.SetNum(TransformIndicesArray.Num())
1232 Цикл — for (int32 Idx = 0; Idx < TransformIndicesArray.Num(); ++Idx)
1234   Объявляет — int32 TransformIdx = TransformIndicesArray[Idx];
1235   Если (bIncludeClusters || Collection.IsRigid(TransformIdx))
1237     Объявляет — double UnscaledVolume = (double)VolumesAttrib[TransformIdx];
1238     Записывает в OutVolumes[Idx] значение UnscaledVolume * VolumeScale
1240   Иначе
1242     Записывает в OutVolumes[Idx] значение 0.0
```

<a id="sym-308866"></a>

## FilterBonesByVolume

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1248 · function

```
void FilterBonesByVolume(const FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,const TArrayView<const double> & Volumes,TFunctionRef<bool (double Volume,int32 BoneIdx)> Filter,TArray<int32> & OutSmallBones,bool bIncludeClusters)
```

AST · строки 1248–1296

```
1257 Вызывает OutSmallBones.Reset()
1259 Объявляет — auto AddIdx = [&Collection, &Volumes, &Filter, &OutSmallBones, bIncludeClusters](int32 TransformIdx, double Volume) { constexpr int8 ClusterType = FGeometryCollection::ESimulationTypes::FST_Clustered; constexpr int8 RigidType = FGeometryCollection::ESimulationTypes::FST_Rigid; const int32 SimType = Collection.SimulationType[TransformIdx]; const bool bCanConsiderIdx = (bIncludeClusters && SimType == ClusterType) || (SimType == RigidType && Collection.TransformToGeometryIndex[TransformIdx] > -1); if (bCanConsiderIdx && Filter(Volume, TransformIdx)) { OutSmallBones.Add(TransformIdx); } };
1271 Объявляет — TArray<FTransform> Transforms;
1272 Если (TransformIndices.Num() == 0)
1274   Объявляет — int32 NumTransforms = Collection.TransformToGeometryIndex.Num();
1275   Если (!ensure(Volumes.Num() == NumTransforms))
1277     Завершает вызов без значения
1279   Цикл — for (int32 TransformIdx = 0; TransformIdx < NumTransforms; TransformIdx++)
1281     Вызывает AddIdx(TransformIdx, Volumes[TransformIdx])
1284 Иначе
1286   Если (!ensure(Volumes.Num() == TransformIndices.Num()))
1288     Завершает вызов без значения
1290   Цикл — for (int32 Idx = 0; Idx < TransformIndices.Num(); ++Idx)
1292     Объявляет — int32 TransformIdx = TransformIndices[Idx];
1293     Вызывает AddIdx(TransformIdx, Volumes[Idx])
```

<a id="sym-308867"></a>

## FilterBonesByVolume::__anon45ebc0790b02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1260 · function

```
FilterBonesByVolume::__anon45ebc0790b02(int32 TransformIdx, double Volume)
```

Лямбда AST · строки 1260–1269

```
1259 Захват лямбды — [&Collection, &Volumes, &Filter, &OutSmallBones, bIncludeClusters]
1261 Объявляет — constexpr int8 ClusterType = FGeometryCollection::ESimulationTypes::FST_Clustered;
1262 Объявляет — constexpr int8 RigidType = FGeometryCollection::ESimulationTypes::FST_Rigid;
1263 Объявляет — const int32 SimType = Collection.SimulationType[TransformIdx];
1264 Объявляет — const bool bCanConsiderIdx = (bIncludeClusters && SimType == ClusterType) || (SimType == RigidType && Collection.TransformToGeometryIndex[TransformIdx] > -1);
1265 Если (bCanConsiderIdx && Filter(Volume, TransformIdx))
1267   Вызывает OutSmallBones.Add(TransformIdx)
```

<a id="sym-308868"></a>

## FGeometryCollectionGeometryMeshAdapter::FGeometryCollectionGeometryMeshAdapter

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1306 · function

```
FGeometryCollectionGeometryMeshAdapter::FGeometryCollectionGeometryMeshAdapter(const FGeometryCollection & Collection,int32 GeometryIdx)
```

AST · строки 1306–1314

```
1308 Записывает в FaceStart значение Collection.FaceStart[GeometryIdx]
1309 Записывает в FaceNum значение Collection.FaceCount[GeometryIdx]
1310 Записывает в VertexStart значение Collection.VertexStart[GeometryIdx]
1311 Записывает в VertexNum значение Collection.VertexCount[GeometryIdx]
1312 Записывает в FaceView значение Collection.Indices.GetConstArray()
1313 Записывает в VertexView значение Collection.Vertex.GetConstArray()
```

<a id="sym-308869"></a>

## FGeometryCollectionGeometryMeshAdapter::IsTriangle

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1316 · function

```
bool FGeometryCollectionGeometryMeshAdapter::IsTriangle(int32 TID) const
```

AST · строки 1316–1319

```
1318 Возвращает TID >= 0 && TID < FaceNum
```

<a id="sym-308870"></a>

## FGeometryCollectionGeometryMeshAdapter::IsVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1320 · function

```
bool FGeometryCollectionGeometryMeshAdapter::IsVertex(int32 VID) const
```

AST · строки 1320–1323

```
1322 Возвращает VID >= 0 && VID < VertexNum
```

<a id="sym-308871"></a>

## FGeometryCollectionGeometryMeshAdapter::MaxTriangleID

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1324 · function

```
int32 FGeometryCollectionGeometryMeshAdapter::MaxTriangleID() const
```

AST · строки 1324–1327

```
1326 Возвращает FaceNum
```

<a id="sym-308872"></a>

## FGeometryCollectionGeometryMeshAdapter::MaxVertexID

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1328 · function

```
int32 FGeometryCollectionGeometryMeshAdapter::MaxVertexID() const
```

AST · строки 1328–1331

```
1330 Возвращает VertexNum
```

<a id="sym-308873"></a>

## FGeometryCollectionGeometryMeshAdapter::TriangleCount

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1332 · function

```
int32 FGeometryCollectionGeometryMeshAdapter::TriangleCount() const
```

AST · строки 1332–1335

```
1334 Возвращает FaceNum
```

<a id="sym-308874"></a>

## FGeometryCollectionGeometryMeshAdapter::VertexCount

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1336 · function

```
int32 FGeometryCollectionGeometryMeshAdapter::VertexCount() const
```

AST · строки 1336–1339

```
1338 Возвращает VertexNum
```

<a id="sym-308875"></a>

## FGeometryCollectionGeometryMeshAdapter::GetChangeStamp

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1341 · function

```
uint64 FGeometryCollectionGeometryMeshAdapter::GetChangeStamp() const
```

AST · строки 1341–1344

```
1343 Возвращает 0
```

<a id="sym-308876"></a>

## FGeometryCollectionGeometryMeshAdapter::GetTriangle

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1345 · function

```
FIndex3i FGeometryCollectionGeometryMeshAdapter::GetTriangle(int32 TID) const
```

AST · строки 1345–1349

```
1347 Объявляет — FIntVector Tri = FaceView[TID + FaceStart];
1348 Возвращает FIndex3i(Tri.X - VertexStart, Tri.Y - VertexStart, Tri.Z - VertexStart)
```

<a id="sym-308877"></a>

## FGeometryCollectionGeometryMeshAdapter::GetVertex

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1350 · function

```
FVector3f FGeometryCollectionGeometryMeshAdapter::GetVertex(int32 VID) const
```

AST · строки 1350–1353

```
1352 Возвращает VertexView[VID + VertexStart]
```

<a id="sym-308878"></a>

## FGeometryCollectionGeometryMeshAdapter::GetTriVertices

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1356 · function

```
void FGeometryCollectionGeometryMeshAdapter::GetTriVertices(int TID,VertexType & V0,VertexType & V1,VertexType & V2) const
```

AST · строки 1356–1362

```
1358 Объявляет — FIntVector Tri = FaceView[TID + FaceStart];
1359 Записывает в V0 значение (VertexType)VertexView[Tri.X]
1360 Записывает в V1 значение (VertexType)VertexView[Tri.Y]
1361 Записывает в V2 значение (VertexType)VertexView[Tri.Z]
```

<a id="sym-308879"></a>

## FindSmallBones

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1366 · function

```
void FindSmallBones(const FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,const TArrayView<const double> & Volumes,double MinVolume,TArray<int32> & OutSmallBones,bool bIncludeClusters)
```

AST · строки 1366–1381

```
1375 Вызывает FilterBonesByVolume(Collection, TransformIndices, Volumes, [MinVolume](double Volume, int32 BoneIdx) -> bool { return Volume < MinVolume; }, OutSmallBones, bIncludeClusters)
```

<a id="sym-308880"></a>

## FindSmallBones::__anon45ebc0790c02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1377 · function

```
bool FindSmallBones::__anon45ebc0790c02(double Volume, int32 BoneIdx)
```

Лямбда AST · строки 1377–1379

```
1376 Захват лямбды — [MinVolume]
1378 Возвращает Volume < MinVolume
```

<a id="sym-308881"></a>

## ComputeGeometryVolumeContactWeightsFromProximity

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1384 · function

```
TMap<UE::Geometry::FIndex2i,float> ComputeGeometryVolumeContactWeightsFromProximity(const FGeometryCollection & Collection,const TArray<TSet<int32>> & GeomProximity,const TSet<int32> & GeomIdxSelection,const TMap<int32,double> * OptionalGeomToVol=nullptr,float DistanceThreshold=.01,float SamplesPerUnitArea=10,int32 MaxSamplesPerTri=100)
```

AST · строки 1384–1435

```
1391 Объявляет — TMap<UE::Geometry::FIndex2i, float> ContactWeights;
1392 Объявляет — TMultiMap<int32, int32> NeedConnections;
1393 Перебор — for (int32 GeomIdx : GeomIdxSelection)
1395   Объявляет — double GeomVol = OptionalGeomToVol ? (*OptionalGeomToVol)[GeomIdx] : 0.;
1396   Перебор — for (int32 GeomNbrIdx : GeomProximity[GeomIdx])
1399     Если (GeomNbrIdx < GeomIdx && GeomIdxSelection.Contains(GeomNbrIdx))
1401       Переходит к следующей итерации — continue;
1406     Объявляет — double NbrVol = OptionalGeomToVol ? (*OptionalGeomToVol)[GeomNbrIdx] : 0.;
1407     Объявляет — int32 GeomB = GeomIdx, GeomA = GeomNbrIdx;
1408     Если (NbrVol < GeomVol || (NbrVol == GeomVol && GeomB < GeomA))
1410       Вызывает Swap(GeomA, GeomB)
1412     Вызывает NeedConnections.Add(GeomA, GeomB)
1415 Объявляет — TArray<int32> Keys;
1416 Вызывает NeedConnections.GetKeys(Keys)
1417 Перебор — for (int32 KeyGeom : Keys)
1419   Объявляет — FGeometryCollectionGeometryMeshAdapter RefMesh(Collection, KeyGeom);
1420   Объявляет — TMeshAABBTree3<FGeometryCollectionGeometryMeshAdapter> RefSpatial(&RefMesh, true);
1421   Объявляет — FTransform3f RefTransform = (FTransform3f)GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, Collection.TransformIndex[KeyGeom]);
1422   Цикл — for (auto KeyItr = NeedConnections.CreateConstKeyIterator(KeyGeom); KeyItr; ++KeyItr)
1424     Объявляет — int32 NbrGeom = KeyItr.Value();
1425     Объявляет — FTransform3f NbrTransform = (FTransform3f)GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, Collection.TransformIndex[NbrGeom]);
1426     Объявляет — FGeometryCollectionGeometryMeshAdapter NbrMesh(Collection, NbrGeom);
1427     Объявляет — float ContactArea = UE::Geometry::TMeshQueries<FGeometryCollectionGeometryMeshAdapter>::ApproximateContactArea<TMeshAABBTree3<FGeometryCollectionGeometryMeshAdapter>, float> (NbrMesh, NbrTransform, RefSpatial, RefTransform, DistanceThreshold, SamplesPerUnitArea, MaxSamplesPerTri);
1429     Объявляет — FIndex2i OutputKey(KeyGeom, NbrGeom);
1430     Вызывает OutputKey.Sort()
1431     Вызывает ContactWeights.Add(OutputKey, ContactArea)
1434 Возвращает ContactWeights
```

<a id="sym-308882"></a>

## MergeBones

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1437 · function

```
int32 MergeBones(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndicesView,const TArrayView<const double> & Volumes,double MinVolume,const TArrayView<const int32> & SmallTransformIndices,bool bUnionJoinedPieces,UE::PlanarCut::ENeighborSelectionMethod NeighborSelectionMethod,bool bUseCollectionProximity,bool bOnlySameParent)
```

AST · строки 1437–1814

```
1449 Объявляет — FTransform CellsToWorld = FTransform::Identity;
1451 Объявляет — FGeometryCollectionProximityUtility ProximityUtility(&Collection);
1452 Объявляет — TArray<TSet<int32>> LocalProximity;
1453 Объявляет — const TArray<TSet<int32>>* UseProximity = nullptr;
1454 Если (!bUseCollectionProximity)
1456   Записывает в LocalProximity значение ProximityUtility.ComputePreciseProximity(Collection)
1457   Записывает в UseProximity значение &LocalProximity
1459 Иначе
1461   Вызывает ProximityUtility.RequireProximity()
1462   Записывает в UseProximity значение &Collection.GetAttribute<TSet<int32>>("Proximity", FGeometryCollection::GeometryGroup).GetConstArray()
1466 Объявляет — TArray<int32> TransformIndices(TransformIndicesView);
1467 Если (TransformIndices.Num() == 0)
1469   Цикл — for (int32 TransformIdx = 0; TransformIdx < Collection.TransformToGeometryIndex.Num(); TransformIdx++)
1471     Вызывает TransformIndices.Add(TransformIdx)
1474 Если (!ensure(TransformIndices.Num() == Volumes.Num()))
1476   Возвращает INDEX_NONE
1479 Операция — struct FRemoveGroup { int32 MergeTo = INDEX_NONE; double MergeTargetVolume = 0; double TotalVolume = 0; bool bRemoveMergeTarget = false; TArray<int32> ToRemove; FRemoveGroup() {} FRemoveGroup(const TMap<int32, double>& GeomVolMaps, double MinVolume, int32 SmallIdx, int32 BigIdx) { ToRemove.Add(SmallIdx); double BigVol = GeomVolMaps[BigIdx]; if (BigVol < MinVolume) { ToRemove.Add(BigIdx); bRemoveMergeTarget = true; } MergeTargetVolume = BigVol; TotalVolume = BigVol + GeomVolMaps[SmallIdx]; MergeTo = BigIdx; } bool IsValid() { return MergeTo != INDEX_NONE; } void UpdateMergeTarget(int Idx, double Volume) { if (bRemoveMergeTarget) { if (Volume > MergeTargetVolume) { MergeTo = Idx; MergeTargetVolume = Volume; } } } // add a too-small geometry to this group void AddSmall(const TMap<int32, double>& GeomVolMaps, int32 SmallIdx) { double SmallVol = GeomVolMaps[SmallIdx]; TotalVolume += SmallVol; UpdateMergeTarget(SmallIdx, SmallVol); checkSlow(!ToRemove.Contains(SmallIdx)); ToRemove.Add(SmallIdx); } // add a neighbor of a too-small geometry to an existing group void AddBig(const TMap<int32, double>& GeomVolMaps, double MinVolume, int32 BigIdx) { double BigVol = GeomVolMaps[BigIdx]; TotalVolume += BigVol; UpdateMergeTarget(BigIdx, BigVol); if (BigVol < MinVolume) { checkSlow(!ToRemove.Contains(BigIdx)); ToRemove.Add(BigIdx); } else { bRemoveMergeTarget = false; } } void TransferGroup(FRemoveGroup& SmallGroup, TMap<int32, int32>& GeomIdxToRemoveGroupIdx, int32 NewIdx) { for (int32 RmIdx : SmallGroup.ToRemove) { checkSlow(!ToRemove.Contains(RmIdx)); ToRemove.Add(RmIdx); GeomIdxToRemoveGroupIdx[RmIdx] = NewIdx; } if (!SmallGroup.bRemoveMergeTarget) { checkSlow(!ToRemove.Contains(SmallGroup.MergeTo)); ToRemove.Add(SmallGroup.MergeTo); GeomIdxToRemoveGroupIdx[SmallGroup.MergeTo] = NewIdx; } TotalVolume += SmallGroup.TotalVolume; SmallGroup = FRemoveGroup(); // clear old group } bool IsGroupSmall(double MinVolume) { return TotalVolume < MinVolume; } }
1569 Объявляет — TMap<int32, double> GeomToVol;
1570 Объявляет — TMap<int32, int32> GeomToParent;
1571 Объявляет — TMap<int32, int32> GeomIdxToRemoveGroupIdx;
1572 Объявляет — TArray<FRemoveGroup> RemoveGroups;
1573 Объявляет — TSet<int32> TooSmalls;
1574 Объявляет — TSet<int32> CanMerge;
1578 Объявляет — TMap<int32, FVector> GeomToCenter;
1579 Объявляет — auto GetCenter = [&Collection, &GeomToCenter](int32 GeomIdx) -> FVector { FVector* CachedCenter = GeomToCenter.Find(GeomIdx); if (CachedCenter) { return *CachedCenter; } int32 TransformIdx = Collection.TransformIndex[GeomIdx]; FTransform Transform = GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, TransformIdx); FVector Center = Transform.TransformPosition(Collection.BoundingBox[GeomIdx].GetCenter()); GeomToCenter.Add(GeomIdx, Center); return Center; };
1593 Цикл — for (int32 Idx = 0; Idx < TransformIndices.Num(); ++Idx)
1595   Объявляет — int32 TransformIdx = TransformIndices[Idx];
1596   Объявляет — int32 GeomIdx = Collection.TransformToGeometryIndex[TransformIdx];
1597   Если (GeomIdx > -1 && Collection.IsRigid(TransformIdx))
1599     Вызывает CanMerge.Add(GeomIdx)
1600     Вызывает GeomToVol.Add(GeomIdx, Volumes[Idx])
1601     Вызывает GeomToParent.Add(GeomIdx, Collection.Parent[TransformIdx])
1604 Перебор — for (int32 TransformIdx : SmallTransformIndices)
1606   Объявляет — int32 GeomIdx = Collection.TransformToGeometryIndex[TransformIdx];
1607   Если (GeomIdx > -1 && Collection.IsRigid(TransformIdx) && GeomToVol.Contains(GeomIdx))
1609     Вызывает TooSmalls.Add(GeomIdx)
1611   Иначе
1613     Вызывает ensureMsgf(false, TEXT("Cannot merge bones that have no geometry attached"))
1617 Объявляет — TMap<UE::Geometry::FIndex2i, float> ConnectionWeights;
1618 Если (NeighborSelectionMethod == ENeighborSelectionMethod::LargestContactArea)
1620   Записывает в ConnectionWeights значение ComputeGeometryVolumeContactWeightsFromProximity(Collection, *UseProximity, TooSmalls, &GeomToVol)
1624 Перебор — for (int32 SmallIdx : TooSmalls)
1626   Объявляет — int32* SmallRemoveGroupIdx = GeomIdxToRemoveGroupIdx.Find(SmallIdx);
1627   Если (SmallRemoveGroupIdx)
1629     Если (RemoveGroups[*SmallRemoveGroupIdx].TotalVolume >= MinVolume)
1631       Переходит к следующей итерации — continue;
1635   Объявляет — const TSet<int32>& Prox = (*UseProximity)[SmallIdx];
1636   Объявляет — double BestScore = -FMathd::MaxReal;
1637   Объявляет — int32 BestNbrIdx = INDEX_NONE;
1638   Перебор — for (int32 NbrIdx : Prox)
1640     Если (NbrIdx != SmallIdx && CanMerge.Contains(NbrIdx))
1642       Если (bOnlySameParent && GeomToParent[NbrIdx] != GeomToParent[SmallIdx])
1644         Переходит к следующей итерации — continue;
1646       Объявляет — double Score;
1647       Если (NeighborSelectionMethod == UE::PlanarCut::ENeighborSelectionMethod::LargestNeighbor)
1649         Записывает в Score значение GeomToVol[NbrIdx]
1651       Иначе
1651         Если (NeighborSelectionMethod == UE::PlanarCut::ENeighborSelectionMethod::NearestCenter)
1653           Записывает в Score значение 1.0 / (DOUBLE_SMALL_NUMBER + DistanceSquared(GetCenter(NbrIdx), GetCenter(SmallIdx)))
1655         Иначе
1657           Объявляет — FIndex2i Key(SmallIdx, NbrIdx);
1658           Вызывает Key.Sort()
1659           Объявляет — float* FoundWt = ConnectionWeights.Find(Key);
1660           Записывает в Score значение FoundWt ? *FoundWt : 0.f
1662       Если (Score > BestScore)
1664         Записывает в BestScore значение Score
1665         Записывает в BestNbrIdx значение NbrIdx
1669   Если (BestNbrIdx == INDEX_NONE)
1671     Вызывает UE_LOGF(LogPlanarCut, Warning, "Couldn't fix Bone %d: No neighbors found in proximity graph", SmallIdx)
1672     Переходит к следующей итерации — continue;
1675   Если (SmallRemoveGroupIdx)
1677     Объявляет — int32 OldSGIdx = *SmallRemoveGroupIdx;
1678     Объявляет — int32* BigRemoveGroupIdx = GeomIdxToRemoveGroupIdx.Find(BestNbrIdx);
1679     Если (BigRemoveGroupIdx)
1681       Объявляет — int32 BigRGIdx = *BigRemoveGroupIdx;
1682       Если (OldSGIdx != BigRGIdx)
1684         Вызывает RemoveGroups[BigRGIdx].TransferGroup(RemoveGroups[OldSGIdx], GeomIdxToRemoveGroupIdx, BigRGIdx)
1685         Вызывает checkSlow(GeomIdxToRemoveGroupIdx.FindKey(OldSGIdx) == nullptr)
1688     Иначе
1690       Вызывает RemoveGroups[OldSGIdx].AddBig(GeomToVol, MinVolume, BestNbrIdx)
1691       Вызывает checkSlow(!GeomIdxToRemoveGroupIdx.Contains(BestNbrIdx))
1692       Вызывает GeomIdxToRemoveGroupIdx.Add(BestNbrIdx, OldSGIdx)
1695   Иначе
1697     Объявляет — int32* BigRemoveGroupIdx = GeomIdxToRemoveGroupIdx.Find(BestNbrIdx);
1698     Если (BigRemoveGroupIdx)
1700       Объявляет — int32 BigRGIdx = *BigRemoveGroupIdx;
1701       Вызывает RemoveGroups[BigRGIdx].AddSmall(GeomToVol, SmallIdx)
1702       Вызывает checkSlow(!GeomIdxToRemoveGroupIdx.Contains(SmallIdx))
1703       Вызывает GeomIdxToRemoveGroupIdx.Add(SmallIdx, BigRGIdx)
1705     Иначе
1707       Объявляет — int32 RemoveGroupIdx = RemoveGroups.Emplace(GeomToVol, MinVolume, SmallIdx, BestNbrIdx);
1708       Вызывает checkSlow(!GeomIdxToRemoveGroupIdx.Contains(SmallIdx))
1709       Вызывает checkSlow(!GeomIdxToRemoveGroupIdx.Contains(BestNbrIdx))
1710       Вызывает GeomIdxToRemoveGroupIdx.Add(SmallIdx, RemoveGroupIdx)
1711       Вызывает GeomIdxToRemoveGroupIdx.Add(BestNbrIdx, RemoveGroupIdx)
1716 Объявляет — TArray<int32> AllRemoveIndices;
1717 Объявляет — TArray<int32> AllUpdateIndices;
1719 Перебор — for (FRemoveGroup& Group : RemoveGroups)
1721   Если (!Group.IsValid())
1723     Переходит к следующей итерации — continue;
1725   Если (Group.bRemoveMergeTarget)
1727     Вызывает Group.ToRemove.RemoveSingle(Group.MergeTo)
1729   Перебор — for (int32 RmIdx : Group.ToRemove)
1731     Вызывает AllRemoveIndices.Add(Collection.TransformIndex[RmIdx])
1733   Вызывает AllUpdateIndices.Add(Collection.TransformIndex[Group.MergeTo])
1736 Вызывает AllRemoveIndices.Sort()
1737 Вызывает AllUpdateIndices.Sort()
1739 Объявляет — FDynamicMeshCollection RemoveCollection(&Collection, AllRemoveIndices, CellsToWorld, true);
1740 Объявляет — FDynamicMeshCollection UpdateCollection(&Collection, AllUpdateIndices, CellsToWorld, true);
1742 Объявляет — TMap<int32, int32> GeoIdxToRmMeshIdx;
1743 Цикл — for (int32 RmMeshIdx = 0; RmMeshIdx < RemoveCollection.Meshes.Num(); RmMeshIdx++)
1745   Объявляет — int32 TransformIdx = RemoveCollection.Meshes[RmMeshIdx].TransformIndex;
1746   Вызывает GeoIdxToRmMeshIdx.Add( Collection.TransformToGeometryIndex[TransformIdx], RmMeshIdx )
1752 Операция — using FMeshData = UE::PlanarCut::FDynamicMeshCollection::FMeshData;
1754 Цикл — for (int32 UpMeshIdx = 0; UpMeshIdx < UpdateCollection.Meshes.Num(); UpMeshIdx++)
1756   Объявляет — FMeshData& UpMeshData = UpdateCollection.Meshes[UpMeshIdx];
1757   Объявляет — int32 UpGeoIdx = Collection.TransformToGeometryIndex[UpMeshData.TransformIndex];
1758   Объявляет — FRemoveGroup& Group = RemoveGroups[GeomIdxToRemoveGroupIdx[UpGeoIdx]];
1759   Если (!ensure(Group.IsValid()))
1761     Переходит к следующей итерации — continue;
1763   Объявляет — FDynamicMeshEditor MeshEditor(&UpMeshData.AugMesh);
1764   Перебор — for (int32 RmGeoIdx : Group.ToRemove)
1766     Объявляет — FMeshData& RmMeshData = RemoveCollection.Meshes[GeoIdxToRmMeshIdx[RmGeoIdx]];
1767     Если (bUnionJoinedPieces)
1769       Объявляет — FMeshBoolean Boolean(&UpMeshData.AugMesh, &RmMeshData.AugMesh, &UpMeshData.AugMesh, FMeshBoolean::EBooleanOp::Union);
1770       Записывает в Boolean.bWeldSharedEdges значение false
1771       Записывает в Boolean.bSimplifyAlongNewEdges значение true
1772       Вызывает Boolean.Compute()
1774     Иначе
1776       Объявляет — FMeshIndexMappings IndexMaps_Unused;
1777       Вызывает MeshEditor.AppendMesh(&RmMeshData.AugMesh, IndexMaps_Unused)
1782 Вызывает UpdateCollection.UpdateAllCollections(Collection)
1784 Перебор — for (FRemoveGroup& Group : RemoveGroups)
1786   Если (!Group.IsValid())
1788     Переходит к следующей итерации — continue;
1790   Объявляет — int32 MergeTransformIdx = Collection.TransformIndex[Group.MergeTo];
1791   Объявляет — TArray<int32> Children;
1792   Перебор — for (int32 RmIdx : Group.ToRemove)
1794     Объявляет — int32 RmTransformIdx = Collection.TransformIndex[RmIdx];
1795     Перебор — for (int32 ChildIdx : Collection.Children[RmTransformIdx])
1797       Вызывает Children.Add(ChildIdx)
1800   Если (Children.Num())
1802     Вызывает GeometryCollectionAlgo::ParentTransforms(&Collection, MergeTransformIdx, Children)
1807 Объявляет — FManagedArrayCollection::FProcessingParameters ProcessingParams;
1808 Ветка препроцессора — #if !UE_BUILD_DEBUG
1809   Записывает в ProcessingParams.bDoValidation значение false
1811 Вызывает Collection.RemoveElements(FGeometryCollection::TransformGroup, AllRemoveIndices, ProcessingParams)
1813 Возвращает INDEX_NONE
```

<a id="sym-308883"></a>

## MergeBones::FRemoveGroup::FRemoveGroup

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1487 · function

```
MergeBones::FRemoveGroup::FRemoveGroup()
```

AST · строки 1487–1487

```
1487 Пустое тело функции.
```

<a id="sym-308884"></a>

## MergeBones::FRemoveGroup::FRemoveGroup

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1488 · function

```
MergeBones::FRemoveGroup::FRemoveGroup(const TMap<int32,double> & GeomVolMaps,double MinVolume,int32 SmallIdx,int32 BigIdx)
```

AST · строки 1488–1500

```
1490 Вызывает ToRemove.Add(SmallIdx)
1491 Объявляет — double BigVol = GeomVolMaps[BigIdx];
1492 Если (BigVol < MinVolume)
1494   Вызывает ToRemove.Add(BigIdx)
1495   Записывает в bRemoveMergeTarget значение true
1497 Записывает в MergeTargetVolume значение BigVol
1498 Записывает в TotalVolume значение BigVol + GeomVolMaps[SmallIdx]
1499 Записывает в MergeTo значение BigIdx
```

<a id="sym-308885"></a>

## MergeBones::FRemoveGroup::IsValid

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1502 · function

```
bool MergeBones::FRemoveGroup::IsValid()
```

Результат определяет оператор != для левого операнда MergeTo и правого операнда INDEX_NONE.

AST · строки 1502–1505

```
1504 Возвращает MergeTo != INDEX_NONE
```

<a id="sym-308886"></a>

## MergeBones::FRemoveGroup::UpdateMergeTarget

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1507 · function

```
void MergeBones::FRemoveGroup::UpdateMergeTarget(int Idx,double Volume)
```

AST · строки 1507–1517

```
1509 Если (bRemoveMergeTarget)
1511   Если (Volume > MergeTargetVolume)
1513     Записывает в MergeTo значение Idx
1514     Записывает в MergeTargetVolume значение Volume
```

<a id="sym-308887"></a>

## MergeBones::FRemoveGroup::AddSmall

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1520 · function

```
void MergeBones::FRemoveGroup::AddSmall(const TMap<int32,double> & GeomVolMaps,int32 SmallIdx)
```

AST · строки 1520–1527

```
1522 Объявляет — double SmallVol = GeomVolMaps[SmallIdx];
1523 Обновляет TotalVolume операцией += с SmallVol
1524 Вызывает UpdateMergeTarget(SmallIdx, SmallVol)
1525 Вызывает checkSlow(!ToRemove.Contains(SmallIdx))
1526 Вызывает ToRemove.Add(SmallIdx)
```

<a id="sym-308888"></a>

## MergeBones::FRemoveGroup::AddBig

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1530 · function

```
void MergeBones::FRemoveGroup::AddBig(const TMap<int32,double> & GeomVolMaps,double MinVolume,int32 BigIdx)
```

AST · строки 1530–1544

```
1532 Объявляет — double BigVol = GeomVolMaps[BigIdx];
1533 Обновляет TotalVolume операцией += с BigVol
1534 Вызывает UpdateMergeTarget(BigIdx, BigVol)
1535 Если (BigVol < MinVolume)
1537   Вызывает checkSlow(!ToRemove.Contains(BigIdx))
1538   Вызывает ToRemove.Add(BigIdx)
1540 Иначе
1542   Записывает в bRemoveMergeTarget значение false
```

<a id="sym-308889"></a>

## MergeBones::FRemoveGroup::TransferGroup

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1546 · function

```
void MergeBones::FRemoveGroup::TransferGroup(FRemoveGroup & SmallGroup,TMap<int32,int32> & GeomIdxToRemoveGroupIdx,int32 NewIdx)
```

AST · строки 1546–1562

```
1548 Перебор — for (int32 RmIdx : SmallGroup.ToRemove)
1550   Вызывает checkSlow(!ToRemove.Contains(RmIdx))
1551   Вызывает ToRemove.Add(RmIdx)
1552   Записывает в GeomIdxToRemoveGroupIdx[RmIdx] значение NewIdx
1554 Если (!SmallGroup.bRemoveMergeTarget)
1556   Вызывает checkSlow(!ToRemove.Contains(SmallGroup.MergeTo))
1557   Вызывает ToRemove.Add(SmallGroup.MergeTo)
1558   Записывает в GeomIdxToRemoveGroupIdx[SmallGroup.MergeTo] значение NewIdx
1560 Обновляет TotalVolume операцией += с SmallGroup.TotalVolume
1561 Записывает в SmallGroup значение FRemoveGroup()
```

<a id="sym-308890"></a>

## MergeBones::FRemoveGroup::IsGroupSmall

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1564 · function

```
bool MergeBones::FRemoveGroup::IsGroupSmall(double MinVolume)
```

Результат определяет оператор < для левого операнда TotalVolume и правого операнда MinVolume.

AST · строки 1564–1567

```
1566 Возвращает TotalVolume < MinVolume
```

<a id="sym-308891"></a>

## MergeBones::__anon45ebc0790d02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1580 · function

```
FVector MergeBones::__anon45ebc0790d02(int32 GeomIdx)
```

Лямбда AST · строки 1580–1591

```
1579 Захват лямбды — [&Collection, &GeomToCenter]
1581 Объявляет — FVector* CachedCenter = GeomToCenter.Find(GeomIdx);
1582 Если (CachedCenter)
1584   Возвращает *CachedCenter
1586 Объявляет — int32 TransformIdx = Collection.TransformIndex[GeomIdx];
1587 Объявляет — FTransform Transform = GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, TransformIdx);
1588 Объявляет — FVector Center = Transform.TransformPosition(Collection.BoundingBox[GeomIdx].GetCenter());
1589 Вызывает GeomToCenter.Add(GeomIdx, Center)
1590 Возвращает Center
```

<a id="sym-308892"></a>

## __anon45ebc0790e11::GetClusterVolumeFromRigidsHelper

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1818 · function

```
double __anon45ebc0790e11::GetClusterVolumeFromRigidsHelper(const FGeometryCollection & Collection,const TArrayView<const double> & Volumes,int32 BoneIdx)
```

AST · строки 1818–1830

```
1820 Если (Collection.SimulationType[BoneIdx] == FGeometryCollection::ESimulationTypes::FST_Rigid)
1822   Возвращает Volumes[BoneIdx]
1824 Объявляет — double Sum = 0;
1825 Перебор — for (int32 Child : Collection.Children[BoneIdx])
1827   Обновляет Sum операцией += с GetClusterVolumeFromRigidsHelper(Collection, Volumes, Child)
1829 Возвращает Sum
```

<a id="sym-308893"></a>

## __anon45ebc0790e11::GetClusterBoundsFromRigidsHelper

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1832 · function

```
FBox __anon45ebc0790e11::GetClusterBoundsFromRigidsHelper(const FGeometryCollection & Collection,const TArray<FBox> & GeoBoxesInWorldSpace,int32 BoneIdx)
```

AST · строки 1832–1845

```
1834 Объявляет — int32 GeoIdx = Collection.TransformToGeometryIndex[BoneIdx];
1835 Если (GeoIdx != INDEX_NONE)
1837   Возвращает GeoBoxesInWorldSpace[GeoIdx]
1839 Объявляет — FBox Combined(ForceInit);
1840 Перебор — for (int32 Child : Collection.Children[BoneIdx])
1842   Обновляет Combined операцией += с GetClusterBoundsFromRigidsHelper(Collection, GeoBoxesInWorldSpace, Child)
1844 Возвращает Combined
```

<a id="sym-308894"></a>

## __anon45ebc0790e11::GetRigidGeometrySelectionFromBoneSelection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1847 · function

```
void __anon45ebc0790e11::GetRigidGeometrySelectionFromBoneSelection(const FGeometryCollection & Collection,int32 BoneIdx,TSet<int32> & OutGeometryIndices)
```

AST · строки 1847–1861

```
1849 Объявляет — int32 GeoIdx = Collection.TransformToGeometryIndex[BoneIdx];
1850 Если (Collection.IsRigid(BoneIdx) && GeoIdx != INDEX_NONE)
1852   Вызывает OutGeometryIndices.Add(GeoIdx)
1854 Иначе
1854   Если (Collection.IsClustered(BoneIdx))
1856     Перебор — for (int32 Child : Collection.Children[BoneIdx])
1858       Вызывает GetRigidGeometrySelectionFromBoneSelection(Collection, Child, OutGeometryIndices)
```

<a id="sym-308895"></a>

## MergeClusters

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1864 · function

```
void MergeClusters(FGeometryCollection & Collection,const TArrayView<const double> & Volumes,double MinVolume,const TArrayView<const int32> & SmallTransformIndices,UE::PlanarCut::ENeighborSelectionMethod NeighborSelectionMethod,bool bOnlyMergeInProximity,bool bOnlySameParent,bool bUseCollectionProximity)
```

AST · строки 1864–2144

```
1875 Если (Collection.NumElements(FGeometryCollection::TransformGroup) == 0)
1878   Завершает вызов без значения
1881 Объявляет — FGeometryCollectionProximityUtility ProximityUtility(&Collection);
1882 Объявляет — TArray<TSet<int32>> LocalProximity;
1883 Объявляет — const TArray<TSet<int32>>* UseProximity = nullptr;
1884 Если (!bUseCollectionProximity)
1886   Записывает в LocalProximity значение ProximityUtility.ComputePreciseProximity(Collection)
1887   Записывает в UseProximity значение &LocalProximity
1889 Иначе
1891   Вызывает ProximityUtility.RequireProximity()
1892   Записывает в UseProximity значение &Collection.GetAttribute<TSet<int32>>("Proximity", FGeometryCollection::GeometryGroup).GetConstArray()
1894 Объявляет — const TManagedArray<int32>* Level = Collection.FindAttribute<int32>("Level", FGeometryCollection::TransformGroup);
1895 Если (!ensure(Level != nullptr))
1898   Завершает вызов без значения
1901 Объявляет — TArray<FBox> GeoBoxesInWorldSpace;
1902 Объявляет — TArray<FTransform> GlobalTransforms;
1903 Вызывает GeometryCollectionAlgo::GlobalMatrices(Collection.Transform, Collection.Parent, GlobalTransforms)
1904 Вызывает GeoBoxesInWorldSpace.SetNum(Collection.TransformIndex.Num())
1905 Цикл — for (int32 GeoIdx = 0; GeoIdx < GeoBoxesInWorldSpace.Num(); ++GeoIdx)
1907   Объявляет — FTransform ToWorld = GlobalTransforms[Collection.TransformIndex[GeoIdx]];
1908   Объявляет — FBox GeoBox(ForceInit);
1909   Объявляет — int32 VStart = Collection.VertexStart[GeoIdx];
1910   Объявляет — int32 VEnd = VStart + Collection.VertexCount[GeoIdx];
1911   Цикл — for (int32 VIdx = VStart; VIdx < VEnd; ++VIdx)
1913     Обновляет GeoBox операцией += с ToWorld.TransformPosition((FVector)Collection.Vertex[VIdx])
1915   Записывает в GeoBoxesInWorldSpace[GeoIdx] значение GeoBox
1922 Объявляет — auto GetSameLevelNeighbors = [&Collection, &UseProximity, &Level, bOnlySameParent](int32 BoneIdx, TSet<int32>& OutNeighbors) -> void { int32 TargetLevel = (*Level)[BoneIdx]; TArray<int32> ToProcess; ToProcess.Add(BoneIdx); int32 BoneParent = Collection.Parent[BoneIdx]; while (!ToProcess.IsEmpty()) { int32 ProcessIdx = ToProcess.Pop(); // we're processing a rigid node: access the proximity graph and look for neighbor nodes
			if (Collection.SimulationType[ProcessIdx] == FGeometryCollection::ESimulationTypes::FST_Rigid
				&& Collection.TransformToGeometryIndex[ProcessIdx] != INDEX_NONE)
			{
				for (int32 NbrGeo : (*UseProximity)[Collection.TransformToGeometryIndex[ProcessIdx]])
				{
					// Traverse parents to find a same-level cluster on this neighbor
					int32 TraverseParent = Collection.TransformIndex[NbrGeo];
					while (TraverseParent != -1 && (*Level)[TraverseParent] > TargetLevel)
					{
						TraverseParent = Collection.Parent[TraverseParent];
					}
					if (TraverseParent == -1) // failed to find a same-level neighbor
					{
						continue;
					}
					// any different, same-level cluster is a valid neighbor to consider
					bool bIsRigid = Collection.SimulationType[TraverseParent] == FGeometryCollection::ESimulationTypes::FST_Rigid;
					// A valid cluster is one that has not been emptied by a previous merge (though we should not reach such an empty cluster in this traversal)
					bool bIsValidCluster = !Collection.Children[TraverseParent].IsEmpty() && Collection.SimulationType[TraverseParent] == FGeometryCollection::ESimulationTypes::FST_Clustered;
					bool bValidParent = !bOnlySameParent || Collection.Parent[TraverseParent] == BoneParent;
					if (TraverseParent != BoneIdx && TraverseParent != -1 && (*Level)[TraverseParent] == TargetLevel && bValidParent
						&& (bIsRigid || bIsValidCluster)) // only merge to rigid or cluster bones
					{
						OutNeighbors.Add(TraverseParent);
					}
				}
			}
			// we're processing a cluster node: traverse down to children to find a rigid node with proximity info else if (Collection.SimulationType[ProcessIdx] == FGeometryCollection::ESimulationTypes::FST_Clustered) { ToProcess.Reserve(ToProcess.Num() + Collection.Children[ProcessIdx].Num()); for (int32 ChildIdx : Collection.Children[ProcessIdx]) { ToProcess.Add(ChildIdx); } } } };
1971 Объявляет — TSet<int32> ToProcessGeometry;
1972 Перебор — for (int32 BoneIdx : SmallTransformIndices)
1974   Вызывает GetRigidGeometrySelectionFromBoneSelection(Collection, BoneIdx, ToProcessGeometry)
1976 Объявляет — TMap<UE::Geometry::FIndex2i, float> ConnectionWeights;
1977 Если (NeighborSelectionMethod == ENeighborSelectionMethod::LargestContactArea)
1979   Записывает в ConnectionWeights значение ComputeGeometryVolumeContactWeightsFromProximity(Collection, *UseProximity, ToProcessGeometry)
1982 Объявляет — TSet<int32> ReconsiderIfSmall, DoNotReconsider;
1983 Объявляет — TSet<int32> Neighbors;
1984 Объявляет — TArray<int32> ChildNodes;
1985 Объявляет — TArray<int32> ToProcess(SmallTransformIndices);
1986 Цикл — for (int32 ProcessIdx = 0; ProcessIdx < ToProcess.Num(); ++ProcessIdx)
1988   Объявляет — int32 MergeIdx = ToProcess[ProcessIdx];
1989   Если (Collection.Parent[MergeIdx] == -1 || DoNotReconsider.Contains(MergeIdx))
1991     Переходит к следующей итерации — continue;
1993   Объявляет — bool bIsCluster = Collection.SimulationType[MergeIdx] == FGeometryCollection::ESimulationTypes::FST_Clustered;
1994   Если (ReconsiderIfSmall.Contains(MergeIdx))
1996     Объявляет — double Volume = GetClusterVolumeFromRigidsHelper(Collection, Volumes, MergeIdx);
1997     Если (Volume > MinVolume)
1999       Переходит к следующей итерации — continue;
2002   Вызывает Neighbors.Reset()
2003   Вызывает GetSameLevelNeighbors(MergeIdx, Neighbors)
2004   Объявляет — int32 BestNeighbor = INDEX_NONE;
2005   Если (Neighbors.IsEmpty() && !bOnlyMergeInProximity)
2007     Объявляет — FVector Center = GetClusterBoundsFromRigidsHelper(Collection, GeoBoxesInWorldSpace, MergeIdx).GetCenter();
2008     Объявляет — double ClosestDistSq = FMathd::MaxReal;
2009     Цикл — for (int32 TransformIdx = 0; TransformIdx < Collection.Transform.Num(); ++TransformIdx)
2011       Если (TransformIdx == MergeIdx || (*Level)[MergeIdx] != (*Level)[TransformIdx] || Collection.SimulationType[TransformIdx] != FGeometryCollection::ESimulationTypes::FST_Clustered)
2014         Переходит к следующей итерации — continue;
2016       Объявляет — FVector OtherCenter = GetClusterBoundsFromRigidsHelper(Collection, GeoBoxesInWorldSpace, TransformIdx).GetCenter();
2017       Объявляет — double DistSq = FVector::DistSquared(Center, OtherCenter);
2018       Если (BestNeighbor == INDEX_NONE || DistSq < ClosestDistSq)
2020         Записывает в BestNeighbor значение TransformIdx
2021         Записывает в ClosestDistSq значение DistSq
2025   Иначе
2027     Если (NeighborSelectionMethod == ENeighborSelectionMethod::NearestCenter)
2029       Объявляет — FVector Center = GetClusterBoundsFromRigidsHelper(Collection, GeoBoxesInWorldSpace, MergeIdx).GetCenter();
2030       Объявляет — double ClosestDistSq = FMathd::MaxReal;
2031       Перебор — for (int32 NeighborIdx : Neighbors)
2033         Объявляет — FVector OtherCenter = GetClusterBoundsFromRigidsHelper(Collection, GeoBoxesInWorldSpace, NeighborIdx).GetCenter();
2034         Объявляет — double DistSq = FVector::DistSquared(Center, OtherCenter);
2035         Если (BestNeighbor == INDEX_NONE || DistSq < ClosestDistSq)
2037           Записывает в BestNeighbor значение NeighborIdx
2038           Записывает в ClosestDistSq значение DistSq
2042     Иначе
2042       Если (NeighborSelectionMethod == ENeighborSelectionMethod::LargestNeighbor)
2044         Объявляет — double Volume = GetClusterVolumeFromRigidsHelper(Collection, Volumes, MergeIdx);
2045         Объявляет — double LargestVolume = -1;
2046         Перебор — for (int32 NeighborIdx : Neighbors)
2048           Объявляет — double NbrVolume = GetClusterVolumeFromRigidsHelper(Collection, Volumes, NeighborIdx);
2049           Если (BestNeighbor == INDEX_NONE || NbrVolume > LargestVolume)
2051             Записывает в BestNeighbor значение NeighborIdx
2052             Записывает в LargestVolume значение NbrVolume
2056       Иначе
2058         Объявляет — TSet<int32> MergeGeo, NbrGeo;
2059         Вызывает GetRigidGeometrySelectionFromBoneSelection(Collection, MergeIdx, MergeGeo)
2060         Объявляет — double LargestContact = -1;
2061         Перебор — for (int32 NeighborIdx : Neighbors)
2063           Объявляет — double ContactArea = 0.;
2064           Вызывает NbrGeo.Reset()
2065           Вызывает GetRigidGeometrySelectionFromBoneSelection(Collection, NeighborIdx, NbrGeo)
2069           Перебор — for (int32 MergeGeoIdx : MergeGeo)
2071             Перебор — for (int32 MergeGeoNbrIdx : (*UseProximity)[MergeGeoIdx])
2073               Если (NbrGeo.Contains(MergeGeoNbrIdx))
2075                 Объявляет — FIndex2i Key(MergeGeoIdx, MergeGeoNbrIdx);
2076                 Вызывает Key.Sort()
2077                 Объявляет — float* FoundArea = ConnectionWeights.Find(Key);
2078                 Если (FoundArea)
2080                   Обновляет ContactArea операцией += с double(*FoundArea)
2085           Если (BestNeighbor == INDEX_NONE || ContactArea > LargestContact)
2087             Записывает в BestNeighbor значение NeighborIdx
2088             Записывает в LargestContact значение ContactArea
2093   Если (BestNeighbor == INDEX_NONE)
2095     Переходит к следующей итерации — continue;
2098   Объявляет — int32 ToMerge = MergeIdx;
2099   Если (Collection.SimulationType[BestNeighbor] != FGeometryCollection::ESimulationTypes::FST_Clustered)
2101     Если (Collection.SimulationType[ToMerge] == FGeometryCollection::ESimulationTypes::FST_Clustered)
2103       Вызывает Swap(ToMerge, BestNeighbor)
2105     Иначе
2108       Вызывает ChildNodes.Reset()
2109       Вызывает ChildNodes.Add(MergeIdx)
2110       Вызывает ChildNodes.Add(BestNeighbor)
2111       Объявляет — int32 NewCluster = FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNode(&Collection, MergeIdx, ChildNodes, true, false);
2113       Вызывает DoNotReconsider.Add(BestNeighbor)
2114       Объявляет — double Volume = GetClusterVolumeFromRigidsHelper(Collection, Volumes, NewCluster);
2115       Если (Volume < MinVolume)
2118         Записывает в ToProcess[ProcessIdx] значение NewCluster
2119         Операция — ProcessIdx--
2121       Переходит к следующей итерации — continue;
2126   Вызывает checkSlow(Collection.SimulationType[BestNeighbor] == FGeometryCollection::ESimulationTypes::FST_Clustered)
2127   Объявляет — int32 ParentNode = BestNeighbor;
2128   Вызывает ChildNodes.Reset()
2129   Если (!bIsCluster)
2131     Вызывает ChildNodes.Add(ToMerge)
2133   Иначе
2135     Вызывает ChildNodes.Append(Collection.Children[ToMerge].Array())
2138   Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode(&Collection, ParentNode, ChildNodes)
2139   Вызывает ReconsiderIfSmall.Add(BestNeighbor)
2142 Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(&Collection)
2143 Вызывает FGeometryCollectionClusteringUtility::RemoveClustersOfOnlyOneChild(&Collection)
```

<a id="sym-308896"></a>

## MergeClusters::__anon45ebc0790f02

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 1923 · function

```
void MergeClusters::__anon45ebc0790f02(int32 BoneIdx, TSet<int32>& OutNeighbors)
```

Лямбда AST · строки 1923–1969

```
1922 Захват лямбды — [&Collection, &UseProximity, &Level, bOnlySameParent]
1924 Объявляет — int32 TargetLevel = (*Level)[BoneIdx];
1925 Объявляет — TArray<int32> ToProcess;
1926 Вызывает ToProcess.Add(BoneIdx)
1927 Объявляет — int32 BoneParent = Collection.Parent[BoneIdx];
1928 Цикл с условием — while (!ToProcess.IsEmpty())
1930   Объявляет — int32 ProcessIdx = ToProcess.Pop();
1932   Если (Collection.SimulationType[ProcessIdx] == FGeometryCollection::ESimulationTypes::FST_Rigid && Collection.TransformToGeometryIndex[ProcessIdx] != INDEX_NONE)
1935     Перебор — for (int32 NbrGeo : (*UseProximity)[Collection.TransformToGeometryIndex[ProcessIdx]])
1938       Объявляет — int32 TraverseParent = Collection.TransformIndex[NbrGeo];
1939       Цикл с условием — while (TraverseParent != -1 && (*Level)[TraverseParent] > TargetLevel)
1941         Записывает в TraverseParent значение Collection.Parent[TraverseParent]
1943       Если (TraverseParent == -1)
1945         Переходит к следующей итерации — continue;
1948       Объявляет — bool bIsRigid = Collection.SimulationType[TraverseParent] == FGeometryCollection::ESimulationTypes::FST_Rigid;
1950       Объявляет — bool bIsValidCluster = !Collection.Children[TraverseParent].IsEmpty() && Collection.SimulationType[TraverseParent] == FGeometryCollection::ESimulationTypes::FST_Clustered;
1951       Объявляет — bool bValidParent = !bOnlySameParent || Collection.Parent[TraverseParent] == BoneParent;
1952       Если (TraverseParent != BoneIdx && TraverseParent != -1 && (*Level)[TraverseParent] == TargetLevel && bValidParent && (bIsRigid || bIsValidCluster))
1955         Вызывает OutNeighbors.Add(TraverseParent)
1960   Иначе
1960     Если (Collection.SimulationType[ProcessIdx] == FGeometryCollection::ESimulationTypes::FST_Clustered)
1962       Вызывает ToProcess.Reserve(ToProcess.Num() + Collection.Children[ProcessIdx].Num())
1963       Перебор — for (int32 ChildIdx : Collection.Children[ProcessIdx])
1965         Вызывает ToProcess.Add(ChildIdx)
```

<a id="sym-308897"></a>

## __anon45ebc0791011::AddAllChildrenExceptEmbedded

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2148 · function

```
void __anon45ebc0791011::AddAllChildrenExceptEmbedded(FGeometryCollection & Collection,TSet<int32> & NodesSet,int32 Node)
```

AST · строки 2148–2158

```
2150 Если (Collection.SimulationType[Node] != FGeometryCollection::ESimulationTypes::FST_None)
2152   Вызывает NodesSet.Add(Node)
2153   Перебор — for (int32 Child : Collection.Children[Node])
2155     Вызывает AddAllChildrenExceptEmbedded(Collection, NodesSet, Child)
```

<a id="sym-308898"></a>

## MergeAllSelectedBones

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2161 · function

```
void MergeAllSelectedBones(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,bool bUnionJoinedPieces)
```

AST · строки 2161–2288

```
2167 Если (TransformIndices.IsEmpty())
2169   Завершает вызов без значения
2172 Если (!Collection.HasAttribute("Level", FGeometryCollection::TransformGroup))
2174   Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(&Collection, -1)
2176 Объявляет — const TManagedArray<int32>& Level = Collection.GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
2177 Объявляет — int32 TopLevelNode = TransformIndices[0];
2178 Объявляет — int32 TopLevel = Level[TopLevelNode];
2180 Объявляет — TSet<int32> AllNodesSet;
2181 Перебор — for (int32 Node : TransformIndices)
2183   Если (Level[Node] < TopLevel)
2185     Записывает в TopLevel значение Level[Node]
2186     Записывает в TopLevelNode значение Node
2188   Вызывает AddAllChildrenExceptEmbedded(Collection, AllNodesSet, Node)
2190 Объявляет — TArray<int32> AllNodes = AllNodesSet.Array();
2192 Если (AllNodes.Num() < 2)
2194   Завершает вызов без значения
2197 Объявляет — TArray<int32> AllUpdateIndices, AllRemoveIndices;
2198 Вызывает AllUpdateIndices.Add(TopLevelNode)
2199 Вызывает AllRemoveIndices.Reserve(AllNodes.Num() - 1)
2200 Перебор — for (int32 Node : AllNodes)
2202   Если (Node != TopLevelNode)
2204     Вызывает AllRemoveIndices.Add(Node)
2209 Вызывает AllRemoveIndices.Sort()
2210 Вызывает AllUpdateIndices.Sort()
2212 Объявляет — FTransform CellsToWorld = FTransform::Identity;
2214 Объявляет — FDynamicMeshCollection RemoveCollection(&Collection, AllRemoveIndices, CellsToWorld, true);
2215 Объявляет — FDynamicMeshCollection UpdateCollection(&Collection, AllUpdateIndices, CellsToWorld, true);
2217 Операция — using FMeshData = UE::PlanarCut::FDynamicMeshCollection::FMeshData;
2218 Объявляет — bool bNeedAddGeometry = false;
2219 Если (UpdateCollection.Meshes.IsEmpty())
2221   Объявляет — int32 NumUVLayers = Collection.NumUVLayers();
2222   Объявляет — FMeshData* MeshData = new FMeshData(NumUVLayers);
2223   Записывает в MeshData->FromCollection значение GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, TopLevelNode)
2224   Записывает в MeshData->TransformIndex значение TopLevelNode
2225   Вызывает UpdateCollection.Meshes.Add(MeshData)
2227   Записывает в bNeedAddGeometry значение true
2229 Вызывает check(UpdateCollection.Meshes.Num() == 1)
2230 Объявляет — FMeshData& UpMeshData = UpdateCollection.Meshes[0];
2231 Объявляет — FDynamicMeshEditor MeshEditor(&UpMeshData.AugMesh);
2232 Цикл — for (int32 RmMeshIdx = 0; RmMeshIdx < RemoveCollection.Meshes.Num(); RmMeshIdx++)
2234   Объявляет — FMeshData& RmMeshData = RemoveCollection.Meshes[RmMeshIdx];
2235   Если (bUnionJoinedPieces)
2237     Объявляет — FMeshBoolean Boolean(&UpMeshData.AugMesh, &RmMeshData.AugMesh, &UpMeshData.AugMesh, FMeshBoolean::EBooleanOp::Union);
2238     Записывает в Boolean.bWeldSharedEdges значение false
2239     Записывает в Boolean.bSimplifyAlongNewEdges значение true
2240     Вызывает Boolean.Compute()
2242   Иначе
2244     Объявляет — FMeshIndexMappings IndexMaps_Unused;
2245     Вызывает MeshEditor.AppendMesh(&RmMeshData.AugMesh, IndexMaps_Unused)
2249 Если (UpMeshData.AugMesh.TriangleCount() > 0)
2251   Если (bNeedAddGeometry)
2253     Если (Collection.TransformToGeometryIndex[TopLevelNode] == -1)
2256       Объявляет — int32 GeometryIdx = Collection.AddElements(1, FGeometryCollection::GeometryGroup);
2257       Записывает в Collection.TransformToGeometryIndex[TopLevelNode] значение GeometryIdx
2258       Записывает в Collection.TransformIndex[GeometryIdx] значение TopLevelNode
2259       Записывает в Collection.FaceCount[GeometryIdx] значение 0
2260       Записывает в Collection.FaceStart[GeometryIdx] значение Collection.Indices.Num()
2261       Записывает в Collection.VertexCount[GeometryIdx] значение 0
2262       Записывает в Collection.VertexStart[GeometryIdx] значение Collection.Vertex.Num()
2265   Записывает в Collection.SimulationType[TopLevelNode] значение FGeometryCollection::ESimulationTypes::FST_Rigid
2266   Вызывает UpdateCollection.UpdateAllCollections(Collection)
2269 Объявляет — TArray<int32> Children;
2270 Перебор — for (int32 RmTransformIdx : AllRemoveIndices)
2272   Перебор — for (int32 ChildIdx : Collection.Children[RmTransformIdx])
2274     Вызывает Children.Add(ChildIdx)
2277 Если (Children.Num())
2279   Вызывает GeometryCollectionAlgo::ParentTransforms(&Collection, TopLevelNode, Children)
2283 Объявляет — FManagedArrayCollection::FProcessingParameters ProcessingParams;
2284 Ветка препроцессора — #if !UE_BUILD_DEBUG
2285   Записывает в ProcessingParams.bDoValidation значение false
2287 Вызывает Collection.RemoveElements(FGeometryCollection::TransformGroup, AllRemoveIndices, ProcessingParams)
```

<a id="sym-308899"></a>

## RecomputeNormalsAndTangents

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2291 · function

```
void RecomputeNormalsAndTangents(bool bOnlyTangents,bool bMakeSharpEdges,float SharpAngleDegrees,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,bool bOnlyInternalSurfaces)
```

AST · строки 2291–2307

```
2294 Объявляет — FTransform CellsToWorld = FTransform::Identity;
2296 Объявляет — FDynamicMeshCollection MeshCollection(&Collection, TransformIndices, CellsToWorld, true);
2298 Цикл — for (int MeshIdx = 0; MeshIdx < MeshCollection.Meshes.Num(); MeshIdx++)
2300   Объявляет — FDynamicMesh3& Mesh = MeshCollection.Meshes[MeshIdx].AugMesh;
2301   Вызывает AugmentedDynamicMesh::ComputeTangents(Mesh, bOnlyInternalSurfaces, !bOnlyTangents, bMakeSharpEdges, SharpAngleDegrees)
2304 Вызывает MeshCollection.UpdateAllCollections(Collection)
2306 Вызывает Collection.ReindexMaterials()
```

<a id="sym-308900"></a>

## AddCollisionSampleVertices

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2311 · function

```
int32 AddCollisionSampleVertices(double CollisionSampleSpacing,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices)
```

AST · строки 2311–2325

```
2313 Объявляет — FTransform CellsToWorld = FTransform::Identity;
2315 Объявляет — FDynamicMeshCollection MeshCollection(&Collection, TransformIndices, CellsToWorld);
2317 Вызывает MeshCollection.AddCollisionSamples(CollisionSampleSpacing)
2319 Вызывает MeshCollection.UpdateAllCollections(Collection)
2321 Вызывает Collection.ReindexMaterials()
2324 Возвращает INDEX_NONE
```

<a id="sym-308901"></a>

## ConvertToDynamicMeshTemplate

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2328 · function

```
void ConvertToDynamicMeshTemplate(FDynamicMesh3 & CombinedMesh,FTransform & TransformOut,bool bCenterPivot,const FGeometryCollection & Collection,TArrayView<const TransformType> BoneTransforms,TArrayView<const int32> TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs,bool bClearCustomAttributes=true,bool bWeldEdges=true,bool bComponentSpaceTransforms=false,bool bAllowInvisible=true,bool bSetPolygroupPerBone=false)
```

AST · строки 2328–2422

```
2343 Объявляет — FTransform CellsToWorld = FTransform::Identity;
2344 Записывает в TransformOut значение FTransform::Identity
2346 Объявляет — FDynamicMeshCollection MeshCollection;
2347 Записывает в MeshCollection.bSkipInvisible значение !bAllowInvisible
2348 Записывает в MeshCollection.bComponentSpaceTransforms значение bComponentSpaceTransforms && !BoneTransforms.IsEmpty()
2349 Если (BoneTransforms.Num())
2351   Вызывает MeshCollection.Init(&Collection, BoneTransforms, TransformIndices, CellsToWorld)
2353 Иначе
2355   Вызывает MeshCollection.Init(&Collection, Collection.Transform, TransformIndices, CellsToWorld)
2358 Вызывает SetGeometryCollectionAttributes(CombinedMesh, Collection.NumUVLayers())
2359 Вызывает CombinedMesh.Attributes()->EnableTangents()
2360 Если (bSetPolygroupPerBone)
2362   Вызывает CombinedMesh.EnableTriangleGroups()
2365 Объявляет — int32 NumMeshes = MeshCollection.Meshes.Num();
2366 Цикл — for (int32 MeshIdx = 0; MeshIdx < NumMeshes; MeshIdx++)
2368   Объявляет — FDynamicMesh3& Mesh = MeshCollection.Meshes[MeshIdx].AugMesh;
2369   Если (bSetPolygroupPerBone)
2371     Вызывает Mesh.EnableTriangleGroups()
2373   Объявляет — const FTransform& FromCollection = MeshCollection.Meshes[MeshIdx].FromCollection;
2375   Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(Mesh.Attributes()->PrimaryNormals(), true)
2376   Вызывает AugmentedDynamicMesh::InitializeOverlayToPerVertexUVs(Mesh, Collection.NumUVLayers())
2377   Вызывает AugmentedDynamicMesh::InitializeOverlayToPerVertexTangents(Mesh)
2378   Вызывает AugmentedDynamicMesh::InitializeOverlayToPerVertexColors(Mesh)
2380   Если (RemapMaterialIDs)
2382     Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = Mesh.Attributes()->GetMaterialID();
2383     Перебор — for (int32 TID : Mesh.TriangleIndicesItr())
2385       Объявляет — int32 MatID = MaterialIDs->GetValue(TID);
2386       Объявляет — bool bIsInternal = AugmentedDynamicMesh::GetInternal(Mesh, TID);
2387       Объявляет — int32 NewMatID = RemapMaterialIDs(MatID, bIsInternal);
2388       Вызывает MaterialIDs->SetValue(TID, NewMatID)
2392   Если (bWeldEdges && Mesh.TriangleCount() > 0)
2394     Объявляет — FMergeCoincidentMeshEdges EdgeMerge(&Mesh);
2395     Вызывает EdgeMerge.Apply()
2398   Если (MeshIdx > 0)
2400     Объявляет — FDynamicMeshEditor MeshAppender(&CombinedMesh);
2401     Объявляет — FMeshIndexMappings IndexMaps_Unused;
2402     Вызывает MeshAppender.AppendMesh(&Mesh, IndexMaps_Unused)
2404   Иначе
2406     Записывает в CombinedMesh значение Mesh
2410 Если (bCenterPivot)
2412   Объявляет — FAxisAlignedBox3d Bounds = CombinedMesh.GetBounds(true);
2413   Объявляет — FVector3d Translate = -Bounds.Center();
2414   Вызывает MeshTransforms::Translate(CombinedMesh, Translate)
2415   Записывает в TransformOut значение FTransform((FVector)-Translate)
2418 Если (bClearCustomAttributes)
2420   Вызывает ClearCustomGeometryCollectionAttributes(CombinedMesh)
```

<a id="sym-308902"></a>

## ConvertToMeshDescriptionTemplate

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2425 · function

```
void ConvertToMeshDescriptionTemplate(FMeshDescription & MeshOut,FTransform & TransformOut,bool bCenterPivot,FGeometryCollection & Collection,const TManagedArray<TransformType> & BoneTransforms,const TArrayView<const int32> & TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs)
```

AST · строки 2425–2440

```
2435 Объявляет — FDynamicMesh3 CombinedMesh;
2436 Вызывает ConvertToDynamicMeshTemplate<TransformType>(CombinedMesh, TransformOut, bCenterPivot, Collection, BoneTransforms.GetConstArray(), TransformIndices, RemapMaterialIDs, false)
2438 Объявляет — FDynamicMeshToMeshDescription Converter;
2439 Вызывает Converter.Convert(&CombinedMesh, MeshOut, true)
```

<a id="sym-308903"></a>

## ConvertToMeshDescription

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2442 · function

```
void ConvertToMeshDescription(FMeshDescription & MeshOut,FTransform & TransformOut,bool bCenterPivot,FGeometryCollection & Collection,const TManagedArray<FTransform> & BoneTransforms,const TArrayView<const int32> & TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs)
```

Передаёт управление ConvertToMeshDescriptionTemplate с аргументами MeshOut, TransformOut, bCenterPivot, Collection, BoneTransforms, TransformIndices, RemapMaterialIDs. Сам вызов записан как отдельная инструкция.

AST · строки 2442–2453

```
2452 Вызывает ConvertToMeshDescriptionTemplate(MeshOut, TransformOut, bCenterPivot, Collection, BoneTransforms, TransformIndices, RemapMaterialIDs)
```

<a id="sym-308904"></a>

## ConvertToMeshDescription

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2455 · function

```
void ConvertToMeshDescription(FMeshDescription & MeshOut,FTransform & TransformOut,bool bCenterPivot,FGeometryCollection & Collection,const TManagedArray<FTransform3f> & BoneTransforms,const TArrayView<const int32> & TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs)
```

Передаёт управление ConvertToMeshDescriptionTemplate с аргументами MeshOut, TransformOut, bCenterPivot, Collection, BoneTransforms, TransformIndices, RemapMaterialIDs. Сам вызов записан как отдельная инструкция.

AST · строки 2455–2466

```
2465 Вызывает ConvertToMeshDescriptionTemplate(MeshOut, TransformOut, bCenterPivot, Collection, BoneTransforms, TransformIndices, RemapMaterialIDs)
```

<a id="sym-308905"></a>

## ConvertGeometryCollectionToDynamicMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCut.cpp, строка 2468 · function

```
void ConvertGeometryCollectionToDynamicMesh(FDynamicMesh3 & OutputMesh,FTransform & TransformOut,bool bCenterPivot,const FGeometryCollection & Collection,bool bWeldEdges,TArrayView<const FTransform3f> BoneTransforms,bool bUseRelativeTransforms,TArrayView<const int32> TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs,bool bAllowInvisible,bool bSetPolygroupPerBone)
```

AST · строки 2468–2482

```
2481 Вызывает ConvertToDynamicMeshTemplate<FTransform3f>(OutputMesh, TransformOut, bCenterPivot, Collection, BoneTransforms, TransformIndices, RemapMaterialIDs, true, bWeldEdges, !bUseRelativeTransforms, bAllowInvisible, bSetPolygroupPerBone)
```

<a id="sym-308906"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCutPlugin.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogPlanarCut)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-308907"></a>

## FPlanarCutPlugin::StartupModule

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCutPlugin.cpp, строка 13 · prototype

```
void FPlanarCutPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-308908"></a>

## FPlanarCutPlugin::ShutdownModule

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCutPlugin.cpp, строка 14 · prototype

```
void FPlanarCutPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0309.md#sym-308910)

<a id="sym-308909"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCutPlugin.cpp, строка 17 · function

```
IMPLEMENT_MODULE(FPlanarCutPlugin,PlanarCut)
```

Границы Ctags · строки 17–24

```
22 Пустое тело функции.
```

<a id="sym-308910"></a>

## FPlanarCutPlugin::ShutdownModule

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Private/PlanarCutPlugin.cpp, строка 27 · function

```
void FPlanarCutPlugin::ShutdownModule()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-308911"></a>

## UE::PlanarCut::BoxProjectUVs

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 44 · prototype

```
bool UE::PlanarCut::BoxProjectUVs(int32 TargetUVLayer,FGeometryCollection & Collection,const FVector3d & BoxDimensions,ETargetFaces TargetFaces=ETargetFaces::InternalFaces,TArrayView<int32> TargetMaterials=TArrayView<int32> (),FVector2f OffsetUVs=FVector2f (.5f,.5f),bool bOverrideBoxDimensionsWithBounds=false,bool bCenterBoxAtPivot=false,bool bUniformProjectionScale=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308677)

Комментарий исходника

```
Box project UVs

@param TargetUVLayer		Which UV layer to update
@param Collection		The collection to be box projected
@param BoxDimensions		Scale of projection box
@param TargetFaces		Which faces to automatically consider for box projection
@param TargetMaterials	If non-empty, additionally consider faces with listed material IDs for box projection
```

<a id="sym-308912"></a>

## UE::PlanarCut::BoxProjectUVs

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 66 · function

```
bool UE::PlanarCut::BoxProjectUVs(int32 TargetUVLayer,FGeometryCollection & Collection,const FVector3d & BoxDimensions,EUseMaterials MaterialsPattern=EUseMaterials::OddMaterials,TArrayView<int32> WhichMaterials=TArrayView<int32> (),FVector2f OffsetUVs=FVector2f (.5f,.5f),bool bOverrideBoxDimensionsWithBounds=false,bool bCenterBoxAtPivot=false,bool bUniformProjectionScale=false)
```

AST · строки 66–82

```
78 Объявляет — ETargetFaces TargetFaces = MaterialsPattern == EUseMaterials::AllMaterials ? ETargetFaces::AllFaces : MaterialsPattern == EUseMaterials::OddMaterials ? ETargetFaces::InternalFaces : ETargetFaces::CustomFaces;
81 Возвращает BoxProjectUVs(TargetUVLayer, Collection, BoxDimensions, TargetFaces, WhichMaterials, OffsetUVs, bOverrideBoxDimensionsWithBounds, bCenterBoxAtPivot, bUniformProjectionScale)
```

<a id="sym-308913"></a>

## UE::PlanarCut::MergeUVIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 107 · prototype

```
bool UE::PlanarCut::MergeUVIslands(int32 TargetUVLayer,FGeometryCollection & Collection,FMergeIslandSettings MergeIslandSettings,TArrayView<bool> FaceSelection,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308673)

Комментарий исходника

```
Merge existing UV islands on the chosen faces and UV Layer, based on a normal angle threshold and a distortion threshold.
The Exponential Map algorithm will be used to compute new UVs for the merged islands.
```

<a id="sym-308914"></a>

## UE::PlanarCut::UVLayout

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 127 · prototype

```
bool UE::PlanarCut::UVLayout(int32 TargetUVLayer,FGeometryCollection & Collection,int32 UVRes=1024,float GutterSize=1,ETargetFaces MaterialsPattern=ETargetFaces::InternalFaces,TArrayView<int32> WhichMaterials=TArrayView<int32> (),bool bRecreateUVsForDegenerateIslands=true,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308680)

Комментарий исходника

```
Make a UV atlas of non-overlapping UV charts for a geometry collection, using the existing UV islands

@param TargetUVLayer		Which UV layer to update with new UV coordinates
@param Collection		The collection to be atlas'd
@param UVRes				Target resolution for the atlas
@param GutterSize		Space to leave between UV islands, in pixels at the target resolution
@param TargetFaces		Which faces to automatically consider for UV island layout
@param TargetMaterials	If non-empty, additionally consider faces with listed material IDs for UV island layout
@param bRecreateUVsForDegenerateIslands If true, detect and fix islands that don't have proper UVs (i.e. UVs all zero or otherwise collapsed to a point)
```

<a id="sym-308915"></a>

## UE::PlanarCut::UVLayout

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 148 · prototype

```
bool UE::PlanarCut::UVLayout(int32 TargetUVLayer,FGeometryCollection & Collection,int32 UVRes,float GutterSize,TArrayView<bool> FaceSelection,bool bRecreateUVsForDegenerateIslands=true,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308681)

Комментарий исходника

```
Make a UV atlas of non-overlapping UV charts for a geometry collection ( face selection version )

@param TargetUVLayer		Which UV layer to update with new UV coordinates
@param Collection		The collection to be atlas'd
@param UVRes				Target resolution for the atlas
@param GutterSize		Space to leave between UV islands, in pixels at the target resolution
@param FacesSelection	Which faces to automatically consider for UV island layout
@param bRecreateUVsForDegenerateIslands If true, detect and fix islands that don't have proper UVs (i.e. UVs all zero or otherwise collapsed to a point)
```

<a id="sym-308916"></a>

## UE::PlanarCut::UVLayout

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 170 · function

```
bool UE::PlanarCut::UVLayout(int32 TargetUVLayer,FGeometryCollection & Collection,int32 UVRes=1024,float GutterSize=1,EUseMaterials MaterialsPattern=EUseMaterials::OddMaterials,TArrayView<int32> WhichMaterials=TArrayView<int32> (),bool bRecreateUVsForDegenerateIslands=true,FProgressCancel * Progress=nullptr)
```

AST · строки 170–185

```
181 Объявляет — ETargetFaces TargetFaces = MaterialsPattern == EUseMaterials::AllMaterials ? ETargetFaces::AllFaces : MaterialsPattern == EUseMaterials::OddMaterials ? ETargetFaces::InternalFaces : ETargetFaces::CustomFaces;
184 Возвращает UVLayout(TargetUVLayer, Collection, UVRes, GutterSize, TargetFaces, WhichMaterials, bRecreateUVsForDegenerateIslands, Progress)
```

<a id="sym-308917"></a>

## UE::PlanarCut::TextureSpecifiedFaces

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 235 · prototype

```
bool UE::PlanarCut::TextureSpecifiedFaces(int32 TargetUVLayer,FGeometryCollection & Collection,int32 GutterSize,UE::Geometry::FIndex4i BakeAttributes,const FTextureAttributeSettings & AttributeSettings,UE::Geometry::TImageBuilder<FVector4f> & TextureOut,ETargetFaces MaterialsPattern=ETargetFaces::InternalFaces,TArrayView<int32> WhichMaterials=TArrayView<int32> (),FProgressCancel * Progress=nullptr)
```

Комментарий исходника

```
Generate a texture for specified groups of faces based on chosen BakeAttributes and AttributeSettings

@param TargetUVLayer		Which UV layer to take UV coordinates from when creating the new texture
@param Collection		The collection to be create a new texture for
@param GutterSize		Number of texels to fill outside of UV island borders (values are copied from nearest inside pt)
@param BakeAttributes	Which attributes to bake into which color channel
@param AttributeSettings	Settings for the BakeAttributes
@param TextureOut		Texture to write to
@param MaterialsPattern	Which pattern of material IDs to apply texture to
@param WhichMaterials	If non-empty, apply texture to the listed material IDs
```

<a id="sym-308918"></a>

## UE::PlanarCut::TextureSpecifiedFaces

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 259 · prototype

```
bool UE::PlanarCut::TextureSpecifiedFaces(int32 TargetUVLayer,FGeometryCollection & Collection,int32 GutterSize,UE::Geometry::FIndex4i BakeAttributes,const FTextureAttributeSettings & AttributeSettings,UE::Geometry::TImageBuilder<FVector4f> & TextureOut,TArrayView<bool> ToTextureTriangles,FProgressCancel * Progress=nullptr)
```

Комментарий исходника

```
Generate a texture for specified groups of faces based on chosen BakeAttributes and AttributeSettings

@param TargetUVLayer		Which UV layer to take UV coordinates from when creating the new texture
@param Collection		The collection to be create a new texture for
@param GutterSize		Number of texels to fill outside of UV island borders (values are copied from nearest inside pt)
@param BakeAttributes	Which attributes to bake into which color channel
@param AttributeSettings	Settings for the BakeAttributes
@param TextureOut		Texture to write to
@param ToTextureTriangles boolean Array that indicate what face from the collection is to be baked
@param WhichMaterials	If non-empty, apply texture to the listed material IDs
```

<a id="sym-308919"></a>

## UE::PlanarCut::TextureInternalSurfaces

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/FractureAutoUV.h, строка 271 · prototype

```
bool UE::PlanarCut::TextureInternalSurfaces(int32 TargetUVLayer,FGeometryCollection & Collection,int32 GutterSize,UE::Geometry::FIndex4i BakeAttributes,const FTextureAttributeSettings & AttributeSettings,UE::Geometry::TImageBuilder<FVector4f> & TextureOut,EUseMaterials MaterialsPattern=EUseMaterials::OddMaterials,TArrayView<int32> WhichMaterials=TArrayView<int32> (),FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308682)

<a id="sym-308920"></a>

## FNoiseOffsets::FNoiseOffsets

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 19 · function

```
FNoiseOffsets::FNoiseOffsets(FRandomStream & RandomStream)
```

AST · строки 19–22

```
20 Инициализирует — : X(RandomStream.VRand() * RandomOffsetScale), Y(RandomStream.VRand() * RandomOffsetScale), Z(RandomStream.VRand() * RandomOffsetScale)
21 Пустое тело функции.
```

<a id="sym-308921"></a>

## FNoiseOffsets::FNoiseOffsets

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 24 · function

```
FNoiseOffsets::FNoiseOffsets()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-308922"></a>

## FNoiseOffsets::SetOffsets

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 26 · function

```
void FNoiseOffsets::SetOffsets(FRandomStream & RandomStream)
```

AST · строки 26–31

```
28 Записывает в X значение RandomStream.VRand() * RandomOffsetScale
29 Записывает в Y значение RandomStream.VRand() * RandomOffsetScale
30 Записывает в Z значение RandomStream.VRand() * RandomOffsetScale
```

<a id="sym-308923"></a>

## FNoiseSettings::NoiseVector

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 53 · function

```
FVector FNoiseSettings::NoiseVector(const FVector & Pos,const FNoiseOffsets & Offsets) const
```

AST · строки 53–66

```
55 Если (NoiseOverride)
57   Возвращает NoiseOverride(Pos)
60 Объявляет — FVector Base = Pos * Frequency;
61 Возвращает FVector( OctaveNoise(Base + Offsets.X), OctaveNoise(Base + Offsets.Y), OctaveNoise(Base + Offsets.Z) ) * Amplitude
```

<a id="sym-308924"></a>

## FNoiseSettings::OctaveNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 68 · function

```
float FNoiseSettings::OctaveNoise(const FVector & V) const
```

AST · строки 68–78

```
70 Объявляет — float NoiseValue = 0;
71 Объявляет — float FreqScale = 1;
72 Объявляет — float AmpScale = 1;
73 Цикл — for (int32 Octave = 0; Octave < Octaves; Octave++, FreqScale *= Lacunarity, AmpScale *= Persistence)
75   Обновляет NoiseValue операцией += с FMath::PerlinNoise3D(V * FreqScale) * AmpScale
77 Возвращает NoiseValue
```

<a id="sym-308925"></a>

## FIslandSplitSettings::FIslandSplitSettings

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 85 · function

```
FIslandSplitSettings::FIslandSplitSettings(bool bInSplitIslands=true,double InCloseVertexDistance=1e-3,double InVertexToSurfaceBridgeDistance=0)
```

AST · строки 85–87

```
86 Инициализирует — : bSplitIslands(bInSplitIslands), CloseVertexDistance(InCloseVertexDistance), VertexToSurfaceBridgeDistance(InVertexToSurfaceBridgeDistance)
87 Пустое тело функции.
```

<a id="sym-308926"></a>

## FInternalSurfaceMaterials::SetUVScaleFromCollection

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 115 · prototype

```
UE_API void FInternalSurfaceMaterials::SetUVScaleFromCollection(const GeometryCollection::Facades::FCollectionMeshFacade & CollectionMesh,int32 GeometryIdx=-1)
```

[Разбор связанной реализации](symbols-0309.md#sym-308842)

Комментарий исходника

```
@param Collection	Reference collection to use for setting UV scale
@param GeometryIdx	Reference geometry inside collection; if -1, use all geometries in collection
```

<a id="sym-308927"></a>

## FInternalSurfaceMaterials::GetDefaultMaterialIDForGeometry

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 118 · prototype

```
UE_API int32 FInternalSurfaceMaterials::GetDefaultMaterialIDForGeometry(const FGeometryCollection & Collection,int32 GeometryIdx=-1) const
```

[Разбор связанной реализации](symbols-0309.md#sym-308840)

<a id="sym-308928"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 124 · function

```
FPlanarCells::FPlanarCells()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-308929"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 127 · prototype

```
UE_API FPlanarCells::FPlanarCells(const FPlane & Plane)
```

[Разбор связанной реализации](symbols-0309.md#sym-308843)

<a id="sym-308930"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 128 · prototype

```
UE_API FPlanarCells::FPlanarCells(const TArrayView<const FVector> Sites,FVoronoiDiagram & Voronoi)
```

[Разбор связанной реализации](symbols-0309.md#sym-308844)

<a id="sym-308931"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 129 · prototype

```
UE_API FPlanarCells::FPlanarCells(const TArrayView<const FBox> Boxes,bool bResolveAdjacencies=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308845)

<a id="sym-308932"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 130 · prototype

```
UE_API FPlanarCells::FPlanarCells(const FBox & Region,const FIntVector & CubesPerAxis)
```

[Разбор связанной реализации](symbols-0309.md#sym-308849)

<a id="sym-308933"></a>

## FPlanarCells::FPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 131 · prototype

```
UE_API FPlanarCells::FPlanarCells(const FBox & Region,const TArrayView<const FColor> Image,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0309.md#sym-308852)

<a id="sym-308934"></a>

## FPlanarCells::DiscardCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 144 · prototype

```
UE_API void FPlanarCells::DiscardCells(TFunctionRef<bool (int32)> KeepFunc,bool bKeepNeighbors)
```

[Разбор связанной реализации](symbols-0309.md#sym-308856)

Комментарий исходника

```
Discards cells from the diagram, used to support visualization of a subset of cells
```

<a id="sym-308935"></a>

## FPlanarCells::IsInfinitePlane

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 149 · function

```
bool FPlanarCells::IsInfinitePlane() const
```

AST · строки 149–152

```
151 Возвращает NumCells == 2 && Planes.Num() == 1 && PlaneBoundaries[0].Num() == 0
```

<a id="sym-308936"></a>

## FPlanarCells::HasValidPlaneBoundaryOrientations

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 158 · function

```
bool FPlanarCells::HasValidPlaneBoundaryOrientations() const
```

AST · строки 158–199

```
160 Цикл — for (int32 PlaneIdx = 0; PlaneIdx < PlaneBoundaries.Num(); PlaneIdx++)
162   Объявляет — const TArray<int32>& Bdry = PlaneBoundaries[PlaneIdx];
163   Если (Bdry.Num() < 3)
165     Переходит к следующей итерации — continue;
167   Объявляет — const FPlane &P = Planes[PlaneIdx];
168   Объявляет — FVector N(P.X, P.Y, P.Z);
169   Если (!N.IsNormalized())
171     Возвращает false
173   Объявляет — const FVector& A = PlaneBoundaryVertices[Bdry[0]];
174   Объявляет — const FVector& B = PlaneBoundaryVertices[Bdry[1]];
175   Объявляет — const FVector& C = PlaneBoundaryVertices[Bdry[2]];
176   Объявляет — FVector E1 = B - A;
177   Объявляет — FVector E2 = C - B;
178   Объявляет — FVector NormalDir = E2 ^ E1;
180   Перебор — for (int32 VIdx : Bdry)
182     Объявляет — const double SD = P.PlaneDot(PlaneBoundaryVertices[VIdx]);
183     Если (FMath::Abs(SD) > 1e-4)
185       Возвращает false
188   Если (AssumeConvexCells && FVector::DotProduct(NormalDir, N) < 0)
190     Возвращает false
192   Объявляет — const double AngleMeasure = (NormalDir ^ N).SizeSquared();
193   Если (AngleMeasure > 1e-3)
195     Возвращает false
198 Возвращает true
```

<a id="sym-308937"></a>

## FPlanarCells::AddPlane

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 201 · function

```
void FPlanarCells::AddPlane(const FPlane & P,int32 CellIdxBehind,int32 CellIdxInFront)
```

AST · строки 201–206

```
203 Вызывает Planes.Add(P)
204 Вызывает PlaneCells.Emplace(CellIdxBehind, CellIdxInFront)
205 Вызывает PlaneBoundaries.Emplace()
```

<a id="sym-308938"></a>

## FPlanarCells::AddPlane

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 208 · function

```
int32 FPlanarCells::AddPlane(const FPlane & P,int32 CellIdxBehind,int32 CellIdxInFront,const TArray<int32> & PlaneBoundary)
```

AST · строки 208–214

```
210 Объявляет — int32 PlaneIdx = Planes.Add(P);
211 Вызывает PlaneCells.Emplace(CellIdxBehind, CellIdxInFront)
212 Вызывает PlaneBoundaries.Add(PlaneBoundary)
213 Возвращает PlaneIdx
```

<a id="sym-308939"></a>

## FPlanarCells::SetNoise

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 216 · function

```
void FPlanarCells::SetNoise(FNoiseSettings Noise=FNoiseSettings ())
```

Выполняет присваивание InternalSurfaceMaterials.NoiseSettings из Noise. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в InternalSurfaceMaterials.NoiseSettings значение Noise
```

<a id="sym-308940"></a>

## CutWithPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 239 · prototype

```
int32 CutWithPlanarCells(FPlanarCells & Cells,FGeometryCollection & Collection,int32 TransformIdx,double Grout,double CollisionSampleSpacing,int32 RandomSeed,const TOptional<FTransform> & TransformCollection=TOptional<FTransform> (),bool bIncludeOutsideCellInOutput=true,bool bSetDefaultInternalMaterialsFromCollection=true,FProgressCancel * Progress=nullptr,FVector CellsOrigin=FVector::ZeroVector,FIslandSplitSettings IslandSplitSettings=FIslandSplitSettings ())
```

[Разбор связанной реализации](symbols-0309.md#sym-308857)

Комментарий исходника

```
Cut a Geometry inside a GeometryCollection with PlanarCells, and add each cut cell back to the GeometryCollection as a new child of the input Geometry.  For geometries that would not be cut, nothing is added.

@param Cells				Defines the cutting planes and division of space
@param Collection		The collection to be cut
@param TransformIdx		Which transform inside the collection to cut
@param Grout				Separation to leave between cutting cells
@param CollisionSampleSpacing	Target spacing between collision sample vertices
@param RandomSeed				Seed to be used for random noise displacement
@param TransformCollection		Optional transform of the whole geometry collection; if unset, defaults to Identity
@param bIncludeOutsideCellInOutput	If true, geometry that was not inside any of the cells (e.g. was outside of the bounds of all cutting geometry) will still be included in the output; if false, it will be discarded.
@param Progress						Optionally tracks progress and supports early-cancel
@param CellsOrigin					Optionally provide a local origin of the cutting Cells
@param IslandSplitSettings			Controls detection and splitting of disconnected components after the cut
@return	index of first new geometry in the Output GeometryCollection, or -1 if no geometry was added
```

<a id="sym-308941"></a>

## CreateCuttingSurfacePreview

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 267 · prototype

```
void CreateCuttingSurfacePreview(const FPlanarCells & Cells,const FBox & Bounds,double Grout,int32 RandomSeed,UE::Geometry::FDynamicMesh3 & OutCuttingMeshes,TFunctionRef<bool (int)> FilterCellsFunc,const TOptional<FTransform> & TransformCollection=TOptional<FTransform> (),FProgressCancel * Progress=nullptr,FVector CellsOrigin=FVector::ZeroVector)
```

Комментарий исходника

```
Generate cutting mesh surfaces as a single mesh
Useful for creating a preview of the cut surface.

@param Cells				Defines the cutting planes and division of space
@param Grout				Separation to leave between cutting cells
@param RandomSeed				Seed to be used for random noise displacement
@param OutCuttingMeshes			Dynamic mesh representing the preview surface
@param FilterCellsFunc			Filter which cells should be included in the preview
@param TransformCollection		Optional transform that would be applied to the to-cut surface; if unset, defaults to Identity
@param Progress						Optionally tracks progress and supports early-cancel
@param CellsOrigin					Optionally provide a local origin of the cutting Cells
```

<a id="sym-308942"></a>

## CutMultipleWithPlanarCells

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 295 · prototype

```
int32 CutMultipleWithPlanarCells(FPlanarCells & Cells,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double Grout,double CollisionSampleSpacing,int32 RandomSeed,const TOptional<FTransform> & TransformCollection=TOptional<FTransform> (),bool bIncludeOutsideCellInOutput=true,bool bSetDefaultInternalMaterialsFromCollection=true,FProgressCancel * Progress=nullptr,FVector CellsOrigin=FVector::ZeroVector,FIslandSplitSettings IslandSplitSettings=FIslandSplitSettings ())
```

[Разбор связанной реализации](symbols-0309.md#sym-308860)

Комментарий исходника

```
Cut multiple Geometry groups inside a GeometryCollection with PlanarCells, and add each cut cell back to the GeometryCollection as a new child of their source Geometry.  For geometries that would not be cut, nothing is added.

@param Cells				Defines the cutting planes and division of space
@param Collection		The collection to be cut
@param TransformIndices	Which transform groups inside the collection to cut
@param Grout				Separation to leave between cutting cells
@param CollisionSampleSpacing	Target spacing between collision sample vertices
@param RandomSeed				Seed to be used for random noise displacement
@param TransformCollection		Optional transform of the whole geometry collection; if unset, defaults to Identity
@param bIncludeOutsideCellInOutput	If true, geometry that was not inside any of the cells (e.g. was outside of the bounds of all cutting geometry) will still be included in the output; if false, it will be discarded.
@param Progress						Optionally tracks progress and supports early-cancel
@param CellsOrigin					Optionally provide a local origin of the cutting Cells
@param IslandSplitSettings			Controls detection and splitting of disconnected components after the cut
@return	index of first new geometry in the Output GeometryCollection, or -1 if no geometry was added
```

<a id="sym-308943"></a>

## SplitIslands

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 319 · prototype

```
int32 SplitIslands(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double CollisionSampleSpacing,FProgressCancel * Progress=nullptr,FIslandSplitSettings IslandSplitSettings=FIslandSplitSettings ())
```

[Разбор связанной реализации](symbols-0309.md#sym-308861)

Комментарий исходника

```
Split the geometry at the given transforms into their connected components

@param Collection		The collection to be cut
@param TransformIndices	Which transform groups inside the collection to cut
@param CollisionSampleSpacing	Target spacing between collision sample vertices
@param Progress						Optionally tracks progress and supports early-cancel
@return	index of first new geometry in the Output GeometryCollection, or -1 if no geometry was added
```

<a id="sym-308944"></a>

## CutMultipleWithMultiplePlanes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 342 · prototype

```
int32 CutMultipleWithMultiplePlanes(const TArrayView<const FPlane> & Planes,FInternalSurfaceMaterials & InternalSurfaceMaterials,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double Grout,double CollisionSampleSpacing,int32 RandomSeed,const TOptional<FTransform> & TransformCollection=TOptional<FTransform> (),bool bSetDefaultInternalMaterialsFromCollection=true,FProgressCancel * Progress=nullptr,FIslandSplitSettings IslandSplitSettings=FIslandSplitSettings ())
```

[Разбор связанной реализации](symbols-0309.md#sym-308858)

Комментарий исходника

```
Cut multiple Geometry groups inside a GeometryCollection with Planes, and add each cut cell back to the GeometryCollection as a new child of their source Geometry.  For geometries that would not be cut, nothing is added.

@param Planes				Defines the cutting planes and division of space
@param InternalSurfaceMaterials	Defines material properties for any added internal surfaces
@param Collection			The collection to be cut
@param TransformIndices	Which transform groups inside the collection to cut
@param Grout				Separation to leave between cutting cells
@param CollisionSampleSpacing	Target spacing between collision sample vertices
@param RandomSeed				Seed to be used for random noise displacement
@param TransformCollection		Optional transform of the whole geometry collection; if unset, defaults to Identity
@param Progress					Optionally tracks progress and supports early-cancel
@param IslandSplitSettings			Controls detection and splitting of disconnected components after the cut
@return	index of first new geometry in the Output GeometryCollection, or -1 if no geometry was added
```

<a id="sym-308945"></a>

## FindBoneVolumes

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 366 · prototype

```
void FindBoneVolumes(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,TArray<double> & OutVolumes,double ScalePerDimension=.01,bool bIncludeClusters=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308865)

Комментарий исходника

```
Populate an array of transform indices w/ those that are smaller than a threshold volume

@param Collection			The collection to be processed
@param TransformIndices		The transform indices to process, or empty if all should be processed
@param OutVolumes			Output array, to be filled w/ volumes of geometry; 1:1 w/ TransformIndices array
@param ScalePerDimension		Scale to apply per dimension (e.g. 1/100 converts volume from centimeters^3 to meters^3)
@param bIncludeClusters		Whether to set the volumes for clusters as a sum of the child volumes. Otherwise, cluster volumes are set to zero.
```

<a id="sym-308946"></a>

## FindSmallBones

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 384 · prototype

```
void FindSmallBones(const FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,const TArrayView<const double> & Volumes,double MinVolume,TArray<int32> & OutSmallBones,bool bIncludeClusters=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308879)

Комментарий исходника

```
Populate an array of transform indices w/ those that are smaller than a threshold volume

@param Collection			The collection to be processed
@param TransformIndices		The transform indices to process, or empty if all should be processed
@param Volumes				Volumes of geometry; 1:1 w/ TransformIndices array
@param MinVolume				Geometry smaller than this quantity will be chosen
@param OutSmallBones			Output array, to be filled with transform indices for small pieces of geometry
@param bIncludeClusters		Whether to include clusters in the search
```

<a id="sym-308947"></a>

## FilterBonesByVolume

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 403 · prototype

```
void FilterBonesByVolume(const FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,const TArrayView<const double> & Volumes,TFunctionRef<bool (double Volume,int32 BoneIdx)> Filter,TArray<int32> & OutSmallBones,bool bIncludeClusters=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308866)

Комментарий исходника

```
Populate an array of transform indices w/ those that match a custom volume-based filter

@param Collection			The collection to be processed
@param TransformIndices		The transform indices to process, or empty if all should be processed
@param Volumes				Volumes of geometry; 1:1 w/ TransformIndices array
@param Filter				Geometry for which the volume filter returns true will be chosen
@param OutSmallBones			Output array, to be filled with transform indices for small pieces of geometry
@param bIncludeClusters		Whether to allow clusters in the filter
```

<a id="sym-308948"></a>

## MergeBones

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 439 · prototype

```
int32 MergeBones(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,const TArrayView<const double> & Volumes,double MinVolume,const TArrayView<const int32> & SmallTransformIndices,bool bUnionJoinedPieces,UE::PlanarCut::ENeighborSelectionMethod NeighborSelectionMethod,bool bUseCollectionProximity=true,bool bOnlySameParent=false)
```

[Разбор связанной реализации](symbols-0309.md#sym-308882)

Комментарий исходника

```
Merge chosen geometry into neighboring geometry.

@param Collection				The collection to be processed
@param TransformIndices			The transform indices to process, or empty if all should be processed
@param Volumes					Volumes of geometry; 1:1 w/ TransformIndices array
@param MinVolume					If merged small geometry is larger than this, it will not require further merging
@param SmallTransformIndices		Transform indices of pieces that we want to merge
@param bUnionJoinedPieces		Try to 'union' the merged pieces, removing internal triangles and connecting the shared cut boundary
@param NeighborSelectionMethod	How to choose which neighbor to merge to
@param bUseCollectionProximity	If true, will use the proximity data on the collection to decide which pieces are allowed to merge. Otherwise, a reasonable default proximity will be computed and used.
@param bOnlySameParent			Whether to only merge nodes that have the same parent in the hierarchy
```

<a id="sym-308949"></a>

## MergeClusters

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 463 · prototype

```
void MergeClusters(FGeometryCollection & Collection,const TArrayView<const double> & Volumes,double MinVolume,const TArrayView<const int32> & SmallTransformIndices,UE::PlanarCut::ENeighborSelectionMethod NeighborSelectionMethod,bool bOnlyMergeInProximity,bool bOnlySameParent,bool bUseCollectionProximity=true)
```

[Разбор связанной реализации](symbols-0309.md#sym-308895)

Комментарий исходника

```
Merge chosen bones into neighboring clusters.

@param Collection				The collection to be processed
@param Volumes					Volumes of geometry; 1:1 w/ TransformIndices array
@param MinVolume					If merged small geometry is larger than this, it will not require further merging
@param SmallTransformIndices		Transform indices of pieces that we want to merge
@param NeighborSelectionMethod	How to choose which neighbor to merge to
@param bOnlyMergeInProximity		Whether to only follow proximity graph, or to fall back to nearest center when for when no proximity links are found
@param bOnlySameParent			Whether to only merge nodes that have the same parent in the hierarchy
@param bUseCollectionProximity	If true, will use the proximity data on the collection to decide which pieces are allowed to merge. Otherwise, a reasonable default proximity will be computed and used.
```

<a id="sym-308950"></a>

## MergeAllSelectedBones

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 481 · prototype

```
void MergeAllSelectedBones(FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,bool bUnionJoinedPieces)
```

[Разбор связанной реализации](symbols-0309.md#sym-308898)

Комментарий исходника

```
Merge all chosen nodes into a single node.  Unlike MergeBones(), does not account for proximity and will always only merge the selected bones.

@param Collection				The collection to be processed
@param TransformIndices			The transform indices to process, or empty if all should be processed
@param bUnionJoinedPieces		Try to 'union' the merged pieces, removing internal triangles and connecting the shared cut boundary
```

<a id="sym-308951"></a>

## RecomputeNormalsAndTangents

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 498 · prototype

```
void RecomputeNormalsAndTangents(bool bOnlyTangents,bool bMakeSharpEdges,float SharpAngleDegrees,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices=TArrayView<const int32> (),bool bOnlyInternalSurfaces=true)
```

[Разбор связанной реализации](symbols-0309.md#sym-308899)

Комментарий исходника

```
Recompute normals and tangents of selected geometry, optionally restricted to faces with odd or given material IDs (i.e. to target internal faces)

@param bOnlyTangents		If true, leave normals unchanged and only recompute tangent&bitangent vectors
@param bMakeSharpEdges	If true, recompute the normal topology to split normals at 'sharp' edges
@param SharpAngleDegrees	If bMakeSharpEdges, edges w/ adjacent triangle normals deviating by more than this threshold will be sharp edges (w/ split normals)
@param Collection		The Geometry Collection to be updated
@param TransformIndices	Which transform groups on the Geometry Collection to be updated.  If empty, all groups are updated.
@param bOnlyOddMaterials	If true, restrict recomputation to odd-numbered material IDs
@param WhichMaterials	If non-empty, restrict recomputation to only the listed material IDs
```

<a id="sym-308952"></a>

## AddCollisionSampleVertices

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 508 · prototype

```
int32 AddCollisionSampleVertices(double TargetSpacing,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices=TArrayView<const int32> ())
```

[Разбор связанной реализации](symbols-0309.md#sym-308900)

Комментарий исходника

```
Scatter additional vertices (w/ no associated triangle) as needed to satisfy minimum point spacing

@param TargetSpacing		The desired spacing between collision sample vertices
@param Collection		The Geometry Collection to be updated
@param TransformIndices	Which transform groups on the Geometry Collection to be updated.  If empty, all groups are updated.
@return Index of first transform group w/ updated geometry.  (To update geometry we delete and re-add, because geometry collection isn't designed for in-place updates)
```

<a id="sym-308953"></a>

## CutWithMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 524 · prototype

```
int32 CutWithMesh(const UE::Geometry::FDynamicMesh3 & CuttingMesh,FTransform CuttingMeshTransform,FInternalSurfaceMaterials & InternalSurfaceMaterials,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double CollisionSampleSpacing,const TOptional<FTransform> & TransformCollection=TOptional<FTransform> (),bool bSetDefaultInternalMaterialsFromCollection=true,FProgressCancel * Progress=nullptr,FIslandSplitSettings IslandSplitSettings=FIslandSplitSettings ())
```

Комментарий исходника

```
Cut multiple Geometry groups inside a GeometryCollection with a mesh, and add each cut cell back to the GeometryCollection as a new child of their source Geometry.  For geometries that would not be cut, nothing is added.

@param CuttingMesh				Mesh to be used to cut the geometry collection
@param CuttingMeshTransform		Position of cutting mesh
@param InternalSurfaceMaterials	Defines material properties for any added internal surfaces
@param Collection				The collection to be cut
@param TransformIndices			Which transform groups inside the collection to cut
@param CollisionSampleSpacing	Target spacing between collision sample vertices
@param TransformCollection		Optional transform of the collection; if unset, defaults to Identity
@param Progress					Optionally tracks progress and supports early-cancel
@param IslandSplitSettings			Controls detection and splitting of disconnected components after the cut
@return index of first new geometry in the Output GeometryCollection, or -1 if no geometry was added
```

<a id="sym-308954"></a>

## ConvertMeshDescriptionToCuttingDynamicMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 538 · prototype

```
UE::Geometry::FDynamicMesh3 ConvertMeshDescriptionToCuttingDynamicMesh(const FMeshDescription * CuttingMesh,int32 NumUVLayers,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308862)

Комментарий исходника

```
Convert a mesh description to a dynamic mesh *specifically* augmented / designed for cutting geometry collections, to be passed to CutWithMesh
```

<a id="sym-308955"></a>

## CutWithMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 540 · function

```
int32 CutWithMesh(const FMeshDescription * CuttingMesh,FTransform CuttingMeshTransform,FInternalSurfaceMaterials & InternalSurfaceMaterials,FGeometryCollection & Collection,const TArrayView<const int32> & TransformIndices,double CollisionSampleSpacing,const TOptional<FTransform> & TransformCollection=TOptional<FTransform> (),bool bSetDefaultInternalMaterialsFromCollection=true,FProgressCancel * Progress=nullptr,FIslandSplitSettings IslandSplitSettings=FIslandSplitSettings ())
```

AST · строки 540–565

```
553 Объявляет — int32 NumUVLayers = Collection.NumUVLayers();
554 Возвращает CutWithMesh(ConvertMeshDescriptionToCuttingDynamicMesh(CuttingMesh, NumUVLayers, Progress), CuttingMeshTransform, InternalSurfaceMaterials, Collection, TransformIndices, CollisionSampleSpacing, TransformCollection, bSetDefaultInternalMaterialsFromCollection, Progress, IslandSplitSettings )
```

<a id="sym-308956"></a>

## ConvertToMeshDescription

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 579 · prototype

```
void ConvertToMeshDescription(FMeshDescription & OutputMesh,FTransform & TransformOut,bool bCenterPivot,FGeometryCollection & Collection,const TManagedArray<FTransform> & BoneTransforms,const TArrayView<const int32> & TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308903)

Комментарий исходника

```
Convert chosen Geometry groups inside a GeometryCollection to a single Mesh Description.

@param OutputMesh				Mesh to be filled with the geometry collection geometry
@param TransformOut				Transform taking output mesh geometry to local space of geometry collection
@param bCenterPivot				Whether to center the geometry at the origin
@param Collection				The collection to be converted
@param TransformIndices			Which transform groups inside the collection to convert
@param RemapMaterialIDs			Optional function to remap (MaterialID, bIsInternal) -> NewMaterialID
```

<a id="sym-308957"></a>

## ConvertToMeshDescription

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 599 · prototype

```
void ConvertToMeshDescription(FMeshDescription & OutputMesh,FTransform & TransformOut,bool bCenterPivot,FGeometryCollection & Collection,const TManagedArray<FTransform3f> & BoneTransforms,const TArrayView<const int32> & TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs=nullptr)
```

[Разбор связанной реализации](symbols-0309.md#sym-308904)

Комментарий исходника

```
Convert chosen Geometry groups inside a GeometryCollection to a single Mesh Description.

@param OutputMesh				Mesh to be filled with the geometry collection geometry
@param TransformOut				Transform taking output mesh geometry to local space of geometry collection
@param bCenterPivot				Whether to center the geometry at the origin
@param Collection				The collection to be converted
@param TransformIndices			Which transform groups inside the collection to convert
@param RemapMaterialIDs			Optional function to remap (MaterialID, bIsInternal) -> NewMaterialID
```

<a id="sym-308958"></a>

## ConvertGeometryCollectionToDynamicMesh

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCut.h, строка 624 · prototype

```
void ConvertGeometryCollectionToDynamicMesh(UE::Geometry::FDynamicMesh3 & OutputMesh,FTransform & TransformOut,bool bCenterPivot,const FGeometryCollection & Collection,bool bWeldEdges,TArrayView<const FTransform3f> BoneTransforms,bool bUseRelativeTransforms,TArrayView<const int32> TransformIndices,TFunction<int32 (int32,bool)> RemapMaterialIDs=nullptr,bool bAllowInvisible=false,bool bSetPolygroupPerBone=true)
```

Комментарий исходника

```
Convert chosen Geometry groups inside a GeometryCollection to a single Dynamic Mesh.

@param OutputMesh				Mesh to be filled with the geometry collection geometry
@param TransformOut				Transform taking output mesh geometry to local space of geometry collection. This will be Identity unless bCenterPivot is true.
@param bCenterPivot				Whether to center the geometry at the origin
@param Collection				The collection to be converted
@param bWeldEdges				Whether to weld edges on conversion
@param BoneTransforms			Transforms for each bone in the geometry collection
@param bUseRelativeTransforms	Whether the BoneTransforms are relative to each bone's parent, or in a shared space (e.g., Collection.Transform is relative, UGeometryCollectionComponent's component space transforms are not)
@param TransformIndices			Which transform groups inside the collection to convert
@param RemapMaterialIDs			Optional function to remap (MaterialID, bIsInternal) -> NewMaterialID
@param bAllowInvisible			Allow mesh to include triangles that are not marked 'visible' (typically, pre-fracture geometry stored for potential history/LOD usage)
@param bSetPolygroupPerBone		Enable PolyGroups on the OutputMesh and set one group per geometry
```

<a id="sym-308959"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCutPlugin.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlanarCut,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-308960"></a>

## IPlanarCutPlugin::Get

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCutPlugin.h, строка 23 · function

```
IPlanarCutPlugin & IPlanarCutPlugin::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IPlanarCutPlugin >( "IPlanarCutPlugin" )
```

<a id="sym-308961"></a>

## IPlanarCutPlugin::IsAvailable

Plugins/Experimental/PlanarCutPlugin/Source/PlanarCut/Public/PlanarCutPlugin.h, строка 33 · function

```
bool IPlanarCutPlugin::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded( "IPlanarCutPlugin" )
```

<a id="sym-308962"></a>

## FPlatformCryptoModularFeature::FPlatformCryptoModularFeature

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 9 · function

```
FPlatformCryptoModularFeature::FPlatformCryptoModularFeature()
```

AST · строки 9–12

```
11 Вызывает IModularFeatures::Get().RegisterModularFeature(IEngineCrypto::GetFeatureName(), this)
```

<a id="sym-308963"></a>

## FPlatformCryptoModularFeature::~FPlatformCryptoModularFeature

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 14 · function

```
FPlatformCryptoModularFeature::~FPlatformCryptoModularFeature()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Cleanup()
```

<a id="sym-308964"></a>

## FPlatformCryptoModularFeature::Shutdown

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 19 · function

```
void FPlatformCryptoModularFeature::Shutdown()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Cleanup()
```

<a id="sym-308965"></a>

## FPlatformCryptoModularFeature::CreateRSAKey

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 25 · function

```
FRSAKeyHandle FPlatformCryptoModularFeature::CreateRSAKey(const TArrayView<const uint8> InPublicExponent,const TArrayView<const uint8> InPrivateExponent,const TArrayView<const uint8> InModulus)
```

AST · строки 25–28

```
27 Возвращает GetContext()->CreateKey_RSA(InPublicExponent, InPrivateExponent, InModulus)
```

<a id="sym-308966"></a>

## FPlatformCryptoModularFeature::DestroyRSAKey

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 30 · function

```
void FPlatformCryptoModularFeature::DestroyRSAKey(FRSAKeyHandle InKey)
```

AST · строки 30–33

```
32 Вызывает GetContext()->DestroyKey_RSA(InKey)
```

<a id="sym-308967"></a>

## FPlatformCryptoModularFeature::GetKeySize

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 35 · function

```
int32 FPlatformCryptoModularFeature::GetKeySize(FRSAKeyHandle InKey)
```

AST · строки 35–38

```
37 Возвращает GetContext()->GetKeySize_RSA(InKey)
```

<a id="sym-308968"></a>

## FPlatformCryptoModularFeature::GetMaxDataSize

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 40 · function

```
int32 FPlatformCryptoModularFeature::GetMaxDataSize(FRSAKeyHandle InKey)
```

AST · строки 40–43

```
42 Возвращает GetContext()->GetMaxDataSize_RSA(InKey)
```

<a id="sym-308969"></a>

## FPlatformCryptoModularFeature::EncryptPublic

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 45 · function

```
int32 FPlatformCryptoModularFeature::EncryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

AST · строки 45–48

```
47 Возвращает GetContext()->EncryptPublic_RSA(InSource, OutDestination, InKey)
```

<a id="sym-308970"></a>

## FPlatformCryptoModularFeature::EncryptPrivate

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 50 · function

```
int32 FPlatformCryptoModularFeature::EncryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

AST · строки 50–53

```
52 Возвращает GetContext()->EncryptPrivate_RSA(InSource, OutDestination, InKey)
```

<a id="sym-308971"></a>

## FPlatformCryptoModularFeature::DecryptPublic

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 55 · function

```
int32 FPlatformCryptoModularFeature::DecryptPublic(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

AST · строки 55–58

```
57 Возвращает GetContext()->DecryptPublic_RSA(InSource, OutDestination, InKey)
```

<a id="sym-308972"></a>

## FPlatformCryptoModularFeature::DecryptPrivate

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 60 · function

```
int32 FPlatformCryptoModularFeature::DecryptPrivate(const TArrayView<const uint8> InSource,TArray<uint8> & OutDestination,FRSAKeyHandle InKey)
```

AST · строки 60–63

```
62 Возвращает GetContext()->DecryptPrivate_RSA(InSource, OutDestination, InKey)
```

<a id="sym-308973"></a>

## FPlatformCryptoModularFeature::Cleanup

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 66 · function

```
void FPlatformCryptoModularFeature::Cleanup()
```

Передаёт управление Context.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Context.Reset()
```

<a id="sym-308974"></a>

## FPlatformCryptoModularFeature::GetContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 71 · function

```
TUniquePtr<FEncryptionContext> & FPlatformCryptoModularFeature::GetContext()
```

Границы Ctags · строки 71–79

```
73 Если (!Context.IsValid())
75   Записывает в Context значение IPlatformCrypto::Get().CreateContext()
78 Возвращает Context
```

<a id="sym-308975"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 90 · function

```
IMPLEMENT_MODULE(IPlatformCrypto,PlatformCrypto)
```

Границы Ctags · строки 90–95

```
93 Пустое тело функции.
```

<a id="sym-308976"></a>

## IPlatformCrypto::ShutdownModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 97 · function

```
void IPlatformCrypto::ShutdownModule()
```

AST · строки 97–104

```
99 Ветка препроцессора — #if !defined(REQUIRE_EXPLICIT_GMALLOC_INIT) || !REQUIRE_EXPLICIT_GMALLOC_INIT
101   Вызывает GPlatformCryptoModularFeature.Shutdown()
102   Вызывает IModularFeatures::Get().UnregisterModularFeature(IEngineCrypto::GetFeatureName(), &GPlatformCryptoModularFeature)
```

<a id="sym-308977"></a>

## IPlatformCrypto::CreateContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Private/PlatformCrypto.cpp, строка 106 · function

```
TUniquePtr<FEncryptionContext> IPlatformCrypto::CreateContext()
```

AST · строки 106–109

```
108 Возвращает MakeUnique<FEncryptionContext>()
```

<a id="sym-308978"></a>

## IPlatformCrypto::StartupModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Public/IPlatformCrypto.h, строка 19 · prototype

```
void IPlatformCrypto::StartupModule()
```

Комментарий исходника

```
Called when crytpo module is loaded
```

<a id="sym-308979"></a>

## IPlatformCrypto::ShutdownModule

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Public/IPlatformCrypto.h, строка 24 · prototype

```
void IPlatformCrypto::ShutdownModule()
```

[Разбор связанной реализации](symbols-0309.md#sym-308976)

Комментарий исходника

```
Called when crytpo module is unloaded
```

<a id="sym-308980"></a>

## IPlatformCrypto::Get

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Public/IPlatformCrypto.h, строка 32 · function

```
IPlatformCrypto & IPlatformCrypto::Get()
```

Границы Ctags · строки 32–43

```
36 Объявляет — IPlatformCrypto* ModulePtr = FModuleManager::GetModulePtr<IPlatformCrypto>("PlatformCrypto");
37 Если (ModulePtr)
39   Возвращает *ModulePtr
42 Возвращает FModuleManager::LoadModuleChecked<IPlatformCrypto>("PlatformCrypto")
```

<a id="sym-308981"></a>

## IPlatformCrypto::IsAvailable

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Public/IPlatformCrypto.h, строка 50 · function

```
bool IPlatformCrypto::IsAvailable()
```

AST · строки 50–53

```
52 Возвращает FModuleManager::Get().IsModuleLoaded( "PlatformCrypto" )
```

<a id="sym-308982"></a>

## IPlatformCrypto::CreateContext

Plugins/Experimental/PlatformCrypto/Source/PlatformCrypto/Public/IPlatformCrypto.h, строка 58 · prototype

```
TUniquePtr<FEncryptionContext> IPlatformCrypto::CreateContext()
```

[Разбор связанной реализации](symbols-0309.md#sym-308977)

Комментарий исходника

```
Creates and returns an encryption context object appropriate for the platform.
```

<a id="sym-308983"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 24 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY(LogPlatformCryptoOpenSSL)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-308984"></a>

## FSHA256HasherOpenSSL::FSHA256HasherOpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 32 · function

```
FSHA256HasherOpenSSL::FSHA256HasherOpenSSL()
```

AST · строки 32–36

```
32 Инициализирует — : Inner(MakePimpl<FSHA256HasherOpenSSL::FImplDetails>())
34 Вызывает check(Inner)
35 Вызывает Init()
```

<a id="sym-308985"></a>

## FSHA256HasherOpenSSL::Init

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 38 · function

```
EPlatformCryptoResult FSHA256HasherOpenSSL::Init()
```

AST · строки 38–53

```
40 Если (Inner->State == FImplDetails::EState::ReadyNeedsFinalize)
42   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FSHA256Hasher::Init was called while there was still a digest being computed.")
43   Возвращает EPlatformCryptoResult::Failure
45 Если (Inner->State == FImplDetails::EState::Ready)
47   Возвращает EPlatformCryptoResult::Success
50 Вызывает SHA256_Init(&Inner->Ctx)
51 Записывает в Inner->State значение FImplDetails::EState::Ready
52 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-308986"></a>

## FSHA256HasherOpenSSL::Update

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 55 · function

```
EPlatformCryptoResult FSHA256HasherOpenSSL::Update(const TArrayView<const uint8> InDataBuffer)
```

AST · строки 55–66

```
57 Если (Inner->State == FImplDetails::EState::NeedsInit)
59   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FSHA256Hasher::Update was called after the hasher was finalized without first calling Init")
60   Возвращает EPlatformCryptoResult::Failure
63 Вызывает SHA256_Update(&Inner->Ctx, InDataBuffer.GetData(), static_cast<size_t>(InDataBuffer.Num()))
64 Записывает в Inner->State значение FImplDetails::EState::ReadyNeedsFinalize
65 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-308987"></a>

## FSHA256HasherOpenSSL::Finalize

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 68 · function

```
EPlatformCryptoResult FSHA256HasherOpenSSL::Finalize(const TArrayView<uint8> OutDataBuffer)
```

AST · строки 68–84

```
70 Если (Inner->State == FImplDetails::EState::NeedsInit)
72   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FSHA256Hasher::Finalize was called after the hasher was finalized without first calling Init")
73   Возвращает EPlatformCryptoResult::Failure
75 Если (OutDataBuffer.Num() < (int32)OutputByteLength)
77   Вызывает UE_LOGF(LogPlatformCryptoOpenSSL, Warning, "FSHA256Hasher::Finalize called with a buffer that is too small")
78   Возвращает EPlatformCryptoResult::Failure
81 Вызывает SHA256_Final(reinterpret_cast<unsigned char*>(OutDataBuffer.GetData()), &Inner->Ctx)
82 Записывает в Inner->State значение FImplDetails::EState::NeedsInit
83 Возвращает EPlatformCryptoResult::Success
```

<a id="sym-308988"></a>

## FEd25519CheckContextOpenSSL::Shutdown

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 88 · function

```
void FEd25519CheckContextOpenSSL::Shutdown()
```

AST · строки 88–102

```
90 Если (EvpPkey != nullptr)
92   Вызывает EVP_PKEY_free(EvpPkey)
93   Записывает в EvpPkey значение nullptr
95 Если (EvpMdCtx != nullptr)
97   Вызывает EVP_MD_CTX_free(EvpMdCtx)
98   Записывает в EvpMdCtx значение nullptr
101 Записывает в State значение EState::NeedsInit
```

<a id="sym-308989"></a>

## FEd25519CheckContextOpenSSL::IsReady

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 104 · function

```
bool FEd25519CheckContextOpenSSL::IsReady() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Ready.

AST · строки 104–107

```
106 Возвращает State == EState::Ready
```

<a id="sym-308990"></a>

## FEd25519CheckContextOpenSSL::~FEd25519CheckContextOpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 115 · function

```
FEd25519CheckContextOpenSSL::~FEd25519CheckContextOpenSSL()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Shutdown()
```

<a id="sym-308991"></a>

## FSignerEd25519OpenSSL::FSignerEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 125 · function

```
FSignerEd25519OpenSSL::FSignerEd25519OpenSSL()
```

AST · строки 125–128

```
125 Инициализирует — : Inner(MakePimpl<FSignerEd25519OpenSSL::FImplDetails>())
127 Вызывает check(Inner)
```

<a id="sym-308992"></a>

## FSignerEd25519OpenSSL::~FSignerEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 130 · function

```
FSignerEd25519OpenSSL::~FSignerEd25519OpenSSL()
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-308993"></a>

## FSignerEd25519OpenSSL::IsReady

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 134 · function

```
bool FSignerEd25519OpenSSL::IsReady() const
```

Возвращает результат Inner->IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Inner->IsReady()
```

<a id="sym-308994"></a>

## FSignerEd25519OpenSSL::SetPrivateKey

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 139 · function

```
bool FSignerEd25519OpenSSL::SetPrivateKey(const TArrayView<const uint8> Key)
```

AST · строки 139–159

```
141 Вызывает Inner->Shutdown()
143 Записывает в Inner->State значение FImplDetails::EState::InitFailed
145 Записывает в Inner->EvpMdCtx значение EVP_MD_CTX_new()
146 Если (Inner->EvpMdCtx)
148   Записывает в Inner->EvpPkey значение EVP_PKEY_new_raw_private_key(EVP_PKEY_ED25519, NULL, Key.GetData(), Key.Num())
149   Если (Inner->EvpPkey)
151     Если (EVP_DigestSignInit(Inner->EvpMdCtx, NULL, NULL, NULL, Inner->EvpPkey) == 1)
153       Записывает в Inner->State значение FImplDetails::EState::Ready
158 Возвращает Inner->IsReady()
```

<a id="sym-308995"></a>

## FSignerEd25519OpenSSL::Sign

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 161 · function

```
bool FSignerEd25519OpenSSL::Sign(const TArrayView<const uint8> Message,const TArrayView<uint8> Signature)
```

AST · строки 161–177

```
163 Если (!Inner->IsReady() || Signature.Num() != OutputSignatureLength)
165   Возвращает false
168 Объявляет — size_t SignatureLength = OutputSignatureLength;
170 Объявляет — bool Succeeded = EVP_DigestSign(Inner->EvpMdCtx, Signature.GetData(), &SignatureLength, Message.GetData(), Message.Num()) == 1;
171 Если (!Succeeded)
173   Записывает в Inner->State значение FImplDetails::EState::InitFailed
176 Возвращает Succeeded
```

<a id="sym-308996"></a>

## FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 183 · function

```
FVerifierEd25519OpenSSL::FVerifierEd25519OpenSSL()
```

AST · строки 183–186

```
183 Инициализирует — : Inner(MakePimpl<FVerifierEd25519OpenSSL::FImplDetails>())
185 Вызывает check(Inner)
```

<a id="sym-308997"></a>

## FVerifierEd25519OpenSSL::~FVerifierEd25519OpenSSL

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 188 · function

```
FVerifierEd25519OpenSSL::~FVerifierEd25519OpenSSL()
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-308998"></a>

## FVerifierEd25519OpenSSL::IsReady

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 192 · function

```
bool FVerifierEd25519OpenSSL::IsReady() const
```

Возвращает результат Inner->IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает Inner->IsReady()
```

<a id="sym-308999"></a>

## FVerifierEd25519OpenSSL::SetPublicKey

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 197 · function

```
bool FVerifierEd25519OpenSSL::SetPublicKey(const TArrayView<const uint8> Key)
```

AST · строки 197–217

```
199 Вызывает Inner->Shutdown()
201 Записывает в Inner->State значение FImplDetails::EState::InitFailed
203 Записывает в Inner->EvpMdCtx значение EVP_MD_CTX_new()
204 Если (Inner->EvpMdCtx)
206   Записывает в Inner->EvpPkey значение EVP_PKEY_new_raw_public_key(EVP_PKEY_ED25519, NULL, Key.GetData(), Key.Num())
207   Если (Inner->EvpPkey)
209     Если (EVP_DigestVerifyInit(Inner->EvpMdCtx, NULL, NULL, NULL, Inner->EvpPkey) == 1)
211       Записывает в Inner->State значение FImplDetails::EState::Ready
216 Возвращает Inner->IsReady()
```

<a id="sym-309000"></a>

## FVerifierEd25519OpenSSL::Verify

Plugins/Experimental/PlatformCrypto/Source/PlatformCryptoContext/Private/EncryptionContextOpenSSL.cpp, строка 219 · function

```
bool FVerifierEd25519OpenSSL::Verify(const TArrayView<const uint8> Message,const TArrayView<const uint8> Signature)
```

AST · строки 219–227

```
221 Если (!Inner->IsReady())
223   Возвращает false
226 Возвращает EVP_DigestVerify(Inner->EvpMdCtx, Signature.GetData(), Signature.Num(), Message.GetData(), Message.Num()) == 1
```

