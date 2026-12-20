# Записи 1192001–1193000

[По модулям](README.md) · [Предыдущий том](symbols-1192.md) · [Следующий том](symbols-1194.md)

<a id="sym-1192001"></a>

## FConsoleVariableShadow::AsVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4956 · function

```
class:IConsoleVariable * FConsoleVariableShadow::AsVariable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 4956–4959

```
4958 Возвращает this
```

<a id="sym-1192002"></a>

## FConsoleVariableShadow::IsShadowObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4961 · function

```
bool FConsoleVariableShadow::IsShadowObject() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4961–4964

```
4963 Возвращает true
```

<a id="sym-1192003"></a>

## FConsoleVariableShadow::GetShadowedObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4965 · function

```
IConsoleObject * FConsoleVariableShadow::GetShadowedObject() const
```

AST · строки 4965–4972

```
4967 Если (Bind())
4969   Возвращает RealVariable
4971 Возвращает nullptr
```

<a id="sym-1192004"></a>

## FConsoleVariableShadow::IsDeprecated

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4973 · function

```
bool FConsoleVariableShadow::IsDeprecated() const
```

AST · строки 4973–4976

```
4975 Возвращает bIsDeprecated
```

<a id="sym-1192005"></a>

## FConsoleVariableShadow::IsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4979 · function

```
bool FConsoleVariableShadow::IsVariableBool() const
```

AST · строки 4979–4986

```
4981 Если (Bind())
4983   Возвращает RealVariable->IsVariableBool()
4985 Возвращает false
```

<a id="sym-1192006"></a>

## FConsoleVariableShadow::IsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4987 · function

```
bool FConsoleVariableShadow::IsVariableInt() const
```

AST · строки 4987–4994

```
4989 Если (Bind())
4991   Возвращает RealVariable->IsVariableInt()
4993 Возвращает false
```

<a id="sym-1192007"></a>

## FConsoleVariableShadow::IsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 4995 · function

```
bool FConsoleVariableShadow::IsVariableFloat() const
```

AST · строки 4995–5002

```
4997 Если (Bind())
4999   Возвращает RealVariable->IsVariableFloat()
5001 Возвращает false
```

<a id="sym-1192008"></a>

## FConsoleVariableShadow::IsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5003 · function

```
bool FConsoleVariableShadow::IsVariableString() const
```

AST · строки 5003–5010

```
5005 Если (Bind())
5007   Возвращает RealVariable->IsVariableString()
5009 Возвращает false
```

<a id="sym-1192009"></a>

## FConsoleVariableShadow::AsVariableBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5012 · function

```
class:TConsoleVariableData * FConsoleVariableShadow::AsVariableBool()
```

AST · строки 5012–5019

```
5014 Если (BindForUsage())
5016   Возвращает RealVariable->AsVariableBool()
5018 Возвращает nullptr
```

<a id="sym-1192010"></a>

## FConsoleVariableShadow::AsVariableInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5020 · function

```
class:TConsoleVariableData * FConsoleVariableShadow::AsVariableInt()
```

AST · строки 5020–5027

```
5022 Если (BindForUsage())
5024   Возвращает RealVariable->AsVariableInt()
5026 Возвращает nullptr
```

<a id="sym-1192011"></a>

## FConsoleVariableShadow::AsVariableFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5028 · function

```
class:TConsoleVariableData * FConsoleVariableShadow::AsVariableFloat()
```

AST · строки 5028–5035

```
5030 Если (BindForUsage())
5032   Возвращает RealVariable->AsVariableFloat()
5034 Возвращает nullptr
```

<a id="sym-1192012"></a>

## FConsoleVariableShadow::AsVariableString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5036 · function

```
class:TConsoleVariableData * FConsoleVariableShadow::AsVariableString()
```

AST · строки 5036–5043

```
5038 Если (BindForUsage())
5040   Возвращает RealVariable->AsVariableString()
5042 Возвращает nullptr
```

<a id="sym-1192013"></a>

## FConsoleVariableShadow::GetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5046 · function

```
const TCHAR * FConsoleVariableShadow::GetHelp() const
```

AST · строки 5046–5053

```
5048 Если (Bind())
5050   Возвращает RealVariable->GetHelp()
5052 Возвращает TEXT("")
```

<a id="sym-1192014"></a>

## FConsoleVariableShadow::GetDetailedHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5055 · function

```
FText FConsoleVariableShadow::GetDetailedHelp() const
```

AST · строки 5055–5062

```
5057 Если (Bind())
5059   Возвращает RealVariable->GetDetailedHelp()
5061 Возвращает INVTEXT("")
```

<a id="sym-1192015"></a>

## FConsoleVariableShadow::SetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5064 · function

```
void FConsoleVariableShadow::SetHelp(const TCHAR * Value)
```

AST · строки 5064–5070

```
5066 Если (Bind())
5068   Возвращает RealVariable->SetHelp(Value)
```

<a id="sym-1192016"></a>

## FConsoleVariableShadow::GetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5073 · function

```
EConsoleVariableFlags FConsoleVariableShadow::GetFlags() const
```

AST · строки 5073–5081

```
5075 Если (Bind())
5077   Возвращает RealVariable->GetFlags()
5079 Возвращает (EConsoleVariableFlags)0
```

<a id="sym-1192017"></a>

## FConsoleVariableShadow::SetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5083 · function

```
void FConsoleVariableShadow::SetFlags(const EConsoleVariableFlags Value)
```

AST · строки 5083–5089

```
5085 Если (BindForUsage())
5087   Вызывает RealVariable->SetFlags(Value)
```

<a id="sym-1192018"></a>

## FConsoleVariableShadow::ResolveContext

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5091 · function

```
FConsoleVariableBase::FResolvedContext FConsoleVariableShadow::ResolveContext(const FConsoleVariableBase::FSetContext & Context)
```

AST · строки 5091–5101

```
5093 Если (BindForUsage())
5095   Возвращает RealVariable->ResolveContext(Context)
5097 Объявляет — FResolvedContext Resolved;
5098 Записывает в Resolved.Flags значение Context.Flags
5099 Записывает в Resolved.Tag значение Context.Tag
5100 Возвращает Resolved
```

<a id="sym-1192019"></a>

## FConsoleVariableShadow::Set

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5103 · function

```
void FConsoleVariableShadow::Set(const TCHAR * Value,const FConsoleVariableBase::FResolvedContext & Context)
```

AST · строки 5103–5109

```
5105 Если (BindForUsage())
5107   Вызывает RealVariable->Set(Value, Context)
```

<a id="sym-1192020"></a>

## FConsoleVariableShadow::Unset

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5111 · function

```
void FConsoleVariableShadow::Unset(EConsoleVariableFlags SetBy,FName Tag)
```

AST · строки 5111–5117

```
5113 Если (BindForUsage())
5115   Вызывает RealVariable->Unset(SetBy, Tag)
```

<a id="sym-1192021"></a>

## FConsoleVariableShadow::GetBool

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5119 · function

```
bool FConsoleVariableShadow::GetBool() const
```

AST · строки 5119–5126

```
5121 Если (BindForUsage())
5123   Возвращает RealVariable->GetBool()
5125 Возвращает false
```

<a id="sym-1192022"></a>

## FConsoleVariableShadow::GetInt

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5128 · function

```
int32 FConsoleVariableShadow::GetInt() const
```

AST · строки 5128–5135

```
5130 Если (BindForUsage())
5132   Возвращает RealVariable->GetInt()
5134 Возвращает 0
```

<a id="sym-1192023"></a>

## FConsoleVariableShadow::GetFloat

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5137 · function

```
float FConsoleVariableShadow::GetFloat() const
```

AST · строки 5137–5144

```
5139 Если (BindForUsage())
5141   Возвращает RealVariable->GetFloat()
5143 Возвращает 0
```

<a id="sym-1192024"></a>

## FConsoleVariableShadow::GetString

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5146 · function

```
FString FConsoleVariableShadow::GetString() const
```

AST · строки 5146–5153

```
5148 Если (BindForUsage())
5150   Возвращает RealVariable->GetString()
5152 Возвращает FString()
```

<a id="sym-1192025"></a>

## FConsoleVariableShadow::SetOnChangedCallback

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5155 · function

```
void FConsoleVariableShadow::SetOnChangedCallback(const FConsoleVariableDelegate & Callback)
```

AST · строки 5155–5161

```
5157 Если (Bind())
5159   Вызывает RealVariable->SetOnChangedCallback(Callback)
```

<a id="sym-1192026"></a>

## FConsoleVariableShadow::ClearOnChangedCallback

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5163 · function

```
void FConsoleVariableShadow::ClearOnChangedCallback()
```

AST · строки 5163–5169

```
5165 Если (Bind())
5167   Вызывает RealVariable->ClearOnChangedCallback()
```

<a id="sym-1192027"></a>

## FConsoleVariableShadow::OnChangedDelegate

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5171 · function

```
FConsoleVariableMulticastDelegate & FConsoleVariableShadow::OnChangedDelegate()
```

Границы Ctags · строки 5171–5179

```
5173 Если (Bind())
5175   Возвращает RealVariable->OnChangedDelegate()
5177 Объявляет — static FConsoleVariableMulticastDelegate Dummy;
5178 Возвращает Dummy
```

<a id="sym-1192028"></a>

## FConsoleVariableShadow::GetDefaultValue

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5181 · function

```
FString FConsoleVariableShadow::GetDefaultValue()
```

AST · строки 5181–5188

```
5183 Если (BindForUsage())
5185   Возвращает RealVariable->GetDefaultValue()
5187 Возвращает FString()
```

<a id="sym-1192029"></a>

## FConsoleVariableShadow::LogHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5190 · function

```
void FConsoleVariableShadow::LogHistory(FOutputDevice & Ar)
```

AST · строки 5190–5196

```
5192 Если (Bind())
5194   Вызывает RealVariable->LogHistory(Ar)
```

<a id="sym-1192030"></a>

## FConsoleVariableShadow::GetHistorySize

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5201 · function

```
SIZE_T FConsoleVariableShadow::GetHistorySize()
```

AST · строки 5201–5208

```
5203 Если (Bind())
5205   Возвращает RealVariable->GetHistorySize()
5207 Возвращает 0
```

<a id="sym-1192031"></a>

## FConsoleVariableShadow::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5210 · function

```
void FConsoleVariableShadow::Release()
```

Выполняет присваивание RealVariable из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5210–5214

```
5213 Записывает в RealVariable значение nullptr
```

<a id="sym-1192032"></a>

## FConsoleVariableShadow::GetPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5218 · function

```
TSharedPtr<IConsoleVariable> FConsoleVariableShadow::GetPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName=FString ())
```

AST · строки 5218–5225

```
5220 Если (BindForUsage())
5222   Возвращает RealVariable->GetPlatformValueVariable(PlatformName, DeviceProfileName)
5224 Возвращает nullptr
```

<a id="sym-1192033"></a>

## FConsoleVariableShadow::HasPlatformValueVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5227 · function

```
bool FConsoleVariableShadow::HasPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName=FString ())
```

AST · строки 5227–5234

```
5229 Если (Bind())
5231   Возвращает RealVariable->HasPlatformValueVariable(PlatformName, DeviceProfileName)
5233 Возвращает false
```

<a id="sym-1192034"></a>

## FConsoleVariableShadow::ClearPlatformVariables

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5236 · function

```
void FConsoleVariableShadow::ClearPlatformVariables(FName PlatformName=NAME_None)
```

AST · строки 5236–5242

```
5238 Если (Bind())
5240   Вызывает RealVariable->ClearPlatformVariables(PlatformName)
```

<a id="sym-1192035"></a>

## FConsoleVariableShadow::GetRealObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5247 · function

```
IConsoleObject * FConsoleVariableShadow::GetRealObject() const
```

AST · строки 5247–5250

```
5249 Возвращает RealVariable
```

<a id="sym-1192036"></a>

## FConsoleVariableShadow::SetRealObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5251 · function

```
void FConsoleVariableShadow::SetRealObject(IConsoleObject * Object) const
```

AST · строки 5251–5254

```
5253 Записывает в RealVariable значение (IConsoleVariable*)Object
```

<a id="sym-1192037"></a>

## FConsoleVariableShadow::GetThisName

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5255 · function

```
FString FConsoleVariableShadow::GetThisName() const
```

AST · строки 5255–5258

```
5257 Возвращает IConsoleManager::Get().FindConsoleObjectName(this)
```

<a id="sym-1192038"></a>

## FConsoleCommandShadow::FConsoleCommandShadow

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5268 · function

```
FConsoleCommandShadow::FConsoleCommandShadow(const TCHAR * CVarToShadow,EShadowCVarBehavior InLookupBehavior,EShadowCVarBehavior InUsageBehavior,bool bInIsDeprecated,const TCHAR * InDeprecatedVersion,const TCHAR * InDeprecationMessage)
```

AST · строки 5268–5279

```
5276 Инициализирует — : FConsoleObjectShadowData(CVarToShadow, InLookupBehavior, InUsageBehavior, bInIsDeprecated, InDeprecatedVersion, InDeprecationMessage) , RealCommand(nullptr)
5278 Пустое тело функции.
```

<a id="sym-1192039"></a>

## FConsoleCommandShadow::AsCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5281 · function

```
struct:IConsoleCommand * FConsoleCommandShadow::AsCommand()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 5281–5284

```
5283 Возвращает this
```

<a id="sym-1192040"></a>

## FConsoleCommandShadow::IsDeprecated

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5286 · function

```
bool FConsoleCommandShadow::IsDeprecated() const
```

AST · строки 5286–5289

```
5288 Возвращает bIsDeprecated
```

<a id="sym-1192041"></a>

## FConsoleCommandShadow::GetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5292 · function

```
const TCHAR * FConsoleCommandShadow::GetHelp() const
```

AST · строки 5292–5299

```
5294 Если (Bind())
5296   Возвращает RealCommand->GetHelp()
5298 Возвращает TEXT("")
```

<a id="sym-1192042"></a>

## FConsoleCommandShadow::SetHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5301 · function

```
void FConsoleCommandShadow::SetHelp(const TCHAR * InValue)
```

AST · строки 5301–5307

```
5303 Если (Bind())
5305   Возвращает RealCommand->SetHelp(InValue)
```

<a id="sym-1192043"></a>

## FConsoleCommandShadow::GetDetailedHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5309 · function

```
FText FConsoleCommandShadow::GetDetailedHelp() const
```

AST · строки 5309–5316

```
5311 Если (Bind())
5313   Возвращает RealCommand->GetDetailedHelp()
5315 Возвращает INVTEXT("")
```

<a id="sym-1192044"></a>

## FConsoleCommandShadow::GetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5319 · function

```
EConsoleVariableFlags FConsoleCommandShadow::GetFlags() const
```

AST · строки 5319–5327

```
5321 Если (Bind())
5323   Возвращает RealCommand->GetFlags()
5325 Возвращает (EConsoleVariableFlags)0
```

<a id="sym-1192045"></a>

## FConsoleCommandShadow::SetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5329 · function

```
void FConsoleCommandShadow::SetFlags(const EConsoleVariableFlags Value)
```

AST · строки 5329–5335

```
5331 Если (BindForUsage())
5333   Вызывает RealCommand->SetFlags(Value)
```

<a id="sym-1192046"></a>

## FConsoleCommandShadow::Execute

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5337 · function

```
bool FConsoleCommandShadow::Execute(const TArray<FString> & Args,UWorld * InWorld,class FOutputDevice & OutputDevice)
```

AST · строки 5337–5344

```
5339 Если (BindForUsage())
5341   Возвращает RealCommand->Execute(Args, InWorld, OutputDevice)
5343 Возвращает false
```

<a id="sym-1192047"></a>

## FConsoleCommandShadow::Release

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5346 · function

```
void FConsoleCommandShadow::Release()
```

Выполняет присваивание RealCommand из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5346–5350

```
5349 Записывает в RealCommand значение nullptr
```

<a id="sym-1192048"></a>

## FConsoleCommandShadow::GetRealObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5353 · function

```
IConsoleObject * FConsoleCommandShadow::GetRealObject() const
```

AST · строки 5353–5356

```
5355 Возвращает RealCommand
```

<a id="sym-1192049"></a>

## FConsoleCommandShadow::SetRealObject

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5357 · function

```
void FConsoleCommandShadow::SetRealObject(IConsoleObject * Object) const
```

AST · строки 5357–5360

```
5359 Записывает в RealCommand значение (IConsoleCommand*)Object
```

<a id="sym-1192050"></a>

## FConsoleCommandShadow::GetThisName

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5361 · function

```
FString FConsoleCommandShadow::GetThisName() const
```

AST · строки 5361–5364

```
5363 Возвращает IConsoleManager::Get().FindConsoleObjectName(this)
```

<a id="sym-1192051"></a>

## FAutoConsoleVariableShadow::FAutoConsoleVariableShadow

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5373 · function

```
FAutoConsoleVariableShadow::FAutoConsoleVariableShadow(const TCHAR * Name,const TCHAR * CVarToShadow,EShadowCVarBehavior LookupFailureBehavior)
```

AST · строки 5373–5378

```
5375 Ветка препроцессора — #if !NO_CVARS
5376   Вызывает GetManager().AddShadowConsoleObject(Name, new FConsoleVariableShadow(CVarToShadow, LookupFailureBehavior, EShadowCVarBehavior::NoMessaging, false, nullptr, TEXT("")))
```

<a id="sym-1192052"></a>

## FAutoConsoleVariableDeprecated::FAutoConsoleVariableDeprecated

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5380 · function

```
FAutoConsoleVariableDeprecated::FAutoConsoleVariableDeprecated(const TCHAR * Name,const TCHAR * CVarToShadow,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,EShadowCVarBehavior LookupFailureBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5380–5385

```
5382 Ветка препроцессора — #if !NO_CVARS
5383   Вызывает GetManager().AddShadowConsoleObject(Name, new FConsoleVariableShadow(CVarToShadow, LookupFailureBehavior, UsageBehavior, true, DeprecatedAtVersion, DeprecationMessage))
```

<a id="sym-1192053"></a>

## FAutoConsoleCommandDeprecated::FAutoConsoleCommandDeprecated

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5387 · function

```
FAutoConsoleCommandDeprecated::FAutoConsoleCommandDeprecated(const TCHAR * Name,const TCHAR * CVarToShadow,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,EShadowCVarBehavior LookupFailureBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5387–5392

```
5389 Ветка препроцессора — #if !NO_CVARS
5390   Вызывает GetManager().AddShadowConsoleObject(Name, new FConsoleCommandShadow(CVarToShadow, LookupFailureBehavior, UsageBehavior, true, DeprecatedAtVersion, DeprecationMessage))
```

<a id="sym-1192054"></a>

## FConsoleVariableDeprecatedNoReplace::FConsoleVariableDeprecatedNoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5400 · function

```
FConsoleVariableDeprecatedNoReplace::FConsoleVariableDeprecatedNoReplace(const TCHAR * CVarToShadow,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5400–5404

```
5401 Инициализирует — : FConsoleVariableShadow(CVarToShadow, EShadowCVarBehavior::NoMessaging, UsageBehavior, true, DeprecatedAtVersion, DeprecationMessage)
5402 Пустое тело функции.
```

<a id="sym-1192055"></a>

## FConsoleVariableDeprecatedNoReplace::GetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5406 · function

```
EConsoleVariableFlags FConsoleVariableDeprecatedNoReplace::GetFlags() const
```

AST · строки 5406–5415

```
5408 Если (Bind())
5411   Возвращает (EConsoleVariableFlags)(GetRealObject()->GetFlags() & ~ECVF_Unregistered)
5413 Возвращает (EConsoleVariableFlags)0
```

<a id="sym-1192056"></a>

## FConsoleCommandDeprecatedNoReplace::FConsoleCommandDeprecatedNoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5421 · function

```
FConsoleCommandDeprecatedNoReplace::FConsoleCommandDeprecatedNoReplace(const TCHAR * CVarToShadow,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5421–5425

```
5422 Инициализирует — : FConsoleCommandShadow(CVarToShadow, EShadowCVarBehavior::NoMessaging, UsageBehavior, true, DeprecatedAtVersion, DeprecationMessage)
5423 Пустое тело функции.
```

<a id="sym-1192057"></a>

## FConsoleCommandDeprecatedNoReplace::GetFlags

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5427 · function

```
EConsoleVariableFlags FConsoleCommandDeprecatedNoReplace::GetFlags() const
```

AST · строки 5427–5436

```
5429 Если (Bind())
5432   Возвращает (EConsoleVariableFlags)(GetRealObject()->GetFlags() & ~ECVF_Unregistered)
5434 Возвращает (EConsoleVariableFlags)0
```

<a id="sym-1192058"></a>

## MakeDeprecatedHelp

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5439 · function

```
FString MakeDeprecatedHelp(const TCHAR * Name,const TCHAR * DeprecatedAtVersion,const TCHAR * DeprecationMessage)
```

AST · строки 5439–5448

```
5441 Объявляет — FString Message = DeprecationMessage;
5442 Если (Message.IsEmpty())
5444   Записывает в Message значение FString::Printf(TEXT("'%s' has been deprecated as of UE %s. It should no longer be used."), Name, DeprecatedAtVersion)
5447 Возвращает Message
```

<a id="sym-1192059"></a>

## FCVarDisableDeprecationWarningScope::FCVarDisableDeprecationWarningScope

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5452 · function

```
FCVarDisableDeprecationWarningScope::FCVarDisableDeprecationWarningScope(const bool bInCondition)
```

AST · строки 5452–5459

```
5453 Инициализирует — : bCondition(bInCondition)
5455 Если (bCondition)
5457   Операция — ++GDisabledCount
```

<a id="sym-1192060"></a>

## FCVarDisableDeprecationWarningScope::~FCVarDisableDeprecationWarningScope

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5460 · function

```
FCVarDisableDeprecationWarningScope::~FCVarDisableDeprecationWarningScope()
```

AST · строки 5460–5466

```
5462 Если (bCondition)
5464   Операция — --GDisabledCount
```

<a id="sym-1192061"></a>

## FCVarDisableDeprecationWarningScope::IsDisabled

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5468 · function

```
bool FCVarDisableDeprecationWarningScope::IsDisabled()
```

Результат определяет оператор > для левого операнда GDisabledCount и правого операнда 0.

AST · строки 5468–5471

```
5470 Возвращает GDisabledCount > 0
```

<a id="sym-1192062"></a>

## CreateInPlaceDeprecatedVar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5474 · function

```
IConsoleVariable * CreateInPlaceDeprecatedVar(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,uint32 Flags,CreateVarFuncType CreateVarFunc)
```

AST · строки 5474–5491

```
5476 Ветка препроцессора — #if !NO_CVARS
5478   Объявляет — FString BackingName = FString(Name) + "_dep";
5479   Объявляет — IConsoleVariable* BackingCVar = CreateVarFunc(*MakeDeprecatedHelp(Name, DeprecationArgs.Version, DeprecationArgs.Message), (EConsoleVariableFlags)(Flags| ECVF_Unregistered));
5480   Вызывает GetManager().AddConsoleObject(*BackingName, BackingCVar)
5483   Объявляет — FConsoleVariableDeprecatedNoReplace* DeprecatedCVar = new FConsoleVariableDeprecatedNoReplace(*BackingName, DeprecationArgs.Version, DeprecationArgs.UsageBehavior, DeprecationArgs.Message);
5485   Вызывает GetManager().AddShadowConsoleObject(Name, DeprecatedCVar)
5487   Возвращает BackingCVar
5488   Ветка препроцессора — #else
5489     Возвращает nullptr
```

<a id="sym-1192063"></a>

## CreateInPlaceDeprecatedVar

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5494 · function

```
IConsoleVariable * CreateInPlaceDeprecatedVar(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const T & DefaultValue,uint32 Flags)
```

AST · строки 5494–5501

```
5496 Возвращает CreateInPlaceDeprecatedVar<T>(DeprecationArgs, Name, Flags, [&](const FString& DeprecationHelp, EConsoleVariableFlags ConsoleVariableFlags) { return new FConsoleVariable<T>(DefaultValue, *DeprecationHelp, ConsoleVariableFlags); })
```

<a id="sym-1192064"></a>

## CreateInPlaceDeprecatedVar::__anonb77a71fd0a02

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5498 · function

```
CreateInPlaceDeprecatedVar::__anonb77a71fd0a02(const FString& DeprecationHelp, EConsoleVariableFlags ConsoleVariableFlags)
```

Лямбда AST · строки 5498–5500

```
5497 Захват лямбды — [&]
5499 Возвращает new FConsoleVariable<T>(DefaultValue, *DeprecationHelp, ConsoleVariableFlags)
```

<a id="sym-1192065"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5504 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const T & DefaultValue,uint32 Flags)
```

AST · строки 5504–5507

```
5505 Инициализирует — : TAutoConsoleVariable(CreateInPlaceDeprecatedVar(DeprecationArgs, Name, DefaultValue, Flags))
5506 Пустое тело функции.
```

<a id="sym-1192066"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5509 · prototype

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const int32 & DefaultValue,uint32 Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192067"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5510 · prototype

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const float & DefaultValue,uint32 Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192068"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5511 · prototype

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const bool & DefaultValue,uint32 Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192069"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5512 · prototype

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const FString & DefaultValue,uint32 Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192070"></a>

## CreateInPlaceDeprecatedCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5515 · function

```
void CreateInPlaceDeprecatedCommand(const TCHAR * Name,const CmdType & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5515–5532

```
5517 Ветка препроцессора — #if !NO_CVARS
5518   Вызывает check(Name != nullptr && FCString::Strlen(Name) > 0)
5519   Вызывает check(DeprecatedAtVersion != nullptr && FCString::Strlen(DeprecatedAtVersion) > 0)
5522   Объявляет — FString BackingName = FString(Name) + "_dep";
5523   Объявляет — T* BackingCommand = new T(Command, *MakeDeprecatedHelp(Name, DeprecatedAtVersion, DeprecationMessage), (EConsoleVariableFlags)(ECVF_Default | ECVF_Unregistered));
5524   Вызывает GetManager().AddConsoleObject(*BackingName, BackingCommand)
5527   Объявляет — FConsoleCommandDeprecatedNoReplace* DeprecatedCVar = new FConsoleCommandDeprecatedNoReplace(*BackingName, DeprecatedAtVersion, UsageBehavior, DeprecationMessage);
5529   Вызывает GetManager().AddShadowConsoleObject(Name, DeprecatedCVar)
```

<a id="sym-1192071"></a>

## CreateInPlaceDeprecatedCommandExec

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5534 · function

```
void CreateInPlaceDeprecatedCommandExec(const TCHAR * Name,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5534–5551

```
5536 Ветка препроцессора — #if !NO_CVARS
5537   Вызывает check(Name != nullptr && FCString::Strlen(Name) > 0)
5538   Вызывает check(DeprecatedAtVersion != nullptr && FCString::Strlen(DeprecatedAtVersion) > 0)
5541   Объявляет — FString BackingName = FString(Name) + "_dep";
5542   Объявляет — FConsoleCommandExec* BackingCommand = new FConsoleCommandExec(*MakeDeprecatedHelp(Name, DeprecatedAtVersion, DeprecationMessage), (EConsoleVariableFlags)(ECVF_Default | ECVF_Unregistered));
5543   Вызывает GetManager().AddConsoleObject(*BackingName, BackingCommand)
5546   Объявляет — FConsoleCommandDeprecatedNoReplace* DeprecatedCVar = new FConsoleCommandDeprecatedNoReplace(*BackingName, DeprecatedAtVersion, UsageBehavior, DeprecationMessage);
5548   Вызывает GetManager().AddShadowConsoleObject(Name, DeprecatedCVar)
```

<a id="sym-1192072"></a>

## TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5554 · function

```
TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace(const TCHAR * Name,const T & DefaultValue,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

Передаёт управление CreateInPlaceDeprecatedVar с аргументами FCVarDeprecationArgs{ DeprecatedAtVersion, UsageBehavior, DeprecationMessage }, Name, DefaultValue, ECVF_Default. Сам вызов записан как отдельная инструкция.

AST · строки 5554–5557

```
5556 Вызывает CreateInPlaceDeprecatedVar(FCVarDeprecationArgs{ DeprecatedAtVersion, UsageBehavior, DeprecationMessage }, Name, DefaultValue, ECVF_Default)
```

<a id="sym-1192073"></a>

## TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5560 · prototype

```
TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace(const TCHAR * Name,const int32 & DefaultValue,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

Комментарий исходника

```
because we create a variable whose type is not in the header, we have to instantiate each possible type here
```

<a id="sym-1192074"></a>

## TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5561 · prototype

```
TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace(const TCHAR * Name,const float & DefaultValue,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192075"></a>

## TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5562 · prototype

```
TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace(const TCHAR * Name,const bool & DefaultValue,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192076"></a>

## TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5563 · prototype

```
TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace(const TCHAR * Name,const FString & DefaultValue,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192077"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5565 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

Передаёт управление CreateInPlaceDeprecatedCommandExec с аргументами Name, DeprecatedAtVersion, UsageBehavior, DeprecationMessage. Сам вызов записан как отдельная инструкция.

AST · строки 5565–5568

```
5567 Вызывает CreateInPlaceDeprecatedCommandExec(Name, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192078"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5570 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5570–5573

```
5572 Вызывает CreateInPlaceDeprecatedCommand<FConsoleCommand>(Name, Command, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192079"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5575 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithArgsDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5575–5578

```
5577 Вызывает CreateInPlaceDeprecatedCommand<FConsoleCommandWithArgs>(Name, Command, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192080"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5580 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithOutputDeviceDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5580–5583

```
5582 Вызывает CreateInPlaceDeprecatedCommand<FConsoleCommandWithOutputDevice>(Name, Command, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192081"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5585 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5585–5588

```
5587 Вызывает CreateInPlaceDeprecatedCommand<FConsoleCommanWithArgsAndOutputDevice>(Name, Command, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192082"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5590 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithWorldDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5590–5593

```
5592 Вызывает CreateInPlaceDeprecatedCommand<FConsoleCommandWithWorld>(Name, Command, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192083"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5595 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5595–5598

```
5597 Вызывает CreateInPlaceDeprecatedCommand<FConsoleCommandWithWorldArgsAndOutputDevice>(Name, Command, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192084"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5600 · function

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithWorldAndArgsDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior,const TCHAR * DeprecationMessage)
```

AST · строки 5600–5603

```
5602 Вызывает CreateInPlaceDeprecatedCommand<FConsoleCommandWithWorldAndArgs>(Name, Command, DeprecatedAtVersion, UsageBehavior, DeprecationMessage)
```

<a id="sym-1192085"></a>

## ConsoleVariablePlatformMapping::RegisterShaderPlatformToPlatformMapping

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5614 · function

```
void ConsoleVariablePlatformMapping::RegisterShaderPlatformToPlatformMapping(int ShaderPlatform,FName PlatformName)
```

AST · строки 5614–5621

```
5616 Вызывает checkf(!ShaderPlatformToPlatformMap.Contains(ShaderPlatform) || ShaderPlatformToPlatformMap.FindRef(ShaderPlatform) == PlatformName, TEXT("There's already a platform (%s) targeting ShaderPlatform %d, when setting mapping to %s"), *ShaderPlatformToPlatformMap.FindRef(ShaderPlatform).ToString(), ShaderPlatform, *PlatformName.ToString())
5620 Вызывает ShaderPlatformToPlatformMap.Add(ShaderPlatform, PlatformName)
```

<a id="sym-1192086"></a>

## ConsoleVariablePlatformMapping::RegisterPlatformToDeviceProfileMapping

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5623 · function

```
void ConsoleVariablePlatformMapping::RegisterPlatformToDeviceProfileMapping(FName PlatformName,FName DeviceProfileName)
```

AST · строки 5623–5630

```
5625 Вызывает checkf(!PlatformToDeviceProfileMap.Contains(PlatformName) || PlatformToDeviceProfileMap.FindRef(PlatformName) == DeviceProfileName, TEXT("There's already a DP (%s) being used for platform %s, when setting mapping to %s"), *PlatformToDeviceProfileMap.FindRef(PlatformName).ToString(), *PlatformName.ToString(), *DeviceProfileName.ToString())
5629 Вызывает PlatformToDeviceProfileMap.Add(PlatformName, DeviceProfileName)
```

<a id="sym-1192087"></a>

## ConsoleVariablePlatformMapping::GetShaderPlatformToPlatformMapping

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5632 · function

```
FName ConsoleVariablePlatformMapping::GetShaderPlatformToPlatformMapping(int ShaderPlatform)
```

Возвращает результат ShaderPlatformToPlatformMap.FindRef с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5632–5636

```
5635 Возвращает ShaderPlatformToPlatformMap.FindRef(ShaderPlatform)
```

<a id="sym-1192088"></a>

## ConsoleVariablePlatformMapping::GetPlatformToDeviceProfileMapping

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5638 · function

```
FName ConsoleVariablePlatformMapping::GetPlatformToDeviceProfileMapping(FName PlatformName)
```

Возвращает результат PlatformToDeviceProfileMap.FindRef с аргументами PlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5638–5642

```
5641 Возвращает PlatformToDeviceProfileMap.FindRef(PlatformName)
```

<a id="sym-1192089"></a>

## CreateInPlaceDeprecatedVarRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5648 · function

```
IConsoleVariable * CreateInPlaceDeprecatedVarRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,T & RefValue,uint32 Flags)
```

AST · строки 5648–5655

```
5650 Возвращает CreateInPlaceDeprecatedVar<T>(DeprecationArgs, Name, Flags, [&](const FString& DeprecationHelp, EConsoleVariableFlags ConsoleVariableFlags) { return IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, *DeprecationHelp, ConsoleVariableFlags); })
```

<a id="sym-1192090"></a>

## CreateInPlaceDeprecatedVarRef::__anonb77a71fd0b02

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5652 · function

```
CreateInPlaceDeprecatedVarRef::__anonb77a71fd0b02(const FString& DeprecationHelp, EConsoleVariableFlags ConsoleVariableFlags)
```

Лямбда AST · строки 5652–5654

```
5651 Захват лямбды — [&]
5653 Возвращает IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, *DeprecationHelp, ConsoleVariableFlags)
```

<a id="sym-1192091"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5657 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,bool DefaultValue,const TCHAR * Help)
```

AST · строки 5657–5660

```
5658 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5659 Пустое тело функции.
```

<a id="sym-1192092"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5662 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,int32 DefaultValue,const TCHAR * Help)
```

AST · строки 5662–5665

```
5663 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5664 Пустое тело функции.
```

<a id="sym-1192093"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5667 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,float DefaultValue,const TCHAR * Help)
```

AST · строки 5667–5670

```
5668 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5669 Пустое тело функции.
```

<a id="sym-1192094"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5672 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help)
```

AST · строки 5672–5675

```
5673 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5674 Пустое тело функции.
```

<a id="sym-1192095"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5677 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,bool DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5677–5681

```
5678 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5680 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192096"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5683 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5683–5687

```
5684 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5686 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192097"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5689 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,float DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5689–5693

```
5690 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5692 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192098"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5695 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5695–5699

```
5696 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariable(Name, DefaultValue, Help, Flags))
5698 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192099"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5701 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,int32 & RefValue,const TCHAR * Help)
```

AST · строки 5701–5704

```
5702 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5703 Пустое тело функции.
```

<a id="sym-1192100"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5706 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,int32 & RefValue,uint32 Flags)
```

AST · строки 5706–5709

```
5707 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5708 Пустое тело функции.
```

<a id="sym-1192101"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5711 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,float & RefValue,const TCHAR * Help)
```

AST · строки 5711–5714

```
5712 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5713 Пустое тело функции.
```

<a id="sym-1192102"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5716 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,float & RefValue,uint32 Flags)
```

AST · строки 5716–5719

```
5717 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5718 Пустое тело функции.
```

<a id="sym-1192103"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5721 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,bool & RefValue,const TCHAR * Help)
```

AST · строки 5721–5724

```
5722 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5723 Пустое тело функции.
```

<a id="sym-1192104"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5726 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,bool & RefValue,uint32 Flags)
```

AST · строки 5726–5729

```
5727 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5728 Пустое тело функции.
```

<a id="sym-1192105"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5731 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,FString & RefValue,const TCHAR * Help)
```

AST · строки 5731–5734

```
5732 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5733 Пустое тело функции.
```

<a id="sym-1192106"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5736 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FString & RefValue,uint32 Flags)
```

AST · строки 5736–5739

```
5737 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5738 Пустое тело функции.
```

<a id="sym-1192107"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5741 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,FName & RefValue,const TCHAR * Help)
```

AST · строки 5741–5744

```
5742 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5743 Пустое тело функции.
```

<a id="sym-1192108"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5746 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FName & RefValue,uint32 Flags)
```

AST · строки 5746–5749

```
5747 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5748 Пустое тело функции.
```

<a id="sym-1192109"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5751 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,int32 & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5751–5755

```
5752 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5754 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192110"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5757 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,int32 & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

AST · строки 5757–5761

```
5758 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5760 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192111"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5763 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,float & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5763–5767

```
5764 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5766 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192112"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5769 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,float & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

AST · строки 5769–5773

```
5770 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5772 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192113"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5775 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,bool & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5775–5779

```
5776 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5778 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192114"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5781 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,bool & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

AST · строки 5781–5785

```
5782 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5784 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192115"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5787 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,FString & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 5787–5791

```
5788 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleVariableRef(Name, RefValue, Help, Flags))
5790 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192116"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5793 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FString & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

AST · строки 5793–5797

```
5794 Инициализирует — : FAutoConsoleObject(CreateInPlaceDeprecatedVarRef(DeprecationArgs, Name, RefValue, Flags))
5796 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1192117"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5799 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandDelegate & Command)
```

AST · строки 5799–5802

```
5800 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5801 Пустое тело функции.
```

<a id="sym-1192118"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5804 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsDelegate & Command)
```

AST · строки 5804–5807

```
5805 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5806 Пустое тело функции.
```

<a id="sym-1192119"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5809 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command)
```

AST · строки 5809–5812

```
5810 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5811 Пустое тело функции.
```

<a id="sym-1192120"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5814 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command)
```

AST · строки 5814–5817

```
5815 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5816 Пустое тело функции.
```

<a id="sym-1192121"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5819 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command)
```

AST · строки 5819–5822

```
5820 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5821 Пустое тело функции.
```

<a id="sym-1192122"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5824 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command)
```

AST · строки 5824–5827

```
5825 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5826 Пустое тело функции.
```

<a id="sym-1192123"></a>

## FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5829 · function

```
FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command)
```

AST · строки 5829–5832

```
5830 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5831 Пустое тело функции.
```

<a id="sym-1192124"></a>

## FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5834 · function

```
FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldAndArgsDelegate & Command)
```

AST · строки 5834–5837

```
5835 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5836 Пустое тело функции.
```

<a id="sym-1192125"></a>

## FAutoConsoleCommandWithArgsAndOutputDevice::FAutoConsoleCommandWithArgsAndOutputDevice

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5839 · function

```
FAutoConsoleCommandWithArgsAndOutputDevice::FAutoConsoleCommandWithArgsAndOutputDevice(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command)
```

AST · строки 5839–5842

```
5840 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5841 Пустое тело функции.
```

<a id="sym-1192126"></a>

## FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5844 · function

```
FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command)
```

AST · строки 5844–5847

```
5845 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5846 Пустое тело функции.
```

<a id="sym-1192127"></a>

## FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice

Source/Runtime/Core/Private/HAL/ConsoleManager.cpp, строка 5849 · function

```
FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command)
```

AST · строки 5849–5852

```
5850 Инициализирует — : FAutoConsoleObject(IConsoleManager::Get().RegisterConsoleCommand(Name, Help, Command, Flags))
5851 Пустое тело функции.
```

<a id="sym-1192128"></a>

## FConsoleManager::FConsoleManager

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 11 · prototype

```
FConsoleManager::FConsoleManager()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191931)

<a id="sym-1192129"></a>

## FConsoleManager::~FConsoleManager

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 12 · prototype

```
FConsoleManager::~FConsoleManager()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191932)

<a id="sym-1192130"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 14 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,bool DefaultValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191933)

<a id="sym-1192131"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 15 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191934)

<a id="sym-1192132"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 16 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,float DefaultValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191935)

<a id="sym-1192133"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 17 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191936)

<a id="sym-1192134"></a>

## FConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 18 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariable(const TCHAR * Name,const FString & DefaultValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191937)

<a id="sym-1192135"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 20 · prototype

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,int32 DefaultValue,TFunction<int32 ()> Getter,TFunction<void (const int32 &)> Setter,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191834)

<a id="sym-1192136"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 21 · prototype

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,float DefaultValue,TFunction<float ()> Getter,TFunction<void (const float &)> Setter,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191835)

<a id="sym-1192137"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 22 · prototype

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,bool DefaultValue,TFunction<bool ()> Getter,TFunction<void (const bool &)> Setter,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191836)

<a id="sym-1192138"></a>

## FConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 23 · prototype

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,const FString & DefaultValue,TFunction<FString ()> Getter,TFunction<void (const FString &)> Setter,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191837)

<a id="sym-1192139"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 25 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,bool & RefValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191938)

<a id="sym-1192140"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 26 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,int32 & RefValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191939)

<a id="sym-1192141"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 27 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,float & RefValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191940)

<a id="sym-1192142"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 28 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,FString & RefValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191941)

<a id="sym-1192143"></a>

## FConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 29 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,FName & RefValue,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191942)

<a id="sym-1192144"></a>

## FConsoleManager::RegisterConsoleVariableBitRef

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 30 · prototype

```
IConsoleVariable * FConsoleManager::RegisterConsoleVariableBitRef(const TCHAR * CVarName,const TCHAR * FlagName,uint32 BitNumber,uint8 * Force0MaskPtr,uint8 * Force1MaskPtr,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191893)

<a id="sym-1192145"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 32 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandDelegate & Command,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191943)

<a id="sym-1192146"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 33 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsDelegate & Command,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191945)

<a id="sym-1192147"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 34 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191946)

<a id="sym-1192148"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 35 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldAndArgsDelegate & Command,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191947)

<a id="sym-1192149"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 36 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191948)

<a id="sym-1192150"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 37 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191949)

<a id="sym-1192151"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 38 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191950)

<a id="sym-1192152"></a>

## FConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 39 · prototype

```
IConsoleCommand * FConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191944)

<a id="sym-1192153"></a>

## FConsoleManager::OnCVarUnregistered

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 41 · prototype

```
FConsoleVariableMulticastDelegate & FConsoleManager::OnCVarUnregistered()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191982)

<a id="sym-1192154"></a>

## FConsoleManager::OnConsoleObjectUnregistered

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 42 · prototype

```
FConsoleObjectWithNameMulticastDelegate & FConsoleManager::OnConsoleObjectUnregistered()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191983)

<a id="sym-1192155"></a>

## FConsoleManager::FindConsoleObjectName

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 44 · prototype

```
FString FConsoleManager::FindConsoleObjectName(const IConsoleObject * Obj) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191970)

<a id="sym-1192156"></a>

## FConsoleManager::FindConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 45 · prototype

```
IConsoleObject * FConsoleManager::FindConsoleObject(const TCHAR * Name,bool bTrackFrequentCalls=true) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191952)

<a id="sym-1192157"></a>

## FConsoleManager::FindConsoleVariable

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 46 · prototype

```
IConsoleVariable * FConsoleManager::FindConsoleVariable(const TCHAR * Name,bool bTrackFrequentCalls=true) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191951)

<a id="sym-1192158"></a>

## FConsoleManager::RegisterConsoleVariableSink_Handle

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 48 · prototype

```
FConsoleVariableSinkHandle FConsoleManager::RegisterConsoleVariableSink_Handle(const FConsoleCommandDelegate & Command)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191904)

<a id="sym-1192159"></a>

## FConsoleManager::UnregisterConsoleVariableSink_Handle

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 49 · prototype

```
void FConsoleManager::UnregisterConsoleVariableSink_Handle(FConsoleVariableSinkHandle Handle)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191905)

<a id="sym-1192160"></a>

## FConsoleManager::CallAllConsoleVariableSinks

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 50 · prototype

```
void FConsoleManager::CallAllConsoleVariableSinks()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191903)

<a id="sym-1192161"></a>

## FConsoleManager::ForEachConsoleObjectThatStartsWith

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 52 · prototype

```
void FConsoleManager::ForEachConsoleObjectThatStartsWith(const FConsoleObjectVisitor & Visitor,const TCHAR * ThatStartsWith) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191958)

<a id="sym-1192162"></a>

## FConsoleManager::ForEachConsoleObjectThatContains

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 53 · prototype

```
void FConsoleManager::ForEachConsoleObjectThatContains(const FConsoleObjectVisitor & Visitor,const TCHAR * ThatContains) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191959)

<a id="sym-1192163"></a>

## FConsoleManager::ProcessUserConsoleInput

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 54 · prototype

```
bool FConsoleManager::ProcessUserConsoleInput(const TCHAR * InInput,FOutputDevice & Ar,UWorld * InWorld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192164"></a>

## FConsoleManager::AddConsoleHistoryEntry

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 55 · prototype

```
void FConsoleManager::AddConsoleHistoryEntry(const TCHAR * Key,const TCHAR * Input)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191975)

<a id="sym-1192165"></a>

## FConsoleManager::GetConsoleHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 56 · prototype

```
void FConsoleManager::GetConsoleHistory(const TCHAR * Key,TArray<FString> & Out)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191976)

<a id="sym-1192166"></a>

## FConsoleManager::IsNameRegistered

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 57 · prototype

```
bool FConsoleManager::IsNameRegistered(const TCHAR * Name) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191977)

<a id="sym-1192167"></a>

## FConsoleManager::RegisterThreadPropagation

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 58 · prototype

```
void FConsoleManager::RegisterThreadPropagation(uint32 ThreadId,IConsoleThreadPropagation * InCallback)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191978)

<a id="sym-1192168"></a>

## FConsoleManager::UnregisterConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 59 · prototype

```
void FConsoleManager::UnregisterConsoleObject(IConsoleObject * Object,bool bKeepState)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191954)

<a id="sym-1192169"></a>

## FConsoleManager::UnsetAllConsoleVariablesWithTag

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 60 · prototype

```
void FConsoleManager::UnsetAllConsoleVariablesWithTag(FName Tag,EConsoleVariableFlags Priority)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191984)

<a id="sym-1192170"></a>

## FConsoleManager::BatchUpdateTag

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 61 · prototype

```
void FConsoleManager::BatchUpdateTag(FName Tag,const TMap<FName,FString> & CVarsAndValues)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191985)

<a id="sym-1192171"></a>

## FConsoleManager::LoadAllPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 64 · prototype

```
void FConsoleManager::LoadAllPlatformCVars(FName PlatformName,const FString & DeviceProfileName=FString ())
```

[Разбор связанной реализации](symbols-1192.md#sym-1191986)

<a id="sym-1192172"></a>

## FConsoleManager::ClearAllPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 65 · prototype

```
void FConsoleManager::ClearAllPlatformCVars(FName PlatformName=NAME_None,const FString & DeviceProfileName=FString ())
```

[Разбор связанной реализации](symbols-1192.md#sym-1191990)

<a id="sym-1192173"></a>

## FConsoleManager::PreviewPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 66 · prototype

```
void FConsoleManager::PreviewPlatformCVars(FName PlatformName,const FString & DeviceProfileName,FName PreviewModeTag)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191988)

<a id="sym-1192174"></a>

## FConsoleManager::StompPlatformCVars

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 67 · prototype

```
void FConsoleManager::StompPlatformCVars(FName PlatformName,const FString & DeviceProfileName,FName Tag,EConsoleVariableFlags SetBy,EConsoleVariableFlags RequiredFlags,EConsoleVariableFlags DisallowedFlags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191989)

<a id="sym-1192175"></a>

## FConsoleManager::AddConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 75 · prototype

```
IConsoleObject * FConsoleManager::AddConsoleObject(const TCHAR * Name,IConsoleObject * Obj)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191968)

Комментарий исходника

```
@param Name must not be 0, must not be empty
@param Obj must not be 0
@return 0 if the name was already in use
```

<a id="sym-1192176"></a>

## FConsoleManager::AddShadowConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 80 · prototype

```
void FConsoleManager::AddShadowConsoleObject(const TCHAR * Name,IConsoleObject * Obj)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191967)

Комментарий исходника

```
Similar to AddConsoleObject, but it just adds it without any flag checking or preexisting var checking
```

<a id="sym-1192177"></a>

## FConsoleManager::GetThreadPropagationCallback

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 83 · prototype

```
IConsoleThreadPropagation * FConsoleManager::GetThreadPropagationCallback()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191979)

Комментарий исходника

```
Internally needed for ECVF_RenderThreadSafe
```

<a id="sym-1192178"></a>

## FConsoleManager::IsThreadPropagationThread

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 86 · prototype

```
bool FConsoleManager::IsThreadPropagationThread()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191980)

Комментарий исходника

```
Internally needed for ECVF_RenderThreadSafe
```

<a id="sym-1192179"></a>

## FConsoleManager::OnCVarChanged

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 88 · prototype

```
void FConsoleManager::OnCVarChanged()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191981)

<a id="sym-1192180"></a>

## FConsoleManager::DumpObjects

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 89 · prototype

```
void FConsoleManager::DumpObjects(const TCHAR * Params,FOutputDevice & InAr,bool bDisplayCommands) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191961)

<a id="sym-1192181"></a>

## FConsoleManager::OnCreatedPlatformCVar

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 92 · prototype

```
void FConsoleManager::OnCreatedPlatformCVar(IConsoleVariable * MainVariable,TSharedPtr<IConsoleVariable> PlatformVariable,FName PlatformKey)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191963)

<a id="sym-1192182"></a>

## FConsoleManager::RegisterDelegatedConsoleVariableImpl

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 98 · prototype

```
IConsoleVariable * FConsoleManager::RegisterDelegatedConsoleVariableImpl(const TCHAR * Name,T DefaultValue,TFunction<T ()> Getter,TFunction<void (const T &)> Setter,const TCHAR * Help,uint32 Flags)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191833)

<a id="sym-1192183"></a>

## FConsoleManager::MatchPartialName

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 107 · prototype

```
bool FConsoleManager::MatchPartialName(const TCHAR * Stream,const TCHAR * Pattern)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191971)

Комментарий исходника

```
@param Stream must not be 0
@param Pattern must not be 0
```

<a id="sym-1192184"></a>

## FConsoleManager::MatchSubstring

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 110 · prototype

```
bool FConsoleManager::MatchSubstring(const TCHAR * Stream,const TCHAR * Pattern)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191972)

Комментарий исходника

```
Returns true if Pattern is found in Stream, case insensitive.
```

<a id="sym-1192185"></a>

## FConsoleManager::GetTextSection

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 116 · prototype

```
FString FConsoleManager::GetTextSection(const TCHAR * & It)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191969)

Комментарий исходника

```
Get string till whitespace, jump over whitespace
inefficient but this code is not performance critical
```

<a id="sym-1192186"></a>

## FConsoleManager::FindConsoleObjectUnfiltered

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 119 · prototype

```
IConsoleObject * FConsoleManager::FindConsoleObjectUnfiltered(const TCHAR * Name) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191953)

Комментарий исходника

```
same as FindConsoleObject() but ECVF_CreatedFromIni are not filtered out (for internal use)
```

<a id="sym-1192187"></a>

## FConsoleManager::UnregisterConsoleObject

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 129 · prototype

```
void FConsoleManager::UnregisterConsoleObject(const TCHAR * Name,bool bKeepState)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191955)

Комментарий исходника

```
Unregisters a console variable or command, if that object was registered. For console variables, this will
actually only "deactivate" the variable so if it becomes registered again the state may persist (unless
bKeepState is false).

@param Name Name of the console object to remove (not case sensitive)
@param bKeepState if the current state is kept in memory until a cvar with the same name is registered
```

<a id="sym-1192188"></a>

## FConsoleManager::LoadHistoryIfNeeded

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 132 · prototype

```
void FConsoleManager::LoadHistoryIfNeeded()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191956)

Комментарий исходника

```
Reads HistoryEntriesMap from the .ini file (if not already loaded)
```

<a id="sym-1192189"></a>

## FConsoleManager::SaveHistory

Source/Runtime/Core/Private/HAL/ConsoleManager.h, строка 135 · prototype

```
void FConsoleManager::SaveHistory()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191957)

Комментарий исходника

```
Writes HistoryEntriesMap to the .ini file
```

<a id="sym-1192190"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 12 · prototype

```
CSV_DEFINE_CATEGORY(DiskIO,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1192191"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDiskIO,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1192192"></a>

## __anonc73070220102

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 20 · function

```
__anonc73070220102
```

Лямбда AST · строки 20–23

```
19 Захват лямбды — []
21 Вызывает UE_LOGF(LogDiskIO, Display, "Disk I/O short term stats:")
22 Вызывает GDiskUtilizationTracker.GetShortTermStats().Dump()
```

<a id="sym-1192193"></a>

## FDiskUtilizationTracker::UtilizationStats::Dump

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 26 · function

```
void FDiskUtilizationTracker::UtilizationStats::Dump() const
```

Границы Ctags · строки 26–31

```
28 Вызывает UE_LOGF(LogDiskIO, Display, "Total Reads: %llu Total Bytes Read: %llu", TotalReads, TotalBytesRead)
29 Вызывает UE_LOGF(LogDiskIO, Display, "Total IO Time: %fs Total Idle Time: %fs", TotalIOTime, TotalIdleTime)
30 Вызывает UE_LOGF(LogDiskIO, Display, "Read Throughput: %fMB/s Pct Time Idle: %f%%", GetReadThrougputMBS(), GetPercentTimeIdle())
```

<a id="sym-1192194"></a>

## FDiskUtilizationTracker::GetThrottleRateMBS

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 33 · function

```
float FDiskUtilizationTracker::GetThrottleRateMBS()
```

AST · строки 33–43

```
35 Объявляет — float ThrottledThroughputMBs = 0.0f;
36 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ThrottleDiskIOMBS="), ThrottledThroughputMBs)
37 Если (ThrottledThroughputMBs > 0.0f)
39   Вызывает UE_LOGF(LogDiskIO, Warning, "Disk IO will be throttled to %fMB/s", ThrottledThroughputMBs)
42 Возвращает ThrottledThroughputMBs
```

<a id="sym-1192195"></a>

## FDiskUtilizationTracker::StartRead

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 45 · function

```
void FDiskUtilizationTracker::StartRead(uint64 InReadBytes,uint64 InSeekDistance)
```

AST · строки 45–95

```
47 Объявляет — static bool bBreak = false;
49 Объявляет — bool bReset = bResetShortTermStats.AtomicSet(false);
51 Если (bReset)
53   Вызывает ShortTermStats.Reset()
54   Вызывает UE_LOGF(LogDiskIO, Display, "Short term stats reset")
55   Записывает в bBreak значение true
59 Операция — LongTermStats.TotalReads++
60 Операция — ShortTermStats.TotalReads++
63 Если (InSeekDistance > 0)
65   Операция — LongTermStats.TotalSeeks++
66   Операция — ShortTermStats.TotalSeeks++
68   Обновляет LongTermStats.TotalSeekDistance операцией += с InSeekDistance
69   Обновляет ShortTermStats.TotalSeekDistance операцией += с InSeekDistance
73 Объявляет — FScopeLock Lock(&CriticalSection);
75 Если (InFlightReads == 0)
78   Записывает в ReadStartCycle значение FPlatformTime::Cycles64()
81   Если (IdleStartCycle > 0)
83     Объявляет — const double IdleTime = double(ReadStartCycle - IdleStartCycle) * FPlatformTime::GetSecondsPerCycle64();
85     Обновляет LongTermStats.TotalIdleTime операцией += с IdleTime
86     Обновляет ShortTermStats.TotalIdleTime операцией += с bReset ? 0 : IdleTime
88     Вызывает CSV_CUSTOM_STAT(DiskIO, AccumulatedIdleTime, float(IdleTime), ECsvCustomStatOp::Accumulate)
92 Обновляет InFlightBytes операцией += с InReadBytes
93 Операция — InFlightReads++
```

<a id="sym-1192196"></a>

## FDiskUtilizationTracker::FinishRead

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 97 · function

```
void FDiskUtilizationTracker::FinishRead()
```

AST · строки 97–139

```
101 Объявляет — FScopeLock Lock(&CriticalSection);
102 Вызывает check(InFlightReads > 0)
104 Если (--InFlightReads == 0)
106   Ветка препроцессора — #if !UE_BUILD_SHIPPING
107     Объявляет — static const float ThrottledThroughputBS = GetThrottleRateMBS() * 1024 * 1024;
109     Если ((ThrottledThroughputBS > 0.0f) && (LongTermStats.GetReadThrougputBS() > ThrottledThroughputBS))
111       Объявляет — const double IOTime = double(FPlatformTime::Cycles64() - ReadStartCycle) * FPlatformTime::GetSecondsPerCycle64();
112       Объявляет — const double ThrottledIOTime = (double(LongTermStats.TotalBytesRead + InFlightBytes) / ThrottledThroughputBS) - LongTermStats.TotalIOTime;
114       Если (IOTime < ThrottledIOTime)
116         Вызывает FPlatformProcess::Sleep(float(ThrottledIOTime - IOTime))
121   Записывает в IdleStartCycle значение FPlatformTime::Cycles64()
124   Объявляет — const double IOTime = double(IdleStartCycle - ReadStartCycle) * FPlatformTime::GetSecondsPerCycle64();
126   Обновляет LongTermStats.TotalIOTime операцией += с IOTime
127   Обновляет ShortTermStats.TotalIOTime операцией += с IOTime
129   Обновляет LongTermStats.TotalBytesRead операцией += с InFlightBytes
130   Обновляет ShortTermStats.TotalBytesRead операцией += с InFlightBytes
132   Вызывает CSV_CUSTOM_STAT(DiskIO, AccumulatedIOTime, float(IOTime), ECsvCustomStatOp::Accumulate)
134   Записывает в InFlightBytes значение 0
138 Вызывает MaybePrint()
```

<a id="sym-1192197"></a>

## FDiskUtilizationTracker::MaybePrint

Source/Runtime/Core/Private/HAL/DiskUtilizationTracker.cpp, строка 141 · function

```
void FDiskUtilizationTracker::MaybePrint()
```

AST · строки 141–216

```
143 Ветка препроцессора — #if !UE_BUILD_SHIPPING && SPEW_DISK_UTILIZATION
144   Объявляет — static double LastPrintSeconds = 0.0;
146   Объявляет — double CurrentSeconds = FPlatformTime::Seconds();
149   Если (((LastPrintSeconds == 0.0) || ((CurrentSeconds - LastPrintSeconds) > PrintFrequencySeconds)) && (TotalIOTime > 0.0))
153     Объявляет — static uint64 LastReads = 0;
154     Объявляет — static uint64 LastBytesRead = 0;
156     Объявляет — static double LastIOTime = 0.0;
157     Объявляет — static double LastIdleTime = 0.0;
159     Объявляет — static uint32 LastSeeks = 0;
160     Объявляет — static uint64 LastSeekDistance = 0;
162     Если ((LastPrintSeconds > 0.0) && (TotalBytesRead > LastBytesRead))
164       Объявляет — float TimeInterval = CurrentSeconds - LastPrintSeconds;
166       Объявляет — double RecentIOTime = TotalIOTime - LastIOTime;
167       Объявляет — double RecentIdleTime = TotalIdleTime - LastIdleTime;
169       Объявляет — float Utilization = float(100.0 * RecentIOTime / (RecentIOTime + RecentIdleTime));
171       Объявляет — uint64 RecentBytesRead = TotalBytesRead - LastBytesRead;
173       Объявляет — double OverallThroughput = double(RecentBytesRead) / (RecentIOTime + RecentIdleTime) / (1024 * 1024);
174       Объявляет — double ReadThroughput = double(RecentBytesRead) / RecentIOTime / (1024 * 1024);
176       Объявляет — uint32 RecentSeeks = NumSeeks - LastSeeks;
177       Объявляет — uint64 RecentSeekDistance = TotalSeekDistance - LastSeekDistance;
179       Объявляет — double KBPerSeek = RecentSeeks ? double(RecentBytesRead) / (1024 * RecentSeeks) : 0;
180       Объявляет — double AvgSeek = RecentSeeks ? double(RecentSeekDistance) / double(RecentSeeks) : 0;
182       Объявляет — uint64 RecentReads = NumReads - LastReads;
184       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Recent Disk Utilization: %5.2f%% over %6.2fs\t%.2f MB/s\t%.2f Actual MB/s\t(%d Reads, %d Seeks, %.2f kbytes / seek, %.2f ave seek)\r\n"), Utilization, TimeInterval, OverallThroughput, ReadThroughput, RecentReads, RecentSeeks, KBPerSeek, AvgSeek)
188     Записывает в LastReads значение NumReads
189     Записывает в LastBytesRead значение TotalBytesRead
191     Записывает в LastIOTime значение TotalIOTime
192     Записывает в LastIdleTime значение TotalIOTime
194     Записывает в LastSeeks значение NumSeeks
195     Записывает в LastSeekDistance значение TotalSeekDistance
200     Объявляет — float Utilization = float(100.0 * TotalIOTime / (TotalIOTime + TotalIdleTime));
202     Объявляет — double OverallThroughput = GetOverallThroughputMBS();
203     Объявляет — double ReadThroughput = GetReadThrougputMBS();
205     Объявляет — double KBPerSeek = NumSeeks ? double(TotalBytesRead) / (1024 * NumSeeks) : 0;
206     Объявляет — double AvgSeek = NumSeeks ? double(TotalSeekDistance) / double(NumSeeks) : 0;
208     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Overall Disk Utilization: %5.2f%%\t%.2f MB/s\t%.2f Actual MB/s\t(%d Reads, %d Seeks, %.2f kbytes / seek, %.2f ave seek)\r\n"), Utilization, OverallThroughput, ReadThroughput, NumReads, NumSeeks, KBPerSeek, AvgSeek)
213   Записывает в LastPrintSeconds значение CurrentSeconds
```

<a id="sym-1192198"></a>

## ReportInteractiveEnsure

Source/Runtime/Core/Private/HAL/ExceptionHandling.cpp, строка 31 · function

```
void ReportInteractiveEnsure(const TCHAR * InMessage)
```

AST · строки 31–41

```
33 Записывает в GEnsureShowsCRC значение true
35 Ветка препроцессора — #if PLATFORM_USE_REPORT_ENSURE
36   Вызывает GLog->FlushThreadedLogs()
37   Вызывает ReportEnsure(InMessage, nullptr)
40 Записывает в GEnsureShowsCRC значение false
```

<a id="sym-1192199"></a>

## IsInteractiveEnsureMode

Source/Runtime/Core/Private/HAL/ExceptionHandling.cpp, строка 43 · function

```
bool IsInteractiveEnsureMode()
```

AST · строки 43–46

```
45 Возвращает GEnsureShowsCRC
```

<a id="sym-1192200"></a>

## FFeedbackContextAnsi::LocalPrint

Source/Runtime/Core/Private/HAL/FeedbackContextAnsi.cpp, строка 7 · function

```
void FFeedbackContextAnsi::LocalPrint(const TCHAR * Str)
```

AST · строки 7–19

```
9 Ветка препроцессора — #if PLATFORM_APPLE || PLATFORM_UNIX
10   Вызывает printf("%s", (const char*)StringCast<UTF8CHAR>(Str).Get())
11   Ветка препроцессора — #elif PLATFORM_MICROSOFT
12     Вызывает wprintf(TEXT("%ls"), Str)
13     Ветка препроцессора — #else
16       Вызывает FPlatformMisc::LocalPrint(Str)
18 Вызывает fflush(stdout)
```

<a id="sym-1192201"></a>

## FFeedbackContextAnsi::IsUsingLocalPrint

Source/Runtime/Core/Private/HAL/FeedbackContextAnsi.cpp, строка 21 · function

```
bool FFeedbackContextAnsi::IsUsingLocalPrint() const
```

AST · строки 21–30

```
26 Объявляет — static bool bIsUsingLocalPrint = !FParse::Param(FCommandLine::Get(), TEXT("stdout")) && (!GLogConsole || !GLogConsole->IsShown());
29 Возвращает bIsUsingLocalPrint
```

<a id="sym-1192202"></a>

## FFeedbackContextAnsi::Serialize

Source/Runtime/Core/Private/HAL/FeedbackContextAnsi.cpp, строка 32 · function

```
void FFeedbackContextAnsi::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление Serialize с аргументами V, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Serialize(V, Verbosity, Category, -1.0)
```

<a id="sym-1192203"></a>

## FFeedbackContextAnsi::Serialize

Source/Runtime/Core/Private/HAL/FeedbackContextAnsi.cpp, строка 37 · function

```
void FFeedbackContextAnsi::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 37–53

```
39 Если (IsUsingLocalPrint() && (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning || Verbosity == ELogVerbosity::Display))
41   Объявляет — TStringBuilder<512> Line;
42   Вызывает FormatLine(Line, V, Verbosity, Category, Time)
43   Вызывает Line.AppendChar(TEXT('\n'))
44   Вызывает LocalPrint(*Line)
47 Вызывает FFeedbackContext::Serialize(V, Verbosity, Category, Time)
49 Если (AuxOut)
51   Вызывает AuxOut->Serialize(V, Verbosity, Category, Time)
```

<a id="sym-1192204"></a>

## FFeedbackContextAnsi::SerializeRecord

Source/Runtime/Core/Private/HAL/FeedbackContextAnsi.cpp, строка 55 · function

```
void FFeedbackContextAnsi::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 55–72

```
57 Объявляет — const ELogVerbosity::Type Verbosity = Record.GetVerbosity();
58 Если (IsUsingLocalPrint() && (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning || Verbosity == ELogVerbosity::Display))
60   Объявляет — TStringBuilder<512> Line;
61   Вызывает FormatRecordLine(Line, Record)
62   Вызывает Line.AppendChar(TEXT('\n'))
63   Вызывает LocalPrint(*Line)
66 Вызывает FFeedbackContext::SerializeRecord(Record)
68 Если (AuxOut)
70   Вызывает AuxOut->SerializeRecord(Record)
```

<a id="sym-1192205"></a>

## FFeedbackContextAnsi::YesNof

Source/Runtime/Core/Private/HAL/FeedbackContextAnsi.cpp, строка 74 · function

```
bool FFeedbackContextAnsi::YesNof(const FText & Question)
```

AST · строки 74–95

```
76 Если (GIsClient || GIsEditor)
78   Вызывает LocalPrint(*Question.ToString())
79   Вызывает LocalPrint(TEXT(" (Y/N): "))
80   Если (GIsSilent || FApp::IsUnattended())
82     Вызывает LocalPrint(TEXT("Y\n"))
83     Возвращает true
85   Иначе
87     Объявляет — char InputText[256];
88     Если (fgets(InputText, sizeof(InputText), stdin) != nullptr)
90       Возвращает InputText[0] == 'Y' || InputText[0] == 'y'
94 Возвращает true
```

<a id="sym-1192206"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFileManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1192207"></a>

## FFileManagerGeneric::ProcessCommandLineOptions

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 32 · function

```
void FFileManagerGeneric::ProcessCommandLineOptions()
```

AST · строки 32–45

```
34 Ветка препроцессора — #if !UE_BUILD_SHIPPING
35   Если ( FParse::Param( FCommandLine::Get(),TEXT( "CLEANSCREENSHOTS" ) ) )
37     Вызывает DeleteDirectory( *FPaths::ScreenShotDir(), false, true )
40   Если ( FParse::Param( FCommandLine::Get(),TEXT( "CLEANLOGS" ) ) )
42     Вызывает DeleteDirectory( *FPaths::ProjectLogDir(), false, true )
```

<a id="sym-1192208"></a>

## FFileManagerGeneric::CreateFileReaderInternal

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 47 · function

```
FArchive * FFileManagerGeneric::CreateFileReaderInternal(const TCHAR * InFilename,uint32 Flags,uint32 BufferSize)
```

AST · строки 47–59

```
49 Объявляет — IFileHandle* Handle = GetLowLevel().OpenRead( InFilename, !!(Flags & FILEREAD_AllowWrite) );
50 Если ( !Handle )
52   Если ( Flags & FILEREAD_NoFail )
54     Вызывает UE_LOGF( LogFileManager, Fatal, "Failed to read file: %ls", InFilename )
56   Возвращает NULL
58 Возвращает new FArchiveFileReaderGeneric( Handle, InFilename, Handle->Size(), BufferSize, Flags )
```

<a id="sym-1192209"></a>

## FArchiveFileWriterDummy::FArchiveFileWriterDummy

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 68 · function

```
FArchiveFileWriterDummy::FArchiveFileWriterDummy()
```

AST · строки 68–73

```
69 Инициализирует — : Pos( 0 )
71 Вызывает this->SetIsSaving(true)
72 Вызывает this->SetIsPersistent(true)
```

<a id="sym-1192210"></a>

## FArchiveFileWriterDummy::~FArchiveFileWriterDummy

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 74 · function

```
FArchiveFileWriterDummy::~FArchiveFileWriterDummy()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Close()
```

<a id="sym-1192211"></a>

## FArchiveFileWriterDummy::Seek

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 78 · function

```
void FArchiveFileWriterDummy::Seek(int64 InPos)
```

Выполняет присваивание Pos из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в Pos значение InPos
```

<a id="sym-1192212"></a>

## FArchiveFileWriterDummy::Tell

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 82 · function

```
int64 FArchiveFileWriterDummy::Tell()
```

AST · строки 82–85

```
84 Возвращает Pos
```

<a id="sym-1192213"></a>

## FArchiveFileWriterDummy::Serialize

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 86 · function

```
void FArchiveFileWriterDummy::Serialize(void * V,int64 Length)
```

AST · строки 86–89

```
88 Обновляет Pos операцией += с Length
```

<a id="sym-1192214"></a>

## FArchiveFileWriterDummy::GetArchiveName

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 90 · function

```
FString FArchiveFileWriterDummy::GetArchiveName() const
```

Возвращает результат TEXT с аргументами  "FArchiveFileWriterDummy" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает TEXT( "FArchiveFileWriterDummy" )
```

<a id="sym-1192215"></a>

## FFileManagerGeneric::CreateFileWriterInternal

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 95 · function

```
FArchive * FFileManagerGeneric::CreateFileWriterInternal(const TCHAR * Filename,uint32 Flags,uint32 BufferSize)
```

AST · строки 95–128

```
99 Если ( FSHA1::GetFileSHAHash( Filename, NULL ) && FileSize( Filename ) != -1 )
101   Вызывает UE_LOGF( LogFileManager, Log, "Can't write to signed game file: %ls",Filename )
102   Возвращает new FArchiveFileWriterDummy()
105 Если ( Flags & FILEWRITE_EvenIfReadOnly )
107   Вызывает GetLowLevel().SetReadOnly( Filename, false )
110 Объявляет — IFileHandle* Handle = GetLowLevel().OpenWrite( Filename, !!( Flags & FILEWRITE_Append ), !!( Flags & FILEWRITE_AllowRead ) );
112 Если (!Handle)
114   Вызывает MakeDirectory(*FPaths::GetPath(Filename), true)
116   Записывает в Handle значение GetLowLevel().OpenWrite(Filename, !!(Flags & FILEWRITE_Append), !!(Flags & FILEWRITE_AllowRead))
119 Если ( !Handle )
121   Если ( Flags & FILEWRITE_NoFail )
123     Вызывает UE_LOGF( LogFileManager, Fatal, "Failed to create file: %ls", Filename )
125   Возвращает NULL
127 Возвращает new FArchiveFileWriterGeneric(Handle, Filename, Handle->Tell(), BufferSize, Flags)
```

<a id="sym-1192216"></a>

## FFileManagerGeneric::FileSize

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 131 · function

```
int64 FFileManagerGeneric::FileSize(const TCHAR * Filename)
```

AST · строки 131–134

```
133 Возвращает GetLowLevel().FileSize( Filename )
```

<a id="sym-1192217"></a>

## FFileManagerGeneric::Copy

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 136 · function

```
uint32 FFileManagerGeneric::Copy(const TCHAR * Dest,const TCHAR * Src,bool Replace,bool EvenIfReadOnly,bool Attributes,FCopyProgress * Progress,EFileRead ReadFlags,EFileWrite WriteFlags)
```

AST · строки 136–173

```
138 Объявляет — uint32 Result = COPY_OK;
139 Если ( FPaths::ConvertRelativePathToFull(Dest) == FPaths::ConvertRelativePathToFull(Src) )
141   Записывает в Result значение COPY_Fail
143 Иначе
143   Если ( Progress )
145     Записывает в Result значение CopyWithProgress(Dest, Src, Replace, EvenIfReadOnly, Attributes, Progress, ReadFlags, WriteFlags)
147   Иначе
147     Если ( !Replace && GetLowLevel().FileExists(Dest) )
149       Записывает в Result значение COPY_Fail
151     Иначе
153       Если ( EvenIfReadOnly )
155         Вызывает GetLowLevel().SetReadOnly(Dest, false )
157       Вызывает MakeDirectory( *FPaths::GetPath(Dest), true )
158       Объявляет — EPlatformFileRead PlatformFileRead = (ReadFlags & FILEREAD_AllowWrite) ? EPlatformFileRead::AllowWrite : EPlatformFileRead::None;
159       Объявляет — EPlatformFileWrite PlatformFileWrite = (WriteFlags & FILEWRITE_AllowRead) ? EPlatformFileWrite::AllowRead : EPlatformFileWrite::None;
160       Если ( !GetLowLevel().CopyFile(Dest, Src, PlatformFileRead, PlatformFileWrite) )
162         Записывает в Result значение COPY_Fail
167 Если ( Result == COPY_OK && Attributes )
169   Вызывает GetLowLevel().SetReadOnly(Dest, GetLowLevel().IsReadOnly(Src) )
172 Возвращает Result
```

<a id="sym-1192218"></a>

## FFileManagerGeneric::CopyWithProgress

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 175 · function

```
uint32 FFileManagerGeneric::CopyWithProgress(const TCHAR * InDestFile,const TCHAR * InSrcFile,bool ReplaceExisting,bool EvenIfReadOnly,bool Attributes,FCopyProgress * Progress,EFileRead ReadFlags,EFileWrite WriteFlags)
```

AST · строки 175–253

```
177 Объявляет — uint32 Result = COPY_OK;
180 Если ( Progress->Poll( 0.0 ) )
182   Объявляет — FString SrcFile = InSrcFile;
183   Объявляет — FString DestFile = InDestFile;
185   Объявляет — FArchive* Src = CreateFileReader( *SrcFile, ReadFlags );
186   Если ( !Src )
188     Записывает в Result значение COPY_Fail
190   Иначе
192     Объявляет — FArchive* Dest = CreateFileWriter( *DestFile, ( ReplaceExisting ? 0 : FILEWRITE_NoReplaceExisting ) | ( EvenIfReadOnly ? FILEWRITE_EvenIfReadOnly : 0 ) | WriteFlags );
193     Если ( !Dest )
195       Записывает в Result значение COPY_Fail
197     Иначе
199       Объявляет — int64 Size = Src->TotalSize();
200       Объявляет — int64 Percent = 0, NewPercent = 0;
201       Объявляет — uint8* Buffer = new uint8[COPYBLOCKSIZE];
202       Цикл — for( int64 Total = 0; Total < Size; Total += sizeof(Buffer) )
204         Объявляет — int64 Count = FMath::Min( Size - Total, (int64)sizeof(Buffer) );
205         Вызывает Src->Serialize( Buffer, Count )
206         Если ( Src->IsError() )
208           Записывает в Result значение COPY_Fail
209           Выходит из ближайшего цикла или switch — break;
211         Вызывает Dest->Serialize( Buffer, Count )
212         Если ( Dest->IsError() )
214           Записывает в Result значение COPY_Fail
215           Выходит из ближайшего цикла или switch — break;
217         Записывает в NewPercent значение Total * 100 / Size
218         Если ( Progress && Percent != NewPercent && !Progress->Poll( ( float )NewPercent / 100.f ) )
220           Записывает в Result значение COPY_Canceled
221           Выходит из ближайшего цикла или switch — break;
223         Записывает в Percent значение NewPercent
225       Операция — delete [] Buffer
226       Если ( Result == COPY_OK && !Dest->Close() )
228         Записывает в Result значение COPY_Fail
230       Операция — delete Dest
231       Если ( Result != COPY_OK )
233         Вызывает Delete( *DestFile )
236     Если ( Result == COPY_OK && !Src->Close() )
238       Записывает в Result значение COPY_Fail
240     Операция — delete Src
242   Если ( Progress && Result==COPY_OK && !Progress->Poll( 1.0 ) )
244     Записывает в Result значение COPY_Canceled
247 Иначе
249   Записывает в Result значение COPY_Canceled
252 Возвращает Result
```

<a id="sym-1192219"></a>

## FFileManagerGeneric::Delete

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 255 · function

```
bool FFileManagerGeneric::Delete(const TCHAR * Filename,bool RequireExists,bool EvenReadOnly,bool Quiet)
```

AST · строки 255–292

```
259 Если ( FSHA1::GetFileSHAHash( Filename, NULL ) )
261   Если (!Quiet)
263     Вызывает UE_LOGF( LogFileManager, Log, "Can't delete signed game file: %ls",Filename )
265   Возвращает false
267 Объявляет — bool bExists = GetLowLevel().FileExists( Filename );
268 Если ( RequireExists && !bExists )
270   Если (!Quiet)
272     Вызывает UE_LOGF( LogFileManager, Warning, "Could not delete %ls because it doesn't exist.", Filename )
274   Возвращает false
276 Если ( bExists )
278   Если ( EvenReadOnly )
280     Вызывает GetLowLevel().SetReadOnly( Filename, false )
282   Если ( !GetLowLevel().DeleteFile( Filename ) )
284     Если (!Quiet)
286       Вызывает UE_LOGF( LogFileManager, Warning, "Error deleting file: %ls (Error Code %i)", Filename, FPlatformMisc::GetLastError() )
288     Возвращает false
291 Возвращает true
```

<a id="sym-1192220"></a>

## FFileManagerGeneric::IsReadOnly

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 294 · function

```
bool FFileManagerGeneric::IsReadOnly(const TCHAR * Filename)
```

AST · строки 294–297

```
296 Возвращает GetLowLevel().IsReadOnly( Filename )
```

<a id="sym-1192221"></a>

## FFileManagerGeneric::Move

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 299 · function

```
bool FFileManagerGeneric::Move(const TCHAR * Dest,const TCHAR * Src,bool Replace,bool EvenIfReadOnly,bool Attributes,bool bDoNotRetryOrError)
```

AST · строки 299–357

```
301 Вызывает MakeDirectory( *FPaths::GetPath(Dest), true )
303 Если ( GetLowLevel().FileExists( Dest ) && Replace && !GetLowLevel().DeleteFile( Dest ) && !bDoNotRetryOrError )
306   Вызывает UE_LOGF( LogFileManager, Warning, "DeleteFile was unable to delete '%ls', retrying in .5s...", Dest )
309   Вызывает FPlatformProcess::Sleep( 0.5f )
312   Если ( !GetLowLevel().DeleteFile( Dest ) )
314     Вызывает UE_LOGF( LogFileManager, Error, "Error deleting file '%ls'.", Dest )
315     Возвращает false
317   Иначе
319     Вызывает UE_LOGF( LogFileManager, Warning, "DeleteFile recovered during retry!" )
323 Если ( !GetLowLevel().MoveFile( Dest, Src ) )
325   Если ( bDoNotRetryOrError )
327     Возвращает false
330   Объявляет — int32 RetryCount = 10;
331   Объявляет — bool bSuccess = false;
332   Объявляет — uint32 ErrorCode = FPlatformMisc::GetLastError();
333   Цикл с условием — while (RetryCount--)
336     Вызывает UE_LOGF(LogFileManager, Warning, "MoveFile was unable to move '%ls' to '%ls' (Error Code %i), retrying in .5s...", Src, Dest, ErrorCode)
339     Вызывает FPlatformProcess::Sleep(0.5f)
342     Записывает в bSuccess значение GetLowLevel().MoveFile(Dest, Src)
343     Если (bSuccess)
345       Вызывает UE_LOGF(LogFileManager, Warning, "MoveFile recovered during retry!")
346       Выходит из ближайшего цикла или switch — break;
348     Записывает в ErrorCode значение FPlatformMisc::GetLastError()
350   Если (!bSuccess)
352     Вызывает UE_LOGF( LogFileManager, Error, "Error moving file '%ls' to '%ls'.", Src, Dest )
353     Возвращает false
356 Возвращает true
```

<a id="sym-1192222"></a>

## FFileManagerGeneric::FileExists

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 359 · function

```
bool FFileManagerGeneric::FileExists(const TCHAR * Filename)
```

AST · строки 359–362

```
361 Возвращает GetLowLevel().FileExists( Filename )
```

<a id="sym-1192223"></a>

## FFileManagerGeneric::DirectoryExists

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 364 · function

```
bool FFileManagerGeneric::DirectoryExists(const TCHAR * InDirectory)
```

AST · строки 364–367

```
366 Возвращает GetLowLevel().DirectoryExists( InDirectory )
```

<a id="sym-1192224"></a>

## FFileManagerGeneric::MakeDirectory

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 369 · function

```
bool FFileManagerGeneric::MakeDirectory(const TCHAR * Path,bool Tree)
```

AST · строки 369–379

```
371 Если (Tree)
373   Возвращает GetLowLevel().CreateDirectoryTree(Path)
375 Иначе
377   Возвращает GetLowLevel().CreateDirectory(Path)
```

<a id="sym-1192225"></a>

## FFileManagerGeneric::DeleteDirectory

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 381 · function

```
bool FFileManagerGeneric::DeleteDirectory(const TCHAR * Path,bool RequireExists,bool Tree)
```

AST · строки 381–403

```
383 Объявляет — bool bSucceeded;
384 Если (Tree)
386   Записывает в bSucceeded значение GetLowLevel().DeleteDirectoryRecursively(Path)
388 Иначе
390   Записывает в bSucceeded значение GetLowLevel().DeleteDirectory(Path)
393 Если (!bSucceeded && !RequireExists)
395   Объявляет — uint32 ErrorFromDelete = FPlatformMisc::GetLastError();
396   Записывает в bSucceeded значение !GetLowLevel().DirectoryExists(Path)
397   Если (!bSucceeded)
399     Вызывает FPlatformMisc::SetLastError(ErrorFromDelete)
402 Возвращает bSucceeded
```

<a id="sym-1192226"></a>

## FFileManagerGeneric::GetStatData

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 405 · function

```
FFileStatData FFileManagerGeneric::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 405–408

```
407 Возвращает GetLowLevel().GetStatData(FilenameOrDirectory)
```

<a id="sym-1192227"></a>

## FileManagerGenericImpl::FFileMatch::FFileMatch

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 422 · function

```
FileManagerGenericImpl::FFileMatch::FFileMatch(TArray<FString> & InResult,const FString & InWildCard,bool bInFiles,bool bInDirectories,bool bInStoreFullPath=false)
```

AST · строки 422–430

```
423 Инициализирует — : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , Result(InResult) , WildCard(InWildCard) , bFiles(bInFiles) , bDirectories(bInDirectories) , bStoreFullPath(bInStoreFullPath)
429 Пустое тело функции.
```

<a id="sym-1192228"></a>

## FileManagerGenericImpl::FFileMatch::ShouldVisitLeafPathname

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 432 · function

```
bool FileManagerGenericImpl::FFileMatch::ShouldVisitLeafPathname(FStringView LeafFilename)
```

AST · строки 432–435

```
434 Возвращает FString(LeafFilename).MatchesWildcard(WildCard)
```

<a id="sym-1192229"></a>

## FileManagerGenericImpl::FFileMatch::Visit

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 437 · function

```
bool FileManagerGenericImpl::FFileMatch::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 437–451

```
439 Если ((bIsDirectory && bDirectories) || (!bIsDirectory && bFiles))
441   Объявляет — FString Filename = FPaths::GetCleanFilename(FilenameOrDirectory);
442   Если (ensureMsgf(ShouldVisitLeafPathname(Filename), TEXT("PlatformFile.IterateDirectory needs to call ShouldVisitLeafFilename before calling Visit.")))
445     Объявляет — FString FullPath = bStoreFullPath ? FString(FilenameOrDirectory) : MoveTemp(Filename);
446     Объявляет — UE::TScopeLock ScopeLock(ResultLock);
447     Вызывает Result.Add(MoveTemp(FullPath))
450 Возвращает true
```

<a id="sym-1192230"></a>

## FFileManagerGeneric::FindFiles

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 455 · function

```
void FFileManagerGeneric::FindFiles(TArray<FString> & Result,const TCHAR * InFilename,bool Files,bool Directories)
```

AST · строки 455–463

```
457 Объявляет — FString Filename( InFilename );
458 Вызывает FPaths::NormalizeFilename( Filename )
459 Объявляет — const FString CleanFilename = FPaths::GetCleanFilename(Filename);
460 Объявляет — const bool bFindAllFiles = CleanFilename == TEXT("*") || CleanFilename == TEXT("*.*");
461 Объявляет — FileManagerGenericImpl::FFileMatch FileMatch( Result, bFindAllFiles ? TEXT("*") : CleanFilename, Files, Directories );
462 Вызывает GetLowLevel().IterateDirectory( *FPaths::GetPath(Filename), FileMatch )
```

<a id="sym-1192231"></a>

## FFileManagerGeneric::FindFiles

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 465 · function

```
void FFileManagerGeneric::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

AST · строки 465–500

```
467 Если (!Directory)
469   Завершает вызов без значения
472 Объявляет — FString RootDir(Directory);
473 Объявляет — FString ExtStr = (FileExtension != nullptr) ? FString(FileExtension) : "";
476 Если (RootDir.Len() < 1)
478   Завершает вызов без значения
481 Вызывает FPaths::NormalizeDirectoryName(RootDir)
484 Если (!ExtStr.Contains(TEXT("*")))
486   Если (ExtStr == "")
488     Записывает в ExtStr значение "*.*"
490   Иначе
493     Записывает в ExtStr значение (ExtStr.Left(1) == ".") ? "*" + ExtStr : "*." + ExtStr
498 Объявляет — FString FinalPath = RootDir + "/" + ExtStr;
499 Вызывает FindFiles(FoundFiles, *FinalPath, true, false)
```

<a id="sym-1192232"></a>

## FFileManagerGeneric::IterateDirectory

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 502 · function

```
bool FFileManagerGeneric::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 502–505

```
504 Возвращает GetLowLevel().IterateDirectory( Directory, Visitor )
```

<a id="sym-1192233"></a>

## FFileManagerGeneric::IterateDirectory

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 507 · function

```
bool FFileManagerGeneric::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitorFunc Visitor)
```

AST · строки 507–510

```
509 Возвращает GetLowLevel().IterateDirectory( Directory, Visitor )
```

<a id="sym-1192234"></a>

## FFileManagerGeneric::IterateDirectoryRecursively

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 512 · function

```
bool FFileManagerGeneric::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 512–515

```
514 Возвращает GetLowLevel().IterateDirectoryRecursively( Directory, Visitor )
```

<a id="sym-1192235"></a>

## FFileManagerGeneric::IterateDirectoryRecursively

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 517 · function

```
bool FFileManagerGeneric::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitorFunc Visitor)
```

AST · строки 517–520

```
519 Возвращает GetLowLevel().IterateDirectoryRecursively( Directory, Visitor )
```

<a id="sym-1192236"></a>

## FFileManagerGeneric::IterateDirectoryStat

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 522 · function

```
bool FFileManagerGeneric::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 522–525

```
524 Возвращает GetLowLevel().IterateDirectoryStat( Directory, Visitor )
```

<a id="sym-1192237"></a>

## FFileManagerGeneric::IterateDirectoryStat

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 527 · function

```
bool FFileManagerGeneric::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitorFunc Visitor)
```

AST · строки 527–530

```
529 Возвращает GetLowLevel().IterateDirectoryStat( Directory, Visitor )
```

<a id="sym-1192238"></a>

## FFileManagerGeneric::IterateDirectoryStatRecursively

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 532 · function

```
bool FFileManagerGeneric::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 532–535

```
534 Возвращает GetLowLevel().IterateDirectoryStatRecursively( Directory, Visitor )
```

<a id="sym-1192239"></a>

## FFileManagerGeneric::IterateDirectoryStatRecursively

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 537 · function

```
bool FFileManagerGeneric::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitorFunc Visitor)
```

AST · строки 537–540

```
539 Возвращает GetLowLevel().IterateDirectoryStatRecursively( Directory, Visitor )
```

<a id="sym-1192240"></a>

## FFileManagerGeneric::GetFileAgeSeconds

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 542 · function

```
double FFileManagerGeneric::GetFileAgeSeconds(const TCHAR * Filename)
```

AST · строки 542–552

```
545 Если (!GetLowLevel().FileExists(Filename))
547   Возвращает -1.0
550 Объявляет — FTimespan Age = FDateTime::UtcNow() - GetTimeStamp(Filename);
551 Возвращает Age.GetTotalSeconds()
```

<a id="sym-1192241"></a>

## FFileManagerGeneric::GetTimeStamp

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 554 · function

```
FDateTime FFileManagerGeneric::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 554–558

```
557 Возвращает GetLowLevel().GetTimeStamp(Filename)
```

<a id="sym-1192242"></a>

## FFileManagerGeneric::GetTimeStampPair

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 560 · function

```
void FFileManagerGeneric::GetTimeStampPair(const TCHAR * PathA,const TCHAR * PathB,FDateTime & OutTimeStampA,FDateTime & OutTimeStampB)
```

AST · строки 560–563

```
562 Вызывает GetLowLevel().GetTimeStampPair(PathA, PathB, OutTimeStampA, OutTimeStampB)
```

<a id="sym-1192243"></a>

## FFileManagerGeneric::SetTimeStamp

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 565 · function

```
bool FFileManagerGeneric::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 565–575

```
568 Если (!GetLowLevel().FileExists(Filename))
570   Возвращает false
573 Вызывает GetLowLevel().SetTimeStamp(Filename, DateTime)
574 Возвращает true
```

<a id="sym-1192244"></a>

## FFileManagerGeneric::GetAccessTimeStamp

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 577 · function

```
FDateTime FFileManagerGeneric::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 577–581

```
580 Возвращает GetLowLevel().GetAccessTimeStamp(Filename)
```

<a id="sym-1192245"></a>

## FFileManagerGeneric::GetFilenameOnDisk

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 583 · function

```
FString FFileManagerGeneric::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 583–586

```
585 Возвращает GetLowLevel().GetFilenameOnDisk(Filename)
```

<a id="sym-1192246"></a>

## FFileManagerGeneric::IsSymlink

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 588 · function

```
bool FFileManagerGeneric::IsSymlink(const TCHAR * Filename)
```

AST · строки 588–591

```
590 Возвращает GetLowLevel().IsSymlink(Filename) == ESymlinkResult::Symlink
```

<a id="sym-1192247"></a>

## FFileManagerGeneric::DefaultConvertToRelativePath

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 593 · function

```
FString FFileManagerGeneric::DefaultConvertToRelativePath(const TCHAR * Filename)
```

AST · строки 593–633

```
596 Объявляет — FString RelativePath( Filename );
597 Вызывает FPaths::NormalizeFilename(RelativePath)
600 Объявляет — FString RootDirectory( FPlatformMisc::RootDir() );
601 Вызывает FPaths::NormalizeFilename(RootDirectory)
604 Объявляет — int32 NumberOfDirectoriesToGoUp = 3;
607 Объявляет — int32 CurrentSlashPosition;
610 Цикл с условием — while( ( CurrentSlashPosition = RootDirectory.Find( TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd ) ) != INDEX_NONE )
612   Если ( RelativePath.StartsWith( RootDirectory ) )
614     Объявляет — FString BinariesDir = FString(FPlatformProcess::BaseDir());
615     Вызывает FPaths::MakePathRelativeTo( RelativePath, *BinariesDir )
616     Выходит из ближайшего цикла или switch — break;
618   Объявляет — int32 PositionOfNextSlash = RootDirectory.Find( TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, CurrentSlashPosition );
620   Если ( PositionOfNextSlash != INDEX_NONE )
624     Операция — NumberOfDirectoriesToGoUp++
625     Вызывает RootDirectory.LeftInline( PositionOfNextSlash + 1, EAllowShrinking::No)
627   Иначе
629     Вызывает RootDirectory.Empty()
632 Возвращает RelativePath
```

<a id="sym-1192248"></a>

## FFileManagerGeneric::ConvertToRelativePath

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 635 · function

```
FString FFileManagerGeneric::ConvertToRelativePath(const TCHAR * Filename)
```

Возвращает результат DefaultConvertToRelativePath с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает DefaultConvertToRelativePath(Filename)
```

<a id="sym-1192249"></a>

## FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 640 · function

```
FString FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * AbsolutePath)
```

AST · строки 640–643

```
642 Возвращает GetLowLevel().ConvertToAbsolutePathForExternalAppForRead( AbsolutePath )
```

<a id="sym-1192250"></a>

## FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 645 · function

```
FString FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * AbsolutePath)
```

AST · строки 645–648

```
647 Возвращает GetLowLevel().ConvertToAbsolutePathForExternalAppForWrite( AbsolutePath )
```

<a id="sym-1192251"></a>

## FFileManagerGeneric::FindFilesRecursive

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 650 · function

```
void FFileManagerGeneric::FindFilesRecursive(TArray<FString> & FileNames,const TCHAR * StartDirectory,const TCHAR * Filename,bool Files,bool Directories,bool bClearFileNames)
```

AST · строки 650–657

```
652 Если ( bClearFileNames )
654   Вызывает FileNames.Empty()
656 Вызывает FindFilesRecursiveInternal(FileNames, StartDirectory, Filename, Files, Directories)
```

<a id="sym-1192252"></a>

## FFileManagerGeneric::FindFilesRecursiveInternal

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 659 · function

```
void FFileManagerGeneric::FindFilesRecursiveInternal(TArray<FString> & FileNames,const TCHAR * StartDirectory,const TCHAR * InFilename,bool Files,bool Directories)
```

AST · строки 659–668

```
661 Объявляет — FString Filename(InFilename);
662 Вызывает FPaths::NormalizeFilename(Filename)
663 Объявляет — const FString CleanFilename = FPaths::GetCleanFilename(Filename);
664 Объявляет — const bool bFindAllFiles = CleanFilename == TEXT("*") || CleanFilename == TEXT("*.*");
665 Объявляет — const bool bStoreFullPath = true;
666 Объявляет — FileManagerGenericImpl::FFileMatch FileMatch(FileNames, bFindAllFiles ? TEXT("*") : CleanFilename, Files, Directories, bStoreFullPath);
667 Вызывает GetLowLevel().IterateDirectoryRecursively(StartDirectory, FileMatch)
```

<a id="sym-1192253"></a>

## FArchiveFileReaderGeneric::FArchiveFileReaderGeneric

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 670 · function

```
FArchiveFileReaderGeneric::FArchiveFileReaderGeneric(IFileHandle * InHandle,const TCHAR * InFilename,int64 InSize,uint32 InBufferSize,uint32 InFlags)
```

AST · строки 670–682

```
671 Инициализирует — : Filename( InFilename ) , Size( InSize ) , Pos( 0 ) , BufferBase( 0 ) , Handle( InHandle ) , Flags( InFlags ) , bFirstReadAfterSeek(false)
679 Записывает в BufferSize значение FMath::Min(FMath::RoundUpToPowerOfTwo64((int64)InBufferSize), (uint64)Size)
680 Вызывает this->SetIsLoading(true)
681 Вызывает this->SetIsPersistent(true)
```

<a id="sym-1192254"></a>

## FArchiveFileReaderGeneric::Seek

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 685 · function

```
void FArchiveFileReaderGeneric::Seek(int64 InPos)
```

AST · строки 685–713

```
687 Вызывает checkf(InPos >= 0, TEXT("Attempted to seek to a negative location (%lld/%lld), file: %s. The file is most likely corrupt."), InPos, Size, *Filename)
688 Вызывает checkf(InPos <= Size, TEXT("Attempted to seek past the end of file (%lld/%lld), file: %s. The file is most likely corrupt."), InPos, Size, *Filename)
690 Объявляет — int64 SeekPos;
691 Объявляет — const bool bIsPosOutsideBufferWindow = (InPos < BufferBase) || (InPos >= (BufferBase + BufferArray.Num()));
692 Если (bIsPosOutsideBufferWindow)
694   Записывает в SeekPos значение InPos
695   Записывает в bFirstReadAfterSeek значение true
697 Иначе
699   Записывает в SeekPos значение BufferBase + BufferArray.Num()
700   Записывает в bFirstReadAfterSeek значение false
703 Если (!SeekLowLevel(SeekPos))
705   Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
706   Объявляет — TCHAR ErrorBuffer[1024];
707   Вызывает SetError()
708   Вызывает UE_CLOGF( !IsSilent(), LogFileManager, Error, "SetFilePointer on %ls Failed %lld/%lld: %lld LastError==%u: %ls", *Filename, InPos, Size, Pos, LastError, FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastError))
712 Записывает в Pos значение InPos
```

<a id="sym-1192255"></a>

## FArchiveFileReaderGeneric::~FArchiveFileReaderGeneric

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 715 · function

```
FArchiveFileReaderGeneric::~FArchiveFileReaderGeneric()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает Close()
```

<a id="sym-1192256"></a>

## FArchiveFileReaderGeneric::ReadLowLevel

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 720 · function

```
void FArchiveFileReaderGeneric::ReadLowLevel(uint8 * Dest,int64 CountToRead,int64 & OutBytesRead)
```

AST · строки 720–730

```
722 Если ( Handle->Read( Dest, CountToRead ) )
724   Записывает в OutBytesRead значение CountToRead
726 Иначе
728   Записывает в OutBytesRead значение 0
```

<a id="sym-1192257"></a>

## FArchiveFileReaderGeneric::SeekLowLevel

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 732 · function

```
bool FArchiveFileReaderGeneric::SeekLowLevel(int64 InPos)
```

Возвращает результат Handle->Seek с аргументами  InPos . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает Handle->Seek( InPos )
```

<a id="sym-1192258"></a>

## FArchiveFileReaderGeneric::CloseLowLevel

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 737 · function

```
void FArchiveFileReaderGeneric::CloseLowLevel()
```

Передаёт управление Handle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает Handle.Reset()
```

<a id="sym-1192259"></a>

## FArchiveFileReaderGeneric::Close

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 742 · function

```
bool FArchiveFileReaderGeneric::Close()
```

AST · строки 742–746

```
744 Вызывает CloseLowLevel()
745 Возвращает !IsError()
```

<a id="sym-1192260"></a>

## FArchiveFileReaderGeneric::Precache

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 748 · function

```
bool FArchiveFileReaderGeneric::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

AST · строки 748–759

```
752 Если (PrecacheSize < 0)
754   Возвращает true
756 Вызывает InternalPrecache(PrecacheOffset, PrecacheSize)
757 Записывает в bFirstReadAfterSeek значение false
758 Возвращает true
```

<a id="sym-1192261"></a>

## FArchiveFileReaderGeneric::InternalPrecache

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 761 · function

```
bool FArchiveFileReaderGeneric::InternalPrecache(int64 PrecacheOffset,int64 PrecacheSize)
```

AST · строки 761–817

```
766 Если (BufferArray.Max() == 0)
768   Вызывает BufferArray.Reserve(BufferSize)
772 Если (Pos != PrecacheOffset)
775   Возвращает BufferBase <= PrecacheOffset && PrecacheOffset < BufferBase + BufferArray.Num()
778 Объявляет — int64 BufferCount = FMath::Min(BufferSize, Size - Pos);
779 Если (BufferCount <= 0)
781   Возвращает false
783 Объявляет — bool bPosWithinBuffer = BufferBase <= Pos && Pos < BufferBase + BufferArray.Num();
785 Объявляет — int64 ReadCount = BufferCount;
786 Объявляет — int64 WriteOffset = 0;
787 Если (bPosWithinBuffer)
790   Возвращает true
792 Иначе
796   Вызывает BufferArray.SetNumUninitialized(BufferCount, EAllowShrinking::No)
798 Записывает в BufferBase значение Pos
800 Вызывает check(ReadCount > 0)
801 Объявляет — int64 Count = 0;
802 Вызывает ReadLowLevel( BufferArray.GetData() + WriteOffset, ReadCount, Count )
804 Если (Count!=ReadCount)
806   Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
807   Объявляет — TCHAR ErrorBuffer[1024];
808   Вызывает UE_CLOGF( !IsSilent(), LogFileManager, Warning, "ReadFile failed: Count=%lld ReadCount=%lld LastError=%u: %ls", Count, ReadCount, LastError, FPlatformMisc::GetSystemErrorMessage( ErrorBuffer, 1024, LastError) )
810   Записывает в BufferCount значение WriteOffset + Count
811   Вызывает BufferArray.SetNumUninitialized(BufferCount)
814   Возвращает BufferCount > 0
816 Возвращает true
```

<a id="sym-1192262"></a>

## FArchiveFileReaderGeneric::Serialize

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 819 · function

```
void FArchiveFileReaderGeneric::Serialize(void * V,int64 Length)
```

AST с фрагментами · строки 819–888

```
821 Если (Pos + Length > Size)
823   Вызывает SetError()
824   Вызывает UE_CLOG( !IsSilent(), LogFileManager, Error, TEXT("Requested read of %" INT64_FMT " bytes when %" INT64_FMT " bytes remain (file=%s, size=%" INT64_FMT ")"), Length, Size-Pos, *Filename, Size)
825   Завершает вызов без значения
828 Объявляет — const bool bIsOutsideBufferWindow = (Pos < BufferBase) || (Pos >= (BufferBase + BufferArray.Num()));
829 Объявляет — bool bReadUncached = false;
830 Если (bIsOutsideBufferWindow)
833   Записывает в BufferBase значение Pos
834   Вызывает BufferArray.Reset()
838   Записывает в bReadUncached значение bFirstReadAfterSeek
840 Записывает в bFirstReadAfterSeek значение false
842 Цикл с условием — while( Length>0 )
844   Объявляет — int64 Copy = FMath::Min( Length, BufferBase+BufferArray.Num()-Pos );
845   Если ( Copy<=0 )
847     Если ( Length >= BufferSize || bReadUncached )
849       Объявляет — int64 Count=0;
851       Вызывает ReadLowLevel(( uint8* )V, Length, Count )
853       Если ( Count!=Length )
855         Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
856         Объявляет — TCHAR ErrorBuffer[1024];
857         Вызывает SetError()
858         Вызывает UE_CLOGF( !IsSilent(), LogFileManager, Warning, "ReadFile failed: Count=%lld Length=%lld Error=%u: %ls for file %ls", Count, Length, LastError, FPlatformMisc::GetSystemErrorMessage( ErrorBuffer, 1024, LastError), *Filename )
862       Обновляет Pos операцией += с Length
863       Завершает вызов без значения
865     Если (!InternalPrecache(Pos, MAX_int32))
867       Вызывает SetError()
868       Вызывает UE_CLOGF( !IsSilent(), LogFileManager, Warning, "ReadFile failed during precaching for file %ls",*Filename )
869       Завершает вызов без значения
871     Записывает в Copy значение FMath::Min( Length, BufferBase+BufferArray.Num()-Pos )
872     Если ( Copy<=0 )
874       Вызывает SetError()
875       Вызывает UE_CLOGF( !IsSilent(), LogFileManager, Error, "ReadFile beyond EOF %lld+%lld/%lld for file %ls", Pos, Length, Size, *Filename )
878     Если ( IsError() )
880       Завершает вызов без значения
883   Вызывает FMemory::Memcpy( V, BufferArray.GetData()+Pos-BufferBase, Copy )
884   Обновляет Pos операцией += с Copy
885   Обновляет Length операцией -= с Copy
886   Записывает в V значение ( uint8* )V + Copy
```

<a id="sym-1192263"></a>

## FArchiveFileReaderGeneric::FlushCache

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 890 · function

```
void FArchiveFileReaderGeneric::FlushCache()
```

AST · строки 890–902

```
892 Вызывает BufferArray.Empty()
894 Записывает в BufferBase значение Pos
896 Если (Handle.IsValid())
898   Вызывает Handle->ShrinkBuffers()
900   Вызывает SeekLowLevel(Pos)
```

<a id="sym-1192264"></a>

## FArchiveFileWriterGeneric::FArchiveFileWriterGeneric

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 904 · function

```
FArchiveFileWriterGeneric::FArchiveFileWriterGeneric(IFileHandle * InHandle,const TCHAR * InFilename,int64 InPos,uint32 InBufferSize,uint32 InFlags)
```

AST · строки 904–915

```
905 Инициализирует — : Filename( InFilename ) , Flags( InFlags ) , Pos( InPos ) , Handle( InHandle ) , bLoggingError( false )
911 Записывает в BufferSize значение FMath::RoundUpToPowerOfTwo64((int64)InBufferSize)
912 Вызывает BufferArray.Reserve(BufferSize)
913 Вызывает this->SetIsSaving(true)
914 Вызывает this->SetIsPersistent(true)
```

<a id="sym-1192265"></a>

## FArchiveFileWriterGeneric::~FArchiveFileWriterGeneric

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 917 · function

```
FArchiveFileWriterGeneric::~FArchiveFileWriterGeneric()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 917–920

```
919 Вызывает Close()
```

<a id="sym-1192266"></a>

## FArchiveFileWriterGeneric::CloseLowLevel

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 922 · function

```
bool FArchiveFileWriterGeneric::CloseLowLevel()
```

AST · строки 922–926

```
924 Вызывает Handle.Reset()
925 Возвращает true
```

<a id="sym-1192267"></a>

## FArchiveFileWriterGeneric::SeekLowLevel

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 928 · function

```
bool FArchiveFileWriterGeneric::SeekLowLevel(int64 InPos)
```

Возвращает результат Handle->Seek с аргументами  InPos . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает Handle->Seek( InPos )
```

<a id="sym-1192268"></a>

## FArchiveFileWriterGeneric::TotalSize

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 933 · function

```
int64 FArchiveFileWriterGeneric::TotalSize()
```

AST · строки 933–936

```
935 Возвращает FMath::Max(Pos, Handle->Size())
```

<a id="sym-1192269"></a>

## FArchiveFileWriterGeneric::WriteLowLevel

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 938 · function

```
bool FArchiveFileWriterGeneric::WriteLowLevel(const uint8 * Src,int64 CountToWrite)
```

Возвращает результат Handle->Write с аргументами  Src, CountToWrite . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–941

```
940 Возвращает Handle->Write( Src, CountToWrite )
```

<a id="sym-1192270"></a>

## FArchiveFileWriterGeneric::Seek

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 943 · function

```
void FArchiveFileWriterGeneric::Seek(int64 InPos)
```

AST · строки 943–956

```
945 Если (InPos != Pos)
947   Вызывает FlushBuffer()
948   Если (!SeekLowLevel(InPos))
950     Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
951     Вызывает SetError()
952     Вызывает LogWriteError(TEXT("Error seeking file"), LastError)
954   Записывает в Pos значение InPos
```

<a id="sym-1192271"></a>

## FArchiveFileWriterGeneric::Close

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 958 · function

```
bool FArchiveFileWriterGeneric::Close()
```

AST · строки 958–968

```
960 Вызывает FlushBuffer()
961 Если ( !CloseLowLevel() )
963   Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
964   Вызывает SetError()
965   Вызывает LogWriteError(TEXT("Error closing file"), LastError)
967 Возвращает !IsError()
```

<a id="sym-1192272"></a>

## FArchiveFileWriterGeneric::Serialize

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 970 · function

```
void FArchiveFileWriterGeneric::Serialize(void * V,int64 Length)
```

AST · строки 970–998

```
972 Обновляет Pos операцией += с Length
973 Если ( Length >= BufferSize )
975   Вызывает FlushBuffer()
976   Если ( !WriteLowLevel( (uint8*)V, Length ) )
978     Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
979     Вызывает SetError()
980     Вызывает LogWriteError(TEXT("Error writing to file"), LastError)
983 Иначе
985   Объявляет — int64 Copy;
986   Цикл с условием — while( Length >( Copy=BufferSize-BufferArray.Num() ) )
988     Вызывает BufferArray.Append((uint8*)V, Copy)
989     Обновляет Length операцией -= с Copy
990     Записывает в V значение ( uint8* )V + Copy
991     Вызывает FlushBuffer()
993   Если ( Length )
995     Вызывает BufferArray.Append((uint8*)V, Length)
```

<a id="sym-1192273"></a>

## FArchiveFileWriterGeneric::Flush

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 1000 · function

```
void FArchiveFileWriterGeneric::Flush()
```

AST · строки 1000–1006

```
1002 Если (FlushBuffer() && Handle)
1004   Вызывает Handle->Flush()
```

<a id="sym-1192274"></a>

## FArchiveFileWriterGeneric::FlushBuffer

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 1008 · function

```
bool FArchiveFileWriterGeneric::FlushBuffer()
```

AST · строки 1008–1023

```
1010 Объявляет — bool bDidWriteData = false;
1011 Если (int64 BufferNum = BufferArray.Num())
1013   Записывает в bDidWriteData значение WriteLowLevel(BufferArray.GetData(), BufferNum)
1014   Если (!bDidWriteData)
1016     Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
1017     Вызывает SetError()
1018     Вызывает LogWriteError(TEXT("Error flushing file"), LastError)
1020   Вызывает BufferArray.Reset()
1022 Возвращает bDidWriteData
```

<a id="sym-1192275"></a>

## FArchiveFileWriterGeneric::LogWriteError

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 1025 · function

```
void FArchiveFileWriterGeneric::LogWriteError(const TCHAR * Message,uint32 LastError)
```

AST · строки 1025–1036

```
1028 Если (!bLoggingError && !IsSilent())
1030   Записывает в bLoggingError значение true
1031   Объявляет — TCHAR ErrorBuffer[1024];
1032   Вызывает UE_LOGF(LogFileManager, Error, "%ls: %ls (%u: %ls)", Message, *Filename, LastError, FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastError))
1034   Записывает в bLoggingError значение false
```

<a id="sym-1192276"></a>

## IFileManager::Get

Source/Runtime/Core/Private/HAL/FileManagerGeneric.cpp, строка 1040 · function

```
IFileManager & IFileManager::Get()
```

Границы Ctags · строки 1040–1045

```
1042 Вызывает UE::AccessDetection::ReportAccess(UE::AccessDetection::EType::File)
1043 Объявляет — static FFileManagerGeneric Singleton;
1044 Возвращает Singleton
```

<a id="sym-1192277"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogPlatformFile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1192278"></a>

## FFileLogExec::FFileLogExec

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 19 · function

```
FFileLogExec::FFileLogExec(FLoggedPlatformFile & InPlatformFile)
```

AST · строки 19–21

```
20 Инициализирует — : PlatformFile(InPlatformFile)
21 Пустое тело функции.
```

<a id="sym-1192279"></a>

## FFileLogExec::Exec_Dev

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 24 · function

```
bool FFileLogExec::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 24–32

```
26 Если (FParse::Command(&Cmd, TEXT("LogFileDump")))
28   Вызывает PlatformFile.HandleDumpCommand(Cmd, Ar)
29   Возвращает true
31 Возвращает false
```

<a id="sym-1192280"></a>

## FLoggedPlatformFile::ShouldBeUsed

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 39 · function

```
bool FLoggedPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST · строки 39–42

```
41 Возвращает FParse::Param(CmdLine, TEXT("FileLog"))
```

<a id="sym-1192281"></a>

## FLoggedPlatformFile::Initialize

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 44 · function

```
bool FLoggedPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CommandLineParam)
```

AST · строки 44–55

```
47 Вызывает check(Inner != nullptr)
48 Записывает в LowerLevel значение Inner
50 Ветка препроцессора — #if !UE_BUILD_SHIPPING
51   Записывает в GFileLogExec значение MakeUnique<FFileLogExec>(*this)
54 Возвращает !!LowerLevel
```

<a id="sym-1192282"></a>

## FLoggedPlatformFile::HandleDumpCommand

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 58 · function

```
void FLoggedPlatformFile::HandleDumpCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 58–68

```
60 Объявляет — FScopeLock LogFileLock(&LogFileCritical);
61 Записывает в bSuppressFileLog значение true
62 Вызывает Ar.Logf(TEXT("Open file handles: %d"), OpenHandles.Num())
63 Перебор — for (auto& HandlePair : OpenHandles)
65   Вызывает Ar.Logf(TEXT("%s: %d"), *HandlePair.Key, HandlePair.Value)
67 Записывает в bSuppressFileLog значение false
```

<a id="sym-1192283"></a>

## FLoggedFileHandle::FLoggedFileHandle

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 71 · function

```
FLoggedFileHandle::FLoggedFileHandle(IFileHandle * InFileHandle,const TCHAR * InFilename,FLoggedPlatformFile & InOwner)
```

AST · строки 71–81

```
72 Инициализирует — : FileHandle(InFileHandle) , Filename(InFilename) #if !UE_BUILD_SHIPPING , PlatformFile(InOwner)
78 Ветка препроцессора — #if !UE_BUILD_SHIPPING
79   Вызывает PlatformFile.OnHandleOpen(Filename)
```

<a id="sym-1192284"></a>

## FLoggedFileHandle::~FLoggedFileHandle

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 83 · function

```
FLoggedFileHandle::~FLoggedFileHandle()
```

AST · строки 83–89

```
85 Ветка препроцессора — #if !UE_BUILD_SHIPPING
86   Вызывает PlatformFile.OnHandleClosed(Filename)
88 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("Close %s"), *Filename)
```

<a id="sym-1192285"></a>

## FLoggedPlatformFile::OpenMappedEx

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 91 · function

```
FOpenMappedResult FLoggedPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

Возвращает результат LowerLevel->OpenMappedEx с аргументами Filename, OpenOptions, MaximumSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LowerLevel->OpenMappedEx(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1192286"></a>

## FLoggedPlatformFile::OpenMappedEx2

Source/Runtime/Core/Private/HAL/IPlatformFileLogWrapper.cpp, строка 96 · function

```
FOpenMappedResult FLoggedPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

Возвращает результат LowerLevel->OpenMappedEx2 с аргументами Filename, OpenOptions, MaximumSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LowerLevel->OpenMappedEx2(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1192287"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogPlatformFileManagedStorage)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1192288"></a>

## __anonad999e400102

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 16 · function

```
__anonad999e400102()
```

Лямбда AST · строки 16–21

```
15 Захват лямбды — []
17 Перебор — for (auto& CategoryStat : FPersistentStorageManager::Get().GenerateCategoryStats())
19   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Display, "%ls", *CategoryStat.Value.Print())
```

<a id="sym-1192289"></a>

## __anonad999e400202

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 28 · function

```
__anonad999e400202(FOutputDevice& Output)
```

Лямбда AST с фрагментами · строки 28–45

```
27 Захват лямбды — []
29 Если (!FPaths::HasProjectPersistentDownloadDir())
31   Вызывает Output.Log(TEXT("No persistent download dir configured."))
32   Завершает вызов без значения
35 Вызывает IFileManager::Get().IterateDirectoryStatRecursively(*FPaths::ProjectPersistentDownloadDir(), [&Output](const TCHAR* FileOrDir, const FFileStatData& StatData) { if (StatData.bIsValid && !StatData.bIsDirectory) { Output.Logf(TEXT("%" INT64_FMT "\t %s"), StatData.FileSize, FileOrDir); } return true; } )
```

<a id="sym-1192290"></a>

## __anonad999e400202::__anonad999e400302

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 37 · function

```
__anonad999e400202::__anonad999e400302(const TCHAR* FileOrDir, const FFileStatData& StatData)
```

Лямбда AST с фрагментами · строки 37–43

```
36 Захват лямбды — [&Output]
38 Если (StatData.bIsValid && !StatData.bIsDirectory)
40   Вызывает Output.Logf(TEXT("%" INT64_FMT "\t %s"), StatData.FileSize, FileOrDir)
42 Возвращает true
```

<a id="sym-1192291"></a>

## __anonad999e400402

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 53 · function

```
__anonad999e400402(const TArray<FString>& Args, UWorld*, FOutputDevice& Output)
```

Лямбда AST с фрагментами · строки 53–110

```
52 Захват лямбды — []
54 Если (Args.Num() < 1)
56   Вызывает Output.Log(ELogVerbosity::Error, TEXT("A category must be specified"))
57   Завершает вызов без значения
60 Объявляет — TOptional<FPersistentStorageCategory::CategoryStat> MaybeStat = FPersistentStorageManager::Get().GetCategoryStat(Args[0]);
61 Если (!MaybeStat)
63   Вызывает Output.Logf(ELogVerbosity::Error, TEXT("Category %s not found"), *Args[0])
64   Завершает вызов без значения
67 Вызывает Output.Logf(TEXT("%s"), *MaybeStat->Print())
69 Вызывает Output.Log(TEXT("Note: results may not be accurate if category is modified during verification."))
71 Объявляет — bool bVerified = true;
72 Объявляет — int64 TotalTrackedFileSize = Algo::TransformAccumulate(MaybeStat->FileSizes, &TPair<FString, int64>::Value, int64(0));
73 Если (TotalTrackedFileSize != MaybeStat->UsedSize)
75   Вызывает Output.Logf(ELogVerbosity::Error, TEXT("TotalTrackedFileSize %" INT64_FMT " does not match UsedSize %" INT64_FMT), TotalTrackedFileSize, MaybeStat->UsedSize)
76   Записывает в bVerified значение false
79 Объявляет — int64 TotalSizeOnDisk = 0;
80 Перебор — for (const FString& RootDir : FPersistentStorageManager::Get().GetRootDirectories())
82   Вызывает IFileManager::Get().IterateDirectoryStatRecursively(*RootDir, [&MaybeStat, &TotalSizeOnDisk](const TCHAR* FileOrDir, const FFileStatData& StatData) { if (StatData.bIsValid && !StatData.bIsDirectory) { for (const FString& Dir : MaybeStat->Directories) { if (ManagedStorageInternal::IsUnderDirectory(FileOrDir, Dir)) { TotalSizeOnDisk += StatData.FileSize; break; } } } return true; })
100 Если (TotalSizeOnDisk != MaybeStat->UsedSize)
102   Вызывает Output.Logf(ELogVerbosity::Error, TEXT("TotalSizeOnDisk %" INT64_FMT " does not match UsedSize %" INT64_FMT), TotalSizeOnDisk, MaybeStat->UsedSize)
103   Записывает в bVerified значение false
106 Если (bVerified)
108   Вызывает Output.Log(TEXT("Category Verified!"))
```

<a id="sym-1192292"></a>

## __anonad999e400402::__anonad999e400502

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 84 · function

```
__anonad999e400402::__anonad999e400502(const TCHAR* FileOrDir, const FFileStatData& StatData)
```

Лямбда AST · строки 84–97

```
83 Захват лямбды — [&MaybeStat, &TotalSizeOnDisk]
85 Если (StatData.bIsValid && !StatData.bIsDirectory)
87   Перебор — for (const FString& Dir : MaybeStat->Directories)
89     Если (ManagedStorageInternal::IsUnderDirectory(FileOrDir, Dir))
91       Обновляет TotalSizeOnDisk операцией += с StatData.FileSize
92       Выходит из ближайшего цикла или switch — break;
96 Возвращает true
```

<a id="sym-1192293"></a>

## __anonad999e400602

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 118 · function

```
__anonad999e400602(const TArray<FString>& Args)
```

Лямбда AST · строки 118–159

```
117 Захват лямбды — []
119 Если (Args.Num() < 2)
121   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Not enough parameters to run console command CreateDummyFileInPersistentStorage")
122   Завершает вызов без значения
127 Объявляет — const FString& DummyFilePath = Args[0];
128 Если (!FPaths::IsUnderDirectory(DummyFilePath, TEXT("/download0")))
130   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to write dummy file %ls.  File path is not under /download0", *DummyFilePath)
131   Завершает вызов без значения
134 Объявляет — int32 FileSize;
134 Операция — ;
135 Вызывает LexFromString(FileSize, *Args[1])
136 Объявляет — int32 BufferSize = 16 * 1024;
137 Объявляет — TArray<uint8> DummyBuffer;
138 Вызывает DummyBuffer.SetNum(BufferSize)
140 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*DummyFilePath, 0));
141 Если (!Ar)
143   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to write dummy file %ls.", *DummyFilePath)
144   Завершает вызов без значения
147 Объявляет — int32 RemainingBytesToWrite = FileSize;
148 Цикл с условием — while (RemainingBytesToWrite > 0)
150   Объявляет — int32 SizeToWrite = FMath::Min(RemainingBytesToWrite, BufferSize);
151   Вызывает Ar->Serialize(const_cast<uint8*>(DummyBuffer.GetData()), SizeToWrite)
152   Обновляет RemainingBytesToWrite операцией -= с SizeToWrite
155 Если (!Ar->Close())
157   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "There was an error writing to file %ls.", *DummyFilePath)
```

<a id="sym-1192294"></a>

## ManagedStorageInternal::IsUnderDirectory

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 163 · function

```
bool ManagedStorageInternal::IsUnderDirectory(const FString & Path,const FString & Directory)
```

AST · строки 163–179

```
170 Объявляет — int32 DirectoryLen = Directory.Len();
171 Если (Directory.EndsWith(TEXT("/")))
173   Обновляет DirectoryLen операцией -= с 1
176 Объявляет — int Compare = FCString::Strnicmp(*Path, *Directory, DirectoryLen);
178 Возвращает Compare == 0 && (Path.Len() == Directory.Len() || Path[DirectoryLen] == TEXT('/'))
```

<a id="sym-1192295"></a>

## FManagedStorageScopeFileLock::Unlock

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 181 · function

```
void FManagedStorageScopeFileLock::Unlock()
```

AST · строки 181–189

```
183 Если (pFileCS)
185   Вызывает pFileCS->Unlock()
186   Вызывает FPersistentStorageManager::Get().Categories.GetCategories()[ManagedFile.Category].GetLockRegistry().ReleaseLock(ManagedFile.FullFilename)
187   Записывает в pFileCS значение nullptr
```

<a id="sym-1192296"></a>

## FManagedStorageScopeFileLock::Lock

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 191 · function

```
void FManagedStorageScopeFileLock::Lock()
```

AST · строки 191–198

```
193 Если (ManagedFile)
195   Записывает в pFileCS значение FPersistentStorageManager::Get().Categories.GetCategories()[ManagedFile.Category].GetLockRegistry().GetLock(ManagedFile.FullFilename)
196   Вызывает pFileCS->Lock()
```

<a id="sym-1192297"></a>

## FPersistentStorageManager::Get

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 200 · function

```
FPersistentStorageManager & FPersistentStorageManager::Get()
```

Границы Ctags · строки 200–205

```
202 Вызывает check(IsReady())
203 Объявляет — static FPersistentStorageManager Singleton;
204 Возвращает Singleton
```

<a id="sym-1192298"></a>

## FPersistentStorageManager::FPersistentStorageManager

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 207 · function

```
FPersistentStorageManager::FPersistentStorageManager()
```

AST · строки 207–212

```
208 Инициализирует — : bInitialized(false) , Categories(InitCategories())
211 Вызывает RootDirectories.Init(Categories.GetCategories())
```

<a id="sym-1192299"></a>

## FPersistentStorageManager::InitCategories

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 214 · function

```
FPersistentStorageManager::FCategoryInfo FPersistentStorageManager::InitCategories()
```

AST · строки 214–339

```
216 Вызывает check(GConfig)
218 Объявляет — TArray<FPersistentStorageCategory> Categories;
219 Объявляет — int32 DefaultCategory = -1;
221 Объявляет — TMap<FString, FString> CustomDirectoryReplace;
222 Вызывает CustomDirectoryReplace.Add(TEXT("[persistent]"), FPaths::ConvertRelativePathToFull(FPaths::ProjectPersistentDownloadDir()))
223 Вызывает CustomDirectoryReplace.Add(TEXT("[saved]"), FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir()))
225 Перебор — for (TPair<FString, FString>& Pair : CustomDirectoryReplace)
227   Если (!Pair.Value.EndsWith(TEXT("/")))
229     Обновляет Pair.Value операцией += с TEXT("/")
235 Объявляет — TArray<FString> CategoryConfigs;
236 Вызывает GConfig->GetArray(TEXT("PersistentStorageManager"), TEXT("Categories"), CategoryConfigs, GEngineIni)
238 Вызывает Categories.Empty(CategoryConfigs.Num())
239 Перебор — for (const FString& Category : CategoryConfigs)
241   Объявляет — FString TrimmedCategory = Category;
242   Вызывает TrimmedCategory.TrimStartAndEndInline()
243   Если (TrimmedCategory.Left(1) == TEXT("("))
245     Вызывает TrimmedCategory.RightChopInline(1, EAllowShrinking::No)
247   Если (TrimmedCategory.Right(1) == TEXT(")"))
249     Вызывает TrimmedCategory.LeftChopInline(1, EAllowShrinking::No)
253   Объявляет — const TCHAR* PropertyName = TEXT("Name=");
254   Объявляет — const TCHAR* PropertyQuotaMB = TEXT("QuotaMB=");
255   Объявляет — const TCHAR* PropertyDirectories = TEXT("Directories=");
256   Объявляет — const TCHAR* PropertyOptionalQuotaMB = TEXT("OptionalQuotaMB=");
257   Объявляет — FString CategoryName;
258   Объявляет — int64 QuotaInMB;
259   Объявляет — FString DirectoryNames;
261   Если (FParse::Value(*TrimmedCategory, PropertyName, CategoryName) && FParse::Value(*TrimmedCategory, PropertyQuotaMB, QuotaInMB) && FParse::Value(*TrimmedCategory, PropertyDirectories, DirectoryNames, false))
265     Если (CategoryName.Len() == 0)
267       Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Found empty category in [PersistentStorageManager]:Categories")
268       Переходит к следующей итерации — continue;
271     Объявляет — int64 OptionalQuotaMB;
272     Если (FParse::Value(*TrimmedCategory, PropertyOptionalQuotaMB, OptionalQuotaMB) == false)
274       Записывает в OptionalQuotaMB значение 0
277     Вызывает CategoryName.ReplaceInline(TEXT("\""), TEXT(""))
280     Если (DirectoryNames.Left(1) == TEXT("("))
282       Вызывает DirectoryNames.RightChopInline(1, EAllowShrinking::No)
284     Если (DirectoryNames.Right(1) == TEXT(")"))
286       Вызывает DirectoryNames.LeftChopInline(1, EAllowShrinking::No)
289     Объявляет — TArray<FString> Directories;
290     Вызывает DirectoryNames.ParseIntoArray(Directories, TEXT(","))
291     Перебор — for (FString& DirectoryName : Directories)
293       Вызывает DirectoryName.ReplaceInline(TEXT("\""), TEXT(""))
295       Объявляет — bool bUsedCustomDirectory = false;
296       Перебор — for (const TPair<FString, FString>& DirectoryMapping : CustomDirectoryReplace)
298         Если (DirectoryName.ReplaceInline(*DirectoryMapping.Key, *DirectoryMapping.Value) > 0)
300           Записывает в bUsedCustomDirectory значение true
304       Если (bUsedCustomDirectory)
306         Вызывает FPaths::NormalizeDirectoryName(DirectoryName)
308       Иначе
311         Записывает в DirectoryName значение FPaths::ConvertRelativePathToFull(FPaths::ProjectPersistentDownloadDir() / DirectoryName)
317     Объявляет — int64 QuotaInMBOverride = -1;
318     Объявляет — FString CommandLineOptionName = FString::Printf(TEXT("persistentstoragequota%s="), *CategoryName);
319     Если (FParse::Value(FCommandLine::Get(), *CommandLineOptionName, QuotaInMBOverride))
321       Записывает в QuotaInMB значение QuotaInMBOverride
324     Объявляет — int64 Quota = (QuotaInMB >= 0) ? QuotaInMB * 1024 * 1024 : -1;
325     Объявляет — int64 OptionalQuota = (OptionalQuotaMB >= 0) ? OptionalQuotaMB * 1024 * 1024 : 0;
326     Вызывает Categories.Emplace(MoveTemp(CategoryName), MoveTemp(Directories), Quota, OptionalQuota)
330 Объявляет — FString DefaultCategoryName;
331 Вызывает GConfig->GetString(TEXT("PersistentStorageManager"), TEXT("DefaultCategoryName"), DefaultCategoryName, GEngineIni)
332 Записывает в DefaultCategory значение Algo::IndexOfBy(Categories, DefaultCategoryName, [](const FPersistentStorageCategory& Cat) { return Cat.GetCategoryName(); })
333 Если (DefaultCategory == INDEX_NONE)
335   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Default category %ls doesn't exist", *DefaultCategoryName)
338 Возвращает FCategoryInfo(MoveTemp(Categories), DefaultCategory)
```

<a id="sym-1192300"></a>

## FPersistentStorageManager::InitCategories::__anonad999e400702

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 332 · function

```
FPersistentStorageManager::InitCategories::__anonad999e400702(const FPersistentStorageCategory& Cat)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — []
332 Возвращает Cat.GetCategoryName()
```

<a id="sym-1192301"></a>

## FPersistentStorageManager::FRootDirInfo::Init

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 341 · function

```
void FPersistentStorageManager::FRootDirInfo::Init(TArrayView<const FPersistentStorageCategory> InCategories)
```

Границы Ctags · строки 341–357

```
343 Объявляет — FString PersistentDownloadDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectPersistentDownloadDir());
345 Перебор — for (const FPersistentStorageCategory& Category : InCategories)
347   Перебор — for (const FString& Dir : Category.GetDirectories())
349     Если (!ManagedStorageInternal::IsUnderDirectory(Dir, PersistentDownloadDir))
351       Вызывает RootDirectories.Add(Dir)
356 Вызывает RootDirectories.Add(MoveTemp(PersistentDownloadDir))
```

<a id="sym-1192302"></a>

## FPersistentStorageManager::FCategoryInfo::FCategoryInfo

Source/Runtime/Core/Private/HAL/IPlatformFileManagedStorageWrapper.cpp, строка 359 · function

```
FPersistentStorageManager::FCategoryInfo::FCategoryInfo(TArray<FPersistentStorageCategory> && InCategories,int32 InDefaultCategory)
```

Границы Ctags · строки 359–363

```
362 Пустое тело функции.
```

<a id="sym-1192303"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/HAL/IPlatformFileOpenLogWrapper.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFileOpenOrder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1192304"></a>

## FLoggingAsyncReadFileHandle::ReadRequest

Source/Runtime/Core/Private/HAL/IPlatformFileOpenLogWrapper.cpp, строка 13 · function

```
IAsyncReadRequest * FLoggingAsyncReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags,FAsyncFileCallBack * CompleteCallback,uint8 * UserSuppliedMemory)
```

AST · строки 13–20

```
15 Если ((PriorityAndFlags & AIOP_FLAG_PRECACHE) == 0)
17   Вызывает Owner->AddToOpenLog(*Filename)
19 Возвращает ActualRequest->ReadRequest(Offset, BytesToRead, PriorityAndFlags, CompleteCallback, UserSuppliedMemory)
```

<a id="sym-1192305"></a>

## FPlatformFileOpenLog::Initialize

Source/Runtime/Core/Private/HAL/IPlatformFileOpenLogWrapper.cpp, строка 22 · function

```
bool FPlatformFileOpenLog::Initialize(IPlatformFile * Inner,const TCHAR * CommandLineParam)
```

AST · строки 22–107

```
24 Записывает в LowerLevel значение Inner
25 Объявляет — FString LogFileDirectory;
26 Объявляет — FString LogFilePath;
27 Объявляет — FString PlatformStr;
28 Объявляет — FString OutputDirectoryBase;
30 Если (!FParse::Value(CommandLineParam, TEXT("FOOBASEDIR="), OutputDirectoryBase))
32   Если (FParse::Param(CommandLineParam, TEXT("FOOUSESAVEDDIR")))
34     Записывает в OutputDirectoryBase значение FPaths::ProjectSavedDir()
36   Иначе
38     Записывает в OutputDirectoryBase значение FPlatformMisc::ProjectDir()
42 Если (FParse::Value(CommandLineParam, TEXT("TARGETPLATFORM="), PlatformStr))
44   Объявляет — TArray<FString> PlatformNames;
45   Если (!(PlatformStr == TEXT("None") || PlatformStr == TEXT("All")))
47     Вызывает PlatformStr.ParseIntoArray(PlatformNames, TEXT("+"), true)
50   Цикл — for (int32 Platform = 0; Platform < PlatformNames.Num(); ++Platform)
52     Если (FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformNames[Platform]).bIsConfidential)
54       Записывает в LogFileDirectory значение FPaths::Combine(OutputDirectoryBase, TEXT("Platforms"), *PlatformNames[Platform], TEXT("Build"), TEXT("FileOpenOrder"))
56     Иначе
58       Записывает в LogFileDirectory значение FPaths::Combine(OutputDirectoryBase, TEXT("Build"), *PlatformNames[Platform], TEXT("FileOpenOrder"))
60     Ветка препроцессора — #if WITH_EDITOR
61       Записывает в LogFilePath значение FPaths::Combine(*LogFileDirectory, TEXT("EditorOpenOrder.log"))
62       Ветка препроцессора — #else
63         Объявляет — FString OrderSuffix;
64         Вызывает FParse::Value(CommandLineParam, TEXT("FooSuffix="), OrderSuffix)
66         Объявляет — FString GameOpenOrderFileName = FString::Printf(TEXT("GameOpenOrder%s.log"), *OrderSuffix);
67         Записывает в LogFilePath значение FPaths::Combine(*LogFileDirectory, *GameOpenOrderFileName)
69     Вызывает Inner->CreateDirectoryTree(*LogFileDirectory)
70     Объявляет — auto* FileHandle = Inner->OpenWrite(*LogFilePath, false, false);
71     Если (FileHandle)
73       Вызывает LogOutput.Add(FileHandle)
75     Вызывает UE_LOGF(LogFileOpenOrder, Log, "Initialized file open order log : %ls", *LogFilePath)
78 Иначе
80   Если (FDataDrivenPlatformInfoRegistry::GetPlatformInfo(FPlatformProperties::IniPlatformName()).bIsConfidential)
82     Записывает в LogFileDirectory значение FPaths::Combine(OutputDirectoryBase, TEXT("Platforms"), StringCast<TCHAR>(FPlatformProperties::PlatformName()).Get(), TEXT("Build"), TEXT("FileOpenOrder"))
84   Иначе
86     Записывает в LogFileDirectory значение FPaths::Combine(OutputDirectoryBase, TEXT("Build"), StringCast<TCHAR>(FPlatformProperties::PlatformName()).Get(), TEXT("FileOpenOrder"))
88   Ветка препроцессора — #if WITH_EDITOR
89     Записывает в LogFilePath значение FPaths::Combine(*LogFileDirectory, TEXT("EditorOpenOrder.log"))
90     Ветка препроцессора — #else
91       Записывает в LogFilePath значение FPaths::Combine(*LogFileDirectory, TEXT("GameOpenOrder.log"))
93   Вызывает Inner->CreateDirectoryTree(*LogFileDirectory)
94   Объявляет — auto* FileHandle = Inner->OpenWrite(*LogFilePath, false, false);
95   Если (FileHandle)
97     Вызывает LogOutput.Add(FileHandle)
99   Вызывает UE_LOGF(LogFileOpenOrder, Log, "Initialized file open order log : %ls", *LogFilePath)
103 Записывает в bLogDuplicates значение FParse::Param(CommandLineParam, TEXT("FooLogDuplicates"))
105 Записывает в GPlatformFileOpenLog значение this
106 Возвращает true
```

<a id="sym-1192306"></a>

## FPlatformFileOpenLog::OpenMappedEx

Source/Runtime/Core/Private/HAL/IPlatformFileOpenLogWrapper.cpp, строка 109 · function

```
FOpenMappedResult FPlatformFileOpenLog::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

Возвращает результат LowerLevel->OpenMappedEx с аргументами Filename, OpenOptions, MaximumSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает LowerLevel->OpenMappedEx(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1192307"></a>

## FPlatformFileOpenLog::OpenMappedEx2

Source/Runtime/Core/Private/HAL/IPlatformFileOpenLogWrapper.cpp, строка 114 · function

```
FOpenMappedResult FPlatformFileOpenLog::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

Возвращает результат LowerLevel->OpenMappedEx2 с аргументами Filename, OpenOptions, MaximumSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает LowerLevel->OpenMappedEx2(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1192308"></a>

## FPlatformFileOpenLog::AddLabelInternal

Source/Runtime/Core/Private/HAL/IPlatformFileOpenLogWrapper.cpp, строка 119 · function

```
void FPlatformFileOpenLog::AddLabelInternal(const TCHAR * Fmt,...)
```

AST · строки 119–130

```
121 Если (GPlatformFileOpenLog)
123   Объявляет — TCHAR Buffer[256];
124   Вызывает GET_TYPED_VARARGS(TCHAR, Buffer, UE_ARRAY_COUNT(Buffer), UE_ARRAY_COUNT(Buffer) - 1, Fmt, Fmt)
125   Записывает в Buffer[255] значение '\0'
126   Вызывает GPlatformFileOpenLog->AddLabelToOpenLog(Buffer)
128   Вызывает UE_LOGF(LogFileOpenOrder, Log, "Label: %ls", Buffer)
```

<a id="sym-1192309"></a>

## UE::LLMPrivate::FActiveTags::FActiveTags

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 10 · function

```
UE::LLMPrivate::FActiveTags::FActiveTags()
```

AST · строки 10–17

```
12 Объявляет — const int32 GlobalNum = GetGlobalNum();
13 Цикл — for (int32 Index = 0; Index < GlobalNum; ++Index)
15   Записывает в Values[Index] значение nullptr
```

<a id="sym-1192310"></a>

## UE::LLMPrivate::FActiveTags::FActiveTags

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 19 · function

```
UE::LLMPrivate::FActiveTags::FActiveTags(const FActiveTags & Other)
```

AST · строки 19–22

```
21 Записывает в *this значение Other
```

<a id="sym-1192311"></a>

## UE::LLMPrivate::FActiveTags::FActiveTags

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 24 · function

```
UE::LLMPrivate::FActiveTags::FActiveTags(FActiveTags && Other)
```

AST · строки 24–27

```
26 Записывает в *this значение (FActiveTags&&)Other
```

<a id="sym-1192312"></a>

## UE::LLMPrivate::FActiveTags::operator =

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 29 · function

```
FActiveTags & UE::LLMPrivate::FActiveTags::operator =(const FActiveTags & Other)
```

Границы Ctags · строки 29–37

```
31 Объявляет — const int32 GlobalNum = GetGlobalNum();
32 Цикл — for (int32 Index = 0; Index < GlobalNum; ++Index)
34   Записывает в Values[Index] значение Other.Values[Index]
36 Возвращает *this
```

<a id="sym-1192313"></a>

## UE::LLMPrivate::FActiveTags::operator =

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 39 · function

```
FActiveTags & UE::LLMPrivate::FActiveTags::operator =(FActiveTags && Other)
```

Границы Ctags · строки 39–47

```
41 Объявляет — const int32 GlobalNum = GetGlobalNum();
42 Цикл — for (int32 Index = 0; Index < GlobalNum; ++Index)
44   Записывает в Values[Index] значение Other.Values[Index]
46 Возвращает *this
```

<a id="sym-1192314"></a>

## UE::LLMPrivate::FActiveTags::operator []

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 49 · function

```
const FTagData * & UE::LLMPrivate::FActiveTags::operator [](int32 Index)
```

Границы Ctags · строки 49–54

```
51 Вызывает LLMCheck(0 <= Index)
52 Вызывает LLMCheck(Index < GetGlobalNum())
53 Возвращает Values[Index]
```

<a id="sym-1192315"></a>

## UE::LLMPrivate::FActiveTags::operator []

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 56 · function

```
const FTagData * const & UE::LLMPrivate::FActiveTags::operator [](int32 Index) const
```

Границы Ctags · строки 56–61

```
58 Вызывает LLMCheck(0 <= Index)
59 Вызывает LLMCheck(Index < GetGlobalNum())
60 Возвращает Values[Index]
```

<a id="sym-1192316"></a>

## UE::LLMPrivate::FActiveTags::Num

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 63 · function

```
int32 UE::LLMPrivate::FActiveTags::Num() const
```

Возвращает результат GetGlobalNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetGlobalNum()
```

<a id="sym-1192317"></a>

## UE::LLMPrivate::FActiveTags::operator ==

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 68 · function

```
bool UE::LLMPrivate::FActiveTags::operator ==(const FActiveTags & Other) const
```

AST · строки 68–79

```
70 Объявляет — const int32 GlobalNum = GetGlobalNum();
71 Цикл — for (int32 Index = 0; Index < GlobalNum; ++Index)
73   Если (Values[Index] != Other.Values[Index])
75     Возвращает false
78 Возвращает true
```

<a id="sym-1192318"></a>

## UE::LLMPrivate::FActiveTags::GetSystemsTagData

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 81 · function

```
const FTagData * UE::LLMPrivate::FActiveTags::GetSystemsTagData() const
```

AST · строки 81–85

```
83 Вызывает LLMCheck(GetGlobalNum() > 0)
84 Возвращает Values[0]
```

<a id="sym-1192319"></a>

## UE::LLMPrivate::FActiveTags::SetSystemsTagData

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 87 · function

```
void UE::LLMPrivate::FActiveTags::SetSystemsTagData(const FTagData * TagData)
```

AST · строки 87–91

```
89 Вызывает LLMCheck(GetGlobalNum() > 0)
90 Записывает в Values[0] значение TagData
```

<a id="sym-1192320"></a>

## UE::LLMPrivate::FActiveTags::begin

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 93 · function

```
const FTagData ** UE::LLMPrivate::FActiveTags::begin()
```

AST · строки 93–96

```
95 Возвращает Values
```

<a id="sym-1192321"></a>

## UE::LLMPrivate::FActiveTags::begin

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 98 · function

```
const FTagData * const * UE::LLMPrivate::FActiveTags::begin() const
```

AST · строки 98–101

```
100 Возвращает Values
```

<a id="sym-1192322"></a>

## UE::LLMPrivate::FActiveTags::end

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 103 · function

```
const FTagData * const * UE::LLMPrivate::FActiveTags::end() const
```

AST · строки 103–106

```
105 Возвращает Values + GetGlobalNum()
```

<a id="sym-1192323"></a>

## UE::LLMPrivate::FActiveTags::GetGlobalNum

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 108 · function

```
int32 UE::LLMPrivate::FActiveTags::GetGlobalNum()
```

Возвращает результат GetGlobalNumStorage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает GetGlobalNumStorage()
```

<a id="sym-1192324"></a>

## UE::LLMPrivate::FActiveTags::SetGlobalNum

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 113 · function

```
void UE::LLMPrivate::FActiveTags::SetGlobalNum(int32 NewNum)
```

AST · строки 113–116

```
115 Записывает в GetGlobalNumStorage() значение NewNum
```

<a id="sym-1192325"></a>

## UE::LLMPrivate::FActiveTags::ConvertToPostCommandlineBootstrap

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 118 · function

```
FActiveTags UE::LLMPrivate::FActiveTags::ConvertToPostCommandlineBootstrap(const FActiveTags & NewDefaults)
```

AST · строки 118–127

```
120 Объявляет — FActiveTags Result;
121 Записывает в Result[0] значение (*this)[0]
122 Цикл — for (int32 Index = 1; Index < GetGlobalNum(); ++Index)
124   Записывает в Result[Index] значение NewDefaults[Index]
126 Возвращает Result
```

<a id="sym-1192326"></a>

## UE::LLMPrivate::FActiveTags::GetGlobalNumStorage

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 129 · function

```
int32 & UE::LLMPrivate::FActiveTags::GetGlobalNumStorage()
```

Границы Ctags · строки 129–133

```
131 Объявляет — static int32 GlobalNum = 1;
132 Возвращает GlobalNum
```

<a id="sym-1192327"></a>

## UE::LLMPrivate::GetTypeHash

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.cpp, строка 135 · function

```
uint32 UE::LLMPrivate::GetTypeHash(const FActiveTags & Values)
```

AST · строки 135–148

```
137 Объявляет — using namespace UE::LLMPrivate;
140 Объявляет — constexpr uint32 Initial = 101;
141 Объявляет — constexpr uint32 Multiplier = 103;
142 Объявляет — uint32 Result = Initial;
143 Перебор — for (const FTagData* Ptr : Values)
145   Записывает в Result значение Result * Multiplier + ::GetTypeHash(Ptr)
147 Возвращает Result
```

<a id="sym-1192328"></a>

## UE::LLMPrivate::FActiveTags::FActiveTags

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 25 · prototype

```
UE::LLMPrivate::FActiveTags::FActiveTags()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192309)

<a id="sym-1192329"></a>

## UE::LLMPrivate::FActiveTags::FActiveTags

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 26 · prototype

```
UE::LLMPrivate::FActiveTags::FActiveTags(const FActiveTags & Other)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192310)

<a id="sym-1192330"></a>

## UE::LLMPrivate::FActiveTags::FActiveTags

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 27 · prototype

```
UE::LLMPrivate::FActiveTags::FActiveTags(FActiveTags && Other)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192311)

<a id="sym-1192331"></a>

## UE::LLMPrivate::FActiveTags::operator =

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 28 · prototype

```
FActiveTags & UE::LLMPrivate::FActiveTags::operator =(const FActiveTags & Other)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192312)

<a id="sym-1192332"></a>

## UE::LLMPrivate::FActiveTags::operator =

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 29 · prototype

```
FActiveTags & UE::LLMPrivate::FActiveTags::operator =(FActiveTags && Other)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192313)

<a id="sym-1192333"></a>

## UE::LLMPrivate::FActiveTags::operator []

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 31 · prototype

```
const FTagData * & UE::LLMPrivate::FActiveTags::operator [](int32 Index)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192314)

<a id="sym-1192334"></a>

## UE::LLMPrivate::FActiveTags::operator []

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 32 · prototype

```
const FTagData * const & UE::LLMPrivate::FActiveTags::operator [](int32 Index) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192315)

<a id="sym-1192335"></a>

## UE::LLMPrivate::FActiveTags::Num

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 33 · prototype

```
int32 UE::LLMPrivate::FActiveTags::Num() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192316)

<a id="sym-1192336"></a>

## UE::LLMPrivate::FActiveTags::operator ==

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 35 · prototype

```
bool UE::LLMPrivate::FActiveTags::operator ==(const FActiveTags & Other) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192317)

<a id="sym-1192337"></a>

## UE::LLMPrivate::FActiveTags::GetSystemsTagData

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 38 · prototype

```
const FTagData * UE::LLMPrivate::FActiveTags::GetSystemsTagData() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192318)

Комментарий исходника

```
Get/Set the TagData stored for ELLMTagSet::None in this array. Non-null for initialized FActiveTags.
```

<a id="sym-1192338"></a>

## UE::LLMPrivate::FActiveTags::SetSystemsTagData

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 39 · prototype

```
void UE::LLMPrivate::FActiveTags::SetSystemsTagData(const FTagData * TagData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192319)

<a id="sym-1192339"></a>

## UE::LLMPrivate::FActiveTags::begin

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 41 · prototype

```
const FTagData ** UE::LLMPrivate::FActiveTags::begin()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192320)

<a id="sym-1192340"></a>

## UE::LLMPrivate::FActiveTags::begin

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 42 · prototype

```
const FTagData * const * UE::LLMPrivate::FActiveTags::begin() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192321)

<a id="sym-1192341"></a>

## UE::LLMPrivate::FActiveTags::end

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 43 · prototype

```
const FTagData * const * UE::LLMPrivate::FActiveTags::end() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192322)

<a id="sym-1192342"></a>

## UE::LLMPrivate::FActiveTags::GetGlobalNum

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 45 · prototype

```
int32 UE::LLMPrivate::FActiveTags::GetGlobalNum()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192323)

<a id="sym-1192343"></a>

## UE::LLMPrivate::FActiveTags::SetGlobalNum

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 46 · prototype

```
void UE::LLMPrivate::FActiveTags::SetGlobalNum(int32 NewNum)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192324)

<a id="sym-1192344"></a>

## UE::LLMPrivate::FActiveTags::ConvertToPostCommandlineBootstrap

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 48 · prototype

```
FActiveTags UE::LLMPrivate::FActiveTags::ConvertToPostCommandlineBootstrap(const FActiveTags & NewDefaults)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192325)

<a id="sym-1192345"></a>

## UE::LLMPrivate::FActiveTags::GetGlobalNumStorage

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 51 · prototype

```
int32 & UE::LLMPrivate::FActiveTags::GetGlobalNumStorage()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192326)

<a id="sym-1192346"></a>

## UE::LLMPrivate::GetTypeHash

Source/Runtime/Core/Private/HAL/LLM/ActiveTags.h, строка 61 · prototype

```
uint32 UE::LLMPrivate::GetTypeHash(const UE::LLMPrivate::FActiveTags & Values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192347"></a>

## UE::LLMPrivate::FAllocationGroup::FAllocationGroup

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 10 · function

```
UE::LLMPrivate::FAllocationGroup::FAllocationGroup(int32 InIndexInAllocationGroups)
```

AST · строки 10–15

```
11 Инициализирует — : IndexInAllocationGroups(InIndexInAllocationGroups) , UpdatesSinceLastReference(0) , Initialized(0)
14 Пустое тело функции.
```

<a id="sym-1192348"></a>

## UE::LLMPrivate::FAllocationGroup::Initialize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 17 · function

```
void UE::LLMPrivate::FAllocationGroup::Initialize(const FActiveTags & InActiveTags)
```

AST · строки 17–31

```
19 Вызывает LLMCheck(InActiveTags[0] != nullptr)
21 Записывает в ActiveTags значение InActiveTags
22 Перебор — for (const int64& Size : TrackerSizes)
24   Вызывает LLMCheck(Size == 0)
26 Вызывает LLMCheck(UpdatesSinceLastReference == 0)
27 Вызывает LLMCheck(ActiveAllocs == 0)
28 Вызывает LLMCheck(ThreadRefCount.load(std::memory_order_relaxed) == 0)
30 Записывает в Initialized значение 1
```

<a id="sym-1192349"></a>

## UE::LLMPrivate::FAllocationGroup::Reset

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 33 · function

```
void UE::LLMPrivate::FAllocationGroup::Reset()
```

AST · строки 33–45

```
35 Записывает в Initialized значение 0
37 Записывает в ActiveTags значение FActiveTags()
38 Перебор — for (int64& Size : TrackerSizes)
40   Записывает в Size значение 0
42 Записывает в UpdatesSinceLastReference значение 0
43 Записывает в ActiveAllocs значение 0
44 Вызывает ThreadRefCount.store(0, std::memory_order_relaxed)
```

<a id="sym-1192350"></a>

## UE::LLMPrivate::FAllocationGroup::IsInitialized

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 47 · function

```
bool UE::LLMPrivate::FAllocationGroup::IsInitialized() const
```

Результат определяет оператор != для левого операнда Initialized и правого операнда 0.

AST · строки 47–50

```
49 Возвращает Initialized != 0
```

<a id="sym-1192351"></a>

## UE::LLMPrivate::FAllocationGroup::GetIndex

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 52 · function

```
int32 UE::LLMPrivate::FAllocationGroup::GetIndex() const
```

AST · строки 52–55

```
54 Возвращает IndexInAllocationGroups
```

<a id="sym-1192352"></a>

## UE::LLMPrivate::FAllocationGroup::GetActiveTags

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 57 · function

```
const FActiveTags & UE::LLMPrivate::FAllocationGroup::GetActiveTags() const
```

Границы Ctags · строки 57–60

```
59 Возвращает ActiveTags
```

<a id="sym-1192353"></a>

## UE::LLMPrivate::FAllocationGroup::ConvertToPostCommandlineBootstrap

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 62 · function

```
void UE::LLMPrivate::FAllocationGroup::ConvertToPostCommandlineBootstrap(const FActiveTags & NewDefaults)
```

AST · строки 62–65

```
64 Записывает в ActiveTags значение ActiveTags.ConvertToPostCommandlineBootstrap(NewDefaults)
```

<a id="sym-1192354"></a>

## UE::LLMPrivate::FAllocationGroup::AddSizeAndAllocReferences

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 67 · function

```
void UE::LLMPrivate::FAllocationGroup::AddSizeAndAllocReferences(ELLMTracker Tracker,int64 DeltaSize,int32 DeltaAllocs,EPruningLevel PruningLevel)
```

AST · строки 67–78

```
72 Обновляет ActiveAllocs операцией += с DeltaAllocs
73 Обновляет TrackerSizes[static_cast<uint8>(Tracker)] операцией += с DeltaSize
74 Если (PruningLevel > EPruningLevel::None)
76   Записывает в UpdatesSinceLastReference значение 0
```

<a id="sym-1192355"></a>

## UE::LLMPrivate::FAllocationGroup::GetSize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 80 · function

```
int64 UE::LLMPrivate::FAllocationGroup::GetSize(ELLMTracker Tracker) const
```

AST · строки 80–83

```
82 Возвращает TrackerSizes[static_cast<uint8>(Tracker)]
```

<a id="sym-1192356"></a>

## UE::LLMPrivate::FAllocationGroup::GetUpdatesSinceLastReference

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 85 · function

```
int32 UE::LLMPrivate::FAllocationGroup::GetUpdatesSinceLastReference() const
```

AST · строки 85–88

```
87 Возвращает static_cast<int32>(UpdatesSinceLastReference)
```

<a id="sym-1192357"></a>

## UE::LLMPrivate::FAllocationGroup::IncrementUpdatesSinceLastReference

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 90 · function

```
void UE::LLMPrivate::FAllocationGroup::IncrementUpdatesSinceLastReference()
```

AST · строки 90–98

```
94 Если (UpdatesSinceLastReference < 0xffff)
96   Операция — ++UpdatesSinceLastReference
```

<a id="sym-1192358"></a>

## UE::LLMPrivate::FAllocationGroup::ResetUpdatesSinceLastReference

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 100 · function

```
void UE::LLMPrivate::FAllocationGroup::ResetUpdatesSinceLastReference()
```

Выполняет присваивание UpdatesSinceLastReference из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в UpdatesSinceLastReference значение 0
```

<a id="sym-1192359"></a>

## UE::LLMPrivate::FAllocationGroup::AddRefThread

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 105 · function

```
void UE::LLMPrivate::FAllocationGroup::AddRefThread()
```

Передаёт управление ThreadRefCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает ThreadRefCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1192360"></a>

## UE::LLMPrivate::FAllocationGroup::ReleaseThread

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 110 · function

```
void UE::LLMPrivate::FAllocationGroup::ReleaseThread()
```

AST · строки 110–114

```
112 Объявляет — int32 OldValue = ThreadRefCount.fetch_add(-1, std::memory_order_relaxed);
113 Вызывает LLMCheck(OldValue >= 1)
```

<a id="sym-1192361"></a>

## UE::LLMPrivate::FAllocationGroup::IsReferenced

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 116 · function

```
bool UE::LLMPrivate::FAllocationGroup::IsReferenced() const
```

AST · строки 116–134

```
118 Если (ActiveAllocs != 0)
120   Возвращает true
122 Перебор — for (uint64 Size : TrackerSizes)
124   Если (Size != 0)
126     Возвращает true
129 Если (ThreadRefCount.load(std::memory_order_relaxed) != 0)
131   Возвращает true
133 Возвращает false
```

<a id="sym-1192362"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalInitialize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 136 · function

```
void UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalInitialize(FAllocationGroup * InGroup,bool bReferenceTrack)
```

AST · строки 136–151

```
138 Если (Group)
140   Завершает вызов без значения
142 Вызывает LLMCheck(InGroup != nullptr)
143 Записывает в Group значение InGroup
144 Если (bReferenceTrack)
146   Вызывает Group->AddRefThread()
148 Записывает в Size значение 0
149 Записывает в ActiveAllocs значение 0
150 Записывает в UpdatesSinceLastAllocationChange значение 0
```

<a id="sym-1192363"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalReset

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 153 · function

```
void UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalReset(bool bReferenceTrack)
```

AST · строки 153–164

```
155 Если (!Group)
157   Завершает вызов без значения
159 Если (bReferenceTrack)
161   Вызывает Group->ReleaseThread()
163 Записывает в Group значение nullptr
```

<a id="sym-1192364"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::IsInitialized

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 166 · function

```
bool UE::LLMPrivate::FAllocationGroupTrackingData::IsInitialized() const
```

Результат определяет оператор != для левого операнда Group и правого операнда nullptr.

AST · строки 166–169

```
168 Возвращает Group != nullptr
```

<a id="sym-1192365"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetGroup

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 171 · function

```
FAllocationGroup * UE::LLMPrivate::FAllocationGroupTrackingData::GetGroup() const
```

AST · строки 171–174

```
173 Возвращает Group
```

<a id="sym-1192366"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetSize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 176 · function

```
int64 UE::LLMPrivate::FAllocationGroupTrackingData::GetSize() const
```

AST · строки 176–179

```
178 Возвращает Size
```

<a id="sym-1192367"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetActiveAllocs

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 181 · function

```
int32 UE::LLMPrivate::FAllocationGroupTrackingData::GetActiveAllocs() const
```

AST · строки 181–184

```
183 Возвращает ActiveAllocs
```

<a id="sym-1192368"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::TrackAllocOrFree

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 186 · function

```
void UE::LLMPrivate::FAllocationGroupTrackingData::TrackAllocOrFree(int64 DeltaSize,int32 DeltaActiveAllocs)
```

AST · строки 186–191

```
188 Обновляет Size операцией += с DeltaSize
189 Обновляет ActiveAllocs операцией += с DeltaActiveAllocs
190 Записывает в UpdatesSinceLastAllocationChange значение 0
```

<a id="sym-1192369"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::DetachSizeAndActiveAllocs

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 193 · function

```
void UE::LLMPrivate::FAllocationGroupTrackingData::DetachSizeAndActiveAllocs(FAllocationGroupTrackingData & Receiver,EPruningLevel PruningLevel)
```

AST · строки 193–211

```
195 Если (!Receiver.Group)
197   Записывает в Receiver.Group значение Group
198   Записывает в Receiver.Size значение 0
199   Вызывает LLMCheck(Receiver.GetActiveAllocs() == 0)
200   Записывает в Receiver.ActiveAllocs значение 0
202 Обновляет Receiver.Size операцией += с Size
203 Обновляет Receiver.ActiveAllocs операцией += с ActiveAllocs
205 Записывает в Size значение 0
206 Записывает в ActiveAllocs значение 0
207 Если (PruningLevel > EPruningLevel::None)
209   Операция — ++UpdatesSinceLastAllocationChange
```

<a id="sym-1192370"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetUpdatesSinceLastAllocationChange

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.cpp, строка 213 · function

```
int32 UE::LLMPrivate::FAllocationGroupTrackingData::GetUpdatesSinceLastAllocationChange() const
```

AST · строки 213–216

```
215 Возвращает UpdatesSinceLastAllocationChange
```

<a id="sym-1192371"></a>

## UE::LLMPrivate::FAllocationGroup::FAllocationGroup

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 37 · prototype

```
UE::LLMPrivate::FAllocationGroup::FAllocationGroup(int32 InIndexInAllocationGroups)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192347)

<a id="sym-1192372"></a>

## UE::LLMPrivate::FAllocationGroup::Initialize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 39 · prototype

```
void UE::LLMPrivate::FAllocationGroup::Initialize(const FActiveTags & InActiveTags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192348)

<a id="sym-1192373"></a>

## UE::LLMPrivate::FAllocationGroup::Reset

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 40 · prototype

```
void UE::LLMPrivate::FAllocationGroup::Reset()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192349)

<a id="sym-1192374"></a>

## UE::LLMPrivate::FAllocationGroup::IsInitialized

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 43 · prototype

```
bool UE::LLMPrivate::FAllocationGroup::IsInitialized() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192350)

Комментарий исходника

```
Initialized flag, used to implement a pool allocator for Allocation groups.
```

<a id="sym-1192375"></a>

## UE::LLMPrivate::FAllocationGroup::GetIndex

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 45 · prototype

```
int32 UE::LLMPrivate::FAllocationGroup::GetIndex() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192351)

Комментарий исходника

```
Immutable data, this group's index in LLM's AllocationGroups.
```

<a id="sym-1192376"></a>

## UE::LLMPrivate::FAllocationGroup::GetActiveTags

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 50 · prototype

```
const FActiveTags & UE::LLMPrivate::FAllocationGroup::GetActiveTags() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192352)

Комментарий исходника

```
(Mostly) immutable data: the ActiveTags that this group is tracking.
Changes only during CommandLineBootStrapping.
```

<a id="sym-1192377"></a>

## UE::LLMPrivate::FAllocationGroup::ConvertToPostCommandlineBootstrap

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 53 · prototype

```
void UE::LLMPrivate::FAllocationGroup::ConvertToPostCommandlineBootstrap(const FActiveTags & NewDefaults)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192353)

Комментарий исходника

```
Modifies otherwise immutable data, call only when all threads are paused by the global LLM EnableLock.
```

<a id="sym-1192378"></a>

## UE::LLMPrivate::FAllocationGroup::AddSizeAndAllocReferences

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 60 · prototype

```
void UE::LLMPrivate::FAllocationGroup::AddSizeAndAllocReferences(ELLMTracker Tracker,int64 DeltaSize,int32 DeltaAllocs,EPruningLevel PruningLevel)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192354)

Комментарий исходника

```
Update-thread only.
Adds the accumulated change and Size and ActiveAllocs that were recorded by a thread over an update period.
Also updates lifetime data for later pruning, if PruningLevel != EPruningLevel::None.
```

<a id="sym-1192379"></a>

## UE::LLMPrivate::FAllocationGroup::GetSize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 62 · prototype

```
int64 UE::LLMPrivate::FAllocationGroup::GetSize(ELLMTracker Tracker) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192355)

Комментарий исходника

```
Update-thread only. Returns the currently known size of allocations in this group.
```

<a id="sym-1192380"></a>

## UE::LLMPrivate::FAllocationGroup::GetUpdatesSinceLastReference

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 65 · prototype

```
int32 UE::LLMPrivate::FAllocationGroup::GetUpdatesSinceLastReference() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192356)

Комментарий исходника

```
Update-thread only. Get/Modify the number of updates since the group was last referenced, used in pruning.
```

<a id="sym-1192381"></a>

## UE::LLMPrivate::FAllocationGroup::IncrementUpdatesSinceLastReference

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 66 · prototype

```
void UE::LLMPrivate::FAllocationGroup::IncrementUpdatesSinceLastReference()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192357)

<a id="sym-1192382"></a>

## UE::LLMPrivate::FAllocationGroup::ResetUpdatesSinceLastReference

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 67 · prototype

```
void UE::LLMPrivate::FAllocationGroup::ResetUpdatesSinceLastReference()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192358)

<a id="sym-1192383"></a>

## UE::LLMPrivate::FAllocationGroup::AddRefThread

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 73 · prototype

```
void UE::LLMPrivate::FAllocationGroup::AddRefThread()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192359)

Комментарий исходника

```
Thread-safe increment of the reference counter on this. Reference count does not trigger destruction,
it is informational only, does not have to include all references, and is used by the pruning code.
```

<a id="sym-1192384"></a>

## UE::LLMPrivate::FAllocationGroup::ReleaseThread

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 78 · prototype

```
void UE::LLMPrivate::FAllocationGroup::ReleaseThread()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192360)

Комментарий исходника

```
Thread-safe decrement of the reference counter on this. Reference count does not trigger destruction,
it is informational only, does not have to include all references, and is used by the pruning code.
```

<a id="sym-1192385"></a>

## UE::LLMPrivate::FAllocationGroup::IsReferenced

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 86 · prototype

```
bool UE::LLMPrivate::FAllocationGroup::IsReferenced() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192361)

Комментарий исходника

```
Thread-safe report whether any threads or active allocations exist for *this.
Note that due to threading race conditions it is possible for our ActiveAllocs field to incorrectly hold
the value zero, but it is not possible for that to occur at the same time as ThreadRefCount == 0, so
the combined boolean value of ThreadRefCount != 0 || ActiveAllocs != 0 is always accurate. See the comment
in FLLMTracker::FetchAndClearTagSizes.
```

<a id="sym-1192386"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalInitialize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 112 · prototype

```
void UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalInitialize(FAllocationGroup * InGroup,bool bReferenceTrack=false)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192362)

Комментарий исходника

```
Initialize the TrackingData if not already initialized. Used when adding/removing TrackingDatas
from threads and the update thread. bReferenceTrack is set to true when the TrackingData is stored
on in the thread state for a thread other than the UpdateThread and therefore we need to record
its reference to its AllocationGroup to prevent the group from being pruned.
```

<a id="sym-1192387"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalReset

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 113 · prototype

```
void UE::LLMPrivate::FAllocationGroupTrackingData::ConditionalReset(bool bReferenceTrack=false)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192363)

<a id="sym-1192388"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::IsInitialized

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 114 · prototype

```
bool UE::LLMPrivate::FAllocationGroupTrackingData::IsInitialized() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192364)

<a id="sym-1192389"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetGroup

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 117 · prototype

```
FAllocationGroup * UE::LLMPrivate::FAllocationGroupTrackingData::GetGroup() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192365)

Комментарий исходника

```
The AllocationGroup tracked by this tracking data. Non-null when this TrackingData is initialized.
```

<a id="sym-1192390"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetSize

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 120 · prototype

```
int64 UE::LLMPrivate::FAllocationGroupTrackingData::GetSize() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192366)

Комментарий исходника

```
The postive or negative change in allocation size since the last time Detach was called.
```

<a id="sym-1192391"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetActiveAllocs

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 122 · prototype

```
int32 UE::LLMPrivate::FAllocationGroupTrackingData::GetActiveAllocs() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192367)

Комментарий исходника

```
The postive or negative change in the number of ActiveAllocs size since the last time Detach was called.
```

<a id="sym-1192392"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::TrackAllocOrFree

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 125 · prototype

```
void UE::LLMPrivate::FAllocationGroupTrackingData::TrackAllocOrFree(int64 DeltaSize,int32 DeltaActiveAllocs)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192368)

Комментарий исходника

```
Record the sum of a number of allocations or frees.
```

<a id="sym-1192393"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::DetachSizeAndActiveAllocs

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 127 · prototype

```
void UE::LLMPrivate::FAllocationGroupTrackingData::DetachSizeAndActiveAllocs(FAllocationGroupTrackingData & Receiver,EPruningLevel PruningLevel)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192369)

Комментарий исходника

```
Add the Size and ActiveAllocs from this into the Receiver, and optionally update reference data for pruning.
```

<a id="sym-1192394"></a>

## UE::LLMPrivate::FAllocationGroupTrackingData::GetUpdatesSinceLastAllocationChange

Source/Runtime/Core/Private/HAL/LLM/AllocationGroup.h, строка 133 · prototype

```
int32 UE::LLMPrivate::FAllocationGroupTrackingData::GetUpdatesSinceLastAllocationChange() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192370)

Комментарий исходника

```
Report the number of updates (calls to DetachSizeAndActiveAllocs) since the last time TrackAllocOrFree
was called; used to prune the TrackingData.
```

<a id="sym-1192395"></a>

## LlmTrackSetBreakpointHere

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 90 · function

```
FORCENOINLINE void LlmTrackSetBreakpointHere()
```

AST · строки 90–95

```
93 Объявляет — static int32 Dummy = 0;
94 Операция — Dummy++
```

<a id="sym-1192396"></a>

## FArraySlackTrackingHeader::AddAllocation

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 97 · function

```
void FArraySlackTrackingHeader::AddAllocation()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

AST · строки 97–146

```
99 Если (ArrayNum != INDEX_NONE)
101   Вызывает GArrayMaxByTag[Tag].fetch_add(ArrayMax * (int64)ElemSize, std::memory_order_relaxed)
102   Вызывает GArrayUsedByTag[Tag].fetch_add(ArrayNum * (int64)ElemSize, std::memory_order_relaxed)
105   Операция — ReallocCount++
108 Если (GArraySlackFirstStackOnly == false || NumStackFrames == 0)
111   Объявляет — constexpr int8 SkipStackFrames = 3;
112   Объявляет — uint64 StackFrameTemp[UE_ARRAY_COUNT(StackFrames) + SkipStackFrames];
113   Записывает в NumStackFrames значение (int8)FPlatformStackWalk::CaptureStackBackTrace(StackFrameTemp, UE_ARRAY_COUNT(StackFrameTemp)) - SkipStackFrames
114   Если (NumStackFrames < 0)
116     Записывает в NumStackFrames значение 0
118   Цикл — for (int32 StackIndex = 0; StackIndex < NumStackFrames; StackIndex++)
120     Записывает в StackFrames[StackIndex] значение StackFrameTemp[SkipStackFrames + StackIndex]
124 Если (GTrackArrayDetailedLock && GArraySlackInit)
127   Объявляет — FScopeLock Lock(GTrackArrayDetailedLock);
129   Если (GTrackArrayDetailedList)
131     Записывает в GTrackArrayDetailedList->Prev значение &Next
133   Записывает в Next значение GTrackArrayDetailedList
134   Записывает в Prev значение &GTrackArrayDetailedList
135   Записывает в GTrackArrayDetailedList значение this
137   Если ((Tag == GArraySlackTagToWatch) && (ElemSize == GArraySlackSizeToWatch) && (!GArraySlackMaxToWatch || (ArrayMax == GArraySlackMaxToWatch)))
141     Вызывает LlmTrackSetBreakpointHere()
144   Операция — GArrayCountByTag[Tag]++
```

<a id="sym-1192397"></a>

## FArraySlackTrackingHeader::RemoveAllocation

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 148 · function

```
void FArraySlackTrackingHeader::RemoveAllocation()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

AST · строки 148–171

```
150 Если (ArrayNum != INDEX_NONE)
152   Вызывает GArrayUsedByTag[Tag].fetch_sub(ArrayNum * (int64)ElemSize, std::memory_order_relaxed)
153   Вызывает GArrayMaxByTag[Tag].fetch_sub(ArrayMax * (int64)ElemSize, std::memory_order_release)
156 Если (Prev)
158   Объявляет — FScopeLock Lock(GTrackArrayDetailedLock);
160   Операция — GArrayCountByTag[Tag]--
162   Если (Next)
164     Записывает в Next->Prev значение Prev
166   Записывает в (*Prev) значение Next
168   Записывает в Next значение nullptr
169   Записывает в Prev значение nullptr
```

<a id="sym-1192398"></a>

## FArraySlackTrackingHeader::UpdateNumUsed

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 173 · function

```
void FArraySlackTrackingHeader::UpdateNumUsed(int64 NewNumUsed)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

AST · строки 173–195

```
175 Вызывает check(NewNumUsed <= ArrayMax)
177 Если ((Tag == GArraySlackTagToWatch) && (ElemSize == GArraySlackSizeToWatch) && (!GArraySlackMaxToWatch || (ArrayMax == GArraySlackMaxToWatch)))
181   Вызывает LlmTrackSetBreakpointHere()
186 Если (ArrayNum == INDEX_NONE)
188   Вызывает GArrayMaxByTag[Tag].fetch_add(ArrayMax * (int64)ElemSize, std::memory_order_relaxed)
189   Записывает в ArrayNum значение 0
190   Записывает в FirstAllocFrame значение (uint32)GFrameCounter
192 Вызывает GArrayUsedByTag[Tag].fetch_add((NewNumUsed - ArrayNum) * (int64)ElemSize, std::memory_order_relaxed)
193 Записывает в ArrayNum значение NewNumUsed
194 Записывает в ArrayPeak значение FMath::Max(ArrayPeak, (uint32)FMath::Min(NewNumUsed, 0xffffffffll))
```

<a id="sym-1192399"></a>

## FArraySlackTrackingHeader::Realloc

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 197 · function

```
FORCENOINLINE void * FArraySlackTrackingHeader::Realloc(void * Ptr,int64 Count,uint64 ElemSize,int32 Alignment)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

AST · строки 197–247

```
200 Объявляет — int32 HeaderAlign = FPlatformMath::RoundUpToPowerOfTwo(sizeof(FArraySlackTrackingHeader));
201 Объявляет — int32 PaddingRequired = HeaderAlign > Alignment ? HeaderAlign : Alignment;
204 Если (Ptr)
206   Объявляет — FArraySlackTrackingHeader* TrackingHeader = (FArraySlackTrackingHeader*)((uint8*)Ptr - sizeof(FArraySlackTrackingHeader));
207   Вызывает TrackingHeader->RemoveAllocation()
209   Записывает в Ptr значение (uint8*)TrackingHeader - TrackingHeader->AllocOffset
212 Объявляет — uint8* ResultPtr = nullptr;
213 Если (Count)
215   Записывает в ResultPtr значение (uint8*)FMemory::Realloc(Ptr, Count * ElemSize + PaddingRequired, Alignment)
216   Обновляет ResultPtr операцией += с PaddingRequired
217   Объявляет — FArraySlackTrackingHeader* TrackingHeader = (FArraySlackTrackingHeader*)(ResultPtr - sizeof(FArraySlackTrackingHeader));
220   Если (!Ptr)
224     Вызывает check(PaddingRequired <= 65536)
225     Записывает в TrackingHeader->Next значение nullptr
226     Записывает в TrackingHeader->Prev значение nullptr
227     Записывает в TrackingHeader->AllocOffset значение (uint16)(PaddingRequired - sizeof(FArraySlackTrackingHeader))
228     Записывает в TrackingHeader->Tag значение LlmGetActiveTag()
229     Записывает в TrackingHeader->NumStackFrames значение 0
230     Записывает в TrackingHeader->FirstAllocFrame значение 0
231     Записывает в TrackingHeader->ReallocCount значение 0
232     Записывает в TrackingHeader->ArrayPeak значение 0
233     Записывает в TrackingHeader->ElemSize значение ElemSize
234     Записывает в TrackingHeader->ArrayNum значение INDEX_NONE
238   Записывает в TrackingHeader->ArrayMax значение Count
239   Вызывает TrackingHeader->AddAllocation()
241 Иначе
243   Вызывает FMemory::Free(Ptr)
246 Возвращает ResultPtr
```

<a id="sym-1192400"></a>

## FArraySlackSortItem::EqualsTagStackTrace

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 258 · function

```
bool FArraySlackSortItem::EqualsTagStackTrace(const FArraySlackSortItem & Other,uint32 StackTraceDepth,bool bLlmEnabled) const
```

AST · строки 258–291

```
260 Если (bLlmEnabled)
262   Если (Header->Tag != Other.Header->Tag)
264     Возвращает false
266   Если (CustomName != Other.CustomName)
268     Возвращает false
277 Если (Header->ElemSize != Other.Header->ElemSize)
279   Возвращает false
282 Объявляет — uint32 NumStackFramesThis = FMath::Min((uint32)(Header->NumStackFrames - StackTraceIgnore), StackTraceDepth);
283 Объявляет — uint32 NumStackFramesOther = FMath::Min((uint32)(Other.Header->NumStackFrames - Other.StackTraceIgnore), StackTraceDepth);
285 Если (NumStackFramesThis != NumStackFramesOther)
287   Возвращает false
290 Возвращает FMemory::Memcmp(&Header->StackFrames[StackTraceIgnore], &Other.Header->StackFrames[Other.StackTraceIgnore], NumStackFramesThis * sizeof(Header->StackFrames[0])) == 0
```

<a id="sym-1192401"></a>

## FArraySlackSortItem::Compare

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 293 · function

```
bool FArraySlackSortItem::Compare(const FArraySlackSortItem & Other,uint32 StackTraceDepth,bool bLlmEnabled) const
```

AST · строки 293–353

```
296 Если (StackTraceTotalSlack != Other.StackTraceTotalSlack)
298   Возвращает StackTraceTotalSlack > Other.StackTraceTotalSlack
302 Если (bLlmEnabled)
304   Если (Header->Tag != Other.Header->Tag)
306     Возвращает Header->Tag < Other.Header->Tag
308   Если (CustomName != Other.CustomName)
310     Возвращает CustomName.GetComparisonIndex().CompareFast(Other.CustomName.GetComparisonIndex()) < 0
315 Если (Header->ElemSize != Other.Header->ElemSize)
317   Возвращает Header->ElemSize < Other.Header->ElemSize
321 Объявляет — uint32 NumStackFramesThis = FMath::Min((uint32)(Header->NumStackFrames - StackTraceIgnore), StackTraceDepth);
322 Объявляет — uint32 NumStackFramesOther = FMath::Min((uint32)(Other.Header->NumStackFrames - Other.StackTraceIgnore), StackTraceDepth);
324 Если (NumStackFramesThis != NumStackFramesOther)
326   Возвращает NumStackFramesThis < NumStackFramesOther
328 Объявляет — int32 StackFrameOrdinalCompare = memcmp(&Header->StackFrames[StackTraceIgnore], &Other.Header->StackFrames[Other.StackTraceIgnore], NumStackFramesThis * sizeof(Header->StackFrames[0]));
329 Если (StackFrameOrdinalCompare)
331   Возвращает StackFrameOrdinalCompare < 0
334 Объявляет — int64 SlackBytesA = Header->SlackSizeInBytes();
335 Объявляет — int64 SlackBytesB = Other.Header->SlackSizeInBytes();
336 Объявляет — int64 RunSlackBytesA = SlackBytesA * RunLength;
337 Объявляет — int64 RunSlackBytesB = SlackBytesB * Other.RunLength;
340 Если (RunSlackBytesA != RunSlackBytesB)
342   Возвращает RunSlackBytesA > RunSlackBytesB
346 Если (SlackBytesA != SlackBytesB)
348   Возвращает SlackBytesA > SlackBytesB
352 Возвращает Header->ArrayMax < Other.Header->ArrayMax
```

<a id="sym-1192402"></a>

## LlmTrackArrayDumpTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 356 · function

```
void LlmTrackArrayDumpTag(FArchive * LogFile,FOutputDevice & Output,TAnsiStringBuilder<4096> & Builder,int32 TagIndex,uint32 StackTraceDepth,bool bVerbose,double StartTime)
```

AST · строки 356–691

```
358 Объявляет — FLLMGlobals& Tracker = FLLMGlobals::GetInner();
359 Объявляет — bool bLlmEnabled = Tracker.IsEnabled();
361 Объявляет — FScopeLock Lock(GTrackArrayDetailedLock);
363 Объявляет — TArray<FArraySlackSortItem> ArraySlackSortArray;
364 Объявляет — int32 ReserveAmount = 0;
365 Если (TagIndex == INDEX_NONE)
367   Перебор — for (int32 CountByTag : GArrayCountByTag)
369     Обновляет ReserveAmount операцией += с CountByTag
372 Иначе
374   Записывает в ReserveAmount значение GArrayCountByTag[TagIndex]
376 Вызывает ArraySlackSortArray.Reserve(ReserveAmount)
377 Вызывает ArraySlackSortArray.GetAllocatorInstance().DisableSlackTracking()
379 Цикл — for (FArraySlackTrackingHeader* Current = GTrackArrayDetailedList; Current; Current = Current->Next)
382   Если ((TagIndex == INDEX_NONE || Current->Tag == TagIndex) && (Current->ArrayNum != INDEX_NONE) && (Current->ArrayNum != Current->ArrayMax))
384     Объявляет — FArraySlackSortItem& SortItem = ArraySlackSortArray.AddDefaulted_GetRef();
386     Записывает в SortItem.Header значение Current
387     Если (bLlmEnabled && (Current->Tag == (uint8)ELLMTag::CustomName))
389       Записывает в SortItem.CustomName значение Tracker.Get().FindPtrDisplayName((uint8*)Current - Current->AllocOffset)
391     Иначе
393       Записывает в SortItem.CustomName значение NAME_None
397     Записывает в SortItem.StackTraceTotalSlack значение 0
398     Записывает в SortItem.StackTraceRunLength значение 1
399     Записывает в SortItem.RunLength значение 1
400     Записывает в SortItem.StackTraceIgnore значение 0
410 Вызывает Algo::SortBy(ArraySlackSortArray, [](const FArraySlackSortItem& Item) { return Item.Header->StackFrames[0]; })
412 Цикл — for (int32 ItemIndex = 0; ItemIndex < ArraySlackSortArray.Num(); ItemIndex++)
414   Объявляет — int32 StackTraceIgnore = 0;
415   Если (ItemIndex == 0 || ArraySlackSortArray[ItemIndex].Header->StackFrames[0] != ArraySlackSortArray[ItemIndex - 1].Header->StackFrames[0])
417     Записывает в StackTraceIgnore значение 0
418     Если (ArraySlackSortArray[ItemIndex].Header->NumStackFrames)
420       Объявляет — FProgramCounterSymbolInfo SymbolInfo;
421       Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(ArraySlackSortArray[ItemIndex].Header->StackFrames[0], SymbolInfo)
422       Если (FCStringAnsi::Strstr(SymbolInfo.FunctionName, "::ResizeAllocation("))
424         Записывает в StackTraceIgnore значение 1
429   Записывает в ArraySlackSortArray[ItemIndex].StackTraceIgnore значение StackTraceIgnore
433 Вызывает Algo::Sort(ArraySlackSortArray, [StackTraceDepth, bLlmEnabled](const FArraySlackSortItem& A, const FArraySlackSortItem& B) { return A.Compare(B, StackTraceDepth, bLlmEnabled); })
435 Объявляет — int64 IgnoredGroups = 0;
436 Объявляет — int64 IgnoredSlack = 0;
439 Объявляет — int32 StackTraceRun = 0;
440 Объявляет — int64 StackTraceTotal = 0;
441 Объявляет — uint32 ElementRun = 0;
442 Цикл — for (int32 ItemIndex = 0; ItemIndex < ArraySlackSortArray.Num(); ItemIndex++)
445   Объявляет — int64 ElementSlack = ArraySlackSortArray[ItemIndex].Header->SlackSizeInBytes();
446   Операция — StackTraceRun++
447   Обновляет StackTraceTotal операцией += с ElementSlack
448   Операция — ElementRun++
451   Если ((ItemIndex == ArraySlackSortArray.Num() - 1) || !ArraySlackSortArray[ItemIndex].EqualsTagStackTrace(ArraySlackSortArray[ItemIndex + 1], StackTraceDepth, bLlmEnabled))
453     Цикл — for (int32 RunIndex = ItemIndex - (StackTraceRun - 1); RunIndex <= ItemIndex; RunIndex++)
455       Записывает в ArraySlackSortArray[RunIndex].StackTraceTotalSlack значение StackTraceTotal
456       Записывает в ArraySlackSortArray[RunIndex].StackTraceRunLength значение StackTraceRun
458     Если (StackTraceTotal < GArraySlackThreshold)
460       Операция — IgnoredGroups++
461       Обновляет IgnoredSlack операцией += с StackTraceTotal
463     Записывает в StackTraceTotal значение 0
464     Записывает в StackTraceRun значение 0
468   Если ((ItemIndex == ArraySlackSortArray.Num() - 1) || ArraySlackSortArray[ItemIndex].Compare(ArraySlackSortArray[ItemIndex + 1], StackTraceDepth, bLlmEnabled))
470     Цикл — for (int32 RunIndex = ItemIndex - (ElementRun - 1); RunIndex <= ItemIndex; RunIndex++)
472       Записывает в ArraySlackSortArray[RunIndex].RunLength значение ElementRun
474     Записывает в ElementRun значение 0
480 Вызывает Algo::Sort(ArraySlackSortArray, [StackTraceDepth, bLlmEnabled](const FArraySlackSortItem& A, const FArraySlackSortItem& B) { return A.Compare(B, StackTraceDepth, bLlmEnabled); })
483 Объявляет — const TCHAR* TagColumnSeparator = bLlmEnabled ? TEXT("\t") : TEXT("");
484 Объявляет — const ANSICHAR* TagColumnSeparatorANSI = bLlmEnabled ? "\t" : "";
486 Если (LogFile)
488   Вызывает Builder.Reset()
489   Вызывает Builder.Appendf("Ignored:\t%lld\tGroups,\t%lld\tBytes total\n", IgnoredGroups, IgnoredSlack)
490   Вызывает Builder.Appendf("Under:\t%d\tGroup size threshold\n\n", GArraySlackThreshold)
492   Вызывает Builder.Appendf("NumArrays\tReallocs\tLifetime\tPeakAvg\tPeak\tElemSize\tNum\tMax\t%s\tStackSlack%s%s\tStackTrace\n", bVerbose ? "ItemSlack" : "LargestItem", TagColumnSeparatorANSI, bLlmEnabled ? "Tag" : "")
496   Вызывает LogFile->Serialize(Builder.GetData(), Builder.Len())
498 Иначе
500   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Ignored:\t%lld\tGroups,\t%lld\tBytes total\n"), IgnoredGroups, IgnoredSlack)
501   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Under:\t%d\tGroup size threshold\n\n"), GArraySlackThreshold)
505   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SlackReport\tNumArrays\tReallocs\tLifetime\tPeakAvg\tPeak\tElemSize\tNum\tMax\t%s\tStackSlack%s%s\tStackTrace\n"), bVerbose ? "ItemSlack" : "LargestItem", TagColumnSeparator, bLlmEnabled ? TEXT("Tag") : TEXT(""))
512 Объявляет — uint32 CurrentFrame = (uint32)GFrameCounter;
513 Объявляет — int32 ItemRun = 0;
514 Объявляет — double ItemReallocs = 0.0;
515 Объявляет — double ItemLifetime = 0.0;
516 Объявляет — double ItemPeakSum = 0.0;
517 Объявляет — uint32 ItemPeak = 0;
518 Объявляет — int32 FullStacksPrinted = 0;
520 Цикл — for (int32 ItemIndex = 0; ItemIndex < ArraySlackSortArray.Num(); ItemIndex++)
522   Ветка препроцессора — #if PLATFORM_WINDOWS
524     Объявляет — constexpr int32 ProgressInterval = 25000;
525     Ветка препроцессора — #else
526       Объявляет — constexpr int32 ProgressInterval = 1000;
528   Если ((ItemIndex % ProgressInterval) == 0)
530     Вызывает Output.Logf(TEXT("Array Slack %d / %d allocs...  (%.2lf minutes, batch %lld bytes -> threshold %lld)"), ItemIndex, ArraySlackSortArray.Num(), (FPlatformTime::Seconds() - StartTime) / 60.0, ArraySlackSortArray[ItemIndex].StackTraceTotalSlack, GArraySlackThreshold)
535   Операция — ItemRun++
536   Обновляет ItemReallocs операцией += с ArraySlackSortArray[ItemIndex].Header->ReallocCount
537   Обновляет ItemLifetime операцией += с CurrentFrame - ArraySlackSortArray[ItemIndex].Header->FirstAllocFrame
538   Обновляет ItemPeakSum операцией += с ArraySlackSortArray[ItemIndex].Header->ArrayPeak
539   Записывает в ItemPeak значение FMath::Max(ItemPeak, ArraySlackSortArray[ItemIndex].Header->ArrayPeak)
542   Если ((ItemIndex == ArraySlackSortArray.Num() - 1) || ArraySlackSortArray[ItemIndex].Compare(ArraySlackSortArray[ItemIndex + 1], StackTraceDepth, bLlmEnabled))
546     Объявляет — int32 RunStart = ItemIndex - (ItemRun - 1);
547     Объявляет — bool bUniqueStackTrace = RunStart == 0 || !ArraySlackSortArray[RunStart - 1].EqualsTagStackTrace(ArraySlackSortArray[RunStart], StackTraceDepth, bLlmEnabled);
549     Если ((bVerbose || bUniqueStackTrace) && (ArraySlackSortArray[ItemIndex].StackTraceTotalSlack >= GArraySlackThreshold))
551       Если (LogFile)
553         Вызывает Builder.Reset()
554         Вызывает Builder.Appendf( "%llu\t%.1lf\t%.1lf\t%.1lf\t%u\t%lld\t%lld\t%lld\t%lld\t", bVerbose ? ItemRun : ArraySlackSortArray[ItemIndex].StackTraceRunLength, ItemReallocs / ItemRun, ItemLifetime / ItemRun, ItemPeakSum / ItemRun, ItemPeak, ArraySlackSortArray[ItemIndex].Header->ElemSize, ArraySlackSortArray[ItemIndex].Header->ArrayNum, ArraySlackSortArray[ItemIndex].Header->ArrayMax, ArraySlackSortArray[ItemIndex].Header->SlackSizeInBytes() * ItemRun)
567         Если (bUniqueStackTrace)
569           Вызывает Builder.Appendf("%lld", ArraySlackSortArray[ItemIndex].StackTraceTotalSlack)
573         Если (bLlmEnabled)
575           Вызывает Builder.AppendChar('\t')
576           Если (ArraySlackSortArray[ItemIndex].CustomName != NAME_None)
578             Вызывает Builder.Append(*ArraySlackSortArray[ItemIndex].CustomName.ToString())
580           Иначе
582             Вызывает Builder.Append(Tracker.FindTagDisplayName(ArraySlackSortArray[ItemIndex].Header->Tag).ToString())
586       Иначе
588         Объявляет — TStringBuilder<32> ByStackSlack;
589         Если (bUniqueStackTrace)
591           Вызывает ByStackSlack.Appendf(TEXT("%lld"), ArraySlackSortArray[ItemIndex].StackTraceTotalSlack)
594         Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("SlackReport\t%llu\t%.1lf\t%.1lf\t%.1lf\t%lld\t%lld\t%lld\t%lld\t%lld\t%s%s%s"), bVerbose ? ItemRun : ArraySlackSortArray[ItemIndex].StackTraceRunLength, ItemReallocs / ItemRun, ItemLifetime / ItemRun, ItemPeakSum / ItemRun, ItemPeak, ArraySlackSortArray[ItemIndex].Header->ElemSize, ArraySlackSortArray[ItemIndex].Header->ArrayNum, ArraySlackSortArray[ItemIndex].Header->ArrayMax, ArraySlackSortArray[ItemIndex].Header->SlackSizeInBytes() * ItemRun, ByStackSlack.ToString(), TagColumnSeparator, !bLlmEnabled ? TEXT("") : (ArraySlackSortArray[ItemIndex].CustomName != NAME_None ? *ArraySlackSortArray[ItemIndex].CustomName.ToString() : *Tracker.FindTagDisplayName(ArraySlackSortArray[ItemIndex].Header->Tag).ToString()))
614       Если (bUniqueStackTrace)
616         Объявляет — int32 StackFirst = ArraySlackSortArray[ItemIndex].StackTraceIgnore;
617         Объявляет — int32 StackCount = ArraySlackSortArray[ItemIndex].Header->NumStackFrames - ArraySlackSortArray[ItemIndex].StackTraceIgnore;
618         Если (FullStacksPrinted >= GArraySlackFullStackNum)
620           Записывает в StackCount значение FMath::Min(StackCount, (int32)StackTraceDepth)
622         Иначе
624           Операция — FullStacksPrinted++
627         Цикл — for (int32 StackIndex = StackFirst; StackIndex < StackFirst + StackCount; StackIndex++)
629           Объявляет — FProgramCounterSymbolInfo SymbolInfo;
630           Вызывает FPlatformStackWalk::ProgramCounterToSymbolInfo(ArraySlackSortArray[ItemIndex].Header->StackFrames[StackIndex], SymbolInfo)
632           Если (LogFile)
634             Вызывает Builder.AppendChar('\t')
635             Вызывает Builder.Append(SymbolInfo.FunctionName[0] ? SymbolInfo.FunctionName : "UnknownFunction")
637             Если (SymbolInfo.Filename[0] && SymbolInfo.LineNumber)
640               Вызывает Builder.Append(" [")
641               Вызывает Builder.Append(SymbolInfo.Filename)
642               Вызывает Builder.Appendf(":%i]", SymbolInfo.LineNumber)
644             Иначе
646               Вызывает Builder.Append(" []")
649           Иначе
651             Объявляет — TStringBuilder<512> SymbolName;
652             Вызывает SymbolName.AppendChar(TEXT('\t'))
653             Вызывает SymbolName.Append(SymbolInfo.FunctionName[0] ? SymbolInfo.FunctionName : "UnknownFunction")
655             Если (SymbolInfo.Filename[0] && SymbolInfo.LineNumber)
658               Вызывает SymbolName.Append(TEXT(" ["))
659               Вызывает SymbolName.Append(SymbolInfo.Filename)
660               Вызывает SymbolName.Appendf(TEXT(":%i]"), SymbolInfo.LineNumber)
662             Иначе
664               Вызывает SymbolName.Append(TEXT(" []"))
667             Вызывает FPlatformMisc::LowLevelOutputDebugString(SymbolName.ToString())
672       Если (LogFile)
674         Вызывает Builder.AppendChar('\n')
675         Вызывает LogFile->Serialize(Builder.GetData(), Builder.Len())
677       Иначе
679         Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("\n"))
683     Записывает в ItemRun значение 0
684     Записывает в ItemReallocs значение 0.0
685     Записывает в ItemLifetime значение 0.0
686     Записывает в ItemPeakSum значение 0.0
687     Записывает в ItemPeak значение 0
```

<a id="sym-1192403"></a>

## LlmTrackArrayDumpTag::__anon674257080102

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 410 · function

```
LlmTrackArrayDumpTag::__anon674257080102(const FArraySlackSortItem& Item)
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — []
410 Возвращает Item.Header->StackFrames[0]
```

<a id="sym-1192404"></a>

## LlmTrackArrayDumpTag::__anon674257080202

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 433 · function

```
LlmTrackArrayDumpTag::__anon674257080202(const FArraySlackSortItem& A, const FArraySlackSortItem& B)
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [StackTraceDepth, bLlmEnabled]
433 Возвращает A.Compare(B, StackTraceDepth, bLlmEnabled)
```

<a id="sym-1192405"></a>

## LlmTrackArrayDumpTag::__anon674257080302

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 480 · function

```
LlmTrackArrayDumpTag::__anon674257080302(const FArraySlackSortItem& A, const FArraySlackSortItem& B)
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — [StackTraceDepth, bLlmEnabled]
480 Возвращает A.Compare(B, StackTraceDepth, bLlmEnabled)
```

<a id="sym-1192406"></a>

## ArraySlackTrackInit

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 693 · function

```
void ArraySlackTrackInit()
```

Выполняет присваивание GArraySlackInit из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 693–700

```
699 Записывает в GArraySlackInit значение true
```

<a id="sym-1192407"></a>

## LlmTrackArrayTick

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 702 · function

```
void LlmTrackArrayTick()
```

AST · строки 702–710

```
706 Цикл — for (int32 TagIndex = 0; TagIndex < 256; TagIndex++)
708   Записывает в GArraySlackByTag[TagIndex] значение GArrayMaxByTag[TagIndex] - GArrayUsedByTag[TagIndex]
```

<a id="sym-1192408"></a>

## ArraySlackTrackGenerateReport

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 712 · function

```
void ArraySlackTrackGenerateReport(const TCHAR * Cmd,FOutputDevice & Output)
```

AST · строки 712–907

```
714 Вызывает Output.Logf(TEXT("Generating Array Slack report."))
716 Объявляет — double StartTime = FPlatformTime::Seconds();
719 Вызывает LlmTrackArrayTick()
722 Объявляет — FString LogFilename;
723 Объявляет — uint32 StackTraceDepth = GArraySlackDefaultStackDepth;
724 Объявляет — bool bVerbose = GArraySlackDefaultVerbose;
725 Цикл — for (FString Arg = FParse::Token(Cmd, false); !Arg.IsEmpty(); Arg = FParse::Token(Cmd, false))
727   Если (Arg[0] == TEXT('-'))
729     Объявляет — FStringView StackDepthSwitch(TEXTVIEW("-Stack="));
730     Объявляет — FStringView VerboseSwitch(TEXTVIEW("-Verbose="));
731     Если ((Arg.Len() > StackDepthSwitch.Len()) && !FCString::Strnicmp(&Arg[0], StackDepthSwitch.GetData(), StackDepthSwitch.Len()))
733       Записывает в StackTraceDepth значение (uint32)FCString::Strtoui64(&Arg[StackDepthSwitch.Len()], nullptr, 10)
735     Иначе
735       Если ((Arg.Len() > VerboseSwitch.Len()) && !FCString::Strnicmp(&Arg[0], VerboseSwitch.GetData(), VerboseSwitch.Len()))
737         Записывает в bVerbose значение Arg[VerboseSwitch.Len()] != TEXT('0')
739       Иначе
741         Вызывает Output.Logf(TEXT("Array Slack unsupported switch: \"%s\".  Valid switches:  -Stack=N, -Verbose=[0,1]"), *Arg)
744   Иначе
746     Записывает в LogFilename значение Arg
750 Объявляет — FArchive* LogFile = nullptr;
752 Ветка препроцессора — #if ARRAY_SLACK_LOG_TO_MEMORY
753   Объявляет — TArray<uint8> LogFileMemory;
754   Вызывает LogFileMemory.Reserve(4 * 1024 * 1024)
755   Вызывает LogFileMemory.GetAllocatorInstance().DisableSlackTracking()
757 Объявляет — FString LogFilenameWithPath;
761 Если (!LogFilename.Equals(TEXT("NOFILE")))
763   Объявляет — FString AbsoluteProjectLogDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir());
764   Объявляет — FString SlackReportLogDir = FPaths::Combine(AbsoluteProjectLogDir, TEXT("SlackReport"));
765   Вызывает IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*SlackReportLogDir)
767   Если (LogFilename.IsEmpty())
769     Записывает в LogFilename значение FString::Printf(TEXT("SlackDump_%03u.tsv"), GArraySlackDumpIndex++)
771   Иначе
773     Если (!LogFilename.EndsWith(TEXT(".tsv")))
775       Вызывает LogFilename.Append(TEXT(".tsv"))
778   Записывает в LogFilenameWithPath значение SlackReportLogDir / LogFilename
780   Ветка препроцессора — #if ARRAY_SLACK_LOG_TO_MEMORY
781     Записывает в LogFile значение new FMemoryWriter(LogFileMemory)
782     Ветка препроцессора — #else
783       Объявляет — IFileManager* FileManager = &IFileManager::Get();
784       Записывает в LogFile значение FileManager->CreateFileWriter(*LogFilenameWithPath, 0)
788 Объявляет — const FLLMGlobals& Tracker = FLLMGlobals::GetInner();
789 Объявляет — bool bLlmEnabled = Tracker.IsEnabled();
791 Объявляет — TAnsiStringBuilder<4096> Builder;
793 Объявляет — TArray<uint64> SortedTags;
794 Вызывает SortedTags.SetNumZeroed(256)
795 Вызывает SortedTags.GetAllocatorInstance().DisableSlackTracking()
798 Если (bLlmEnabled)
800   Если (LogFile)
802     Вызывает Builder.Append("Tag\tSlack\tTotalMem\n")
803     Вызывает LogFile->Serialize(Builder.GetData(), Builder.Len())
805   Иначе
807     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("SlackByTag\tTag\tSlack\tTotalMem\n"))
811   Цикл — for (int32 TagIndex = 0; TagIndex < 256; TagIndex++)
813     Записывает в SortedTags[TagIndex] значение (GArraySlackByTag[TagIndex] << 8) | TagIndex
815   Вызывает SortedTags.Sort(TGreater<uint64>())
817   Цикл — for (int32 SortedIndex = 0; SortedIndex < 256; SortedIndex++)
819     Если (SortedTags[SortedIndex] >= 256)
821       Объявляет — uint32 TagIndex = (uint32)SortedTags[SortedIndex] & 0xff;
823       Если (LogFile)
825         Вызывает Builder.Reset()
826         Вызывает Builder.Append(Tracker.FindTagDisplayName(TagIndex).ToString())
827         Вызывает Builder.Appendf("\t%lld\t%lld\n", GArraySlackByTag[TagIndex], GArrayMaxByTag[TagIndex].load(std::memory_order_relaxed))
830         Вызывает LogFile->Serialize(Builder.GetData(), Builder.Len())
832       Иначе
834         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SlackByTag\t%s\t%lld\t%lld\n"), *Tracker.FindTagDisplayName(TagIndex).ToString(), GArraySlackByTag[TagIndex], GArrayMaxByTag[TagIndex].load(std::memory_order_relaxed))
842   Если (LogFile)
844     Объявляет — char NewLines[] = "\n\n";
845     Вызывает LogFile->Serialize(NewLines, 2)
849 Если (LogFile)
852   Объявляет — FArraySlackTrackingHeader Dummy;
853   Вызывает Builder.Reset()
854   Вызывает Builder.Appendf("Ran with:\t-Stack=%u -Verbose=%d", FMath::Min((uint32)UE_ARRAY_COUNT(Dummy.StackFrames), StackTraceDepth), bVerbose ? 1 : 0)
855   Если (FLowLevelMemTracker::Get().IsEnabled())
857     Вызывает Builder.Append(" -llm")
859   Если (!bVerbose)
861     Вызывает Builder.Append("\t\t\tFields besides NumArrays / StackSlack are for the largest slack bucket (unique Num / Max combo), run with -Verbose=1 to see all buckets")
863   Вызывает Builder.Appendf("\nOn frame:\t%u\n\n", (int32)GFrameCounter)
864   Вызывает LogFile->Serialize(Builder.GetData(), Builder.Len())
867 Если (bLlmEnabled && GArraySlackGroupByTag)
870   Цикл — for (int32 SortedIndex = 0; SortedIndex < 256; SortedIndex++)
872     Если (SortedTags[SortedIndex] > 256)
874       Объявляет — int32 TagIndex = (int32)SortedTags[SortedIndex] & 0xff;
875       Если (GArraySlackByTag[TagIndex])
877         Ветка препроцессора — #if ARRAY_SLACK_LOG_TO_MEMORY
879           Вызывает LogFileMemory.GetAllocatorInstance().DisableSlackTracking()
882         Вызывает LlmTrackArrayDumpTag(LogFile, Output, Builder, TagIndex, StackTraceDepth, bVerbose, StartTime)
887 Иначе
890   Вызывает LlmTrackArrayDumpTag(LogFile, Output, Builder, INDEX_NONE, StackTraceDepth, bVerbose, StartTime)
893 Если (LogFile)
895   Операция — delete LogFile
897   Ветка препроцессора — #if ARRAY_SLACK_LOG_TO_MEMORY
899     Объявляет — IFileManager* FileManager = &IFileManager::Get();
900     Записывает в LogFile значение FileManager->CreateFileWriter(*LogFilenameWithPath, 0)
901     Вызывает LogFile->Serialize(LogFileMemory.GetData(), LogFileMemory.Num())
902     Операция — delete LogFile
906 Вызывает Output.Logf(TEXT("Finished generating Array Slack report to %s."), LogFile ? *LogFilename : TEXT("[Debug Output]"))
```

<a id="sym-1192409"></a>

## LlmGetActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 909 · function

```
uint8 LlmGetActiveTag()
```

AST · строки 909–919

```
911 Объявляет — FLLMGlobals& Tracker = FLLMGlobals::GetInner();
912 Если (!Tracker.IsInitialized())
914   Возвращает 0
917 Объявляет — const UE::LLMPrivate::FTagData* TagData = Tracker.GetActiveTagData(ELLMTracker::Default);
918 Возвращает TagData ? (uint8)TagData->GetEnumTag() : 0
```

<a id="sym-1192410"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 928 · prototype

```
UE_TRACE_EVENT_FIELD(uint64,TagId)
```

[Одноимённые определения макроса](macros.md#macro-1992)

<a id="sym-1192411"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 953 · prototype

```
CSV_DEFINE_CATEGORY(LLMPlatform,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1192412"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 954 · prototype

```
CSV_DEFINE_CATEGORY(LLMCodeOrContent,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1192413"></a>

## __anon674257080402

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 979 · function

```
__anon674257080402()
```

Лямбда AST · строки 979–981

```
978 Захват лямбды — []
980 Вызывает FLowLevelMemTracker::Get().PublishDataSingleFrame()
```

<a id="sym-1192414"></a>

## __anon674257080502

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 988 · function

```
__anon674257080502(const TArray<FString>& Args, UWorld* InWorld, FOutputDevice& Ar)
```

Лямбда AST · строки 988–1024

```
987 Захват лямбды — []
989 Объявляет — FString Command = FString::Join(Args, TEXT(" "));
991 Объявляет — FLowLevelMemTracker::EDumpFormat DumpFormat = FLowLevelMemTracker::EDumpFormat::PlainText;
992 Объявляет — bool bCSV = FParse::Param(*Command, TEXT("CSV"));
993 Если (bCSV)
995   Записывает в DumpFormat значение FLowLevelMemTracker::EDumpFormat::CSV
998 Объявляет — UE::LLM::ESizeParams SizeParams = UE::LLM::ESizeParams::Default;
999 Объявляет — bool bSnapshot = FParse::Param(*Command, TEXT("SNAPSHOT"));
1000 Если (bSnapshot)
1002   Вызывает EnumAddFlags(SizeParams, UE::LLM::ESizeParams::RelativeToSnapshot)
1005 Объявляет — ELLMTagSet TagSet = ELLMTagSet::None;
1006 Если (FParse::Param(*Command, TEXT("Assets")))
1008   Записывает в TagSet значение ELLMTagSet::Assets
1010 Иначе
1010   Если (FParse::Param(*Command, TEXT("AssetClasses")))
1012     Записывает в TagSet значение ELLMTagSet::AssetClasses
1014   Иначе
1014     Если (FParse::Param(*Command, TEXT("UObjectClasses")))
1016       Записывает в TagSet значение ELLMTagSet::UObjectClasses
1018     Иначе
1018       Если (FParse::Param(*Command, TEXT("CodeOrContent")))
1020         Записывает в TagSet значение ELLMTagSet::CodeOrContent
1023 Вызывает FLowLevelMemTracker::Get().DumpToLog(DumpFormat, &Ar, SizeParams, TagSet)
```

<a id="sym-1192415"></a>

## FLowLevelMemTracker::TryEnterEnabled

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1027 · function

```
bool FLowLevelMemTracker::TryEnterEnabled(UE::LLMPrivate::FEnableStateScopeLock & ScopeLock)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if !PLATFORM_HAS_MULTITHREADED_PREMAIN
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1027–1030

```
1029 Возвращает IsEnabled()
```

<a id="sym-1192416"></a>

## UE::LLMPrivate::GetEnableStateLock

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1036 · function

```
FRWLock & UE::LLMPrivate::GetEnableStateLock()
```

Границы Ctags · строки 1036–1040

```
1038 Объявляет — static FRWLock Lock;
1039 Возвращает Lock
```

<a id="sym-1192417"></a>

## FLowLevelMemTracker::TryEnterEnabled

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1044 · function

```
bool FLowLevelMemTracker::TryEnterEnabled(UE::LLMPrivate::FEnableStateScopeLock & ScopeLock)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if !PLATFORM_HAS_MULTITHREADED_PREMAIN → #else // !PLATFORM_HAS_MULTITHREADED_PREMAIN
```

AST · строки 1044–1062

```
1046 Объявляет — using namespace UE::LLMPrivate;
1048 Выбор ветви — switch (EnabledState)
1050   Ветка EEnabled::NotYetKnown
1051     Вызывает ScopeLock.Inner.Emplace(UE::LLMPrivate::GetEnableStateLock())
1053     Возвращает IsEnabled()
1054   Ветка EEnabled::Disabled
1055     Возвращает false
1056   Ветка EEnabled::Enabled
1057     Возвращает true
1058   Ветка default
1059     Вызывает checkNoEntry()
1060     Возвращает false
```

<a id="sym-1192418"></a>

## UE::LLM::GetLLMProfilingDir

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1068 · function

```
FString UE::LLM::GetLLMProfilingDir()
```

AST · строки 1068–1071

```
1070 Возвращает FPaths::ProfilingDir() + TEXT("LLM/")
```

<a id="sym-1192419"></a>

## FLowLevelMemTracker::DumpToLog

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1075 · function

```
void FLowLevelMemTracker::DumpToLog(EDumpFormat DumpFormat,FOutputDevice * OutputDevice,UE::LLM::ESizeParams SizeParams,ELLMTagSet TagSet)
```

AST · строки 1075–1082

```
1077 Если (!IsEnabled())
1079   Завершает вызов без значения
1081 Вызывает GetGlobals()->DumpToLogInner(DumpFormat, OutputDevice, SizeParams, TagSet)
```

<a id="sym-1192420"></a>

## UE::LLMPrivate::FLLMGlobals::DumpToLogInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1087 · function

```
void UE::LLMPrivate::FLLMGlobals::DumpToLogInner(EDumpFormat DumpFormat,FOutputDevice * OutputDevice,UE::LLM::ESizeParams SizeParams,ELLMTagSet TagSet)
```

AST · строки 1087–1159

```
1089 Объявляет — const float InvToMb = 1.0 / (1024 * 1024);
1090 Объявляет — FOutputDevice& Ar = *(OutputDevice ? OutputDevice : GLog);
1091 Если (DumpFormat == EDumpFormat::CSV)
1093   Вызывает Ar.Logf(TEXT(",TagName,SizeMB,PeakMB,Tracker,PathName"))
1095 Иначе
1097   Вызывает Ar.Logf(TEXT("%40s %12s %12s  Tracker PathName"), TEXT("TagName"), TEXT("SizeMB"), TEXT("PeakMB"))
1100 Перебор — for (ELLMTracker TrackerType : {ELLMTracker::Default, ELLMTracker::Platform})
1102   Объявляет — const TCHAR* TrackerName = TrackerType == ELLMTracker::Default ? TEXT("Default") : TEXT("Platform");
1104   Операция — struct FTagLine { FString TagName; FString Line; int64 Size; }
1111   Объявляет — UE::LLM::ESizeParams CurrentSizeParams = SizeParams;
1112   Объявляет — UE::LLM::ESizeParams PeakSizeParams = CurrentSizeParams;
1113   Вызывает EnumAddFlags(PeakSizeParams, UE::LLM::ESizeParams::ReportPeak)
1115   Объявляет — TArray<FTagLine> TagLines;
1116   Перебор — for (const UE::LLMPrivate::FTagData* TagData : GetTrackedTags(TrackerType, TagSet))
1118     Если (!TagData->IsReportable())
1120       Переходит к следующей итерации — continue;
1122     Объявляет — int64 CurrentAmount = GetTagAmountForTracker(TrackerType, TagData, SizeParams);
1123     Объявляет — int64 PeakAmount = GetTagAmountForTracker(TrackerType, TagData, PeakSizeParams);
1124     Объявляет — FString TagName = GetTagUniqueName(TagData).ToString();
1125     Объявляет — FString TagLine;
1126     Если (DumpFormat == EDumpFormat::CSV)
1128       Записывает в TagLine значение FString::Printf(TEXT(",%s,%.3f,%.3f,%s,%s"), *TagName, static_cast<float>(CurrentAmount) * InvToMb, static_cast<float>(PeakAmount) * InvToMb, TrackerName, *GetTagDisplayPathName(TagData))
1135     Иначе
1137       Записывает в TagLine значение FString::Printf(TEXT("%40s %12.3f %12.3f %8s %s"), *TagName, static_cast<float>(CurrentAmount) * InvToMb, static_cast<float>(PeakAmount) * InvToMb, TrackerName, *GetTagDisplayPathName(TagData))
1144     Вызывает TagLines.Add(FTagLine{ MoveTemp(TagName), MoveTemp(TagLine), CurrentAmount })
1146   Вызывает TagLines.Sort([](const FTagLine& A, const FTagLine& B) { if (A.Size != B.Size) { return A.Size > B.Size; } return A.TagName < B.TagName; })
1154   Перебор — for (FTagLine& TagLine : TagLines)
1156     Вызывает Ar.Logf(TEXT("%s"), *TagLine.Line)
```

<a id="sym-1192421"></a>

## UE::LLMPrivate::FLLMGlobals::DumpToLogInner::__anon674257080602

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1147 · function

```
UE::LLMPrivate::FLLMGlobals::DumpToLogInner::__anon674257080602(const FTagLine& A, const FTagLine& B)
```

Лямбда AST · строки 1147–1153

```
1146 Захват лямбды — []
1148 Если (A.Size != B.Size)
1150   Возвращает A.Size > B.Size
1152 Возвращает A.TagName < B.TagName
```

<a id="sym-1192422"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1166 · prototype

```
DEFINE_STAT(STAT_EngineSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
LLM Summary stats referenced by ELLMTagNames
```

<a id="sym-1192423"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1167 · prototype

```
DEFINE_STAT(STAT_ProjectSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192424"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1168 · prototype

```
DEFINE_STAT(STAT_NetworkingSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192425"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1169 · prototype

```
DEFINE_STAT(STAT_AudioSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192426"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1170 · prototype

```
DEFINE_STAT(STAT_TrackedTotalSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192427"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1171 · prototype

```
DEFINE_STAT(STAT_MeshesSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192428"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1172 · prototype

```
DEFINE_STAT(STAT_PhysicsSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192429"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1173 · prototype

```
DEFINE_STAT(STAT_PhysXSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192430"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1174 · prototype

```
DEFINE_STAT(STAT_ChaosSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192431"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1175 · prototype

```
DEFINE_STAT(STAT_UObjectSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192432"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1176 · prototype

```
DEFINE_STAT(STAT_AnimationSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192433"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1177 · prototype

```
DEFINE_STAT(STAT_StaticMeshSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192434"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1178 · prototype

```
DEFINE_STAT(STAT_MaterialsSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192435"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1179 · prototype

```
DEFINE_STAT(STAT_ParticlesSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192436"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1180 · prototype

```
DEFINE_STAT(STAT_NiagaraSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192437"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1181 · prototype

```
DEFINE_STAT(STAT_UISummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192438"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1182 · prototype

```
DEFINE_STAT(STAT_NavigationSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192439"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1183 · prototype

```
DEFINE_STAT(STAT_TexturesSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192440"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1184 · prototype

```
DEFINE_STAT(STAT_MediaStreamingSummaryLLM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1192441"></a>

## UE::LLMPrivate::ToString

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1299 · prototype

```
const TCHAR * UE::LLMPrivate::ToString(ETagReferenceSource ReferenceSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1192442"></a>

## UE::LLMPrivate::SetMemoryStatByFName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1300 · prototype

```
void UE::LLMPrivate::SetMemoryStatByFName(FName Name,int64 Amount)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192773)

<a id="sym-1192443"></a>

## UE::LLMPrivate::ValidateUniqueName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1301 · prototype

```
void UE::LLMPrivate::ValidateUniqueName(FStringView UniqueName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192621)

<a id="sym-1192444"></a>

## UE::LLMPrivate::GetInitializedCallbacks

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1304 · function

```
FInitializedCallbacksArray & UE::LLMPrivate::GetInitializedCallbacks()
```

Границы Ctags · строки 1304–1308

```
1306 Объявляет — static FInitializedCallbacksArray Array;
1307 Возвращает Array
```

<a id="sym-1192445"></a>

## UE::LLMPrivate::GetTagCreationCallbacks

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1311 · function

```
FTagCreationCallbacksArray & UE::LLMPrivate::GetTagCreationCallbacks()
```

Границы Ctags · строки 1311–1315

```
1313 Объявляет — static FTagCreationCallbacksArray Array;
1314 Возвращает Array
```

<a id="sym-1192446"></a>

## UE::LLMPrivate::FPrivateCallbacks::AddInitialisedCallback

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1317 · function

```
void UE::LLMPrivate::FPrivateCallbacks::AddInitialisedCallback(FLLMInitialisedCallback Callback,UPTRINT UserData)
```

AST · строки 1317–1323

```
1319 Вызывает FLowLevelMemTracker::Get().BootstrapInitialise()
1321 Объявляет — FInitializedCallbacksArray& Callbacks = UE::LLMPrivate::GetInitializedCallbacks();
1322 Вызывает Callbacks.Add(TPair<FLLMInitialisedCallback, UPTRINT> { Callback, UserData })
```

<a id="sym-1192447"></a>

## UE::LLMPrivate::FPrivateCallbacks::AddTagCreationCallback

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1325 · function

```
void UE::LLMPrivate::FPrivateCallbacks::AddTagCreationCallback(FTagCreationCallback Callback,UPTRINT UserData)
```

AST · строки 1325–1331

```
1327 Вызывает FLowLevelMemTracker::Get().BootstrapInitialise()
1329 Объявляет — FTagCreationCallbacksArray& Callbacks = UE::LLMPrivate::GetTagCreationCallbacks();
1330 Вызывает Callbacks.Add(TPair<FTagCreationCallback, UPTRINT> { Callback, UserData })
```

<a id="sym-1192448"></a>

## UE::LLMPrivate::FPrivateCallbacks::RemoveTagCreationCallback

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1333 · function

```
void UE::LLMPrivate::FPrivateCallbacks::RemoveTagCreationCallback(FTagCreationCallback Callback)
```

AST · строки 1333–1339

```
1335 Вызывает FLowLevelMemTracker::Get().BootstrapInitialise()
1337 Объявляет — FTagCreationCallbacksArray& Callbacks = UE::LLMPrivate::GetTagCreationCallbacks();
1338 Вызывает Callbacks.RemoveAll([Callback](TPair<FTagCreationCallback, UPTRINT>& Pair) { return Pair.Key == Callback; })
```

<a id="sym-1192449"></a>

## UE::LLMPrivate::FPrivateCallbacks::RemoveTagCreationCallback::__anon674257080702

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1338 · function

```
UE::LLMPrivate::FPrivateCallbacks::RemoveTagCreationCallback::__anon674257080702(TPair<FTagCreationCallback, UPTRINT>& Pair)
```

Лямбда AST · строки 1338–1338

```
1338 Захват лямбды — [Callback]
1338 Возвращает Pair.Key == Callback
```

<a id="sym-1192450"></a>

## GetTagName_CustomName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1343 · function

```
FName GetTagName_CustomName()
```

AST · строки 1343–1349

```
1347 Объявляет — static FName TagName_CustomName("CustomName");
1348 Возвращает TagName_CustomName
```

<a id="sym-1192451"></a>

## LLMGetTagUniqueName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1357 · function

```
FName LLMGetTagUniqueName(ELLMTag Tag)
```

AST · строки 1357–1398

```
1359 Операция — #define LLM_TAG_NAME_ARRAY(Enum,Str,Stat,Group,ParentTag) FName(TEXT(#Enum)),
1360 Объявляет — static const FName UniqueNames[] = { LLM_ENUM_GENERIC_TAGS(LLM_TAG_NAME_ARRAY) };
1361 Операция — #undef LLM_TAG_NAME_ARRAY
1363 Объявляет — int32 Index = static_cast<int32>(Tag);
1364 Если (Index < 0)
1366   Возвращает NAME_None
1368 Иначе
1368   Если (Index < UE_ARRAY_COUNT(UniqueNames))
1370     Возвращает UniqueNames[Index]
1372   Иначе
1372     Если (Index < LLM_CUSTOM_TAG_START)
1374       Возвращает NAME_None
1376     Иначе
1376       Если (Index <= LLM_CUSTOM_TAG_END)
1378         Объявляет — static FName CustomNames[LLM_CUSTOM_TAG_COUNT];
1379         Объявляет — static bool bCustomNamesInitialized = false;
1380         Если (!bCustomNamesInitialized)
1382           Объявляет — TStringBuilder<256> UniqueNameBuffer;
1384           Цикл — for (int32 CreateIndex = LLM_CUSTOM_TAG_START; CreateIndex <= LLM_CUSTOM_TAG_END; ++CreateIndex)
1386             Вызывает UniqueNameBuffer.Reset()
1387             Вызывает UniqueNameBuffer.Appendf(TEXT("ELLMTag%d"), CreateIndex)
1388             Записывает в CustomNames[CreateIndex - LLM_CUSTOM_TAG_START] значение FName(UniqueNameBuffer)
1390           Записывает в bCustomNamesInitialized значение true
1392         Возвращает CustomNames[Index - LLM_CUSTOM_TAG_START]
1394       Иначе
1396         Возвращает NAME_None
```

<a id="sym-1192452"></a>

## LLMGetTagName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1400 · function

```
const TCHAR * LLMGetTagName(ELLMTag Tag)
```

AST · строки 1400–1415

```
1402 Операция — #define LLM_TAG_NAME_ARRAY(Enum,Str,Stat,Group,ParentTag) TEXT(Str),
1403 Объявляет — static TCHAR const* Names[] = { LLM_ENUM_GENERIC_TAGS(LLM_TAG_NAME_ARRAY) };
1404 Операция — #undef LLM_TAG_NAME_ARRAY
1406 Объявляет — int32 Index = static_cast<int32>(Tag);
1407 Если (Index >= 0 && Index < UE_ARRAY_COUNT(Names))
1409   Возвращает Names[Index]
1411 Иначе
1413   Возвращает nullptr
```

<a id="sym-1192453"></a>

## LLMGetUntaggedTagName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1417 · function

```
const FName LLMGetUntaggedTagName(ELLMTagSet TagSet)
```

AST · строки 1417–1446

```
1419 Выбор ветви — switch (TagSet)
1421   Ветка ELLMTagSet::None
1423     Возвращает TagName_Untagged
1425   Ветка ELLMTagSet::Assets
1427     Возвращает TagName_UntaggedAsset
1429   Ветка ELLMTagSet::AssetClasses
1431     Возвращает TagName_UntaggedAssetClass
1433   Ветка ELLMTagSet::UObjectClasses
1435     Возвращает TagName_UntaggedUObjectClasses
1437   Ветка ELLMTagSet::CodeOrContent
1439     Возвращает LLMTagDeclaration_CodeOrContent_Code.GetUniqueName()
1441   Ветка default
1443     Возвращает NAME_None
```

<a id="sym-1192454"></a>

## LLMGetTagNameANSI

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1448 · function

```
const ANSICHAR * LLMGetTagNameANSI(ELLMTag Tag)
```

AST · строки 1448–1463

```
1450 Операция — #define LLM_TAG_NAME_ARRAY(Enum,Str,Stat,Group,ParentTag) Str,
1451 Объявляет — static ANSICHAR const* Names[] = { LLM_ENUM_GENERIC_TAGS(LLM_TAG_NAME_ARRAY) };
1452 Операция — #undef LLM_TAG_NAME_ARRAY
1454 Объявляет — int32 Index = static_cast<int32>(Tag);
1455 Если (Index >= 0 && Index < UE_ARRAY_COUNT(Names))
1457   Возвращает Names[Index]
1459 Иначе
1461   Возвращает nullptr
```

<a id="sym-1192455"></a>

## FLowLevelMemTracker::Construct

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1465 · function

```
FLowLevelMemTracker & FLowLevelMemTracker::Construct()
```

Границы Ctags · строки 1465–1470

```
1467 Объявляет — static UE::LLMPrivate::FLLMGlobals Tracker;
1468 Записывает в TrackerInstance значение &Tracker
1469 Возвращает Tracker
```

<a id="sym-1192456"></a>

## FLowLevelMemTracker::IsInitialized

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1477 · function

```
bool FLowLevelMemTracker::IsInitialized() const
```

AST · строки 1477–1481

```
1480 Возвращает GetGlobals()->IsInitializedInner()
```

<a id="sym-1192457"></a>

## FLowLevelMemTracker::IsConfigured

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1483 · function

```
bool FLowLevelMemTracker::IsConfigured() const
```

AST · строки 1483–1487

```
1486 Возвращает GetGlobals()->IsConfiguredInner()
```

<a id="sym-1192458"></a>

## FLowLevelMemTracker::BootstrapInitialise

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1489 · function

```
void FLowLevelMemTracker::BootstrapInitialise()
```

AST · строки 1489–1493

```
1492 Вызывает GetGlobals()->BootstrapInitializeInner()
```

<a id="sym-1192459"></a>

## FLowLevelMemTracker::OnPreFork

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1495 · function

```
void FLowLevelMemTracker::OnPreFork()
```

AST · строки 1495–1502

```
1497 Если (!IsEnabled())
1499   Завершает вызов без значения
1501 Вызывает GetGlobals()->OnPreForkInner()
```

<a id="sym-1192460"></a>

## FLowLevelMemTracker::UpdateStatsPerFrame

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1504 · function

```
void FLowLevelMemTracker::UpdateStatsPerFrame(const TCHAR * LogName)
```

AST · строки 1504–1508

```
1507 Вызывает GetGlobals()->UpdateStatsPerFrameInner(LogName)
```

<a id="sym-1192461"></a>

## FLowLevelMemTracker::Tick

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1510 · function

```
void FLowLevelMemTracker::Tick()
```

AST · строки 1510–1517

```
1512 Если (!IsEnabled())
1514   Завершает вызов без значения
1516 Вызывает GetGlobals()->TickInner()
```

<a id="sym-1192462"></a>

## FLowLevelMemTracker::SetProgramSize

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1519 · function

```
void FLowLevelMemTracker::SetProgramSize(uint64 InProgramSize)
```

AST · строки 1519–1526

```
1521 Если (!IsEnabled())
1523   Завершает вызов без значения
1525 Вызывает GetGlobals()->SetProgramSizeInner(InProgramSize)
```

<a id="sym-1192463"></a>

## FLowLevelMemTracker::ProcessCommandLine

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1528 · function

```
void FLowLevelMemTracker::ProcessCommandLine(const TCHAR * CmdLine)
```

AST · строки 1528–1532

```
1531 Вызывает GetGlobals()->ProcessCommandLineInner(CmdLine)
```

<a id="sym-1192464"></a>

## FLowLevelMemTracker::GetTotalTrackedMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1534 · function

```
uint64 FLowLevelMemTracker::GetTotalTrackedMemory(ELLMTracker Tracker)
```

AST · строки 1534–1541

```
1536 Если (!IsEnabled())
1538   Возвращает 0
1540 Возвращает GetGlobals()->GetTotalTrackedMemoryInner(Tracker)
```

<a id="sym-1192465"></a>

## FLowLevelMemTracker::OnLowLevelAlloc

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1543 · function

```
void FLowLevelMemTracker::OnLowLevelAlloc(ELLMTracker Tracker,const void * Ptr,uint64 Size,ELLMTag DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 1543–1552

```
1546 Объявляет — UE::LLMPrivate::FEnableStateScopeLock EnableScopeLock;
1547 Если (!TryEnterEnabled(EnableScopeLock))
1549   Завершает вызов без значения
1551 Вызывает GetGlobals()->OnLowLevelAllocInner(Tracker, Ptr, Size, DefaultTag, AllocType, bTrackInMemPro)
```

<a id="sym-1192466"></a>

## FLowLevelMemTracker::OnLowLevelAlloc

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1554 · function

```
void FLowLevelMemTracker::OnLowLevelAlloc(ELLMTracker Tracker,const void * Ptr,uint64 Size,FName DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 1554–1563

```
1557 Объявляет — UE::LLMPrivate::FEnableStateScopeLock EnableScopeLock;
1558 Если (!TryEnterEnabled(EnableScopeLock))
1560   Завершает вызов без значения
1562 Вызывает GetGlobals()->OnLowLevelAllocInner(Tracker, Ptr, Size, DefaultTag, AllocType, bTrackInMemPro)
```

<a id="sym-1192467"></a>

## FLowLevelMemTracker::OnLowLevelFree

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1565 · function

```
void FLowLevelMemTracker::OnLowLevelFree(ELLMTracker Tracker,const void * Ptr,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 1565–1574

```
1568 Объявляет — UE::LLMPrivate::FEnableStateScopeLock EnableScopeLock;
1569 Если (!TryEnterEnabled(EnableScopeLock))
1571   Завершает вызов без значения
1573 Вызывает GetGlobals()->OnLowLevelFreeInner(Tracker, Ptr, AllocType, bTrackInMemPro)
```

<a id="sym-1192468"></a>

## FLowLevelMemTracker::OnLowLevelChangeInMemoryUse

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1576 · function

```
void FLowLevelMemTracker::OnLowLevelChangeInMemoryUse(ELLMTracker Tracker,int64 DeltaMemory,ELLMTag DefaultTag,ELLMAllocType AllocType)
```

AST · строки 1576–1585

```
1579 Объявляет — UE::LLMPrivate::FEnableStateScopeLock EnableScopeLock;
1580 Если (!TryEnterEnabled(EnableScopeLock))
1582   Завершает вызов без значения
1584 Вызывает GetGlobals()->OnLowLevelChangeInMemoryUseInner(Tracker, DeltaMemory, DefaultTag, AllocType)
```

<a id="sym-1192469"></a>

## FLowLevelMemTracker::OnLowLevelChangeInMemoryUse

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1587 · function

```
void FLowLevelMemTracker::OnLowLevelChangeInMemoryUse(ELLMTracker Tracker,int64 DeltaMemory,FName DefaultTag,ELLMAllocType AllocType)
```

AST · строки 1587–1596

```
1590 Объявляет — UE::LLMPrivate::FEnableStateScopeLock EnableScopeLock;
1591 Если (!TryEnterEnabled(EnableScopeLock))
1593   Завершает вызов без значения
1595 Вызывает GetGlobals()->OnLowLevelChangeInMemoryUseInner(Tracker, DeltaMemory, DefaultTag, AllocType)
```

<a id="sym-1192470"></a>

## FLowLevelMemTracker::OnLowLevelAllocMoved

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1598 · function

```
void FLowLevelMemTracker::OnLowLevelAllocMoved(ELLMTracker Tracker,const void * Dest,const void * Source,ELLMAllocType AllocType)
```

AST · строки 1598–1607

```
1601 Объявляет — UE::LLMPrivate::FEnableStateScopeLock EnableScopeLock;
1602 Если (!TryEnterEnabled(EnableScopeLock))
1604   Завершает вызов без значения
1606 Вызывает GetGlobals()->OnLowLevelAllocMovedInner(Tracker, Dest, Source, AllocType)
```

<a id="sym-1192471"></a>

## FLowLevelMemTracker::Exec

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1609 · function

```
bool FLowLevelMemTracker::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1609–1621

```
1611 Если (!IsEnabled())
1613   Если (FParse::Command(&Cmd, TEXT("LLMEM")))
1615     Вызывает UE_LOGF(LogHAL, Warning, "Cannot execute LLMEM command! LLM is not enabled.")
1616     Возвращает true
1618   Возвращает false
1620 Возвращает GetGlobals()->ExecInner(Cmd, Ar)
```

<a id="sym-1192472"></a>

## FLowLevelMemTracker::IsTagSetActive

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1623 · function

```
bool FLowLevelMemTracker::IsTagSetActive(ELLMTagSet Set)
```

AST · строки 1623–1632

```
1625 Если (!IsEnabled())
1627   Возвращает false
1629 Объявляет — UE::LLMPrivate::FLLMGlobals* Globals = GetGlobals();
1630 Вызывает Globals->BootstrapInitialise()
1631 Возвращает Globals->IsTagSetActiveInner(Set)
```

<a id="sym-1192473"></a>

## FLowLevelMemTracker::ShouldReduceThreads

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1634 · function

```
bool FLowLevelMemTracker::ShouldReduceThreads()
```

AST · строки 1634–1645

```
1636 Ветка препроцессора — #if LLM_ENABLED_REDUCE_THREADS
1637   Если (!IsEnabled())
1639     Возвращает false
1641   Возвращает GetGlobals()->ShouldReduceThreadsInner()
1642   Ветка препроцессора — #else
1643     Возвращает false
```

<a id="sym-1192474"></a>

## FLowLevelMemTracker::RegisterPlatformTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1647 · function

```
void FLowLevelMemTracker::RegisterPlatformTag(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag)
```

AST · строки 1647–1652

```
1651 Вызывает GetGlobals()->RegisterPlatformTagInner(Tag, Name, StatName, SummaryStatName, ParentTag)
```

<a id="sym-1192475"></a>

## FLowLevelMemTracker::RegisterProjectTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1654 · function

```
void FLowLevelMemTracker::RegisterProjectTag(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag)
```

AST · строки 1654–1659

```
1658 Вызывает GetGlobals()->RegisterProjectTagInner(Tag, Name, StatName, SummaryStatName, ParentTag)
```

<a id="sym-1192476"></a>

## GlobalRegisterTagDeclaration

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1661 · function

```
void GlobalRegisterTagDeclaration(FLLMTagDeclaration & TagDeclaration)
```

AST · строки 1661–1668

```
1663 Если (!FLowLevelMemTracker::IsEnabled())
1665   Завершает вызов без значения
1667 Вызывает UE::LLMPrivate::FLLMGlobals::GetInner().RegisterTagDeclaration(TagDeclaration)
```

<a id="sym-1192477"></a>

## FLowLevelMemTracker::FinishInitialise

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1670 · function

```
void FLowLevelMemTracker::FinishInitialise()
```

AST · строки 1670–1674

```
1673 Вызывает GetGlobals()->FinishInitializeInner()
```

<a id="sym-1192478"></a>

## FLowLevelMemTracker::GetTrackedTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1676 · function

```
TArray<const UE::LLMPrivate::FTagData * > FLowLevelMemTracker::GetTrackedTags(ELLMTagSet TagSet)
```

AST · строки 1676–1683

```
1678 Если (!IsEnabled())
1680   Возвращает TArray<const UE::LLMPrivate::FTagData*>()
1682 Возвращает GetGlobals()->GetTrackedTagsInner(TagSet)
```

<a id="sym-1192479"></a>

## FLowLevelMemTracker::GetTrackedTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1685 · function

```
TArray<const UE::LLMPrivate::FTagData * > FLowLevelMemTracker::GetTrackedTags(ELLMTracker Tracker,ELLMTagSet TagSet)
```

AST · строки 1685–1692

```
1687 Если (!IsEnabled())
1689   Возвращает TArray<const UE::LLMPrivate::FTagData*>()
1691 Возвращает GetGlobals()->GetTrackedTagsInner(Tracker, TagSet)
```

<a id="sym-1192480"></a>

## FLowLevelMemTracker::GetTrackedTagsNamesWithAmount

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1694 · function

```
void FLowLevelMemTracker::GetTrackedTagsNamesWithAmount(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet)
```

AST · строки 1694–1701

```
1696 Если (!IsEnabled())
1698   Завершает вызов без значения
1700 Вызывает GetGlobals()->GetTrackedTagsNamesWithAmountInner(TagsNamesWithAmount, Tracker, TagSet)
```

<a id="sym-1192481"></a>

## FLowLevelMemTracker::GetTrackedTagsNamesWithAmountFiltered

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1703 · function

```
void FLowLevelMemTracker::GetTrackedTagsNamesWithAmountFiltered(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters)
```

AST · строки 1703–1710

```
1705 Если (!IsEnabled())
1707   Завершает вызов без значения
1709 Вызывает GetGlobals()->GetTrackedTagsNamesWithAmountFilteredInner(TagsNamesWithAmount, Tracker, TagSet, Filters)
```

<a id="sym-1192482"></a>

## FLowLevelMemTracker::FindTagByName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1712 · function

```
bool FLowLevelMemTracker::FindTagByName(const TCHAR * Name,uint64 & OutTag,ELLMTagSet InTagSet) const
```

AST · строки 1712–1721

```
1714 Объявляет — using namespace UE::LLMPrivate;
1716 Если (!IsEnabled())
1718   Возвращает false
1720 Возвращает GetGlobals()->FindTagByNameInner(Name, OutTag, InTagSet)
```

<a id="sym-1192483"></a>

## FLowLevelMemTracker::FindTagDisplayName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1723 · function

```
FName FLowLevelMemTracker::FindTagDisplayName(uint64 Tag) const
```

AST · строки 1723–1730

```
1725 Если (!IsEnabled())
1727   Возвращает NAME_None
1729 Возвращает GetGlobals()->FindTagDisplayNameInner(Tag)
```

<a id="sym-1192484"></a>

## FLowLevelMemTracker::FindPtrDisplayName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1732 · function

```
FName FLowLevelMemTracker::FindPtrDisplayName(void * Ptr) const
```

AST · строки 1732–1739

```
1734 Если (!IsEnabled())
1736   Возвращает NAME_None
1738 Возвращает GetGlobals()->FindPtrDisplayNameInner(Ptr)
```

<a id="sym-1192485"></a>

## FLowLevelMemTracker::GetTagDisplayName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1741 · function

```
FName FLowLevelMemTracker::GetTagDisplayName(const UE::LLMPrivate::FTagData * TagData) const
```

AST · строки 1741–1744

```
1743 Возвращает GetGlobals()->GetTagDisplayNameInner(TagData)
```

<a id="sym-1192486"></a>

## FLowLevelMemTracker::GetTagDisplayPathName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1746 · function

```
FString FLowLevelMemTracker::GetTagDisplayPathName(const UE::LLMPrivate::FTagData * TagData) const
```

AST · строки 1746–1750

```
1749 Возвращает GetGlobals()->GetTagDisplayPathNameInner(TagData)
```

<a id="sym-1192487"></a>

## FLowLevelMemTracker::GetTagDisplayPathName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1752 · function

```
void FLowLevelMemTracker::GetTagDisplayPathName(const UE::LLMPrivate::FTagData * TagData,FStringBuilderBase & OutPathName,int32 MaxLen) const
```

AST · строки 1752–1757

```
1756 Возвращает GetGlobals()->GetTagDisplayPathNameInner(TagData, OutPathName, MaxLen)
```

<a id="sym-1192488"></a>

## FLowLevelMemTracker::GetTagUniqueName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1759 · function

```
FName FLowLevelMemTracker::GetTagUniqueName(const UE::LLMPrivate::FTagData * TagData) const
```

AST · строки 1759–1763

```
1762 Возвращает GetGlobals()->GetTagUniqueNameInner(TagData)
```

<a id="sym-1192489"></a>

## FLowLevelMemTracker::GetTagParent

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1765 · function

```
const UE::LLMPrivate::FTagData * FLowLevelMemTracker::GetTagParent(const UE::LLMPrivate::FTagData * TagData) const
```

AST · строки 1765–1769

```
1768 Возвращает GetGlobals()->GetTagParentInner(TagData)
```

<a id="sym-1192490"></a>

## FLowLevelMemTracker::GetTagIsEnumTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1771 · function

```
bool FLowLevelMemTracker::GetTagIsEnumTag(const UE::LLMPrivate::FTagData * TagData) const
```

AST · строки 1771–1775

```
1774 Возвращает GetGlobals()->GetTagIsEnumTagInner(TagData)
```

<a id="sym-1192491"></a>

## FLowLevelMemTracker::GetTagClosestEnumTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1777 · function

```
ELLMTag FLowLevelMemTracker::GetTagClosestEnumTag(const UE::LLMPrivate::FTagData * TagData) const
```

AST · строки 1777–1781

```
1780 Возвращает GetGlobals()->GetTagClosestEnumTagInner(TagData)
```

<a id="sym-1192492"></a>

## FLowLevelMemTracker::GetTagAmountForTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1783 · function

```
int64 FLowLevelMemTracker::GetTagAmountForTracker(ELLMTracker Tracker,const UE::LLMPrivate::FTagData * TagData,UE::LLM::ESizeParams SizeParams)
```

AST · строки 1783–1791

```
1786 Если (!IsEnabled())
1788   Возвращает 0
1790 Возвращает GetGlobals()->GetTagAmountForTrackerInner(Tracker, TagData, SizeParams)
```

<a id="sym-1192493"></a>

## FLowLevelMemTracker::GetTagAmountForTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1793 · function

```
int64 FLowLevelMemTracker::GetTagAmountForTracker(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,UE::LLM::ESizeParams SizeParams)
```

AST · строки 1793–1801

```
1796 Если (!IsEnabled())
1798   Возвращает 0
1800 Возвращает GetGlobals()->GetTagAmountForTrackerInner(Tracker, Tag, TagSet, SizeParams)
```

<a id="sym-1192494"></a>

## FLowLevelMemTracker::GetTagAmountForTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1803 · function

```
int64 FLowLevelMemTracker::GetTagAmountForTracker(ELLMTracker Tracker,ELLMTag Tag,UE::LLM::ESizeParams SizeParams)
```

AST · строки 1803–1810

```
1805 Если (!IsEnabled())
1807   Возвращает 0
1809 Возвращает GetGlobals()->GetTagAmountForTrackerInner(Tracker, Tag, SizeParams)
```

<a id="sym-1192495"></a>

## FLowLevelMemTracker::SetTagAmountForTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1812 · function

```
void FLowLevelMemTracker::SetTagAmountForTracker(ELLMTracker Tracker,ELLMTag Tag,int64 Amount,bool bAddToTotal)
```

AST · строки 1812–1819

```
1814 Если (!IsEnabled())
1816   Завершает вызов без значения
1818 Вызывает GetGlobals()->SetTagAmountForTrackerInner(Tracker, Tag, Amount, bAddToTotal)
```

<a id="sym-1192496"></a>

## FLowLevelMemTracker::SetTagAmountForTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1821 · function

```
void FLowLevelMemTracker::SetTagAmountForTracker(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,int64 Amount,bool bAddToTotal)
```

AST · строки 1821–1828

```
1823 Если (!IsEnabled())
1825   Завершает вызов без значения
1827 Вызывает GetGlobals()->SetTagAmountForTrackerInner(Tracker, Tag, TagSet, Amount, bAddToTotal)
```

<a id="sym-1192497"></a>

## FLowLevelMemTracker::GetActiveTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1830 · function

```
const UE::LLMPrivate::FTagData * FLowLevelMemTracker::GetActiveTagData(ELLMTracker Tracker,ELLMTagSet TagSet)
```

AST · строки 1830–1837

```
1832 Если (!IsEnabled())
1834   Возвращает nullptr
1836 Возвращает GetGlobals()->GetActiveTagDataInner(Tracker, TagSet)
```

<a id="sym-1192498"></a>

## FLowLevelMemTracker::DumpTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1839 · function

```
uint64 FLowLevelMemTracker::DumpTag(ELLMTracker Tracker,const char * FileName,int LineNumber)
```

AST · строки 1839–1846

```
1841 Если (!IsEnabled())
1843   Возвращает static_cast<int64>(ELLMTag::Untagged)
1845 Возвращает GetGlobals()->DumpTagInner(Tracker, FileName, LineNumber)
```

<a id="sym-1192499"></a>

## FLowLevelMemTracker::PublishDataSingleFrame

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1848 · function

```
void FLowLevelMemTracker::PublishDataSingleFrame()
```

AST · строки 1848–1852

```
1851 Вызывает GetGlobals()->PublishDataSingleFrameInner()
```

<a id="sym-1192500"></a>

## UE::LLMPrivate::FLLMGlobals::FLLMGlobals

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1857 · function

```
UE::LLMPrivate::FLLMGlobals::FLLMGlobals()
```

AST · строки 1857–1899

```
1858 Инициализирует — : TagDatas(nullptr) , TagDataNameMap(nullptr) , TagDataEnumMap(nullptr) , TraceTagFilter(nullptr) , ProgramSize(0) , MemoryUsageCurrentOverhead(0) , MemoryUsagePlatformTotalUntracked(0) , bFirstTimeUpdating(true) , bCanEnable(true) , bCsvWriterEnabled(false) , bTraceWriterEnabled(false) , bInitializedTracking(false) , bIsBootstrapping(false) , bFullyInitialized(false) , bConfigurationComplete(false) , bTagAdded(false) , bAutoPublish(true) , bPublishSingleFrame(false) , bCapturedSizeSnapshot(false)
1879 Объявляет — LLMAllocFunction PlatformLLMAlloc = NULL;
1880 Объявляет — LLMFreeFunction PlatformLLMFree = NULL;
1881 Объявляет — int32 Alignment = 0;
1882 Если (!FPlatformMemory::GetLLMAllocFunctions(PlatformLLMAlloc, PlatformLLMFree, Alignment))
1884   Записывает в EnabledState значение EEnabled::Disabled
1885   Записывает в bCanEnable значение false
1886   Записывает в bConfigurationComplete значение true
1887   Завершает вызов без значения
1889 Вызывает LLMCheck(FMath::IsPowerOfTwo(Alignment))
1891 Вызывает Allocator.Initialize(PlatformLLMAlloc, PlatformLLMFree, Alignment)
1892 Записывает в FLLMAllocator::Get() значение &Allocator
1895 Цикл — for (int32 Index = 0; Index < static_cast<int32>(ELLMTagSet::Max); Index++)
1897   Записывает в ActiveSets[Index] значение Index == static_cast<int32>(ELLMTagSet::None)
```

<a id="sym-1192501"></a>

## UE::LLMPrivate::FLLMGlobals::~FLLMGlobals

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1901 · function

```
UE::LLMPrivate::FLLMGlobals::~FLLMGlobals()
```

AST · строки 1901–1906

```
1903 Записывает в EnabledState значение EEnabled::Disabled
1904 Вызывает Clear()
1905 Записывает в FLLMAllocator::Get() значение nullptr
```

<a id="sym-1192502"></a>

## UE::LLMPrivate::FLLMGlobals::BootstrapInitializeInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1908 · function

```
void UE::LLMPrivate::FLLMGlobals::BootstrapInitializeInner()
```

AST · строки 1908–1951

```
1910 Если (bInitializedTracking)
1912   Завершает вызов без значения
1914 Объявляет — UE::TUniqueLock BootstrapLock(BootstrapMutex);
1915 Если (bInitializedTracking)
1917   Завершает вызов без значения
1920 Если (bBeganInitializedTracking != false)
1922   Вызывает UE_LOGF(LogInit, Fatal, "FLowLevelMemTracker::BootstrapInitialize is not reentrant")
1924 Записывает в bBeganInitializedTracking значение true
1926 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); ++TrackerIndex)
1928   Объявляет — FLLMTracker* Tracker = Allocator.New<FLLMTracker>(*this);
1930   Записывает в Trackers[TrackerIndex] значение Tracker
1932   Вызывает Tracker->Initialize(static_cast<ELLMTracker>(TrackerIndex), &Allocator)
1935 Вызывает BootstrapTagDatas()
1936 Вызывает BootstrapAllocationGroups()
1937 Операция — static_assert((uint8)ELLMTracker::Max == 2, "You added a tracker, without updating FLowLevelMemTracker::BootstrapInitialize (and probably need to update macros)");
1939 Вызывает GetTracker(ELLMTracker::Platform)->SetTotalTags(FindOrAddTagData(ELLMTag::PlatformUntaggedTotal), FindOrAddTagData(ELLMTag::PlatformTrackedTotal))
1941 Вызывает GetTracker(ELLMTracker::Default)->SetTotalTags(FindOrAddTagData(ELLMTag::UntaggedTotal), FindOrAddTagData(ELLMTag::TrackedTotal))
1946 Вызывает InitializeProgramSize()
1948 Вызывает FPlatformMisc::MemoryBarrier()
1950 Записывает в bInitializedTracking значение true
```

<a id="sym-1192503"></a>

## UE::LLMPrivate::FLLMGlobals::Clear

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1953 · function

```
void UE::LLMPrivate::FLLMGlobals::Clear()
```

AST · строки 1953–1979

```
1955 Если (!bInitializedTracking)
1957   Завершает вызов без значения
1960 Вызывает LLMCheck(!IsEnabled())
1961 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
1963   Вызывает GetTracker((ELLMTracker)TrackerIndex)->Clear()
1964   Вызывает Allocator.Delete(Trackers[TrackerIndex])
1965   Записывает в Trackers[TrackerIndex] значение nullptr
1968 Если (TraceTagFilter)
1970   Вызывает Allocator.Delete(TraceTagFilter)
1971   Записывает в TraceTagFilter значение nullptr
1974 Вызывает ClearAllocationGroups()
1975 Вызывает ClearTagDatas()
1976 Вызывает Allocator.Clear()
1977 Записывает в bFullyInitialized значение false
1978 Записывает в bInitializedTracking значение false
```

<a id="sym-1192504"></a>

## UE::LLMPrivate::FLLMGlobals::OnPreForkInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1981 · function

```
void UE::LLMPrivate::FLLMGlobals::OnPreForkInner()
```

AST · строки 1981–1988

```
1983 Объявляет — FLLMTracker& DefaultTracker = *GetTracker(ELLMTracker::Default);
1984 Объявляет — FLLMTracker& PlatformTracker = *GetTracker(ELLMTracker::Platform);
1986 Вызывает DefaultTracker.OnPreFork()
1987 Вызывает PlatformTracker.OnPreFork()
```

<a id="sym-1192505"></a>

## UE::LLMPrivate::FLLMGlobals::UpdateStatsPerFrameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 1990 · function

```
void UE::LLMPrivate::FLLMGlobals::UpdateStatsPerFrameInner(const TCHAR * LogName)
```

AST · строки 1990–2035

```
1992 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(LLM)
1993 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
1995   Вызывает LlmTrackArrayTick()
1998 Если (!IsEnabled())
2000   Если (bFirstTimeUpdating)
2004     Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
2005     Если (bFirstTimeUpdating)
2009       Записывает в bFirstTimeUpdating значение false
2011       Вызывает PublishDataPerFrame(LogName)
2014   Завершает вызов без значения
2019 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
2020 Вызывает BootstrapInitialise()
2022 Если (bFirstTimeUpdating)
2025   Вызывает UE_LOGF(LogInit, Log, "First time updating LLM stats...")
2026   Записывает в bFirstTimeUpdating значение false
2028 Вызывает TickInnerNoLock()
2030 Если (bAutoPublish || bPublishSingleFrame)
2032   Вызывает PublishDataPerFrame(LogName)
2033   Записывает в bPublishSingleFrame значение false
```

<a id="sym-1192506"></a>

## UE::LLMPrivate::FLLMGlobals::TickInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2037 · function

```
void UE::LLMPrivate::FLLMGlobals::TickInner()
```

AST · строки 2037–2043

```
2041 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
2042 Вызывает TickInnerNoLock()
```

<a id="sym-1192507"></a>

## UE::LLMPrivate::FLLMGlobals::TickInnerNoLock

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2045 · function

```
void UE::LLMPrivate::FLLMGlobals::TickInnerNoLock()
```

AST · строки 2045–2132

```
2047 Если (bFullyInitialized)
2054   Вызывает FPlatformMemory::UpdateCustomLLMTags()
2056   Вызывает FCoreDelegates::OnLowLevelMemTrackerTick.Broadcast()
2058   Вызывает UpdateTags()
2061   Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2063     Вызывает GetTracker((ELLMTracker)TrackerIndex)->Update()
2066 Объявляет — FLLMTracker& DefaultTracker = *Trackers[static_cast<int32>(ELLMTracker::Default)];
2067 Объявляет — FLLMTracker& PlatformTracker = *Trackers[static_cast<int32>(ELLMTracker::Platform)];
2069 Объявляет — const int64 TrackedTotal = DefaultTracker.GetTrackedTotal();
2073 Объявляет — FPlatformMemoryStats PlatformStats = FPlatformMemory::GetStats();
2074 Ветка препроцессора — #if PLATFORM_DESKTOP
2076   Объявляет — const int64 PlatformProcessMemory = static_cast<int64>(PlatformStats.UsedVirtual);
2077   Ветка препроцессора — #elif PLATFORM_ANDROID
2080     Объявляет — const int64 PlatformProcessMemory = FMath::Max((int64)PlatformStats.UsedPhysical, TrackedTotal);
2082     Вызывает PlatformTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::PlatformMMIO), (int64)PlatformStats.RssFile, false)
2083     Ветка препроцессора — #else
2084       Объявляет — const int64 PlatformProcessMemory = static_cast<int64>(PlatformStats.UsedPhysical);
2088 Записывает в MemoryUsageCurrentOverhead значение Allocator.GetTotal()
2089 Вызывает PlatformTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::PlatformOverhead), MemoryUsageCurrentOverhead, true)
2092 Объявляет — const int64 FMallocAmount = DefaultTracker.GetAllocTypeAmount(ELLMAllocType::FMalloc);
2093 Объявляет — const int64 FMallocPlatformAmount = PlatformTracker.GetTagAmount(FindOrAddTagData(ELLMTag::FMalloc));
2094 Объявляет — const int64 CachedFreeMemory = UE::Private::GMalloc ? UE::Private::GMalloc->GetTotalFreeCachedMemorySize() : 0;
2095 Объявляет — int64 FMallocUnused = FMallocPlatformAmount - FMallocAmount - CachedFreeMemory;
2096 Если (FMallocPlatformAmount == 0)
2100   Записывает в FMallocUnused значение 0
2102 Вызывает DefaultTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::FMallocUnused), FMallocUnused, true)
2105 Объявляет — int64 PlatformRHIAmount = PlatformTracker.GetAllocTypeAmount(ELLMAllocType::RHI);
2106 Объявляет — int64 DefaultRHIAmount = DefaultTracker.GetAllocTypeAmount(ELLMAllocType::RHI);
2107 Объявляет — int64 UnusedRHIAmount = PlatformRHIAmount - DefaultRHIAmount;
2108 Вызывает DefaultTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::RHIUnused), UnusedRHIAmount, true)
2111 Объявляет — const int64 PlatformTrackedTotal = PlatformTracker.GetTrackedTotal();
2112 Записывает в MemoryUsagePlatformTotalUntracked значение FMath::Max<int64>(0, PlatformProcessMemory - PlatformTrackedTotal)
2114 Вызывает PlatformTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::PlatformTotal), PlatformProcessMemory, false)
2115 Вызывает PlatformTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::PlatformUntracked), MemoryUsagePlatformTotalUntracked, false)
2116 Вызывает PlatformTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::PlatformOSAvailable), PlatformStats.AvailablePhysical, false)
2120 Объявляет — const int64 DefaultProcessMemory = PlatformProcessMemory - MemoryUsageCurrentOverhead;
2121 Объявляет — const int64 ImmediatelyFreeableCachedMemory = UE::Private::GMalloc ? UE::Private::GMalloc->GetImmediatelyFreeableCachedMemorySize() : 0;
2124 Объявляет — const int64 DefaultUntracked = FMath::Max<int64>(0, DefaultProcessMemory - TrackedTotal - CachedFreeMemory + ImmediatelyFreeableCachedMemory);
2125 Вызывает DefaultTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::Total), DefaultProcessMemory, false)
2126 Вызывает DefaultTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::Untracked), DefaultUntracked, false)
2128 Ветка препроцессора — #if PLATFORM_WINDOWS
2129   Вызывает DefaultTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::WorkingSetSize), PlatformStats.UsedPhysical, false)
2130   Вызывает DefaultTracker.SetTagAmountInUpdate(FindOrAddTagData(ELLMTag::PagefileUsed), PlatformStats.UsedVirtual, false)
```

<a id="sym-1192508"></a>

## UE::LLMPrivate::FLLMGlobals::UpdateTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2134 · function

```
void UE::LLMPrivate::FLLMGlobals::UpdateTags()
```

AST · строки 2134–2178

```
2136 Если (!bTagAdded)
2138   Завершает вызов без значения
2141 Записывает в bTagAdded значение false
2142 Объявляет — bool bNeedsResort = false;
2144 Объявляет — UE::TSharedLock Lock(TagDataMutex);
2147 Цикл — for (int32 TagIndex = 0; TagIndex < TagDatas->Num(); ++TagIndex)
2149   Объявляет — FTagData* TagData = (*TagDatas)[TagIndex];
2150   Вызывает FinishConstruct(TagData, ETagReferenceSource::FunctionAPI)
2151   Объявляет — const FTagData* Parent = TagData->GetParent();
2152   Если (Parent && Parent->GetIndex() > TagData->GetIndex())
2154     Записывает в bNeedsResort значение true
2158 Если (bNeedsResort)
2161   Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2163     Вызывает GetTracker(static_cast<ELLMTracker>(TrackerIndex))->LockAllThreadsSharedData(true)
2166   Объявляет — FTagDataArray* OldTagDatas;
2167   Объявляет — UE::TUniqueLock Lock(TagDataMutex);
2168   Вызывает SortTags(OldTagDatas)
2170   Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2172     Вызывает GetTracker(static_cast<ELLMTracker>(TrackerIndex))->OnTagsResorted(*OldTagDatas)
2173     Вызывает GetTracker(static_cast<ELLMTracker>(TrackerIndex))->LockAllThreadsSharedData(false)
2176   Вызывает Allocator.Delete(OldTagDatas)
```

<a id="sym-1192509"></a>

## UE::LLMPrivate::FLLMGlobals::SortTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2180 · function

```
void UE::LLMPrivate::FLLMGlobals::SortTags(FTagDataArray * & OutOldTagDatas)
```

AST · строки 2180–2209

```
2183 Записывает в OutOldTagDatas значение TagDatas
2184 Записывает в TagDatas значение Allocator.New<FTagDataArray>()
2185 Объявляет — FTagDataArray& LocalTagDatas = *TagDatas;
2186 Вызывает LocalTagDatas.Reserve(OutOldTagDatas->Num())
2187 Перебор — for (FTagData* TagData : *OutOldTagDatas)
2189   Вызывает LocalTagDatas.Add(TagData)
2192 Объявляет — auto GetEdges = [&LocalTagDatas](int32 Vertex, int* Edges, int& NumEdges) { NumEdges = 0; const FTagData* Parent = LocalTagDatas[Vertex]->GetParent(); if (Parent) { Edges[NumEdges++] = Parent->GetIndex(); } };
2202 Вызывает LLMAlgo::TopologicalSortLeafToRoot(LocalTagDatas, GetEdges)
2205 Цикл — for (int32 n = 0; n < LocalTagDatas.Num(); ++n)
2207   Вызывает LocalTagDatas[n]->SetIndex(n)
```

<a id="sym-1192510"></a>

## UE::LLMPrivate::FLLMGlobals::SortTags::__anon674257080802

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2193 · function

```
UE::LLMPrivate::FLLMGlobals::SortTags::__anon674257080802(int32 Vertex, int* Edges, int& NumEdges)
```

Лямбда AST · строки 2193–2200

```
2192 Захват лямбды — [&LocalTagDatas]
2194 Записывает в NumEdges значение 0
2195 Объявляет — const FTagData* Parent = LocalTagDatas[Vertex]->GetParent();
2196 Если (Parent)
2198   Записывает в Edges[NumEdges++] значение Parent->GetIndex()
```

<a id="sym-1192511"></a>

## UE::LLMPrivate::FLLMGlobals::PublishDataPerFrame

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2211 · function

```
void UE::LLMPrivate::FLLMGlobals::PublishDataPerFrame(const TCHAR * LogName)
```

AST · строки 2211–2275

```
2214 Вызывает SET_MEMORY_STAT(STAT_LLMOverheadTotal, MemoryUsageCurrentOverhead)
2215 Если (IsEnabled())
2217   Объявляет — FLLMTracker& DefaultTracker = *GetTracker(ELLMTracker::Default);
2218   Объявляет — FLLMTracker& PlatformTracker = *GetTracker(ELLMTracker::Platform);
2220   Объявляет — bool bTrackPeaks = CVarLLMTrackPeaks.GetValueOnAnyThread() != 0;
2222   Объявляет — UE::LLM::ESizeParams SizeParams(UE::LLM::ESizeParams::Default);
2223   Если (bTrackPeaks)
2225     Вызывает EnumAddFlags(SizeParams, UE::LLM::ESizeParams::ReportPeak)
2228   Если (bCapturedSizeSnapshot)
2230     Вызывает EnumAddFlags(SizeParams, UE::LLM::ESizeParams::RelativeToSnapshot)
2233   Ветка препроцессора — #if !LLM_ENABLED_TRACK_PEAK_MEMORY
2234     Если (bTrackPeaks)
2236       Объявляет — static bool bWarningGiven = false;
2237       Если (!bWarningGiven)
2239         Вызывает UE_LOGF(LogHAL, Warning, "Attempted to enable LLM.TrackPeaks, but LLM_ENABLED_TRACK_PEAK_MEMORY is not defined to 1. You will need to enable the define")
2241         Записывает в bWarningGiven значение true
2246   Вызывает DefaultTracker.PublishStats(SizeParams)
2247   Вызывает PlatformTracker.PublishStats(SizeParams)
2249   Если (bCsvWriterEnabled)
2251     Вызывает DefaultTracker.PublishCsv(SizeParams)
2252     Вызывает PlatformTracker.PublishCsv(SizeParams)
2255   Если (bTraceWriterEnabled)
2257     Вызывает DefaultTracker.PublishTrace(SizeParams)
2258     Вызывает PlatformTracker.PublishTrace(SizeParams)
2261   Ветка препроцессора — #if LLM_CSV_PROFILER_WRITER_ENABLED
2262     Если (FCsvProfiler::Get()->IsCapturing())
2264       Вызывает DefaultTracker.PublishCsvProfiler(SizeParams)
2265       Вызывает PlatformTracker.PublishCsvProfiler(SizeParams)
2270 Если (LogName != nullptr)
2272   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("---> Untracked memory at %s = %.2f mb\n"), LogName, (double)MemoryUsagePlatformTotalUntracked / (1024.0 * 1024.0))
```

<a id="sym-1192512"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeProgramSize

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2277 · function

```
void UE::LLMPrivate::FLLMGlobals::InitializeProgramSize()
```

AST · строки 2277–2291

```
2281 Ветка препроцессора — #if !PLATFORM_ANDROID && !PLATFORM_IOS
2282   Если (!ProgramSize)
2284     Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
2285     Записывает в ProgramSize значение Stats.TotalPhysical - Stats.AvailablePhysical
2287     Вызывает GetTracker(ELLMTracker::Platform)->TrackMemory(ELLMTag::ProgramSizePlatform, ProgramSize, ELLMAllocType::System)
2288     Вызывает GetTracker(ELLMTracker::Default)->TrackMemory(ELLMTag::ProgramSize, ProgramSize, ELLMAllocType::System)
```

<a id="sym-1192513"></a>

## UE::LLMPrivate::FLLMGlobals::SetProgramSizeInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2293 · function

```
void UE::LLMPrivate::FLLMGlobals::SetProgramSizeInner(uint64 InProgramSize)
```

AST · строки 2293–2307

```
2295 Если (!IsEnabled())
2297   Завершает вызов без значения
2299 Вызывает BootstrapInitialise()
2301 Объявляет — int64 ProgramSizeDiff = static_cast<int64>(InProgramSize) - ProgramSize;
2303 Записывает в ProgramSize значение static_cast<int64>(InProgramSize)
2305 Вызывает GetTracker(ELLMTracker::Platform)->TrackMemory(ELLMTag::ProgramSizePlatform, ProgramSizeDiff, ELLMAllocType::System)
2306 Вызывает GetTracker(ELLMTracker::Default)->TrackMemory(ELLMTag::ProgramSize, ProgramSizeDiff, ELLMAllocType::System)
```

<a id="sym-1192514"></a>

## UE::LLMPrivate::FLLMGlobals::ProcessCommandLineInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2309 · function

```
void UE::LLMPrivate::FLLMGlobals::ProcessCommandLineInner(const TCHAR * CmdLine)
```

AST с фрагментами · строки 2309–2500

```
2311 Вызывает CSV_METADATA(TEXT("LLM"), TEXT("0"))
2313 Ветка препроцессора — #if LLM_AUTO_ENABLE
2315   Объявляет — bool bShouldDisable = false;
2316   Ветка препроцессора — #elif LLM_COMMANDLINE_ENABLES_FUNCTIONALITY
2318     Объявляет — bool bShouldDisable = FParse::Param(CmdLine, TEXT("LLM")) == false;
2319     Ветка препроцессора — #else
2321       Объявляет — bool bShouldDisable = FParse::Param(CmdLine, TEXT("NOLLM")) == true;
2324 Объявляет — bool bLocalCsvWriterEnabled = FParse::Param(CmdLine, TEXT("LLMCSV"));
2325 Объявляет — bool bLocalTraceWriterEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(MemTagChannel);
2327 Если (bLocalCsvWriterEnabled || bLocalTraceWriterEnabled)
2329   Если (bLocalTraceWriterEnabled)
2331     Вызывает UE_LOGF(LogInit, Log, "LLM enabled due to UE_TRACE MemTagChannel being enabled")
2333   Записывает в bShouldDisable значение false
2336 Записывает в bAutoPublish значение FParse::Param(CmdLine, TEXT("LLMDISABLEAUTOPUBLISH")) == false
2338 Если (!bCanEnable)
2340   Вызывает LLMCheck(EnabledState == EEnabled::Disabled)
2341   Если (!bShouldDisable)
2343     Вызывает UE_LOGF(LogInit, Log, "LLM - Ignoring request to enable LLM; it is not available on the current platform")
2346   Завершает вызов без значения
2349 Операция — ON_SCOPE_EXIT { bConfigurationComplete = true; }
2354 Если (bShouldDisable)
2358   Если (IsEnabled())
2360     Вызывает Tick()
2364   Ветка препроцессора — #if PLATFORM_HAS_MULTITHREADED_PREMAIN
2370     Объявляет — FWriteScopeLock EnableStateLock(GetEnableStateLock());
2373   Записывает в EnabledState значение EEnabled::Disabled
2375   Записывает в bCsvWriterEnabled значение false
2376   Записывает в bTraceWriterEnabled значение false
2377   Записывает в bCanEnable значение false
2378   Вызывает Clear()
2379   Завершает вызов без значения
2381 Вызывает CSV_METADATA(TEXT("LLM"), TEXT("1"))
2384 Объявляет — FString SetList;
2385 Объявляет — bool LocalActiveSets[static_cast<uint8>(ELLMTagSet::Max)] = { false };
2386 Записывает в LocalActiveSets[static_cast<uint8>(ELLMTagSet::None)] значение true
2388 Операция — static_assert(static_cast<uint8>(ELLMTagSet::Max) == 5, "You added a tagset without updating FLowLevelMemTracker::ProcessCommandLine");
2389 Если (FParse::Value(CmdLine, TEXT("LLMTAGSETS="), SetList, false /* bShouldStopOnSeparator */))
2391   Ветка препроцессора — #if LLM_ALLOW_NAMES_TAGS
2392     Объявляет — TArray<FString> Sets;
2393     Вызывает SetList.ParseIntoArray(Sets, TEXT(","), true)
2394     Перебор — for (FString& Set : Sets)
2396       Если (Set == TEXT("Assets"))
2398         Записывает в LocalActiveSets[static_cast<int32>(ELLMTagSet::Assets)] значение true
2400       Иначе
2400         Если (Set == TEXT("AssetClasses"))
2402           Записывает в LocalActiveSets[static_cast<int32>(ELLMTagSet::AssetClasses)] значение true
2404         Иначе
2404           Если (Set == TEXT("UObjectClasses"))
2406             Записывает в LocalActiveSets[static_cast<int32>(ELLMTagSet::UObjectClasses)] значение true
2408           Иначе
2408             Если (Set == TEXT("CodeOrContent"))
2410               Записывает в LocalActiveSets[static_cast<int32>(ELLMTagSet::CodeOrContent)] значение true
2413     Ветка препроцессора — #else
2417       Вызывает UE_LOGF(LogInit, Warning, "Attempted to use LLMTAGSETS, but LLM_ALLOW_NAMES_TAGS is not defined to 1. You will need to enable the define")
2423 Объявляет — const FTagData* DefaultTags[static_cast<uint8>(ELLMTagSet::Max)] = { nullptr };
2424 Цикл — for (uint8 TagSetIndex = 0; TagSetIndex < static_cast<uint8>(ELLMTagSet::Max); ++TagSetIndex)
2426   Если (!LocalActiveSets[TagSetIndex])
2428     Переходит к следующей итерации — continue;
2430   Записывает в DefaultTags[TagSetIndex] значение FindOrAddDefaultTagData(static_cast<ELLMTagSet>(TagSetIndex))
2434 Ветка препроцессора — #if PLATFORM_HAS_MULTITHREADED_PREMAIN
2441   Объявляет — FWriteScopeLock EnableStateLock(GetEnableStateLock());
2443 Записывает в EnabledState значение EEnabled::Enabled
2444 Вызывает FMemory::Memcpy(ActiveSets, LocalActiveSets, sizeof(ActiveSets))
2445 Вызывает OnActiveSetsInitialized(DefaultTags)
2448 Записывает в bCsvWriterEnabled значение bLocalCsvWriterEnabled
2449 Записывает в bTraceWriterEnabled значение bLocalTraceWriterEnabled
2450 Вызывает FinishInitialise()
2452 Если (FParse::Value(CmdLine, TEXT("LLMTraceTagFilter="), SetList, false /* bShouldStopOnSeparator */))
2454   Вызывает LLMCheck(TraceTagFilter == nullptr)
2455   Объявляет — TArray<FString> TagNames;
2456   Вызывает SetList.ParseIntoArray(TagNames, TEXT(","), true)
2457   Если (!TagNames.IsEmpty())
2459     Если (!TraceTagFilter)
2461       Записывает в TraceTagFilter значение Allocator.New<FTagFilter>()
2463     Перебор — for (FString& TagName : TagNames)
2465       Вызывает TraceTagFilter->Add(FName(TagName))
2470     Объявляет — UE::TSharedLock Lock(TagDataMutex);
2471     Перебор — for (FTagData* TagData : (*TagDatas))
2473       Если (!TraceTagFilter->Contains(TagData->GetName()))
2475         Вызывает TagData->SetIsTraceReportable(false)
2482 Объявляет — int TrackPeaks = 0;
2483 Если (FParse::Value(CmdLine, TEXT("LLMTrackPeaks="), TrackPeaks))
2485   Вызывает CVarLLMTrackPeaks->Set(TrackPeaks)
2488 Вызывает UE_LOGF(LogInit, Log, "LLM enabled CsvWriter: %ls TraceWriter: %ls", bCsvWriterEnabled ? TEXT("on") : TEXT("off"), bTraceWriterEnabled ? TEXT("on") : TEXT("off"))
2492 Если (!FParse::Param(CmdLine, TEXT("DetectHitchesWithLLM")))
2495   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]{ // Calling Get() will instantiate FGameThreadHitchHeartBeat if it is not already. FGameThreadHitchHeartBeat::Get().Stop(); })
```

<a id="sym-1192515"></a>

## UE::LLMPrivate::FLLMGlobals::ProcessCommandLineInner::__anon674257080902

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2495 · function

```
UE::LLMPrivate::FLLMGlobals::ProcessCommandLineInner::__anon674257080902
```

Лямбда AST · строки 2495–2498

```
2495 Захват лямбды — []
2497 Вызывает FGameThreadHitchHeartBeat::Get().Stop()
```

<a id="sym-1192516"></a>

## UE::LLMPrivate::FLLMGlobals::OnActiveSetsInitialized

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2502 · function

```
void UE::LLMPrivate::FLLMGlobals::OnActiveSetsInitialized(const FTagData * DefaultTags[static_cast<uint8> (ELLMTagSet::Max)])
```

AST · строки 2502–2574

```
2510 Объявляет — UE::TUniqueLock ScopeLockAllocationGroups(AllocationGroupsMutex);
2511 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2513   Вызывает GetTracker(static_cast<ELLMTracker>(TrackerIndex))->LockAllThreadsSharedData(true)
2516 Объявляет — int32 NumActiveSets = 0;
2517 Перебор — for (bool IsActive : ActiveSets)
2519   Если (IsActive)
2521     Операция — ++NumActiveSets
2524 Вызывает LLMCheck(NumActiveSets > 0)
2526 Если (NumActiveSets != FActiveTags::GetGlobalNum())
2531   Вызывает ActiveTagsToAllocationGroup->Empty()
2533   Объявляет — TArray<TArray<FAllocationGroupTrackingData, FDefaultLLMAllocator>, FDefaultLLMAllocator> ThreadStateAllocationGroupTrackingDatas[static_cast<int32>(ELLMTracker::Max)];
2535   Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2537     Объявляет — FLLMTracker* Tracker = GetTracker(static_cast<ELLMTracker>(TrackerIndex));
2538     Вызывает Tracker->UpdateThreads()
2539     Вызывает Tracker->BeginActiveSetsChange(ThreadStateAllocationGroupTrackingDatas[TrackerIndex])
2542   Вызывает FActiveTags::SetGlobalNum(NumActiveSets)
2543   Объявляет — FActiveTags NewDefaults;
2544   Объявляет — int32 IndexInActiveTags = 0;
2545   Цикл — for (uint8 TagSetIndex = 0; TagSetIndex < static_cast<uint8>(ELLMTagSet::Max); ++TagSetIndex)
2547     Если (ActiveSets[TagSetIndex])
2549       Записывает в NewDefaults[IndexInActiveTags] значение DefaultTags[TagSetIndex]
2550       Операция — ++IndexInActiveTags
2554   Перебор — for (FAllocationGroup* AllocationGroup : (*AllocationGroups))
2556     Если (AllocationGroup->IsInitialized())
2558       Вызывает AllocationGroup->ConvertToPostCommandlineBootstrap(NewDefaults)
2559       Вызывает ActiveTagsToAllocationGroup->Add(AllocationGroup->GetActiveTags(), AllocationGroup)
2563   Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2565     Вызывает GetTracker(static_cast<ELLMTracker>(TrackerIndex))->EndActiveSetsChange(NewDefaults, ThreadStateAllocationGroupTrackingDatas[TrackerIndex])
2570 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2572   Вызывает GetTracker(static_cast<ELLMTracker>(TrackerIndex))->LockAllThreadsSharedData(false)
```

<a id="sym-1192517"></a>

## UE::LLMPrivate::FLLMGlobals::GetTotalTrackedMemoryInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2576 · function

```
uint64 UE::LLMPrivate::FLLMGlobals::GetTotalTrackedMemoryInner(ELLMTracker Tracker)
```

AST · строки 2576–2581

```
2578 Вызывает BootstrapInitialise()
2580 Возвращает static_cast<uint64>(GetTracker(Tracker)->GetTrackedTotal())
```

<a id="sym-1192518"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2583 · function

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner(ELLMTracker Tracker,const void * Ptr,uint64 Size,ELLMTag DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 2583–2589

```
2586 Вызывает BootstrapInitialise()
2588 Вызывает GetTracker(Tracker)->TrackAllocation(Ptr, static_cast<int64>(Size), DefaultTag, AllocType, bTrackInMemPro)
```

<a id="sym-1192519"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2591 · function

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner(ELLMTracker Tracker,const void * Ptr,uint64 Size,FName DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 2591–2597

```
2594 Вызывает BootstrapInitialise()
2596 Вызывает GetTracker(Tracker)->TrackAllocation(Ptr, static_cast<int64>(Size), DefaultTag, AllocType, bTrackInMemPro)
```

<a id="sym-1192520"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelFreeInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2599 · function

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelFreeInner(ELLMTracker Tracker,const void * Ptr,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 2599–2608

```
2602 Вызывает BootstrapInitialise()
2604 Если (Ptr != nullptr)
2606   Вызывает GetTracker(Tracker)->TrackFree(Ptr, AllocType, bTrackInMemPro)
```

<a id="sym-1192521"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2610 · function

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner(ELLMTracker Tracker,int64 DeltaMemory,ELLMTag DefaultTag,ELLMAllocType AllocType)
```

AST · строки 2610–2615

```
2613 Вызывает BootstrapInitialise()
2614 Вызывает GetTracker(Tracker)->TrackMemoryOfActiveTag(DeltaMemory, DefaultTag, AllocType)
```

<a id="sym-1192522"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2617 · function

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner(ELLMTracker Tracker,int64 DeltaMemory,FName DefaultTag,ELLMAllocType AllocType)
```

AST · строки 2617–2622

```
2620 Вызывает BootstrapInitialise()
2621 Вызывает GetTracker(Tracker)->TrackMemoryOfActiveTag(DeltaMemory, DefaultTag, AllocType)
```

<a id="sym-1192523"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocMovedInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2624 · function

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocMovedInner(ELLMTracker Tracker,const void * Dest,const void * Source,ELLMAllocType AllocType)
```

AST · строки 2624–2631

```
2627 Вызывает BootstrapInitialise()
2630 Вызывает GetTracker(Tracker)->OnAllocMoved(Dest, Source, AllocType)
```

<a id="sym-1192524"></a>

## UE::LLMPrivate::FLLMGlobals::GetTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2633 · function

```
FLLMTracker * UE::LLMPrivate::FLLMGlobals::GetTracker(ELLMTracker Tracker)
```

AST · строки 2633–2636

```
2635 Возвращает Trackers[static_cast<int32>(Tracker)]
```

<a id="sym-1192525"></a>

## UE::LLMPrivate::FLLMGlobals::GetTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2638 · function

```
const FLLMTracker * UE::LLMPrivate::FLLMGlobals::GetTracker(ELLMTracker Tracker) const
```

AST · строки 2638–2641

```
2640 Возвращает Trackers[static_cast<int32>(Tracker)]
```

<a id="sym-1192526"></a>

## UE::LLMPrivate::FLLMGlobals::ExecInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2643 · function

```
bool UE::LLMPrivate::FLLMGlobals::ExecInner(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2643–2728

```
2645 Если (FParse::Command(&Cmd, TEXT("LLMEM")))
2647   Вызывает BootstrapInitialise()
2648   Если (FParse::Command(&Cmd, TEXT("SPAMALLOC")))
2650     Объявляет — int32 NumAllocs = 128;
2651     Объявляет — int64 MaxSize = FCString::Atoi(Cmd);
2652     Если (MaxSize == 0)
2654       Записывает в MaxSize значение 128 * 1024
2657     Вызывает UpdateStatsPerFrame(TEXT("Before spam"))
2658     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("----> Spamming %d allocations, from %d..%d bytes\n"), NumAllocs, MaxSize/2, MaxSize)
2661     Объявляет — TArray<void*> Spam;
2662     Вызывает Spam.Reserve(NumAllocs)
2663     Объявляет — SIZE_T TotalSize = 0;
2664     Цикл — for (int32 Index = 0; Index < NumAllocs; Index++)
2666       Объявляет — SIZE_T Size = (FPlatformMath::Rand() % MaxSize / 2) + MaxSize / 2;
2667       Обновляет TotalSize операцией += с Size
2668       Вызывает Spam.Add(FMemory::Malloc(Size))
2670     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("----> Allocated %d total bytes\n"), TotalSize)
2672     Вызывает UpdateStatsPerFrame(TEXT("After spam"))
2674     Цикл — for (int32 Index = 0; Index < Spam.Num(); Index++)
2676       Вызывает FMemory::Free(Spam[Index])
2679     Вызывает UpdateStatsPerFrame(TEXT("After cleanup"))
2681   Иначе
2681     Если (FParse::Command(&Cmd, TEXT("DUMPPRIVATESHARED")))
2683       Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2685         Если (GetTracker((ELLMTracker)TrackerIndex)->DumpForkedAllocationInfo() == false)
2687           Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Failed to dumping forked allocation info (check platform supports it?)\n"))
2688           Возвращает true
2692     Иначе
2692       Если (FParse::Command(&Cmd, TEXT("REMEMBER")))
2694         Вызывает CSV_EVENT_GLOBAL(TEXT("LLM_REMEMBER"))
2696         Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
2698         Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2700           Вызывает GetTracker((ELLMTracker)TrackerIndex)->CaptureTagSnapshot()
2702         Записывает в bCapturedSizeSnapshot значение true
2704       Иначе
2704         Если (FParse::Command(&Cmd, TEXT("FORGET")))
2706           Вызывает CSV_EVENT_GLOBAL(TEXT("LLM_FORGET"))
2708           Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
2710           Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
2712             Вызывает GetTracker((ELLMTracker)TrackerIndex)->ClearTagSnapshot()
2714           Записывает в bCapturedSizeSnapshot значение false
2716         Иначе
2716           Если (FParse::Command(&Cmd, TEXT("DUMPTAGS")))
2718             Если (GetTracker(ELLMTracker::Default)->DumpTags() == false)
2720               Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Failed to dump tags info\n"))
2721               Возвращает true
2724   Возвращает true
2727 Возвращает false
```

<a id="sym-1192527"></a>

## UE::LLMPrivate::FLLMGlobals::IsTagSetActiveInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2730 · function

```
bool UE::LLMPrivate::FLLMGlobals::IsTagSetActiveInner(ELLMTagSet Set)
```

Возвращает результат IsTagSetScopeActiveInner с аргументами Set. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2730–2733

```
2732 Возвращает IsTagSetScopeActiveInner(Set)
```

<a id="sym-1192528"></a>

## UE::LLMPrivate::FLLMGlobals::IsTagSetScopeActiveInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2735 · function

```
bool UE::LLMPrivate::FLLMGlobals::IsTagSetScopeActiveInner(ELLMTagSet Set)
```

AST · строки 2735–2747

```
2738 Если (Set == ELLMTagSet::AssetClasses || Set == ELLMTagSet::CodeOrContent)
2740   Возвращает ActiveSets[static_cast<int32>(ELLMTagSet::AssetClasses)] || ActiveSets[static_cast<int32>(ELLMTagSet::CodeOrContent)]
2743 Иначе
2745   Возвращает ActiveSets[static_cast<int32>(Set)]
```

<a id="sym-1192529"></a>

## UE::LLMPrivate::FLLMGlobals::IsTagSetRecordingActiveInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2749 · function

```
bool UE::LLMPrivate::FLLMGlobals::IsTagSetRecordingActiveInner(ELLMTagSet Set)
```

AST · строки 2749–2752

```
2751 Возвращает ActiveSets[static_cast<int32>(Set)]
```

<a id="sym-1192530"></a>

## UE::LLMPrivate::FLLMGlobals::ShouldReduceThreadsInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2754 · function

```
bool UE::LLMPrivate::FLLMGlobals::ShouldReduceThreadsInner()
```

AST · строки 2754–2765

```
2756 Ветка препроцессора — #if LLM_ENABLED_REDUCE_THREADS
2757   Вызывает BootstrapInitialise()
2758   Вызывает LLMCheckf(bConfigurationComplete, TEXT("ShouldReduceThreads has been called too early, before we processed the configuration settings required for it."))
2761   Возвращает IsTagRecordingActiveInner(ELLMTagSet::Assets) || IsTagRecordingActiveInner(ELLMTagSet::AssetClasses)
2762   Ветка препроцессора — #else
2763     Возвращает false
```

<a id="sym-1192531"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterCustomTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2767 · function

```
void UE::LLMPrivate::FLLMGlobals::RegisterCustomTag(int32 Tag,ELLMTagSet TagSet,const TCHAR * InDisplayName,FName StatName,FName SummaryStatName,int32 ParentTag)
```

AST · строки 2767–2780

```
2770 Вызывает LLMCheckf(Tag >= LLM_CUSTOM_TAG_START && Tag <= LLM_CUSTOM_TAG_END, TEXT("Tag %d out of range"), Tag)
2771 Вызывает LLMCheckf(InDisplayName != nullptr, TEXT("Tag %d has no name"), Tag)
2772 Вызывает LLMCheckf(ParentTag == -1 || ParentTag < LLM_TAG_COUNT, TEXT("Parent tag %d out of range"), ParentTag)
2774 Объявляет — FName DisplayName = InDisplayName ? InDisplayName : InvalidLLMTagName;
2775 Объявляет — ELLMTag EnumTag = static_cast<ELLMTag>(Tag);
2776 Объявляет — FName ParentName = ParentTag >= 0 ? LLMGetTagUniqueName(static_cast<ELLMTag>(ParentTag)) : NAME_None;
2778 Вызывает RegisterTagData(LLMGetTagUniqueName(EnumTag), DisplayName, ParentName, StatName, SummaryStatName, true, EnumTag, false, ETagReferenceSource::CustomEnumTag, TagSet)
```

<a id="sym-1192532"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterPlatformTagInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2782 · function

```
void UE::LLMPrivate::FLLMGlobals::RegisterPlatformTagInner(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag)
```

AST · строки 2782–2797

```
2785 Вызывает MemoryTrace_AnnounceCustomTag(Tag, ParentTag, Name)
2788 Если (!IsEnabled())
2790   Завершает вызов без значения
2792 Вызывает BootstrapInitialise()
2794 Вызывает LLMCheck(Tag >= static_cast<int32>(ELLMTag::PlatformTagStart) && Tag <= static_cast<int32>(ELLMTag::PlatformTagEnd))
2796 Вызывает RegisterCustomTag(Tag, ELLMTagSet::None, Name, StatName, SummaryStatName, ParentTag)
```

<a id="sym-1192533"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterProjectTagInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2799 · function

```
void UE::LLMPrivate::FLLMGlobals::RegisterProjectTagInner(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag)
```

AST · строки 2799–2813

```
2802 Вызывает MemoryTrace_AnnounceCustomTag(Tag, ParentTag, Name)
2805 Если (!IsEnabled())
2807   Завершает вызов без значения
2809 Вызывает BootstrapInitialise()
2811 Вызывает LLMCheck(Tag >= static_cast<int32>(ELLMTag::ProjectTagStart) && Tag <= static_cast<int32>(ELLMTag::ProjectTagEnd))
2812 Вызывает RegisterCustomTag(Tag, ELLMTagSet::None, Name, StatName, SummaryStatName, ParentTag)
```

<a id="sym-1192534"></a>

## UE::LLMPrivate::FLLMGlobals::BootstrapTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2815 · function

```
void UE::LLMPrivate::FLLMGlobals::BootstrapTagDatas()
```

AST · строки 2815–2849

```
2820 Объявляет — UE::TUniqueLock Lock(TagDataMutex);
2821 Записывает в bIsBootstrapping значение true
2823 Записывает в TagDatas значение Allocator.New<FTagDataArray>()
2824 Записывает в TagDataNameMap значение Allocator.New<FTagDataNameMap>()
2825 Записывает в TagDataEnumMap значение reinterpret_cast<FTagData**>(Allocator.Alloc(sizeof(FTagData*) * LLM_TAG_COUNT))
2826 Вызывает FMemory::Memset(TagDataEnumMap, 0, sizeof(FTagData*) * LLM_TAG_COUNT)
2828 Операция — #define REGISTER_ELLMTAG(Enum,Str,Stat,Group,ParentTag) \ { \ ELLMTag EnumTag = ELLMTag::Enum; \ int32 Index = static_cast<int32>(EnumTag); \ LLMCheck(0 <= Index && Index < LLM_TAG_COUNT); \ FTagData* TagData = Allocator.New<FTagData>(EnumTag); \ TagData->SetIndex(TagDatas->Num()); \ TagDatas->Add(TagData); \ LLMCheck(TagDataEnumMap[Index] == nullptr); \ TagDataEnumMap[Index] = TagData; \ }
2839 Вызывает LLM_ENUM_GENERIC_TAGS(REGISTER_ELLMTAG)
2840 Операция — #undef REGISTER_ELLMTAG
2842 Ветка препроцессора — #if LLM_ALLOW_NAMES_TAGS
2846   Вызывает TagDataEnumMap[static_cast<int32>(ELLMTag::CustomName)]->SetIsReportable(false)
```

<a id="sym-1192535"></a>

## UE::LLMPrivate::FLLMGlobals::BootstrapAllocationGroups

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2851 · function

```
void UE::LLMPrivate::FLLMGlobals::BootstrapAllocationGroups()
```

AST · строки 2851–2857

```
2853 Записывает в AllocationGroups значение Allocator.New<FAllocationGroupArray>()
2854 Записывает в AllocationGroupsFreeList значение Allocator.New<FAllocationGroupArray>()
2855 Записывает в AllocationGroupsUnreferencedSet значение Allocator.New<FAllocationGroupSet>()
2856 Записывает в ActiveTagsToAllocationGroup значение Allocator.New<FMapActiveTagsToAllocationGroup>()
```

<a id="sym-1192536"></a>

## UE::LLMPrivate::FLLMGlobals::FinishInitializeInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2859 · function

```
void UE::LLMPrivate::FLLMGlobals::FinishInitializeInner()
```

AST · строки 2859–2883

```
2861 Если (bFullyInitialized)
2863   Завершает вызов без значения
2865 Вызывает BootstrapInitialise()
2867 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
2868   Записывает в GTrackArrayDetailedLock значение new FCriticalSection()
2870 Записывает в bFullyInitialized значение true
2874 Операция — (void)LLMGetTagUniqueName(ELLMTag::Untagged)
2875 Вызывает InitializeTagDatas()
2877 Объявляет — FInitializedCallbacksArray& Callbacks = GetInitializedCallbacks();
2878 Перебор — for (const TPair<FLLMInitialisedCallback, UPTRINT>& Callback : Callbacks)
2880   Вызывает Callback.Key(Callback.Value)
2882 Вызывает Callbacks.Empty()
```

<a id="sym-1192537"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_SetLLMTagNames

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2885 · function

```
void UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_SetLLMTagNames()
```

AST · строки 2885–2907

```
2887 Объявляет — TStringBuilder<256> NameBuffer;
2890 Операция — #define SET_ELLMTAG_NAMES(Enum,Str,Stat,Group,ParentTag) \ { \ ELLMTag EnumTag = ELLMTag::Enum; \ int32 Index = static_cast<int32>(EnumTag); \ FTagData* TagData = TagDataEnumMap[Index]; \ FName TagName = LLMGetTagUniqueName(EnumTag); \ TagName.ToString(NameBuffer); \ ValidateUniqueName(NameBuffer); \ TagData->SetName(LLMGetTagUniqueName(EnumTag)); \ TagData->SetDisplayName(Str); \ TagData->SetStatName(Stat); \ TagData->SetSummaryStatName(Group); \ TagData->SetParentName(static_cast<int32>(ParentTag) == -1 ? \ NAME_None : LLMGetTagUniqueName(static_cast<ELLMTag>(ParentTag))); \ }
2905 Вызывает LLM_ENUM_GENERIC_TAGS(SET_ELLMTAG_NAMES)
2906 Операция — #undef SET_ELLMTAG_NAMES
```

<a id="sym-1192538"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_FinishRegister

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2909 · function

```
void UE::LLMPrivate::FLLMGlobals::InitializeTagDatas_FinishRegister()
```

AST · строки 2909–2932

```
2913 Объявляет — UE::TUniqueLock Lock(TagDataMutex);
2915 Операция — #define FINISH_REGISTER(Enum,Str,Stat,Group,ParentTag) \ { \ ELLMTag EnumTag = ELLMTag::Enum; \ int32 Index = static_cast<int32>(EnumTag); \ FTagData* TagData = TagDataEnumMap[Index]; \ FTagData*& ExistingTagData = TagDataNameMap->FindOrAdd(FTagDataNameKey(TagData->GetName(), TagData->GetTagSet()), nullptr); \ if (ExistingTagData != nullptr) \ { \ ReportDuplicateTagName(ExistingTagData, ETagReferenceSource::EnumTag); \ } \ ExistingTagData = TagData; \ }
2927 Вызывает LLM_ENUM_GENERIC_TAGS(FINISH_REGISTER)
2928 Операция — #undef FINISH_REGISTER
2930 Записывает в bIsBootstrapping значение false
```

<a id="sym-1192539"></a>

## UE::LLMPrivate::FLLMGlobals::InitializeTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2934 · function

```
void UE::LLMPrivate::FLLMGlobals::InitializeTagDatas()
```

AST · строки 2934–2960

```
2936 Вызывает InitializeTagDatas_SetLLMTagNames()
2938 Вызывает InitializeTagDatas_FinishRegister()
2944 Объявляет — FLLMTagDeclaration* List = FLLMTagDeclaration::GetList();
2945 Цикл с условием — while (List)
2947   Вызывает RegisterTagDeclaration(*List)
2948   Записывает в List значение List->Next
2950 Вызывает FLLMTagDeclaration::AddCreationCallback(GlobalRegisterTagDeclaration)
2954 Вызывает FPlatformMemory::RegisterCustomLLMTags()
2958 Записывает в bTagAdded значение true
2959 Вызывает UpdateTags()
```

<a id="sym-1192540"></a>

## UE::LLMPrivate::FLLMGlobals::ClearTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2962 · function

```
void UE::LLMPrivate::FLLMGlobals::ClearTagDatas()
```

AST · строки 2962–2977

```
2964 Объявляет — UE::TUniqueLock Lock(TagDataMutex);
2965 Вызывает FLLMTagDeclaration::ClearCreationCallbacks()
2967 Вызывает Allocator.Free(TagDataEnumMap, sizeof(FTagData*) * LLM_TAG_COUNT)
2968 Записывает в TagDataEnumMap значение nullptr
2969 Вызывает Allocator.Delete(TagDataNameMap)
2970 Записывает в TagDataNameMap значение nullptr
2971 Перебор — for (FTagData* TagData : *TagDatas)
2973   Вызывает Allocator.Delete(TagData)
2975 Вызывает Allocator.Delete(TagDatas)
2976 Записывает в TagDatas значение nullptr
```

<a id="sym-1192541"></a>

## UE::LLMPrivate::FLLMGlobals::ClearAllocationGroups

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2979 · function

```
void UE::LLMPrivate::FLLMGlobals::ClearAllocationGroups()
```

AST · строки 2979–2993

```
2981 Вызывает Allocator.Delete(ActiveTagsToAllocationGroup)
2982 Записывает в ActiveTagsToAllocationGroup значение nullptr
2983 Вызывает Allocator.Delete(AllocationGroupsFreeList)
2984 Записывает в AllocationGroupsFreeList значение nullptr
2985 Вызывает Allocator.Delete(AllocationGroupsUnreferencedSet)
2986 Записывает в AllocationGroupsUnreferencedSet значение nullptr
2987 Перебор — for (FAllocationGroup* AllocationGroup: *AllocationGroups)
2989   Вызывает Allocator.Delete(AllocationGroup)
2991 Вызывает Allocator.Delete(AllocationGroups)
2992 Записывает в AllocationGroups значение nullptr
```

<a id="sym-1192542"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterTagDeclaration

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 2995 · function

```
void UE::LLMPrivate::FLLMGlobals::RegisterTagDeclaration(FLLMTagDeclaration & TagDeclaration)
```

AST · строки 2995–3001

```
2997 Вызывает TagDeclaration.ConstructUniqueName()
2998 Вызывает RegisterTagData(TagDeclaration.UniqueName, TagDeclaration.DisplayName, TagDeclaration.ParentTagName, TagDeclaration.StatName, TagDeclaration.SummaryStatName, false, ELLMTag::CustomName, false, ETagReferenceSource::Declare, TagDeclaration.TagSet)
```

<a id="sym-1192543"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3003 · function

```
FTagData & UE::LLMPrivate::FLLMGlobals::RegisterTagData(FName Name,FName DisplayName,FName ParentName,FName StatName,FName SummaryStatName,bool bHasEnumTag,ELLMTag EnumTag,bool bIsStatTag,ETagReferenceSource ReferenceSource,ELLMTagSet TagSet)
```

Границы Ctags · строки 3003–3159

```
3007 Вызывает LLMCheckf(!bIsBootstrapping, TEXT("A tag outside of LLM_ENUM_GENERIC_TAGS was requested from LLM_SCOPE or allocation while bootstrapping the names for LLM_ENUM_GENERIC_TAGS, this is not supported."))
3012 Объявляет — TStringBuilder<256> NameBuffer;
3013 Вызывает Name.ToString(NameBuffer)
3015 Если (bHasEnumTag)
3017   Вызывает ValidateUniqueName(NameBuffer)
3021   Если (DisplayName.IsNone())
3023     Записывает в DisplayName значение Name
3026 Иначе
3026   Если (TagSet != ELLMTagSet::None)
3029     Если (DisplayName.IsNone())
3031       Записывает в DisplayName значение Name
3034   Иначе
3034     Если (bIsStatTag)
3038       Вызывает LLMCheck(ParentName.IsNone())
3039       Если (DisplayName.IsNone())
3041         Записывает в DisplayName значение Name
3043       Записывает в ParentName значение GetTagName_CustomName()
3045     Иначе
3047       Вызывает ValidateUniqueName(NameBuffer)
3054       Объявляет — const TCHAR* LeafStart = NameBuffer.ToString();
3055       Цикл с условием — while (true)
3057         Объявляет — const TCHAR* NextDivider = FCString::Strstr(LeafStart, TEXT("/"));
3058         Если (!NextDivider)
3060           Выходит из ближайшего цикла или switch — break;
3062         Записывает в LeafStart значение NextDivider + 1
3064       Вызывает LLMCheckf(LeafStart[0] != '\0', TEXT("Invalid LLM custom name tag '%s'. Tag names must not end with /."), NameBuffer.ToString())
3066       Если (LeafStart != NameBuffer.ToString())
3068         Объявляет — FName ParsedParentName = FName(FStringView(NameBuffer.ToString(), UE_PTRDIFF_TO_INT32(LeafStart - 1 - NameBuffer.ToString())));
3070         Если (!ParentName.IsNone() && ParentName != ParsedParentName)
3072           Объявляет — TStringBuilder<128> ParentBuffer;
3073           Вызывает ParentName.ToString(ParentBuffer)
3074           Вызывает LLMCheckf(false, TEXT("Invalid LLM tag: parent supplied in tag declaration is '%s', which does not match the parent parsed from the tag unique name '%s'"), ParentBuffer.ToString(), NameBuffer.ToString())
3078         Записывает в ParentName значение ParsedParentName
3080       Иначе
3080         Если (ParentName.IsNone())
3082           Записывает в ParentName значение GetTagName_CustomName()
3086       Если (DisplayName.IsNone())
3088         Записывает в DisplayName значение FName(LeafStart)
3092 Объявляет — UE::TUniqueLock Lock(TagDataMutex);
3093 Объявляет — FTagData*& TagDataForName = TagDataNameMap->FindOrAdd(FTagDataNameKey(Name, TagSet), nullptr);
3094 Если (TagDataForName)
3101   Если (ParentName != TagDataForName->GetParentNameSafeBeforeFinishConstruct() || StatName != TagDataForName->GetStatName() || SummaryStatName != TagDataForName->GetSummaryStatName() || bHasEnumTag != TagDataForName->HasEnumTag() || (bHasEnumTag && EnumTag != TagDataForName->GetEnumTag()))
3107     Если (ReferenceSource != ETagReferenceSource::Scope && ReferenceSource != ETagReferenceSource::ImplicitParent && ReferenceSource != ETagReferenceSource::FunctionAPI)
3111       Вызывает ReportDuplicateTagName(TagDataForName, ReferenceSource)
3116   Возвращает *TagDataForName
3119 Объявляет — FTagData* ParentData = nullptr;
3120 Если (!ParentName.IsNone())
3122   Объявляет — FTagData** ParentPtr = TagDataNameMap->Find(FTagDataNameKey(ParentName, TagSet));
3123   Если (ParentPtr)
3125     Записывает в ParentData значение *ParentPtr
3129 Объявляет — FTagData* TagData;
3130 Если (ParentName.IsNone() || ParentData)
3132   Записывает в TagData значение Allocator.New<FTagData>(Name, TagSet, DisplayName, ParentData, StatName, SummaryStatName, bHasEnumTag, EnumTag, ReferenceSource)
3135 Иначе
3137   Записывает в TagData значение Allocator.New<FTagData>(Name, TagSet, DisplayName, ParentName, StatName, SummaryStatName, bHasEnumTag, EnumTag, ReferenceSource)
3140 Вызывает TagData->SetIndex(TagDatas->Num())
3141 Вызывает TagDatas->Add(TagData)
3143 Записывает в TagDataForName значение TagData
3145 Если (bHasEnumTag)
3147   Объявляет — int32 Index = static_cast<int32>(EnumTag);
3148   Вызывает LLMCheck(0 <= Index && Index < LLM_TAG_COUNT)
3149   Объявляет — FTagData*& TagDataForEnum = TagDataEnumMap[Index];
3150   Если (TagDataForEnum != nullptr)
3152     Вызывает LLMCheckf(false, TEXT("LLM Error: Duplicate copies of enumtag %d"), Index)
3154   Записывает в TagDataForEnum значение TagData
3157 Записывает в bTagAdded значение true
3158 Возвращает *TagData
```

<a id="sym-1192544"></a>

## UE::LLMPrivate::FLLMGlobals::ReportDuplicateTagName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3161 · function

```
void UE::LLMPrivate::FLLMGlobals::ReportDuplicateTagName(FTagData * TagData,ETagReferenceSource ReferenceSource)
```

AST с фрагментами · строки 3161–3192

```
3164 Если (ReferenceSource == ETagReferenceSource::FunctionAPI || ReferenceSource == ETagReferenceSource::Scope || ReferenceSource == ETagReferenceSource::ImplicitParent)
3167   Вызывает LLMCheckf(false, TEXT("LLM Error: Unexpected call to RegisterTagData(%s) from LLM_SCOPE or function call when the tag already exists."), *WriteToString<FName::StringBufferSize>(TagData->GetName()))
3171 Иначе
3171   Если (TagData->GetReferenceSource() == ETagReferenceSource::FunctionAPI || TagData->GetReferenceSource() == ETagReferenceSource::Scope)
3174     Вызывает LLMCheckf(false, TEXT("LLM Error: Tag %s parsed from %s after it was already used in an LLM_SCOPE or LLM api call."), *WriteToString<FName::StringBufferSize>(TagData->GetName()), ToString(ReferenceSource))
3177   Иначе
3177     Если (TagData->GetReferenceSource() == ETagReferenceSource::ImplicitParent)
3179       Вызывает LLMCheckf(false, TEXT("LLM Error: Tag %s parsed from %s after it was already used as an implicit parent in another tag. ") TEXT("Add LLM_DEFINE_TAG(% s) in cpp, or move it to the same module as the child tag using it, so that it will be defined before the child tag tries to use it."), *WriteToString<FName::StringBufferSize>(TagData->GetName()), ToString(ReferenceSource), *WriteToString<FName::StringBufferSize>(TagData->GetName()))
3185     Иначе
3187       Вызывает LLMCheckf(false, TEXT("LLM Error: Multiple occurrences of a unique tag name %s in ELLMTag or LLM_DEFINE_TAG. ") TEXT("First occurrence : % s.Second occurrence : % s."), *WriteToString<FName::StringBufferSize>(TagData->GetName()), ToString(TagData->GetReferenceSource()), ToString(ReferenceSource))
```

<a id="sym-1192545"></a>

## UE::LLMPrivate::FLLMGlobals::FinishConstruct

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3194 · function

```
void UE::LLMPrivate::FLLMGlobals::FinishConstruct(FTagData * TagData,ETagReferenceSource ReferenceSource)
```

AST · строки 3194–3268

```
3198 Вызывает LLMCheck(TagData)
3199 Если (TagData->IsFinishConstructed())
3201   Завершает вызов без значения
3203 Если (bIsBootstrapping)
3206   Завершает вызов без значения
3209 Если (!TagData->IsParentConstructed())
3211   Объявляет — FName ParentName = TagData->GetParentName();
3212   Если (ParentName.IsNone())
3214     Вызывает TagData->SetParent(nullptr)
3216   Иначе
3218     Объявляет — FTagData** ParentDataPtr = TagDataNameMap->Find(FTagDataNameKey(ParentName, TagData->GetTagSet()));
3219     Если (!ParentDataPtr)
3222       Вызывает TagDataMutex.UnlockShared()
3223       Объявляет — FTagData* ParentTagData = &RegisterTagData(ParentName, NAME_None, NAME_None, NAME_None, NAME_None, false, ELLMTag::CustomName,false, ETagReferenceSource::ImplicitParent, TagData->GetTagSet());
3225       Вызывает TagDataMutex.LockShared()
3226       Если (TagData->IsFinishConstructed())
3229         Завершает вызов без значения
3231       Записывает в ParentDataPtr значение TagDataNameMap->Find(FTagDataNameKey(ParentName, TagData->GetTagSet()))
3232       Вызывает LLMCheck(ParentDataPtr)
3234     Объявляет — FTagData* ParentData = *ParentDataPtr;
3235     Вызывает TagData->SetParent(ParentData)
3239 Объявляет — FTagData* ParentData = const_cast<FTagData*>(TagData->GetParent());
3240 Если (ParentData)
3244   Вызывает FinishConstruct(ParentData, ReferenceSource)
3247 Если (TraceTagFilter && !TraceTagFilter->Contains(TagData->GetName()))
3249   Вызывает TagData->SetIsTraceReportable(false)
3252 Вызывает TagData->SetFinishConstructed()
3256 Если (!TagData->HasEnumTag() || TagData->GetEnumTag() >= ELLMTag::GenericTagCount)
3261   Вызывает TagDataMutex.UnlockShared()
3262   Перебор — for (const TPair<FTagCreationCallback, UPTRINT>& Callback : GetTagCreationCallbacks())
3264     Вызывает Callback.Key(TagData, Callback.Value)
3266   Вызывает TagDataMutex.LockShared()
```

<a id="sym-1192546"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3270 · function

```
TArray<const FTagData * > UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner(ELLMTagSet TagSet)
```

AST · строки 3270–3282

```
3272 Вызывает BootstrapInitialise()
3274 Объявляет — UE::TSharedLock Lock(TagDataMutex);
3276 Объявляет — TArray<const FTagData*> FoundResults(TagDatas->FilterByPredicate([TagSet](const FTagData* InTagData) { return InTagData != nullptr && InTagData->GetTagSet() == TagSet; }));
3281 Возвращает FoundResults
```

<a id="sym-1192547"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner::__anon674257080a02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3277 · function

```
UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner::__anon674257080a02(const FTagData* InTagData)
```

Лямбда AST · строки 3277–3279

```
3276 Захват лямбды — [TagSet]
3278 Возвращает InTagData != nullptr && InTagData->GetTagSet() == TagSet
```

<a id="sym-1192548"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3284 · function

```
TArray<const FTagData * > UE::LLMPrivate::FLLMGlobals::GetTrackedTagsInner(ELLMTracker Tracker,ELLMTagSet TagSet)
```

AST · строки 3284–3290

```
3286 Вызывает BootstrapInitialise()
3288 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
3289 Возвращает GetTracker(Tracker)->GetTagDatas(TagSet)
```

<a id="sym-1192549"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3292 · function

```
void UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountInner(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet)
```

AST · строки 3292–3298

```
3294 Вызывает BootstrapInitialise()
3296 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
3297 Вызывает GetTracker(Tracker)->GetTagsNamesWithAmount(TagsNamesWithAmount, TagSet)
```

<a id="sym-1192550"></a>

## UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountFilteredInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3300 · function

```
void UE::LLMPrivate::FLLMGlobals::GetTrackedTagsNamesWithAmountFilteredInner(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters)
```

AST · строки 3300–3306

```
3302 Вызывает BootstrapInitialise()
3304 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
3305 Вызывает GetTracker(Tracker)->GetTagsNamesWithAmountFiltered(TagsNamesWithAmount, TagSet, Filters)
```

<a id="sym-1192551"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagByNameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3308 · function

```
bool UE::LLMPrivate::FLLMGlobals::FindTagByNameInner(const TCHAR * Name,uint64 & OutTag,ELLMTagSet InTagSet) const
```

AST · строки 3308–3344

```
3311 Вызывает LLMCheck(bFullyInitialized)
3313 Если (Name != nullptr)
3315   Объявляет — UE::TSharedLock Lock(TagDataMutex);
3318   Объявляет — FName SearchName(Name);
3319   Объявляет — FTagData** TagDataPtr = TagDataNameMap->Find(FTagDataNameKey(SearchName, InTagSet));
3320   Если (TagDataPtr)
3322     Объявляет — const FTagData* TagData = *TagDataPtr;
3323     Записывает в OutTag значение static_cast<uint64>(TagData->GetContainingEnum())
3324     Возвращает true
3328   Цикл — for (int32 Index = 0; Index < LLM_TAG_COUNT; ++Index)
3330     Объявляет — const FTagData* TagData = TagDataEnumMap[Index];
3331     Если (!TagData)
3333       Переходит к следующей итерации — continue;
3335     Если (0 == TCString<TCHAR>::Stricmp(*TagData->GetDisplayName().ToString(), Name))
3337       Записывает в OutTag значение static_cast<uint64>(TagData->GetContainingEnum())
3338       Возвращает true
3343 Возвращает false
```

<a id="sym-1192552"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagDisplayNameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3346 · function

```
FName UE::LLMPrivate::FLLMGlobals::FindTagDisplayNameInner(uint64 Tag) const
```

AST · строки 3346–3361

```
3349 Вызывает LLMCheck(bInitializedTracking)
3351 Объявляет — int32 Index = static_cast<int32>(Tag);
3352 Если (0 <= Index && Index < LLM_TAG_COUNT)
3354   Объявляет — const FTagData* TagData = TagDataEnumMap[Index];
3355   Если (TagData)
3357     Возвращает TagData->GetDisplayName()
3360 Возвращает NAME_None
```

<a id="sym-1192553"></a>

## UE::LLMPrivate::FLLMGlobals::FindPtrDisplayNameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3363 · function

```
FName UE::LLMPrivate::FLLMGlobals::FindPtrDisplayNameInner(void * Ptr) const
```

AST · строки 3363–3375

```
3365 Если (!bFullyInitialized)
3367   Возвращает NAME_None
3370 Объявляет — const FLLMTracker* TrackerData = GetTracker(ELLMTracker::Default);
3371 Объявляет — TArray<const FTagData*, TInlineAllocator<static_cast<int32>(ELLMTagSet::Max)>> Tags;
3372 Вызывает TrackerData->FindTagsForPtr(Ptr, Tags)
3374 Возвращает Tags.Num() ? Tags[0]->GetDisplayName() : NAME_None
```

<a id="sym-1192554"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagDisplayNameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3377 · function

```
FName UE::LLMPrivate::FLLMGlobals::GetTagDisplayNameInner(const FTagData * TagData) const
```

Возвращает результат TagData->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3377–3380

```
3379 Возвращает TagData->GetDisplayName()
```

<a id="sym-1192555"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3382 · function

```
FString UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner(const FTagData * TagData) const
```

AST · строки 3382–3387

```
3384 Объявляет — TStringBuilder<FName::StringBufferSize> Buffer;
3385 Вызывает GetTagDisplayPathName(TagData, Buffer)
3386 Возвращает FString(Buffer)
```

<a id="sym-1192556"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3389 · function

```
void UE::LLMPrivate::FLLMGlobals::GetTagDisplayPathNameInner(const FTagData * TagData,FStringBuilderBase & OutPathName,int32 MaxLen) const
```

Передаёт управление TagData->GetDisplayPath с аргументами OutPathName, MaxLen. Сам вызов записан как отдельная инструкция.

AST · строки 3389–3393

```
3392 Вызывает TagData->GetDisplayPath(OutPathName, MaxLen)
```

<a id="sym-1192557"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagUniqueNameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3395 · function

```
FName UE::LLMPrivate::FLLMGlobals::GetTagUniqueNameInner(const FTagData * TagData) const
```

Возвращает результат TagData->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3395–3398

```
3397 Возвращает TagData->GetName()
```

<a id="sym-1192558"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagParentInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3400 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::GetTagParentInner(const FTagData * TagData) const
```

Возвращает результат TagData->GetParent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3400–3403

```
3402 Возвращает TagData->GetParent()
```

<a id="sym-1192559"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagIsEnumTagInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3405 · function

```
bool UE::LLMPrivate::FLLMGlobals::GetTagIsEnumTagInner(const FTagData * TagData) const
```

Возвращает результат TagData->HasEnumTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3405–3408

```
3407 Возвращает TagData->HasEnumTag()
```

<a id="sym-1192560"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagClosestEnumTagInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3410 · function

```
ELLMTag UE::LLMPrivate::FLLMGlobals::GetTagClosestEnumTagInner(const FTagData * TagData) const
```

Возвращает результат TagData->GetEnumTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3410–3413

```
3412 Возвращает TagData->GetEnumTag()
```

<a id="sym-1192561"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3415 · function

```
int64 UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner(ELLMTracker Tracker,const FTagData * TagData,UE::LLM::ESizeParams SizeParams)
```

AST · строки 3415–3427

```
3418 Вызывает BootstrapInitialise()
3420 Если (TagData == nullptr)
3422   Возвращает 0
3425 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
3426 Возвращает GetTracker(Tracker)->GetTagAmount(TagData, SizeParams)
```

<a id="sym-1192562"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3429 · function

```
int64 UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,UE::LLM::ESizeParams SizeParams)
```

AST · строки 3429–3435

```
3432 Вызывает BootstrapInitialise()
3434 Возвращает GetTagAmountForTracker(Tracker, FindTagData(Tag, TagSet, ETagReferenceSource::FunctionAPI), SizeParams)
```

<a id="sym-1192563"></a>

## UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3437 · function

```
int64 UE::LLMPrivate::FLLMGlobals::GetTagAmountForTrackerInner(ELLMTracker Tracker,ELLMTag Tag,UE::LLM::ESizeParams SizeParams)
```

AST · строки 3437–3442

```
3439 Вызывает BootstrapInitialise()
3441 Возвращает GetTagAmountForTracker(Tracker, FindTagData(Tag), SizeParams)
```

<a id="sym-1192564"></a>

## UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3444 · function

```
void UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner(ELLMTracker Tracker,ELLMTag Tag,int64 Amount,bool bAddToTotal)
```

AST · строки 3444–3451

```
3446 Вызывает BootstrapInitialise()
3447 Объявляет — const FTagData* TagData = FindOrAddTagData(Tag);
3449 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
3450 Вызывает GetTracker(Tracker)->SetTagAmountExternal(TagData, Amount, bAddToTotal)
```

<a id="sym-1192565"></a>

## UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3453 · function

```
void UE::LLMPrivate::FLLMGlobals::SetTagAmountForTrackerInner(ELLMTracker Tracker,FName Tag,ELLMTagSet TagSet,int64 Amount,bool bAddToTotal)
```

AST · строки 3453–3460

```
3455 Вызывает BootstrapInitialise()
3456 Объявляет — const FTagData* TagData = FindOrAddTagData(Tag, TagSet);
3458 Объявляет — UE::TUniqueLock UpdateLock(UpdateMutex);
3459 Вызывает GetTracker(Tracker)->SetTagAmountExternal(TagData, Amount, bAddToTotal)
```

<a id="sym-1192566"></a>

## UE::LLMPrivate::FLLMGlobals::GetActiveTagDataInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3462 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::GetActiveTagDataInner(ELLMTracker Tracker,ELLMTagSet TagSet)
```

AST · строки 3462–3467

```
3464 Вызывает BootstrapInitialise()
3466 Возвращает GetTracker(Tracker)->GetActiveTagData(TagSet)
```

<a id="sym-1192567"></a>

## UE::LLMPrivate::FLLMGlobals::DumpTagInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3469 · function

```
uint64 UE::LLMPrivate::FLLMGlobals::DumpTagInner(ELLMTracker Tracker,const char * FileName,int LineNumber)
```

AST · строки 3469–3486

```
3471 Вызывает BootstrapInitialise()
3473 Объявляет — const FTagData* TagData = GetActiveTagData(Tracker);
3474 Если (TagData)
3476   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("LLM TAG: %s (%lld) @ %s:%d\n"), *TagData->GetDisplayName().ToString(), TagData->GetContainingEnum(), FileName ? ANSI_TO_TCHAR(FileName) : TEXT("?"), LineNumber)
3479   Возвращает static_cast<uint64>(TagData->GetContainingEnum())
3481 Иначе
3483   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("LLM TAG: No Active Tag"))
3484   Возвращает static_cast<uint64>(ELLMTag::Untagged)
```

<a id="sym-1192568"></a>

## UE::LLMPrivate::FLLMGlobals::PublishDataSingleFrameInner

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3488 · function

```
void UE::LLMPrivate::FLLMGlobals::PublishDataSingleFrameInner()
```

AST · строки 3488–3498

```
3490 Если (bAutoPublish)
3492   Вызывает UE_LOGF(LogHAL, Error, "Command must be used with the -llmdisableautopublish command line parameter.")
3494 Иначе
3496   Записывает в bPublishSingleFrame значение true
```

<a id="sym-1192569"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3500 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddTagData(ELLMTag EnumTag,ETagReferenceSource ReferenceSource)
```

AST · строки 3500–3534

```
3502 Объявляет — int32 Index = static_cast<int32>(EnumTag);
3503 Вызывает LLMCheckf(0 <= Index && Index < LLM_TAG_COUNT, TEXT("Out of range ELLMTag %d"), Index)
3506 Объявляет — UE::TSharedLock Lock(TagDataMutex);
3507 Объявляет — FTagData* TagData = TagDataEnumMap[Index];
3508 Если (TagData)
3510   Вызывает FinishConstruct(TagData, ReferenceSource)
3511   Возвращает TagData
3516 Если (!bFullyInitialized)
3518   Вызывает FinishInitialise()
3521   Возвращает FindOrAddTagData(EnumTag, ReferenceSource)
3523 Вызывает LLMCheckf(!bIsBootstrapping, TEXT("LLM Error: Invalid use of custom ELLMTag when initialising tags."))
3526 Объявляет — FName TagName = LLMGetTagUniqueName(EnumTag);
3528 Объявляет — FTagData* TagData = &RegisterTagData(TagName, NAME_None, NAME_None, NAME_None, NAME_None, true, EnumTag, false, ReferenceSource);
3530 Объявляет — UE::TSharedLock Lock(TagDataMutex);
3531 Вызывает FinishConstruct(TagData, ReferenceSource)
3532 Возвращает TagData
```

<a id="sym-1192570"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3536 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddTagData(FName TagName,ELLMTagSet TagSet,bool bIsStatTag,ETagReferenceSource ReferenceSource)
```

Возвращает результат FindOrAddTagData с аргументами TagName, TagSet, bIsStatTag ? TagName : NAME_None, ReferenceSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3536–3540

```
3539 Возвращает FindOrAddTagData(TagName, TagSet, bIsStatTag ? TagName : NAME_None, ReferenceSource)
```

<a id="sym-1192571"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3542 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddTagData(FName TagName,ELLMTagSet TagSet,FName StatName,ETagReferenceSource ReferenceSource)
```

AST · строки 3542–3575

```
3546 Объявляет — UE::TSharedLock Lock(TagDataMutex);
3547 Объявляет — FTagData** TagDataPtr = TagDataNameMap->Find(FTagDataNameKey(TagName, TagSet));
3548 Если (TagDataPtr)
3550   Объявляет — FTagData* TagData = *TagDataPtr;
3551   Вызывает FinishConstruct(TagData, ReferenceSource)
3552   Возвращает TagData
3557 Если (!bFullyInitialized)
3559   Вызывает FinishInitialise()
3562   Возвращает FindOrAddTagData(TagName, TagSet, StatName, ReferenceSource)
3564 Вызывает LLMCheckf(!bIsBootstrapping, TEXT("LLM Error: Invalid use of FName tag when initialising tags."))
3567 Объявляет — bool bIsStatTag = !StatName.IsNone() && StatName == TagName;
3568 Объявляет — FTagData* TagData = &RegisterTagData(TagName, NAME_None, NAME_None, StatName, NAME_None, false, ELLMTag::CustomName, bIsStatTag, ReferenceSource, TagSet);
3571 Объявляет — UE::TSharedLock Lock(TagDataMutex);
3572 Вызывает FinishConstruct(TagData, ReferenceSource)
3573 Возвращает TagData
```

<a id="sym-1192572"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3577 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindTagData(ELLMTag EnumTag,ETagReferenceSource ReferenceSource)
```

AST · строки 3577–3593

```
3579 Объявляет — int32 Index = static_cast<int32>(EnumTag);
3580 Вызывает LLMCheckf(0 <= Index && Index < LLM_TAG_COUNT, TEXT("Out of range ELLMTag %d"), Index)
3582 Объявляет — UE::TSharedLock Lock(TagDataMutex);
3583 Объявляет — FTagData* TagData = TagDataEnumMap[Index];
3584 Если (TagData)
3586   Вызывает FinishConstruct(TagData, ReferenceSource)
3587   Возвращает TagData
3589 Иначе
3591   Возвращает nullptr
```

<a id="sym-1192573"></a>

## UE::LLMPrivate::FLLMGlobals::FindTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3595 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindTagData(FName TagName,ELLMTagSet TagSet,ETagReferenceSource ReferenceSource)
```

AST · строки 3595–3610

```
3597 Объявляет — UE::TSharedLock Lock(TagDataMutex);
3599 Объявляет — FTagData** TagDataPtr = TagDataNameMap->Find(FTagDataNameKey(TagName, TagSet));
3600 Если (TagDataPtr)
3602   Объявляет — FTagData* TagData = *TagDataPtr;
3603   Вызывает FinishConstruct(TagData, ReferenceSource)
3604   Возвращает TagData
3606 Иначе
3608   Возвращает nullptr
```

<a id="sym-1192574"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddDefaultTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3612 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddDefaultTagData(ELLMTagSet TagSet)
```

AST · строки 3612–3632

```
3614 Выбор ветви — switch (TagSet)
3616   Ветка ELLMTagSet::None
3617     Возвращает FindOrAddTagData(ELLMTag::Untagged, ETagReferenceSource::FunctionAPI)
3618   Ветка ELLMTagSet::Assets
3619     Возвращает FindOrAddTagData(TagName_UntaggedAsset, TagSet, false /* bIsStatTag */, ETagReferenceSource::FunctionAPI)
3621   Ветка ELLMTagSet::AssetClasses
3622     Возвращает FindOrAddTagData(TagName_UntaggedAssetClass, TagSet, false /* bIsStatTag */, ETagReferenceSource::FunctionAPI)
3624   Ветка ELLMTagSet::UObjectClasses
3625     Возвращает FindOrAddTagData(TagName_UntaggedUObjectClasses, TagSet, false /* bIsStatTag */, ETagReferenceSource::FunctionAPI)
3627   Ветка ELLMTagSet::CodeOrContent
3628     Возвращает FindOrAddCodeOrContentCodeTagData()
3629   Ветка default
3630     Возвращает nullptr
```

<a id="sym-1192575"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentCodeTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3634 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentCodeTagData()
```

AST · строки 3634–3638

```
3636 Возвращает FindOrAddTagData(LLMTagDeclaration_CodeOrContent_Code.GetUniqueName(), ELLMTagSet::CodeOrContent, false /* bIsStatTag */, ETagReferenceSource::FunctionAPI)
```

<a id="sym-1192576"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentContentTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3640 · function

```
const FTagData * UE::LLMPrivate::FLLMGlobals::FindOrAddCodeOrContentContentTagData()
```

AST · строки 3640–3644

```
3642 Возвращает FindOrAddTagData(LLMTagDeclaration_CodeOrContent_Content.GetUniqueName(), ELLMTagSet::CodeOrContent, false /* bIsStatTag */, ETagReferenceSource::FunctionAPI)
```

<a id="sym-1192577"></a>

## UE::LLMPrivate::FLLMGlobals::FindOrAddAllocationGroup

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3646 · function

```
FAllocationGroup * UE::LLMPrivate::FLLMGlobals::FindOrAddAllocationGroup(const FActiveTags & ActiveTags)
```

AST · строки 3646–3684

```
3650 Объявляет — FAllocationGroup*& AllocationGroup = ActiveTagsToAllocationGroup->FindOrAdd(ActiveTags);
3651 Если (!AllocationGroup)
3653   Ветка препроцессора — #if LLM_ALLOW_NAMES_TAGS // When !LLM_ALLOW_NAMES_TAGS, allocating AllocationGroups is more tightly constrained.
3654     Если (!AllocationGroupsFreeList->IsEmpty())
3656       Записывает в AllocationGroup значение AllocationGroupsFreeList->Pop()
3658     Иначе
3660       Объявляет — UE::TUniqueLock WriteScopeLockGlobalIndex(AllocationGroupsIndexMutex);
3661       Записывает в AllocationGroup значение Allocator.New<FAllocationGroup>(AllocationGroups->Num())
3662       Вызывает AllocationGroups->Add(AllocationGroup)
3664     Ветка препроцессора — #else // LLM_ALLOW_NAMES_TAGS
3668       Вызывает LLMCheck(ActiveTags.Num() == 1)
3672       Объявляет — UE::TUniqueLock WriteScopeLockGlobalIndex(AllocationGroupsIndexMutex);
3673       Объявляет — uint8 Index = static_cast<uint8>(ActiveTags[0]->GetEnumTag());
3674       Цикл с условием — while (AllocationGroups->Num() <= Index)
3676         Объявляет — FAllocationGroup* AddedGroup = Allocator.New<FAllocationGroup>(AllocationGroups->Num());
3677         Вызывает AllocationGroups->Add(AddedGroup)
3679       Записывает в AllocationGroup значение (*AllocationGroups)[Index]
3681   Вызывает AllocationGroup->Initialize(ActiveTags)
3683 Возвращает AllocationGroup
```

<a id="sym-1192578"></a>

## UE::LLMPrivate::FLLMGlobals::FindAllocationGroupForCompressedAllocInfo

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3686 · function

```
FAllocationGroup * UE::LLMPrivate::FLLMGlobals::FindAllocationGroupForCompressedAllocInfo(ELLMTag Tag)
```

AST · строки 3686–3699

```
3688 Ветка препроцессора — #if LLM_ALLOW_NAMES_TAGS
3689   Вызывает LLMCheck(false)
3690   Возвращает nullptr
3691   Ветка препроцессора — #else
3692     Объявляет — UE::TSharedLock ScopeLock(AllocationGroupsIndexMutex);
3693     Объявляет — uint8 Index = static_cast<uint8>(Tag);
3696     Вызывает LLMCheck(AllocationGroups->Num() > Index)
3697     Возвращает (*AllocationGroups)[Index]
```

<a id="sym-1192579"></a>

## FLLMScope::FLLMScope

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3703 · function

```
FLLMScope::FLLMScope(ELLMTag TagEnum,bool bInIsStatTag,ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride)
```

AST · строки 3703–3724

```
3705 Объявляет — using namespace UE::LLMPrivate;
3707 Вызывает Init(InTagSet, InTracker, bOverride, // ShouldEnable [](FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr) { return true; }, // OnEnable [TagEnum, bInIsStatTag, InTagSet, InTracker](FLLMGlobals&, FLLMTracker* TrackerPtr) { // This scope does not support TagSets (use FLLMScopeDynamic instead), except for the special case of // anonymized allocations, which are indicated with a TagSet and ELLMTag::EngineMisc LLMCheck((!bInIsStatTag && InTagSet == ELLMTagSet::None) || (TagEnum == ELLMTag::EngineMisc)); // ELLMTag::FMalloc is a special tag expected to only be used by the Platform Tracker (see header where defined). LLMCheck((TagEnum != ELLMTag::FMalloc) || (ELLMTracker::Platform == InTracker)); TrackerPtr->PushTag(TagEnum, InTagSet); })
```

<a id="sym-1192580"></a>

## FLLMScope::FLLMScope::__anon674257080b02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3710 · function

```
FLLMScope::FLLMScope::__anon674257080b02(FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr)
```

Лямбда AST · строки 3710–3712

```
3709 Захват лямбды — []
3711 Возвращает true
```

<a id="sym-1192581"></a>

## FLLMScope::FLLMScope::__anon674257080c02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3715 · function

```
FLLMScope::FLLMScope::__anon674257080c02(FLLMGlobals&, FLLMTracker* TrackerPtr)
```

Лямбда AST · строки 3715–3723

```
3714 Захват лямбды — [TagEnum, bInIsStatTag, InTagSet, InTracker]
3718 Вызывает LLMCheck((!bInIsStatTag && InTagSet == ELLMTagSet::None) || (TagEnum == ELLMTag::EngineMisc))
3720 Вызывает LLMCheck((TagEnum != ELLMTag::FMalloc) || (ELLMTracker::Platform == InTracker))
3722 Вызывает TrackerPtr->PushTag(TagEnum, InTagSet)
```

<a id="sym-1192582"></a>

## FLLMScope::FLLMScope

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3726 · function

```
FLLMScope::FLLMScope(FName TagName,bool bInIsStatTag,ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride)
```

AST · строки 3726–3741

```
3728 Объявляет — using namespace UE::LLMPrivate;
3730 Вызывает Init(InTagSet, InTracker, bOverride, // ShouldEnable [InTagSet](FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr) { return LLMRef.IsTagSetScopeActiveInner(InTagSet); }, // OnEnable [TagName, bInIsStatTag, InTagSet](FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr) { TrackerPtr->PushTag(TagName, bInIsStatTag, InTagSet); })
```

<a id="sym-1192583"></a>

## FLLMScope::FLLMScope::__anon674257080d02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3733 · function

```
FLLMScope::FLLMScope::__anon674257080d02(FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr)
```

Лямбда AST · строки 3733–3735

```
3732 Захват лямбды — [InTagSet]
3734 Возвращает LLMRef.IsTagSetScopeActiveInner(InTagSet)
```

<a id="sym-1192584"></a>

## FLLMScope::FLLMScope::__anon674257080e02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3738 · function

```
FLLMScope::FLLMScope::__anon674257080e02(FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr)
```

Лямбда AST · строки 3738–3740

```
3737 Захват лямбды — [TagName, bInIsStatTag, InTagSet]
3739 Вызывает TrackerPtr->PushTag(TagName, bInIsStatTag, InTagSet)
```

<a id="sym-1192585"></a>

## FLLMScope::FLLMScope

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3743 · function

```
FLLMScope::FLLMScope(const UE::LLMPrivate::FTagData * TagData,bool bInIsStatTag,ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride)
```

AST · строки 3743–3774

```
3746 Объявляет — using namespace UE::LLMPrivate;
3748 Вызывает Init(InTagSet, InTracker, bOverride, // ShouldEnable [InTagSet](FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr) { return true; }, // OnEnable [TagData, bInIsStatTag, InTagSet, this](FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr) { TrackerPtr->PushTag(TagData, InTagSet); if (InTagSet == ELLMTagSet::AssetClasses && LLMRef.IsTagSetRecordingActiveInner(ELLMTagSet::CodeOrContent)) { // AssetClasses scopes also have the responsibility to trigger CodeOrContent scopes, so when // pushing onto AssetClasses, also push onto CodeOrContent. bPushedCodeOrContent = true; if (!TagData) { TrackerPtr->PushTag(nullptr, ELLMTagSet::CodeOrContent); } else { const FTagData* CodeOrContentData = LLMRef.FindOrAddCodeOrContentContentTagData(); TrackerPtr->PushTag(CodeOrContentData, ELLMTagSet::CodeOrContent); } } })
```

<a id="sym-1192586"></a>

## FLLMScope::FLLMScope::__anon674257080f02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3751 · function

```
FLLMScope::FLLMScope::__anon674257080f02(FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr)
```

Лямбда AST · строки 3751–3753

```
3750 Захват лямбды — [InTagSet]
3752 Возвращает true
```

<a id="sym-1192587"></a>

## FLLMScope::FLLMScope::__anon674257081002

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3756 · function

```
FLLMScope::FLLMScope::__anon674257081002(FLLMGlobals& LLMRef, FLLMTracker* TrackerPtr)
```

Лямбда AST · строки 3756–3773

```
3755 Захват лямбды — [TagData, bInIsStatTag, InTagSet, this]
3757 Вызывает TrackerPtr->PushTag(TagData, InTagSet)
3758 Если (InTagSet == ELLMTagSet::AssetClasses && LLMRef.IsTagSetRecordingActiveInner(ELLMTagSet::CodeOrContent))
3762   Записывает в bPushedCodeOrContent значение true
3763   Если (!TagData)
3765     Вызывает TrackerPtr->PushTag(nullptr, ELLMTagSet::CodeOrContent)
3767   Иначе
3769     Объявляет — const FTagData* CodeOrContentData = LLMRef.FindOrAddCodeOrContentContentTagData();
3770     Вызывает TrackerPtr->PushTag(CodeOrContentData, ELLMTagSet::CodeOrContent)
```

<a id="sym-1192588"></a>

## FLLMScope::Init

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3777 · function

```
void FLLMScope::Init(ELLMTagSet InTagSet,ELLMTracker InTracker,bool bOverride,ShouldEnableType && ShouldEnable,OnEnabledType && OnEnable)
```

AST с фрагментами · строки 3777–3832

```
3780 Объявляет — using namespace UE::LLMPrivate;
3782 Если (!FLowLevelMemTracker::IsEnabled())
3784   Завершает вызов без значения
3791 Вызывает LLMCheck(!bEnabled)
3792 Объявляет — FLLMGlobals& LLMRef = FLLMGlobals::GetInner();
3795 Вызывает LLMCheck(!LLMRef.bFullyInitialized || !AutoRTFM::IsClosed() || AutoRTFM::IsOnCurrentTransactionStack(this))
3798 Операция — UE_AUTORTFM_OPEN { // We have to check IsEnabled() again after calling Get, because the constructor is called // from Get, and will set EnabledState=Disabled if the platform doesn't support it. if (FLowLevelMemTracker::IsEnabled()) { LLMRef.BootstrapInitialise(); FLLMTracker* TrackerPtr = LLMRef.GetTracker(InTracker); if (bOverride || TrackerPtr->GetActiveTagData(InTagSet) == nullptr) { if (ShouldEnable(LLMRef, TrackerPtr)) { bEnabled = true; Tracker = InTracker; TagSet = InTagSet; OnEnable(LLMRef, TrackerPtr); } } } }
3821 Если (bEnabled)
3823   Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { if (bEnabled) { DestructInTheOpen(); bEnabled = false; } })
```

<a id="sym-1192589"></a>

## FLLMScope::Init::__anon674257081102

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3824 · function

```
FLLMScope::Init::__anon674257081102
```

Лямбда AST · строки 3824–3830

```
3823 Захват лямбды — [this]
3825 Если (bEnabled)
3827   Вызывает DestructInTheOpen()
3828   Записывает в bEnabled значение false
```

<a id="sym-1192590"></a>

## FLLMScope::Destruct

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3834 · function

```
void FLLMScope::Destruct()
```

AST с фрагментами · строки 3834–3845

```
3836 Вызывает check(bEnabled)
3838 Операция — UE_AUTORTFM_OPEN { DestructInTheOpen()
3841 Записывает в bEnabled значение false
```

<a id="sym-1192591"></a>

## FLLMScope::DestructInTheOpen

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3847 · function

```
void FLLMScope::DestructInTheOpen()
```

AST · строки 3847–3858

```
3849 Объявляет — using namespace UE::LLMPrivate;
3851 Объявляет — FLLMGlobals& LLMRef = FLLMGlobals::GetInner();
3852 Объявляет — FLLMTracker* TrackerPtr = LLMRef.GetTracker(Tracker);
3853 Вызывает TrackerPtr->PopTag(TagSet)
3854 Если (bPushedCodeOrContent)
3856   Вызывает TrackerPtr->PopTag(ELLMTagSet::CodeOrContent)
```

<a id="sym-1192592"></a>

## FLLMScopeDynamic::Init

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3860 · function

```
void FLLMScopeDynamic::Init(ELLMTracker InTracker,ELLMTagSet InTagSet)
```

AST с фрагментами · строки 3860–3906

```
3866 Вызывает LLMCheck(!bEnabled)
3867 Объявляет — UE::LLMPrivate::FLLMGlobals& LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner();
3870 Вызывает LLMCheck(!LLMRef.bFullyInitialized || !AutoRTFM::IsClosed() || AutoRTFM::IsOnCurrentTransactionStack(this))
3873 Операция — UE_AUTORTFM_OPEN { // We have to check IsEnabled() again after calling Get, because the constructor is called // from Get, and will set EnabledState=Disabled if the platform doesn't support it. if (!FLowLevelMemTracker::IsEnabled()) { return; // Note that depending on config this might exit out of UE_AUTORTFM_OPEN block only } LLMRef.BootstrapInitialise()
3883 Если (!LLMRef.IsTagSetScopeActiveInner(InTagSet))
3885   Завершает вызов без значения
3887 Записывает в bEnabled значение true
3888 Записывает в TagData значение nullptr
3889 Записывает в CodeOrContentTagData значение nullptr
3890 Записывает в Tracker значение InTracker
3891 Записывает в TagSet значение InTagSet
```

<a id="sym-1192593"></a>

## FLLMScopeDynamic::Init::__anon674257081202

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3898 · function

```
FLLMScopeDynamic::Init::__anon674257081202
```

Лямбда AST · строки 3898–3904

```
3897 Захват лямбды — [this]
3899 Если (bEnabled)
3901   Вызывает DestructInTheOpen()
3902   Записывает в bEnabled значение false
```

<a id="sym-1192594"></a>

## FLLMScopeDynamic::TryFindTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3908 · function

```
bool FLLMScopeDynamic::TryFindTag(FName TagName)
```

AST с фрагментами · строки 3908–3939

```
3913 Объявляет — bool bNeedAddTag = false;
3914 Операция — UE_AUTORTFM_OPEN { // AssetClasses scopes also have the responsibility to trigger CodeOrContent scopes, so we might // reach this point even if TagSet is not RecordingActive. In the case where the TagSet is not // recording, we should not create its tag and should return true from TryFindTag. UE::LLMPrivate::FLLMGlobals& LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner()
3924 Если (LLMRef.IsTagSetRecordingActiveInner(TagSet))
3926   Записывает в TagData значение LLMRef.FindTagData(TagName, TagSet, UE::LLMPrivate::ETagReferenceSource::Scope)
3927   Записывает в bNeedAddTag значение TagData == nullptr
3929 Если (TagSet == ELLMTagSet::AssetClasses && LLMRef.IsTagSetRecordingActiveInner(ELLMTagSet::CodeOrContent))
3931   Записывает в CodeOrContentTagData значение LLMRef.FindOrAddCodeOrContentContentTagData()
3933 Иначе
3935   Записывает в CodeOrContentTagData значение nullptr
```

<a id="sym-1192595"></a>

## FLLMScopeDynamic::TryAddTagAndActivate

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 3941 · function

```
bool FLLMScopeDynamic::TryAddTagAndActivate(FName TagName,const ILLMDynamicTagConstructor & Constructor)
```

AST с фрагментами · строки 3941–3999

```
3946 Операция — UE_AUTORTFM_OPEN { UE::LLMPrivate::FLLMGlobals & LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner()
3949 Объявляет — FName StatFullName = NAME_None;
3950 Ветка препроцессора — #if STATS
3951   Объявляет — FString StatConstructorName = Constructor.GetStatName();
3952   Если (!StatConstructorName.IsEmpty())
3954     Если (Constructor.NeedsStatConstruction())
3956       Выбор ветви — switch (TagSet)
3958         Ветка ELLMTagSet::None
3959           Записывает в StatFullName значение FDynamicStats::CreateMemoryStatId<FStatGroup_STATGROUP_LLMFULL>( StatConstructorName).GetName()
3961           Выходит из ближайшего цикла или switch — break;
3962         Ветка ELLMTagSet::Assets
3963           Записывает в StatFullName значение FDynamicStats::CreateMemoryStatId<FStatGroup_STATGROUP_LLMAssets>( StatConstructorName).GetName()
3965           Выходит из ближайшего цикла или switch — break;
3966         Ветка ELLMTagSet::AssetClasses
3967           Записывает в StatFullName значение FDynamicStats::CreateMemoryStatId<FStatGroup_STATGROUP_LLMAssets>( StatConstructorName).GetName()
3969           Выходит из ближайшего цикла или switch — break;
3970         Ветка ELLMTagSet::UObjectClasses
3971           Записывает в StatFullName значение FDynamicStats::CreateMemoryStatId<FStatGroup_STATGROUP_LLMUObjects>( StatConstructorName).GetName()
3973           Выходит из ближайшего цикла или switch — break;
3974         Ветка ELLMTagSet::CodeOrContent
3975           Записывает в StatFullName значение FDynamicStats::CreateMemoryStatId<FStatGroup_STATGROUP_LLMCodeOrContent>( StatConstructorName).GetName()
3977           Выходит из ближайшего цикла или switch — break;
3978         Ветка default
3979           Вызывает checkNoEntry()
3980           Выходит из ближайшего цикла или switch — break;
3983     Иначе
3985       Записывает в StatFullName значение FName(*StatConstructorName)
3991 Записывает в TagData значение LLMRef.FindOrAddTagData(TagName, TagSet, StatFullName, UE::LLMPrivate::ETagReferenceSource::Scope)
3992 Вызывает LLMRef.GetTracker(Tracker)->PushTag(TagData, TagSet)
3993 Если (CodeOrContentTagData)
3995   Вызывает LLMRef.GetTracker(Tracker)->PushTag(CodeOrContentTagData, ELLMTagSet::CodeOrContent)
```

<a id="sym-1192596"></a>

## FLLMScopeDynamic::Activate

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4001 · function

```
void FLLMScopeDynamic::Activate()
```

AST с фрагментами · строки 4001–4018

```
4006 Операция — UE_AUTORTFM_OPEN { UE::LLMPrivate::FLLMGlobals & LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner()
4009 Если (TagData)
4011   Вызывает LLMRef.GetTracker(Tracker)->PushTag(TagData, TagSet)
4013 Если (CodeOrContentTagData)
4015   Вызывает LLMRef.GetTracker(Tracker)->PushTag(CodeOrContentTagData, ELLMTagSet::CodeOrContent)
```

<a id="sym-1192597"></a>

## FLLMScopeDynamic::Destruct

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4020 · function

```
void FLLMScopeDynamic::Destruct()
```

AST с фрагментами · строки 4020–4031

```
4022 Вызывает check(bEnabled)
4024 Операция — UE_AUTORTFM_OPEN { DestructInTheOpen()
4027 Записывает в bEnabled значение false
```

<a id="sym-1192598"></a>

## FLLMScopeDynamic::DestructInTheOpen

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4033 · function

```
void FLLMScopeDynamic::DestructInTheOpen()
```

AST · строки 4033–4044

```
4035 Объявляет — UE::LLMPrivate::FLLMGlobals& LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner();
4036 Если (TagData)
4038   Вызывает LLMRef.GetTracker(Tracker)->PopTag(TagSet)
4040 Если (CodeOrContentTagData)
4042   Вызывает LLMRef.GetTracker(Tracker)->PopTag(ELLMTagSet::CodeOrContent)
```

<a id="sym-1192599"></a>

## FLLMPauseScope::FLLMPauseScope

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4046 · function

```
FLLMPauseScope::FLLMPauseScope(FName TagName,bool bIsStatTag,uint64 Amount,ELLMTracker TrackerToPause,ELLMAllocType InAllocType)
```

AST · строки 4046–4054

```
4049 Если (!FLowLevelMemTracker::IsEnabled())
4051   Завершает вызов без значения
4053 Вызывает Init(TagName, ELLMTag::Untagged, false, bIsStatTag, Amount, TrackerToPause, InAllocType)
```

<a id="sym-1192600"></a>

## FLLMPauseScope::FLLMPauseScope

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4056 · function

```
FLLMPauseScope::FLLMPauseScope(ELLMTag TagEnum,bool bIsStatTag,uint64 Amount,ELLMTracker TrackerToPause,ELLMAllocType InAllocType)
```

AST · строки 4056–4065

```
4059 Если (!FLowLevelMemTracker::IsEnabled())
4061   Завершает вызов без значения
4063 Вызывает LLMCheck(!bIsStatTag)
4064 Вызывает Init(NAME_None, TagEnum, true, false, Amount, TrackerToPause, InAllocType)
```

<a id="sym-1192601"></a>

## FLLMPauseScope::Init

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4067 · function

```
void FLLMPauseScope::Init(FName TagName,ELLMTag EnumTag,bool bIsEnumTag,bool bIsStatTag,uint64 Amount,ELLMTracker TrackerToPause,ELLMAllocType InAllocType)
```

AST с фрагментами · строки 4067–4138

```
4074 Вызывает LLMCheck(!bEnabled)
4075 Объявляет — UE::LLMPrivate::FLLMGlobals& LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner();
4078 Вызывает LLMCheck(!LLMRef.bFullyInitialized || !AutoRTFM::IsClosed() || AutoRTFM::IsOnCurrentTransactionStack(this))
4081 Операция — UE_AUTORTFM_OPEN { // We have to check IsEnabled() again after calling Get, because the constructor is called // from Get, and will set EnabledState=Disabled if the platform doesn't support it. if (!FLowLevelMemTracker::IsEnabled()) { return; // Note that depending on config this might exit out of UE_AUTORTFM_OPEN block only } LLMRef.BootstrapInitialise()
4091 Если (!LLMRef.IsTagSetScopeActiveInner(ELLMTagSet::None))
4093   Завершает вызов без значения
4096 Записывает в bEnabled значение true
4097 Записывает в PausedTracker значение TrackerToPause
4098 Записывает в AllocType значение InAllocType
4100 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
4102   Объявляет — ELLMTracker Tracker = (ELLMTracker)TrackerIndex;
4104   Если (PausedTracker == ELLMTracker::Max || PausedTracker == Tracker)
4106     Если (Amount == 0)
4108       Вызывает LLMRef.GetTracker(Tracker)->Pause(InAllocType)
4110     Иначе
4112       Если (bIsEnumTag)
4114         Вызывает LLMRef.GetTracker(Tracker)->PauseAndTrackMemory(EnumTag, static_cast<int64>(Amount), InAllocType)
4116       Иначе
4118         Вызывает LLMRef.GetTracker(Tracker)->PauseAndTrackMemory(TagName, ELLMTagSet::None, bIsStatTag, static_cast<int64>(Amount), InAllocType)
```

<a id="sym-1192602"></a>

## FLLMPauseScope::Init::__anon674257081302

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4130 · function

```
FLLMPauseScope::Init::__anon674257081302
```

Лямбда AST · строки 4130–4136

```
4129 Захват лямбды — [this]
4131 Если (bEnabled)
4133   Вызывает DestructInTheOpen()
4134   Записывает в bEnabled значение false
```

<a id="sym-1192603"></a>

## FLLMPauseScope::Destruct

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4140 · function

```
void FLLMPauseScope::Destruct()
```

AST с фрагментами · строки 4140–4151

```
4142 Вызывает check(bEnabled)
4144 Операция — UE_AUTORTFM_OPEN { DestructInTheOpen()
4147 Записывает в bEnabled значение false
```

<a id="sym-1192604"></a>

## FLLMPauseScope::DestructInTheOpen

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4153 · function

```
void FLLMPauseScope::DestructInTheOpen()
```

AST · строки 4153–4166

```
4155 Объявляет — UE::LLMPrivate::FLLMGlobals& LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner();
4157 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < static_cast<int32>(ELLMTracker::Max); TrackerIndex++)
4159   Объявляет — ELLMTracker Tracker = static_cast<ELLMTracker>(TrackerIndex);
4161   Если (PausedTracker == ELLMTracker::Max || Tracker == PausedTracker)
4163     Вызывает LLMRef.GetTracker(Tracker)->Unpause(AllocType)
```

<a id="sym-1192605"></a>

## FLLMClearScope::FLLMClearScope

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4168 · function

```
FLLMClearScope::FLLMClearScope(ELLMTagSet InTagSet,ELLMTracker InTracker)
```

AST · строки 4168–4171

```
4169 Инициализирует — : FLLMScope(nullptr, false, InTagSet, InTracker)
4170 Пустое тело функции.
```

<a id="sym-1192606"></a>

## FLLMScopeFromPtr::FLLMScopeFromPtr

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4173 · function

```
FLLMScopeFromPtr::FLLMScopeFromPtr(void * Ptr,ELLMTracker InTracker)
```

AST с фрагментами · строки 4173–4251

```
4175 Объявляет — using namespace UE::LLMPrivate;
4177 Если (!FLowLevelMemTracker::IsEnabled())
4179   Завершает вызов без значения
4181 Если (Ptr == nullptr)
4183   Завершает вызов без значения
4190 Вызывает LLMCheck(!bEnabled)
4191 Объявляет — FLLMGlobals& LLMRef = FLLMGlobals::GetInner();
4194 Вызывает LLMCheck(!LLMRef.bFullyInitialized || !AutoRTFM::IsClosed() || AutoRTFM::IsOnCurrentTransactionStack(this))
4197 Операция — UE_AUTORTFM_OPEN { // We have to check IsEnabled() again after calling Get, because the constructor is called // from Get, and will set EnabledState=Disabled if the platform doesn't support it. if (!FLowLevelMemTracker::IsEnabled()) { return; // Note that depending on config this might exit out of UE_AUTORTFM_OPEN only } LLMRef.BootstrapInitialise(); FLLMTracker* TrackerData = LLMRef.GetTracker(InTracker); TArray<const FTagData*, TInlineAllocator<static_cast<int32>(ELLMTagSet::Max)>> Tags
4211 Если (!TrackerData->FindTagsForPtr(Ptr, Tags))
4213   Завершает вызов без значения
4216 Записывает в bEnabled значение true
4217 Записывает в Tracker значение InTracker
4219 Цикл — for (int32 TagSetAsInteger = 0; TagSetAsInteger < static_cast<int32>(ELLMTagSet::Max); TagSetAsInteger++)
4221   Если (!LLMRef.IsTagSetScopeActiveInner(static_cast<ELLMTagSet>(TagSetAsInteger)))
4223     Записывает в bSetEnabled[TagSetAsInteger] значение false
4224     Переходит к следующей итерации — continue;
4227   Если (Tags[TagSetAsInteger])
4229     Записывает в bSetEnabled[TagSetAsInteger] значение true
4230     Вызывает TrackerData->PushTag(Tags[TagSetAsInteger], static_cast<ELLMTagSet>(TagSetAsInteger))
4232   Иначе
4234     Записывает в bSetEnabled[TagSetAsInteger] значение false
```

<a id="sym-1192607"></a>

## FLLMScopeFromPtr::FLLMScopeFromPtr::__anon674257081402

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4243 · function

```
FLLMScopeFromPtr::FLLMScopeFromPtr::__anon674257081402
```

Лямбда AST · строки 4243–4249

```
4242 Захват лямбды — [this]
4244 Если (bEnabled)
4246   Вызывает DestructInTheOpen()
4247   Записывает в bEnabled значение false
```

<a id="sym-1192608"></a>

## FLLMScopeFromPtr::Destruct

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4253 · function

```
void FLLMScopeFromPtr::Destruct()
```

AST с фрагментами · строки 4253–4264

```
4255 Вызывает check(bEnabled)
4257 Операция — UE_AUTORTFM_OPEN { DestructInTheOpen()
4260 Записывает в bEnabled значение false
```

<a id="sym-1192609"></a>

## FLLMScopeFromPtr::DestructInTheOpen

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4266 · function

```
void FLLMScopeFromPtr::DestructInTheOpen()
```

AST · строки 4266–4276

```
4268 Объявляет — UE::LLMPrivate::FLLMGlobals& LLMRef = UE::LLMPrivate::FLLMGlobals::GetInner();
4269 Цикл — for (int32 TagSetAsInteger = 0; TagSetAsInteger < static_cast<int32>(ELLMTagSet::Max); TagSetAsInteger++)
4271   Если (bSetEnabled[TagSetAsInteger])
4273     Вызывает LLMRef.GetTracker(Tracker)->PopTag(static_cast<ELLMTagSet>(TagSetAsInteger))
```

<a id="sym-1192610"></a>

## FLLMTagDeclaration::FLLMTagDeclaration

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4278 · function

```
FLLMTagDeclaration::FLLMTagDeclaration(const TCHAR * InCPPName,FName InDisplayName,FName InParentTagName,FName InStatName,FName InSummaryStatName,ELLMTagSet InTagSet)
```

AST · строки 4278–4283

```
4279 Инициализирует — :CPPName(InCPPName), UniqueName(NAME_None), DisplayName(InDisplayName), ParentTagName(InParentTagName), StatName(InStatName), SummaryStatName(InSummaryStatName) , TagSet(InTagSet)
4282 Вызывает Register()
```

<a id="sym-1192611"></a>

## FLLMTagDeclaration::ConstructUniqueName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4285 · function

```
void FLLMTagDeclaration::ConstructUniqueName()
```

AST · строки 4285–4290

```
4287 Объявляет — FString NameBuffer(CPPName);
4288 Вызывает NameBuffer.ReplaceCharInline(TEXT('_'), TEXT('/'))
4289 Записывает в UniqueName значение FName(*NameBuffer)
```

<a id="sym-1192612"></a>

## UE::LLMPrivate::LLMTagDeclarationInternal::GetCreationCallbacks

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4295 · function

```
TArray<FLLMTagDeclaration::FCreationCallback,TInlineAllocator<1>> & UE::LLMPrivate::LLMTagDeclarationInternal::GetCreationCallbacks()
```

Границы Ctags · строки 4295–4299

```
4297 Объявляет — static TArray<FLLMTagDeclaration::FCreationCallback, TInlineAllocator<1>> CreationCallbacks;
4298 Возвращает CreationCallbacks
```

<a id="sym-1192613"></a>

## UE::LLMPrivate::LLMTagDeclarationInternal::GetList

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4301 · function

```
FLLMTagDeclaration * & UE::LLMPrivate::LLMTagDeclarationInternal::GetList()
```

Границы Ctags · строки 4301–4305

```
4303 Объявляет — static FLLMTagDeclaration* List = nullptr;
4304 Возвращает List
```

<a id="sym-1192614"></a>

## FLLMTagDeclaration::AddCreationCallback

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4309 · function

```
void FLLMTagDeclaration::AddCreationCallback(FCreationCallback InCallback)
```

AST · строки 4309–4321

```
4311 Объявляет — TArray<FCreationCallback, TInlineAllocator<1>>& CreationCallbacks = UE::LLMPrivate::LLMTagDeclarationInternal::GetCreationCallbacks();
4313 Если (CreationCallbacks.Num() >= CreationCallbacks.Max())
4315   Вызывает check(false)
4317 Иначе
4319   Вызывает CreationCallbacks.Add(InCallback)
```

<a id="sym-1192615"></a>

## FLLMTagDeclaration::ClearCreationCallbacks

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4323 · function

```
void FLLMTagDeclaration::ClearCreationCallbacks()
```

AST · строки 4323–4328

```
4325 Объявляет — TArray<FCreationCallback, TInlineAllocator<1>>& CreationCallbacks = UE::LLMPrivate::LLMTagDeclarationInternal::GetCreationCallbacks();
4327 Вызывает CreationCallbacks.Empty()
```

<a id="sym-1192616"></a>

## FLLMTagDeclaration::GetCreationCallbacks

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4330 · function

```
TArrayView<FLLMTagDeclaration::FCreationCallback> FLLMTagDeclaration::GetCreationCallbacks()
```

Возвращает результат UE::LLMPrivate::LLMTagDeclarationInternal::GetCreationCallbacks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4330–4333

```
4332 Возвращает UE::LLMPrivate::LLMTagDeclarationInternal::GetCreationCallbacks()
```

<a id="sym-1192617"></a>

## FLLMTagDeclaration::GetList

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4335 · function

```
FLLMTagDeclaration * FLLMTagDeclaration::GetList()
```

Возвращает результат UE::LLMPrivate::LLMTagDeclarationInternal::GetList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4335–4338

```
4337 Возвращает UE::LLMPrivate::LLMTagDeclarationInternal::GetList()
```

<a id="sym-1192618"></a>

## FLLMTagDeclaration::Register

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4340 · function

```
void FLLMTagDeclaration::Register()
```

AST · строки 4340–4349

```
4342 Перебор — for (FCreationCallback CreationCallback : GetCreationCallbacks())
4344   Вызывает CreationCallback(*this)
4346 Объявляет — FLLMTagDeclaration*& List = UE::LLMPrivate::LLMTagDeclarationInternal::GetList();
4347 Записывает в Next значение List
4348 Записывает в List значение this
```

<a id="sym-1192619"></a>

## UE::LLMPrivate::HandleAssert

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4355 · function

```
bool UE::LLMPrivate::HandleAssert(bool bLog,const TCHAR * Format,...)
```

AST · строки 4355–4371

```
4357 Если (bLog)
4359   Объявляет — TCHAR DescriptionString[4096];
4360   Вызывает GET_TYPED_VARARGS(TCHAR, DescriptionString, UE_ARRAY_COUNT(DescriptionString), UE_ARRAY_COUNT(DescriptionString) - 1, Format, Format)
4363   Вызывает FPlatformMisc::LowLevelOutputDebugString(DescriptionString)
4365   Если (FPlatformMisc::IsDebuggerPresent())
4366     Вызывает FPlatformMisc::PromptForRemoteDebugging(true)
4368   Вызывает UE_DEBUG_BREAK()
4370 Возвращает false
```

<a id="sym-1192620"></a>

## UE::LLMPrivate::ToString

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4375 · function

```
const TCHAR * UE::LLMPrivate::ToString(UE::LLMPrivate::ETagReferenceSource ReferenceSource)
```

AST · строки 4375–4394

```
4377 Выбор ветви — switch (ReferenceSource)
4379   Ветка ETagReferenceSource::Scope
4380     Возвращает TEXT("LLM_SCOPE")
4381   Ветка ETagReferenceSource::Declare
4382     Возвращает TEXT("LLM_DEFINE_TAG")
4383   Ветка ETagReferenceSource::EnumTag
4384     Возвращает TEXT("LLM_ENUM_GENERIC_TAGS")
4385   Ветка ETagReferenceSource::CustomEnumTag
4386     Возвращает TEXT("RegisterPlatformTag/RegisterProjectTag")
4387   Ветка ETagReferenceSource::FunctionAPI
4388     Возвращает TEXT("DefaultName/InternalCall")
4389   Ветка ETagReferenceSource::ImplicitParent
4390     Возвращает TEXT("ImplicitParent")
4391   Ветка default
4392     Возвращает TEXT("Invalid")
```

<a id="sym-1192621"></a>

## UE::LLMPrivate::ValidateUniqueName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4396 · function

```
void UE::LLMPrivate::ValidateUniqueName(FStringView UniqueName)
```

AST · строки 4396–4420

```
4402 Если (UniqueName.Len() == 0)
4404   Вызывает LLMCheckf(false, TEXT("Invalid length-zero Tag Unique Name"))
4406 Иначе
4408   Вызывает LLMCheckf(!TChar<TCHAR>::IsDigit(UniqueName[0]), TEXT("Invalid first character is digit in Tag Unique Name '%.*s'"), UniqueName.Len(), UniqueName.GetData())
4412 Перебор — for (TCHAR c : UniqueName)
4414   Если (!TChar<TCHAR>::IsAlnum(c) && c != TEXT('/'))
4416     Вызывает LLMCheckf(false, TEXT("Invalid character %c in Tag Unique Name '%.*s'"), c, UniqueName.Len(), UniqueName.GetData())
```

<a id="sym-1192622"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::FPage

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4446 · prototype

```
UE::LLMPrivate::AllocatorPrivate::FPage::FPage(int32 PageSize,int32 BinSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192645)

<a id="sym-1192623"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::Allocate

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4447 · prototype

```
void * UE::LLMPrivate::AllocatorPrivate::FPage::Allocate()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192646)

<a id="sym-1192624"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::Free

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4448 · prototype

```
void UE::LLMPrivate::AllocatorPrivate::FPage::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192647)

<a id="sym-1192625"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::IsFull

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4449 · prototype

```
bool UE::LLMPrivate::AllocatorPrivate::FPage::IsFull() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192648)

<a id="sym-1192626"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::IsEmpty

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4450 · prototype

```
bool UE::LLMPrivate::AllocatorPrivate::FPage::IsEmpty() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192649)

<a id="sym-1192627"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::AddToList

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4451 · prototype

```
void UE::LLMPrivate::AllocatorPrivate::FPage::AddToList(FPage * & Head)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192650)

<a id="sym-1192628"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::RemoveFromList

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4452 · prototype

```
void UE::LLMPrivate::AllocatorPrivate::FPage::RemoveFromList(FPage * & Head)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192651)

<a id="sym-1192629"></a>

## UE::LLMPrivate::AllocatorPrivate::FBin::FBin

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4472 · prototype

```
UE::LLMPrivate::AllocatorPrivate::FBin::FBin(int32 InBinSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192652)

<a id="sym-1192630"></a>

## UE::LLMPrivate::AllocatorPrivate::FBin::Allocate

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4473 · prototype

```
void * UE::LLMPrivate::AllocatorPrivate::FBin::Allocate(FLLMAllocator & Allocator)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192653)

<a id="sym-1192631"></a>

## UE::LLMPrivate::AllocatorPrivate::FBin::Free

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4474 · prototype

```
void UE::LLMPrivate::AllocatorPrivate::FBin::Free(void * Ptr,FLLMAllocator & Allocator)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192654)

<a id="sym-1192632"></a>

## UE::LLMPrivate::FLLMAllocator::Get

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4483 · function

```
FLLMAllocator * & UE::LLMPrivate::FLLMAllocator::Get()
```

Границы Ctags · строки 4483–4487

```
4485 Объявляет — static FLLMAllocator* Allocator = nullptr;
4486 Возвращает Allocator
```

<a id="sym-1192633"></a>

## UE::LLMPrivate::FLLMAllocator::FLLMAllocator

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4489 · function

```
UE::LLMPrivate::FLLMAllocator::FLLMAllocator()
```

AST · строки 4489–4497

```
4490 Инициализирует — : PlatformAlloc(nullptr) , PlatformFree(nullptr) , Bins(nullptr) , Total(0) , PageSize(0) , NumBins(0)
4496 Пустое тело функции.
```

<a id="sym-1192634"></a>

## UE::LLMPrivate::FLLMAllocator::~FLLMAllocator

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4499 · function

```
UE::LLMPrivate::FLLMAllocator::~FLLMAllocator()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4499–4502

```
4501 Вызывает Clear()
```

<a id="sym-1192635"></a>

## UE::LLMPrivate::FLLMAllocator::Initialize

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4504 · function

```
void UE::LLMPrivate::FLLMAllocator::Initialize(LLMAllocFunction InAlloc,LLMFreeFunction InFree,int32 InPageSize)
```

AST · строки 4504–4542

```
4506 Объявляет — using namespace UE::LLMPrivate::AllocatorPrivate;
4508 Записывает в PlatformAlloc значение InAlloc
4509 Записывает в PlatformFree значение InFree
4510 Записывает в PageSize значение InPageSize
4512 Если (PlatformAlloc)
4514   Объявляет — constexpr int32 MinBinSizeForAlignment = 16;
4515   Объявляет — constexpr int32 MinBinSizeForAllocStorage = static_cast<int32>(sizeof(FAlloc));
4516   Объявляет — constexpr int32 MultiplierBetweenBins = 2;
4521   Объявляет — constexpr int32 MultiplierAfterLastBin = 4;
4523   Объявляет — int32 MinBinSize = FMath::Max(MinBinSizeForAllocStorage, MinBinSizeForAlignment);
4524   Объявляет — int32 MaxBinSize = InPageSize / MultiplierAfterLastBin;
4525   Объявляет — int32 BinSize = MinBinSize;
4526   Цикл с условием — while (BinSize <= MaxBinSize)
4528     Обновляет BinSize операцией *= с MultiplierBetweenBins
4529     Операция — ++NumBins
4531   Если (NumBins > 0)
4533     Записывает в Bins значение reinterpret_cast<FBin*>(AllocPages(NumBins * sizeof(FBin)))
4534     Записывает в BinSize значение MinBinSize
4535     Цикл — for (int32 BinIndex = 0; BinIndex < NumBins; ++BinIndex)
4537       Операция — new (&Bins[BinIndex]) FBin(BinSize)
4538       Обновляет BinSize операцией *= с MultiplierBetweenBins
```

<a id="sym-1192636"></a>

## UE::LLMPrivate::FLLMAllocator::Clear

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4544 · function

```
void UE::LLMPrivate::FLLMAllocator::Clear()
```

AST · строки 4544–4559

```
4546 Объявляет — using namespace UE::LLMPrivate::AllocatorPrivate;
4548 Если (NumBins)
4550   Цикл — for (int32 BinIndex = 0; BinIndex < NumBins; ++BinIndex)
4552     Вызывает LLMCheck(Bins[BinIndex].UsedCount == 0)
4553     Вызывает Bins[BinIndex].~FBin()
4555   Вызывает FreePages(Bins, NumBins * sizeof(FBin))
4556   Записывает в Bins значение nullptr
4557   Записывает в NumBins значение 0
```

<a id="sym-1192637"></a>

## UE::LLMPrivate::FLLMAllocator::Malloc

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4561 · function

```
void * UE::LLMPrivate::FLLMAllocator::Malloc(size_t Size)
```

Возвращает результат Alloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4561–4564

```
4563 Возвращает Alloc(Size)
```

<a id="sym-1192638"></a>

## UE::LLMPrivate::FLLMAllocator::Alloc

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4566 · function

```
void * UE::LLMPrivate::FLLMAllocator::Alloc(size_t Size)
```

AST · строки 4566–4581

```
4568 Объявляет — using namespace UE::LLMPrivate::AllocatorPrivate;
4570 Если (Size == 0)
4572   Возвращает nullptr
4574 Объявляет — int32 BinIndex = GetBinIndex(Size);
4575 Объявляет — UE::TUniqueLock Lock(Mutex);
4576 Если (BinIndex == NumBins)
4578   Возвращает AllocPages(Size)
4580 Возвращает Bins[BinIndex].Allocate(*this)
```

<a id="sym-1192639"></a>

## UE::LLMPrivate::FLLMAllocator::Free

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4583 · function

```
void UE::LLMPrivate::FLLMAllocator::Free(void * Ptr,size_t Size)
```

AST · строки 4583–4600

```
4585 Объявляет — using namespace UE::LLMPrivate::AllocatorPrivate;
4587 Если (Ptr != nullptr)
4589   Объявляет — int32 BinIndex = GetBinIndex(Size);
4590   Объявляет — UE::TUniqueLock Lock(Mutex);
4591   Если (BinIndex == NumBins)
4593     Вызывает FreePages(Ptr, Size)
4595   Иначе
4597     Вызывает Bins[BinIndex].Free(Ptr, *this)
```

<a id="sym-1192640"></a>

## UE::LLMPrivate::FLLMAllocator::Realloc

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4602 · function

```
void * UE::LLMPrivate::FLLMAllocator::Realloc(void * Ptr,size_t OldSize,size_t NewSize)
```

AST · строки 4602–4620

```
4604 Объявляет — void* NewPtr;
4605 Если (NewSize)
4607   Записывает в NewPtr значение Alloc(NewSize)
4608   Если (OldSize)
4610     Объявляет — size_t CopySize = FMath::Min(OldSize, NewSize);
4611     Вызывает FMemory::Memcpy(NewPtr, Ptr, CopySize)
4614 Иначе
4616   Записывает в NewPtr значение nullptr
4618 Вызывает Free(Ptr, OldSize)
4619 Возвращает NewPtr
```

<a id="sym-1192641"></a>

## UE::LLMPrivate::FLLMAllocator::GetTotal

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4622 · function

```
int64 UE::LLMPrivate::FLLMAllocator::GetTotal() const
```

AST · строки 4622–4626

```
4624 Объявляет — UE::TUniqueLock Lock(const_cast<UE::FPlatformRecursiveMutex&>(Mutex));
4625 Возвращает Total
```

<a id="sym-1192642"></a>

## UE::LLMPrivate::FLLMAllocator::AllocPages

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4628 · function

```
void * UE::LLMPrivate::FLLMAllocator::AllocPages(size_t Size)
```

AST · строки 4628–4636

```
4630 Записывает в Size значение Align(Size, PageSize)
4631 Объявляет — void* Ptr = PlatformAlloc(Size);
4632 Вызывает LLMCheck(Ptr)
4633 Вызывает LLMCheck((reinterpret_cast<intptr_t>(Ptr) & (PageSize - 1)) == 0)
4634 Обновляет Total операцией += с Size
4635 Возвращает Ptr
```

<a id="sym-1192643"></a>

## UE::LLMPrivate::FLLMAllocator::FreePages

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4638 · function

```
void UE::LLMPrivate::FLLMAllocator::FreePages(void * Ptr,size_t Size)
```

AST · строки 4638–4643

```
4640 Записывает в Size значение Align(Size, PageSize)
4641 Вызывает PlatformFree(Ptr, Size)
4642 Обновляет Total операцией -= с Size
```

<a id="sym-1192644"></a>

## UE::LLMPrivate::FLLMAllocator::GetBinIndex

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4645 · function

```
int32 UE::LLMPrivate::FLLMAllocator::GetBinIndex(size_t Size) const
```

AST · строки 4645–4653

```
4647 Объявляет — int BinIndex = 0;
4648 Цикл с условием — while (BinIndex < NumBins && static_cast<size_t>(Bins[BinIndex].BinSize) < Size)
4650   Операция — ++BinIndex
4652 Возвращает BinIndex
```

<a id="sym-1192645"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::FPage

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4658 · function

```
UE::LLMPrivate::AllocatorPrivate::FPage::FPage(int32 PageSize,int32 BinSize)
```

AST · строки 4658–4676

```
4660 Записывает в Next значение Prev = nullptr
4661 Записывает в UsedCount значение 0
4662 Объявляет — int32 NumHeaderBins = (FMath::Max(static_cast<int32>(sizeof(FPage)), BinSize) + BinSize - 1) / BinSize;
4663 Объявляет — int32 FreeCount = PageSize / BinSize - NumHeaderBins;
4666 Записывает в FreeList значение reinterpret_cast<FAlloc*>(reinterpret_cast<intptr_t>(this) + NumHeaderBins*BinSize)
4667 Объявляет — FAlloc* EndAlloc = reinterpret_cast<FAlloc*>( reinterpret_cast<intptr_t>(FreeList) + (FreeCount-1) * BinSize);
4669 Объявляет — FAlloc* Alloc = FreeList;
4670 Цикл с условием — while (Alloc != EndAlloc)
4672   Записывает в Alloc->Next значение reinterpret_cast<FAlloc*>(reinterpret_cast<intptr_t>(Alloc) + BinSize)
4673   Записывает в Alloc значение Alloc->Next
4675 Записывает в EndAlloc->Next значение nullptr
```

<a id="sym-1192646"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::Allocate

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4678 · function

```
void * UE::LLMPrivate::AllocatorPrivate::FPage::Allocate()
```

AST · строки 4678–4685

```
4680 Вызывает LLMCheck(FreeList)
4681 Объявляет — FAlloc* Alloc = FreeList;
4682 Записывает в FreeList значение Alloc->Next
4683 Операция — ++UsedCount
4684 Возвращает Alloc
```

<a id="sym-1192647"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::Free

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4687 · function

```
void UE::LLMPrivate::AllocatorPrivate::FPage::Free(void * Ptr)
```

AST · строки 4687–4694

```
4689 Вызывает LLMCheck(UsedCount > 0)
4690 Объявляет — FAlloc* Alloc = reinterpret_cast<FAlloc*>(Ptr);
4691 Записывает в Alloc->Next значение FreeList
4692 Записывает в FreeList значение Alloc
4693 Операция — --UsedCount
```

<a id="sym-1192648"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::IsFull

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4696 · function

```
bool UE::LLMPrivate::AllocatorPrivate::FPage::IsFull() const
```

Результат определяет оператор == для левого операнда FreeList и правого операнда nullptr.

AST · строки 4696–4699

```
4698 Возвращает FreeList == nullptr
```

<a id="sym-1192649"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::IsEmpty

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4701 · function

```
bool UE::LLMPrivate::AllocatorPrivate::FPage::IsEmpty() const
```

Результат определяет оператор == для левого операнда UsedCount и правого операнда 0.

AST · строки 4701–4704

```
4703 Возвращает UsedCount == 0
```

<a id="sym-1192650"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::AddToList

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4706 · function

```
void UE::LLMPrivate::AllocatorPrivate::FPage::AddToList(FPage * & Head)
```

AST · строки 4706–4715

```
4708 Записывает в Next значение Head
4709 Записывает в Prev значение nullptr
4710 Записывает в Head значение this
4711 Если (Next)
4713   Записывает в Next->Prev значение this
```

<a id="sym-1192651"></a>

## UE::LLMPrivate::AllocatorPrivate::FPage::RemoveFromList

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4717 · function

```
void UE::LLMPrivate::AllocatorPrivate::FPage::RemoveFromList(FPage * & Head)
```

AST · строки 4717–4736

```
4719 Если (Prev)
4721   Записывает в Prev->Next значение Next
4722   Если (Next)
4724     Записывает в Next->Prev значение Prev
4727 Иначе
4729   Записывает в Head значение Next
4730   Если (Next)
4732     Записывает в Next->Prev значение nullptr
4735 Записывает в Next значение Prev = nullptr
```

<a id="sym-1192652"></a>

## UE::LLMPrivate::AllocatorPrivate::FBin::FBin

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4738 · function

```
UE::LLMPrivate::AllocatorPrivate::FBin::FBin(int32 InBinSize)
```

AST · строки 4738–4743

```
4740 Записывает в FreePages значение nullptr
4741 Записывает в UsedCount значение 0
4742 Записывает в BinSize значение InBinSize
```

<a id="sym-1192653"></a>

## UE::LLMPrivate::AllocatorPrivate::FBin::Allocate

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4745 · function

```
void * UE::LLMPrivate::AllocatorPrivate::FBin::Allocate(FLLMAllocator & Allocator)
```

AST · строки 4745–4763

```
4747 Если (!FreePages)
4749   Объявляет — FPage* Page = reinterpret_cast<FPage*>(Allocator.AllocPages(Allocator.PageSize));
4750   Операция — ++UsedCount
4751   Вызывает LLMCheck(Page)
4753   Операция — new (Page) FPage(Allocator.PageSize, BinSize)
4754   Вызывает Page->AddToList(FreePages)
4757 Объявляет — void* Result = FreePages->Allocate();
4758 Если (FreePages->IsFull())
4760   Вызывает FreePages->RemoveFromList(FreePages)
4762 Возвращает Result
```

<a id="sym-1192654"></a>

## UE::LLMPrivate::AllocatorPrivate::FBin::Free

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4765 · function

```
void UE::LLMPrivate::AllocatorPrivate::FBin::Free(void * Ptr,FLLMAllocator & Allocator)
```

AST · строки 4765–4780

```
4767 Объявляет — FPage* Page = reinterpret_cast<FPage*>( reinterpret_cast<intptr_t>(Ptr) & ~(static_cast<intptr_t>(Allocator.PageSize) - 1));
4769 Если (Page->IsFull())
4771   Вызывает Page->AddToList(FreePages)
4773 Вызывает Page->Free(Ptr)
4774 Если (Page->IsEmpty())
4776   Вызывает Page->RemoveFromList(FreePages)
4777   Операция — --UsedCount
4778   Вызывает Allocator.FreePages(Page, Allocator.PageSize)
```

<a id="sym-1192655"></a>

## UE::LLMPrivate::FTagData::FTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4784 · function

```
UE::LLMPrivate::FTagData::FTagData(FName InName,ELLMTagSet InTagSet,FName InDisplayName,FName InParentName,FName InStatName,FName InSummaryStatName,bool bInHasEnumTag,ELLMTag InEnumTag,ETagReferenceSource InReferenceSource)
```

AST · строки 4784–4791

```
4786 Инициализирует — : Name(InName), DisplayName(InDisplayName), ParentName(InParentName), StatName(InStatName) , SummaryStatName(InSummaryStatName), EnumTag(InEnumTag), ReferenceSource(InReferenceSource) , TagSet(InTagSet), bIsFinishConstructed(false), bParentIsName(true), bHasEnumTag(bInHasEnumTag) , bIsReportable(true), bIsTraceReportable(true)
4790 Пустое тело функции.
```

<a id="sym-1192656"></a>

## UE::LLMPrivate::FTagData::FTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4793 · function

```
UE::LLMPrivate::FTagData::FTagData(FName InName,ELLMTagSet InTagSet,FName InDisplayName,const FTagData * InParent,FName InStatName,FName InSummaryStatName,bool bInHasEnumTag,ELLMTag InEnumTag,ETagReferenceSource InReferenceSource)
```

AST · строки 4793–4799

```
4795 Инициализирует — : FTagData(InName, InTagSet, InDisplayName, NAME_None, InStatName, InSummaryStatName, bInHasEnumTag, InEnumTag, InReferenceSource)
4798 Вызывает SetParent(InParent)
```

<a id="sym-1192657"></a>

## UE::LLMPrivate::FTagData::FTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4801 · function

```
UE::LLMPrivate::FTagData::FTagData(ELLMTag InEnumTag)
```

AST · строки 4801–4805

```
4802 Инициализирует — : FTagData(NAME_None, ELLMTagSet::None, NAME_None, NAME_None, NAME_None, NAME_None, true, InEnumTag, ETagReferenceSource::EnumTag)
4804 Пустое тело функции.
```

<a id="sym-1192658"></a>

## UE::LLMPrivate::FTagData::~FTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4807 · function

```
UE::LLMPrivate::FTagData::~FTagData()
```

AST · строки 4807–4814

```
4809 Если (bParentIsName)
4811   Вызывает ParentName.~FName()
4812   Записывает в bParentIsName значение false
```

<a id="sym-1192659"></a>

## UE::LLMPrivate::FTagData::IsFinishConstructed

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4816 · function

```
bool UE::LLMPrivate::FTagData::IsFinishConstructed() const
```

AST · строки 4816–4819

```
4818 Возвращает bIsFinishConstructed
```

<a id="sym-1192660"></a>

## UE::LLMPrivate::FTagData::IsParentConstructed

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4821 · function

```
bool UE::LLMPrivate::FTagData::IsParentConstructed() const
```

Возвращает результат применения оператора ! к bParentIsName.

AST · строки 4821–4824

```
4823 Возвращает !bParentIsName
```

<a id="sym-1192661"></a>

## UE::LLMPrivate::FTagData::GetName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4826 · function

```
FName UE::LLMPrivate::FTagData::GetName() const
```

AST · строки 4826–4829

```
4828 Возвращает Name
```

<a id="sym-1192662"></a>

## UE::LLMPrivate::FTagData::GetDisplayName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4831 · function

```
FName UE::LLMPrivate::FTagData::GetDisplayName() const
```

AST · строки 4831–4834

```
4833 Возвращает DisplayName
```

<a id="sym-1192663"></a>

## UE::LLMPrivate::FTagData::GetDisplayPath

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4836 · function

```
void UE::LLMPrivate::FTagData::GetDisplayPath(FStringBuilderBase & Result,int32 MaxLen) const
```

AST · строки 4836–4840

```
4838 Вызывает Result.Reset()
4839 Вызывает AppendDisplayPath(Result, MaxLen)
```

<a id="sym-1192664"></a>

## UE::LLMPrivate::FTagData::AppendDisplayPath

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4842 · function

```
void UE::LLMPrivate::FTagData::AppendDisplayPath(FStringBuilderBase & Result,int32 MaxLen) const
```

AST · строки 4842–4868

```
4844 Если (Parent && Parent->IsUsedAsDisplayParent())
4846   Вызывает Parent->AppendDisplayPath(Result, MaxLen)
4847   Если (MaxLen >= 0 && Result.Len() + 1 >= MaxLen)
4849     Завершает вызов без значения
4851   Операция — Result << TEXT("/")
4853 Если (MaxLen >= 0)
4855   Объявляет — int32 MaxRemainingLen = MaxLen - Result.Len();
4856   Если (static_cast<int32>(DisplayName.GetStringLength() + 1) > MaxRemainingLen)
4858     Если (MaxRemainingLen > 1)
4860       Объявляет — TStringBuilder<FName::StringBufferSize> Buffer;
4861       Вызывает DisplayName.AppendString(Buffer)
4862       Операция — Result << Buffer.ToView().Left(MaxRemainingLen - 1)
4864     Завершает вызов без значения
4867 Вызывает DisplayName.AppendString(Result)
```

<a id="sym-1192665"></a>

## UE::LLMPrivate::FTagData::GetParent

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4870 · function

```
const FTagData * UE::LLMPrivate::FTagData::GetParent() const
```

AST · строки 4870–4875

```
4872 Вызывает LLMCheckf(!bParentIsName, TEXT("GetParent called on TagData %s before SetParent was called"), *WriteToString<FName::StringBufferSize>(Name))
4874 Возвращает Parent
```

<a id="sym-1192666"></a>

## UE::LLMPrivate::FTagData::GetParentName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4877 · function

```
FName UE::LLMPrivate::FTagData::GetParentName() const
```

AST · строки 4877–4882

```
4879 Вызывает LLMCheckf(bParentIsName, TEXT("GetParentName called on TagData %s after SetParent was called"), *WriteToString<FName::StringBufferSize>(Name))
4881 Возвращает ParentName
```

<a id="sym-1192667"></a>

## UE::LLMPrivate::FTagData::GetParentNameSafeBeforeFinishConstruct

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4884 · function

```
FName UE::LLMPrivate::FTagData::GetParentNameSafeBeforeFinishConstruct() const
```

AST · строки 4884–4894

```
4886 Если (bParentIsName)
4888   Возвращает ParentName
4890 Иначе
4892   Возвращает Parent ? Parent->GetName() : NAME_None
```

<a id="sym-1192668"></a>

## UE::LLMPrivate::FTagData::GetStatName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4896 · function

```
FName UE::LLMPrivate::FTagData::GetStatName() const
```

AST · строки 4896–4899

```
4898 Возвращает StatName
```

<a id="sym-1192669"></a>

## UE::LLMPrivate::FTagData::GetSummaryStatName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4901 · function

```
FName UE::LLMPrivate::FTagData::GetSummaryStatName() const
```

AST · строки 4901–4904

```
4903 Возвращает SummaryStatName
```

<a id="sym-1192670"></a>

## UE::LLMPrivate::FTagData::GetEnumTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4906 · function

```
ELLMTag UE::LLMPrivate::FTagData::GetEnumTag() const
```

AST · строки 4906–4909

```
4908 Возвращает EnumTag
```

<a id="sym-1192671"></a>

## UE::LLMPrivate::FTagData::GetTagSet

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4911 · function

```
ELLMTagSet UE::LLMPrivate::FTagData::GetTagSet() const
```

AST · строки 4911–4914

```
4913 Возвращает TagSet
```

<a id="sym-1192672"></a>

## UE::LLMPrivate::FTagData::HasEnumTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4916 · function

```
bool UE::LLMPrivate::FTagData::HasEnumTag() const
```

AST · строки 4916–4919

```
4918 Возвращает bHasEnumTag
```

<a id="sym-1192673"></a>

## UE::LLMPrivate::FTagData::GetContainingEnumTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4921 · function

```
const FTagData * UE::LLMPrivate::FTagData::GetContainingEnumTagData() const
```

AST с фрагментами · строки 4921–4935

```
4923 Объявляет — const FTagData* TagData = this;
4924 Тело цикла — do
4926   Если (TagData->bHasEnumTag)
4928     Возвращает TagData
4930   Записывает в TagData значение TagData->GetParent()
4924 Условие продолжения — (TagData)
4932 Вызывает LLMCheckf(false, TEXT("TagData is not a descendant of an ELLMTag TagData. ") TEXT("All TagDatas must be descendants of ELLMTag::CustomName if they are not descendants of any other ELLMTag"))
4934 Возвращает this
```

<a id="sym-1192674"></a>

## UE::LLMPrivate::FTagData::GetContainingEnum

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4937 · function

```
ELLMTag UE::LLMPrivate::FTagData::GetContainingEnum() const
```

AST · строки 4937–4941

```
4939 Объявляет — const FTagData* TagData = GetContainingEnumTagData();
4940 Возвращает TagData->EnumTag
```

<a id="sym-1192675"></a>

## UE::LLMPrivate::FTagData::GetReferenceSource

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4943 · function

```
ETagReferenceSource UE::LLMPrivate::FTagData::GetReferenceSource() const
```

AST · строки 4943–4946

```
4945 Возвращает ReferenceSource
```

<a id="sym-1192676"></a>

## UE::LLMPrivate::FTagData::GetIndex

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4948 · function

```
int32 UE::LLMPrivate::FTagData::GetIndex() const
```

AST · строки 4948–4951

```
4950 Возвращает Index
```

<a id="sym-1192677"></a>

## UE::LLMPrivate::FTagData::IsReportable

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4953 · function

```
bool UE::LLMPrivate::FTagData::IsReportable() const
```

AST · строки 4953–4956

```
4955 Возвращает bIsReportable && (TagSet == ELLMTagSet::None || TagSet == ELLMTagSet::CodeOrContent)
```

<a id="sym-1192678"></a>

## UE::LLMPrivate::FTagData::IsStatsReportable

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4958 · function

```
bool UE::LLMPrivate::FTagData::IsStatsReportable() const
```

AST · строки 4958–4961

```
4960 Возвращает bIsReportable
```

<a id="sym-1192679"></a>

## UE::LLMPrivate::FTagData::IsTraceReportable

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4963 · function

```
bool UE::LLMPrivate::FTagData::IsTraceReportable() const
```

AST · строки 4963–4966

```
4965 Возвращает bIsTraceReportable && bIsReportable
```

<a id="sym-1192680"></a>

## UE::LLMPrivate::FTagData::SetParent

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4968 · function

```
void UE::LLMPrivate::FTagData::SetParent(const FTagData * InParent)
```

AST · строки 4968–4976

```
4970 Если (bParentIsName)
4972   Вызывает ParentName.~FName()
4973   Записывает в bParentIsName значение false
4975 Записывает в Parent значение InParent
```

<a id="sym-1192681"></a>

## UE::LLMPrivate::FTagData::SetName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4978 · function

```
void UE::LLMPrivate::FTagData::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4978–4981

```
4980 Записывает в Name значение InName
```

<a id="sym-1192682"></a>

## UE::LLMPrivate::FTagData::SetDisplayName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4983 · function

```
void UE::LLMPrivate::FTagData::SetDisplayName(FName InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4983–4986

```
4985 Записывает в DisplayName значение InDisplayName
```

<a id="sym-1192683"></a>

## UE::LLMPrivate::FTagData::SetStatName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4988 · function

```
void UE::LLMPrivate::FTagData::SetStatName(FName InStatName)
```

Выполняет присваивание StatName из InStatName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4988–4991

```
4990 Записывает в StatName значение InStatName
```

<a id="sym-1192684"></a>

## UE::LLMPrivate::FTagData::SetSummaryStatName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4993 · function

```
void UE::LLMPrivate::FTagData::SetSummaryStatName(FName InSummaryStatName)
```

Выполняет присваивание SummaryStatName из InSummaryStatName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4993–4996

```
4995 Записывает в SummaryStatName значение InSummaryStatName
```

<a id="sym-1192685"></a>

## UE::LLMPrivate::FTagData::SetParentName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 4998 · function

```
void UE::LLMPrivate::FTagData::SetParentName(FName InParentName)
```

AST · строки 4998–5002

```
5000 Вызывает LLMCheck(bParentIsName)
5001 Записывает в ParentName значение InParentName
```

<a id="sym-1192686"></a>

## UE::LLMPrivate::FTagData::SetFinishConstructed

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5004 · function

```
void UE::LLMPrivate::FTagData::SetFinishConstructed()
```

Выполняет присваивание bIsFinishConstructed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5004–5007

```
5006 Записывает в bIsFinishConstructed значение true
```

<a id="sym-1192687"></a>

## UE::LLMPrivate::FTagData::SetIndex

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5009 · function

```
void UE::LLMPrivate::FTagData::SetIndex(int32 InIndex)
```

Выполняет присваивание Index из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5009–5012

```
5011 Записывает в Index значение InIndex
```

<a id="sym-1192688"></a>

## UE::LLMPrivate::FTagData::SetIsReportable

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5014 · function

```
void UE::LLMPrivate::FTagData::SetIsReportable(bool bInIsReportable)
```

Выполняет присваивание bIsReportable из bInIsReportable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5014–5017

```
5016 Записывает в bIsReportable значение bInIsReportable
```

<a id="sym-1192689"></a>

## UE::LLMPrivate::FTagData::SetIsTraceReportable

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5019 · function

```
void UE::LLMPrivate::FTagData::SetIsTraceReportable(bool bInIsTraceReportable)
```

Выполняет присваивание bIsTraceReportable из bInIsTraceReportable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5019–5022

```
5021 Записывает в bIsTraceReportable значение bInIsTraceReportable
```

<a id="sym-1192690"></a>

## UE::LLMPrivate::FTagData::IsUsedAsDisplayParent

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5024 · function

```
bool UE::LLMPrivate::FTagData::IsUsedAsDisplayParent() const
```

AST · строки 5024–5031

```
5030 Возвращает !(bHasEnumTag && EnumTag == ELLMTag::CustomName)
```

<a id="sym-1192691"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::SetGroup

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5035 · function

```
void UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::SetGroup(FAllocationGroup * AllocationGroup)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if LLM_ALLOW_NAMES_TAGS
```

Границы Ctags · строки 5035–5038

```
5037 Записывает в Group значение AllocationGroup->GetIndex()
```

<a id="sym-1192692"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetGroup

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5040 · function

```
FAllocationGroup * UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetGroup(FLLMGlobals & InLLMRef) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if LLM_ALLOW_NAMES_TAGS
```

Границы Ctags · строки 5040–5044

```
5042 Объявляет — UE::TSharedLock ScopeLock(InLLMRef.AllocationGroupsIndexMutex);
5043 Возвращает (*InLLMRef.AllocationGroups)[Group]
```

<a id="sym-1192693"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetCompressedTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5046 · function

```
int32 UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetCompressedTag() const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if LLM_ALLOW_NAMES_TAGS
```

Границы Ctags · строки 5046–5049

```
5048 Возвращает Group
```

<a id="sym-1192694"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::SetGroup

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5053 · function

```
void UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::SetGroup(FAllocationGroup * AllocationGroup)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if LLM_ALLOW_NAMES_TAGS → #else // LLM_ALLOW_NAMES_TAGS
```

Границы Ctags · строки 5053–5056

```
5055 Записывает в Tag значение AllocationGroup->GetActiveTags().GetSystemsTagData()->GetEnumTag()
```

<a id="sym-1192695"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetGroup

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5058 · function

```
FAllocationGroup * UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetGroup(FLLMGlobals & InLLMRef) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if LLM_ALLOW_NAMES_TAGS → #else // LLM_ALLOW_NAMES_TAGS
```

Возвращает результат InLLMRef.FindAllocationGroupForCompressedAllocInfo с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5058–5061

```
5060 Возвращает InLLMRef.FindAllocationGroupForCompressedAllocInfo(Tag)
```

<a id="sym-1192696"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetCompressedTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5063 · function

```
int32 UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetCompressedTag() const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER
#if LLM_ALLOW_NAMES_TAGS → #else // LLM_ALLOW_NAMES_TAGS
```

Границы Ctags · строки 5063–5066

```
5065 Возвращает static_cast<int32>(Tag)
```

<a id="sym-1192697"></a>

## UE::LLMPrivate::FLLMTracker::FLLMTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5070 · function

```
UE::LLMPrivate::FLLMTracker::FLLMTracker(FLLMGlobals & InLLM)
```

AST · строки 5070–5084

```
5071 Инициализирует — : LLMRef(InLLM) , Tracker(ELLMTracker::Max) , TrackedTotal(0) , OverrideUntaggedTagData(nullptr) , OverrideTrackedTotalTagData(nullptr) , LastTrimTime(0.0)
5078 Записывает в TlsSlot значение FPlatformTLS::AllocTlsSlot()
5080 Цикл — for (int32 Index = 0; Index < static_cast<int32>(ELLMAllocType::Count); ++Index)
5082   Записывает в AllocTypeAmounts[Index] значение 0
```

<a id="sym-1192698"></a>

## UE::LLMPrivate::FLLMTracker::~FLLMTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5086 · function

```
UE::LLMPrivate::FLLMTracker::~FLLMTracker()
```

AST · строки 5086–5091

```
5088 Вызывает Clear()
5090 Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
```

<a id="sym-1192699"></a>

## UE::LLMPrivate::FLLMTracker::Initialize

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5093 · function

```
void UE::LLMPrivate::FLLMTracker::Initialize(ELLMTracker InTracker,FLLMAllocator * InAllocator)
```

AST · строки 5093–5106

```
5097 Вызывает check(InTracker != ELLMTracker::Max)
5098 Записывает в Tracker значение InTracker
5099 Вызывает CsvWriter.SetTracker(InTracker)
5100 Вызывает TraceWriter.SetTracker(InTracker)
5101 Вызывает CsvProfilerWriter.SetTracker(InTracker)
5103 Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
5104   Вызывает AllocationMap.SetAllocator(InAllocator)
```

<a id="sym-1192700"></a>

## UE::LLMPrivate::FLLMTracker::GetOrCreateState

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5108 · function

```
FLLMThreadState * UE::LLMPrivate::FLLMTracker::GetOrCreateState()
```

AST · строки 5108–5131

```
5111 Объявляет — FLLMThreadState* State = GetState();
5113 Если (State == nullptr)
5115   Записывает в State значение LLMRef.Allocator.New<FLLMThreadState>()
5116   Вызывает LLMCheckf(State != nullptr, TEXT("LLMRef.Allocator.New returned nullptr."))
5120   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
5122   Объявляет — FScopeLock Lock(&PendingThreadStatesGuard);
5123   Вызывает PendingThreadStates.Add(State)
5124   Вызывает ThreadIdToThreadState.Add(ThreadId, State)
5128   Вызывает FPlatformTLS::SetTlsValue(TlsSlot, State)
5130 Возвращает State
```

<a id="sym-1192701"></a>

## UE::LLMPrivate::FLLMTracker::GetState

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5133 · function

```
FLLMThreadState * UE::LLMPrivate::FLLMTracker::GetState()
```

AST · строки 5133–5151

```
5135 Объявляет — FLLMThreadState* State = (FLLMThreadState*)FPlatformTLS::GetTlsValue(TlsSlot);
5136 Если (!State)
5140   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
5142   Объявляет — FScopeLock Lock(&PendingThreadStatesGuard);
5143   Объявляет — FLLMThreadState** ExistingState = ThreadIdToThreadState.Find(ThreadId);
5144   Если (ExistingState)
5146     Записывает в State значение *ExistingState
5150 Возвращает State
```

<a id="sym-1192702"></a>

## UE::LLMPrivate::FLLMTracker::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5153 · function

```
void UE::LLMPrivate::FLLMTracker::PushTag(ELLMTag EnumTag,ELLMTagSet TagSet)
```

AST · строки 5153–5159

```
5155 Объявляет — const FTagData* TagData = LLMRef.FindOrAddTagData(EnumTag, ETagReferenceSource::Scope);
5158 Вызывает GetOrCreateState()->PushTag(TagData, TagSet)
```

<a id="sym-1192703"></a>

## UE::LLMPrivate::FLLMTracker::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5161 · function

```
void UE::LLMPrivate::FLLMTracker::PushTag(FName Tag,bool bInIsStatData,ELLMTagSet TagSet)
```

AST · строки 5161–5167

```
5163 Объявляет — const FTagData* TagData = LLMRef.FindOrAddTagData(Tag, TagSet, bInIsStatData, ETagReferenceSource::Scope);
5166 Вызывает GetOrCreateState()->PushTag(TagData, TagSet)
```

<a id="sym-1192704"></a>

## UE::LLMPrivate::FLLMTracker::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5169 · function

```
void UE::LLMPrivate::FLLMTracker::PushTag(const FTagData * TagData,ELLMTagSet TagSet)
```

AST · строки 5169–5173

```
5172 Вызывает GetOrCreateState()->PushTag(TagData, TagSet)
```

<a id="sym-1192705"></a>

## UE::LLMPrivate::FLLMTracker::PopTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5175 · function

```
void UE::LLMPrivate::FLLMTracker::PopTag(ELLMTagSet TagSet)
```

AST · строки 5175–5183

```
5178 Объявляет — FLLMThreadState* State = GetState();
5180 Вызывает LLMCheckf(State != nullptr, TEXT("Called PopTag but PushTag was never called!"))
5182 Вызывает State->PopTag(TagSet)
```

<a id="sym-1192706"></a>

## UE::LLMPrivate::FLLMTracker::TrackAllocation

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5185 · function

```
void UE::LLMPrivate::FLLMTracker::TrackAllocation(FInPtr Ptr,int64 Size,ELLMTag DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 5185–5202

```
5188 Объявляет — FLLMThreadState* State = GetOrCreateState();
5189 Объявляет — const FTagData* TagData = State->GetTopTag(ELLMTagSet::None);
5190 Объявляет — bool bPushed = false;
5191 Если (!TagData)
5193   Записывает в TagData значение LLMRef.FindOrAddTagData(DefaultTag)
5194   Вызывает State->PushTag(TagData, ELLMTagSet::None)
5195   Записывает в bPushed значение true
5197 Вызывает TrackAllocationInActiveTags(Ptr, Size, AllocType, State, bTrackInMemPro)
5198 Если (bPushed)
5200   Вызывает State->PopTag(ELLMTagSet::None)
```

<a id="sym-1192707"></a>

## UE::LLMPrivate::FLLMTracker::TrackAllocation

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5204 · function

```
void UE::LLMPrivate::FLLMTracker::TrackAllocation(FInPtr Ptr,int64 Size,FName DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 5204–5221

```
5207 Объявляет — FLLMThreadState* State = GetOrCreateState();
5208 Объявляет — const FTagData* TagData = State->GetTopTag(ELLMTagSet::None);
5209 Объявляет — bool bPushed = false;
5210 Если (!TagData)
5212   Записывает в TagData значение LLMRef.FindOrAddTagData(DefaultTag, ELLMTagSet::None)
5213   Вызывает State->PushTag(TagData, ELLMTagSet::None)
5214   Записывает в bPushed значение true
5216 Вызывает TrackAllocationInActiveTags(Ptr, Size, AllocType, State, bTrackInMemPro)
5217 Если (bPushed)
5219   Вызывает State->PopTag(ELLMTagSet::None)
```

<a id="sym-1192708"></a>

## UE::LLMPrivate::FLLMTracker::TrackAllocationInActiveTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5223 · function

```
void UE::LLMPrivate::FLLMTracker::TrackAllocationInActiveTags(FInPtr Ptr,int64 Size,ELLMAllocType AllocType,FLLMThreadState * State,bool bTrackInMemPro)
```

AST · строки 5223–5255

```
5226 Если (IsPaused(AllocType))
5231   Завершает вызов без значения
5235 Вызывает FPlatformAtomics::InterlockedAdd(&TrackedTotal, Size)
5238 Объявляет — FAllocationGroup* AllocationGroup = nullptr;
5239 Вызывает State->TrackAllocation(Ptr, Size, LLMRef, Tracker, AllocType, bTrackInMemPro, AllocationGroup)
5241 Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
5243   Если (Ptr != nullptr)
5246     Объявляет — FLLMTracker::FLowLevelAllocInfo AllocInfo;
5247     Вызывает AllocInfo.SetGroup(AllocationGroup)
5248     Вызывает LLMCheck(Size <= 0x0000'ffff'ffff'ffff)
5249     Объявляет — uint32 SizeLow = uint32(Size);
5250     Объявляет — uint16 SizeHigh = uint16(Size >> 32ull);
5251     Объявляет — PointerKey Key(Ptr, SizeHigh);
5252     Вызывает AllocationMap.Add(Key, SizeLow, AllocInfo)
```

<a id="sym-1192709"></a>

## UE::LLMPrivate::FLLMTracker::TrackFree

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5257 · function

```
void UE::LLMPrivate::FLLMTracker::TrackFree(FInPtr Ptr,ELLMAllocType AllocType,bool bTrackInMemPro)
```

AST · строки 5257–5293

```
5259 Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
5261   Объявляет — FLLMAllocMap::Values Values;
5263   Если (!AllocationMap.Remove(PointerKey(Ptr), Values))
5265     Завершает вызов без значения
5269   Если (IsPaused(AllocType))
5273     Завершает вызов без значения
5276   Объявляет — int64 SizeLow = static_cast<int64>(Values.Value1);
5277   Объявляет — int64 SizeHigh = Values.Key.GetExtraData();
5278   Объявляет — int64 Size = (SizeHigh << 32ull) | SizeLow;
5279   Объявляет — FLLMTracker::FLowLevelAllocInfo& AllocInfo = Values.Value2;
5282   Вызывает FPlatformAtomics::InterlockedAdd(&TrackedTotal, -Size)
5284   Объявляет — FLLMThreadState* State = GetOrCreateState();
5285   Объявляет — FAllocationGroup* AllocationGroup = AllocInfo.GetGroup(LLMRef);
5286   Ветка препроцессора — #else
5287     Объявляет — FLLMThreadState* State = GetOrCreateState();
5288     Объявляет — int64 Size = 0;
5289     Объявляет — FAllocationGroup* AllocationGroup = nullptr;
5292 Вызывает State->TrackFree(Ptr, Size, Tracker, AllocType, AllocationGroup, bTrackInMemPro)
```

<a id="sym-1192710"></a>

## UE::LLMPrivate::FLLMTracker::OnAllocMoved

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5295 · function

```
void UE::LLMPrivate::FLLMTracker::OnAllocMoved(FInPtr Dest,FInPtr Source,ELLMAllocType AllocType)
```

AST · строки 5295–5328

```
5297 Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
5298   Объявляет — FLLMAllocMap::Values Values;
5300   Если (!AllocationMap.Remove(PointerKey(Source), Values))
5302     Завершает вызов без значения
5305   Объявляет — PointerKey Key(Dest, uint16(Values.Key.GetExtraData()));
5306   Вызывает AllocationMap.Add(Key, Values.Value1, Values.Value2)
5309   Если (IsPaused(AllocType))
5312     Завершает вызов без значения
5315   Объявляет — int64 SizeLow = static_cast<int64>(Values.Value1);
5316   Объявляет — int64 SizeHigh = Values.Key.GetExtraData();
5317   Объявляет — int64 Size = (SizeHigh << 32ull) | SizeLow;
5318   Объявляет — const FLLMTracker::FLowLevelAllocInfo& AllocInfo = Values.Value2;
5319   Объявляет — FAllocationGroup* AllocationGroup = AllocInfo.GetGroup(LLMRef);
5320   Ветка препроцессора — #else
5322     Объявляет — int64 Size = 0;
5323     Объявляет — const FTagData* TagData = nullptr;
5324     Объявляет — FAllocationGroup* AllocationGroup = nullptr;
5326 Объявляет — FLLMThreadState* State = GetOrCreateState();
5327 Вызывает State->TrackMoved(Dest, Source, Size, Tracker, AllocationGroup)
```

<a id="sym-1192711"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5330 · function

```
void UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag(int64 Amount,FName DefaultTag,ELLMAllocType AllocType)
```

AST · строки 5330–5339

```
5332 Объявляет — FLLMThreadState* State = GetOrCreateState();
5333 Объявляет — const FTagData* TagData = State->GetTopTag(ELLMTagSet::None);
5334 Если (!TagData)
5336   Записывает в TagData значение LLMRef.FindOrAddTagData(DefaultTag, ELLMTagSet::None)
5338 Вызывает TrackMemoryOfActiveTag(Amount, TagData, AllocType, State)
```

<a id="sym-1192712"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5341 · function

```
void UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag(int64 Amount,ELLMTag DefaultTag,ELLMAllocType AllocType)
```

AST · строки 5341–5350

```
5343 Объявляет — FLLMThreadState* State = GetOrCreateState();
5344 Объявляет — const FTagData* TagData = State->GetTopTag(ELLMTagSet::None);
5345 Если (!TagData)
5347   Записывает в TagData значение LLMRef.FindOrAddTagData(DefaultTag)
5349 Вызывает TrackMemoryOfActiveTag(Amount, TagData, AllocType, State)
```

<a id="sym-1192713"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5352 · function

```
void UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag(int64 Amount,const FTagData * TagData,ELLMAllocType AllocType,FLLMThreadState * State)
```

AST · строки 5352–5370

```
5354 Если (IsPaused(AllocType))
5357   Завершает вызов без значения
5361 Вызывает FPlatformAtomics::InterlockedAdd(&TrackedTotal, Amount)
5363 Ветка препроцессора — #if !LLM_ALLOW_NAMES_TAGS
5365   Записывает в TagData значение TagData->GetContainingEnumTagData()
5369 Вызывает State->TrackMemory(Amount, LLMRef, Tracker, AllocType, TagData)
```

<a id="sym-1192714"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5372 · function

```
void UE::LLMPrivate::FLLMTracker::TrackMemory(ELLMTag Tag,int64 Amount,ELLMAllocType AllocType)
```

AST · строки 5372–5375

```
5374 Вызывает TrackMemory(LLMRef.FindOrAddTagData(Tag), Amount, AllocType)
```

<a id="sym-1192715"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5377 · function

```
void UE::LLMPrivate::FLLMTracker::TrackMemory(FName Tag,ELLMTagSet TagSet,int64 Amount,ELLMAllocType AllocType)
```

AST · строки 5377–5380

```
5379 Вызывает TrackMemory(LLMRef.FindOrAddTagData(Tag, TagSet, false, ETagReferenceSource::FunctionAPI), Amount, AllocType)
```

<a id="sym-1192716"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5382 · function

```
void UE::LLMPrivate::FLLMTracker::TrackMemory(const FTagData * TagData,int64 Amount,ELLMAllocType AllocType)
```

AST · строки 5382–5387

```
5384 Объявляет — FLLMThreadState* State = GetOrCreateState();
5385 Вызывает FPlatformAtomics::InterlockedAdd(&TrackedTotal, Amount)
5386 Вызывает State->TrackMemory(Amount, LLMRef, Tracker, AllocType, TagData)
```

<a id="sym-1192717"></a>

## UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5389 · function

```
void UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory(FName TagName,ELLMTagSet TagSet,bool bInIsStatTag,int64 Amount,ELLMAllocType AllocType)
```

AST · строки 5389–5393

```
5391 Объявляет — const FTagData* TagData = LLMRef.FindOrAddTagData(TagName, TagSet, bInIsStatTag, ETagReferenceSource::FunctionAPI);
5392 Вызывает PauseAndTrackMemory(TagData, Amount, AllocType)
```

<a id="sym-1192718"></a>

## UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5395 · function

```
void UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory(ELLMTag EnumTag,int64 Amount,ELLMAllocType AllocType)
```

AST · строки 5395–5399

```
5397 Объявляет — const FTagData* TagData = LLMRef.FindOrAddTagData(EnumTag);
5398 Вызывает PauseAndTrackMemory(TagData, Amount, AllocType)
```

<a id="sym-1192719"></a>

## UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5402 · function

```
void UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory(const FTagData * TagData,int64 Amount,ELLMAllocType AllocType)
```

AST · строки 5402–5409

```
5404 Объявляет — FLLMThreadState* State = GetOrCreateState();
5405 Вызывает FPlatformAtomics::InterlockedAdd(&TrackedTotal, Amount)
5406 Вызывает State->TrackMemory(Amount, LLMRef, Tracker, AllocType, TagData)
5407 Вызывает LLMCheck(State->PausedCounter[static_cast<int32>(AllocType)] < 127)
5408 Операция — State->PausedCounter[static_cast<int32>(AllocType)]++
```

<a id="sym-1192720"></a>

## UE::LLMPrivate::FLLMTracker::Pause

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5411 · function

```
void UE::LLMPrivate::FLLMTracker::Pause(ELLMAllocType AllocType)
```

AST · строки 5411–5416

```
5413 Объявляет — FLLMThreadState* State = GetOrCreateState();
5414 Вызывает LLMCheck(State->PausedCounter[static_cast<int32>(AllocType)] < 127)
5415 Операция — State->PausedCounter[static_cast<int32>(AllocType)]++
```

<a id="sym-1192721"></a>

## UE::LLMPrivate::FLLMTracker::Unpause

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5418 · function

```
void UE::LLMPrivate::FLLMTracker::Unpause(ELLMAllocType AllocType)
```

AST · строки 5418–5423

```
5420 Объявляет — FLLMThreadState* State = GetOrCreateState();
5421 Вызывает LLMCheck(State->PausedCounter[static_cast<int32>(AllocType)] > 0)
5422 Операция — State->PausedCounter[static_cast<int32>(AllocType)]--
```

<a id="sym-1192722"></a>

## UE::LLMPrivate::FLLMTracker::IsPaused

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5425 · function

```
bool UE::LLMPrivate::FLLMTracker::IsPaused(ELLMAllocType AllocType)
```

AST · строки 5425–5432

```
5427 Объявляет — FLLMThreadState* State = GetState();
5429 Возвращает IsEngineExitRequested() || (State == nullptr ? false : ((State->PausedCounter[static_cast<int32>(ELLMAllocType::None)]>0) || (State->PausedCounter[static_cast<int32>(AllocType)])>0))
```

<a id="sym-1192723"></a>

## UE::LLMPrivate::FLLMTracker::Clear

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5434 · function

```
void UE::LLMPrivate::FLLMTracker::Clear()
```

AST · строки 5434–5459

```
5437 Объявляет — FScopeLock Lock(&PendingThreadStatesGuard);
5438 Перебор — for (FLLMThreadState* ThreadState : PendingThreadStates)
5440   Вызывает LLMRef.Allocator.Delete(ThreadState)
5442 Вызывает PendingThreadStates.Empty()
5443 Вызывает ThreadIdToThreadState.Empty()
5446 Перебор — for (FLLMThreadState* ThreadState : ThreadStates)
5448   Вызывает LLMRef.Allocator.Delete(ThreadState)
5450 Вызывает ThreadStates.Empty()
5452 Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
5453   Вызывает AllocationMap.Clear()
5456 Вызывает CsvWriter.Clear()
5457 Вызывает TraceWriter.Clear()
5458 Вызывает CsvProfilerWriter.Clear()
```

<a id="sym-1192724"></a>

## UE::LLMPrivate::FLLMTracker::OnPreFork

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5461 · function

```
void UE::LLMPrivate::FLLMTracker::OnPreFork()
```

Передаёт управление CsvWriter.OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5461–5464

```
5463 Вызывает CsvWriter.OnPreFork()
```

<a id="sym-1192725"></a>

## UE::LLMPrivate::FLLMTracker::SetTotalTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5466 · function

```
void UE::LLMPrivate::FLLMTracker::SetTotalTags(const FTagData * InOverrideUntaggedTagData,const FTagData * InOverrideTrackedTotalTagData)
```

AST · строки 5466–5471

```
5469 Записывает в OverrideUntaggedTagData значение InOverrideUntaggedTagData
5470 Записывает в OverrideTrackedTotalTagData значение InOverrideTrackedTotalTagData
```

<a id="sym-1192726"></a>

## UE::LLMPrivate::FLLMTracker::CaptureTagSnapshot

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5473 · function

```
void UE::LLMPrivate::FLLMTracker::CaptureTagSnapshot()
```

AST · строки 5473–5485

```
5475 Вызывает UpdateThreads()
5476 Вызывает FetchAndClearTagSizes(false /* bUpdatePruning */)
5478 Перебор — for (TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
5480   Объявляет — FTrackerTagSizeData& TrackerInfo = It.Value;
5481   Вызывает TrackerInfo.CaptureSnapshot()
5484 Записывает в TrackedTotalInSnapshot значение TrackedTotal
```

<a id="sym-1192727"></a>

## UE::LLMPrivate::FLLMTracker::ClearTagSnapshot

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5487 · function

```
void UE::LLMPrivate::FLLMTracker::ClearTagSnapshot()
```

AST · строки 5487–5496

```
5489 Перебор — for (TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
5491   Объявляет — FTrackerTagSizeData& TrackerInfo = It.Value;
5492   Вызывает TrackerInfo.ClearSnapshot()
5495 Записывает в TrackedTotalInSnapshot значение 0
```

<a id="sym-1192728"></a>

## UE::LLMPrivate::FLLMTracker::Update

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5498 · function

```
void UE::LLMPrivate::FLLMTracker::Update()
```

AST · строки 5498–5528

```
5500 Вызывает UpdateThreads()
5503 Вызывает FetchAndClearTagSizes(true /* bUpdatePruning */)
5506 Перебор — for (TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
5508   Объявляет — FTrackerTagSizeData& AllocationData = It.Value;
5511   Если (AllocationData.bExternalValid)
5513     Если (AllocationData.bExternalAddToTotal)
5515       Вызывает FPlatformAtomics::InterlockedAdd(&TrackedTotal, AllocationData.ExternalAmount - AllocationData.Size)
5517     Записывает в AllocationData.Size значение AllocationData.ExternalAmount
5518     Записывает в AllocationData.bExternalValid значение false
5522   Ветка препроцессора — #if LLM_ENABLED_TRACK_PEAK_MEMORY
5525     Записывает в AllocationData.PeakSize значение FMath::Max(AllocationData.PeakSize, AllocationData.Size)
```

<a id="sym-1192729"></a>

## UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5530 · function

```
void UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes(bool bUpdatePruning)
```

AST · строки 5530–5807

```
5532 Объявляет — EPruningLevel PruningLevel = EPruningLevel::None;
5533 Если (bUpdatePruning)
5535   Записывает в PruningLevel значение EPruningLevel::Default
5536   Объявляет — double CurrentTime = FPlatformTime::Seconds();
5537   Объявляет — constexpr double UpdateTrimPeriod = 10.0;
5538   Объявляет — bool bTrimAllocations = CurrentTime - LastTrimTime > UpdateTrimPeriod;
5539   Если (bTrimAllocations)
5541     Записывает в PruningLevel значение EPruningLevel::Max
5542     Записывает в LastTrimTime значение CurrentTime
5565 Объявляет — FMapActiveTagsToAllocationGroupTrackingData LocalTrackings;
5566 Вызывает LocalTrackings.Reserve(1000)
5567 Перебор — for (FLLMThreadState* ThreadState : ThreadStates)
5569   Вызывает ThreadState->FetchAndClearTagSizes(LocalTrackings, AllocTypeAmounts, PruningLevel)
5580 Объявляет — TLLMSet<FActiveTags> ParentsToAdd;
5581 Перебор — for (TPair<FActiveTags, FAllocationGroupTrackingData>& LocalTrackingPair : LocalTrackings)
5583   Объявляет — const FActiveTags& ActiveTags = LocalTrackingPair.Key;
5584   Объявляет — FAllocationGroupTrackingData& LocalTracking = LocalTrackingPair.Value;
5586   Вызывает LLMCheck(LocalTracking.IsInitialized() && LocalTracking.GetGroup() != nullptr)
5588   Объявляет — const FTagData* ParentSystemsTag = ActiveTags.GetSystemsTagData()->GetParent();
5589   Если (!ParentSystemsTag)
5591     Переходит к следующей итерации — continue;
5593   Объявляет — FActiveTags ParentTags = ActiveTags;
5594   Вызывает ParentTags.SetSystemsTagData(ParentSystemsTag)
5595   Если (LocalTrackings.Contains(ParentTags))
5597     Переходит к следующей итерации — continue;
5600   Если (ParentsToAdd.IsEmpty())
5602     Вызывает ParentsToAdd.Reserve(100)
5604   Вызывает ParentsToAdd.Add(ParentTags)
5609 Объявляет — TLLMSet<FActiveTags> ParentsToAddUnderWriteLock;
5611 Объявляет — UE::TSharedLock ReadScopeLock(LLMRef.AllocationGroupsMutex);
5612 Перебор — for (const FActiveTags& DirectParentTags : ParentsToAdd)
5614   Объявляет — FAllocationGroupTrackingData* AncestorTracking = &LocalTrackings.FindOrAdd(DirectParentTags);
5615   Если (AncestorTracking->IsInitialized())
5617     Переходит к следующей итерации — continue;
5620   Объявляет — FActiveTags AncestorTags = DirectParentTags;
5621   Цикл — for (;;)
5623     Объявляет — FAllocationGroup** AncestorGroupPtr = LLMRef.ActiveTagsToAllocationGroup->Find(AncestorTags);
5624     Если (!AncestorGroupPtr)
5626       Если (ParentsToAddUnderWriteLock.IsEmpty())
5628         Вызывает ParentsToAddUnderWriteLock.Reserve(100)
5630       Вызывает ParentsToAddUnderWriteLock.Add(AncestorTags)
5631       Выходит из ближайшего цикла или switch — break;
5633     Объявляет — FAllocationGroup* AncestorGroup = *AncestorGroupPtr;
5635     Вызывает AncestorTracking->ConditionalInitialize(AncestorGroup)
5636     Объявляет — const FTagData* AncestorSystemsTag = AncestorTags.GetSystemsTagData()->GetParent();
5637     Если (!AncestorSystemsTag)
5639       Выходит из ближайшего цикла или switch — break;
5642     Вызывает AncestorTags.SetSystemsTagData(AncestorSystemsTag)
5643     Записывает в AncestorTracking значение &LocalTrackings.FindOrAdd(AncestorTags)
5644     Если (AncestorTracking->IsInitialized())
5646       Выходит из ближайшего цикла или switch — break;
5655 Объявляет — UE::TUniqueLock WriteScopeLock(LLMRef.AllocationGroupsMutex);
5656 Перебор — for (const FActiveTags& DirectParentTags : ParentsToAddUnderWriteLock)
5658   Объявляет — FAllocationGroupTrackingData* AncestorTracking = &LocalTrackings.FindOrAdd(DirectParentTags);
5659   Если (AncestorTracking->IsInitialized())
5661     Переходит к следующей итерации — continue;
5664   Объявляет — FActiveTags AncestorTags = DirectParentTags;
5665   Цикл — for (;;)
5667     Объявляет — FAllocationGroup* AncestorGroup = LLMRef.FindOrAddAllocationGroup(AncestorTags);
5669     Вызывает AncestorTracking->ConditionalInitialize(AncestorGroup)
5670     Объявляет — const FTagData* AncestorSystemsTag = AncestorTags.GetSystemsTagData()->GetParent();
5671     Если (!AncestorSystemsTag)
5673       Выходит из ближайшего цикла или switch — break;
5676     Вызывает AncestorTags.SetSystemsTagData(AncestorSystemsTag)
5677     Записывает в AncestorTracking значение &LocalTrackings.FindOrAdd(AncestorTags)
5678     Если (AncestorTracking->IsInitialized())
5680       Выходит из ближайшего цикла или switch — break;
5691 Вызывает LocalTrackings.KeySort([](const FActiveTags& A, const FActiveTags& B) { return A.GetSystemsTagData()->GetIndex() > B.GetSystemsTagData()->GetIndex(); })
5698 Перебор — for (TPair<FActiveTags, FAllocationGroupTrackingData>& LocalTrackingPair : LocalTrackings)
5700   Объявляет — const FActiveTags& ActiveTags = LocalTrackingPair.Key;
5701   Объявляет — FAllocationGroupTrackingData& LocalTracking = LocalTrackingPair.Value;
5705   Вызывает LLMCheck(LocalTracking.IsInitialized())
5706   Вызывает LLMCheck(LocalTracking.GetGroup() != nullptr)
5707   Вызывает FetchAndClearTagSizes_UpdateGroupAllocs(*LocalTracking.GetGroup(), LocalTracking, PruningLevel)
5709   Если (LocalTracking.GetSize() == 0 && LocalTracking.GetActiveAllocs() == 0)
5711     Переходит к следующей итерации — continue;
5714   Объявляет — const FTagData* ParentSystemsTag = ActiveTags.GetSystemsTagData()->GetParent();
5715   Если (!ParentSystemsTag)
5717     Переходит к следующей итерации — continue;
5720   Объявляет — FActiveTags ParentTags = ActiveTags;
5721   Вызывает ParentTags.SetSystemsTagData(ParentSystemsTag)
5722   Объявляет — FAllocationGroupTrackingData* ParentTracking = LocalTrackings.Find(ParentTags);
5724   Вызывает LLMCheck(ParentTracking && ParentTracking->IsInitialized())
5733   Вызывает ParentTracking->GetGroup()->ResetUpdatesSinceLastReference()
5734   Вызывает ParentTracking->TrackAllocOrFree(LocalTracking.GetSize(), LocalTracking.GetActiveAllocs())
5737 Если (PruningLevel > EPruningLevel::None)
5739   Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
5740     Если (PruningLevel >= EPruningLevel::Max)
5742       Вызывает AllocationMap.Trim()
5746   Если (this->Tracker == ELLMTracker::Default)
5749     Объявляет — TArray<FAllocationGroup*, FDefaultLLMAllocator> GroupsToFree;
5750     Цикл — for (auto GroupIter = LLMRef.AllocationGroupsUnreferencedSet->CreateIterator(); GroupIter; ++GroupIter)
5752       Объявляет — FAllocationGroup* Group = *GroupIter;
5753       Если (Group->IsReferenced())
5755         Вызывает GroupIter.RemoveCurrent()
5756         Переходит к следующей итерации — continue;
5758       Вызывает Group->IncrementUpdatesSinceLastReference()
5759       Если (Group->GetUpdatesSinceLastReference() >= PruneUpdatesForGroup)
5761         Вызывает GroupsToFree.Add(Group)
5762         Вызывает GroupIter.RemoveCurrent()
5763         Переходит к следующей итерации — continue;
5766     Если (!GroupsToFree.IsEmpty())
5768       Объявляет — UE::TUniqueLock WriteScopeLock(LLMRef.AllocationGroupsMutex);
5769       Перебор — for (FAllocationGroup* Group : GroupsToFree)
5775         Если (Group->IsReferenced())
5780           Переходит к следующей итерации — continue;
5786         Ветка препроцессора — #if LLM_ALLOW_NAMES_TAGS
5787           Вызывает LLMRef.ActiveTagsToAllocationGroup->Remove(Group->GetActiveTags())
5788           Вызывает Group->Reset()
5789           Вызывает LLMRef.AllocationGroupsFreeList->Add(Group)
5794     Если (PruningLevel >= EPruningLevel::Max)
5796       Объявляет — UE::TUniqueLock WriteScopeLock(LLMRef.AllocationGroupsMutex);
5797       Вызывает LLMRef.ActiveTagsToAllocationGroup->Shrink()
5798       Вызывает LLMRef.AllocationGroupsUnreferencedSet->Shrink()
5799       Вызывает LLMRef.AllocationGroupsFreeList->Shrink()
5801       Объявляет — UE::TUniqueLock WriteScopeLockGlobalIndex(LLMRef.AllocationGroupsIndexMutex);
5802       Вызывает LLMRef.AllocationGroups->Shrink()
```

<a id="sym-1192730"></a>

## UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes::__anon674257081502

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5692 · function

```
UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes::__anon674257081502(const FActiveTags& A, const FActiveTags& B)
```

Лямбда AST · строки 5692–5694

```
5691 Захват лямбды — []
5693 Возвращает A.GetSystemsTagData()->GetIndex() > B.GetSystemsTagData()->GetIndex()
```

<a id="sym-1192731"></a>

## UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes_UpdateGroupAllocs

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5809 · function

```
void UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes_UpdateGroupAllocs(FAllocationGroup & AllocationGroup,const FAllocationGroupTrackingData & TrackingData,EPruningLevel PruningLevel)
```

AST · строки 5809–5845

```
5812 Объявляет — int64 Size = TrackingData.GetSize();
5813 Вызывает AllocationGroup.AddSizeAndAllocReferences(this->Tracker, Size, TrackingData.GetActiveAllocs(), PruningLevel)
5815 Если (Size != 0)
5823   Объявляет — const FActiveTags& ActiveTags = AllocationGroup.GetActiveTags();
5824   Объявляет — int32 NumActiveTags = ActiveTags.Num();
5825   Объявляет — const FTagData* SystemsTag = ActiveTags.GetSystemsTagData();
5826   Вызывает LLMCheck(SystemsTag == ActiveTags[0])
5827   Обновляет TagSizes.FindOrAdd(SystemsTag).Size операцией += с Size
5828   Если (SystemsTag->GetParent() == nullptr)
5830     Цикл — for (int32 TagIndex = 1; TagIndex < NumActiveTags; ++TagIndex)
5832       Объявляет — const FTagData* NonHierarchicalTag = ActiveTags[TagIndex];
5833       Обновляет TagSizes.FindOrAdd(NonHierarchicalTag).Size операцией += с Size
5838 Если (PruningLevel > EPruningLevel::None)
5840   Если (!AllocationGroup.IsReferenced())
5842     Вызывает LLMRef.AllocationGroupsUnreferencedSet->Add(&AllocationGroup)
```

<a id="sym-1192732"></a>

## UE::LLMPrivate::FLLMTracker::UpdateThreads

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5847 · function

```
void UE::LLMPrivate::FLLMTracker::UpdateThreads()
```

AST · строки 5847–5879

```
5853 Вызывает PendingThreadStatesGuard.Lock()
5854 Объявляет — int32 ReservationSize = PendingThreadStates.Num();
5855 Если (ReservationSize > 0)
5860   Цикл — for (;;)
5862     Вызывает PendingThreadStatesGuard.Unlock()
5863     Вызывает ThreadStates.Reserve(ThreadStates.Num() + ReservationSize)
5864     Вызывает PendingThreadStatesGuard.Lock()
5866     Если (PendingThreadStates.Num() != ReservationSize)
5868       Записывает в ReservationSize значение PendingThreadStates.Num()
5869       Переходит к следующей итерации — continue;
5872     Вызывает ThreadStates.Append(PendingThreadStates)
5873     Вызывает PendingThreadStates.Reset()
5874     Выходит из ближайшего цикла или switch — break;
5877 Вызывает PendingThreadStatesGuard.Unlock()
```

<a id="sym-1192733"></a>

## UE::LLMPrivate::FLLMTracker::PublishStats

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5881 · function

```
void UE::LLMPrivate::FLLMTracker::PublishStats(UE::LLM::ESizeParams SizeParams)
```

AST · строки 5881–5917

```
5883 Если (OverrideTrackedTotalTagData)
5885   Вызывает SetMemoryStatByFName(OverrideTrackedTotalTagData->GetStatName(), TrackedTotal)
5886   Вызывает SetMemoryStatByFName(OverrideTrackedTotalTagData->GetSummaryStatName(), TrackedTotal)
5889 Если (OverrideUntaggedTagData)
5891   Объявляет — const FTagData* TagData = LLMRef.FindTagData(TagName_Untagged, ELLMTagSet::None);
5892   Объявляет — const FTrackerTagSizeData* AllocationData = TagData ? TagSizes.Find(TagData) : nullptr;
5893   Вызывает SetMemoryStatByFName(OverrideUntaggedTagData->GetStatName(), AllocationData ? AllocationData->GetSize(SizeParams) : 0)
5895   Вызывает SetMemoryStatByFName(OverrideUntaggedTagData->GetSummaryStatName(), AllocationData ? AllocationData->GetSize(SizeParams) : 0)
5899 Перебор — for (const TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
5901   Объявляет — const FTagData* TagData = It.Key;
5902   Если (!TagData->IsStatsReportable())
5904     Переходит к следующей итерации — continue;
5906   Если (OverrideUntaggedTagData && TagData->GetName() == TagName_Untagged)
5909     Переходит к следующей итерации — continue;
5911   Объявляет — const FTrackerTagSizeData& AllocationData = It.Value;
5912   Объявляет — int64 Amount = AllocationData.GetSize(SizeParams);
5914   Вызывает SetMemoryStatByFName(TagData->GetStatName(), Amount)
5915   Вызывает SetMemoryStatByFName(TagData->GetSummaryStatName(), Amount)
```

<a id="sym-1192734"></a>

## UE::LLMPrivate::PageLessThan

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5919 · function

```
bool UE::LLMPrivate::PageLessThan(const FForkedPageAllocation & LHS,const FForkedPageAllocation & RHS)
```

Результат определяет оператор < для левого операнда LHS.PageStart и правого операнда RHS.PageStart.

AST · строки 5919–5922

```
5921 Возвращает LHS.PageStart < RHS.PageStart
```

<a id="sym-1192735"></a>

## UE::LLMPrivate::PageFinder

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5923 · function

```
bool UE::LLMPrivate::PageFinder(const FForkedPageAllocation & LHS,const uint64 AddressRHS)
```

Результат определяет оператор < для левого операнда LHS.PageStart и правого операнда AddressRHS.

AST · строки 5923–5926

```
5925 Возвращает LHS.PageStart < AddressRHS
```

<a id="sym-1192736"></a>

## UE::LLMPrivate::FLLMTracker::DumpForkedAllocationInfo

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 5928 · function

```
bool UE::LLMPrivate::FLLMTracker::DumpForkedAllocationInfo()
```

AST · строки 5928–6215

```
5930 Ветка препроцессора — #if UE_ONLY_USE_PLATFORM_TRACKER
5931   Вызывает UE_LOGF(LogHAL, Error, "UE_ONLY_USE_PLATFORM_TRACKER=1 is defined so reading Allocations from LLM is not available.")
5932   Возвращает false
5933   Ветка препроцессора — #else
5936     Объявляет — TArray<FForkedPageAllocation> Pages;
5937     Если (FGenericPlatformMemory::GetForkedPageAllocationInfo(Pages) == false)
5940       Объявляет — FForkedPageAllocation& Page = Pages.Emplace_GetRef();
5941       Записывает в Page.PageStart значение 0
5942       Записывает в Page.PageEnd значение MAX_uint64
5943       Записывает в Page.SharedCleanKiB значение 1024 * 100
5944       Записывает в Page.SharedDirtyKiB значение 1024 * 110
5945       Записывает в Page.PrivateCleanKiB значение 1024 * 120
5946       Записывает в Page.PrivateDirtyKiB значение 1024 * 130
5949     Вызывает Algo::Sort(Pages, PageLessThan)
5951     Операция — enum EClassification { Class_Split, Class_Unreferenced, Class_Private, Class_Shared, Class_COUNT }
5960     Операция — struct FCounts { uint64 TotalAllocations = 0; uint64 CrossPageAllocationCount = 0; uint64 AllocCount[Class_COUNT] = {}; uint64 TotalBytes = 0; uint64 ByteCount[Class_COUNT] = {}; }
5972     Объявляет — TMap<const FTagData*, FCounts, FDefaultSetLLMAllocator> CountsPerTag;
5974     Объявляет — UE::TSharedLock Lock(LLMRef.TagDataMutex);
5975     Вызывает CountsPerTag.Reserve(LLMRef.TagDatas->Num())
5978     Операция — enum class EErrorType { NotInPagesList, InvalidAllocationGroup, InvalidSystemsTag, InvalidSize, ExtendedBeyondPages, }
5986     Операция — struct FErrorData { uint64 Ptr; EErrorType ErrorType; }
5991     Объявляет — TArray<FErrorData, FDefaultLLMAllocator> ErrorPtrs;
5992     Вызывает EnumerateAllocations([&Pages, &ErrorPtrs, &CountsPerTag](void* Ptr, int64 InSize, FAllocationGroup* AllocationGroup) { int FirstPageEqualOrAfterPtr = Algo::LowerBound(Pages, (uint64)Ptr, PageFinder); int ContainingAllocationIndex; if (FirstPageEqualOrAfterPtr < Pages.Num() && Pages[FirstPageEqualOrAfterPtr].PageStart == (uint64)Ptr) { ContainingAllocationIndex = FirstPageEqualOrAfterPtr; } else { ContainingAllocationIndex = FirstPageEqualOrAfterPtr - 1; } if (ContainingAllocationIndex < 0 || Pages[ContainingAllocationIndex].PageEnd <= (uint64)Ptr) { ErrorPtrs.Add({ (uint64)Ptr, EErrorType::NotInPagesList }); return; } if (AllocationGroup == nullptr) { ErrorPtrs.Add({ (uint64)Ptr, EErrorType::InvalidAllocationGroup }); return; } const FTagData* SystemsTag = AllocationGroup->GetActiveTags().GetSystemsTagData(); if (SystemsTag == nullptr) { ErrorPtrs.Add({ (uint64)Ptr, EErrorType::InvalidSystemsTag }); return; } if (InSize < 0) { ErrorPtrs.Add({ (uint64)Ptr, EErrorType::InvalidSize }); return; } // We unfortunately don't know exactly which of the details apply because we don't know which pages // in the allocation section are shared/unique etc, so we just keep some generalities. uint64 Size = static_cast<uint64>(InSize); // Number of page allocations for the ue allocation uint32 PageAllocationCount = 0; // Track the classification for each page allocation so we can try to classify the ue allocation uint32 SplitCount = 0; uint32 SharedCount = 0; uint32 PrivateCount = 0; uint32 UnreferencedCount = 0; // Walk the page allocations until we get them all if we aren't all in the same one.
			uint64 Remaining = Size;
			while (Remaining)
			{
				if (ContainingAllocationIndex >= Pages.Num())
				{
					ErrorPtrs.Add({ (uint64)Ptr, EErrorType::ExtendedBeyondPages });
					break;
				}

				PageAllocationCount++;
				FForkedPageAllocation& Page = Pages[ContainingAllocationIndex];

				uint64 PageKiB = (Page.PageEnd - Page.PageStart) / 1024;

				uint64 OffsetInPage = (uint64)Ptr - Page.PageStart;
				uint64 RemainingInPage = Page.PageEnd - (uint64)Ptr;

				uint64 AmountInThisPage = Remaining;
				if (AmountInThisPage > RemainingInPage)
				{
					AmountInThisPage = RemainingInPage;
				}

				uint64 SharedKiB = Page.SharedCleanKiB + Page.SharedDirtyKiB;
				uint64 PrivateKiB = Page.PrivateCleanKiB + Page.PrivateDirtyKiB;
				uint64 UnreferencedKiB = PageKiB - SharedKiB - PrivateKiB;

				// We can't classify the page if we have more than one of any. uint64 TypeCount = !!SharedKiB + !!PrivateKiB + !!UnreferencedKiB; bool bIsSplit = TypeCount > 1; if (bIsSplit) { // The page is split and we have no way to know which is ours. SplitCount++; } else if (SharedKiB) { SharedCount++; } else if (PrivateKiB) { PrivateCount++; } else { UnreferencedCount++; } Remaining -= AmountInThisPage; ContainingAllocationIndex++; } if (Remaining) { // We error'd out, ignore this allocation. return; } // Classify the allocation - is it entirely private, entirely shared, or what. uint64 ClassCount = !!SharedCount + !!PrivateCount + !!UnreferencedCount; EClassification AllocClass = Class_Split; if (ClassCount > 1) { AllocClass = Class_Split; } else if (SharedCount) { AllocClass = Class_Shared; } else if (PrivateCount) { AllocClass = Class_Private; } else { AllocClass = Class_Unreferenced; } // Associate the tag and the page stats. FCounts& Counts = CountsPerTag.FindOrAdd(SystemsTag); Counts.AllocCount[AllocClass]++; Counts.ByteCount[AllocClass] += Size; Counts.TotalAllocations++; Counts.TotalBytes += Size; if (PageAllocationCount > 1) { Counts.CrossPageAllocationCount++; } })
6129     Перебор — for (FErrorData& ErrorData : ErrorPtrs)
6131       Выбор ветви — switch (ErrorData.ErrorType)
6133         Ветка EErrorType::NotInPagesList
6134           Вызывает UE_LOGF(LogHAL, Error, "Can't find allocation 0x%llx in the pages list!", ErrorData.Ptr)
6135           Выходит из ближайшего цикла или switch — break;
6136         Ветка EErrorType::InvalidAllocationGroup
6137           Вызывает UE_LOGF(LogHAL, Error, "Allocation 0x%llx has a null AllocationGroup!", ErrorData.Ptr)
6138           Выходит из ближайшего цикла или switch — break;
6139         Ветка EErrorType::InvalidSystemsTag
6140           Вызывает UE_LOGF(LogHAL, Error, "Allocation 0x%llx has a null SystemsTag!", ErrorData.Ptr)
6141           Выходит из ближайшего цикла или switch — break;
6142         Ветка EErrorType::InvalidSize
6143           Вызывает UE_LOGF(LogHAL, Error, "Allocation 0x%llx has negative size!", ErrorData.Ptr)
6144           Выходит из ближайшего цикла или switch — break;
6145         Ветка EErrorType::ExtendedBeyondPages
6146           Вызывает UE_LOGF(LogHAL, Error, "Allocation 0x%llu extended beyond the pages!", ErrorData.Ptr)
6147           Выходит из ближайшего цикла или switch — break;
6151     Вызывает CountsPerTag.ValueSort([](const FCounts& A, const FCounts& B) { return A.TotalBytes > B.TotalBytes; })
6156     Объявляет — TArray<FString> Lines;
6157     Вызывает Lines.Reserve(CountsPerTag.Num() * 2 + 1)
6159     Вызывает Lines.Add(TEXT("Tag,SharedKib,PrivateKib,SplitKib,UnrefKib,TotalKib,SharedCount,PrivateCount,SplitCount,UnrefCount,TotalCount,CrossCount"))
6162     Перебор — for (const TPair<const FTagData*, FCounts>& P : CountsPerTag)
6164       Объявляет — FLowLevelAllocInfo AllocInfoPlaceholder;
6165       Объявляет — const FTagData* Tag = P.Key;
6166       Вызывает Lines.Add( FString::Printf(TEXT("%s,%llu,%llu,%llu,%llu,%llu,%llu,%llu,%llu,%llu,%llu,%llu"), *Tag->GetDisplayName().ToString(), P.Value.ByteCount[Class_Shared] / (1024), P.Value.ByteCount[Class_Private] / (1024), P.Value.ByteCount[Class_Split] / (1024), P.Value.ByteCount[Class_Unreferenced] / (1024), P.Value.TotalBytes / (1024), P.Value.AllocCount[Class_Shared], P.Value.AllocCount[Class_Private], P.Value.AllocCount[Class_Split], P.Value.AllocCount[Class_Unreferenced], P.Value.TotalAllocations, P.Value.CrossPageAllocationCount) )
6184     Объявляет — FString SavedDir = FPaths::ProjectSavedDir() / TEXT("LLM");
6186     Объявляет — uint16 ForkId = FForkProcessHelper::GetForkedChildProcessIndex();
6187     Объявляет — FString ForkString = ForkId == 0 ? FString("Parent") : FString::Printf(TEXT("Child%d"), ForkId);
6189     Объявляет — const TCHAR* TrackerString = TEXT("Default");
6190     Если (Tracker == ELLMTracker::Platform)
6192       Записывает в TrackerString значение TEXT("Platform")
6194     Операция — static_assert((int)ELLMTracker::Max == 2, "Add other tracker type strings here");
6196     Объявляет — FString FileName = FString::Printf(TEXT("LLM_PrivateShared_Tracker%s_%s"), TrackerString, *ForkString);
6198     Объявляет — FString UniqueFilename = SavedDir / FString::Printf(TEXT("%s.csv"), *FileName);
6199     Объявляет — uint32 Counter = 1;
6200     Цикл с условием — while (IFileManager::Get().FileSize(*UniqueFilename) >= 0)
6202       Записывает в UniqueFilename значение SavedDir / FString::Printf(TEXT("%s_%d.csv"), *FileName, Counter)
6203       Операция — Counter++
6206     Если (FFileHelper::SaveStringArrayToFile(Lines, *UniqueFilename) == false)
6208       Вызывает UE_LOGF(LogHAL, Error, "Failed to write LLM Private/Shared CSV file: %ls\n", *UniqueFilename)
6209       Возвращает false
6212     Вызывает UE_LOGF(LogHAL, Log, "Wrote LLM Private/Shared CSV file: %ls", *UniqueFilename)
6213     Возвращает true
```

<a id="sym-1192737"></a>

## UE::LLMPrivate::FLLMTracker::DumpTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6217 · function

```
bool UE::LLMPrivate::FLLMTracker::DumpTags()
```

AST · строки 6217–6273

```
6219 Объявляет — TArray<FString> Lines;
6222 Объявляет — UE::TSharedLock Lock(LLMRef.TagDataMutex);
6224 Объявляет — int32 NumTags = LLMRef.TagDatas->Num();
6225 Вызывает Lines.Reserve(NumTags + 1)
6227 Вызывает Lines.Add(TEXT("Index,Id,Name,DisplayName,Parent,StatName,SummaryStatName,ReferenceSource,EnumTag,bHasEnumTag,TagSet,bIsFinishConstructed,bIsReportable,bIsTraceReportable"))
6229 Перебор — for (FTagData* TagData : (*LLMRef.TagDatas))
6231   Вызывает Lines.Add( FString::Printf(TEXT("%d,0x%llX,%s,%s,%s,%s,%s,%s,%u,%s,%u,%s,%s,%s"), TagData->GetIndex(), uint64(TagData), *TagData->GetName().ToString(), *TagData->GetDisplayName().ToString(), TagData->IsParentConstructed() ? (TagData->GetParent() ? *FString::Printf(TEXT("0x%llX"), uint64(TagData->GetParent())) : TEXT("")) : *TagData->GetParentName().ToString(), *TagData->GetStatName().ToString(), *TagData->GetSummaryStatName().ToString(), ToString(TagData->GetReferenceSource()), uint32(TagData->GetEnumTag()), TagData->HasEnumTag() ? TEXT("true") : TEXT("false"), uint32(TagData->GetTagSet()), TagData->IsFinishConstructed() ? TEXT("true") : TEXT("false"), TagData->IsStatsReportable() ? TEXT("true") : TEXT("false"), TagData->IsTraceReportable() ? TEXT("true") : TEXT("false")) )
6253 Объявляет — FString SavedDir = UE::LLM::GetLLMProfilingDir();
6255 Объявляет — FString FileName("LLM_Tags");
6257 Объявляет — FString UniqueFilename = SavedDir / FString::Printf(TEXT("%s.csv"), *FileName);
6258 Объявляет — uint32 Counter = 1;
6259 Цикл с условием — while (IFileManager::Get().FileSize(*UniqueFilename) >= 0)
6261   Записывает в UniqueFilename значение SavedDir / FString::Printf(TEXT("%s_%d.csv"), *FileName, Counter)
6262   Операция — Counter++
6265 Если (FFileHelper::SaveStringArrayToFile(Lines, *UniqueFilename) == false)
6267   Вызывает UE_LOGF(LogHAL, Error, "Failed to write LLM Tags CSV file: %ls\n", *UniqueFilename)
6268   Возвращает false
6271 Вызывает UE_LOGF(LogHAL, Log, "Wrote LLM Tags CSV file: %ls", *UniqueFilename)
6272 Возвращает true
```

<a id="sym-1192738"></a>

## UE::LLMPrivate::FLLMTracker::PublishCsv

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6275 · function

```
void UE::LLMPrivate::FLLMTracker::PublishCsv(UE::LLM::ESizeParams SizeParams)
```

AST · строки 6275–6278

```
6277 Вызывает CsvWriter.Publish(LLMRef, TagSizes, OverrideTrackedTotalTagData, OverrideUntaggedTagData, GetTrackedTotal(SizeParams), SizeParams)
```

<a id="sym-1192739"></a>

## UE::LLMPrivate::FLLMTracker::PublishTrace

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6280 · function

```
void UE::LLMPrivate::FLLMTracker::PublishTrace(UE::LLM::ESizeParams SizeParams)
```

AST · строки 6280–6286

```
6283 Вызывает EnumRemoveFlags(SizeParams, UE::LLM::ESizeParams::RelativeToSnapshot)
6285 Вызывает TraceWriter.Publish(LLMRef, TagSizes, OverrideTrackedTotalTagData, OverrideUntaggedTagData, GetTrackedTotal(SizeParams), SizeParams)
```

<a id="sym-1192740"></a>

## UE::LLMPrivate::FLLMTracker::PublishCsvProfiler

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6288 · function

```
void UE::LLMPrivate::FLLMTracker::PublishCsvProfiler(UE::LLM::ESizeParams SizeParams)
```

AST · строки 6288–6291

```
6290 Вызывает CsvProfilerWriter.Publish(LLMRef, TagSizes, OverrideTrackedTotalTagData, OverrideUntaggedTagData, GetTrackedTotal(SizeParams), SizeParams)
```

<a id="sym-1192741"></a>

## UE::LLMPrivate::FLLMTracker::OnTagsResorted

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6293 · function

```
void UE::LLMPrivate::FLLMTracker::OnTagsResorted(FTagDataArray & OldTagDatas)
```

AST · строки 6293–6297

```
6294 Пустое тело функции.
```

<a id="sym-1192742"></a>

## UE::LLMPrivate::FLLMTracker::LockAllThreadsSharedData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6299 · function

```
void UE::LLMPrivate::FLLMTracker::LockAllThreadsSharedData(bool bLock)
```

AST · строки 6299–6316

```
6301 Если (bLock)
6303   Вызывает UpdateThreads()
6304   Вызывает PendingThreadStatesGuard.Lock()
6307 Перебор — for (FLLMThreadState* ThreadState : ThreadStates)
6309   Вызывает ThreadState->LockSharedData(bLock)
6312 Если (!bLock)
6314   Вызывает PendingThreadStatesGuard.Unlock()
```

<a id="sym-1192743"></a>

## UE::LLMPrivate::FLLMTracker::BeginActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6318 · function

```
void UE::LLMPrivate::FLLMTracker::BeginActiveSetsChange(TArray<TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator>,FDefaultLLMAllocator> & ThreadStateAllocationGroupTrackingDatas)
```

AST · строки 6318–6327

```
6321 Вызывает ThreadStateAllocationGroupTrackingDatas.SetNum(ThreadStates.Num())
6322 Цикл — for (int32 Index = 0; Index < ThreadStates.Num(); ++Index)
6324   Объявляет — FLLMThreadState* ThreadState = ThreadStates[Index];
6325   Вызывает ThreadState->BeginActiveSetsChange(ThreadStateAllocationGroupTrackingDatas[Index])
```

<a id="sym-1192744"></a>

## UE::LLMPrivate::FLLMTracker::EndActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6329 · function

```
void UE::LLMPrivate::FLLMTracker::EndActiveSetsChange(const FActiveTags & NewDefaults,TArray<TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator>,FDefaultLLMAllocator> & ThreadStateAllocationGroupTrackingDatas)
```

AST · строки 6329–6338

```
6332 Вызывает ThreadStateAllocationGroupTrackingDatas.SetNum(ThreadStates.Num())
6333 Цикл — for (int32 Index = 0; Index < ThreadStates.Num(); ++Index)
6335   Объявляет — FLLMThreadState* ThreadState = ThreadStates[Index];
6336   Вызывает ThreadState->EndActiveSetsChange(NewDefaults, ThreadStateAllocationGroupTrackingDatas[Index])
```

<a id="sym-1192745"></a>

## UE::LLMPrivate::FLLMTracker::GetActiveTagData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6340 · function

```
const FTagData * UE::LLMPrivate::FLLMTracker::GetActiveTagData(ELLMTagSet TagSet)
```

AST · строки 6340–6344

```
6342 Объявляет — FLLMThreadState* State = GetOrCreateState();
6343 Возвращает State->GetTopTag(TagSet)
```

<a id="sym-1192746"></a>

## UE::LLMPrivate::FLLMTracker::GetTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6346 · function

```
TArray<const FTagData * > UE::LLMPrivate::FLLMTracker::GetTagDatas(ELLMTagSet TagSet)
```

AST · строки 6346–6354

```
6348 Объявляет — TArray<const FTagData*> FoundTagDatas;
6349 Вызывает TagSizes.GetKeys(FoundTagDatas)
6351 Возвращает FoundTagDatas.FilterByPredicate([TagSet](const FTagData* InTagData) { return InTagData != nullptr && InTagData->GetTagSet() == TagSet; })
```

<a id="sym-1192747"></a>

## UE::LLMPrivate::FLLMTracker::GetTagDatas::__anon674257081602

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6351 · function

```
UE::LLMPrivate::FLLMTracker::GetTagDatas::__anon674257081602(const FTagData* InTagData)
```

Лямбда AST · строки 6351–6353

```
6351 Захват лямбды — [TagSet]
6352 Возвращает InTagData != nullptr && InTagData->GetTagSet() == TagSet
```

<a id="sym-1192748"></a>

## UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmount

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6356 · function

```
void UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmount(TMap<FName,uint64> & OutTagsNamesWithAmount,ELLMTagSet TagSet)
```

AST · строки 6356–6367

```
6359 Перебор — for (const TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
6361   Объявляет — const FTagData* TagData = It.Key;
6362   Если (TagData->GetTagSet() == TagSet)
6364     Вызывает OutTagsNamesWithAmount.Add(TagData->GetName(), It.Value.GetSize(UE::LLM::ESizeParams::Default))
```

<a id="sym-1192749"></a>

## UE::LLMPrivate::FLLMGlobals::GetIndexInFActiveTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6369 · function

```
int32 UE::LLMPrivate::FLLMGlobals::GetIndexInFActiveTags(ELLMTagSet TagSet)
```

AST · строки 6369–6392

```
6371 Объявляет — int32 Index = 0;
6372 Цикл — for (int32 TagSetIndex = 0; TagSetIndex < static_cast<uint8>(ELLMTagSet::Max); ++TagSetIndex)
6374   Объявляет — ELLMTagSet IterTagSet = static_cast<ELLMTagSet>(TagSetIndex);
6375   Если (IterTagSet == TagSet)
6377     Если (!ActiveSets[TagSetIndex])
6379       Возвращает -1
6381     Иначе
6383       Возвращает Index
6386   Если (ActiveSets[TagSetIndex])
6388     Операция — ++Index
6391 Возвращает -1
```

<a id="sym-1192750"></a>

## UE::LLMPrivate::FLLMTracker::EnumerateAllocations

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6394 · function

```
void UE::LLMPrivate::FLLMTracker::EnumerateAllocations(TFunctionRef<void (void * Ptr,int64 Size,FAllocationGroup * Group)> Callback)
```

AST · строки 6394–6433

```
6396 Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
6409   Объявляет — TArray<FAllocationGroup*, FDefaultLLMAllocator> AllocationGroupCached;
6411   Объявляет — UE::TSharedLock Lock(LLMRef.AllocationGroupsIndexMutex);
6412   Записывает в AllocationGroupCached значение *LLMRef.AllocationGroups
6415   Вызывает AllocationMap.LockAll()
6416   Перебор — for (const FLLMAllocMap::FTuple& Tuple : AllocationMap)
6418     Объявляет — void* Ptr = Tuple.Key.GetPointer();
6419     Объявляет — int64 SizeLow = static_cast<int64>(Tuple.Value1);
6420     Объявляет — int64 SizeHigh = Tuple.Key.GetExtraData();
6421     Объявляет — int64 Size = (SizeHigh << 32ull) | SizeLow;
6422     Объявляет — const FLLMTracker::FLowLevelAllocInfo& Info = Tuple.Value2;
6423     Объявляет — FAllocationGroup* AllocationGroup = nullptr;
6424     Объявляет — int32 CompressedTagIndex = Info.GetCompressedTag();
6425     Если (AllocationGroupCached.IsValidIndex(CompressedTagIndex))
6427       Записывает в AllocationGroup значение AllocationGroupCached[CompressedTagIndex]
6429     Вызывает Callback(Ptr, Size, AllocationGroup)
6431   Вызывает AllocationMap.UnlockAll()
```

<a id="sym-1192751"></a>

## UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmountFiltered

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6435 · function

```
void UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmountFiltered(TMap<FName,uint64> & OutTagsNamesWithAmount,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters)
```

AST · строки 6435–6510

```
6440 Ветка препроцессора — #if UE_ONLY_USE_PLATFORM_TRACKER
6441   Завершает вызов без значения
6442   Ветка препроцессора — #else // !UE_ONLY_USE_PLATFORM_TRACKER
6444     Объявляет — int32 IndexInActiveTags = LLMRef.GetIndexInFActiveTags(TagSet);
6445     Если (IndexInActiveTags == -1)
6447       Завершает вызов без значения
6450     Объявляет — TArray<int32> IndexOfFiltersInActiveTags;
6451     Вызывает IndexOfFiltersInActiveTags.SetNum(Filters.Num())
6452     Цикл — for (int32 FilterIndex = 0; FilterIndex < Filters.Num(); ++FilterIndex)
6454       Записывает в IndexOfFiltersInActiveTags[FilterIndex] значение LLMRef.GetIndexInFActiveTags(Filters[FilterIndex].TagSet)
6457     Объявляет — TMap<const FTagData*, int64, FDefaultSetLLMAllocator> Results;
6459     Объявляет — UE::TSharedLock Lock(LLMRef.TagDataMutex);
6460     Вызывает Results.Reserve(LLMRef.TagDatas->Num())
6463     Вызывает EnumerateAllocations( [&Filters, &IndexOfFiltersInActiveTags, IndexInActiveTags, &Results] (void* Ptr, int64 Size, FAllocationGroup* AllocationGroup) { if (!AllocationGroup) { return; } if (Size == 0) { return; } bool bIncludeAllocation = true; for (int32 FilterIndex = 0; FilterIndex < Filters.Num(); ++FilterIndex) { const FLLMTagSetAllocationFilter& Filter = Filters[FilterIndex]; int32 IndexOfFilterInActiveTags = IndexOfFiltersInActiveTags[FilterIndex]; const FTagData* Data = nullptr; if (IndexOfFilterInActiveTags != -1) { Data = AllocationGroup->GetActiveTags()[IndexOfFilterInActiveTags]; } if (!Data || Data->GetName() != Filter.Name) { bIncludeAllocation = false; break; } } if (bIncludeAllocation) { const FTagData* Data = AllocationGroup->GetActiveTags()[IndexInActiveTags]; if (Data) { Results.FindOrAdd(Data) += Size; } } })
6504     Перебор — for (const TPair<const FTagData*, int64>& Pair : Results)
6506       Вызывает check(Pair.Value != 0)
6507       Обновляет OutTagsNamesWithAmount.FindOrAdd(Pair.Key->GetName(), 0) операцией += с Pair.Value
```

<a id="sym-1192752"></a>

## UE::LLMPrivate::FLLMTracker::FindTagsForPtr

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6512 · function

```
bool UE::LLMPrivate::FLLMTracker::FindTagsForPtr(FInPtr InPtr,TArray<const FTagData *,TInlineAllocator<static_cast<int32> (ELLMTagSet::Max)>> & OutTags) const
```

AST · строки 6512–6548

```
6514 Ветка препроцессора — #if !UE_ONLY_USE_PLATFORM_TRACKER
6515   Объявляет — uint32 Size;
6516   Объявляет — FLowLevelAllocInfo AllocInfoPtr;
6517   Объявляет — PointerKey FoundKey = AllocationMap.Find(PointerKey(InPtr), Size, AllocInfoPtr);
6518   Если (!FoundKey)
6520     Возвращает false
6522   Объявляет — FAllocationGroup* AllocationGroup = AllocInfoPtr.GetGroup(LLMRef);
6523   Если (!AllocationGroup)
6525     Возвращает false
6527   Объявляет — const FActiveTags& ActiveTags = AllocationGroup->GetActiveTags();
6529   Вызывает OutTags.SetNumUninitialized(static_cast<int32>(ELLMTagSet::Max))
6530   Объявляет — int32 IndexInActiveTags = 0;
6531   Цикл — for (int32 TagSetAsInteger = 0; TagSetAsInteger < static_cast<int32>(ELLMTagSet::Max); TagSetAsInteger++)
6533     Если (LLMRef.ActiveSets[TagSetAsInteger])
6535       Записывает в OutTags[TagSetAsInteger] значение ActiveTags[IndexInActiveTags]
6536       Операция — ++IndexInActiveTags
6538     Иначе
6540       Записывает в OutTags[TagSetAsInteger] значение nullptr
6544   Возвращает true
6545   Ветка препроцессора — #else
6546     Возвращает false
```

<a id="sym-1192753"></a>

## UE::LLMPrivate::FLLMTracker::GetTagAmount

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6550 · function

```
int64 UE::LLMPrivate::FLLMTracker::GetTagAmount(const FTagData * TagData,UE::LLM::ESizeParams SizeParams) const
```

AST · строки 6550–6561

```
6552 Объявляет — const FTrackerTagSizeData* AllocationData = TagSizes.Find(TagData);
6553 Если (AllocationData)
6555   Возвращает AllocationData->GetSize(SizeParams)
6557 Иначе
6559   Возвращает 0
```

<a id="sym-1192754"></a>

## UE::LLMPrivate::FLLMTracker::SetTagAmountExternal

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6563 · function

```
void UE::LLMPrivate::FLLMTracker::SetTagAmountExternal(const FTagData * TagData,int64 Amount,bool bAddToTotal)
```

AST · строки 6563–6569

```
6565 Объявляет — FTrackerTagSizeData& AllocationData = TagSizes.FindOrAdd(TagData);
6566 Записывает в AllocationData.bExternalValid значение true
6567 Записывает в AllocationData.bExternalAddToTotal значение bAddToTotal
6568 Записывает в AllocationData.ExternalAmount значение Amount
```

<a id="sym-1192755"></a>

## UE::LLMPrivate::FLLMTracker::SetTagAmountInUpdate

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6571 · function

```
void UE::LLMPrivate::FLLMTracker::SetTagAmountInUpdate(const FTagData * TagData,int64 Amount,bool bAddToTotal)
```

AST · строки 6571–6582

```
6573 Объявляет — FTrackerTagSizeData& AllocationData = TagSizes.FindOrAdd(TagData);
6574 Если (bAddToTotal)
6576   Вызывает FPlatformAtomics::InterlockedAdd(&TrackedTotal, Amount - AllocationData.Size)
6578 Записывает в AllocationData.Size значение Amount
6579 Ветка препроцессора — #if LLM_ENABLED_TRACK_PEAK_MEMORY
6580   Записывает в AllocationData.PeakSize значение FMath::Max(AllocationData.PeakSize, AllocationData.Size)
```

<a id="sym-1192756"></a>

## UE::LLMPrivate::FLLMTracker::GetAllocTypeAmount

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6584 · function

```
int64 UE::LLMPrivate::FLLMTracker::GetAllocTypeAmount(ELLMAllocType AllocType)
```

AST · строки 6584–6587

```
6586 Возвращает AllocTypeAmounts[static_cast<int32>(AllocType)]
```

<a id="sym-1192757"></a>

## UE::LLMPrivate::FLLMThreadState::FLLMThreadState

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6589 · function

```
UE::LLMPrivate::FLLMThreadState::FLLMThreadState()
```

AST · строки 6589–6600

```
6591 Цикл — for (int32 Index = 0; Index < static_cast<int32>(ELLMAllocType::Count); ++Index)
6593   Записывает в PausedCounter[Index] значение 0
6599 Вызывает ClearAllocTypeAmounts()
```

<a id="sym-1192758"></a>

## UE::LLMPrivate::FLLMThreadState::~FLLMThreadState

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6602 · function

```
UE::LLMPrivate::FLLMThreadState::~FLLMThreadState()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6602–6605

```
6604 Вызывает Clear()
```

<a id="sym-1192759"></a>

## UE::LLMPrivate::FLLMThreadState::Clear

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6607 · function

```
void UE::LLMPrivate::FLLMThreadState::Clear()
```

AST · строки 6607–6621

```
6609 Объявляет — UE::TUniqueLock ScopeLockAllocationGroups(ThreadAllocationGroupsMutex);
6611 Цикл — for (int32 TagSetAsInteger = 0; TagSetAsInteger < static_cast<int32>(ELLMTagSet::Max); TagSetAsInteger++)
6613   Вызывает TagStack[TagSetAsInteger].Empty()
6615 Перебор — for (TPair<FActiveTags, FAllocationGroupTrackingData>& Pair : ActiveTagsToTrackingData)
6617   Вызывает Pair.Value.ConditionalReset(true /* bReferenceTrack */)
6619 Вызывает ActiveTagsToTrackingData.Empty()
6620 Вызывает ClearAllocTypeAmounts()
```

<a id="sym-1192760"></a>

## UE::LLMPrivate::FLLMThreadState::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6623 · function

```
void UE::LLMPrivate::FLLMThreadState::PushTag(const FTagData * TagData,ELLMTagSet TagSet)
```

AST · строки 6623–6626

```
6625 Вызывает TagStack[static_cast<int32>(TagSet)].Add(TagData)
```

<a id="sym-1192761"></a>

## UE::LLMPrivate::FLLMThreadState::PopTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6628 · function

```
void UE::LLMPrivate::FLLMThreadState::PopTag(ELLMTagSet TagSet)
```

AST · строки 6628–6633

```
6630 Вызывает LLMCheckf(TagStack[static_cast<int32>(TagSet)].Num() > 0, TEXT("Called FLLMThreadState::PopTag without a matching Push (stack was empty on pop)"))
6632 Вызывает TagStack[static_cast<int32>(TagSet)].Pop(EAllowShrinking::No)
```

<a id="sym-1192762"></a>

## UE::LLMPrivate::FLLMThreadState::GetTopTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6635 · function

```
const FTagData * UE::LLMPrivate::FLLMThreadState::GetTopTag(ELLMTagSet TagSet) const
```

AST · строки 6635–6643

```
6637 Если (TagStack[static_cast<int32>(TagSet)].Num() == 0)
6639   Возвращает nullptr
6642 Возвращает TagStack[static_cast<int32>(TagSet)].Last()
```

<a id="sym-1192763"></a>

## UE::LLMPrivate::FLLMThreadState::BeginActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6645 · function

```
void UE::LLMPrivate::FLLMThreadState::BeginActiveSetsChange(TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator> & AllocationGroupTrackingDatas)
```

AST · строки 6645–6654

```
6648 Вызывает AllocationGroupTrackingDatas.Empty(ActiveTagsToTrackingData.Num())
6649 Перебор — for (TPair<FActiveTags, FAllocationGroupTrackingData>& Pair : ActiveTagsToTrackingData)
6651   Вызывает AllocationGroupTrackingDatas.Add(MoveTemp(Pair.Value))
6653 Вызывает ActiveTagsToTrackingData.Empty()
```

<a id="sym-1192764"></a>

## UE::LLMPrivate::FLLMThreadState::EndActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6656 · function

```
void UE::LLMPrivate::FLLMThreadState::EndActiveSetsChange(const FActiveTags & NewDefaults,TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator> & AllocationGroupTrackingDatas)
```

AST · строки 6656–6665

```
6659 Вызывает ActiveTagsToTrackingData.Reserve(AllocationGroupTrackingDatas.Num())
6660 Перебор — for (FAllocationGroupTrackingData& TrackingData : AllocationGroupTrackingDatas)
6662   Объявляет — FAllocationGroup* Group = TrackingData.GetGroup();
6663   Вызывает ActiveTagsToTrackingData.Add(Group->GetActiveTags(), MoveTemp(TrackingData))
```

<a id="sym-1192765"></a>

## UE::LLMPrivate::FLLMThreadState::GetActiveTags

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6667 · function

```
FActiveTags UE::LLMPrivate::FLLMThreadState::GetActiveTags(FLLMGlobals & LLMRef) const
```

AST · строки 6667–6699

```
6671 Объявляет — FActiveTags Result;
6672 Объявляет — uint8 IndexInActiveTags = 0;
6673 Цикл — for (uint8 TagSetIndex = 0; TagSetIndex < static_cast<uint8>(ELLMTagSet::Max); ++TagSetIndex)
6675   Объявляет — ELLMTagSet TagSet = static_cast<ELLMTagSet>(TagSetIndex);
6676   Если (!LLMRef.ActiveSets[TagSetIndex])
6678     Переходит к следующей итерации — continue;
6681   Объявляет — const FTagData* TagData = GetTopTag(TagSet);
6682   Если (TagData == nullptr)
6684     Записывает в TagData значение LLMRef.FindOrAddDefaultTagData(TagSet)
6687   Ветка препроцессора — #if !LLM_ALLOW_NAMES_TAGS
6688     Если (TagSet == ELLMTagSet::None)
6691       Записывает в TagData значение TagData->GetContainingEnumTagData()
6695   Записывает в Result[IndexInActiveTags] значение TagData
6696   Операция — ++IndexInActiveTags
6698 Возвращает Result
```

<a id="sym-1192766"></a>

## UE::LLMPrivate::FLLMThreadState::FindOrAddTrackingData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6701 · function

```
FAllocationGroupTrackingData & UE::LLMPrivate::FLLMThreadState::FindOrAddTrackingData(const FActiveTags & ActiveTags,FAllocationGroup * AllocationGroup)
```

Границы Ctags · строки 6701–6707

```
6704 Объявляет — FAllocationGroupTrackingData& TrackingData = ActiveTagsToTrackingData.FindOrAdd(ActiveTags);
6705 Вызывает TrackingData.ConditionalInitialize(AllocationGroup, true /* bReferenceTrack */)
6706 Возвращает TrackingData
```

<a id="sym-1192767"></a>

## UE::LLMPrivate::FLLMThreadState::TrackAllocation

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6709 · function

```
void UE::LLMPrivate::FLLMThreadState::TrackAllocation(const void * Ptr,int64 Size,FLLMGlobals & LLMRef,ELLMTracker Tracker,ELLMAllocType AllocType,bool bTrackInMemPro,FAllocationGroup * & OutGroup)
```

AST · строки 6709–6764

```
6712 Объявляет — FActiveTags ActiveTags = GetActiveTags(LLMRef);
6714 Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6716 Обновляет AllocTypeAmounts[static_cast<int32>(AllocType)] операцией += с Size
6718 Объявляет — const FTagData* SystemsTagData = ActiveTags.GetSystemsTagData();
6719 Объявляет — ELLMTag EnumTag = SystemsTagData ? SystemsTagData->GetContainingEnum() : ELLMTag(0);
6720 Если (Tracker == ELLMTracker::Default)
6722   Вызывает FPlatformMemory::OnLowLevelMemory_Alloc(Ptr, static_cast<uint64>(Size), static_cast<uint64>(EnumTag))
6724 Ветка препроцессора — #if MEMPRO_ENABLED
6725   Если (FMemProProfiler::IsTrackingTag(EnumTag) && bTrackInMemPro)
6727     Вызывает MEMPRO_TRACK_ALLOC(const_cast<void*>(Ptr), static_cast<size_t>(Size))
6731 Объявляет — FAllocationGroupTrackingData* TrackingData = ActiveTagsToTrackingData.Find(ActiveTags);
6732 Если (TrackingData)
6734   Вызывает TrackingData->TrackAllocOrFree(Size, 1)
6735   Записывает в OutGroup значение TrackingData->GetGroup()
6736   Завершает вызов без значения
6741 Объявляет — UE::TSharedLock ReadScopeLockGlobal(LLMRef.AllocationGroupsMutex);
6742 Объявляет — FAllocationGroup** AllocationGroup = LLMRef.ActiveTagsToAllocationGroup->Find(ActiveTags);
6743 Если (AllocationGroup)
6745   Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6746   Объявляет — FAllocationGroupTrackingData& TrackingData = FindOrAddTrackingData(ActiveTags, *AllocationGroup);
6747   Вызывает TrackingData.TrackAllocOrFree(Size, 1)
6748   Записывает в OutGroup значение *AllocationGroup
6749   Завершает вызов без значения
6754 Объявляет — UE::TUniqueLock WriteScopeLockGlobal(LLMRef.AllocationGroupsMutex);
6755 Объявляет — FAllocationGroup* AllocationGroup = LLMRef.FindOrAddAllocationGroup(ActiveTags);
6757 Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6758 Объявляет — FAllocationGroupTrackingData& TrackingData = FindOrAddTrackingData(ActiveTags, AllocationGroup);
6759 Вызывает TrackingData.TrackAllocOrFree(Size, 1)
6760 Записывает в OutGroup значение AllocationGroup
6761 Завершает вызов без значения
```

<a id="sym-1192768"></a>

## UE::LLMPrivate::FLLMThreadState::TrackFree

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6766 · function

```
void UE::LLMPrivate::FLLMThreadState::TrackFree(const void * Ptr,int64 Size,ELLMTracker Tracker,ELLMAllocType AllocType,FAllocationGroup * AllocationGroup,bool bTrackInMemPro)
```

AST · строки 6766–6813

```
6770 Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6772 Обновляет AllocTypeAmounts[static_cast<int32>(AllocType)] операцией -= с Size
6774 Объявляет — ELLMTag EnumTag = ELLMTag(0);
6775 Если (AllocationGroup)
6777   Записывает в EnumTag значение AllocationGroup->GetActiveTags().GetSystemsTagData()->GetContainingEnum()
6779 Если (Tracker == ELLMTracker::Default)
6781   Вызывает FPlatformMemory::OnLowLevelMemory_Free(Ptr, static_cast<uint64>(Size), static_cast<uint64>(EnumTag))
6784 Ветка препроцессора — #if MEMPRO_ENABLED
6785   Если (FMemProProfiler::IsTrackingTag(EnumTag) && bTrackInMemPro)
6787     Вызывает MEMPRO_TRACK_FREE(const_cast<void*>(Ptr))
6791 Если (!AllocationGroup)
6793   Завершает вызов без значения
6796 Объявляет — const FActiveTags& ActiveTags = AllocationGroup->GetActiveTags();
6797 Объявляет — FAllocationGroupTrackingData* TrackingData = ActiveTagsToTrackingData.Find(ActiveTags);
6798 Если (TrackingData)
6800   Вызывает TrackingData->TrackAllocOrFree(-Size, -1)
6801   Завершает вызов без значения
6806 Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6807 Объявляет — const FActiveTags& ActiveTags = AllocationGroup->GetActiveTags();
6808 Объявляет — FAllocationGroupTrackingData& TrackingData = FindOrAddTrackingData(ActiveTags, AllocationGroup);
6809 Вызывает TrackingData.TrackAllocOrFree(-Size, -1)
6810 Завершает вызов без значения
```

<a id="sym-1192769"></a>

## UE::LLMPrivate::FLLMThreadState::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6815 · function

```
void UE::LLMPrivate::FLLMThreadState::TrackMemory(int64 Amount,FLLMGlobals & LLMRef,ELLMTracker Tracker,ELLMAllocType AllocType,const FTagData * TagData)
```

AST · строки 6815–6880

```
6817 Ветка препроцессора — #if !LLM_ALLOW_NAMES_TAGS
6819   Записывает в TagData значение TagData ? TagData->GetContainingEnumTagData() : nullptr
6823 Объявляет — FActiveTags ActiveTags;
6824 Объявляет — int32 IndexInActiveTags = 0;
6825 Цикл — for (uint8 TagSetIndex = 0; TagSetIndex < static_cast<uint8>(ELLMTagSet::Max); ++TagSetIndex)
6827   Если (LLMRef.ActiveSets[TagSetIndex])
6829     Объявляет — ELLMTagSet TagSet = static_cast<ELLMTagSet>(TagSetIndex);
6830     Если (TagSet == ELLMTagSet::None)
6832       Записывает в ActiveTags[IndexInActiveTags] значение TagData
6834     Иначе
6836       Записывает в ActiveTags[IndexInActiveTags] значение LLMRef.FindOrAddDefaultTagData(TagSet)
6838     Операция — ++IndexInActiveTags
6841 Вызывает LLMCheck(ActiveTags.GetSystemsTagData() == TagData)
6844 Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6846 Обновляет AllocTypeAmounts[static_cast<int32>(AllocType)] операцией += с Amount
6850 Объявляет — FAllocationGroupTrackingData* TrackingData = ActiveTagsToTrackingData.Find(ActiveTags);
6851 Если (TrackingData)
6853   Вызывает TrackingData->TrackAllocOrFree(Amount, 0)
6854   Завершает вызов без значения
6859 Объявляет — UE::TSharedLock ReadScopeLockGlobal(LLMRef.AllocationGroupsMutex);
6860 Объявляет — FAllocationGroup** AllocationGroup = LLMRef.ActiveTagsToAllocationGroup->Find(ActiveTags);
6861 Если (AllocationGroup)
6863   Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6864   Объявляет — FAllocationGroupTrackingData& TrackingData = FindOrAddTrackingData(ActiveTags, *AllocationGroup);
6865   Вызывает TrackingData.TrackAllocOrFree(Amount, 0)
6866   Завершает вызов без значения
6871 Объявляет — UE::TUniqueLock WriteScopeLockGlobal(LLMRef.AllocationGroupsMutex);
6872 Объявляет — FAllocationGroup* AllocationGroup = LLMRef.FindOrAddAllocationGroup(ActiveTags);
6874 Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6875 Объявляет — FAllocationGroupTrackingData& TrackingData = FindOrAddTrackingData(ActiveTags, AllocationGroup);
6876 Вызывает TrackingData.TrackAllocOrFree(Amount, 0)
6877 Завершает вызов без значения
```

<a id="sym-1192770"></a>

## UE::LLMPrivate::FLLMThreadState::TrackMoved

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6882 · function

```
void UE::LLMPrivate::FLLMThreadState::TrackMoved(const void * Dest,const void * Source,int64 Size,ELLMTracker Tracker,FAllocationGroup * AllocationGroup)
```

AST · строки 6882–6908

```
6887 Объявляет — UE::TUniqueLock WriteScopeLockThread(ThreadAllocationGroupsMutex);
6889 Объявляет — ELLMTag EnumTag = ELLMTag(0);
6890 Если (AllocationGroup)
6892   Записывает в EnumTag значение AllocationGroup->GetActiveTags().GetSystemsTagData()->GetContainingEnum()
6895 Если (Tracker == ELLMTracker::Default)
6897   Вызывает FPlatformMemory::OnLowLevelMemory_Free(Source, static_cast<uint64>(Size), static_cast<uint64>(EnumTag))
6898   Вызывает FPlatformMemory::OnLowLevelMemory_Alloc(Dest, static_cast<uint64>(Size), static_cast<uint64>(EnumTag))
6901 Ветка препроцессора — #if MEMPRO_ENABLED
6902   Если (FMemProProfiler::IsTrackingTag(EnumTag))
6904     Вызывает MEMPRO_TRACK_FREE(const_cast<void*>(Source))
6905     Вызывает MEMPRO_TRACK_ALLOC(const_cast<void*>(Dest), static_cast<size_t>(Size))
```

<a id="sym-1192771"></a>

## UE::LLMPrivate::FLLMThreadState::LockSharedData

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6910 · function

```
void UE::LLMPrivate::FLLMThreadState::LockSharedData(bool bLock)
```

AST · строки 6910–6920

```
6912 Если (bLock)
6914   Вызывает ThreadAllocationGroupsMutex.Lock()
6916 Иначе
6918   Вызывает ThreadAllocationGroupsMutex.Unlock()
```

<a id="sym-1192772"></a>

## UE::LLMPrivate::FLLMThreadState::FetchAndClearTagSizes

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6922 · function

```
void UE::LLMPrivate::FLLMThreadState::FetchAndClearTagSizes(FMapActiveTagsToAllocationGroupTrackingData & OutDatas,int64 * OutAllocTypeAmounts,EPruningLevel PruningLevel)
```

AST · строки 6922–6957

```
6928 Объявляет — UE::TUniqueLock ScopeLock(ThreadAllocationGroupsMutex);
6929 Цикл — for (auto TrackingDataIter(ActiveTagsToTrackingData.CreateIterator()); TrackingDataIter; ++TrackingDataIter)
6931   Объявляет — FAllocationGroupTrackingData& TrackingData = TrackingDataIter.Value();
6932   Объявляет — FAllocationGroupTrackingData& OutData = OutDatas.FindOrAdd(TrackingDataIter.Key());
6933   Вызывает TrackingData.DetachSizeAndActiveAllocs(OutData, PruningLevel)
6934   Если (PruningLevel > EPruningLevel::None && TrackingData.GetUpdatesSinceLastAllocationChange() >= PruneUpdatesForTrackingData)
6937     Вызывает TrackingData.ConditionalReset(true /* bReferenceTrack */)
6938     Вызывает TrackingDataIter.RemoveCurrent()
6941 Если (PruningLevel > EPruningLevel::None)
6943   Если (PruningLevel >= EPruningLevel::Max || ActiveTagsToTrackingData.Max() > (int32)((float) ActiveTagsToTrackingData.Num() * PrunePopulationRatioForTrackingData))
6946     Вызывает ActiveTagsToTrackingData.Shrink()
6951 Цикл — for (int32 Index = 0; Index < static_cast<int32>(ELLMAllocType::Count); ++Index)
6953   Обновляет OutAllocTypeAmounts[Index] операцией += с AllocTypeAmounts[Index]
6954   Записывает в AllocTypeAmounts[Index] значение 0
```

<a id="sym-1192773"></a>

## UE::LLMPrivate::SetMemoryStatByFName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6959 · function

```
void UE::LLMPrivate::SetMemoryStatByFName(FName Name,int64 Amount)
```

AST · строки 6959–6965

```
6961 Если (Name != NAME_None)
6963   Вызывает SET_MEMORY_STAT_FName(Name, Amount)
```

<a id="sym-1192774"></a>

## UE::LLMPrivate::FLLMThreadState::ClearAllocTypeAmounts

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6967 · function

```
void UE::LLMPrivate::FLLMThreadState::ClearAllocTypeAmounts()
```

AST · строки 6967–6974

```
6970 Цикл — for (int32 Index = 0; Index < static_cast<int32>(ELLMAllocType::Count); ++Index)
6972   Записывает в AllocTypeAmounts[Index] значение 0
```

<a id="sym-1192775"></a>

## UE::LLMPrivate::CsvWriter::FColumnKey::operator ==

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6977 · function

```
bool UE::LLMPrivate::CsvWriter::FColumnKey::operator ==(const CsvWriter::FColumnKey & Other) const
```

Границы Ctags · строки 6977–6980

```
6979 Возвращает SystemsTag == Other.SystemsTag && CodeOrContentTag == Other.CodeOrContentTag
```

<a id="sym-1192776"></a>

## UE::LLMPrivate::CalculateCodeOrContentColumns

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 6984 · function

```
bool UE::LLMPrivate::CalculateCodeOrContentColumns(TLLMMap<CsvWriter::FColumnKey,CsvWriter::FColumnData> & Columns,const ELLMTracker & Tracker,FLLMGlobals & LLMRef,const FMapActiveTagsToAllocationGroup * ActiveTagsToAllocationGroup,UE::FPlatformSharedMutex & ReadLockMutex)
```

AST · строки 6984–7047

```
6997 Перебор — for (TPair<CsvWriter::FColumnKey, CsvWriter::FColumnData>& Pair : Columns)
6999   Записывает в Pair.Value.Size значение 0
7002 Объявляет — int32 IndexOfCodeOrContentInActiveTags = LLMRef.GetIndexInFActiveTags(ELLMTagSet::CodeOrContent);
7004 Вызывает LLMCheck(IndexOfCodeOrContentInActiveTags >= 0)
7005 Объявляет — bool bUpdatedColumns = false;
7007 Объявляет — UE::TSharedLock AllocationsReadLock(ReadLockMutex);
7008 Перебор — for (const TPair<FActiveTags, FAllocationGroup*>& GroupPair : (*ActiveTagsToAllocationGroup))
7010   Объявляет — const FActiveTags& ActiveTags = GroupPair.Key;
7011   Объявляет — const FTagData* SystemsTag = ActiveTags.GetSystemsTagData();
7012   Если (!SystemsTag->IsReportable())
7014     Переходит к следующей итерации — continue;
7016   Если (SystemsTag->GetDisplayName() == TagName_Untagged)
7021     Переходит к следующей итерации — continue;
7023   Объявляет — const FTagData* CodeOrContentTag = ActiveTags[IndexOfCodeOrContentInActiveTags];
7024   Если (!CodeOrContentTag)
7026     Переходит к следующей итерации — continue;
7028   Объявляет — int64 CurrentSize = GroupPair.Value->GetSize(Tracker);
7031   Если (CurrentSize == 0)
7033     Переходит к следующей итерации — continue;
7036   Объявляет — CsvWriter::FColumnData& ColumnData = Columns.FindOrAdd(CsvWriter::FColumnKey{ SystemsTag, CodeOrContentTag });
7037   Если (!ColumnData.bInitialized)
7039     Записывает в ColumnData.bInitialized значение true
7040     Записывает в ColumnData.Index значение Columns.Num() - 1
7041     Записывает в bUpdatedColumns значение true
7043   Обновляет ColumnData.Size операцией += с CurrentSize
7046 Возвращает bUpdatedColumns
```

<a id="sym-1192777"></a>

## UE::LLMPrivate::FLLMCsvWriter::FLLMCsvWriter

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7049 · function

```
UE::LLMPrivate::FLLMCsvWriter::FLLMCsvWriter()
```

AST · строки 7049–7057

```
7050 Инициализирует — : Archive(nullptr) , LastWriteTime(FPlatformTime::Seconds()) , WriteCount(0) , HeaderMaxSize(-1) , bRegisteredFlushDelegate(false) , bRecordingCodeOrContent(false)
7056 Пустое тело функции.
```

<a id="sym-1192778"></a>

## UE::LLMPrivate::FLLMCsvWriter::~FLLMCsvWriter

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7059 · function

```
UE::LLMPrivate::FLLMCsvWriter::~FLLMCsvWriter()
```

AST · строки 7059–7062

```
7061 Операция — delete Archive
```

<a id="sym-1192779"></a>

## UE::LLMPrivate::FLLMCsvWriter::Clear

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7064 · function

```
void UE::LLMPrivate::FLLMCsvWriter::Clear()
```

Передаёт управление Columns.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7064–7067

```
7066 Вызывает Columns.Empty()
```

<a id="sym-1192780"></a>

## UE::LLMPrivate::FLLMCsvWriter::OnPreFork

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7069 · function

```
void UE::LLMPrivate::FLLMCsvWriter::OnPreFork()
```

AST · строки 7069–7077

```
7071 Если (Archive)
7073   Вызывает Archive->Flush()
7074   Операция — delete Archive
7075   Записывает в Archive значение nullptr
```

<a id="sym-1192781"></a>

## UE::LLMPrivate::FLLMCsvWriter::Flush

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7079 · function

```
void UE::LLMPrivate::FLLMCsvWriter::Flush(bool IsOnCrash)
```

AST · строки 7079–7090

```
7081 Если (Archive)
7083   Если (IsOnCrash)
7085     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Flushing LLM CSV on crash\n"))
7088   Вызывает Archive->Flush()
```

<a id="sym-1192782"></a>

## UE::LLMPrivate::FLLMCsvWriter::SetTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7092 · function

```
void UE::LLMPrivate::FLLMCsvWriter::SetTracker(ELLMTracker InTracker)
```

Выполняет присваивание Tracker из InTracker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7092–7095

```
7094 Записывает в Tracker значение InTracker
```

<a id="sym-1192783"></a>

## UE::LLMPrivate::FLLMCsvWriter::Publish

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7097 · function

```
void UE::LLMPrivate::FLLMCsvWriter::Publish(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalTagData,const FTagData * OverrideUntaggedTagData,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

AST · строки 7097–7122

```
7101 Объявляет — const double Now = FPlatformTime::Seconds();
7103 Если ((LLMRef.bPublishSingleFrame == false) && (Now - LastWriteTime < (double)CVarLLMWriteInterval.GetValueOnAnyThread()))
7106   Завершает вызов без значения
7109 Записывает в LastWriteTime значение Now
7111 Объявляет — const bool bCreatedArchive = CreateArchive(LLMRef);
7112 Объявляет — const bool bColumnsUpdated = UpdateColumns(LLMRef, TagSizes);
7114 Если (bCreatedArchive || bColumnsUpdated)
7118   Вызывает WriteHeader(LLMRef, OverrideTrackedTotalTagData, OverrideUntaggedTagData)
7121 Вызывает AddRow(LLMRef, TagSizes, OverrideTrackedTotalTagData, OverrideUntaggedTagData, TrackedTotal, SizeParams)
```

<a id="sym-1192784"></a>

## UE::LLMPrivate::FLLMCsvWriter::GetTrackerCsvName

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7124 · function

```
const TCHAR * UE::LLMPrivate::FLLMCsvWriter::GetTrackerCsvName(ELLMTracker InTracker)
```

AST · строки 7124–7132

```
7126 Выбор ветви — switch (InTracker)
7128   Ветка ELLMTracker::Default
7128     Возвращает TEXT("LLM")
7129   Ветка ELLMTracker::Platform
7129     Возвращает TEXT("LLMPlatform")
7130   Ветка default
7130     Вызывает LLMCheck(false)
7130     Возвращает TEXT("")
```

<a id="sym-1192785"></a>

## UE::LLMPrivate::FLLMCsvWriter::Write

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7135 · function

```
void UE::LLMPrivate::FLLMCsvWriter::Write(FStringView Text)
```

AST · строки 7135–7139

```
7137 Вызывает Archive->Serialize(const_cast<ANSICHAR*>( StringCast<ANSICHAR>(Text.GetData(), Text.Len()).Get()), Text.Len() * sizeof(ANSICHAR))
```

<a id="sym-1192786"></a>

## UE::LLMPrivate::FLLMCsvWriter::CreateArchive

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7141 · function

```
bool UE::LLMPrivate::FLLMCsvWriter::CreateArchive(FLLMGlobals & LLMRef)
```

AST · строки 7141–7223

```
7143 Если (Archive)
7145   Возвращает false
7149 Записывает в bRecordingCodeOrContent значение Tracker == ELLMTracker::Default && LLMRef.IsTagSetRecordingActiveInner(ELLMTagSet::CodeOrContent)
7153 Объявляет — FString Directory = UE::LLM::GetLLMProfilingDir();
7154 Вызывает IFileManager::Get().MakeDirectory(*Directory, true)
7156 Объявляет — const TCHAR* TrackerName = GetTrackerCsvName(Tracker);
7157 Объявляет — const FDateTime FileDate = FDateTime::Now();
7158 Ветка препроцессора — #if PLATFORM_DESKTOP
7159   Объявляет — FString PlatformName = FPlatformProperties::PlatformName();
7160   Ветка препроцессора — #else // Use the CPU for consoles so we can differentiate things like different SKUs of a console generation.
7161     Объявляет — FString PlatformName = FPlatformMisc::GetCPUBrand().TrimStartAndEnd();
7163 Вызывает PlatformName.ReplaceCharInline(' ', '_')
7164 Записывает в PlatformName значение FPaths::MakeValidFileName(PlatformName)
7165 Ветка препроцессора — #if WITH_SERVER_CODE
7166   Объявляет — FString Filename = FString::Printf(TEXT("%s/%s_Pid%d_%s_%s.csv"), *Directory, TrackerName, FPlatformProcess::GetCurrentProcessId(), *FileDate.ToString(), *PlatformName);
7168   Ветка препроцессора — #else
7169     Объявляет — FString Filename = FString::Printf(TEXT("%s/%s_%s_%s.csv"), *Directory, TrackerName, *FileDate.ToString(), *PlatformName);
7172 Записывает в Archive значение IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_AllowRead | FILEWRITE_NoFail)
7173 Вызывает LLMCheck(Archive)
7176 Объявляет — int32 MaxRequestedSize = CVarLLMHeaderMaxSize.GetValueOnAnyThread();
7177 Если (MaxRequestedSize > 0)
7179   Записывает в HeaderMaxSize значение MaxRequestedSize
7181 Иначе
7183   Объявляет — int32 CodeOrContentCodeLength = 0;
7184   Объявляет — int32 CodeOrContentContentLength = 0;
7185   Если (bRecordingCodeOrContent)
7187     Объявляет — const FTagData* CodeData = LLMRef.FindOrAddCodeOrContentCodeTagData();
7188     Объявляет — const FTagData* ContentData = LLMRef.FindOrAddCodeOrContentContentTagData();
7189     Записывает в CodeOrContentCodeLength значение WriteToString<256>(CodeData->GetDisplayName()).Len()
7190     Записывает в CodeOrContentContentLength значение WriteToString<256>(ContentData->GetDisplayName()).Len()
7193   Записывает в HeaderMaxSize значение 0
7194   Объявляет — constexpr int32 MaxNameStrLen = 256;
7195   Объявляет — TStringBuilder<MaxNameStrLen> TagNameStr;
7200   Объявляет — UE::TSharedLock Lock(LLMRef.TagDataMutex);
7201   Перебор — for (FTagData* TagData : (*LLMRef.TagDatas))
7203     Если (TagData->IsReportable())
7205       Вызывает TagNameStr.Reset()
7207       Вызывает TagData->GetDisplayPath(TagNameStr, MaxNameStrLen - 1)
7208       Объявляет — int32 SizeForTag = TagNameStr.Len() + 1;
7209       Если (bRecordingCodeOrContent)
7211         Обновляет SizeForTag операцией += с SizeForTag + 1 + CodeOrContentCodeLength + SizeForTag + 1 + CodeOrContentContentLength
7214       Обновляет HeaderMaxSize операцией += с SizeForTag
7219 Вызывает Write(FString::ChrN(HeaderMaxSize, ' '))
7220 Вызывает Write(TEXT("\n"))
7222 Возвращает true
```

<a id="sym-1192787"></a>

## UE::LLMPrivate::FLLMCsvWriter::UpdateColumns

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7225 · function

```
bool UE::LLMPrivate::FLLMCsvWriter::UpdateColumns(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes)
```

AST · строки 7225–7267

```
7227 Объявляет — bool bUpdated = false;
7229 Если (bRecordingCodeOrContent)
7231   Записывает в bUpdated значение CalculateCodeOrContentColumns(Columns, Tracker, LLMRef, LLMRef.ActiveTagsToAllocationGroup, LLMRef.AllocationGroupsMutex)
7234 Перебор — for (const TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
7236   Объявляет — const FTagData* SystemsTag = It.Key;
7237   Если (SystemsTag->GetTagSet() != ELLMTagSet::None || !SystemsTag->IsReportable())
7239     Переходит к следующей итерации — continue;
7241   Если (SystemsTag->GetDisplayName() == TagName_Untagged)
7246     Переходит к следующей итерации — continue;
7249   Объявляет — CsvWriter::FColumnData& ColumnData = Columns.FindOrAdd(CsvWriter::FColumnKey{ SystemsTag, nullptr });
7250   Если (!ColumnData.bInitialized)
7252     Записывает в bUpdated значение true
7253     Записывает в ColumnData.bInitialized значение true
7254     Записывает в ColumnData.Index значение Columns.Num() - 1
7259 Если (bUpdated)
7261   Вызывает Columns.ValueSort([](const CsvWriter::FColumnData& A, const CsvWriter::FColumnData& B) { return A.Index < B.Index; })
7266 Возвращает bUpdated
```

<a id="sym-1192788"></a>

## UE::LLMPrivate::FLLMCsvWriter::UpdateColumns::__anon674257081702

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7262 · function

```
UE::LLMPrivate::FLLMCsvWriter::UpdateColumns::__anon674257081702(const CsvWriter::FColumnData& A, const CsvWriter::FColumnData& B)
```

Лямбда AST · строки 7262–7264

```
7261 Захват лямбды — []
7263 Возвращает A.Index < B.Index
```

<a id="sym-1192789"></a>

## UE::LLMPrivate::FLLMCsvWriter::WriteHeader

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7269 · function

```
void UE::LLMPrivate::FLLMCsvWriter::WriteHeader(FLLMGlobals & LLMRef,const FTagData * OverrideTrackedTotalTagData,const FTagData * OverrideUntaggedTagData)
```

AST с фрагментами · строки 7269–7315

```
7272 Объявляет — int64 OriginalOffset = Archive->Tell();
7273 Вызывает Archive->Seek(0)
7275 Объявляет — TStringBuilder<256> NameBuffer;
7276 Объявляет — auto WriteColumnName = [this, &NameBuffer](const CsvWriter::FColumnKey& ColumnKey) { if (!ColumnKey.SystemsTag) { return; } NameBuffer.Reset(); if (ColumnKey.CodeOrContentTag) { NameBuffer << ColumnKey.CodeOrContentTag->GetDisplayName() << TEXT("/"); } ColumnKey.SystemsTag->AppendDisplayPath(NameBuffer); NameBuffer << TEXT(","); Write(NameBuffer); };
7299 Вызывает WriteColumnName(CsvWriter::FColumnKey{ OverrideTrackedTotalTagData, nullptr })
7300 Вызывает WriteColumnName(CsvWriter::FColumnKey{ OverrideUntaggedTagData, nullptr })
7301 Перебор — for (const TPair<CsvWriter::FColumnKey, CsvWriter::FColumnData>& Pair: Columns)
7303   Вызывает WriteColumnName(Pair.Key)
7306 Объявляет — int64 ColumnTitleTotalSize = Archive->Tell();
7307 Если (ColumnTitleTotalSize >= HeaderMaxSize)
7309   Вызывает UE_LOG(LogHAL, Error, TEXT("LLM column titles have overflowed, LLM CSM data will be corrupted. Increase CVarLLMHeaderMaxSize > %" INT64_FMT), ColumnTitleTotalSize)
7314 Вызывает Archive->Seek(OriginalOffset)
```

<a id="sym-1192790"></a>

## UE::LLMPrivate::FLLMCsvWriter::WriteHeader::__anon674257081802

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7277 · function

```
UE::LLMPrivate::FLLMCsvWriter::WriteHeader::__anon674257081802(const CsvWriter::FColumnKey& ColumnKey)
```

Лямбда AST · строки 7277–7293

```
7276 Захват лямбды — [this, &NameBuffer]
7278 Если (!ColumnKey.SystemsTag)
7280   Завершает вызов без значения
7283 Вызывает NameBuffer.Reset()
7284 Если (ColumnKey.CodeOrContentTag)
7286   Операция — NameBuffer << ColumnKey.CodeOrContentTag->GetDisplayName() << TEXT("/")
7289 Вызывает ColumnKey.SystemsTag->AppendDisplayPath(NameBuffer)
7291 Операция — NameBuffer << TEXT(",")
7292 Вызывает Write(NameBuffer)
```

<a id="sym-1192791"></a>

## UE::LLMPrivate::FLLMCsvWriter::AddRow

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7317 · function

```
void UE::LLMPrivate::FLLMCsvWriter::AddRow(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalTagData,const FTagData * OverrideUntaggedTagData,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

AST · строки 7317–7397

```
7321 Объявляет — TStringBuilder<256> TextBuffer;
7322 Объявляет — auto WriteValue = [this, &TextBuffer](int64 Value) { TextBuffer.Reset(); TextBuffer.Appendf(TEXT("%0.2f,"), (float)Value / 1024.0f / 1024.0f); Write(TextBuffer); };
7328 Объявляет — auto WriteTag = [&WriteValue, &TagSizes, SizeParams](const FTagData* TagData) { if (!TagData) { WriteValue(0); } else { const FTrackerTagSizeData* AllocationData = TagSizes.Find(TagData); if (!AllocationData) { WriteValue(0); } else { WriteValue(AllocationData->GetSize(SizeParams)); } } };
7348 Если (OverrideTrackedTotalTagData)
7350   Вызывает WriteValue(TrackedTotal)
7352 Если (OverrideUntaggedTagData)
7358   Объявляет — const FTagData* TagToReadFromForUntagged = LLMRef.FindTagData(TagName_Untagged, ELLMTagSet::None);
7359   Вызывает WriteTag(TagToReadFromForUntagged)
7362 Перебор — for (TPair<CsvWriter::FColumnKey, CsvWriter::FColumnData>& Pair : Columns)
7364   Если (Pair.Key.CodeOrContentTag)
7366     Вызывает WriteValue(Pair.Value.Size)
7368   Иначе
7370     Вызывает WriteTag(Pair.Key.SystemsTag)
7373 Вызывает Write(TEXTVIEW("\n"))
7375 Операция — WriteCount++
7377 Если (CVarLLMWriteInterval.GetValueOnAnyThread())
7379   Вызывает UE_LOGF(LogHAL, Log, "Wrote LLM csv line %d", WriteCount)
7382 Если (CVarLLMCsvFlushEveryRow.GetValueOnAnyThread())
7384   Вызывает Archive->Flush()
7386 Иначе
7386   Если (!bRegisteredFlushDelegate)
7390     Вызывает FCoreDelegates::OnHandleSystemError.AddRaw(this, &FLLMCsvWriter::Flush, true)
7391     Вызывает FCoreDelegates::GetOutOfMemoryDelegate().AddRaw(this, &FLLMCsvWriter::Flush, true)
7392     Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FLLMCsvWriter::Flush, false)
7393     Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().AddRaw(this, &FLLMCsvWriter::Flush, false)
7394     Записывает в bRegisteredFlushDelegate значение true
```

<a id="sym-1192792"></a>

## UE::LLMPrivate::FLLMCsvWriter::AddRow::__anon674257081902

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7323 · function

```
UE::LLMPrivate::FLLMCsvWriter::AddRow::__anon674257081902(int64 Value)
```

Лямбда AST · строки 7323–7327

```
7322 Захват лямбды — [this, &TextBuffer]
7324 Вызывает TextBuffer.Reset()
7325 Вызывает TextBuffer.Appendf(TEXT("%0.2f,"), (float)Value / 1024.0f / 1024.0f)
7326 Вызывает Write(TextBuffer)
```

<a id="sym-1192793"></a>

## UE::LLMPrivate::FLLMCsvWriter::AddRow::__anon674257081a02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7329 · function

```
UE::LLMPrivate::FLLMCsvWriter::AddRow::__anon674257081a02(const FTagData* TagData)
```

Лямбда AST · строки 7329–7346

```
7328 Захват лямбды — [&WriteValue, &TagSizes, SizeParams]
7330 Если (!TagData)
7332   Вызывает WriteValue(0)
7334 Иначе
7336   Объявляет — const FTrackerTagSizeData* AllocationData = TagSizes.Find(TagData);
7337   Если (!AllocationData)
7339     Вызывает WriteValue(0)
7341   Иначе
7343     Вызывает WriteValue(AllocationData->GetSize(SizeParams))
```

<a id="sym-1192794"></a>

## UE::LLMPrivate::FLLMTraceWriter::FLLMTraceWriter

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7400 · function

```
UE::LLMPrivate::FLLMTraceWriter::FLLMTraceWriter()
```

AST · строки 7400–7402

```
7401 Пустое тело функции.
```

<a id="sym-1192795"></a>

## UE::LLMPrivate::FLLMTraceWriter::SetTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7404 · function

```
void UE::LLMPrivate::FLLMTraceWriter::SetTracker(ELLMTracker InTracker)
```

Выполняет присваивание Tracker из InTracker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7404–7407

```
7406 Записывает в Tracker значение InTracker
```

<a id="sym-1192796"></a>

## UE::LLMPrivate::FLLMTraceWriter::Clear

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7409 · function

```
void UE::LLMPrivate::FLLMTraceWriter::Clear()
```

Передаёт управление DeclaredTags.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7409–7412

```
7411 Вызывает DeclaredTags.Empty()
```

<a id="sym-1192797"></a>

## UE::LLMPrivate::FLLMTraceWriter::GetTagId

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7414 · function

```
const void * UE::LLMPrivate::FLLMTraceWriter::GetTagId(const FTagData * TagData)
```

AST · строки 7414–7421

```
7416 Если (!TagData)
7418   Возвращает nullptr
7420 Возвращает reinterpret_cast<const void*>(TagData)
```

<a id="sym-1192798"></a>

## UE::LLMPrivate::FLLMTraceWriter::Publish

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7423 · function

```
void UE::LLMPrivate::FLLMTraceWriter::Publish(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalTagData,const FTagData * OverrideUntaggedTagData,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

AST · строки 7423–7557

```
7427 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(MemTagChannel))
7429   Завершает вызов без значения
7432 Если (!bTrackerSpecSent)
7434   Записывает в bTrackerSpecSent значение true
7435   Объявляет — FAnsiStringView TrackerNames[] = { "Platform", "Default" };
7436   Операция — static_assert((int)ELLMTracker::Platform == 0, "");
7437   Операция — static_assert((int)ELLMTracker::Default == 1, "");
7438   Операция — static_assert(UE_ARRAY_COUNT(TrackerNames) == (int)ELLMTracker::Max, "");
7439   Объявляет — FAnsiStringView TrackerName = TrackerNames[(uint8)Tracker];
7440   Операция — UE_TRACE_LOG(LLM, TrackerSpec, MemTagChannel, TrackerName.Len() * sizeof(ANSICHAR)) << TrackerSpec.TrackerId((uint8)Tracker) << TrackerSpec.Name(TrackerName.GetData(), TrackerName.Len())
7445 Если (!bTagSetSpecSent && Tracker == ELLMTracker::Default)
7447   Записывает в bTagSetSpecSent значение true
7448   Объявляет — FAnsiStringView TagSetNames[] = { "System", "Assets", "AssetClasses", "UObjectClasses", "CodeOrContent", };
7455   Операция — static_assert((int)ELLMTagSet::Assets == 1, "");
7456   Операция — static_assert((int)ELLMTagSet::AssetClasses == 2, "");
7457   Операция — static_assert((int)ELLMTagSet::UObjectClasses == 3, "");
7458   Операция — static_assert((int)ELLMTagSet::CodeOrContent == 4, "");
7459   Операция — static_assert(UE_ARRAY_COUNT(TagSetNames) == (int)ELLMTagSet::Max, "");
7460   Цикл — for (uint8 TagSet = 0; TagSet < (uint8)ELLMTagSet::Max; ++TagSet)
7462     Если (LLMRef.IsTagSetRecordingActiveInner((ELLMTagSet)TagSet))
7464       Объявляет — FAnsiStringView TagSetName = TagSetNames[TagSet];
7465       Операция — UE_TRACE_LOG(LLM, TagSetSpec, MemTagChannel, TagSetName.Len() * sizeof(ANSICHAR)) << TagSetSpec.TagSetId(TagSet) << TagSetSpec.Name(TagSetName.GetData(), TagSetName.Len())
7472 Если (OverrideTrackedTotalTagData && !OverrideTrackedTotalTagData->IsTraceReportable())
7474   Записывает в OverrideTrackedTotalTagData значение nullptr
7476 Если (OverrideUntaggedTagData && !OverrideUntaggedTagData->IsTraceReportable())
7478   Записывает в OverrideUntaggedTagData значение nullptr
7481 Если (OverrideTrackedTotalTagData)
7483   Вызывает SendTagDeclaration(OverrideTrackedTotalTagData)
7485 Если (OverrideUntaggedTagData)
7487   Вызывает SendTagDeclaration(OverrideUntaggedTagData)
7489 Перебор — for (const TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
7491   Объявляет — const FTagData* TagData = It.Key;
7492   Если (!TagData->IsTraceReportable() || !LLMRef.IsTagSetRecordingActiveInner(TagData->GetTagSet()))
7494     Переходит к следующей итерации — continue;
7496   Если (OverrideUntaggedTagData && TagData->GetTagSet() == ELLMTagSet::None && TagData->GetName() == TagName_Untagged)
7500     Переходит к следующей итерации — continue;
7502   Вызывает SendTagDeclaration(TagData)
7505 Объявляет — TArray<uint64, FDefaultLLMAllocator> TagIds;
7506 Объявляет — TArray<int64, FDefaultLLMAllocator> TagValues;
7507 Вызывает TagIds.Reserve(TagSizes.Num() + 2)
7508 Вызывает TagValues.Reserve(TagSizes.Num() + 2)
7509 Объявляет — auto AddValue = [&TagIds, &TagValues](const FTagData* TagData, int64 Value) { const uint64 TagId = uint64(GetTagId(TagData)); TagIds.Add(TagId); TagValues.Add(Value); };
7516 Если (OverrideTrackedTotalTagData)
7518   Вызывает AddValue(OverrideTrackedTotalTagData, TrackedTotal)
7520 Если (OverrideUntaggedTagData)
7522   Объявляет — const FTagData* TagData = LLMRef.FindTagData(TagName_Untagged, ELLMTagSet::None);
7523   Если (!TagData)
7525     Вызывает AddValue(OverrideUntaggedTagData, 0)
7527   Иначе
7529     Объявляет — const FTrackerTagSizeData* AllocationData = TagSizes.Find(TagData);
7530     Вызывает AddValue(OverrideUntaggedTagData, AllocationData ? AllocationData->GetSize(SizeParams) : 0)
7534 Перебор — for (const TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
7536   Объявляет — const FTagData* TagData = It.Key;
7537   Если (!TagData->IsTraceReportable() || !LLMRef.IsTagSetRecordingActiveInner(TagData->GetTagSet()))
7539     Переходит к следующей итерации — continue;
7541   Если (OverrideUntaggedTagData && TagData->GetTagSet() == ELLMTagSet::None && TagData->GetName() == TagName_Untagged)
7545     Переходит к следующей итерации — continue;
7547   Вызывает AddValue(TagData, It.Value.GetSize(SizeParams))
7550 Вызывает LLMCheck(TagIds.Num() == TagValues.Num())
7551 Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
7552 Операция — UE_TRACE_LOG(LLM, TagValue, MemTagChannel) << TagValue.TrackerId((uint8)Tracker) << TagValue.Cycle(Cycle) << TagValue.Tags(TagIds.GetData(), TagIds.Num()) << TagValue.Values(TagValues.GetData(), TagValues.Num())
```

<a id="sym-1192799"></a>

## UE::LLMPrivate::FLLMTraceWriter::Publish::__anon674257081b02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7510 · function

```
UE::LLMPrivate::FLLMTraceWriter::Publish::__anon674257081b02(const FTagData* TagData, int64 Value)
```

Лямбда AST · строки 7510–7514

```
7509 Захват лямбды — [&TagIds, &TagValues]
7511 Объявляет — const uint64 TagId = uint64(GetTagId(TagData));
7512 Вызывает TagIds.Add(TagId)
7513 Вызывает TagValues.Add(Value)
```

<a id="sym-1192800"></a>

## UE::LLMPrivate::FLLMTraceWriter::SendTagDeclaration

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7559 · function

```
void UE::LLMPrivate::FLLMTraceWriter::SendTagDeclaration(const FTagData * TagData)
```

AST · строки 7559–7583

```
7561 Вызывает LLMCheck(TagData)
7563 Объявляет — bool bAlreadyInSet;
7564 Вызывает DeclaredTags.Add(TagData, &bAlreadyInSet)
7565 Если (bAlreadyInSet)
7567   Завершает вызов без значения
7570 Объявляет — const FTagData* Parent = TagData->GetParent();
7571 Если (Parent)
7573   Вызывает SendTagDeclaration(Parent)
7576 Объявляет — TStringBuilder<1024> NameBuffer;
7577 Вызывает TagData->AppendDisplayPath(NameBuffer)
7578 Операция — UE_TRACE_LOG(LLM, TagsSpec, MemTagChannel, NameBuffer.Len() * sizeof(ANSICHAR)) << TagsSpec.TagId(uint64(GetTagId(TagData))) << TagsSpec.ParentId(uint64(GetTagId(Parent))) << TagsSpec.TagSetId(static_cast<uint8>(TagData->GetTagSet())) << TagsSpec.Name(*NameBuffer, NameBuffer.Len())
```

<a id="sym-1192801"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::FLLMCsvProfilerWriter

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7586 · function

```
UE::LLMPrivate::FLLMCsvProfilerWriter::FLLMCsvProfilerWriter()
```

AST · строки 7586–7588

```
7587 Пустое тело функции.
```

<a id="sym-1192802"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::Clear

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7590 · function

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::Clear()
```

AST · строки 7590–7595

```
7592 Ветка препроцессора — #if LLM_CSV_PROFILER_WRITER_ENABLED
7593   Вызывает ColumnKeyDataToCsvStatName.Empty()
```

<a id="sym-1192803"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::SetTracker

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7597 · function

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::SetTracker(ELLMTracker InTracker)
```

AST · строки 7597–7603

```
7599 Ветка препроцессора — #if LLM_CSV_PROFILER_WRITER_ENABLED
7600   Вызывает check(InTracker == ELLMTracker::Platform || InTracker == ELLMTracker::Default)
7601   Записывает в Tracker значение InTracker
```

<a id="sym-1192804"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::Publish

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7605 · function

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::Publish(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalTagData,const FTagData * OverrideUntaggedTagData,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

AST · строки 7605–7663

```
7609 Ветка препроцессора — #if LLM_CSV_PROFILER_WRITER_ENABLED
7610   Объявляет — int32 CsvCategoryIndex = (Tracker == ELLMTracker::Platform) ? CSV_CATEGORY_INDEX(LLMPlatform) : CSV_CATEGORY_INDEX(LLM);
7613   Если (OverrideTrackedTotalTagData)
7615     Вызывает RecordTagToCsv(CsvCategoryIndex, CsvWriter::FColumnKey{OverrideTrackedTotalTagData, nullptr}, TrackedTotal)
7618   Если (OverrideUntaggedTagData)
7620     Объявляет — const FTagData* TagData = LLMRef.FindTagData(TagName_Untagged, ELLMTagSet::None);
7621     Объявляет — const FTrackerTagSizeData* AllocationData = TagData ? TagSizes.Find(TagData) : nullptr;
7622     Вызывает RecordTagToCsv(CsvCategoryIndex, CsvWriter::FColumnKey{OverrideUntaggedTagData, nullptr}, AllocationData ? AllocationData->GetSize(SizeParams) : 0)
7627   Объявляет — bool bRecordingCodeOrContent = Tracker == ELLMTracker::Default && LLMRef.IsTagSetRecordingActiveInner(ELLMTagSet::CodeOrContent);
7630   Если (bRecordingCodeOrContent)
7632     Объявляет — bool bUpdated = CalculateCodeOrContentColumns(Columns, Tracker, LLMRef, LLMRef.ActiveTagsToAllocationGroup, LLMRef.AllocationGroupsMutex);
7633     Если (bUpdated)
7635       Вызывает Columns.ValueSort([](const CsvWriter::FColumnData& A, const CsvWriter::FColumnData& B) { return A.Index < B.Index; })
7641     Перебор — for (const TPair<CsvWriter::FColumnKey, CsvWriter::FColumnData>& KVPair : Columns)
7643       Вызывает RecordTagToCsv(CSV_CATEGORY_INDEX(LLMCodeOrContent), KVPair.Key, KVPair.Value.Size)
7647   Перебор — for (const TPair<const FTagData*, FTrackerTagSizeData>& It : TagSizes)
7649     Объявляет — const FTagData* TagData = It.Key;
7650     Если (!TagData->IsReportable())
7652       Переходит к следующей итерации — continue;
7654     Если (OverrideUntaggedTagData && TagData->GetName() == TagName_Untagged)
7657       Переходит к следующей итерации — continue;
7659     Объявляет — const FTrackerTagSizeData* AllocationData = TagSizes.Find(TagData);
7660     Вызывает RecordTagToCsv(CsvCategoryIndex, CsvWriter::FColumnKey{TagData, nullptr}, AllocationData ? AllocationData->GetSize(SizeParams) : 0)
```

<a id="sym-1192805"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::Publish::__anon674257081c02

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7636 · function

```
UE::LLMPrivate::FLLMCsvProfilerWriter::Publish::__anon674257081c02(const CsvWriter::FColumnData& A, const CsvWriter::FColumnData& B)
```

Лямбда AST · строки 7636–7638

```
7635 Захват лямбды — []
7637 Возвращает A.Index < B.Index
```

<a id="sym-1192806"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::RecordTagToCsv

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7665 · function

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::RecordTagToCsv(int32 CsvCategoryIndex,const CsvWriter::FColumnKey & ColumnKey,int64 Size)
```

AST · строки 7665–7695

```
7667 Ветка препроцессора — #if LLM_CSV_PROFILER_WRITER_ENABLED
7668   Вызывает ensureMsgf(ColumnKey.SystemsTag != nullptr, TEXT("Systems Tag should not be nullptr, check usage."))
7670   Если (ColumnKey.SystemsTag == nullptr)
7672     Завершает вызов без значения
7675   Объявляет — FName NewCsvStatName;
7676   Объявляет — FName* CsvStatNamePtr = ColumnKeyDataToCsvStatName.Find(ColumnKey);
7677   Если (CsvStatNamePtr == nullptr)
7679     Объявляет — TStringBuilder<FName::StringBufferSize> DisplayPath;
7682     Если (ColumnKey.CodeOrContentTag != nullptr)
7684       Операция — DisplayPath << ColumnKey.CodeOrContentTag->GetDisplayName() << TEXT("/")
7687     Вызывает ColumnKey.SystemsTag->AppendDisplayPath(DisplayPath)
7688     Записывает в NewCsvStatName значение FName(DisplayPath)
7689     Вызывает ColumnKeyDataToCsvStatName.Add(ColumnKey, NewCsvStatName)
7690     Записывает в CsvStatNamePtr значение &NewCsvStatName
7692   Вызывает FCsvProfiler::RecordCustomStat(*CsvStatNamePtr, CsvCategoryIndex, (float)((double)Size / (1024.0 * 1024.0)), ECsvCustomStatOp::Set)
```

<a id="sym-1192807"></a>

## LlmGetActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7707 · function

```
uint8 LlmGetActiveTag()
```

AST · строки 7707–7707

```
7707 Возвращает 0
```

<a id="sym-1192808"></a>

## ArraySlackTrackInit

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7708 · function

```
void ArraySlackTrackInit()
```

AST · строки 7708–7708

```
7708 Пустое тело функции.
```

<a id="sym-1192809"></a>

## ArraySlackTrackGenerateReport

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7709 · function

```
void ArraySlackTrackGenerateReport(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 7709–7709

```
7709 Пустое тело функции.
```

<a id="sym-1192810"></a>

## FArraySlackTrackingHeader::AddAllocation

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7710 · function

```
void FArraySlackTrackingHeader::AddAllocation()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER → #else // #if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

AST · строки 7710–7710

```
7710 Пустое тело функции.
```

<a id="sym-1192811"></a>

## FArraySlackTrackingHeader::RemoveAllocation

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7711 · function

```
void FArraySlackTrackingHeader::RemoveAllocation()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER → #else // #if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

AST · строки 7711–7711

```
7711 Пустое тело функции.
```

<a id="sym-1192812"></a>

## FArraySlackTrackingHeader::UpdateNumUsed

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7712 · function

```
void FArraySlackTrackingHeader::UpdateNumUsed(int64 NewNumUsed)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER → #else // #if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

AST · строки 7712–7712

```
7712 Пустое тело функции.
```

<a id="sym-1192813"></a>

## FArraySlackTrackingHeader::Realloc

Source/Runtime/Core/Private/HAL/LLM/LLM.cpp, строка 7714 · function

```
FORCENOINLINE void * FArraySlackTrackingHeader::Realloc(void * Ptr,int64 Count,uint64 ElemSize,int32 Alignment)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_LOW_LEVEL_MEM_TRACKER → #else // #if ENABLE_LOW_LEVEL_MEM_TRACKER
#if UE_ENABLE_ARRAY_SLACK_TRACKING
```

Возвращает результат FMemory::Realloc с аргументами Ptr, Count * ElemSize, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7714–7717

```
7716 Возвращает FMemory::Realloc(Ptr, Count * ElemSize, Alignment)
```

<a id="sym-1192814"></a>

## UE::LLMPrivate::FLLMAllocator::FLLMAllocator

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 25 · prototype

```
UE::LLMPrivate::FLLMAllocator::FLLMAllocator()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192633)

<a id="sym-1192815"></a>

## UE::LLMPrivate::FLLMAllocator::~FLLMAllocator

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 26 · prototype

```
UE::LLMPrivate::FLLMAllocator::~FLLMAllocator()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192634)

<a id="sym-1192816"></a>

## UE::LLMPrivate::FLLMAllocator::Get

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 28 · prototype

```
FLLMAllocator * & UE::LLMPrivate::FLLMAllocator::Get()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192632)

<a id="sym-1192817"></a>

## UE::LLMPrivate::FLLMAllocator::Initialize

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 30 · prototype

```
void UE::LLMPrivate::FLLMAllocator::Initialize(LLMAllocFunction InAlloc,LLMFreeFunction InFree,int32 InPageSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192635)

<a id="sym-1192818"></a>

## UE::LLMPrivate::FLLMAllocator::Clear

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 31 · prototype

```
void UE::LLMPrivate::FLLMAllocator::Clear()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192636)

<a id="sym-1192819"></a>

## UE::LLMPrivate::FLLMAllocator::Alloc

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 32 · prototype

```
void * UE::LLMPrivate::FLLMAllocator::Alloc(size_t Size)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192638)

<a id="sym-1192820"></a>

## UE::LLMPrivate::FLLMAllocator::Malloc

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 33 · prototype

```
void * UE::LLMPrivate::FLLMAllocator::Malloc(size_t Size)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192637)

<a id="sym-1192821"></a>

## UE::LLMPrivate::FLLMAllocator::Free

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 34 · prototype

```
void UE::LLMPrivate::FLLMAllocator::Free(void * Ptr,size_t Size)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192639)

<a id="sym-1192822"></a>

## UE::LLMPrivate::FLLMAllocator::Realloc

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 35 · prototype

```
void * UE::LLMPrivate::FLLMAllocator::Realloc(void * Ptr,size_t OldSize,size_t NewSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192640)

<a id="sym-1192823"></a>

## UE::LLMPrivate::FLLMAllocator::GetTotal

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 36 · prototype

```
int64 UE::LLMPrivate::FLLMAllocator::GetTotal() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192641)

<a id="sym-1192824"></a>

## UE::LLMPrivate::FLLMAllocator::New

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 39 · function

```
T * UE::LLMPrivate::FLLMAllocator::New(ArgsType &&...Args)
```

AST · строки 39–44

```
41 Объявляет — T* Ptr = reinterpret_cast<T*>(Alloc(sizeof(T)));
42 Операция — new (Ptr) T(Forward<ArgsType>(Args)...)
43 Возвращает Ptr
```

<a id="sym-1192825"></a>

## UE::LLMPrivate::FLLMAllocator::Delete

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 47 · function

```
void UE::LLMPrivate::FLLMAllocator::Delete(T * Ptr)
```

AST · строки 47–54

```
49 Если (Ptr)
51   Вызывает Ptr->~T()
52   Вызывает Free(Ptr, sizeof(T))
```

<a id="sym-1192826"></a>

## UE::LLMPrivate::FLLMAllocator::GetPlatformAlloc

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 56 · function

```
LLMAllocFunction UE::LLMPrivate::FLLMAllocator::GetPlatformAlloc()
```

AST · строки 56–59

```
58 Возвращает PlatformAlloc
```

<a id="sym-1192827"></a>

## UE::LLMPrivate::FLLMAllocator::GetPlatformFree

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 60 · function

```
LLMFreeFunction UE::LLMPrivate::FLLMAllocator::GetPlatformFree()
```

AST · строки 60–63

```
62 Возвращает PlatformFree
```

<a id="sym-1192828"></a>

## UE::LLMPrivate::FLLMAllocator::AllocPages

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 66 · prototype

```
void * UE::LLMPrivate::FLLMAllocator::AllocPages(size_t Size)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192642)

<a id="sym-1192829"></a>

## UE::LLMPrivate::FLLMAllocator::FreePages

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 67 · prototype

```
void UE::LLMPrivate::FLLMAllocator::FreePages(void * Ptr,size_t Size)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192643)

<a id="sym-1192830"></a>

## UE::LLMPrivate::FLLMAllocator::GetBinIndex

Source/Runtime/Core/Private/HAL/LLM/LLMAllocator.h, строка 68 · prototype

```
int32 UE::LLMPrivate::FLLMAllocator::GetBinIndex(size_t Size) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192644)

<a id="sym-1192831"></a>

## GlobalRegisterTagDeclaration

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 22 · prototype

```
void GlobalRegisterTagDeclaration(FLLMTagDeclaration & TagDeclaration)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192476)

<a id="sym-1192832"></a>

## UE::LLMPrivate::CsvWriter::FColumnKey::operator ==

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 36 · prototype

```
bool UE::LLMPrivate::CsvWriter::FColumnKey::operator ==(const FColumnKey & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1192833"></a>

## UE::LLMPrivate::CsvWriter::GetTypeHash

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 38 · function

```
uint32 UE::LLMPrivate::CsvWriter::GetTypeHash(const FColumnKey & Key)
```

AST · строки 38–42

```
40 Объявляет — constexpr uint32 HashPrime = 101;
41 Возвращает ::GetTypeHash(Key.SystemsTag) * HashPrime + ::GetTypeHash(Key.CodeOrContentTag)
```

<a id="sym-1192834"></a>

## UE::LLMPrivate::FTagDataNameKey::FTagDataNameKey

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 59 · function

```
UE::LLMPrivate::FTagDataNameKey::FTagDataNameKey(FName InName,ELLMTagSet InTagSet)
```

AST · строки 59–63

```
59 Инициализирует — : Name(InName), TagSet(InTagSet)
62 Пустое тело функции.
```

<a id="sym-1192835"></a>

## UE::LLMPrivate::GetTypeHash

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 65 · function

```
uint32 UE::LLMPrivate::GetTypeHash(const FTagDataNameKey & Key)
```

AST · строки 65–69

```
67 Объявляет — constexpr uint32 HashPrime = 101;
68 Возвращает GetTypeHash(Key.Name) + HashPrime * static_cast<uint32>(Key.TagSet)
```

<a id="sym-1192836"></a>

## UE::LLMPrivate::operator ==

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 71 · function

```
bool UE::LLMPrivate::operator ==(const FTagDataNameKey & A,const FTagDataNameKey & B)
```

AST · строки 71–74

```
73 Возвращает A.Name == B.Name && A.TagSet == B.TagSet
```

<a id="sym-1192837"></a>

## UE::LLMPrivate::operator !=

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 76 · function

```
bool UE::LLMPrivate::operator !=(const FTagDataNameKey & A,const FTagDataNameKey & B)
```

AST · строки 76–79

```
78 Возвращает (A.Name != B.Name || A.TagSet != B.TagSet)
```

<a id="sym-1192838"></a>

## UE::LLMPrivate::FTagDataNameKey::FTagDataNameKey

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 81 · prototype

```
UE::LLMPrivate::FTagDataNameKey::FTagDataNameKey()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1192839"></a>

## UE::LLMPrivate::FTagData::FTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 91 · prototype

```
UE::LLMPrivate::FTagData::FTagData(FName InName,ELLMTagSet InTagSet,FName InDisplayName,FName InParentName,FName InStatName,FName InSummaryStatName,bool bInHasEnumTag,ELLMTag InEnumTag,ETagReferenceSource InReferenceSource)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192655)

<a id="sym-1192840"></a>

## UE::LLMPrivate::FTagData::FTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 93 · prototype

```
UE::LLMPrivate::FTagData::FTagData(FName InName,ELLMTagSet InTagSet,FName InDisplayName,const FTagData * InParent,FName InStatName,FName InSummaryStatName,bool bInHasEnumTag,ELLMTag InEnumTag,ETagReferenceSource InReferenceSource)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192656)

<a id="sym-1192841"></a>

## UE::LLMPrivate::FTagData::~FTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 95 · prototype

```
UE::LLMPrivate::FTagData::~FTagData()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192658)

<a id="sym-1192842"></a>

## UE::LLMPrivate::FTagData::IsParentConstructed

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 97 · prototype

```
bool UE::LLMPrivate::FTagData::IsParentConstructed() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192660)

<a id="sym-1192843"></a>

## UE::LLMPrivate::FTagData::IsFinishConstructed

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 98 · prototype

```
bool UE::LLMPrivate::FTagData::IsFinishConstructed() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192659)

<a id="sym-1192844"></a>

## UE::LLMPrivate::FTagData::GetName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 99 · prototype

```
FName UE::LLMPrivate::FTagData::GetName() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192661)

<a id="sym-1192845"></a>

## UE::LLMPrivate::FTagData::GetDisplayName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 100 · prototype

```
FName UE::LLMPrivate::FTagData::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192662)

<a id="sym-1192846"></a>

## UE::LLMPrivate::FTagData::GetDisplayPath

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 101 · prototype

```
void UE::LLMPrivate::FTagData::GetDisplayPath(FStringBuilderBase & Result,int32 MaxLen=-1) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192663)

<a id="sym-1192847"></a>

## UE::LLMPrivate::FTagData::AppendDisplayPath

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 102 · prototype

```
void UE::LLMPrivate::FTagData::AppendDisplayPath(FStringBuilderBase & Result,int32 MaxLen=-1) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192664)

<a id="sym-1192848"></a>

## UE::LLMPrivate::FTagData::GetParent

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 103 · prototype

```
const FTagData * UE::LLMPrivate::FTagData::GetParent() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192665)

<a id="sym-1192849"></a>

## UE::LLMPrivate::FTagData::GetParentName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 104 · prototype

```
FName UE::LLMPrivate::FTagData::GetParentName() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192666)

<a id="sym-1192850"></a>

## UE::LLMPrivate::FTagData::GetParentNameSafeBeforeFinishConstruct

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 105 · prototype

```
FName UE::LLMPrivate::FTagData::GetParentNameSafeBeforeFinishConstruct() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192667)

<a id="sym-1192851"></a>

## UE::LLMPrivate::FTagData::GetStatName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 106 · prototype

```
FName UE::LLMPrivate::FTagData::GetStatName() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192668)

<a id="sym-1192852"></a>

## UE::LLMPrivate::FTagData::GetSummaryStatName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 107 · prototype

```
FName UE::LLMPrivate::FTagData::GetSummaryStatName() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192669)

<a id="sym-1192853"></a>

## UE::LLMPrivate::FTagData::GetEnumTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 108 · prototype

```
ELLMTag UE::LLMPrivate::FTagData::GetEnumTag() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192670)

<a id="sym-1192854"></a>

## UE::LLMPrivate::FTagData::GetTagSet

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 109 · prototype

```
ELLMTagSet UE::LLMPrivate::FTagData::GetTagSet() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192671)

<a id="sym-1192855"></a>

## UE::LLMPrivate::FTagData::HasEnumTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 110 · prototype

```
bool UE::LLMPrivate::FTagData::HasEnumTag() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192672)

<a id="sym-1192856"></a>

## UE::LLMPrivate::FTagData::GetContainingEnumTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 111 · prototype

```
const FTagData * UE::LLMPrivate::FTagData::GetContainingEnumTagData() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192673)

<a id="sym-1192857"></a>

## UE::LLMPrivate::FTagData::GetContainingEnum

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 112 · prototype

```
ELLMTag UE::LLMPrivate::FTagData::GetContainingEnum() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192674)

<a id="sym-1192858"></a>

## UE::LLMPrivate::FTagData::GetReferenceSource

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 113 · prototype

```
ETagReferenceSource UE::LLMPrivate::FTagData::GetReferenceSource() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192675)

<a id="sym-1192859"></a>

## UE::LLMPrivate::FTagData::GetIndex

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 114 · prototype

```
int32 UE::LLMPrivate::FTagData::GetIndex() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192676)

<a id="sym-1192860"></a>

## UE::LLMPrivate::FTagData::IsReportable

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 115 · prototype

```
bool UE::LLMPrivate::FTagData::IsReportable() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192677)

<a id="sym-1192861"></a>

## UE::LLMPrivate::FTagData::IsStatsReportable

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 116 · prototype

```
bool UE::LLMPrivate::FTagData::IsStatsReportable() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192678)

<a id="sym-1192862"></a>

## UE::LLMPrivate::FTagData::IsTraceReportable

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 117 · prototype

```
bool UE::LLMPrivate::FTagData::IsTraceReportable() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192679)

<a id="sym-1192863"></a>

## UE::LLMPrivate::FTagData::SetParent

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 119 · prototype

```
void UE::LLMPrivate::FTagData::SetParent(const FTagData * InParent)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192680)

<a id="sym-1192864"></a>

## UE::LLMPrivate::FTagData::SetIndex

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 120 · prototype

```
void UE::LLMPrivate::FTagData::SetIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192687)

<a id="sym-1192865"></a>

## UE::LLMPrivate::FTagData::SetIsReportable

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 121 · prototype

```
void UE::LLMPrivate::FTagData::SetIsReportable(bool bInReportable)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192688)

<a id="sym-1192866"></a>

## UE::LLMPrivate::FTagData::SetIsTraceReportable

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 122 · prototype

```
void UE::LLMPrivate::FTagData::SetIsTraceReportable(bool bInTraceReportable)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192689)

<a id="sym-1192867"></a>

## UE::LLMPrivate::FTagData::SetFinishConstructed

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 123 · prototype

```
void UE::LLMPrivate::FTagData::SetFinishConstructed()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192686)

<a id="sym-1192868"></a>

## UE::LLMPrivate::FTagData::FTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 126 · prototype

```
UE::LLMPrivate::FTagData::FTagData(ELLMTag InEnumTag)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192657)

Комментарий исходника

```
These functions are normally invalid - these properties should be immutable - but are called for EnumTags during bootstrapping
```

<a id="sym-1192869"></a>

## UE::LLMPrivate::FTagData::SetName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 127 · prototype

```
void UE::LLMPrivate::FTagData::SetName(FName InName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192681)

<a id="sym-1192870"></a>

## UE::LLMPrivate::FTagData::SetDisplayName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 128 · prototype

```
void UE::LLMPrivate::FTagData::SetDisplayName(FName InDisplayName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192682)

<a id="sym-1192871"></a>

## UE::LLMPrivate::FTagData::SetStatName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 129 · prototype

```
void UE::LLMPrivate::FTagData::SetStatName(FName InStatName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192683)

<a id="sym-1192872"></a>

## UE::LLMPrivate::FTagData::SetSummaryStatName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 130 · prototype

```
void UE::LLMPrivate::FTagData::SetSummaryStatName(FName InSummaryStatName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192684)

<a id="sym-1192873"></a>

## UE::LLMPrivate::FTagData::SetParentName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 131 · prototype

```
void UE::LLMPrivate::FTagData::SetParentName(FName InParentName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192685)

<a id="sym-1192874"></a>

## UE::LLMPrivate::FTagData::IsUsedAsDisplayParent

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 134 · prototype

```
bool UE::LLMPrivate::FTagData::IsUsedAsDisplayParent() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192690)

<a id="sym-1192875"></a>

## GetData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 177 · function

```
UE::LLMPrivate::FTagData ** GetData(UE::LLMPrivate::FTagDataArray & Array)
```

Возвращает результат Array.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Array.GetData()
```

<a id="sym-1192876"></a>

## GetNum

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 181 · function

```
UE::LLMPrivate::FTagDataArray::SizeType GetNum(UE::LLMPrivate::FTagDataArray & Array)
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает Array.Num()
```

<a id="sym-1192877"></a>

## UE::LLMPrivate::FTrackerTagSizeData::GetSize

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 201 · function

```
int64 UE::LLMPrivate::FTrackerTagSizeData::GetSize(UE::LLM::ESizeParams SizeParams) const
```

AST · строки 201–218

```
203 Объявляет — int64 CurrentSize = Size;
205 Ветка препроцессора — #if LLM_ENABLED_TRACK_PEAK_MEMORY
206   Если (EnumHasAnyFlags(SizeParams, UE::LLM::ESizeParams::ReportPeak))
208     Записывает в CurrentSize значение PeakSize
212 Если (EnumHasAnyFlags(SizeParams, UE::LLM::ESizeParams::RelativeToSnapshot))
214   Записывает в CurrentSize значение FMath::Clamp<int64>(CurrentSize - SizeInSnapshot, 0, INT64_MAX)
217 Возвращает CurrentSize
```

<a id="sym-1192878"></a>

## UE::LLMPrivate::FTrackerTagSizeData::CaptureSnapshot

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 220 · function

```
void UE::LLMPrivate::FTrackerTagSizeData::CaptureSnapshot()
```

Выполняет присваивание SizeInSnapshot из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в SizeInSnapshot значение Size
```

<a id="sym-1192879"></a>

## UE::LLMPrivate::FTrackerTagSizeData::ClearSnapshot

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 225 · function

```
void UE::LLMPrivate::FTrackerTagSizeData::ClearSnapshot()
```

Выполняет присваивание SizeInSnapshot из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в SizeInSnapshot значение 0
```

<a id="sym-1192880"></a>

## LLMGetTagUniqueName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 245 · prototype

```
FName LLMGetTagUniqueName(ELLMTag Tag)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192451)

<a id="sym-1192881"></a>

## UE::LLMPrivate::FLLMCsvWriter::FLLMCsvWriter

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 274 · prototype

```
UE::LLMPrivate::FLLMCsvWriter::FLLMCsvWriter()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192777)

<a id="sym-1192882"></a>

## UE::LLMPrivate::FLLMCsvWriter::~FLLMCsvWriter

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 275 · prototype

```
UE::LLMPrivate::FLLMCsvWriter::~FLLMCsvWriter()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192778)

<a id="sym-1192883"></a>

## UE::LLMPrivate::FLLMCsvWriter::SetTracker

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 277 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::SetTracker(ELLMTracker InTracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192782)

<a id="sym-1192884"></a>

## UE::LLMPrivate::FLLMCsvWriter::Clear

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 278 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::Clear()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192779)

<a id="sym-1192885"></a>

## UE::LLMPrivate::FLLMCsvWriter::Publish

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 280 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::Publish(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalTagData,const FTagData * OverrideUntaggedTagData,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192783)

<a id="sym-1192886"></a>

## UE::LLMPrivate::FLLMCsvWriter::OnPreFork

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 284 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::OnPreFork()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192780)

<a id="sym-1192887"></a>

## UE::LLMPrivate::FLLMCsvWriter::Flush

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 286 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::Flush(bool IsOnCrash)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192781)

<a id="sym-1192888"></a>

## UE::LLMPrivate::FLLMCsvWriter::Write

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 289 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::Write(FStringView Text)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192785)

<a id="sym-1192889"></a>

## UE::LLMPrivate::FLLMCsvWriter::GetTrackerCsvName

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 290 · prototype

```
const TCHAR * UE::LLMPrivate::FLLMCsvWriter::GetTrackerCsvName(ELLMTracker InTracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192784)

<a id="sym-1192890"></a>

## UE::LLMPrivate::FLLMCsvWriter::CreateArchive

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 292 · prototype

```
bool UE::LLMPrivate::FLLMCsvWriter::CreateArchive(FLLMGlobals & LLMRef)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192786)

<a id="sym-1192891"></a>

## UE::LLMPrivate::FLLMCsvWriter::UpdateColumns

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 293 · prototype

```
bool UE::LLMPrivate::FLLMCsvWriter::UpdateColumns(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192787)

<a id="sym-1192892"></a>

## UE::LLMPrivate::FLLMCsvWriter::WriteHeader

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 294 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::WriteHeader(FLLMGlobals & LLMRef,const FTagData * OverrideTrackedTotalTagData,const FTagData * OverrideUntaggedTagData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192789)

<a id="sym-1192893"></a>

## UE::LLMPrivate::FLLMCsvWriter::AddRow

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 295 · prototype

```
void UE::LLMPrivate::FLLMCsvWriter::AddRow(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalName,const FTagData * OverrideUntaggedName,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192791)

<a id="sym-1192894"></a>

## UE::LLMPrivate::FLLMTraceWriter::FLLMTraceWriter

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 313 · prototype

```
UE::LLMPrivate::FLLMTraceWriter::FLLMTraceWriter()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192794)

<a id="sym-1192895"></a>

## UE::LLMPrivate::FLLMTraceWriter::SetTracker

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 314 · prototype

```
void UE::LLMPrivate::FLLMTraceWriter::SetTracker(ELLMTracker InTracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192795)

<a id="sym-1192896"></a>

## UE::LLMPrivate::FLLMTraceWriter::Clear

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 315 · prototype

```
void UE::LLMPrivate::FLLMTraceWriter::Clear()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192796)

<a id="sym-1192897"></a>

## UE::LLMPrivate::FLLMTraceWriter::Publish

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 316 · prototype

```
void UE::LLMPrivate::FLLMTraceWriter::Publish(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalName,const FTagData * OverrideUntaggedName,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192798)

<a id="sym-1192898"></a>

## UE::LLMPrivate::FLLMTraceWriter::GetTagId

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 321 · prototype

```
const void * UE::LLMPrivate::FLLMTraceWriter::GetTagId(const FTagData * TagData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192797)

<a id="sym-1192899"></a>

## UE::LLMPrivate::FLLMTraceWriter::SendTagDeclaration

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 322 · prototype

```
void UE::LLMPrivate::FLLMTraceWriter::SendTagDeclaration(const FTagData * TagData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192800)

<a id="sym-1192900"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::FLLMCsvProfilerWriter

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 334 · prototype

```
UE::LLMPrivate::FLLMCsvProfilerWriter::FLLMCsvProfilerWriter()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192801)

<a id="sym-1192901"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::Clear

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 335 · prototype

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::Clear()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192802)

<a id="sym-1192902"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::SetTracker

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 336 · prototype

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::SetTracker(ELLMTracker InTracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192803)

<a id="sym-1192903"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::Publish

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 337 · prototype

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::Publish(FLLMGlobals & LLMRef,const FTrackerTagSizeMap & TagSizes,const FTagData * OverrideTrackedTotalName,const FTagData * OverrideUntaggedName,int64 TrackedTotal,UE::LLM::ESizeParams SizeParams)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192804)

<a id="sym-1192904"></a>

## UE::LLMPrivate::FLLMCsvProfilerWriter::RecordTagToCsv

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 341 · prototype

```
void UE::LLMPrivate::FLLMCsvProfilerWriter::RecordTagToCsv(int32 CsvCategoryIndex,const CsvWriter::FColumnKey & ColumnKey,int64 Size)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192806)

<a id="sym-1192905"></a>

## UE::LLMPrivate::FLLMThreadState::FLLMThreadState

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 354 · prototype

```
UE::LLMPrivate::FLLMThreadState::FLLMThreadState()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192757)

<a id="sym-1192906"></a>

## UE::LLMPrivate::FLLMThreadState::~FLLMThreadState

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 355 · prototype

```
UE::LLMPrivate::FLLMThreadState::~FLLMThreadState()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192758)

<a id="sym-1192907"></a>

## UE::LLMPrivate::FLLMThreadState::Clear

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 357 · prototype

```
void UE::LLMPrivate::FLLMThreadState::Clear()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192759)

<a id="sym-1192908"></a>

## UE::LLMPrivate::FLLMThreadState::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 359 · prototype

```
void UE::LLMPrivate::FLLMThreadState::PushTag(const FTagData * TagData,ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192760)

<a id="sym-1192909"></a>

## UE::LLMPrivate::FLLMThreadState::PopTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 360 · prototype

```
void UE::LLMPrivate::FLLMThreadState::PopTag(ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192761)

<a id="sym-1192910"></a>

## UE::LLMPrivate::FLLMThreadState::GetTopTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 361 · prototype

```
const FTagData * UE::LLMPrivate::FLLMThreadState::GetTopTag(ELLMTagSet TagSet) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192762)

<a id="sym-1192911"></a>

## UE::LLMPrivate::FLLMThreadState::TrackAllocation

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 362 · prototype

```
void UE::LLMPrivate::FLLMThreadState::TrackAllocation(const void * Ptr,int64 Size,FLLMGlobals & LLMRef,ELLMTracker Tracker,ELLMAllocType AllocType,bool bTrackInMemPro,FAllocationGroup * & OutGroup)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192767)

<a id="sym-1192912"></a>

## UE::LLMPrivate::FLLMThreadState::FindOrAddTrackingData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 364 · prototype

```
FAllocationGroupTrackingData & UE::LLMPrivate::FLLMThreadState::FindOrAddTrackingData(const FActiveTags & ActiveTags,FAllocationGroup * AllocationGroup)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192766)

<a id="sym-1192913"></a>

## UE::LLMPrivate::FLLMThreadState::TrackFree

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 366 · prototype

```
void UE::LLMPrivate::FLLMThreadState::TrackFree(const void * Ptr,int64 Size,ELLMTracker Tracker,ELLMAllocType AllocType,FAllocationGroup * AllocationGroup,bool bTrackInMemPro)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192768)

<a id="sym-1192914"></a>

## UE::LLMPrivate::FLLMThreadState::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 368 · prototype

```
void UE::LLMPrivate::FLLMThreadState::TrackMemory(int64 Amount,FLLMGlobals & LLMRef,ELLMTracker Tracker,ELLMAllocType AllocType,const FTagData * TagData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192769)

<a id="sym-1192915"></a>

## UE::LLMPrivate::FLLMThreadState::TrackMoved

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 370 · prototype

```
void UE::LLMPrivate::FLLMThreadState::TrackMoved(const void * Dest,const void * Source,int64 Size,ELLMTracker Tracker,FAllocationGroup * AllocationGroup)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192770)

<a id="sym-1192916"></a>

## UE::LLMPrivate::FLLMThreadState::LockSharedData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 373 · prototype

```
void UE::LLMPrivate::FLLMThreadState::LockSharedData(bool bLock)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192771)

<a id="sym-1192917"></a>

## UE::LLMPrivate::FLLMThreadState::FetchAndClearTagSizes

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 374 · prototype

```
void UE::LLMPrivate::FLLMThreadState::FetchAndClearTagSizes(FMapActiveTagsToAllocationGroupTrackingData & OutDatas,int64 * OutAllocTypeAmounts,EPruningLevel PruningLevel)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192772)

<a id="sym-1192918"></a>

## UE::LLMPrivate::FLLMThreadState::ClearAllocTypeAmounts

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 377 · prototype

```
void UE::LLMPrivate::FLLMThreadState::ClearAllocTypeAmounts()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192774)

<a id="sym-1192919"></a>

## UE::LLMPrivate::FLLMThreadState::GetActiveTags

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 379 · prototype

```
FActiveTags UE::LLMPrivate::FLLMThreadState::GetActiveTags(FLLMGlobals & LLMRef) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192765)

<a id="sym-1192920"></a>

## UE::LLMPrivate::FLLMThreadState::BeginActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 380 · prototype

```
void UE::LLMPrivate::FLLMThreadState::BeginActiveSetsChange(TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator> & AllocationGroupTrackingDatas)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192763)

<a id="sym-1192921"></a>

## UE::LLMPrivate::FLLMThreadState::EndActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 382 · prototype

```
void UE::LLMPrivate::FLLMThreadState::EndActiveSetsChange(const FActiveTags & NewDefaults,TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator> & AllocationGroupTrackingDatas)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192764)

<a id="sym-1192922"></a>

## UE::LLMPrivate::FLLMTracker::FInPtr::FInPtr

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 409 · function

```
UE::LLMPrivate::FLLMTracker::FInPtr::FInPtr(const void * InPtr)
```

AST · строки 409–419

```
410 Инициализирует — : Ptr(InPtr)
411 Ветка препроцессора — #if PLATFORM_STORES_DATA_IN_POINTER_HIGH_BITS
416   Операция — static_assert(sizeof(void*) == 8);
417   Записывает в Ptr значение reinterpret_cast<const void*>(reinterpret_cast<uintptr_t>(Ptr) & 0x0000'ffff'ffff'ffff)
```

<a id="sym-1192923"></a>

## UE::LLMPrivate::FLLMTracker::FInPtr::operator const void*

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 420 · function

```
UE::LLMPrivate::FLLMTracker::FInPtr::operator const void*()
```

Границы Ctags · строки 420–423

```
422 Возвращает Ptr
```

<a id="sym-1192924"></a>

## UE::LLMPrivate::FLLMTracker::FLLMTracker

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 427 · prototype

```
UE::LLMPrivate::FLLMTracker::FLLMTracker(FLLMGlobals & InLLM)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192697)

<a id="sym-1192925"></a>

## UE::LLMPrivate::FLLMTracker::~FLLMTracker

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 428 · prototype

```
UE::LLMPrivate::FLLMTracker::~FLLMTracker()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192698)

<a id="sym-1192926"></a>

## UE::LLMPrivate::FLLMTracker::Initialize

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 430 · prototype

```
void UE::LLMPrivate::FLLMTracker::Initialize(ELLMTracker InTracker,FLLMAllocator * InAllocator)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192699)

<a id="sym-1192927"></a>

## UE::LLMPrivate::FLLMTracker::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 432 · prototype

```
void UE::LLMPrivate::FLLMTracker::PushTag(ELLMTag EnumTag,ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192702)

<a id="sym-1192928"></a>

## UE::LLMPrivate::FLLMTracker::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 433 · prototype

```
void UE::LLMPrivate::FLLMTracker::PushTag(FName Tag,bool bInIsStatTag,ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192703)

<a id="sym-1192929"></a>

## UE::LLMPrivate::FLLMTracker::PushTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 434 · prototype

```
void UE::LLMPrivate::FLLMTracker::PushTag(const FTagData * TagData,ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192704)

<a id="sym-1192930"></a>

## UE::LLMPrivate::FLLMTracker::PopTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 435 · prototype

```
void UE::LLMPrivate::FLLMTracker::PopTag(ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192705)

<a id="sym-1192931"></a>

## UE::LLMPrivate::FLLMTracker::TrackAllocation

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 436 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackAllocation(FInPtr Ptr,int64 Size,FName DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192707)

<a id="sym-1192932"></a>

## UE::LLMPrivate::FLLMTracker::TrackAllocation

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 437 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackAllocation(FInPtr Ptr,int64 Size,ELLMTag DefaultTag,ELLMAllocType AllocType,bool bTrackInMemPro)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192706)

<a id="sym-1192933"></a>

## UE::LLMPrivate::FLLMTracker::TrackFree

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 438 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackFree(FInPtr Ptr,ELLMAllocType AllocType,bool bTrackInMemPro)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192709)

<a id="sym-1192934"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 439 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag(int64 Amount,FName DefaultTag,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192711)

<a id="sym-1192935"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 440 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag(int64 Amount,ELLMTag DefaultTag,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192712)

<a id="sym-1192936"></a>

## UE::LLMPrivate::FLLMTracker::OnAllocMoved

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 441 · prototype

```
void UE::LLMPrivate::FLLMTracker::OnAllocMoved(FInPtr Dest,FInPtr Source,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192710)

<a id="sym-1192937"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 443 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackMemory(ELLMTag EnumTag,int64 Amount,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192714)

<a id="sym-1192938"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 444 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackMemory(FName TagName,ELLMTagSet TagSet,int64 Amount,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192715)

<a id="sym-1192939"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 445 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackMemory(const FTagData * TagData,int64 Amount,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192716)

<a id="sym-1192940"></a>

## UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 448 · prototype

```
void UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory(FName TagName,ELLMTagSet TagSet,bool bInIsStatTag,int64 Amount,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192717)

Комментарий исходника

```
This will pause/unpause tracking, and also manually increment a given tag
```

<a id="sym-1192941"></a>

## UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 449 · prototype

```
void UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory(ELLMTag EnumTag,int64 Amount,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192718)

<a id="sym-1192942"></a>

## UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 450 · prototype

```
void UE::LLMPrivate::FLLMTracker::PauseAndTrackMemory(const FTagData * TagData,int64 Amount,ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192719)

<a id="sym-1192943"></a>

## UE::LLMPrivate::FLLMTracker::Pause

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 451 · prototype

```
void UE::LLMPrivate::FLLMTracker::Pause(ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192720)

<a id="sym-1192944"></a>

## UE::LLMPrivate::FLLMTracker::Unpause

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 452 · prototype

```
void UE::LLMPrivate::FLLMTracker::Unpause(ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192721)

<a id="sym-1192945"></a>

## UE::LLMPrivate::FLLMTracker::IsPaused

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 453 · prototype

```
bool UE::LLMPrivate::FLLMTracker::IsPaused(ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192722)

<a id="sym-1192946"></a>

## UE::LLMPrivate::FLLMTracker::Clear

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 455 · prototype

```
void UE::LLMPrivate::FLLMTracker::Clear()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192723)

<a id="sym-1192947"></a>

## UE::LLMPrivate::FLLMTracker::DumpForkedAllocationInfo

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 461 · prototype

```
bool UE::LLMPrivate::FLLMTracker::DumpForkedAllocationInfo()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192736)

Комментарий исходника

```
Dump the allocation count and size for each tag, along with the proportion that is private/shared/unreferenced
on linux machines. This will dump to a CSV in the project Saved/LLM directory with a separate file for each
tracker and forked child. Integers will be appended to the filename to prevent overwrites. Returns false
if the memory information can't be retrieved (likely because it's not on a supported platform)
```

<a id="sym-1192948"></a>

## UE::LLMPrivate::FLLMTracker::DumpTags

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 465 · prototype

```
bool UE::LLMPrivate::FLLMTracker::DumpTags()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192737)

Комментарий исходника

```
Dump the list of all registered LLM tags and their properties to a CSV file, in the LLM's profiling directory
(Saved/Profiling/LLM/); see UE::LLM::GetLLMProfilingDir().
```

<a id="sym-1192949"></a>

## UE::LLMPrivate::FLLMTracker::PublishStats

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 467 · prototype

```
void UE::LLMPrivate::FLLMTracker::PublishStats(UE::LLM::ESizeParams SizeParam)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192733)

<a id="sym-1192950"></a>

## UE::LLMPrivate::FLLMTracker::PublishCsv

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 468 · prototype

```
void UE::LLMPrivate::FLLMTracker::PublishCsv(UE::LLM::ESizeParams SizeParam)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192738)

<a id="sym-1192951"></a>

## UE::LLMPrivate::FLLMTracker::PublishTrace

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 469 · prototype

```
void UE::LLMPrivate::FLLMTracker::PublishTrace(UE::LLM::ESizeParams SizeParam)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192739)

<a id="sym-1192952"></a>

## UE::LLMPrivate::FLLMTracker::PublishCsvProfiler

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 470 · prototype

```
void UE::LLMPrivate::FLLMTracker::PublishCsvProfiler(UE::LLM::ESizeParams SizeParam)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192740)

<a id="sym-1192953"></a>

## UE::LLMPrivate::FLLMTracker::OnPreFork

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 472 · prototype

```
void UE::LLMPrivate::FLLMTracker::OnPreFork()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192724)

<a id="sym-1192954"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::SetGroup

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 477 · prototype

```
void UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::SetGroup(FAllocationGroup * AllocationGroup)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192691) · [вариант 2](symbols-1193.md#sym-1192694)

<a id="sym-1192955"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetGroup

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 478 · prototype

```
FAllocationGroup * UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetGroup(FLLMGlobals & InLLMRef) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192692) · [вариант 2](symbols-1193.md#sym-1192695)

<a id="sym-1192956"></a>

## UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetCompressedTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 479 · prototype

```
int32 UE::LLMPrivate::FLLMTracker::FLowLevelAllocInfo::GetCompressedTag() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192693) · [вариант 2](symbols-1193.md#sym-1192696)

<a id="sym-1192957"></a>

## UE::LLMPrivate::FLLMTracker::SetTotalTags

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 493 · prototype

```
void UE::LLMPrivate::FLLMTracker::SetTotalTags(const FTagData * InOverrideUntaggedTagData,const FTagData * InOverrideTrackedTotalTagData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192725)

<a id="sym-1192958"></a>

## UE::LLMPrivate::FLLMTracker::Update

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 494 · prototype

```
void UE::LLMPrivate::FLLMTracker::Update()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192728)

<a id="sym-1192959"></a>

## UE::LLMPrivate::FLLMTracker::UpdateThreads

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 495 · prototype

```
void UE::LLMPrivate::FLLMTracker::UpdateThreads()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192732)

<a id="sym-1192960"></a>

## UE::LLMPrivate::FLLMTracker::OnTagsResorted

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 496 · prototype

```
void UE::LLMPrivate::FLLMTracker::OnTagsResorted(FTagDataArray & OldTagDatas)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192741)

<a id="sym-1192961"></a>

## UE::LLMPrivate::FLLMTracker::LockAllThreadsSharedData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 497 · prototype

```
void UE::LLMPrivate::FLLMTracker::LockAllThreadsSharedData(bool bLock)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192742)

<a id="sym-1192962"></a>

## UE::LLMPrivate::FLLMTracker::BeginActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 498 · prototype

```
void UE::LLMPrivate::FLLMTracker::BeginActiveSetsChange(TArray<TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator>,FDefaultLLMAllocator> & ThreadStateAllocationGroupTrackingDatas)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192743)

<a id="sym-1192963"></a>

## UE::LLMPrivate::FLLMTracker::EndActiveSetsChange

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 500 · prototype

```
void UE::LLMPrivate::FLLMTracker::EndActiveSetsChange(const FActiveTags & NewDefaults,TArray<TArray<FAllocationGroupTrackingData,FDefaultLLMAllocator>,FDefaultLLMAllocator> & ThreadStateAllocationGroupTrackingDatas)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192744)

<a id="sym-1192964"></a>

## UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 503 · prototype

```
void UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes(bool bUpdatePruning)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192729)

<a id="sym-1192965"></a>

## UE::LLMPrivate::FLLMTracker::CaptureTagSnapshot

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 504 · prototype

```
void UE::LLMPrivate::FLLMTracker::CaptureTagSnapshot()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192726)

<a id="sym-1192966"></a>

## UE::LLMPrivate::FLLMTracker::ClearTagSnapshot

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 505 · prototype

```
void UE::LLMPrivate::FLLMTracker::ClearTagSnapshot()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192727)

<a id="sym-1192967"></a>

## UE::LLMPrivate::FLLMTracker::GetTagAmount

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 507 · prototype

```
int64 UE::LLMPrivate::FLLMTracker::GetTagAmount(const FTagData * TagData,UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192753)

<a id="sym-1192968"></a>

## UE::LLMPrivate::FLLMTracker::SetTagAmountExternal

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 508 · prototype

```
void UE::LLMPrivate::FLLMTracker::SetTagAmountExternal(const FTagData * TagData,int64 Amount,bool bAddToTotal)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192754)

<a id="sym-1192969"></a>

## UE::LLMPrivate::FLLMTracker::SetTagAmountInUpdate

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 509 · prototype

```
void UE::LLMPrivate::FLLMTracker::SetTagAmountInUpdate(const FTagData * TagData,int64 Amount,bool bAddToTotal)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192755)

<a id="sym-1192970"></a>

## UE::LLMPrivate::FLLMTracker::GetActiveTagData

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 510 · prototype

```
const FTagData * UE::LLMPrivate::FLLMTracker::GetActiveTagData(ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192745)

<a id="sym-1192971"></a>

## UE::LLMPrivate::FLLMTracker::GetTagDatas

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 511 · prototype

```
TArray<const FTagData * > UE::LLMPrivate::FLLMTracker::GetTagDatas(ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192746)

<a id="sym-1192972"></a>

## UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmount

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 513 · prototype

```
void UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmount(TMap<FName,uint64> & OutTagsNamesWithAmount,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192748)

<a id="sym-1192973"></a>

## UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmountFiltered

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 514 · prototype

```
void UE::LLMPrivate::FLLMTracker::GetTagsNamesWithAmountFiltered(TMap<FName,uint64> & OutTagsNamesWithAmount,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192751)

<a id="sym-1192974"></a>

## UE::LLMPrivate::FLLMTracker::FindTagsForPtr

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 516 · prototype

```
bool UE::LLMPrivate::FLLMTracker::FindTagsForPtr(FInPtr InPtr,TArray<const FTagData *,TInlineAllocator<static_cast<int32> (ELLMTagSet::Max)>> & OutTags) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192752)

<a id="sym-1192975"></a>

## UE::LLMPrivate::FLLMTracker::GetAllocTypeAmount

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 518 · prototype

```
int64 UE::LLMPrivate::FLLMTracker::GetAllocTypeAmount(ELLMAllocType AllocType)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192756)

<a id="sym-1192976"></a>

## UE::LLMPrivate::FLLMTracker::GetTrackedTotal

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 520 · function

```
int64 UE::LLMPrivate::FLLMTracker::GetTrackedTotal(UE::LLM::ESizeParams SizeParams=UE::LLM::ESizeParams::Default) const
```

AST · строки 520–527

```
522 Если (EnumHasAnyFlags(SizeParams, UE::LLM::ESizeParams::RelativeToSnapshot))
524   Возвращает FMath::Clamp<int64>(TrackedTotal - TrackedTotalInSnapshot, 0, INT64_MAX)
526 Возвращает TrackedTotal
```

<a id="sym-1192977"></a>

## UE::LLMPrivate::FLLMTracker::EnumerateAllocations

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 533 · prototype

```
void UE::LLMPrivate::FLLMTracker::EnumerateAllocations(TFunctionRef<void (void * Ptr,int64 Size,FAllocationGroup * Group)> Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192750)

Комментарий исходника

```
Slow function for callers that need to examine every allocation. Thread-safe. Call outside of any LLM locks, and
in callback do not call LLM functions or allocate normally (use LLM internal allocator instead).
```

<a id="sym-1192978"></a>

## UE::LLMPrivate::FLLMTracker::GetOrCreateState

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 536 · prototype

```
FLLMThreadState * UE::LLMPrivate::FLLMTracker::GetOrCreateState()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192700)

<a id="sym-1192979"></a>

## UE::LLMPrivate::FLLMTracker::GetState

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 537 · prototype

```
FLLMThreadState * UE::LLMPrivate::FLLMTracker::GetState()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192701)

<a id="sym-1192980"></a>

## UE::LLMPrivate::FLLMTracker::TrackAllocationInActiveTags

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 538 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackAllocationInActiveTags(FInPtr Ptr,int64 Size,ELLMAllocType AllocType,FLLMThreadState * State,bool bTrackInMemPro)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192708)

<a id="sym-1192981"></a>

## UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 539 · prototype

```
void UE::LLMPrivate::FLLMTracker::TrackMemoryOfActiveTag(int64 Amount,const FTagData * TagData,ELLMAllocType AllocType,FLLMThreadState * State)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192713)

<a id="sym-1192982"></a>

## UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes_UpdateGroupAllocs

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 540 · prototype

```
void UE::LLMPrivate::FLLMTracker::FetchAndClearTagSizes_UpdateGroupAllocs(FAllocationGroup & AllocationGroup,const FAllocationGroupTrackingData & TrackingData,EPruningLevel PruningLevel)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192731)

<a id="sym-1192983"></a>

## UE::LLMPrivate::FLLMGlobals::ProcessCommandLineInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 592 · prototype

```
void UE::LLMPrivate::FLLMGlobals::ProcessCommandLineInner(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192514)

Комментарий исходника

```
Functions Forwarded to from FLowLevelMemTracker
```

<a id="sym-1192984"></a>

## UE::LLMPrivate::FLLMGlobals::GetTotalTrackedMemoryInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 593 · prototype

```
uint64 UE::LLMPrivate::FLLMGlobals::GetTotalTrackedMemoryInner(ELLMTracker Tracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192517)

<a id="sym-1192985"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 594 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner(ELLMTracker Tracker,const void * Ptr,uint64 Size,ELLMTag DefaultTag=ELLMTag::Untagged,ELLMAllocType AllocType=ELLMAllocType::None,bool bTrackInMemPro=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192518)

<a id="sym-1192986"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 596 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocInner(ELLMTracker Tracker,const void * Ptr,uint64 Size,FName DefaultTag,ELLMAllocType AllocType=ELLMAllocType::None,bool bTrackInMemPro=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192519)

<a id="sym-1192987"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelFreeInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 598 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelFreeInner(ELLMTracker Tracker,const void * Ptr,ELLMAllocType AllocType=ELLMAllocType::None,bool bTrackInMemPro=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192520)

<a id="sym-1192988"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 600 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner(ELLMTracker Tracker,int64 DeltaMemory,ELLMTag DefaultTag=ELLMTag::Untagged,ELLMAllocType AllocType=ELLMAllocType::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192521)

<a id="sym-1192989"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 601 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelChangeInMemoryUseInner(ELLMTracker Tracker,int64 DeltaMemory,FName DefaultTag,ELLMAllocType AllocType=ELLMAllocType::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192522)

<a id="sym-1192990"></a>

## UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocMovedInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 602 · prototype

```
void UE::LLMPrivate::FLLMGlobals::OnLowLevelAllocMovedInner(ELLMTracker Tracker,const void * Dest,const void * Source,ELLMAllocType AllocType=ELLMAllocType::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192523)

<a id="sym-1192991"></a>

## UE::LLMPrivate::FLLMGlobals::UpdateStatsPerFrameInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 604 · prototype

```
void UE::LLMPrivate::FLLMGlobals::UpdateStatsPerFrameInner(const TCHAR * LogName=nullptr)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192505)

<a id="sym-1192992"></a>

## UE::LLMPrivate::FLLMGlobals::TickInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 605 · prototype

```
void UE::LLMPrivate::FLLMGlobals::TickInner()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192506)

<a id="sym-1192993"></a>

## UE::LLMPrivate::FLLMGlobals::SetProgramSizeInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 606 · prototype

```
void UE::LLMPrivate::FLLMGlobals::SetProgramSizeInner(uint64 InProgramSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192513)

<a id="sym-1192994"></a>

## UE::LLMPrivate::FLLMGlobals::ExecInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 607 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::ExecInner(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192526)

<a id="sym-1192995"></a>

## UE::LLMPrivate::FLLMGlobals::IsTagSetActiveInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 608 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::IsTagSetActiveInner(ELLMTagSet Set)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192527)

<a id="sym-1192996"></a>

## UE::LLMPrivate::FLLMGlobals::IsTagSetScopeActiveInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 609 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::IsTagSetScopeActiveInner(ELLMTagSet Set)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192528)

<a id="sym-1192997"></a>

## UE::LLMPrivate::FLLMGlobals::IsTagSetRecordingActiveInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 610 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::IsTagSetRecordingActiveInner(ELLMTagSet Set)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192529)

<a id="sym-1192998"></a>

## UE::LLMPrivate::FLLMGlobals::ShouldReduceThreadsInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 611 · prototype

```
bool UE::LLMPrivate::FLLMGlobals::ShouldReduceThreadsInner()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192530)

<a id="sym-1192999"></a>

## UE::LLMPrivate::FLLMGlobals::GetActiveTagDataInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 612 · prototype

```
const FTagData * UE::LLMPrivate::FLLMGlobals::GetActiveTagDataInner(ELLMTracker Tracker,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192566)

<a id="sym-1193000"></a>

## UE::LLMPrivate::FLLMGlobals::RegisterPlatformTagInner

Source/Runtime/Core/Private/HAL/LLM/LLMPrivate.h, строка 613 · prototype

```
void UE::LLMPrivate::FLLMGlobals::RegisterPlatformTagInner(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag=-1)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192532)

