# Записи 345001–346000

[По модулям](README.md) · [Предыдущий том](symbols-0345.md) · [Следующий том](symbols-0347.md)

<a id="sym-345001"></a>

## UE::UAF::FTraitStackBinding::HasInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 122 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::HasInterfaceImpl(FTraitInterfaceUID InterfaceUID) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343866)

<a id="sym-345002"></a>

## UE::UAF::FTraitStackBinding::HasInterfaceSuperImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 123 · prototype

```
UE_API bool UE::UAF::FTraitStackBinding::HasInterfaceSuperImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343867)

<a id="sym-345003"></a>

## UE::UAF::FTraitStackBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 152 · function

```
bool UE::UAF::FTraitStackBinding::GetInterface(TTraitBinding<TraitInterface> & OutBinding) const
```

AST · строки 152–158

```
154 Операция — static_assert(std::is_base_of<ITraitInterface, TraitInterface>::value, "TraitInterface type must derive from ITraitInterface");
156 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = TraitInterface::InterfaceUID;
157 Возвращает GetInterfaceImpl(InterfaceUID, OutBinding)
```

<a id="sym-345004"></a>

## UE::UAF::FTraitStackBinding::GetInterfaceSuper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 161 · function

```
bool UE::UAF::FTraitStackBinding::GetInterfaceSuper(const FTraitBinding & Binding,TTraitBinding<TraitInterface> & OutSuperBinding) const
```

AST · строки 161–167

```
163 Операция — static_assert(std::is_base_of<ITraitInterface, TraitInterface>::value, "TraitInterface type must derive from ITraitInterface");
165 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = TraitInterface::InterfaceUID;
166 Возвращает GetInterfaceSuperImpl(InterfaceUID, Binding, OutSuperBinding)
```

<a id="sym-345005"></a>

## UE::UAF::FTraitStackBinding::HasInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 170 · function

```
bool UE::UAF::FTraitStackBinding::HasInterface() const
```

AST · строки 170–176

```
172 Операция — static_assert(std::is_base_of<ITraitInterface, TraitInterface>::value, "TraitInterface type must derive from ITraitInterface");
174 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = TraitInterface::InterfaceUID;
175 Возвращает HasInterfaceImpl(InterfaceUID)
```

<a id="sym-345006"></a>

## UE::UAF::FTraitStackBinding::HasInterfaceSuper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitStackBinding.h, строка 179 · function

```
bool UE::UAF::FTraitStackBinding::HasInterfaceSuper(const FTraitBinding & Binding) const
```

AST · строки 179–185

```
181 Операция — static_assert(std::is_base_of<ITraitInterface, TraitInterface>::value, "TraitInterface type must derive from ITraitInterface");
183 Объявляет — constexpr FTraitInterfaceUID InterfaceUID = TraitInterface::InterfaceUID;
184 Возвращает HasInterfaceSuperImpl(InterfaceUID, Binding)
```

<a id="sym-345007"></a>

## UE::UAF::FTraitTemplate::GetUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 31 · function

```
FTraitUID UE::UAF::FTraitTemplate::GetUID() const
```

Возвращает результат FTraitUID с аргументами UID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FTraitUID(UID)
```

<a id="sym-345008"></a>

## UE::UAF::FTraitTemplate::GetRegistryHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 34 · function

```
FTraitRegistryHandle UE::UAF::FTraitTemplate::GetRegistryHandle() const
```

AST · строки 34–34

```
34 Возвращает RegistryHandle
```

<a id="sym-345009"></a>

## UE::UAF::FTraitTemplate::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 38 · function

```
bool UE::UAF::FTraitTemplate::IsValid() const
```

Возвращает результат RegistryHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает RegistryHandle.IsValid()
```

<a id="sym-345010"></a>

## UE::UAF::FTraitTemplate::GetMode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 41 · function

```
ETraitMode UE::UAF::FTraitTemplate::GetMode() const
```

AST · строки 41–41

```
41 Возвращает static_cast<ETraitMode>(Mode)
```

<a id="sym-345011"></a>

## UE::UAF::FTraitTemplate::IsGCAware

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 44 · function

```
bool UE::UAF::FTraitTemplate::IsGCAware() const
```

AST · строки 44–44

```
44 Возвращает bGCAware
```

<a id="sym-345012"></a>

## UE::UAF::FTraitTemplate::GetNumStackTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 47 · function

```
uint32 UE::UAF::FTraitTemplate::GetNumStackTraits() const
```

AST · строки 47–51

```
49 Вызывает check(GetMode() == ETraitMode::Base)
50 Возвращает TraitIndexOrNumTraits
```

<a id="sym-345013"></a>

## UE::UAF::FTraitTemplate::GetTraitIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 54 · function

```
uint32 UE::UAF::FTraitTemplate::GetTraitIndex() const
```

AST · строки 54–57

```
56 Возвращает GetMode() == ETraitMode::Base ? 0 : TraitIndexOrNumTraits
```

<a id="sym-345014"></a>

## UE::UAF::FTraitTemplate::GetNumLatentPropreties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 60 · function

```
uint32 UE::UAF::FTraitTemplate::GetNumLatentPropreties() const
```

AST · строки 60–60

```
60 Возвращает NumLatentProperties
```

<a id="sym-345015"></a>

## UE::UAF::FTraitTemplate::GetNumSubStackLatentPropreties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 64 · function

```
uint32 UE::UAF::FTraitTemplate::GetNumSubStackLatentPropreties() const
```

AST · строки 64–68

```
66 Вызывает check(GetMode() == ETraitMode::Base)
67 Возвращает NumSubStackLatentProperties
```

<a id="sym-345016"></a>

## UE::UAF::FTraitTemplate::GetNodeSharedOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 71 · function

```
uint32 UE::UAF::FTraitTemplate::GetNodeSharedOffset() const
```

AST · строки 71–71

```
71 Возвращает NodeSharedOffset
```

<a id="sym-345017"></a>

## UE::UAF::FTraitTemplate::GetNodeSharedLatentPropertyHandlesOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 77 · function

```
uint32 UE::UAF::FTraitTemplate::GetNodeSharedLatentPropertyHandlesOffset() const
```

AST · строки 77–77

```
77 Возвращает NodeSharedLatentPropertyHandlesOffset
```

<a id="sym-345018"></a>

## UE::UAF::FTraitTemplate::GetNodeInstanceOffset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 80 · function

```
uint32 UE::UAF::FTraitTemplate::GetNodeInstanceOffset() const
```

AST · строки 80–80

```
80 Возвращает NodeInstanceOffset
```

<a id="sym-345019"></a>

## UE::UAF::FTraitTemplate::HasLatentProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 83 · function

```
bool UE::UAF::FTraitTemplate::HasLatentProperties() const
```

Результат определяет оператор != для левого операнда NumLatentProperties и правого операнда 0.

AST · строки 83–83

```
83 Возвращает NumLatentProperties != 0
```

<a id="sym-345020"></a>

## UE::UAF::FTraitTemplate::GetTraitDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 86 · function

```
FAnimNextTraitSharedData * UE::UAF::FTraitTemplate::GetTraitDescription(FNodeDescription & NodeDescription) const
```

AST · строки 86–89

```
88 Возвращает reinterpret_cast<FAnimNextTraitSharedData*>(reinterpret_cast<uint8*>(&NodeDescription) + GetNodeSharedOffset())
```

<a id="sym-345021"></a>

## UE::UAF::FTraitTemplate::GetTraitDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 92 · function

```
const FAnimNextTraitSharedData * UE::UAF::FTraitTemplate::GetTraitDescription(const FNodeDescription & NodeDescription) const
```

AST · строки 92–95

```
94 Возвращает reinterpret_cast<const FAnimNextTraitSharedData*>(reinterpret_cast<const uint8*>(&NodeDescription) + GetNodeSharedOffset())
```

<a id="sym-345022"></a>

## UE::UAF::FTraitTemplate::GetTraitLatentPropertiesHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 98 · function

```
FLatentPropertiesHeader & UE::UAF::FTraitTemplate::GetTraitLatentPropertiesHeader(FNodeDescription & NodeDescription) const
```

Границы Ctags · строки 98–102

```
100 Вызывает check(GetMode() == ETraitMode::Base)
101 Возвращает *reinterpret_cast<FLatentPropertiesHeader*>(reinterpret_cast<uint8*>(&NodeDescription) + GetNodeSharedLatentPropertyHandlesOffset() - sizeof(FLatentPropertiesHeader))
```

<a id="sym-345023"></a>

## UE::UAF::FTraitTemplate::GetTraitLatentPropertiesHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 105 · function

```
const FLatentPropertiesHeader & UE::UAF::FTraitTemplate::GetTraitLatentPropertiesHeader(const FNodeDescription & NodeDescription) const
```

Границы Ctags · строки 105–109

```
107 Вызывает check(GetMode() == ETraitMode::Base)
108 Возвращает *reinterpret_cast<const FLatentPropertiesHeader*>(reinterpret_cast<const uint8*>(&NodeDescription) + GetNodeSharedLatentPropertyHandlesOffset() - sizeof(FLatentPropertiesHeader))
```

<a id="sym-345024"></a>

## UE::UAF::FTraitTemplate::GetTraitLatentPropertyHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 114 · function

```
FLatentPropertyHandle * UE::UAF::FTraitTemplate::GetTraitLatentPropertyHandles(FNodeDescription & NodeDescription) const
```

AST · строки 114–117

```
116 Возвращает reinterpret_cast<FLatentPropertyHandle*>(reinterpret_cast<uint8*>(&NodeDescription) + GetNodeSharedLatentPropertyHandlesOffset())
```

<a id="sym-345025"></a>

## UE::UAF::FTraitTemplate::GetTraitLatentPropertyHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 122 · function

```
const FLatentPropertyHandle * UE::UAF::FTraitTemplate::GetTraitLatentPropertyHandles(const FNodeDescription & NodeDescription) const
```

AST · строки 122–125

```
124 Возвращает reinterpret_cast<const FLatentPropertyHandle*>(reinterpret_cast<const uint8*>(&NodeDescription) + GetNodeSharedLatentPropertyHandlesOffset())
```

<a id="sym-345026"></a>

## UE::UAF::FTraitTemplate::GetTraitInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 128 · function

```
FTraitInstanceData * UE::UAF::FTraitTemplate::GetTraitInstance(FNodeInstance & NodeInstance) const
```

AST · строки 128–131

```
130 Возвращает reinterpret_cast<FTraitInstanceData*>(reinterpret_cast<uint8*>(&NodeInstance) + GetNodeInstanceOffset())
```

<a id="sym-345027"></a>

## UE::UAF::FTraitTemplate::GetTraitInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 134 · function

```
const FTraitInstanceData * UE::UAF::FTraitTemplate::GetTraitInstance(const FNodeInstance & NodeInstance) const
```

AST · строки 134–137

```
136 Возвращает reinterpret_cast<const FTraitInstanceData*>(reinterpret_cast<const uint8*>(&NodeInstance) + GetNodeInstanceOffset())
```

<a id="sym-345028"></a>

## UE::UAF::FTraitTemplate::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 140 · prototype

```
void UE::UAF::FTraitTemplate::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343869)

Комментарий исходника

```
Serializes this trait template instance
```

<a id="sym-345029"></a>

## UE::UAF::FTraitTemplate::FTraitTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitTemplate.h, строка 146 · function

```
UE::UAF::FTraitTemplate::FTraitTemplate(FTraitUID InUID,FTraitRegistryHandle InRegistryHandle,ETraitMode InMode,bool bInGCAware,uint32 InTraitIndexOrNumTraits)
```

AST · строки 146–161

```
147 Инициализирует — : UID(InUID.GetUID()) , RegistryHandle(InRegistryHandle) , Mode(static_cast<uint8>(InMode)) , bGCAware(bInGCAware) , Padding0(0) , TraitIndexOrNumTraits(InTraitIndexOrNumTraits) , NumLatentProperties(0) , NumSubStackLatentProperties(0) // For shared and instance data, 0 is an invalid offset since the data follows their respective header (FNodeDescription or FNodeInstance) , NodeSharedOffset(0) , NodeSharedLatentPropertyHandlesOffset(0) , NodeInstanceOffset(0) , Padding1(0)
160 Пустое тело функции.
```

<a id="sym-345030"></a>

## UE::UAF::FTraitUID::FTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 23 · function

```
UE::UAF::FTraitUID::FTraitUID()
```

AST · строки 23–29

```
24 Инициализирует — : UID(INVALID_UID) #if !UE_BUILD_SHIPPING , TraitName(TEXT("<Invalid trait UID>"))
28 Пустое тело функции.
```

<a id="sym-345031"></a>

## UE::UAF::FTraitUID::FTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 32 · function

```
UE::UAF::FTraitUID::FTraitUID(FTraitUIDRaw InUID)
```

AST · строки 32–38

```
33 Инициализирует — : UID(InUID) #if !UE_BUILD_SHIPPING , TraitName(TEXT("<Unknown Trait Name>"))
37 Пустое тело функции.
```

<a id="sym-345032"></a>

## UE::UAF::FTraitUID::MakeUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 42 · function

```
UE_CONSTEVAL FTraitUID UE::UAF::FTraitUID::MakeUID(const CharType (& InTraitName)[Len])
```

AST · строки 42–45

```
44 Возвращает FTraitUID(UE::HashStringFNV1a<FTraitUIDRaw>(MakeStringView(InTraitName, Len - 1)), InTraitName)
```

<a id="sym-345033"></a>

## UE::UAF::FTraitUID::GetTraitName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 49 · function

```
const TCHAR * UE::UAF::FTraitUID::GetTraitName() const
```

AST · строки 49–49

```
49 Возвращает TraitName
```

<a id="sym-345034"></a>

## UE::UAF::FTraitUID::GetUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 53 · function

```
FTraitUIDRaw UE::UAF::FTraitUID::GetUID() const
```

AST · строки 53–53

```
53 Возвращает UID
```

<a id="sym-345035"></a>

## UE::UAF::FTraitUID::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 56 · function

```
bool UE::UAF::FTraitUID::IsValid() const
```

Результат определяет оператор != для левого операнда UID и правого операнда INVALID_UID.

AST · строки 56–56

```
56 Возвращает UID != INVALID_UID
```

<a id="sym-345036"></a>

## UE::UAF::FTraitUID::FTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 62 · function

```
UE::UAF::FTraitUID::FTraitUID(FTraitUIDRaw InUID,const TCHAR * InTraitName)
```

AST · строки 62–68

```
63 Инициализирует — : UID(InUID) #if !UE_BUILD_SHIPPING , TraitName(InTraitName)
67 Пустое тело функции.
```

<a id="sym-345037"></a>

## UE::UAF::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 78 · function

```
bool UE::UAF::operator ==(FTraitUID LHS,FTraitUID RHS)
```

AST · строки 78–78

```
78 Возвращает LHS.GetUID() == RHS.GetUID()
```

<a id="sym-345038"></a>

## UE::UAF::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 79 · function

```
bool UE::UAF::operator !=(FTraitUID LHS,FTraitUID RHS)
```

AST · строки 79–79

```
79 Возвращает LHS.GetUID() != RHS.GetUID()
```

<a id="sym-345039"></a>

## UE::UAF::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 80 · function

```
bool UE::UAF::operator ==(FTraitUID LHS,FTraitUIDRaw RHS)
```

AST · строки 80–80

```
80 Возвращает LHS.GetUID() == RHS
```

<a id="sym-345040"></a>

## UE::UAF::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 81 · function

```
bool UE::UAF::operator !=(FTraitUID LHS,FTraitUIDRaw RHS)
```

AST · строки 81–81

```
81 Возвращает LHS.GetUID() != RHS
```

<a id="sym-345041"></a>

## UE::UAF::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 82 · function

```
bool UE::UAF::operator ==(FTraitUIDRaw LHS,FTraitUID RHS)
```

AST · строки 82–82

```
82 Возвращает LHS == RHS.GetUID()
```

<a id="sym-345042"></a>

## UE::UAF::operator !=

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitCore/TraitUID.h, строка 83 · function

```
bool UE::UAF::operator !=(FTraitUIDRaw LHS,FTraitUID RHS)
```

AST · строки 83–83

```
83 Возвращает LHS != RHS.GetUID()
```

<a id="sym-345043"></a>

## UE::UAF::IAlphaInputArgs::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 67 · prototype

```
UE::UAF::IAlphaInputArgs::DECLARE_ANIM_TRAIT_INTERFACE(IAlphaInputArgs)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345044"></a>

## UE::UAF::IAlphaInputArgs::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 78 · prototype

```
UE_API EAnimAlphaInputType UE::UAF::IAlphaInputArgs::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343891)

Комментарий исходника

```
Returns current alpha input type
```

<a id="sym-345045"></a>

## UE::UAF::IAlphaInputArgs::GetAlphaCurveName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 83 · prototype

```
UE_API FName UE::UAF::IAlphaInputArgs::GetAlphaCurveName(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343892)

Комментарий исходника

```
Returns current alpha curve name, if any
```

<a id="sym-345046"></a>

## UE::UAF::IAlphaInputArgs::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 90 · prototype

```
UE_API float UE::UAF::IAlphaInputArgs::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343893)

Комментарий исходника

```
Returns alpha value for current input. For curve types this will be 1.0, so curves should use trait args to resolve alpha in a task.

@param DeltaTime - Time since last API call using DeltaTime (Ex: Time since last 'ComputeAlphaValue' call).
```

<a id="sym-345047"></a>

## UE::UAF::IAlphaInputArgs::GetInputScaleBiasClampCallback

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 96 · prototype

```
UE_API TFunction<float (float)> UE::UAF::IAlphaInputArgs::GetInputScaleBiasClampCallback(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343894)

Комментарий исходника

```
Returns callback to clamp alpha values, typically used for curve sampling
Note: Callback may perform a deferred write to alpha input instance data.
```

<a id="sym-345048"></a>

## UE::UAF::IAlphaInputArgs::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 99 · prototype

```
UE_API const FText & UE::UAF::IAlphaInputArgs::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343896)

<a id="sym-345049"></a>

## UE::UAF::IAlphaInputArgs::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 100 · prototype

```
UE_API const FText & UE::UAF::IAlphaInputArgs::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343897)

<a id="sym-345050"></a>

## UE::UAF::TTraitBinding::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 111 · function

```
FAlphaInputTraitArgs UE::UAF::TTraitBinding::Get(const FExecutionContext & Context) const
```

AST · строки 111–114

```
113 Возвращает GetInterface()->Get(Context, *this)
```

<a id="sym-345051"></a>

## UE::UAF::TTraitBinding::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 117 · function

```
EAnimAlphaInputType UE::UAF::TTraitBinding::GetAlphaInputType(const FExecutionContext & Context) const
```

AST · строки 117–120

```
119 Возвращает GetInterface()->GetAlphaInputType(Context, *this)
```

<a id="sym-345052"></a>

## UE::UAF::TTraitBinding::GetAlphaCurveName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 123 · function

```
FName UE::UAF::TTraitBinding::GetAlphaCurveName(const FExecutionContext & Context) const
```

AST · строки 123–126

```
125 Возвращает GetInterface()->GetAlphaCurveName(Context, *this)
```

<a id="sym-345053"></a>

## UE::UAF::TTraitBinding::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 129 · function

```
float UE::UAF::TTraitBinding::GetCurrentAlphaValue(const FExecutionContext & Context) const
```

AST · строки 129–132

```
131 Возвращает GetInterface()->GetCurrentAlphaValue(Context, *this)
```

<a id="sym-345054"></a>

## UE::UAF::TTraitBinding::GetInputScaleBiasClampCallback

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 135 · function

```
TFunction<float (float)> UE::UAF::TTraitBinding::GetInputScaleBiasClampCallback(const FExecutionContext & Context) const
```

AST · строки 135–138

```
137 Возвращает GetInterface()->GetInputScaleBiasClampCallback(Context, *this)
```

<a id="sym-345055"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/Args/IAlphaInputArgs.h, строка 141 · function

```
const IAlphaInputArgs * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 141–141

```
141 Возвращает GetInterfaceTyped<IAlphaInputArgs>()
```

<a id="sym-345056"></a>

## UE::UAF::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IAttributeProvider.h, строка 19 · prototype

```
UE::UAF::DECLARE_DELEGATE_RetVal_ThreeParams(FTransform,FOnExtractRootMotionAttribute,float,float,bool)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FTransform,FOnExtractRootMotionAttribute,float,float,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-345057"></a>

## UE::UAF::IAttributeProvider::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IAttributeProvider.h, строка 28 · prototype

```
UE::UAF::IAttributeProvider::DECLARE_ANIM_TRAIT_INTERFACE(IAttributeProvider)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345058"></a>

## UE::UAF::IAttributeProvider::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IAttributeProvider.h, строка 34 · prototype

```
UE_API const FText & UE::UAF::IAttributeProvider::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345059"></a>

## UE::UAF::IAttributeProvider::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IAttributeProvider.h, строка 35 · prototype

```
UE_API const FText & UE::UAF::IAttributeProvider::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343899)

<a id="sym-345060"></a>

## UE::UAF::TTraitBinding::GetOnExtractRootMotionAttribute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IAttributeProvider.h, строка 46 · function

```
FOnExtractRootMotionAttribute UE::UAF::TTraitBinding::GetOnExtractRootMotionAttribute(FExecutionContext & Context) const
```

AST · строки 46–49

```
48 Возвращает GetInterface()->GetOnExtractRootMotionAttribute(Context, *this)
```

<a id="sym-345061"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IAttributeProvider.h, строка 52 · function

```
const IAttributeProvider * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 52–52

```
52 Возвращает GetInterfaceTyped<IAttributeProvider>()
```

<a id="sym-345062"></a>

## UE::UAF::IBlendStack::PushGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 84 · prototype

```
UE_API int32 UE::UAF::IBlendStack::PushGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequest && GraphRequest) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343903)

Комментарий исходника

```
Pushes a new subgraph along with blend settings defined in GraphRequest. Outputs the in-place created subgraph OutGraphInstance.
@return the child index of the new graph, or INDEX_NONE if we could not push a graph
```

<a id="sym-345063"></a>

## UE::UAF::IBlendStack::GetActiveGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 88 · prototype

```
UE_API int32 UE::UAF::IBlendStack::GetActiveGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequestPtr & OutGraphRequest) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343904)

Комментарий исходника

```
Gets the graph request info from the most recent PushGraph
@return the child index of the active graph, or INDEX_NONE if no active graph was found
```

<a id="sym-345064"></a>

## UE::UAF::IBlendStack::GetGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 91 · prototype

```
UE_API IBlendStack::FGraphRequestPtr UE::UAF::IBlendStack::GetGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343905)

Комментарий исходника

```
Gets the graph request for the specified child index
```

<a id="sym-345065"></a>

## UE::UAF::IBlendStack::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 95 · prototype

```
FAnimNextGraphInstance * UE::UAF::IBlendStack::GetGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343906)

Комментарий исходника

```
Gets the graph instance for the specified child index.
Instance's lifetime may not persist after this call, so do not store the returned ptr
```

<a id="sym-345066"></a>

## UE::UAF::IBlendStack::GetActiveGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 100 · prototype

```
int32 UE::UAF::IBlendStack::GetActiveGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,FAnimNextGraphInstance * & OutGraphInstance) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343907)

Комментарий исходника

```
Gets the graph instance from the most recent PushGraph
Note that if a child graph instance was passed, the instance returned will be the same as that of the hosting trait stack
@return the child index of the active graph instance, or INDEX_NONE if no active graph instance was found
```

<a id="sym-345067"></a>

## UE::UAF::IBlendStack::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 103 · prototype

```
UE_API const FText & UE::UAF::IBlendStack::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345068"></a>

## UE::UAF::IBlendStack::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 104 · prototype

```
UE_API const FText & UE::UAF::IBlendStack::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343902)

<a id="sym-345069"></a>

## UE::UAF::TTraitBinding::PushGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 115 · function

```
int32 UE::UAF::TTraitBinding::PushGraph(FExecutionContext & Context,IBlendStack::FGraphRequest && GraphRequest) const
```

AST · строки 115–118

```
117 Возвращает GetInterface()->PushGraph(Context, *this, MoveTemp(GraphRequest))
```

<a id="sym-345070"></a>

## UE::UAF::TTraitBinding::GetActiveGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 121 · function

```
int32 UE::UAF::TTraitBinding::GetActiveGraph(FExecutionContext & Context,IBlendStack::FGraphRequestPtr & OutGraphRequest) const
```

AST · строки 121–125

```
123 Записывает в OutGraphRequest значение nullptr
124 Возвращает GetInterface()->GetActiveGraph(Context, *this, OutGraphRequest)
```

<a id="sym-345071"></a>

## UE::UAF::TTraitBinding::GetGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 128 · function

```
IBlendStack::FGraphRequestPtr UE::UAF::TTraitBinding::GetGraph(FExecutionContext & Context,int32 InChildIndex) const
```

AST · строки 128–131

```
130 Возвращает GetInterface()->GetGraph(Context, *this, InChildIndex)
```

<a id="sym-345072"></a>

## UE::UAF::TTraitBinding::GetActiveGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 134 · function

```
int32 UE::UAF::TTraitBinding::GetActiveGraphInstance(FExecutionContext & Context,FAnimNextGraphInstance * & OutGraphInstance) const
```

AST · строки 134–137

```
136 Возвращает GetInterface()->GetActiveGraphInstance(Context, *this, OutGraphInstance)
```

<a id="sym-345073"></a>

## UE::UAF::TTraitBinding::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 140 · function

```
FAnimNextGraphInstance * UE::UAF::TTraitBinding::GetGraphInstance(FExecutionContext & Context,int32 InChildIndex) const
```

AST · строки 140–143

```
142 Возвращает GetInterface()->GetGraphInstance(Context, *this, InChildIndex)
```

<a id="sym-345074"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IBlendStack.h, строка 146 · function

```
const IBlendStack * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 146–146

```
146 Возвращает GetInterfaceTyped<IBlendStack>()
```

<a id="sym-345075"></a>

## UE::UAF::IContinuousBlend::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IContinuousBlend.h, строка 24 · prototype

```
UE::UAF::IContinuousBlend::DECLARE_ANIM_TRAIT_INTERFACE(IContinuousBlend)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345076"></a>

## UE::UAF::IContinuousBlend::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IContinuousBlend.h, строка 32 · prototype

```
UE_API const FText & UE::UAF::IContinuousBlend::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345077"></a>

## UE::UAF::IContinuousBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IContinuousBlend.h, строка 33 · prototype

```
UE_API const FText & UE::UAF::IContinuousBlend::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343909)

<a id="sym-345078"></a>

## UE::UAF::TTraitBinding::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IContinuousBlend.h, строка 44 · function

```
float UE::UAF::TTraitBinding::GetBlendWeight(const FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 44–47

```
46 Возвращает GetInterface()->GetBlendWeight(Context, *this, ChildIndex)
```

<a id="sym-345079"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IContinuousBlend.h, строка 50 · function

```
const IContinuousBlend * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 50–50

```
50 Возвращает GetInterfaceTyped<IContinuousBlend>()
```

<a id="sym-345080"></a>

## UE::UAF::IDiscreteBlend::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 24 · prototype

```
UE::UAF::IDiscreteBlend::DECLARE_ANIM_TRAIT_INTERFACE(IDiscreteBlend)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345081"></a>

## UE::UAF::IDiscreteBlend::GetBlendState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 34 · prototype

```
UE_API const FAlphaBlend * UE::UAF::IDiscreteBlend::GetBlendState(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343914)

Комментарий исходника

```
Returns the blend alpha for the specified child
Returns nullptr if the child index is invalid
Allows additive traits to query the internal state of the base trait
```

<a id="sym-345082"></a>

## UE::UAF::IDiscreteBlend::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 38 · prototype

```
UE_API int32 UE::UAF::IDiscreteBlend::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343915)

Комментарий исходника

```
Returns the blend destination child index (aka the active child index)
Returns INDEX_NONE if no child is active
```

<a id="sym-345083"></a>

## UE::UAF::IDiscreteBlend::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 45 · prototype

```
UE_API void UE::UAF::IDiscreteBlend::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343916)

Комментарий исходника

```
Called when a blend transition between children occurs
OldChildIndex can be INDEX_NONE if there was no previously active child
NewChildIndex can be larger than the current number of known children to support a dynamic number of children at runtime
When this occurs, the number of children increments by one
The number of children never shrinks
```

<a id="sym-345084"></a>

## UE::UAF::IDiscreteBlend::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 48 · prototype

```
UE_API void UE::UAF::IDiscreteBlend::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343917)

Комментарий исходника

```
Called when the blend for specified child is initiated
```

<a id="sym-345085"></a>

## UE::UAF::IDiscreteBlend::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 51 · prototype

```
UE_API void UE::UAF::IDiscreteBlend::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343918)

Комментарий исходника

```
Called when the blend for specified child terminates
```

<a id="sym-345086"></a>

## UE::UAF::IDiscreteBlend::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 54 · prototype

```
UE_API const FText & UE::UAF::IDiscreteBlend::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345087"></a>

## UE::UAF::IDiscreteBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 55 · prototype

```
UE_API const FText & UE::UAF::IDiscreteBlend::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343912)

<a id="sym-345088"></a>

## UE::UAF::TTraitBinding::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 66 · function

```
float UE::UAF::TTraitBinding::GetBlendWeight(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 66–69

```
68 Возвращает GetInterface()->GetBlendWeight(Context, *this, ChildIndex)
```

<a id="sym-345089"></a>

## UE::UAF::TTraitBinding::GetBlendState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 72 · function

```
const FAlphaBlend * UE::UAF::TTraitBinding::GetBlendState(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 72–75

```
74 Возвращает GetInterface()->GetBlendState(Context, *this, ChildIndex)
```

<a id="sym-345090"></a>

## UE::UAF::TTraitBinding::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 78 · function

```
int32 UE::UAF::TTraitBinding::GetBlendDestinationChildIndex(FExecutionContext & Context) const
```

AST · строки 78–81

```
80 Возвращает GetInterface()->GetBlendDestinationChildIndex(Context, *this)
```

<a id="sym-345091"></a>

## UE::UAF::TTraitBinding::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 84 · function

```
void UE::UAF::TTraitBinding::OnBlendTransition(FExecutionContext & Context,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 84–87

```
86 Вызывает GetInterface()->OnBlendTransition(Context, *this, OldChildIndex, NewChildIndex)
```

<a id="sym-345092"></a>

## UE::UAF::TTraitBinding::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 90 · function

```
void UE::UAF::TTraitBinding::OnBlendInitiated(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 90–93

```
92 Вызывает GetInterface()->OnBlendInitiated(Context, *this, ChildIndex)
```

<a id="sym-345093"></a>

## UE::UAF::TTraitBinding::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 96 · function

```
void UE::UAF::TTraitBinding::OnBlendTerminated(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 96–99

```
98 Вызывает GetInterface()->OnBlendTerminated(Context, *this, ChildIndex)
```

<a id="sym-345094"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IDiscreteBlend.h, строка 102 · function

```
const IDiscreteBlend * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 102–102

```
102 Возвращает GetInterfaceTyped<IDiscreteBlend>()
```

<a id="sym-345095"></a>

## UE::UAF::FEvaluateGraphContext::FEvaluateGraphContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 31 · prototype

```
UE::UAF::FEvaluateGraphContext::FEvaluateGraphContext()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-345096"></a>

## UE::UAF::FEvaluateGraphContext::FEvaluateGraphContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 32 · function

```
UE::UAF::FEvaluateGraphContext::FEvaluateGraphContext(FAnimNextGraphInstance & InGraphInstance,const FReferencePose & InRefPose,int32 InGraphLODLevel)
```

AST · строки 32–37

```
33 Инициализирует — : GraphInstance(InGraphInstance) , RefPose(InRefPose) , GraphLODLevel(InGraphLODLevel)
36 Пустое тело функции.
```

<a id="sym-345097"></a>

## UE::UAF::FEvaluateGraphContext::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 39 · function

```
FAnimNextGraphInstance & UE::UAF::FEvaluateGraphContext::GetGraphInstance() const
```

Границы Ctags · строки 39–39

```
39 Возвращает GraphInstance
```

<a id="sym-345098"></a>

## UE::UAF::FEvaluateGraphContext::GetRefPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 40 · function

```
const FReferencePose & UE::UAF::FEvaluateGraphContext::GetRefPose() const
```

Границы Ctags · строки 40–40

```
40 Возвращает RefPose
```

<a id="sym-345099"></a>

## UE::UAF::FEvaluateGraphContext::GetGraphLODLevel

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 41 · function

```
int32 UE::UAF::FEvaluateGraphContext::GetGraphLODLevel() const
```

AST · строки 41–41

```
41 Возвращает GraphLODLevel
```

<a id="sym-345100"></a>

## UE::UAF::FEvaluateGraphContext::GetSkeletonSetBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 44 · function

```
UAbstractSkeletonSetBinding * UE::UAF::FEvaluateGraphContext::GetSkeletonSetBinding() const
```

AST · строки 44–44

```
44 Возвращает SkeletonSetBinding
```

<a id="sym-345101"></a>

## UE::UAF::FEvaluateGraphContext::GetSkeletonSetName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 45 · function

```
FName UE::UAF::FEvaluateGraphContext::GetSkeletonSetName() const
```

AST · строки 45–45

```
45 Возвращает SkeletonSetName
```

<a id="sym-345102"></a>

## UE::UAF::FEvaluateGraphContext::GetSkeletalMesh

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 46 · function

```
USkeletalMesh * UE::UAF::FEvaluateGraphContext::GetSkeletalMesh() const
```

AST · строки 46–46

```
46 Возвращает SkeletalMesh
```

<a id="sym-345103"></a>

## UE::UAF::FEvaluateGraphContext::GetBindingObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 49 · prototype

```
UE_API TWeakObjectPtr<const USkeletalMeshComponent> UE::UAF::FEvaluateGraphContext::GetBindingObject() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343924)

<a id="sym-345104"></a>

## UE::UAF::FEvaluateGraphContext::SetSkeletonSet

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 51 · function

```
void UE::UAF::FEvaluateGraphContext::SetSkeletonSet(UAbstractSkeletonSetBinding * InSkeletonSetBinding,USkeletalMesh * InSkeletalMesh,FName InSkeletonSetName)
```

AST · строки 51–56

```
53 Записывает в SkeletonSetBinding значение InSkeletonSetBinding
54 Записывает в SkeletonSetName значение InSkeletonSetName
55 Записывает в SkeletalMesh значение InSkeletalMesh
```

<a id="sym-345105"></a>

## UE::UAF::FEvaluateTraversalContext::AppendTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 87 · function

```
void UE::UAF::FEvaluateTraversalContext::AppendTask(TaskType && Task)
```

AST · строки 87–87

```
87 Вызывает EvaluationProgram.AppendTask(MoveTemp(Task))
```

<a id="sym-345106"></a>

## UE::UAF::FEvaluateTraversalContext::AppendTaskPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 90 · function

```
void UE::UAF::FEvaluateTraversalContext::AppendTaskPtr(const TSharedPtr<TaskType> & TaskPtr)
```

Передаёт управление EvaluationProgram.AppendTaskPtr с аргументами TaskPtr. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает EvaluationProgram.AppendTaskPtr(TaskPtr)
```

<a id="sym-345107"></a>

## UE::UAF::FEvaluateTraversalContext::FEvaluateTraversalContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 93 · prototype

```
UE::UAF::FEvaluateTraversalContext::FEvaluateTraversalContext(FEvaluationProgram & InEvaluationProgram)
```

[Разбор связанной реализации](symbols-0344.md#sym-343919)

<a id="sym-345108"></a>

## UE::UAF::IEvaluate::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 116 · prototype

```
UE::UAF::IEvaluate::DECLARE_ANIM_TRAIT_INTERFACE(IEvaluate)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345109"></a>

## UE::UAF::IEvaluate::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 122 · prototype

```
UE_API void UE::UAF::IEvaluate::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343923)

Комментарий исходника

```
Called after a traits children have been evaluated
```

<a id="sym-345110"></a>

## UE::UAF::IEvaluate::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 125 · prototype

```
UE_API const FText & UE::UAF::IEvaluate::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345111"></a>

## UE::UAF::IEvaluate::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 126 · prototype

```
UE_API const FText & UE::UAF::IEvaluate::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343921)

<a id="sym-345112"></a>

## UE::UAF::TTraitBinding::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 137 · function

```
void UE::UAF::TTraitBinding::PreEvaluate(FEvaluateTraversalContext & Context) const
```

AST · строки 137–140

```
139 Вызывает GetInterface()->PreEvaluate(Context, *this)
```

<a id="sym-345113"></a>

## UE::UAF::TTraitBinding::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 143 · function

```
void UE::UAF::TTraitBinding::PostEvaluate(FEvaluateTraversalContext & Context) const
```

AST · строки 143–146

```
145 Вызывает GetInterface()->PostEvaluate(Context, *this)
```

<a id="sym-345114"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 149 · function

```
const IEvaluate * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 149–149

```
149 Возвращает GetInterfaceTyped<IEvaluate>()
```

<a id="sym-345115"></a>

## UE::UAF::EvaluateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 164 · prototype

```
UE_API FEvaluationProgram UE::UAF::EvaluateGraph(const FEvaluateGraphContext & EvaluateGraphContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-343926)

Комментарий исходника

```
Evaluates a sub-graph starting at its root and produces an evaluation program.
Evaluation should be deterministic and repeated calls should yield the same evaluation program.

For each node:
    - We call PreEvaluate on all its traits
    - We call GetChildren on all its traits
    - We evaluate all children found
    - We call PostEvaluate on all its traits

@see IEvaluate::PreEvaluate, IEvaluate::PostEvaluate, IHierarchy::GetChildren
```

<a id="sym-345116"></a>

## UE::UAF::EvaluateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 179 · prototype

```
UE_API FEvaluationProgram UE::UAF::EvaluateGraph(const FEvaluateGraphContext & EvaluateGraphContext,const FWeakTraitPtr & GraphRootPtr)
```

[Разбор связанной реализации](symbols-0344.md#sym-343927)

Комментарий исходника

```
Evaluates a sub-graph starting at its root and produces an evaluation program.
Evaluation starts at the top of the stack that includes the graph root trait.
Evaluation should be deterministic and repeated calls should yield the same evaluation program.

For each node:
    - We call PreEvaluate on all its traits
    - We call GetChildren on all its traits
    - We evaluate all children found
    - We call PostEvaluate on all its traits

@see IEvaluate::PreEvaluate, IEvaluate::PostEvaluate, IHierarchy::GetChildren
```

<a id="sym-345117"></a>

## UE::UAF::EvaluateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 184 · prototype

```
UE_API void UE::UAF::EvaluateGraph(const FEvaluateGraphContext & EvaluateGraphContext,FAnimNextGraphLODPose & OutputPose)
```

[Разбор связанной реализации](symbols-0344.md#sym-343928)

Комментарий исходника

```
Evaluates a sub-graph starting at its root and produces an output pose
```

<a id="sym-345118"></a>

## UE::UAF::UseAbstractSkeletonRuntime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IEvaluate.h, строка 187 · prototype

```
UE_API bool UE::UAF::UseAbstractSkeletonRuntime()
```

[Разбор связанной реализации](symbols-0344.md#sym-343933)

Комментарий исходника

```
Returns whether or not we should use the new abstract skeleton runtime
```

<a id="sym-345119"></a>

## UE::UAF::IGarbageCollection::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGarbageCollection.h, строка 22 · prototype

```
UE::UAF::IGarbageCollection::DECLARE_ANIM_TRAIT_INTERFACE(IGarbageCollection)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345120"></a>

## UE::UAF::IGarbageCollection::IsInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGarbageCollection.h, строка 29 · function

```
bool UE::UAF::IGarbageCollection::IsInternal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-345121"></a>

## UE::UAF::IGarbageCollection::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGarbageCollection.h, строка 31 · prototype

```
UE_API const FText & UE::UAF::IGarbageCollection::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345122"></a>

## UE::UAF::IGarbageCollection::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGarbageCollection.h, строка 32 · prototype

```
UE_API const FText & UE::UAF::IGarbageCollection::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343935)

<a id="sym-345123"></a>

## UE::UAF::TTraitBinding::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGarbageCollection.h, строка 43 · function

```
void UE::UAF::TTraitBinding::AddReferencedObjects(const FExecutionContext & Context,FReferenceCollector & Collector) const
```

AST · строки 43–46

```
45 Вызывает GetInterface()->AddReferencedObjects(Context, *this, Collector)
```

<a id="sym-345124"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGarbageCollection.h, строка 49 · function

```
const IGarbageCollection * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 49–49

```
49 Возвращает GetInterfaceTyped<IGarbageCollection>()
```

<a id="sym-345125"></a>

## UE::UAF::IGraphFactory::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGraphFactory.h, строка 26 · prototype

```
UE::UAF::IGraphFactory::DECLARE_ANIM_TRAIT_INTERFACE(IGraphFactory)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345126"></a>

## UE::UAF::IGraphFactory::GetOrBuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGraphFactory.h, строка 36 · prototype

```
UE_API const UUAFAnimGraph * UE::UAF::IGraphFactory::GetOrBuildGraph(FExecutionContext & Context,const FTraitBinding & Binding,FGraphAssetHandleConstView AssetHandle,FAnimNextFactoryParams & InOutParams)
```

[Разбор связанной реализации](symbols-0344.md#sym-343940)

Комментарий исходника

```
If the supplied object is a UUAFAnimGraph, returns it
If not then uses the parameters (od the default parameters if they are not valid) combined with the current trait stack's collective calls
to GetFactoryParams to build the graph procedurally
```

<a id="sym-345127"></a>

## UE::UAF::IGraphFactory::GetOrBuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGraphFactory.h, строка 38 · prototype

```
UE_API const UUAFAnimGraph * UE::UAF::IGraphFactory::GetOrBuildGraph(FExecutionContext & Context,const FTraitBinding & Binding,const UObject * Asset,FAnimNextFactoryParams & InOutParams)
```

[Разбор связанной реализации](symbols-0344.md#sym-343941)

<a id="sym-345128"></a>

## UE::UAF::IGraphFactory::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGraphFactory.h, строка 41 · prototype

```
UE_API const FText & UE::UAF::IGraphFactory::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345129"></a>

## UE::UAF::IGraphFactory::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGraphFactory.h, строка 42 · prototype

```
UE_API const FText & UE::UAF::IGraphFactory::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343938)

<a id="sym-345130"></a>

## UE::UAF::TTraitBinding::GetFactoryParams

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGraphFactory.h, строка 53 · function

```
void UE::UAF::TTraitBinding::GetFactoryParams(FExecutionContext & Context,FGraphAssetHandleConstView AssetHandle,FAnimNextFactoryParams & InOutParams) const
```

AST · строки 53–56

```
55 Вызывает GetInterface()->GetFactoryParams(Context, *this, AssetHandle, InOutParams)
```

<a id="sym-345131"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGraphFactory.h, строка 59 · function

```
const IGraphFactory * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 59–59

```
59 Возвращает GetInterfaceTyped<IGraphFactory>()
```

<a id="sym-345132"></a>

## UE::UAF::IGroupSynchronization::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGroupSynchronization.h, строка 101 · prototype

```
UE::UAF::IGroupSynchronization::DECLARE_ANIM_TRAIT_INTERFACE(IGroupSynchronization)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345133"></a>

## UE::UAF::IGroupSynchronization::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGroupSynchronization.h, строка 107 · prototype

```
UE_API void UE::UAF::IGroupSynchronization::AdvanceBy(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding,float DeltaTime,bool bDispatchEvents) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343945)

Комментарий исходника

```
Called by the sync group graph instance component to advance time
```

<a id="sym-345134"></a>

## UE::UAF::IGroupSynchronization::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGroupSynchronization.h, строка 110 · prototype

```
UE_API const FText & UE::UAF::IGroupSynchronization::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345135"></a>

## UE::UAF::IGroupSynchronization::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGroupSynchronization.h, строка 111 · prototype

```
UE_API const FText & UE::UAF::IGroupSynchronization::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343943)

<a id="sym-345136"></a>

## UE::UAF::TTraitBinding::GetGroupParameters

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGroupSynchronization.h, строка 122 · function

```
FSyncGroupParameters UE::UAF::TTraitBinding::GetGroupParameters(FExecutionContext & Context) const
```

AST · строки 122–125

```
124 Возвращает GetInterface()->GetGroupParameters(Context, *this)
```

<a id="sym-345137"></a>

## UE::UAF::TTraitBinding::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGroupSynchronization.h, строка 128 · function

```
void UE::UAF::TTraitBinding::AdvanceBy(FExecutionContext & Context,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 128–131

```
130 Вызывает GetInterface()->AdvanceBy(Context, *this, DeltaTime, bDispatchEvents)
```

<a id="sym-345138"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IGroupSynchronization.h, строка 134 · function

```
const IGroupSynchronization * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 134–134

```
134 Возвращает GetInterfaceTyped<IGroupSynchronization>()
```

<a id="sym-345139"></a>

## UE::UAF::IHierarchy::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 24 · prototype

```
UE::UAF::IHierarchy::DECLARE_ANIM_TRAIT_INTERFACE(IHierarchy)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345140"></a>

## UE::UAF::IHierarchy::GetStackForwardingChild

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 32 · prototype

```
FWeakTraitPtr UE::UAF::IHierarchy::GetStackForwardingChild(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343952)

Комментарий исходника

```
Returns the child trait to forward stack forwarding interface requests to
Default implementation will return the first child of single child hierarchies, and not forward at all for multi child hierarchies
```

<a id="sym-345141"></a>

## UE::UAF::IHierarchy::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 37 · prototype

```
void UE::UAF::IHierarchy::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343949)

Комментарий исходника

```
Appends weak handles to any children we wish to traverse on the trait implementation (not the whole stack).
Traits are responsible for allocating and releasing child instance data.
Empty handles can be appended.
```

<a id="sym-345142"></a>

## UE::UAF::IHierarchy::GetStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 40 · prototype

```
void UE::UAF::IHierarchy::GetStackChildren(const FExecutionContext & Context,const FTraitStackBinding & Binding,FChildrenArray & Children)
```

[Разбор связанной реализации](symbols-0344.md#sym-343950)

Комментарий исходника

```
Queries the trait stack and calls GetChildren for each trait, appending the result.
```

<a id="sym-345143"></a>

## UE::UAF::IHierarchy::GetStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 43 · prototype

```
void UE::UAF::IHierarchy::GetStackChildren(const FExecutionContext & Context,const FTraitBinding & Binding,FChildrenArray & Children)
```

[Разбор связанной реализации](symbols-0346.md#sym-345154)

Комментарий исходника

```
Queries the trait stack of the specified binding and calls GetChildren for each trait, appending the result.
```

<a id="sym-345144"></a>

## UE::UAF::IHierarchy::GetNumStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 46 · prototype

```
uint32 UE::UAF::IHierarchy::GetNumStackChildren(const FExecutionContext & Context,const FTraitStackBinding & Binding)
```

[Разбор связанной реализации](symbols-0344.md#sym-343951)

Комментарий исходника

```
Queries the trait stack and calls GetNumChildren for each trait, accumulating the result.
```

<a id="sym-345145"></a>

## UE::UAF::IHierarchy::GetNumStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 49 · prototype

```
uint32 UE::UAF::IHierarchy::GetNumStackChildren(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0346.md#sym-345155)

Комментарий исходника

```
Queries the trait stack of the specified binding and calls GetNumChildren for each trait, accumulating the result.
```

<a id="sym-345146"></a>

## UE::UAF::IHierarchy::GetForwardedStackInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 54 · prototype

```
bool UE::UAF::IHierarchy::GetForwardedStackInterface(const FExecutionContext & Context,const FTraitStackBinding & StackBinding,FTraitStackBinding & OutStackBinding,TTraitBinding<TraitInterface> & OutBinding)
```

[Разбор связанной реализации](symbols-0346.md#sym-345156)

Комментарий исходника

```
Queries the trait stack and then its forwarding children for a trait implementing the specified interface.
The trait child found implementing the interface is returned
```

<a id="sym-345147"></a>

## UE::UAF::IHierarchy::GetForwardedStackInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 59 · function

```
bool UE::UAF::IHierarchy::GetForwardedStackInterface(const FExecutionContext & Context,const FTraitBinding & Binding,FTraitStackBinding & OutStackBinding,TTraitBinding<TraitInterface> & OutBinding)
```

AST · строки 59–62

```
61 Возвращает Binding.IsValid() ? GetForwardedStackInterface(Context, *Binding.GetStack(), OutStackBinding, OutBinding) : false
```

<a id="sym-345148"></a>

## UE::UAF::IHierarchy::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 66 · prototype

```
const FText & UE::UAF::IHierarchy::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345149"></a>

## UE::UAF::IHierarchy::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 67 · prototype

```
const FText & UE::UAF::IHierarchy::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343947)

<a id="sym-345150"></a>

## UE::UAF::TTraitBinding::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 78 · function

```
uint32 UE::UAF::TTraitBinding::GetNumChildren(const FExecutionContext & Context) const
```

AST · строки 78–81

```
80 Возвращает GetInterface()->GetNumChildren(Context, *this)
```

<a id="sym-345151"></a>

## UE::UAF::TTraitBinding::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 84 · function

```
void UE::UAF::TTraitBinding::GetChildren(const FExecutionContext & Context,FChildrenArray & Children) const
```

AST · строки 84–87

```
86 Вызывает GetInterface()->GetChildren(Context, *this, Children)
```

<a id="sym-345152"></a>

## UE::UAF::TTraitBinding::GetStackForwardingChild

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 89 · function

```
FWeakTraitPtr UE::UAF::TTraitBinding::GetStackForwardingChild(const FExecutionContext & Context)
```

AST · строки 89–92

```
91 Возвращает GetInterface()->GetStackForwardingChild(Context, *this)
```

<a id="sym-345153"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 95 · function

```
const IHierarchy * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 95–95

```
95 Возвращает GetInterfaceTyped<IHierarchy>()
```

<a id="sym-345154"></a>

## UE::UAF::IHierarchy::GetStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 101 · function

```
void UE::UAF::IHierarchy::GetStackChildren(const FExecutionContext & Context,const FTraitBinding & Binding,FChildrenArray & Children)
```

AST · строки 101–107

```
103 Если (Binding.IsValid())
105   Вызывает GetStackChildren(Context, *Binding.GetStack(), Children)
```

<a id="sym-345155"></a>

## UE::UAF::IHierarchy::GetNumStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 109 · function

```
uint32 UE::UAF::IHierarchy::GetNumStackChildren(const FExecutionContext & Context,const FTraitBinding & Binding)
```

AST · строки 109–112

```
111 Возвращает Binding.IsValid() ? GetNumStackChildren(Context, *Binding.GetStack()) : 0
```

<a id="sym-345156"></a>

## UE::UAF::IHierarchy::GetForwardedStackInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IHierarchy.h, строка 114 · function

```
bool UE::UAF::IHierarchy::GetForwardedStackInterface(const FExecutionContext & Context,const FTraitStackBinding & StackBinding,FTraitStackBinding & OutStackBinding,TTraitBinding<TraitInterface> & OutBinding)
```

AST · строки 114–142

```
117 Записывает в OutStackBinding значение StackBinding
118 Цикл с условием — while (true)
120   Если (OutStackBinding.GetInterface<TraitInterface>(OutBinding))
122     Возвращает true
127   Объявляет — FWeakTraitPtr ForwardingChild;
129   Объявляет — TTraitBinding<IHierarchy> HierarchyTrait;
130   Вызывает OutStackBinding.GetInterface(HierarchyTrait)
131   Если (HierarchyTrait.IsValid())
133     Записывает в ForwardingChild значение HierarchyTrait.GetStackForwardingChild(Context)
136   Если (!ForwardingChild.IsValid())
138     Возвращает false
140   Вызывает ensure(Context.GetStack(ForwardingChild, OutStackBinding))
```

<a id="sym-345157"></a>

## UE::UAF::IInertializerBlend::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IInertializerBlend.h, строка 24 · prototype

```
UE::UAF::IInertializerBlend::DECLARE_ANIM_TRAIT_INTERFACE(IInertializerBlend)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345158"></a>

## UE::UAF::IInertializerBlend::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IInertializerBlend.h, строка 30 · prototype

```
UE_API const FText & UE::UAF::IInertializerBlend::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345159"></a>

## UE::UAF::IInertializerBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IInertializerBlend.h, строка 31 · prototype

```
UE_API const FText & UE::UAF::IInertializerBlend::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343954)

<a id="sym-345160"></a>

## UE::UAF::TTraitBinding::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IInertializerBlend.h, строка 42 · function

```
float UE::UAF::TTraitBinding::GetBlendTime(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 42–45

```
44 Возвращает GetInterface()->GetBlendTime(Context, *this, ChildIndex)
```

<a id="sym-345161"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IInertializerBlend.h, строка 48 · function

```
const IInertializerBlend * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 48–48

```
48 Возвращает GetInterfaceTyped<IInertializerBlend>()
```

<a id="sym-345162"></a>

## UE::UAF::INotifySource::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/INotifySource.h, строка 22 · prototype

```
UE::UAF::INotifySource::DECLARE_ANIM_TRAIT_INTERFACE(INotifySource)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345163"></a>

## UE::UAF::INotifySource::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/INotifySource.h, строка 28 · prototype

```
UE_API const FText & UE::UAF::INotifySource::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345164"></a>

## UE::UAF::INotifySource::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/INotifySource.h, строка 29 · prototype

```
UE_API const FText & UE::UAF::INotifySource::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343957)

<a id="sym-345165"></a>

## UE::UAF::TTraitBinding::GetNotifies

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/INotifySource.h, строка 40 · function

```
void UE::UAF::TTraitBinding::GetNotifies(FExecutionContext & Context,float StartPosition,float Duration,bool bLooping,TArray<FAnimNotifyEventReference> & OutNotifies) const
```

AST · строки 40–43

```
42 Возвращает GetInterface()->GetNotifies(Context, *this, StartPosition, Duration, bLooping, OutNotifies)
```

<a id="sym-345166"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/INotifySource.h, строка 46 · function

```
const INotifySource * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 46–46

```
46 Возвращает GetInterfaceTyped<INotifySource>()
```

<a id="sym-345167"></a>

## UE::UAF::IScopedTagInterface::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IScopedTag.h, строка 14 · prototype

```
UE::UAF::IScopedTagInterface::DECLARE_ANIM_TRAIT_INTERFACE(IScopedTagInterface)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345168"></a>

## UE::UAF::IScopedTagInterface::IsTagInScope

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IScopedTag.h, строка 18 · prototype

```
bool UE::UAF::IScopedTagInterface::IsTagInScope(const FExecutionContext & Context,FName Tag)
```

[Разбор связанной реализации](symbols-0346.md#sym-345172)

<a id="sym-345169"></a>

## UE::UAF::TTraitBinding::GetTag

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IScopedTag.h, строка 24 · function

```
FName UE::UAF::TTraitBinding::GetTag(const FExecutionContext & Context) const
```

AST · строки 24–27

```
26 Возвращает GetInterface()->GetTag(Context, *this)
```

<a id="sym-345170"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IScopedTag.h, строка 30 · function

```
const IScopedTagInterface * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 30–30

```
30 Возвращает GetInterfaceTyped<IScopedTagInterface>()
```

<a id="sym-345171"></a>

## UE::UAF::IScopedTagInterface::GetTag

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IScopedTag.h, строка 33 · function

```
FName UE::UAF::IScopedTagInterface::GetTag(const FExecutionContext & Context,const TTraitBinding<IScopedTagInterface> & Binding) const
```

AST · строки 33–42

```
35 Объявляет — TTraitBinding<IScopedTagInterface> SuperBinding;
36 Если (Binding.GetStackInterfaceSuper(SuperBinding))
38   Возвращает SuperBinding.GetTag(Context)
41 Возвращает NAME_None
```

<a id="sym-345172"></a>

## UE::UAF::IScopedTagInterface::IsTagInScope

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IScopedTag.h, строка 44 · function

```
bool UE::UAF::IScopedTagInterface::IsTagInScope(const FExecutionContext & Context,FName Tag)
```

AST · строки 44–62

```
46 Объявляет — bool bResult = false;
48 Вызывает Context.ForEachScopedInterface<IScopedTagInterface>([&Context, Tag, &bResult](const TTraitBinding<IScopedTagInterface>& InterfaceBinding) { if (Tag == InterfaceBinding.GetTag(Context)) { // We found our tag, stop iterating bResult = true; return false; } // Keep searching return true; })
61 Возвращает bResult
```

<a id="sym-345173"></a>

## UE::UAF::IScopedTagInterface::IsTagInScope::__anon2c3db2800102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IScopedTag.h, строка 49 · function

```
UE::UAF::IScopedTagInterface::IsTagInScope::__anon2c3db2800102(const TTraitBinding<IScopedTagInterface>& InterfaceBinding)
```

Лямбда AST · строки 49–59

```
48 Захват лямбды — [&Context, Tag, &bResult]
50 Если (Tag == InterfaceBinding.GetTag(Context))
53   Записывает в bResult значение true
54   Возвращает false
58 Возвращает true
```

<a id="sym-345174"></a>

## UE::UAF::ISmoothBlend::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 25 · prototype

```
UE::UAF::ISmoothBlend::DECLARE_ANIM_TRAIT_INTERFACE(ISmoothBlend)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345175"></a>

## UE::UAF::ISmoothBlend::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 31 · prototype

```
UE_API EAlphaBlendOption UE::UAF::ISmoothBlend::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343962)

Комментарий исходника

```
Returns the desired blend type for the specified child
```

<a id="sym-345176"></a>

## UE::UAF::ISmoothBlend::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 34 · prototype

```
UE_API UCurveFloat * UE::UAF::ISmoothBlend::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343963)

Комментарий исходника

```
Returns the desired blend curve for the specified child
```

<a id="sym-345177"></a>

## UE::UAF::ISmoothBlend::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 37 · prototype

```
UE_API const FText & UE::UAF::ISmoothBlend::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345178"></a>

## UE::UAF::ISmoothBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 38 · prototype

```
UE_API const FText & UE::UAF::ISmoothBlend::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343960)

<a id="sym-345179"></a>

## UE::UAF::TTraitBinding::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 49 · function

```
float UE::UAF::TTraitBinding::GetBlendTime(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 49–52

```
51 Возвращает GetInterface()->GetBlendTime(Context, *this, ChildIndex)
```

<a id="sym-345180"></a>

## UE::UAF::TTraitBinding::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 55 · function

```
EAlphaBlendOption UE::UAF::TTraitBinding::GetBlendType(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 55–58

```
57 Возвращает GetInterface()->GetBlendType(Context, *this, ChildIndex)
```

<a id="sym-345181"></a>

## UE::UAF::TTraitBinding::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 61 · function

```
UCurveFloat * UE::UAF::TTraitBinding::GetCustomBlendCurve(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 61–64

```
63 Возвращает GetInterface()->GetCustomBlendCurve(Context, *this, ChildIndex)
```

<a id="sym-345182"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlend.h, строка 67 · function

```
const ISmoothBlend * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 67–67

```
67 Возвращает GetInterfaceTyped<ISmoothBlend>()
```

<a id="sym-345183"></a>

## UE::UAF::ISmoothBlendPerBone::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlendPerBone.h, строка 24 · prototype

```
UE::UAF::ISmoothBlendPerBone::DECLARE_ANIM_TRAIT_INTERFACE(ISmoothBlendPerBone)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345184"></a>

## UE::UAF::ISmoothBlendPerBone::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlendPerBone.h, строка 30 · prototype

```
UE_API const FText & UE::UAF::ISmoothBlendPerBone::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345185"></a>

## UE::UAF::ISmoothBlendPerBone::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlendPerBone.h, строка 31 · prototype

```
UE_API const FText & UE::UAF::ISmoothBlendPerBone::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343965)

<a id="sym-345186"></a>

## UE::UAF::TTraitBinding::GetBlendProfile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlendPerBone.h, строка 42 · function

```
const UUAFBlendProfile * UE::UAF::TTraitBinding::GetBlendProfile(FExecutionContext & Context,int32 ChildIndex) const
```

AST · строки 42–45

```
44 Возвращает GetInterface()->GetBlendProfile(Context, *this, ChildIndex)
```

<a id="sym-345187"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ISmoothBlendPerBone.h, строка 48 · function

```
const ISmoothBlendPerBone * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 48–48

```
48 Возвращает GetInterfaceTyped<ISmoothBlendPerBone>()
```

<a id="sym-345188"></a>

## UE::UAF::FTimelineSyncMarker::FTimelineSyncMarker

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 19 · prototype

```
UE::UAF::FTimelineSyncMarker::FTimelineSyncMarker()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345189"></a>

## UE::UAF::FTimelineSyncMarker::FTimelineSyncMarker

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 22 · function

```
UE::UAF::FTimelineSyncMarker::FTimelineSyncMarker(FName InName,float InPosition)
```

AST · строки 22–26

```
23 Инициализирует — : Name(InName) , Position(InPosition)
25 Пустое тело функции.
```

<a id="sym-345190"></a>

## UE::UAF::FTimelineSyncMarker::GetName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 29 · function

```
FName UE::UAF::FTimelineSyncMarker::GetName() const
```

AST · строки 29–29

```
29 Возвращает Name
```

<a id="sym-345191"></a>

## UE::UAF::FTimelineSyncMarker::GetPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 32 · function

```
float UE::UAF::FTimelineSyncMarker::GetPosition() const
```

AST · строки 32–32

```
32 Возвращает Position
```

<a id="sym-345192"></a>

## UE::UAF::FTimelineState::FTimelineState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 54 · prototype

```
UE::UAF::FTimelineState::FTimelineState()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345193"></a>

## UE::UAF::FTimelineState::FTimelineState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 57 · function

```
UE::UAF::FTimelineState::FTimelineState(float InPosition,float InDuration,float InPlayRate,bool bInIsLooping)
```

AST · строки 57–63

```
58 Инициализирует — : Position(InPosition) , Duration(InDuration) , PlayRate(InPlayRate) , bIsLooping(bInIsLooping)
62 Пустое тело функции.
```

<a id="sym-345194"></a>

## UE::UAF::FTimelineState::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 66 · function

```
void UE::UAF::FTimelineState::Reset()
```

AST · строки 66–76

```
68 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
69   Записывает в DebugName значение NAME_None
72 Записывает в Position значение 0.0f
73 Записывает в Duration значение 0.0f
74 Записывает в PlayRate значение 0.0f
75 Записывает в bIsLooping значение false
```

<a id="sym-345195"></a>

## UE::UAF::FTimelineState::GetDebugName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 79 · function

```
FName UE::UAF::FTimelineState::GetDebugName() const
```

AST · строки 79–86

```
81 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
82   Возвращает DebugName
83   Ветка препроцессора — #else
84     Возвращает NAME_None
```

<a id="sym-345196"></a>

## UE::UAF::FTimelineState::GetPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 89 · function

```
float UE::UAF::FTimelineState::GetPosition() const
```

AST · строки 89–89

```
89 Возвращает Position
```

<a id="sym-345197"></a>

## UE::UAF::FTimelineState::GetPositionRatio

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 93 · function

```
float UE::UAF::FTimelineState::GetPositionRatio() const
```

AST · строки 93–100

```
95 Если (IsFinite())
97   Возвращает Duration != 0.0f ? FMath::Clamp(Position / Duration, 0.0f, 1.0f) : 0.0f
99 Возвращает std::numeric_limits<float>::infinity()
```

<a id="sym-345198"></a>

## UE::UAF::FTimelineState::GetTimeLeft

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 104 · function

```
float UE::UAF::FTimelineState::GetTimeLeft() const
```

AST · строки 104–111

```
106 Если (IsFinite())
108   Возвращает PlayRate >= 0.0f ? (Duration - Position) : Position
110 Возвращает std::numeric_limits<float>::infinity()
```

<a id="sym-345199"></a>

## UE::UAF::FTimelineState::GetDuration

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 115 · function

```
float UE::UAF::FTimelineState::GetDuration() const
```

AST · строки 115–115

```
115 Возвращает Duration
```

<a id="sym-345200"></a>

## UE::UAF::FTimelineState::GetPlayRate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 118 · function

```
float UE::UAF::FTimelineState::GetPlayRate() const
```

AST · строки 118–118

```
118 Возвращает PlayRate
```

<a id="sym-345201"></a>

## UE::UAF::FTimelineState::IsLooping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 121 · function

```
bool UE::UAF::FTimelineState::IsLooping() const
```

AST · строки 121–121

```
121 Возвращает bIsLooping
```

<a id="sym-345202"></a>

## UE::UAF::FTimelineState::IsFinite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 124 · function

```
bool UE::UAF::FTimelineState::IsFinite() const
```

AST · строки 124–124

```
124 Возвращает Duration != std::numeric_limits<float>::infinity()
```

<a id="sym-345203"></a>

## UE::UAF::FTimelineState::WithDebugName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 127 · function

```
FTimelineState UE::UAF::FTimelineState::WithDebugName(FName InDebugName) const
```

AST · строки 127–136

```
129 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
130   Объявляет — FTimelineState Result(*this);
131   Записывает в Result.DebugName значение InDebugName
132   Возвращает Result
133   Ветка препроцессора — #else
134     Возвращает *this
```

<a id="sym-345204"></a>

## UE::UAF::FTimelineState::WithPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 139 · function

```
FTimelineState UE::UAF::FTimelineState::WithPosition(float InPosition) const
```

AST · строки 139–144

```
141 Объявляет — FTimelineState Result(*this);
142 Записывает в Result.Position значение InPosition
143 Возвращает Result
```

<a id="sym-345205"></a>

## UE::UAF::FTimelineState::WithDuration

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 147 · function

```
FTimelineState UE::UAF::FTimelineState::WithDuration(float InDuration) const
```

AST · строки 147–152

```
149 Объявляет — FTimelineState Result(*this);
150 Записывает в Result.Duration значение InDuration
151 Возвращает Result
```

<a id="sym-345206"></a>

## UE::UAF::FTimelineState::WithPlayRate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 155 · function

```
FTimelineState UE::UAF::FTimelineState::WithPlayRate(float InPlayRate) const
```

AST · строки 155–160

```
157 Объявляет — FTimelineState Result(*this);
158 Записывает в Result.PlayRate значение InPlayRate
159 Возвращает Result
```

<a id="sym-345207"></a>

## UE::UAF::FTimelineState::AsLooping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 163 · function

```
FTimelineState UE::UAF::FTimelineState::AsLooping(bool InAsLooping=true) const
```

AST · строки 163–168

```
165 Объявляет — FTimelineState Result(*this);
166 Записывает в Result.bIsLooping значение InAsLooping
167 Возвращает Result
```

<a id="sym-345208"></a>

## UE::UAF::FTimelineDelta::FTimelineDelta

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 197 · prototype

```
UE::UAF::FTimelineDelta::FTimelineDelta()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345209"></a>

## UE::UAF::FTimelineDelta::FTimelineDelta

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 200 · function

```
UE::UAF::FTimelineDelta::FTimelineDelta(float InDeltaTime,ETypeAdvanceAnim InAdvanceType)
```

AST · строки 200–204

```
201 Инициализирует — : DeltaTime(InDeltaTime) , AdvanceType(InAdvanceType)
203 Пустое тело функции.
```

<a id="sym-345210"></a>

## UE::UAF::FTimelineDelta::GetDeltaTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 207 · function

```
float UE::UAF::FTimelineDelta::GetDeltaTime() const
```

AST · строки 207–207

```
207 Возвращает DeltaTime
```

<a id="sym-345211"></a>

## UE::UAF::FTimelineDelta::GetAdvanceType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 210 · function

```
ETypeAdvanceAnim UE::UAF::FTimelineDelta::GetAdvanceType() const
```

AST · строки 210–210

```
210 Возвращает AdvanceType
```

<a id="sym-345212"></a>

## UE::UAF::ITimeline::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 227 · prototype

```
UE::UAF::ITimeline::DECLARE_ANIM_TRAIT_INTERFACE(ITimeline)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345213"></a>

## UE::UAF::ITimeline::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 235 · prototype

```
UE_API bool UE::UAF::ITimeline::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343970)

Комментарий исходника

```
Returns the state of this timeline
It is possible for the timeline to be in an 'unknown' state if this is called before supporting data is copied/read, in which case this
function will return false and the state will not be filled
```

<a id="sym-345214"></a>

## UE::UAF::ITimeline::GetDelta

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 240 · prototype

```
UE_API bool UE::UAF::ITimeline::GetDelta(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineDelta & OutTimelineDelta) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343971)

Комментарий исходника

```
Returns the last change in state of this timeline
It is possible for the timeline to be in an 'unknown' state if this is called before supporting data is copied/read, in which case this
function will return false and the delta will not be filled
```

<a id="sym-345215"></a>

## UE::UAF::ITimeline::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 243 · prototype

```
UE_API const FText & UE::UAF::ITimeline::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345216"></a>

## UE::UAF::ITimeline::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 244 · prototype

```
UE_API const FText & UE::UAF::ITimeline::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343968)

<a id="sym-345217"></a>

## UE::UAF::TTraitBinding::GetSyncMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 255 · function

```
void UE::UAF::TTraitBinding::GetSyncMarkers(const FExecutionContext & Context,FTimelineSyncMarkerArray & OutSyncMarkers) const
```

AST · строки 255–258

```
257 Возвращает GetInterface()->GetSyncMarkers(Context, *this, OutSyncMarkers)
```

<a id="sym-345218"></a>

## UE::UAF::TTraitBinding::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 261 · function

```
bool UE::UAF::TTraitBinding::GetState(const FExecutionContext & Context,FTimelineState & OutTimelineState) const
```

AST · строки 261–264

```
263 Возвращает GetInterface()->GetState(Context, *this, OutTimelineState)
```

<a id="sym-345219"></a>

## UE::UAF::TTraitBinding::GetDelta

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 267 · function

```
bool UE::UAF::TTraitBinding::GetDelta(const FExecutionContext & Context,FTimelineDelta & OutTimelineDelta) const
```

AST · строки 267–270

```
269 Возвращает GetInterface()->GetDelta(Context, *this, OutTimelineDelta)
```

<a id="sym-345220"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimeline.h, строка 273 · function

```
const ITimeline * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 273–273

```
273 Возвращает GetInterfaceTyped<ITimeline>()
```

<a id="sym-345221"></a>

## UE::UAF::ITimelinePlayer::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimelinePlayer.h, строка 20 · prototype

```
UE::UAF::ITimelinePlayer::DECLARE_ANIM_TRAIT_INTERFACE(ITimelinePlayer)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345222"></a>

## UE::UAF::ITimelinePlayer::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimelinePlayer.h, строка 26 · prototype

```
UE_API const FText & UE::UAF::ITimelinePlayer::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345223"></a>

## UE::UAF::ITimelinePlayer::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimelinePlayer.h, строка 27 · prototype

```
UE_API const FText & UE::UAF::ITimelinePlayer::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343973)

<a id="sym-345224"></a>

## UE::UAF::TTraitBinding::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimelinePlayer.h, строка 38 · function

```
void UE::UAF::TTraitBinding::AdvanceBy(FExecutionContext & Context,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 38–41

```
40 Вызывает GetInterface()->AdvanceBy(Context, *this, DeltaTime, bDispatchEvents)
```

<a id="sym-345225"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/ITimelinePlayer.h, строка 44 · function

```
const ITimelinePlayer * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 44–44

```
44 Возвращает GetInterfaceTyped<ITimelinePlayer>()
```

<a id="sym-345226"></a>

## UE::UAF::FUpdateGraphContext::FUpdateGraphContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 40 · prototype

```
UE::UAF::FUpdateGraphContext::FUpdateGraphContext()
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-345227"></a>

## UE::UAF::FUpdateGraphContext::FUpdateGraphContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 41 · function

```
UE::UAF::FUpdateGraphContext::FUpdateGraphContext(FAnimNextGraphInstance & InGraphInstance,float InDeltaTime)
```

AST · строки 41–45

```
42 Инициализирует — : GraphInstance(InGraphInstance) , DeltaTime(InDeltaTime)
44 Пустое тело функции.
```

<a id="sym-345228"></a>

## UE::UAF::FUpdateGraphContext::PushInputEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 47 · function

```
void UE::UAF::FUpdateGraphContext::PushInputEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 47–47

```
47 Вызывает InputEventList.Push(MoveTemp(Event))
```

<a id="sym-345229"></a>

## UE::UAF::FUpdateGraphContext::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 49 · function

```
const FAnimNextGraphInstance & UE::UAF::FUpdateGraphContext::GetGraphInstance() const
```

Границы Ctags · строки 49–49

```
49 Возвращает GraphInstance
```

<a id="sym-345230"></a>

## UE::UAF::FUpdateGraphContext::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 50 · function

```
FAnimNextGraphInstance & UE::UAF::FUpdateGraphContext::GetGraphInstance()
```

Границы Ctags · строки 50–50

```
50 Возвращает GraphInstance
```

<a id="sym-345231"></a>

## UE::UAF::FUpdateGraphContext::GetInputEventList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 52 · function

```
const FTraitEventList & UE::UAF::FUpdateGraphContext::GetInputEventList() const
```

Границы Ctags · строки 52–52

```
52 Возвращает InputEventList
```

<a id="sym-345232"></a>

## UE::UAF::FUpdateGraphContext::GetInputEventList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 53 · function

```
FTraitEventList & UE::UAF::FUpdateGraphContext::GetInputEventList()
```

Границы Ctags · строки 53–53

```
53 Возвращает InputEventList
```

<a id="sym-345233"></a>

## UE::UAF::FUpdateGraphContext::GetOutputEventList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 55 · function

```
const FTraitEventList & UE::UAF::FUpdateGraphContext::GetOutputEventList() const
```

Границы Ctags · строки 55–55

```
55 Возвращает OutputEventList
```

<a id="sym-345234"></a>

## UE::UAF::FUpdateGraphContext::GetOutputEventList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 56 · function

```
FTraitEventList & UE::UAF::FUpdateGraphContext::GetOutputEventList()
```

Границы Ctags · строки 56–56

```
56 Возвращает OutputEventList
```

<a id="sym-345235"></a>

## UE::UAF::FUpdateGraphContext::GetDeltaTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 58 · function

```
float UE::UAF::FUpdateGraphContext::GetDeltaTime() const
```

AST · строки 58–58

```
58 Возвращает DeltaTime
```

<a id="sym-345236"></a>

## UE::UAF::FUpdateGraphContext::GetBindingObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 61 · prototype

```
TWeakObjectPtr<const USkeletalMeshComponent> UE::UAF::FUpdateGraphContext::GetBindingObject() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343987)

<a id="sym-345237"></a>

## UE::UAF::FTraitUpdateState::FTraitUpdateState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 83 · prototype

```
UE::UAF::FTraitUpdateState::FTraitUpdateState()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345238"></a>

## UE::UAF::FTraitUpdateState::FTraitUpdateState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 85 · function

```
UE::UAF::FTraitUpdateState::FTraitUpdateState(float InDeltaTime)
```

AST · строки 85–87

```
86 Инициализирует — : DeltaTime(InDeltaTime)
87 Пустое тело функции.
```

<a id="sym-345239"></a>

## UE::UAF::FTraitUpdateState::GetDeltaTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 90 · function

```
float UE::UAF::FTraitUpdateState::GetDeltaTime() const
```

AST · строки 90–90

```
90 Возвращает DeltaTime
```

<a id="sym-345240"></a>

## UE::UAF::FTraitUpdateState::GetTotalWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 93 · function

```
float UE::UAF::FTraitUpdateState::GetTotalWeight() const
```

AST · строки 93–93

```
93 Возвращает TotalWeight
```

<a id="sym-345241"></a>

## UE::UAF::FTraitUpdateState::GetTotalTrajectoryWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 96 · function

```
float UE::UAF::FTraitUpdateState::GetTotalTrajectoryWeight() const
```

AST · строки 96–96

```
96 Возвращает TotalTrajectoryWeight
```

<a id="sym-345242"></a>

## UE::UAF::FTraitUpdateState::IsBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 99 · function

```
bool UE::UAF::FTraitUpdateState::IsBlendingOut() const
```

AST · строки 99–99

```
99 Возвращает !!bIsBlendingOut
```

<a id="sym-345243"></a>

## UE::UAF::FTraitUpdateState::IsNewlyRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 102 · function

```
bool UE::UAF::FTraitUpdateState::IsNewlyRelevant() const
```

AST · строки 102–102

```
102 Возвращает !!bIsNewlyRelevant
```

<a id="sym-345244"></a>

## UE::UAF::FTraitUpdateState::WithWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 105 · function

```
FTraitUpdateState UE::UAF::FTraitUpdateState::WithWeight(float Weight) const
```

AST · строки 105–110

```
107 Объявляет — FTraitUpdateState Result(*this);
108 Обновляет Result.TotalWeight операцией *= с Weight
109 Возвращает Result
```

<a id="sym-345245"></a>

## UE::UAF::FTraitUpdateState::WithTrajectoryWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 113 · function

```
FTraitUpdateState UE::UAF::FTraitUpdateState::WithTrajectoryWeight(float Weight) const
```

AST · строки 113–118

```
115 Объявляет — FTraitUpdateState Result(*this);
116 Обновляет Result.TotalTrajectoryWeight операцией *= с Weight
117 Возвращает Result
```

<a id="sym-345246"></a>

## UE::UAF::FTraitUpdateState::WithTimeScale

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 121 · function

```
FTraitUpdateState UE::UAF::FTraitUpdateState::WithTimeScale(float TimeScale) const
```

AST · строки 121–126

```
123 Объявляет — FTraitUpdateState Result(*this);
124 Обновляет Result.DeltaTime операцией *= с TimeScale
125 Возвращает Result
```

<a id="sym-345247"></a>

## UE::UAF::FTraitUpdateState::WithDeltaTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 129 · function

```
FTraitUpdateState UE::UAF::FTraitUpdateState::WithDeltaTime(float InDeltaTime) const
```

AST · строки 129–134

```
131 Объявляет — FTraitUpdateState Result(*this);
132 Записывает в Result.DeltaTime значение InDeltaTime
133 Возвращает Result
```

<a id="sym-345248"></a>

## UE::UAF::FTraitUpdateState::AsBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 137 · function

```
FTraitUpdateState UE::UAF::FTraitUpdateState::AsBlendingOut(bool InIsBlendingOut=true) const
```

AST · строки 137–142

```
139 Объявляет — FTraitUpdateState Result(*this);
140 Записывает в Result.bIsBlendingOut значение InIsBlendingOut
141 Возвращает Result
```

<a id="sym-345249"></a>

## UE::UAF::FTraitUpdateState::AsNewlyRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 145 · function

```
FTraitUpdateState UE::UAF::FTraitUpdateState::AsNewlyRelevant(bool InIsNewlyRelevant=true) const
```

AST · строки 145–150

```
147 Объявляет — FTraitUpdateState Result(*this);
148 Записывает в Result.bIsNewlyRelevant значение InIsNewlyRelevant
149 Возвращает Result
```

<a id="sym-345250"></a>

## UE::UAF::FUpdateTraversalContext::RaiseInputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 181 · prototype

```
UE_API void UE::UAF::FUpdateTraversalContext::RaiseInputTraitEvent(FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0344.md#sym-343988)

Комментарий исходника

```
Raises an input trait event
The raised event will be seen by every child of the currently updating trait stack
Input trait events can only be raised during PreUpdate
```

<a id="sym-345251"></a>

## UE::UAF::FUpdateTraversalContext::RaiseOutputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 185 · prototype

```
UE_API void UE::UAF::FUpdateTraversalContext::RaiseOutputTraitEvent(FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0344.md#sym-343989)

Комментарий исходника

```
Raises an output trait event
The raised event will be seen by every parent of the currently updating trait stack
```

<a id="sym-345252"></a>

## UE::UAF::FUpdateTraversalContext::FUpdateTraversalContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 189 · prototype

```
UE::UAF::FUpdateTraversalContext::FUpdateTraversalContext()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345253"></a>

## UE::UAF::FUpdateTraversalContext::PushQueuedUpdateEntries

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 192 · prototype

```
void UE::UAF::FUpdateTraversalContext::PushQueuedUpdateEntries(FUpdateTraversalQueue & TraversalQueue,Private::FUpdateEntry * ParentEntry)
```

[Разбор связанной реализации](symbols-0344.md#sym-343991)

Комментарий исходника

```
Pops entries from the traversal queue and pushes them onto the update stack
```

<a id="sym-345254"></a>

## UE::UAF::FUpdateTraversalContext::PushUpdateEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 195 · prototype

```
void UE::UAF::FUpdateTraversalContext::PushUpdateEntry(Private::FUpdateEntry * Entry)
```

[Разбор связанной реализации](symbols-0344.md#sym-343992)

Комментарий исходника

```
Pushes an entry onto the update stack
```

<a id="sym-345255"></a>

## UE::UAF::FUpdateTraversalContext::PopUpdateEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 198 · prototype

```
Private::FUpdateEntry * UE::UAF::FUpdateTraversalContext::PopUpdateEntry()
```

[Разбор связанной реализации](symbols-0344.md#sym-343993)

Комментарий исходника

```
Pops an entry from the top of the update stack
```

<a id="sym-345256"></a>

## UE::UAF::FUpdateTraversalContext::PushFreeEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 201 · prototype

```
void UE::UAF::FUpdateTraversalContext::PushFreeEntry(Private::FUpdateEntry * Entry)
```

[Разбор связанной реализации](symbols-0344.md#sym-343994)

Комментарий исходника

```
Pushes an entry onto the free entry stack
```

<a id="sym-345257"></a>

## UE::UAF::FUpdateTraversalContext::GetNewEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 205 · prototype

```
Private::FUpdateEntry * UE::UAF::FUpdateTraversalContext::GetNewEntry(const FWeakTraitPtr & TraitPtr,const FTraitUpdateState & TraitState)
```

[Разбор связанной реализации](symbols-0344.md#sym-343995)

Комментарий исходника

```
Returns a new entry suitable for update queuing
If an entry isn't found in the free stack, a new one is allocated from the memstack
```

<a id="sym-345258"></a>

## UE::UAF::FUpdateTraversalContext::GetNewBookkeepingEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 209 · prototype

```
Private::FUpdateEventBookkeepingEntry * UE::UAF::FUpdateTraversalContext::GetNewBookkeepingEntry(Private::FUpdateEventBookkeepingAction Action,FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0344.md#sym-343996)

Комментарий исходника

```
Returns a new bookkeeping entry suitable for queuing
If an entry isn't found in the free stack, a new one is allocated from the memstack
```

<a id="sym-345259"></a>

## UE::UAF::FUpdateTraversalContext::PushFreeBookkeepingEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 212 · prototype

```
void UE::UAF::FUpdateTraversalContext::PushFreeBookkeepingEntry(Private::FUpdateEventBookkeepingEntry * Entry)
```

[Разбор связанной реализации](symbols-0344.md#sym-343997)

Комментарий исходника

```
Pushes a bookkeeping entry onto the free bookkeeping entry stack
```

<a id="sym-345260"></a>

## UE::UAF::FUpdateTraversalContext::ExecuteBookkeepingActions

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 215 · prototype

```
void UE::UAF::FUpdateTraversalContext::ExecuteBookkeepingActions(Private::FUpdateEventBookkeepingList & BookkeepingList)
```

[Разбор связанной реализации](symbols-0344.md#sym-343990)

Комментарий исходника

```
Executes the event bookkeeping actions and clears the bookkeeping list
```

<a id="sym-345261"></a>

## UE::UAF::FUpdateTraversalQueue::Push

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 256 · prototype

```
void UE::UAF::FUpdateTraversalQueue::Push(const FWeakTraitPtr & ChildPtr,const FTraitUpdateState & ChildTraitState)
```

[Разбор связанной реализации](symbols-0344.md#sym-343999)

Комментарий исходника

```
Queued a child for traversal
Children are processed in the same order they are queued
```

<a id="sym-345262"></a>

## UE::UAF::FUpdateTraversalQueue::FUpdateTraversalQueue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 259 · prototype

```
UE::UAF::FUpdateTraversalQueue::FUpdateTraversalQueue(FUpdateTraversalContext & InTraversalContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-343998)

<a id="sym-345263"></a>

## UE::UAF::IUpdate::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 286 · prototype

```
UE::UAF::IUpdate::DECLARE_ANIM_TRAIT_INTERFACE(IUpdate)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345264"></a>

## UE::UAF::IUpdate::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 292 · prototype

```
UE_API void UE::UAF::IUpdate::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343982)

Комментарий исходника

```
Called before a traits children are updated
```

<a id="sym-345265"></a>

## UE::UAF::IUpdate::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 295 · prototype

```
UE_API void UE::UAF::IUpdate::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343983)

Комментарий исходника

```
Called after a traits children have been updated
```

<a id="sym-345266"></a>

## UE::UAF::IUpdate::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 298 · prototype

```
UE_API const FText & UE::UAF::IUpdate::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345267"></a>

## UE::UAF::IUpdate::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 299 · prototype

```
UE_API const FText & UE::UAF::IUpdate::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343980)

<a id="sym-345268"></a>

## UE::UAF::IUpdateTraversal::DECLARE_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 317 · prototype

```
UE::UAF::IUpdateTraversal::DECLARE_ANIM_TRAIT_INTERFACE(IUpdateTraversal)
```

[Одноимённые определения макроса](macros.md#macro-231)

<a id="sym-345269"></a>

## UE::UAF::IUpdateTraversal::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 323 · prototype

```
UE_API const FText & UE::UAF::IUpdateTraversal::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-345270"></a>

## UE::UAF::IUpdateTraversal::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 324 · prototype

```
UE_API const FText & UE::UAF::IUpdateTraversal::GetDisplayShortName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343985)

<a id="sym-345271"></a>

## UE::UAF::TTraitBinding::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 335 · function

```
void UE::UAF::TTraitBinding::OnBecomeRelevant(FUpdateTraversalContext & Context,const FTraitUpdateState & TraitState) const
```

AST · строки 335–338

```
337 Вызывает GetInterface()->OnBecomeRelevant(Context, *this, TraitState)
```

<a id="sym-345272"></a>

## UE::UAF::TTraitBinding::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 341 · function

```
void UE::UAF::TTraitBinding::PreUpdate(FUpdateTraversalContext & Context,const FTraitUpdateState & TraitState) const
```

AST · строки 341–344

```
343 Вызывает GetInterface()->PreUpdate(Context, *this, TraitState)
```

<a id="sym-345273"></a>

## UE::UAF::TTraitBinding::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 347 · function

```
void UE::UAF::TTraitBinding::PostUpdate(FUpdateTraversalContext & Context,const FTraitUpdateState & TraitState) const
```

AST · строки 347–350

```
349 Вызывает GetInterface()->PostUpdate(Context, *this, TraitState)
```

<a id="sym-345274"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 353 · function

```
const IUpdate * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 353–353

```
353 Возвращает GetInterfaceTyped<IUpdate>()
```

<a id="sym-345275"></a>

## UE::UAF::TTraitBinding::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 363 · function

```
void UE::UAF::TTraitBinding::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 363–366

```
365 Вызывает GetInterface()->QueueChildrenForTraversal(Context, *this, TraitState, TraversalQueue)
```

<a id="sym-345276"></a>

## UE::UAF::TTraitBinding::GetInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 369 · function

```
const IUpdateTraversal * UE::UAF::TTraitBinding::GetInterface() const
```

AST · строки 369–369

```
369 Возвращает GetInterfaceTyped<IUpdateTraversal>()
```

<a id="sym-345277"></a>

## UE::UAF::UpdateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/TraitInterfaces/IUpdate.h, строка 384 · prototype

```
void UE::UAF::UpdateGraph(FUpdateGraphContext & UpdateGraphContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-344000)

Комментарий исходника

```
Updates a sub-graph starting at its root.

For each node:
    - We call PreUpdate on all its traits
    - We update all children
    - We call PostUpdate on all its traits

During our update, we can append new input/output events.

@see IUpdate::PreUpdate, IUpdate::PostUpdate, IHierarchy::GetChildren
```

<a id="sym-345278"></a>

## UE::UAF::FBlendSmootherCoreTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 92 · prototype

```
void UE::UAF::FBlendSmootherCoreTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-345279"></a>

## UE::UAF::FBlendSmootherCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 95 · prototype

```
void UE::UAF::FBlendSmootherCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344140)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-345280"></a>

## UE::UAF::FBlendSmootherCoreTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 98 · prototype

```
float UE::UAF::FBlendSmootherCoreTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344141)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-345281"></a>

## UE::UAF::FBlendSmootherCoreTrait::GetBlendState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 99 · prototype

```
const FAlphaBlend * UE::UAF::FBlendSmootherCoreTrait::GetBlendState(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344142)

<a id="sym-345282"></a>

## UE::UAF::FBlendSmootherCoreTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 100 · prototype

```
void UE::UAF::FBlendSmootherCoreTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344143)

<a id="sym-345283"></a>

## UE::UAF::FBlendSmootherCoreTrait::InitializeInstanceData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 103 · prototype

```
void UE::UAF::FBlendSmootherCoreTrait::InitializeInstanceData(FExecutionContext & Context,const FTraitBinding & Binding,const FSharedData * SharedData,FInstanceData * InstanceData)
```

[Разбор связанной реализации](symbols-0345.md#sym-344144)

Комментарий исходника

```
Internal impl
```

<a id="sym-345284"></a>

## UE::UAF::FBlendSmootherCoreTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 106 · function

```
bool UE::UAF::FBlendSmootherCoreTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-345285"></a>

## UE::UAF::FBlendSmootherTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 123 · prototype

```
float UE::UAF::FBlendSmootherTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344145)

Комментарий исходника

```
ISmoothBlend impl
```

<a id="sym-345286"></a>

## UE::UAF::FBlendSmootherTrait::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 124 · prototype

```
EAlphaBlendOption UE::UAF::FBlendSmootherTrait::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344146)

<a id="sym-345287"></a>

## UE::UAF::FBlendSmootherTrait::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 125 · prototype

```
UCurveFloat * UE::UAF::FBlendSmootherTrait::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344147)

<a id="sym-345288"></a>

## UE::UAF::FBlendSmootherTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/BlendSmoother.h, строка 128 · function

```
bool UE::UAF::FBlendSmootherTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-345289"></a>

## UE::UAF::FDeadBlendingState::Empty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/Inertialization.h, строка 33 · function

```
void UE::UAF::FDeadBlendingState::Empty()
```

AST · строки 33–43

```
35 Вызывает BoneRotationDirections.Empty()
36 Вызывает SourcePose.Empty()
37 Вызывает SourceBoneTranslationVelocities.Empty()
38 Вызывает SourceBoneRotationVelocities.Empty()
39 Вызывает SourceBoneScaleVelocities.Empty()
40 Вызывает SourceBoneTranslationDecayHalfLives.Empty()
41 Вызывает SourceBoneRotationDecayHalfLives.Empty()
42 Вызывает SourceBoneScaleDecayHalfLives.Empty()
```

<a id="sym-345290"></a>

## UE::UAF::FDeadBlendingState::SetNumUninitialized

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/Inertialization.h, строка 45 · function

```
void UE::UAF::FDeadBlendingState::SetNumUninitialized(const int32 NewBoneNum)
```

AST · строки 45–55

```
47 Вызывает BoneRotationDirections.SetNumUninitialized(NewBoneNum)
48 Вызывает SourcePose.SetNumUninitialized(NewBoneNum)
49 Вызывает SourceBoneTranslationVelocities.SetNumUninitialized(NewBoneNum)
50 Вызывает SourceBoneRotationVelocities.SetNumUninitialized(NewBoneNum)
51 Вызывает SourceBoneScaleVelocities.SetNumUninitialized(NewBoneNum)
52 Вызывает SourceBoneTranslationDecayHalfLives.SetNumUninitialized(NewBoneNum)
53 Вызывает SourceBoneRotationDecayHalfLives.SetNumUninitialized(NewBoneNum)
54 Вызывает SourceBoneScaleDecayHalfLives.SetNumUninitialized(NewBoneNum)
```

<a id="sym-345291"></a>

## FAnimNextInertializationRequestEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/Inertialization.h, строка 77 · prototype

```
FAnimNextInertializationRequestEvent::DECLARE_ANIM_TRAIT_EVENT(FAnimNextInertializationRequestEvent,FAnimNextTraitEvent)
```

[Одноимённые определения макроса](macros.md#macro-230)

<a id="sym-345292"></a>

## UE::UAF::FPassthroughBlendTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/PassthroughBlendTrait.h, строка 91 · prototype

```
void UE::UAF::FPassthroughBlendTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-345293"></a>

## UE::UAF::FPassthroughBlendTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/PassthroughBlendTrait.h, строка 95 · prototype

```
void UE::UAF::FPassthroughBlendTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344313)

Комментарий исходника

```
IUpdate
```

<a id="sym-345294"></a>

## UE::UAF::FPassthroughBlendTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/PassthroughBlendTrait.h, строка 96 · prototype

```
void UE::UAF::FPassthroughBlendTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344314)

<a id="sym-345295"></a>

## UE::UAF::FPassthroughBlendTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/PassthroughBlendTrait.h, строка 99 · prototype

```
void UE::UAF::FPassthroughBlendTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344315)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-345296"></a>

## UE::UAF::FPassthroughBlendTrait::ComputeAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Public/Traits/PassthroughBlendTrait.h, строка 101 · prototype

```
float UE::UAF::FPassthroughBlendTrait::ComputeAlphaValue(const EAnimAlphaInputType AlphaInputType,const FPassthroughBlendTraitSharedData * SharedData,FInstanceData * InstanceData,const TTraitBinding<IUpdate> & Binding,float DeltaTime)
```

[Разбор связанной реализации](symbols-0345.md#sym-344317)

<a id="sym-345297"></a>

## UUAFAnimGraphFactory::UUAFAnimGraphFactory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Internal/Graph/AnimNextAnimationGraphFactory.h, строка 14 · prototype

```
UUAFAnimGraphFactory::UUAFAnimGraphFactory()
```

[Разбор связанной реализации](symbols-0346.md#sym-345357)

<a id="sym-345298"></a>

## UUAFAnimGraphFactory::ConfigureProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Internal/Graph/AnimNextAnimationGraphFactory.h, строка 16 · prototype

```
bool UUAFAnimGraphFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0346.md#sym-345358)

<a id="sym-345299"></a>

## UUAFAnimGraphFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Internal/Graph/AnimNextAnimationGraphFactory.h, строка 17 · prototype

```
UObject * UUAFAnimGraphFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0346.md#sym-345359)

<a id="sym-345300"></a>

## UUAFAnimGraphFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Internal/Graph/AnimNextAnimationGraphFactory.h, строка 18 · function

```
UObject * UUAFAnimGraphFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-345301"></a>

## UE::UAF::Editor::FAnimGraphViewportController::OnEnter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimGraphViewportController.cpp, строка 15 · function

```
void UE::UAF::Editor::FAnimGraphViewportController::OnEnter(const FViewportContext & InViewportContext)
```

AST · строки 15–68

```
17 Объявляет — UUAFAnimGraph* Graph = CastChecked<UUAFAnimGraph>(InViewportContext.OutlinerObject);
18 Объявляет — UUAFViewportSceneDescription* UAFViewportSceneDescription = CastChecked<UUAFViewportSceneDescription>(InViewportContext.SceneDescription);
21 Объявляет — TObjectPtr<UUAFSystem> Module = LoadObject<UUAFSystem>(GetTransientPackage(), TEXT("/UAFAnimGraph/Internal/S_SingleGraph.S_SingleGraph"));
23 Объявляет — const TObjectPtr<UWorld> PreviewWorld = InViewportContext.PreviewScene->GetWorld();
25 Объявляет — const auto AddActor = [&](USkeletalMesh* InSkeletalMesh) { AActor* PreviewActor = PreviewWorld->SpawnActor<AActor>(AActor::StaticClass()); check(PreviewActor); USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(PreviewActor); InViewportContext.PreviewScene->AddComponent(SkeletalMeshComponent, FTransform::Identity); PreviewActor->SetRootComponent(SkeletalMeshComponent); SkeletalMeshComponent->SetEnableAnimation(false); SkeletalMeshComponent->SetSkeletalMesh(InSkeletalMesh); UUAFComponent* UAFComponent = NewObject<UUAFComponent>(PreviewActor); PreviewActor->AddInstanceComponent(UAFComponent); UAFComponent->SetAssetInternal(FUAFSystemFactoryAsset_System(Module)); UAFComponent->RegisterComponent(); UAFComponent->InitializeComponent(); check(UAFComponent->SetVariable<TObjectPtr<UObject>>(FAnimNextVariableReference::FromName("Graph", Module), Graph)); PreviewActors.Add(PreviewActor); };
47 Если (UAFViewportSceneDescription->SkeletalMesh)
49   Вызывает AddActor(UAFViewportSceneDescription->SkeletalMesh)
52 Если (UAFViewportSceneDescription->AdditionalMeshes)
54   Цикл — for (int32 MeshIndex = 0; MeshIndex < UAFViewportSceneDescription->AdditionalMeshes->SkeletalMeshes.Num(); ++MeshIndex)
56     Объявляет — const TSoftObjectPtr<USkeletalMesh> SkelMeshSoftPtr = UAFViewportSceneDescription->AdditionalMeshes->SkeletalMeshes[MeshIndex].SkeletalMesh;
58     Если (!SkelMeshSoftPtr.IsNull())
60       Объявляет — USkeletalMesh* SkeletalMesh = SkelMeshSoftPtr.LoadSynchronous();
61       Если (SkeletalMesh)
63         Вызывает AddActor(SkeletalMesh)
```

<a id="sym-345302"></a>

## UE::UAF::Editor::FAnimGraphViewportController::OnEnter::__anon2e203ddf0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimGraphViewportController.cpp, строка 26 · function

```
UE::UAF::Editor::FAnimGraphViewportController::OnEnter::__anon2e203ddf0102(USkeletalMesh* InSkeletalMesh)
```

Лямбда AST · строки 26–45

```
25 Захват лямбды — [&]
27 Объявляет — AActor* PreviewActor = PreviewWorld->SpawnActor<AActor>(AActor::StaticClass());
28 Вызывает check(PreviewActor)
30 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(PreviewActor);
31 Вызывает InViewportContext.PreviewScene->AddComponent(SkeletalMeshComponent, FTransform::Identity)
32 Вызывает PreviewActor->SetRootComponent(SkeletalMeshComponent)
33 Вызывает SkeletalMeshComponent->SetEnableAnimation(false)
34 Вызывает SkeletalMeshComponent->SetSkeletalMesh(InSkeletalMesh)
36 Объявляет — UUAFComponent* UAFComponent = NewObject<UUAFComponent>(PreviewActor);
37 Вызывает PreviewActor->AddInstanceComponent(UAFComponent)
38 Вызывает UAFComponent->SetAssetInternal(FUAFSystemFactoryAsset_System(Module))
39 Вызывает UAFComponent->RegisterComponent()
40 Вызывает UAFComponent->InitializeComponent()
42 Вызывает check(UAFComponent->SetVariable<TObjectPtr<UObject>>(FAnimNextVariableReference::FromName("Graph", Module), Graph))
44 Вызывает PreviewActors.Add(PreviewActor)
```

<a id="sym-345303"></a>

## UE::UAF::Editor::FAnimGraphViewportController::OnExit

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimGraphViewportController.cpp, строка 70 · function

```
void UE::UAF::Editor::FAnimGraphViewportController::OnExit(FAdvancedPreviewScene * PreviewScene)
```

AST · строки 70–88

```
72 Перебор — for (AActor* PreviewActor : PreviewActors)
74   Если (PreviewActor)
76     Если (PreviewScene && PreviewActor->GetRootComponent())
78       Вызывает PreviewScene->RemoveComponent(PreviewActor->GetRootComponent())
81     Вызывает PreviewActor->Destroy()
82     Записывает в PreviewActor значение nullptr
87 Вызывает PreviewActors.Empty()
```

<a id="sym-345304"></a>

## UE::UAF::Editor::FAnimGraphViewportController::OnEnter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimGraphViewportController.h, строка 11 · prototype

```
void UE::UAF::Editor::FAnimGraphViewportController::OnEnter(const FViewportContext & InViewportContext)
```

[Разбор связанной реализации](symbols-0346.md#sym-345301)

<a id="sym-345305"></a>

## UE::UAF::Editor::FAnimGraphViewportController::OnExit

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimGraphViewportController.h, строка 12 · prototype

```
void UE::UAF::Editor::FAnimGraphViewportController::OnExit(FAdvancedPreviewScene * PreviewScene)
```

[Разбор связанной реализации](symbols-0346.md#sym-345303)

<a id="sym-345306"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 70 · function

```
void UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule()
```

AST · строки 70–178

```
72 Записывает в AnimGraphTopLevelAssetPath значение UUAFAnimGraph::StaticClass()->GetClassPathName()
75 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
76 Вызывает SettingsModule.RegisterSettings("Project", "Plugins", "UAFAnimGraph", LOCTEXT("SettingsName", "UAF Anim Graph"), LOCTEXT("SettingsDescription", "Configure options for UAF animation graphs."), GetMutableDefault<UAnimNextAnimGraphSettings>())
81 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
82 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FAnimNextCallFunctionSharedData::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FCallFunctionSharedDataDetails>(); }))
85 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FUAFCallFunctionInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FCallFunctionInfoDetails>(); }))
88 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FAnimNextAnimGraph::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FAnimNextGraphDetails>(); }))
92 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FAnimNextSequenceTraceInfo::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization>(); }))
96 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FAnimNextFactoryParams::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FAnimNextFactoryParamsDetails>(); }))
100 Вызывает PropertyModule.RegisterCustomClassLayout( UUAFGraphNodeTemplate::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([](){ return MakeShared<FGraphNodeTemplateDetails>(); }))
104 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &GAnimNextAnimGraphTraceModule)
105 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GAnimNextModulesTrackCreator)
106 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GSequenceInfoTrackCreator)
109 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { if (GEditor) { GEditor->GetEditorSubsystem<UUAFAssetPreviewFactorySubsystem>()->AddAssetPreviewFactory(MakeShared<FUAFGraphAssetPreviewFactory>()); } })
117 Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
120 Объявляет — Workspace::FObjectDocumentArgs AnimNextAnimationGraphDocumentArgs( Workspace::FOnRedirectWorkspaceContext::CreateLambda([](const Workspace::FWorkspaceDocument& Document) -> UObject* { URigVMEdGraph* EdGraph = nullptr; UUAFAnimGraph* AnimationGraph = CastChecked<UUAFAnimGraph>(Document.GetObject()); UUAFAnimGraph_EditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFAnimGraph_EditorData>(AnimationGraph); UAnimNextAnimationGraphEntry* AnimationGraphEntry = Cast<UAnimNextAnimationGraphEntry>(EditorData->FindEntry(FRigUnit_AnimNextGraphRoot::DefaultEntryPoint)); // Redirect to the inner graph if (ensure(AnimationGraphEntry)) { EdGraph = AnimationGraphEntry->GetEdGraph(); } return EdGraph; }));
137 Вызывает WorkspaceEditorModule.RegisterObjectDocumentType(AnimGraphTopLevelAssetPath, AnimNextAnimationGraphDocumentArgs)
139 Вызывает WorkspaceEditorModule.RegisterViewportControllerFactory(UUAFAnimGraph::StaticClass(), []() { return MakeUnique<FAnimGraphViewportController>(); })
157 Объявляет — const TSharedPtr<FAnimNextAnimationGraphItemDetails> AssetItemDetails = MakeShared<FAnimNextAnimationGraphItemDetails>();
158 Вызывает WorkspaceEditorModule.RegisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextAnimationGraphOutlinerData::StaticStruct()->GetFName()), AssetItemDetails)
160 Объявляет — IAnimNextEditorModule& AnimNextEditorModule = FModuleManager::LoadModuleChecked<IAnimNextEditorModule>("UAFEditor");
161 Вызывает AnimNextEditorModule.AddWorkspaceSupportedAssetClass(UUAFAnimGraph::StaticClass()->GetClassPathName())
162 Записывает в CollectMenuActionsDelegateHandle значение AnimNextEditorModule.RegisterGraphMenuActionsProvider(IAnimNextEditorModule::FOnCollectGraphMenuActionsDelegate::CreateStatic(CollectContextMenuActions))
164 Записывает в TraitStackEditor значение MakeShared<FTraitStackEditor>()
165 Вызывает IModularFeatures::Get().RegisterModularFeature(ITraitStackEditor::ModularFeatureName, TraitStackEditor.Get())
167 Записывает в AnimNextGraphPanelNodeFactory значение MakeShared<FAnimNextGraphPanelNodeFactory>()
168 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(AnimNextGraphPanelNodeFactory)
170 Записывает в AnimNextGraphPanelPinFactory значение MakeShared<FAnimNextGraphPanelPinFactory>()
171 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(AnimNextGraphPanelPinFactory)
173 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
174 Объявляет — TArray<FPersonaModule::FOnCustomizeMeshDetails>& CustomizeMeshDetailsDelegates = PersonaModule.GetCustomizeMeshDetailsDelegates();
175 Вызывает CustomizeMeshDetailsDelegates.Add(FPersonaModule::FOnCustomizeMeshDetails::CreateStatic(&FPostProcessAnimationCustomization::OnCustomizeMeshDetails))
177 Вызывает FAnimationGraphMenuExtensions::RegisterMenus()
```

<a id="sym-345307"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 84 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0202
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает MakeShared<FCallFunctionSharedDataDetails>()
```

<a id="sym-345308"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 87 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0302
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает MakeShared<FCallFunctionInfoDetails>()
```

<a id="sym-345309"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 90 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0402
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает MakeShared<FAnimNextGraphDetails>()
```

<a id="sym-345310"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 94 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0502
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает MakeShared<UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization>()
```

<a id="sym-345311"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 98 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0602
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает MakeShared<FAnimNextFactoryParamsDetails>()
```

<a id="sym-345312"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 102 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0702()
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает MakeShared<FGraphNodeTemplateDetails>()
```

<a id="sym-345313"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 110 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0802()
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — []
111 Если (GEditor)
113   Вызывает GEditor->GetEditorSubsystem<UUAFAssetPreviewFactorySubsystem>()->AddAssetPreviewFactory(MakeShared<FUAFGraphAssetPreviewFactory>())
```

<a id="sym-345314"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 122 · function

```
UObject * UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0902(const Workspace::FWorkspaceDocument& Document)
```

Лямбда AST · строки 122–135

```
121 Захват лямбды — []
123 Объявляет — URigVMEdGraph* EdGraph = nullptr;
125 Объявляет — UUAFAnimGraph* AnimationGraph = CastChecked<UUAFAnimGraph>(Document.GetObject());
126 Объявляет — UUAFAnimGraph_EditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFAnimGraph_EditorData>(AnimationGraph);
128 Объявляет — UAnimNextAnimationGraphEntry* AnimationGraphEntry = Cast<UAnimNextAnimationGraphEntry>(EditorData->FindEntry(FRigUnit_AnimNextGraphRoot::DefaultEntryPoint));
130 Если (ensure(AnimationGraphEntry))
132   Записывает в EdGraph значение AnimationGraphEntry->GetEdGraph()
134 Возвращает EdGraph
```

<a id="sym-345315"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 140 · function

```
UE::UAF::Editor::FAnimNextAnimGraphEditorModule::StartupModule::__anon00541f2c0a02()
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — []
141 Возвращает MakeUnique<FAnimGraphViewportController>()
```

<a id="sym-345316"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::ShutdownModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 180 · function

```
void UE::UAF::Editor::FAnimNextAnimGraphEditorModule::ShutdownModule()
```

AST · строки 180–223

```
182 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
184   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "UAFAnimGraph")
187 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &GAnimNextAnimGraphTraceModule)
188 Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GAnimNextModulesTrackCreator)
190 Если (FModuleManager::Get().IsModuleLoaded("WorkspaceEditor"))
192   Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
193   Вызывает WorkspaceEditorModule.UnregisterObjectDocumentType(AnimGraphTopLevelAssetPath)
194   Если (UObjectInitialized())
196     Вызывает WorkspaceEditorModule.UnregisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextAnimationGraphOutlinerData::StaticStruct()->GetFName()))
197     Вызывает WorkspaceEditorModule.UnregisterViewportControllerFactory(UUAFAnimGraph::StaticClass())
201 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
203   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
204   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimNextCallFunctionSharedData")
205   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimNextAnimGraph")
206   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimNextFactoryParamsDetails")
207   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimNextSequenceTraceInfo")
208   Вызывает PropertyModule.UnregisterCustomClassLayout("UAFGraphNodeTemplate")
211 Вызывает IModularFeatures::Get().UnregisterModularFeature(ITraitStackEditor::ModularFeatureName, TraitStackEditor.Get())
212 Вызывает TraitStackEditor.Reset()
214 Если (IAnimNextEditorModule* AnimNextEditorModule = FModuleManager::GetModulePtr<IAnimNextEditorModule>("UAFEditor"))
216   Вызывает AnimNextEditorModule->UnregisterGraphMenuActionsProvider(CollectMenuActionsDelegateHandle)
219 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(AnimNextGraphPanelNodeFactory)
220 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(AnimNextGraphPanelPinFactory)
222 Вызывает FAnimationGraphMenuExtensions::UnregisterMenus()
```

<a id="sym-345317"></a>

## UE::UAF::Editor::FAnimNextAnimGraphEditorModule::CollectContextMenuActions

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 225 · function

```
void UE::UAF::Editor::FAnimNextAnimGraphEditorModule::CollectContextMenuActions(const TWeakPtr<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditorWeak,FGraphContextMenuBuilder & InContextMenuBuilder,const FActionMenuContextData & ActionMenuContextData)
```

AST · строки 225–253

```
227 Если (const URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(InContextMenuBuilder.CurrentGraph))
229   Если (RigVMEdGraph->GetModel()->GetSchemaClass() == UAnimNextAnimationGraphSchema::StaticClass())
231     Перебор — for (const TPair<FTopLevelAssetPath, UE::UAF::FGraphNodeTemplateInfo>& TemplatePair : UE::UAF::FGraphNodeTemplateRegistry::GetAllTemplates())
233       Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_AddTemplateNode>(TemplatePair.Value))
236   Иначе
236     Если (RigVMEdGraph->GetModel()->GetSchemaClass() == UAnimNextEventGraphSchema::StaticClass())
238       Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_NotifyEvent>())
243 Объявляет — UScriptStruct* Struct = FRigUnit_AnimNextTraitStack::StaticStruct();
244 Объявляет — const FString FunctionName = FString::Printf(TEXT("%s::%s"), *Struct->GetStructCPPName(), *FRigVMStruct::ExecuteName.ToString());
245 Объявляет — const FRigVMFunction* Function = FRigVMRegistry::Get().FindFunction(*FunctionName);
246 Если (ensure(Function != nullptr))
248   Если (ActionMenuContextData.RigVMSchema != nullptr && ActionMenuContextData.RigVMSchema->SupportsUnitFunction(ActionMenuContextData.RigVMController, Function))
250     Вызывает UE::UAF::Editor::FUtils::AddSchemaRigUnitAction(UAnimNextTraitStackUnitNode::StaticClass(), Struct, *Function, InContextMenuBuilder)
```

<a id="sym-345318"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AnimNextAnimGraphEditorModule.cpp, строка 274 · prototype

```
IMPLEMENT_MODULE(UE::UAF::Editor::FAnimNextAnimGraphEditorModule,UAFAnimGraphEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-345319"></a>

## UE::UAF::Editor::FUAFGraphAssetPreviewFactory::CreateAssetPreviewWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.cpp, строка 24 · function

```
TSharedRef<IUAFAssetPreview> UE::UAF::Editor::FUAFGraphAssetPreviewFactory::CreateAssetPreviewWidget(TSharedPtr<FAssetEditorToolkit> InAssetEditorToolkit,const FAssetData & InAssetData) const
```

Возвращает результат SNew с аргументами SUAFGraphAssetPreview, InAssetEditorToolkit, InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает SNew(SUAFGraphAssetPreview, InAssetEditorToolkit, InAssetData)
```

<a id="sym-345320"></a>

## UE::UAF::Editor::FUAFGraphAssetPreviewFactory::GetPreviewType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.cpp, строка 29 · function

```
const UStruct * UE::UAF::Editor::FUAFGraphAssetPreviewFactory::GetPreviewType() const
```

Возвращает результат UUAFAnimGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UUAFAnimGraph::StaticClass()
```

<a id="sym-345321"></a>

## UE::UAF::Editor::SUAFGraphAssetPreview::GetAssetPreviewType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.cpp, строка 38 · function

```
const UStruct * UE::UAF::Editor::SUAFGraphAssetPreview::GetAssetPreviewType() const
```

Возвращает результат UUAFAnimGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает UUAFAnimGraph::StaticClass()
```

<a id="sym-345322"></a>

## UE::UAF::Editor::SUAFGraphAssetPreview::OnSameTypeAssetSelected

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.cpp, строка 43 · function

```
bool UE::UAF::Editor::SUAFGraphAssetPreview::OnSameTypeAssetSelected(const FAssetData & InAssetData)
```

AST · строки 43–60

```
45 Объявляет — bool bAssetValidForPreview = false;
47 Объявляет — UUAFAnimGraph* Graph = Cast<UUAFAnimGraph>(CachedCurrentAssetData.GetAsset());
48 Если (Graph && UAFComponent && UAFSceneDescription && UAFSceneDescription->SkeletalMesh )
53   Объявляет — const UUAFSystem* Module = UAFComponent->GetSystemReference().GetSystem();
54   Вызывает check(UAFComponent->SetVariable<TObjectPtr<UObject>>(FAnimNextVariableReference::FromName("Graph", Module), Graph))
55   Записывает в bAssetValidForPreview значение true
58 Вызывает ViewportWidget->SetVisibility(bAssetValidForPreview ? EVisibility::Visible : EVisibility::Hidden)
59 Возвращает bAssetValidForPreview
```

<a id="sym-345323"></a>

## UE::UAF::Editor::SUAFGraphAssetPreview::OnCustomizePreviewScene

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.cpp, строка 62 · function

```
void UE::UAF::Editor::SUAFGraphAssetPreview::OnCustomizePreviewScene(FAdvancedPreviewScene & InPreviewScene,FEditorViewportClient & InEditorViewportClient)
```

AST · строки 62–106

```
67 Объявляет — TObjectPtr<UUAFSystem> Module = LoadObject<UUAFSystem>(GetTransientPackage(), TEXT("/UAFAnimGraph/Internal/S_SingleGraph.S_SingleGraph"));
69 Объявляет — auto AddActor = [&](USkeletalMesh* InSkeletalMesh) { AActor* PreviewActor = PreviewScene->GetWorld()->SpawnActor<AActor>(AActor::StaticClass()); check(PreviewActor); PreviewComponent = NewObject<USkeletalMeshComponent>(PreviewActor); // PreviewComponent->VisibilityBasedAnimTickOption = EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones; PreviewScene->AddComponent(PreviewComponent, FTransform::Identity); PreviewActor->SetRootComponent(PreviewComponent); PreviewComponent->SetEnableAnimation(false); PreviewComponent->SetSkeletalMesh(InSkeletalMesh); UAFComponent = NewObject<UUAFComponent>(PreviewActor); PreviewActor->AddInstanceComponent(UAFComponent); UAFComponent->SetAssetFromObject(Module); UAFComponent->RegisterComponent(); UAFComponent->InitializeComponent(); };
88 Если (TSharedPtr<FAssetEditorToolkit> OwningEditor = AssetEditorToolkitPtr.Pin())
90   Объявляет — using namespace UE::Workspace;
92   Если (OwningEditor->GetToolkitFName() == IWorkspaceEditor::GetWorkspaceEditorToolkitName())
94     Объявляет — TSharedPtr<IWorkspaceEditor> OwningWorkspaceEditor = StaticCastSharedPtr<IWorkspaceEditor>(OwningEditor);
95     Если (UUAFViewportSceneDescription* WorkspaceSceneDescription = Cast<UUAFViewportSceneDescription>(OwningWorkspaceEditor->GetSceneDescription()))
97       Записывает в UAFSceneDescription значение WorkspaceSceneDescription
102 Если (UAFSceneDescription && UAFSceneDescription->SkeletalMesh)
104   Вызывает AddActor(UAFSceneDescription->SkeletalMesh)
```

<a id="sym-345324"></a>

## UE::UAF::Editor::SUAFGraphAssetPreview::OnCustomizePreviewScene::__anon87181e450102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.cpp, строка 70 · function

```
UE::UAF::Editor::SUAFGraphAssetPreview::OnCustomizePreviewScene::__anon87181e450102(USkeletalMesh* InSkeletalMesh)
```

Лямбда AST · строки 70–86

```
69 Захват лямбды — [&]
71 Объявляет — AActor* PreviewActor = PreviewScene->GetWorld()->SpawnActor<AActor>(AActor::StaticClass());
72 Вызывает check(PreviewActor)
74 Записывает в PreviewComponent значение NewObject<USkeletalMeshComponent>(PreviewActor)
76 Вызывает PreviewScene->AddComponent(PreviewComponent, FTransform::Identity)
77 Вызывает PreviewActor->SetRootComponent(PreviewComponent)
78 Вызывает PreviewComponent->SetEnableAnimation(false)
79 Вызывает PreviewComponent->SetSkeletalMesh(InSkeletalMesh)
81 Записывает в UAFComponent значение NewObject<UUAFComponent>(PreviewActor)
82 Вызывает PreviewActor->AddInstanceComponent(UAFComponent)
83 Вызывает UAFComponent->SetAssetFromObject(Module)
84 Вызывает UAFComponent->RegisterComponent()
85 Вызывает UAFComponent->InitializeComponent()
```

<a id="sym-345325"></a>

## UE::UAF::Editor::FUAFGraphAssetPreviewFactory::CreateAssetPreviewWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.h, строка 28 · prototype

```
TSharedRef<IUAFAssetPreview> UE::UAF::Editor::FUAFGraphAssetPreviewFactory::CreateAssetPreviewWidget(TSharedPtr<FAssetEditorToolkit> InAssetEditorToolkit,const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345319)

Комментарий исходника

```
~ Begin FUAFAssetPreviewFactory Interface
```

<a id="sym-345326"></a>

## UE::UAF::Editor::FUAFGraphAssetPreviewFactory::GetPreviewType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.h, строка 29 · prototype

```
const UStruct * UE::UAF::Editor::FUAFGraphAssetPreviewFactory::GetPreviewType() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345320)

<a id="sym-345327"></a>

## UE::UAF::Editor::SUAFGraphAssetPreview::GetAssetPreviewType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.h, строка 44 · prototype

```
const UStruct * UE::UAF::Editor::SUAFGraphAssetPreview::GetAssetPreviewType() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345321)

Комментарий исходника

```
~ Begin IUAFAssetPreview Interface
```

<a id="sym-345328"></a>

## UE::UAF::Editor::SUAFGraphAssetPreview::OnSameTypeAssetSelected

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.h, строка 50 · prototype

```
bool UE::UAF::Editor::SUAFGraphAssetPreview::OnSameTypeAssetSelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345322)

Комментарий исходника

```
~ Begin IUAFAssetPreview Interface
```

<a id="sym-345329"></a>

## UE::UAF::Editor::SUAFGraphAssetPreview::OnCustomizePreviewScene

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/AssetPreview/UAFGraphAssetPreview.h, строка 54 · prototype

```
void UE::UAF::Editor::SUAFGraphAssetPreview::OnCustomizePreviewScene(FAdvancedPreviewScene & InPreviewScene,FEditorViewportClient & InEditorViewportClient)
```

[Разбор связанной реализации](symbols-0346.md#sym-345323)

Комментарий исходника

```
~ Begin IUAFAssetViewportPreview Interface
```

<a id="sym-345330"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 35 · function

```
void UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-345331"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 39 · function

```
void UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 39–333

```
41 Объявляет — TSharedPtr<IPropertyHandle> BuilderHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextFactoryParams, Builder));
42 Вызывает BuilderHandle->MarkHiddenByCustomization()
44 Объявляет — TSharedPtr<IPropertyHandle> StacksHandle = BuilderHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilder, Stacks));
45 Объявляет — TSharedPtr<IPropertyHandle> StackHandle = StacksHandle->GetChildHandle(0);
46 Если (StackHandle.IsValid())
48   Записывает в TraitDescsHandle значение StackHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilderTraitStackDesc, TraitDescs))
51 Объявляет — bool bIsInvalidOrAnimGraph = false;
54 Объявляет — TOptional<FAnimNextFactoryParams> CommonDefaults;
56 Объявляет — TSet<const UScriptStruct*> AddedStructs;
58 Если (TraitDescsHandle.IsValid())
61   Объявляет — TSet<const UScriptStruct*> CommonStructs;
62   Вызывает TraitDescsHandle->EnumerateRawData([&CommonStructs](void* RawData, const int32 DataIndex, const int32 NumDatas) { TArray<FAnimNextSimpleAnimGraphBuilderTraitDesc>* TraitDescs = static_cast<TArray<FAnimNextSimpleAnimGraphBuilderTraitDesc>*>(RawData); if (CommonStructs.IsEmpty()) { for (const FAnimNextSimpleAnimGraphBuilderTraitDesc& TraitDesc : *TraitDescs) { CommonStructs.Add(TraitDesc.TraitData.GetScriptStruct()); } } else { for (auto It = CommonStructs.CreateIterator(); It; ++It) { const UScriptStruct* CommonStruct = *It; if (!TraitDescs->ContainsByPredicate([CommonStruct](const FAnimNextSimpleAnimGraphBuilderTraitDesc& InTraitDesc){ return CommonStruct == InTraitDesc.TraitData.GetScriptStruct(); })) { It.RemoveCurrent(); } } } return true; })
87   Если (CommonStructs.IsEmpty())
89     Завершает вызов без значения
93   Объявляет — uint32 NumChildren = 0;
94   Если (TraitDescsHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
96     Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
98       Объявляет — TSharedRef<IPropertyHandle> TraitDescHandle = TraitDescsHandle->GetChildHandle(ChildIndex).ToSharedRef();
99       Объявляет — TOptional<const UScriptStruct*> CommonType;
100       Вызывает TraitDescHandle->EnumerateRawData([&CommonType](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData); if (!CommonType.IsSet()) { CommonType = TraitDesc->TraitData.GetScriptStruct(); } else if (CommonType.GetValue() != TraitDesc->TraitData.GetScriptStruct()) { CommonType.Reset(); return false; } return true; })
115       Если (CommonType.IsSet() && CommonStructs.Contains(CommonType.GetValue()))
117         Вызывает AddedStructs.Add(CommonType.GetValue())
119         Объявляет — const FName UniqueName(TraitDescHandle->GetPropertyPath());
120         Объявляет — TSharedPtr<IPropertyHandle> InstancedStructHandle = TraitDescHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilderTraitDesc, TraitData));
121         Вызывает check(InstancedStructHandle.IsValid())
122         Объявляет — TSharedPtr<FInstancedStructProvider> StructProvider = MakeShared<FInstancedStructProvider>(InstancedStructHandle);
124         Если (StructProvider->GetBaseStructure() == nullptr)
126           Переходит к следующей итерации — continue;
129         Объявляет — IDetailPropertyRow* Row = InChildBuilder.AddChildStructure(InstancedStructHandle.ToSharedRef(), StructProvider, UniqueName);
130         Объявляет — FDetailWidgetRow& CustomWidget = Row->CustomWidget(true);
132         Операция — CustomWidget .NameContent() [ SNew(SBorder) .Padding(FMargin(6.0f, 2.0f)) .BorderImage(FUAFStyle::Get().GetBrush("AnimNext.TraitDetails.Background")) [ SNew(STextBlock) .TextStyle(FUAFStyle::Get(), "AnimNext.TraitDetails.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(CommonType.GetValue()->GetDisplayNameText()) ] ]
146         Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
147         Объявляет — const FTrait* Trait = TraitRegistry.Find(CommonType.GetValue());
148         Если (Trait)
151           Если (Trait->GetTraitMode() == ETraitMode::Additive)
153             Операция — CustomWidget .ValueContent() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EnableOptionalTrait", "Enable/disable this optional trait")) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([ChildIndex, WeakTraitDescsHandle = TWeakPtr<IPropertyHandle>(TraitDescsHandle), WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)](ECheckBoxState InState) { TSharedPtr<IPropertyHandle> PinnedTraitDescsHandle = WeakTraitDescsHandle.Pin(); TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin(); if (PinnedTraitDescsHandle.IsValid() && PinnedPropertyHandle.IsValid()) { PinnedTraitDescsHandle->AsArray()->DeleteItem(ChildIndex); PinnedPropertyHandle->RequestRebuildChildren(); } }) ]
177 Если (CommonDefaults.IsSet() && CommonDefaults.GetValue().Builder.GetNumStacks() > 0)
180   Перебор — for (const FAnimNextSimpleAnimGraphBuilderTraitDesc& DefaultDesc : CommonDefaults.GetValue().Builder.Stacks[0].TraitDescs)
182     Если (!AddedStructs.Contains(DefaultDesc.TraitData.GetScriptStruct()))
184       Операция — InChildBuilder.AddCustomRow(DefaultDesc.TraitData.GetScriptStruct()->GetDisplayNameText()) .NameContent() [ SNew(SBorder) .Padding(FMargin(6.0f, 2.0f)) .BorderImage(FUAFStyle::Get().GetBrush("AnimNext.TraitDetails.Background")) [ SNew(STextBlock) .TextStyle(FUAFStyle::Get(), "AnimNext.TraitDetails.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(DefaultDesc.TraitData.GetScriptStruct()->GetDisplayNameText()) ] ] .ValueContent() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EnableOptionalTrait", "Enable/disable this optional trait")) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([DefaultDesc, WeakTraitDescsHandle = TWeakPtr<IPropertyHandle>(TraitDescsHandle), WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)](ECheckBoxState InState) { TSharedPtr<IPropertyHandle> PinnedTraitDescsHandle = WeakTraitDescsHandle.Pin(); TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin(); if (PinnedTraitDescsHandle.IsValid() && PinnedPropertyHandle.IsValid()) { FScopedTransaction Transaction(LOCTEXT("Enable Trait","Enable Trait")); TSharedPtr<IPropertyHandleArray> ArrayHandle = PinnedTraitDescsHandle->AsArray(); FPropertyHandleItemAddResult Result = ArrayHandle->AddItem(); TSharedPtr<IPropertyHandle> NewEntryHandle = PinnedTraitDescsHandle->GetChildHandle(Result.GetIndex()); NewEntryHandle->EnumerateRawData([&DefaultDesc](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData); *TraitDesc = DefaultDesc; return true; }); PinnedPropertyHandle->RequestRebuildChildren(); } }) ]
227 Если (!bIsInvalidOrAnimGraph)
230   Операция — InChildBuilder.AddCustomRow(LOCTEXT("AddTraitWidget", "Add Trait")) .NameContent() [ SNew(SComboButton) .ToolTipText(LOCTEXT("AddTraitTooltip", "Add a trait to modify how this asset is played")) .HasDownArrow(false) .ComboButtonStyle(FUAFStyle::Get(), "AnimNext.TraitDetails.AddButton") .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 3.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Plus")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 2.0f) [ SNew(STextBlock) .TextStyle(FUAFStyle::Get(), "AnimNext.TraitDetails.Label") .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("AddTraitButton", "Add")) ] ] .OnGetMenuContent_Lambda([WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]() { FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->HasMetaData(TEXT("Hidden"))) { return false; } if (!InStruct->IsChildOf(FAnimNextTraitSharedData::StaticStruct())) { return false; } const FTraitRegistry& TraitRegistry = FTraitRegistry::Get(); const FTrait* Trait = TraitRegistry.Find(InStruct); return Trait && Trait->GetTraitMode() == ETraitMode::Additive; } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }; FStructViewerInitializationOptions Options; Options.StructFilter = MakeShared<FStructFilter>(); Options.Mode = EStructViewerMode::StructPicker; Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.bShowNoneOption = false; return SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([WeakPropertyHandle](const UScriptStruct* InStruct) { TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin(); if (PinnedPropertyHandle.IsValid()) { FScopedTransaction Transaction(LOCTEXT("Add Trait", "Add Trait")); TSharedPtr<IPropertyHandle> BuilderHandle = PinnedPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextFactoryParams, Builder)); TSharedPtr<IPropertyHandle> StacksHandle = BuilderHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilder, Stacks)); TSharedPtr<IPropertyHandle> StackHandle = StacksHandle->GetChildHandle(0); if (!StackHandle.IsValid()) { StacksHandle->AsArray()->AddItem(); StackHandle = StacksHandle->GetChildHandle(0); } TSharedPtr<IPropertyHandle> TraitDescsHandle = StackHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilderTraitStackDesc, TraitDescs)); TSharedPtr<IPropertyHandleArray> ArrayHandle = TraitDescsHandle->AsArray(); FPropertyHandleItemAddResult Result = ArrayHandle->AddItem(); TSharedPtr<IPropertyHandle> NewEntryHandle = TraitDescsHandle->GetChildHandle(Result.GetIndex()); NewEntryHandle->EnumerateRawData([InStruct](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData); TraitDesc->TraitData.InitializeAsScriptStruct(InStruct); return true; }); PinnedPropertyHandle->RequestRebuildChildren(); } })) ]; }) ]
```

<a id="sym-345332"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 63 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910102(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 63–84

```
62 Захват лямбды — [&CommonStructs]
64 Объявляет — TArray<FAnimNextSimpleAnimGraphBuilderTraitDesc>* TraitDescs = static_cast<TArray<FAnimNextSimpleAnimGraphBuilderTraitDesc>*>(RawData);
65 Если (CommonStructs.IsEmpty())
67   Перебор — for (const FAnimNextSimpleAnimGraphBuilderTraitDesc& TraitDesc : *TraitDescs)
69     Вызывает CommonStructs.Add(TraitDesc.TraitData.GetScriptStruct())
72 Иначе
74   Цикл — for (auto It = CommonStructs.CreateIterator(); It; ++It)
76     Объявляет — const UScriptStruct* CommonStruct = *It;
77     Если (!TraitDescs->ContainsByPredicate([CommonStruct](const FAnimNextSimpleAnimGraphBuilderTraitDesc& InTraitDesc){ return CommonStruct == InTraitDesc.TraitData.GetScriptStruct(); }))
79       Вызывает It.RemoveCurrent()
83 Возвращает true
```

<a id="sym-345333"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910102::__anonfe88ea910202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 77 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910102::__anonfe88ea910202(const FAnimNextSimpleAnimGraphBuilderTraitDesc& InTraitDesc)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [CommonStruct]
77 Возвращает CommonStruct == InTraitDesc.TraitData.GetScriptStruct()
```

<a id="sym-345334"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 101 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910302(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 101–113

```
100 Захват лямбды — [&CommonType]
102 Объявляет — FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData);
103 Если (!CommonType.IsSet())
105   Записывает в CommonType значение TraitDesc->TraitData.GetScriptStruct()
107 Иначе
107   Если (CommonType.GetValue() != TraitDesc->TraitData.GetScriptStruct())
109     Вызывает CommonType.Reset()
110     Возвращает false
112 Возвращает true
```

<a id="sym-345335"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 160 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910402(ECheckBoxState InState)
```

Лямбда AST · строки 160–168

```
159 Захват лямбды — [ChildIndex, WeakTraitDescsHandle = TWeakPtr<IPropertyHandle>(TraitDescsHandle), WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
161 Объявляет — TSharedPtr<IPropertyHandle> PinnedTraitDescsHandle = WeakTraitDescsHandle.Pin();
162 Объявляет — TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin();
163 Если (PinnedTraitDescsHandle.IsValid() && PinnedPropertyHandle.IsValid())
165   Вызывает PinnedTraitDescsHandle->AsArray()->DeleteItem(ChildIndex)
166   Вызывает PinnedPropertyHandle->RequestRebuildChildren()
```

<a id="sym-345336"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 203 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910502(ECheckBoxState InState)
```

Лямбда AST · строки 203–221

```
202 Захват лямбды — [DefaultDesc, WeakTraitDescsHandle = TWeakPtr<IPropertyHandle>(TraitDescsHandle), WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
204 Объявляет — TSharedPtr<IPropertyHandle> PinnedTraitDescsHandle = WeakTraitDescsHandle.Pin();
205 Объявляет — TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin();
206 Если (PinnedTraitDescsHandle.IsValid() && PinnedPropertyHandle.IsValid())
208   Объявляет — FScopedTransaction Transaction(LOCTEXT("Enable Trait","Enable Trait"));
210   Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PinnedTraitDescsHandle->AsArray();
211   Объявляет — FPropertyHandleItemAddResult Result = ArrayHandle->AddItem();
212   Объявляет — TSharedPtr<IPropertyHandle> NewEntryHandle = PinnedTraitDescsHandle->GetChildHandle(Result.GetIndex());
213   Вызывает NewEntryHandle->EnumerateRawData([&DefaultDesc](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData); *TraitDesc = DefaultDesc; return true; })
219   Вызывает PinnedPropertyHandle->RequestRebuildChildren()
```

<a id="sym-345337"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910502::__anonfe88ea910602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 214 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910502::__anonfe88ea910602(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 214–218

```
213 Захват лямбды — [&DefaultDesc]
215 Объявляет — FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData);
216 Записывает в *TraitDesc значение DefaultDesc
217 Возвращает true
```

<a id="sym-345338"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 260 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702()
```

Лямбда AST · строки 260–330

```
259 Захват лямбды — [WeakPropertyHandle = TWeakPtr<IPropertyHandle>(InPropertyHandle)]
261 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
263 Операция — class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->HasMetaData(TEXT("Hidden"))) { return false; } if (!InStruct->IsChildOf(FAnimNextTraitSharedData::StaticStruct())) { return false; } const FTraitRegistry& TraitRegistry = FTraitRegistry::Get(); const FTrait* Trait = TraitRegistry.Find(InStruct); return Trait && Trait->GetTraitMode() == ETraitMode::Additive; } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }
289 Объявляет — FStructViewerInitializationOptions Options;
290 Записывает в Options.StructFilter значение MakeShared<FStructFilter>()
291 Записывает в Options.Mode значение EStructViewerMode::StructPicker
292 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
293 Записывает в Options.bShowNoneOption значение false
295 Возвращает SNew(SBox) .WidthOverride(400.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([WeakPropertyHandle](const UScriptStruct* InStruct) { TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin(); if (PinnedPropertyHandle.IsValid()) { FScopedTransaction Transaction(LOCTEXT("Add Trait", "Add Trait")); TSharedPtr<IPropertyHandle> BuilderHandle = PinnedPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextFactoryParams, Builder)); TSharedPtr<IPropertyHandle> StacksHandle = BuilderHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilder, Stacks)); TSharedPtr<IPropertyHandle> StackHandle = StacksHandle->GetChildHandle(0); if (!StackHandle.IsValid()) { StacksHandle->AsArray()->AddItem(); StackHandle = StacksHandle->GetChildHandle(0); } TSharedPtr<IPropertyHandle> TraitDescsHandle = StackHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilderTraitStackDesc, TraitDescs)); TSharedPtr<IPropertyHandleArray> ArrayHandle = TraitDescsHandle->AsArray(); FPropertyHandleItemAddResult Result = ArrayHandle->AddItem(); TSharedPtr<IPropertyHandle> NewEntryHandle = TraitDescsHandle->GetChildHandle(Result.GetIndex()); NewEntryHandle->EnumerateRawData([InStruct](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData); TraitDesc->TraitData.InitializeAsScriptStruct(InStruct); return true; }); PinnedPropertyHandle->RequestRebuildChildren(); } })) ]
```

<a id="sym-345339"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::FStructFilter::IsStructAllowed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 266 · function

```
bool UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::FStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 266–281

```
268 Если (InStruct->HasMetaData(TEXT("Hidden")))
270   Возвращает false
273 Если (!InStruct->IsChildOf(FAnimNextTraitSharedData::StaticStruct()))
275   Возвращает false
278 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
279 Объявляет — const FTrait* Trait = TraitRegistry.Find(InStruct);
280 Возвращает Trait && Trait->GetTraitMode() == ETraitMode::Additive
```

<a id="sym-345340"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::FStructFilter::IsUnloadedStructAllowed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 283 · function

```
bool UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::FStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 283–286

```
285 Возвращает false
```

<a id="sym-345341"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::__anonfe88ea910802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 301 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::__anonfe88ea910802(const UScriptStruct* InStruct)
```

Лямбда AST · строки 301–328

```
300 Захват лямбды — [WeakPropertyHandle]
302 Объявляет — TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin();
303 Если (PinnedPropertyHandle.IsValid())
305   Объявляет — FScopedTransaction Transaction(LOCTEXT("Add Trait", "Add Trait"));
307   Объявляет — TSharedPtr<IPropertyHandle> BuilderHandle = PinnedPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextFactoryParams, Builder));
308   Объявляет — TSharedPtr<IPropertyHandle> StacksHandle = BuilderHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilder, Stacks));
309   Объявляет — TSharedPtr<IPropertyHandle> StackHandle = StacksHandle->GetChildHandle(0);
310   Если (!StackHandle.IsValid())
312     Вызывает StacksHandle->AsArray()->AddItem()
313     Записывает в StackHandle значение StacksHandle->GetChildHandle(0)
316   Объявляет — TSharedPtr<IPropertyHandle> TraitDescsHandle = StackHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSimpleAnimGraphBuilderTraitStackDesc, TraitDescs));
317   Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = TraitDescsHandle->AsArray();
318   Объявляет — FPropertyHandleItemAddResult Result = ArrayHandle->AddItem();
319   Объявляет — TSharedPtr<IPropertyHandle> NewEntryHandle = TraitDescsHandle->GetChildHandle(Result.GetIndex());
320   Вызывает NewEntryHandle->EnumerateRawData([InStruct](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData); TraitDesc->TraitData.InitializeAsScriptStruct(InStruct); return true; })
326   Вызывает PinnedPropertyHandle->RequestRebuildChildren()
```

<a id="sym-345342"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::__anonfe88ea910802::__anonfe88ea910902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.cpp, строка 321 · function

```
UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren::__anonfe88ea910702::__anonfe88ea910802::__anonfe88ea910902(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 321–325

```
320 Захват лямбды — [InStruct]
322 Объявляет — FAnimNextSimpleAnimGraphBuilderTraitDesc* TraitDesc = static_cast<FAnimNextSimpleAnimGraphBuilderTraitDesc*>(RawData);
323 Вызывает TraitDesc->TraitData.InitializeAsScriptStruct(InStruct)
324 Возвращает true
```

<a id="sym-345343"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.h, строка 13 · prototype

```
void UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345330)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-345344"></a>

## UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Factory/AnimNextFactoryParamsDetails.h, строка 14 · prototype

```
void UE::UAF::Editor::FAnimNextFactoryParamsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345331)

<a id="sym-345345"></a>

## UAssetDefinition_AnimNextAnimationGraphEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimGraphEntryAssetDefinitions.cpp, строка 9 · function

```
FText UAssetDefinition_AnimNextAnimationGraphEntry::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 9–13

```
11 Объявляет — UUAFRigVMAssetEntry* Parameter = CastChecked<UUAFRigVMAssetEntry>(Object);
12 Возвращает Parameter->GetDisplayName()
```

<a id="sym-345346"></a>

## UAssetDefinition_AnimNextAnimationGraphEntry::GetAssetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimGraphEntryAssetDefinitions.h, строка 18 · function

```
FText UAssetDefinition_AnimNextAnimationGraphEntry::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimNextAnimationGraphEntry", "Animation Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает LOCTEXT("AnimNextAnimationGraphEntry", "Animation Graph")
```

<a id="sym-345347"></a>

## UAssetDefinition_AnimNextAnimationGraphEntry::GetAssetColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimGraphEntryAssetDefinitions.h, строка 19 · function

```
FLinearColor UAssetDefinition_AnimNextAnimationGraphEntry::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(128,64,64))
```

<a id="sym-345348"></a>

## UAssetDefinition_AnimNextAnimationGraphEntry::GetAssetClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimGraphEntryAssetDefinitions.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimNextAnimationGraphEntry::GetAssetClass() const
```

Возвращает результат UAnimNextAnimationGraphEntry::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UAnimNextAnimationGraphEntry::StaticClass()
```

<a id="sym-345349"></a>

## UAssetDefinition_AnimNextAnimationGraphEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimGraphEntryAssetDefinitions.h, строка 21 · prototype

```
FText UAssetDefinition_AnimNextAnimationGraphEntry::GetObjectDisplayNameText(UObject * Object) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345345)

<a id="sym-345350"></a>

## UAssetDefinition_AnimNextAnimationGraph::OpenAssets

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphAssetDefinition.cpp, строка 17 · function

```
EAssetCommandResult UAssetDefinition_AnimNextAnimationGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 17–29

```
19 Объявляет — using namespace UE::UAF::Editor;
20 Объявляет — using namespace UE::Workspace;
22 Перебор — for (UUAFAnimGraph* Asset : OpenArgs.LoadObjects<UUAFAnimGraph>())
24   Объявляет — IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<IWorkspaceEditorModule>("WorkspaceEditor");
25   Вызывает WorkspaceEditorModule.OpenWorkspaceForObject(Asset, EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass())
28 Возвращает EAssetCommandResult::Handled
```

<a id="sym-345351"></a>

## UAssetDefinition_AnimNextAnimationGraph::GetAssetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphAssetDefinition.h, строка 18 · function

```
FText UAssetDefinition_AnimNextAnimationGraph::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFAnimationGraph", "UAF Animation Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает LOCTEXT("UAFAnimationGraph", "UAF Animation Graph")
```

<a id="sym-345352"></a>

## UAssetDefinition_AnimNextAnimationGraph::GetAssetColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphAssetDefinition.h, строка 19 · function

```
FLinearColor UAssetDefinition_AnimNextAnimationGraph::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(128,96,48))
```

<a id="sym-345353"></a>

## UAssetDefinition_AnimNextAnimationGraph::GetAssetClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphAssetDefinition.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimNextAnimationGraph::GetAssetClass() const
```

Возвращает результат UUAFAnimGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UUAFAnimGraph::StaticClass()
```

<a id="sym-345354"></a>

## UAssetDefinition_AnimNextAnimationGraph::OpenAssets

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphAssetDefinition.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_AnimNextAnimationGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345350)

<a id="sym-345355"></a>

## UAssetDefinition_AnimNextAnimationGraph::GetAssetCategories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphAssetDefinition.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AnimNextAnimationGraph::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
25 Возвращает Categories
```

<a id="sym-345356"></a>

## UAssetDefinition_AnimNextAnimationGraph::ShouldSaveExternalPackages

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphAssetDefinition.h, строка 27 · function

```
bool UAssetDefinition_AnimNextAnimationGraph::ShouldSaveExternalPackages() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-345357"></a>

## UUAFAnimGraphFactory::UUAFAnimGraphFactory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphFactory.cpp, строка 14 · function

```
UUAFAnimGraphFactory::UUAFAnimGraphFactory()
```

AST · строки 14–19

```
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UUAFAnimGraph::StaticClass()
```

<a id="sym-345358"></a>

## UUAFAnimGraphFactory::ConfigureProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphFactory.cpp, строка 21 · function

```
bool UUAFAnimGraphFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-345359"></a>

## UUAFAnimGraphFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphFactory.cpp, строка 26 · function

```
UObject * UUAFAnimGraphFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 26–53

```
28 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
29 Если (InParent == GetTransientPackage())
31   Обновляет FlagsToUse операцией &= с ~RF_Standalone
34 Объявляет — UUAFAnimGraph* NewAnimationGraph = NewObject<UUAFAnimGraph>(InParent, Class, Name, FlagsToUse);
37 Объявляет — UUAFAnimGraph_EditorData* EditorData = NewObject<UUAFAnimGraph_EditorData>(NewAnimationGraph, TEXT("EditorData"), RF_Transactional);
38 Записывает в NewAnimationGraph->EditorData значение EditorData
39 Вызывает EditorData->Initialize(/*bRecompileVM*/false)
42 Объявляет — UAnimNextAnimationGraphEntry* NewGraph = EditorData->AddAnimationGraph(FRigUnit_AnimNextGraphRoot::DefaultEntryPoint, false, false);
45 Вызывает NewGraph->SetHiddenInOutliner(true)
48 Вызывает UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(NewAnimationGraph)
50 Вызывает check(!EditorData->bErrorsDuringCompilation)
52 Возвращает NewAnimationGraph
```

<a id="sym-345360"></a>

## UE::UAF::Editor::FAnimNextAnimationGraphItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphItemDetails.cpp, строка 21 · function

```
const FSlateBrush * UE::UAF::Editor::FAnimNextAnimationGraphItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 21–24

```
23 Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_24x"))
```

<a id="sym-345361"></a>

## UE::UAF::Editor::FAnimNextAnimationGraphItemDetails::FAnimNextAnimationGraphItemDetails

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphItemDetails.h, строка 13 · prototype

```
UE::UAF::Editor::FAnimNextAnimationGraphItemDetails::FAnimNextAnimationGraphItemDetails()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345362"></a>

## UE::UAF::Editor::FAnimNextAnimationGraphItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphItemDetails.h, строка 15 · prototype

```
const FSlateBrush * UE::UAF::Editor::FAnimNextAnimationGraphItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345360)

<a id="sym-345363"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 48 · function

```
void UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus()
```

AST · строки 48–528

```
50 Объявляет — FToolMenuOwnerScoped OwnerScoped(TEXT("FAnimNextAnimationGraphItemDetails"));
51 Объявляет — UToolMenu* NodeMenu = UToolMenus::Get()->ExtendMenu("GraphEditor.GraphNodeContextMenu.AnimNextEdGraphNode");
52 Если (NodeMenu == nullptr)
54   Завершает вызов без значения
57 Вызывает NodeMenu->AddDynamicSection(TEXT("AnimNextEdGraphNode"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UGraphNodeContextMenuContext* Context = InMenu->FindContext<UGraphNodeContextMenuContext>(); if(Context == nullptr) { return; } const UAnimNextEdGraphNode* AnimNextEdGraphNode = Cast<UAnimNextEdGraphNode>(Context->Node); if(AnimNextEdGraphNode == nullptr) { return; } URigVMNode* ModelNode = AnimNextEdGraphNode->GetModelNode(); if(ModelNode == nullptr) { return; } const UAnimNextEdGraph* AnimNextEdGraph = Cast<UAnimNextEdGraph>(Context->Graph); if(AnimNextEdGraph == nullptr) { return; } URigVMGraph* Model = AnimNextEdGraph->GetModel(); if(Model == nullptr) { return; } auto IsRunGraphNode = [](URigVMNode* InModelNode) { if (const URigVMUnitNode* VMNode = Cast<URigVMUnitNode>(InModelNode)) { const UScriptStruct* ScriptStruct = VMNode->GetScriptStruct(); return ScriptStruct == FRigUnit_AnimNextRunAnimationGraph_v1::StaticStruct() || ScriptStruct == FRigUnit_AnimNextRunAnimationGraph_v2::StaticStruct(); } return false; }; if (UncookedOnly::FAnimGraphUtils::IsTraitStackNode(ModelNode)) { // Cast test to deal with legacy content if (UAnimNextTraitStackUnitNode* TraitStackNode = Cast<UAnimNextTraitStackUnitNode>(ModelNode)) { FToolMenuSection& Section = InMenu->AddSection("AnimNextTemplateNodeActions", LOCTEXT("AnimNextTemplateNodeActionsMenuHeader", "Template")); auto CreateNewTemplate = [TraitStackNode, Model]() -> UClass* { UPackage* Outer = Model->GetPackage(); if(Outer == nullptr) { return nullptr; } FSaveAssetDialogConfig SaveAssetDialogConfig; SaveAssetDialogConfig.DialogTitleOverride = LOCTEXT("SaveAssetDialogTitle", "Save Asset As"); SaveAssetDialogConfig.DefaultPath = FPaths::GetPath(Outer->GetPathName()); SaveAssetDialogConfig.DefaultAssetName = TEXT("NewNodeTemplate"); SaveAssetDialogConfig.ExistingAssetPolicy = ESaveAssetDialogExistingAssetPolicy::AllowButWarn; const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig); if (SaveObjectPath.IsEmpty()) { return nullptr; } const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath); const FString SavePackagePath = FPaths::GetPath(SavePackageName); const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName); UPackage* Package = CreatePackage(*SavePackageName); ensure(Package); if (Package == nullptr) { return nullptr; } UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprint(UUAFGraphNodeTemplate::StaticClass(), Package, *SaveAssetName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None); if (Blueprint == nullptr) { return nullptr; } UClass* GeneratedClass = Blueprint->GeneratedClass; if (GeneratedClass == nullptr) { return nullptr; } UUAFGraphNodeTemplate* CDO = GeneratedClass->GetDefaultObject<UUAFGraphNodeTemplate>(); if (CDO == nullptr) { return nullptr; } CDO->InitializeTemplateFromNode(TraitStackNode); // Recompile to take on the CDO modifications const EBlueprintCompileOptions CompileOptions = EBlueprintCompileOptions::SkipGarbageCollection | EBlueprintCompileOptions::SkipDefaultObjectValidation | EBlueprintCompileOptions::SkipFiBSearchMetaUpdate; FBlueprintCompilationManager::CompileSynchronously( FBPCompileRequest(Blueprint, CompileOptions, nullptr) ); // Open asset GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint); // Notify the asset registry FAssetRegistryModule::AssetCreated(Blueprint); return GeneratedClass; }; Section.AddMenuEntry( TEXT("CreateTemplate"), LOCTEXT("CreateTemplate", "Create Template"), LOCTEXT("CreateTemplateTooltip", "Create a new template Blueprint from this node"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [CreateNewTemplate]() { CreateNewTemplate(); }))); Section.AddSubMenu( TEXT("AssignTemplate"), LOCTEXT("AssignTemplate", "Assign Template"), LOCTEXT("AssignTemplateTooltip", "Assign a new template to this node and refresh the node according to the template"), FNewToolMenuDelegate::CreateLambda([AnimNextEdGraphNode, TraitStackNode](UToolMenu* InSubMenu) { class FClassFilter : public IClassViewerFilter { public: virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) { return InClass->IsChildOf(UUAFGraphNodeTemplate::StaticClass()); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) { return InUnloadedClassData->IsChildOf(UUAFGraphNodeTemplate::StaticClass()); } }; FClassViewerInitializationOptions Options; Options.bShowUnloadedBlueprints = true; Options.NameTypeToDisplay = EClassViewerNameTypeToDisplay::DisplayName; Options.ClassFilters.Add(MakeShared<FClassFilter>()); Options.bShowNoneOption = false; FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer"); TSharedRef<SWidget> ClassViewer = ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateLambda([AnimNextEdGraphNode, TraitStackNode](UClass* InClass) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* VMController = CastChecked<UAnimNextController>(AnimNextEdGraphNode->GetController()); FScopedTransaction Transaction(LOCTEXT("AssignTemplate", "Assign Template")); TraitStackNode->Template = InClass; TraitStackNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>()->RefreshNodeFromTemplate(VMController, TraitStackNode); })); FToolMenuEntry Entry = FToolMenuEntry::InitWidget( TEXT("GraphTemplateClassPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ClassViewer ], FText::GetEmpty(), true, false, false, LOCTEXT("GraphTemplateClassPickerTooltip", "Choose a template class to assign") ); InSubMenu->AddMenuEntry(NAME_None, Entry); })); Section.AddMenuEntry( TEXT("CreateAndAssignTemplate"), LOCTEXT("CreateAndAssignTemplate", "Create and Assign Template"), LOCTEXT("CreateAndAssignTemplateTooltip", "Create a new template Blueprint from this node and assign it to this node"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [TraitStackNode, CreateNewTemplate]() { UClass* Class = CreateNewTemplate(); if (Class == nullptr) { return; } FScopedTransaction Transaction(LOCTEXT("AssignTemplate", "Assign Template")); TraitStackNode->Template = Class; }))); Section.AddMenuEntry( TEXT("EditTemplate"), LOCTEXT("EditTemplate", "Edit Template"), LOCTEXT("EditTemplateTooltip", "Edit the template used to create this node"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [TraitStackNode]() { if (TraitStackNode->Template == nullptr) { return; } UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(TraitStackNode->Template); if (BPClass == nullptr) { return; } GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BPClass->ClassGeneratedBy); }), FCanExecuteAction::CreateLambda([TraitStackNode]() { if (TraitStackNode->Template == nullptr) { return false; } UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(TraitStackNode->Template); if (BPClass == nullptr) { return false; } return true; }))); Section.AddMenuEntry( TEXT("RefreshFromTemplate"), LOCTEXT("RefreshFromTemplate", "Refresh From Template"), LOCTEXT("RefreshFromTemplateTooltip", "Refresh this node, applying any customizations from its template"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [TraitStackNode, Model, AnimNextEdGraphNode]() { if (TraitStackNode->Template == nullptr) { return; } UAnimNextController* VMController = CastChecked<UAnimNextController>(AnimNextEdGraphNode->GetController()); FScopedTransaction Transaction(LOCTEXT("RefreshFromTemplate", "Refresh From Template")); TraitStackNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>()->RefreshNodeFromTemplate(VMController, TraitStackNode); }), FCanExecuteAction::CreateLambda([TraitStackNode]() { if (TraitStackNode->Template == nullptr) { return false; } return true; }))); } } else if(IsRunGraphNode(ModelNode)) { FToolMenuSection& Section = InMenu->AddSection("AnimNextRunAnimGraphNodeActions", LOCTEXT("AnimNextAnimGraphNodeActionsMenuHeader", "Animation Graph")); URigVMController* VMController = AnimNextEdGraphNode->GetController(); URigVMPin* VMPin = Context->Pin != nullptr ? AnimNextEdGraphNode->FindModelPinFromGraphPin(Context->Pin) : nullptr; if(VMPin != nullptr && ModelNode->FindTrait(VMPin)) { Section.AddMenuEntry( TEXT("RemoveExposedVariables"), LOCTEXT("RemoveExposedVariablesMenu", "Remove Exposed Variables"), LOCTEXT("RemoveExposeVariablesMenuTooltip", "Remove the exposed variable trait from this node"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([VMController, ModelNode, Name = VMPin->GetFName()]() { VMController->RemoveTrait(ModelNode->GetFName(), Name, true, true); }) )); } else { auto BuildExposeVariablesContextMenu = [AnimNextEdGraphNode, ModelNode](UToolMenu* InSubMenu) { URigVMController* VMController = AnimNextEdGraphNode->GetController(); FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName()); AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.AssetShowWarningText = LOCTEXT("NoAssetsWithPublicVariablesMessage", "No animation graphs with public variables found"); AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([VMController, ModelNode](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); FString DefaultValue; FRigVMTrait_AnimNextPublicVariables DefaultTrait; FRigVMTrait_AnimNextPublicVariables NewTrait; UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset()); NewTrait.InternalAsset = Asset; const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults(); if (VariableDefaults.GetPropertyBagStruct()) { TConstArrayView<FPropertyBagPropertyDesc> Descs = VariableDefaults.GetPropertyBagStruct()->GetPropertyDescs(); NewTrait.InternalVariableNames.Reserve(Descs.Num()); for(const FPropertyBagPropertyDesc& Desc : Descs) { if (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { NewTrait.InternalVariableNames.Add(Desc.Name); } } FRigVMTrait_AnimNextPublicVariables::StaticStruct()->ExportText(DefaultValue, &NewTrait, &DefaultTrait, nullptr, PPF_SerializedAsImportText, nullptr); const FName ValidTraitName = URigVMSchema::GetUniqueName(Private::VariablesTraitBaseName, [ModelNode](const FName& InName) { return ModelNode->FindPin(InName.ToString()) == nullptr; }, false, false); VMController->AddTrait(ModelNode->GetFName(), *FRigVMTrait_AnimNextPublicVariables::StaticStruct()->GetPathName(), ValidTraitName, DefaultValue, INDEX_NONE, true, true); } }); AssetPickerConfig.OnShouldFilterAsset = FOnShouldFilterAsset::CreateLambda([](const FAssetData& InAssetData) { // Filter to only show assets with public variables FAnimNextAssetRegistryExports Exports; if(UncookedOnly::FUtils::GetExportedVariablesForAsset(InAssetData, Exports)) { for(const FAnimNextExport& Export : Exports.Exports) { if (const FAnimNextVariableDeclarationData* VariableDeclaration = Export.Data.GetPtr<FAnimNextVariableDeclarationData>()) { if (EnumHasAllFlags(static_cast<EAnimNextExportedVariableFlags>(VariableDeclaration->Flags),EAnimNextExportedVariableFlags::Public | EAnimNextExportedVariableFlags::Declared)) { return false; } } } } return true; }); FToolMenuEntry Entry = FToolMenuEntry::InitWidget( TEXT("AnimationGraphPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true, false, false, LOCTEXT("AnimationGraphPickerTooltip", "Choose an animation graph with public variables to expose") ); InSubMenu->AddMenuEntry(NAME_None, Entry); }; Section.AddSubMenu( TEXT("ExposeVariables"), LOCTEXT("ExposeVariablesMenu", "Expose Variables"), LOCTEXT("ExposeVariablesMenuTooltip", "Expose the variables of a selected animation graph as pins on this node"), FNewToolMenuDelegate::CreateLambda(BuildExposeVariablesContextMenu)); } } }))
444 Если (UToolMenu* DragDropMenu = UToolMenus::Get()->ExtendMenu("UAFVariableDragDropMenu"))
446   Вызывает DragDropMenu->AddDynamicSection("AddTemplateNode", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UUAFVariableDragDropContext* Context = InMenu->FindContext<UUAFVariableDragDropContext>(); if (Context == nullptr) { return; } FAnimNextParamType VariableType = FAnimNextParamType::FromString(Context->TypeName); if (!VariableType.IsValid()) { return; } TConstArrayView<FGraphNodeTemplateInfo> Handlers = FGraphNodeTemplateRegistry::GetDragDropHandlersForVariable(VariableType); for (const FGraphNodeTemplateInfo& Handler : Handlers) { FSoftObjectPath SoftClassPath(Handler.ClassPath); UClass* Class = Cast<UClass>(SoftClassPath.TryLoad()); if (Class == nullptr) { continue; } UUAFGraphNodeTemplate* Template = Class->GetDefaultObject<UUAFGraphNodeTemplate>(); FEditorScriptExecutionGuard AllowScripts; FText MenuDesc = FText::Format(LOCTEXT("TemplateLabelFormat", "Add {0}"), Template->GetMenuDescription()); FText Tooltip = Template->GetTooltipText(); InMenu->AddMenuEntry("AddTemplateNode", FToolMenuEntry::InitMenuEntry( "", MenuDesc, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Template, Context, VariableType]() { URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(Context->ParentGraph); if (EdGraph == nullptr) { return; } UAnimNextController* Controller = Cast<UAnimNextController>(EdGraph->GetController()); if (Controller == nullptr) { return; } UObject* SourceObject = nullptr; if (!Context->SourceObjectPath.IsEmpty()) { SourceObject = RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(Context->SourceObjectPath); } if (SourceObject == nullptr) { return; } Controller->OpenUndoBracket(TEXT("Drop variables on graph")); URigVMUnitNode* NewNode = Template->CreateNewNode(Controller, FVector2D(Context->Location)); if (NewNode == nullptr) { Controller->CancelUndoBracket(); return; } { FEditorScriptExecutionGuard AllowScripts; Template->HandleVariableDropped(Controller, NewNode, FAnimNextVariableReference::FromName(Context->Name, SourceObject)); } Controller->CloseUndoBracket(); })) )); } }))
```

<a id="sym-345364"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 58 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102(UToolMenu* InMenu)
```

Лямбда AST · строки 58–442

```
57 Захват лямбды — []
59 Объявляет — UGraphNodeContextMenuContext* Context = InMenu->FindContext<UGraphNodeContextMenuContext>();
60 Если (Context == nullptr)
62   Завершает вызов без значения
65 Объявляет — const UAnimNextEdGraphNode* AnimNextEdGraphNode = Cast<UAnimNextEdGraphNode>(Context->Node);
66 Если (AnimNextEdGraphNode == nullptr)
68   Завершает вызов без значения
71 Объявляет — URigVMNode* ModelNode = AnimNextEdGraphNode->GetModelNode();
72 Если (ModelNode == nullptr)
74   Завершает вызов без значения
77 Объявляет — const UAnimNextEdGraph* AnimNextEdGraph = Cast<UAnimNextEdGraph>(Context->Graph);
78 Если (AnimNextEdGraph == nullptr)
80   Завершает вызов без значения
83 Объявляет — URigVMGraph* Model = AnimNextEdGraph->GetModel();
84 Если (Model == nullptr)
86   Завершает вызов без значения
89 Объявляет — auto IsRunGraphNode = [](URigVMNode* InModelNode) { if (const URigVMUnitNode* VMNode = Cast<URigVMUnitNode>(InModelNode)) { const UScriptStruct* ScriptStruct = VMNode->GetScriptStruct(); return ScriptStruct == FRigUnit_AnimNextRunAnimationGraph_v1::StaticStruct() || ScriptStruct == FRigUnit_AnimNextRunAnimationGraph_v2::StaticStruct(); } return false; };
100 Если (UncookedOnly::FAnimGraphUtils::IsTraitStackNode(ModelNode))
103   Если (UAnimNextTraitStackUnitNode* TraitStackNode = Cast<UAnimNextTraitStackUnitNode>(ModelNode))
105     Объявляет — FToolMenuSection& Section = InMenu->AddSection("AnimNextTemplateNodeActions", LOCTEXT("AnimNextTemplateNodeActionsMenuHeader", "Template"));
107     Объявляет — auto CreateNewTemplate = [TraitStackNode, Model]() -> UClass* { UPackage* Outer = Model->GetPackage(); if(Outer == nullptr) { return nullptr; } FSaveAssetDialogConfig SaveAssetDialogConfig; SaveAssetDialogConfig.DialogTitleOverride = LOCTEXT("SaveAssetDialogTitle", "Save Asset As"); SaveAssetDialogConfig.DefaultPath = FPaths::GetPath(Outer->GetPathName()); SaveAssetDialogConfig.DefaultAssetName = TEXT("NewNodeTemplate"); SaveAssetDialogConfig.ExistingAssetPolicy = ESaveAssetDialogExistingAssetPolicy::AllowButWarn; const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig); if (SaveObjectPath.IsEmpty()) { return nullptr; } const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath); const FString SavePackagePath = FPaths::GetPath(SavePackageName); const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName); UPackage* Package = CreatePackage(*SavePackageName); ensure(Package); if (Package == nullptr) { return nullptr; } UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprint(UUAFGraphNodeTemplate::StaticClass(), Package, *SaveAssetName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None); if (Blueprint == nullptr) { return nullptr; } UClass* GeneratedClass = Blueprint->GeneratedClass; if (GeneratedClass == nullptr) { return nullptr; } UUAFGraphNodeTemplate* CDO = GeneratedClass->GetDefaultObject<UUAFGraphNodeTemplate>(); if (CDO == nullptr) { return nullptr; } CDO->InitializeTemplateFromNode(TraitStackNode); // Recompile to take on the CDO modifications const EBlueprintCompileOptions CompileOptions = EBlueprintCompileOptions::SkipGarbageCollection | EBlueprintCompileOptions::SkipDefaultObjectValidation | EBlueprintCompileOptions::SkipFiBSearchMetaUpdate; FBlueprintCompilationManager::CompileSynchronously( FBPCompileRequest(Blueprint, CompileOptions, nullptr) ); // Open asset GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint); // Notify the asset registry FAssetRegistryModule::AssetCreated(Blueprint); return GeneratedClass; };
178     Вызывает Section.AddMenuEntry( TEXT("CreateTemplate"), LOCTEXT("CreateTemplate", "Create Template"), LOCTEXT("CreateTemplateTooltip", "Create a new template Blueprint from this node"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [CreateNewTemplate]() { CreateNewTemplate(); })))
189     Вызывает Section.AddSubMenu( TEXT("AssignTemplate"), LOCTEXT("AssignTemplate", "Assign Template"), LOCTEXT("AssignTemplateTooltip", "Assign a new template to this node and refresh the node according to the template"), FNewToolMenuDelegate::CreateLambda([AnimNextEdGraphNode, TraitStackNode](UToolMenu* InSubMenu) { class FClassFilter : public IClassViewerFilter { public: virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) { return InClass->IsChildOf(UUAFGraphNodeTemplate::StaticClass()); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) { return InUnloadedClassData->IsChildOf(UUAFGraphNodeTemplate::StaticClass()); } }; FClassViewerInitializationOptions Options; Options.bShowUnloadedBlueprints = true; Options.NameTypeToDisplay = EClassViewerNameTypeToDisplay::DisplayName; Options.ClassFilters.Add(MakeShared<FClassFilter>()); Options.bShowNoneOption = false; FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer"); TSharedRef<SWidget> ClassViewer = ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateLambda([AnimNextEdGraphNode, TraitStackNode](UClass* InClass) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* VMController = CastChecked<UAnimNextController>(AnimNextEdGraphNode->GetController()); FScopedTransaction Transaction(LOCTEXT("AssignTemplate", "Assign Template")); TraitStackNode->Template = InClass; TraitStackNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>()->RefreshNodeFromTemplate(VMController, TraitStackNode); })); FToolMenuEntry Entry = FToolMenuEntry::InitWidget( TEXT("GraphTemplateClassPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ClassViewer ], FText::GetEmpty(), true, false, false, LOCTEXT("GraphTemplateClassPickerTooltip", "Choose a template class to assign") ); InSubMenu->AddMenuEntry(NAME_None, Entry); }))
246     Вызывает Section.AddMenuEntry( TEXT("CreateAndAssignTemplate"), LOCTEXT("CreateAndAssignTemplate", "Create and Assign Template"), LOCTEXT("CreateAndAssignTemplateTooltip", "Create a new template Blueprint from this node and assign it to this node"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [TraitStackNode, CreateNewTemplate]() { UClass* Class = CreateNewTemplate(); if (Class == nullptr) { return; } FScopedTransaction Transaction(LOCTEXT("AssignTemplate", "Assign Template")); TraitStackNode->Template = Class; })))
264     Вызывает Section.AddMenuEntry( TEXT("EditTemplate"), LOCTEXT("EditTemplate", "Edit Template"), LOCTEXT("EditTemplateTooltip", "Edit the template used to create this node"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [TraitStackNode]() { if (TraitStackNode->Template == nullptr) { return; } UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(TraitStackNode->Template); if (BPClass == nullptr) { return; } GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BPClass->ClassGeneratedBy); }), FCanExecuteAction::CreateLambda([TraitStackNode]() { if (TraitStackNode->Template == nullptr) { return false; } UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(TraitStackNode->Template); if (BPClass == nullptr) { return false; } return true; })))
302     Вызывает Section.AddMenuEntry( TEXT("RefreshFromTemplate"), LOCTEXT("RefreshFromTemplate", "Refresh From Template"), LOCTEXT("RefreshFromTemplateTooltip", "Refresh this node, applying any customizations from its template"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [TraitStackNode, Model, AnimNextEdGraphNode]() { if (TraitStackNode->Template == nullptr) { return; } UAnimNextController* VMController = CastChecked<UAnimNextController>(AnimNextEdGraphNode->GetController()); FScopedTransaction Transaction(LOCTEXT("RefreshFromTemplate", "Refresh From Template")); TraitStackNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>()->RefreshNodeFromTemplate(VMController, TraitStackNode); }), FCanExecuteAction::CreateLambda([TraitStackNode]() { if (TraitStackNode->Template == nullptr) { return false; } return true; })))
331 Иначе
331   Если (IsRunGraphNode(ModelNode))
333     Объявляет — FToolMenuSection& Section = InMenu->AddSection("AnimNextRunAnimGraphNodeActions", LOCTEXT("AnimNextAnimGraphNodeActionsMenuHeader", "Animation Graph"));
335     Объявляет — URigVMController* VMController = AnimNextEdGraphNode->GetController();
336     Объявляет — URigVMPin* VMPin = Context->Pin != nullptr ? AnimNextEdGraphNode->FindModelPinFromGraphPin(Context->Pin) : nullptr;
338     Если (VMPin != nullptr && ModelNode->FindTrait(VMPin))
340       Вызывает Section.AddMenuEntry( TEXT("RemoveExposedVariables"), LOCTEXT("RemoveExposedVariablesMenu", "Remove Exposed Variables"), LOCTEXT("RemoveExposeVariablesMenuTooltip", "Remove the exposed variable trait from this node"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([VMController, ModelNode, Name = VMPin->GetFName()]() { VMController->RemoveTrait(ModelNode->GetFName(), Name, true, true); }) ))
352     Иначе
354       Объявляет — auto BuildExposeVariablesContextMenu = [AnimNextEdGraphNode, ModelNode](UToolMenu* InSubMenu) { URigVMController* VMController = AnimNextEdGraphNode->GetController(); FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName()); AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.AssetShowWarningText = LOCTEXT("NoAssetsWithPublicVariablesMessage", "No animation graphs with public variables found"); AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([VMController, ModelNode](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); FString DefaultValue; FRigVMTrait_AnimNextPublicVariables DefaultTrait; FRigVMTrait_AnimNextPublicVariables NewTrait; UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset()); NewTrait.InternalAsset = Asset; const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults(); if (VariableDefaults.GetPropertyBagStruct()) { TConstArrayView<FPropertyBagPropertyDesc> Descs = VariableDefaults.GetPropertyBagStruct()->GetPropertyDescs(); NewTrait.InternalVariableNames.Reserve(Descs.Num()); for(const FPropertyBagPropertyDesc& Desc : Descs) { if (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { NewTrait.InternalVariableNames.Add(Desc.Name); } } FRigVMTrait_AnimNextPublicVariables::StaticStruct()->ExportText(DefaultValue, &NewTrait, &DefaultTrait, nullptr, PPF_SerializedAsImportText, nullptr); const FName ValidTraitName = URigVMSchema::GetUniqueName(Private::VariablesTraitBaseName, [ModelNode](const FName& InName) { return ModelNode->FindPin(InName.ToString()) == nullptr; }, false, false); VMController->AddTrait(ModelNode->GetFName(), *FRigVMTrait_AnimNextPublicVariables::StaticStruct()->GetPathName(), ValidTraitName, DefaultValue, INDEX_NONE, true, true); } }); AssetPickerConfig.OnShouldFilterAsset = FOnShouldFilterAsset::CreateLambda([](const FAssetData& InAssetData) { // Filter to only show assets with public variables FAnimNextAssetRegistryExports Exports; if(UncookedOnly::FUtils::GetExportedVariablesForAsset(InAssetData, Exports)) { for(const FAnimNextExport& Export : Exports.Exports) { if (const FAnimNextVariableDeclarationData* VariableDeclaration = Export.Data.GetPtr<FAnimNextVariableDeclarationData>()) { if (EnumHasAllFlags(static_cast<EAnimNextExportedVariableFlags>(VariableDeclaration->Flags),EAnimNextExportedVariableFlags::Public | EAnimNextExportedVariableFlags::Declared)) { return false; } } } } return true; }); FToolMenuEntry Entry = FToolMenuEntry::InitWidget( TEXT("AnimationGraphPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true, false, false, LOCTEXT("AnimationGraphPickerTooltip", "Choose an animation graph with public variables to expose") ); InSubMenu->AddMenuEntry(NAME_None, Entry); };
435       Вызывает Section.AddSubMenu( TEXT("ExposeVariables"), LOCTEXT("ExposeVariablesMenu", "Expose Variables"), LOCTEXT("ExposeVariablesMenuTooltip", "Expose the variables of a selected animation graph as pins on this node"), FNewToolMenuDelegate::CreateLambda(BuildExposeVariablesContextMenu))
```

<a id="sym-345365"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 90 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00202(URigVMNode* InModelNode)
```

Лямбда AST · строки 90–98

```
89 Захват лямбды — []
91 Если (const URigVMUnitNode* VMNode = Cast<URigVMUnitNode>(InModelNode))
93   Объявляет — const UScriptStruct* ScriptStruct = VMNode->GetScriptStruct();
94   Возвращает ScriptStruct == FRigUnit_AnimNextRunAnimationGraph_v1::StaticStruct() || ScriptStruct == FRigUnit_AnimNextRunAnimationGraph_v2::StaticStruct()
97 Возвращает false
```

<a id="sym-345366"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 108 · function

```
UClass * UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00302()
```

Лямбда AST · строки 108–176

```
107 Захват лямбды — [TraitStackNode, Model]
109 Объявляет — UPackage* Outer = Model->GetPackage();
110 Если (Outer == nullptr)
112   Возвращает nullptr
115 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
116 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
117 Записывает в SaveAssetDialogConfig.DefaultPath значение FPaths::GetPath(Outer->GetPathName())
118 Записывает в SaveAssetDialogConfig.DefaultAssetName значение TEXT("NewNodeTemplate")
119 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
121 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
122 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
123 Если (SaveObjectPath.IsEmpty())
125   Возвращает nullptr
128 Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
129 Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
130 Объявляет — const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
132 Объявляет — UPackage* Package = CreatePackage(*SavePackageName);
133 Вызывает ensure(Package)
134 Если (Package == nullptr)
136   Возвращает nullptr
139 Объявляет — UBlueprint* Blueprint = FKismetEditorUtilities::CreateBlueprint(UUAFGraphNodeTemplate::StaticClass(), Package, *SaveAssetName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None);
140 Если (Blueprint == nullptr)
142   Возвращает nullptr
145 Объявляет — UClass* GeneratedClass = Blueprint->GeneratedClass;
146 Если (GeneratedClass == nullptr)
148   Возвращает nullptr
151 Объявляет — UUAFGraphNodeTemplate* CDO = GeneratedClass->GetDefaultObject<UUAFGraphNodeTemplate>();
152 Если (CDO == nullptr)
154   Возвращает nullptr
157 Вызывает CDO->InitializeTemplateFromNode(TraitStackNode)
160 Объявляет — const EBlueprintCompileOptions CompileOptions = EBlueprintCompileOptions::SkipGarbageCollection | EBlueprintCompileOptions::SkipDefaultObjectValidation | EBlueprintCompileOptions::SkipFiBSearchMetaUpdate;
165 Вызывает FBlueprintCompilationManager::CompileSynchronously( FBPCompileRequest(Blueprint, CompileOptions, nullptr) )
170 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
173 Вызывает FAssetRegistryModule::AssetCreated(Blueprint)
175 Возвращает GeneratedClass
```

<a id="sym-345367"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 185 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00402()
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [CreateNewTemplate]
186 Вызывает CreateNewTemplate()
```

<a id="sym-345368"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 194 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502(UToolMenu* InSubMenu)
```

Лямбда AST · строки 194–244

```
193 Захват лямбды — [AnimNextEdGraphNode, TraitStackNode]
195 Операция — class FClassFilter : public IClassViewerFilter { public: virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) { return InClass->IsChildOf(UUAFGraphNodeTemplate::StaticClass()); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData, TSharedRef<FClassViewerFilterFuncs> InFilterFuncs) { return InUnloadedClassData->IsChildOf(UUAFGraphNodeTemplate::StaticClass()); } }
209 Объявляет — FClassViewerInitializationOptions Options;
210 Записывает в Options.bShowUnloadedBlueprints значение true
211 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
212 Вызывает Options.ClassFilters.Add(MakeShared<FClassFilter>())
213 Записывает в Options.bShowNoneOption значение false
215 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
217 Объявляет — TSharedRef<SWidget> ClassViewer = ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateLambda([AnimNextEdGraphNode, TraitStackNode](UClass* InClass) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* VMController = CastChecked<UAnimNextController>(AnimNextEdGraphNode->GetController()); FScopedTransaction Transaction(LOCTEXT("AssignTemplate", "Assign Template")); TraitStackNode->Template = InClass; TraitStackNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>()->RefreshNodeFromTemplate(VMController, TraitStackNode); }));
228 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitWidget( TEXT("GraphTemplateClassPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ClassViewer ], FText::GetEmpty(), true, false, false, LOCTEXT("GraphTemplateClassPickerTooltip", "Choose a template class to assign") );
243 Вызывает InSubMenu->AddMenuEntry(NAME_None, Entry)
```

<a id="sym-345369"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502::FClassFilter::IsClassAllowed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 198 · function

```
bool UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502::FClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 198–201

```
200 Возвращает InClass->IsChildOf(UUAFGraphNodeTemplate::StaticClass())
```

<a id="sym-345370"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502::FClassFilter::IsUnloadedClassAllowed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 203 · function

```
bool UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502::FClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 203–206

```
205 Возвращает InUnloadedClassData->IsChildOf(UUAFGraphNodeTemplate::StaticClass())
```

<a id="sym-345371"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502::__anon43c718c00602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 218 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00502::__anon43c718c00602(UClass* InClass)
```

Лямбда AST · строки 218–226

```
217 Захват лямбды — [AnimNextEdGraphNode, TraitStackNode]
219 Вызывает FSlateApplication::Get().DismissAllMenus()
221 Объявляет — UAnimNextController* VMController = CastChecked<UAnimNextController>(AnimNextEdGraphNode->GetController());
223 Объявляет — FScopedTransaction Transaction(LOCTEXT("AssignTemplate", "Assign Template"));
224 Записывает в TraitStackNode->Template значение InClass
225 Вызывает TraitStackNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>()->RefreshNodeFromTemplate(VMController, TraitStackNode)
```

<a id="sym-345372"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 253 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00702()
```

Лямбда AST · строки 253–262

```
252 Захват лямбды — [TraitStackNode, CreateNewTemplate]
254 Объявляет — UClass* Class = CreateNewTemplate();
255 Если (Class == nullptr)
257   Завершает вызов без значения
260 Объявляет — FScopedTransaction Transaction(LOCTEXT("AssignTemplate", "Assign Template"));
261 Записывает в TraitStackNode->Template значение Class
```

<a id="sym-345373"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 272 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00802()
```

Лямбда AST · строки 272–285

```
271 Захват лямбды — [TraitStackNode]
273 Если (TraitStackNode->Template == nullptr)
275   Завершает вызов без значения
278 Объявляет — UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(TraitStackNode->Template);
279 Если (BPClass == nullptr)
281   Завершает вызов без значения
284 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BPClass->ClassGeneratedBy)
```

<a id="sym-345374"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 287 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00902()
```

Лямбда AST · строки 287–300

```
286 Захват лямбды — [TraitStackNode]
288 Если (TraitStackNode->Template == nullptr)
290   Возвращает false
293 Объявляет — UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(TraitStackNode->Template);
294 Если (BPClass == nullptr)
296   Возвращает false
299 Возвращает true
```

<a id="sym-345375"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 309 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00a02()
```

Лямбда AST · строки 309–319

```
308 Захват лямбды — [TraitStackNode, Model, AnimNextEdGraphNode]
310 Если (TraitStackNode->Template == nullptr)
312   Завершает вызов без значения
315 Объявляет — UAnimNextController* VMController = CastChecked<UAnimNextController>(AnimNextEdGraphNode->GetController());
317 Объявляет — FScopedTransaction Transaction(LOCTEXT("RefreshFromTemplate", "Refresh From Template"));
318 Вызывает TraitStackNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>()->RefreshNodeFromTemplate(VMController, TraitStackNode)
```

<a id="sym-345376"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00b02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 321 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00b02()
```

Лямбда AST · строки 321–328

```
320 Захват лямбды — [TraitStackNode]
322 Если (TraitStackNode->Template == nullptr)
324   Возвращает false
327 Возвращает true
```

<a id="sym-345377"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00c02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 347 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00c02()
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [VMController, ModelNode, Name = VMPin->GetFName()]
348 Вызывает VMController->RemoveTrait(ModelNode->GetFName(), Name, true, true)
```

<a id="sym-345378"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 355 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02(UToolMenu* InSubMenu)
```

Лямбда AST · строки 355–433

```
354 Захват лямбды — [AnimNextEdGraphNode, ModelNode]
356 Объявляет — URigVMController* VMController = AnimNextEdGraphNode->GetController();
358 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
360 Объявляет — FAssetPickerConfig AssetPickerConfig;
361 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName())
362 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
363 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
364 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoAssetsWithPublicVariablesMessage", "No animation graphs with public variables found")
365 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([VMController, ModelNode](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); FString DefaultValue; FRigVMTrait_AnimNextPublicVariables DefaultTrait; FRigVMTrait_AnimNextPublicVariables NewTrait; UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset()); NewTrait.InternalAsset = Asset; const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults(); if (VariableDefaults.GetPropertyBagStruct()) { TConstArrayView<FPropertyBagPropertyDesc> Descs = VariableDefaults.GetPropertyBagStruct()->GetPropertyDescs(); NewTrait.InternalVariableNames.Reserve(Descs.Num()); for(const FPropertyBagPropertyDesc& Desc : Descs) { if (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { NewTrait.InternalVariableNames.Add(Desc.Name); } } FRigVMTrait_AnimNextPublicVariables::StaticStruct()->ExportText(DefaultValue, &NewTrait, &DefaultTrait, nullptr, PPF_SerializedAsImportText, nullptr); const FName ValidTraitName = URigVMSchema::GetUniqueName(Private::VariablesTraitBaseName, [ModelNode](const FName& InName) { return ModelNode->FindPin(InName.ToString()) == nullptr; }, false, false); VMController->AddTrait(ModelNode->GetFName(), *FRigVMTrait_AnimNextPublicVariables::StaticStruct()->GetPathName(), ValidTraitName, DefaultValue, INDEX_NONE, true, true); } })
397 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([](const FAssetData& InAssetData) { // Filter to only show assets with public variables FAnimNextAssetRegistryExports Exports; if(UncookedOnly::FUtils::GetExportedVariablesForAsset(InAssetData, Exports)) { for(const FAnimNextExport& Export : Exports.Exports) { if (const FAnimNextVariableDeclarationData* VariableDeclaration = Export.Data.GetPtr<FAnimNextVariableDeclarationData>()) { if (EnumHasAllFlags(static_cast<EAnimNextExportedVariableFlags>(VariableDeclaration->Flags),EAnimNextExportedVariableFlags::Public | EAnimNextExportedVariableFlags::Declared)) { return false; } } } } return true; })
417 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitWidget( TEXT("AnimationGraphPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true, false, false, LOCTEXT("AnimationGraphPickerTooltip", "Choose an animation graph with public variables to expose") );
432 Вызывает InSubMenu->AddMenuEntry(NAME_None, Entry)
```

<a id="sym-345379"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02::__anon43c718c00e02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 366 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02::__anon43c718c00e02(const FAssetData& InAssetData)
```

Лямбда AST · строки 366–395

```
365 Захват лямбды — [VMController, ModelNode]
367 Вызывает FSlateApplication::Get().DismissAllMenus()
369 Объявляет — FString DefaultValue;
370 Объявляет — FRigVMTrait_AnimNextPublicVariables DefaultTrait;
371 Объявляет — FRigVMTrait_AnimNextPublicVariables NewTrait;
372 Объявляет — UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset());
373 Записывает в NewTrait.InternalAsset значение Asset
374 Объявляет — const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults();
375 Если (VariableDefaults.GetPropertyBagStruct())
377   Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = VariableDefaults.GetPropertyBagStruct()->GetPropertyDescs();
378   Вызывает NewTrait.InternalVariableNames.Reserve(Descs.Num())
379   Перебор — for(const FPropertyBagPropertyDesc& Desc : Descs)
381     Если (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic))
383       Вызывает NewTrait.InternalVariableNames.Add(Desc.Name)
386   Вызывает FRigVMTrait_AnimNextPublicVariables::StaticStruct()->ExportText(DefaultValue, &NewTrait, &DefaultTrait, nullptr, PPF_SerializedAsImportText, nullptr)
388   Объявляет — const FName ValidTraitName = URigVMSchema::GetUniqueName(Private::VariablesTraitBaseName, [ModelNode](const FName& InName) { return ModelNode->FindPin(InName.ToString()) == nullptr; }, false, false);
393   Вызывает VMController->AddTrait(ModelNode->GetFName(), *FRigVMTrait_AnimNextPublicVariables::StaticStruct()->GetPathName(), ValidTraitName, DefaultValue, INDEX_NONE, true, true)
```

<a id="sym-345380"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02::__anon43c718c00e02::__anon43c718c00f02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 389 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02::__anon43c718c00e02::__anon43c718c00f02(const FName& InName)
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — [ModelNode]
390 Возвращает ModelNode->FindPin(InName.ToString()) == nullptr
```

<a id="sym-345381"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02::__anon43c718c01002

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 398 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c00102::__anon43c718c00d02::__anon43c718c01002(const FAssetData& InAssetData)
```

Лямбда AST · строки 398–415

```
397 Захват лямбды — []
400 Объявляет — FAnimNextAssetRegistryExports Exports;
401 Если (UncookedOnly::FUtils::GetExportedVariablesForAsset(InAssetData, Exports))
403   Перебор — for(const FAnimNextExport& Export : Exports.Exports)
405     Если (const FAnimNextVariableDeclarationData* VariableDeclaration = Export.Data.GetPtr<FAnimNextVariableDeclarationData>())
407       Если (EnumHasAllFlags(static_cast<EAnimNextExportedVariableFlags>(VariableDeclaration->Flags),EAnimNextExportedVariableFlags::Public | EAnimNextExportedVariableFlags::Declared))
409         Возвращает false
414 Возвращает true
```

<a id="sym-345382"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c01102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 447 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c01102(UToolMenu* InMenu)
```

Лямбда AST · строки 447–526

```
446 Захват лямбды — []
448 Объявляет — const UUAFVariableDragDropContext* Context = InMenu->FindContext<UUAFVariableDragDropContext>();
449 Если (Context == nullptr)
451   Завершает вызов без значения
454 Объявляет — FAnimNextParamType VariableType = FAnimNextParamType::FromString(Context->TypeName);
455 Если (!VariableType.IsValid())
457   Завершает вызов без значения
460 Объявляет — TConstArrayView<FGraphNodeTemplateInfo> Handlers = FGraphNodeTemplateRegistry::GetDragDropHandlersForVariable(VariableType);
461 Перебор — for (const FGraphNodeTemplateInfo& Handler : Handlers)
463   Объявляет — FSoftObjectPath SoftClassPath(Handler.ClassPath);
464   Объявляет — UClass* Class = Cast<UClass>(SoftClassPath.TryLoad());
465   Если (Class == nullptr)
467     Переходит к следующей итерации — continue;
470   Объявляет — UUAFGraphNodeTemplate* Template = Class->GetDefaultObject<UUAFGraphNodeTemplate>();
472   Объявляет — FEditorScriptExecutionGuard AllowScripts;
473   Объявляет — FText MenuDesc = FText::Format(LOCTEXT("TemplateLabelFormat", "Add {0}"), Template->GetMenuDescription());
474   Объявляет — FText Tooltip = Template->GetTooltipText();
476   Вызывает InMenu->AddMenuEntry("AddTemplateNode", FToolMenuEntry::InitMenuEntry( "", MenuDesc, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Template, Context, VariableType]() { URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(Context->ParentGraph); if (EdGraph == nullptr) { return; } UAnimNextController* Controller = Cast<UAnimNextController>(EdGraph->GetController()); if (Controller == nullptr) { return; } UObject* SourceObject = nullptr; if (!Context->SourceObjectPath.IsEmpty()) { SourceObject = RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(Context->SourceObjectPath); } if (SourceObject == nullptr) { return; } Controller->OpenUndoBracket(TEXT("Drop variables on graph")); URigVMUnitNode* NewNode = Template->CreateNewNode(Controller, FVector2D(Context->Location)); if (NewNode == nullptr) { Controller->CancelUndoBracket(); return; } { FEditorScriptExecutionGuard AllowScripts; Template->HandleVariableDropped(Controller, NewNode, FAnimNextVariableReference::FromName(Context->Name, SourceObject)); } Controller->CloseUndoBracket(); })) ))
```

<a id="sym-345383"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c01102::__anon43c718c01202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 484 · function

```
UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus::__anon43c718c01102::__anon43c718c01202()
```

Лямбда AST · строки 484–523

```
483 Захват лямбды — [Template, Context, VariableType]
485 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(Context->ParentGraph);
486 Если (EdGraph == nullptr)
488   Завершает вызов без значения
491 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(EdGraph->GetController());
492 Если (Controller == nullptr)
494   Завершает вызов без значения
497 Объявляет — UObject* SourceObject = nullptr;
498 Если (!Context->SourceObjectPath.IsEmpty())
500   Записывает в SourceObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(Context->SourceObjectPath)
503 Если (SourceObject == nullptr)
505   Завершает вызов без значения
508 Вызывает Controller->OpenUndoBracket(TEXT("Drop variables on graph"))
510 Объявляет — URigVMUnitNode* NewNode = Template->CreateNewNode(Controller, FVector2D(Context->Location));
511 Если (NewNode == nullptr)
513   Вызывает Controller->CancelUndoBracket()
514   Завершает вызов без значения
518 Объявляет — FEditorScriptExecutionGuard AllowScripts;
519 Вызывает Template->HandleVariableDropped(Controller, NewNode, FAnimNextVariableReference::FromName(Context->Name, SourceObject))
522 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-345384"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::UnregisterMenus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.cpp, строка 530 · function

```
void UE::UAF::Editor::FAnimationGraphMenuExtensions::UnregisterMenus()
```

AST · строки 530–536

```
532 Если (UToolMenus* ToolMenus = UToolMenus::Get())
534   Вызывает ToolMenus->UnregisterOwnerByName("FAnimNextAnimationGraphItemDetails")
```

<a id="sym-345385"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.h, строка 17 · prototype

```
void UE::UAF::Editor::FAnimationGraphMenuExtensions::RegisterMenus()
```

[Разбор связанной реализации](symbols-0346.md#sym-345363)

<a id="sym-345386"></a>

## UE::UAF::Editor::FAnimationGraphMenuExtensions::UnregisterMenus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextAnimationGraphMenuExtensions.h, строка 18 · prototype

```
void UE::UAF::Editor::FAnimationGraphMenuExtensions::UnregisterMenus()
```

[Разбор связанной реализации](symbols-0346.md#sym-345384)

<a id="sym-345387"></a>

## UE::UAF::Editor::FAnimNextGraphDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphDetails.cpp, строка 13 · function

```
void UE::UAF::Editor::FAnimNextGraphDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-345388"></a>

## UE::UAF::Editor::FAnimNextGraphDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphDetails.cpp, строка 18 · function

```
void UE::UAF::Editor::FAnimNextGraphDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 18–27

```
20 Объявляет — TSharedRef<IPropertyHandle> AssetPropertyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextAnimGraph, Asset)).ToSharedRef();
21 Вызывает InChildBuilder.AddProperty(AssetPropertyHandle) .DisplayName(InPropertyHandle->GetPropertyDisplayName())
24 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InChildBuilder.GetParentCategory();
25 Объявляет — TSharedRef<IPropertyHandle> HostGraphPropertyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextAnimGraph, HostGraph)).ToSharedRef();
26 Вызывает CategoryBuilder.AddProperty(HostGraphPropertyHandle, EPropertyLocation::Advanced)
```

<a id="sym-345389"></a>

## UE::UAF::Editor::FAnimNextGraphDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphDetails.h, строка 13 · prototype

```
void UE::UAF::Editor::FAnimNextGraphDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345387)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-345390"></a>

## UE::UAF::Editor::FAnimNextGraphDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphDetails.h, строка 14 · prototype

```
void UE::UAF::Editor::FAnimNextGraphDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345388)

<a id="sym-345391"></a>

## FAnimNextGraphPanelNodeFactory::CreateNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphPanelNodeFactory.cpp, строка 8 · function

```
TSharedPtr<SGraphNode> FAnimNextGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

AST · строки 8–25

```
10 Если (UAnimNextEdGraphNode* AnimNextGraphNode = Cast<UAnimNextEdGraphNode>(Node))
12   Если (UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode(AnimNextGraphNode->GetModelNode()))
14     Объявляет — TSharedPtr<SGraphNode> GraphNode = SNew(SAnimNextGraphNode) .GraphNodeObj(AnimNextGraphNode);
18     Вызывает GraphNode->SlatePrepass()
19     Вызывает AnimNextGraphNode->SetDimensions(GraphNode->GetDesiredSize())
20     Возвращает GraphNode
24 Возвращает nullptr
```

<a id="sym-345392"></a>

## FAnimNextGraphPanelNodeFactory::CreateNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphPanelNodeFactory.h, строка 9 · prototype

```
TSharedPtr<class SGraphNode> FAnimNextGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345391)

<a id="sym-345393"></a>

## FAnimNextGraphPanelPinFactory::CreatePin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphPanelPinFactory.cpp, строка 10 · function

```
TSharedPtr<SGraphPin> FAnimNextGraphPanelPinFactory::CreatePin(UEdGraphPin * Pin) const
```

AST · строки 10–36

```
12 Объявляет — UAnimNextEdGraphNode* AnimNextGraphNode = Cast<UAnimNextEdGraphNode>(Pin->GetOwningNode());
13 Если (AnimNextGraphNode == nullptr)
15   Возвращает nullptr
18 Объявляет — URigVMPin* ModelPin = AnimNextGraphNode->GetModelPinFromPinPath(Pin->GetName());
19 Если (ModelPin == nullptr)
21   Возвращает nullptr
24 Объявляет — UScriptStruct* Struct = ModelPin->GetScriptStruct();
25 Если (Struct == nullptr)
27   Возвращает nullptr
30 Если (!Struct->IsChildOf<FAnimNextTraitHandle>())
32   Возвращает nullptr
35 Возвращает SNew(UE::UAF::STraitHandlePin, Pin)
```

<a id="sym-345394"></a>

## FAnimNextGraphPanelPinFactory::CreatePin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/AnimNextGraphPanelPinFactory.h, строка 9 · prototype

```
TSharedPtr<class SGraphPin> FAnimNextGraphPanelPinFactory::CreatePin(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345393)

<a id="sym-345395"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::CustomizeDetails

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 20 · function

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–89

```
23 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects = DetailBuilder.GetSelectedObjects();
24 Если (Objects.Num() != 1)
26   Завершает вызов без значения
29 Записывает в WeakTemplate значение Cast<UUAFGraphNodeTemplate>(Objects[0].Get())
30 Если (WeakTemplate == nullptr || !WeakTemplate->HasAllFlags(RF_ClassDefaultObject))
32   Завершает вызов без значения
35 Объявляет — IDetailCategoryBuilder& TemplateCategory = DetailBuilder.EditCategory("Template", LOCTEXT("TemplateCategory", "Template"), ECategoryPriority::Default);
37 Объявляет — IDetailPropertyRow& Row = TemplateCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, NodeLayout));
39 Операция — Row .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .CustomWidget() .NameContent() [ Row.GetPropertyHandle()->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("EditLayout", "Edit Layout")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .HasDownArrow(true) .OnGetMenuContent_Lambda([this]() { return SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ SNew(SRigVMNodeLayoutWidget) .MaxScrollBoxSize(FOptionalSize()) .OnGetUncategorizedPins(this, &FGraphNodeTemplateDetails::GetUncategorizedPins) .OnGetCategories(this, &FGraphNodeTemplateDetails::GetPinCategories) .OnGetElementCategory(this, &FGraphNodeTemplateDetails::GetPinCategory) .OnGetElementIndexInCategory(this, &FGraphNodeTemplateDetails::GetPinIndexInCategory) .OnGetElementLabel(this, &FGraphNodeTemplateDetails::GetPinLabel) .OnGetElementColor(this, &FGraphNodeTemplateDetails::GetPinColor) .OnGetElementIcon(this, &FGraphNodeTemplateDetails::GetPinIcon) .OnCategoryAdded(this, &FGraphNodeTemplateDetails::HandleCategoryAdded) .OnCategoryRemoved(this, &FGraphNodeTemplateDetails::HandleCategoryRemoved) .OnCategoryRenamed(this, &FGraphNodeTemplateDetails::HandleCategoryRenamed) .OnElementCategoryChanged(this, &FGraphNodeTemplateDetails::HandlePinCategoryChanged) .OnElementLabelChanged(this, &FGraphNodeTemplateDetails::HandlePinLabelChanged) .OnElementIndexInCategoryChanged(this, &FGraphNodeTemplateDetails::HandlePinIndexInCategoryChanged) .OnValidateCategoryName(this, &FGraphNodeTemplateDetails::HandleValidateCategoryName) .OnValidateElementName(this, &FGraphNodeTemplateDetails::HandleValidatePinDisplayName) .OnGetStructuralHash(this, &FGraphNodeTemplateDetails::GetNodeLayoutHash) ]; }) ] ]
```

<a id="sym-345396"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::CustomizeDetails::__anon20188b3f0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 61 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::CustomizeDetails::__anon20188b3f0102()
```

Лямбда AST · строки 61–86

```
60 Захват лямбды — [this]
62 Возвращает SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ SNew(SRigVMNodeLayoutWidget) .MaxScrollBoxSize(FOptionalSize()) .OnGetUncategorizedPins(this, &FGraphNodeTemplateDetails::GetUncategorizedPins) .OnGetCategories(this, &FGraphNodeTemplateDetails::GetPinCategories) .OnGetElementCategory(this, &FGraphNodeTemplateDetails::GetPinCategory) .OnGetElementIndexInCategory(this, &FGraphNodeTemplateDetails::GetPinIndexInCategory) .OnGetElementLabel(this, &FGraphNodeTemplateDetails::GetPinLabel) .OnGetElementColor(this, &FGraphNodeTemplateDetails::GetPinColor) .OnGetElementIcon(this, &FGraphNodeTemplateDetails::GetPinIcon) .OnCategoryAdded(this, &FGraphNodeTemplateDetails::HandleCategoryAdded) .OnCategoryRemoved(this, &FGraphNodeTemplateDetails::HandleCategoryRemoved) .OnCategoryRenamed(this, &FGraphNodeTemplateDetails::HandleCategoryRenamed) .OnElementCategoryChanged(this, &FGraphNodeTemplateDetails::HandlePinCategoryChanged) .OnElementLabelChanged(this, &FGraphNodeTemplateDetails::HandlePinLabelChanged) .OnElementIndexInCategoryChanged(this, &FGraphNodeTemplateDetails::HandlePinIndexInCategoryChanged) .OnValidateCategoryName(this, &FGraphNodeTemplateDetails::HandleValidateCategoryName) .OnValidateElementName(this, &FGraphNodeTemplateDetails::HandleValidatePinDisplayName) .OnGetStructuralHash(this, &FGraphNodeTemplateDetails::GetNodeLayoutHash) ]
```

<a id="sym-345397"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 91 · function

```
const FRigVMNodeLayout * UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayout() const
```

AST · строки 91–98

```
93 Если (const UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
95   Возвращает &Template->NodeLayout
97 Возвращает nullptr
```

<a id="sym-345398"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetUncategorizedPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 100 · function

```
TArray<FString> UE::UAF::Editor::FGraphNodeTemplateDetails::GetUncategorizedPins() const
```

AST · строки 100–135

```
102 Если (const UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
104   Объявляет — TArray<FString> PinPaths;
105   Перебор — for (const TInstancedStruct<FAnimNextTraitSharedData>& Trait : Template->Traits)
107     Объявляет — const FString TraitName = Trait.GetScriptStruct()->GetName();
108     Если (Template->NodeLayout.FindCategory(TraitName) == nullptr)
110       Вызывает PinPaths.Add(TraitName)
113     Цикл — for (TFieldIterator<FProperty> It(Trait.GetScriptStruct()); It; ++It)
115       Если (It->HasMetaData(TEXT("Hidden")) || It->HasMetaData(TEXT("Output")))
117         Переходит к следующей итерации — continue;
120       Объявляет — TStringBuilder<256> PathBuilder;
121       Вызывает PathBuilder.Append(TraitName)
122       Вызывает PathBuilder.Append(TEXT("."))
123       Вызывает PathBuilder.Append(It->GetName())
125       Объявляет — FString PinPath = PathBuilder.ToString();
126       Если (Template->NodeLayout.FindCategory(PinPath) == nullptr)
128         Вызывает PinPaths.Add(PinPath)
132   Возвращает PinPaths
134 Возвращает TArray<FString>()
```

<a id="sym-345399"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 137 · function

```
TArray<FRigVMPinCategory> UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategories() const
```

AST · строки 137–144

```
139 Если (const FRigVMNodeLayout* NodeLayout = GetNodeLayout())
141   Возвращает NodeLayout->Categories
143 Возвращает TArray<FRigVMPinCategory>()
```

<a id="sym-345400"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 146 · function

```
FString UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategory(FString InPinPath) const
```

AST · строки 146–156

```
148 Если (const FRigVMNodeLayout* NodeLayout = GetNodeLayout())
150   Если (const FString* Category = NodeLayout->FindCategory(InPinPath))
152     Возвращает *Category
155 Возвращает FString()
```

<a id="sym-345401"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIndexInCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 158 · function

```
int32 UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIndexInCategory(FString InPinPath) const
```

AST · строки 158–168

```
160 Если (const FRigVMNodeLayout* NodeLayout = GetNodeLayout())
162   Если (const int32* IndexPtr = NodeLayout->PinIndexInCategory.Find(InPinPath))
164     Возвращает *IndexPtr
167 Возвращает INDEX_NONE
```

<a id="sym-345402"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinLabel

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 170 · function

```
FString UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinLabel(FString InPinPath) const
```

AST · строки 170–180

```
172 Если (const FRigVMNodeLayout* NodeLayout = GetNodeLayout())
174   Если (const FString* DisplayName = NodeLayout->FindDisplayName(InPinPath))
176     Возвращает *DisplayName
179 Возвращает FString()
```

<a id="sym-345403"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 182 · function

```
FLinearColor UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinColor(FString InPinPath) const
```

AST · строки 182–205

```
184 Если (const UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
186   Перебор — for (const TInstancedStruct<FAnimNextTraitSharedData>& Trait : Template->Traits)
188     Цикл — for (TFieldIterator<FProperty> It(Trait.GetScriptStruct()); It; ++It)
190       Объявляет — TStringBuilder<256> PathBuilder;
191       Вызывает PathBuilder.Append(Trait.GetScriptStruct()->GetName())
192       Вызывает PathBuilder.Append(TEXT("."))
193       Вызывает PathBuilder.Append(It->GetName())
194       Если (InPinPath == PathBuilder.ToString())
196         Объявляет — FEdGraphPinType PinType;
197         Вызывает GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(*It, PinType)
198         Возвращает GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
204 Возвращает FLinearColor::White
```

<a id="sym-345404"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIcon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 207 · function

```
const FSlateBrush * UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIcon(FString InPinPath) const
```

AST · строки 207–230

```
209 Если (const UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
211   Перебор — for (const TInstancedStruct<FAnimNextTraitSharedData>& Trait : Template->Traits)
213     Цикл — for (TFieldIterator<FProperty> It(Trait.GetScriptStruct()); It; ++It)
215       Объявляет — TStringBuilder<256> PathBuilder;
216       Вызывает PathBuilder.Append(Trait.GetScriptStruct()->GetName())
217       Вызывает PathBuilder.Append(TEXT("."))
218       Вызывает PathBuilder.Append(It->GetName())
219       Если (InPinPath == PathBuilder.ToString())
221         Объявляет — FEdGraphPinType PinType;
222         Вызывает GetDefault<UEdGraphSchema_K2>()->ConvertPropertyToPinType(*It, PinType)
223         Возвращает FBlueprintEditorUtils::GetIconFromPin(PinType, /* bIsLarge = */ false)
229 Возвращает nullptr
```

<a id="sym-345405"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryAdded

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 232 · function

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryAdded(FString InCategory)
```

AST · строки 232–258

```
234 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
236   Вызывает Template->Modify()
238   Объявляет — FString Category = InCategory;
239   Объявляет — FRigVMPinCategory* ExistingCategory = nullptr;
240   Объявляет — int32 Suffix = 0;
241   Тело цикла — do
243     Записывает в ExistingCategory значение Template->NodeLayout.Categories.FindByPredicate([&Category](const FRigVMPinCategory& InPinCategory) { return InPinCategory.Path == Category; })
248     Если (ExistingCategory)
250       Записывает в Category значение FString::Printf(TEXT("%s_%d"), *InCategory, Suffix++)
241   Условие продолжения — (ExistingCategory != nullptr)
255   Объявляет — FRigVMPinCategory& PinCategory = Template->NodeLayout.Categories.AddDefaulted_GetRef();
256   Записывает в PinCategory.Path значение Category
```

<a id="sym-345406"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryAdded::__anon20188b3f0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 244 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryAdded::__anon20188b3f0202(const FRigVMPinCategory& InPinCategory)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [&Category]
245 Возвращает InPinCategory.Path == Category
```

<a id="sym-345407"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRemoved

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 260 · function

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRemoved(FString InCategory)
```

AST · строки 260–270

```
262 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
264   Вызывает Template->Modify()
265   Вызывает Template->NodeLayout.Categories.RemoveAll([&InCategory](const FRigVMPinCategory& InPinCategory) { return InPinCategory.Path == InCategory; })
```

<a id="sym-345408"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRemoved::__anon20188b3f0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 266 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRemoved::__anon20188b3f0302(const FRigVMPinCategory& InPinCategory)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [&InCategory]
267 Возвращает InPinCategory.Path == InCategory
```

<a id="sym-345409"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRenamed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 272 · function

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRenamed(FString InOldCategory,FString InNewCategory)
```

AST · строки 272–288

```
274 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
276   Вызывает Template->Modify()
278   Объявляет — FRigVMPinCategory* ExistingCategory = Template->NodeLayout.Categories.FindByPredicate([&InOldCategory](const FRigVMPinCategory& InPinCategory) { return InPinCategory.Path == InOldCategory; });
283   Если (ExistingCategory)
285     Записывает в ExistingCategory->Path значение InNewCategory
```

<a id="sym-345410"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRenamed::__anon20188b3f0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 279 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRenamed::__anon20188b3f0402(const FRigVMPinCategory& InPinCategory)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [&InOldCategory]
280 Возвращает InPinCategory.Path == InOldCategory
```

<a id="sym-345411"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 290 · function

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged(FString InPinPath,FString InCategory)
```

AST · строки 290–329

```
292 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
294   Вызывает Template->Modify()
296   Объявляет — FRigVMPinCategory* ExistingOldCategory = Template->NodeLayout.Categories.FindByPredicate([&InPinPath](const FRigVMPinCategory& InPinCategory) { for (const FString& PinPath : InPinCategory.Elements) { if (PinPath == InPinPath) { return true; } } return false; });
308   Если (ExistingOldCategory)
310     Вызывает ExistingOldCategory->Elements.Remove(InPinPath)
313   Объявляет — FRigVMPinCategory* ExistingNewCategory = Template->NodeLayout.Categories.FindByPredicate([&InCategory](const FRigVMPinCategory& InPinCategory) { return InCategory == InPinCategory.Path; });
318   Если (ExistingNewCategory)
320     Вызывает ExistingNewCategory->Elements.AddUnique(InPinPath)
322   Иначе
324     Объявляет — FRigVMPinCategory& NewCategory = Template->NodeLayout.Categories.AddDefaulted_GetRef();
325     Записывает в NewCategory.Path значение InCategory
326     Вызывает NewCategory.Elements.Add(InPinPath)
```

<a id="sym-345412"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged::__anon20188b3f0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 297 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged::__anon20188b3f0502(const FRigVMPinCategory& InPinCategory)
```

Лямбда AST · строки 297–306

```
296 Захват лямбды — [&InPinPath]
298 Перебор — for (const FString& PinPath : InPinCategory.Elements)
300   Если (PinPath == InPinPath)
302     Возвращает true
305 Возвращает false
```

<a id="sym-345413"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged::__anon20188b3f0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 314 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged::__anon20188b3f0602(const FRigVMPinCategory& InPinCategory)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [&InCategory]
315 Возвращает InCategory == InPinCategory.Path
```

<a id="sym-345414"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinLabelChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 331 · function

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinLabelChanged(FString InPinPath,FString InNewLabel)
```

AST · строки 331–338

```
333 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
335   Вызывает Template->Modify()
336   Вызывает Template->NodeLayout.DisplayNames.Add(InPinPath, InNewLabel)
```

<a id="sym-345415"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinIndexInCategoryChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 340 · function

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinIndexInCategoryChanged(FString InPinPath,int32 InIndexInCategory)
```

AST · строки 340–347

```
342 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
344   Вызывает Template->Modify()
345   Вызывает Template->NodeLayout.PinIndexInCategory.Add(InPinPath, InIndexInCategory)
```

<a id="sym-345416"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::ValidateName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 349 · function

```
bool UE::UAF::Editor::FGraphNodeTemplateDetails::ValidateName(FString InNewName,FText & OutErrorMessage)
```

AST · строки 349–386

```
351 Если (InNewName.IsEmpty())
353   Записывает в OutErrorMessage значение LOCTEXT("EmptyNamesAreNotAllowed", "Empty names are not allowed.")
354   Возвращает false
357 Если (FChar::IsDigit(InNewName[0]))
359   Записывает в OutErrorMessage значение LOCTEXT("NamesCannotStartWithADigit", "Names cannot start with a digit.")
360   Возвращает false
363 Цикл — for (int32 i = 0; i < InNewName.Len(); ++i)
365   Объявляет — TCHAR& C = InNewName[i];
367   Объявляет — const bool bGoodChar = FChar::IsAlpha(C) || // Any letter (C == '_') || (C == '-') || (C == ' ') || // _ - space anytime FChar::IsDigit(C);
371   Если (!bGoodChar)
373     Объявляет — const FText Character = FText::FromString(InNewName.Mid(i, 1));
374     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("CharacterNotAllowedFormat", "'{0}' not allowed."), Character)
375     Возвращает false
379 Если (InNewName.Len() > 100)
381   Записывает в OutErrorMessage значение LOCTEXT("NameIsTooLong", "Name is too long.")
382   Возвращает false
385 Возвращает true
```

<a id="sym-345417"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 388 · function

```
bool UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName(FString InCategoryPath,FString InNewName,FText & OutErrorMessage)
```

AST · строки 388–417

```
390 Если (!ValidateName(InNewName, OutErrorMessage))
392   Возвращает false
395 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
398   Если (Template->NodeLayout.Categories.ContainsByPredicate([&InNewName](const FRigVMPinCategory& InPinCategory) { bool bFound = false; UE::String::ParseTokens(InPinCategory.Path, TEXT('|'), [&bFound, &InNewName](FStringView InView) { if (InView.Equals(InNewName, ESearchCase::IgnoreCase)) { bFound = true; } }); return bFound; }))
411     Записывает в OutErrorMessage значение LOCTEXT("NameIsAlreadyUsed", "Duplicate name.")
412     Возвращает false
416 Возвращает true
```

<a id="sym-345418"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName::__anon20188b3f0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 399 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName::__anon20188b3f0702(const FRigVMPinCategory& InPinCategory)
```

Лямбда AST · строки 399–409

```
398 Захват лямбды — [&InNewName]
400 Объявляет — bool bFound = false;
401 Вызывает UE::String::ParseTokens(InPinCategory.Path, TEXT('|'), [&bFound, &InNewName](FStringView InView) { if (InView.Equals(InNewName, ESearchCase::IgnoreCase)) { bFound = true; } })
408 Возвращает bFound
```

<a id="sym-345419"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName::__anon20188b3f0702::__anon20188b3f0802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 402 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName::__anon20188b3f0702::__anon20188b3f0802(FStringView InView)
```

Лямбда AST · строки 402–407

```
401 Захват лямбды — [&bFound, &InNewName]
403 Если (InView.Equals(InNewName, ESearchCase::IgnoreCase))
405   Записывает в bFound значение true
```

<a id="sym-345420"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 419 · function

```
bool UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName(FString InPinPath,FString InNewName,FText & OutErrorMessage)
```

AST · строки 419–458

```
421 Если (!ValidateName(InNewName, OutErrorMessage))
423   Возвращает false
426 Если (UUAFGraphNodeTemplate* Template = WeakTemplate.Get())
428   Объявляет — const TArray<FString> UncategorizedPins = GetUncategorizedPins();
430   Если (UncategorizedPins.ContainsByPredicate([&InNewName](const FString& InPinName) { bool bFound = false; UE::String::ParseTokens(InPinName, TEXT('.'), [&bFound, &InNewName](FStringView InView) { if (InView.Equals(InNewName, ESearchCase::IgnoreCase)) { bFound = true; } }); return bFound; }))
443     Записывает в OutErrorMessage значение LOCTEXT("NameIsAlreadyUsedWithinPin", "Duplicate named pin.")
444     Возвращает false
447   Перебор — for (const TPair<FString, FString>& StringPair : Template->NodeLayout.DisplayNames)
449     Если (StringPair.Value.Equals(InNewName, ESearchCase::IgnoreCase))
451       Записывает в OutErrorMessage значение LOCTEXT("NameIsAlreadyUsedWithinPin", "Duplicate named pin.")
452       Возвращает false
457 Возвращает true
```

<a id="sym-345421"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName::__anon20188b3f0902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 431 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName::__anon20188b3f0902(const FString& InPinName)
```

Лямбда AST · строки 431–441

```
430 Захват лямбды — [&InNewName]
432 Объявляет — bool bFound = false;
433 Вызывает UE::String::ParseTokens(InPinName, TEXT('.'), [&bFound, &InNewName](FStringView InView) { if (InView.Equals(InNewName, ESearchCase::IgnoreCase)) { bFound = true; } })
440 Возвращает bFound
```

<a id="sym-345422"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName::__anon20188b3f0902::__anon20188b3f0a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 434 · function

```
UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName::__anon20188b3f0902::__anon20188b3f0a02(FStringView InView)
```

Лямбда AST · строки 434–439

```
433 Захват лямбды — [&bFound, &InNewName]
435 Если (InView.Equals(InNewName, ESearchCase::IgnoreCase))
437   Записывает в bFound значение true
```

<a id="sym-345423"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayoutHash

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.cpp, строка 460 · function

```
uint32 UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayoutHash() const
```

AST · строки 460–473

```
462 Объявляет — uint32 Hash = 0;
463 Если (const FRigVMNodeLayout* Layout = GetNodeLayout())
465   Записывает в Hash значение HashCombine(Hash, GetTypeHash(*Layout))
467 Объявляет — const TArray<FString> UncategorizedPins = GetUncategorizedPins();
468 Перебор — for(const FString& UncategorizedPin : UncategorizedPins)
470   Записывает в Hash значение HashCombine(Hash, GetTypeHash(UncategorizedPin))
472 Возвращает Hash
```

<a id="sym-345424"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::CustomizeDetails

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 18 · prototype

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0346.md#sym-345395)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-345425"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 20 · prototype

```
const FRigVMNodeLayout * UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayout() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345397)

<a id="sym-345426"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetUncategorizedPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 21 · prototype

```
TArray<FString> UE::UAF::Editor::FGraphNodeTemplateDetails::GetUncategorizedPins() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345398)

<a id="sym-345427"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 22 · prototype

```
TArray<FRigVMPinCategory> UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategories() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345399)

<a id="sym-345428"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 23 · prototype

```
FString UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinCategory(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345400)

<a id="sym-345429"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIndexInCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 24 · prototype

```
int32 UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIndexInCategory(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345401)

<a id="sym-345430"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinLabel

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 25 · prototype

```
FString UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinLabel(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345402)

<a id="sym-345431"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 26 · prototype

```
FLinearColor UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinColor(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345403)

<a id="sym-345432"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIcon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 27 · prototype

```
const FSlateBrush * UE::UAF::Editor::FGraphNodeTemplateDetails::GetPinIcon(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345404)

<a id="sym-345433"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryAdded

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 28 · prototype

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryAdded(FString InCategory)
```

[Разбор связанной реализации](symbols-0346.md#sym-345405)

<a id="sym-345434"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRemoved

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 29 · prototype

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRemoved(FString InCategory)
```

[Разбор связанной реализации](symbols-0346.md#sym-345407)

<a id="sym-345435"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRenamed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 30 · prototype

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandleCategoryRenamed(FString InOldCategory,FString InNewCategory)
```

[Разбор связанной реализации](symbols-0346.md#sym-345409)

<a id="sym-345436"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 31 · prototype

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinCategoryChanged(FString InPinPath,FString InCategory)
```

[Разбор связанной реализации](symbols-0346.md#sym-345411)

<a id="sym-345437"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinLabelChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 32 · prototype

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinLabelChanged(FString InPinPath,FString InNewLabel)
```

[Разбор связанной реализации](symbols-0346.md#sym-345414)

<a id="sym-345438"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinIndexInCategoryChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 33 · prototype

```
void UE::UAF::Editor::FGraphNodeTemplateDetails::HandlePinIndexInCategoryChanged(FString InPinPath,int32 InIndexInCategory)
```

[Разбор связанной реализации](symbols-0346.md#sym-345415)

<a id="sym-345439"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::ValidateName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 34 · prototype

```
bool UE::UAF::Editor::FGraphNodeTemplateDetails::ValidateName(FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0346.md#sym-345416)

<a id="sym-345440"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 35 · prototype

```
bool UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidateCategoryName(FString InCategoryPath,FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0346.md#sym-345417)

<a id="sym-345441"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 36 · prototype

```
bool UE::UAF::Editor::FGraphNodeTemplateDetails::HandleValidatePinDisplayName(FString InPinPath,FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0346.md#sym-345420)

<a id="sym-345442"></a>

## UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayoutHash

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/GraphNodeTemplateDetails.h, строка 37 · prototype

```
uint32 UE::UAF::Editor::FGraphNodeTemplateDetails::GetNodeLayoutHash() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345423)

<a id="sym-345443"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnShouldFilterPostProcessAnimation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.cpp, строка 14 · function

```
bool UE::UAF::Editor::FPostProcessAnimationCustomization::OnShouldFilterPostProcessAnimation(const FAssetData & AssetData)
```

AST · строки 14–18

```
16 Объявляет — static TArray<UClass*> AllowedClasses(FAssetDataFactory::GetRegisteredObjectClasses());
17 Возвращает (AllowedClasses.Contains(AssetData.GetClass()) == false)
```

<a id="sym-345444"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::GetCurrentPostProcessAnimationPath

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.cpp, строка 20 · function

```
FString UE::UAF::Editor::FPostProcessAnimationCustomization::GetCurrentPostProcessAnimationPath(USkeletalMesh * SkeletalMesh)
```

AST · строки 20–32

```
22 Если (SkeletalMesh)
24   Объявляет — UPostProcessAnimationUserAssetData* UserAssetData = Cast<UPostProcessAnimationUserAssetData>(SkeletalMesh->GetAssetUserDataOfClass(UPostProcessAnimationUserAssetData::StaticClass()));
25   Если (UserAssetData)
27     Возвращает UserAssetData->AnimationAsset.GetPath()
31 Возвращает {}
```

<a id="sym-345445"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnSetPostProcessAnimation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.cpp, строка 34 · function

```
void UE::UAF::Editor::FPostProcessAnimationCustomization::OnSetPostProcessAnimation(const FAssetData & AssetData,TStrongObjectPtr<USkeletalMesh> SkeletalMesh)
```

AST · строки 34–64

```
36 Если (SkeletalMesh)
38   Объявляет — UPostProcessAnimationUserAssetData* UserAssetData = Cast<UPostProcessAnimationUserAssetData>(SkeletalMesh->GetAssetUserDataOfClass(UPostProcessAnimationUserAssetData::StaticClass()));
41   Объявляет — UObject* NewlySelectedAnimAsset = AssetData.GetAsset();
42   Если (NewlySelectedAnimAsset)
45     Если (UserAssetData)
48       Записывает в UserAssetData->AnimationAsset значение NewlySelectedAnimAsset
50     Иначе
53       Записывает в UserAssetData значение NewObject<UPostProcessAnimationUserAssetData>(SkeletalMesh.Get())
54       Записывает в UserAssetData->AnimationAsset значение NewlySelectedAnimAsset
55       Вызывает SkeletalMesh->AddAssetUserData(UserAssetData)
58   Иначе
61     Вызывает SkeletalMesh->RemoveUserDataOfClass(UPostProcessAnimationUserAssetData::StaticClass())
```

<a id="sym-345446"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.cpp, строка 66 · function

```
void UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails(IDetailLayoutBuilder & DetailLayout,TWeakObjectPtr<USkeletalMesh> SkeletalMeshWeak)
```

AST · строки 66–97

```
68 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
70 Объявляет — IDetailCategoryBuilder& SkelMeshCategory = DetailLayout.EditCategory("Animation");
72 Объявляет — const FText PropertyText = FText::FromString("Post-Process Animation");
73 Объявляет — FDetailWidgetRow& PostProcessAnimGraphRow = SkelMeshCategory.AddCustomRow(PropertyText);
74 Операция — PostProcessAnimGraphRow.NameContent() [ SNew(STextBlock) .Text(PropertyText) .Font(DetailFontInfo) ]
81 Объявляет — TSharedPtr<SObjectPropertyEntryBox> PostProcessAnimGraphWidget = SNew(SObjectPropertyEntryBox) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateStatic(&FPostProcessAnimationCustomization::OnShouldFilterPostProcessAnimation)) .ObjectPath_Lambda([SkeletalMeshWeak]() { return GetCurrentPostProcessAnimationPath(SkeletalMeshWeak.Get()); }) .OnObjectChanged_Lambda([SkeletalMeshWeak](const FAssetData& AssetData) { OnSetPostProcessAnimation(AssetData, SkeletalMeshWeak.Pin()); }) ;
93 Операция — PostProcessAnimGraphRow.ValueContent() [ PostProcessAnimGraphWidget.ToSharedRef() ]
```

<a id="sym-345447"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails::__anonc695de830102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.cpp, строка 84 · function

```
UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails::__anonc695de830102()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [SkeletalMeshWeak]
85 Возвращает GetCurrentPostProcessAnimationPath(SkeletalMeshWeak.Get())
```

<a id="sym-345448"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails::__anonc695de830202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.cpp, строка 88 · function

```
UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails::__anonc695de830202(const FAssetData& AssetData)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [SkeletalMeshWeak]
89 Вызывает OnSetPostProcessAnimation(AssetData, SkeletalMeshWeak.Pin())
```

<a id="sym-345449"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnShouldFilterPostProcessAnimation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.h, строка 15 · prototype

```
bool UE::UAF::Editor::FPostProcessAnimationCustomization::OnShouldFilterPostProcessAnimation(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345443)

<a id="sym-345450"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::GetCurrentPostProcessAnimationPath

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.h, строка 16 · prototype

```
FString UE::UAF::Editor::FPostProcessAnimationCustomization::GetCurrentPostProcessAnimationPath(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0346.md#sym-345444)

<a id="sym-345451"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnSetPostProcessAnimation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.h, строка 17 · prototype

```
void UE::UAF::Editor::FPostProcessAnimationCustomization::OnSetPostProcessAnimation(const FAssetData & AssetData,TStrongObjectPtr<USkeletalMesh> SkeletalMesh)
```

[Разбор связанной реализации](symbols-0346.md#sym-345445)

<a id="sym-345452"></a>

## UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/PostProcessAnimationCustomization.h, строка 18 · prototype

```
void UE::UAF::Editor::FPostProcessAnimationCustomization::OnCustomizeMeshDetails(IDetailLayoutBuilder & DetailLayout,TWeakObjectPtr<USkeletalMesh> SkeletalMeshWeak)
```

[Разбор связанной реализации](symbols-0346.md#sym-345446)

<a id="sym-345453"></a>

## SAnimNextGraphNode::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/SAnimNextGraphNode.cpp, строка 10 · function

```
void SAnimNextGraphNode::Construct(const FArguments & InArgs)
```

AST · строки 10–13

```
12 Вызывает SRigVMGraphNode::Construct(SRigVMGraphNode::FArguments().GraphNodeObj(InArgs._GraphNodeObj))
```

<a id="sym-345454"></a>

## SAnimNextGraphNode::CreateIconWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/SAnimNextGraphNode.cpp, строка 15 · function

```
TSharedRef<SWidget> SAnimNextGraphNode::CreateIconWidget()
```

AST · строки 15–37

```
17 Объявляет — UAnimNextEdGraphNode* AnimNextEdGraphNode = Cast<UAnimNextEdGraphNode>(GraphNode);
18 Объявляет — UAnimNextTraitStackUnitNode* TraitStackNode = AnimNextEdGraphNode != nullptr ? Cast<UAnimNextTraitStackUnitNode>(AnimNextEdGraphNode->GetModelNode()) : nullptr;
19 Если (TraitStackNode == nullptr)
21   Возвращает SRigVMGraphNode::CreateIconWidget()
25 Записывает в IconColor значение FLinearColor::White
26 Вызывает GraphNode->GetIconAndTint(IconColor)
28 Возвращает SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image(TraitStackNode->GetDefaultNodeIconBrush()) .ColorAndOpacity(this, &SAnimNextGraphNode::GetNodeTitleIconColor) ]
```

<a id="sym-345455"></a>

## SAnimNextGraphNode::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/SAnimNextGraphNode.h, строка 13 · function

```
SAnimNextGraphNode::SLATE_BEGIN_ARGS(SAnimNextGraphNode)
```

AST · строки 13–15

```
14 Инициализирует — : _GraphNodeObj(nullptr)
15 Пустое тело функции.
```

<a id="sym-345456"></a>

## SAnimNextGraphNode::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/SAnimNextGraphNode.h, строка 17 · prototype

```
SAnimNextGraphNode::SLATE_ARGUMENT(UAnimNextEdGraphNode *,GraphNodeObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-345457"></a>

## SAnimNextGraphNode::CreateIconWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/SAnimNextGraphNode.h, строка 25 · prototype

```
TSharedRef<SWidget> SAnimNextGraphNode::CreateIconWidget()
```

[Разбор связанной реализации](symbols-0346.md#sym-345454)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-345458"></a>

## UE::UAF::Editor::STraitEditorView::STraitEditorView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 35 · function

```
UE::UAF::Editor::STraitEditorView::STraitEditorView()
```

AST · строки 35–39

```
36 Инициализирует — : TraitEditorSharedData(MakeShared<FTraitEditorSharedData>())
38 Записывает в TraitEditorSharedData->CurrentTraitsDataShared значение MakeShared<TArray<TSharedPtr<FTraitDataEditorDef>>>()
```

<a id="sym-345459"></a>

## UE::UAF::Editor::STraitEditorView::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 41 · function

```
void UE::UAF::Editor::STraitEditorView::Construct(const FArguments & InArgs,TWeakPtr<UE::Workspace::IWorkspaceEditor> InWorkspaceEditorWeak)
```

AST · строки 41–90

```
43 Записывает в WorkspaceEditorWeak значение MoveTemp(InWorkspaceEditorWeak)
45 Объявляет — TWeakObjectPtr<UAnimNextEdGraphNode> EdGraphNodeWeak = TraitEditorSharedData->EdGraphNodeWeak;
47 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GetOptionsMenuWidget() ] + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.f, 10.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) [ SAssignNew(TraitListWidget, STraitListView, TraitEditorSharedData) .OnTraitClicked(STraitListView::FOnTraitClicked::CreateSP(this, &STraitEditorView::OnTraitClicked)) .OnGetSelectedTraitData(STraitListView::FOnGetSelectedTraitData::CreateSP(this, &STraitEditorView::OnGetSelectedTraitData)) ] + SHorizontalBox::Slot() .FillWidth(1.0) [ SAssignNew(TraitStackWidget, STraitStackView, TraitEditorSharedData) .OnTraitDeleteRequest(STraitStackView::FOnStackTraitDeleteRequest::CreateSP(this, &STraitEditorView::OnTraitDeleteRequest)) .OnStatckTraitSelectionChanged(STraitStackView::FOnStatckTraitSelectionChanged::CreateSP(this, &STraitEditorView::OnStatckTraitSelectionChanged)) .OnStackTraitDragAccepted(STraitStackView::FOnStackTraitDragAccepted::CreateSP(this, &STraitEditorView::OnStackTraitDragAccepted)) ] ] ] ] ]
```

<a id="sym-345460"></a>

## UE::UAF::Editor::STraitEditorView::SetTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 92 · function

```
void UE::UAF::Editor::STraitEditorView::SetTraitData(const FTraitStackData & InTraitStackData)
```

AST · строки 92–109

```
94 Объявляет — UAnimNextEdGraphNode* AnimNextEdGraphNode = InTraitStackData.EdGraphNodeWeak.Get();
97 Если (AnimNextEdGraphNode && !UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode(AnimNextEdGraphNode->GetModelNode()))
99   Записывает в TraitEditorSharedData->EdGraphNodeWeak значение nullptr
101 Иначе
103   Записывает в TraitEditorSharedData->EdGraphNodeWeak значение InTraitStackData.EdGraphNodeWeak
106 Вызывает GenerateTraitStackData(TraitEditorSharedData->EdGraphNodeWeak, TraitEditorSharedData)
108 Вызывает Refresh()
```

<a id="sym-345461"></a>

## UE::UAF::Editor::STraitEditorView::OnTraitClicked

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 111 · function

```
FReply UE::UAF::Editor::STraitEditorView::OnTraitClicked(const FTraitUID InClickedTraitUID)
```

AST · строки 111–142

```
113 Объявляет — FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
114 Если (const FTrait* Trait = TraitRegistry.Find(InClickedTraitUID))
116   Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(TraitEditorSharedData->EdGraphNodeWeak))
118     Если (UAnimNextController* Controller = Cast<UAnimNextController>(EdGraphNode->GetController()))
120       Объявляет — int32 TraitIndex = INDEX_NONE;
121       Объявляет — TSharedPtr<FTraitDataEditorDef> SwapTraitData = FTraitEditorUtils::FindTraitInCurrentStackData(SelectedTraitUID, TraitEditorSharedData->CurrentTraitsDataShared, &TraitIndex);
123       Объявляет — const bool bIsAddingMissingBaseTrait = Trait->GetTraitMode() == ETraitMode::Base && TraitIndex == 0 && (*TraitEditorSharedData->CurrentTraitsDataShared)[0]->TraitUID == FTraitUID();
124       Объявляет — const int32 PinIndex = GetTraitPinIndex(EdGraphNode, SwapTraitData, TraitIndex);
126       Объявляет — const FName NewTraitTypeName = *Trait->GetTraitName();
127       Если (TraitIndex == INDEX_NONE || bIsAddingMissingBaseTrait)
129         Вызывает Controller->AddTraitByName(EdGraphNode->GetFName(), NewTraitTypeName, PinIndex,TEXT(""), true, true)
131       Иначе
133         Вызывает Controller->SwapTraitByName(EdGraphNode->GetFName(), SwapTraitData->TraitName, PinIndex, NewTraitTypeName, TEXT(""), true, true)
138   Возвращает FReply::Handled()
141 Возвращает FReply::Unhandled()
```

<a id="sym-345462"></a>

## UE::UAF::Editor::STraitEditorView::OnGetSelectedTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 144 · function

```
TWeakPtr<FTraitDataEditorDef> UE::UAF::Editor::STraitEditorView::OnGetSelectedTraitData() const
```

Возвращает результат StackSelectedTrait.ToWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает StackSelectedTrait.ToWeakPtr()
```

<a id="sym-345463"></a>

## UE::UAF::Editor::STraitEditorView::OnTraitDeleteRequest

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 149 · function

```
FReply UE::UAF::Editor::STraitEditorView::OnTraitDeleteRequest(const FTraitUID InTraitUIDToDelete)
```

AST · строки 149–176

```
151 Если (TArray<TSharedPtr<FTraitDataEditorDef>>* CurrentTraitsData = TraitEditorSharedData->CurrentTraitsDataShared.Get())
153   Объявляет — const int32 Num = CurrentTraitsData->Num();
154   Цикл — for (int32 i = Num - 1; i >= 0; --i)
156     Объявляет — TSharedPtr<FTraitDataEditorDef>& TraitDataEditorDef = (*CurrentTraitsData)[i];
157     Если (TraitDataEditorDef->TraitUID == InTraitUIDToDelete)
159       Если (TraitEditorSharedData->EdGraphNodeWeak.IsValid())
161         Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(TraitEditorSharedData->EdGraphNodeWeak.Get()))
163           Если (UAnimNextController* Controller = Cast<UAnimNextController>(EdGraphNode->GetController()))
165             Вызывает Controller->RemoveTraitByName(EdGraphNode->GetFName(), TraitDataEditorDef->TraitName, true, true)
170       Возвращает FReply::Handled()
175 Возвращает FReply::Unhandled()
```

<a id="sym-345464"></a>

## UE::UAF::Editor::STraitEditorView::OnStackTraitDragAccepted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 178 · function

```
FReply UE::UAF::Editor::STraitEditorView::OnStackTraitDragAccepted(const FTraitUID DraggedTraitUID,const FTraitUID TargetTraitUID,EItemDropZone DropZone)
```

AST · строки 178–186

```
180 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSPLambda(this, [this, DraggedTraitUID, TargetTraitUID, DropZone]() { ExecuteTraitDrag(DraggedTraitUID, TargetTraitUID, DropZone); }))
185 Возвращает FReply::Handled()
```

<a id="sym-345465"></a>

## UE::UAF::Editor::STraitEditorView::OnStackTraitDragAccepted::__anonbca952fe0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 181 · function

```
UE::UAF::Editor::STraitEditorView::OnStackTraitDragAccepted::__anonbca952fe0102()
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [this, DraggedTraitUID, TargetTraitUID, DropZone]
182 Вызывает ExecuteTraitDrag(DraggedTraitUID, TargetTraitUID, DropZone)
```

<a id="sym-345466"></a>

## UE::UAF::Editor::STraitEditorView::ExecuteTraitDrag

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 188 · function

```
void UE::UAF::Editor::STraitEditorView::ExecuteTraitDrag(const FTraitUID DraggedTraitUID,const FTraitUID TargetTraitUID,EItemDropZone DropZone)
```

AST · строки 188–238

```
190 Объявляет — FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
192 Объявляет — const FTrait* DraggedTrait = TraitRegistry.Find(DraggedTraitUID);
194 Если (DraggedTrait != nullptr)
196   Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(TraitEditorSharedData->EdGraphNodeWeak))
198     Если (UAnimNextController* Controller = Cast<UAnimNextController>(EdGraphNode->GetController()))
200       Объявляет — int32 TargetTraitIndex = INDEX_NONE;
201       Объявляет — TSharedPtr<FTraitDataEditorDef> SwapTraitData = FTraitEditorUtils::FindTraitInCurrentStackData(TargetTraitUID, TraitEditorSharedData->CurrentTraitsDataShared, &TargetTraitIndex);
202       Объявляет — const int32 PinIndex = GetTraitPinIndex(EdGraphNode, SwapTraitData, TargetTraitIndex);
203       Объявляет — const bool bIsAddingMissingBaseTrait = DraggedTrait->GetTraitMode() == ETraitMode::Base && TargetTraitIndex == 0 && (*TraitEditorSharedData->CurrentTraitsDataShared)[0]->TraitUID == FTraitUID();
205       Если (TargetTraitIndex != INDEX_NONE || bIsAddingMissingBaseTrait)
207         Объявляет — const FName DraggedTraitTypeName = *DraggedTrait->GetTraitName();
209         Если (DropZone == EItemDropZone::OntoItem)
211           Если (bIsAddingMissingBaseTrait)
213             Вызывает Controller->AddTraitByName(EdGraphNode->GetFName(), DraggedTraitTypeName, PinIndex, TEXT(""), true, true)
215           Иначе
217             Вызывает Controller->SwapTraitByName(EdGraphNode->GetFName(), SwapTraitData->TraitName, PinIndex, DraggedTraitTypeName, TEXT(""), true, true)
220         Иначе
222           Объявляет — int32 DraggedTraitIndex = INDEX_NONE;
223           Объявляет — TSharedPtr<FTraitDataEditorDef> DraggedTraitData = FTraitEditorUtils::FindTraitInCurrentStackData(DraggedTraitUID, TraitEditorSharedData->CurrentTraitsDataShared, &DraggedTraitIndex);
225           Если (DraggedTraitIndex != INDEX_NONE)
227             Вызывает Controller->SetTraitPinIndex(EdGraphNode->GetFName(), DraggedTraitData->TraitName, PinIndex + 1, true, true)
229           Иначе
231             Вызывает Controller->AddTraitByName(EdGraphNode->GetFName(), DraggedTraitTypeName, PinIndex + 1, TEXT(""), true, true)
```

<a id="sym-345467"></a>

## UE::UAF::Editor::STraitEditorView::OnStatckTraitSelectionChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 240 · function

```
void UE::UAF::Editor::STraitEditorView::OnStatckTraitSelectionChanged(const FTraitUID InTraitSelected)
```

AST · строки 240–245

```
242 Записывает в SelectedTraitUID значение InTraitSelected
244 Записывает в StackSelectedTrait значение InTraitSelected != FTraitUID() ? FTraitEditorUtils::FindTraitInCurrentStackData(InTraitSelected, TraitEditorSharedData->CurrentTraitsDataShared) : nullptr
```

<a id="sym-345468"></a>

## UE::UAF::Editor::STraitEditorView::Refresh

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 247 · function

```
void UE::UAF::Editor::STraitEditorView::Refresh()
```

AST · строки 247–251

```
249 Вызывает RefreshTraitStackTraitsStatus()
250 Вызывает RefreshWidgets()
```

<a id="sym-345469"></a>

## UE::UAF::Editor::STraitEditorView::RefreshWidgets

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 253 · function

```
void UE::UAF::Editor::STraitEditorView::RefreshWidgets()
```

AST · строки 253–257

```
255 Вызывает TraitListWidget->RefreshList()
256 Вызывает TraitStackWidget->RefreshList()
```

<a id="sym-345470"></a>

## UE::UAF::Editor::STraitEditorView::RefreshTraitStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 259 · function

```
void UE::UAF::Editor::STraitEditorView::RefreshTraitStack()
```

AST · строки 259–265

```
261 Вызывает GenerateTraitStackData(TraitEditorSharedData->EdGraphNodeWeak, TraitEditorSharedData)
262 Вызывает RefreshTraitStackTraitsStatus()
264 Вызывает TraitStackWidget->RefreshList()
```

<a id="sym-345471"></a>

## UE::UAF::Editor::STraitEditorView::OnRequestRefresh

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 267 · function

```
void UE::UAF::Editor::STraitEditorView::OnRequestRefresh()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает Refresh()
```

<a id="sym-345472"></a>

## UE::UAF::Editor::STraitEditorView::RefreshTraitStackTraitsStatus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 272 · function

```
void UE::UAF::Editor::STraitEditorView::RefreshTraitStackTraitsStatus()
```

AST · строки 272–330

```
274 Если (TraitEditorSharedData->CurrentTraitsDataShared.IsValid())
276   Если (TraitEditorSharedData->EdGraphNodeWeak.IsValid())
278     Записывает в TraitEditorSharedData->bStackContainsErrors значение false
280     Объявляет — TArray<TSharedPtr<FTraitDataEditorDef>>& CurrentTraitsData = *(TraitEditorSharedData->CurrentTraitsDataShared.Get());
282     Объявляет — TArray<TSharedRef<FTokenizedMessage>> Messages;
284     Объявляет — const int32 NumTraits = CurrentTraitsData.Num();
285     Цикл — for (int32 i = NumTraits - 1; i >= 0; i--)
287       Объявляет — TSharedPtr<FTraitDataEditorDef>& TraitData = CurrentTraitsData[i];
288       Вызывает UpdateTraitStatusInStack(CurrentTraitsData, i, TraitData)
290       Перебор — for (FTraitInterfaceUID TtaitInterfaceUID : TraitData->StackStatus.MissingInterfaces)
292         Вызывает TraitEditorSharedData->StackMissingInterfaces.AddUnique(TtaitInterfaceUID)
294         Объявляет — const int32 StackUsedInterfacesIndex = TraitEditorSharedData->StackUsedInterfaces.Find(TtaitInterfaceUID);
295         Вызывает ensure(StackUsedInterfacesIndex != INDEX_NONE)
296         Вызывает TraitEditorSharedData->StackUsedInteraceMissingIndexes.AddUnique(StackUsedInterfacesIndex)
299       Если (TraitData->StackStatus.StatusMessages.Num() > 0)
301         Записывает в TraitEditorSharedData->bStackContainsErrors значение true
303         Перебор — for (const FTraitStackTraitStatus::FStatusMessage& StatusMessage : TraitData->StackStatus.StatusMessages)
305           Объявляет — const EMessageSeverity::Type Severity = (StatusMessage.Status == FTraitStackTraitStatus::EStackStatus::Warning) ? EMessageSeverity::Warning : EMessageSeverity::Error;
306           Объявляет — const FText& MessageText = StatusMessage.MessageText;
307           Вызывает Messages.Add(FTokenizedMessage::Create(Severity, FText::Format(LOCTEXT("TraitEditorLogTraitNameErrorFormat", "{0}: {1}"), TraitData->TraitDisplayName, MessageText)))
311         Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WorkspaceEditorWeak.Pin())
313           Вызывает WorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId(UE::UAF::Editor::CompilerResultsTabName))
318     Если (Messages.Num())
320       Объявляет — FMessageLog Log("AnimNextCompilerResults");
321       Вызывает Log.NewPage(LOCTEXT("TraitStackCompileResults", "Trait Stack Compilation"))
322       Вызывает Log.AddMessages(Messages)
325   Иначе
327     Вызывает TraitEditorSharedData->CurrentTraitsDataShared->Reset()
```

<a id="sym-345473"></a>

## UE::UAF::Editor::STraitEditorView::UpdateTraitStatusInStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 332 · function

```
void UE::UAF::Editor::STraitEditorView::UpdateTraitStatusInStack(const TArray<TSharedPtr<FTraitDataEditorDef>> & CurrentTraitsData,int32 TraitIndex,TSharedPtr<FTraitDataEditorDef> & TraitData)
```

AST · строки 332–422

```
334 Выбор ветви — switch (TraitData->TraitMode)
336   Ветка ETraitMode::Base
338     Если (TraitData->TraitUID == FTraitUID())
340       Вызывает TraitData->StackStatus.StatusMessages.Add(FTraitStackTraitStatus::FStatusMessage(FTraitStackTraitStatus::EStackStatus::Error, FText(LOCTEXT("TraitStatusInStack_InvalidBaseTrait", "Base Trait Data is Invalid. Please, select a new Base Trait."))))
341       Завершает вызов без значения
343     Если (CurrentTraitsData[0]->TraitUID != TraitData->TraitUID)
345       Вызывает TraitData->StackStatus.StatusMessages.Add(FTraitStackTraitStatus::FStatusMessage(FTraitStackTraitStatus::EStackStatus::Error, FText(LOCTEXT("TraitStatusInStack_BaseNotAtTop", "Base Traits should be the first Trait in the Stack."))))
346       Завершает вызов без значения
348     Выходит из ближайшего цикла или switch — break;
350   Ветка ETraitMode::Additive
352     Если (TraitData->TraitUID == FTraitUID())
354       Вызывает TraitData->StackStatus.StatusMessages.Add(FTraitStackTraitStatus::FStatusMessage(FTraitStackTraitStatus::EStackStatus::Error, FText(LOCTEXT("TraitStatusInStack_InvalidAdditiveTrait", "Additive Trait Data is Invalid. Please, fix the Stack."))))
355       Завершает вызов без значения
357     Если (CurrentTraitsData[0]->TraitUID == TraitData->TraitUID)
359       Вызывает TraitData->StackStatus.StatusMessages.Add(FTraitStackTraitStatus::FStatusMessage(FTraitStackTraitStatus::EStackStatus::Error, FText(LOCTEXT("TraitStatusInStack_AdditiveAtTop", "Additive Traits can not be at the Top of the Stack."))))
360       Завершает вызов без значения
362     Выходит из ближайшего цикла или switch — break;
364   Ветка default
366     Вызывает TraitData->StackStatus.StatusMessages.Add(FTraitStackTraitStatus::FStatusMessage(FTraitStackTraitStatus::EStackStatus::Error, FText(LOCTEXT("TraitStatusInStack_InvalidTraitData", "Trait data is invalid, please correct the Stack."))))
367     Выходит из ближайшего цикла или switch — break;
371 Объявляет — const TArray<FTraitInterfaceUID>& RequiredInterfaces = TraitData->RequiredInterfaces;
373 Объявляет — const int32 NumRequired = RequiredInterfaces.Num();
374 Если (NumRequired > 0)
376   Цикл — for (int32 RequiredIndex = 0; RequiredIndex < NumRequired; RequiredIndex++)
378     Объявляет — const FTraitInterfaceUID& RequiredInterface = RequiredInterfaces[RequiredIndex];
380     Объявляет — bool bFound = false;
381     Объявляет — const int32 StartIndex = (TraitData->TraitMode == ETraitMode::Base) ? CurrentTraitsData.Num() - 1 // Base traits scan all stack to find a valid interface : TraitIndex;
385     Цикл — for (int32 SearchStartIndex = StartIndex; SearchStartIndex >= 0 && !bFound; SearchStartIndex--)
387       Объявляет — const TSharedPtr<FTraitDataEditorDef>& ParentTraitData = CurrentTraitsData[SearchStartIndex];
389       Объявляет — const TArray<FTraitInterfaceUID>& ParentImplementedInterfaces = ParentTraitData->ImplementedInterfaces;
391       Перебор — for (const FTraitInterfaceUID& ParentImplementedInterface : ParentImplementedInterfaces)
393         Если (ParentImplementedInterface == RequiredInterface)
395           Записывает в bFound значение true
396           Выходит из ближайшего цикла или switch — break;
400     Если (!bFound)
402       Вызывает TraitData->StackStatus.MissingInterfaces.Add(RequiredInterface)
406   Перебор — for (const FTraitInterfaceUID& MissingInterface : TraitData->StackStatus.MissingInterfaces)
408     Если (const ITraitInterface* TraitInterface = FTraitInterfaceRegistry::Get().Find(MissingInterface))
410       Объявляет — const FText InterfaceName(TraitInterface->GetDisplayName());
411       Объявляет — const FText MissingError = FText::Format(LOCTEXT("TraitStatusInStack_MissingInterface", "Trait {0} requires a parent implementing interface {1}"), TraitData->TraitDisplayName, InterfaceName);
412       Вызывает TraitData->StackStatus.StatusMessages.Add(FTraitStackTraitStatus::FStatusMessage(FTraitStackTraitStatus::EStackStatus::Warning, MissingError))
417 Записывает в TraitData->StackStatus.TraitStatus значение TraitData->StackStatus.HasErrors() ? FTraitStackTraitStatus::EStackStatus::Error : TraitData->StackStatus.HasWarnings() ? FTraitStackTraitStatus::EStackStatus::Warning : FTraitStackTraitStatus::EStackStatus::Ok
```

<a id="sym-345474"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 424 · function

```
TSharedRef<SWidget> UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget()
```

AST · строки 424–527

```
426 Объявляет — TSharedPtr<SImage> FilterImage = SNew(SImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground());
430 Объявляет — FMenuBuilder DetailViewOptions(true, nullptr);
432 Объявляет — TSharedPtr<FTraitEditorSharedData>& TraitEditorSharedDataLocal = TraitEditorSharedData;
434 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("TraitEditor_ShowTraitInterfaces", "Show Trait Interfaces"), LOCTEXT("TraitEditor_ShowTraitInterfaces_ToolTip", "Displays Trait Implemented and Required interfaces"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TraitEditorSharedDataLocal]() { if (TraitEditorSharedDataLocal.IsValid()) { // TODO zzz : Store bShowTraitInterfaces in a serialized settings class somewhere TraitEditorSharedDataLocal->bShowTraitInterfaces = !TraitEditorSharedDataLocal->bShowTraitInterfaces; TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors = false; RefreshWidgets(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([TraitEditorSharedDataLocal]() { return (TraitEditorSharedDataLocal.IsValid()) ? TraitEditorSharedDataLocal->bShowTraitInterfaces : false; }) ), NAME_None, EUserInterfaceActionType::Check )
458 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("TraitEditor_ShowTraitInterfaces_Errors", "Show Trait Interfaces If Warnings / Errors"), LOCTEXT("TraitEditor_ShowTraitInterfaces_Errors_ToolTip", "Displays Trait Implemented and Required interfaces if is there any Warning or Error on the Stack"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TraitEditorSharedDataLocal]() { if (TraitEditorSharedDataLocal.IsValid()) { // TODO zzz : Store bShowTraitInterfacesIfWarningsOrErrors in a serialized settings class somewhere TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors = !TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors; TraitEditorSharedDataLocal->bShowTraitInterfaces = false; RefreshWidgets(); //RefreshTraitStack(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([TraitEditorSharedDataLocal]() { return (TraitEditorSharedDataLocal.IsValid()) ? TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors : false; }) ), NAME_None, EUserInterfaceActionType::Check )
482 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("TraitEditor_AdvancedView", "Advanced View"), LOCTEXT("TraitEditor_AdvancedView_ToolTip", "Displays all Traits, including hidden ones"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TraitEditorSharedDataLocal]() { if (TraitEditorSharedDataLocal.IsValid()) { // TODO zzz : Store bShowTraitInterfacesIfWarningsOrErrors in a serialized settings class somewhere TraitEditorSharedDataLocal->bAdvancedView = !TraitEditorSharedDataLocal->bAdvancedView; RefreshWidgets(); //RefreshTraitStack(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([TraitEditorSharedDataLocal]() { return (TraitEditorSharedDataLocal.IsValid()) ? TraitEditorSharedDataLocal->bAdvancedView : false; }) ), NAME_None, EUserInterfaceActionType::Check )
507 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .HAlign(HAlign_Right) [ SNew(SComboButton) .HasDownArrow(false) .ContentPadding(0.0f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ DetailViewOptions.MakeWidget() ] .ButtonContent() [ FilterImage.ToSharedRef() ] ]
```

<a id="sym-345475"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 440 · function

```
UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0202()
```

Лямбда AST · строки 440–448

```
439 Захват лямбды — [this, TraitEditorSharedDataLocal]
441 Если (TraitEditorSharedDataLocal.IsValid())
444   Записывает в TraitEditorSharedDataLocal->bShowTraitInterfaces значение !TraitEditorSharedDataLocal->bShowTraitInterfaces
445   Записывает в TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors значение false
446   Вызывает RefreshWidgets()
```

<a id="sym-345476"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 451 · function

```
UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0302()
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — [TraitEditorSharedDataLocal]
452 Возвращает (TraitEditorSharedDataLocal.IsValid()) ? TraitEditorSharedDataLocal->bShowTraitInterfaces : false
```

<a id="sym-345477"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 464 · function

```
UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0402()
```

Лямбда AST · строки 464–472

```
463 Захват лямбды — [this, TraitEditorSharedDataLocal]
465 Если (TraitEditorSharedDataLocal.IsValid())
468   Записывает в TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors значение !TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors
469   Записывает в TraitEditorSharedDataLocal->bShowTraitInterfaces значение false
470   Вызывает RefreshWidgets()
```

<a id="sym-345478"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 475 · function

```
UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0502()
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [TraitEditorSharedDataLocal]
476 Возвращает (TraitEditorSharedDataLocal.IsValid()) ? TraitEditorSharedDataLocal->bShowTraitInterfacesIfWarningsOrErrors : false
```

<a id="sym-345479"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 488 · function

```
UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0602()
```

Лямбда AST · строки 488–495

```
487 Захват лямбды — [this, TraitEditorSharedDataLocal]
489 Если (TraitEditorSharedDataLocal.IsValid())
492   Записывает в TraitEditorSharedDataLocal->bAdvancedView значение !TraitEditorSharedDataLocal->bAdvancedView
493   Вызывает RefreshWidgets()
```

<a id="sym-345480"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 498 · function

```
UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget::__anonbca952fe0702()
```

Лямбда AST · строки 498–500

```
497 Захват лямбды — [TraitEditorSharedDataLocal]
499 Возвращает (TraitEditorSharedDataLocal.IsValid()) ? TraitEditorSharedDataLocal->bAdvancedView : false
```

<a id="sym-345481"></a>

## UE::UAF::Editor::STraitEditorView::GetTraitPinIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 529 · function

```
int32 UE::UAF::Editor::STraitEditorView::GetTraitPinIndex(UAnimNextEdGraphNode * InEdGraphNode,const TSharedPtr<FTraitDataEditorDef> & InTraitData,int32 InTraitIndex)
```

AST · строки 529–576

```
531 Если (InEdGraphNode == nullptr || !InTraitData.IsValid())
533   Возвращает INDEX_NONE
536 Если (URigVMNode* ModelNode = InEdGraphNode->GetModelNode())
539   Если (InTraitIndex == 0 && TraitEditorSharedData->CurrentTraitsDataShared.IsValid() && TraitEditorSharedData->CurrentTraitsDataShared->Num() > 0 && (*TraitEditorSharedData->CurrentTraitsDataShared)[0]->TraitUID == FTraitUID())
542     Объявляет — const TArray<URigVMPin*> Pins = ModelNode->GetPins();
543     Объявляет — int32 Index = 0;
544     Перебор — for (const URigVMPin* Pin : Pins)
546       Если (!Pin->IsTraitPin() || Pin->IsExecuteContext())
548         Операция — Index++
549         Переходит к следующей итерации — continue;
552       Выходит из ближайшего цикла или switch — break;
554     Возвращает Index
556   Иначе
559     Объявляет — const TArray<URigVMPin*> TraitPins = ModelNode->GetTraitPins();
560     Перебор — for (const URigVMPin* TraitPin : TraitPins)
562       Если (TraitPin->IsExecuteContext())
564         Переходит к следующей итерации — continue;
567       Если (TraitPin->GetFName() == InTraitData->TraitName)
569         Возвращает TraitPin->GetPinIndex()
575 Возвращает INDEX_NONE
```

<a id="sym-345482"></a>

## UE::UAF::Editor::STraitEditorView::GenerateTraitStackData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.cpp, строка 578 · function

```
void UE::UAF::Editor::STraitEditorView::GenerateTraitStackData(const TWeakObjectPtr<UAnimNextEdGraphNode> & EdGraphNodeWeak,TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedData)
```

AST · строки 578–705

```
580 Если (!ensure(InTraitEditorSharedData.IsValid() && InTraitEditorSharedData->CurrentTraitsDataShared.IsValid()))
582   Завершает вызов без значения
585 Объявляет — TArray<TSharedPtr<FTraitDataEditorDef>>& TraitsData = *InTraitEditorSharedData->CurrentTraitsDataShared.Get();
586 Объявляет — TArray<FTraitInterfaceUID>& StackUsedInterfaces = InTraitEditorSharedData->StackUsedInterfaces;
587 Объявляет — TArray<FTraitInterfaceUID>& StackMissingInterfaces = InTraitEditorSharedData->StackMissingInterfaces;
589 Вызывает TraitsData.Reset()
590 Вызывает StackUsedInterfaces.Reset()
591 Вызывает StackMissingInterfaces.Reset()
593 Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(EdGraphNodeWeak.Get()))
595   Если (URigVMNode* ModelNode = EdGraphNode->GetModelNode())
597     Объявляет — int32 NumBaseTraits = 0;
600     Объявляет — const TArray<URigVMPin*> TraitPins = ModelNode->GetTraitPins();
601     Объявляет — const int32 NumPins = TraitPins.Num();
602     Если (NumPins > 0)
604       Объявляет — FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
606       Объявляет — TArray<int32> StackUsedInterfacesNumHits;
607       Вызывает StackUsedInterfacesNumHits.Reset(NumPins)
610       Перебор — for (const URigVMPin* TraitPin : TraitPins)
612         Если (TraitPin->IsExecuteContext())
614           Переходит к следующей итерации — continue;
618         Если (TSharedPtr<FStructOnScope> ScopedTrait = ModelNode->GetTraitInstance(TraitPin->GetFName()))
620           Если (const FRigVMTrait* RigVMTrait = (FRigVMTrait*)ScopedTrait->GetStructMemory())
622             Если (TWeakObjectPtr<UScriptStruct> TraitStruct = RigVMTrait->GetTraitSharedDataStruct(); TraitStruct.IsValid())
624               Если (const FTrait* Trait = TraitRegistry.Find(TraitStruct.Get()))
626                 Объявляет — TConstArrayView<FTraitInterfaceUID> TraitImplementedInterfaces = Trait->GetTraitInterfaces();
627                 Объявляет — TConstArrayView<FTraitInterfaceUID> TraitRequiredInterfaces = Trait->GetTraitRequiredInterfaces();
629                 Объявляет — TSharedPtr<FTraitDataEditorDef>& TraitData = TraitsData.Add_GetRef(MakeShared<FTraitDataEditorDef>(*RigVMTrait->GetName() , TraitStruct->GetDisplayNameText() , Trait->GetTraitUID() , Trait->GetTraitMode() , TArray<FTraitInterfaceUID>(TraitImplementedInterfaces) , TArray<FTraitInterfaceUID>(TraitRequiredInterfaces) , Trait->MultipleInstanceSupport()));
637                 Перебор — for (const FTraitInterfaceUID& TraitInterface : TraitImplementedInterfaces)
639                   Если (!FTraitEditorUtils::IsInternal(TraitInterface))
641                     Объявляет — int32 Index = StackUsedInterfaces.Find(TraitInterface);
642                     Если (Index != INDEX_NONE)
644                       Операция — StackUsedInterfacesNumHits[Index]++
646                     Иначе
648                       Записывает в Index значение StackUsedInterfaces.Add(TraitInterface)
649                       Вызывает StackUsedInterfacesNumHits.Add(1)
654                 Перебор — for (const FTraitInterfaceUID& TraitInterface : TraitRequiredInterfaces)
656                   Если (!FTraitEditorUtils::IsInternal(TraitInterface))
658                     Объявляет — int32 Index = StackUsedInterfaces.Find(TraitInterface);
659                     Если (Index != INDEX_NONE)
661                       Операция — StackUsedInterfacesNumHits[Index]++
663                     Иначе
665                       Записывает в Index значение StackUsedInterfaces.Add(TraitInterface)
666                       Вызывает StackUsedInterfacesNumHits.Add(1)
676       Объявляет — const int32 NumUsedInterfaces = StackUsedInterfaces.Num();
677       Если (NumUsedInterfaces > 0)
680         Перебор — for (TSharedPtr<FTraitDataEditorDef>& TraitData : TraitsData)
682           Вызывает FTraitEditorUtils::GenerateStackInterfacesUsedIndexes(TraitData, InTraitEditorSharedData)
686       Перебор — for (const TSharedPtr<FTraitDataEditorDef>& TraitData : TraitsData)
688         Если (TraitData->TraitMode == ETraitMode::Base)
690           Операция — NumBaseTraits++
695     Если (NumBaseTraits == 0)
697       Вызывает TraitsData.Insert(MakeShared<FTraitDataEditorDef>(NAME_None, LOCTEXT("BaseTraitUnset", "<Base Trait Unset>"), FTraitUID(), ETraitMode::Base, TArray<FTraitInterfaceUID>(), TArray<FTraitInterfaceUID>(), false), 0)
701 Иначе
703   Вызывает TraitsData.Reset()
```

<a id="sym-345483"></a>

## UE::UAF::Editor::STraitEditorView::STraitEditorView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 41 · prototype

```
UE::UAF::Editor::STraitEditorView::STraitEditorView()
```

[Разбор связанной реализации](symbols-0346.md#sym-345458)

<a id="sym-345484"></a>

## UE::UAF::Editor::STraitEditorView::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 43 · function

```
UE::UAF::Editor::STraitEditorView::SLATE_BEGIN_ARGS(STraitEditorView)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-345485"></a>

## UE::UAF::Editor::STraitEditorView::SLATE_END_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 45 · prototype

```
UE::UAF::Editor::STraitEditorView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-345486"></a>

## UE::UAF::Editor::STraitEditorView::SetTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 49 · prototype

```
void UE::UAF::Editor::STraitEditorView::SetTraitData(const FTraitStackData & InTraitStackData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345460)

<a id="sym-345487"></a>

## UE::UAF::Editor::STraitEditorView::OnTraitClicked

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 52 · prototype

```
FReply UE::UAF::Editor::STraitEditorView::OnTraitClicked(const FTraitUID InTraitClicked)
```

[Разбор связанной реализации](symbols-0346.md#sym-345461)

<a id="sym-345488"></a>

## UE::UAF::Editor::STraitEditorView::OnTraitDeleteRequest

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 53 · prototype

```
FReply UE::UAF::Editor::STraitEditorView::OnTraitDeleteRequest(const FTraitUID InTraitUIDToDelete)
```

[Разбор связанной реализации](symbols-0346.md#sym-345463)

<a id="sym-345489"></a>

## UE::UAF::Editor::STraitEditorView::OnStackTraitDragAccepted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 54 · prototype

```
FReply UE::UAF::Editor::STraitEditorView::OnStackTraitDragAccepted(const FTraitUID DraggedTraitUID,const FTraitUID TargetTraitUID,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-0346.md#sym-345464)

<a id="sym-345490"></a>

## UE::UAF::Editor::STraitEditorView::ExecuteTraitDrag

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 55 · prototype

```
void UE::UAF::Editor::STraitEditorView::ExecuteTraitDrag(const FTraitUID DraggedTraitUID,const FTraitUID TargetTraitUID,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-0346.md#sym-345466)

<a id="sym-345491"></a>

## UE::UAF::Editor::STraitEditorView::OnStatckTraitSelectionChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 56 · prototype

```
void UE::UAF::Editor::STraitEditorView::OnStatckTraitSelectionChanged(const FTraitUID InTraitSelected)
```

[Разбор связанной реализации](symbols-0346.md#sym-345467)

<a id="sym-345492"></a>

## UE::UAF::Editor::STraitEditorView::OnGetSelectedTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 57 · prototype

```
TWeakPtr<FTraitDataEditorDef> UE::UAF::Editor::STraitEditorView::OnGetSelectedTraitData() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345462)

<a id="sym-345493"></a>

## UE::UAF::Editor::STraitEditorView::Refresh

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 59 · prototype

```
void UE::UAF::Editor::STraitEditorView::Refresh()
```

[Разбор связанной реализации](symbols-0346.md#sym-345468)

<a id="sym-345494"></a>

## UE::UAF::Editor::STraitEditorView::RefreshWidgets

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 60 · prototype

```
void UE::UAF::Editor::STraitEditorView::RefreshWidgets()
```

[Разбор связанной реализации](symbols-0346.md#sym-345469)

<a id="sym-345495"></a>

## UE::UAF::Editor::STraitEditorView::RefreshTraitStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 61 · prototype

```
void UE::UAF::Editor::STraitEditorView::RefreshTraitStack()
```

[Разбор связанной реализации](symbols-0346.md#sym-345470)

<a id="sym-345496"></a>

## UE::UAF::Editor::STraitEditorView::OnRequestRefresh

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 63 · prototype

```
void UE::UAF::Editor::STraitEditorView::OnRequestRefresh()
```

[Разбор связанной реализации](symbols-0346.md#sym-345471)

<a id="sym-345497"></a>

## UE::UAF::Editor::STraitEditorView::RefreshTraitStackTraitsStatus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 64 · prototype

```
void UE::UAF::Editor::STraitEditorView::RefreshTraitStackTraitsStatus()
```

[Разбор связанной реализации](symbols-0346.md#sym-345472)

<a id="sym-345498"></a>

## UE::UAF::Editor::STraitEditorView::UpdateTraitStatusInStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 65 · prototype

```
void UE::UAF::Editor::STraitEditorView::UpdateTraitStatusInStack(const TArray<TSharedPtr<FTraitDataEditorDef>> & CurrentTraitsData,int32 TraitIndex,TSharedPtr<FTraitDataEditorDef> & TraitData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345473)

<a id="sym-345499"></a>

## UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::STraitEditorView::GetOptionsMenuWidget()
```

[Разбор связанной реализации](symbols-0346.md#sym-345474)

<a id="sym-345500"></a>

## UE::UAF::Editor::STraitEditorView::GetTraitPinIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 69 · prototype

```
int32 UE::UAF::Editor::STraitEditorView::GetTraitPinIndex(UAnimNextEdGraphNode * InEdGraphNode,const TSharedPtr<FTraitDataEditorDef> & InTraitData,int32 TraitIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0346.md#sym-345481)

<a id="sym-345501"></a>

## UE::UAF::Editor::STraitEditorView::GenerateTraitStackData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitEditorView.h, строка 71 · prototype

```
void UE::UAF::Editor::STraitEditorView::GenerateTraitStackData(const TWeakObjectPtr<UAnimNextEdGraphNode> & EdGraphNodeWeak,TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345482)

<a id="sym-345502"></a>

## UE::UAF::STraitHandlePin::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitHandlePin.cpp, строка 15 · function

```
void UE::UAF::STraitHandlePin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 15–23

```
17 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
19 Записывает в CachedImg_Pin_ConnectedHovered значение FAppStyle::GetBrush(TEXT("Graph.PosePin.ConnectedHovered"))
20 Записывает в CachedImg_Pin_Connected значение FAppStyle::GetBrush(TEXT("Graph.PosePin.Connected"))
21 Записывает в CachedImg_Pin_DisconnectedHovered значение FAppStyle::GetBrush(TEXT("Graph.PosePin.DisconnectedHovered"))
22 Записывает в CachedImg_Pin_Disconnected значение FAppStyle::GetBrush(TEXT("Graph.PosePin.Disconnected"))
```

<a id="sym-345503"></a>

## UE::UAF::STraitHandlePin::GetPinIcon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitHandlePin.cpp, строка 25 · function

```
const FSlateBrush * UE::UAF::STraitHandlePin::GetPinIcon() const
```

AST · строки 25–35

```
27 Если (IsConnected())
29   Возвращает IsHovered() ? CachedImg_Pin_ConnectedHovered : CachedImg_Pin_Connected
31 Иначе
33   Возвращает IsHovered() ? CachedImg_Pin_DisconnectedHovered : CachedImg_Pin_Disconnected
```

<a id="sym-345504"></a>

## UE::UAF::STraitHandlePin::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitHandlePin.h, строка 25 · function

```
UE::UAF::STraitHandlePin::SLATE_BEGIN_ARGS(STraitHandlePin)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-345505"></a>

## UE::UAF::STraitHandlePin::SLATE_END_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitHandlePin.h, строка 26 · prototype

```
UE::UAF::STraitHandlePin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-345506"></a>

## UE::UAF::STraitHandlePin::GetPinIcon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitHandlePin.h, строка 32 · prototype

```
const FSlateBrush * UE::UAF::STraitHandlePin::GetPinIcon() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345503)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-345507"></a>

## UE::UAF::Editor::FTraitListEntry::FTraitListEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 40 · prototype

```
UE::UAF::Editor::FTraitListEntry::FTraitListEntry()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345508"></a>

## UE::UAF::Editor::FTraitListEntry::~FTraitListEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 41 · prototype

```
UE::UAF::Editor::FTraitListEntry::~FTraitListEntry()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345509"></a>

## UE::UAF::Editor::FTraitListEntry::IsCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 43 · function

```
bool UE::UAF::Editor::FTraitListEntry::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-345510"></a>

## UE::UAF::Editor::FTraitListEntry::IsTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 48 · function

```
bool UE::UAF::Editor::FTraitListEntry::IsTrait() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-345511"></a>

## UE::UAF::Editor::FTraitListEntry::GetDepthLevel

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 53 · function

```
uint8 UE::UAF::Editor::FTraitListEntry::GetDepthLevel() const
```

AST · строки 53–56

```
55 Возвращает DepthLevel
```

<a id="sym-345512"></a>

## UE::UAF::Editor::FTraitListEntry::IsRoot

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 58 · function

```
bool UE::UAF::Editor::FTraitListEntry::IsRoot() const
```

Результат определяет оператор == для левого операнда DepthLevel и правого операнда 0.

AST · строки 58–61

```
60 Возвращает DepthLevel == 0
```

<a id="sym-345513"></a>

## UE::UAF::Editor::FTraitListEntry::HasChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 63 · function

```
bool UE::UAF::Editor::FTraitListEntry::HasChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–66

```
65 Возвращает false
```

<a id="sym-345514"></a>

## UE::UAF::Editor::FTraitListEntry::GenerateChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 68 · function

```
void UE::UAF::Editor::FTraitListEntry::GenerateChildren(const FString & InFilterText,uint8 CurrentDepth=0)
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-345515"></a>

## UE::UAF::Editor::FTraitListEntry::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 72 · function

```
void UE::UAF::Editor::FTraitListEntry::GetChildren(TArray<TSharedRef<FTraitListEntry>> & OutChildren) const
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-345516"></a>

## UE::UAF::Editor::FTraitListEntry::GetChildrenRecursive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 76 · function

```
void UE::UAF::Editor::FTraitListEntry::GetChildrenRecursive(TArray<TSharedRef<FTraitListEntry>> & OutChildren)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-345517"></a>

## UE::UAF::Editor::FTraitListEntry::GetCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 80 · function

```
const FName & UE::UAF::Editor::FTraitListEntry::GetCategory() const
```

Границы Ctags · строки 80–84

```
82 Объявляет — static const FName None = NAME_None;
83 Возвращает None
```

<a id="sym-345518"></a>

## UE::UAF::Editor::FTraitListEntry::GetCategoryText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 86 · function

```
const FText & UE::UAF::Editor::FTraitListEntry::GetCategoryText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает FText::GetEmpty()
```

<a id="sym-345519"></a>

## UE::UAF::Editor::FTraitListEntry::GetTraitNameText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 91 · function

```
const FText & UE::UAF::Editor::FTraitListEntry::GetTraitNameText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–94

```
93 Возвращает FText::GetEmpty()
```

<a id="sym-345520"></a>

## UE::UAF::Editor::FTraitListEntry::GetTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 96 · function

```
const TSharedPtr<FTraitDataEditorDef> & UE::UAF::Editor::FTraitListEntry::GetTraitData() const
```

Границы Ctags · строки 96–100

```
98 Объявляет — static TSharedPtr<FTraitDataEditorDef> Empty;
99 Возвращает Empty
```

<a id="sym-345521"></a>

## UE::UAF::Editor::FTraitListEntry::GetTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 102 · function

```
FTraitUID UE::UAF::Editor::FTraitListEntry::GetTraitUID() const
```

Возвращает результат FTraitUID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FTraitUID()
```

<a id="sym-345522"></a>

## UE::UAF::Editor::FTraitListEntry::GetTraitMode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 107 · function

```
ETraitMode UE::UAF::Editor::FTraitListEntry::GetTraitMode() const
```

AST · строки 107–110

```
109 Возвращает ETraitMode::Invalid
```

<a id="sym-345523"></a>

## UE::UAF::Editor::FTraitEntry::FTraitEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 117 · prototype

```
UE::UAF::Editor::FTraitEntry::FTraitEntry()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345524"></a>

## UE::UAF::Editor::FTraitEntry::FTraitEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 119 · function

```
UE::UAF::Editor::FTraitEntry::FTraitEntry(const TSharedPtr<FTraitDataEditorDef> & InTraitDataEditorDef)
```

AST · строки 119–121

```
120 Инициализирует — : TraitDataEditorDef(InTraitDataEditorDef)
121 Пустое тело функции.
```

<a id="sym-345525"></a>

## UE::UAF::Editor::FTraitEntry::IsTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 123 · function

```
bool UE::UAF::Editor::FTraitEntry::IsTrait() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–126

```
125 Возвращает true
```

<a id="sym-345526"></a>

## UE::UAF::Editor::FTraitEntry::GetTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 128 · function

```
FTraitUID UE::UAF::Editor::FTraitEntry::GetTraitUID() const
```

AST · строки 128–131

```
130 Возвращает TraitDataEditorDef->TraitUID
```

<a id="sym-345527"></a>

## UE::UAF::Editor::FTraitEntry::GetTraitMode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 133 · function

```
ETraitMode UE::UAF::Editor::FTraitEntry::GetTraitMode() const
```

AST · строки 133–136

```
135 Возвращает TraitDataEditorDef->TraitMode
```

<a id="sym-345528"></a>

## UE::UAF::Editor::FTraitEntry::GetTraitNameText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 138 · function

```
const FText & UE::UAF::Editor::FTraitEntry::GetTraitNameText() const
```

Границы Ctags · строки 138–141

```
140 Возвращает TraitDataEditorDef->TraitDisplayName
```

<a id="sym-345529"></a>

## UE::UAF::Editor::FTraitEntry::GetTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 143 · function

```
const TSharedPtr<FTraitDataEditorDef> & UE::UAF::Editor::FTraitEntry::GetTraitData() const
```

Границы Ctags · строки 143–146

```
145 Возвращает TraitDataEditorDef
```

<a id="sym-345530"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::FTraitListCategoryEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 153 · prototype

```
UE::UAF::Editor::FTraitListCategoryEntry::FTraitListCategoryEntry()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345531"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::FTraitListCategoryEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 155 · function

```
UE::UAF::Editor::FTraitListCategoryEntry::FTraitListCategoryEntry(const FTraitCategoryData & InTraitCategoryData)
```

AST · строки 155–160

```
156 Инициализирует — : Category(InTraitCategoryData.Category) , CategoryText(InTraitCategoryData.CategoryText) , TraitList(InTraitCategoryData.TraitList)
159 Пустое тело функции.
```

<a id="sym-345532"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::FTraitListCategoryEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 162 · function

```
UE::UAF::Editor::FTraitListCategoryEntry::FTraitListCategoryEntry(FName InCategory,FText InCategoryText)
```

AST · строки 162–166

```
163 Инициализирует — : Category(InCategory) , CategoryText(InCategoryText)
165 Пустое тело функции.
```

<a id="sym-345533"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::IsCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 168 · function

```
bool UE::UAF::Editor::FTraitListCategoryEntry::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–171

```
170 Возвращает true
```

<a id="sym-345534"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::GetCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 173 · function

```
const FName & UE::UAF::Editor::FTraitListCategoryEntry::GetCategory() const
```

Границы Ctags · строки 173–176

```
175 Возвращает Category
```

<a id="sym-345535"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::GetCategoryText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 178 · function

```
const FText & UE::UAF::Editor::FTraitListCategoryEntry::GetCategoryText() const
```

Границы Ctags · строки 178–181

```
180 Возвращает CategoryText
```

<a id="sym-345536"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::HasChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 183 · function

```
bool UE::UAF::Editor::FTraitListCategoryEntry::HasChildren() const
```

AST · строки 183–186

```
185 Возвращает Children.Num() > 0
```

<a id="sym-345537"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 188 · function

```
void UE::UAF::Editor::FTraitListCategoryEntry::GetChildren(TArray<TSharedRef<FTraitListEntry>> & OutChildren) const
```

Выполняет присваивание OutChildren из Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в OutChildren значение Children
```

<a id="sym-345538"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::GetChildrenRecursive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 193 · function

```
void UE::UAF::Editor::FTraitListCategoryEntry::GetChildrenRecursive(TArray<TSharedRef<FTraitListEntry>> & OutChildren)
```

AST · строки 193–200

```
195 Перебор — for (TSharedRef<FTraitListEntry>& Entry : Children)
197   Вызывает OutChildren.Add(Entry)
198   Вызывает Entry->GetChildrenRecursive(OutChildren)
```

<a id="sym-345539"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::GenerateChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 202 · function

```
void UE::UAF::Editor::FTraitListCategoryEntry::GenerateChildren(const FString & InFilterText,uint8 CurrentDepth=0)
```

AST · строки 202–231

```
204 Записывает в DepthLevel значение CurrentDepth
206 Объявляет — const int32 NumChildren = Children.Num();
207 Цикл — for (int32 i = NumChildren - 1; i >= 0; --i)
209   Объявляет — TSharedRef<FTraitListEntry>& Entry = Children[i];
210   Если (Entry->IsCategory())
212     Вызывает Entry->GenerateChildren(InFilterText, DepthLevel + 1)
214   Иначе
216     Вызывает Children.RemoveAt(i)
220 Если (TraitList.Num() > 0)
222   Перебор — for (const TSharedPtr<FTraitDataEditorDef>& TraitDataDef : TraitList)
224     Если (InFilterText.IsEmpty() || TraitDataDef->TraitDisplayName.ToString().Contains(InFilterText))
227       Вызывает Children.Add(MakeShared<FTraitEntry>(TraitDataDef))
```

<a id="sym-345540"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::AddEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 233 · function

```
void UE::UAF::Editor::FTraitListCategoryEntry::AddEntry(const FName & InCategory,const FText & InCategoryText,const TSharedPtr<FTraitDataEditorDef> & InTraitDataDef)
```

AST · строки 233–237

```
235 Объявляет — TSharedRef<FTraitListCategoryEntry> CategoryEntry = FindOrCreateSubCategory(InCategory, InCategoryText);
236 Вызывает CategoryEntry->Children.Add(MakeShared<FTraitEntry>(InTraitDataDef))
```

<a id="sym-345541"></a>

## UE::UAF::Editor::FTraitListCategoryEntry::FindOrCreateSubCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 239 · function

```
TSharedRef<FTraitListCategoryEntry> UE::UAF::Editor::FTraitListCategoryEntry::FindOrCreateSubCategory(const FName & InCategory,const FText & InCategoryText)
```

AST · строки 239–254

```
241 Перебор — for (TSharedRef<FTraitListEntry>& Entry : Children)
243   Если (Entry->GetCategory() == InCategory)
245     Возвращает StaticCastSharedRef<FTraitListCategoryEntry>(Entry)
249 Объявляет — TSharedRef<FTraitListCategoryEntry> Entry = StaticCastSharedRef<FTraitListCategoryEntry>(Children.Add_GetRef(MakeShared<FTraitListCategoryEntry>()));
250 Записывает в Entry->Category значение InCategory
251 Записывает в Entry->CategoryText значение InCategoryText
253 Возвращает Entry
```

<a id="sym-345542"></a>

## UE::UAF::Editor::STraitListView::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 265 · function

```
void UE::UAF::Editor::STraitListView::Construct(const FArguments & InArgs,TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedData)
```

AST · строки 265–332

```
267 Вызывает check(InTraitEditorSharedData.IsValid())
268 Записывает в TraitEditorSharedData значение InTraitEditorSharedData.ToSharedRef()
272 Записывает в OnTraitClicked значение InArgs._OnTraitClicked
273 Записывает в OnGetSelectedTraitData значение InArgs._OnGetSelectedTraitData
275 Вызывает SAssignNew(TraitListFilterBox, SSearchBox) .OnTextChanged(this, &STraitListView::OnFilterTextChanged)
278 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) [ TraitListFilterBox.ToSharedRef() ] ] + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.f, 4.f, 0.f, 0.f) [ SAssignNew(EntriesList, STreeView<TSharedRef<FTraitListEntry>>) .TreeItemsSource(&FilteredEntries) .OnGenerateRow(this, &STraitListView::HandleGenerateRow) .OnGetChildren(this, &STraitListView::HandleGetChildren) .OnItemScrolledIntoView(this, &STraitListView::HandleItemScrolledIntoView) .OnSelectionChanged(this, &STraitListView::HandleSelectionChanged) .OnExpansionChanged_Lambda([this](TSharedRef<FTraitListEntry> Entry, bool bExpanded) { if (FilterText.IsEmpty()) { StoreExpansionState(); } }) .HeaderRow( SNew(SHeaderRow) +SHeaderRow::Column(Column_Trait) .DefaultLabel(LOCTEXT("TraitListColumnHeader", "Traits")) .HAlignHeader(HAlign_Center) .ToolTipText(LOCTEXT("TraitListColumnHeaderTooltip", "The list of available Traits")) .FillWidth(10.0f) ) ] ] ] ]
331 Записывает в FilterText значение FText()
```

<a id="sym-345543"></a>

## UE::UAF::Editor::STraitListView::Construct::__anond130be330202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 312 · function

```
UE::UAF::Editor::STraitListView::Construct::__anond130be330202(TSharedRef<FTraitListEntry> Entry, bool bExpanded)
```

Лямбда AST · строки 312–317

```
311 Захват лямбды — [this]
313 Если (FilterText.IsEmpty())
315   Вызывает StoreExpansionState()
```

<a id="sym-345544"></a>

## UE::UAF::Editor::STraitListView::RefreshList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 334 · function

```
void UE::UAF::Editor::STraitListView::RefreshList()
```

AST · строки 334–348

```
336 Вызывает GenerateTraitList()
338 Вызывает StoreExpansionState()
340 Вызывает RefreshEntries()
342 Объявляет — TArray<TSharedRef<FTraitListEntry>> AllEntries;
343 Вызывает GetAllEntries(AllEntries)
344 Вызывает ExpandAllCategories(AllEntries)
346 Записывает в FilterText значение FText()
347 Вызывает RefreshFilter()
```

<a id="sym-345545"></a>

## UE::UAF::Editor::STraitListView::OnKeyDown

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 350 · function

```
FReply UE::UAF::Editor::STraitListView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 350–357

```
352 Если (UICommandList.IsValid() && UICommandList->ProcessCommandBindings(InKeyEvent))
354   Возвращает FReply::Handled()
356 Возвращает FReply::Unhandled()
```

<a id="sym-345546"></a>

## UE::UAF::Editor::STraitListView::OnFilterTextChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 359 · function

```
void UE::UAF::Editor::STraitListView::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 359–363

```
361 Записывает в FilterText значение InFilterText
362 Вызывает RefreshFilter()
```

<a id="sym-345547"></a>

## UE::UAF::Editor::STraitListView::HasValidEditorData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 365 · function

```
bool UE::UAF::Editor::STraitListView::HasValidEditorData() const
```

AST · строки 365–368

```
367 Возвращает TraitEditorSharedData.IsValid() && TraitEditorSharedData->EdGraphNodeWeak.IsValid()
```

<a id="sym-345548"></a>

## UE::UAF::Editor::STraitListView::GetSelectedTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 370 · function

```
TSharedPtr<FTraitDataEditorDef> UE::UAF::Editor::STraitListView::GetSelectedTraitData() const
```

AST · строки 370–379

```
372 Объявляет — TSharedPtr<FTraitDataEditorDef> StackSelectedTrait;
373 Если (OnGetSelectedTraitData.IsBound())
375   Записывает в StackSelectedTrait значение OnGetSelectedTraitData.Execute().Pin()
378 Возвращает StackSelectedTrait
```

<a id="sym-345549"></a>

## UE::UAF::Editor::STraitListView::StoreExpansionState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 381 · function

```
void UE::UAF::Editor::STraitListView::StoreExpansionState()
```

AST · строки 381–390

```
383 Если (!bIgnoreExpansion // Do not store state while expanding all items or restoring expansion state && HasValidEditorData() // Do not store state if no data is set (or has been cleared) && EntriesList->GetNumItemsBeingObserved() > 0)
387   Вызывает OldExpansionState.Reset()
388   Вызывает EntriesList->GetExpandedItems(OldExpansionState)
```

<a id="sym-345550"></a>

## UE::UAF::Editor::RestoreExpansionStateT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 393 · function

```
void UE::UAF::Editor::RestoreExpansionStateT(TSharedPtr<STreeView<ItemType>> InTree,const TArray<ItemType> & ItemSource,const TSet<ItemType> & OldExpansionState,ComparisonType ComparisonFunction)
```

AST · строки 393–420

```
395 Вызывает check(InTree.IsValid())
398 Цикл — for (int32 ItemIdx = 0; ItemIdx < ItemSource.Num(); ItemIdx++)
400   Объявляет — ItemType NewItem = ItemSource[ItemIdx];
402   Объявляет — bool bFound = false;
404   Цикл — for (typename TSet<ItemType>::TConstIterator OldExpansionIter(OldExpansionState); OldExpansionIter; ++OldExpansionIter)
406     Объявляет — const ItemType OldItem = *OldExpansionIter;
408     Если (ComparisonFunction(OldItem, NewItem))
411       Вызывает InTree->SetItemExpansion(NewItem, true)
412       Записывает в bFound значение true
415   Если (!bFound)
417     Вызывает InTree->SetItemExpansion(NewItem, false)
```

<a id="sym-345551"></a>

## UE::UAF::Editor::STraitListView::RestoreExpansionState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 422 · function

```
void UE::UAF::Editor::STraitListView::RestoreExpansionState(TArray<TSharedRef<FTraitListEntry>> & AllEntries)
```

AST · строки 422–439

```
424 Если (!OldExpansionState.IsEmpty() && AllEntries.Num() > 0)
426   Объявляет — TGuardValue<bool> GuardThreadId(bIgnoreExpansion, true);
429   Вызывает RestoreExpansionStateT<TSharedRef<FTraitListEntry>>(EntriesList, AllEntries, OldExpansionState, [](TSharedRef<FTraitListEntry> A, TSharedRef<FTraitListEntry> B) -> bool { if (!A->GetCategory().IsNone() && A->GetCategory() == B->GetCategory()) { return true; } return false; })
```

<a id="sym-345552"></a>

## UE::UAF::Editor::STraitListView::RestoreExpansionState::__anond130be330302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 430 · function

```
bool UE::UAF::Editor::STraitListView::RestoreExpansionState::__anond130be330302(TSharedRef<FTraitListEntry> A, TSharedRef<FTraitListEntry> B)
```

Лямбда AST · строки 430–437

```
429 Захват лямбды — []
431 Если (!A->GetCategory().IsNone() && A->GetCategory() == B->GetCategory())
433   Возвращает true
436 Возвращает false
```

<a id="sym-345553"></a>

## UE::UAF::Editor::STraitListView::GetAllEntries

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 441 · function

```
void UE::UAF::Editor::STraitListView::GetAllEntries(TArray<TSharedRef<FTraitListEntry>> & AllEntries) const
```

AST · строки 441–448

```
443 Перебор — for (const TSharedRef<FTraitListEntry>& Entry : Categories)
445   Вызывает AllEntries.Add(Entry)
446   Вызывает Entry->GetChildrenRecursive(AllEntries)
```

<a id="sym-345554"></a>

## UE::UAF::Editor::STraitListView::ExpandAllCategories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 450 · function

```
void UE::UAF::Editor::STraitListView::ExpandAllCategories(const TArray<TSharedRef<FTraitListEntry>> & AllEntries)
```

AST · строки 450–461

```
452 Объявляет — TGuardValue<bool> GuardThreadId(bIgnoreExpansion, true);
454 Перебор — for (const TSharedRef<FTraitListEntry>& Entry : AllEntries)
456   Если (Entry->IsCategory())
458     Вызывает EntriesList->SetItemExpansion(Entry, true)
```

<a id="sym-345555"></a>

## UE::UAF::Editor::STraitListView::RefreshEntries

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 463 · function

```
void UE::UAF::Editor::STraitListView::RefreshEntries()
```

AST · строки 463–472

```
465 Вызывает Categories.Reset(2)
467 Если (HasValidEditorData())
469   Вызывает CreateTraitCategories(BaseCategoryName, BaseCategoryText, BaseTraitCategories)
470   Вызывает CreateTraitCategories(AdditiveCategoryName, AdditiveCategoryText, AdditiveTraitCategories)
```

<a id="sym-345556"></a>

## UE::UAF::Editor::STraitListView::CreateTraitCategories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 474 · function

```
void UE::UAF::Editor::STraitListView::CreateTraitCategories(const FName & InCategoryName,const FText & InCategoryText,TMap<FName,FTraitCategoryData> & InCategoriesMap)
```

AST · строки 474–495

```
476 Объявляет — TSharedRef<FTraitListCategoryEntry> Category = StaticCastSharedRef<FTraitListCategoryEntry>(Categories.Add_GetRef(MakeShared<FTraitListCategoryEntry>(InCategoryName, InCategoryText)));
478 Объявляет — const int32 NumBaseTraitCategories = InCategoriesMap.Num();
479 Перебор — for (const TPair<FName, FTraitCategoryData>& CategoryPair : InCategoriesMap)
481   Объявляет — const FName& CategoryName = CategoryPair.Key;
482   Объявляет — const FTraitCategoryData& TraitCategoryData = CategoryPair.Value;
483   Вызывает check(CategoryName == TraitCategoryData.Category)
485   Если (CategoryName == NAME_DefaultCategory && NumBaseTraitCategories == 1)
487     Записывает в Category->TraitList значение TraitCategoryData.TraitList
489   Иначе
491     Объявляет — TSharedRef<FTraitListCategoryEntry> CategoryEntry = Category->FindOrCreateSubCategory(CategoryName, TraitCategoryData.CategoryText);
492     Записывает в CategoryEntry->TraitList значение TraitCategoryData.TraitList
```

<a id="sym-345557"></a>

## UE::UAF::Editor::STraitListView::RefreshFilter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 497 · function

```
void UE::UAF::Editor::STraitListView::RefreshFilter()
```

AST · строки 497–517

```
499 Записывает в FilteredEntries значение Categories
501 Объявляет — const FString FilterTextAsString = FilterText.ToString();
502 Перебор — for (TSharedRef<FTraitListEntry>& Category : Categories)
504   Вызывает Category->GenerateChildren(FilterTextAsString)
507 Объявляет — TArray<TSharedRef<FTraitListEntry>> AllEntries;
508 Вызывает GetAllEntries(AllEntries)
509 Вызывает ExpandAllCategories(AllEntries)
511 Если (FilterText.IsEmpty())
513   Вызывает RestoreExpansionState(AllEntries)
516 Вызывает EntriesList->RequestListRefresh()
```

<a id="sym-345558"></a>

## UE::UAF::Editor::IsTraitAvailable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 519 · function

```
bool UE::UAF::Editor::IsTraitAvailable(const TWeakPtr<TArray<TSharedPtr<FTraitDataEditorDef>>> CurrentTraitsDataWeak,const FTraitUID TraitUID,const ETraitMode TraitMode,const TSharedPtr<FTraitDataEditorDef> & InStackSelectedTrait)
```

AST · строки 519–566

```
522 Если (TSharedPtr<TArray<TSharedPtr<FTraitDataEditorDef>>> CurrentTraitsDataShared = CurrentTraitsDataWeak.Pin())
525   Если (CurrentTraitsDataShared->IsEmpty())
527     Возвращает TraitMode == ETraitMode::Base
531   Если (InStackSelectedTrait.IsValid())
533     Если (InStackSelectedTrait->TraitMode != TraitMode)
535       Возвращает false
540   Если (TraitMode == ETraitMode::Base)
543     Если (CurrentTraitsDataShared->Top()->TraitUID != FTraitUID() && !InStackSelectedTrait.IsValid())
545       Перебор — for (const TSharedPtr<FTraitDataEditorDef>& Trait : *CurrentTraitsDataShared.Get())
547         Если (Trait->TraitMode == ETraitMode::Base && Trait->TraitUID != FTraitUID())
549           Возвращает false
556   Перебор — for (const TSharedPtr<FTraitDataEditorDef>& Trait : *CurrentTraitsDataShared.Get())
558     Если (Trait->TraitUID == TraitUID && !Trait->bMultipleInstanceSupport)
560       Возвращает false
563   Возвращает true
565 Возвращает false
```

<a id="sym-345559"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 568 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::STraitListView::HandleGenerateRow(TSharedRef<FTraitListEntry> InEntry,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 568–782

```
570 Если (InEntry->IsCategory())
572   Возвращает SNew(SCategoryHeaderTableRow< TSharedPtr<FTraitListEntry> >, InOwnerTable) .Padding(InEntry->IsRoot() ? FMargin(2.0f, 2.0f, 2.0f, 2.0f) : FMargin(InEntry->GetDepthLevel() * 10.0f, 2.0f, 2.0f, 2.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0) .Padding(FMargin(2, 2)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(InEntry->GetCategoryText()) .HighlightText_Lambda([this]() { return FilterText; }) ] ] ]
593 Иначе
595   Объявляет — TWeakPtr<FTraitListEntry> EntryWeak = InEntry.ToWeakPtr();
596   Объявляет — const TSharedPtr<FTraitEditorSharedData>& TraitEditorSharedDataLocal = TraitEditorSharedData;
597   Объявляет — const TSharedPtr<FTraitDataEditorDef>& TraitDataShared = InEntry->GetTraitData();
598   Объявляет — const FTraitUID TraitUID = InEntry->GetTraitUID();
599   Объявляет — const ETraitMode TraitMode = InEntry->GetTraitMode();
601   Возвращает SNew(STableRow<TSharedRef<FTraitListEntry>>, InOwnerTable) .Padding(FMargin(0.f, 2.f)) .ShowSelection(false) .IsEnabled_Lambda([this, TraitUID, TraitMode]()->bool { return IsTraitAvailable(TraitEditorSharedData->CurrentTraitsDataShared, TraitUID, TraitMode, GetSelectedTraitData()); }) .OnDragDetected_Lambda([TraitDataShared](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { if (TraitDataShared.IsValid()) { TSharedRef<FTraitListDragDropOp> DragDropOp = FTraitListDragDropOp::New(TraitDataShared.ToWeakPtr()); return FReply::Handled().BeginDragDrop(DragDropOp); } } return FReply::Unhandled(); }) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTraitListEntry> TargetItem) { const TOptional<EItemDropZone> InvalidDropZone; return InvalidDropZone; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f)) .FillWidth(1.0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(FMargin(0.f, 0.f)) .ButtonColorAndOpacity_Lambda([this, EntryWeak]() { if (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin()) { return FTraitEditorUtils::GetTraitBackroundDisplayColor(Entry->GetTraitMode(), /*bIsSelected*/ false, /*bIsHovered*/ false); } return FSlateColor(FColor::Red); }) .ClickMethod(EButtonClickMethod::PreciseClick) .OnClicked_Lambda([this, TraitUID]()->FReply { if (OnTraitClicked.IsBound()) { return OnTraitClicked.Execute(TraitUID); } return FReply::Unhandled(); }) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.White")) .BorderBackgroundColor_Lambda([EntryWeak, this]() { if (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin()) { return FTraitEditorUtils::GetTraitBackroundDisplayColor(Entry->GetTraitMode(), /*bIsSelected*/ false, /*bIsHovered*/ false); } return FSlateColor(FColor::Red); }) [ SNew(SVerticalBox) // --- Trait Required Interfaces --- + SVerticalBox::Slot() .MinHeight(TraitEditorSharedDataLocal->bShowTraitInterfaces ? 23.0f : 0.0f) .AutoHeight() [ FTraitEditorUtils::GetInterfaceListWidget(FTraitEditorUtils::EInterfaceDisplayType::ListRequired, TraitDataShared, TraitEditorSharedDataLocal) ] // --- Trait Main Button --- + SVerticalBox::Slot() [ SNew(SBox) .MinDesiredHeight(25.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Info.Small")) .ToolTipText_Lambda([EntryWeak, this]()->FText { if (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin()) { if (const TSharedPtr<FTraitDataEditorDef>& TraitData = Entry->GetTraitData()) { // TODO zzz : Create a better looking Tooltip that is not just text based TStringBuilder<1024> TraitInfoString; TraitInfoString.Append(TraitData->TraitDisplayName.ToString()) .Append(TEXT("\n\n")); if (TraitData->ImplementedInterfaces.Num() > 0) { TraitInfoString.Append(LOCTEXT("TraitInfoImplementedInterfaces", "Implements :").ToString()) .AppendChar(TEXT('\n')); for (const auto& ImplementedInterfaceUID : TraitData->ImplementedInterfaces) { if (const ITraitInterface* ImplementedInterface = FTraitInterfaceRegistry::Get().Find(ImplementedInterfaceUID)) { TraitInfoString.Append(TEXT("- ")) .Append(ImplementedInterface->GetDisplayName().ToString()) .AppendChar(TEXT('\n')); } } } if (TraitData->RequiredInterfaces.Num() > 0) { TraitInfoString.AppendChar(TEXT('\n')); TraitInfoString.Append(LOCTEXT("TraitInfoRequiredInterfaces", "Requires :").ToString()) .AppendChar(TEXT('\n')); for (const auto& RequiredInterfaceUID : TraitData->RequiredInterfaces) { if (const ITraitInterface* RequiredInterface = FTraitInterfaceRegistry::Get().Find(RequiredInterfaceUID)) { TraitInfoString.Append(TEXT("- ")) .Append(RequiredInterface->GetDisplayName().ToString()) .AppendChar(TEXT('\n')); } } } return FText::FromString(TraitInfoString.ToString()); } } return FText(); }) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Text(InEntry->GetTraitNameText()) .HighlightText_Lambda([this]() { return FilterText; }) .Justification(ETextJustify::Center) .ColorAndOpacity_Lambda([EntryWeak]() { if (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin()) { return FTraitEditorUtils::GetTraitTextDisplayColor(Entry->GetTraitMode()); } return FSlateColor(FColor::Red); }) ] ] ] // --- Trait Implemented Interfaces --- + SVerticalBox::Slot() .MinHeight(TraitEditorSharedDataLocal->bShowTraitInterfaces ? 23.0f : 0.0f) .AutoHeight() [ FTraitEditorUtils::GetInterfaceListWidget(FTraitEditorUtils::EInterfaceDisplayType::ListImplemented, TraitDataShared, TraitEditorSharedDataLocal) ] ] ] ] ]
```

<a id="sym-345560"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 588 · function

```
UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330402()
```

Лямбда AST · строки 588–588

```
588 Захват лямбды — [this]
588 Возвращает FilterText
```

<a id="sym-345561"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 606 · function

```
bool UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330502()
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — [this, TraitUID, TraitMode]
607 Возвращает IsTraitAvailable(TraitEditorSharedData->CurrentTraitsDataShared, TraitUID, TraitMode, GetSelectedTraitData())
```

<a id="sym-345562"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 610 · function

```
UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330602(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 610–620

```
609 Захват лямбды — [TraitDataShared]
611 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
613   Если (TraitDataShared.IsValid())
615     Объявляет — TSharedRef<FTraitListDragDropOp> DragDropOp = FTraitListDragDropOp::New(TraitDataShared.ToWeakPtr());
616     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
619 Возвращает FReply::Unhandled()
```

<a id="sym-345563"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 622 · function

```
UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330702(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTraitListEntry> TargetItem)
```

Лямбда AST · строки 622–625

```
621 Захват лямбды — []
623 Объявляет — const TOptional<EItemDropZone> InvalidDropZone;
624 Возвращает InvalidDropZone
```

<a id="sym-345564"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 636 · function

```
UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330802()
```

Лямбда AST · строки 636–642

```
635 Захват лямбды — [this, EntryWeak]
637 Если (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin())
639   Возвращает FTraitEditorUtils::GetTraitBackroundDisplayColor(Entry->GetTraitMode(), /*bIsSelected*/ false, /*bIsHovered*/ false)
641 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345565"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 645 · function

```
FReply UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330902()
```

Лямбда AST · строки 645–652

```
644 Захват лямбды — [this, TraitUID]
646 Если (OnTraitClicked.IsBound())
648   Возвращает OnTraitClicked.Execute(TraitUID)
651 Возвращает FReply::Unhandled()
```

<a id="sym-345566"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 658 · function

```
UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330a02()
```

Лямбда AST · строки 658–664

```
657 Захват лямбды — [EntryWeak, this]
659 Если (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin())
661   Возвращает FTraitEditorUtils::GetTraitBackroundDisplayColor(Entry->GetTraitMode(), /*bIsSelected*/ false, /*bIsHovered*/ false)
663 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345567"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330b02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 696 · function

```
FText UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330b02()
```

Лямбда AST · строки 696–744

```
695 Захват лямбды — [EntryWeak, this]
697 Если (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin())
699   Если (const TSharedPtr<FTraitDataEditorDef>& TraitData = Entry->GetTraitData())
702     Объявляет — TStringBuilder<1024> TraitInfoString;
704     Вызывает TraitInfoString.Append(TraitData->TraitDisplayName.ToString()) .Append(TEXT("\n\n"))
707     Если (TraitData->ImplementedInterfaces.Num() > 0)
709       Вызывает TraitInfoString.Append(LOCTEXT("TraitInfoImplementedInterfaces", "Implements :").ToString()) .AppendChar(TEXT('\n'))
712       Перебор — for (const auto& ImplementedInterfaceUID : TraitData->ImplementedInterfaces)
714         Если (const ITraitInterface* ImplementedInterface = FTraitInterfaceRegistry::Get().Find(ImplementedInterfaceUID))
716           Вызывает TraitInfoString.Append(TEXT("- ")) .Append(ImplementedInterface->GetDisplayName().ToString()) .AppendChar(TEXT('\n'))
723     Если (TraitData->RequiredInterfaces.Num() > 0)
725       Вызывает TraitInfoString.AppendChar(TEXT('\n'))
726       Вызывает TraitInfoString.Append(LOCTEXT("TraitInfoRequiredInterfaces", "Requires :").ToString()) .AppendChar(TEXT('\n'))
729       Перебор — for (const auto& RequiredInterfaceUID : TraitData->RequiredInterfaces)
731         Если (const ITraitInterface* RequiredInterface = FTraitInterfaceRegistry::Get().Find(RequiredInterfaceUID))
733           Вызывает TraitInfoString.Append(TEXT("- ")) .Append(RequiredInterface->GetDisplayName().ToString()) .AppendChar(TEXT('\n'))
740     Возвращает FText::FromString(TraitInfoString.ToString())
743 Возвращает FText()
```

<a id="sym-345568"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330c02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 754 · function

```
UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330c02()
```

Лямбда AST · строки 754–754

```
754 Захват лямбды — [this]
754 Возвращает FilterText
```

<a id="sym-345569"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330d02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 757 · function

```
UE::UAF::Editor::STraitListView::HandleGenerateRow::__anond130be330d02()
```

Лямбда AST · строки 757–764

```
756 Захват лямбды — [EntryWeak]
758 Если (TSharedPtr<FTraitListEntry> Entry = EntryWeak.Pin())
760   Возвращает FTraitEditorUtils::GetTraitTextDisplayColor(Entry->GetTraitMode())
763 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345570"></a>

## UE::UAF::Editor::STraitListView::HandleGetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 784 · function

```
void UE::UAF::Editor::STraitListView::HandleGetChildren(TSharedRef<FTraitListEntry> InEntry,TArray<TSharedRef<FTraitListEntry>> & OutChildren)
```

AST · строки 784–790

```
786 Если (InEntry->IsCategory())
788   Вызывает InEntry->GetChildren(OutChildren)
```

<a id="sym-345571"></a>

## UE::UAF::Editor::STraitListView::HandleItemScrolledIntoView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 792 · function

```
void UE::UAF::Editor::STraitListView::HandleItemScrolledIntoView(TSharedRef<FTraitListEntry> InEntry,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 792–794

```
793 Пустое тело функции.
```

<a id="sym-345572"></a>

## UE::UAF::Editor::STraitListView::HandleSelectionChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 796 · function

```
void UE::UAF::Editor::STraitListView::HandleSelectionChanged(TSharedPtr<FTraitListEntry> InEntry,ESelectInfo::Type InSelectionType)
```

AST · строки 796–798

```
797 Пустое тело функции.
```

<a id="sym-345573"></a>

## UE::UAF::Editor::STraitListView::GenerateTraitList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.cpp, строка 800 · function

```
void UE::UAF::Editor::STraitListView::GenerateTraitList()
```

AST · строки 800–851

```
802 Вызывает BaseTraitCategories.Reset()
803 Вызывает AdditiveTraitCategories.Reset()
805 Если (!HasValidEditorData())
807   Завершает вызов без значения
810 Объявляет — FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
812 Объявляет — const TArray<const FTrait*> Traits = TraitRegistry.GetTraits();
813 Перебор — for (const FTrait* Trait : Traits)
815   Если (Trait->IsHidden() && !TraitEditorSharedData->bAdvancedView)
817     Переходит к следующей итерации — continue;
820   Объявляет — FName Category = NAME_None;
821   Объявляет — FText CategoryText;
823   Если (const FString* CategoryMetaData = Trait->GetTraitSharedDataStruct()->FindMetaData(NAME_Category))
825     Записывает в Category значение **CategoryMetaData
826     Записывает в CategoryText значение FObjectEditorUtils::GetCategoryText(Trait->GetTraitSharedDataStruct())
828   Иначе
830     Записывает в Category значение NAME_DefaultCategory
831     Записывает в CategoryText значение LOCTEXT("DefaultTraitCategory", "Default")
834   Операция — static_assert((uint8)ETraitMode::Num == 2);
835   Объявляет — TMap<FName, FTraitCategoryData>& TraitModeCategories = (Trait->GetTraitMode() == ETraitMode::Base) ? BaseTraitCategories : AdditiveTraitCategories;
836   Объявляет — FTraitCategoryData* TraitCategoryData = TraitModeCategories.Find(Category);
837   Если (TraitCategoryData == nullptr)
839     Записывает в TraitCategoryData значение &TraitModeCategories.Add(Category, FTraitCategoryData(Category, CategoryText))
842   Объявляет — UScriptStruct* TraitSharedDataStruct = Trait->GetTraitSharedDataStruct();
844   Объявляет — const FText TraitDisplayName = (TraitSharedDataStruct != nullptr) ? TraitSharedDataStruct->GetDisplayNameText() : FText::FromString(Trait->GetTraitName());
846   Объявляет — TSharedPtr<FTraitDataEditorDef> TraitData = MakeShared<FTraitDataEditorDef>(*Trait, TraitDisplayName);
847   Вызывает FTraitEditorUtils::GenerateStackInterfacesUsedIndexes(TraitData, TraitEditorSharedData)
849   Вызывает TraitCategoryData->TraitList.Add(TraitData)
```

<a id="sym-345574"></a>

## UE::UAF::Editor::STraitListView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 30 · prototype

```
UE::UAF::Editor::STraitListView::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnTraitClicked,const FTraitUID)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnTraitClicked,const FTraitUID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-345575"></a>

## UE::UAF::Editor::STraitListView::DECLARE_DELEGATE_RetVal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 33 · prototype

```
UE::UAF::Editor::STraitListView::DECLARE_DELEGATE_RetVal(TWeakPtr<FTraitDataEditorDef>,FOnGetSelectedTraitData)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (TWeakPtr<FTraitDataEditorDef>,FOnGetSelectedTraitData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-345576"></a>

## UE::UAF::Editor::STraitListView::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 36 · function

```
UE::UAF::Editor::STraitListView::SLATE_BEGIN_ARGS(STraitListView)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-345577"></a>

## UE::UAF::Editor::STraitListView::SLATE_EVENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 38 · prototype

```
UE::UAF::Editor::STraitListView::SLATE_EVENT(FOnTraitClicked,OnTraitClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-345578"></a>

## UE::UAF::Editor::STraitListView::RefreshList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 46 · prototype

```
void UE::UAF::Editor::STraitListView::RefreshList()
```

[Разбор связанной реализации](symbols-0346.md#sym-345544)

<a id="sym-345579"></a>

## UE::UAF::Editor::STraitListView::OnKeyDown

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 50 · prototype

```
FReply UE::UAF::Editor::STraitListView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0346.md#sym-345545)

Комментарий исходника

```
SWidget interface
```

<a id="sym-345580"></a>

## UE::UAF::Editor::STraitListView::OnFilterTextChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 54 · prototype

```
void UE::UAF::Editor::STraitListView::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0346.md#sym-345546)

<a id="sym-345581"></a>

## UE::UAF::Editor::STraitListView::HasValidEditorData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 78 · prototype

```
bool UE::UAF::Editor::STraitListView::HasValidEditorData() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345547)

Комментарий исходника

```
--- ---
```

<a id="sym-345582"></a>

## UE::UAF::Editor::STraitListView::GetSelectedTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 79 · prototype

```
TSharedPtr<FTraitDataEditorDef> UE::UAF::Editor::STraitListView::GetSelectedTraitData() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345548)

<a id="sym-345583"></a>

## UE::UAF::Editor::STraitListView::StoreExpansionState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 81 · prototype

```
void UE::UAF::Editor::STraitListView::StoreExpansionState()
```

[Разбор связанной реализации](symbols-0346.md#sym-345549)

<a id="sym-345584"></a>

## UE::UAF::Editor::STraitListView::RestoreExpansionState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 82 · prototype

```
void UE::UAF::Editor::STraitListView::RestoreExpansionState(TArray<TSharedRef<FTraitListEntry>> & AllEntries)
```

[Разбор связанной реализации](symbols-0346.md#sym-345551)

<a id="sym-345585"></a>

## UE::UAF::Editor::STraitListView::GetAllEntries

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 83 · prototype

```
void UE::UAF::Editor::STraitListView::GetAllEntries(TArray<TSharedRef<FTraitListEntry>> & AllEntries) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345553)

<a id="sym-345586"></a>

## UE::UAF::Editor::STraitListView::ExpandAllCategories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 84 · prototype

```
void UE::UAF::Editor::STraitListView::ExpandAllCategories(const TArray<TSharedRef<FTraitListEntry>> & AllEntries)
```

[Разбор связанной реализации](symbols-0346.md#sym-345554)

<a id="sym-345587"></a>

## UE::UAF::Editor::STraitListView::RefreshEntries

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 85 · prototype

```
void UE::UAF::Editor::STraitListView::RefreshEntries()
```

[Разбор связанной реализации](symbols-0346.md#sym-345555)

<a id="sym-345588"></a>

## UE::UAF::Editor::STraitListView::CreateTraitCategories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 86 · prototype

```
void UE::UAF::Editor::STraitListView::CreateTraitCategories(const FName & BaseCategoryName,const FText & BaseCategoryText,TMap<FName,FTraitCategoryData> & CategoriesMap)
```

[Разбор связанной реализации](symbols-0346.md#sym-345556)

<a id="sym-345589"></a>

## UE::UAF::Editor::STraitListView::RefreshFilter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 87 · prototype

```
void UE::UAF::Editor::STraitListView::RefreshFilter()
```

[Разбор связанной реализации](symbols-0346.md#sym-345557)

<a id="sym-345590"></a>

## UE::UAF::Editor::STraitListView::HandleGenerateRow

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 89 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::STraitListView::HandleGenerateRow(TSharedRef<FTraitListEntry> InEntry,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0346.md#sym-345559)

<a id="sym-345591"></a>

## UE::UAF::Editor::STraitListView::HandleGetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 90 · prototype

```
void UE::UAF::Editor::STraitListView::HandleGetChildren(TSharedRef<FTraitListEntry> InEntry,TArray<TSharedRef<FTraitListEntry>> & OutChildren)
```

[Разбор связанной реализации](symbols-0346.md#sym-345570)

<a id="sym-345592"></a>

## UE::UAF::Editor::STraitListView::HandleItemScrolledIntoView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 91 · prototype

```
void UE::UAF::Editor::STraitListView::HandleItemScrolledIntoView(TSharedRef<FTraitListEntry> InEntry,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-0346.md#sym-345571)

<a id="sym-345593"></a>

## UE::UAF::Editor::STraitListView::HandleSelectionChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 92 · prototype

```
void UE::UAF::Editor::STraitListView::HandleSelectionChanged(TSharedPtr<FTraitListEntry> InEntry,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0346.md#sym-345572)

<a id="sym-345594"></a>

## UE::UAF::Editor::STraitListView::GenerateTraitList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitListView.h, строка 94 · prototype

```
void UE::UAF::Editor::STraitListView::GenerateTraitList()
```

[Разбор связанной реализации](symbols-0346.md#sym-345573)

<a id="sym-345595"></a>

## UE::UAF::Editor::FTraitStackViewEntry::FTraitStackViewEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 36 · prototype

```
UE::UAF::Editor::FTraitStackViewEntry::FTraitStackViewEntry()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345596"></a>

## UE::UAF::Editor::FTraitStackViewEntry::FTraitStackViewEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 38 · function

```
UE::UAF::Editor::FTraitStackViewEntry::FTraitStackViewEntry(const TSharedPtr<FTraitDataEditorDef> & InTraitDataEditorDef)
```

AST · строки 38–41

```
39 Инициализирует — : TraitData(InTraitDataEditorDef)
40 Пустое тело функции.
```

<a id="sym-345597"></a>

## UE::UAF::Editor::FTraitStackDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 50 · function

```
UE::UAF::Editor::FTraitStackDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTraitStackDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 50–58

```
54 Объявляет — TSharedRef<FTraitStackDragDropOp> Operation = MakeShared<FTraitStackDragDropOp>();
55 Записывает в Operation->DraggedTraitDataWeak значение InDraggedTraitDataWeak
56 Вызывает Operation->Construct()
57 Возвращает Operation
```

<a id="sym-345598"></a>

## UE::UAF::Editor::STraitStackView::STraitStackView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 64 · function

```
UE::UAF::Editor::STraitStackView::STraitStackView()
```

AST · строки 64–67

```
65 Инициализирует — : EntriesList(MakeShared<SListView<TSharedRef<FTraitStackViewEntry>>>())
66 Пустое тело функции.
```

<a id="sym-345599"></a>

## UE::UAF::Editor::STraitStackView::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 69 · function

```
void UE::UAF::Editor::STraitStackView::Construct(const FArguments & InArgs,TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedData)
```

AST · строки 69–209

```
71 Записывает в OnTraitDeleteRequest значение InArgs._OnTraitDeleteRequest
72 Записывает в OnStatckTraitSelectionChanged значение InArgs._OnStatckTraitSelectionChanged
73 Записывает в OnStackTraitDragAccepted значение InArgs._OnStackTraitDragAccepted
75 Записывает в TraitEditorSharedData значение InTraitEditorSharedData
77 Записывает в UICommandList значение MakeShared<FUICommandList>()
79 Вызывает UICommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &STraitStackView::HandleDelete), FCanExecuteAction::CreateSP(this, &STraitStackView::HasValidSelection))
83 Объявляет — const TSharedPtr<FTraitEditorSharedData>& TraitEditorSharedDataLocal = TraitEditorSharedData;
85 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("TraitStackNodeName", "Node Name :")) ] + SHorizontalBox::Slot() .Padding(40.f, 0.f, 0.f, 0.f) .FillWidth(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Black")) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SInlineEditableTextBlock) .Style(FAppStyle::Get(), "Graph.Node.NodeTitleInlineEditableText") .Text_Lambda([this] { return TraitEditorSharedData->EdGraphNodeWeak.IsValid() ? TraitEditorSharedData->EdGraphNodeWeak->GetNodeTitle(ENodeTitleType::EditableTitle) : FText::GetEmpty(); }) .IsReadOnly_Lambda([TraitEditorSharedDataLocal]()->bool { bool bIsReadOnly = true; if (TraitEditorSharedDataLocal.IsValid()) { if (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(TraitEditorSharedDataLocal->EdGraphNodeWeak.Get())) { bIsReadOnly = EdGraphNode->IsDeprecated() || EdGraphNode->IsOutDated(); } } return bIsReadOnly; }) .OnTextCommitted_Lambda([TraitEditorSharedDataLocal](const FText& InNewText, ETextCommit::Type InCommitType) { if(InCommitType == ETextCommit::OnEnter) { if (TraitEditorSharedDataLocal.IsValid()) { if (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(TraitEditorSharedDataLocal->EdGraphNodeWeak.Get())) { if (URigVMNode* ModelNode = EdGraphNode->GetModelNode()) { if (UAnimNextTraitStackUnitNode* UnitNode = Cast<UAnimNextTraitStackUnitNode>(ModelNode)) { FScopedTransaction Transaction(LOCTEXT("SetNodeTitle", "Set Node title")); if (UScriptStruct* Struct = UnitNode->GetScriptStruct()) { if (URigVMController* Controller = EdGraphNode->GetController()) { Controller->SetNodeTitle(ModelNode, InNewText.ToString(), true, false, true); } } } } } } } }) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) [ SAssignNew(EntriesList, SListView<TSharedRef<FTraitStackViewEntry>>) .ListItemsSource(&Entries) .ItemHeight_Lambda([TraitEditorSharedDataLocal]() { constexpr const float ButtonSize = 20.f; constexpr const float ButtonSizeWithInterfaces = 40.f; if (TraitEditorSharedDataLocal.IsValid() && TraitEditorSharedDataLocal->bShowTraitInterfaces) { return ButtonSizeWithInterfaces; } return ButtonSize; }) .OnGenerateRow(this, &STraitStackView::HandleGenerateRow) .SelectionMode(ESelectionMode::SingleToggle) .OnSelectionChanged_Lambda([this](TSharedPtr<FTraitStackViewEntry> InEntry, ESelectInfo::Type InSelectionType) { if (InEntry.IsValid()) { SelectedTraitData = InEntry->TraitData; } else { SelectedTraitData.Reset(); } if (OnStatckTraitSelectionChanged.IsBound()) { OnStatckTraitSelectionChanged.Execute(GetSelectedTraitUID()); } }) ] ] ] ] ] ]
```

<a id="sym-345600"></a>

## UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 117 · function

```
UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0102
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает TraitEditorSharedData->EdGraphNodeWeak.IsValid() ? TraitEditorSharedData->EdGraphNodeWeak->GetNodeTitle(ENodeTitleType::EditableTitle) : FText::GetEmpty()
```

<a id="sym-345601"></a>

## UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 119 · function

```
bool UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0202()
```

Лямбда AST · строки 119–129

```
118 Захват лямбды — [TraitEditorSharedDataLocal]
120 Объявляет — bool bIsReadOnly = true;
121 Если (TraitEditorSharedDataLocal.IsValid())
123   Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(TraitEditorSharedDataLocal->EdGraphNodeWeak.Get()))
125     Записывает в bIsReadOnly значение EdGraphNode->IsDeprecated() || EdGraphNode->IsOutDated()
128 Возвращает bIsReadOnly
```

<a id="sym-345602"></a>

## UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 131 · function

```
UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0302(const FText& InNewText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 131–156

```
130 Захват лямбды — [TraitEditorSharedDataLocal]
132 Если (InCommitType == ETextCommit::OnEnter)
134   Если (TraitEditorSharedDataLocal.IsValid())
136     Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(TraitEditorSharedDataLocal->EdGraphNodeWeak.Get()))
138       Если (URigVMNode* ModelNode = EdGraphNode->GetModelNode())
140         Если (UAnimNextTraitStackUnitNode* UnitNode = Cast<UAnimNextTraitStackUnitNode>(ModelNode))
142           Объявляет — FScopedTransaction Transaction(LOCTEXT("SetNodeTitle", "Set Node title"));
144           Если (UScriptStruct* Struct = UnitNode->GetScriptStruct())
146             Если (URigVMController* Controller = EdGraphNode->GetController())
148               Вызывает Controller->SetNodeTitle(ModelNode, InNewText.ToString(), true, false, true)
```

<a id="sym-345603"></a>

## UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 175 · function

```
UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0402()
```

Лямбда AST · строки 175–184

```
174 Захват лямбды — [TraitEditorSharedDataLocal]
176 Объявляет — constexpr const float ButtonSize = 20.f;
177 Объявляет — constexpr const float ButtonSizeWithInterfaces = 40.f;
179 Если (TraitEditorSharedDataLocal.IsValid() && TraitEditorSharedDataLocal->bShowTraitInterfaces)
181   Возвращает ButtonSizeWithInterfaces
183 Возвращает ButtonSize
```

<a id="sym-345604"></a>

## UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 188 · function

```
UE::UAF::Editor::STraitStackView::Construct::__anonac68ae6d0502(TSharedPtr<FTraitStackViewEntry> InEntry, ESelectInfo::Type InSelectionType)
```

Лямбда AST · строки 188–202

```
187 Захват лямбды — [this]
189 Если (InEntry.IsValid())
191   Записывает в SelectedTraitData значение InEntry->TraitData
193 Иначе
195   Вызывает SelectedTraitData.Reset()
198 Если (OnStatckTraitSelectionChanged.IsBound())
200   Вызывает OnStatckTraitSelectionChanged.Execute(GetSelectedTraitUID())
```

<a id="sym-345605"></a>

## UE::UAF::Editor::STraitStackView::RefreshList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 211 · function

```
void UE::UAF::Editor::STraitStackView::RefreshList()
```

AST · строки 211–230

```
213 Если (TraitEditorSharedData.IsValid() && TraitEditorSharedData->CurrentTraitsDataShared.IsValid())
215   Объявляет — const TArray<TSharedPtr<FTraitDataEditorDef>>& CurrentTraitsData = *(TraitEditorSharedData->CurrentTraitsDataShared.Get());
217   Вызывает Entries.Reset(CurrentTraitsData.Num())
219   Перебор — for (const TSharedPtr<FTraitDataEditorDef>& TraitData : CurrentTraitsData)
221     Вызывает Entries.Add(MakeShared<FTraitStackViewEntry>(TraitData))
224 Иначе
226   Вызывает Entries.Reset()
229 Вызывает EntriesList->RebuildList()
```

<a id="sym-345606"></a>

## UE::UAF::Editor::STraitStackView::OnKeyDown

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 232 · function

```
FReply UE::UAF::Editor::STraitStackView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 232–239

```
234 Если (UICommandList.IsValid() && UICommandList->ProcessCommandBindings(InKeyEvent))
236   Возвращает FReply::Handled()
238 Возвращает FReply::Unhandled()
```

<a id="sym-345607"></a>

## UE::UAF::Editor::STraitStackView::HandleDelete

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 241 · function

```
void UE::UAF::Editor::STraitStackView::HandleDelete()
```

AST · строки 241–248

```
243 Объявляет — const FTraitUID SelectedTraitUID = GetSelectedTraitUID();
244 Если (SelectedTraitUID != FTraitUID())
246   Вызывает ExecuteDelete(SelectedTraitUID)
```

<a id="sym-345608"></a>

## UE::UAF::Editor::STraitStackView::HasValidSelection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 250 · function

```
bool UE::UAF::Editor::STraitStackView::HasValidSelection() const
```

AST · строки 250–260

```
252 Объявляет — const FTraitUID SelectedTraitUID = GetSelectedTraitUID();
254 Если (SelectedTraitUID != FTraitUID())
256   Возвращает true
259 Возвращает false
```

<a id="sym-345609"></a>

## UE::UAF::Editor::STraitStackTableRow::GetOnPaintDropIndicatorDelegate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 267 · function

```
FOnPaintDropIndicator UE::UAF::Editor::STraitStackTableRow::GetOnPaintDropIndicatorDelegate()
```

AST · строки 267–267

```
267 Возвращает PaintDropIndicatorEvent
```

<a id="sym-345610"></a>

## UE::UAF::Editor::STraitStackView::HandleGenerateRow

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 270 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::STraitStackView::HandleGenerateRow(TSharedRef<FTraitStackViewEntry> InEntry,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 270–484

```
272 Объявляет — const TWeakPtr<FTraitStackViewEntry> InEntryWeak = InEntry.ToWeakPtr();
273 Объявляет — const TSharedPtr<FTraitEditorSharedData> TraitEditorSharedDataLocal = TraitEditorSharedData;
274 Объявляет — const TSharedPtr<FTraitDataEditorDef>& TraitDataShared = InEntry->TraitData;
276 Объявляет — TSharedPtr<STraitStackTableRow> Row;
278 Операция — SAssignNew(Row, STraitStackTableRow, InOwnerTable) .Padding(FMargin(4.f, 2.f)) .OnDragDetected_Lambda([InEntryWeak](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { if (Entry->TraitData.IsValid()) { //TSharedRef<FTraitStackDragDropOp> DragDropOp = FTraitStackDragDropOp::New(Entry); TSharedRef<FTraitStackDragDropOp> DragDropOp = FTraitStackDragDropOp::New(Entry->TraitData.ToWeakPtr()); return FReply::Handled().BeginDragDrop(DragDropOp); } } } return FReply::Unhandled(); }) .OnCanAcceptDrop_Lambda([TraitEditorSharedDataLocal](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTraitStackViewEntry> TargetItem) { const TOptional<EItemDropZone> InvalidDropZone; TOptional<EItemDropZone> ReturnDropZone = InvalidDropZone; if (!TargetItem.IsValid()) { return ReturnDropZone; } // --- Drops from the Trait List --- if (TSharedPtr<FTraitListDragDropOp> TraitListDragDropOp = DragDropEvent.GetOperationAs<FTraitListDragDropOp>()) { if (TSharedPtr<FTraitDataEditorDef> DraggedEntryTraitData = TraitListDragDropOp->GetDraggedTraitData().Pin(); DraggedEntryTraitData.IsValid()) { const ETraitMode DraggedTraitMode = DraggedEntryTraitData->TraitMode; const ETraitMode TargetTraitMode = TargetItem->TraitData->TraitMode; if (TargetTraitMode == ETraitMode::Base) { if (DraggedTraitMode == ETraitMode::Additive) { ReturnDropZone = EItemDropZone::BelowItem; // Force BelowItem for additive traits } else { ReturnDropZone = EItemDropZone::OntoItem; // Force OntoItem independently of the zone for base traits } } else { if (DraggedTraitMode == ETraitMode::Base) { ReturnDropZone = InvalidDropZone; } else { ReturnDropZone = DropZone == EItemDropZone::AboveItem ? EItemDropZone::OntoItem : DropZone; // For additives disalow AboveItem } } } } // --- Drops from the Trait Stack itself (rearrange items in the stack) --- else if (TSharedPtr<FTraitStackDragDropOp> TraitStackDragDropOp = DragDropEvent.GetOperationAs<FTraitStackDragDropOp>()) { if (DropZone == EItemDropZone::OntoItem) { return InvalidDropZone; } if (TSharedPtr<FTraitDataEditorDef> DraggedEntryTraitData = TraitStackDragDropOp->GetDraggedTraitData().Pin(); DraggedEntryTraitData.IsValid()) { // Base can not be dropped anywhere if (DraggedEntryTraitData->TraitMode == ETraitMode::Base) { return InvalidDropZone; } // An additive can only be dropped below a base if (TargetItem->TraitData->TraitMode == ETraitMode::Base && DropZone != EItemDropZone::BelowItem) { return InvalidDropZone; } int32 TargetTraitIndex = INDEX_NONE; FTraitEditorUtils::FindTraitInCurrentStackData(TargetItem->TraitData->TraitUID, TraitEditorSharedDataLocal->CurrentTraitsDataShared, &TargetTraitIndex); int32 DraggedTraitIndex = INDEX_NONE; FTraitEditorUtils::FindTraitInCurrentStackData(DraggedEntryTraitData->TraitUID, TraitEditorSharedDataLocal->CurrentTraitsDataShared, &DraggedTraitIndex); if (TargetTraitIndex == INDEX_NONE || DraggedTraitIndex == INDEX_NONE) { return InvalidDropZone; } const int32 IndexDiff = TargetTraitIndex - DraggedTraitIndex; const int32 AbsIndexDiff = FMath::Abs(IndexDiff); if (AbsIndexDiff < 1 // Can not drop on self || DropZone == EItemDropZone::AboveItem // Only BelowItem is allowed || (AbsIndexDiff == 1 && IndexDiff < 0))// And on neighbors only if it is the down neighbor { return InvalidDropZone; } ReturnDropZone = DropZone; } } return ReturnDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTraitStackViewEntry> TargetItem)->FReply { if(TargetItem.IsValid() && TargetItem->TraitData.IsValid()) { TSharedPtr<FTraitDataEditorDef> DraggedEntryTraitData; if (TSharedPtr<FTraitStackDragDropOp> TraitStackDragDropOp = DragDropEvent.GetOperationAs<FTraitStackDragDropOp>()) { DraggedEntryTraitData = TraitStackDragDropOp->GetDraggedTraitData().Pin(); } else if (TSharedPtr<FTraitListDragDropOp> TraitListDragDropOp = DragDropEvent.GetOperationAs<FTraitListDragDropOp>()) { DraggedEntryTraitData = TraitListDragDropOp->GetDraggedTraitData().Pin(); } if (DraggedEntryTraitData.IsValid()) { if (OnStackTraitDragAccepted.IsBound()) { return OnStackTraitDragAccepted.Execute(DraggedEntryTraitData->TraitUID, TargetItem->TraitData->TraitUID, DropZone); } } } return FReply::Unhandled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.White")) .BorderBackgroundColor_Lambda([InEntryWeak, this]() { if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { const FTraitUID SelectedTraitUID = GetSelectedTraitUID(); const bool bIsSelected = SelectedTraitUID != FTraitUID() && Entry->TraitData.IsValid() && Entry->TraitData->TraitUID == SelectedTraitUID; return FTraitEditorUtils::GetTraitBackroundDisplayColor(Entry->TraitData->TraitMode, bIsSelected); } return FSlateColor(FColor::Red); }) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ FTraitEditorUtils::GetInterfaceListWidget(FTraitEditorUtils::EInterfaceDisplayType::StackRequired, TraitDataShared, TraitEditorSharedDataLocal) ] + SVerticalBox::Slot() [ SNew(SBox) //.Padding(30.f, 10.f) .MinDesiredHeight(30.0f) .VAlign(VAlign_Center) [ GetStackListItemWidget(InEntryWeak, TraitEditorSharedDataLocal) ] ] + SVerticalBox::Slot() .AutoHeight() [ FTraitEditorUtils::GetInterfaceListWidget(FTraitEditorUtils::EInterfaceDisplayType::StackImplemented, TraitDataShared, TraitEditorSharedDataLocal) ] ] ] ]
459 Объявляет — const TWeakPtr<STraitStackTableRow> RowWeak = Row.ToWeakPtr();
462 Вызывает Row->GetOnPaintDropIndicatorDelegate().BindLambda([RowWeak](EItemDropZone InItemDropZone, const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect, FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) { if (const TSharedPtr<STraitStackTableRow> RowShared = RowWeak.Pin()) { const FSlateBrush* DropIndicatorBrush = RowShared->GetDropIndicatorBrush(InItemDropZone); static float OffsetX = 10.0f; FVector2D Offset(OffsetX * RowShared->GetIndentLevel(), 0.0f); FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(FVector2D(AllottedGeometry.GetLocalSize() - Offset), FSlateLayoutTransform(Offset)), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() ); } return LayerId; })
483 Возвращает Row.ToSharedRef()
```

<a id="sym-345611"></a>

## UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 281 · function

```
UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0602(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 281–295

```
280 Захват лямбды — [InEntryWeak]
282 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
284   Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
286     Если (Entry->TraitData.IsValid())
289       Объявляет — TSharedRef<FTraitStackDragDropOp> DragDropOp = FTraitStackDragDropOp::New(Entry->TraitData.ToWeakPtr());
290       Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
294 Возвращает FReply::Unhandled()
```

<a id="sym-345612"></a>

## UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 297 · function

```
UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0702(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTraitStackViewEntry> TargetItem)
```

Лямбда AST · строки 297–384

```
296 Захват лямбды — [TraitEditorSharedDataLocal]
298 Объявляет — const TOptional<EItemDropZone> InvalidDropZone;
299 Объявляет — TOptional<EItemDropZone> ReturnDropZone = InvalidDropZone;
301 Если (!TargetItem.IsValid())
303   Возвращает ReturnDropZone
307 Если (TSharedPtr<FTraitListDragDropOp> TraitListDragDropOp = DragDropEvent.GetOperationAs<FTraitListDragDropOp>())
309   Если (TSharedPtr<FTraitDataEditorDef> DraggedEntryTraitData = TraitListDragDropOp->GetDraggedTraitData().Pin(); DraggedEntryTraitData.IsValid())
311     Объявляет — const ETraitMode DraggedTraitMode = DraggedEntryTraitData->TraitMode;
312     Объявляет — const ETraitMode TargetTraitMode = TargetItem->TraitData->TraitMode;
314     Если (TargetTraitMode == ETraitMode::Base)
316       Если (DraggedTraitMode == ETraitMode::Additive)
318         Записывает в ReturnDropZone значение EItemDropZone::BelowItem
320       Иначе
322         Записывает в ReturnDropZone значение EItemDropZone::OntoItem
325     Иначе
327       Если (DraggedTraitMode == ETraitMode::Base)
329         Записывает в ReturnDropZone значение InvalidDropZone
331       Иначе
333         Записывает в ReturnDropZone значение DropZone == EItemDropZone::AboveItem ? EItemDropZone::OntoItem : DropZone
339 Иначе
339   Если (TSharedPtr<FTraitStackDragDropOp> TraitStackDragDropOp = DragDropEvent.GetOperationAs<FTraitStackDragDropOp>())
341     Если (DropZone == EItemDropZone::OntoItem)
343       Возвращает InvalidDropZone
346     Если (TSharedPtr<FTraitDataEditorDef> DraggedEntryTraitData = TraitStackDragDropOp->GetDraggedTraitData().Pin(); DraggedEntryTraitData.IsValid())
349       Если (DraggedEntryTraitData->TraitMode == ETraitMode::Base)
351         Возвращает InvalidDropZone
355       Если (TargetItem->TraitData->TraitMode == ETraitMode::Base && DropZone != EItemDropZone::BelowItem)
357         Возвращает InvalidDropZone
360       Объявляет — int32 TargetTraitIndex = INDEX_NONE;
361       Вызывает FTraitEditorUtils::FindTraitInCurrentStackData(TargetItem->TraitData->TraitUID, TraitEditorSharedDataLocal->CurrentTraitsDataShared, &TargetTraitIndex)
362       Объявляет — int32 DraggedTraitIndex = INDEX_NONE;
363       Вызывает FTraitEditorUtils::FindTraitInCurrentStackData(DraggedEntryTraitData->TraitUID, TraitEditorSharedDataLocal->CurrentTraitsDataShared, &DraggedTraitIndex)
365       Если (TargetTraitIndex == INDEX_NONE || DraggedTraitIndex == INDEX_NONE)
367         Возвращает InvalidDropZone
370       Объявляет — const int32 IndexDiff = TargetTraitIndex - DraggedTraitIndex;
371       Объявляет — const int32 AbsIndexDiff = FMath::Abs(IndexDiff);
372       Если (AbsIndexDiff < 1 // Can not drop on self || DropZone == EItemDropZone::AboveItem // Only BelowItem is allowed || (AbsIndexDiff == 1 && IndexDiff < 0))
376         Возвращает InvalidDropZone
379       Записывает в ReturnDropZone значение DropZone
383 Возвращает ReturnDropZone
```

<a id="sym-345613"></a>

## UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 386 · function

```
FReply UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0802(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TSharedPtr<FTraitStackViewEntry> TargetItem)
```

Лямбда AST · строки 386–410

```
385 Захват лямбды — [this]
387 Если (TargetItem.IsValid() && TargetItem->TraitData.IsValid())
389   Объявляет — TSharedPtr<FTraitDataEditorDef> DraggedEntryTraitData;
391   Если (TSharedPtr<FTraitStackDragDropOp> TraitStackDragDropOp = DragDropEvent.GetOperationAs<FTraitStackDragDropOp>())
393     Записывает в DraggedEntryTraitData значение TraitStackDragDropOp->GetDraggedTraitData().Pin()
395   Иначе
395     Если (TSharedPtr<FTraitListDragDropOp> TraitListDragDropOp = DragDropEvent.GetOperationAs<FTraitListDragDropOp>())
397       Записывает в DraggedEntryTraitData значение TraitListDragDropOp->GetDraggedTraitData().Pin()
400   Если (DraggedEntryTraitData.IsValid())
402     Если (OnStackTraitDragAccepted.IsBound())
404       Возвращает OnStackTraitDragAccepted.Execute(DraggedEntryTraitData->TraitUID, TargetItem->TraitData->TraitUID, DropZone)
409 Возвращает FReply::Unhandled()
```

<a id="sym-345614"></a>

## UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 419 · function

```
UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0902()
```

Лямбда AST · строки 419–428

```
418 Захват лямбды — [InEntryWeak, this]
420 Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
422   Объявляет — const FTraitUID SelectedTraitUID = GetSelectedTraitUID();
423   Объявляет — const bool bIsSelected = SelectedTraitUID != FTraitUID() && Entry->TraitData.IsValid() && Entry->TraitData->TraitUID == SelectedTraitUID;
425   Возвращает FTraitEditorUtils::GetTraitBackroundDisplayColor(Entry->TraitData->TraitMode, bIsSelected)
427 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345615"></a>

## UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 463 · function

```
UE::UAF::Editor::STraitStackView::HandleGenerateRow::__anonac68ae6d0a02(EItemDropZone InItemDropZone, const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect, FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled)
```

Лямбда AST · строки 463–481

```
462 Захват лямбды — [RowWeak]
464 Если (const TSharedPtr<STraitStackTableRow> RowShared = RowWeak.Pin())
466   Объявляет — const FSlateBrush* DropIndicatorBrush = RowShared->GetDropIndicatorBrush(InItemDropZone);
467   Объявляет — static float OffsetX = 10.0f;
468   Объявляет — FVector2D Offset(OffsetX * RowShared->GetIndentLevel(), 0.0f);
470   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(FVector2D(AllottedGeometry.GetLocalSize() - Offset), FSlateLayoutTransform(Offset)), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
480 Возвращает LayerId
```

<a id="sym-345616"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 486 · function

```
TSharedRef<SWidget> UE::UAF::Editor::STraitStackView::GetStackListItemWidget(const TWeakPtr<FTraitStackViewEntry> & InEntryWeak,const TSharedPtr<FTraitEditorSharedData> & TraitEditorSharedDataLocal)
```

AST · строки 486–614

```
488 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .MaxDesiredHeight(20.0f) .MaxDesiredWidth(20.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Error")) .ColorAndOpacity_Lambda([InEntryWeak]() { if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { return FTraitEditorUtils::GetTraitIconErrorDisplayColor(Entry->TraitData->StackStatus); } return FSlateColor(FColor::Red); }) .ToolTipText_Lambda([InEntryWeak]()->FText { if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { if (Entry->TraitData->StackStatus.TraitStatus != FTraitStackTraitStatus::EStackStatus::Ok) { TStringBuilder<1024> ErrorMessage; for (const auto& Status : Entry->TraitData->StackStatus.StatusMessages) { ErrorMessage.Append(Status.MessageText.ToString()).AppendChar(TEXT('\n')); } return FText::FromString(ErrorMessage.ToString()); } } return FText::GetEmpty(); }) .Visibility_Lambda([InEntryWeak]()->EVisibility { if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { if (Entry->TraitData->StackStatus.TraitStatus != FTraitStackTraitStatus::EStackStatus::Ok) { return EVisibility::Visible; } } return EVisibility::Hidden; }) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(InEntryWeak.Pin()->TraitData->TraitDisplayName) .ColorAndOpacity_Lambda([InEntryWeak]() { if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { return FTraitEditorUtils::GetTraitTextDisplayColor(Entry->TraitData->TraitMode); } return FSlateColor(FColor::Red); }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SBox) .MaxDesiredHeight(20.0f) .MaxDesiredWidth(20.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SButton) .ClickMethod(EButtonClickMethod::MouseUp) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .Visibility_Lambda([InEntryWeak, TraitEditorSharedDataLocal]() { if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { if (TraitEditorSharedDataLocal.IsValid() && TraitEditorSharedDataLocal->CurrentTraitsDataShared.IsValid()) { // If the user has deleted the base but there are still additive Traits in the stack if (Entry->TraitData->TraitMode == ETraitMode::Base && TraitEditorSharedDataLocal->CurrentTraitsDataShared->Num() > 1 && (Entry->TraitData->StackStatus.TraitStatus == FTraitStackTraitStatus::EStackStatus::Invalid) && Entry->TraitData->TraitUID == FTraitUID()) { return EVisibility::Hidden; } } } return EVisibility::Visible; }) .OnClicked_Lambda([InEntryWeak, this]()->FReply { FReply Reply = FReply::Unhandled(); if (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin()) { Reply = ExecuteDelete(Entry->TraitData->TraitUID); } return Reply; }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] ] ]
```

<a id="sym-345617"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0b02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 507 · function

```
UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0b02()
```

Лямбда AST · строки 507–514

```
506 Захват лямбды — [InEntryWeak]
508 Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
510   Возвращает FTraitEditorUtils::GetTraitIconErrorDisplayColor(Entry->TraitData->StackStatus)
513 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345618"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0c02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 516 · function

```
FText UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0c02()
```

Лямбда AST · строки 516–530

```
515 Захват лямбды — [InEntryWeak]
517 Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
519   Если (Entry->TraitData->StackStatus.TraitStatus != FTraitStackTraitStatus::EStackStatus::Ok)
521     Объявляет — TStringBuilder<1024> ErrorMessage;
522     Перебор — for (const auto& Status : Entry->TraitData->StackStatus.StatusMessages)
524       Вызывает ErrorMessage.Append(Status.MessageText.ToString()).AppendChar(TEXT('\n'))
526     Возвращает FText::FromString(ErrorMessage.ToString())
529 Возвращает FText::GetEmpty()
```

<a id="sym-345619"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0d02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 532 · function

```
EVisibility UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0d02()
```

Лямбда AST · строки 532–541

```
531 Захват лямбды — [InEntryWeak]
533 Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
535   Если (Entry->TraitData->StackStatus.TraitStatus != FTraitStackTraitStatus::EStackStatus::Ok)
537     Возвращает EVisibility::Visible
540 Возвращает EVisibility::Hidden
```

<a id="sym-345620"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0e02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 553 · function

```
UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0e02()
```

Лямбда AST · строки 553–560

```
552 Захват лямбды — [InEntryWeak]
554 Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
556   Возвращает FTraitEditorUtils::GetTraitTextDisplayColor(Entry->TraitData->TraitMode)
559 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345621"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0f02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 577 · function

```
UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d0f02()
```

Лямбда AST · строки 577–593

```
576 Захват лямбды — [InEntryWeak, TraitEditorSharedDataLocal]
578 Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
580   Если (TraitEditorSharedDataLocal.IsValid() && TraitEditorSharedDataLocal->CurrentTraitsDataShared.IsValid())
583     Если (Entry->TraitData->TraitMode == ETraitMode::Base && TraitEditorSharedDataLocal->CurrentTraitsDataShared->Num() > 1 && (Entry->TraitData->StackStatus.TraitStatus == FTraitStackTraitStatus::EStackStatus::Invalid) && Entry->TraitData->TraitUID == FTraitUID())
588       Возвращает EVisibility::Hidden
592 Возвращает EVisibility::Visible
```

<a id="sym-345622"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d1002

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 595 · function

```
FReply UE::UAF::Editor::STraitStackView::GetStackListItemWidget::__anonac68ae6d1002()
```

Лямбда AST · строки 595–604

```
594 Захват лямбды — [InEntryWeak, this]
596 Объявляет — FReply Reply = FReply::Unhandled();
598 Если (TSharedPtr<FTraitStackViewEntry> Entry = InEntryWeak.Pin())
600   Записывает в Reply значение ExecuteDelete(Entry->TraitData->TraitUID)
603 Возвращает Reply
```

<a id="sym-345623"></a>

## UE::UAF::Editor::STraitStackView::GetSelectedTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 616 · function

```
const TSharedPtr<FTraitDataEditorDef> & UE::UAF::Editor::STraitStackView::GetSelectedTraitData() const
```

Границы Ctags · строки 616–619

```
618 Возвращает SelectedTraitData
```

<a id="sym-345624"></a>

## UE::UAF::Editor::STraitStackView::GetSelectedTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 621 · function

```
const FTraitUID UE::UAF::Editor::STraitStackView::GetSelectedTraitUID() const
```

AST · строки 621–634

```
623 Объявляет — FTraitUID TraitUID;
625 Если (const TSharedPtr<FTraitDataEditorDef> TraitDataEditorData = GetSelectedTraitData())
627   Если (TraitDataEditorData.IsValid())
629     Записывает в TraitUID значение TraitDataEditorData->TraitUID
633 Возвращает TraitUID
```

<a id="sym-345625"></a>

## UE::UAF::Editor::STraitStackView::ExecuteDelete

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.cpp, строка 636 · function

```
FReply UE::UAF::Editor::STraitStackView::ExecuteDelete(FTraitUID TraitUID)
```

AST · строки 636–652

```
638 Объявляет — FReply Reply = FReply::Unhandled();
640 Если (OnTraitDeleteRequest.IsBound())
642   Записывает в Reply значение OnTraitDeleteRequest.Execute(TraitUID)
645 Вызывает SelectedTraitData.Reset()
646 Если (OnStatckTraitSelectionChanged.IsBound())
648   Вызывает OnStatckTraitSelectionChanged.Execute(FTraitUID())
651 Возвращает Reply
```

<a id="sym-345626"></a>

## UE::UAF::Editor::STraitStackView::DECLARE_DELEGATE_OneParam

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 32 · prototype

```
UE::UAF::Editor::STraitStackView::DECLARE_DELEGATE_OneParam(FOnStatckTraitSelectionChanged,const FTraitUID)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStatckTraitSelectionChanged,const FTraitUID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-345627"></a>

## UE::UAF::Editor::STraitStackView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 35 · prototype

```
UE::UAF::Editor::STraitStackView::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnStackTraitDeleteRequest,const FTraitUID)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnStackTraitDeleteRequest,const FTraitUID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-345628"></a>

## UE::UAF::Editor::STraitStackView::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 38 · prototype

```
UE::UAF::Editor::STraitStackView::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnStackTraitDragAccepted,const FTraitUID,const FTraitUID,EItemDropZone)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnStackTraitDragAccepted,const FTraitUID,const FTraitUID,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-345629"></a>

## UE::UAF::Editor::STraitStackView::STraitStackView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 41 · prototype

```
UE::UAF::Editor::STraitStackView::STraitStackView()
```

[Разбор связанной реализации](symbols-0346.md#sym-345598)

<a id="sym-345630"></a>

## UE::UAF::Editor::STraitStackView::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 43 · function

```
UE::UAF::Editor::STraitStackView::SLATE_BEGIN_ARGS(STraitStackView)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-345631"></a>

## UE::UAF::Editor::STraitStackView::SLATE_EVENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 46 · prototype

```
UE::UAF::Editor::STraitStackView::SLATE_EVENT(FOnStackTraitDeleteRequest,OnTraitDeleteRequest)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called to notify a click on the delete button
```

<a id="sym-345632"></a>

## UE::UAF::Editor::STraitStackView::RefreshList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 58 · prototype

```
void UE::UAF::Editor::STraitStackView::RefreshList()
```

[Разбор связанной реализации](symbols-0346.md#sym-345605)

<a id="sym-345633"></a>

## UE::UAF::Editor::STraitStackView::OnKeyDown

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 63 · prototype

```
FReply UE::UAF::Editor::STraitStackView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0346.md#sym-345606)

Комментарий исходника

```
SWidget interface
```

<a id="sym-345634"></a>

## UE::UAF::Editor::STraitStackView::HandleDelete

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 65 · prototype

```
void UE::UAF::Editor::STraitStackView::HandleDelete()
```

[Разбор связанной реализации](symbols-0346.md#sym-345607)

<a id="sym-345635"></a>

## UE::UAF::Editor::STraitStackView::HasValidSelection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 66 · prototype

```
bool UE::UAF::Editor::STraitStackView::HasValidSelection() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345608)

<a id="sym-345636"></a>

## UE::UAF::Editor::STraitStackView::HandleGenerateRow

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 68 · prototype

```
TSharedRef<ITableRow> UE::UAF::Editor::STraitStackView::HandleGenerateRow(TSharedRef<FTraitStackViewEntry> InEntry,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0346.md#sym-345610)

<a id="sym-345637"></a>

## UE::UAF::Editor::STraitStackView::GetStackListItemWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 69 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::STraitStackView::GetStackListItemWidget(const TWeakPtr<FTraitStackViewEntry> & InEntryWeak,const TSharedPtr<FTraitEditorSharedData> & TraitEditorSharedDataLocal)
```

[Разбор связанной реализации](symbols-0346.md#sym-345616)

<a id="sym-345638"></a>

## UE::UAF::Editor::STraitStackView::GetSelectedTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 71 · prototype

```
const TSharedPtr<FTraitDataEditorDef> & UE::UAF::Editor::STraitStackView::GetSelectedTraitData() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345623)

<a id="sym-345639"></a>

## UE::UAF::Editor::STraitStackView::GetSelectedTraitUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 72 · prototype

```
const FTraitUID UE::UAF::Editor::STraitStackView::GetSelectedTraitUID() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345624)

<a id="sym-345640"></a>

## UE::UAF::Editor::STraitStackView::ExecuteDelete

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/STraitStackView.h, строка 74 · prototype

```
FReply UE::UAF::Editor::STraitStackView::ExecuteDelete(FTraitUID TraitUID)
```

[Разбор связанной реализации](symbols-0346.md#sym-345625)

<a id="sym-345641"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetTraitIconErrorDisplayColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 13 · function

```
FSlateColor UE::UAF::Editor::FTraitEditorUtils::GetTraitIconErrorDisplayColor(const FTraitStackTraitStatus & InTraitStatus)
```

AST · строки 13–33

```
15 Выбор ветви — switch (InTraitStatus.TraitStatus)
17   Ветка FTraitStackTraitStatus::EStackStatus::Error
18   Ветка FTraitStackTraitStatus::EStackStatus::Invalid
20     Возвращает FSlateColor(FColor::Red)
22   Ветка FTraitStackTraitStatus::EStackStatus::Warning
24     Возвращает FSlateColor(FColor::Yellow)
26   Ветка default
28     Выходит из ближайшего цикла или switch — break;
32 Возвращает FSlateColor::UseForeground()
```

<a id="sym-345642"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetTraitTextDisplayColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 35 · function

```
FSlateColor UE::UAF::Editor::FTraitEditorUtils::GetTraitTextDisplayColor(const ETraitMode TraitMode)
```

AST · строки 35–48

```
37 Выбор ветви — switch (TraitMode)
39   Ветка ETraitMode::Base
39     Возвращает FSlateColor(FColor::White)
40   Ветка ETraitMode::Additive
40     Возвращает FSlateColor(FColor::White)
41   Ветка default
43     Выходит из ближайшего цикла или switch — break;
47 Возвращает FSlateColor(FSlateColor::UseSubduedForeground())
```

<a id="sym-345643"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetTraitBackroundDisplayColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 50 · function

```
FSlateColor UE::UAF::Editor::FTraitEditorUtils::GetTraitBackroundDisplayColor(const ETraitMode TraitMode,bool bIsSelected,bool bIsHovered)
```

AST · строки 50–74

```
52 Объявляет — static const FLinearColor SelectedColor(FColor::FromHex(TEXT("#5555ff")));
53 Объявляет — static const FLinearColor BaseColor(FColor::FromHex(TEXT("#505050")));
54 Объявляет — static const FLinearColor BaseColorHovered(FColor::FromHex(TEXT("#555555")));
55 Объявляет — static const FLinearColor AdditiveColor(FColor::FromHex(TEXT("#707070")));
56 Объявляет — static const FLinearColor AdditiveColorHovered(FColor::FromHex(TEXT("#757575")));
58 Если (bIsSelected)
60   Возвращает SelectedColor
63 Выбор ветви — switch (TraitMode)
65   Ветка ETraitMode::Base
65     Возвращает bIsHovered ? BaseColorHovered : BaseColor
66   Ветка ETraitMode::Additive
66     Возвращает bIsHovered ? AdditiveColorHovered : AdditiveColor
67   Ветка default
69     Выходит из ближайшего цикла или switch — break;
73 Возвращает FSlateColor(FSlateColor::UseSubduedForeground())
```

<a id="sym-345644"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceListWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 76 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitEditorUtils::GetInterfaceListWidget(EInterfaceDisplayType InterfaceDisplayType,const TSharedPtr<FTraitDataEditorDef> & InTraitDataShared,const TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedDataShared)
```

AST · строки 76–168

```
78 Если (!InTraitEditorSharedDataShared.IsValid() || (!InTraitEditorSharedDataShared->bShowTraitInterfaces && (!InTraitEditorSharedDataShared->bStackContainsErrors || !InTraitEditorSharedDataShared->bShowTraitInterfacesIfWarningsOrErrors)))
82   Возвращает SNullWidget::NullWidget
85 Объявляет — TSharedRef<SHorizontalBox> InterfaceWidgetsHorizontalBox = SNew(SHorizontalBox);
87 Выбор ветви — switch (InterfaceDisplayType)
89   Ветка EInterfaceDisplayType::ListImplemented
91     Перебор — for(const FTraitInterfaceUID& InterfaceUID : InTraitDataShared->ImplementedInterfaces)
94       Если ( !IsInternal(InterfaceUID))
96         Операция — InterfaceWidgetsHorizontalBox->AddSlot() .AutoWidth() .Padding(FMargin(4.f, 1.f)) [ GetInterfaceWidget(InterfaceDisplayType, InterfaceUID, InTraitDataShared, InTraitEditorSharedDataShared) ]
104     Выходит из ближайшего цикла или switch — break;
107   Ветка EInterfaceDisplayType::ListRequired
109     Перебор — for (const FTraitInterfaceUID& InterfaceUID : InTraitDataShared->RequiredInterfaces)
111       Если (!IsInternal(InterfaceUID))
113         Операция — InterfaceWidgetsHorizontalBox->AddSlot() .AutoWidth() .Padding(FMargin(4.f, 1.f)) [ GetInterfaceWidget(InterfaceDisplayType, InterfaceUID, InTraitDataShared, InTraitEditorSharedDataShared) ]
121     Выходит из ближайшего цикла или switch — break;
124   Ветка EInterfaceDisplayType::StackRequired
125   Ветка EInterfaceDisplayType::StackImplemented
128     Объявляет — const int32 NumSlots = InTraitEditorSharedDataShared->StackUsedInterfaces.Num();
129     Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlots; SlotIndex++)
131       Если (SlotIndex < InTraitEditorSharedDataShared->StackUsedInterfaces.Num())
134         Объявляет — const FTraitInterfaceUID& InterfaceUID = InTraitEditorSharedDataShared->StackUsedInterfaces[SlotIndex];
136         Операция — InterfaceWidgetsHorizontalBox->AddSlot() .AutoWidth() .Padding(FMargin(4.f, 1.f)) [ GetInterfaceWidget(InterfaceDisplayType, InterfaceUID, InTraitDataShared, InTraitEditorSharedDataShared) ]
143       Иначе
146         Операция — InterfaceWidgetsHorizontalBox->AddSlot() .AutoWidth() .Padding(FMargin(4.f, 1.f)) [ SNullWidget::NullWidget ]
154     Выходит из ближайшего цикла или switch — break;
158 Возвращает SNew(SBorder) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ InterfaceWidgetsHorizontalBox ] ]
```

<a id="sym-345645"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 170 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget(EInterfaceDisplayType InterfaceDisplayType,FTraitInterfaceUID InterfaceUID,const TSharedPtr<FTraitDataEditorDef> & InTraitDataShared,const TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedDataShared)
```

AST · строки 170–272

```
172 Возвращает SNew(SBorder) .BorderImage_Lambda([InterfaceDisplayType, InTraitDataShared, InTraitEditorSharedDataShared, InterfaceUID]() { switch (InterfaceDisplayType) { case EInterfaceDisplayType::StackRequired: { if (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid()) { if (InTraitDataShared.IsValid()) { if (InTraitDataShared->StackStatus.MissingInterfaces.Find(InterfaceUID) != INDEX_NONE) { return FAppStyle::Get().GetBrush("Brushes.Error"); } } } break; } case EInterfaceDisplayType::ListImplemented: { if (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid()) { if (InTraitDataShared.IsValid()) { if (InTraitEditorSharedDataShared->StackMissingInterfaces.Find(InterfaceUID) != INDEX_NONE) { return FAppStyle::Get().GetBrush("Brushes.Select"); } } } break; } default: { break; } } return FAppStyle::Get().GetBrush("Brushes.Background"); }) .Visibility_Lambda([InterfaceDisplayType, InTraitDataShared, InTraitEditorSharedDataShared, InterfaceUID]() { if (InTraitDataShared.IsValid() && InterfaceUID.IsValid()) { switch (InterfaceDisplayType) { case EInterfaceDisplayType::ListImplemented: case EInterfaceDisplayType::StackImplemented: { if (InTraitDataShared->ImplementedInterfaces.Find(InterfaceUID) != INDEX_NONE) { return EVisibility::Visible; } break; } case EInterfaceDisplayType::ListRequired: case EInterfaceDisplayType::StackRequired: { if (InTraitDataShared->RequiredInterfaces.Find(InterfaceUID) != INDEX_NONE) { return EVisibility::Visible; } break; } default: { break; } } } return EVisibility::Hidden; }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.BoldFont")) .ColorAndOpacity(FSlateColor(FColor::White)) .Text_Lambda([InTraitEditorSharedDataShared, InterfaceUID]()->FText { if (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid()) { if (const ITraitInterface* TraitInterface = FTraitInterfaceRegistry::Get().Find(InterfaceUID)) { return TraitInterface->GetDisplayShortName(); } } return FText(LOCTEXT("MissingInterfaceShortName", "???")); }) .ToolTipText_Lambda([InTraitEditorSharedDataShared, InterfaceUID]()->FText { if (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid()) { if (const ITraitInterface* TraitInterface = FTraitInterfaceRegistry::Get().Find(InterfaceUID)) { return TraitInterface->GetDisplayName(); } } return FText(LOCTEXT("MissingInterfaceName", "Invalid or Missing Interface")); }) ]
```

<a id="sym-345646"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 174 · function

```
UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20102()
```

Лямбда AST · строки 174–212

```
173 Захват лямбды — [InterfaceDisplayType, InTraitDataShared, InTraitEditorSharedDataShared, InterfaceUID]
175 Выбор ветви — switch (InterfaceDisplayType)
177   Ветка EInterfaceDisplayType::StackRequired
179     Если (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid())
181       Если (InTraitDataShared.IsValid())
183         Если (InTraitDataShared->StackStatus.MissingInterfaces.Find(InterfaceUID) != INDEX_NONE)
185           Возвращает FAppStyle::Get().GetBrush("Brushes.Error")
189     Выходит из ближайшего цикла или switch — break;
191   Ветка EInterfaceDisplayType::ListImplemented
193     Если (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid())
195       Если (InTraitDataShared.IsValid())
197         Если (InTraitEditorSharedDataShared->StackMissingInterfaces.Find(InterfaceUID) != INDEX_NONE)
199           Возвращает FAppStyle::Get().GetBrush("Brushes.Select")
203     Выходит из ближайшего цикла или switch — break;
205   Ветка default
207     Выходит из ближайшего цикла или switch — break;
211 Возвращает FAppStyle::Get().GetBrush("Brushes.Background")
```

<a id="sym-345647"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 214 · function

```
UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20202()
```

Лямбда AST · строки 214–244

```
213 Захват лямбды — [InterfaceDisplayType, InTraitDataShared, InTraitEditorSharedDataShared, InterfaceUID]
215 Если (InTraitDataShared.IsValid() && InterfaceUID.IsValid())
217   Выбор ветви — switch (InterfaceDisplayType)
219     Ветка EInterfaceDisplayType::ListImplemented
220     Ветка EInterfaceDisplayType::StackImplemented
222       Если (InTraitDataShared->ImplementedInterfaces.Find(InterfaceUID) != INDEX_NONE)
224         Возвращает EVisibility::Visible
226       Выходит из ближайшего цикла или switch — break;
228     Ветка EInterfaceDisplayType::ListRequired
229     Ветка EInterfaceDisplayType::StackRequired
231       Если (InTraitDataShared->RequiredInterfaces.Find(InterfaceUID) != INDEX_NONE)
233         Возвращает EVisibility::Visible
235       Выходит из ближайшего цикла или switch — break;
237     Ветка default
239       Выходит из ближайшего цикла или switch — break;
243 Возвращает EVisibility::Hidden
```

<a id="sym-345648"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 250 · function

```
FText UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20302()
```

Лямбда AST · строки 250–259

```
249 Захват лямбды — [InTraitEditorSharedDataShared, InterfaceUID]
251 Если (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid())
253   Если (const ITraitInterface* TraitInterface = FTraitInterfaceRegistry::Get().Find(InterfaceUID))
255     Возвращает TraitInterface->GetDisplayShortName()
258 Возвращает FText(LOCTEXT("MissingInterfaceShortName", "???"))
```

<a id="sym-345649"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 261 · function

```
FText UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget::__anonaa7836d20402()
```

Лямбда AST · строки 261–270

```
260 Захват лямбды — [InTraitEditorSharedDataShared, InterfaceUID]
262 Если (InTraitEditorSharedDataShared.IsValid() && InterfaceUID.IsValid())
264   Если (const ITraitInterface* TraitInterface = FTraitInterfaceRegistry::Get().Find(InterfaceUID))
266     Возвращает TraitInterface->GetDisplayName()
269 Возвращает FText(LOCTEXT("MissingInterfaceName", "Invalid or Missing Interface"))
```

<a id="sym-345650"></a>

## UE::UAF::Editor::FTraitEditorUtils::GenerateStackInterfacesUsedIndexes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 274 · function

```
void UE::UAF::Editor::FTraitEditorUtils::GenerateStackInterfacesUsedIndexes(TSharedPtr<FTraitDataEditorDef> & InTraitData,const TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedData)
```

AST · строки 274–289

```
276 Если (InTraitData.IsValid() && InTraitEditorSharedData.IsValid())
278   Перебор — for (const FTraitInterfaceUID& ImplementedInterface : InTraitData->ImplementedInterfaces)
280     Объявляет — const int32 IndexInStackList = InTraitEditorSharedData->StackUsedInterfaces.Find(ImplementedInterface);
281     Вызывает InTraitData->ImplementedInterfacesStackListIndexes.Add(IndexInStackList)
283   Перебор — for (const FTraitInterfaceUID& RequiredInterface : InTraitData->RequiredInterfaces)
285     Объявляет — const int32 IndexInStackList = InTraitEditorSharedData->StackUsedInterfaces.Find(RequiredInterface);
286     Вызывает InTraitData->RequiredInterfacesStackListIndexes.Add(IndexInStackList)
```

<a id="sym-345651"></a>

## UE::UAF::Editor::FTraitEditorUtils::FindTraitInCurrentStackData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 291 · function

```
TSharedPtr<FTraitDataEditorDef> UE::UAF::Editor::FTraitEditorUtils::FindTraitInCurrentStackData(const FTraitUID InTraitUID,TSharedPtr<TArray<TSharedPtr<FTraitDataEditorDef>>> InTraitsDataShared,int32 * OutIndex)
```

AST · строки 291–318

```
293 Если (OutIndex != nullptr)
295   Записывает в *OutIndex значение INDEX_NONE
298 Если (InTraitsDataShared.IsValid())
300   Объявляет — TArray<TSharedPtr<FTraitDataEditorDef>>* CurrentTraitsData = InTraitsDataShared.Get();
302   Объявляет — const int32 NumTraits = CurrentTraitsData->Num();
303   Цикл — for (int32 i = 0; i < NumTraits; ++i)
305     Объявляет — TSharedPtr<FTraitDataEditorDef>& TraitData = (*CurrentTraitsData)[i];
306     Если (TraitData->TraitUID == InTraitUID)
308       Если (OutIndex != nullptr)
310         Записывает в *OutIndex значение i
312       Возвращает TraitData
317 Возвращает nullptr
```

<a id="sym-345652"></a>

## UE::UAF::Editor::FTraitEditorUtils::IsInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 320 · function

```
bool UE::UAF::Editor::FTraitEditorUtils::IsInternal(const FTraitInterfaceUID & InTraitInterfaceUID)
```

AST · строки 320–328

```
322 Если (const ITraitInterface* ImplementedInterface = FTraitInterfaceRegistry::Get().Find(InTraitInterfaceUID))
324   Возвращает ImplementedInterface->IsInternal()
327 Возвращает false
```

<a id="sym-345653"></a>

## UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 332 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator() const
```

AST · строки 332–390

```
334 Объявляет — TWeakPtr<FTraitDataEditorDef> DraggedTraitDataWeakLocal = DraggedTraitDataWeak;
336 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.White")) .BorderBackgroundColor_Lambda([DraggedTraitDataWeakLocal]() { if (TSharedPtr<FTraitDataEditorDef> TraitData = DraggedTraitDataWeakLocal.Pin()) { return FTraitEditorUtils::GetTraitBackroundDisplayColor(TraitData->TraitMode, false); } return FSlateColor(FColor::Red); }) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBox) .Padding(10.f, 10.f) .MinDesiredHeight(30.0f) .MinDesiredWidth(200.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([DraggedTraitDataWeakLocal]() { if (TSharedPtr<FTraitDataEditorDef> TraitData = DraggedTraitDataWeakLocal.Pin()) { return TraitData->TraitDisplayName; } return FText(); }) .ColorAndOpacity_Lambda([DraggedTraitDataWeakLocal]() { if (TSharedPtr<FTraitDataEditorDef> TraitData = DraggedTraitDataWeakLocal.Pin()) { return FTraitEditorUtils::GetTraitTextDisplayColor(TraitData->TraitMode); } return FSlateColor(FColor::Red); }) ] ] ] ] ]
```

<a id="sym-345654"></a>

## UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator::__anonaa7836d20502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 342 · function

```
UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator::__anonaa7836d20502()
```

Лямбда AST · строки 342–348

```
341 Захват лямбды — [DraggedTraitDataWeakLocal]
343 Если (TSharedPtr<FTraitDataEditorDef> TraitData = DraggedTraitDataWeakLocal.Pin())
345   Возвращает FTraitEditorUtils::GetTraitBackroundDisplayColor(TraitData->TraitMode, false)
347 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345655"></a>

## UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator::__anonaa7836d20602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 369 · function

```
UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator::__anonaa7836d20602()
```

Лямбда AST · строки 369–375

```
368 Захват лямбды — [DraggedTraitDataWeakLocal]
370 Если (TSharedPtr<FTraitDataEditorDef> TraitData = DraggedTraitDataWeakLocal.Pin())
372   Возвращает TraitData->TraitDisplayName
374 Возвращает FText()
```

<a id="sym-345656"></a>

## UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator::__anonaa7836d20702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.cpp, строка 377 · function

```
UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator::__anonaa7836d20702()
```

Лямбда AST · строки 377–384

```
376 Захват лямбды — [DraggedTraitDataWeakLocal]
378 Если (TSharedPtr<FTraitDataEditorDef> TraitData = DraggedTraitDataWeakLocal.Pin())
380   Возвращает FTraitEditorUtils::GetTraitTextDisplayColor(TraitData->TraitMode)
383 Возвращает FSlateColor(FColor::Red)
```

<a id="sym-345657"></a>

## UE::UAF::Editor::FTraitStackTraitStatus::FStatusMessage::FStatusMessage

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 37 · prototype

```
UE::UAF::Editor::FTraitStackTraitStatus::FStatusMessage::FStatusMessage()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345658"></a>

## UE::UAF::Editor::FTraitStackTraitStatus::FStatusMessage::FStatusMessage

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 38 · function

```
UE::UAF::Editor::FTraitStackTraitStatus::FStatusMessage::FStatusMessage(EStackStatus InStatus,const FText & InMessageText)
```

AST · строки 38–41

```
39 Инициализирует — : Status(InStatus) , MessageText(InMessageText)
41 Пустое тело функции.
```

<a id="sym-345659"></a>

## UE::UAF::Editor::FTraitStackTraitStatus::HasWarnings

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 47 · function

```
bool UE::UAF::Editor::FTraitStackTraitStatus::HasWarnings() const
```

Возвращает результат HasStatusType с аргументами EStackStatus::Warning. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает HasStatusType(EStackStatus::Warning)
```

<a id="sym-345660"></a>

## UE::UAF::Editor::FTraitStackTraitStatus::HasErrors

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 51 · function

```
bool UE::UAF::Editor::FTraitStackTraitStatus::HasErrors() const
```

Возвращает результат HasStatusType с аргументами EStackStatus::Error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает HasStatusType(EStackStatus::Error)
```

<a id="sym-345661"></a>

## UE::UAF::Editor::FTraitStackTraitStatus::HasStatusType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 60 · function

```
bool UE::UAF::Editor::FTraitStackTraitStatus::HasStatusType(EStackStatus InStatus) const
```

AST · строки 60–70

```
62 Перебор — for (const FStatusMessage& Status : StatusMessages)
64   Если (Status.Status == InStatus)
66     Возвращает true
69 Возвращает false
```

<a id="sym-345662"></a>

## UE::UAF::Editor::FTraitDataEditorDef::FTraitDataEditorDef

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 75 · prototype

```
UE::UAF::Editor::FTraitDataEditorDef::FTraitDataEditorDef()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345663"></a>

## UE::UAF::Editor::FTraitDataEditorDef::FTraitDataEditorDef

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 77 · function

```
UE::UAF::Editor::FTraitDataEditorDef::FTraitDataEditorDef(const FTrait & Trait,const FText & InTraitDisplayName)
```

AST · строки 77–85

```
78 Инициализирует — : TraitName(Trait.GetTraitName()) , TraitDisplayName(InTraitDisplayName) , TraitUID(Trait.GetTraitUID()) , TraitMode(Trait.GetTraitMode()) , ImplementedInterfaces(Trait.GetTraitInterfaces()) , RequiredInterfaces(Trait.GetTraitRequiredInterfaces())
84 Пустое тело функции.
```

<a id="sym-345664"></a>

## UE::UAF::Editor::FTraitDataEditorDef::FTraitDataEditorDef

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 87 · function

```
UE::UAF::Editor::FTraitDataEditorDef::FTraitDataEditorDef(const FName & InTraitName,const FText & InTraitDisplayName,FTraitUID InTraitUUID,ETraitMode InTraitMode,const TArray<FTraitInterfaceUID> & InImplementedInterfaces,const TArray<FTraitInterfaceUID> & InRequiredInterfaces,bool bInMultipleInstanceSupport)
```

AST · строки 87–95

```
88 Инициализирует — : TraitName(InTraitName) , TraitDisplayName(InTraitDisplayName) , TraitUID(InTraitUUID) , TraitMode(InTraitMode) , ImplementedInterfaces(InImplementedInterfaces) , RequiredInterfaces(InRequiredInterfaces) , bMultipleInstanceSupport(bInMultipleInstanceSupport)
95 Пустое тело функции.
```

<a id="sym-345665"></a>

## UE::UAF::Editor::FTraitCategoryData::FTraitCategoryData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 114 · prototype

```
UE::UAF::Editor::FTraitCategoryData::FTraitCategoryData()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345666"></a>

## UE::UAF::Editor::FTraitCategoryData::FTraitCategoryData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 116 · function

```
UE::UAF::Editor::FTraitCategoryData::FTraitCategoryData(const FName & InCategory,const FText & InCategoryText)
```

AST · строки 116–119

```
117 Инициализирует — : Category(InCategory) , CategoryText(InCategoryText)
119 Пустое тело функции.
```

<a id="sym-345667"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetTraitIconErrorDisplayColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 145 · prototype

```
FSlateColor UE::UAF::Editor::FTraitEditorUtils::GetTraitIconErrorDisplayColor(const FTraitStackTraitStatus & InTraitStatus)
```

[Разбор связанной реализации](symbols-0346.md#sym-345641)

<a id="sym-345668"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetTraitTextDisplayColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 146 · prototype

```
FSlateColor UE::UAF::Editor::FTraitEditorUtils::GetTraitTextDisplayColor(const ETraitMode TraitMode)
```

[Разбор связанной реализации](symbols-0346.md#sym-345642)

<a id="sym-345669"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetTraitBackroundDisplayColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 147 · prototype

```
FSlateColor UE::UAF::Editor::FTraitEditorUtils::GetTraitBackroundDisplayColor(const ETraitMode TraitMode,bool bIsSelected=false,bool bIsHovered=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345643)

<a id="sym-345670"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceListWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 156 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitEditorUtils::GetInterfaceListWidget(EInterfaceDisplayType InterfaceDisplayType,const TSharedPtr<FTraitDataEditorDef> & InTraitDataShared,const TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedDataShared)
```

[Разбор связанной реализации](symbols-0346.md#sym-345644)

<a id="sym-345671"></a>

## UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 157 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitEditorUtils::GetInterfaceWidget(EInterfaceDisplayType InterfaceDisplayType,FTraitInterfaceUID InterfaceUID,const TSharedPtr<FTraitDataEditorDef> & InTraitDataShared,const TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedDataShared)
```

[Разбор связанной реализации](symbols-0346.md#sym-345645)

<a id="sym-345672"></a>

## UE::UAF::Editor::FTraitEditorUtils::GenerateStackInterfacesUsedIndexes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 158 · prototype

```
void UE::UAF::Editor::FTraitEditorUtils::GenerateStackInterfacesUsedIndexes(TSharedPtr<FTraitDataEditorDef> & TraitData,const TSharedPtr<FTraitEditorSharedData> & InTraitEditorSharedData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345650)

<a id="sym-345673"></a>

## UE::UAF::Editor::FTraitEditorUtils::FindTraitInCurrentStackData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 160 · prototype

```
TSharedPtr<FTraitDataEditorDef> UE::UAF::Editor::FTraitEditorUtils::FindTraitInCurrentStackData(const FTraitUID InTraitUID,TSharedPtr<TArray<TSharedPtr<FTraitDataEditorDef>>> CurrentTraitsDataShared,int32 * OutIndex=nullptr)
```

[Разбор связанной реализации](symbols-0346.md#sym-345651)

<a id="sym-345674"></a>

## UE::UAF::Editor::FTraitEditorUtils::IsInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 163 · prototype

```
bool UE::UAF::Editor::FTraitEditorUtils::IsInternal(const FTraitInterfaceUID & InterfaceUID)
```

[Разбор связанной реализации](symbols-0346.md#sym-345652)

Комментарий исходника

```
Internal Interfaces are not shown in the Traits Editor
```

<a id="sym-345675"></a>

## UE::UAF::Editor::FTraitListDragDropBase::GetDraggedTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 171 · function

```
const TWeakPtr<FTraitDataEditorDef> & UE::UAF::Editor::FTraitListDragDropBase::GetDraggedTraitData() const
```

Границы Ctags · строки 171–174

```
173 Возвращает DraggedTraitDataWeak
```

<a id="sym-345676"></a>

## UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 176 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FTraitListDragDropBase::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345653)

<a id="sym-345677"></a>

## UE::UAF::Editor::FTraitListDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorDefs.h, строка 186 · function

```
UE::UAF::Editor::FTraitListDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTraitListDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 186–194

```
190 Объявляет — TSharedRef<FTraitListDragDropOp> Operation = MakeShared<FTraitListDragDropOp>();
191 Записывает в Operation->DraggedTraitDataWeak значение InDraggedTraitDataWeak
192 Вызывает Operation->Construct()
193 Возвращает Operation
```

<a id="sym-345678"></a>

## UE::UAF::Editor::FTraitEditorTabSummoner::FTraitEditorTabSummoner

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorTabSummoner.cpp, строка 13 · function

```
UE::UAF::Editor::FTraitEditorTabSummoner::FTraitEditorTabSummoner(const TSharedPtr<UE::Workspace::IWorkspaceEditor> & InHostingApp)
```

AST · строки 13–23

```
14 Инициализирует — : FWorkflowTabFactory(TraitEditorTabName, StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp))
16 Записывает в TabLabel значение LOCTEXT("TraitEditorTabLabel", "Trait Editor")
17 Записывает в TabIcon значение FSlateIcon("EditorStyle", "LevelEditor.Tabs.Outliner")
18 Записывает в ViewMenuDescription значение LOCTEXT("TraitEditorTabMenuDescription", "Trait Editor")
19 Записывает в ViewMenuTooltip значение LOCTEXT("TraitEditorTabToolTip", "Shows the Trait Editor tab.")
20 Записывает в bIsSingleton значение true
22 Записывает в TraitEditorView значение SNew(STraitEditorView, InHostingApp.ToWeakPtr())
```

<a id="sym-345679"></a>

## UE::UAF::Editor::FTraitEditorTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorTabSummoner.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitEditorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат TraitEditorView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TraitEditorView.ToSharedRef()
```

<a id="sym-345680"></a>

## UE::UAF::Editor::FTraitEditorTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorTabSummoner.cpp, строка 30 · function

```
FText UE::UAF::Editor::FTraitEditorTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 30–33

```
32 Возвращает ViewMenuTooltip
```

<a id="sym-345681"></a>

## UE::UAF::Editor::DECLARE_DELEGATE_OneParam

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorTabSummoner.h, строка 18 · prototype

```
UE::UAF::Editor::DECLARE_DELEGATE_OneParam(FOnTraitEditorCreated,TSharedRef<STraitEditorView>)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTraitEditorCreated,TSharedRef<STraitEditorView>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-345682"></a>

## UE::UAF::Editor::FTraitEditorTabSummoner::FTraitEditorTabSummoner

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorTabSummoner.h, строка 23 · prototype

```
UE::UAF::Editor::FTraitEditorTabSummoner::FTraitEditorTabSummoner(const TSharedPtr<UE::Workspace::IWorkspaceEditor> & InHostingApp)
```

[Разбор связанной реализации](symbols-0346.md#sym-345678)

<a id="sym-345683"></a>

## UE::UAF::Editor::FTraitEditorTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorTabSummoner.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitEditorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345679)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-345684"></a>

## UE::UAF::Editor::FTraitEditorTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Graph/TraitEditorTabSummoner.h, строка 28 · prototype

```
FText UE::UAF::Editor::FTraitEditorTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345680)

<a id="sym-345685"></a>

## FAnimNextAnimGraphAnalyzer::FAnimNextAnimGraphAnalyzer

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphAnalyzer.cpp, строка 14 · function

```
FAnimNextAnimGraphAnalyzer::FAnimNextAnimGraphAnalyzer(TraceServices::IAnalysisSession & InSession,FAnimNextAnimGraphProvider & InProvider)
```

AST · строки 14–18

```
15 Инициализирует — : Session(InSession) , Provider(InProvider)
17 Пустое тело функции.
```

<a id="sym-345686"></a>

## FAnimNextAnimGraphAnalyzer::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphAnalyzer.cpp, строка 20 · function

```
void FAnimNextAnimGraphAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 20–25

```
22 Объявляет — auto& Builder = Context.InterfaceBuilder;
24 Вызывает Builder.RouteEvent(RouteId_EvaluationProgram, "UAFAnimGraph", "EvaluationProgram")
```

<a id="sym-345687"></a>

## FAnimNextAnimGraphAnalyzer::OnEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphAnalyzer.cpp, строка 27 · function

```
bool FAnimNextAnimGraphAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 27–51

```
29 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FAnimNextAnimGraphAnalyzer"))
31 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(Provider);
33 Объявляет — const auto& EventData = Context.EventData;
34 Выбор ветви — switch (RouteId)
36   Ветка RouteId_EvaluationProgram
38     Объявляет — uint64 OuterObjectId = EventData.GetValue<uint64>("OuterObjectId");
39     Объявляет — uint64 GraphInstanceId = EventData.GetValue<uint64>("InstanceId");
40     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
41     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
43     Объявляет — TArrayView<const uint8> ProgramData = EventData.GetArrayView<uint8>("ProgramData");
45     Вызывает Provider.AppendEvaluationProgram(Context.EventTime.AsSeconds(Cycle), RecordingTime, OuterObjectId, GraphInstanceId, ProgramData)
46     Выходит из ближайшего цикла или switch — break;
50 Возвращает true
```

<a id="sym-345688"></a>

## FAnimNextAnimGraphAnalyzer::FAnimNextAnimGraphAnalyzer

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphAnalyzer.h, строка 13 · prototype

```
FAnimNextAnimGraphAnalyzer::FAnimNextAnimGraphAnalyzer(TraceServices::IAnalysisSession & InSession,FAnimNextAnimGraphProvider & InProvider)
```

[Разбор связанной реализации](symbols-0346.md#sym-345685)

<a id="sym-345689"></a>

## FAnimNextAnimGraphAnalyzer::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphAnalyzer.h, строка 15 · prototype

```
void FAnimNextAnimGraphAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0346.md#sym-345686)

<a id="sym-345690"></a>

## FAnimNextAnimGraphAnalyzer::OnAnalysisEnd

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphAnalyzer.h, строка 16 · function

```
void FAnimNextAnimGraphAnalyzer::OnAnalysisEnd()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-345691"></a>

## FAnimNextAnimGraphAnalyzer::OnEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphAnalyzer.h, строка 17 · prototype

```
bool FAnimNextAnimGraphAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0346.md#sym-345687)

<a id="sym-345692"></a>

## FAnimNextAnimGraphProvider::FAnimNextAnimGraphProvider

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.cpp, строка 15 · function

```
FAnimNextAnimGraphProvider::FAnimNextAnimGraphProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–18

```
16 Инициализирует — : Session(InSession)
17 Пустое тело функции.
```

<a id="sym-345693"></a>

## FAnimNextAnimGraphProvider::AppendEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.cpp, строка 20 · function

```
void FAnimNextAnimGraphProvider::AppendEvaluationProgram(double ProfileTime,double RecordingTime,uint64 OuterObjectId,uint64 GraphInstanceId,const TArrayView<const uint8> & ProgramData)
```

AST · строки 20–39

```
22 Вызывает EditAccessCheck()
24 Вызывает EvaluationGraphs.Add(OuterObjectId, GraphInstanceId)
26 Объявляет — const TSharedRef<FEvaluationProgramData>* Data = EvaluationProgramData.Find(GraphInstanceId);
27 Если (Data == nullptr)
29   Объявляет — TSharedRef<FEvaluationProgramData> NewData = MakeShared<FEvaluationProgramData>(Session);
30   Записывает в NewData->GraphInstanceId значение GraphInstanceId
31   Вызывает EvaluationProgramData.Add(GraphInstanceId, NewData)
32   Записывает в Data значение EvaluationProgramData.Find(GraphInstanceId)
35 Если (!ProgramData.IsEmpty())
37   Вызывает (*Data)->EvaluationProgramTimeline.AppendEvent(ProfileTime, TArray<uint8>(ProgramData))
```

<a id="sym-345694"></a>

## FAnimNextAnimGraphProvider::GetEvaluationProgramData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.cpp, строка 41 · function

```
const FEvaluationProgramData * FAnimNextAnimGraphProvider::GetEvaluationProgramData(uint64 GraphInstanceId) const
```

AST · строки 41–51

```
43 Вызывает ReadAccessCheck()
45 Объявляет — const TSharedRef<FEvaluationProgramData>* Data = EvaluationProgramData.Find(GraphInstanceId);
46 Если (Data)
48   Возвращает &**Data
50 Возвращает nullptr
```

<a id="sym-345695"></a>

## FAnimNextAnimGraphProvider::EnumerateEvaluationGraphs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.cpp, строка 54 · function

```
void FAnimNextAnimGraphProvider::EnumerateEvaluationGraphs(uint64 OuterObjectId,TFunctionRef<void (uint64 GraphInstanceId)> Callback) const
```

AST · строки 54–65

```
56 Вызывает ReadAccessCheck()
58 Объявляет — TArray<uint64> GraphIds;
59 Вызывает EvaluationGraphs.MultiFind(OuterObjectId, GraphIds)
61 Перебор — for (uint64 GraphId : GraphIds)
63   Вызывает Callback(GraphId)
```

<a id="sym-345696"></a>

## FEvaluationProgramData::FEvaluationProgramData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 21 · function

```
FEvaluationProgramData::FEvaluationProgramData(TraceServices::IAnalysisSession & Session)
```

AST · строки 21–26

```
22 Инициализирует — : GraphInstanceId(0), EvaluationProgramTimeline(Session.GetLinearAllocator( ))
25 Пустое тело функции.
```

<a id="sym-345697"></a>

## FAnimNextAnimGraphProvider::FAnimNextAnimGraphProvider

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 37 · prototype

```
FAnimNextAnimGraphProvider::FAnimNextAnimGraphProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0346.md#sym-345692)

<a id="sym-345698"></a>

## FAnimNextAnimGraphProvider::BeginRead

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 40 · function

```
void FAnimNextAnimGraphProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GAnimNextAnimGraphProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Lock.BeginRead(TraceServices::GAnimNextAnimGraphProviderLockState)
```

<a id="sym-345699"></a>

## FAnimNextAnimGraphProvider::EndRead

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 45 · function

```
void FAnimNextAnimGraphProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GAnimNextAnimGraphProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Lock.EndRead(TraceServices::GAnimNextAnimGraphProviderLockState)
```

<a id="sym-345700"></a>

## FAnimNextAnimGraphProvider::ReadAccessCheck

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 50 · function

```
void FAnimNextAnimGraphProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GAnimNextAnimGraphProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Lock.ReadAccessCheck(TraceServices::GAnimNextAnimGraphProviderLockState)
```

<a id="sym-345701"></a>

## FAnimNextAnimGraphProvider::BeginEdit

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 56 · function

```
void FAnimNextAnimGraphProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GAnimNextAnimGraphProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Lock.BeginWrite(TraceServices::GAnimNextAnimGraphProviderLockState)
```

<a id="sym-345702"></a>

## FAnimNextAnimGraphProvider::EndEdit

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 61 · function

```
void FAnimNextAnimGraphProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GAnimNextAnimGraphProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Lock.EndWrite(TraceServices::GAnimNextAnimGraphProviderLockState)
```

<a id="sym-345703"></a>

## FAnimNextAnimGraphProvider::EditAccessCheck

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 66 · function

```
void FAnimNextAnimGraphProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GAnimNextAnimGraphProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Lock.WriteAccessCheck(TraceServices::GAnimNextAnimGraphProviderLockState)
```

<a id="sym-345704"></a>

## FAnimNextAnimGraphProvider::GetEvaluationProgramData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 71 · prototype

```
const FEvaluationProgramData * FAnimNextAnimGraphProvider::GetEvaluationProgramData(uint64 GraphInstanceId) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345694)

<a id="sym-345705"></a>

## FAnimNextAnimGraphProvider::AppendEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 72 · prototype

```
void FAnimNextAnimGraphProvider::AppendEvaluationProgram(double ProfileTime,double RecordingTime,uint64 ObjectInstanceId,uint64 GraphInstanceId,const TArrayView<const uint8> & ProgramData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345693)

<a id="sym-345706"></a>

## FAnimNextAnimGraphProvider::EnumerateEvaluationGraphs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphProvider.h, строка 74 · prototype

```
void FAnimNextAnimGraphProvider::EnumerateEvaluationGraphs(uint64 OuterObjectId,TFunctionRef<void (uint64 GraphInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345695)

<a id="sym-345707"></a>

## FAnimNextAnimGraphTraceModule::GetModuleInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.cpp, строка 9 · function

```
void FAnimNextAnimGraphTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 9–13

```
11 Записывает в OutModuleInfo.Name значение ModuleName
12 Записывает в OutModuleInfo.DisplayName значение TEXT("UAFAnimGraph")
```

<a id="sym-345708"></a>

## FAnimNextAnimGraphTraceModule::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.cpp, строка 15 · function

```
void FAnimNextAnimGraphTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–21

```
17 Объявляет — TSharedPtr<FAnimNextAnimGraphProvider> AnimNextAnimGraphProvider = MakeShared<FAnimNextAnimGraphProvider>(InSession);
18 Вызывает InSession.AddProvider(FAnimNextAnimGraphProvider::ProviderName, AnimNextAnimGraphProvider)
20 Вызывает InSession.AddAnalyzer(new FAnimNextAnimGraphAnalyzer(InSession, *AnimNextAnimGraphProvider))
```

<a id="sym-345709"></a>

## FAnimNextAnimGraphTraceModule::GetLoggers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.cpp, строка 23 · function

```
void FAnimNextAnimGraphTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 23–26

```
25 Вызывает OutLoggers.Add(TEXT("UAFAnimGraph"))
```

<a id="sym-345710"></a>

## FAnimNextAnimGraphTraceModule::GenerateReports

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.cpp, строка 28 · function

```
void FAnimNextAnimGraphTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-345711"></a>

## FAnimNextAnimGraphTraceModule::GetModuleInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.h, строка 14 · prototype

```
void FAnimNextAnimGraphTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0346.md#sym-345707)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-345712"></a>

## FAnimNextAnimGraphTraceModule::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.h, строка 15 · prototype

```
void FAnimNextAnimGraphTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0346.md#sym-345708)

<a id="sym-345713"></a>

## FAnimNextAnimGraphTraceModule::GetLoggers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.h, строка 16 · prototype

```
void FAnimNextAnimGraphTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0346.md#sym-345709)

<a id="sym-345714"></a>

## FAnimNextAnimGraphTraceModule::GenerateReports

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.h, строка 17 · prototype

```
void FAnimNextAnimGraphTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0346.md#sym-345710)

<a id="sym-345715"></a>

## FAnimNextAnimGraphTraceModule::GetCommandLineArgument

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/AnimNextAnimGraphTraceModule.h, строка 18 · function

```
const TCHAR * FAnimNextAnimGraphTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "chooser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("chooser")
```

<a id="sym-345716"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 28 · function

```
FName UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 28–31

```
30 Возвращает FUAFAssetInstance::StaticStruct()->GetFName()
```

<a id="sym-345717"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 34 · function

```
FText UE::UAF::Editor::FEvaluationProgramTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "EvaluationProgramTrackName", "EvaluationProgram". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает NSLOCTEXT("RewindDebugger", "EvaluationProgramTrackName", "EvaluationProgram")
```

<a id="sym-345718"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 39 · function

```
void UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 39–42

```
41 Вызывает Types.Add({AnimNextModulesName, LOCTEXT("UAFSystems", "UAF Systems")})
```

<a id="sym-345719"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 44 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FEvaluationProgramTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 44–47

```
46 Возвращает MakeShared<FEvaluationProgramTrack>(InObjectId.GetMainId())
```

<a id="sym-345720"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 50 · function

```
UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack(uint64 InObjectId)
```

AST · строки 50–54

```
50 Инициализирует — : ObjectId(InObjectId)
53 Вызывает Initialize()
```

<a id="sym-345721"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 56 · function

```
UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack(uint64 InObjectId,uint64 InInstanceId)
```

AST · строки 56–61

```
56 Инициализирует — : ObjectId(InObjectId), InstanceId(InInstanceId)
60 Вызывает Initialize()
```

<a id="sym-345722"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::~FEvaluationProgramTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 64 · function

```
UE::UAF::Editor::FEvaluationProgramTrack::~FEvaluationProgramTrack()
```

AST · строки 64–70

```
66 Если (UEvaluationProgramDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get())
68   Вызывает DetailsObject->ClearFlags(RF_Standalone)
```

<a id="sym-345723"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::Initialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 72 · function

```
void UE::UAF::Editor::FEvaluationProgramTrack::Initialize()
```

AST · строки 72–83

```
74 Записывает в ExistenceRange значение MakeShared<SEventTimelineView::FTimelineEventData>()
75 Вызывает ExistenceRange->EventWindows.Add({0,0, GetDisplayNameInternal(), GetDisplayNameInternal(), FLinearColor(0.1f,0.15f,0.11f)})
77 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
78 Объявляет — FDetailsViewArgs DetailsViewArgs;
79 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
80 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
82 Вызывает InitializeDetailsObject()
```

<a id="sym-345724"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 85 · function

```
UEvaluationProgramDetailsObject * UE::UAF::Editor::FEvaluationProgramTrack::InitializeDetailsObject()
```

AST · строки 85–92

```
87 Объявляет — UEvaluationProgramDetailsObject* DetailsObject = NewObject<UEvaluationProgramDetailsObject>();
88 Вызывает DetailsObject->SetFlags(RF_Standalone)
89 Записывает в DetailsObjectWeakPtr значение MakeWeakObjectPtr(DetailsObject)
90 Вызывает DetailsView->SetObject(DetailsObject)
91 Возвращает DetailsObject
```

<a id="sym-345725"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 94 · function

```
bool UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal()
```

AST · строки 94–190

```
96 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEvaluationProgramTrack::UpdateInternal)
98 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
99 Объявляет — const TRange<double> ViewRange = RewindDebugger->GetCurrentViewRange();
101 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
103 Объявляет — bool bChanged = false;
105 Если (const FAnimNextAnimGraphProvider* AnimNextAnimGraphProvider = AnalysisSession->ReadProvider<FAnimNextAnimGraphProvider>("AnimNextAnimGraphProvider"))
107   Объявляет — double CurrentScrubTime = RewindDebugger->CurrentTraceTime();
109   Объявляет — UEvaluationProgramDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get();
110   Если (DetailsObject == nullptr)
113     Вызывает Initialize()
116   Объявляет — TraceServices::FProviderReadScopeLock AnimNextProviderReadScope(*AnimNextAnimGraphProvider);
118   Если (InstanceId == 0)
120     Вызывает AnimNextAnimGraphProvider->EnumerateEvaluationGraphs(ObjectId, [this](uint64 GraphId) { InstanceId = GraphId; })
126   Если (InstanceId != 0)
128     Если (const FEvaluationProgramData* Data = AnimNextAnimGraphProvider->GetEvaluationProgramData(InstanceId))
130       Если (PreviousScrubTime != CurrentScrubTime)
132         Записывает в PreviousScrubTime значение CurrentScrubTime
134         Объявляет — bool bFrameFound;
135         Объявляет — TraceServices::FFrame MarkerFrame;
137         Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
138         Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
139         Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentScrubTime, MarkerFrame)
142         Если (bFrameFound)
144           Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
145           Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
146           Вызывает Data->EvaluationProgramTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [DetailsObject, GameplayProvider](double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData) { FMemoryReader Reader(VariableData); FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider); static const FSerializableEvaluationProgram Defaults; FSerializableEvaluationProgram::StaticStruct()->SerializeItem(Archive, &DetailsObject->Program, &Defaults); return TraceServices::EEventEnumerate::Stop; })
189 Возвращает bChanged
```

<a id="sym-345726"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal::__anon12ab71460102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 121 · function

```
UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal::__anon12ab71460102(uint64 GraphId)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [this]
122 Записывает в InstanceId значение GraphId
```

<a id="sym-345727"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal::__anon12ab71460202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 147 · function

```
UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal::__anon12ab71460202(double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData)
```

Лямбда AST · строки 147–155

```
146 Захват лямбды — [DetailsObject, GameplayProvider]
148 Объявляет — FMemoryReader Reader(VariableData);
149 Объявляет — FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider);
151 Объявляет — static const FSerializableEvaluationProgram Defaults;
152 Вызывает FSerializableEvaluationProgram::StaticStruct()->SerializeItem(Archive, &DetailsObject->Program, &Defaults)
154 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-345728"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 192 · function

```
bool UE::UAF::Editor::FEvaluationProgramTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 192–217

```
196 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
197 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
199   Если (const FAnimNextAnimGraphProvider* AnimNextAnimGraphProvider = IRewindDebugger::Instance()->GetAnalysisSession()->ReadProvider<FAnimNextAnimGraphProvider>("AnimNextAnimGraphProvider"))
201     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimNextAnimGraphProvider);
202     Объявляет — uint64 InstanceId = 0;
203     Вызывает AnimNextAnimGraphProvider->EnumerateEvaluationGraphs(InObjectId.GetMainId(), [&InstanceId](uint64 GraphId) { InstanceId = GraphId; })
208     Если (const FEvaluationProgramData* Data = AnimNextAnimGraphProvider->GetEvaluationProgramData(InstanceId))
210       Возвращает Data->EvaluationProgramTimeline.GetEventCount() != 0
216 Возвращает false
```

<a id="sym-345729"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::HasDebugInfoInternal::__anon12ab71460302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.cpp, строка 204 · function

```
UE::UAF::Editor::FEvaluationProgramTrackCreator::HasDebugInfoInternal::__anon12ab71460302(uint64 GraphId)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [&InstanceId]
205 Записывает в InstanceId значение GraphId
```

<a id="sym-345730"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 30 · prototype

```
UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0346.md#sym-345720)

<a id="sym-345731"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 31 · prototype

```
UE::UAF::Editor::FEvaluationProgramTrack::FEvaluationProgramTrack(uint64 InObjectId,uint64 InstanceId)
```

[Разбор связанной реализации](symbols-0346.md#sym-345721)

<a id="sym-345732"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::~FEvaluationProgramTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 32 · prototype

```
UE::UAF::Editor::FEvaluationProgramTrack::~FEvaluationProgramTrack()
```

[Разбор связанной реализации](symbols-0346.md#sym-345722)

<a id="sym-345733"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::GetExistenceRange

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 34 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::UAF::Editor::FEvaluationProgramTrack::GetExistenceRange() const
```

AST · строки 34–34

```
34 Возвращает ExistenceRange
```

<a id="sym-345734"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 36 · prototype

```
bool UE::UAF::Editor::FEvaluationProgramTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0346.md#sym-345725)

<a id="sym-345735"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::GetDetailsViewInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 37 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FEvaluationProgramTrack::GetDetailsViewInternal()
```

AST · строки 37–37

```
37 Возвращает DetailsView
```

<a id="sym-345736"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::GetIconInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 39 · function

```
FSlateIcon UE::UAF::Editor::FEvaluationProgramTrack::GetIconInternal()
```

AST · строки 39–39

```
39 Возвращает Icon
```

<a id="sym-345737"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::GetNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 40 · function

```
FName UE::UAF::Editor::FEvaluationProgramTrack::GetNameInternal() const
```

AST · строки 40–40

```
40 Возвращает "AnimNextModule"
```

<a id="sym-345738"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 41 · prototype

```
FText UE::UAF::Editor::FEvaluationProgramTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345717)

<a id="sym-345739"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::GetObjectIdInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 42 · function

```
uint64 UE::UAF::Editor::FEvaluationProgramTrack::GetObjectIdInternal() const
```

AST · строки 42–42

```
42 Возвращает ObjectId
```

<a id="sym-345740"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::Initialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 44 · prototype

```
void UE::UAF::Editor::FEvaluationProgramTrack::Initialize()
```

[Разбор связанной реализации](symbols-0346.md#sym-345723)

<a id="sym-345741"></a>

## UE::UAF::Editor::FEvaluationProgramTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 45 · prototype

```
UEvaluationProgramDetailsObject * UE::UAF::Editor::FEvaluationProgramTrack::InitializeDetailsObject()
```

[Разбор связанной реализации](symbols-0346.md#sym-345724)

<a id="sym-345742"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 62 · prototype

```
FName UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345716)

<a id="sym-345743"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::GetNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 63 · function

```
FName UE::UAF::Editor::FEvaluationProgramTrackCreator::GetNameInternal() const
```

AST · строки 63–63

```
63 Возвращает "AnimNextModule"
```

<a id="sym-345744"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 64 · prototype

```
void UE::UAF::Editor::FEvaluationProgramTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345718)

<a id="sym-345745"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 65 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FEvaluationProgramTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345719)

<a id="sym-345746"></a>

## UE::UAF::Editor::FEvaluationProgramTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/EvaluationProgramTrack.h, строка 66 · prototype

```
bool UE::UAF::Editor::FEvaluationProgramTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345728)

<a id="sym-345747"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 28 · function

```
FName UE::UAF::Editor::FSequenceInfoTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 28–31

```
30 Возвращает UUAFComponent::StaticClass()->GetFName()
```

<a id="sym-345748"></a>

## UE::UAF::Editor::FSequenceInfoTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 34 · function

```
FText UE::UAF::Editor::FSequenceInfoTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "SequenceInfoTrackName", "SequenceInfo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает NSLOCTEXT("RewindDebugger", "SequenceInfoTrackName", "SequenceInfo")
```

<a id="sym-345749"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 39 · function

```
void UE::UAF::Editor::FSequenceInfoTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 39–42

```
41 Вызывает Types.Add({FSequenceInfoTrack::TrackName, LOCTEXT("AnimNextSequenceInfo", "AnimNextSequenceInfo")})
```

<a id="sym-345750"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 44 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FSequenceInfoTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 44–47

```
46 Возвращает MakeShared<FSequenceInfoTrack>(InObjectId.GetMainId())
```

<a id="sym-345751"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 50 · function

```
void UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 50–53

```
52 Пустое тело функции.
```

<a id="sym-345752"></a>

## UE::UAF::Editor::GenerateColorFromName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 57 · function

```
FLinearColor UE::UAF::Editor::GenerateColorFromName(FName Name)
```

AST · строки 57–63

```
59 Объявляет — constexpr uint8 Saturation = 255;
60 Объявляет — constexpr uint8 Luminosity = 255;
61 Объявляет — const uint8 Hue = static_cast<uint8>(GetTypeHash(Name.ToString())) * 157;
62 Возвращает FLinearColor::MakeFromHSV8(Hue, Saturation, Luminosity)
```

<a id="sym-345753"></a>

## UE::UAF::Editor::ExtractSequenceTraceInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 66 · function

```
const FAnimNextSequenceTraceInfo * UE::UAF::Editor::ExtractSequenceTraceInfo(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 66–75

```
68 Объявляет — void* StructData = nullptr;
69 Объявляет — FPropertyAccess::Result Result = StructPropertyHandle->GetValueData(StructData);
70 Если (Result != FPropertyAccess::Success)
71   Возвращает nullptr
73 Объявляет — const FAnimNextSequenceTraceInfo* SequenceInfo = static_cast<FAnimNextSequenceTraceInfo*>(StructData);
74 Возвращает SequenceInfo
```

<a id="sym-345754"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 77 · function

```
void UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 77–205

```
81 Если (FStructProperty* StructProperty = CastField<FStructProperty>(StructPropertyHandle->GetProperty()))
83   Если (StructProperty->Struct == FAnimNextSequenceTraceInfo::StaticStruct())
85     Объявляет — static const FColor TimelineBackground(0xFF575761);
86     Объявляет — static const FColor TimelineForeground(0xFFF59F00);
87     Объявляет — constexpr float TimelineWidth = 300.f;
88     Объявляет — constexpr float TimelineHeight = 20.f;
90     Объявляет — const FAnimNextSequenceTraceInfo* SequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
91     Если (SequenceInfo == nullptr)
92       Завершает вызов без значения
94     Объявляет — FString SequenceName = SequenceInfo->AnimSequence.IsValid() ? SequenceInfo->AnimSequence->GetName() : TEXT("NULL");
96     Объявляет — TSharedRef<SCanvas> TimelineCanvas = SNew(SCanvas) // Before playhead block + SCanvas::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Position(FVector2D::ZeroVector) .Size_Lambda( [=]() { const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FVector2D::ZeroVector; return FVector2D(TimelineWidth * UpdatedSequenceInfo->CalcAnimTimeRatio(), TimelineHeight); } ) [ SNew(SColorBlock) .Color(TimelineForeground) ] // After playhead block + SCanvas::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Position_Lambda([=]() { const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FVector2D::ZeroVector; return FVector2D(UpdatedSequenceInfo->CalcAnimTimeRatio() * TimelineWidth, 0.f); }) .Size_Lambda([=]() { const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FVector2D::ZeroVector; return FVector2D(TimelineWidth * (1.0f - UpdatedSequenceInfo->CalcAnimTimeRatio()), TimelineHeight); }) [ SNew(SColorBlock) .Color(TimelineBackground) ] // Time info + SCanvas::Slot() .Position(FVector2D(TimelineWidth, 0.f)) .Size(FVector2D(TimelineWidth, TimelineHeight)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([=]() { const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FText::FromString("NULL"); return FText::FromString( FString::Printf(TEXT("%.2fs (%.0f%%)"), UpdatedSequenceInfo->CurrentTimeSeconds, UpdatedSequenceInfo->CalcAnimTimeRatio() * 100.0f)); }) .Margin(FMargin(2.0f)) .Justification(ETextJustify::Left) ];
163     Если (SequenceInfo->DurationSeconds > 0.0f)
165       Перебор — for (auto Marker : SequenceInfo->SyncMarkers)
167         Объявляет — constexpr float MarkerHeight = 8.f;
168         Объявляет — constexpr float MarkerWidth = 4.0f;
169         Объявляет — float MarkerTimeRatio = Marker.Time / SequenceInfo->DurationSeconds;
171         Операция — TimelineCanvas->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Position(FVector2D((MarkerTimeRatio * TimelineWidth) - 0.5f * MarkerWidth, (0.5f * (TimelineHeight) + MarkerHeight))) .Size(FVector2D(MarkerWidth, MarkerHeight)) [ SNew(SColorBlock) .Color(GenerateColorFromName(Marker.Name)) .ToolTipText(FText::FromString(Marker.Name.ToString())) ]
185     Объявляет — TSharedPtr<IPropertyHandle> SequenceProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextSequenceTraceInfo, AnimSequence));
188     Операция — StructBuilder.AddCustomRow(LOCTEXT("FAnimNextSequenceTraceInfoRow", "FAnimNextSequenceTraceInfo")) .NameContent() [ SequenceProperty->CreatePropertyValueWidget() ] .ValueContent() [ TimelineCanvas ]
200 Вызывает StructPropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateLambda([] { UE_LOGF(LogTemp, Display, "PropertyChange"); }))
```

<a id="sym-345755"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 105 · function

```
UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0102()
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [=]
106 Объявляет — const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
107 Если (UpdatedSequenceInfo == nullptr)
108   Возвращает FVector2D::ZeroVector
109 Возвращает FVector2D(TimelineWidth * UpdatedSequenceInfo->CalcAnimTimeRatio(), TimelineHeight)
```

<a id="sym-345756"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 121 · function

```
UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0202()
```

Лямбда AST · строки 121–127

```
120 Захват лямбды — [=]
122 Объявляет — const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
123 Если (UpdatedSequenceInfo == nullptr)
124   Возвращает FVector2D::ZeroVector
126 Возвращает FVector2D(UpdatedSequenceInfo->CalcAnimTimeRatio() * TimelineWidth, 0.f)
```

<a id="sym-345757"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 129 · function

```
UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0302()
```

Лямбда AST · строки 129–135

```
128 Захват лямбды — [=]
130 Объявляет — const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
131 Если (UpdatedSequenceInfo == nullptr)
132   Возвращает FVector2D::ZeroVector
134 Возвращает FVector2D(TimelineWidth * (1.0f - UpdatedSequenceInfo->CalcAnimTimeRatio()), TimelineHeight)
```

<a id="sym-345758"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 150 · function

```
UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0402()
```

Лямбда AST · строки 150–156

```
149 Захват лямбды — [=]
151 Объявляет — const FAnimNextSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
152 Если (UpdatedSequenceInfo == nullptr)
153   Возвращает FText::FromString("NULL")
154 Возвращает FText::FromString( FString::Printf(TEXT("%.2fs (%.0f%%)"), UpdatedSequenceInfo->CurrentTimeSeconds, UpdatedSequenceInfo->CalcAnimTimeRatio() * 100.0f))
```

<a id="sym-345759"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 202 · function

```
UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren::__anon5b9af25b0502
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — []
203 Вызывает UE_LOGF(LogTemp, Display, "PropertyChange")
```

<a id="sym-345760"></a>

## UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 207 · function

```
UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack(uint64 InObjectId)
```

AST · строки 207–211

```
208 Инициализирует — : ObjectId(InObjectId)
210 Вызывает Initialize()
```

<a id="sym-345761"></a>

## UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 213 · function

```
UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack(uint64 InObjectId,uint64 InInstanceId)
```

AST · строки 213–218

```
214 Инициализирует — : ObjectId(InObjectId) , InstanceId(InInstanceId)
217 Вызывает Initialize()
```

<a id="sym-345762"></a>

## UE::UAF::Editor::FSequenceInfoTrack::~FSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 221 · function

```
UE::UAF::Editor::FSequenceInfoTrack::~FSequenceInfoTrack()
```

AST · строки 221–227

```
223 Если (USequenceInfoDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get())
225   Вызывает DetailsObject->ClearFlags(RF_Standalone)
```

<a id="sym-345763"></a>

## UE::UAF::Editor::FSequenceInfoTrack::Initialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 229 · function

```
void UE::UAF::Editor::FSequenceInfoTrack::Initialize()
```

AST · строки 229–240

```
231 Записывает в ExistenceRange значение MakeShared<SEventTimelineView::FTimelineEventData>()
232 Вызывает ExistenceRange->EventWindows.Add({0, 0, GetDisplayNameInternal(), GetDisplayNameInternal(), FLinearColor(0.1f, 0.15f, 0.11f)})
234 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
235 Объявляет — FDetailsViewArgs DetailsViewArgs;
236 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
237 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
239 Вызывает InitializeDetailsObject()
```

<a id="sym-345764"></a>

## UE::UAF::Editor::FSequenceInfoTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 242 · function

```
USequenceInfoDetailsObject * UE::UAF::Editor::FSequenceInfoTrack::InitializeDetailsObject()
```

AST · строки 242–249

```
244 Объявляет — USequenceInfoDetailsObject* DetailsObject = NewObject<USequenceInfoDetailsObject>();
245 Вызывает DetailsObject->SetFlags(RF_Standalone)
246 Записывает в DetailsObjectWeakPtr значение MakeWeakObjectPtr(DetailsObject)
247 Вызывает DetailsView->SetObject(DetailsObject)
248 Возвращает DetailsObject
```

<a id="sym-345765"></a>

## UE::UAF::Editor::FSequenceInfoTrack::RefreshSequenceInfoFromEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 251 · function

```
void UE::UAF::Editor::FSequenceInfoTrack::RefreshSequenceInfoFromEvaluationProgram(TArray<FAnimNextSequenceTraceInfo> & OutSequenceInfo,const FSerializableEvaluationProgram & Program)
```

AST · строки 251–277

```
254 Вызывает OutSequenceInfo.Reset()
255 Перебор — for (const FInstancedStruct& Task : Program.Tasks)
257   Если (Task.GetScriptStruct() == FAnimNextAnimSequenceKeyframeTask::StaticStruct())
259     Объявляет — const FAnimNextAnimSequenceKeyframeTask* SequenceTask = Task.GetPtr<FAnimNextAnimSequenceKeyframeTask>();
260     Объявляет — FAnimNextSequenceTraceInfo& TraceInfo = OutSequenceInfo.Emplace_GetRef();
261     Записывает в TraceInfo.AnimSequence значение SequenceTask->AnimSequence
262     Записывает в TraceInfo.CurrentTimeSeconds значение SequenceTask->SampleTime
264     Если (const UAnimSequence* AnimSequence = SequenceTask->AnimSequence.Get())
266       Записывает в TraceInfo.DurationSeconds значение AnimSequence->GetPlayLength()
269       Вызывает TraceInfo.SyncMarkers.Reserve(AnimSequence->AuthoredSyncMarkers.Num())
270       Перебор — for (auto Marker : AnimSequence->AuthoredSyncMarkers)
272         Вызывает TraceInfo.SyncMarkers.Emplace(Marker.Time, Marker.MarkerName)
```

<a id="sym-345766"></a>

## UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 279 · function

```
bool UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal()
```

AST · строки 279–354

```
281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSequenceInfoTrack::UpdateInternal)
283 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
285 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
287 Объявляет — bool bChanged = false;
289 Если (const FAnimNextAnimGraphProvider* AnimNextAnimGraphProvider = IRewindDebugger::Instance()->GetAnalysisSession()->ReadProvider< FAnimNextAnimGraphProvider>("AnimNextAnimGraphProvider"))
292   Объявляет — double CurrentScrubTime = IRewindDebugger::Instance()->CurrentTraceTime();
294   Объявляет — USequenceInfoDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get();
295   Если (DetailsObject == nullptr)
298     Вызывает Initialize()
301   Если (InstanceId == 0)
303     Вызывает AnimNextAnimGraphProvider->EnumerateEvaluationGraphs(ObjectId, [this](uint64 GraphId) { InstanceId = GraphId; })
309   Если (InstanceId != 0)
311     Объявляет — TraceServices::FProviderReadScopeLock AnimNextProviderReadScope(*AnimNextAnimGraphProvider);
312     Если (const FEvaluationProgramData* Data = AnimNextAnimGraphProvider->GetEvaluationProgramData(InstanceId))
314       Если (PreviousScrubTime != CurrentScrubTime)
316         Записывает в PreviousScrubTime значение CurrentScrubTime
318         Объявляет — bool bFrameFound;
319         Объявляет — TraceServices::FFrame MarkerFrame;
321         Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
322         Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
323         Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentScrubTime, MarkerFrame)
326         Если (bFrameFound)
328           Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
329           Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
331           Вызывает Data->EvaluationProgramTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [DetailsObject, GameplayProvider, this] ( double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData) { // Why do this if panel is not selected? FMemoryReader Reader(VariableData); FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider); static const FSerializableEvaluationProgram Defaults; FSerializableEvaluationProgram Program; FSerializableEvaluationProgram::StaticStruct()->SerializeItem( Archive, &Program, &Defaults); RefreshSequenceInfoFromEvaluationProgram( DetailsObject->SequenceTraceInfo, Program); DetailsView->ForceRefresh(); // We need to force refresh to get the sync markers to refresh. todo: how to handle without recreating UI? return TraceServices::EEventEnumerate::Stop; })
353 Возвращает bChanged
```

<a id="sym-345767"></a>

## UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal::__anon5b9af25b0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 304 · function

```
UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal::__anon5b9af25b0602(uint64 GraphId)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [this]
305 Записывает в InstanceId значение GraphId
```

<a id="sym-345768"></a>

## UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal::__anon5b9af25b0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 333 · function

```
UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal::__anon5b9af25b0702( double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData)
```

Лямбда AST · строки 333–346

```
332 Захват лямбды — [DetailsObject, GameplayProvider, this]
335 Объявляет — FMemoryReader Reader(VariableData);
336 Объявляет — FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider);
338 Объявляет — static const FSerializableEvaluationProgram Defaults;
339 Объявляет — FSerializableEvaluationProgram Program;
340 Вызывает FSerializableEvaluationProgram::StaticStruct()->SerializeItem( Archive, &Program, &Defaults)
342 Вызывает RefreshSequenceInfoFromEvaluationProgram( DetailsObject->SequenceTraceInfo, Program)
344 Вызывает DetailsView->ForceRefresh()
345 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-345769"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 356 · function

```
bool UE::UAF::Editor::FSequenceInfoTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 356–379

```
358 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
359 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
361   Если (const FAnimNextAnimGraphProvider* AnimNextAnimGraphProvider = IRewindDebugger::Instance()->GetAnalysisSession()->ReadProvider<FAnimNextAnimGraphProvider>("AnimNextAnimGraphProvider"))
363     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimNextAnimGraphProvider);
364     Объявляет — uint64 InstanceId = 0;
365     Вызывает AnimNextAnimGraphProvider->EnumerateEvaluationGraphs(InObjectId.GetMainId(), [&InstanceId](uint64 GraphId) { InstanceId = GraphId; })
370     Если (const FEvaluationProgramData* Data = AnimNextAnimGraphProvider->GetEvaluationProgramData(InstanceId))
372       Возвращает Data->EvaluationProgramTimeline.GetEventCount() != 0
378 Возвращает false
```

<a id="sym-345770"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::HasDebugInfoInternal::__anon5b9af25b0802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.cpp, строка 366 · function

```
UE::UAF::Editor::FSequenceInfoTrackCreator::HasDebugInfoInternal::__anon5b9af25b0802(uint64 GraphId)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [&InstanceId]
367 Записывает в InstanceId значение GraphId
```

<a id="sym-345771"></a>

## FAnimNextSequenceTraceInfo::CalcAnimTimeRatio

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 33 · function

```
float FAnimNextSequenceTraceInfo::CalcAnimTimeRatio() const
```

AST · строки 33–36

```
35 Возвращает DurationSeconds > 0.0f ? CurrentTimeSeconds / DurationSeconds : 0.0f
```

<a id="sym-345772"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 66 · prototype

```
void UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345751)

<a id="sym-345773"></a>

## UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 69 · prototype

```
void UE::UAF::Editor::FAnimNextSequenceTraceInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345754)

<a id="sym-345774"></a>

## UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 77 · prototype

```
UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0346.md#sym-345760)

<a id="sym-345775"></a>

## UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 78 · prototype

```
UE::UAF::Editor::FSequenceInfoTrack::FSequenceInfoTrack(uint64 InObjectId,uint64 InstanceId)
```

[Разбор связанной реализации](symbols-0346.md#sym-345761)

<a id="sym-345776"></a>

## UE::UAF::Editor::FSequenceInfoTrack::~FSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 79 · prototype

```
UE::UAF::Editor::FSequenceInfoTrack::~FSequenceInfoTrack()
```

[Разбор связанной реализации](symbols-0346.md#sym-345762)

<a id="sym-345777"></a>

## UE::UAF::Editor::FSequenceInfoTrack::GetExistenceRange

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 81 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::UAF::Editor::FSequenceInfoTrack::GetExistenceRange() const
```

AST · строки 81–81

```
81 Возвращает ExistenceRange
```

<a id="sym-345778"></a>

## UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 86 · prototype

```
bool UE::UAF::Editor::FSequenceInfoTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0346.md#sym-345766)

<a id="sym-345779"></a>

## UE::UAF::Editor::FSequenceInfoTrack::GetDetailsViewInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 87 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FSequenceInfoTrack::GetDetailsViewInternal()
```

AST · строки 87–87

```
87 Возвращает DetailsView
```

<a id="sym-345780"></a>

## UE::UAF::Editor::FSequenceInfoTrack::GetIconInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 89 · function

```
FSlateIcon UE::UAF::Editor::FSequenceInfoTrack::GetIconInternal()
```

AST · строки 89–89

```
89 Возвращает Icon
```

<a id="sym-345781"></a>

## UE::UAF::Editor::FSequenceInfoTrack::GetNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 90 · function

```
FName UE::UAF::Editor::FSequenceInfoTrack::GetNameInternal() const
```

AST · строки 90–90

```
90 Возвращает TrackName
```

<a id="sym-345782"></a>

## UE::UAF::Editor::FSequenceInfoTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 91 · prototype

```
FText UE::UAF::Editor::FSequenceInfoTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345748)

<a id="sym-345783"></a>

## UE::UAF::Editor::FSequenceInfoTrack::GetObjectIdInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 92 · function

```
uint64 UE::UAF::Editor::FSequenceInfoTrack::GetObjectIdInternal() const
```

AST · строки 92–92

```
92 Возвращает ObjectId
```

<a id="sym-345784"></a>

## UE::UAF::Editor::FSequenceInfoTrack::Initialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 94 · prototype

```
void UE::UAF::Editor::FSequenceInfoTrack::Initialize()
```

[Разбор связанной реализации](symbols-0346.md#sym-345763)

<a id="sym-345785"></a>

## UE::UAF::Editor::FSequenceInfoTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 95 · prototype

```
USequenceInfoDetailsObject * UE::UAF::Editor::FSequenceInfoTrack::InitializeDetailsObject()
```

[Разбор связанной реализации](symbols-0346.md#sym-345764)

<a id="sym-345786"></a>

## UE::UAF::Editor::FSequenceInfoTrack::RefreshSequenceInfoFromEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 97 · prototype

```
void UE::UAF::Editor::FSequenceInfoTrack::RefreshSequenceInfoFromEvaluationProgram(TArray<FAnimNextSequenceTraceInfo> & OutSequenceInfo,const FSerializableEvaluationProgram & Program)
```

[Разбор связанной реализации](symbols-0346.md#sym-345765)

<a id="sym-345787"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 114 · prototype

```
FName UE::UAF::Editor::FSequenceInfoTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345747)

<a id="sym-345788"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::GetNameInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 115 · function

```
FName UE::UAF::Editor::FSequenceInfoTrackCreator::GetNameInternal() const
```

AST · строки 115–115

```
115 Возвращает FSequenceInfoTrack::TrackName
```

<a id="sym-345789"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 116 · prototype

```
void UE::UAF::Editor::FSequenceInfoTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345749)

<a id="sym-345790"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 117 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FSequenceInfoTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345750)

<a id="sym-345791"></a>

## UE::UAF::Editor::FSequenceInfoTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/RewindDebugger/SequenceInfoTrack.h, строка 118 · prototype

```
bool UE::UAF::Editor::FSequenceInfoTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345769)

<a id="sym-345792"></a>

## UUAFAnimGraphEditorProjectSettings::PostInitProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Settings/UAFAnimGraphEditorProjectSettings.cpp, строка 10 · function

```
void UUAFAnimGraphEditorProjectSettings::PostInitProperties()
```

AST · строки 10–28

```
12 Вызывает Super::PostInitProperties()
14 Ветка препроцессора — #if WITH_EDITOR
15   Если (IsTemplate())
18     Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("UAF.MaxGraphUpdateLoopCount")))
20       Вызывает CVar->Set(MaxGraphUpdateLoopCount, ECVF_SetByProjectSetting)
22     Иначе
24       Вызывает UE_LOGF(LogAnimation, Error, "Could not find console variable UAF.MaxGraphUpdateLoopCount")
```

<a id="sym-345793"></a>

## UUAFAnimGraphEditorProjectSettings::PostEditChangeProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Settings/UAFAnimGraphEditorProjectSettings.cpp, строка 30 · function

```
void UUAFAnimGraphEditorProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 30–37

```
32 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
33 Если (PropertyChangedEvent.Property)
35   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-345794"></a>

## UUAFAnimGraphEditorProjectSettings::PostInitProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Settings/UAFAnimGraphEditorProjectSettings.h, строка 19 · prototype

```
void UUAFAnimGraphEditorProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0346.md#sym-345792)

<a id="sym-345795"></a>

## UUAFAnimGraphEditorProjectSettings::PostEditChangeProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Settings/UAFAnimGraphEditorProjectSettings.h, строка 20 · prototype

```
void UUAFAnimGraphEditorProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0346.md#sym-345793)

<a id="sym-345796"></a>

## UE::UAF::Editor::FTraitStackEditor::SetTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 29 · function

```
void UE::UAF::Editor::FTraitStackEditor::SetTraitData(const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor,const FTraitStackData & InTraitStackData)
```

AST · строки 29–38

```
31 Если (TSharedPtr<SDockTab> DockTab = InWorkspaceEditor->GetTabManager()->FindExistingLiveTab(FTabId(TraitEditorTabName)))
33   Если (TSharedPtr<STraitEditorView> TraitEditorView = StaticCastSharedPtr<STraitEditorView>(DockTab->GetContent().ToSharedPtr()))
35     Вызывает TraitEditorView->SetTraitData(InTraitStackData)
```

<a id="sym-345797"></a>

## UE::UAF::Editor::Private::FTraitStackDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 45 · function

```
UE::UAF::Editor::Private::FTraitStackDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTraitStackDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 45–55

```
49 Объявляет — TSharedRef<FTraitStackDragDropOp> Operation = MakeShared<FTraitStackDragDropOp>();
50 Записывает в Operation->WeakPropertyHandle значение InPropertyHandle
51 Записывает в Operation->DisplayName значение InDisplayName
52 Записывает в Operation->Size значение FVector2f(FMath::Min(InSize.X, 300.0f), InSize.Y)
53 Вызывает Operation->Construct()
54 Возвращает Operation
```

<a id="sym-345798"></a>

## UE::UAF::Editor::Private::FTraitStackDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 57 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::Private::FTraitStackDragDropOp::GetDefaultDecorator() const
```

AST · строки 57–90

```
59 Возвращает SNew(SBox) .WidthOverride(Size.X) .HeightOverride(Size.Y) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.White")) .BorderBackgroundColor(FStyleColors::Select.GetSpecifiedColor()) ] +SOverlay::Slot() .Padding(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Content() [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3.0f) [ SNew(STextBlock) .Text(DisplayName) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] ] ]
```

<a id="sym-345799"></a>

## UE::UAF::Editor::Private::STraitHeader::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 99 · function

```
UE::UAF::Editor::Private::STraitHeader::SLATE_BEGIN_ARGS(STraitHeader)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-345800"></a>

## UE::UAF::Editor::Private::STraitHeader::SLATE_END_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 101 · prototype

```
UE::UAF::Editor::Private::STraitHeader::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-345801"></a>

## UE::UAF::Editor::Private::STraitHeader::GetDropIndicatorBrush

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 106 · function

```
const FSlateBrush * UE::UAF::Editor::Private::STraitHeader::GetDropIndicatorBrush(EItemDropZone InItemDropZone)
```

AST · строки 106–115

```
108 Объявляет — const FTableRowStyle& TreeViewStyle = FAppStyle::GetWidgetStyle<FTableRowStyle>("DetailsView.TreeView.TableRow");
109 Выбор ветви — switch (InItemDropZone)
111   Ветка EItemDropZone::AboveItem
111     Возвращает &TreeViewStyle.DropIndicator_Above
112   Ветка EItemDropZone::BelowItem
112     Возвращает &TreeViewStyle.DropIndicator_Below
113   Ветка default
113     Возвращает nullptr
114 Операция — ;
```

<a id="sym-345802"></a>

## UE::UAF::Editor::Private::STraitHeader::OnPaint

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 117 · function

```
int32 UE::UAF::Editor::Private::STraitHeader::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 117–139

```
119 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
121 Если (ItemDropZone.IsSet())
124   Объявляет — const FSlateBrush* DropIndicatorBrush = GetDropIndicatorBrush(ItemDropZone.GetValue());
126   Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
137 Записывает в Geometry значение AllottedGeometry
138 Возвращает LayerId
```

<a id="sym-345803"></a>

## UE::UAF::Editor::Private::STraitHeader::ZoneFromPointerPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 142 · function

```
TOptional<EItemDropZone> UE::UAF::Editor::Private::STraitHeader::ZoneFromPointerPosition(UE::Slate::FDeprecateVector2DParameter LocalPointerPos,UE::Slate::FDeprecateVector2DParameter LocalSize)
```

AST · строки 142–157

```
144 Объявляет — const float ZoneBoundarySu = FMath::Clamp(LocalSize.Y * 0.25f, 3.0f, 10.0f);
145 Если (LocalPointerPos.Y < ZoneBoundarySu)
147   Возвращает EItemDropZone::AboveItem
149 Иначе
149   Если (LocalPointerPos.Y > LocalSize.Y - ZoneBoundarySu)
151     Возвращает EItemDropZone::BelowItem
153   Иначе
155     Возвращает TOptional<EItemDropZone>()
```

<a id="sym-345804"></a>

## UE::UAF::Editor::Private::STraitHeader::OnDragEnter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 159 · function

```
void UE::UAF::Editor::Private::STraitHeader::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 159–169

```
161 Объявляет — TSharedPtr<FTraitStackDragDropOp> DragOp = DragDropEvent.GetOperationAs<FTraitStackDragDropOp>();
162 Если (!DragOp.IsValid())
164   Завершает вызов без значения
167 Объявляет — const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
168 Записывает в ItemDropZone значение ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize())
```

<a id="sym-345805"></a>

## UE::UAF::Editor::Private::STraitHeader::OnDragLeave

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 171 · function

```
void UE::UAF::Editor::Private::STraitHeader::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

AST · строки 171–174

```
173 Записывает в ItemDropZone значение TOptional<EItemDropZone>()
```

<a id="sym-345806"></a>

## UE::UAF::Editor::Private::STraitHeader::OnDragOver

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 176 · function

```
FReply UE::UAF::Editor::Private::STraitHeader::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 176–194

```
178 Объявляет — TSharedPtr<FTraitStackDragDropOp> DragOp = DragDropEvent.GetOperationAs<FTraitStackDragDropOp>();
179 Если (!DragOp.IsValid())
181   Возвращает FReply::Unhandled()
184 Если (DragOp->WeakPropertyHandle == WeakPropertyHandle)
186   Вызывает ItemDropZone.Reset()
187   Возвращает FReply::Handled()
190 Объявляет — const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
191 Записывает в ItemDropZone значение ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize())
193 Возвращает FReply::Handled()
```

<a id="sym-345807"></a>

## UE::UAF::Editor::Private::STraitHeader::OnDrop

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 196 · function

```
FReply UE::UAF::Editor::Private::STraitHeader::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST с фрагментами · строки 196–292

```
198 Операция — ON_SCOPE_EXIT { ItemDropZone = TOptional<EItemDropZone>(); }
200 Объявляет — TSharedPtr<FTraitStackDragDropOp> DragOp = DragDropEvent.GetOperationAs<FTraitStackDragDropOp>();
201 Если (!DragOp.IsValid())
203   Возвращает FReply::Unhandled()
206 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get());
207 Если (Controller == nullptr)
209   Возвращает FReply::Unhandled()
212 Объявляет — TSharedPtr<IPropertyHandle> SourceHandle = DragOp->WeakPropertyHandle.Pin();
213 Объявляет — TSharedPtr<IPropertyHandle> TargetHandle = WeakPropertyHandle.Pin();
215 Если (!SourceHandle.IsValid() || !TargetHandle.IsValid())
217   Возвращает FReply::Unhandled()
220 Объявляет — TSharedPtr<IPropertyHandleStruct> SourceStructHandle = SourceHandle->AsStruct();
221 Объявляет — TSharedPtr<IPropertyHandleStruct> TargetStructHandle = TargetHandle->AsStruct();
222 Вызывает check(SourceStructHandle.IsValid() && TargetStructHandle.IsValid())
224 Объявляет — TSharedPtr<FStructOnScope> SourceStructData = SourceStructHandle->GetStructData();
225 Объявляет — TSharedPtr<FStructOnScope> TargetStructData = TargetStructHandle->GetStructData();
227 Объявляет — FRigVMControllerCompileBracketScope CompileBracketScope(Controller);
228 Вызывает Controller->OpenUndoBracket(LOCTEXT("ReorderTraitsTransaction", "Reorder Traits").ToString())
230 Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
232   Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
234     Объявляет — TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins();
235     Объявляет — URigVMPin* SourcePin = nullptr;
236     Объявляет — int32 SourcePinIndex = INDEX_NONE;
237     Перебор — for (URigVMPin* Pin : TraitPins)
239       Объявляет — TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance();
240       Если (TraitScope.IsValid())
242         Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
243         Если (VMTrait->GetTraitSharedDataStruct() == SourceStructData->GetStruct())
245           Записывает в SourcePin значение Pin
246           Записывает в SourcePinIndex значение Pin->GetPinIndex()
247           Выходит из ближайшего цикла или switch — break;
252     Если (SourcePin == nullptr)
254       Переходит к следующей итерации — continue;
257     Объявляет — int32 TargetPinIndex = INDEX_NONE;
258     Перебор — for (URigVMPin* Pin : TraitPins)
260       Объявляет — TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance();
261       Если (TraitScope.IsValid())
263         Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
264         Если (VMTrait->GetTraitSharedDataStruct() == TargetStructData->GetStruct())
266           Записывает в TargetPinIndex значение Pin->GetPinIndex()
268           Если (ItemDropZone.IsSet() && ItemDropZone.GetValue() == EItemDropZone::BelowItem)
270             Записывает в TargetPinIndex значение FMath::Max(0, TargetPinIndex + 1)
273           Если (SourcePinIndex != TargetPinIndex)
275             Объявляет — FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(true);
276             Вызывает Controller->SetTraitPinIndex(Node->GetModelNodeName(), SourcePin->GetFName(), TargetPinIndex, true, true)
277             Если (NodeLayout.IsValid())
279               Вызывает Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true)
282           Выходит из ближайшего цикла или switch — break;
289 Вызывает Controller->CloseUndoBracket()
291 Возвращает FReply::Handled()
```

<a id="sym-345808"></a>

## UE::UAF::Editor::Private::FStructFilter::FStructFilter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 305 · function

```
UE::UAF::Editor::Private::FStructFilter::FStructFilter(TConstArrayView<TWeakObjectPtr<UAnimNextEdGraphNode>> InNodes,ETraitMode InMode)
```

AST · строки 305–309

```
306 Инициализирует — : Nodes(InNodes) , Mode(InMode)
308 Пустое тело функции.
```

<a id="sym-345809"></a>

## UE::UAF::Editor::Private::FStructFilter::IsStructAllowed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 311 · function

```
bool UE::UAF::Editor::Private::FStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 311–360

```
313 Если (InStruct->HasMetaData(TEXT("Hidden")))
315   Возвращает false
318 Если (!InStruct->IsChildOf(FAnimNextTraitSharedData::StaticStruct()))
320   Возвращает false
323 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
324 Объявляет — const FTrait* Trait = TraitRegistry.Find(InStruct);
325 Если (Trait == nullptr)
327   Возвращает false
330 Если (Trait->GetTraitMode() != Mode)
332   Возвращает false
336 Если (InStruct->GetMetaData(TEXT("AllowDuplicates")) != TEXT("true"))
338   Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
340     Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
342       Объявляет — TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins();
343       Перебор — for (URigVMPin* Pin : TraitPins)
345         Объявляет — TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance();
346         Если (TraitScope.IsValid())
348           Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
349           Если (VMTrait->GetTraitSharedDataStruct() == InStruct)
351             Возвращает false
359 Возвращает true
```

<a id="sym-345810"></a>

## UE::UAF::Editor::Private::FStructFilter::IsUnloadedStructAllowed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 362 · function

```
bool UE::UAF::Editor::Private::FStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 362–365

```
364 Возвращает false
```

<a id="sym-345811"></a>

## UE::UAF::Editor::Private::SDragHandle::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 373 · function

```
UE::UAF::Editor::Private::SDragHandle::SLATE_BEGIN_ARGS(SDragHandle)
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-345812"></a>

## UE::UAF::Editor::Private::SDragHandle::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 375 · function

```
UE::UAF::Editor::Private::SDragHandle::SLATE_ARGUMENT(FText,DisplayName)
```

Границы Ctags · строки 375–414

```
381 Записывает в DisplayName значение InArgs._DisplayName
382 Записывает в WeakPropertyHandle значение InPropertyHandle
383 Записывает в WeakContainerWidget значение InContainerWidget
385 Операция — ChildSlot [ SNew(SHorizontalBox) .Cursor(EMouseCursor::GrabHand) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Visibility_Lambda([this]() { if( const TSharedPtr<SWidget> Widget = WeakContainerWidget.Pin()) { return Widget->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; } return EVisibility::Hidden; }) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.0f) [ SNew(STextBlock) .Text(DisplayName) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ]
```

<a id="sym-345813"></a>

## UE::UAF::Editor::Private::SDragHandle::SLATE_ARGUMENT::__anon64040dc50102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 395 · function

```
UE::UAF::Editor::Private::SDragHandle::SLATE_ARGUMENT::__anon64040dc50102()
```

Лямбда AST · строки 395–401

```
394 Захват лямбды — [this]
396 Если ( const TSharedPtr<SWidget> Widget = WeakContainerWidget.Pin())
398   Возвращает Widget->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
400 Возвращает EVisibility::Hidden
```

<a id="sym-345814"></a>

## UE::UAF::Editor::Private::SDragHandle::OnMouseButtonDown

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 416 · function

```
FReply UE::UAF::Editor::Private::SDragHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 416–424

```
418 Если (!MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
420   Возвращает FReply::Unhandled()
423 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-345815"></a>

## UE::UAF::Editor::Private::SDragHandle::OnDragDetected

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 426 · function

```
FReply UE::UAF::Editor::Private::SDragHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 426–447

```
428 Если (!MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
430   Возвращает FReply::Unhandled()
433 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
434 Если (!PropertyHandle.IsValid())
436   Возвращает FReply::Unhandled()
439 Объявляет — TSharedPtr<STraitHeader> ContainerWidget = WeakContainerWidget.Pin();
440 Если (!ContainerWidget.IsValid())
442   Возвращает FReply::Unhandled()
445 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = FTraitStackDragDropOp::New(PropertyHandle.ToSharedRef(), DisplayName, ContainerWidget->Geometry.GetLocalSize());
446 Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
```

<a id="sym-345816"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 454 · function

```
void UE::UAF::Editor::Private::STraitHeader::Construct(const FArguments & InArgs,IDetailCategoryBuilder & InCategory,IDetailPropertyRow & InPropertyRow,URigVMController * InController)
```

AST · строки 454–877

```
456 Записывает в WeakPropertyHandle значение InPropertyRow.GetPropertyHandle()
457 Записывает в WeakController значение InController
458 Записывает в Nodes значение InCategory.GetParentLayout().GetObjectsOfTypeBeingCustomized<UAnimNextEdGraphNode>()
460 Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = InPropertyRow.GetPropertyHandle()->AsStruct();
461 Вызывает check(StructHandle.IsValid())
463 Записывает в SharedDataStruct значение Cast<UScriptStruct>(StructHandle->GetStructData()->GetStruct())
464 Вызывает check(SharedDataStruct)
466 Объявляет — TSharedRef<Private::SDragHandle> HandleWidget = SNew(Private::SDragHandle, InPropertyRow.GetPropertyHandle().ToSharedRef(), SharedThis(this)) .DisplayName(InCategory.GetDisplayName());
470 Объявляет — TSharedRef<SWidget> Widget = SNew(SOverlay) .ToolTipText_Lambda([this]()->FText { if (const FTrait* Trait = FTraitRegistry::Get().Find(SharedDataStruct)) { static const FTextFormat EntryFormat(LOCTEXT("InterfaceListEntryFormat", "- {0}")); FTextBuilder TraitInfoText; TraitInfoText.AppendLine(SharedDataStruct->GetDisplayNameText()); TraitInfoText.AppendLine(FText::GetEmpty()); TraitInfoText.AppendLine(SharedDataStruct->GetToolTipText()); if (Trait->GetTraitInterfaces().Num() > 0) { TraitInfoText.AppendLine(FText::GetEmpty()); TraitInfoText.AppendLine(LOCTEXT("TraitInfoImplementedInterfaces", "Implements:")); for (const FTraitInterfaceUID& ImplementedInterfaceUID : Trait->GetTraitInterfaces()) { if (const ITraitInterface* ImplementedInterface = FTraitInterfaceRegistry::Get().Find(ImplementedInterfaceUID)) { TraitInfoText.AppendLineFormat(EntryFormat, ImplementedInterface->GetDisplayName()); } } } if (Trait->GetTraitRequiredInterfaces().Num() > 0) { TraitInfoText.AppendLine(FText::GetEmpty()); TraitInfoText.AppendLine(LOCTEXT("TraitInfoRequiredInterfaces", "Requires:").ToString()); for (const FTraitInterfaceUID& RequiredInterfaceUID : Trait->GetTraitRequiredInterfaces()) { if (const ITraitInterface* RequiredInterface = FTraitInterfaceRegistry::Get().Find(RequiredInterfaceUID)) { TraitInfoText.AppendLineFormat(EntryFormat, RequiredInterface->GetDisplayName()); } } } return TraitInfoText.ToText(); } return FText(); }) .Visibility(EVisibility::Visible) +SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ HandleWidget ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillContentWidth(1.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) .Visibility_Lambda([this]() -> EVisibility { if (FSourceCodeNavigation::CanNavigateToStruct(SharedDataStruct)) { return EVisibility::Visible; } return EVisibility::Collapsed; }) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this]() { if (SharedDataStruct) { FSourceCodeNavigation::NavigateToStruct(SharedDataStruct); } return FReply::Handled(); }) .ToolTipText(FText::Format(LOCTEXT("GoToCode_ToolTip", "Click to open the trait shared data source file in {0}"), FSourceCodeNavigation::GetSelectedSourceCodeIDE())) .ContentPadding(0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.OpenSourceLocation")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.AccentYellow")) .ToolTipText(LOCTEXT("DeprecatedWarning", "This trait is deprecated. Please remove, replace or upgrade it to remove this warning.")) .Visibility_Lambda([this]() { TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return EVisibility::Collapsed; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); return StructData.IsValid() && StructData->GetStruct() && StructData->GetStruct()->HasMetaData(TEXT("Deprecated")) ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSimpleComboButton) .HasDownArrow(true) .OnGetMenuContent_Lambda([this]() { constexpr bool bShouldCloseWindowAfterMenuSelection = true; FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr); MenuBuilder.AddSubMenu( LOCTEXT("AddLabel", "Add..."), LOCTEXT("AddTooltip", "Add a new trait after this one"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.StructFilter = MakeShared<FStructFilter>(Nodes, ETraitMode::Additive); InMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("AddTraitTransaction", "Add Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins(); int32 SourcePinIndex = INDEX_NONE; for (URigVMPin* Pin : TraitPins) { TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance(); if (TraitScope.IsValid()) { const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory(); if (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct()) { SourcePinIndex = Pin->GetPinIndex(); break; } } } FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, FMath::Min(SourcePinIndex + 1, Node->GetModelNode()->GetPins().Num()), true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } Controller->CloseUndoBracket(); })) ], FText::GetEmpty(), true); })); MenuBuilder.AddSubMenu( LOCTEXT("ReplaceLabel", "Replace..."), LOCTEXT("ReplaceTooltip", "Replace this trait with another"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { const FTraitRegistry& TraitRegistry = FTraitRegistry::Get(); const FTrait* Trait = TraitRegistry.Find(SharedDataStruct); check(Trait); FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.StructFilter = MakeShared<FStructFilter>(Nodes, Trait->GetTraitMode()); InMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("ReplaceTraitTransaction", "Replace Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins(); int32 SourcePinIndex = INDEX_NONE; FName SourcePinName = NAME_None; for (URigVMPin* Pin : TraitPins) { TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance(); if (TraitScope.IsValid()) { const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory(); if (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct()) { SourcePinIndex = Pin->GetPinIndex(); SourcePinName = Pin->GetFName(); break; } } } if (SourcePinIndex == INDEX_NONE || SourcePinName == NAME_None) { continue; } if (Controller->RemoveTraitByName(Node->GetModelNodeName(),SourcePinName, true, true)) { FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, SourcePinIndex, true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } } Controller->CloseUndoBracket(); })) ], FText::GetEmpty(), true); })); MenuBuilder.AddMenuEntry( LOCTEXT("RemoveLabel", "Remove"), LOCTEXT("RemoveTooltip", "Remove this trait"), FSlateIcon(), FExecuteAction::CreateLambda([this]() { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("RemoveTraitTransaction", "Remove Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { Controller->RemoveTraitByName(Node->GetModelNodeName(),StructData->GetStruct()->GetFName(), true, true); } } Controller->CloseUndoBracket(); })); TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (PropertyHandle.IsValid()) { TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); if (StructData.IsValid() && StructData->GetStruct() && StructData->GetStruct()->HasMetaData(TEXT("Deprecated"))) { const FTrait* Trait = FTraitRegistry::Get().Find(CastChecked<UScriptStruct>(StructData->GetStruct())); check(Trait); FRigVMStructUpgradeInfo UpgradeInfo = Trait->GetUpgradeInfo(); if (UpgradeInfo.IsValid()) { MenuBuilder.AddMenuEntry( LOCTEXT("UpgradeLabel", "Upgrade"), LOCTEXT("UpgradeTooltip", "Upgrade this trait"), FSlateIcon(), FExecuteAction::CreateLambda([this, UpgradeInfo = MoveTemp(UpgradeInfo)]() { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("UpgradeTraitTransaction", "Upgrade Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { Controller->UpgradeTraitByName(Node->GetModelNodeName(), StructData->GetStruct()->GetFName(), true, true); } } Controller->CloseUndoBracket(); })); } } } return MenuBuilder.MakeWidget(); }) ] ] ];
873 Операция — ChildSlot [ Widget ]
```

<a id="sym-345817"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 473 · function

```
FText UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50202()
```

Лямбда AST · строки 473–512

```
472 Захват лямбды — [this]
474 Если (const FTrait* Trait = FTraitRegistry::Get().Find(SharedDataStruct))
476   Объявляет — static const FTextFormat EntryFormat(LOCTEXT("InterfaceListEntryFormat", "- {0}"));
478   Объявляет — FTextBuilder TraitInfoText;
479   Вызывает TraitInfoText.AppendLine(SharedDataStruct->GetDisplayNameText())
480   Вызывает TraitInfoText.AppendLine(FText::GetEmpty())
481   Вызывает TraitInfoText.AppendLine(SharedDataStruct->GetToolTipText())
483   Если (Trait->GetTraitInterfaces().Num() > 0)
485     Вызывает TraitInfoText.AppendLine(FText::GetEmpty())
486     Вызывает TraitInfoText.AppendLine(LOCTEXT("TraitInfoImplementedInterfaces", "Implements:"))
487     Перебор — for (const FTraitInterfaceUID& ImplementedInterfaceUID : Trait->GetTraitInterfaces())
489       Если (const ITraitInterface* ImplementedInterface = FTraitInterfaceRegistry::Get().Find(ImplementedInterfaceUID))
491         Вызывает TraitInfoText.AppendLineFormat(EntryFormat, ImplementedInterface->GetDisplayName())
496   Если (Trait->GetTraitRequiredInterfaces().Num() > 0)
498     Вызывает TraitInfoText.AppendLine(FText::GetEmpty())
499     Вызывает TraitInfoText.AppendLine(LOCTEXT("TraitInfoRequiredInterfaces", "Requires:").ToString())
500     Перебор — for (const FTraitInterfaceUID& RequiredInterfaceUID : Trait->GetTraitRequiredInterfaces())
502       Если (const ITraitInterface* RequiredInterface = FTraitInterfaceRegistry::Get().Find(RequiredInterfaceUID))
504         Вызывает TraitInfoText.AppendLineFormat(EntryFormat, RequiredInterface->GetDisplayName())
509   Возвращает TraitInfoText.ToText()
511 Возвращает FText()
```

<a id="sym-345818"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 532 · function

```
EVisibility UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50302()
```

Лямбда AST · строки 532–538

```
531 Захват лямбды — [this]
533 Если (FSourceCodeNavigation::CanNavigateToStruct(SharedDataStruct))
535   Возвращает EVisibility::Visible
537 Возвращает EVisibility::Collapsed
```

<a id="sym-345819"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 543 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50402()
```

Лямбда AST · строки 543–549

```
542 Захват лямбды — [this]
544 Если (SharedDataStruct)
546   Вызывает FSourceCodeNavigation::NavigateToStruct(SharedDataStruct)
548 Возвращает FReply::Handled()
```

<a id="sym-345820"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 574 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50502()
```

Лямбда AST · строки 574–586

```
573 Захват лямбды — [this]
575 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
576 Если (!PropertyHandle.IsValid())
578   Возвращает EVisibility::Collapsed
581 Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct();
582 Вызывает check(StructHandle.IsValid())
584 Объявляет — TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData();
585 Возвращает StructData.IsValid() && StructData->GetStruct() && StructData->GetStruct()->HasMetaData(TEXT("Deprecated")) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-345821"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 595 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602()
```

Лямбда AST · строки 595–868

```
594 Захват лямбды — [this]
596 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
597 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
599 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddLabel", "Add..."), LOCTEXT("AddTooltip", "Add a new trait after this one"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.StructFilter = MakeShared<FStructFilter>(Nodes, ETraitMode::Additive); InMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("AddTraitTransaction", "Add Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins(); int32 SourcePinIndex = INDEX_NONE; for (URigVMPin* Pin : TraitPins) { TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance(); if (TraitScope.IsValid()) { const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory(); if (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct()) { SourcePinIndex = Pin->GetPinIndex(); break; } } } FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, FMath::Min(SourcePinIndex + 1, Node->GetModelNode()->GetPins().Num()), true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } Controller->CloseUndoBracket(); })) ], FText::GetEmpty(), true); }))
678 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ReplaceLabel", "Replace..."), LOCTEXT("ReplaceTooltip", "Replace this trait with another"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { const FTraitRegistry& TraitRegistry = FTraitRegistry::Get(); const FTrait* Trait = TraitRegistry.Find(SharedDataStruct); check(Trait); FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.StructFilter = MakeShared<FStructFilter>(Nodes, Trait->GetTraitMode()); InMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("ReplaceTraitTransaction", "Replace Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins(); int32 SourcePinIndex = INDEX_NONE; FName SourcePinName = NAME_None; for (URigVMPin* Pin : TraitPins) { TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance(); if (TraitScope.IsValid()) { const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory(); if (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct()) { SourcePinIndex = Pin->GetPinIndex(); SourcePinName = Pin->GetFName(); break; } } } if (SourcePinIndex == INDEX_NONE || SourcePinName == NAME_None) { continue; } if (Controller->RemoveTraitByName(Node->GetModelNodeName(),SourcePinName, true, true)) { FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, SourcePinIndex, true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } } Controller->CloseUndoBracket(); })) ], FText::GetEmpty(), true); }))
771 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveLabel", "Remove"), LOCTEXT("RemoveTooltip", "Remove this trait"), FSlateIcon(), FExecuteAction::CreateLambda([this]() { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("RemoveTraitTransaction", "Remove Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { Controller->RemoveTraitByName(Node->GetModelNodeName(),StructData->GetStruct()->GetFName(), true, true); } } Controller->CloseUndoBracket(); }))
810 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
811 Если (PropertyHandle.IsValid())
813   Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct();
814   Вызывает check(StructHandle.IsValid())
816   Объявляет — TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData();
817   Если (StructData.IsValid() && StructData->GetStruct() && StructData->GetStruct()->HasMetaData(TEXT("Deprecated")))
819     Объявляет — const FTrait* Trait = FTraitRegistry::Get().Find(CastChecked<UScriptStruct>(StructData->GetStruct()));
820     Вызывает check(Trait)
822     Объявляет — FRigVMStructUpgradeInfo UpgradeInfo = Trait->GetUpgradeInfo();
823     Если (UpgradeInfo.IsValid())
825       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UpgradeLabel", "Upgrade"), LOCTEXT("UpgradeTooltip", "Upgrade this trait"), FSlateIcon(), FExecuteAction::CreateLambda([this, UpgradeInfo = MoveTemp(UpgradeInfo)]() { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("UpgradeTraitTransaction", "Upgrade Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { Controller->UpgradeTraitByName(Node->GetModelNodeName(), StructData->GetStruct()->GetFName(), true, true); } } Controller->CloseUndoBracket(); }))
867 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-345822"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 603 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50702(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 603–676

```
602 Захват лямбды — [this]
604 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
606 Объявляет — FStructViewerInitializationOptions Options;
607 Записывает в Options.Mode значение EStructViewerMode::StructPicker
608 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
609 Записывает в Options.StructFilter значение MakeShared<FStructFilter>(Nodes, ETraitMode::Additive)
611 Вызывает InMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("AddTraitTransaction", "Add Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins(); int32 SourcePinIndex = INDEX_NONE; for (URigVMPin* Pin : TraitPins) { TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance(); if (TraitScope.IsValid()) { const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory(); if (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct()) { SourcePinIndex = Pin->GetPinIndex(); break; } } } FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, FMath::Min(SourcePinIndex + 1, Node->GetModelNode()->GetPins().Num()), true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } Controller->CloseUndoBracket(); })) ], FText::GetEmpty(), true)
```

<a id="sym-345823"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50702::__anon64040dc50802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 617 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50702::__anon64040dc50802(const UScriptStruct* InStruct)
```

Лямбда AST · строки 617–674

```
616 Захват лямбды — [this]
618 Вызывает FSlateApplication::Get().DismissAllMenus()
620 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get());
621 Если (Controller == nullptr)
623   Завершает вызов без значения
626 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
627 Если (!PropertyHandle.IsValid())
629   Завершает вызов без значения
632 Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct();
633 Вызывает check(StructHandle.IsValid())
635 Объявляет — TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData();
637 Объявляет — TInstancedStruct<FAnimNextTraitSharedData> Defaults;
638 Вызывает Defaults.InitializeAsScriptStruct(InStruct)
640 Объявляет — FRigVMControllerCompileBracketScope CompileBracketScope(Controller);
641 Вызывает Controller->OpenUndoBracket(LOCTEXT("AddTraitTransaction", "Add Trait").ToString())
643 Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
645   Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
647     Объявляет — TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins();
648     Объявляет — int32 SourcePinIndex = INDEX_NONE;
649     Перебор — for (URigVMPin* Pin : TraitPins)
651       Объявляет — TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance();
652       Если (TraitScope.IsValid())
654         Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
655         Если (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct())
657           Записывает в SourcePinIndex значение Pin->GetPinIndex()
658           Выходит из ближайшего цикла или switch — break;
663     Объявляет — FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, FMath::Min(SourcePinIndex + 1, Node->GetModelNode()->GetPins().Num()), true, true);
664     Если (NewTrait != NAME_None)
666       Объявляет — FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout();
667       Вызывает UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout)
668       Вызывает Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true)
673 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-345824"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 682 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50902(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 682–769

```
681 Захват лямбды — [this]
683 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
684 Объявляет — const FTrait* Trait = TraitRegistry.Find(SharedDataStruct);
685 Вызывает check(Trait)
687 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
689 Объявляет — FStructViewerInitializationOptions Options;
690 Записывает в Options.Mode значение EStructViewerMode::StructPicker
691 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
692 Записывает в Options.StructFilter значение MakeShared<FStructFilter>(Nodes, Trait->GetTraitMode())
694 Вызывает InMenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get()); if (Controller == nullptr) { return; } TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin(); if (!PropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct(); check(StructHandle.IsValid()); TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData(); TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("ReplaceTraitTransaction", "Replace Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins(); int32 SourcePinIndex = INDEX_NONE; FName SourcePinName = NAME_None; for (URigVMPin* Pin : TraitPins) { TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance(); if (TraitScope.IsValid()) { const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory(); if (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct()) { SourcePinIndex = Pin->GetPinIndex(); SourcePinName = Pin->GetFName(); break; } } } if (SourcePinIndex == INDEX_NONE || SourcePinName == NAME_None) { continue; } if (Controller->RemoveTraitByName(Node->GetModelNodeName(),SourcePinName, true, true)) { FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, SourcePinIndex, true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } } Controller->CloseUndoBracket(); })) ], FText::GetEmpty(), true)
```

<a id="sym-345825"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50902::__anon64040dc50a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 700 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50902::__anon64040dc50a02(const UScriptStruct* InStruct)
```

Лямбда AST · строки 700–767

```
699 Захват лямбды — [this]
701 Вызывает FSlateApplication::Get().DismissAllMenus()
703 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get());
704 Если (Controller == nullptr)
706   Завершает вызов без значения
709 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
710 Если (!PropertyHandle.IsValid())
712   Завершает вызов без значения
715 Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct();
716 Вызывает check(StructHandle.IsValid())
718 Объявляет — TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData();
720 Объявляет — TInstancedStruct<FAnimNextTraitSharedData> Defaults;
721 Вызывает Defaults.InitializeAsScriptStruct(InStruct)
723 Объявляет — FRigVMControllerCompileBracketScope CompileBracketScope(Controller);
724 Вызывает Controller->OpenUndoBracket(LOCTEXT("ReplaceTraitTransaction", "Replace Trait").ToString())
726 Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
728   Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
730     Объявляет — TArray<URigVMPin*> TraitPins = Node->GetModelNode()->GetTraitPins();
731     Объявляет — int32 SourcePinIndex = INDEX_NONE;
732     Объявляет — FName SourcePinName = NAME_None;
733     Перебор — for (URigVMPin* Pin : TraitPins)
735       Объявляет — TSharedPtr<FStructOnScope> TraitScope = Pin->GetTraitInstance();
736       Если (TraitScope.IsValid())
738         Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
739         Если (VMTrait->GetTraitSharedDataStruct() == StructData->GetStruct())
741           Записывает в SourcePinIndex значение Pin->GetPinIndex()
742           Записывает в SourcePinName значение Pin->GetFName()
743           Выходит из ближайшего цикла или switch — break;
748     Если (SourcePinIndex == INDEX_NONE || SourcePinName == NAME_None)
750       Переходит к следующей итерации — continue;
753     Если (Controller->RemoveTraitByName(Node->GetModelNodeName(),SourcePinName, true, true))
755       Объявляет — FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, SourcePinIndex, true, true);
756       Если (NewTrait != NAME_None)
758         Объявляет — FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout();
759         Вызывает UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout)
760         Вызывает Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true)
766 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-345826"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50b02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 776 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50b02()
```

Лямбда AST · строки 776–808

```
775 Захват лямбды — [this]
777 Вызывает FSlateApplication::Get().DismissAllMenus()
779 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get());
780 Если (Controller == nullptr)
782   Завершает вызов без значения
785 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
786 Если (!PropertyHandle.IsValid())
788   Завершает вызов без значения
791 Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct();
792 Вызывает check(StructHandle.IsValid())
794 Объявляет — TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData();
796 Объявляет — FRigVMControllerCompileBracketScope CompileBracketScope(Controller);
797 Вызывает Controller->OpenUndoBracket(LOCTEXT("RemoveTraitTransaction", "Remove Trait").ToString())
799 Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
801   Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
803     Вызывает Controller->RemoveTraitByName(Node->GetModelNodeName(),StructData->GetStruct()->GetFName(), true, true)
807 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-345827"></a>

## UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50c02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 830 · function

```
UE::UAF::Editor::Private::STraitHeader::Construct::__anon64040dc50602::__anon64040dc50c02()
```

Лямбда AST · строки 830–862

```
829 Захват лямбды — [this, UpgradeInfo = MoveTemp(UpgradeInfo)]
831 Вызывает FSlateApplication::Get().DismissAllMenus()
833 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(WeakController.Get());
834 Если (Controller == nullptr)
836   Завершает вызов без значения
839 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = WeakPropertyHandle.Pin();
840 Если (!PropertyHandle.IsValid())
842   Завершает вызов без значения
845 Объявляет — TSharedPtr<IPropertyHandleStruct> StructHandle = PropertyHandle->AsStruct();
846 Вызывает check(StructHandle.IsValid())
848 Объявляет — TSharedPtr<FStructOnScope> StructData = StructHandle->GetStructData();
850 Объявляет — FRigVMControllerCompileBracketScope CompileBracketScope(Controller);
851 Вызывает Controller->OpenUndoBracket(LOCTEXT("UpgradeTraitTransaction", "Upgrade Trait").ToString())
853 Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
855   Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
857     Вызывает Controller->UpgradeTraitByName(Node->GetModelNodeName(), StructData->GetStruct()->GetFName(), true, true)
861 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-345828"></a>

## UE::UAF::Editor::FTraitStackEditor::CreateTraitHeaderWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 880 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitStackEditor::CreateTraitHeaderWidget(IDetailCategoryBuilder & InCategory,IDetailPropertyRow & InPropertyRow,URigVMController * InController)
```

Возвращает результат SNew с аргументами Private::STraitHeader, InCategory, InPropertyRow, InController. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает SNew(Private::STraitHeader, InCategory, InPropertyRow, InController)
```

<a id="sym-345829"></a>

## UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 885 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget(IDetailCategoryBuilder & InCategory,URigVMController * InController)
```

AST · строки 885–964

```
887 Объявляет — TArray<TWeakObjectPtr<UAnimNextEdGraphNode>> Nodes = InCategory.GetParentLayout().GetObjectsOfTypeBeingCustomized<UAnimNextEdGraphNode>();
889 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddTrait", "Add Trait")) .ToolTipText(LOCTEXT("AddTraitTooltip", "Add a new trait to this node")) .OnGetMenuContent_Lambda([Nodes = MoveTemp(Nodes), InController]() { ETraitMode Mode = ETraitMode::Additive; bool bAreAllNodesEmpty = true; for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { bAreAllNodesEmpty &= (Node->GetModelNode()->GetTraitPins().Num() == 0); } } if (bAreAllNodesEmpty) { Mode = ETraitMode::Base; } FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.StructFilter = MakeShared<Private::FStructFilter>(Nodes, Mode); return SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([InController, &Nodes](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(InController); if (Controller == nullptr) { return; } TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("AddTraitTransaction", "Add Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, Node->GetModelNode()->GetPins().Num(), true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } Controller->CloseUndoBracket(); })) ]; }) ]
```

<a id="sym-345830"></a>

## UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget::__anon64040dc50d02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 900 · function

```
UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget::__anon64040dc50d02()
```

Лямбда AST · строки 900–962

```
899 Захват лямбды — [Nodes = MoveTemp(Nodes), InController]
901 Объявляет — ETraitMode Mode = ETraitMode::Additive;
902 Объявляет — bool bAreAllNodesEmpty = true;
904 Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
906   Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
909     Обновляет bAreAllNodesEmpty операцией &= с (Node->GetModelNode()->GetTraitPins().Num() == 0)
913 Если (bAreAllNodesEmpty)
915   Записывает в Mode значение ETraitMode::Base
918 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
920 Объявляет — FStructViewerInitializationOptions Options;
921 Записывает в Options.Mode значение EStructViewerMode::StructPicker
922 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
923 Записывает в Options.StructFilter значение MakeShared<Private::FStructFilter>(Nodes, Mode)
925 Возвращает SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([InController, &Nodes](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); UAnimNextController* Controller = Cast<UAnimNextController>(InController); if (Controller == nullptr) { return; } TInstancedStruct<FAnimNextTraitSharedData> Defaults; Defaults.InitializeAsScriptStruct(InStruct); FRigVMControllerCompileBracketScope CompileBracketScope(Controller); Controller->OpenUndoBracket(LOCTEXT("AddTraitTransaction", "Add Trait").ToString()); for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes) { if (UAnimNextEdGraphNode* Node = WeakNode.Get()) { FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, Node->GetModelNode()->GetPins().Num(), true, true); if (NewTrait != NAME_None) { FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout(); UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout); Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true); } } } Controller->CloseUndoBracket(); })) ]
```

<a id="sym-345831"></a>

## UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget::__anon64040dc50d02::__anon64040dc50e02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.cpp, строка 930 · function

```
UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget::__anon64040dc50d02::__anon64040dc50e02(const UScriptStruct* InStruct)
```

Лямбда AST · строки 930–960

```
929 Захват лямбды — [InController, &Nodes]
931 Вызывает FSlateApplication::Get().DismissAllMenus()
933 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(InController);
934 Если (Controller == nullptr)
936   Завершает вызов без значения
939 Объявляет — TInstancedStruct<FAnimNextTraitSharedData> Defaults;
940 Вызывает Defaults.InitializeAsScriptStruct(InStruct)
942 Объявляет — FRigVMControllerCompileBracketScope CompileBracketScope(Controller);
943 Вызывает Controller->OpenUndoBracket(LOCTEXT("AddTraitTransaction", "Add Trait").ToString())
945 Перебор — for (TWeakObjectPtr<UAnimNextEdGraphNode> WeakNode : Nodes)
947   Если (UAnimNextEdGraphNode* Node = WeakNode.Get())
949     Объявляет — FName NewTrait = Controller->AddTraitStruct(CastChecked<URigVMUnitNode>(Node->GetModelNode()), Defaults, Node->GetModelNode()->GetPins().Num(), true, true);
950     Если (NewTrait != NAME_None)
952       Объявляет — FRigVMNodeLayout NodeLayout = Node->GetModelNode()->GetNodeLayout();
953       Вызывает UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(InStruct, NodeLayout)
954       Вызывает Controller->SetNodeLayout(Node->GetModelNodeName(), NodeLayout, true, true)
959 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-345832"></a>

## UE::UAF::Editor::FTraitStackEditor::SetTraitData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.h, строка 19 · prototype

```
void UE::UAF::Editor::FTraitStackEditor::SetTraitData(const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor,const FTraitStackData & InTraitStackData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345796)

Комментарий исходника

```
ITraitStackEditor interface
```

<a id="sym-345833"></a>

## UE::UAF::Editor::FTraitStackEditor::CreateTraitHeaderWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitStackEditor::CreateTraitHeaderWidget(IDetailCategoryBuilder & InCategory,IDetailPropertyRow & InPropertyRow,URigVMController * InController)
```

[Разбор связанной реализации](symbols-0346.md#sym-345828)

<a id="sym-345834"></a>

## UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/TraitStackEditor.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FTraitStackEditor::CreateTraitStackHeaderWidget(IDetailCategoryBuilder & InCategory,URigVMController * InController)
```

[Разбор связанной реализации](symbols-0346.md#sym-345829)

<a id="sym-345835"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 29 · function

```
void UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 29–40

```
31 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-345836"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 42 · function

```
void UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 42–215

```
44 Записывает в PropertyHandle значение InPropertyHandle
45 Записывает в FunctionPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextCallFunctionSharedData, Function))
46 Объявляет — IDetailPropertyRow& PropertyRow = InChildBuilder.AddProperty(FunctionPropertyHandle.ToSharedRef());
48 Объявляет — TSharedPtr<IPropertyHandle> CallSitePropertyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextCallFunctionSharedData, CallSite));
49 Вызывает InChildBuilder.AddProperty(CallSitePropertyHandle.ToSharedRef())
51 Записывает в FunctionHeaderPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextCallFunctionSharedData, FunctionHeader))
52 Вызывает InChildBuilder.AddProperty(FunctionHeaderPropertyHandle.ToSharedRef()) .Visibility(EVisibility::Collapsed)
55 Записывает в FunctionEventPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextCallFunctionSharedData, FunctionEvent))
56 Вызывает InChildBuilder.AddProperty(FunctionEventPropertyHandle.ToSharedRef()) .Visibility(EVisibility::Collapsed)
59 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects = InCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
60 Объявляет — URigVMEdGraphNode* EdGraphNode = Objects.Num() ? Cast<URigVMEdGraphNode>(Objects[0].Get()) : nullptr;
61 Объявляет — UUAFRigVMAsset* CurrentAsset = nullptr;
62 Объявляет — URigVMController* Controller = nullptr;
63 Если (EdGraphNode != nullptr)
65   Записывает в CurrentAsset значение EdGraphNode->GetTypedOuter<UUAFRigVMAsset>()
66   Записывает в Controller значение EdGraphNode->GetController()
69 Объявляет — auto OnFunctionPicked = [this, WeakController = TWeakObjectPtr<URigVMController>(Controller)](const FRigVMGraphFunctionHeader& InFunctionHeader) { URigVMController* Controller = WeakController.Get(); if(Controller == nullptr) { return; } FRigVMControllerCompileBracketScope CompileScope(Controller); FScopedTransaction Transaction(LOCTEXT("SetFunctionTransaction", "Set Function")); // Update function event & header from function name FunctionPropertyHandle->SetValue(InFunctionHeader.IsValid() ? InFunctionHeader.Name : NAME_None); FunctionEventPropertyHandle->SetValue(InFunctionHeader.IsValid() ? FName(*UncookedOnly::FUtils::MakeFunctionWrapperEventName(InFunctionHeader.Name)): NAME_None); FunctionHeaderPropertyHandle->NotifyPreChange(); FunctionHeaderPropertyHandle->EnumerateRawData([&InFunctionHeader](void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { FRigVMGraphFunctionHeader* FunctionHeader = static_cast<FRigVMGraphFunctionHeader*>(InRawData); if(InFunctionHeader.IsValid()) { *FunctionHeader = InFunctionHeader; } else { *FunctionHeader = FRigVMGraphFunctionHeader(); } return true; }); FunctionHeaderPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); FunctionHeaderPropertyHandle->NotifyFinishedChangingProperties(); };
102 Операция — PropertyRow.CustomWidget() .NameContent() [ FunctionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SRigVMFunctionPicker) .CurrentAsset(FAssetData(CurrentAsset)) .FunctionName_Lambda([this]() { bool bMultipleValues = false; TOptional<FRigVMGraphFunctionHeader> Header; PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FAnimNextCallFunctionSharedData* SharedData = static_cast<const FAnimNextCallFunctionSharedData*>(InRawData); if(!Header.IsSet()) { Header = SharedData->FunctionHeader; } else if(Header.GetValue() != SharedData->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } return true; }); if(bMultipleValues) { return LOCTEXT("MultipleValuesLabel", "Multiple Values"); } else if(Header.IsSet() && Header.GetValue().IsValid()) { return FText::FromName(Header.GetValue().Name); } return LOCTEXT("NoFunctionSelectedLabel", "None"); }) .FunctionToolTip_Lambda([this]() { bool bMultipleValues = false; TOptional<FRigVMGraphFunctionHeader> Header; PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FAnimNextCallFunctionSharedData* SharedData = static_cast<const FAnimNextCallFunctionSharedData*>(InRawData); if(!Header.IsSet()) { Header = SharedData->FunctionHeader; } else if(Header.GetValue() != SharedData->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } return true; }); if(bMultipleValues) { return LOCTEXT("MultipleValuesLabel", "Multiple Values"); } else if(Header.IsSet() && Header.GetValue().IsValid()) { static const FTextFormat ToolTipFormat(LOCTEXT("FunctionToolTipFormat", "{0}\n{1}")); return Header.GetValue().Description.Len() > 0 ? FText::FromString(Header.GetValue().Description) : FText::Format(ToolTipFormat, FText::FromString(Header.GetValue().LibraryPointer.GetFunctionName()), FText::FromString(Header.GetValue().LibraryPointer.GetLibraryNodePath())); } return LOCTEXT("NoFunctionSelectedLabel", "None"); }) .OnRigVMFunctionPicked_Lambda(OnFunctionPicked) .OnNewFunction_Lambda([this, CurrentAsset, WeakController = TWeakObjectPtr<URigVMController>(Controller), OnFunctionPicked]() { URigVMController* Controller = WeakController.Get(); if(Controller == nullptr) { return; } UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(CurrentAsset); URigVMLibraryNode* NewFunction = nullptr; { FRigVMControllerCompileBracketScope CompileScope(Controller); FScopedTransaction Transaction(LOCTEXT("AddFunctionTransaction", "Add Function")); NewFunction = EditorData->AddFunction(TEXT("NewFunction"), true, true, true); if(NewFunction == nullptr) { return; } const FRigVMGraphFunctionData* FunctionData = EditorData->GraphFunctionStore.FindFunction(NewFunction->GetFunctionIdentifier()); if(FunctionData == nullptr) { return; } // Set our function OnFunctionPicked(FunctionData->Header); } // Open the new function's graph UE::Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::LoadModuleChecked<UE::Workspace::IWorkspaceEditorModule>("WorkspaceEditor"); if(UE::Workspace::IWorkspaceEditor* WorkspaceEditor = WorkspaceEditorModule.OpenWorkspaceForObject(CurrentAsset, UE::Workspace::EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass())) { UObject* EditorObject = EditorData->GetEditorObjectForRigVMGraph(NewFunction->GetContainedGraph()); WorkspaceEditor->OpenObjects({EditorObject}); } }) ]
```

<a id="sym-345837"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 70 · function

```
UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70102(const FRigVMGraphFunctionHeader& InFunctionHeader)
```

Лямбда AST · строки 70–100

```
69 Захват лямбды — [this, WeakController = TWeakObjectPtr<URigVMController>(Controller)]
71 Объявляет — URigVMController* Controller = WeakController.Get();
72 Если (Controller == nullptr)
74   Завершает вызов без значения
77 Объявляет — FRigVMControllerCompileBracketScope CompileScope(Controller);
78 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetFunctionTransaction", "Set Function"));
81 Вызывает FunctionPropertyHandle->SetValue(InFunctionHeader.IsValid() ? InFunctionHeader.Name : NAME_None)
82 Вызывает FunctionEventPropertyHandle->SetValue(InFunctionHeader.IsValid() ? FName(*UncookedOnly::FUtils::MakeFunctionWrapperEventName(InFunctionHeader.Name)): NAME_None)
84 Вызывает FunctionHeaderPropertyHandle->NotifyPreChange()
85 Вызывает FunctionHeaderPropertyHandle->EnumerateRawData([&InFunctionHeader](void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { FRigVMGraphFunctionHeader* FunctionHeader = static_cast<FRigVMGraphFunctionHeader*>(InRawData); if(InFunctionHeader.IsValid()) { *FunctionHeader = InFunctionHeader; } else { *FunctionHeader = FRigVMGraphFunctionHeader(); } return true; })
98 Вызывает FunctionHeaderPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
99 Вызывает FunctionHeaderPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-345838"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70102::__anondb3961e70202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 86 · function

```
UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70102::__anondb3961e70202(void* InRawData, const int32 InDataIndex, const int32 InNumDatas)
```

Лямбда AST · строки 86–97

```
85 Захват лямбды — [&InFunctionHeader]
87 Объявляет — FRigVMGraphFunctionHeader* FunctionHeader = static_cast<FRigVMGraphFunctionHeader*>(InRawData);
88 Если (InFunctionHeader.IsValid())
90   Записывает в *FunctionHeader значение InFunctionHeader
92 Иначе
94   Записывает в *FunctionHeader значение FRigVMGraphFunctionHeader()
96 Возвращает true
```

<a id="sym-345839"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 112 · function

```
UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70302()
```

Лямбда AST · строки 112–140

```
111 Захват лямбды — [this]
113 Объявляет — bool bMultipleValues = false;
114 Объявляет — TOptional<FRigVMGraphFunctionHeader> Header;
115 Вызывает PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FAnimNextCallFunctionSharedData* SharedData = static_cast<const FAnimNextCallFunctionSharedData*>(InRawData); if(!Header.IsSet()) { Header = SharedData->FunctionHeader; } else if(Header.GetValue() != SharedData->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } return true; })
131 Если (bMultipleValues)
133   Возвращает LOCTEXT("MultipleValuesLabel", "Multiple Values")
135 Иначе
135   Если (Header.IsSet() && Header.GetValue().IsValid())
137     Возвращает FText::FromName(Header.GetValue().Name)
139 Возвращает LOCTEXT("NoFunctionSelectedLabel", "None")
```

<a id="sym-345840"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70302::__anondb3961e70402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 116 · function

```
UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70302::__anondb3961e70402(const void* InRawData, const int32 InDataIndex, const int32 InNumDatas)
```

Лямбда AST · строки 116–129

```
115 Захват лямбды — [&Header, &bMultipleValues]
117 Объявляет — const FAnimNextCallFunctionSharedData* SharedData = static_cast<const FAnimNextCallFunctionSharedData*>(InRawData);
118 Если (!Header.IsSet())
120   Записывает в Header значение SharedData->FunctionHeader
122 Иначе
122   Если (Header.GetValue() != SharedData->FunctionHeader)
124     Записывает в Header значение FRigVMGraphFunctionHeader()
125     Записывает в bMultipleValues значение true
126     Возвращает false
128 Возвращает true
```

<a id="sym-345841"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 142 · function

```
UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70502()
```

Лямбда AST · строки 142–174

```
141 Захват лямбды — [this]
143 Объявляет — bool bMultipleValues = false;
144 Объявляет — TOptional<FRigVMGraphFunctionHeader> Header;
145 Вызывает PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FAnimNextCallFunctionSharedData* SharedData = static_cast<const FAnimNextCallFunctionSharedData*>(InRawData); if(!Header.IsSet()) { Header = SharedData->FunctionHeader; } else if(Header.GetValue() != SharedData->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } return true; })
161 Если (bMultipleValues)
163   Возвращает LOCTEXT("MultipleValuesLabel", "Multiple Values")
165 Иначе
165   Если (Header.IsSet() && Header.GetValue().IsValid())
167     Объявляет — static const FTextFormat ToolTipFormat(LOCTEXT("FunctionToolTipFormat", "{0}\n{1}"));
169     Возвращает Header.GetValue().Description.Len() > 0 ? FText::FromString(Header.GetValue().Description) : FText::Format(ToolTipFormat, FText::FromString(Header.GetValue().LibraryPointer.GetFunctionName()), FText::FromString(Header.GetValue().LibraryPointer.GetLibraryNodePath()))
173 Возвращает LOCTEXT("NoFunctionSelectedLabel", "None")
```

<a id="sym-345842"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70502::__anondb3961e70602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 146 · function

```
UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70502::__anondb3961e70602(const void* InRawData, const int32 InDataIndex, const int32 InNumDatas)
```

Лямбда AST · строки 146–159

```
145 Захват лямбды — [&Header, &bMultipleValues]
147 Объявляет — const FAnimNextCallFunctionSharedData* SharedData = static_cast<const FAnimNextCallFunctionSharedData*>(InRawData);
148 Если (!Header.IsSet())
150   Записывает в Header значение SharedData->FunctionHeader
152 Иначе
152   Если (Header.GetValue() != SharedData->FunctionHeader)
154     Записывает в Header значение FRigVMGraphFunctionHeader()
155     Записывает в bMultipleValues значение true
156     Возвращает false
158 Возвращает true
```

<a id="sym-345843"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.cpp, строка 177 · function

```
UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren::__anondb3961e70702()
```

Лямбда AST · строки 177–213

```
176 Захват лямбды — [this, CurrentAsset, WeakController = TWeakObjectPtr<URigVMController>(Controller), OnFunctionPicked]
178 Объявляет — URigVMController* Controller = WeakController.Get();
179 Если (Controller == nullptr)
181   Завершает вызов без значения
184 Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(CurrentAsset);
185 Объявляет — URigVMLibraryNode* NewFunction = nullptr;
187 Объявляет — FRigVMControllerCompileBracketScope CompileScope(Controller);
188 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddFunctionTransaction", "Add Function"));
189 Записывает в NewFunction значение EditorData->AddFunction(TEXT("NewFunction"), true, true, true)
191 Если (NewFunction == nullptr)
193   Завершает вызов без значения
196 Объявляет — const FRigVMGraphFunctionData* FunctionData = EditorData->GraphFunctionStore.FindFunction(NewFunction->GetFunctionIdentifier());
197 Если (FunctionData == nullptr)
199   Завершает вызов без значения
203 Вызывает OnFunctionPicked(FunctionData->Header)
207 Объявляет — UE::Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::LoadModuleChecked<UE::Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
208 Если (UE::Workspace::IWorkspaceEditor* WorkspaceEditor = WorkspaceEditorModule.OpenWorkspaceForObject(CurrentAsset, UE::Workspace::EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass()))
210   Объявляет — UObject* EditorObject = EditorData->GetEditorObjectForRigVMGraph(NewFunction->GetContainedGraph());
211   Вызывает WorkspaceEditor->OpenObjects({EditorObject})
```

<a id="sym-345844"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.h, строка 13 · prototype

```
void UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345835)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-345845"></a>

## UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/AnimNextCallFunctionSharedDataDetails.h, строка 14 · prototype

```
void UE::UAF::Editor::FCallFunctionSharedDataDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345836)

<a id="sym-345846"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 30 · function

```
void UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 30–198

```
32 Объявляет — using namespace UE::UAF::UncookedOnly;
34 Записывает в PropertyHandle значение InPropertyHandle
35 Записывает в FunctionPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FUAFCallFunctionInfo, Function))
36 Записывает в FunctionHeaderPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FUAFCallFunctionInfo, FunctionHeader))
37 Записывает в FunctionEventPropertyHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FUAFCallFunctionInfo, FunctionEvent))
39 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects = InCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
40 Объявляет — UObject* RigVMAssetSubObject = Objects.Num() ? Objects[0].Get() : nullptr;
41 Объявляет — UUAFRigVMAsset* CurrentAsset = nullptr;
42 Если (RigVMAssetSubObject)
44   Записывает в CurrentAsset значение RigVMAssetSubObject->GetTypedOuter<UUAFRigVMAsset>()
47 Объявляет — auto OnFunctionPicked = [this, WeakCurrentAsset = TWeakObjectPtr<UUAFRigVMAsset>(CurrentAsset)](const FRigVMGraphFunctionHeader& InFunctionHeader) { UUAFRigVMAsset* CurrentAsset = WeakCurrentAsset.Get(); if(CurrentAsset == nullptr) { return; } FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_FunctionPicked", "Modified Function Picked"), MakeConstArrayView({ CurrentAsset })); FScopedTransaction Transaction(LOCTEXT("SetFunctionTransaction", "Set Function")); // Update function event & header from function name FunctionPropertyHandle->SetValue(InFunctionHeader.IsValid() ? InFunctionHeader.Name : NAME_None); FunctionEventPropertyHandle->SetValue(InFunctionHeader.IsValid() ? FName(*UncookedOnly::FUtils::MakeFunctionWrapperEventName(InFunctionHeader.Name)): NAME_None); FunctionHeaderPropertyHandle->NotifyPreChange(); FunctionHeaderPropertyHandle->EnumerateRawData([&InFunctionHeader](void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { FRigVMGraphFunctionHeader* FunctionHeader = static_cast<FRigVMGraphFunctionHeader*>(InRawData); if(InFunctionHeader.IsValid()) { *FunctionHeader = InFunctionHeader; } else { *FunctionHeader = FRigVMGraphFunctionHeader(); } return true; }); FunctionHeaderPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); FunctionHeaderPropertyHandle->NotifyFinishedChangingProperties(); };
79 Операция — InHeaderRow .NameContent() [ FunctionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SRigVMFunctionPicker) .CurrentAsset(FAssetData(CurrentAsset)) .FunctionName_Lambda([this]() { bool bMultipleValues = false; TOptional<FRigVMGraphFunctionHeader> Header; PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FUAFCallFunctionInfo* FunctionInfo = static_cast<const FUAFCallFunctionInfo*>(InRawData); if (FunctionInfo) { if (!Header.IsSet()) { Header = FunctionInfo->FunctionHeader; } else if (Header.GetValue() != FunctionInfo->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } } return true; }); if(bMultipleValues) { return LOCTEXT("MultipleValuesLabel", "Multiple Values"); } else if(Header.IsSet() && Header.GetValue().IsValid()) { return FText::FromName(Header.GetValue().Name); } return LOCTEXT("NoFunctionSelectedLabel", "None"); }) .FunctionToolTip_Lambda([this]() { bool bMultipleValues = false; TOptional<FRigVMGraphFunctionHeader> Header; PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FUAFCallFunctionInfo* FunctionInfo = static_cast<const FUAFCallFunctionInfo*>(InRawData); if (FunctionInfo) { if (!Header.IsSet()) { Header = FunctionInfo->FunctionHeader; } else if (Header.GetValue() != FunctionInfo->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } } return true; }); if(bMultipleValues) { return LOCTEXT("MultipleValuesLabel", "Multiple Values"); } else if(Header.IsSet() && Header.GetValue().IsValid()) { static const FTextFormat ToolTipFormat(LOCTEXT("FunctionToolTipFormat", "{0}\n{1}")); return Header.GetValue().Description.Len() > 0 ? FText::FromString(Header.GetValue().Description) : FText::Format(ToolTipFormat, FText::FromString(Header.GetValue().LibraryPointer.GetFunctionName()), FText::FromString(Header.GetValue().LibraryPointer.GetLibraryNodePath())); } return LOCTEXT("NoFunctionSelectedLabel", "None"); }) .OnRigVMFunctionPicked_Lambda(OnFunctionPicked) .OnNewFunction_Lambda([this, WeakCurrentAsset = TWeakObjectPtr<UUAFRigVMAsset>(CurrentAsset), OnFunctionPicked]() { UUAFRigVMAsset* CurrentAsset = WeakCurrentAsset.Get(); if (CurrentAsset == nullptr) { return; } UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(CurrentAsset); URigVMLibraryNode* NewFunction = nullptr; { FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_FunctionAdded", "Modified Asset Added Function"), MakeConstArrayView({ CurrentAsset })); FScopedTransaction Transaction(LOCTEXT("AddFunctionTransaction", "Add Function")); NewFunction = EditorData->AddFunction(TEXT("NewFunction"), true, true, true); if(NewFunction == nullptr) { return; } const FRigVMGraphFunctionData* FunctionData = EditorData->GraphFunctionStore.FindFunction(NewFunction->GetFunctionIdentifier()); if(FunctionData == nullptr) { return; } // Set our function OnFunctionPicked(FunctionData->Header); } // Open the new function's graph UE::Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::LoadModuleChecked<UE::Workspace::IWorkspaceEditorModule>("WorkspaceEditor"); if(UE::Workspace::IWorkspaceEditor* WorkspaceEditor = WorkspaceEditorModule.OpenWorkspaceForObject(CurrentAsset, UE::Workspace::EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass())) { UObject* EditorObject = EditorData->GetEditorObjectForRigVMGraph(NewFunction->GetContainedGraph()); WorkspaceEditor->OpenObjects({EditorObject}); } }) ]
```

<a id="sym-345847"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 48 · function

```
UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0102(const FRigVMGraphFunctionHeader& InFunctionHeader)
```

Лямбда AST · строки 48–78

```
47 Захват лямбды — [this, WeakCurrentAsset = TWeakObjectPtr<UUAFRigVMAsset>(CurrentAsset)]
49 Объявляет — UUAFRigVMAsset* CurrentAsset = WeakCurrentAsset.Get();
50 Если (CurrentAsset == nullptr)
52   Завершает вызов без значения
55 Объявляет — FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_FunctionPicked", "Modified Function Picked"), MakeConstArrayView({ CurrentAsset }));
56 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetFunctionTransaction", "Set Function"));
59 Вызывает FunctionPropertyHandle->SetValue(InFunctionHeader.IsValid() ? InFunctionHeader.Name : NAME_None)
60 Вызывает FunctionEventPropertyHandle->SetValue(InFunctionHeader.IsValid() ? FName(*UncookedOnly::FUtils::MakeFunctionWrapperEventName(InFunctionHeader.Name)): NAME_None)
62 Вызывает FunctionHeaderPropertyHandle->NotifyPreChange()
63 Вызывает FunctionHeaderPropertyHandle->EnumerateRawData([&InFunctionHeader](void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { FRigVMGraphFunctionHeader* FunctionHeader = static_cast<FRigVMGraphFunctionHeader*>(InRawData); if(InFunctionHeader.IsValid()) { *FunctionHeader = InFunctionHeader; } else { *FunctionHeader = FRigVMGraphFunctionHeader(); } return true; })
76 Вызывает FunctionHeaderPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
77 Вызывает FunctionHeaderPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-345848"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0102::__anon1158077a0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 64 · function

```
UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0102::__anon1158077a0202(void* InRawData, const int32 InDataIndex, const int32 InNumDatas)
```

Лямбда AST · строки 64–75

```
63 Захват лямбды — [&InFunctionHeader]
65 Объявляет — FRigVMGraphFunctionHeader* FunctionHeader = static_cast<FRigVMGraphFunctionHeader*>(InRawData);
66 Если (InFunctionHeader.IsValid())
68   Записывает в *FunctionHeader значение InFunctionHeader
70 Иначе
72   Записывает в *FunctionHeader значение FRigVMGraphFunctionHeader()
74 Возвращает true
```

<a id="sym-345849"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 89 · function

```
UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0302()
```

Лямбда AST · строки 89–120

```
88 Захват лямбды — [this]
90 Объявляет — bool bMultipleValues = false;
91 Объявляет — TOptional<FRigVMGraphFunctionHeader> Header;
92 Вызывает PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FUAFCallFunctionInfo* FunctionInfo = static_cast<const FUAFCallFunctionInfo*>(InRawData); if (FunctionInfo) { if (!Header.IsSet()) { Header = FunctionInfo->FunctionHeader; } else if (Header.GetValue() != FunctionInfo->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } } return true; })
111 Если (bMultipleValues)
113   Возвращает LOCTEXT("MultipleValuesLabel", "Multiple Values")
115 Иначе
115   Если (Header.IsSet() && Header.GetValue().IsValid())
117     Возвращает FText::FromName(Header.GetValue().Name)
119 Возвращает LOCTEXT("NoFunctionSelectedLabel", "None")
```

<a id="sym-345850"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0302::__anon1158077a0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 93 · function

```
UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0302::__anon1158077a0402(const void* InRawData, const int32 InDataIndex, const int32 InNumDatas)
```

Лямбда AST · строки 93–109

```
92 Захват лямбды — [&Header, &bMultipleValues]
94 Объявляет — const FUAFCallFunctionInfo* FunctionInfo = static_cast<const FUAFCallFunctionInfo*>(InRawData);
95 Если (FunctionInfo)
97   Если (!Header.IsSet())
99     Записывает в Header значение FunctionInfo->FunctionHeader
101   Иначе
101     Если (Header.GetValue() != FunctionInfo->FunctionHeader)
103       Записывает в Header значение FRigVMGraphFunctionHeader()
104       Записывает в bMultipleValues значение true
105       Возвращает false
108 Возвращает true
```

<a id="sym-345851"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 122 · function

```
UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0502()
```

Лямбда AST · строки 122–157

```
121 Захват лямбды — [this]
123 Объявляет — bool bMultipleValues = false;
124 Объявляет — TOptional<FRigVMGraphFunctionHeader> Header;
125 Вызывает PropertyHandle->EnumerateConstRawData([&Header, &bMultipleValues](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { const FUAFCallFunctionInfo* FunctionInfo = static_cast<const FUAFCallFunctionInfo*>(InRawData); if (FunctionInfo) { if (!Header.IsSet()) { Header = FunctionInfo->FunctionHeader; } else if (Header.GetValue() != FunctionInfo->FunctionHeader) { Header = FRigVMGraphFunctionHeader(); bMultipleValues = true; return false; } } return true; })
144 Если (bMultipleValues)
146   Возвращает LOCTEXT("MultipleValuesLabel", "Multiple Values")
148 Иначе
148   Если (Header.IsSet() && Header.GetValue().IsValid())
150     Объявляет — static const FTextFormat ToolTipFormat(LOCTEXT("FunctionToolTipFormat", "{0}\n{1}"));
152     Возвращает Header.GetValue().Description.Len() > 0 ? FText::FromString(Header.GetValue().Description) : FText::Format(ToolTipFormat, FText::FromString(Header.GetValue().LibraryPointer.GetFunctionName()), FText::FromString(Header.GetValue().LibraryPointer.GetLibraryNodePath()))
156 Возвращает LOCTEXT("NoFunctionSelectedLabel", "None")
```

<a id="sym-345852"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0502::__anon1158077a0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 126 · function

```
UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0502::__anon1158077a0602(const void* InRawData, const int32 InDataIndex, const int32 InNumDatas)
```

Лямбда AST · строки 126–142

```
125 Захват лямбды — [&Header, &bMultipleValues]
127 Объявляет — const FUAFCallFunctionInfo* FunctionInfo = static_cast<const FUAFCallFunctionInfo*>(InRawData);
128 Если (FunctionInfo)
130   Если (!Header.IsSet())
132     Записывает в Header значение FunctionInfo->FunctionHeader
134   Иначе
134     Если (Header.GetValue() != FunctionInfo->FunctionHeader)
136       Записывает в Header значение FRigVMGraphFunctionHeader()
137       Записывает в bMultipleValues значение true
138       Возвращает false
141 Возвращает true
```

<a id="sym-345853"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 160 · function

```
UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader::__anon1158077a0702()
```

Лямбда AST · строки 160–196

```
159 Захват лямбды — [this, WeakCurrentAsset = TWeakObjectPtr<UUAFRigVMAsset>(CurrentAsset), OnFunctionPicked]
161 Объявляет — UUAFRigVMAsset* CurrentAsset = WeakCurrentAsset.Get();
162 Если (CurrentAsset == nullptr)
164   Завершает вызов без значения
167 Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(CurrentAsset);
168 Объявляет — URigVMLibraryNode* NewFunction = nullptr;
170 Объявляет — FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_FunctionAdded", "Modified Asset Added Function"), MakeConstArrayView({ CurrentAsset }));
171 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddFunctionTransaction", "Add Function"));
172 Записывает в NewFunction значение EditorData->AddFunction(TEXT("NewFunction"), true, true, true)
174 Если (NewFunction == nullptr)
176   Завершает вызов без значения
179 Объявляет — const FRigVMGraphFunctionData* FunctionData = EditorData->GraphFunctionStore.FindFunction(NewFunction->GetFunctionIdentifier());
180 Если (FunctionData == nullptr)
182   Завершает вызов без значения
186 Вызывает OnFunctionPicked(FunctionData->Header)
190 Объявляет — UE::Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::LoadModuleChecked<UE::Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
191 Если (UE::Workspace::IWorkspaceEditor* WorkspaceEditor = WorkspaceEditorModule.OpenWorkspaceForObject(CurrentAsset, UE::Workspace::EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass()))
193   Объявляет — UObject* EditorObject = EditorData->GetEditorObjectForRigVMGraph(NewFunction->GetContainedGraph());
194   Вызывает WorkspaceEditor->OpenObjects({EditorObject})
```

<a id="sym-345854"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.cpp, строка 200 · function

```
void UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 200–210

```
202 Вызывает InChildBuilder.AddProperty(FunctionPropertyHandle.ToSharedRef()) .Visibility(EVisibility::Collapsed)
205 Вызывает InChildBuilder.AddProperty(FunctionHeaderPropertyHandle.ToSharedRef()) .Visibility(EVisibility::Collapsed)
208 Вызывает InChildBuilder.AddProperty(FunctionEventPropertyHandle.ToSharedRef()) .Visibility(EVisibility::Collapsed)
```

<a id="sym-345855"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.h, строка 13 · prototype

```
void UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345846)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-345856"></a>

## UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphEditor/Private/Traits/UAFCallFunctionInfoDetails.h, строка 14 · prototype

```
void UE::UAF::Editor::FCallFunctionInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0346.md#sym-345854)

<a id="sym-345857"></a>

## UE::UAF::UncookedOnly::FAnimGraphUtils::SetupAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimGraphUncookedOnlyUtils.h, строка 27 · prototype

```
UE_API void UE::UAF::UncookedOnly::FAnimGraphUtils::SetupAnimGraph(const FName EntryName,URigVMController * InController,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345967)

Комментарий исходника

```
Set up a simple animation graph
```

<a id="sym-345858"></a>

## UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimGraphUncookedOnlyUtils.h, строка 30 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode(const URigVMNode * InModelNode)
```

[Разбор связанной реализации](symbols-0346.md#sym-345966)

Комментарий исходника

```
Check whether the supplied node is a trait stack
```

<a id="sym-345859"></a>

## UE::UAF::UncookedOnly::FAnimGraphUtils::RequestVMAutoRecompile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimGraphUncookedOnlyUtils.h, строка 32 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FAnimGraphUtils::RequestVMAutoRecompile(UUAFRigVMAssetEditorData * EditorData)
```

[Разбор связанной реализации](symbols-0346.md#sym-345968)

<a id="sym-345860"></a>

## FAnimNextAnimationGraphOutlinerData::FAnimNextAnimationGraphOutlinerData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextAnimGraphWorkspaceAssetUserData.h, строка 18 · prototype

```
FAnimNextAnimationGraphOutlinerData::FAnimNextAnimationGraphOutlinerData()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345861"></a>

## FAnimNextAnimationGraphOutlinerData::GetAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextAnimGraphWorkspaceAssetUserData.h, строка 20 · function

```
UUAFAnimGraph * FAnimNextAnimationGraphOutlinerData::GetAnimationGraph() const
```

AST · строки 20–23

```
22 Возвращает Cast<UUAFAnimGraph>(GetAsset())
```

<a id="sym-345862"></a>

## UAnimNextAnimGraphWorkspaceAssetUserData::IsEditorOnly

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextAnimGraphWorkspaceAssetUserData.h, строка 33 · function

```
bool UAnimNextAnimGraphWorkspaceAssetUserData::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-345863"></a>

## UAnimNextAnimGraphWorkspaceAssetUserData::GetAssetRegistryTags

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextAnimGraphWorkspaceAssetUserData.h, строка 37 · prototype

```
UE_API void UAnimNextAnimGraphWorkspaceAssetUserData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345972)

<a id="sym-345864"></a>

## UAnimNextAnimGraphWorkspaceAssetUserData::GetRootAssetExport

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextAnimGraphWorkspaceAssetUserData.h, строка 40 · prototype

```
UE_API void UAnimNextAnimGraphWorkspaceAssetUserData::GetRootAssetExport(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345973)

Комментарий исходника

```
Get root asset workspace exports.
```

<a id="sym-345865"></a>

## UAnimNextAnimGraphWorkspaceAssetUserData::GetWorkspaceAssetExports

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextAnimGraphWorkspaceAssetUserData.h, строка 43 · prototype

```
UE_API void UAnimNextAnimGraphWorkspaceAssetUserData::GetWorkspaceAssetExports(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0346.md#sym-345974)

Комментарий исходника

```
Get all workspace asset exports except for the root asset.
```

<a id="sym-345866"></a>

## UAnimNextController::AddTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextController.h, строка 29 · prototype

```
FName UAnimNextController::AddTraitStruct(URigVMUnitNode * InNode,const TInstancedStruct<FAnimNextTraitSharedData> & InTraitDefaults,int32 InTraitIndex,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

[Разбор связанной реализации](symbols-0346.md#sym-345975)

Комментарий исходника

```
Adds a new Trait to the Stack, with default struct values
Returns Trait Instance Name (or NAME_None on failure)
```

<a id="sym-345867"></a>

## UAnimNextController::AddTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextController.h, строка 34 · prototype

```
FName UAnimNextController::AddTraitByName(FName InNodeName,FName InNewTraitTypeName,int32 InPinIndex,const FString & InNewTraitDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345976)

Комментарий исходника

```
Adds a new Trait to the Stack, with default struct values
Returns Trait Instance Name (or NAME_None on failure)
```

<a id="sym-345868"></a>

## UAnimNextController::RemoveTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextController.h, строка 39 · prototype

```
bool UAnimNextController::RemoveTraitByName(FName InNodeName,FName InTraitInstanceName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345977)

Комментарий исходника

```
Removes a Trait from the Stack, using Trait Instance Name
Returns operation success (true) or failure (false)
```

<a id="sym-345869"></a>

## UAnimNextController::SwapTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextController.h, строка 44 · prototype

```
FName UAnimNextController::SwapTraitByName(FName InNodeName,FName InTraitInstanceName,int32 InCurrentTraitPinIndex,FName InNewTraitTypeName,const FString & InNewTraitDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345978)

Комментарий исходника

```
Swap a Trait from the Stack with a new one, using existing Trait Instance Name and new Trait Type Name
Returns Trait Instance Name (or NAME_None on failure)
```

<a id="sym-345870"></a>

## UAnimNextController::SetTraitPinIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextController.h, строка 49 · prototype

```
bool UAnimNextController::SetTraitPinIndex(FName InNodeName,FName InTraitInstanceName,int32 InNewPinIndex,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345979)

Комментарий исходника

```
Move a Trait from its current PinIndex to the specified one (moving it visually in the stack)
Returns operation success (true) or failure (false)
```

<a id="sym-345871"></a>

## UAnimNextController::UpgradeTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextController.h, строка 52 · prototype

```
bool UAnimNextController::UpgradeTraitByName(FName InNodeName,FName InTraitInstanceName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345981)

Комментарий исходника

```
Upgrade a trait if it needs to be
```

<a id="sym-345872"></a>

## UAnimNextController::AddUnitNodeWithPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextController.h, строка 55 · prototype

```
URigVMUnitNode * UAnimNextController::AddUnitNodeWithPins(UScriptStruct * InScriptStruct,const FRigVMPinInfoArray & PinArray,const FName & InMethodName=TEXT ("Execute"),const FVector2D & InPosition=FVector2D::ZeroVector,const FString & InNodeName=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0346.md#sym-345980)

Комментарий исходника

```
Adds a unit node with a dynamic number of pins
```

<a id="sym-345873"></a>

## UAnimNextTraitStackUnitNode::GetNodeSubTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextTraitStackUnitNode.h, строка 31 · prototype

```
UE_API FString UAnimNextTraitStackUnitNode::GetNodeSubTitle() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345983)

Комментарий исходника

```
Override node functions
```

<a id="sym-345874"></a>

## UAnimNextTraitStackUnitNode::GetToolTipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextTraitStackUnitNode.h, строка 32 · prototype

```
UE_API FText UAnimNextTraitStackUnitNode::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345984)

<a id="sym-345875"></a>

## UAnimNextTraitStackUnitNode::GetDefaultNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextTraitStackUnitNode.h, строка 35 · prototype

```
UE_API FString UAnimNextTraitStackUnitNode::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345982)

Комментарий исходника

```
Wrap the template for defaults
```

<a id="sym-345876"></a>

## UAnimNextTraitStackUnitNode::GetDefaultNodeColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextTraitStackUnitNode.h, строка 36 · prototype

```
UE_API FLinearColor UAnimNextTraitStackUnitNode::GetDefaultNodeColor() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345985)

<a id="sym-345877"></a>

## UAnimNextTraitStackUnitNode::GetDefaultNodeIconBrush

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextTraitStackUnitNode.h, строка 37 · prototype

```
UE_API const FSlateBrush * UAnimNextTraitStackUnitNode::GetDefaultNodeIconBrush() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345986)

<a id="sym-345878"></a>

## UAnimNextTraitStackUnitNode::HandlePinDefaultValueChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextTraitStackUnitNode.h, строка 44 · prototype

```
void UAnimNextTraitStackUnitNode::HandlePinDefaultValueChanged(UAnimNextController * InController,URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0346.md#sym-345987)

<a id="sym-345879"></a>

## UAnimNextTraitStackUnitNode::HandleAssetRenamed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/AnimNextTraitStackUnitNode.h, строка 45 · prototype

```
void UAnimNextTraitStackUnitNode::HandleAssetRenamed(UAnimNextController * InController,const FAssetData & InAssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-0346.md#sym-345988)

<a id="sym-345880"></a>

## UAnimNextAnimationGraphEntry::GetExportType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 42 · prototype

```
FAnimNextParamType UAnimNextAnimationGraphEntry::GetExportType() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345989)

Комментарий исходника

```
IAnimNextRigVMExportInterface interface
```

<a id="sym-345881"></a>

## UAnimNextAnimationGraphEntry::GetExportName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 43 · prototype

```
FName UAnimNextAnimationGraphEntry::GetExportName() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345990)

<a id="sym-345882"></a>

## UAnimNextAnimationGraphEntry::GetExportAccessSpecifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 44 · prototype

```
EAnimNextExportAccessSpecifier UAnimNextAnimationGraphEntry::GetExportAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345991)

<a id="sym-345883"></a>

## UAnimNextAnimationGraphEntry::SetExportAccessSpecifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 45 · prototype

```
void UAnimNextAnimationGraphEntry::SetExportAccessSpecifier(EAnimNextExportAccessSpecifier InAccessSpecifier,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0346.md#sym-345992)

<a id="sym-345884"></a>

## UAnimNextAnimationGraphEntry::GetEntryName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 48 · prototype

```
FName UAnimNextAnimationGraphEntry::GetEntryName() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345993)

Комментарий исходника

```
UUAFRigVMAssetEntry interface
```

<a id="sym-345885"></a>

## UAnimNextAnimationGraphEntry::SetEntryName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 49 · prototype

```
void UAnimNextAnimationGraphEntry::SetEntryName(FName InName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0346.md#sym-345994)

<a id="sym-345886"></a>

## UAnimNextAnimationGraphEntry::GetGraphName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 52 · prototype

```
const FName & UAnimNextAnimationGraphEntry::GetGraphName() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345995)

Комментарий исходника

```
IAnimNextRigVMGraphInterface interface
```

<a id="sym-345887"></a>

## UAnimNextAnimationGraphEntry::GetRigVMGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 53 · prototype

```
URigVMGraph * UAnimNextAnimationGraphEntry::GetRigVMGraph() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345996)

<a id="sym-345888"></a>

## UAnimNextAnimationGraphEntry::GetEdGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 54 · prototype

```
URigVMEdGraph * UAnimNextAnimationGraphEntry::GetEdGraph() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345997)

<a id="sym-345889"></a>

## UAnimNextAnimationGraphEntry::SetRigVMGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 55 · prototype

```
void UAnimNextAnimationGraphEntry::SetRigVMGraph(URigVMGraph * InGraph)
```

[Разбор связанной реализации](symbols-0346.md#sym-345998)

<a id="sym-345890"></a>

## UAnimNextAnimationGraphEntry::SetEdGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Entries/AnimNextAnimationGraphEntry.h, строка 56 · prototype

```
void UAnimNextAnimationGraphEntry::SetEdGraph(URigVMEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0346.md#sym-345999)

<a id="sym-345891"></a>

## UAnimGraphNode_AnimNextGraph::CustomizeDetails

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 20 · prototype

```
void UAnimGraphNode_AnimNextGraph::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0347.md#sym-346015)

<a id="sym-345892"></a>

## UAnimGraphNode_AnimNextGraph::PostEditChangeProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 21 · prototype

```
void UAnimGraphNode_AnimNextGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0347.md#sym-346017)

<a id="sym-345893"></a>

## UAnimGraphNode_AnimNextGraph::PostReconstructNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 22 · prototype

```
void UAnimGraphNode_AnimNextGraph::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0347.md#sym-346018)

<a id="sym-345894"></a>

## UAnimGraphNode_AnimNextGraph::GetRequiredExtensions

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 23 · prototype

```
void UAnimGraphNode_AnimNextGraph::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346005)

<a id="sym-345895"></a>

## UAnimGraphNode_AnimNextGraph::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 27 · prototype

```
FText UAnimGraphNode_AnimNextGraph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346001)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-345896"></a>

## UAnimGraphNode_AnimNextGraph::CustomizePinData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 28 · prototype

```
void UAnimGraphNode_AnimNextGraph::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346019)

<a id="sym-345897"></a>

## UAnimGraphNode_AnimNextGraph::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 29 · prototype

```
FText UAnimGraphNode_AnimNextGraph::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346002)

<a id="sym-345898"></a>

## UAnimGraphNode_AnimNextGraph::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 30 · prototype

```
FText UAnimGraphNode_AnimNextGraph::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346003)

<a id="sym-345899"></a>

## UAnimGraphNode_AnimNextGraph::PreloadRequiredAssets

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 31 · prototype

```
void UAnimGraphNode_AnimNextGraph::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0347.md#sym-346004)

<a id="sym-345900"></a>

## UAnimGraphNode_AnimNextGraph::GetCustomPropertyNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 34 · function

```
FAnimNode_CustomProperty * UAnimGraphNode_AnimNextGraph::GetCustomPropertyNode()
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 34–34

```
34 Возвращает &Node
```

<a id="sym-345901"></a>

## UAnimGraphNode_AnimNextGraph::GetCustomPropertyNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 35 · function

```
const FAnimNode_CustomProperty * UAnimGraphNode_AnimNextGraph::GetCustomPropertyNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 35–35

```
35 Возвращает &Node
```

<a id="sym-345902"></a>

## UAnimGraphNode_AnimNextGraph::GetVariables

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 38 · prototype

```
void UAnimGraphNode_AnimNextGraph::GetVariables(bool bInput,TMap<FName,FRigVMExternalVariable> & OutParameters) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346016)

Комментарий исходника

```
property related things
```

<a id="sym-345903"></a>

## UAnimGraphNode_AnimNextGraph::RebuildExposedProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 43 · prototype

```
void UAnimGraphNode_AnimNextGraph::RebuildExposedProperties()
```

[Разбор связанной реализации](symbols-0347.md#sym-346008)

<a id="sym-345904"></a>

## UAnimGraphNode_AnimNextGraph::CreateCustomPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 44 · prototype

```
void UAnimGraphNode_AnimNextGraph::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

[Разбор связанной реализации](symbols-0347.md#sym-346006)

<a id="sym-345905"></a>

## UAnimGraphNode_AnimNextGraph::ValidateAnimNodeDuringCompilation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 45 · prototype

```
void UAnimGraphNode_AnimNextGraph::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0347.md#sym-346007)

<a id="sym-345906"></a>

## UAnimGraphNode_AnimNextGraph::IsPropertyExposeEnabled

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 48 · prototype

```
bool UAnimGraphNode_AnimNextGraph::IsPropertyExposeEnabled(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346010)

Комментарий исходника

```
pin option related
```

<a id="sym-345907"></a>

## UAnimGraphNode_AnimNextGraph::IsPropertyExposed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 49 · prototype

```
ECheckBoxState UAnimGraphNode_AnimNextGraph::IsPropertyExposed(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346012)

<a id="sym-345908"></a>

## UAnimGraphNode_AnimNextGraph::OnPropertyExposeCheckboxChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 50 · prototype

```
void UAnimGraphNode_AnimNextGraph::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346014)

<a id="sym-345909"></a>

## UAnimGraphNode_AnimNextGraph::IsInputProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 52 · prototype

```
bool UAnimGraphNode_AnimNextGraph::IsInputProperty(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346009)

<a id="sym-345910"></a>

## UAnimGraphNode_AnimNextGraph::GetJumpTargetForDoubleClick

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.h, строка 54 · prototype

```
UObject * UAnimGraphNode_AnimNextGraph::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346020)

<a id="sym-345911"></a>

## FAnimNextSchemaAction_AddTemplateNode::FAnimNextSchemaAction_AddTemplateNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 31 · function

```
FAnimNextSchemaAction_AddTemplateNode::FAnimNextSchemaAction_AddTemplateNode(const UE::UAF::FGraphNodeTemplateInfo & InNodeTemplateInfo,const FText & InKeywords)
```

AST · строки 31–35

```
32 Инициализирует — : FAnimNextSchemaAction(InNodeTemplateInfo.Category, InNodeTemplateInfo.MenuDescription, InNodeTemplateInfo.Tooltip, InKeywords) , NodeTemplateInfo(InNodeTemplateInfo)
34 Пустое тело функции.
```

<a id="sym-345912"></a>

## FAnimNextSchemaAction_AddTemplateNode::PerformAction

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 37 · function

```
UEdGraphNode * FAnimNextSchemaAction_AddTemplateNode::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 37–82

```
39 Объявляет — IRigVMClientHost* Host = ParentGraph->GetImplementingOuter<IRigVMClientHost>();
40 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ParentGraph);
42 Если (Host == nullptr || EdGraph == nullptr)
44   Возвращает nullptr
47 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(EdGraph->GetController());
48 Если (Controller == nullptr)
50   Возвращает nullptr
53 Объявляет — FSoftObjectPath ClassPath(NodeTemplateInfo.ClassPath);
54 Объявляет — UClass* TemplateClass = Cast<UClass>(ClassPath.TryLoad());
55 Если (TemplateClass == nullptr)
57   Возвращает nullptr
60 Объявляет — const UUAFGraphNodeTemplate* TemplateCDO = TemplateClass->GetDefaultObject<UUAFGraphNodeTemplate>();
61 Если (TemplateCDO == nullptr)
63   Возвращает nullptr
66 Объявляет — FText NodeTransaction = TemplateCDO->GetTitle();
67 Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add %s Node"), *NodeTransaction.ToString()))
69 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
70 Объявляет — URigVMUnitNode* NewUnitNode = TemplateCDO->CreateNewNode(Controller, FVector2D(Location));
71 Если (NewUnitNode == nullptr)
73   Вызывает Controller->CancelUndoBracket()
75 Иначе
77   Записывает в NewNode значение Cast<URigVMEdGraphNode>(EdGraph->FindNodeForModelNodeName(NewUnitNode->GetFName()))
78   Вызывает Controller->CloseUndoBracket()
81 Возвращает NewNode
```

<a id="sym-345913"></a>

## FAnimNextSchemaAction_AddTemplateNode::GetIconBrush

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 84 · function

```
const FSlateBrush * FAnimNextSchemaAction_AddTemplateNode::GetIconBrush() const
```

AST · строки 84–100

```
87 Если (NodeTemplateInfo.ClassPath.GetPackageName().ToString().StartsWith(TEXT("/Script")))
89   Объявляет — FSoftObjectPath ClassPath(NodeTemplateInfo.ClassPath);
90   Объявляет — UClass* TemplateClass = Cast<UClass>(ClassPath.TryLoad());
91   Если (TemplateClass == nullptr)
93     Возвращает FAnimNextSchemaAction::GetIconBrush()
96   Записывает в CachedIcon значение TemplateClass->GetDefaultObject<UUAFGraphNodeTemplate>()->GetIcon()
97   Возвращает &CachedIcon
99 Возвращает FAnimNextSchemaAction::GetIconBrush()
```

<a id="sym-345914"></a>

## FAnimNextSchemaAction_NotifyEvent::FAnimNextSchemaAction_NotifyEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 102 · function

```
FAnimNextSchemaAction_NotifyEvent::FAnimNextSchemaAction_NotifyEvent()
```

AST · строки 102–105

```
103 Инициализирует — : FAnimNextSchemaAction(LOCTEXT("NotifiesCategory", "Notifies"), LOCTEXT("AddNotifyEventLabel", "Add Notify Event..."), LOCTEXT("AddNotifyEventTooltip", "Add a custom event node to handle a named notify event"))
104 Пустое тело функции.
```

<a id="sym-345915"></a>

## FAnimNextSchemaAction_NotifyEvent::PerformAction

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 107 · function

```
UEdGraphNode * FAnimNextSchemaAction_NotifyEvent::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 107–186

```
109 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ParentGraph);
110 Объявляет — URigVMController* Controller = Cast<URigVMController>(EdGraph->GetController());
111 Если (Controller == nullptr)
113   Возвращает nullptr
116 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
117 Вызывает MenuBuilder.BeginSection("AddNotify", LOCTEXT("AddNotifyEventSection", "Add Notify Event"))
119 Объявляет — auto CreateNotifyEventWithName = [Controller, Location](FName InNotifyEventName) { if(!Controller->GetAllEventNames().Contains(InNotifyEventName)) { Controller->OpenUndoBracket(LOCTEXT("AddNotifyEventTransaction", "Add Notify Event").ToString()); URigVMUnitNode* CustomEventNode = Controller->AddUnitNode(FRigVMFunction_UserDefinedEvent::StaticStruct(), FRigVMStruct::ExecuteName, FDeprecateSlateVector2D(Location)); Controller->SetPinDefaultValue(CustomEventNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_UserDefinedEvent, EventName))->GetPinPath(), InNotifyEventName.ToString(), true, true, true, true, true); Controller->CloseUndoBracket(); } };
130 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewNotifyEventLabel", "Add New Notify Event..."), LOCTEXT("AddNewNotifyEventTooltip", "Add a new notify event as a custom event"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([CreateNotifyEventWithName]() { // Show dialog to enter new track name TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNotifyLabel", "Notify Name")) .OnTextCommitted_Lambda([CreateNotifyEventWithName](const FText& InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); FName NotifyName = *InText.ToString(); CreateNotifyEventWithName(NotifyName); }); // Show dialog to enter new event name FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup)); })), NAME_None, EUserInterfaceActionType::Button)
158 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
159 Объявляет — TSharedRef<SWidget> NotifyPickerWidget = PersonaModule.CreateSkeletonNotifyPicker(FOnNotifyPicked::CreateLambda([CreateNotifyEventWithName](FName InNotifyName) { FSlateApplication::Get().DismissAllMenus(); CreateNotifyEventWithName(InNotifyName); }));
165 Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ NotifyPickerWidget ], FText::GetEmpty(), true, false)
175 Вызывает MenuBuilder.EndSection()
177 Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
185 Возвращает nullptr
```

<a id="sym-345916"></a>

## FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 120 · function

```
FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0102(FName InNotifyEventName)
```

Лямбда AST · строки 120–128

```
119 Захват лямбды — [Controller, Location]
121 Если (!Controller->GetAllEventNames().Contains(InNotifyEventName))
123   Вызывает Controller->OpenUndoBracket(LOCTEXT("AddNotifyEventTransaction", "Add Notify Event").ToString())
124   Объявляет — URigVMUnitNode* CustomEventNode = Controller->AddUnitNode(FRigVMFunction_UserDefinedEvent::StaticStruct(), FRigVMStruct::ExecuteName, FDeprecateSlateVector2D(Location));
125   Вызывает Controller->SetPinDefaultValue(CustomEventNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_UserDefinedEvent, EventName))->GetPinPath(), InNotifyEventName.ToString(), true, true, true, true, true)
126   Вызывает Controller->CloseUndoBracket()
```

<a id="sym-345917"></a>

## FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 135 · function

```
FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0202()
```

Лямбда AST · строки 135–154

```
134 Захват лямбды — [CreateNotifyEventWithName]
137 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNotifyLabel", "Notify Name")) .OnTextCommitted_Lambda([CreateNotifyEventWithName](const FText& InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); FName NotifyName = *InText.ToString(); CreateNotifyEventWithName(NotifyName); });
148 Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup))
```

<a id="sym-345918"></a>

## FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0202::__anone8aed77a0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 141 · function

```
FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0202::__anone8aed77a0302(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 141–145

```
140 Захват лямбды — [CreateNotifyEventWithName]
142 Вызывает FSlateApplication::Get().DismissAllMenus()
143 Объявляет — FName NotifyName = *InText.ToString();
144 Вызывает CreateNotifyEventWithName(NotifyName)
```

<a id="sym-345919"></a>

## FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.cpp, строка 160 · function

```
FAnimNextSchemaAction_NotifyEvent::PerformAction::__anone8aed77a0402(FName InNotifyName)
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — [CreateNotifyEventWithName]
161 Вызывает FSlateApplication::Get().DismissAllMenus()
162 Вызывает CreateNotifyEventWithName(InNotifyName)
```

<a id="sym-345920"></a>

## FAnimNextSchemaAction_AddTemplateNode::FAnimNextSchemaAction_AddTemplateNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 20 · prototype

```
FAnimNextSchemaAction_AddTemplateNode::FAnimNextSchemaAction_AddTemplateNode()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-345921"></a>

## FAnimNextSchemaAction_AddTemplateNode::FAnimNextSchemaAction_AddTemplateNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 22 · prototype

```
UE_API FAnimNextSchemaAction_AddTemplateNode::FAnimNextSchemaAction_AddTemplateNode(const UE::UAF::FGraphNodeTemplateInfo & InNodeTemplateInfo,const FText & InKeywords=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0346.md#sym-345911)

<a id="sym-345922"></a>

## FAnimNextSchemaAction_AddTemplateNode::PerformAction

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 25 · prototype

```
UE_API UEdGraphNode * FAnimNextSchemaAction_AddTemplateNode::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0346.md#sym-345912)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-345923"></a>

## FAnimNextSchemaAction_AddTemplateNode::PerformAction

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 26 · function

```
UEdGraphNode * FAnimNextSchemaAction_AddTemplateNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-345924"></a>

## FAnimNextSchemaAction_AddTemplateNode::GetIconBrush

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 27 · prototype

```
UE_API const FSlateBrush * FAnimNextSchemaAction_AddTemplateNode::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0346.md#sym-345913)

<a id="sym-345925"></a>

## FAnimNextSchemaAction_NotifyEvent::FAnimNextSchemaAction_NotifyEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 38 · prototype

```
UE_API FAnimNextSchemaAction_NotifyEvent::FAnimNextSchemaAction_NotifyEvent()
```

[Разбор связанной реализации](symbols-0346.md#sym-345914)

<a id="sym-345926"></a>

## FAnimNextSchemaAction_NotifyEvent::PerformAction

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 41 · prototype

```
UE_API UEdGraphNode * FAnimNextSchemaAction_NotifyEvent::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0346.md#sym-345915)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-345927"></a>

## FAnimNextSchemaAction_NotifyEvent::PerformAction

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimGraphEditorSchemaActions.h, строка 42 · function

```
UEdGraphNode * FAnimNextSchemaAction_NotifyEvent::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–42

```
42 Возвращает nullptr
```

<a id="sym-345928"></a>

## UAnimNextAnimationGraphSchema::CanSetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraphSchema.h, строка 16 · prototype

```
bool UAnimNextAnimationGraphSchema::CanSetNodeTitle(URigVMController * InController,const URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346021)

Комментарий исходника

```
URigVMSchema interface
```

<a id="sym-345929"></a>

## UAnimNextAnimationGraphSchema::CanRecolorNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraphSchema.h, строка 17 · prototype

```
bool UAnimNextAnimationGraphSchema::CanRecolorNode(URigVMController * InController,const URigVMNode * InNode,const FLinearColor & InNewColor) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346022)

<a id="sym-345930"></a>

## UAnimNextAnimationGraphSchema::CanUnfoldPin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraphSchema.h, строка 18 · prototype

```
bool UAnimNextAnimationGraphSchema::CanUnfoldPin(URigVMController * InController,const URigVMPin * InPinToUnfold) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346023)

<a id="sym-345931"></a>

## UAnimNextAnimationGraphSchema::ShouldUnfoldStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraphSchema.h, строка 19 · prototype

```
bool UAnimNextAnimationGraphSchema::ShouldUnfoldStruct(URigVMController * InController,const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346024)

<a id="sym-345932"></a>

## UAnimNextAnimationGraphLibrary::AddAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 40 · prototype

```
UAnimNextAnimationGraphEntry * UAnimNextAnimationGraphLibrary::AddAnimationGraph(UUAFAnimGraph * InAsset,FName InName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0347.md#sym-346058)

Комментарий исходника

```
Adds an animation graph to an AnimNext asset
```

<a id="sym-345933"></a>

## UUAFAnimGraph_EditorData::UUAFAnimGraph_EditorData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 69 · prototype

```
UE_API UUAFAnimGraph_EditorData::UUAFAnimGraph_EditorData()
```

[Разбор связанной реализации](symbols-0347.md#sym-346049)

<a id="sym-345934"></a>

## UUAFAnimGraph_EditorData::AddAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 72 · prototype

```
UE_API UAnimNextAnimationGraphEntry * UUAFAnimGraph_EditorData::AddAnimationGraph(FName InName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0347.md#sym-346059)

Комментарий исходника

```
Adds an animation graph to this asset
```

<a id="sym-345935"></a>

## UUAFAnimGraph_EditorData::GetControllerClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 76 · function

```
TSubclassOf<URigVMController> UUAFAnimGraph_EditorData::GetControllerClass() const
```

Возвращает результат UAnimNextController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает UAnimNextController::StaticClass()
```

<a id="sym-345936"></a>

## UUAFAnimGraph_EditorData::GetExecuteContextStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 77 · function

```
UScriptStruct * UUAFAnimGraph_EditorData::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-345937"></a>

## UUAFAnimGraph_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 78 · prototype

```
UE_API TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFAnimGraph_EditorData::GetEntryClasses() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346055)

<a id="sym-345938"></a>

## UUAFAnimGraph_EditorData::CanAddNewEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 79 · prototype

```
UE_API bool UUAFAnimGraph_EditorData::CanAddNewEntry(TSubclassOf<UUAFRigVMAssetEntry> InClass) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346056)

<a id="sym-345939"></a>

## UUAFAnimGraph_EditorData::GetAssetUserDataClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 80 · prototype

```
UE_API TSubclassOf<UAssetUserData> UUAFAnimGraph_EditorData::GetAssetUserDataClass() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346061)

<a id="sym-345940"></a>

## UUAFAnimGraph_EditorData::InitializeAssetUserData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 81 · prototype

```
UE_API void UUAFAnimGraph_EditorData::InitializeAssetUserData()
```

[Разбор связанной реализации](symbols-0347.md#sym-346062)

<a id="sym-345941"></a>

## UUAFAnimGraph_EditorData::OnCompileJobStarted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 82 · prototype

```
UE_API void UUAFAnimGraph_EditorData::OnCompileJobStarted()
```

[Разбор связанной реализации](symbols-0347.md#sym-346053)

<a id="sym-345942"></a>

## UUAFAnimGraph_EditorData::OnPreCompileAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 83 · prototype

```
UE_API void UUAFAnimGraph_EditorData::OnPreCompileAsset(FRigVMCompileSettings & InSettings)
```

[Разбор связанной реализации](symbols-0347.md#sym-346050)

<a id="sym-345943"></a>

## UUAFAnimGraph_EditorData::BuildFunctionHeadersContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 84 · prototype

```
UE_API void UUAFAnimGraph_EditorData::BuildFunctionHeadersContext(const FRigVMCompileSettings & InSettings,FAnimNextGetFunctionHeaderCompileContext & OutCompileContext) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346051)

<a id="sym-345944"></a>

## UUAFAnimGraph_EditorData::OnPreCompileProcessGraphs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 85 · prototype

```
UE_API void UUAFAnimGraph_EditorData::OnPreCompileProcessGraphs(const FRigVMCompileSettings & InSettings,FAnimNextProcessGraphCompileContext & OutCompileContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346052)

<a id="sym-345945"></a>

## UUAFAnimGraph_EditorData::OnCompileJobFinished

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 86 · prototype

```
UE_API void UUAFAnimGraph_EditorData::OnCompileJobFinished()
```

[Разбор связанной реализации](symbols-0347.md#sym-346054)

<a id="sym-345946"></a>

## UUAFAnimGraph_EditorData::GetRigVMEdGraphSchemaClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 87 · prototype

```
UE_API UClass * UUAFAnimGraph_EditorData::GetRigVMEdGraphSchemaClass() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346063)

<a id="sym-345947"></a>

## UUAFAnimGraph_EditorData::HandleModifiedEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 88 · prototype

```
UE_API void UUAFAnimGraph_EditorData::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0347.md#sym-346064)

<a id="sym-345948"></a>

## UUAFAnimGraph_EditorData::HandleAssetRenamed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Graph/AnimNextAnimationGraph_EditorData.h, строка 91 · prototype

```
void UUAFAnimGraph_EditorData::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346065)

<a id="sym-345949"></a>

## UK2Node_AnimNextInjection::UK2Node_AnimNextInjection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Injection/K2Node_AnimNextInjection.h, строка 14 · prototype

```
UK2Node_AnimNextInjection::UK2Node_AnimNextInjection()
```

[Разбор связанной реализации](symbols-0347.md#sym-346084)

<a id="sym-345950"></a>

## UK2Node_AnimNextInjection::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Injection/K2Node_AnimNextInjection.h, строка 17 · prototype

```
FText UK2Node_AnimNextInjection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346085)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-345951"></a>

## UK2Node_AnimNextInjection::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Injection/K2Node_AnimNextInjection.h, строка 18 · prototype

```
FText UK2Node_AnimNextInjection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346086)

<a id="sym-345952"></a>

## UK2Node_AnimNextInjection::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Injection/K2Node_AnimNextInjection.h, строка 22 · prototype

```
FText UK2Node_AnimNextInjection::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346087)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-345953"></a>

## UK2Node_AnimNextPlayAnim::UK2Node_AnimNextPlayAnim

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAnim.h, строка 16 · prototype

```
UK2Node_AnimNextPlayAnim::UK2Node_AnimNextPlayAnim()
```

[Разбор связанной реализации](symbols-0347.md#sym-346089)

<a id="sym-345954"></a>

## UK2Node_AnimNextPlayAnim::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAnim.h, строка 19 · prototype

```
FText UK2Node_AnimNextPlayAnim::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346090)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-345955"></a>

## UK2Node_AnimNextPlayAnim::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAnim.h, строка 20 · prototype

```
FText UK2Node_AnimNextPlayAnim::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346091)

<a id="sym-345956"></a>

## UK2Node_AnimNextPlayAnim::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAnim.h, строка 24 · prototype

```
FText UK2Node_AnimNextPlayAnim::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346092)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-345957"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::UDEPRECATED_K2Node_AnimNextPlayAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAsset.h, строка 16 · prototype

```
UDEPRECATED_K2Node_AnimNextPlayAsset::UDEPRECATED_K2Node_AnimNextPlayAsset()
```

[Разбор связанной реализации](symbols-0347.md#sym-346093)

<a id="sym-345958"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAsset.h, строка 19 · prototype

```
FText UDEPRECATED_K2Node_AnimNextPlayAsset::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346094)

Комментарий исходника

```
UEdGraphNode Interface
```

<a id="sym-345959"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAsset.h, строка 20 · prototype

```
FText UDEPRECATED_K2Node_AnimNextPlayAsset::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346095)

<a id="sym-345960"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/PlayAnim/K2Node_AnimNextPlayAsset.h, строка 23 · prototype

```
FText UDEPRECATED_K2Node_AnimNextPlayAsset::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346096)

Комментарий исходника

```
UK2Node Interface
```

<a id="sym-345961"></a>

## UE::UAF::FGraphNodeTemplateRegistry::GetAllTemplates

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Templates/GraphNodeTemplateRegistry.h, строка 34 · prototype

```
UE_API const TMap<FTopLevelAssetPath,FGraphNodeTemplateInfo> & UE::UAF::FGraphNodeTemplateRegistry::GetAllTemplates()
```

[Разбор связанной реализации](symbols-0347.md#sym-346108)

Комментарий исходника

```
Get all templates map (class -> template info)
```

<a id="sym-345962"></a>

## UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Templates/GraphNodeTemplateRegistry.h, строка 37 · prototype

```
UE_API TConstArrayView<FGraphNodeTemplateInfo> UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346109)

Комментарий исходника

```
Get all drag drop handlers registered to an asset type
```

<a id="sym-345963"></a>

## UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForVariable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Templates/GraphNodeTemplateRegistry.h, строка 40 · prototype

```
UE_API TConstArrayView<FGraphNodeTemplateInfo> UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForVariable(const FAnimNextParamType & InVariableType)
```

[Разбор связанной реализации](symbols-0347.md#sym-346110)

Комментарий исходника

```
Get all drag drop handlers registered to a variable type
```

<a id="sym-345964"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Templates/GraphNodeTemplateRegistry.h, строка 46 · prototype

```
UE_API void UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize()
```

[Разбор связанной реализации](symbols-0347.md#sym-346097)

Комментарий исходника

```
Initialize the registry (called internally when needed)
```

<a id="sym-345965"></a>

## UE::UAF::FGraphNodeTemplateRegistry::Shutdown

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Internal/Templates/GraphNodeTemplateRegistry.h, строка 49 · prototype

```
UE_API void UE::UAF::FGraphNodeTemplateRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0347.md#sym-346107)

Комментарий исходника

```
Release any resources
```

<a id="sym-345966"></a>

## UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimGraphUncookedOnlyUtils.cpp, строка 17 · function

```
bool UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode(const URigVMNode * InModelNode)
```

AST · строки 17–26

```
19 Если (const URigVMUnitNode* VMNode = Cast<URigVMUnitNode>(InModelNode))
21   Объявляет — const UScriptStruct* ScriptStruct = VMNode->GetScriptStruct();
22   Возвращает ScriptStruct == FRigUnit_AnimNextTraitStack::StaticStruct()
25 Возвращает false
```

<a id="sym-345967"></a>

## UE::UAF::UncookedOnly::FAnimGraphUtils::SetupAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimGraphUncookedOnlyUtils.cpp, строка 28 · function

```
void UE::UAF::UncookedOnly::FAnimGraphUtils::SetupAnimGraph(const FName EntryName,URigVMController * InController,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 28–53

```
31 Вызывает InController->RemoveNodes(InController->GetGraph()->GetNodes(), bSetupUndoRedo, bPrintPythonCommand)
34 Объявляет — URigVMUnitNode* MainEntryPointNode = InController->AddUnitNode(FRigUnit_AnimNextGraphRoot::StaticStruct(), FRigUnit_AnimNextGraphRoot::EventName, FVector2D(-400.0f, 0.0f), FString(), bSetupUndoRedo, bPrintPythonCommand);
35 Если (MainEntryPointNode == nullptr)
37   Завершает вызов без значения
40 Объявляет — URigVMPin* BeginExecutePin = MainEntryPointNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphRoot, Result));
41 Если (BeginExecutePin == nullptr)
43   Завершает вызов без значения
46 Объявляет — URigVMPin* EntryPointPin = MainEntryPointNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphRoot, EntryPoint));
47 Если (EntryPointPin == nullptr)
49   Завершает вызов без значения
52 Вызывает InController->SetPinDefaultValue(EntryPointPin->GetPinPath(), EntryName.ToString(), true, bSetupUndoRedo, true, bPrintPythonCommand)
```

<a id="sym-345968"></a>

## UE::UAF::UncookedOnly::FAnimGraphUtils::RequestVMAutoRecompile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimGraphUncookedOnlyUtils.cpp, строка 55 · function

```
bool UE::UAF::UncookedOnly::FAnimGraphUtils::RequestVMAutoRecompile(UUAFRigVMAssetEditorData * EditorData)
```

AST · строки 55–66

```
57 Если (EditorData)
59   Если (IRigVMClientHost* ClientHost = CastChecked<IRigVMClientHost>(EditorData))
61     Вызывает ClientHost->RequestAutoVMRecompilation()
62     Возвращает true
65 Возвращает false
```

<a id="sym-345969"></a>

## UE::UAF::AnimGraph::UncookedOnly::FAnimNextAnimGraphUncookedOnlyModule::StartupModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextAnimGraphUncookedOnlyModule.cpp, строка 17 · function

```
void UE::UAF::AnimGraph::UncookedOnly::FAnimNextAnimGraphUncookedOnlyModule::StartupModule()
```

AST · строки 17–23

```
19 Объявляет — using namespace UE::UAF::UncookedOnly;
21 Вызывает FPublicVariablesImpl::Register()
22 Вызывает FUAFAnimGraphUncookedOnlyStyle::Get()
```

<a id="sym-345970"></a>

## UE::UAF::AnimGraph::UncookedOnly::FAnimNextAnimGraphUncookedOnlyModule::ShutdownModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextAnimGraphUncookedOnlyModule.cpp, строка 25 · function

```
void UE::UAF::AnimGraph::UncookedOnly::FAnimNextAnimGraphUncookedOnlyModule::ShutdownModule()
```

AST · строки 25–30

```
27 Объявляет — using namespace UE::UAF::UncookedOnly;
29 Вызывает FGraphNodeTemplateRegistry::Shutdown()
```

<a id="sym-345971"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextAnimGraphUncookedOnlyModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(UE::UAF::AnimGraph::UncookedOnly::FAnimNextAnimGraphUncookedOnlyModule,UAFAnimGraphUncookedOnly)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-345972"></a>

## UAnimNextAnimGraphWorkspaceAssetUserData::GetAssetRegistryTags

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextAnimGraphWorkspaceAssetUserData.cpp, строка 11 · function

```
void UAnimNextAnimGraphWorkspaceAssetUserData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 11–25

```
13 Вызывает Super::GetAssetRegistryTags(Context)
15 Если (!Context.IsSaving())
17   Вызывает CachedExports.Exports.Reset()
18   Вызывает GetRootAssetExport(Context)
19   Вызывает GetWorkspaceAssetExports(Context)
22 Объявляет — FString TagValue;
23 Вызывает FWorkspaceOutlinerItemExports::StaticStruct()->ExportText(TagValue, &CachedExports, nullptr, nullptr, PPF_None, nullptr)
24 Вызывает Context.AddTag(FAssetRegistryTag(UE::Workspace::ExportsWorkspaceItemsRegistryTag, TagValue, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-345973"></a>

## UAnimNextAnimGraphWorkspaceAssetUserData::GetRootAssetExport

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextAnimGraphWorkspaceAssetUserData.cpp, строка 27 · function

```
void UAnimNextAnimGraphWorkspaceAssetUserData::GetRootAssetExport(FAssetRegistryTagsContext Context) const
```

AST · строки 27–35

```
29 Объявляет — UUAFAnimGraph* Asset = CastChecked<UUAFAnimGraph>(GetOuter());
30 Объявляет — FWorkspaceOutlinerItemExport& RootAssetExport = CachedExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(Asset->GetFName(), Asset));
32 Вызывает RootAssetExport.GetData().InitializeAsScriptStruct(FAnimNextAnimationGraphOutlinerData::StaticStruct())
33 Объявляет — FAnimNextRigVMAssetOutlinerData& Data = RootAssetExport.GetData().GetMutable<FAnimNextRigVMAssetOutlinerData>();
34 Записывает в Data.SoftAssetPtr значение Asset
```

<a id="sym-345974"></a>

## UAnimNextAnimGraphWorkspaceAssetUserData::GetWorkspaceAssetExports

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextAnimGraphWorkspaceAssetUserData.cpp, строка 37 · function

```
void UAnimNextAnimGraphWorkspaceAssetUserData::GetWorkspaceAssetExports(FAssetRegistryTagsContext Context) const
```

AST · строки 37–45

```
39 Вызывает Super::GetAssetRegistryTags(Context)
41 Объявляет — UUAFAnimGraph* Asset = CastChecked<UUAFAnimGraph>(GetOuter());
42 Объявляет — const UUAFAnimGraph_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFAnimGraph_EditorData>(Asset);
44 Вызывает UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports(EditorData, CachedExports, Context)
```

<a id="sym-345975"></a>

## UAnimNextController::AddTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextController.cpp, строка 17 · function

```
FName UAnimNextController::AddTraitStruct(URigVMUnitNode * InNode,const TInstancedStruct<FAnimNextTraitSharedData> & InTraitDefaults,int32 InTraitIndex,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 17–106

```
19 Если (!IsValidGraph())
21   Возвращает NAME_None
24 Если (!IsTransacting() && !IsGraphEditable())
26   Возвращает NAME_None
29 Объявляет — const URigVMGraph* Graph = GetGraph();
30 Вызывает check(Graph)
32 Если (InNode == nullptr)
34   Вызывает ReportError(TEXT("Invalid node supplied to AddTraitStruct."))
35   Возвращает NAME_None
38 Объявляет — UE::UAF::FTraitRegistry& TraitRegistry = UE::UAF::FTraitRegistry::Get();
39 Объявляет — const UE::UAF::FTrait* Trait = TraitRegistry.Find(InTraitDefaults.GetScriptStruct());
40 Если (Trait == nullptr)
42   Вызывает ReportError(TEXT("Unknown Trait Type."))
43   Возвращает NAME_None
46 Объявляет — UScriptStruct* CppDecoratorStruct = FRigDecorator_AnimNextCppDecorator::StaticStruct();
48 Объявляет — const FRigDecorator_AnimNextCppDecorator DefaultCppDecoratorStructInstance;
49 Объявляет — FRigDecorator_AnimNextCppDecorator CppDecoratorStructInstance;
50 Записывает в CppDecoratorStructInstance.DecoratorSharedDataStruct значение const_cast<UScriptStruct*>(InTraitDefaults.GetScriptStruct())
52 Если (!CppDecoratorStructInstance.CanBeAddedToNode(InNode, nullptr))
54   Вызывает ReportError(TEXT("Trait is not supported by the Node."))
55   Возвращает NAME_None
58 Объявляет — FString DefaultValue;
59 Вызывает FRigDecorator_AnimNextCppDecorator::StaticStruct()->ExportText(DefaultValue, &CppDecoratorStructInstance, &DefaultCppDecoratorStructInstance, nullptr, PPF_SerializedAsImportText, nullptr)
62 Объявляет — FRigVMControllerCompileBracketScope CompileScope(this);
65 Объявляет — const FName TraitName = InTraitDefaults.GetScriptStruct()->GetFName();
67 Объявляет — const FName NewTraitName = Super::AddTrait(InNode, CppDecoratorStruct, TraitName, DefaultValue, InTraitIndex, bSetupUndoRedo);
68 Если (NewTraitName != NAME_None)
71   Объявляет — FString TraitDefaultValue;
72   Вызывает InTraitDefaults.GetScriptStruct()->ExportText(TraitDefaultValue, InTraitDefaults.GetMemory(), InTraitDefaults.GetMemory(), nullptr, PPF_SerializedAsImportText, nullptr)
73   Объявляет — URigVMPin* TraitPin = InNode->FindPin(NewTraitName.ToString());
75   Объявляет — TArray<FString> MemberValuePairs = URigVMPin::SplitDefaultValue(TraitDefaultValue);
76   Перебор — for (const FString& MemberValuePair : MemberValuePairs)
78     Объявляет — FString MemberName, MemberValue;
79     Если (MemberValuePair.Split(TEXT("="), &MemberName, &MemberValue))
81       Если (URigVMPin* SubPin = TraitPin->FindSubPin(MemberName))
83         Если (!MemberValue.IsEmpty())
85           Вызывает PostProcessDefaultValue(SubPin, MemberValue)
86           Если (!MemberValue.IsEmpty())
88             Вызывает SetPinDefaultValue(SubPin, MemberValue, true, bSetupUndoRedo, true, true)
96 Если (!NewTraitName.IsNone() && bPrintPythonCommand)
98   Объявляет — const TArray<FString> TraitCommands = GetAddTraitPythonCommands(InNode, NewTraitName);
99   Перебор — for(const FString& TraitCommand : TraitCommands)
101     Вызывает RigVMPythonUtils::Print(GetSchema()->GetGraphOuterName(GetGraph()), TraitCommand)
105 Возвращает NewTraitName
```

<a id="sym-345976"></a>

## UAnimNextController::AddTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextController.cpp, строка 108 · function

```
FName UAnimNextController::AddTraitByName(FName InNodeName,FName InNewTraitTypeName,int32 InPinIndex,const FString & InNewTraitDefaultValue,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 108–171

```
110 Если (!IsValidGraph())
112   Возвращает NAME_None
115 Если (!IsTransacting() && !IsGraphEditable())
117   Возвращает NAME_None
120 Если (InNodeName == NAME_None)
122   Вызывает ReportError(TEXT("Invalid node name."))
123   Возвращает NAME_None
126 Объявляет — const URigVMGraph* Graph = GetGraph();
127 Вызывает check(Graph)
129 Объявляет — URigVMNode * Node = Graph->FindNodeByName(InNodeName);
130 Если (Node == nullptr)
132   Вызывает ReportError(TEXT("This graph does not contain a node with the provided name."))
133   Возвращает NAME_None
136 Объявляет — UE::UAF::FTraitRegistry& TraitRegistry = UE::UAF::FTraitRegistry::Get();
138 Объявляет — const UE::UAF::FTrait* Trait = TraitRegistry.Find(InNewTraitTypeName);
139 Если (Trait == nullptr)
141   Вызывает ReportError(TEXT("Unknown Trait Type."))
142   Возвращает NAME_None
145 Объявляет — const UScriptStruct* CppDecoratorStruct = FRigDecorator_AnimNextCppDecorator::StaticStruct();
146 Объявляет — UScriptStruct* ScriptStruct = Trait->GetTraitSharedDataStruct();
148 Объявляет — FString DefaultValue = InNewTraitDefaultValue;
149 Если (DefaultValue.IsEmpty())
151   Объявляет — const FRigDecorator_AnimNextCppDecorator DefaultCppDecoratorStructInstance;
152   Объявляет — FRigDecorator_AnimNextCppDecorator CppDecoratorStructInstance;
153   Записывает в CppDecoratorStructInstance.DecoratorSharedDataStruct значение ScriptStruct
155   Если (!CppDecoratorStructInstance.CanBeAddedToNode(Node, nullptr))
157     Вызывает ReportError(TEXT("Trait is not supported by the Node."))
158     Возвращает NAME_None
161   Вызывает FRigDecorator_AnimNextCppDecorator::StaticStruct()->ExportText(DefaultValue, &CppDecoratorStructInstance, &DefaultCppDecoratorStructInstance, nullptr, PPF_SerializedAsImportText, nullptr)
165 Объявляет — FRigVMControllerCompileBracketScope CompileScope(this);
168 Объявляет — const FName TraitName = ScriptStruct->GetFName();
170 Возвращает AddTrait(InNodeName, *CppDecoratorStruct->GetPathName(), TraitName, DefaultValue, InPinIndex, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-345977"></a>

## UAnimNextController::RemoveTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextController.cpp, строка 173 · function

```
bool UAnimNextController::RemoveTraitByName(FName InNodeName,FName InTraitInstanceName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 173–194

```
175 Если (!IsValidGraph())
177   Возвращает false
180 Если (!IsTransacting() && !IsGraphEditable())
182   Возвращает false
185 Если (InNodeName == NAME_None)
187   Вызывает ReportError(TEXT("Invalid node name."))
188   Возвращает false
192 Объявляет — FRigVMControllerCompileBracketScope CompileScope(this);
193 Возвращает RemoveTrait(InNodeName, InTraitInstanceName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-345978"></a>

## UAnimNextController::SwapTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextController.cpp, строка 196 · function

```
FName UAnimNextController::SwapTraitByName(FName InNodeName,FName InTraitInstanceName,int32 InCurrentTraitPinIndex,FName InNewTraitTypeName,const FString & InNewTraitDefaultValue,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 196–222

```
198 Если (!IsValidGraph())
200   Возвращает NAME_None
203 Если (!IsTransacting() && !IsGraphEditable())
205   Возвращает NAME_None
208 Если (InNodeName == NAME_None)
210   Вызывает ReportError(TEXT("Invalid node name."))
211   Возвращает NAME_None
215 Объявляет — FRigVMControllerCompileBracketScope CompileScope(this);
216 Если (RemoveTraitByName(InNodeName, InTraitInstanceName, bSetupUndoRedo, bPrintPythonCommand))
218   Возвращает AddTraitByName(InNodeName, InNewTraitTypeName, InCurrentTraitPinIndex, InNewTraitDefaultValue, bSetupUndoRedo, bPrintPythonCommand)
221 Возвращает NAME_None
```

<a id="sym-345979"></a>

## UAnimNextController::SetTraitPinIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextController.cpp, строка 224 · function

```
bool UAnimNextController::SetTraitPinIndex(FName InNodeName,FName InTraitInstanceName,int32 InNewPinIndex,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 224–299

```
226 Если (!IsValidGraph())
228   Возвращает false
231 Если (!IsTransacting() && !IsGraphEditable())
233   Возвращает false
236 Если (InNodeName == NAME_None)
238   Вызывает ReportError(TEXT("Invalid node name."))
239   Возвращает false
242 Объявляет — const URigVMGraph* Graph = GetGraph();
243 Вызывает check(Graph)
245 Объявляет — URigVMNode* Node = Graph->FindNodeByName(InNodeName);
246 Если (Node == nullptr)
248   Вызывает ReportError(TEXT("This graph does not contain a node with the provided name."))
249   Возвращает false
252 Если (!IsTransacting() && !IsGraphEditable())
254   Возвращает false
257 Объявляет — URigVMPin* TraitPin = Node->FindTrait(InTraitInstanceName);
258 Если (TraitPin == nullptr)
260   Вызывает ReportError(TEXT("The node does not contain a Trait with the provided name."))
261   Возвращает false
265 Объявляет — const FString TraitDefaultValue = TraitPin->GetDefaultValue();
268 Если (TSharedPtr<FStructOnScope> ScopedTrait = Node->GetTraitInstance(TraitPin->GetFName()))
270   Объявляет — const FRigVMTrait* Trait = (FRigVMTrait*)ScopedTrait->GetStructMemory();
271   Если (const UScriptStruct* TraitSharedInstanceData = Trait->GetTraitSharedDataStruct())
273     Объявляет — UE::UAF::FTraitRegistry& TraitRegistry = UE::UAF::FTraitRegistry::Get();
274     Если (const UE::UAF::FTrait* AnimNextTrait = TraitRegistry.Find(TraitSharedInstanceData))
277       Объявляет — FRigVMControllerCompileBracketScope CompileScope(this);
278       Объявляет — const int32 TraitPinInitialIndex = TraitPin->GetPinIndex();
280       Если (RemoveTraitByName(InNodeName, InTraitInstanceName, bSetupUndoRedo, bPrintPythonCommand))
283         Если (TraitPinInitialIndex < InNewPinIndex)
285           Операция — --InNewPinIndex
289         Если (AddTraitByName(InNodeName, FName(AnimNextTrait->GetTraitName()), InNewPinIndex, TraitDefaultValue, bSetupUndoRedo, bPrintPythonCommand) != NAME_None)
291           Возвращает true
298 Возвращает false
```

<a id="sym-345980"></a>

## UAnimNextController::AddUnitNodeWithPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextController.cpp, строка 301 · function

```
URigVMUnitNode * UAnimNextController::AddUnitNodeWithPins(UScriptStruct * InScriptStruct,const FRigVMPinInfoArray & PinArray,const FName & InMethodName,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 301–344

```
303 Объявляет — const bool bHasDynamicPins = PinArray.Num() != 0;
305 Если (bHasDynamicPins)
307   Вызывает OpenUndoBracket(TEXT("Add unit node with pins"))
310 Объявляет — URigVMUnitNode* Node = AddUnitNodeOfClass(InScriptStruct->GetPathName(), UAnimNextUnitNode::StaticClass()->GetPathName(), InMethodName, InPosition, InNodeName, bSetupUndoRedo, bPrintPythonCommand);
312 Если (Node == nullptr)
314   Если (bHasDynamicPins)
316     Вызывает CancelUndoBracket()
319   Возвращает nullptr
322 Если (bHasDynamicPins)
324   Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
325   Объявляет — const FRigVMPinInfoArray PreviousPins(Node, this);
327   Цикл — for (int32 PinIndex = 0; PinIndex < PinArray.Num(); ++PinIndex)
329     Объявляет — const FString& PinPath = PinArray.GetPinPath(PinIndex);
330     Объявляет — FString ParentPinPath, PinName;
331     Объявляет — UObject* OuterForPin = Node;
332     Если (URigVMPin::SplitPinPathAtEnd(PinPath, ParentPinPath, PinName))
334       Записывает в OuterForPin значение Node->FindPin(ParentPinPath)
337     Вызывает CreatePinFromPinInfo(Registry, PreviousPins, PinArray[PinIndex], PinPath, OuterForPin)
340   Вызывает CloseUndoBracket()
343 Возвращает Node
```

<a id="sym-345981"></a>

## UAnimNextController::UpgradeTraitByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextController.cpp, строка 346 · function

```
bool UAnimNextController::UpgradeTraitByName(FName InNodeName,FName InTraitInstanceName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 346–476

```
348 Если (!IsValidGraph())
350   Возвращает false
353 Если (!IsTransacting() && !IsGraphEditable())
355   Возвращает false
358 Если (InNodeName == NAME_None)
360   Вызывает ReportError(TEXT("Invalid node name."))
361   Возвращает false
364 Объявляет — const URigVMGraph* Graph = GetGraph();
365 Вызывает check(Graph)
367 Объявляет — URigVMNode* Node = Graph->FindNodeByName(InNodeName);
368 Если (Node == nullptr)
370   Вызывает ReportError(TEXT("This graph does not contain a node with the provided name."))
371   Возвращает false
374 Объявляет — URigVMPin* TraitPin = Node->FindTrait(InTraitInstanceName);
375 Если (TraitPin == nullptr)
377   Вызывает ReportError(TEXT("The node does not contain a Trait with the provided name."))
378   Возвращает false
382 Объявляет — FRigVMControllerCompileBracketScope CompileScope(this);
384 Объявляет — TMap<FString, FString> RedirectedPinPaths;
385 Объявляет — TMap<FString, FPinState> PinStates = GetPinStates(Node, true);
386 Вызывает EjectAllInjectedNodes(Node, bSetupUndoRedo)
388 Объявляет — FRigVMBaseAction Action(this);
389 Если (bSetupUndoRedo)
391   Вызывает Action.SetTitle(TEXT("Upgrade trait"))
392   Вызывает GetActionStack()->BeginAction(Action)
395 Если (TSharedPtr<FStructOnScope> ScopedTrait = Node->GetTraitInstance(TraitPin->GetFName()))
397   Объявляет — const FRigVMTrait* OldTrait = (FRigVMTrait*)ScopedTrait->GetStructMemory();
398   Если (const UScriptStruct* TraitSharedInstanceData = OldTrait->GetTraitSharedDataStruct())
400     Объявляет — UE::UAF::FTraitRegistry& TraitRegistry = UE::UAF::FTraitRegistry::Get();
401     Если (const UE::UAF::FTrait* OldUAFTrait = TraitRegistry.Find(TraitSharedInstanceData))
403       Объявляет — FRigVMStructUpgradeInfo UpgradeInfo = OldUAFTrait->GetUpgradeInfo();
404       Если (UpgradeInfo.IsValid())
406         Если (UpgradeInfo.GetNewStruct()->IsChildOf(FAnimNextTraitSharedData::StaticStruct()))
408           Если (!RemoveTraitByName(InNodeName, InTraitInstanceName, bSetupUndoRedo, bPrintPythonCommand))
410             Если (bSetupUndoRedo)
412               Вызывает GetActionStack()->CancelAction(Action)
414             Вызывает ReportErrorf(TEXT("Unable to upgrade trait %s."), *InTraitInstanceName.ToString())
415             Возвращает false
418           Объявляет — TInstancedStruct<FAnimNextTraitSharedData> Defaults(UpgradeInfo.GetNewStruct());
419           Объявляет — FName NewTraitName = AddTraitStruct(CastChecked<URigVMUnitNode>(Node), Defaults, TraitPin->GetPinIndex(), bSetupUndoRedo, bPrintPythonCommand);
420           Если (NewTraitName.IsNone())
422             Если (bSetupUndoRedo)
424               Вызывает GetActionStack()->CancelAction(Action)
426             Вызывает ReportErrorf(TEXT("Unable to upgrade trait %s."), *InTraitInstanceName.ToString())
427             Возвращает false
430           Объявляет — URigVMPin* NewTraitPin = Node->FindTrait(NewTraitName);
431           Вызывает check(NewTraitPin)
433           Перебор — for(URigVMPin* Pin : NewTraitPin->GetSubPins())
435             Объявляет — const FString DefaultValue = UpgradeInfo.GetDefaultValueForPin(Pin->GetFName());
436             Если (!DefaultValue.IsEmpty())
438               Вызывает SetPinDefaultValue(Pin, DefaultValue, true, bSetupUndoRedo, false)
440               Если (FPinState* PinState = PinStates.Find(Pin->GetPinPath()))
442                 Вызывает PinState->DefaultValue.Reset()
448           Перебор — for(TPair<FString, FPinState>& PinState : PinStates)
450             Цикл — for(int32 TrueFalse = 0; TrueFalse < 2; TrueFalse++)
452               Объявляет — const FString RemappedInputPath = UpgradeInfo.RemapPin(PinState.Key, TrueFalse == 0, false);
453               Если (RemappedInputPath != PinState.Key)
455                 Если (!RedirectedPinPaths.Contains(PinState.Key))
457                   Вызывает RedirectedPinPaths.Add(PinState.Key, RemappedInputPath)
468 Вызывает ApplyPinStates(Node, PinStates, RedirectedPinPaths, bSetupUndoRedo)
470 Если (bSetupUndoRedo)
472   Вызывает GetActionStack()->EndAction(Action)
475 Возвращает true
```

<a id="sym-345982"></a>

## UAnimNextTraitStackUnitNode::GetDefaultNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextTraitStackUnitNode.cpp, строка 8 · function

```
FString UAnimNextTraitStackUnitNode::GetDefaultNodeTitle() const
```

AST · строки 8–17

```
10 Если (Template.Get() != nullptr)
12   Объявляет — FEditorScriptExecutionGuard AllowScripts;
13   Возвращает Template->GetDefaultObject<UUAFGraphNodeTemplate>()->GetTitle().ToString()
16 Возвращает Super::GetNodeTitle()
```

<a id="sym-345983"></a>

## UAnimNextTraitStackUnitNode::GetNodeSubTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextTraitStackUnitNode.cpp, строка 19 · function

```
FString UAnimNextTraitStackUnitNode::GetNodeSubTitle() const
```

AST · строки 19–28

```
21 Если (Template.Get() != nullptr)
23   Объявляет — FEditorScriptExecutionGuard AllowScripts;
24   Возвращает Template->GetDefaultObject<UUAFGraphNodeTemplate>()->GetSubTitle().ToString()
27 Возвращает Super::GetNodeSubTitle()
```

<a id="sym-345984"></a>

## UAnimNextTraitStackUnitNode::GetToolTipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextTraitStackUnitNode.cpp, строка 30 · function

```
FText UAnimNextTraitStackUnitNode::GetToolTipText() const
```

AST · строки 30–39

```
32 Если (Template.Get() != nullptr)
34   Объявляет — FEditorScriptExecutionGuard AllowScripts;
35   Возвращает Template->GetDefaultObject<UUAFGraphNodeTemplate>()->GetTooltipText()
38 Возвращает Super::GetToolTipText()
```

<a id="sym-345985"></a>

## UAnimNextTraitStackUnitNode::GetDefaultNodeColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextTraitStackUnitNode.cpp, строка 41 · function

```
FLinearColor UAnimNextTraitStackUnitNode::GetDefaultNodeColor() const
```

AST · строки 41–50

```
43 Если (Template.Get() != nullptr)
45   Объявляет — FEditorScriptExecutionGuard AllowScripts;
46   Возвращает Template->GetDefaultObject<UUAFGraphNodeTemplate>()->GetColor()
49 Возвращает Super::GetNodeColor()
```

<a id="sym-345986"></a>

## UAnimNextTraitStackUnitNode::GetDefaultNodeIconBrush

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextTraitStackUnitNode.cpp, строка 52 · function

```
const FSlateBrush * UAnimNextTraitStackUnitNode::GetDefaultNodeIconBrush() const
```

AST · строки 52–61

```
54 Если (Template.Get() != nullptr)
56   Объявляет — FEditorScriptExecutionGuard AllowScripts;
57   Возвращает Template->GetDefaultObject<UUAFGraphNodeTemplate>()->GetIconBrush()
60 Возвращает FSlateIcon("UAFAnimGraphUncookedOnlyStyle", "NodeTemplate.DefaultIcon").GetIcon()
```

<a id="sym-345987"></a>

## UAnimNextTraitStackUnitNode::HandlePinDefaultValueChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextTraitStackUnitNode.cpp, строка 63 · function

```
void UAnimNextTraitStackUnitNode::HandlePinDefaultValueChanged(UAnimNextController * InController,URigVMPin * InPin)
```

AST · строки 63–69

```
65 Если (Template.Get() != nullptr)
67   Вызывает Template->GetDefaultObject<UUAFGraphNodeTemplate>()->HandlePinDefaultValueChanged(InController, InPin)
```

<a id="sym-345988"></a>

## UAnimNextTraitStackUnitNode::HandleAssetRenamed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/AnimNextTraitStackUnitNode.cpp, строка 71 · function

```
void UAnimNextTraitStackUnitNode::HandleAssetRenamed(UAnimNextController * InController,const FAssetData & InAssetData,const FString & InOldName)
```

AST · строки 71–77

```
73 Если (Template.Get() != nullptr)
75   Вызывает Template->GetDefaultObject<UUAFGraphNodeTemplate>()->HandleAssetRenamed(InController, this, InAssetData, InOldName)
```

<a id="sym-345989"></a>

## UAnimNextAnimationGraphEntry::GetExportType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 17 · function

```
FAnimNextParamType UAnimNextAnimationGraphEntry::GetExportType() const
```

AST · строки 17–20

```
19 Возвращает FAnimNextParamType::GetType<FAnimNextEntryPoint>()
```

<a id="sym-345990"></a>

## UAnimNextAnimationGraphEntry::GetExportName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 22 · function

```
FName UAnimNextAnimationGraphEntry::GetExportName() const
```

AST · строки 22–25

```
24 Возвращает GraphName
```

<a id="sym-345991"></a>

## UAnimNextAnimationGraphEntry::GetExportAccessSpecifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 27 · function

```
EAnimNextExportAccessSpecifier UAnimNextAnimationGraphEntry::GetExportAccessSpecifier() const
```

AST · строки 27–30

```
29 Возвращает Access
```

<a id="sym-345992"></a>

## UAnimNextAnimationGraphEntry::SetExportAccessSpecifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 32 · function

```
void UAnimNextAnimationGraphEntry::SetExportAccessSpecifier(EAnimNextExportAccessSpecifier InAccessSpecifier,bool bSetupUndoRedo)
```

AST · строки 32–42

```
34 Если (bSetupUndoRedo)
36   Вызывает Modify()
37 Операция — ;
39 Записывает в Access значение InAccessSpecifier
41 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAccessSpecifierChanged)
```

<a id="sym-345993"></a>

## UAnimNextAnimationGraphEntry::GetEntryName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 44 · function

```
FName UAnimNextAnimationGraphEntry::GetEntryName() const
```

AST · строки 44–47

```
46 Возвращает GraphName
```

<a id="sym-345994"></a>

## UAnimNextAnimationGraphEntry::SetEntryName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 49 · function

```
void UAnimNextAnimationGraphEntry::SetEntryName(FName InName,bool bSetupUndoRedo)
```

AST · строки 49–76

```
51 Если (bSetupUndoRedo)
53   Вызывает Modify()
54 Операция — ;
56 Записывает в GraphName значение InName
59 Объявляет — URigVMController* Controller = GetImplementingOuter<IRigVMClientHost>()->GetController(Graph);
60 Перебор — for(URigVMNode* Node : Graph->GetNodes())
62   Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
64     Если (UnitNode->GetScriptStruct() == FRigUnit_AnimNextGraphRoot::StaticStruct())
66       Объявляет — URigVMPin* EntryPointPin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphRoot, EntryPoint));
67       Вызывает check(EntryPointPin)
68       Вызывает check(EntryPointPin->GetDirection() == ERigVMPinDirection::Hidden)
70       Вызывает Controller->SetPinDefaultValue(EntryPointPin->GetPinPath(), InName.ToString(), true, true, false, true)
75 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryRenamed)
```

<a id="sym-345995"></a>

## UAnimNextAnimationGraphEntry::GetGraphName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 78 · function

```
const FName & UAnimNextAnimationGraphEntry::GetGraphName() const
```

Границы Ctags · строки 78–81

```
80 Возвращает GraphName
```

<a id="sym-345996"></a>

## UAnimNextAnimationGraphEntry::GetRigVMGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 83 · function

```
URigVMGraph * UAnimNextAnimationGraphEntry::GetRigVMGraph() const
```

AST · строки 83–86

```
85 Возвращает Graph
```

<a id="sym-345997"></a>

## UAnimNextAnimationGraphEntry::GetEdGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 88 · function

```
URigVMEdGraph * UAnimNextAnimationGraphEntry::GetEdGraph() const
```

AST · строки 88–91

```
90 Возвращает EdGraph
```

<a id="sym-345998"></a>

## UAnimNextAnimationGraphEntry::SetRigVMGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 93 · function

```
void UAnimNextAnimationGraphEntry::SetRigVMGraph(URigVMGraph * InGraph)
```

Выполняет присваивание Graph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в Graph значение InGraph
```

<a id="sym-345999"></a>

## UAnimNextAnimationGraphEntry::SetEdGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Entries/AnimNextAnimationGraphEntry.cpp, строка 98 · function

```
void UAnimNextAnimationGraphEntry::SetEdGraph(URigVMEdGraph * InGraph)
```

AST · строки 98–101

```
100 Записывает в EdGraph значение CastChecked<UAnimNextEdGraph>(InGraph, ECastCheckedType::NullAllowed)
```

<a id="sym-346000"></a>

## UAnimGraphNode_AnimNextGraph::UAnimGraphNode_AnimNextGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 17 · function

```
UAnimGraphNode_AnimNextGraph::UAnimGraphNode_AnimNextGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

