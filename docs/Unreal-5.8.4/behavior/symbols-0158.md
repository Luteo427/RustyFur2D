# Записи 157001–158000

[По модулям](README.md) · [Предыдущий том](symbols-0157.md) · [Следующий том](symbols-0159.md)

<a id="sym-157001"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 100 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddWidget(FText InName,TSharedRef<SWidget> InValueWidget)
```

[Разбор связанной реализации](symbols-0157.md#sym-156046)

Комментарий исходника

```
Add a generic widget without callbacks.
```

<a id="sym-157002"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 112 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddBoolean(FText InName,FBooleanCallbacks && BooleanCallbacks,FText ToolTipText=FText::FromString (""))
```

[Разбор связанной реализации](symbols-0157.md#sym-156047)

<a id="sym-157003"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 124 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddString(FText InName,FStringCallbacks && StringCallbacks,FText ToolTipText=FText::FromString (""),FText HintText=FText::FromString (""))
```

[Разбор связанной реализации](symbols-0157.md#sym-156054)

<a id="sym-157004"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 125 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString(FText InName,FStringCallbacks && StringCallbacks,bool InMakeRelative=true,FText ToolTipText=FText::FromString (""))
```

[Разбор связанной реализации](symbols-0157.md#sym-156062)

<a id="sym-157005"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 126 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddFileString(FText InName,FStringCallbacks && StringCallbacks,FString FileFilter=TEXT ("All files (*.*)|*.*"))
```

[Разбор связанной реализации](symbols-0157.md#sym-156070)

<a id="sym-157006"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 127 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString(FText InName,FStringCallbacks && StringCallbacks,const TCHAR * InType=nullptr)
```

[Разбор связанной реализации](symbols-0157.md#sym-156077)

<a id="sym-157007"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 143 · prototype

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddValue(FText InName,TTypeCallbacks<T> && TypeCallbacks,TInterval<T> Range=TInterval<T> (),bool bShowSpinner=false)
```

[Разбор связанной реализации](symbols-0158.md#sym-157029)

Комментарий исходника

```
Add a typed value widget, e.g. spinner for int or float.
```

<a id="sym-157008"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 145 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddInteger(FText InName,TTypeCallbacks<int32> && TypeCallbacks,FInt32Interval Range=FInt32Interval (),bool bShowSpinner=false)
```

[Разбор связанной реализации](symbols-0157.md#sym-156086)

<a id="sym-157009"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 146 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddFloat(FText InName,TTypeCallbacks<float> && TypeCallbacks,FFloatInterval Range=FFloatInterval (),bool bShowSpinner=false)
```

[Разбор связанной реализации](symbols-0157.md#sym-156087)

<a id="sym-157010"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddSubHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 148 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddSubHeading(const TCHAR * InName,FText InDisplayName,int32 SortOrder=0)
```

[Разбор связанной реализации](symbols-0157.md#sym-156040)

<a id="sym-157011"></a>

## ProjectLauncher::FLaunchProfileTreeNode::GetSubHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 149 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::GetSubHeading(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156042)

<a id="sym-157012"></a>

## ProjectLauncher::FLaunchProfileTreeNode::FindOrAddSubHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 151 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::FindOrAddSubHeading(ILauncherProfileUATCommandRef UATCommand)
```

[Разбор связанной реализации](symbols-0157.md#sym-156043)

<a id="sym-157013"></a>

## ProjectLauncher::FLaunchProfileTreeNode::ContainsNodeRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 153 · prototype

```
UE_API bool ProjectLauncher::FLaunchProfileTreeNode::ContainsNodeRecursive(const FLaunchProfileTreeNodePtr & TargetNode) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156039)

<a id="sym-157014"></a>

## ProjectLauncher::FLaunchProfileTreeNode::GetTreeData

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 165 · function

```
const FLaunchProfileTreeData * ProjectLauncher::FLaunchProfileTreeNode::GetTreeData() const
```

AST · строки 165–165

```
165 Возвращает TreeData
```

<a id="sym-157015"></a>

## ProjectLauncher::FLaunchProfileTreeNode::GetTreeData

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 166 · function

```
FLaunchProfileTreeData * ProjectLauncher::FLaunchProfileTreeNode::GetTreeData()
```

AST · строки 166–166

```
166 Возвращает TreeData
```

<a id="sym-157016"></a>

## ProjectLauncher::FLaunchProfileTreeNode::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 170 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeNode::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0157.md#sym-156038)

Комментарий исходника

```
Notify parent tree that a property has changed.
```

<a id="sym-157017"></a>

## ProjectLauncher::FLaunchProfileTreeData::FLaunchProfileTreeData

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 183 · prototype

```
UE_API ProjectLauncher::FLaunchProfileTreeData::FLaunchProfileTreeData(ILauncherProfilePtr InProfile,TSharedRef<FModel> InModel,ILaunchProfileTreeBuilder * InTreeBuilder)
```

Комментарий исходника

```
Construct with a profile, model, and tree builder.
```

<a id="sym-157018"></a>

## ProjectLauncher::FLaunchProfileTreeData::~FLaunchProfileTreeData

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 184 · prototype

```
UE_API ProjectLauncher::FLaunchProfileTreeData::~FLaunchProfileTreeData()
```

[Разбор связанной реализации](symbols-0157.md#sym-156025)

<a id="sym-157019"></a>

## ProjectLauncher::FLaunchProfileTreeData::AddHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 187 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeData::AddHeading(const TCHAR * InName,FText InDisplayName,int32 SortOrder=0)
```

[Разбор связанной реализации](symbols-0157.md#sym-156026)

Комментарий исходника

```
Add or retrieve top-level headings.
```

<a id="sym-157020"></a>

## ProjectLauncher::FLaunchProfileTreeData::GetHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 188 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeData::GetHeading(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156027)

<a id="sym-157021"></a>

## ProjectLauncher::FLaunchProfileTreeData::FindOrAddHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 190 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeData::FindOrAddHeading(ILauncherProfileUATCommandRef UATCommand,bool bIsPrimaryHeading)
```

[Разбор связанной реализации](symbols-0157.md#sym-156028)

<a id="sym-157022"></a>

## ProjectLauncher::FLaunchProfileTreeData::SortNodes

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 191 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeData::SortNodes()
```

[Разбор связанной реализации](symbols-0157.md#sym-156029)

<a id="sym-157023"></a>

## ProjectLauncher::FLaunchProfileTreeData::CreateExtensionsUI

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 194 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeData::CreateExtensionsUI()
```

[Разбор связанной реализации](symbols-0157.md#sym-156031)

Комментарий исходника

```
Invoke extension instances to build their UI.
```

<a id="sym-157024"></a>

## ProjectLauncher::FLaunchProfileTreeData::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 197 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeData::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0157.md#sym-156036)

Комментарий исходника

```
Notify of property changes and refresh requests.
```

<a id="sym-157025"></a>

## ProjectLauncher::FLaunchProfileTreeData::RequestTreeRefresh

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 198 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeData::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0157.md#sym-156032)

<a id="sym-157026"></a>

## ProjectLauncher::FLaunchProfileTreeData::RequestFullTreeRebuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 199 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeData::RequestFullTreeRebuild()
```

[Разбор связанной реализации](symbols-0157.md#sym-156033)

<a id="sym-157027"></a>

## ProjectLauncher::FLaunchProfileTreeData::OnCommandLineFieldCreated

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 200 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeData::OnCommandLineFieldCreated(FLaunchProfileTreeNode & InNode,const FLaunchProfileTreeNode::FStringCallbacks & InStringCallbacks,const FString & InTypeName)
```

[Разбор связанной реализации](symbols-0157.md#sym-156035)

<a id="sym-157028"></a>

## ProjectLauncher::FLaunchProfileTreeData::OnLaunchExtensionToggle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 201 · prototype

```
UE_API void ProjectLauncher::FLaunchProfileTreeData::OnLaunchExtensionToggle(const TSharedRef<class FLaunchExtensionInstance> & ExtensionInstance,bool bAdded)
```

[Разбор связанной реализации](symbols-0157.md#sym-156034)

<a id="sym-157029"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 234 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddValue(FText InName,TTypeCallbacks<T> && TypeCallbacks,TInterval<T> Range,bool bShowSpinner)
```

Границы Ctags · строки 234–311

```
236 Вызывает check(TypeCallbacks.GetValue)
237 Вызывает check(TypeCallbacks.SetValue)
239 Объявляет — FCallbacks WidgetCallbacks { .IsVisible = TypeCallbacks.IsVisible, .Validation = TypeCallbacks.Validation, };
244 Если (TypeCallbacks.GetDefaultValue != nullptr)
246   Записывает в WidgetCallbacks.IsDefault значение [TypeCallbacks]() { return TypeCallbacks.GetValue() == TypeCallbacks.GetDefaultValue(); }
251   Записывает в WidgetCallbacks.SetToDefault значение [TypeCallbacks]() { TypeCallbacks.SetValue(TypeCallbacks.GetDefaultValue()); // nb. OnPropertyChanged is called via SCustomLaunchWidgetTableRow's set to default }
256 Операция — ;
258 Объявляет — auto SetImmediateValue = [this, Range, TypeCallbacks]( T Value ) { if (Range.IsValid()) { TypeCallbacks.SetValue( FMath::Clamp( Value, Range.Min, Range.Max) ); } else { TypeCallbacks.SetValue( Value ); } };
270 Объявляет — auto SetValue = [this, SetImmediateValue]( T Value, ETextCommit::Type ) { SetImmediateValue(Value); OnPropertyChanged(); };
276 Объявляет — auto GetValue = [TypeCallbacks]() { return TypeCallbacks.GetValue(); };
281 Объявляет — auto IsEnabled = [TypeCallbacks]() { return !TypeCallbacks.IsEnabled.IsSet() || TypeCallbacks.IsEnabled(); };
286 Если (Range.IsValid())
288   Возвращает AddWidget( InName, MoveTemp(WidgetCallbacks), SNew(SSpinBox<T>) .Value_Lambda(GetValue) .OnValueChanged_Lambda(SetImmediateValue) .OnValueCommitted_Lambda(SetValue) .MinValue(Range.Min) .MaxValue(Range.Max) .EnableSlider(bShowSpinner) .IsEnabled_Lambda(IsEnabled) )
300 Иначе
302   Возвращает AddWidget( InName, MoveTemp(WidgetCallbacks), SNew(SSpinBox<T>) .Value_Lambda(GetValue) .OnValueCommitted_Lambda(SetValue) .EnableSlider(false) .IsEnabled_Lambda(IsEnabled) )
```

<a id="sym-157030"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 247 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650102()
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [TypeCallbacks]
248 Возвращает TypeCallbacks.GetValue() == TypeCallbacks.GetDefaultValue()
```

<a id="sym-157031"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 252 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650202()
```

Лямбда AST · строки 252–255

```
251 Захват лямбды — [TypeCallbacks]
253 Вызывает TypeCallbacks.SetValue(TypeCallbacks.GetDefaultValue())
```

<a id="sym-157032"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 259 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650302( T Value )
```

Лямбда AST · строки 259–268

```
258 Захват лямбды — [this, Range, TypeCallbacks]
260 Если (Range.IsValid())
262   Вызывает TypeCallbacks.SetValue( FMath::Clamp( Value, Range.Min, Range.Max) )
264 Иначе
266   Вызывает TypeCallbacks.SetValue( Value )
```

<a id="sym-157033"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 271 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650402( T Value, ETextCommit::Type )
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — [this, SetImmediateValue]
272 Вызывает SetImmediateValue(Value)
273 Вызывает OnPropertyChanged()
```

<a id="sym-157034"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 277 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650502()
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [TypeCallbacks]
278 Возвращает TypeCallbacks.GetValue()
```

<a id="sym-157035"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 282 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddValue::__anonddc209650602()
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [TypeCallbacks]
283 Возвращает !TypeCallbacks.IsEnabled.IsSet() || TypeCallbacks.IsEnabled()
```

<a id="sym-157036"></a>

## IProjectLauncherModule::Get

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProjectLauncherModule.h, строка 24 · function

```
IProjectLauncherModule & IProjectLauncherModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IProjectLauncherModule>("ProjectLauncher")
```

<a id="sym-157037"></a>

## IProjectLauncherModule::TryGet

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProjectLauncherModule.h, строка 33 · function

```
IProjectLauncherModule * IProjectLauncherModule::TryGet()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::GetModulePtr<IProjectLauncherModule>("ProjectLauncher")
```

<a id="sym-157038"></a>

## IProjectLauncherModule::RegisterTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProjectLauncherModule.h, строка 43 · prototype

```
void IProjectLauncherModule::RegisterTreeBuilder(TSharedRef<ProjectLauncher::ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-157039"></a>

## IProjectLauncherModule::UnregisterTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProjectLauncherModule.h, строка 48 · prototype

```
void IProjectLauncherModule::UnregisterTreeBuilder(TSharedRef<ProjectLauncher::ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-157040"></a>

## IProjectLauncherModule::RegisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProjectLauncherModule.h, строка 55 · prototype

```
void IProjectLauncherModule::RegisterExtension(TSharedRef<ProjectLauncher::FLaunchExtension> Extension)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-157041"></a>

## IProjectLauncherModule::UnregisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProjectLauncherModule.h, строка 60 · prototype

```
void IProjectLauncherModule::UnregisterExtension(TSharedRef<ProjectLauncher::FLaunchExtension> Extension)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-157042"></a>

## ProjectLauncher::CmdLineUtils::IsParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Utils/LauncherCmdLineUtils.h, строка 20 · prototype

```
UE_API bool ProjectLauncher::CmdLineUtils::IsParameterUsed(const FString & InCmdLine,const FString & InParameter)
```

[Разбор связанной реализации](symbols-0157.md#sym-156125)

Комментарий исходника

```
Determine if the given parameter is on the command line

@param InParameter the parameter to test, e.g. -key=value or -param
@returns whether the parameter is being used
```

<a id="sym-157043"></a>

## ProjectLauncher::CmdLineUtils::SetParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Utils/LauncherCmdLineUtils.h, строка 28 · prototype

```
UE_API void ProjectLauncher::CmdLineUtils::SetParameterUsed(FString & InOutCmdLine,const FString & InParameter,bool bUsed)
```

[Разбор связанной реализации](symbols-0157.md#sym-156126)

Комментарий исходника

```
Add or remove the given parameter on the command line

@param InParameter the parameter to add or remove, e.g. -key=value or -param
@param bUsed whether to add or remove the parameter
```

<a id="sym-157044"></a>

## ProjectLauncher::CmdLineUtils::AddParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Utils/LauncherCmdLineUtils.h, строка 35 · prototype

```
UE_API void ProjectLauncher::CmdLineUtils::AddParameter(FString & InOutCmdLine,const FString & InParameter)
```

[Разбор связанной реализации](symbols-0157.md#sym-156123)

Комментарий исходника

```
Add the given parameter to the command line

@param InParameter the parameter to add, e.g. -key=value or -param
```

<a id="sym-157045"></a>

## ProjectLauncher::CmdLineUtils::RemoveParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Utils/LauncherCmdLineUtils.h, строка 43 · prototype

```
UE_API bool ProjectLauncher::CmdLineUtils::RemoveParameter(FString & InOutCmdLine,const FString & InParameter)
```

[Разбор связанной реализации](symbols-0157.md#sym-156124)

Комментарий исходника

```
Remove the given parameter from the command line

@param InParameter the parameter to remove, e.g. -key=value or -param
@returns true if the parameter was removed
```

<a id="sym-157046"></a>

## ProjectLauncher::CmdLineUtils::GetParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Utils/LauncherCmdLineUtils.h, строка 51 · prototype

```
UE_API FString ProjectLauncher::CmdLineUtils::GetParameterValue(const FString & InCmdLine,const FString & InParameter)
```

[Разбор связанной реализации](symbols-0157.md#sym-156120)

Комментарий исходника

```
Retrieve the current value for the given command line parameter

@param InParameter the parameter to query, e.g. -key=value
@returns the value of the parameter
```

<a id="sym-157047"></a>

## ProjectLauncher::CmdLineUtils::UpdateParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Utils/LauncherCmdLineUtils.h, строка 60 · prototype

```
UE_API bool ProjectLauncher::CmdLineUtils::UpdateParameterValue(FString & InOutCmdLine,const FString & InParameter,const FString & InNewValue)
```

[Разбор связанной реализации](symbols-0157.md#sym-156121)

Комментарий исходника

```
Update the value of the given command line parameter

@param InParameter the parameter to modify, e.g. -key=value or -key=
@param InNewValue the new value to use
@returns true unless InParameter is not a key/value property
```

<a id="sym-157048"></a>

## ProjectLauncher::CmdLineUtils::GetFinalParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Utils/LauncherCmdLineUtils.h, строка 68 · prototype

```
UE_API FString ProjectLauncher::CmdLineUtils::GetFinalParameter(const FString & InCmdLine,const FString & InParameter)
```

[Разбор связанной реализации](symbols-0157.md#sym-156122)

Комментарий исходника

```
Get the current state of the given command line parameter, allowing for user-changed values

@param InParameter the parameter to test, e.g. -key=value
@returns The parameter as it is now, allowing for user modifications, e.g. -key=value or -key=some_new_value
```

<a id="sym-157049"></a>

## SCustomLaunchBuildTargetCombo::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 20 · prototype

```
SCustomLaunchBuildTargetCombo::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TArray<FString>)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TArray<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157050"></a>

## SCustomLaunchBuildTargetCombo::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 22 · function

```
SCustomLaunchBuildTargetCombo::SLATE_BEGIN_ARGS(SCustomLaunchBuildTargetCombo)
```

AST · строки 22–24

```
23 Инициализирует — : _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) )
24 Пустое тело функции.
```

<a id="sym-157051"></a>

## SCustomLaunchBuildTargetCombo::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 25 · prototype

```
SCustomLaunchBuildTargetCombo::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157052"></a>

## SCustomLaunchBuildTargetCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 26 · prototype

```
SCustomLaunchBuildTargetCombo::SLATE_ATTRIBUTE(FString,SelectedProject)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157053"></a>

## SCustomLaunchBuildTargetCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 27 · prototype

```
SCustomLaunchBuildTargetCombo::SLATE_ATTRIBUTE(TArray<FString>,SelectedBuildTargets)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157054"></a>

## SCustomLaunchBuildTargetCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 35 · prototype

```
UE_API void SCustomLaunchBuildTargetCombo::Construct(const FArguments & InArgs,TSharedRef<ProjectLauncher::FModel> InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-157055"></a>

## SCustomLaunchBuildTargetCombo::GetDefaultBuildTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 38 · prototype

```
UE_API FString SCustomLaunchBuildTargetCombo::GetDefaultBuildTargetName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156528)

<a id="sym-157056"></a>

## SCustomLaunchBuildTargetCombo::GetBuildTargetCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 39 · prototype

```
UE_API ECheckBoxState SCustomLaunchBuildTargetCombo::GetBuildTargetCheckState(FString BuildTargetName) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156529)

<a id="sym-157057"></a>

## SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 51 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-157058"></a>

## SCustomLaunchBuildTargetCombo::GetBuildTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 53 · prototype

```
UE_API FText SCustomLaunchBuildTargetCombo::GetBuildTargetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-157059"></a>

## SCustomLaunchBuildTargetCombo::SetBuildTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchBuildTargetCombo.h, строка 54 · prototype

```
UE_API void SCustomLaunchBuildTargetCombo::SetBuildTargetName(FString BuildTargetName)
```

[Разбор связанной реализации](symbols-0157.md#sym-156527)

<a id="sym-157060"></a>

## SCustomLaunchCombo::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 22 · prototype

```
SCustomLaunchCombo::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,T)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,T). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157061"></a>

## SCustomLaunchCombo::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 23 · prototype

```
SCustomLaunchCombo::DECLARE_DELEGATE_OneParam(FOnSelectedItemsChanged,TArray<T>)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectedItemsChanged,TArray<T>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157062"></a>

## SCustomLaunchCombo::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 24 · function

```
SCustomLaunchCombo::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetItemText,T)
```

Границы Ctags · строки 24–30

```
30 Пустое тело функции.
```

<a id="sym-157063"></a>

## SCustomLaunchCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 45 · function

```
void SCustomLaunchCombo::Construct(const FArguments & InArgs)
```

AST · строки 45–83

```
47 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
48 Записывает в OnSelectedItemsChanged значение InArgs._OnSelectedItemsChanged
49 Записывает в GetDisplayName значение InArgs._GetDisplayName
50 Записывает в GetItemToolTip значение InArgs._GetItemToolTip
51 Записывает в IsItemEnabled значение InArgs._IsItemEnabled
52 Записывает в GetItemIcon значение InArgs._GetItemIcon
53 Записывает в ActionType значение InArgs._ActionType
55 Записывает в Items значение InArgs._Items
56 Записывает в SelectedItem значение InArgs._SelectedItem
57 Записывает в SelectedItems значение InArgs._SelectedItems
59 Записывает в bIsMultiselect значение (ActionType == EUserInterfaceActionType::Check || ActionType == EUserInterfaceActionType::ToggleButton)
60 Если (bIsMultiselect)
62   Вызывает check(!OnSelectionChanged.IsBound())
63   Вызывает check(!SelectedItem.IsBound())
65 Иначе
67   Вызывает check(!OnSelectedItemsChanged.IsBound())
68   Вызывает check(!SelectedItems.IsBound())
71 Операция — ChildSlot [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(this, &SCustomLaunchCombo<T>::GetSelectedItemDisplayName) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] .OnGetMenuContent(this, &SCustomLaunchCombo<T>::MakeWidget) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) ]
```

<a id="sym-157064"></a>

## SCustomLaunchCombo::GetSelectedItemDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 99 · function

```
FText SCustomLaunchCombo::GetSelectedItemDisplayName() const
```

AST · строки 99–117

```
101 Если (bIsMultiselect)
103   Объявляет — TArray<FText> SelectedItemsText;
104   Перебор — for (const T& Item : SelectedItems.Get())
106     Вызывает SelectedItemsText.Add(ToText(Item))
109   Возвращает FText::Join(LOCTEXT("Separator",", "), SelectedItemsText)
112 Иначе
114   Объявляет — T Item = SelectedItem.Get();
115   Возвращает ToText(Item)
```

<a id="sym-157065"></a>

## SCustomLaunchCombo::SetSelectedItem

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 119 · function

```
void SCustomLaunchCombo::SetSelectedItem(T Value)
```

AST · строки 119–140

```
121 Если (bIsMultiselect)
123   Объявляет — TArray<T> Values = SelectedItems.Get();
124   Если (Values.Contains(Value))
126     Вызывает Values.Remove(Value)
128   Иначе
130     Вызывает Values.Add(Value)
133   Вызывает OnSelectedItemsChanged.ExecuteIfBound(Values)
136 Иначе
138   Вызывает OnSelectionChanged.ExecuteIfBound(Value)
```

<a id="sym-157066"></a>

## SCustomLaunchCombo::GetItemCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 142 · function

```
ECheckBoxState SCustomLaunchCombo::GetItemCheckState(T Value)
```

AST · строки 142–155

```
144 Объявляет — bool bResult;
145 Если (bIsMultiselect)
147   Записывает в bResult значение SelectedItems.Get().Contains(Value)
149 Иначе
151   Записывает в bResult значение SelectedItem.Get() == Value
154 Возвращает bResult ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-157067"></a>

## SCustomLaunchCombo::GetItemIsEnabled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 157 · function

```
bool SCustomLaunchCombo::GetItemIsEnabled(T Value) const
```

AST · строки 157–160

```
159 Возвращает IsItemEnabled.IsBound() ? IsItemEnabled.Execute(Value) : true
```

<a id="sym-157068"></a>

## SCustomLaunchCombo::ToText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 162 · function

```
FText SCustomLaunchCombo::ToText(T Value) const
```

AST · строки 162–170

```
164 Если (GetDisplayName.IsBound())
166   Возвращает GetDisplayName.Execute(Value)
169 Возвращает ToTextOverride(Value)
```

<a id="sym-157069"></a>

## SCustomLaunchCombo::ToTextOverride

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 173 · function

```
FText SCustomLaunchCombo::ToTextOverride(T Value) const
```

Возвращает результат FText::FromString с аргументами "ERROR: GetDisplayName or ToTextOverride not bound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FText::FromString("ERROR: GetDisplayName or ToTextOverride not bound")
```

<a id="sym-157070"></a>

## SCustomLaunchCombo::MakeWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 179 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchCombo::MakeWidget()
```

AST · строки 179–207

```
181 Объявляет — const bool bCloseOnSelection = !bIsMultiselect;
182 Объявляет — FMenuBuilder MenuBuilder(bCloseOnSelection, nullptr);
184 Объявляет — TArray<T> MenuItems = Items.Get();
186 Перебор — for (const T& Item : MenuItems)
188   Объявляет — FText ItemText = ToText(Item);
189   Объявляет — FText ToolTipText = GetItemToolTip.IsBound() ? GetItemToolTip.Execute(Item) : FText::GetEmpty();
190   Объявляет — FSlateIcon Icon = GetItemIcon.IsBound() ? GetItemIcon.Execute(Item) : FSlateIcon();
192   Вызывает MenuBuilder.AddMenuEntry( ItemText, ToolTipText, Icon, FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchCombo<T>::SetSelectedItem, Item), FCanExecuteAction::CreateSP(this, &SCustomLaunchCombo<T>::GetItemIsEnabled, Item), FGetActionCheckState::CreateSP( this, &SCustomLaunchCombo<T>::GetItemCheckState, Item) ), NAME_None, ActionType)
206 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-157071"></a>

## SCustomLaunchLexToStringCombo::ToTextOverride

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 219 · function

```
FText SCustomLaunchLexToStringCombo::ToTextOverride(T Value) const
```

AST · строки 219–222

```
221 Возвращает FText::FromString(LexToString(Value))
```

<a id="sym-157072"></a>

## SCustomLaunchStringCombo::ToTextOverride

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCombo.h, строка 229 · function

```
FText SCustomLaunchStringCombo::ToTextOverride(FString Value) const
```

Возвращает результат FText::FromString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FText::FromString(Value)
```

<a id="sym-157073"></a>

## SCustomLaunchContentSchemeCombo::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 19 · prototype

```
SCustomLaunchContentSchemeCombo::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,ProjectLauncher::EContentScheme)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,ProjectLauncher::EContentScheme). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157074"></a>

## SCustomLaunchContentSchemeCombo::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 20 · function

```
SCustomLaunchContentSchemeCombo::DECLARE_DELEGATE_RetVal_TwoParams(bool,FGetContentSchemeAvailability,ProjectLauncher::EContentScheme,FText &)
```

Границы Ctags · строки 20–24

```
24 Пустое тело функции.
```

<a id="sym-157075"></a>

## SCustomLaunchContentSchemeCombo::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 25 · prototype

```
SCustomLaunchContentSchemeCombo::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157076"></a>

## SCustomLaunchContentSchemeCombo::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 26 · prototype

```
SCustomLaunchContentSchemeCombo::SLATE_EVENT(FGetContentSchemeAvailability,IsContentSchemeAvailable)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157077"></a>

## SCustomLaunchContentSchemeCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 33 · prototype

```
UE_API void SCustomLaunchContentSchemeCombo::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-157078"></a>

## SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-157079"></a>

## SCustomLaunchContentSchemeCombo::GetContentSchemeName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 42 · prototype

```
UE_API FText SCustomLaunchContentSchemeCombo::GetContentSchemeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-157080"></a>

## SCustomLaunchContentSchemeCombo::SetContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchContentSchemeCombo.h, строка 43 · prototype

```
UE_API void SCustomLaunchContentSchemeCombo::SetContentScheme(ProjectLauncher::EContentScheme ContentScheme)
```

[Разбор связанной реализации](symbols-0157.md#sym-156536)

<a id="sym-157081"></a>

## SCustomLaunchCultureListView::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 20 · prototype

```
SCustomLaunchCultureListView::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TArray<FString>)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TArray<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157082"></a>

## SCustomLaunchCultureListView::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 22 · function

```
SCustomLaunchCultureListView::SLATE_BEGIN_ARGS(SCustomLaunchCultureListView)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-157083"></a>

## SCustomLaunchCultureListView::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 23 · prototype

```
SCustomLaunchCultureListView::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157084"></a>

## SCustomLaunchCultureListView::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 24 · prototype

```
SCustomLaunchCultureListView::SLATE_ATTRIBUTE(TArray<FString>,SelectedCultures)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157085"></a>

## SCustomLaunchCultureListView::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 29 · prototype

```
UE_API void SCustomLaunchCultureListView::Construct(const FArguments & InArgs,TSharedRef<ProjectLauncher::FModel> InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-157086"></a>

## SCustomLaunchCultureListView::RefreshCultureList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 31 · prototype

```
UE_API void SCustomLaunchCultureListView::RefreshCultureList()
```

[Разбор связанной реализации](symbols-0157.md#sym-156550)

<a id="sym-157087"></a>

## SCustomLaunchCultureListView::MakeControlsWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 32 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchCultureListView::MakeControlsWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-157088"></a>

## SCustomLaunchCultureListView::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 51 · prototype

```
UE_API void SCustomLaunchCultureListView::OnProjectChanged()
```

[Разбор связанной реализации](symbols-0157.md#sym-156549)

<a id="sym-157089"></a>

## SCustomLaunchCultureListView::OnSearchFilterTextCommitted

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 53 · prototype

```
UE_API void SCustomLaunchCultureListView::OnSearchFilterTextCommitted(const FText & SearchText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0157.md#sym-156547)

<a id="sym-157090"></a>

## SCustomLaunchCultureListView::OnSearchFilterTextChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 54 · prototype

```
UE_API void SCustomLaunchCultureListView::OnSearchFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0157.md#sym-156548)

<a id="sym-157091"></a>

## SCustomLaunchCultureListView::FLocalizationGroup::FLocalizationGroup

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 72 · function

```
SCustomLaunchCultureListView::FLocalizationGroup::FLocalizationGroup(FText InDisplayName,const TArray<FString> & InLanguages)
```

AST · строки 72–76

```
73 Инициализирует — : DisplayName(InDisplayName) , Languages(InLanguages)
75 Пустое тело функции.
```

<a id="sym-157092"></a>

## SCustomLaunchCultureListView::GetCultureTreeNodeChildren

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 92 · prototype

```
UE_API void SCustomLaunchCultureListView::GetCultureTreeNodeChildren(FCultureTreeNodePtr Item,TArray<FCultureTreeNodePtr> & OutChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-157093"></a>

## SCustomLaunchCultureListView::GenerateCultureTreeNodeRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 93 · prototype

```
UE_API TSharedRef<ITableRow> SCustomLaunchCultureListView::GenerateCultureTreeNodeRow(FCultureTreeNodePtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-157094"></a>

## SCustomLaunchCultureListView::GetCultureTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 94 · prototype

```
UE_API ECheckBoxState SCustomLaunchCultureListView::GetCultureTreeNodeCheckState(FCultureTreeNodePtr Item) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156545)

<a id="sym-157095"></a>

## SCustomLaunchCultureListView::SetCultureTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 95 · prototype

```
UE_API void SCustomLaunchCultureListView::SetCultureTreeNodeCheckState(ECheckBoxState CheckBoxState,FCultureTreeNodePtr Item)
```

[Разбор связанной реализации](symbols-0157.md#sym-156546)

<a id="sym-157096"></a>

## SCustomLaunchCultureListView::GetCultureDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 96 · prototype

```
UE_API FText SCustomLaunchCultureListView::GetCultureDisplayName(FCultureTreeNodePtr Item) const
```

Реализация для этой записи пока не установлена.

<a id="sym-157097"></a>

## SCustomLaunchCultureListView::OnPaint

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 99 · prototype

```
UE_API int32 SCustomLaunchCultureListView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156554)

<a id="sym-157098"></a>

## SCustomLaunchCultureListView::RefreshCultureListInternal

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 102 · prototype

```
UE_API void SCustomLaunchCultureListView::RefreshCultureListInternal()
```

[Разбор связанной реализации](symbols-0157.md#sym-156551)

<a id="sym-157099"></a>

## SCustomLaunchCultureListView::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchCultureListView.h, строка 103 · prototype

```
UE_API void SCustomLaunchCultureListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0157.md#sym-156553)

<a id="sym-157100"></a>

## SCustomLaunchDeviceCombo::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 16 · function

```
SCustomLaunchDeviceCombo::SLATE_BEGIN_ARGS(SCustomLaunchDeviceCombo)
```

AST · строки 16–18

```
17 Инициализирует — : _AllPlatforms(false)
18 Пустое тело функции.
```

<a id="sym-157101"></a>

## SCustomLaunchDeviceCombo::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 19 · prototype

```
SCustomLaunchDeviceCombo::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157102"></a>

## SCustomLaunchDeviceCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 20 · prototype

```
SCustomLaunchDeviceCombo::SLATE_ATTRIBUTE(TArray<FString>,SelectedDevices)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157103"></a>

## SCustomLaunchDeviceCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 21 · prototype

```
SCustomLaunchDeviceCombo::SLATE_ATTRIBUTE(TArray<FString>,Platforms)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157104"></a>

## SCustomLaunchDeviceCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 26 · prototype

```
UE_API void SCustomLaunchDeviceCombo::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-157105"></a>

## SCustomLaunchDeviceCombo::GenerateDeviceListWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 30 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchDeviceCombo::GenerateDeviceListWidget(TSharedPtr<FString> DeviceID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-157106"></a>

## SCustomLaunchDeviceCombo::OnDeviceSelectionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 31 · prototype

```
UE_API void SCustomLaunchDeviceCombo::OnDeviceSelectionChanged(TSharedPtr<FString> DeviceID,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0157.md#sym-156559)

<a id="sym-157107"></a>

## SCustomLaunchDeviceCombo::GetSelectedDeviceBrush

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 32 · prototype

```
UE_API const FSlateBrush * SCustomLaunchDeviceCombo::GetSelectedDeviceBrush() const
```

Реализация для этой записи пока не установлена.

<a id="sym-157108"></a>

## SCustomLaunchDeviceCombo::GetSelectedDeviceName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceCombo.h, строка 33 · prototype

```
UE_API FText SCustomLaunchDeviceCombo::GetSelectedDeviceName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156558)

<a id="sym-157109"></a>

## SCustomLaunchDeviceListView::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 18 · function

```
SCustomLaunchDeviceListView::SLATE_BEGIN_ARGS(SCustomLaunchDeviceListView)
```

AST · строки 18–21

```
19 Инициализирует — : _AllPlatforms(false) , _SingleSelect(false)
21 Пустое тело функции.
```

<a id="sym-157110"></a>

## SCustomLaunchDeviceListView::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 22 · prototype

```
SCustomLaunchDeviceListView::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157111"></a>

## SCustomLaunchDeviceListView::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 23 · prototype

```
SCustomLaunchDeviceListView::SLATE_ATTRIBUTE(TArray<FString>,SelectedDevices)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157112"></a>

## SCustomLaunchDeviceListView::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 24 · prototype

```
SCustomLaunchDeviceListView::SLATE_ATTRIBUTE(TArray<FString>,Platforms)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157113"></a>

## SCustomLaunchDeviceListView::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 30 · prototype

```
UE_API void SCustomLaunchDeviceListView::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-157114"></a>

## SCustomLaunchDeviceListView::GenerateDeviceRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 35 · prototype

```
UE_API TSharedRef<ITableRow> SCustomLaunchDeviceListView::GenerateDeviceRow(TSharedPtr<FString> DeviceID,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-157115"></a>

## SCustomLaunchDeviceListView::IsDeviceChecked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 36 · prototype

```
UE_API ECheckBoxState SCustomLaunchDeviceListView::IsDeviceChecked(TSharedPtr<FString> DeviceID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-157116"></a>

## SCustomLaunchDeviceListView::OnDeviceCheckStateChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 37 · prototype

```
UE_API void SCustomLaunchDeviceListView::OnDeviceCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FString> DeviceID)
```

[Разбор связанной реализации](symbols-0157.md#sym-156563)

<a id="sym-157117"></a>

## SCustomLaunchDeviceListView::OnDeviceListRefreshed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceListView.h, строка 38 · prototype

```
UE_API void SCustomLaunchDeviceListView::OnDeviceListRefreshed()
```

[Разбор связанной реализации](symbols-0157.md#sym-156564)

<a id="sym-157118"></a>

## SCustomLaunchDeviceWidgetBase::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 22 · prototype

```
SCustomLaunchDeviceWidgetBase::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TArray<FString>)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TArray<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157119"></a>

## SCustomLaunchDeviceWidgetBase::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 25 · prototype

```
UE_API void SCustomLaunchDeviceWidgetBase::Construct()
```

[Разбор связанной реализации](symbols-0157.md#sym-156565)

<a id="sym-157120"></a>

## SCustomLaunchDeviceWidgetBase::~SCustomLaunchDeviceWidgetBase

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 26 · prototype

```
UE_API SCustomLaunchDeviceWidgetBase::~SCustomLaunchDeviceWidgetBase()
```

[Разбор связанной реализации](symbols-0157.md#sym-156566)

<a id="sym-157121"></a>

## SCustomLaunchDeviceWidgetBase::RefreshDeviceList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 28 · prototype

```
UE_API void SCustomLaunchDeviceWidgetBase::RefreshDeviceList()
```

[Разбор связанной реализации](symbols-0157.md#sym-156569)

<a id="sym-157122"></a>

## SCustomLaunchDeviceWidgetBase::OnSelectedPlatformChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 29 · prototype

```
UE_API void SCustomLaunchDeviceWidgetBase::OnSelectedPlatformChanged()
```

[Разбор связанной реализации](symbols-0157.md#sym-156570)

<a id="sym-157123"></a>

## SCustomLaunchDeviceWidgetBase::OnDeviceListRefreshed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 32 · function

```
void SCustomLaunchDeviceWidgetBase::OnDeviceListRefreshed()
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-157124"></a>

## SCustomLaunchDeviceWidgetBase::OnDeviceProxyAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 39 · prototype

```
UE_API void SCustomLaunchDeviceWidgetBase::OnDeviceProxyAdded(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

[Разбор связанной реализации](symbols-0157.md#sym-156567)

<a id="sym-157125"></a>

## SCustomLaunchDeviceWidgetBase::OnDeviceProxyRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 40 · prototype

```
UE_API void SCustomLaunchDeviceWidgetBase::OnDeviceProxyRemoved(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

[Разбор связанной реализации](symbols-0157.md#sym-156568)

<a id="sym-157126"></a>

## SCustomLaunchDeviceWidgetBase::GetDeviceProxyManager

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 42 · prototype

```
UE_API const TSharedRef<ITargetDeviceProxyManager> SCustomLaunchDeviceWidgetBase::GetDeviceProxyManager() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156572)

<a id="sym-157127"></a>

## SCustomLaunchDeviceWidgetBase::GetPlatformInfoForDeviceID

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 44 · prototype

```
UE_API const PlatformInfo::FTargetPlatformInfo * SCustomLaunchDeviceWidgetBase::GetPlatformInfoForDeviceID(const FString & DeviceID) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156573)

<a id="sym-157128"></a>

## SCustomLaunchDeviceWidgetBase::GetDisplayNameForDevice

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchDeviceWidgetBase.h, строка 45 · prototype

```
UE_API FText SCustomLaunchDeviceWidgetBase::GetDisplayNameForDevice(const TSharedPtr<FString> & DeviceID) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156574)

<a id="sym-157129"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 18 · prototype

```
ENUM_CLASS_FLAGS(EMapSourceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-157130"></a>

## SCustomLaunchMapListView::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 30 · prototype

```
SCustomLaunchMapListView::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TArray<FString>)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TArray<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157131"></a>

## SCustomLaunchMapListView::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 31 · prototype

```
SCustomLaunchMapListView::DECLARE_DELEGATE_OneParam(FOnMapFilterChanged,EMapSourceFlags)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMapFilterChanged,EMapSourceFlags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157132"></a>

## SCustomLaunchMapListView::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 33 · function

```
SCustomLaunchMapListView::SLATE_BEGIN_ARGS(SCustomLaunchMapListView)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-157133"></a>

## SCustomLaunchMapListView::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 34 · prototype

```
SCustomLaunchMapListView::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157134"></a>

## SCustomLaunchMapListView::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 35 · prototype

```
SCustomLaunchMapListView::SLATE_ATTRIBUTE(TArray<FString>,SelectedMaps)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157135"></a>

## SCustomLaunchMapListView::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 42 · prototype

```
UE_API void SCustomLaunchMapListView::Construct(const FArguments & InArgs,TSharedRef<ProjectLauncher::FModel> InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-157136"></a>

## SCustomLaunchMapListView::RefreshMapList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 44 · prototype

```
UE_API void SCustomLaunchMapListView::RefreshMapList()
```

[Разбор связанной реализации](symbols-0157.md#sym-156595)

<a id="sym-157137"></a>

## SCustomLaunchMapListView::MakeControlsWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 45 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchMapListView::MakeControlsWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-157138"></a>

## SCustomLaunchMapListView::MakeFilterMenuContent

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 60 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchMapListView::MakeFilterMenuContent()
```

[Разбор связанной реализации](symbols-0157.md#sym-156582)

<a id="sym-157139"></a>

## SCustomLaunchMapListView::HasAnyFilterEnabled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 61 · prototype

```
bool SCustomLaunchMapListView::HasAnyFilterEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-157140"></a>

## SCustomLaunchMapListView::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 74 · prototype

```
UE_API void SCustomLaunchMapListView::OnProjectChanged()
```

[Разбор связанной реализации](symbols-0157.md#sym-156594)

<a id="sym-157141"></a>

## SCustomLaunchMapListView::RefreshCheckBoxState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 77 · prototype

```
UE_API void SCustomLaunchMapListView::RefreshCheckBoxState(bool bExpand=false)
```

[Разбор связанной реализации](symbols-0157.md#sym-156599)

<a id="sym-157142"></a>

## SCustomLaunchMapListView::RefreshCheckBoxStateRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 78 · prototype

```
UE_API ECheckBoxState SCustomLaunchMapListView::RefreshCheckBoxStateRecursive(FMapTreeNodePtr Node,bool bExpand)
```

[Разбор связанной реализации](symbols-0157.md#sym-156600)

<a id="sym-157143"></a>

## SCustomLaunchMapListView::SetCheckBoxStateRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 79 · prototype

```
UE_API void SCustomLaunchMapListView::SetCheckBoxStateRecursive(FMapTreeNodePtr Node,ECheckBoxState CheckBoxState,TArray<FString> & CheckedMaps)
```

[Разбор связанной реализации](symbols-0157.md#sym-156601)

<a id="sym-157144"></a>

## SCustomLaunchMapListView::OnSearchFilterTextCommitted

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 81 · prototype

```
UE_API void SCustomLaunchMapListView::OnSearchFilterTextCommitted(const FText & SearchText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0157.md#sym-156592)

<a id="sym-157145"></a>

## SCustomLaunchMapListView::OnSearchFilterTextChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 82 · prototype

```
UE_API void SCustomLaunchMapListView::OnSearchFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0157.md#sym-156593)

<a id="sym-157146"></a>

## SCustomLaunchMapListView::GetMapTreeNodeChildren

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 89 · prototype

```
UE_API void SCustomLaunchMapListView::GetMapTreeNodeChildren(FMapTreeNodePtr Item,TArray<FMapTreeNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0157.md#sym-156586)

<a id="sym-157147"></a>

## SCustomLaunchMapListView::GenerateMapTreeNodeRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 90 · prototype

```
UE_API TSharedRef<ITableRow> SCustomLaunchMapListView::GenerateMapTreeNodeRow(FMapTreeNodePtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-157148"></a>

## SCustomLaunchMapListView::GetMapTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 91 · prototype

```
UE_API ECheckBoxState SCustomLaunchMapListView::GetMapTreeNodeCheckState(FMapTreeNodePtr Item) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156590)

<a id="sym-157149"></a>

## SCustomLaunchMapListView::SetMapTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 92 · prototype

```
UE_API void SCustomLaunchMapListView::SetMapTreeNodeCheckState(ECheckBoxState CheckBoxState,FMapTreeNodePtr Item)
```

[Разбор связанной реализации](symbols-0157.md#sym-156591)

<a id="sym-157150"></a>

## SCustomLaunchMapListView::GetMapTreeNodeIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 93 · prototype

```
UE_API const FSlateBrush * SCustomLaunchMapListView::GetMapTreeNodeIcon(FMapTreeNodePtr Node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-157151"></a>

## SCustomLaunchMapListView::GetMapTreeNodeColor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 94 · prototype

```
UE_API FSlateColor SCustomLaunchMapListView::GetMapTreeNodeColor(FMapTreeNodePtr Node) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156589)

<a id="sym-157152"></a>

## SCustomLaunchMapListView::OnPaint

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 97 · prototype

```
UE_API int32 SCustomLaunchMapListView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156603)

<a id="sym-157153"></a>

## SCustomLaunchMapListView::RefreshMapListInternal

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 100 · prototype

```
UE_API void SCustomLaunchMapListView::RefreshMapListInternal()
```

[Разбор связанной реализации](symbols-0157.md#sym-156596)

<a id="sym-157154"></a>

## SCustomLaunchMapListView::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchMapListView.h, строка 101 · prototype

```
UE_API void SCustomLaunchMapListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0157.md#sym-156602)

<a id="sym-157155"></a>

## SCustomLaunchPlatformCombo::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 27 · prototype

```
SCustomLaunchPlatformCombo::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TArray<FString>)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,TArray<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157156"></a>

## SCustomLaunchPlatformCombo::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 29 · function

```
SCustomLaunchPlatformCombo::SLATE_BEGIN_ARGS(SCustomLaunchPlatformCombo)
```

AST · строки 29–31

```
30 Инициализирует — : _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) )
31 Пустое тело функции.
```

<a id="sym-157157"></a>

## SCustomLaunchPlatformCombo::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 32 · prototype

```
SCustomLaunchPlatformCombo::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157158"></a>

## SCustomLaunchPlatformCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 33 · prototype

```
SCustomLaunchPlatformCombo::SLATE_ATTRIBUTE(TArray<FString>,SelectedPlatforms)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157159"></a>

## SCustomLaunchPlatformCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 41 · prototype

```
UE_API void SCustomLaunchPlatformCombo::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-157160"></a>

## SCustomLaunchPlatformCombo::RefreshPlatformsList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 42 · prototype

```
UE_API void SCustomLaunchPlatformCombo::RefreshPlatformsList()
```

[Разбор связанной реализации](symbols-0157.md#sym-156616)

<a id="sym-157161"></a>

## SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 51 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget(TSharedPtr<FString> Platform)
```

Реализация для этой записи пока не установлена.

<a id="sym-157162"></a>

## SCustomLaunchPlatformCombo::OnPlatformSelectionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 52 · prototype

```
UE_API void SCustomLaunchPlatformCombo::OnPlatformSelectionChanged(TSharedPtr<FString> Platform,ESelectInfo::Type InSelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-157163"></a>

## SCustomLaunchPlatformCombo::GetSelectedPlatformBrush

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 53 · prototype

```
UE_API const FSlateBrush * SCustomLaunchPlatformCombo::GetSelectedPlatformBrush() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156610)

<a id="sym-157164"></a>

## SCustomLaunchPlatformCombo::GetSelectedPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 54 · prototype

```
UE_API FText SCustomLaunchPlatformCombo::GetSelectedPlatformName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156611)

<a id="sym-157165"></a>

## SCustomLaunchPlatformCombo::GetPlatformCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 55 · prototype

```
UE_API ECheckBoxState SCustomLaunchPlatformCombo::GetPlatformCheckState(const TSharedPtr<FString> Platform) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156612)

<a id="sym-157166"></a>

## SCustomLaunchPlatformCombo::SetPlatformCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 56 · prototype

```
UE_API void SCustomLaunchPlatformCombo::SetPlatformCheckState(ECheckBoxState CheckState,TSharedPtr<FString> Platform)
```

[Разбор связанной реализации](symbols-0157.md#sym-156613)

<a id="sym-157167"></a>

## SCustomLaunchPlatformCombo::GetPlatformTextColor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchPlatformCombo.h, строка 57 · prototype

```
UE_API FSlateColor SCustomLaunchPlatformCombo::GetPlatformTextColor(const PlatformInfo::FTargetPlatformInfo * PlatformInfo)
```

[Разбор связанной реализации](symbols-0157.md#sym-156614)

<a id="sym-157168"></a>

## SCustomLaunchProjectCombo::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 18 · prototype

```
SCustomLaunchProjectCombo::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,FString)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157169"></a>

## SCustomLaunchProjectCombo::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 28 · function

```
SCustomLaunchProjectCombo::SLATE_BEGIN_ARGS(SCustomLaunchProjectCombo)
```

AST · строки 28–32

```
29 Инициализирует — : _ShowAnyProjectOption(false) , _CurrentProjectOption(ECurrentProjectOption::None) , _TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "NormalText" ) )
32 Пустое тело функции.
```

<a id="sym-157170"></a>

## SCustomLaunchProjectCombo::SLATE_EVENT

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 33 · prototype

```
SCustomLaunchProjectCombo::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-157171"></a>

## SCustomLaunchProjectCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 34 · prototype

```
SCustomLaunchProjectCombo::SLATE_ATTRIBUTE(FString,SelectedProject)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157172"></a>

## SCustomLaunchProjectCombo::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 35 · prototype

```
SCustomLaunchProjectCombo::SLATE_ATTRIBUTE(bool,HasProject)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-157173"></a>

## SCustomLaunchProjectCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 43 · prototype

```
UE_API void SCustomLaunchProjectCombo::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-157174"></a>

## SCustomLaunchProjectCombo::MakeProjectSelectionWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 52 · prototype

```
UE_API TSharedRef<SWidget> SCustomLaunchProjectCombo::MakeProjectSelectionWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-157175"></a>

## SCustomLaunchProjectCombo::OnBrowseForProject

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 53 · prototype

```
UE_API void SCustomLaunchProjectCombo::OnBrowseForProject()
```

Реализация для этой записи пока не установлена.

<a id="sym-157176"></a>

## SCustomLaunchProjectCombo::GetProjectName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 55 · prototype

```
UE_API FText SCustomLaunchProjectCombo::GetProjectName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156621)

<a id="sym-157177"></a>

## SCustomLaunchProjectCombo::SetProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Widgets/Shared/SCustomLaunchProjectCombo.h, строка 56 · prototype

```
UE_API void SCustomLaunchProjectCombo::SetProjectPath(FString ProjectPath)
```

[Разбор связанной реализации](symbols-0157.md#sym-156622)

<a id="sym-157178"></a>

## UK2Node_PropertyAccess::CreateClassVariablesFromBlueprint

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 21 · function

```
void UK2Node_PropertyAccess::CreateClassVariablesFromBlueprint(IAnimBlueprintVariableCreationContext & InCreationContext)
```

AST · строки 21–36

```
23 Записывает в GeneratedPropertyName значение NAME_None
25 Объявляет — const bool bRequiresCachedVariable = !bWasResolvedThreadSafe || UAnimBlueprintExtension_PropertyAccess::ContextRequiresCachedVariable(ContextId);
27 Если (ResolvedPinType != FEdGraphPinType() && ResolvedPinType.PinCategory != UEdGraphSchema_K2::PC_Wildcard && bRequiresCachedVariable)
30   Если (FProperty* DestProperty = InCreationContext.CreateUniqueVariable(this, ResolvedPinType))
32     Записывает в GeneratedPropertyName значение DestProperty->GetFName()
33     Вызывает DestProperty->SetMetaData(TEXT("BlueprintCompilerGeneratedDefaults"), TEXT("true"))
```

<a id="sym-157179"></a>

## UK2Node_PropertyAccess::ExpandNode

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 38 · function

```
void UK2Node_PropertyAccess::ExpandNode(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 38–114

```
40 Вызывает Super::ExpandNode(InCompilerContext, InSourceGraph)
42 Вызывает ResolvePropertyAccess()
44 Объявляет — UK2Node_PropertyAccess* OriginalNode = CastChecked<UK2Node_PropertyAccess>(InCompilerContext.MessageLog.FindSourceObject(this));
45 Записывает в OriginalNode->CompiledContext значение FText()
46 Записывает в OriginalNode->CompiledContextDesc значение FText()
48 Объявляет — TUniquePtr<IAnimBlueprintCompilationContext> CompilationContext = IAnimBlueprintCompilationContext::Get(InCompilerContext);
49 Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(GetBlueprint());
50 Объявляет — UAnimBlueprintExtension_PropertyAccess* PropertyAccessExtension = UAnimBlueprintExtension::FindExtension<UAnimBlueprintExtension_PropertyAccess>(AnimBlueprint);
52 Если (!PropertyAccessExtension)
58   Если (UAnimBlueprint* ParentAnimBP = UAnimBlueprint::GetParentAnimBlueprint(AnimBlueprint))
60     Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("PropertyAccess_AnimBlueprintExtension_PropertyAccess_NotFound_ChildAnimBP", "@@ is currently unsupported in Child Animation Blueprints.").ToString(), this)
62   Иначе
64     Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("PropertyAccess_AnimBlueprintExtension_PropertyAccess_NotFound", "Internal compiler error: Property access extension not found for @@.").ToString(), this)
66   Завершает вызов без значения
69 Если (GeneratedPropertyName != NAME_None)
71   Объявляет — TArray<FString> DestPropertyPath;
75   Вызывает DestPropertyPath.Add(GeneratedPropertyName.ToString())
78   Объявляет — FPropertyAccessHandle Handle = PropertyAccessExtension->AddCopy(Path, DestPropertyPath, ContextId, this);
80   Записывает в PostLibraryCompiledHandle значение PropertyAccessExtension->OnPostLibraryCompiled().AddLambda([this, OriginalNode, PropertyAccessExtension, Handle](IAnimBlueprintCompilationBracketContext& /*InCompilationContext*/, IAnimBlueprintGeneratedClassCompiledData& /*OutCompiledData*/) { const FCompiledPropertyAccessHandle CompiledHandle = PropertyAccessExtension->GetCompiledHandle(Handle); if(CompiledHandle.IsValid()) { OriginalNode->CompiledContext = UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext(CompiledHandle); OriginalNode->CompiledContextDesc = UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc(CompiledHandle); } PropertyAccessExtension->OnPostLibraryCompiled().Remove(PostLibraryCompiledHandle); })
92   Объявляет — UK2Node_VariableGet* VariableGetNode = InCompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(this, InSourceGraph);
93   Вызывает VariableGetNode->VariableReference.SetSelfMember(GeneratedPropertyName)
94   Вызывает VariableGetNode->AllocateDefaultPins()
97   Объявляет — UEdGraphPin* VariableValuePin = VariableGetNode->GetValuePin();
98   Вызывает check(VariableValuePin)
99   Вызывает InCompilerContext.MovePinLinksToIntermediate(*GetOutputPin(), *VariableValuePin)
101 Иначе
103   Объявляет — const bool bRequiresCachedVariable = !bWasResolvedThreadSafe || UAnimBlueprintExtension_PropertyAccess::ContextRequiresCachedVariable(ContextId);
104   Вызывает check(!bRequiresCachedVariable)
106   Объявляет — UEnum* EnumClass = StaticEnum<EAnimPropertyAccessCallSite>();
107   Вызывает check(EnumClass != nullptr)
109   Записывает в OriginalNode->CompiledContext значение EnumClass->GetDisplayNameTextByValue((int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched)
110   Записывает в OriginalNode->CompiledContextDesc значение EnumClass->GetToolTipTextByIndex((int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched)
112   Вызывает PropertyAccessExtension->ExpandPropertyAccess(InCompilerContext, Path, InSourceGraph, GetOutputPin())
```

<a id="sym-157180"></a>

## UK2Node_PropertyAccess::ExpandNode::__anon05b4e1570102

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 81 · function

```
UK2Node_PropertyAccess::ExpandNode::__anon05b4e1570102(IAnimBlueprintCompilationBracketContext& , IAnimBlueprintGeneratedClassCompiledData& )
```

Лямбда AST · строки 81–89

```
80 Захват лямбды — [this, OriginalNode, PropertyAccessExtension, Handle]
82 Объявляет — const FCompiledPropertyAccessHandle CompiledHandle = PropertyAccessExtension->GetCompiledHandle(Handle);
83 Если (CompiledHandle.IsValid())
85   Записывает в OriginalNode->CompiledContext значение UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext(CompiledHandle)
86   Записывает в OriginalNode->CompiledContextDesc значение UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc(CompiledHandle)
88 Вызывает PropertyAccessExtension->OnPostLibraryCompiled().Remove(PostLibraryCompiledHandle)
```

<a id="sym-157181"></a>

## UK2Node_PropertyAccess::ResolvePropertyAccess

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 116 · function

```
void UK2Node_PropertyAccess::ResolvePropertyAccess() const
```

AST · строки 116–136

```
118 Если (UBlueprint* Blueprint = GetBlueprint())
120   Записывает в ResolvedProperty значение nullptr
121   Записывает в ResolvedArrayIndex значение INDEX_NONE
122   Объявляет — FProperty* PropertyToResolve = nullptr;
123   Если (IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
125     Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
126     Объявляет — FPropertyAccessResolveResult Result = PropertyAccessEditor.ResolvePropertyAccess(Blueprint->SkeletonGeneratedClass, Path, PropertyToResolve, ResolvedArrayIndex);
127     Записывает в bWasResolvedThreadSafe значение Result.bIsThreadSafe
128     Записывает в ResolvedProperty значение PropertyToResolve
131 Иначе
133   Записывает в ResolvedProperty значение nullptr
134   Записывает в ResolvedArrayIndex значение INDEX_NONE
```

<a id="sym-157182"></a>

## UK2Node_PropertyAccess::SetPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 138 · function

```
void UK2Node_PropertyAccess::SetPath(const TArray<FString> & InPath)
```

AST · строки 138–147

```
140 Записывает в Path значение InPath
142 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
143 Записывает в TextPath значение PropertyAccessEditor.MakeTextPath(Path, GetBlueprint()->SkeletonGeneratedClass)
144 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
145 Вызывает ResolvePropertyAccess()
146 Вызывает ReconstructNode()
```

<a id="sym-157183"></a>

## UK2Node_PropertyAccess::SetPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 149 · function

```
void UK2Node_PropertyAccess::SetPath(TArray<FString> && InPath)
```

AST · строки 149–158

```
151 Записывает в Path значение MoveTemp(InPath)
153 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
154 Записывает в TextPath значение PropertyAccessEditor.MakeTextPath(Path, GetBlueprint()->SkeletonGeneratedClass)
155 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
156 Вызывает ResolvePropertyAccess()
157 Вызывает ReconstructNode()
```

<a id="sym-157184"></a>

## UK2Node_PropertyAccess::ClearPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 160 · function

```
void UK2Node_PropertyAccess::ClearPath()
```

AST · строки 160–168

```
162 Вызывает Path.Empty()
163 Записывает в TextPath значение FText()
164 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
165 Записывает в ResolvedProperty значение nullptr
166 Записывает в ResolvedArrayIndex значение INDEX_NONE
167 Вызывает ReconstructNode()
```

<a id="sym-157185"></a>

## UK2Node_PropertyAccess::AllocatePins

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 170 · function

```
void UK2Node_PropertyAccess::AllocatePins(UEdGraphPin * InOldOutputPin)
```

AST · строки 170–217

```
173 Вызывает ResolvePropertyAccess()
175 Если (UBlueprint* Blueprint = GetBlueprint())
178   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
179   Записывает в TextPath значение PropertyAccessEditor.MakeTextPath(Path, GetBlueprint()->SkeletonGeneratedClass)
181   Объявляет — UEdGraphPin* OutputPin = nullptr;
183   Если (InOldOutputPin != nullptr && InOldOutputPin->LinkedTo.Num() > 0 && InOldOutputPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Wildcard)
186     Записывает в OutputPin значение CreatePin(EGPD_Output, InOldOutputPin->PinType, TEXT("Value"))
187     Записывает в ResolvedPinType значение InOldOutputPin->PinType
190   Если (OutputPin == nullptr && ResolvedProperty.Get() != nullptr)
193     Объявляет — FProperty* PropertyToUse = ResolvedProperty.Get();
194     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(PropertyToUse))
196       Если (ResolvedArrayIndex != INDEX_NONE)
198         Записывает в PropertyToUse значение ArrayProperty->Inner
203     Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
204     Если (K2Schema->ConvertPropertyToPinType(PropertyToUse, ResolvedPinType))
206       Записывает в OutputPin значение CreatePin(EGPD_Output, ResolvedPinType, TEXT("Value"))
210   Если (OutputPin == nullptr)
213     Записывает в OutputPin значение CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Wildcard, TEXT("Value"))
214     Записывает в ResolvedPinType значение OutputPin->PinType
```

<a id="sym-157186"></a>

## UK2Node_PropertyAccess::AllocateDefaultPins

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 219 · function

```
void UK2Node_PropertyAccess::AllocateDefaultPins()
```

Передаёт управление AllocatePins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает AllocatePins()
```

<a id="sym-157187"></a>

## UK2Node_PropertyAccess::ReallocatePinsDuringReconstruction

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 224 · function

```
void UK2Node_PropertyAccess::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 224–236

```
227 Объявляет — UEdGraphPin* OldOutputPin = nullptr;
228 Если (UEdGraphPin** OldOutputPinPtr = OldPins.FindByPredicate([](UEdGraphPin* InPin){ return InPin->PinName == TEXT("Value"); }))
230   Записывает в OldOutputPin значение *OldOutputPinPtr
233 Вызывает AllocatePins(OldOutputPin)
235 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-157188"></a>

## UK2Node_PropertyAccess::ReallocatePinsDuringReconstruction::__anon05b4e1570202

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 228 · function

```
UK2Node_PropertyAccess::ReallocatePinsDuringReconstruction::__anon05b4e1570202(UEdGraphPin* InPin)
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — []
228 Возвращает InPin->PinName == TEXT("Value")
```

<a id="sym-157189"></a>

## UK2Node_PropertyAccess::GetNodeTitle

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 238 · function

```
FText UK2Node_PropertyAccess::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "PropertyAccess", "Property Access". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает LOCTEXT("PropertyAccess", "Property Access")
```

<a id="sym-157190"></a>

## UK2Node_PropertyAccess::AddPinSearchMetaDataInfo

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 243 · function

```
void UK2Node_PropertyAccess::AddPinSearchMetaDataInfo(const UEdGraphPin * InPin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 243–252

```
245 Вызывает Super::AddPinSearchMetaDataInfo(InPin, OutTaggedMetaData)
248 Если (!TextPath.IsEmpty())
250   Вызывает OutTaggedMetaData.Emplace(FText::FromString(TEXT("Binding")), TextPath)
```

<a id="sym-157191"></a>

## UK2Node_PropertyAccess::PinConnectionListChanged

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 254 · function

```
void UK2Node_PropertyAccess::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 254–260

```
256 Если (Pin && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard && Pin->LinkedTo.Num() > 0)
258   Записывает в Pin->PinType значение ResolvedPinType = Pin->LinkedTo[0]->PinType
```

<a id="sym-157192"></a>

## UK2Node_PropertyAccess::GetMenuActions

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 262 · function

```
void UK2Node_PropertyAccess::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 262–271

```
264 Объявляет — UClass* NodeClass = GetClass();
265 Если (ActionRegistrar.IsOpenForRegistration(NodeClass))
267   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(NodeClass);
268   Вызывает check(NodeSpawner)
269   Вызывает ActionRegistrar.AddBlueprintAction(NodeClass, NodeSpawner)
```

<a id="sym-157193"></a>

## UK2Node_PropertyAccess::GetMenuCategory

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 273 · function

```
FText UK2Node_PropertyAccess::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Variables. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Variables)
```

<a id="sym-157194"></a>

## UK2Node_PropertyAccess::IsCompatibleWithGraph

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 278 · function

```
bool UK2Node_PropertyAccess::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

AST · строки 278–296

```
280 Объявляет — IPropertyAccessBlueprintBinding::FContext BindingContext;
281 Записывает в BindingContext.Blueprint значение FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph)
282 Записывает в BindingContext.Graph значение TargetGraph
283 Записывает в BindingContext.Node значение this
284 Записывает в BindingContext.Pin значение FindPin(TEXT("Value"))
287 Перебор — for(IPropertyAccessBlueprintBinding* Binding : IModularFeatures::Get().GetModularFeatureImplementations<IPropertyAccessBlueprintBinding>("PropertyAccessBlueprintBinding"))
289   Если (Binding->CanBindToContext(BindingContext))
291     Возвращает true
295 Возвращает false
```

<a id="sym-157195"></a>

## UK2Node_PropertyAccess::GetTooltipText

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 298 · function

```
FText UK2Node_PropertyAccess::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "PropertyAccessTooltip", "Accesses properties according to property path". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает LOCTEXT("PropertyAccessTooltip", "Accesses properties according to property path")
```

<a id="sym-157196"></a>

## UK2Node_PropertyAccess::HasResolvedPinType

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 303 · function

```
bool UK2Node_PropertyAccess::HasResolvedPinType() const
```

AST · строки 303–306

```
305 Возвращает ResolvedPinType != FEdGraphPinType() && ResolvedPinType.PinCategory != UEdGraphSchema_K2::PC_Wildcard
```

<a id="sym-157197"></a>

## UK2Node_PropertyAccess::PostEditUndo

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 308 · function

```
void UK2Node_PropertyAccess::PostEditUndo()
```

AST · строки 308–313

```
310 Вызывает Super::PostEditUndo()
312 Вызывает ResolvePropertyAccess()
```

<a id="sym-157198"></a>

## UK2Node_PropertyAccess::HandleVariableRenamed

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 315 · function

```
void UK2Node_PropertyAccess::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

AST · строки 315–342

```
317 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
319 Объявляет — UClass* SkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(InVariableClass);
322 Объявляет — TArray<int32> RenameIndices;
323 Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
324 Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
325 Записывает в ResolveArgs.PropertyFunction значение [InOldVarName, SkeletonVariableClass, &RenameIndices](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { UClass* OwnerClass = InProperty->GetOwnerClass(); if(OwnerClass && InProperty->GetFName() == InOldVarName && OwnerClass->IsChildOf(SkeletonVariableClass)) { RenameIndices.Add(InSegmentIndex); } }
334 Вызывает PropertyAccessEditor.ResolvePropertyAccess(GetBlueprint()->SkeletonGeneratedClass, Path, ResolveArgs)
337 Перебор — for(const int32& RenameIndex : RenameIndices)
339   Записывает в Path[RenameIndex] значение InNewVarName.ToString()
340   Записывает в TextPath значение PropertyAccessEditor.MakeTextPath(Path, GetBlueprint()->SkeletonGeneratedClass)
```

<a id="sym-157199"></a>

## UK2Node_PropertyAccess::HandleVariableRenamed::__anon05b4e1570302

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 326 · function

```
UK2Node_PropertyAccess::HandleVariableRenamed::__anon05b4e1570302(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 326–332

```
325 Захват лямбды — [InOldVarName, SkeletonVariableClass, &RenameIndices]
327 Объявляет — UClass* OwnerClass = InProperty->GetOwnerClass();
328 Если (OwnerClass && InProperty->GetFName() == InOldVarName && OwnerClass->IsChildOf(SkeletonVariableClass))
330   Вызывает RenameIndices.Add(InSegmentIndex)
```

<a id="sym-157200"></a>

## UK2Node_PropertyAccess::HandleFunctionRenamed

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 344 · function

```
void UK2Node_PropertyAccess::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

AST · строки 344–371

```
346 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
348 Объявляет — UClass* SkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunctionClass);
351 Объявляет — TArray<int32> RenameIndices;
352 Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
353 Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
354 Записывает в ResolveArgs.FunctionFunction значение [InOldFuncName, SkeletonFunctionClass, &RenameIndices](int32 InSegmentIndex, UFunction* InFunction, FProperty* InReturnProperty) { const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass()); if(OwnerSkeletonFunctionClass && InFunction->GetFName() == InOldFuncName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass)) { RenameIndices.Add(InSegmentIndex); } }
363 Вызывает PropertyAccessEditor.ResolvePropertyAccess(GetBlueprint()->SkeletonGeneratedClass, Path, ResolveArgs)
366 Перебор — for(const int32& RenameIndex : RenameIndices)
368   Записывает в Path[RenameIndex] значение InNewFuncName.ToString()
369   Записывает в TextPath значение PropertyAccessEditor.MakeTextPath(Path, GetBlueprint()->SkeletonGeneratedClass)
```

<a id="sym-157201"></a>

## UK2Node_PropertyAccess::HandleFunctionRenamed::__anon05b4e1570402

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 355 · function

```
UK2Node_PropertyAccess::HandleFunctionRenamed::__anon05b4e1570402(int32 InSegmentIndex, UFunction* InFunction, FProperty* InReturnProperty)
```

Лямбда AST · строки 355–361

```
354 Захват лямбды — [InOldFuncName, SkeletonFunctionClass, &RenameIndices]
356 Объявляет — const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass());
357 Если (OwnerSkeletonFunctionClass && InFunction->GetFName() == InOldFuncName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass))
359   Вызывает RenameIndices.Add(InSegmentIndex)
```

<a id="sym-157202"></a>

## UK2Node_PropertyAccess::ReplaceReferences

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 373 · function

```
void UK2Node_PropertyAccess::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

AST · строки 373–404

```
375 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
377 Объявляет — UClass* SkeletonClass = InBlueprint->SkeletonGeneratedClass;
379 Объявляет — FMemberReference Source = InSource;
380 Объявляет — FProperty* SourceProperty = Source.ResolveMember<FProperty>(InBlueprint);
381 Объявляет — FMemberReference Replacement = InReplacement;
382 Объявляет — FProperty* ReplacementProperty = Replacement.ResolveMember<FProperty>(InReplacementBlueprint);
385 Объявляет — TArray<int32> ReplaceIndices;
386 Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
387 Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
388 Записывает в ResolveArgs.PropertyFunction значение [SourceProperty, &ReplaceIndices](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { if(InProperty == SourceProperty) { ReplaceIndices.Add(InSegmentIndex); } }
396 Вызывает PropertyAccessEditor.ResolvePropertyAccess(GetBlueprint()->SkeletonGeneratedClass, Path, ResolveArgs)
399 Перебор — for(const int32& RenameIndex : ReplaceIndices)
401   Записывает в Path[RenameIndex] значение ReplacementProperty->GetName()
402   Записывает в TextPath значение PropertyAccessEditor.MakeTextPath(Path, GetBlueprint()->SkeletonGeneratedClass)
```

<a id="sym-157203"></a>

## UK2Node_PropertyAccess::ReplaceReferences::__anon05b4e1570502

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 389 · function

```
UK2Node_PropertyAccess::ReplaceReferences::__anon05b4e1570502(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 389–394

```
388 Захват лямбды — [SourceProperty, &ReplaceIndices]
390 Если (InProperty == SourceProperty)
392   Вызывает ReplaceIndices.Add(InSegmentIndex)
```

<a id="sym-157204"></a>

## UK2Node_PropertyAccess::ReferencesVariable

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 406 · function

```
bool UK2Node_PropertyAccess::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

AST · строки 406–437

```
408 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
410 Объявляет — const UClass* SkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InScope));
413 Объявляет — bool bReferencesVariable = false;
415 Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
416 Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
417 Записывает в ResolveArgs.PropertyFunction значение [InVarName, SkeletonVariableClass, &bReferencesVariable](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { if(SkeletonVariableClass) { const UClass* OwnerSkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InProperty->GetOwnerStruct())); if(OwnerSkeletonVariableClass && InProperty->GetFName() == InVarName && OwnerSkeletonVariableClass->IsChildOf(SkeletonVariableClass)) { bReferencesVariable = true; } } else if(InProperty->GetFName() == InVarName) { bReferencesVariable = true; } }
434 Вызывает PropertyAccessEditor.ResolvePropertyAccess(GetBlueprint()->SkeletonGeneratedClass, Path, ResolveArgs)
436 Возвращает bReferencesVariable
```

<a id="sym-157205"></a>

## UK2Node_PropertyAccess::ReferencesVariable::__anon05b4e1570602

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 418 · function

```
UK2Node_PropertyAccess::ReferencesVariable::__anon05b4e1570602(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 418–432

```
417 Захват лямбды — [InVarName, SkeletonVariableClass, &bReferencesVariable]
419 Если (SkeletonVariableClass)
421   Объявляет — const UClass* OwnerSkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InProperty->GetOwnerStruct()));
423   Если (OwnerSkeletonVariableClass && InProperty->GetFName() == InVarName && OwnerSkeletonVariableClass->IsChildOf(SkeletonVariableClass))
425     Записывает в bReferencesVariable значение true
428 Иначе
428   Если (InProperty->GetFName() == InVarName)
430     Записывает в bReferencesVariable значение true
```

<a id="sym-157206"></a>

## UK2Node_PropertyAccess::ReferencesFunction

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 439 · function

```
bool UK2Node_PropertyAccess::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

AST · строки 439–470

```
441 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
443 Объявляет — const UClass* SkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InScope));
446 Объявляет — bool bReferencesFunction = false;
448 Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
449 Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
450 Записывает в ResolveArgs.FunctionFunction значение [InFunctionName, SkeletonFunctionClass, &bReferencesFunction](int32 InSegmentIndex, UFunction* InFunction, FProperty* InProperty) { if (SkeletonFunctionClass) { const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass()); if (OwnerSkeletonFunctionClass && InFunction->GetFName() == InFunctionName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass)) { bReferencesFunction = true; } } else if (InFunction->GetFName() == InFunctionName) { bReferencesFunction = true; } }
467 Вызывает PropertyAccessEditor.ResolvePropertyAccess(GetBlueprint()->SkeletonGeneratedClass, Path, ResolveArgs)
469 Возвращает bReferencesFunction
```

<a id="sym-157207"></a>

## UK2Node_PropertyAccess::ReferencesFunction::__anon05b4e1570702

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 451 · function

```
UK2Node_PropertyAccess::ReferencesFunction::__anon05b4e1570702(int32 InSegmentIndex, UFunction* InFunction, FProperty* InProperty)
```

Лямбда AST · строки 451–465

```
450 Захват лямбды — [InFunctionName, SkeletonFunctionClass, &bReferencesFunction]
452 Если (SkeletonFunctionClass)
454   Объявляет — const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass());
456   Если (OwnerSkeletonFunctionClass && InFunction->GetFName() == InFunctionName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass))
458     Записывает в bReferencesFunction значение true
461 Иначе
461   Если (InFunction->GetFName() == InFunctionName)
463     Записывает в bReferencesFunction значение true
```

<a id="sym-157208"></a>

## UK2Node_PropertyAccess::GetResolvedProperty

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.cpp, строка 472 · function

```
const FProperty * UK2Node_PropertyAccess::GetResolvedProperty() const
```

AST · строки 472–482

```
474 Если (const FProperty* Property = ResolvedProperty.Get())
476   Возвращает Property
479 Вызывает ResolvePropertyAccess()
481 Возвращает ResolvedProperty.Get()
```

<a id="sym-157209"></a>

## UK2Node_PropertyAccess::SetPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 21 · prototype

```
void UK2Node_PropertyAccess::SetPath(const TArray<FString> & InPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157182)

Комментарий исходника

```
Set the path and attempt to resolve the leaf property.
```

<a id="sym-157210"></a>

## UK2Node_PropertyAccess::SetPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 22 · prototype

```
void UK2Node_PropertyAccess::SetPath(TArray<FString> && InPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157183)

<a id="sym-157211"></a>

## UK2Node_PropertyAccess::ClearPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 25 · prototype

```
void UK2Node_PropertyAccess::ClearPath()
```

[Разбор связанной реализации](symbols-0158.md#sym-157184)

Комментарий исходника

```
Clear the path
```

<a id="sym-157212"></a>

## UK2Node_PropertyAccess::GetPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 28 · function

```
const TArray<FString> & UK2Node_PropertyAccess::GetPath() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Path
```

<a id="sym-157213"></a>

## UK2Node_PropertyAccess::GetTextPath

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 31 · function

```
const FText & UK2Node_PropertyAccess::GetTextPath() const
```

Границы Ctags · строки 31–31

```
31 Возвращает TextPath
```

<a id="sym-157214"></a>

## UK2Node_PropertyAccess::GetResolvedProperty

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 34 · prototype

```
const FProperty * UK2Node_PropertyAccess::GetResolvedProperty() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157208)

Комментарий исходника

```
Get the resolved leaf property, if any.
```

<a id="sym-157215"></a>

## UK2Node_PropertyAccess::GetResolvedArrayIndex

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 37 · function

```
int32 UK2Node_PropertyAccess::GetResolvedArrayIndex() const
```

AST · строки 37–37

```
37 Возвращает ResolvedArrayIndex
```

<a id="sym-157216"></a>

## UK2Node_PropertyAccess::GetResolvedPinType

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 40 · function

```
const FEdGraphPinType & UK2Node_PropertyAccess::GetResolvedPinType() const
```

Границы Ctags · строки 40–40

```
40 Возвращает ResolvedPinType
```

<a id="sym-157217"></a>

## UK2Node_PropertyAccess::HasResolvedPinType

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 43 · prototype

```
bool UK2Node_PropertyAccess::HasResolvedPinType() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157196)

Комментарий исходника

```
Check whether we have a resolved pin type
```

<a id="sym-157218"></a>

## UK2Node_PropertyAccess::GetOutputPin

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 46 · function

```
UEdGraphPin * UK2Node_PropertyAccess::GetOutputPin() const
```

AST · строки 46–46

```
46 Возвращает FindPinChecked(TEXT("Value"), EGPD_Output)
```

<a id="sym-157219"></a>

## UK2Node_PropertyAccess::GetContextId

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 49 · function

```
FName UK2Node_PropertyAccess::GetContextId() const
```

AST · строки 49–49

```
49 Возвращает ContextId
```

<a id="sym-157220"></a>

## UK2Node_PropertyAccess::SetContextId

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 52 · function

```
void UK2Node_PropertyAccess::SetContextId(const FName & InContextId)
```

Выполняет присваивание ContextId из InContextId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в ContextId значение InContextId
```

<a id="sym-157221"></a>

## UK2Node_PropertyAccess::GetCompiledContext

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 55 · function

```
const FText & UK2Node_PropertyAccess::GetCompiledContext() const
```

Границы Ctags · строки 55–55

```
55 Возвращает CompiledContext
```

<a id="sym-157222"></a>

## UK2Node_PropertyAccess::GetCompiledContextDesc

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 58 · function

```
const FText & UK2Node_PropertyAccess::GetCompiledContextDesc() const
```

Границы Ctags · строки 58–58

```
58 Возвращает CompiledContextDesc
```

<a id="sym-157223"></a>

## UK2Node_PropertyAccess::CreateClassVariablesFromBlueprint

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 100 · prototype

```
void UK2Node_PropertyAccess::CreateClassVariablesFromBlueprint(IAnimBlueprintVariableCreationContext & InCreationContext)
```

[Разбор связанной реализации](symbols-0158.md#sym-157178)

Комментарий исходника

```
IClassVariableCreator interface
```

<a id="sym-157224"></a>

## UK2Node_PropertyAccess::PostEditUndo

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 103 · prototype

```
void UK2Node_PropertyAccess::PostEditUndo()
```

[Разбор связанной реализации](symbols-0158.md#sym-157197)

Комментарий исходника

```
UObject interface
```

<a id="sym-157225"></a>

## UK2Node_PropertyAccess::AllocateDefaultPins

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 106 · prototype

```
void UK2Node_PropertyAccess::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0158.md#sym-157186)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-157226"></a>

## UK2Node_PropertyAccess::GetNodeTitle

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 107 · prototype

```
FText UK2Node_PropertyAccess::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157189)

<a id="sym-157227"></a>

## UK2Node_PropertyAccess::AddPinSearchMetaDataInfo

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 108 · prototype

```
void UK2Node_PropertyAccess::AddPinSearchMetaDataInfo(const UEdGraphPin * InPin,TArray<FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157190)

<a id="sym-157228"></a>

## UK2Node_PropertyAccess::PinConnectionListChanged

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 109 · prototype

```
void UK2Node_PropertyAccess::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0158.md#sym-157191)

<a id="sym-157229"></a>

## UK2Node_PropertyAccess::IsCompatibleWithGraph

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 110 · prototype

```
bool UK2Node_PropertyAccess::IsCompatibleWithGraph(UEdGraph const * TargetGraph) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157194)

<a id="sym-157230"></a>

## UK2Node_PropertyAccess::ExpandNode

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 113 · prototype

```
void UK2Node_PropertyAccess::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0158.md#sym-157179)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-157231"></a>

## UK2Node_PropertyAccess::ReallocatePinsDuringReconstruction

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 114 · prototype

```
void UK2Node_PropertyAccess::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0158.md#sym-157187)

<a id="sym-157232"></a>

## UK2Node_PropertyAccess::IsNodePure

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 115 · function

```
bool UK2Node_PropertyAccess::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-157233"></a>

## UK2Node_PropertyAccess::GetMenuActions

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 116 · prototype

```
void UK2Node_PropertyAccess::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157192)

<a id="sym-157234"></a>

## UK2Node_PropertyAccess::GetMenuCategory

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 117 · prototype

```
FText UK2Node_PropertyAccess::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157193)

<a id="sym-157235"></a>

## UK2Node_PropertyAccess::DrawNodeAsVariable

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 118 · function

```
bool UK2Node_PropertyAccess::DrawNodeAsVariable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-157236"></a>

## UK2Node_PropertyAccess::GetTooltipText

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 119 · prototype

```
FText UK2Node_PropertyAccess::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157195)

<a id="sym-157237"></a>

## UK2Node_PropertyAccess::HandleVariableRenamed

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 120 · prototype

```
void UK2Node_PropertyAccess::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

[Разбор связанной реализации](symbols-0158.md#sym-157198)

<a id="sym-157238"></a>

## UK2Node_PropertyAccess::HandleFunctionRenamed

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 121 · prototype

```
void UK2Node_PropertyAccess::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

[Разбор связанной реализации](symbols-0158.md#sym-157200)

<a id="sym-157239"></a>

## UK2Node_PropertyAccess::ReplaceReferences

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 122 · prototype

```
void UK2Node_PropertyAccess::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

[Разбор связанной реализации](symbols-0158.md#sym-157202)

<a id="sym-157240"></a>

## UK2Node_PropertyAccess::ReferencesVariable

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 123 · prototype

```
bool UK2Node_PropertyAccess::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157204)

<a id="sym-157241"></a>

## UK2Node_PropertyAccess::ReferencesFunction

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 124 · prototype

```
bool UK2Node_PropertyAccess::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157206)

<a id="sym-157242"></a>

## UK2Node_PropertyAccess::AllocatePins

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 127 · prototype

```
void UK2Node_PropertyAccess::AllocatePins(UEdGraphPin * InOldOutputPin=nullptr)
```

[Разбор связанной реализации](symbols-0158.md#sym-157185)

Комментарий исходника

```
Helper function for pin allocation
```

<a id="sym-157243"></a>

## UK2Node_PropertyAccess::ResolvePropertyAccess

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/K2Node_PropertyAccess.h, строка 130 · prototype

```
void UK2Node_PropertyAccess::ResolvePropertyAccess() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157181)

Комментарий исходника

```
Attempt to resolve the path to a leaf property. Const function that modifies mutable internally cached values
```

<a id="sym-157244"></a>

## FPropertyAccessNodeFactory::CreateNode

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/PropertyAccessNodeFactory.cpp, строка 7 · function

```
TSharedPtr<SGraphNode> FPropertyAccessNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

AST · строки 7–15

```
9 Если (UK2Node_PropertyAccess* K2Node_PropertyAccess = Cast<UK2Node_PropertyAccess>(InNode))
11   Возвращает SNew(SPropertyAccessNode, K2Node_PropertyAccess)
14 Возвращает nullptr
```

<a id="sym-157245"></a>

## FPropertyAccessNodeFactory::CreateNode

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/PropertyAccessNodeFactory.h, строка 10 · prototype

```
TSharedPtr<SGraphNode> FPropertyAccessNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157244)

Комментарий исходника

```
FGraphPanelNodeFactory interface
```

<a id="sym-157246"></a>

## FPropertyAccessNodeModule::StartupModule

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/PropertyAccessNodeModule.cpp, строка 10 · function

```
void FPropertyAccessNodeModule::StartupModule()
```

AST · строки 10–14

```
12 Записывает в PropertyAccessNodeFactory значение MakeShared<FPropertyAccessNodeFactory>()
13 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(PropertyAccessNodeFactory)
```

<a id="sym-157247"></a>

## FPropertyAccessNodeModule::ShutdownModule

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/PropertyAccessNodeModule.cpp, строка 16 · function

```
void FPropertyAccessNodeModule::ShutdownModule()
```

Передаёт управление FEdGraphUtilities::UnregisterVisualNodeFactory с аргументами PropertyAccessNodeFactory. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(PropertyAccessNodeFactory)
```

<a id="sym-157248"></a>

## SPropertyAccessNode::Construct

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 23 · function

```
void SPropertyAccessNode::Construct(const FArguments & InArgs,UK2Node_PropertyAccess * InNode)
```

AST · строки 23–38

```
25 Записывает в GraphNode значение InNode
27 Вызывает SetCursor( EMouseCursor::CardinalCross )
29 Вызывает UpdateGraphNode()
32 Если (RightNodeBox->GetChildren()->Num() > 0)
34   Объявляет — SVerticalBox::FSlot& PinSlot = RightNodeBox->GetSlot(0);
35   Вызывает PinSlot.SetVerticalAlignment(VAlign_Center)
36   Вызывает PinSlot.SetFillHeight(1.0f)
```

<a id="sym-157249"></a>

## SPropertyAccessNode::CanBindProperty

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 40 · function

```
bool SPropertyAccessNode::CanBindProperty(FProperty * InProperty) const
```

AST · строки 40–89

```
42 Объявляет — UK2Node_PropertyAccess* K2Node_PropertyAccess = CastChecked<UK2Node_PropertyAccess>(GraphNode);
44 Если (InProperty == nullptr)
46   Возвращает true
49 Если (IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
51   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
53   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
55   Объявляет — FEdGraphPinType ResolvedPinType = K2Node_PropertyAccess->GetResolvedPinType();
56   Объявляет — FEdGraphPinType PropertyPinType;
57   Если (ResolvedPinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard)
60     Возвращает true
62   Иначе
62     Если (Schema->ConvertPropertyToPinType(InProperty, PropertyPinType))
65       Возвращает PropertyAccessEditor.GetPinTypeCompatibility(PropertyPinType, ResolvedPinType) != EPropertyAccessCompatibility::Incompatible
67     Иначе
70       Объявляет — const FProperty* ResolvedProperty = K2Node_PropertyAccess->GetResolvedProperty();
71       Если (ResolvedProperty != nullptr)
73         Объявляет — const FProperty* PropertyToUse = ResolvedProperty;
74         Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ResolvedProperty))
76           Если (K2Node_PropertyAccess->GetResolvedArrayIndex() != INDEX_NONE)
78             Записывает в PropertyToUse значение ArrayProperty->Inner
83         Возвращает PropertyAccessEditor.GetPropertyCompatibility(InProperty, PropertyToUse) != EPropertyAccessCompatibility::Incompatible
88 Возвращает false
```

<a id="sym-157250"></a>

## SPropertyAccessNode::UpdateTitleWidget

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 91 · function

```
TSharedRef<SWidget> SPropertyAccessNode::UpdateTitleWidget(FText InTitleText,TSharedPtr<SWidget> InTitleWidget,EHorizontalAlignment & InOutTitleHAlign,FMargin & InOutTitleMargin) const
```

AST · строки 91–323

```
93 Объявляет — UK2Node_PropertyAccess* K2Node_PropertyAccess = CastChecked<UK2Node_PropertyAccess>(GraphNode);
95 Объявляет — FPropertyBindingWidgetArgs Args;
97 Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda([this](FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) { return CanBindProperty(InProperty); })
102 Записывает в Args.OnCanBindFunction значение FOnCanBindFunction::CreateLambda([this](UFunction* InFunction) { if(InFunction->NumParms != 1 || InFunction->GetReturnProperty() == nullptr || !InFunction->HasAnyFunctionFlags(FUNC_BlueprintPure)) { return false; } // check the return property directly return CanBindProperty(InFunction->GetReturnProperty()); })
113 Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass) { return true; })
118 Записывает в Args.OnAddBinding значение FOnAddBinding::CreateLambda([K2Node_PropertyAccess](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { if(IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor")) { IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); K2Node_PropertyAccess->Modify(); TArray<FString> StringPath; PropertyAccessEditor.MakeStringPath(InBindingChain, StringPath); K2Node_PropertyAccess->SetPath(MoveTemp(StringPath)); FBlueprintEditorUtils::MarkBlueprintAsModified(K2Node_PropertyAccess->GetBlueprint()); } })
134 Записывает в Args.OnRemoveBinding значение FOnRemoveBinding::CreateLambda([K2Node_PropertyAccess](FName InPropertyName) { K2Node_PropertyAccess->Modify(); K2Node_PropertyAccess->ClearPath(); FBlueprintEditorUtils::MarkBlueprintAsModified(K2Node_PropertyAccess->GetBlueprint()); })
142 Записывает в Args.OnCanRemoveBinding значение FOnCanRemoveBinding::CreateLambda([K2Node_PropertyAccess](FName InPropertyName) { return K2Node_PropertyAccess->GetPath().Num() > 0; })
147 Записывает в Args.CurrentBindingText значение MakeAttributeLambda([K2Node_PropertyAccess]() { const FText& TextPath = K2Node_PropertyAccess->GetTextPath(); return TextPath.IsEmpty() ? LOCTEXT("Bind", "Bind") : TextPath; })
153 Записывает в Args.CurrentBindingToolTipText значение MakeAttributeLambda([K2Node_PropertyAccess]() { const FText& TextPath = K2Node_PropertyAccess->GetTextPath(); if(TextPath.IsEmpty()) { return LOCTEXT("EmptyBinding", "Access is not bound to anything"); } else { IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); const FText UnderlyingPath = PropertyAccessEditor.MakeTextPath(K2Node_PropertyAccess->GetPath()); const FText& CompilationContext = K2Node_PropertyAccess->GetCompiledContext(); const FText& CompilationContextDesc = K2Node_PropertyAccess->GetCompiledContextDesc(); if(CompilationContext.IsEmpty() && CompilationContextDesc.IsEmpty()) { return FText::Format(LOCTEXT("ToolTipFormat", "Access property '{0}'\nNative: {1}"), TextPath, UnderlyingPath); } else { return FText::Format(LOCTEXT("CompiledAccessToolTipFormat", "Access property '{0}'\nNative: {1}\n{2}\n{3}"), TextPath, UnderlyingPath, CompilationContext, CompilationContextDesc); } } })
178 Записывает в Args.CurrentBindingImage значение MakeAttributeLambda([K2Node_PropertyAccess]() { if(const FProperty* Property = K2Node_PropertyAccess->GetResolvedProperty()) { if(Cast<UFunction>(Property->GetOwnerUField()) != nullptr) { static FName FunctionIcon(TEXT("GraphEditor.Function_16x")); return FAppStyle::GetBrush(FunctionIcon); } else { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); FEdGraphPinType PinType; Schema->ConvertPropertyToPinType(K2Node_PropertyAccess->GetResolvedProperty(), PinType); return FBlueprintEditorUtils::GetIconFromPin(PinType, true); } } static FName PropertyIcon(TEXT("Kismet.Tabs.Variables")); return FAppStyle::GetBrush(PropertyIcon); })
201 Записывает в Args.CurrentBindingColor значение MakeAttributeLambda([K2Node_PropertyAccess]() { if(K2Node_PropertyAccess->GetResolvedProperty()) { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); FEdGraphPinType PinType; Schema->ConvertPropertyToPinType(K2Node_PropertyAccess->GetResolvedProperty(), PinType); return Schema->GetPinTypeColor(PinType); } else { return FLinearColor(0.5f, 0.5f, 0.5f); } })
218 Объявляет — IPropertyAccessBlueprintBinding::FContext BindingContext;
219 Записывает в BindingContext.Blueprint значение FBlueprintEditorUtils::FindBlueprintForNode(K2Node_PropertyAccess)
220 Записывает в BindingContext.Graph значение K2Node_PropertyAccess->GetGraph()
221 Записывает в BindingContext.Node значение K2Node_PropertyAccess
222 Записывает в BindingContext.Pin значение K2Node_PropertyAccess->FindPin(TEXT("Value"))
224 Объявляет — IPropertyAccessBlueprintBinding::FBindingMenuArgs MenuArgs;
225 Записывает в MenuArgs.OnSetPropertyAccessContextId значение FOnSetPropertyAccessContextId::CreateLambda([K2Node_PropertyAccess](const FName& InContextId) { K2Node_PropertyAccess->Modify(); K2Node_PropertyAccess->SetContextId(InContextId); FBlueprintEditorUtils::MarkBlueprintAsModified(K2Node_PropertyAccess->GetBlueprint()); })
231 Записывает в MenuArgs.OnCanSetPropertyAccessContextId значение FOnCanSetPropertyAccessContextId::CreateLambda([K2Node_PropertyAccess](const FName& InContextId) { return K2Node_PropertyAccess->HasResolvedPinType(); })
235 Записывает в MenuArgs.OnGetPropertyAccessContextId значение FOnGetPropertyAccessContextId::CreateLambda([K2Node_PropertyAccess]() { return K2Node_PropertyAccess->GetContextId(); })
241 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
242 Перебор — for(IPropertyAccessBlueprintBinding* Binding : IModularFeatures::Get().GetModularFeatureImplementations<IPropertyAccessBlueprintBinding>("PropertyAccessBlueprintBinding"))
244   Объявляет — TSharedPtr<FExtender> BindingExtender = Binding->MakeBindingMenuExtender(BindingContext, MenuArgs);
245   Если (BindingExtender)
247     Вызывает Extenders.Add(BindingExtender)
251 Если (Extenders.Num() > 0)
253   Записывает в Args.MenuExtender значение FExtender::Combine(Extenders)
256 Записывает в Args.bAllowArrayElementBindings значение true
257 Записывает в Args.bAllowNewBindings значение false
258 Записывает в Args.bAllowUObjectFunctions значение true
259 Записывает в Args.bAllowStructFunctions значение true
261 Объявляет — TSharedPtr<SWidget> PropertyBindingWidget;
263 Если (IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
265   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
266   Записывает в PropertyBindingWidget значение PropertyAccessEditor.MakePropertyBindingWidget(K2Node_PropertyAccess->GetBlueprint(), Args)
268 Иначе
270   Записывает в PropertyBindingWidget значение SNullWidget::NullWidget
273 Объявляет — const FTextBlockStyle& TextBlockStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PropertyAccess.CompiledContext.Text");
275 Записывает в InTitleWidget значение SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SPropertyAccessNode::UseLowDetailNodeTitles) .LowDetail() [ SNew(SSpacer) ] .HighDetail() [ SNew(SOverlay) +SOverlay::Slot() [ PropertyBindingWidget.ToSharedRef() ] +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SBorder) .Padding(1.0f) .BorderImage(FAppStyle::GetBrush("PropertyAccess.CompiledContext.Border")) .RenderTransform_Lambda([K2Node_PropertyAccess, &TextBlockStyle]() { const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); FVector2D TextSize = FontMeasureService->Measure(K2Node_PropertyAccess->GetCompiledContext(), TextBlockStyle.Font); return FSlateRenderTransform(FVector2D(0.0f, TextSize.Y)); }) [ SNew(STextBlock) .TextStyle(&TextBlockStyle) .Visibility_Lambda([K2Node_PropertyAccess]() { return K2Node_PropertyAccess->GetCompiledContext().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .Text_Lambda([K2Node_PropertyAccess]() { return K2Node_PropertyAccess->GetCompiledContext(); }) ] ] ]
317 Вызывает InTitleWidget->SetCursor( EMouseCursor::Default )
319 Записывает в InOutTitleHAlign значение HAlign_Left
320 Записывает в InOutTitleMargin значение FMargin(40.0f, 14.0f, 40.0f, 14.0f)
322 Возвращает InTitleWidget.ToSharedRef()
```

<a id="sym-157251"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0102

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 98 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0102(FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [this]
99 Возвращает CanBindProperty(InProperty)
```

<a id="sym-157252"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0202

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 103 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0202(UFunction* InFunction)
```

Лямбда AST · строки 103–111

```
102 Захват лямбды — [this]
104 Если (InFunction->NumParms != 1 || InFunction->GetReturnProperty() == nullptr || !InFunction->HasAnyFunctionFlags(FUNC_BlueprintPure))
106   Возвращает false
110 Возвращает CanBindProperty(InFunction->GetReturnProperty())
```

<a id="sym-157253"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0302

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 114 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0302(UClass* InClass)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Возвращает true
```

<a id="sym-157254"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0402

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 119 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0402(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 119–132

```
118 Захват лямбды — [K2Node_PropertyAccess]
120 Если (IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
122   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
124   Вызывает K2Node_PropertyAccess->Modify()
126   Объявляет — TArray<FString> StringPath;
127   Вызывает PropertyAccessEditor.MakeStringPath(InBindingChain, StringPath)
128   Вызывает K2Node_PropertyAccess->SetPath(MoveTemp(StringPath))
130   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(K2Node_PropertyAccess->GetBlueprint())
```

<a id="sym-157255"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0502

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 135 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0502(FName InPropertyName)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [K2Node_PropertyAccess]
136 Вызывает K2Node_PropertyAccess->Modify()
138 Вызывает K2Node_PropertyAccess->ClearPath()
139 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(K2Node_PropertyAccess->GetBlueprint())
```

<a id="sym-157256"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0602

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 143 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0602(FName InPropertyName)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [K2Node_PropertyAccess]
144 Возвращает K2Node_PropertyAccess->GetPath().Num() > 0
```

<a id="sym-157257"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0702

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 148 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0702()
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [K2Node_PropertyAccess]
149 Объявляет — const FText& TextPath = K2Node_PropertyAccess->GetTextPath();
150 Возвращает TextPath.IsEmpty() ? LOCTEXT("Bind", "Bind") : TextPath
```

<a id="sym-157258"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0802

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 154 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0802()
```

Лямбда AST · строки 154–176

```
153 Захват лямбды — [K2Node_PropertyAccess]
155 Объявляет — const FText& TextPath = K2Node_PropertyAccess->GetTextPath();
156 Если (TextPath.IsEmpty())
158   Возвращает LOCTEXT("EmptyBinding", "Access is not bound to anything")
160 Иначе
162   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
163   Объявляет — const FText UnderlyingPath = PropertyAccessEditor.MakeTextPath(K2Node_PropertyAccess->GetPath());
164   Объявляет — const FText& CompilationContext = K2Node_PropertyAccess->GetCompiledContext();
165   Объявляет — const FText& CompilationContextDesc = K2Node_PropertyAccess->GetCompiledContextDesc();
166   Если (CompilationContext.IsEmpty() && CompilationContextDesc.IsEmpty())
169     Возвращает FText::Format(LOCTEXT("ToolTipFormat", "Access property '{0}'\nNative: {1}"), TextPath, UnderlyingPath)
171   Иначе
173     Возвращает FText::Format(LOCTEXT("CompiledAccessToolTipFormat", "Access property '{0}'\nNative: {1}\n{2}\n{3}"), TextPath, UnderlyingPath, CompilationContext, CompilationContextDesc)
```

<a id="sym-157259"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0902

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 179 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0902()
```

Лямбда AST · строки 179–199

```
178 Захват лямбды — [K2Node_PropertyAccess]
180 Если (const FProperty* Property = K2Node_PropertyAccess->GetResolvedProperty())
182   Если (Cast<UFunction>(Property->GetOwnerUField()) != nullptr)
184     Объявляет — static FName FunctionIcon(TEXT("GraphEditor.Function_16x"));
185     Возвращает FAppStyle::GetBrush(FunctionIcon)
187   Иначе
189     Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
191     Объявляет — FEdGraphPinType PinType;
192     Вызывает Schema->ConvertPropertyToPinType(K2Node_PropertyAccess->GetResolvedProperty(), PinType)
193     Возвращает FBlueprintEditorUtils::GetIconFromPin(PinType, true)
197 Объявляет — static FName PropertyIcon(TEXT("Kismet.Tabs.Variables"));
198 Возвращает FAppStyle::GetBrush(PropertyIcon)
```

<a id="sym-157260"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0a02

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 202 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0a02()
```

Лямбда AST · строки 202–216

```
201 Захват лямбды — [K2Node_PropertyAccess]
203 Если (K2Node_PropertyAccess->GetResolvedProperty())
205   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
207   Объявляет — FEdGraphPinType PinType;
208   Вызывает Schema->ConvertPropertyToPinType(K2Node_PropertyAccess->GetResolvedProperty(), PinType)
210   Возвращает Schema->GetPinTypeColor(PinType)
212 Иначе
214   Возвращает FLinearColor(0.5f, 0.5f, 0.5f)
```

<a id="sym-157261"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0b02

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 226 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0b02(const FName& InContextId)
```

Лямбда AST · строки 226–230

```
225 Захват лямбды — [K2Node_PropertyAccess]
227 Вызывает K2Node_PropertyAccess->Modify()
228 Вызывает K2Node_PropertyAccess->SetContextId(InContextId)
229 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(K2Node_PropertyAccess->GetBlueprint())
```

<a id="sym-157262"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0c02

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 232 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0c02(const FName& InContextId)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [K2Node_PropertyAccess]
233 Возвращает K2Node_PropertyAccess->HasResolvedPinType()
```

<a id="sym-157263"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0d02

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 236 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0d02()
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [K2Node_PropertyAccess]
237 Возвращает K2Node_PropertyAccess->GetContextId()
```

<a id="sym-157264"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0e02

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 297 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0e02()
```

Лямбда AST · строки 297–301

```
296 Захват лямбды — [K2Node_PropertyAccess, &TextBlockStyle]
298 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
299 Объявляет — FVector2D TextSize = FontMeasureService->Measure(K2Node_PropertyAccess->GetCompiledContext(), TextBlockStyle.Font);
300 Возвращает FSlateRenderTransform(FVector2D(0.0f, TextSize.Y))
```

<a id="sym-157265"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0f02

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 306 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e0f02()
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [K2Node_PropertyAccess]
307 Возвращает K2Node_PropertyAccess->GetCompiledContext().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-157266"></a>

## SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e1002

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 310 · function

```
SPropertyAccessNode::UpdateTitleWidget::__anon5e795f8e1002()
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [K2Node_PropertyAccess]
311 Возвращает K2Node_PropertyAccess->GetCompiledContext()
```

<a id="sym-157267"></a>

## SPropertyAccessNode::CreatePinWidget

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.cpp, строка 326 · function

```
TSharedPtr<SGraphPin> SPropertyAccessNode::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 326–332

```
328 Объявляет — TSharedPtr<SGraphPin> DefaultWidget = SGraphNodeK2Var::CreatePinWidget(Pin);
329 Вызывает DefaultWidget->SetShowLabel(false)
331 Возвращает DefaultWidget
```

<a id="sym-157268"></a>

## SPropertyAccessNode::SLATE_BEGIN_ARGS

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.h, строка 12 · function

```
SPropertyAccessNode::SLATE_BEGIN_ARGS(SPropertyAccessNode)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-157269"></a>

## SPropertyAccessNode::Construct

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.h, строка 16 · prototype

```
void SPropertyAccessNode::Construct(const FArguments & InArgs,UK2Node_PropertyAccess * InNode)
```

[Разбор связанной реализации](symbols-0158.md#sym-157248)

<a id="sym-157270"></a>

## SPropertyAccessNode::CreatePinWidget

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.h, строка 19 · prototype

```
TSharedPtr<SGraphPin> SPropertyAccessNode::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157267)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-157271"></a>

## SPropertyAccessNode::UpdateTitleWidget

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.h, строка 20 · prototype

```
TSharedRef<SWidget> SPropertyAccessNode::UpdateTitleWidget(FText InTitleText,TSharedPtr<SWidget> InTitleWidget,EHorizontalAlignment & InOutTitleHAlign,FMargin & InOutTitleMargin) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157250)

<a id="sym-157272"></a>

## SPropertyAccessNode::CanBindProperty

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/Private/SPropertyAccessNode.h, строка 24 · prototype

```
bool SPropertyAccessNode::CanBindProperty(FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157249)

Комментарий исходника

```
Helper for property/function binding
```

<a id="sym-157273"></a>

## FRenderDocPluginCommands::RegisterCommands

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginCommands.cpp, строка 9 · function

```
void FRenderDocPluginCommands::RegisterCommands()
```

AST · строки 9–12

```
11 Вызывает UI_COMMAND(CaptureFrame, "Capture Frame", "Captures the next frame and launches the renderdoc UI (Alt+F12)", EUserInterfaceActionType::Button, FInputChord(EKeys::F12, EModifierKey::Alt))
```

<a id="sym-157274"></a>

## FRenderDocPluginCommands::FRenderDocPluginCommands

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginCommands.h, строка 13 · function

```
FRenderDocPluginCommands::FRenderDocPluginCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FRenderDocPluginCommands>(TEXT("RenderDocPlugin"), NSLOCTEXT("Contexts", "RenderDocPlugin", "RenderDoc Plugin"), NAME_None, FRenderDocPluginStyle::Get()->GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-157275"></a>

## FRenderDocPluginCommands::RegisterCommands

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginCommands.h, строка 18 · prototype

```
void FRenderDocPluginCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0158.md#sym-157273)

<a id="sym-157276"></a>

## LoadAndCheckRenderDocLibrary

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.cpp, строка 51 · function

```
void * LoadAndCheckRenderDocLibrary(FRenderDocPluginLoader::RENDERDOC_API_CONTEXT * & RenderDocAPI,const FString & RenderDocPath)
```

AST · строки 51–110

```
53 Вызывает check(nullptr == RenderDocAPI)
55 Если (RenderDocPath.IsEmpty())
57   Возвращает (nullptr)
60 Объявляет — FString PathToRenderDocDLL = FPaths::Combine(*RenderDocPath, *RenderDocDllName);
61 Если (!FPaths::FileExists(PathToRenderDocDLL))
63   Если (FApp::IsUnattended())
65     Вызывает UE_LOGF(RenderDocPlugin, Display, "unable to locate RenderDoc library at: %ls", *PathToRenderDocDLL)
67   Иначе
69     Вызывает UE_LOGF(RenderDocPlugin, Warning, "unable to locate RenderDoc library at: %ls", *PathToRenderDocDLL)
71   Возвращает (nullptr)
74 Вызывает UE_LOGF(RenderDocPlugin, Log, "a RenderDoc library has been located at: %ls", *PathToRenderDocDLL)
76 Объявляет — void* RenderDocDLL = FPlatformProcess::GetDllHandle(*PathToRenderDocDLL);
77 Если (RenderDocDLL == nullptr)
79   Вызывает UE_LOGF(RenderDocPlugin, Warning, "unable to dynamically load RenderDoc library")
80   Возвращает (nullptr)
83 Объявляет — pRENDERDOC_GetAPI RENDERDOC_GetAPI = (pRENDERDOC_GetAPI)FPlatformProcess::GetDllExport(RenderDocDLL, TEXT("RENDERDOC_GetAPI"));
84 Если (RENDERDOC_GetAPI == nullptr)
86   Вызывает UE_LOGF(RenderDocPlugin, Warning, "unable to obtain 'RENDERDOC_GetAPI' function from '%ls'. You are likely using an incompatible version of RenderDoc.", *RenderDocDllName)
87   Вызывает FPlatformProcess::FreeDllHandle(RenderDocDLL)
88   Возвращает (nullptr)
92 Если (0 == RENDERDOC_GetAPI(eRENDERDOC_API_Version_1_0_0, (void**)&RenderDocAPI))
94   Вызывает UE_LOGF(RenderDocPlugin, Warning, "unable to initialize RenderDoc library due to API incompatibility (plugin requires eRENDERDOC_API_Version_1_0_0).")
95   Вызывает FPlatformProcess::FreeDllHandle(RenderDocDLL)
96   Возвращает (nullptr)
100 Если (!CVarRenderDocEnableCrashHandler.GetValueOnAnyThread())
102   Вызывает RenderDocAPI->UnloadCrashHandler()
105 Объявляет — int MajorVersion(0), MinorVersion(0), PatchVersion(0);
106 Вызывает RenderDocAPI->GetAPIVersion(&MajorVersion, &MinorVersion, &PatchVersion)
107 Вызывает UE_LOGF(RenderDocPlugin, Log, "RenderDoc library has been loaded (RenderDoc API v%i.%i.%i).", MajorVersion, MinorVersion, PatchVersion)
109 Возвращает (RenderDocDLL)
```

<a id="sym-157277"></a>

## GetRenderDocLibPath

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.cpp, строка 114 · function

```
FString GetRenderDocLibPath(const FString & RenderDocBinaryPath)
```

AST · строки 114–158

```
116 Если (!RenderDocBinaryPath.IsEmpty())
119   Объявляет — FString QRenderDocBin = FPaths::Combine(RenderDocBinaryPath, TEXT("qrenderdoc"));
121   Если (FPaths::FileExists(QRenderDocBin))
124     Объявляет — FString LibRenderDocSO = FPaths::Combine(RenderDocBinaryPath, TEXT("../lib"), RenderDocDllName);
127     Если (!FPaths::FileExists(LibRenderDocSO))
129       Объявляет — TArray<ANSICHAR> ProcessPath;
131       Вызывает ProcessPath.AddZeroed(FPlatformMisc::GetMaxPathLength() + 1)
133       Объявляет — int32 Ret = readlink(TCHAR_TO_UTF8(*QRenderDocBin), ProcessPath.GetData(), ProcessPath.Num() - 1);
134       Если (Ret != -1)
136         Записывает в LibRenderDocSO значение FPaths::Combine(FPaths::GetPath(UTF8_TO_TCHAR(ProcessPath.GetData())), TEXT("../lib"), RenderDocDllName)
140     Если (FPaths::FileExists(LibRenderDocSO))
142       Вызывает FPaths::NormalizeFilename(QRenderDocBin)
143       Вызывает FPaths::CollapseRelativeDirectories(QRenderDocBin)
145       Вызывает FPaths::NormalizeFilename(LibRenderDocSO)
146       Вызывает FPaths::CollapseRelativeDirectories(LibRenderDocSO)
149       Вызывает CVarRenderDocBinaryPath.AsVariable()->Set(*FPaths::GetPath(QRenderDocBin), ECVF_SetByProjectSetting)
152       Возвращает LibRenderDocSO
157 Возвращает TEXT("")
```

<a id="sym-157278"></a>

## FindRenderDocLibPath

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.cpp, строка 165 · function

```
FString FindRenderDocLibPath()
```

AST · строки 165–187

```
168 Объявляет — FString RenderDocLibPath = GetRenderDocLibPath(CVarRenderDocBinaryPath.GetValueOnAnyThread());
170 Если (RenderDocLibPath.IsEmpty())
172   Объявляет — TArray<FString> PathArray;
173   Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("PATH")).ParseIntoArray(PathArray, FPlatformMisc::GetPathVarDelimiter())
176   Перебор — for (const FString& Path : PathArray)
178     Записывает в RenderDocLibPath значение GetRenderDocLibPath(Path)
179     Если (!RenderDocLibPath.IsEmpty())
181       Выходит из ближайшего цикла или switch — break;
186 Возвращает RenderDocLibPath
```

<a id="sym-157279"></a>

## FRenderDocPluginLoader::Initialize

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.cpp, строка 191 · function

```
void FRenderDocPluginLoader::Initialize()
```

AST · строки 191–302

```
193 Записывает в RenderDocDLL значение nullptr
194 Записывает в RenderDocAPI значение nullptr
197 Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/RenderDocPlugin.RenderDocPluginSettings"), *GEngineIni, ECVF_SetByProjectSetting)
199 Объявляет — const bool bCapture = FParse::Param(FCommandLine::Get(), TEXT("AttachRenderDoc")) || (CVarRenderDocAutoAttach.GetValueOnAnyThread() != 0);
200 Если (!bCapture)
202   Вызывает UE_LOGF(RenderDocPlugin, Display, "RenderDoc plugin will not be loaded. Use '-AttachRenderDoc' on the cmd line or enable 'renderdoc.AutoAttach' in the plugin settings.")
203   Завершает вызов без значения
206 Если (GUsingNullRHI)
211   Вызывает UE_LOGF(RenderDocPlugin, Display, "RenderDoc plugin will not be loaded because a null RHI (Cook Server, perhaps) is being used.")
212   Завершает вызов без значения
216 Вызывает UE_LOGF(RenderDocPlugin, Log, "locating RenderDoc library (%ls)...", *RenderDocDllName)
219 Записывает в RenderDocDLL значение LoadAndCheckRenderDocLibrary(RenderDocAPI, CVarRenderDocBinaryPath.GetValueOnAnyThread())
221 Ветка препроцессора — #if PLATFORM_WINDOWS
223   Если (RenderDocDLL == nullptr)
225     Объявляет — FString RenderDocPath;
226     Вызывает FWindowsPlatformMisc::QueryRegKey(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Classes\\RenderDoc.RDCCapture.1\\DefaultIcon\\"), TEXT(""), RenderDocPath)
227     Записывает в RenderDocPath значение FPaths::GetPath(RenderDocPath)
228     Записывает в RenderDocDLL значение LoadAndCheckRenderDocLibrary(RenderDocAPI, RenderDocPath)
229     Если (RenderDocDLL)
231       Вызывает CVarRenderDocBinaryPath.AsVariable()->Set(*RenderDocPath, ECVF_SetByProjectSetting)
234   Ветка препроцессора — #elif PLATFORM_LINUX
236     Если (RenderDocDLL == nullptr)
238       Объявляет — FString RenderDocLibPath = FindRenderDocLibPath();
240       Если (!RenderDocLibPath.IsEmpty())
242         Записывает в RenderDocDLL значение LoadAndCheckRenderDocLibrary(RenderDocAPI, FPaths::GetPath(RenderDocLibPath))
249 Ветка препроцессора — #if !PLATFORM_LINUX
251   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
252   Если (RenderDocDLL == nullptr && DesktopPlatform && !FApp::IsUnattended())
256     Вызывает UE_LOGF(RenderDocPlugin, Log, "RenderDoc library not found; provide a custom installation location...")
258     Ветка препроцессора — #if PLATFORM_WINDOWS
261       Объявляет — FString Filter = TEXT("RenderDoc executable|renderdocui.exe;qrenderdoc.exe");
262       Ветка препроцессора — #elif PLATFORM_LINUX
263         Объявляет — FString Filter = TEXT("RenderDoc executable|qrenderdoc");
266     Объявляет — FString RenderDocPath;
267     Объявляет — TArray<FString> OutFiles;
268     Если (DesktopPlatform->OpenFileDialog(nullptr, TEXT("Locate main RenderDoc executable..."), TEXT(""), TEXT(""), Filter, EFileDialogFlags::None, OutFiles))
270       Записывает в RenderDocPath значение OutFiles[0]
273     Записывает в RenderDocPath значение FPaths::GetPath(RenderDocPath)
274     Записывает в RenderDocDLL значение LoadAndCheckRenderDocLibrary(RenderDocAPI, RenderDocPath)
275     Если (RenderDocDLL)
277       Вызывает CVarRenderDocBinaryPath.AsVariable()->Set(*RenderDocPath, ECVF_SetByProjectSetting)
283 Если (RenderDocDLL == nullptr)
285   Если (FApp::IsUnattended())
287     Вызывает UE_LOGF(RenderDocPlugin, Display, "Unable to initialize the plugin because no RenderDoc libray has been located.")
289   Иначе
291     Вызывает UE_LOGF(RenderDocPlugin, Warning, "Unable to initialize the plugin because no RenderDoc libray has been located.")
294   Ветка препроцессора — #if PLATFORM_LINUX
295     Вызывает UE_LOGF(RenderDocPlugin, Log, "Please add qrenderdoc directory to your PATH or set 'renderdoc.BinaryPath' cvar to a valid directory.")
298   Завершает вызов без значения
301 Вызывает UE_LOGF(RenderDocPlugin, Log, "plugin has been loaded successfully.")
```

<a id="sym-157280"></a>

## FRenderDocPluginLoader::Release

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.cpp, строка 304 · function

```
void FRenderDocPluginLoader::Release()
```

AST · строки 304–318

```
306 Если (GUsingNullRHI)
308   Завершает вызов без значения
311 Если (RenderDocDLL)
313   Вызывает FPlatformProcess::FreeDllHandle(RenderDocDLL)
314   Записывает в RenderDocDLL значение nullptr
317 Вызывает UE_LOGF(RenderDocPlugin, Log, "plugin has been unloaded.")
```

<a id="sym-157281"></a>

## FRenderDocPluginLoader::GetRenderDocLibrary

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.cpp, строка 320 · function

```
void * FRenderDocPluginLoader::GetRenderDocLibrary()
```

AST · строки 320–333

```
322 Объявляет — void* RenderDocDLL = nullptr;
324 Ветка препроцессора — #if PLATFORM_LINUX
325   Объявляет — FString PathToRenderDocDLL = GetRenderDocLibPath(CVarRenderDocBinaryPath.GetValueOnAnyThread());
326   Ветка препроцессора — #else
327     Объявляет — FString PathToRenderDocDLL = FPaths::Combine(*CVarRenderDocBinaryPath.GetValueOnAnyThread(), *RenderDocDllName);
330 Записывает в RenderDocDLL значение FPlatformProcess::GetDllHandle(*PathToRenderDocDLL)
332 Возвращает RenderDocDLL
```

<a id="sym-157282"></a>

## FRenderDocPluginLoader::Initialize

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.h, строка 10 · prototype

```
void FRenderDocPluginLoader::Initialize()
```

[Разбор связанной реализации](symbols-0158.md#sym-157279)

<a id="sym-157283"></a>

## FRenderDocPluginLoader::Release

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.h, строка 11 · prototype

```
void FRenderDocPluginLoader::Release()
```

[Разбор связанной реализации](symbols-0158.md#sym-157280)

<a id="sym-157284"></a>

## FRenderDocPluginLoader::GetRenderDocLibrary

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginLoader.h, строка 16 · prototype

```
void * FRenderDocPluginLoader::GetRenderDocLibrary()
```

[Разбор связанной реализации](symbols-0158.md#sym-157281)

<a id="sym-157285"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(RenderDocPlugin)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-157286"></a>

## GetActiveWindow

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 81 · function

```
HWND GetActiveWindow()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–84

```
83 Возвращает nullptr
```

<a id="sym-157287"></a>

## FRenderDocAsyncGraphTask::FRenderDocAsyncGraphTask

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 93 · function

```
FRenderDocAsyncGraphTask::FRenderDocAsyncGraphTask(ENamedThreads::Type Thread,TFunction<void ()> && Task)
```

AST · строки 93–93

```
93 Инициализирует — : TargetThread(Thread), TheTask(MoveTemp(Task))
93 Пустое тело функции.
```

<a id="sym-157288"></a>

## FRenderDocAsyncGraphTask::DoTask

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 94 · function

```
void FRenderDocAsyncGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление TheTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает TheTask()
```

<a id="sym-157289"></a>

## FRenderDocAsyncGraphTask::GetDesiredThread

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 95 · function

```
ENamedThreads::Type FRenderDocAsyncGraphTask::GetDesiredThread()
```

AST · строки 95–95

```
95 Возвращает (TargetThread)
```

<a id="sym-157290"></a>

## FRenderDocFrameCapturer::GetRenderdocDevicePointer

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 101 · function

```
RENDERDOC_DevicePointer FRenderDocFrameCapturer::GetRenderdocDevicePointer()
```

AST · строки 101–124

```
103 Ветка препроцессора — #ifndef RENDERDOC_DEVICEPOINTER_FROM_VKINSTANCE
104   Операция — #define RENDERDOC_DEVICEPOINTER_FROM_VKINSTANCE(inst) (*((void **)(inst)))
107 Объявляет — RENDERDOC_DevicePointer Device {};
109 Выбор ветви — switch (RHIGetInterfaceType())
111   Ветка препроцессора — #if PLATFORM_WINDOWS
112     Ветка ERHIInterfaceType::D3D12
112       Записывает в Device значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()
112       Выходит из ближайшего цикла или switch — break;
113     Ветка ERHIInterfaceType::D3D11
113       Записывает в Device значение GetID3D11DynamicRHI()->RHIGetDevice()
113       Выходит из ближайшего цикла или switch — break;
116   Ветка ERHIInterfaceType::Vulkan
117     Записывает в Device значение GetIVulkanDynamicRHI()->RHIGetVkInstance()
118     Записывает в Device значение RENDERDOC_DEVICEPOINTER_FROM_VKINSTANCE(Device)
119     Выходит из ближайшего цикла или switch — break;
122 Возвращает Device
```

<a id="sym-157291"></a>

## FRenderDocFrameCapturer::BeginFrameCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 126 · function

```
void FRenderDocFrameCapturer::BeginFrameCapture(HWND WindowHandle,FRenderDocPluginLoader::RENDERDOC_API_CONTEXT * RenderDocAPI)
```

AST · строки 126–131

```
128 Записывает в UE_GEmitDrawEvents_BeforeCapture значение GetEmitDrawEvents()
129 Вызывает SetEmitDrawEvents(true)
130 Вызывает RenderDocAPI->StartFrameCapture(GetRenderdocDevicePointer(), WindowHandle)
```

<a id="sym-157292"></a>

## FRenderDocFrameCapturer::EndFrameCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 133 · function

```
uint32 FRenderDocFrameCapturer::EndFrameCapture(FRHICommandListImmediate & RHICmdList,HWND WindowHandle,FRenderDocPluginLoader::RENDERDOC_API_CONTEXT * RenderDocAPI)
```

AST · строки 133–140

```
135 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
137 Объявляет — uint32 Result = RenderDocAPI->EndFrameCapture(GetRenderdocDevicePointer(), WindowHandle);
138 Вызывает SetEmitDrawEvents(UE_GEmitDrawEvents_BeforeCapture)
139 Возвращает Result
```

<a id="sym-157293"></a>

## FRenderDocFrameCapturer::MakeRenderDocCaptureFilePath

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 142 · function

```
FString FRenderDocFrameCapturer::MakeRenderDocCaptureFilePath(FString const & InFileName)
```

AST · строки 142–154

```
144 Если (InFileName.IsEmpty())
146   Возвращает InFileName
149 Объявляет — const bool bAbsoluteFileName = !FPaths::IsRelative(InFileName);
150 Объявляет — FString FileName = bAbsoluteFileName ? InFileName : FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / FString("RenderDocCaptures") / InFileName);
151 Записывает в FileName значение FPaths::SetExtension(FileName, "rdc")
152 Вызывает FPaths::MakePlatformFilename(FileName)
153 Возвращает FileName
```

<a id="sym-157294"></a>

## FRenderDocFrameCapturer::SaveAndLaunch

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 156 · function

```
void FRenderDocFrameCapturer::SaveAndLaunch(FRenderDocPluginModule * Plugin,uint32 Flags,const FString & InDestPath)
```

AST · строки 156–210

```
158 Объявляет — FString DestPath = MakeRenderDocCaptureFilePath(InDestPath);
160 Объявляет — bool bLaunchDestPath = false;
161 Если (!DestPath.IsEmpty())
163   Объявляет — IPlatformFile& PlatformFileSystem = IPlatformFile::GetPlatformPhysical();
165   Объявляет — FString NewestCapturePath = Plugin->GetNewestCapture();
166   Вызывает UE_LOGF(RenderDocPlugin, Log, "Copying: %ls to %ls", *NewestCapturePath, *DestPath)
168   Если (PlatformFileSystem.FileExists(*DestPath))
170     Вызывает PlatformFileSystem.DeleteFile(*DestPath)
173   Если (PlatformFileSystem.CreateDirectoryTree(*FPaths::GetPath(DestPath)))
175     Если (PlatformFileSystem.MoveFile(*DestPath, *NewestCapturePath))
177       Записывает в bLaunchDestPath значение true
179     Иначе
181       Объявляет — uint32 WriteErrorCode = FPlatformMisc::GetLastError();
182       Объявляет — TCHAR WriteErrorBuffer[2048];
183       Вызывает FPlatformMisc::GetSystemErrorMessage(WriteErrorBuffer, 2048, WriteErrorCode)
184       Вызывает UE_LOGF(RenderDocPlugin, Warning, "Failed to move: %ls to %ls. WriteError: %u (%ls)", *NewestCapturePath, *DestPath, WriteErrorCode, WriteErrorBuffer)
187   Иначе
189     Объявляет — uint32 WriteErrorCode = FPlatformMisc::GetLastError();
190     Объявляет — TCHAR WriteErrorBuffer[2048];
191     Вызывает FPlatformMisc::GetSystemErrorMessage(WriteErrorBuffer, 2048, WriteErrorCode)
192     Вызывает UE_LOGF(RenderDocPlugin, Warning, "Failed to create directory tree for: %ls. WriteError: %u (%ls)", *DestPath, WriteErrorCode, WriteErrorBuffer)
196 Если (Flags & IRenderCaptureProvider::ECaptureFlags_Launch)
198   Вызывает TGraphTask<FRenderDocAsyncGraphTask>::CreateTask().ConstructAndDispatchWhenReady(ENamedThreads::GameThread, [Plugin, DestPath, bLaunchDestPath]() { if (bLaunchDestPath) { Plugin->StartRenderDoc(DestPath); } else { Plugin->StartRenderDoc(FString()); } })
```

<a id="sym-157295"></a>

## FRenderDocFrameCapturer::SaveAndLaunch::__anon1b0571990102

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 199 · function

```
FRenderDocFrameCapturer::SaveAndLaunch::__anon1b0571990102()
```

Лямбда AST · строки 199–208

```
198 Захват лямбды — [Plugin, DestPath, bLaunchDestPath]
200 Если (bLaunchDestPath)
202   Вызывает Plugin->StartRenderDoc(DestPath)
204 Иначе
206   Вызывает Plugin->StartRenderDoc(FString())
```

<a id="sym-157296"></a>

## FRenderDocDummyInputDevice::FRenderDocDummyInputDevice

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 220 · function

```
FRenderDocDummyInputDevice::FRenderDocDummyInputDevice(FRenderDocPluginModule * InPlugin)
```

AST · строки 220–220

```
220 Инициализирует — : ThePlugin(InPlugin)
220 Пустое тело функции.
```

<a id="sym-157297"></a>

## FRenderDocDummyInputDevice::~FRenderDocDummyInputDevice

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 221 · function

```
FRenderDocDummyInputDevice::~FRenderDocDummyInputDevice()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-157298"></a>

## FRenderDocDummyInputDevice::Tick

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 224 · function

```
void FRenderDocDummyInputDevice::Tick(float DeltaTime)
```

AST · строки 224–228

```
226 Вызывает check(ThePlugin)
227 Вызывает ThePlugin->Tick(DeltaTime)
```

<a id="sym-157299"></a>

## FRenderDocDummyInputDevice::SendControllerEvents

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 231 · function

```
void FRenderDocDummyInputDevice::SendControllerEvents()
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-157300"></a>

## FRenderDocDummyInputDevice::SetMessageHandler

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 232 · function

```
void FRenderDocDummyInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-157301"></a>

## FRenderDocDummyInputDevice::Exec

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 233 · function

```
bool FRenderDocDummyInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 233–233

```
233 Возвращает (false)
```

<a id="sym-157302"></a>

## FRenderDocDummyInputDevice::SetChannelValue

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 234 · function

```
void FRenderDocDummyInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-157303"></a>

## FRenderDocDummyInputDevice::SetChannelValues

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 235 · function

```
void FRenderDocDummyInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-157304"></a>

## FRenderDocPluginModule::CreateInputDevice

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 245 · function

```
TSharedPtr<class IInputDevice> FRenderDocPluginModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 245–250

```
247 Вызывает UE_LOGF(RenderDocPlugin, Log, "Creating dummy input device (for intercepting engine ticks)")
248 Объявляет — FRenderDocDummyInputDevice* InputDev = new FRenderDocDummyInputDevice(this);
249 Возвращает MakeShareable((IInputDevice*)InputDev)
```

<a id="sym-157305"></a>

## FRenderDocPluginModule::StartupModule

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 252 · function

```
void FRenderDocPluginModule::StartupModule()
```

AST · строки 252–334

```
254 Ветка препроцессора — #if !UE_BUILD_SHIPPING // Disable in shipping builds
255   Вызывает Loader.Initialize()
256   Записывает в RenderDocAPI значение nullptr
258   Если (Loader.RenderDocAPI == nullptr)
260     Завершает вызов без значения
263   Вызывает InjectDebugExecKeybind()
269   Если (GUsingNullRHI)
271     Вызывает UE_LOGF(RenderDocPlugin, Display, "RenderDoc Plugin will not be loaded because a Null RHI (Cook Server, perhaps) is being used.")
272     Завершает вызов без значения
278   Записывает в RenderDocAPI значение Loader.RenderDocAPI
279   Вызывает check(RenderDocAPI)
281   Вызывает IModularFeatures::Get().RegisterModularFeature(IRenderCaptureProvider::GetModularFeatureName(), (IRenderCaptureProvider*)this)
283   Вызывает IModularFeatures::Get().RegisterModularFeature(IInputDeviceModule::GetModularFeatureName(), (IInputDeviceModule*)this)
284   Записывает в DelayedCaptureTick значение 0
285   Записывает в DelayedCaptureSeconds значение 0.0
286   Записывает в CaptureFrameCount значение 0
287   Записывает в CaptureEndTick значение 0
288   Записывает в bCaptureDelayInSeconds значение false
289   Записывает в bPendingCapture значение false
290   Записывает в bCaptureInProgress значение false
291   Записывает в bShouldCaptureAllActivity значение false
292   Записывает в CaptureFlags значение 0
295   Объявляет — FString RenderDocCapturePath = FPaths::ProjectSavedDir() / TEXT("RenderDocCaptures");
296   Если (!IFileManager::Get().DirectoryExists(*RenderDocCapturePath))
298     Вызывает IFileManager::Get().MakeDirectory(*RenderDocCapturePath, true)
301   Объявляет — FString CapturePath = FPaths::Combine(*RenderDocCapturePath, *FDateTime::Now().ToString());
302   Записывает в CapturePath значение FPaths::ConvertRelativePathToFull(CapturePath)
303   Вызывает FPaths::NormalizeDirectoryName(CapturePath)
305   Вызывает RenderDocAPI->SetLogFilePathTemplate(TCHAR_TO_ANSI(*CapturePath))
307   Вызывает RenderDocAPI->SetFocusToggleKeys(nullptr, 0)
308   Вызывает RenderDocAPI->SetCaptureKeys(nullptr, 0)
310   Вызывает RenderDocAPI->SetCaptureOptionU32(eRENDERDOC_Option_CaptureCallstacks, CVarRenderDocCaptureCallstacks.GetValueOnAnyThread() ? 1 : 0)
311   Вызывает RenderDocAPI->SetCaptureOptionU32(eRENDERDOC_Option_RefAllResources, CVarRenderDocReferenceAllResources.GetValueOnAnyThread() ? 1 : 0)
312   Вызывает RenderDocAPI->SetCaptureOptionU32(eRENDERDOC_Option_SaveAllInitials, CVarRenderDocSaveAllInitials.GetValueOnAnyThread() ? 1 : 0)
314   Вызывает RenderDocAPI->MaskOverlayBits(eRENDERDOC_Overlay_None, eRENDERDOC_Overlay_None)
316   Объявляет — static FAutoConsoleCommand CCmdRenderDocCaptureFrame = FAutoConsoleCommand( TEXT("renderdoc.CaptureFrame"), TEXT("Captures the rendering commands of the next frame and launches RenderDoc"), FConsoleCommandDelegate::CreateRaw(this, &FRenderDocPluginModule::CaptureFrame) );
322   Ветка препроцессора — #if WITH_EDITOR
323     Объявляет — static FAutoConsoleCommand CCmdRenderDocCapturePIE = FAutoConsoleCommand( TEXT("renderdoc.CapturePIE"), TEXT("Starts a PIE session and captures the specified number of frames from the start."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FRenderDocPluginModule::CapturePIE) );
330   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FRenderDocPluginModule::OnPostEngineInit)
332   Вызывает UE_LOGF(RenderDocPlugin, Log, "RenderDoc plugin is ready!")
```

<a id="sym-157306"></a>

## FRenderDocPluginModule::OnPostEngineInit

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 336 · function

```
void FRenderDocPluginModule::OnPostEngineInit()
```

AST · строки 336–350

```
338 Ветка препроцессора — #if WITH_EDITOR
339   Если (FSlateApplication::IsInitialized() && !IsRunningCommandlet())
341     Записывает в EditorExtension значение MakeShared<FRenderDocPluginEditorExtension>(this)
344     Если (IMainFrameModule* MainFrameModule = FModuleManager::GetModulePtr<IMainFrameModule>("MainFrame"))
346       Вызывает MainFrameModule->OnMainFrameCreationFinished().AddRaw(this, &FRenderDocPluginModule::OnMainFrameCreationFinished)
```

<a id="sym-157307"></a>

## FRenderDocPluginModule::OnMainFrameCreationFinished

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 353 · function

```
void FRenderDocPluginModule::OnMainFrameCreationFinished(TSharedPtr<SWindow> ParentWindow,bool bIsRunningStartupDialog)
```

AST · строки 353–359

```
355 Если (ParentWindow.IsValid())
357   Записывает в MainWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
```

<a id="sym-157308"></a>

## FRenderDocPluginModule::BeginFrameCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 362 · function

```
void FRenderDocPluginModule::BeginFrameCapture()
```

AST · строки 362–382

```
364 Вызывает UE_LOGF(RenderDocPlugin, Log, "Capture frame and launch renderdoc!")
365 Вызывает ShowNotification(LOCTEXT("RenderDocBeginCaptureNotification", "RenderDoc capture started"), true)
367 Объявляет — pRENDERDOC_SetCaptureOptionU32 SetOptions = Loader.RenderDocAPI->SetCaptureOptionU32;
368 Объявляет — int ok = SetOptions(eRENDERDOC_Option_CaptureCallstacks, CVarRenderDocCaptureCallstacks.GetValueOnAnyThread() ? 1 : 0);
368 Вызывает check(ok)
369 Записывает в ok значение SetOptions(eRENDERDOC_Option_RefAllResources, CVarRenderDocReferenceAllResources.GetValueOnAnyThread() ? 1 : 0)
369 Вызывает check(ok)
370 Записывает в ok значение SetOptions(eRENDERDOC_Option_SaveAllInitials, CVarRenderDocSaveAllInitials.GetValueOnAnyThread() ? 1 : 0)
370 Вызывает check(ok)
372 Объявляет — HWND WindowHandle = GetActiveWindow();
374 Операция — typedef FRenderDocPluginLoader::RENDERDOC_API_CONTEXT RENDERDOC_API_CONTEXT;
375 Объявляет — FRenderDocPluginModule* Plugin = this;
376 Объявляет — FRenderDocPluginLoader::RENDERDOC_API_CONTEXT* RenderDocAPILocal = RenderDocAPI;
377 Вызывает ENQUEUE_RENDER_COMMAND(StartRenderDocCapture)( [Plugin, WindowHandle, RenderDocAPILocal](FRHICommandListImmediate& RHICmdList) { FRenderDocFrameCapturer::BeginFrameCapture(WindowHandle, RenderDocAPILocal); })
```

<a id="sym-157309"></a>

## FRenderDocPluginModule::BeginFrameCapture::__anon1b0571990202

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 379 · function

```
FRenderDocPluginModule::BeginFrameCapture::__anon1b0571990202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [Plugin, WindowHandle, RenderDocAPILocal]
380 Вызывает FRenderDocFrameCapturer::BeginFrameCapture(WindowHandle, RenderDocAPILocal)
```

<a id="sym-157310"></a>

## FRenderDocPluginModule::ShouldCaptureAllActivity

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 384 · function

```
bool FRenderDocPluginModule::ShouldCaptureAllActivity() const
```

AST · строки 384–388

```
387 Возвращает CVarRenderDocCaptureAllActivity.GetValueOnAnyThread() || (CVarRenderDocCaptureFrameCount.GetValueOnAnyThread() > 1)
```

<a id="sym-157311"></a>

## FRenderDocPluginModule::ShowNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 390 · function

```
void FRenderDocPluginModule::ShowNotification(const FText & Message,bool bForceNewNotification)
```

AST · строки 390–397

```
392 Ветка препроцессора — #if WITH_EDITOR
393   Вызывает FRenderDocPluginNotification::Get().ShowNotification(Message, bForceNewNotification)
394   Ветка препроцессора — #else // WITH_EDITOR
395     Вызывает GEngine->AddOnScreenDebugMessage((uint64)-1, 2.0f, FColor::Emerald, Message.ToString())
```

<a id="sym-157312"></a>

## FRenderDocPluginModule::InjectDebugExecKeybind

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 399 · function

```
void FRenderDocPluginModule::InjectDebugExecKeybind()
```

AST · строки 399–403

```
402 Вызывает GConfig->AddUniqueToSection(TEXT("/Script/Engine.PlayerInput"), TEXT("DebugExecBindings"), TEXT("(Key=F12,Command=\"RenderDoc.CaptureFrame\", Alt=true)"), GInputIni)
```

<a id="sym-157313"></a>

## FRenderDocPluginModule::EndFrameCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 405 · function

```
void FRenderDocPluginModule::EndFrameCapture(void * HWnd,uint32 Flags,const FString & DestFileName)
```

AST · строки 405–425

```
407 Объявляет — HWND WindowHandle = (HWnd) ? reinterpret_cast<HWND>(HWnd) : GetActiveWindow();
409 Операция — typedef FRenderDocPluginLoader::RENDERDOC_API_CONTEXT RENDERDOC_API_CONTEXT;
410 Объявляет — FRenderDocPluginModule* Plugin = this;
411 Объявляет — FRenderDocPluginLoader::RENDERDOC_API_CONTEXT* RenderDocAPILocal = RenderDocAPI;
412 Вызывает ENQUEUE_RENDER_COMMAND(EndRenderDocCapture)( [WindowHandle, RenderDocAPILocal, Plugin, Flags, DestFileName](FRHICommandListImmediate& RHICmdList) { FRenderDocFrameCapturer::EndFrameCapture(RHICmdList, WindowHandle, RenderDocAPILocal); FRenderDocFrameCapturer::SaveAndLaunch(Plugin, Flags, DestFileName); })
419 Записывает в DelayedCaptureTick значение 0
420 Записывает в DelayedCaptureSeconds значение 0.0
421 Записывает в CaptureFrameCount значение 0
422 Записывает в CaptureEndTick значение 0
423 Записывает в bPendingCapture значение false
424 Записывает в bCaptureInProgress значение false
```

<a id="sym-157314"></a>

## FRenderDocPluginModule::EndFrameCapture::__anon1b0571990302

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 414 · function

```
FRenderDocPluginModule::EndFrameCapture::__anon1b0571990302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 414–417

```
413 Захват лямбды — [WindowHandle, RenderDocAPILocal, Plugin, Flags, DestFileName]
415 Вызывает FRenderDocFrameCapturer::EndFrameCapture(RHICmdList, WindowHandle, RenderDocAPILocal)
416 Вызывает FRenderDocFrameCapturer::SaveAndLaunch(Plugin, Flags, DestFileName)
```

<a id="sym-157315"></a>

## FRenderDocPluginModule::CaptureFrame

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 427 · function

```
void FRenderDocPluginModule::CaptureFrame(FViewport * InViewport,uint32 InFlags,FString const & InDestFileName)
```

AST · строки 427–474

```
429 Вызывает check(IsInGameThread())
431 Объявляет — int32 FrameDelay = CVarRenderDocCaptureDelay.GetValueOnAnyThread();
434 Если (bCaptureInProgress)
436   Завершает вызов без значения
440 Записывает в bShouldCaptureAllActivity значение ShouldCaptureAllActivity()
441 Если ((FrameDelay == 0) && !bShouldCaptureAllActivity)
443   Вызывает DoFrameCaptureCurrentViewport(InViewport, InFlags, InDestFileName)
445 Иначе
447   Если (InViewport || !InDestFileName.IsEmpty() || (InFlags & ECaptureFlags_Launch))
449     Вызывает UE_LOGF(RenderDocPlugin, Warning, "Deferred captures only support default params. Passed in params will be ignored.")
453   Записывает в CaptureFrameCount значение CVarRenderDocCaptureFrameCount.GetValueOnAnyThread()
454   Записывает в bCaptureDelayInSeconds значение CVarRenderDocCaptureDelayInSeconds.GetValueOnAnyThread() > 0
456   Если (bCaptureDelayInSeconds)
458     Записывает в DelayedCaptureSeconds значение FPlatformTime::Seconds() + (double)FrameDelay
460   Иначе
469     Записывает в DelayedCaptureTick значение GFrameCounter + FrameDelay
472   Записывает в bPendingCapture значение true
```

<a id="sym-157316"></a>

## FRenderDocPluginModule::CaptureFrame

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 476 · function

```
void FRenderDocPluginModule::CaptureFrame()
```

AST · строки 476–479

```
478 Вызывает CaptureFrame(nullptr, ECaptureFlags_Launch, FString())
```

<a id="sym-157317"></a>

## FRenderDocPluginModule::CapturePIE

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 482 · function

```
void FRenderDocPluginModule::CapturePIE(const TArray<FString> & Args)
```

AST · строки 482–504

```
484 Если (Args.Num() < 1)
486   Вызывает UE_LOGF(LogTemp, Error, "Usage: renderdoc.CapturePIE NumFrames")
487   Завершает вызов без значения
490 Объявляет — int32 NumFrames = FCString::Atoi(*Args[0]);
491 Если (NumFrames < 1)
493   Вызывает UE_LOGF(LogTemp, Error, "NumFrames must be greater than 0.")
494   Завершает вызов без значения
497 Объявляет — void* PIEViewportHandle = GetActiveWindow();
498 Вызывает RenderDocAPI->SetActiveWindow(FRenderDocFrameCapturer::GetRenderdocDevicePointer(), PIEViewportHandle)
499 Вызывает RenderDocAPI->TriggerMultiFrameCapture(NumFrames)
503 Записывает в StartPIEDelayFrames значение 1
```

<a id="sym-157318"></a>

## FRenderDocPluginModule::DoFrameCaptureCurrentViewport

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 507 · function

```
void FRenderDocPluginModule::DoFrameCaptureCurrentViewport(FViewport * InViewport,uint32 InFlags,const FString & InDestFileName)
```

AST · строки 507–539

```
509 Вызывает BeginFrameCapture()
512 Объявляет — FViewport* Viewport = InViewport;
514 Вызывает check(GEngine)
515 Если (!Viewport && GEngine->GameViewport)
517   Вызывает check(GEngine->GameViewport->Viewport)
518   Если (GEngine->GameViewport->Viewport->HasFocus())
520     Записывает в Viewport значение GEngine->GameViewport->Viewport
524 Ветка препроцессора — #if WITH_EDITOR
525   Если (!Viewport && GEditor)
531     Записывает в Viewport значение GEditor->GetActiveViewport()
535 Вызывает check(Viewport)
536 Вызывает Viewport->Draw(true)
538 Вызывает EndFrameCapture(Viewport->GetWindow(), InFlags, InDestFileName)
```

<a id="sym-157319"></a>

## FRenderDocPluginModule::Tick

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 541 · function

```
void FRenderDocPluginModule::Tick(float DeltaTime)
```

AST · строки 541–618

```
543 Ветка препроцессора — #if WITH_EDITOR
544   Если (StartPIEDelayFrames > 0)
546     Операция — --StartPIEDelayFrames
548   Иначе
548     Если (StartPIEDelayFrames == 0)
550       Объявляет — UEditorEngine* EditorEngine = CastChecked<UEditorEngine>(GEngine);
551       Объявляет — FRequestPlaySessionParams SessionParams;
552       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
553       Записывает в SessionParams.DestinationSlateViewport значение LevelEditorModule.GetFirstActiveViewport()
554       Вызывает EditorEngine->RequestPlaySession(SessionParams)
555       Записывает в StartPIEDelayFrames значение -1
559 Если (!bPendingCapture && !bCaptureInProgress)
560   Завершает вызов без значения
562 Если (bPendingCapture)
564   Вызывает check(!bCaptureInProgress)
566   Объявляет — bool bStartCapturing = false;
567   Если (bCaptureDelayInSeconds)
569     Записывает в bStartCapturing значение FPlatformTime::Seconds() > DelayedCaptureSeconds
571   Иначе
573     Объявляет — const int64 TickDiff = GFrameCounter - DelayedCaptureTick;
574     Записывает в bStartCapturing значение (TickDiff == 1)
577   Если (bStartCapturing)
580     Если (!bShouldCaptureAllActivity)
582       Вызывает DoFrameCaptureCurrentViewport(nullptr, ECaptureFlags_Launch, FString())
583       Вызывает check(!bCaptureInProgress && !bPendingCapture)
585     Иначе
587       Вызывает BeginFrameCapture()
589       Записывает в CaptureEndTick значение GFrameCounter + CaptureFrameCount + 1
590       Записывает в bCaptureInProgress значение true
591       Записывает в bPendingCapture значение false
594   Иначе
596     Объявляет — float TimeLeft = bCaptureDelayInSeconds ? (float)(DelayedCaptureSeconds - FPlatformTime::Seconds()) : (float)(DelayedCaptureTick - GFrameCounter);
597     Объявляет — const FText& SecondsOrFrames = bCaptureDelayInSeconds ? LOCTEXT("RenderDocSeconds", "seconds") : LOCTEXT("RenderDocFrames", "frames");
599     Вызывает ShowNotification(LOCGEN_FORMAT_ORDERED(LOCTEXT("RenderDocPendingCaptureNotification", "RenderDoc capture starting in {0} {1}"), TimeLeft, SecondsOrFrames), false)
603 Объявляет — const int64 TickDiff = GFrameCounter - DelayedCaptureTick;
604 Если (bCaptureInProgress)
606   Вызывает check(!bPendingCapture)
608   Если (GFrameCounter == CaptureEndTick)
610     Вызывает EndFrameCapture(nullptr, ECaptureFlags_Launch, FString())
612   Иначе
614     Вызывает ShowNotification(LOCGEN_FORMAT_ORDERED(LOCTEXT("RenderDocCaptureInProgressNotification", "RenderDoc capturing frame #{0}"), CaptureFrameCount - (CaptureEndTick - 1 - GFrameCounter)), false)
```

<a id="sym-157320"></a>

## FRenderDocPluginModule::StartRenderDoc

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 620 · function

```
void FRenderDocPluginModule::StartRenderDoc(FString LaunchPath)
```

AST · строки 620–646

```
622 Вызывает ShowNotification(LOCTEXT("RenderDocLaunchRenderDocNotification", "Launching RenderDoc GUI"), true)
624 Если (LaunchPath.IsEmpty())
626   Записывает в LaunchPath значение GetNewestCapture()
629 Объявляет — FString ArgumentString = FString::Printf(TEXT("\"%s\""), *LaunchPath);
631 Если (!LaunchPath.IsEmpty())
633   Если (!RenderDocAPI->IsRemoteAccessConnected())
635     Объявляет — uint32 PID = RenderDocAPI->LaunchReplayUI(true, TCHAR_TO_ANSI(*ArgumentString));
637     Если (0 == PID)
639       Вызывает UE_LOGF(LogTemp, Error, "Could not launch RenderDoc!!")
640       Вызывает ShowNotification(LOCTEXT("RenderDocLaunchRenderDocNotificationFailure", "Failed to launch RenderDoc GUI"), true)
645 Вызывает ShowNotification(LOCTEXT("RenderDocLaunchRenderDocNotificationCompleted", "RenderDoc GUI Launched!"), true)
```

<a id="sym-157321"></a>

## FRenderDocPluginModule::GetNewestCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 648 · function

```
FString FRenderDocPluginModule::GetNewestCapture()
```

AST · строки 648–664

```
650 Объявляет — char LogFile[512];
651 Объявляет — uint64_t Timestamp;
652 Объявляет — uint32_t LogPathLength = 512;
653 Объявляет — uint32_t Index = 0;
654 Объявляет — FString OutString;
656 Цикл с условием — while (RenderDocAPI->GetCapture(Index, LogFile, &LogPathLength, &Timestamp))
658   Записывает в OutString значение FString::ConstructFromPtrSize(ANSI_TO_TCHAR(LogFile), LogPathLength)
660   Операция — Index++
663 Возвращает FPaths::ConvertRelativePathToFull(OutString)
```

<a id="sym-157322"></a>

## FRenderDocPluginModule::ShutdownModule

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 666 · function

```
void FRenderDocPluginModule::ShutdownModule()
```

AST · строки 666–685

```
668 Если (GUsingNullRHI)
669   Завершает вызов без значения
671 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRenderCaptureProvider::GetModularFeatureName(), (IRenderCaptureProvider*)this)
673 Ветка препроцессора — #if WITH_EDITOR
674   Если (IMainFrameModule* MainFrameModule = FModuleManager::GetModulePtr<IMainFrameModule>("MainFrame"))
676     Вызывает MainFrameModule->OnMainFrameCreationFinished().RemoveAll(this)
679   Вызывает EditorExtension.Reset()
682 Вызывает Loader.Release()
684 Записывает в RenderDocAPI значение nullptr
```

<a id="sym-157323"></a>

## FRenderDocPluginModule::BeginCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 687 · function

```
void FRenderDocPluginModule::BeginCapture(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,FString const & InDestFileName)
```

AST · строки 687–692

```
689 Записывает в CaptureFlags значение InFlags
690 Записывает в CaptureFileName значение InDestFileName
691 Вызывает BeginCapture_RenderThread(InRHICommandList)
```

<a id="sym-157324"></a>

## FRenderDocPluginModule::EndCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 694 · function

```
void FRenderDocPluginModule::EndCapture(FRHICommandListImmediate * InRHICommandList)
```

AST · строки 694–699

```
696 Вызывает EndCapture_RenderThread(InRHICommandList, CaptureFlags, CaptureFileName)
697 Записывает в CaptureFlags значение 0
698 Вызывает CaptureFileName.Reset()
```

<a id="sym-157325"></a>

## FRenderDocPluginModule::BeginCapture_RenderThread

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 701 · function

```
void FRenderDocPluginModule::BeginCapture_RenderThread(FRHICommandListImmediate * InRHICommandList)
```

AST · строки 701–709

```
703 Объявляет — RENDERDOC_DevicePointer Device = FRenderDocFrameCapturer::GetRenderdocDevicePointer();
704 Вызывает InRHICommandList->SubmitAndBlockUntilGPUIdle()
705 Вызывает InRHICommandList->EnqueueLambda([this, Device](FRHICommandListImmediate& RHICommandList) { RenderDocAPI->StartFrameCapture(Device, MainWindowHandle); })
```

<a id="sym-157326"></a>

## FRenderDocPluginModule::BeginCapture_RenderThread::__anon1b0571990402

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 706 · function

```
FRenderDocPluginModule::BeginCapture_RenderThread::__anon1b0571990402(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [this, Device]
707 Вызывает RenderDocAPI->StartFrameCapture(Device, MainWindowHandle)
```

<a id="sym-157327"></a>

## FRenderDocPluginModule::EndCapture_RenderThread

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 711 · function

```
void FRenderDocPluginModule::EndCapture_RenderThread(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,FString const & InDestFileName)
```

AST · строки 711–723

```
713 Объявляет — RENDERDOC_DevicePointer Device = FRenderDocFrameCapturer::GetRenderdocDevicePointer();
714 Вызывает InRHICommandList->SubmitAndBlockUntilGPUIdle()
715 Вызывает InRHICommandList->EnqueueLambda([this, Device, InFlags, DestFileName = InDestFileName](FRHICommandListImmediate& RHICommandList) { uint32 Result = RenderDocAPI->EndFrameCapture(Device, MainWindowHandle); if (Result == 1) { FRenderDocFrameCapturer::SaveAndLaunch(this, InFlags, DestFileName); } })
```

<a id="sym-157328"></a>

## FRenderDocPluginModule::EndCapture_RenderThread::__anon1b0571990502

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.cpp, строка 716 · function

```
FRenderDocPluginModule::EndCapture_RenderThread::__anon1b0571990502(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 716–722

```
715 Захват лямбды — [this, Device, InFlags, DestFileName = InDestFileName]
717 Объявляет — uint32 Result = RenderDocAPI->EndFrameCapture(Device, MainWindowHandle);
718 Если (Result == 1)
720   Вызывает FRenderDocFrameCapturer::SaveAndLaunch(this, InFlags, DestFileName)
```

<a id="sym-157329"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(RenderDocPlugin,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-157330"></a>

## FRenderDocPluginModule::CanSupportSubmissionThread

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 20 · function

```
bool FRenderDocPluginModule::CanSupportSubmissionThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-157331"></a>

## FRenderDocPluginModule::CaptureFrame

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 21 · prototype

```
void FRenderDocPluginModule::CaptureFrame(FViewport * InViewport,uint32 InFlags,FString const & InDestFileName)
```

[Разбор связанной реализации](symbols-0158.md#sym-157315)

<a id="sym-157332"></a>

## FRenderDocPluginModule::BeginCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 22 · prototype

```
void FRenderDocPluginModule::BeginCapture(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,FString const & InDestFileName)
```

[Разбор связанной реализации](symbols-0158.md#sym-157323)

<a id="sym-157333"></a>

## FRenderDocPluginModule::EndCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 23 · prototype

```
void FRenderDocPluginModule::EndCapture(FRHICommandListImmediate * InRHICommandList)
```

[Разбор связанной реализации](symbols-0158.md#sym-157324)

<a id="sym-157334"></a>

## FRenderDocPluginModule::StartupModule

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 28 · prototype

```
void FRenderDocPluginModule::StartupModule()
```

[Разбор связанной реализации](symbols-0158.md#sym-157305)

Комментарий исходника

```
Begin IModuleInterface interface.
```

<a id="sym-157335"></a>

## FRenderDocPluginModule::ShutdownModule

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 29 · prototype

```
void FRenderDocPluginModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0158.md#sym-157322)

<a id="sym-157336"></a>

## FRenderDocPluginModule::CreateInputDevice

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 33 · prototype

```
TSharedPtr<class IInputDevice> FRenderDocPluginModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0158.md#sym-157304)

Комментарий исходника

```
Begin IInputDeviceModule interface.
```

<a id="sym-157337"></a>

## FRenderDocPluginModule::Tick

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 37 · prototype

```
void FRenderDocPluginModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0158.md#sym-157319)

<a id="sym-157338"></a>

## FRenderDocPluginModule::InjectDebugExecKeybind

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 40 · prototype

```
void FRenderDocPluginModule::InjectDebugExecKeybind()
```

[Разбор связанной реализации](symbols-0158.md#sym-157312)

Комментарий исходника

```
Injects a debug key bind into the local player so that the hot key works the same in game
```

<a id="sym-157339"></a>

## FRenderDocPluginModule::CaptureFrame

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 43 · prototype

```
void FRenderDocPluginModule::CaptureFrame()
```

[Разбор связанной реализации](symbols-0158.md#sym-157316)

Комментарий исходника

```
Helper function for CVar command binding.
```

<a id="sym-157340"></a>

## FRenderDocPluginModule::OnMainFrameCreationFinished

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 46 · prototype

```
void FRenderDocPluginModule::OnMainFrameCreationFinished(TSharedPtr<SWindow> ParentWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-0158.md#sym-157307)

<a id="sym-157341"></a>

## FRenderDocPluginModule::CapturePIE

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 47 · prototype

```
void FRenderDocPluginModule::CapturePIE(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0158.md#sym-157317)

<a id="sym-157342"></a>

## FRenderDocPluginModule::OnPostEngineInit

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 50 · prototype

```
void FRenderDocPluginModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0158.md#sym-157306)

<a id="sym-157343"></a>

## FRenderDocPluginModule::DoFrameCaptureCurrentViewport

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 52 · prototype

```
void FRenderDocPluginModule::DoFrameCaptureCurrentViewport(FViewport * InViewport,uint32 InFlags,FString const & InDestFileName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 443](symbols-0158.md#sym-157315) · [строка 582](symbols-0158.md#sym-157319)

<a id="sym-157344"></a>

## FRenderDocPluginModule::BeginFrameCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 54 · prototype

```
void FRenderDocPluginModule::BeginFrameCapture()
```

[Разбор связанной реализации](symbols-0158.md#sym-157308)

<a id="sym-157345"></a>

## FRenderDocPluginModule::EndFrameCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 55 · prototype

```
void FRenderDocPluginModule::EndFrameCapture(void * HWnd,uint32 Flags,FString const & DestFileName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 538](symbols-0158.md#sym-157318) · [строка 610](symbols-0158.md#sym-157319)

<a id="sym-157346"></a>

## FRenderDocPluginModule::BeginCapture_RenderThread

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 57 · prototype

```
void FRenderDocPluginModule::BeginCapture_RenderThread(FRHICommandListImmediate * InRHICommandList)
```

[Разбор связанной реализации](symbols-0158.md#sym-157325)

<a id="sym-157347"></a>

## FRenderDocPluginModule::EndCapture_RenderThread

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 58 · prototype

```
void FRenderDocPluginModule::EndCapture_RenderThread(FRHICommandListImmediate * InRHICommandList,uint32 InFlags,FString const & InDestFileName)
```

[Разбор связанной реализации](symbols-0158.md#sym-157327)

<a id="sym-157348"></a>

## FRenderDocPluginModule::ShouldCaptureAllActivity

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 60 · prototype

```
bool FRenderDocPluginModule::ShouldCaptureAllActivity() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157310)

<a id="sym-157349"></a>

## FRenderDocPluginModule::GetNewestCapture

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 61 · prototype

```
FString FRenderDocPluginModule::GetNewestCapture()
```

[Разбор связанной реализации](symbols-0158.md#sym-157321)

<a id="sym-157350"></a>

## FRenderDocPluginModule::ShowNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 62 · prototype

```
void FRenderDocPluginModule::ShowNotification(const FText & Message,bool bForceNewNotification)
```

[Разбор связанной реализации](symbols-0158.md#sym-157311)

<a id="sym-157351"></a>

## FRenderDocPluginModule::StartRenderDoc

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginModule.h, строка 63 · prototype

```
void FRenderDocPluginModule::StartRenderDoc(FString CapturePath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157320)

<a id="sym-157352"></a>

## FRenderDocPluginNotification::FRenderDocPluginNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.cpp, строка 9 · function

```
FRenderDocPluginNotification::FRenderDocPluginNotification()
```

AST · строки 9–13

```
10 Инициализирует — : RenderDocNotificationPtr() , LastEnableTime(0.0)
12 Пустое тело функции.
```

<a id="sym-157353"></a>

## FRenderDocPluginNotification::ShowNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.cpp, строка 15 · function

```
void FRenderDocPluginNotification::ShowNotification(const FText & Message,bool bForceNewNotification)
```

AST · строки 15–45

```
17 Записывает в LastEnableTime значение FPlatformTime::Seconds()
20 Если (RenderDocNotificationPtr.IsValid() && !bForceNewNotification)
22   Вызывает RenderDocNotificationPtr.Pin()->SetText(Message)
24 Иначе
27   Если (RenderDocNotificationPtr.IsValid())
29     Вызывает RenderDocNotificationPtr.Pin()->ExpireAndFadeout()
32   Объявляет — FNotificationInfo Info(Message);
33   Записывает в Info.bFireAndForget значение false
36   Записывает в Info.FadeOutDuration значение 1.0f
37   Записывает в Info.ExpireDuration значение 0.0f
39   Записывает в RenderDocNotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
40   Если (RenderDocNotificationPtr.IsValid())
42     Вызывает RenderDocNotificationPtr.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-157354"></a>

## FRenderDocPluginNotification::HideNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.cpp, строка 47 · function

```
void FRenderDocPluginNotification::HideNotification()
```

AST · строки 47–59

```
50 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = RenderDocNotificationPtr.Pin();
52 Если (NotificationItem.IsValid())
54   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
55   Вызывает NotificationItem->ExpireAndFadeout()
57   Вызывает RenderDocNotificationPtr.Reset()
```

<a id="sym-157355"></a>

## FRenderDocPluginNotification::Tick

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.cpp, строка 61 · function

```
void FRenderDocPluginNotification::Tick(float DeltaTime)
```

AST · строки 61–68

```
63 Объявляет — const double OpenTime = 5.0;
64 Если (RenderDocNotificationPtr.IsValid() && (FPlatformTime::Seconds() - LastEnableTime) > OpenTime)
66   Вызывает HideNotification()
```

<a id="sym-157356"></a>

## FRenderDocPluginNotification::GetStatId

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.cpp, строка 70 · function

```
TStatId FRenderDocPluginNotification::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRenderDocPluginNotification, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRenderDocPluginNotification, STATGROUP_Tickables)
```

<a id="sym-157357"></a>

## FRenderDocPluginNotification::Get

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 13 · function

```
FRenderDocPluginNotification & FRenderDocPluginNotification::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FRenderDocPluginNotification Instance;
16 Возвращает Instance
```

<a id="sym-157358"></a>

## FRenderDocPluginNotification::ShowNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 19 · prototype

```
void FRenderDocPluginNotification::ShowNotification(const FText & Message,bool bForceNewNotification)
```

[Разбор связанной реализации](symbols-0158.md#sym-157353)

<a id="sym-157359"></a>

## FRenderDocPluginNotification::HideNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 20 · prototype

```
void FRenderDocPluginNotification::HideNotification()
```

[Разбор связанной реализации](symbols-0158.md#sym-157354)

<a id="sym-157360"></a>

## FRenderDocPluginNotification::Tick

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 24 · prototype

```
void FRenderDocPluginNotification::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0158.md#sym-157355)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-157361"></a>

## FRenderDocPluginNotification::GetTickableTickType

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 25 · function

```
ETickableTickType FRenderDocPluginNotification::GetTickableTickType() const
```

AST · строки 25–25

```
25 Возвращает ETickableTickType::Always
```

<a id="sym-157362"></a>

## FRenderDocPluginNotification::GetStatId

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 26 · prototype

```
TStatId FRenderDocPluginNotification::GetStatId() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157356)

<a id="sym-157363"></a>

## FRenderDocPluginNotification::IsTickableWhenPaused

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 27 · function

```
bool FRenderDocPluginNotification::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-157364"></a>

## FRenderDocPluginNotification::IsTickableInEditor

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 28 · function

```
bool FRenderDocPluginNotification::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-157365"></a>

## FRenderDocPluginNotification::FRenderDocPluginNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 31 · prototype

```
FRenderDocPluginNotification::FRenderDocPluginNotification()
```

[Разбор связанной реализации](symbols-0158.md#sym-157352)

<a id="sym-157366"></a>

## FRenderDocPluginNotification::FRenderDocPluginNotification

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 32 · prototype

```
FRenderDocPluginNotification::FRenderDocPluginNotification(FRenderDocPluginNotification const & Notification)
```

Реализация для этой записи пока не установлена.

<a id="sym-157367"></a>

## FRenderDocPluginNotification::operator =

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginNotification.h, строка 33 · prototype

```
void FRenderDocPluginNotification::operator =(FRenderDocPluginNotification const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-157368"></a>

## URenderDocPluginSettings::PostInitProperties

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginSettings.cpp, строка 10 · function

```
void URenderDocPluginSettings::PostInitProperties()
```

AST · строки 10–20

```
12 Вызывает Super::PostInitProperties()
14 Ветка препроцессора — #if WITH_EDITOR
15   Если (IsTemplate())
17     Вызывает ImportConsoleVariableValues()
```

<a id="sym-157369"></a>

## URenderDocPluginSettings::GetCategoryName

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginSettings.cpp, строка 22 · function

```
FName URenderDocPluginSettings::GetCategoryName() const
```

AST · строки 22–25

```
24 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-157370"></a>

## URenderDocPluginSettings::PostEditChangeProperty

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginSettings.cpp, строка 28 · function

```
void URenderDocPluginSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 28–36

```
30 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
32 Если (PropertyChangedEvent.Property)
34   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-157371"></a>

## FRenderDocPluginStyle::InContent

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.cpp, строка 11 · function

```
FString FRenderDocPluginStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 11–17

```
13 Объявляет — auto myself = IPluginManager::Get().FindPlugin(TEXT("RenderDocPlugin"));
14 Вызывает check(myself.IsValid())
15 Объявляет — static FString ContentDir = myself->GetBaseDir() / TEXT("Resources");
16 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-157372"></a>

## FRenderDocPluginStyle::Get

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.cpp, строка 20 · function

```
TSharedPtr<class ISlateStyle> FRenderDocPluginStyle::Get()
```

AST · строки 20–20

```
20 Возвращает StyleSet
```

<a id="sym-157373"></a>

## FRenderDocPluginStyle::Initialize

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.cpp, строка 22 · function

```
void FRenderDocPluginStyle::Initialize()
```

AST · строки 22–50

```
25 Если (StyleSet.IsValid())
27   Завершает вызов без значения
30 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("RenderDocPluginStyle"))
32 Объявляет — FString ProjectResourceDir = FPaths::ProjectPluginsDir() / TEXT("RenderDocPlugin/Resources");
33 Объявляет — FString EngineResourceDir = FPaths::EnginePluginsDir() / TEXT("RenderDocPlugin/Resources");
35 Если (IFileManager::Get().DirectoryExists(*ProjectResourceDir))
37   Вызывает StyleSet->SetContentRoot(ProjectResourceDir)
38   Вызывает StyleSet->SetCoreContentRoot(ProjectResourceDir)
40 Иначе
42   Вызывает StyleSet->SetContentRoot(EngineResourceDir)
43   Вызывает StyleSet->SetCoreContentRoot(EngineResourceDir)
46 Вызывает StyleSet->Set("RenderDocPlugin.Icon", new FSlateImageBrush(FRenderDocPluginStyle::InContent("Icon40", ".png"), FVector2D(40.0f, 40.0f)))
47 Вызывает StyleSet->Set("RenderDocPlugin.CaptureFrame", new FSlateImageBrush(FRenderDocPluginStyle::InContent("ViewportIcon16", ".png"), FVector2D(16.0f, 16.0f)))
49 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-157374"></a>

## FRenderDocPluginStyle::Shutdown

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.cpp, строка 52 · function

```
void FRenderDocPluginStyle::Shutdown()
```

AST · строки 52–60

```
54 Если (StyleSet.IsValid())
56   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
57   Вызывает ensure(StyleSet.IsUnique())
58   Вызывает StyleSet.Reset()
```

<a id="sym-157375"></a>

## FRenderDocPluginStyle::Initialize

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.h, строка 12 · prototype

```
void FRenderDocPluginStyle::Initialize()
```

[Разбор связанной реализации](symbols-0158.md#sym-157373)

<a id="sym-157376"></a>

## FRenderDocPluginStyle::Shutdown

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.h, строка 13 · prototype

```
void FRenderDocPluginStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0158.md#sym-157374)

<a id="sym-157377"></a>

## FRenderDocPluginStyle::Get

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FRenderDocPluginStyle::Get()
```

[Разбор связанной реализации](symbols-0158.md#sym-157372)

<a id="sym-157378"></a>

## FRenderDocPluginStyle::InContent

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/RenderDocPluginStyle.h, строка 17 · prototype

```
FString FRenderDocPluginStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0158.md#sym-157371)

<a id="sym-157379"></a>

## FRenderDocPluginEditorExtension::FRenderDocPluginEditorExtension

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginEditorExtension.cpp, строка 31 · function

```
FRenderDocPluginEditorExtension::FRenderDocPluginEditorExtension(FRenderDocPluginModule * ThePlugin)
```

Передаёт управление Initialize с аргументами ThePlugin. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Initialize(ThePlugin)
```

<a id="sym-157380"></a>

## FRenderDocPluginEditorExtension::~FRenderDocPluginEditorExtension

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginEditorExtension.cpp, строка 36 · function

```
FRenderDocPluginEditorExtension::~FRenderDocPluginEditorExtension()
```

AST · строки 36–41

```
38 Вызывает FRenderDocPluginStyle::Shutdown()
39 Вызывает FRenderDocPluginCommands::Unregister()
40 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-157381"></a>

## FRenderDocPluginEditorExtension::Initialize

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginEditorExtension.cpp, строка 43 · function

```
void FRenderDocPluginEditorExtension::Initialize(FRenderDocPluginModule * ThePlugin)
```

AST · строки 43–91

```
45 Если (GUsingNullRHI)
47   Вызывает UE_LOGF(RenderDocPlugin, Display, "RenderDoc Plugin will not be loaded because a Null RHI (Cook Server, perhaps) is being used.")
48   Завершает вызов без значения
52 Вызывает check(!IsRunningCommandlet())
54 Вызывает FRenderDocPluginStyle::Initialize()
55 Вызывает FRenderDocPluginCommands::Register()
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (!IsRunningGame())
60     Объявляет — FToolMenuOwnerScoped ScopedOwner(this);
62     Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolbar");
64     Объявляет — FToolMenuSection& RightSection = Menu->FindOrAddSection("Right");
65     Объявляет — FToolMenuEntry& Entry = RightSection.AddMenuEntry("RenderDocCaptureFrame", FRenderDocPluginCommands::Get().CaptureFrame);
66     Записывает в Entry.ToolBarData.LabelOverride значение FText::GetEmpty()
67     Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::First
72 Если (GEditor != nullptr)
74   Вызывает check(FPlayWorldCommands::GlobalPlayWorldActions.IsValid())
77   Вызывает FPlayWorldCommands::GlobalPlayWorldActions->MapAction(FRenderDocPluginCommands::Get().CaptureFrame, FExecuteAction::CreateLambda([]() { FRenderDocPluginModule& PluginModule = FModuleManager::GetModuleChecked<FRenderDocPluginModule>("RenderDocPlugin"); PluginModule.CaptureFrame(nullptr, IRenderCaptureProvider::ECaptureFlags_Launch, FString()); }), FCanExecuteAction())
85   Объявляет — const URenderDocPluginSettings* Settings = GetDefault<URenderDocPluginSettings>();
86   Если (Settings->bShowHelpOnStartup)
88     Вызывает GEditor->EditorAddModalWindow(SNew(SRenderDocPluginHelpWindow))
```

<a id="sym-157382"></a>

## FRenderDocPluginEditorExtension::Initialize::__anonca20690a0102

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginEditorExtension.cpp, строка 79 · function

```
FRenderDocPluginEditorExtension::Initialize::__anonca20690a0102()
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — []
80 Объявляет — FRenderDocPluginModule& PluginModule = FModuleManager::GetModuleChecked<FRenderDocPluginModule>("RenderDocPlugin");
81 Вызывает PluginModule.CaptureFrame(nullptr, IRenderCaptureProvider::ECaptureFlags_Launch, FString())
```

<a id="sym-157383"></a>

## FRenderDocPluginEditorExtension::FRenderDocPluginEditorExtension

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginEditorExtension.h, строка 18 · prototype

```
FRenderDocPluginEditorExtension::FRenderDocPluginEditorExtension(FRenderDocPluginModule * ThePlugin)
```

[Разбор связанной реализации](symbols-0158.md#sym-157379)

<a id="sym-157384"></a>

## FRenderDocPluginEditorExtension::~FRenderDocPluginEditorExtension

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginEditorExtension.h, строка 19 · prototype

```
FRenderDocPluginEditorExtension::~FRenderDocPluginEditorExtension()
```

[Разбор связанной реализации](symbols-0158.md#sym-157380)

<a id="sym-157385"></a>

## FRenderDocPluginEditorExtension::Initialize

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginEditorExtension.h, строка 22 · prototype

```
void FRenderDocPluginEditorExtension::Initialize(FRenderDocPluginModule * ThePlugin)
```

[Разбор связанной реализации](symbols-0158.md#sym-157381)

<a id="sym-157386"></a>

## OnBrowserLinkClicked

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.cpp, строка 29 · function

```
void OnBrowserLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata,TSharedRef<SWidget> ParentWidget)
```

AST · строки 29–36

```
31 Объявляет — const FString* UrlPtr = Metadata.Find(TEXT("href"));
32 Если (UrlPtr)
34   Вызывает FPlatformProcess::LaunchURL(**UrlPtr, nullptr, nullptr)
```

<a id="sym-157387"></a>

## SRenderDocPluginHelpWindow::Construct

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.cpp, строка 38 · function

```
void SRenderDocPluginHelpWindow::Construct(const FArguments & InArgs)
```

AST · строки 38–122

```
40 Вызывает SWindow::Construct(SWindow::FArguments() .SupportsMaximize(false) .SupportsMinimize(false) .IsPopupWindow(false) .SizingRule(ESizingRule::Autosized) .SupportsTransparency(EWindowTransparency::None) .InitialOpacity(1.0f) .FocusWhenFirstShown(true) .bDragAnywhere(false) .ActivationPolicy(EWindowActivationPolicy::Always) .ScreenPosition(FVector2D((float)(GSystemResolution.ResX) / 2.0, (float)(GSystemResolution.ResY) / 2.0)) [ SNew(SGridPanel) .FillColumn(0, 0.2f) .FillColumn(1, 0.7f) .FillColumn(2, 0.1f) .FillRow(0, 0.9f) .FillRow(1, 0.1f) +SGridPanel::Slot(0, 0) .ColumnSpan(3) .Padding(20) [ SNew(SRichTextBlock) .Text(LOCTEXT("HelpMessage", "<LargeText>Hello and thank you for trying out the UE RenderDoc plugin!</>\n\nThis plugin will allow you to capture rendering operations in the engine, and inspect them using RenderDoc.\nThere are three ways of capturing a frame:\n* You can press the <NormalText.Important>green capture button</> in the top right of any viewport.\n* You can run the <NormalText.Important>renderdoc.CaptureFrame</> console command. This will work anywhere and is very useful for capturing frames in packaged builds.\n* You can use the capture hotkey (<NormalText.Important>Alt+F12</>). Please note that the hotkey is only active in editor windows and Play-In-Editor sessions.\n\nIf you are having trouble with not getting enough data in your captures, consider checking out the capture settings.\nThey can be found under <NormalText.Important>[Edit]->[Project Settings...]->[Plugins/RenderDoc]</>. All settings have tooltips that detail what they do.\n\nA good place to start learning graphics debugging in UE is the <a id=\"browser\" href=\"https://docs.unrealengine.com/latest/INT/Programming/Rendering/ShaderDevelopment\" style=\"Hyperlink\">Epic Rendering FAQ</>\nIt contains information on what CVar/project settings you should set when debugging shaders to get access to as much data as possible.\n\nIf you have any questions or suggestions regarding the plugin, please contact me via email or my github page:\n<NormalText.Important>temaran (at) gmail (dot) com</>\n\nI would also like to give major shoutouts to BaldurK, the author of RenderDoc:\n<a id=\"browser\" href=\"https://github.com/baldurk\" style=\"Hyperlink\">https://github.com/baldurk</>\nAnd Slomp, who has made many great contributions to the project:\n<a id=\"browser\" href=\"https://github.com/slomp\" style=\"Hyperlink\">https://github.com/slomp</>")) .DecoratorStyleSet(&FAppStyle::Get()) +SRichTextBlock::HyperlinkDecorator(TEXT("browser"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnBrowserLinkClicked, AsShared())) ] +SGridPanel::Slot(2, 0) .Padding(20) [ SNew(SBox) .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SImage) .Image(FRenderDocPluginStyle::Get()->GetBrush("RenderDocPlugin.Icon")) ] ] +SGridPanel::Slot(0, 1) [ SNew(SBox) .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ SNew(SCheckBox) .IsChecked_Lambda([&]() { const URenderDocPluginSettings* Settings = GetDefault<URenderDocPluginSettings>(); return Settings->bShowHelpOnStartup ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&](const ECheckBoxState NewState) { URenderDocPluginSettings* Settings = GetMutableDefault<URenderDocPluginSettings>(); Settings->bShowHelpOnStartup = (NewState == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("ShowHelpOnStartupText", "Show on startup")) ] ] ] +SGridPanel::Slot(2, 1) [ SNew(SBox) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(this, &SRenderDocPluginHelpWindow::Close) .Text(LOCTEXT("CloseButton", "Close")) ] ] ])
120 Записывает в bIsTopmostWindow значение true
121 Вызывает FlashWindow()
```

<a id="sym-157388"></a>

## SRenderDocPluginHelpWindow::Construct::__anona0f03e270102

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.cpp, строка 89 · function

```
SRenderDocPluginHelpWindow::Construct::__anona0f03e270102()
```

Лямбда AST · строки 89–92

```
88 Захват лямбды — [&]
90 Объявляет — const URenderDocPluginSettings* Settings = GetDefault<URenderDocPluginSettings>();
91 Возвращает Settings->bShowHelpOnStartup ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-157389"></a>

## SRenderDocPluginHelpWindow::Construct::__anona0f03e270202

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.cpp, строка 94 · function

```
SRenderDocPluginHelpWindow::Construct::__anona0f03e270202(const ECheckBoxState NewState)
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [&]
95 Объявляет — URenderDocPluginSettings* Settings = GetMutableDefault<URenderDocPluginSettings>();
96 Записывает в Settings->bShowHelpOnStartup значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-157390"></a>

## SRenderDocPluginHelpWindow::Close

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.cpp, строка 124 · function

```
FReply SRenderDocPluginHelpWindow::Close()
```

AST · строки 124–128

```
126 Вызывает RequestDestroyWindow()
127 Возвращает FReply::Handled()
```

<a id="sym-157391"></a>

## SRenderDocPluginHelpWindow::SLATE_BEGIN_ARGS

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.h, строка 12 · function

```
SRenderDocPluginHelpWindow::SLATE_BEGIN_ARGS(SRenderDocPluginHelpWindow)
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-157392"></a>

## SRenderDocPluginHelpWindow::SRenderDocPluginHelpWindow

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.h, строка 17 · function

```
SLATE_END_ARGS () SRenderDocPluginHelpWindow::SRenderDocPluginHelpWindow()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-157393"></a>

## SRenderDocPluginHelpWindow::Construct

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.h, строка 20 · prototype

```
void SRenderDocPluginHelpWindow::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0158.md#sym-157387)

Комментарий исходника

```
Widget constructor
```

<a id="sym-157394"></a>

## SRenderDocPluginHelpWindow::Close

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Private/SRenderDocPluginHelpWindow.h, строка 23 · prototype

```
FReply SRenderDocPluginHelpWindow::Close()
```

[Разбор связанной реализации](symbols-0158.md#sym-157390)

<a id="sym-157395"></a>

## IRenderDocPlugin::Get

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Public/IRenderDocPlugin.h, строка 19 · function

```
IRenderDocPlugin & IRenderDocPlugin::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<IRenderDocPlugin>("RenderDocPlugin")
```

<a id="sym-157396"></a>

## IRenderDocPlugin::IsAvailable

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Public/IRenderDocPlugin.h, строка 24 · function

```
bool IRenderDocPlugin::IsAvailable()
```

AST · строки 24–27

```
26 Возвращает FModuleManager::Get().IsModuleLoaded("RenderDocPlugin")
```

<a id="sym-157397"></a>

## URenderDocPluginSettings::PostInitProperties

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Public/RenderDocPluginSettings.h, строка 85 · prototype

```
UE_API void URenderDocPluginSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0158.md#sym-157368)

<a id="sym-157398"></a>

## URenderDocPluginSettings::GetCategoryName

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Public/RenderDocPluginSettings.h, строка 86 · prototype

```
UE_API FName URenderDocPluginSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157369)

<a id="sym-157399"></a>

## URenderDocPluginSettings::PostEditChangeProperty

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/Public/RenderDocPluginSettings.h, строка 89 · prototype

```
UE_API void URenderDocPluginSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0158.md#sym-157370)

<a id="sym-157400"></a>

## ExtractPathFromSettingsJson

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 12 · function

```
FString ExtractPathFromSettingsJson(const FString & ToolboxPath)
```

AST · строки 12–34

```
14 Объявляет — const FString SettingJsonPath = FPaths::Combine(ToolboxPath, TEXT(".settings.json"));
15 Если (FPaths::FileExists(SettingJsonPath))
17   Объявляет — FString JsonStr;
18   Вызывает FFileHelper::LoadFileToString(JsonStr, *SettingJsonPath)
19   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonStr);
20   Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
21   Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
23     Объявляет — FString InstallLocation;
24     Если (JsonObject->TryGetStringField(TEXT("install_location"), InstallLocation))
26       Если (!InstallLocation.IsEmpty())
28         Возвращает InstallLocation
33 Возвращает {}
```

<a id="sym-157401"></a>

## FRiderPathLocator::DirectoryExistsAndNonEmpty

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 36 · function

```
bool FRiderPathLocator::DirectoryExistsAndNonEmpty(const FString & Path)
```

AST · строки 36–39

```
38 Возвращает !Path.IsEmpty() && FPaths::DirectoryExists(Path)
```

<a id="sym-157402"></a>

## FRiderPathLocator::GetInstallInfosFromToolbox

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 41 · function

```
TArray<FInstallInfo> FRiderPathLocator::GetInstallInfosFromToolbox(const FString & ToolboxPath,const FString & Pattern)
```

AST · строки 41–63

```
43 Если (!DirectoryExistsAndNonEmpty(ToolboxPath))
43   Возвращает {}
45 Объявляет — const FString InstallLocationPath = ExtractPathFromSettingsJson(ToolboxPath);
46 Объявляет — TArray<FInstallInfo> Result{};
47 Если (!InstallLocationPath.IsEmpty())
50   Записывает в Result значение GetInstallInfos(FPaths::Combine(InstallLocationPath, TEXT("apps")), Pattern, FInstallInfo::EInstallType::Toolbox)
51   Если (Result.Num() != 0)
51     Возвращает Result
54   Возвращает GetInstallInfos(InstallLocationPath, Pattern, FInstallInfo::EInstallType::Toolbox)
58 Записывает в Result значение GetInstallInfos(FPaths::Combine(ToolboxPath, TEXT("apps")), Pattern, FInstallInfo::EInstallType::Toolbox)
59 Если (Result.Num() != 0)
59   Возвращает Result
61 Объявляет — const FString DefaultInstallLocation = GetDefaultIDEInstallLocationForToolboxV2();
62 Возвращает GetInstallInfos(DefaultInstallLocation, Pattern, FInstallInfo::EInstallType::Toolbox)
```

<a id="sym-157403"></a>

## FRiderPathLocator::GetLastBuildVersion

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 65 · function

```
FVersion FRiderPathLocator::GetLastBuildVersion(const FString & HistoryJsonPath)
```

AST · строки 65–89

```
67 Если (!FPaths::FileExists(HistoryJsonPath))
67   Возвращает {}
69 Объявляет — FString JsonStr;
70 Вызывает FFileHelper::LoadFileToString(JsonStr, *HistoryJsonPath)
71 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonStr);
72 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
73 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
73   Возвращает {}
75 Объявляет — const TArray< TSharedPtr<FJsonValue> >* HistoryField;
76 Если (!JsonObject->TryGetArrayField(TEXT("history"), HistoryField))
76   Возвращает {}
77 Если (HistoryField->Num() == 0)
77   Возвращает {}
79 Объявляет — const TSharedPtr<FJsonObject>* LastItemObject;
80 Если (!HistoryField->Last()->TryGetObject(LastItemObject))
80   Возвращает {}
82 Объявляет — const TSharedPtr<FJsonObject>* ItemObject;
83 Если (!LastItemObject->Get()->TryGetObjectField(TEXT("item"), ItemObject))
83   Возвращает {}
85 Объявляет — FString Build;
86 Если (!ItemObject->Get()->TryGetStringField(TEXT("build"), Build))
86   Возвращает {}
88 Возвращает FVersion(Build)
```

<a id="sym-157404"></a>

## FRiderPathLocator::GetHistoryJsonPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 91 · function

```
FString FRiderPathLocator::GetHistoryJsonPath(const FString & RiderPath)
```

AST · строки 91–103

```
93 Объявляет — FString Directory = FPaths::ConvertRelativePathToFull(FPaths::Combine(RiderPath, ".."));
94 Объявляет — int8_t SafeCheck = 10;
95 Цикл с условием — while(DirectoryExistsAndNonEmpty(Directory) && SafeCheck-- > 0)
97   Объявляет — FString HistoryPath = FPaths::Combine(Directory, ".history.json");
98   Если (FPaths::FileExists(HistoryPath))
98     Возвращает HistoryPath
100   Записывает в Directory значение FPaths::ConvertRelativePathToFull(FPaths::Combine(Directory, ".."))
102 Возвращает {}
```

<a id="sym-157405"></a>

## FRiderPathLocator::GetInstallInfos

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 105 · function

```
TArray<FInstallInfo> FRiderPathLocator::GetInstallInfos(const FString & ToolboxRiderRootPath,const FString & Pattern,FInstallInfo::EInstallType InstallType)
```

AST · строки 105–124

```
107 Если (!DirectoryExistsAndNonEmpty(ToolboxRiderRootPath))
107   Возвращает {}
109 Объявляет — TArray<FInstallInfo> RiderInstallInfos;
110 Объявляет — TArray<FString> RiderPaths;
111 Вызывает IFileManager::Get().FindFilesRecursive(RiderPaths, *ToolboxRiderRootPath, *Pattern, true, true)
112 Перебор — for(const FString& RiderPath: RiderPaths)
114   Объявляет — TOptional<FInstallInfo> InstallInfo = GetInstallInfoFromRiderPath(RiderPath, InstallType);
115   Если (!InstallInfo.IsSet())
115     Переходит к следующей итерации — continue;
117   Объявляет — FString HistoryJsonPath = GetHistoryJsonPath(RiderPath);
118   Объявляет — FVersion Version = GetLastBuildVersion(HistoryJsonPath);
119   Если (Version.IsInitialized() && InstallInfo->Version != Version)
119     Переходит к следующей итерации — continue;
121   Вызывает RiderInstallInfos.Add(InstallInfo.GetValue())
123 Возвращает RiderInstallInfos
```

<a id="sym-157406"></a>

## FRiderPathLocator::ParseProductInfoJson

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 126 · function

```
void FRiderPathLocator::ParseProductInfoJson(FInstallInfo & Info,const FString & ProductInfoJsonPath)
```

AST · строки 126–165

```
128 Объявляет — FString JsonStr;
129 Вызывает FFileHelper::LoadFileToString(JsonStr, *ProductInfoJsonPath)
130 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonStr);
131 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
132 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
134   Объявляет — FString VersionString;
135   Вызывает JsonObject->TryGetStringField(TEXT("buildNumber"), VersionString)
136   Записывает в Info.Version значение VersionString
137   Если (Info.Version.Major() >= 221)
139     Записывает в Info.SupportUprojectState значение FInstallInfo::ESupportUproject::Release
140     Завершает вызов без значения
143   Объявляет — const TArray< TSharedPtr<FJsonValue> >* CustomProperties;
144   Если (!JsonObject->TryGetArrayField(TEXT("customProperties"), CustomProperties))
144     Завершает вызов без значения
146   Перебор — for (const TSharedPtr<FJsonValue>& CustomProperty : *CustomProperties)
148     Объявляет — const TSharedPtr<FJsonObject> Item = CustomProperty->AsObject();
149     Если (!Item.IsValid())
149       Переходит к следующей итерации — continue;
151     Объявляет — FString SupportUprojectStateKey;
152     Объявляет — const bool bIsValidKey = Item->TryGetStringField(TEXT("key"), SupportUprojectStateKey);
153     Если (!bIsValidKey)
153       Переходит к следующей итерации — continue;
154     Если ( !SupportUprojectStateKey.Equals(TEXT("SupportUproject")) && !SupportUprojectStateKey.Equals(TEXT("SupportUprojectState")))
155       Переходит к следующей итерации — continue;
157     Объявляет — FString SupportUprojectStateValue;
158     Объявляет — const bool bIsValidValue = Item->TryGetStringField(TEXT("value"), SupportUprojectStateValue);
159     Если (!bIsValidValue)
159       Переходит к следующей итерации — continue;
161     Если (SupportUprojectStateValue.Equals(TEXT("Beta")))
161       Записывает в Info.SupportUprojectState значение FInstallInfo::ESupportUproject::Beta
162     Если (SupportUprojectStateValue.Equals(TEXT("Release")))
162       Записывает в Info.SupportUprojectState значение FInstallInfo::ESupportUproject::Release
```

<a id="sym-157407"></a>

## FRiderPathLocator::GetInstallInfosFromResourceFile

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Common/RiderPathLocator.cpp, строка 167 · function

```
TArray<FInstallInfo> FRiderPathLocator::GetInstallInfosFromResourceFile()
```

AST · строки 167–189

```
169 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("RiderSourceCodeAccess"));
170 Если (!Plugin.IsValid())
170   Возвращает {}
172 Объявляет — const FString RiderLocationsFile = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"), TEXT("RiderLocations.txt"));
173 Объявляет — TArray<FString> RiderLocations;
174 Если (FFileHelper::LoadFileToStringArray(RiderLocations, *RiderLocationsFile) == false)
174   Возвращает {}
176 Объявляет — TArray<FInstallInfo> RiderInstallInfos;
177 Перебор — for(const auto& RiderLocation : RiderLocations)
179   Объявляет — const FString Location = RiderLocation.TrimStartAndEnd();
180   Если (Location.StartsWith("#"))
180     Переходит к следующей итерации — continue;
182   Объявляет — TOptional<FInstallInfo> InstallInfo = GetInstallInfoFromRiderPath(Location, FInstallInfo::EInstallType::Custom);
183   Если (InstallInfo.IsSet())
185     Вызывает RiderInstallInfos.Add(InstallInfo.GetValue())
188 Возвращает RiderInstallInfos
```

<a id="sym-157408"></a>

## FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Linux/RiderPathLocatorLinux.cpp, строка 16 · function

```
FString FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_LINUX
```

AST · строки 16–20

```
19 Возвращает {}
```

<a id="sym-157409"></a>

## FRiderPathLocator::GetInstallInfoFromRiderPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Linux/RiderPathLocatorLinux.cpp, строка 22 · function

```
TOptional<FInstallInfo> FRiderPathLocator::GetInstallInfoFromRiderPath(const FString & Path,FInstallInfo::EInstallType InstallType)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_LINUX
```

AST · строки 22–61

```
24 Если (!FPaths::FileExists(Path))
26   Возвращает {}
29 Объявляет — const FString PatternString(TEXT("(.*)(?:\\\\|/)bin"));
30 Объявляет — const FRegexPattern Pattern(PatternString);
31 Объявляет — FRegexMatcher RiderPathMatcher(Pattern, Path);
32 Если (!RiderPathMatcher.FindNext())
34   Возвращает {}
37 Объявляет — const FString RiderDir = RiderPathMatcher.GetCaptureGroup(1);
38 Объявляет — const FString RiderCppPluginPath = FPaths::Combine(RiderDir, TEXT("plugins"), TEXT("rider-cpp"));
39 Если (!DirectoryExistsAndNonEmpty(RiderCppPluginPath))
41   Возвращает {}
44 Объявляет — FInstallInfo Info;
45 Записывает в Info.Path значение Path
46 Записывает в Info.InstallType значение InstallType
47 Объявляет — const FString ProductInfoJsonPath = FPaths::Combine(RiderDir, TEXT("product-info.json"));
48 Если (FPaths::FileExists(ProductInfoJsonPath))
50   Вызывает ParseProductInfoJson(Info, ProductInfoJsonPath)
52 Если (!Info.Version.IsInitialized())
54   Записывает в Info.Version значение FPaths::GetBaseFilename(RiderDir)
55   Если (Info.Version.Major() >= 221)
57     Записывает в Info.SupportUprojectState значение FInstallInfo::ESupportUproject::Release
60 Возвращает Info
```

<a id="sym-157410"></a>

## GetHomePath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Linux/RiderPathLocatorLinux.cpp, строка 63 · function

```
FString GetHomePath()
```

AST · строки 63–74

```
65 Ветка препроцессора — #if ENGINE_MAJOR_VERSION == 4 && ENGINE_MINOR_VERSION <= 20
66   Объявляет — TCHAR CHomePath[4096];
67   Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"), CHomePath, ARRAY_COUNT(CHomePath))
68   Объявляет — const FString FHomePath = CHomePath;
69   Ветка препроцессора — #else
70     Объявляет — const FString FHomePath = FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"));
73 Возвращает FHomePath
```

<a id="sym-157411"></a>

## GetManuallyInstalledRiders

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Linux/RiderPathLocatorLinux.cpp, строка 76 · function

```
TArray<FInstallInfo> GetManuallyInstalledRiders()
```

AST · строки 76–112

```
78 Объявляет — TArray<FInstallInfo> Result;
79 Объявляет — TArray<FString> RiderPaths;
81 Объявляет — const TArray RiderLookupPaths = { GetHomePath(), FString(TEXT("/opt")), FPaths::Combine(TEXT("/usr"), TEXT("local"), TEXT("bin")) };
87 Перебор — for(const FString& RiderLookupPath: RiderLookupPaths)
89   Объявляет — FString RiderLookupPathMask = FPaths::Combine(RiderLookupPath,TEXT("*Rider*"));
90   Вызывает IFileManager::Get().FindFiles(RiderPaths, *RiderLookupPathMask, false, true)
92   Перебор — for(const FString& RiderPath: RiderPaths)
94     Объявляет — FString FullPath = FPaths::Combine(RiderLookupPath, RiderPath, TEXT("bin"), TEXT("rider.sh"));
95     Объявляет — TOptional<FInstallInfo> InstallInfo = FRiderPathLocator::GetInstallInfoFromRiderPath(FullPath, FInstallInfo::EInstallType::Installed);
96     Если (InstallInfo.IsSet())
98       Вызывает Result.Add(InstallInfo.GetValue())
101   Вызывает RiderPaths.Empty()
104 Объявляет — FString FullPath = TEXT("/snap/rider/current/bin/rider.sh");
105 Объявляет — TOptional<FInstallInfo> InstallInfo = FRiderPathLocator::GetInstallInfoFromRiderPath(FullPath, FInstallInfo::EInstallType::Installed);
106 Если (InstallInfo.IsSet())
108   Вызывает Result.Add(InstallInfo.GetValue())
111 Возвращает Result
```

<a id="sym-157412"></a>

## GetToolboxPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Linux/RiderPathLocatorLinux.cpp, строка 114 · function

```
FString GetToolboxPath()
```

AST · строки 114–120

```
116 Объявляет — TArray<FInstallInfo> Result;
117 Объявляет — FString LocalAppData = FPaths::Combine(GetHomePath(), TEXT(".local"), TEXT("share"));
119 Возвращает FPaths::Combine(LocalAppData, TEXT("JetBrains"), TEXT("Toolbox"))
```

<a id="sym-157413"></a>

## GetInstalledRidersWithLocate

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Linux/RiderPathLocatorLinux.cpp, строка 122 · function

```
TArray<FInstallInfo> GetInstalledRidersWithLocate()
```

AST · строки 122–159

```
124 Объявляет — int32 ReturnCode;
125 Объявляет — FString OutResults;
126 Объявляет — FString OutErrors;
127 Если (!FPaths::FileExists(TEXT("/usr/bin/locate")))
129   Возвращает {}
132 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/locate"), TEXT("-e bin/rider.sh"), &ReturnCode, &OutResults, &OutErrors)
133 Если (ReturnCode != 0)
135   Возвращает {}
138 Объявляет — TArray<FString> RiderPaths;
139 Объявляет — FString TmpString;
140 Цикл с условием — while(OutResults.Split(TEXT("\n"), &TmpString, &OutResults))
142   Если (TmpString.Contains(TEXT("snapd")) || TmpString.Contains(TEXT(".local")) || TmpString.Contains(TEXT("/opt")))
144     Переходит к следующей итерации — continue;
146   Вызывает RiderPaths.Add(TmpString)
149 Объявляет — TArray<FInstallInfo> Result;
150 Перебор — for(const FString& RiderPath: RiderPaths)
152   Объявляет — TOptional<FInstallInfo> InstallInfo = FRiderPathLocator::GetInstallInfoFromRiderPath(RiderPath, FInstallInfo::EInstallType::Installed);
153   Если (InstallInfo.IsSet())
155     Вызывает Result.Add(InstallInfo.GetValue())
158 Возвращает Result
```

<a id="sym-157414"></a>

## FRiderPathLocator::CollectAllPaths

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Linux/RiderPathLocatorLinux.cpp, строка 161 · function

```
TSet<FInstallInfo> FRiderPathLocator::CollectAllPaths()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_LINUX
```

AST · строки 161–169

```
163 Объявляет — TSet<FInstallInfo> InstallInfos;
164 Вызывает InstallInfos.Append(GetInstalledRidersWithLocate())
165 Вызывает InstallInfos.Append(GetManuallyInstalledRiders())
166 Вызывает InstallInfos.Append(GetInstallInfosFromToolbox(GetToolboxPath(), "Rider.sh"))
167 Вызывает InstallInfos.Append(GetInstallInfosFromResourceFile())
168 Возвращает InstallInfos
```

<a id="sym-157415"></a>

## FRiderPathLocator::GetInstallInfoFromRiderPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Mac/RiderPathLocatorMac.cpp, строка 15 · function

```
TOptional<FInstallInfo> FRiderPathLocator::GetInstallInfoFromRiderPath(const FString & PathToRiderApp,FInstallInfo::EInstallType InstallType)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC
```

AST · строки 15–37

```
17 Если (!DirectoryExistsAndNonEmpty(PathToRiderApp))
19   Возвращает {}
22 Объявляет — const FString RiderCppPluginPath = FPaths::Combine(PathToRiderApp, TEXT("Contents"), TEXT("plugins"), TEXT("rider-cpp"));
23 Если (!DirectoryExistsAndNonEmpty(RiderCppPluginPath))
25   Возвращает {}
28 Объявляет — FInstallInfo Info;
29 Записывает в Info.Path значение FPaths::Combine(PathToRiderApp, TEXT("Contents"), TEXT("MacOS"), TEXT("rider"))
30 Записывает в Info.InstallType значение InstallType
31 Объявляет — const FString ProductInfoJsonPath = FPaths::Combine(PathToRiderApp, TEXT("Contents"), TEXT("Resources"), TEXT("product-info.json"));
32 Если (FPaths::FileExists(ProductInfoJsonPath))
34   Вызывает ParseProductInfoJson(Info, ProductInfoJsonPath)
36 Возвращает Info
```

<a id="sym-157416"></a>

## GetManuallyInstalledRiders

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Mac/RiderPathLocatorMac.cpp, строка 39 · function

```
TArray<FInstallInfo> GetManuallyInstalledRiders()
```

AST · строки 39–54

```
41 Объявляет — TArray<FInstallInfo> Result;
42 Объявляет — TArray<FString> RiderPaths;
43 Вызывает IFileManager::Get().FindFiles(RiderPaths, TEXT("/Applications/Rider*.app"), false, true)
44 Перебор — for(const FString& RiderPath: RiderPaths)
46   Объявляет — FString FullPath = TEXT("/Applications/") + RiderPath;
47   Объявляет — TOptional<FInstallInfo> InstallInfo = FRiderPathLocator::GetInstallInfoFromRiderPath(FullPath, FInstallInfo::EInstallType::Installed);
48   Если (InstallInfo.IsSet())
50     Вызывает Result.Add(InstallInfo.GetValue())
53 Возвращает Result
```

<a id="sym-157417"></a>

## GetToolboxPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Mac/RiderPathLocatorMac.cpp, строка 56 · function

```
FString GetToolboxPath()
```

AST · строки 56–69

```
58 Объявляет — TArray<FInstallInfo> Result;
59 Ветка препроцессора — #if ENGINE_MAJOR_VERSION == 4 && ENGINE_MINOR_VERSION <= 20
60   Объявляет — TCHAR CHomePath[4096];
61   Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"), CHomePath, ARRAY_COUNT(CHomePath))
62   Объявляет — const FString FHomePath = CHomePath;
63   Ветка препроцессора — #else
64     Объявляет — const FString FHomePath = FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"));
66 Объявляет — FString LocalAppData = FPaths::Combine(FHomePath, TEXT("Library"), TEXT("Application Support"));
68 Возвращает FPaths::Combine(LocalAppData, TEXT("JetBrains"), TEXT("Toolbox"))
```

<a id="sym-157418"></a>

## GetInstalledRidersWithMdfind

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Mac/RiderPathLocatorMac.cpp, строка 71 · function

```
TArray<FInstallInfo> GetInstalledRidersWithMdfind()
```

AST · строки 71–102

```
73 Объявляет — int32 ReturnCode;
74 Объявляет — FString OutResults;
75 Объявляет — FString OutErrors;
78 Если (!FPaths::FileExists(TEXT("/usr/bin/mdfind")))
80   Возвращает {}
83 Вызывает FPlatformProcess::ExecProcess(TEXT("/usr/bin/mdfind"), TEXT("\"kMDItemContentType == com.apple.application-bundle && (kMDItemFSName == *Rider*)\""), &ReturnCode, &OutResults, &OutErrors)
84 Если (ReturnCode != 0)
86   Возвращает {}
89 Объявляет — TArray<FString> RiderPaths;
90 Вызывает OutResults.ParseIntoArray(RiderPaths, TEXT("\n"))
92 Объявляет — TArray<FInstallInfo> Result;
93 Перебор — for(const FString& RiderPath: RiderPaths)
95   Объявляет — TOptional<FInstallInfo> InstallInfo = FRiderPathLocator::GetInstallInfoFromRiderPath(RiderPath, FInstallInfo::EInstallType::Installed);
96   Если (InstallInfo.IsSet())
98     Вызывает Result.Add(InstallInfo.GetValue())
101 Возвращает Result
```

<a id="sym-157419"></a>

## FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Mac/RiderPathLocatorMac.cpp, строка 104 · function

```
FString FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC
```

AST · строки 104–114

```
106 Ветка препроцессора — #if ENGINE_MAJOR_VERSION == 4 && ENGINE_MINOR_VERSION <= 20
107   Объявляет — TCHAR CHomePath[4096];
108   Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"), CHomePath, ARRAY_COUNT(CHomePath))
109   Объявляет — const FString FHomePath = CHomePath;
110   Ветка препроцессора — #else
111     Объявляет — const FString FHomePath = FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"));
113 Возвращает FPaths::Combine(FHomePath, TEXT("Applications"))
```

<a id="sym-157420"></a>

## FRiderPathLocator::CollectAllPaths

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Mac/RiderPathLocatorMac.cpp, строка 116 · function

```
TSet<FInstallInfo> FRiderPathLocator::CollectAllPaths()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC
```

AST · строки 116–124

```
118 Объявляет — TSet<FInstallInfo> InstallInfos;
119 Вызывает InstallInfos.Append(GetInstalledRidersWithMdfind())
120 Вызывает InstallInfos.Append(GetManuallyInstalledRiders())
121 Вызывает InstallInfos.Append(GetInstallInfosFromToolbox(GetToolboxPath(), "Rider*.app"))
122 Вызывает InstallInfos.Append(GetInstallInfosFromResourceFile())
123 Возвращает InstallInfos
```

<a id="sym-157421"></a>

## FVersion::IsInitialized

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 10 · function

```
bool FVersion::IsInitialized() const
```

AST · строки 10–10

```
10 Возвращает Versions.Num() != 0
```

<a id="sym-157422"></a>

## FVersion::FVersion

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 12 · function

```
FVersion::FVersion()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-157423"></a>

## FVersion::FVersion

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 14 · function

```
FVersion::FVersion(const FString & VersionString)
```

AST · строки 14–17

```
16 Записывает в *this значение VersionString
```

<a id="sym-157424"></a>

## FVersion::operator =

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 19 · function

```
void FVersion::operator =(const FString & VersionString)
```

AST · строки 19–27

```
21 Объявляет — TArray<FString> Output;
22 Вызывает VersionString.ParseIntoArray(Output, TEXT("."))
23 Перебор — for (const FString& Item : Output)
25   Вызывает Versions.Add(FCString::Atoi(*Item))
```

<a id="sym-157425"></a>

## FVersion::Major

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 29 · function

```
int32 FVersion::Major() const
```

AST · строки 29–36

```
31 Если (Versions.Num() >= 1)
33   Возвращает Versions[0]
35 Возвращает INVALID_VERSION
```

<a id="sym-157426"></a>

## FVersion::Minor

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 38 · function

```
int32 FVersion::Minor() const
```

AST · строки 38–45

```
40 Если (Versions.Num() >= 2)
42   Возвращает Versions[1]
44 Возвращает INVALID_VERSION
```

<a id="sym-157427"></a>

## FVersion::Patch

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 47 · function

```
int32 FVersion::Patch() const
```

AST · строки 47–54

```
49 Если (Versions.Num() >= 3)
51   Возвращает Versions[2]
53 Возвращает INVALID_VERSION
```

<a id="sym-157428"></a>

## FVersion::operator <

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 56 · function

```
bool FVersion::operator <(const FVersion & rhs) const
```

AST · строки 56–69

```
58 Объявляет — TArray<int32>::SizeType LeftSize = Versions.Num();
59 Объявляет — TArray<int32>::SizeType RightSize = rhs.Versions.Num();
60 Объявляет — const TArray<int32>::SizeType Size = (LeftSize >= RightSize) ? RightSize : LeftSize;
61 Цикл — for(TArray<int32>::SizeType Index = 0; Index < Size; Index++)
63   Объявляет — const int32 LeftElement = Versions[Index];
64   Объявляет — const int32 RightElement = rhs.Versions[Index];
65   Если (LeftElement < RightElement)
65     Возвращает true
66   Если (LeftElement > RightElement)
66     Возвращает false
68 Возвращает LeftSize < RightSize
```

<a id="sym-157429"></a>

## FVersion::operator ==

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 71 · function

```
bool FVersion::operator ==(const FVersion & rhs) const
```

AST · строки 71–74

```
73 Возвращает !(*this < rhs) && !(rhs < *this)
```

<a id="sym-157430"></a>

## FVersion::operator !=

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 76 · function

```
bool FVersion::operator !=(const FVersion & rhs) const
```

AST · строки 76–79

```
78 Возвращает (*this < rhs) || (rhs < *this)
```

<a id="sym-157431"></a>

## FVersion::ToString

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 81 · function

```
FString FVersion::ToString() const
```

AST · строки 81–84

```
83 Возвращает FString::JoinBy(Versions, TEXT("."), [](int32 Item)-> FString { return FString::FromInt(Item); })
```

<a id="sym-157432"></a>

## FVersion::ToString::__anonff20d64e0102

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 83 · function

```
FString FVersion::ToString::__anonff20d64e0102(int32 Item)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает FString::FromInt(Item)
```

<a id="sym-157433"></a>

## FInstallInfo::FInstallInfo

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 112 · prototype

```
FInstallInfo::FInstallInfo()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-157434"></a>

## FInstallInfo::operator <

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 114 · function

```
bool FInstallInfo::operator <(const FInstallInfo & InstallInfo) const
```

Результат определяет оператор < для левого операнда Version и правого операнда InstallInfo.Version.

AST · строки 114–117

```
116 Возвращает Version < InstallInfo.Version
```

<a id="sym-157435"></a>

## FInstallInfo::operator ==

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 119 · function

```
bool FInstallInfo::operator ==(const FInstallInfo & InstallInfo) const
```

AST · строки 119–128

```
121 Объявляет — FString LocalPath = Path;
122 Объявляет — FString InputPath = InstallInfo.Path;
123 Вызывает LocalPath.ReplaceInline(TEXT("\\\\"), TEXT("/"), ESearchCase::CaseSensitive)
124 Вызывает FPaths::NormalizeFilename(LocalPath)
125 Вызывает InputPath.ReplaceInline(TEXT("\\\\"), TEXT("/"), ESearchCase::CaseSensitive)
126 Вызывает FPaths::NormalizeFilename(InputPath)
127 Возвращает !(*this < InstallInfo) && !(InstallInfo < *this) && (LocalPath == InputPath)
```

<a id="sym-157436"></a>

## GetTypeHash

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 130 · function

```
uint32 GetTypeHash(const FInstallInfo & InstallInfo)
```

AST · строки 130–136

```
132 Объявляет — FString LocalPath = InstallInfo.Path;
133 Вызывает LocalPath.ReplaceInline(TEXT("\\\\"), TEXT("/"), ESearchCase::CaseSensitive)
134 Вызывает FPaths::NormalizeFilename(LocalPath)
135 Возвращает GetTypeHash(LocalPath)
```

<a id="sym-157437"></a>

## FRiderPathLocator::GetInstallInfoFromRiderPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 144 · prototype

```
TOptional<FInstallInfo> FRiderPathLocator::GetInstallInfoFromRiderPath(const FString & Path,FInstallInfo::EInstallType InstallType)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0158.md#sym-157409) · [вариант 2](symbols-0158.md#sym-157415) · [вариант 3](symbols-0158.md#sym-157455)

Комментарий исходника

```
Platform specific implementation
```

<a id="sym-157438"></a>

## FRiderPathLocator::DirectoryExistsAndNonEmpty

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 145 · prototype

```
bool FRiderPathLocator::DirectoryExistsAndNonEmpty(const FString & Path)
```

[Разбор связанной реализации](symbols-0158.md#sym-157401)

<a id="sym-157439"></a>

## FRiderPathLocator::CollectAllPaths

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 146 · prototype

```
TSet<FInstallInfo> FRiderPathLocator::CollectAllPaths()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0158.md#sym-157414) · [вариант 2](symbols-0158.md#sym-157420) · [вариант 3](symbols-0158.md#sym-157456)

<a id="sym-157440"></a>

## FRiderPathLocator::ParseProductInfoJson

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 148 · prototype

```
void FRiderPathLocator::ParseProductInfoJson(FInstallInfo & Info,const FString & ProductInfoJsonPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157406)

<a id="sym-157441"></a>

## FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 149 · prototype

```
FString FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0158.md#sym-157408) · [вариант 2](symbols-0158.md#sym-157419) · [вариант 3](symbols-0158.md#sym-157449)

<a id="sym-157442"></a>

## FRiderPathLocator::GetInstallInfosFromToolbox

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 150 · prototype

```
TArray<FInstallInfo> FRiderPathLocator::GetInstallInfosFromToolbox(const FString & ToolboxPath,const FString & Pattern)
```

[Разбор связанной реализации](symbols-0158.md#sym-157402)

<a id="sym-157443"></a>

## FRiderPathLocator::GetInstallInfosFromResourceFile

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 151 · prototype

```
TArray<FInstallInfo> FRiderPathLocator::GetInstallInfosFromResourceFile()
```

[Разбор связанной реализации](symbols-0158.md#sym-157407)

<a id="sym-157444"></a>

## FRiderPathLocator::GetInstallInfos

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 152 · prototype

```
TArray<FInstallInfo> FRiderPathLocator::GetInstallInfos(const FString & ToolboxRiderRootPath,const FString & Pattern,FInstallInfo::EInstallType InstallType)
```

[Разбор связанной реализации](symbols-0158.md#sym-157405)

<a id="sym-157445"></a>

## FRiderPathLocator::GetHistoryJsonPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 153 · prototype

```
FString FRiderPathLocator::GetHistoryJsonPath(const FString & RiderPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157404)

<a id="sym-157446"></a>

## FRiderPathLocator::GetLastBuildVersion

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/RiderPathLocator.h, строка 154 · prototype

```
FVersion FRiderPathLocator::GetLastBuildVersion(const FString & HistoryJsonPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157403)

<a id="sym-157447"></a>

## GetToolboxPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 19 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FString GetToolboxPath()
```

AST · строки 19–31

```
21 Объявляет — TArray<FInstallInfo> Result;
22 Ветка препроцессора — #if ENGINE_MAJOR_VERSION == 4 && ENGINE_MINOR_VERSION <= 20
23   Объявляет — TCHAR CHomePath[4096];
24   Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"), CHomePath, ARRAY_COUNT(CHomePath))
25   Объявляет — const FString LocalAppData = CHomePath;
26   Ветка препроцессора — #else
27     Объявляет — const FString LocalAppData = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
30 Возвращает FPaths::Combine(LocalAppData, TEXT("JetBrains"), TEXT("Toolbox"))
```

<a id="sym-157448"></a>

## GetToolboxPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 33 · function

```
FString GetToolboxPath(const Windows::HKEY RootKey,const FString & RegistryKey)
```

AST · строки 33–46

```
35 Объявляет — FString ToolboxBinPath;
37 Если (!FWindowsPlatformMisc::QueryRegKey(RootKey, *RegistryKey, TEXT(""), ToolboxBinPath))
37   Возвращает {}
39 Вызывает FPaths::NormalizeDirectoryName(ToolboxBinPath)
40 Объявляет — const FString PatternString(TEXT("(.*)(?:\\\\|/)bin"));
41 Объявляет — const FRegexPattern Pattern(PatternString);
42 Объявляет — FRegexMatcher ToolboxPathMatcher(Pattern, ToolboxBinPath);
43 Если (!ToolboxPathMatcher.FindNext())
43   Возвращает {}
45 Возвращает ToolboxPathMatcher.GetCaptureGroup(1)
```

<a id="sym-157449"></a>

## FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 48 · function

```
FString FRiderPathLocator::GetDefaultIDEInstallLocationForToolboxV2()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 48–52

```
50 Объявляет — const FString LocalAppData = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
51 Возвращает FPaths::Combine(LocalAppData, TEXT("Programs"))
```

<a id="sym-157450"></a>

## EnumerateRegistryKeys

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 54 · function

```
bool EnumerateRegistryKeys(HKEY Key,TArray<FString> & OutNames)
```

AST · строки 54–75

```
56 Цикл — for (DWORD Index = 0;; Index++)
58   Объявляет — TCHAR KeyName[256];
59   Объявляет — DWORD KeyNameLength = sizeof(KeyName) / sizeof(KeyName[0]);
61   Объявляет — const LONG Result = RegEnumKeyEx(Key, Index, KeyName, &KeyNameLength, nullptr, nullptr, nullptr, nullptr);
62   Если (Result == ERROR_NO_MORE_ITEMS)
64     Выходит из ближайшего цикла или switch — break;
67   Если (Result != ERROR_SUCCESS)
69     Возвращает false
72   Вызывает OutNames.Add(KeyName)
74 Возвращает true
```

<a id="sym-157451"></a>

## EnumerateRegistryValues

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 77 · function

```
bool EnumerateRegistryValues(HKEY Key,TArray<FString> & OutNames)
```

AST · строки 77–100

```
79 Цикл — for (DWORD Index = 0;; Index++)
82   Объявляет — wchar_t ValueName[256];
83   Объявляет — DWORD ValueNameLength = sizeof(ValueName) / sizeof(ValueName[0]);
85   Объявляет — const LONG Result = RegEnumValue(Key, Index, ValueName, &ValueNameLength, nullptr, nullptr, nullptr, nullptr);
86   Если (Result == ERROR_NO_MORE_ITEMS)
88     Выходит из ближайшего цикла или switch — break;
91   Если (Result != ERROR_SUCCESS)
93     Возвращает false
97   Вызывает OutNames.Add(ValueName)
99 Возвращает true
```

<a id="sym-157452"></a>

## GetStringRegKey

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 102 · function

```
LONG GetStringRegKey(const HKEY Key,const FString & ValueName,FString & Value)
```

AST · строки 102–112

```
104 Объявляет — WCHAR Buffer[512];
105 Объявляет — DWORD BufferSize = sizeof(Buffer);
106 Объявляет — const ULONG Result = RegQueryValueExW(Key, *ValueName, nullptr, nullptr, reinterpret_cast<LPBYTE>(Buffer), &BufferSize);
107 Если (Result == ERROR_SUCCESS)
109   Записывает в Value значение Buffer
111 Возвращает Result
```

<a id="sym-157453"></a>

## CollectPathsFromRegistry

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 113 · function

```
TArray<FInstallInfo> CollectPathsFromRegistry(const Windows::HKEY RootKey,const FString & RegistryKey)
```

AST · строки 113–150

```
115 Объявляет — TArray<FInstallInfo> InstallInfos;
116 Объявляет — HKEY Key;
117 Объявляет — const LONG Result = RegOpenKeyEx(RootKey, *RegistryKey, 0, KEY_READ, &Key);
118 Если (Result != ERROR_SUCCESS)
118   Возвращает InstallInfos
120 Объявляет — TArray<FString> Keys;
121 Если (!EnumerateRegistryKeys(Key, Keys))
121   Возвращает InstallInfos
123 Перебор — for (const FString& key : Keys)
125   Если (!key.Contains(TEXT("Rider")))
125     Переходит к следующей итерации — continue;
127   Объявляет — HKEY SubKey;
128   Объявляет — const LONG SubResult = RegOpenKeyEx(Key, *key, 0, KEY_READ, &SubKey);
129   Если (SubResult != ERROR_SUCCESS)
129     Переходит к следующей итерации — continue;
131   Объявляет — TArray<FString> Values;
132   Если (!EnumerateRegistryValues(SubKey, Values))
132     Переходит к следующей итерации — continue;
134   Перебор — for (const auto& Value : Values)
136     Если (Value != TEXT("InstallLocation"))
136       Переходит к следующей итерации — continue;
137     Объявляет — FString InstallLocation;
138     Если (GetStringRegKey(SubKey, Value, InstallLocation) != ERROR_SUCCESS)
138       Переходит к следующей итерации — continue;
140     Объявляет — const FString ExePath = FPaths::Combine(InstallLocation, TEXT("bin"), TEXT("rider64.exe"));
141     Объявляет — TOptional<FInstallInfo> InstallInfo = FRiderPathLocator::GetInstallInfoFromRiderPath(ExePath, FInstallInfo::EInstallType::Installed);
142     Если (InstallInfo.IsSet())
144       Вызывает InstallInfos.Add(InstallInfo.GetValue())
149 Возвращает InstallInfos
```

<a id="sym-157454"></a>

## CollectDotUltimatePathsFromRegistry

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 152 · function

```
TArray<FInstallInfo> CollectDotUltimatePathsFromRegistry(const Windows::HKEY RootKey,const FString & RegistryKey)
```

AST · строки 152–188

```
154 Объявляет — TArray<FInstallInfo> InstallInfos;
155 Объявляет — HKEY Key;
156 Объявляет — const LONG Result = RegOpenKeyEx(RootKey, *RegistryKey, 0, KEY_READ, &Key);
157 Если (Result != ERROR_SUCCESS)
157   Возвращает InstallInfos
159 Объявляет — TArray<FString> Keys;
160 Если (!EnumerateRegistryKeys(Key, Keys))
160   Возвращает InstallInfos
162 Перебор — for (const FString& key : Keys)
164   Объявляет — HKEY SubKey;
165   Объявляет — const LONG SubResult = RegOpenKeyEx(Key, *key, 0, KEY_READ, &SubKey);
166   Если (SubResult != ERROR_SUCCESS)
166     Переходит к следующей итерации — continue;
168   Объявляет — TArray<FString> Values;
169   Если (!EnumerateRegistryValues(SubKey, Values))
169     Переходит к следующей итерации — continue;
171   Перебор — for (const auto& Value : Values)
173     Если (Value != TEXT("InstallDir"))
173       Переходит к следующей итерации — continue;
175     Объявляет — FString InstallLocation;
176     Если (GetStringRegKey(SubKey, Value, InstallLocation) != ERROR_SUCCESS)
176       Переходит к следующей итерации — continue;
178     Объявляет — const FString ExePath = FPaths::Combine(InstallLocation, TEXT("bin"), TEXT("rider64.exe"));
179     Объявляет — TOptional<FInstallInfo> InstallInfo = FRiderPathLocator::GetInstallInfoFromRiderPath(ExePath, FInstallInfo::EInstallType::Installed);
180     Если (InstallInfo.IsSet())
182       Вызывает InstallInfos.Add(InstallInfo.GetValue())
187 Возвращает InstallInfos
```

<a id="sym-157455"></a>

## FRiderPathLocator::GetInstallInfoFromRiderPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 190 · function

```
TOptional<FInstallInfo> FRiderPathLocator::GetInstallInfoFromRiderPath(const FString & Path,FInstallInfo::EInstallType InstallType)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 190–229

```
192 Если (!FPaths::FileExists(Path))
194   Возвращает {}
197 Объявляет — const FString PatternString(TEXT("(.*)(?:\\\\|/)bin"));
198 Объявляет — const FRegexPattern Pattern(PatternString);
199 Объявляет — FRegexMatcher RiderPathMatcher(Pattern, Path);
200 Если (!RiderPathMatcher.FindNext())
202   Возвращает {}
205 Объявляет — const FString RiderDir = RiderPathMatcher.GetCaptureGroup(1);
206 Объявляет — const FString RiderCppPluginPath = FPaths::Combine(RiderDir, TEXT("plugins"), TEXT("rider-cpp"));
207 Если (!DirectoryExistsAndNonEmpty(RiderCppPluginPath))
209   Возвращает {}
212 Объявляет — FInstallInfo Info;
213 Записывает в Info.Path значение Path
214 Записывает в Info.InstallType значение InstallType
215 Объявляет — const FString ProductInfoJsonPath = FPaths::Combine(RiderDir, TEXT("product-info.json"));
216 Если (FPaths::FileExists(ProductInfoJsonPath))
218   Вызывает ParseProductInfoJson(Info, ProductInfoJsonPath)
220 Если (!Info.Version.IsInitialized())
222   Записывает в Info.Version значение FPaths::GetBaseFilename(RiderDir)
223   Если (Info.Version.Major() >= 221)
225     Записывает в Info.SupportUprojectState значение FInstallInfo::ESupportUproject::Release
228 Возвращает Info
```

<a id="sym-157456"></a>

## FRiderPathLocator::CollectAllPaths

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderPathLocator/Win/RiderPathLocatorWin.cpp, строка 231 · function

```
TSet<FInstallInfo> FRiderPathLocator::CollectAllPaths()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 231–249

```
233 Объявляет — TSet<FInstallInfo> InstallInfos;
234 Вызывает InstallInfos.Append(CollectPathsFromRegistry(HKEY_CURRENT_USER, TEXT("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall")))
235 Вызывает InstallInfos.Append(CollectPathsFromRegistry(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall")))
236 Вызывает InstallInfos.Append(CollectPathsFromRegistry(HKEY_CURRENT_USER, TEXT("SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall")))
237 Вызывает InstallInfos.Append(CollectPathsFromRegistry(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall")))
238 Вызывает InstallInfos.Append(CollectDotUltimatePathsFromRegistry(HKEY_CURRENT_USER, TEXT("SOFTWARE\\JetBrains\\Rider")))
239 Вызывает InstallInfos.Append(CollectDotUltimatePathsFromRegistry(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\JetBrains\\Rider")))
240 Вызывает InstallInfos.Append(CollectDotUltimatePathsFromRegistry(HKEY_CURRENT_USER, TEXT("SOFTWARE\\WOW6432Node\\JetBrains\\Rider")))
241 Вызывает InstallInfos.Append(CollectDotUltimatePathsFromRegistry(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\WOW6432Node\\JetBrains\\Rider")))
242 Вызывает InstallInfos.Append(GetInstallInfosFromToolbox(GetToolboxPath(), "rider64.exe"))
243 Вызывает InstallInfos.Append(GetInstallInfosFromToolbox(GetToolboxPath(HKEY_CURRENT_USER, TEXT("Software\\JetBrains\\Toolbox\\")), "rider64.exe"))
244 Вызывает InstallInfos.Append(GetInstallInfosFromToolbox(GetToolboxPath(HKEY_LOCAL_MACHINE, TEXT("Software\\JetBrains\\Toolbox\\")), "rider64.exe"))
245 Вызывает InstallInfos.Append(GetInstallInfosFromToolbox(GetToolboxPath(HKEY_CURRENT_USER, TEXT("Software\\JetBrains s.r.o.\\JetBrainsToolbox\\")), "rider64.exe"))
246 Вызывает InstallInfos.Append(GetInstallInfosFromToolbox(GetToolboxPath(HKEY_LOCAL_MACHINE, TEXT("Software\\JetBrains s.r.o.\\JetBrainsToolbox\\")), "rider64.exe"))
247 Вызывает InstallInfos.Append(GetInstallInfosFromResourceFile())
248 Возвращает InstallInfos
```

<a id="sym-157457"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRiderAccessor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-157458"></a>

## RSCA::ResolvePathToFile

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 30 · function

```
TOptional<FString> RSCA::ResolvePathToFile(const FString & FullPath)
```

AST · строки 30–57

```
32 Объявляет — FString Path = FullPath;
33 Если (FPaths::IsRelative(Path))
34   Записывает в Path значение FPaths::ConvertRelativePathToFull(Path)
36 Если (!FPaths::FileExists(Path))
38   Объявляет — static const TArray<FString> SubDirs = { "/Engine/Source/", "/Engine/Plugins/" };
43   Объявляет — FString EngineRootDir = FPaths::RootDir();
44   Вызывает FPaths::NormalizeFilename(Path)
45   Объявляет — int32 Index = INDEX_NONE;
46   Перебор — for (const FString& SubDir : SubDirs)
48     Записывает в Index значение Path.Find(SubDir)
49     Если (Index != INDEX_NONE)
49       Выходит из ближайшего цикла или switch — break;
51   Если (Index == INDEX_NONE)
51     Возвращает {}
53   Записывает в Path значение EngineRootDir.Append(Path.RightChop(Index))
54   Если (!FPaths::FileExists(Path))
54     Возвращает {}
56 Возвращает {Path}
```

<a id="sym-157459"></a>

## RSCA::processIsTranslated

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 66 · function

```
int RSCA::processIsTranslated()
```

AST · строки 66–76

```
67 Объявляет — int ret = 0;
68 Объявляет — size_t size = sizeof(ret);
69 Если (sysctlbyname("sysctl.proc_translated", &ret, &size, NULL, 0) == -1)
71   Если (errno == ENOENT)
72     Возвращает 0
73   Возвращает -1
75 Возвращает ret
```

<a id="sym-157460"></a>

## RSCA::GetPlatformAppAndArgs

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 79 · function

```
FCommandLineInfo RSCA::GetPlatformAppAndArgs(const FString & App,const FString & Args)
```

AST · строки 79–92

```
81 Объявляет — FCommandLineInfo info;
82 Записывает в info.App значение App
83 Записывает в info.Args значение Args
84 Ветка препроцессора — #if PLATFORM_MAC
85   Если (processIsTranslated() == 1)
87     Записывает в info.App значение TEXT("/usr/bin/arch")
88     Записывает в info.Args значение FString::Printf(TEXT("-arm64 \"%s\" %s"), *App, *Args)
91 Возвращает info
```

<a id="sym-157461"></a>

## RSCA::CheckExecutable

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 94 · function

```
bool RSCA::CheckExecutable(const FString & App)
```

AST · строки 94–107

```
96 Если (FPaths::FileExists(App) || FPaths::DirectoryExists(App))
98   Возвращает true
101 Объявляет — FNotificationInfo Info( FText::Format(LOCTEXT("CodeAccessorAppDoesntExist", "{0} doesn't exist"), FText::FromString(App)) );
102 Записывает в Info.bFireAndForget значение true
104 Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
106 Возвращает false
```

<a id="sym-157462"></a>

## RSCA::OpenRider

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 109 · function

```
bool RSCA::OpenRider(const FString & ExecutablePath,const FString & Params,const FString & ErrorMessage)
```

AST · строки 109–125

```
111 Объявляет — const FCommandLineInfo PlatformAppAndArgs = GetPlatformAppAndArgs(ExecutablePath, Params);
112 Если (!CheckExecutable(PlatformAppAndArgs.App))
114   Возвращает false
116 Объявляет — FProcHandle Proc = FPlatformProcess::CreateProc(*PlatformAppAndArgs.App, *PlatformAppAndArgs.Args, true, true, false, nullptr, 0, nullptr, nullptr);
118 Объявляет — const bool bResult = Proc.IsValid();
119 Если (!bResult)
121   Вызывает UE_LOGF(LogRiderAccessor, Warning, "%ls", *ErrorMessage)
122   Вызывает FPlatformProcess::CloseProc(Proc)
124 Возвращает bResult
```

<a id="sym-157463"></a>

## FRiderSourceCodeAccessor::RefreshAvailability

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 129 · function

```
void FRiderSourceCodeAccessor::RefreshAvailability()
```

AST · строки 129–133

```
132 Записывает в bHasRiderInstalled значение !ExecutablePath.IsEmpty() && FPaths::FileExists(ExecutablePath)
```

<a id="sym-157464"></a>

## FRiderSourceCodeAccessor::AddSourceFiles

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 135 · function

```
bool FRiderSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

AST · строки 135–142

```
138 Если (Model == EProjectModel::Uproject)
138   Возвращает true
141 Возвращает false
```

<a id="sym-157465"></a>

## FRiderSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 144 · function

```
bool FRiderSourceCodeAccessor::CanAccessSourceCode() const
```

AST · строки 144–147

```
146 Возвращает bHasRiderInstalled
```

<a id="sym-157466"></a>

## FRiderSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 149 · function

```
bool FRiderSourceCodeAccessor::DoesSolutionExist() const
```

AST · строки 149–153

```
151 Вызывает CachePathToSolution()
152 Возвращает FPaths::FileExists(CachedSolutionPath)
```

<a id="sym-157467"></a>

## FRiderSourceCodeAccessor::GetDescriptionText

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 155 · function

```
FText FRiderSourceCodeAccessor::GetDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "RiderDisplayDesc", "Open source code files in Rider". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает LOCTEXT("RiderDisplayDesc", "Open source code files in Rider")
```

<a id="sym-157468"></a>

## FRiderSourceCodeAccessor::GetFName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 160 · function

```
FName FRiderSourceCodeAccessor::GetFName() const
```

AST · строки 160–163

```
162 Возвращает RiderName
```

<a id="sym-157469"></a>

## FRiderSourceCodeAccessor::GetNameText

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 165 · function

```
FText FRiderSourceCodeAccessor::GetNameText() const
```

Возвращает результат FText::FromName с аргументами RiderName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FText::FromName(RiderName)
```

<a id="sym-157470"></a>

## FRiderSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 170 · function

```
bool FRiderSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32)
```

AST · строки 170–191

```
172 Если (!bHasRiderInstalled)
172   Возвращает false
173 Объявляет — TOptional<FString> OptionalSolutionPath = GetSolutionPath();
174 Если (!OptionalSolutionPath.IsSet())
174   Возвращает false
176 Объявляет — FString SolutionPath = OptionalSolutionPath.GetValue();
177 Если (FPaths::IsRelative(SolutionPath))
178   Записывает в SolutionPath значение FPaths::ConvertRelativePathToFull(SolutionPath)
180 Объявляет — const TOptional<FString> OptionalPath = RSCA::ResolvePathToFile(FullPath);
181 Если (!OptionalPath.IsSet())
181   Возвращает false
183 Объявляет — const FString Path = OptionalPath.GetValue();
184 Объявляет — const FString Params = FString::Printf(TEXT("\"%s\" --line %d \"%s\""), *SolutionPath, LineNumber, *Path);
185 Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Opening file (%s) at a line (%d) failed."), *Path, LineNumber);
187 Возвращает HandleOpeningRider([this, &Params, &ErrorMessage]() -> bool { return RSCA::OpenRider(ExecutablePath, Params, ErrorMessage); })
```

<a id="sym-157471"></a>

## FRiderSourceCodeAccessor::OpenFileAtLine::__anonf59adec10102

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 188 · function

```
bool FRiderSourceCodeAccessor::OpenFileAtLine::__anonf59adec10102()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this, &Params, &ErrorMessage]
189 Возвращает RSCA::OpenRider(ExecutablePath, Params, ErrorMessage)
```

<a id="sym-157472"></a>

## FRiderSourceCodeAccessor::OpenSolution

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 193 · function

```
bool FRiderSourceCodeAccessor::OpenSolution()
```

AST · строки 193–210

```
195 Если (!bHasRiderInstalled)
195   Возвращает false
197 Объявляет — TOptional<FString> OptionalSolutionPath = GetSolutionPath();
198 Если (!OptionalSolutionPath.IsSet())
198   Возвращает false
200 Объявляет — const FString SolutionPath = OptionalSolutionPath.GetValue();
202 Объявляет — const FString FullPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*SolutionPath);
203 Объявляет — const FString Params = FString::Printf(TEXT("\"%s\""), *FullPath);
204 Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Opening solution (%s) failed."), *FullPath);
206 Возвращает HandleOpeningRider([this, &Params, &ErrorMessage]()->bool { return RSCA::OpenRider(ExecutablePath, Params, ErrorMessage); })
```

<a id="sym-157473"></a>

## FRiderSourceCodeAccessor::OpenSolution::__anonf59adec10202

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 207 · function

```
bool FRiderSourceCodeAccessor::OpenSolution::__anonf59adec10202()
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [this, &Params, &ErrorMessage]
208 Возвращает RSCA::OpenRider(ExecutablePath, Params, ErrorMessage)
```

<a id="sym-157474"></a>

## FRiderSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 211 · function

```
bool FRiderSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

AST · строки 211–227

```
213 Если (!bHasRiderInstalled)
213   Возвращает false
215 Объявляет — FString CorrectSolutionPath = InSolutionPath;
216 Если (!CorrectSolutionPath.EndsWith(".sln"))
218   Обновляет CorrectSolutionPath операцией += с ".sln"
220 Объявляет — const FString Params = FString::Printf(TEXT("\"%s\""), *CorrectSolutionPath);
221 Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Opening the project file (%s) failed."), *CorrectSolutionPath);
223 Возвращает HandleOpeningRider([this, &Params, &ErrorMessage]()->bool { return RSCA::OpenRider(ExecutablePath, Params, ErrorMessage); })
```

<a id="sym-157475"></a>

## FRiderSourceCodeAccessor::OpenSolutionAtPath::__anonf59adec10302

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 224 · function

```
bool FRiderSourceCodeAccessor::OpenSolutionAtPath::__anonf59adec10302()
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this, &Params, &ErrorMessage]
225 Возвращает RSCA::OpenRider(ExecutablePath, Params, ErrorMessage)
```

<a id="sym-157476"></a>

## FRiderSourceCodeAccessor::HandleOpeningRider

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 229 · function

```
bool FRiderSourceCodeAccessor::HandleOpeningRider(const TFunction<bool ()> Callback) const
```

AST · строки 229–236

```
231 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>(TEXT("SourceCodeAccess"));
232 Вызывает SourceCodeAccessModule.OnLaunchingCodeAccessor().Broadcast()
233 Объявляет — const bool bResult = Callback();
234 Вызывает SourceCodeAccessModule.OnDoneLaunchingCodeAccessor().Broadcast(bResult)
235 Возвращает bResult
```

<a id="sym-157477"></a>

## FRiderSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 238 · function

```
bool FRiderSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

AST · строки 238–265

```
240 Если (!bHasRiderInstalled)
240   Возвращает false
242 Объявляет — TOptional<FString> OptionalSolutionPath = GetSolutionPath();
243 Если (!OptionalSolutionPath.IsSet())
243   Возвращает false
245 Объявляет — FString SolutionPath = OptionalSolutionPath.GetValue();
247 Если (FPaths::IsRelative(SolutionPath))
248   Записывает в SolutionPath значение FPaths::ConvertRelativePathToFull(SolutionPath)
250 Объявляет — FString FilePaths = "";
251 Перебор — for (const FString & FullPath : AbsoluteSourcePaths)
252   Объявляет — const TOptional<FString> OptionalPath = RSCA::ResolvePathToFile(FullPath);
253   Если (!OptionalPath.IsSet())
253     Возвращает false
254   Объявляет — const FString Path = OptionalPath.GetValue();
255   Обновляет FilePaths операцией += с FString::Printf(TEXT("\"%s\" "), *Path)
258 Объявляет — const FString Params = FString::Printf(TEXT("\"%s\" %s"), *SolutionPath, *FilePaths);
259 Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Opening files (%s) failed."), *FilePaths);
261 Возвращает HandleOpeningRider([this, &Params, &ErrorMessage]()->bool { return RSCA::OpenRider(ExecutablePath, Params, ErrorMessage); })
```

<a id="sym-157478"></a>

## FRiderSourceCodeAccessor::OpenSourceFiles::__anonf59adec10402

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 262 · function

```
bool FRiderSourceCodeAccessor::OpenSourceFiles::__anonf59adec10402()
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [this, &Params, &ErrorMessage]
263 Возвращает RSCA::OpenRider(ExecutablePath, Params, ErrorMessage)
```

<a id="sym-157479"></a>

## FRiderSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 267 · function

```
bool FRiderSourceCodeAccessor::SaveAllOpenDocuments() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–270

```
269 Возвращает false
```

<a id="sym-157480"></a>

## FRiderSourceCodeAccessor::GetOpenIconName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 272 · function

```
FName FRiderSourceCodeAccessor::GetOpenIconName() const
```

AST · строки 272–275

```
274 Возвращает FRiderSourceCodeAccessStyleSet::RiderIconName
```

<a id="sym-157481"></a>

## FRiderSourceCodeAccessor::GetRefreshIconName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 277 · function

```
FName FRiderSourceCodeAccessor::GetRefreshIconName() const
```

AST · строки 277–280

```
279 Возвращает FRiderSourceCodeAccessStyleSet::RiderRefreshIconName
```

<a id="sym-157482"></a>

## FRiderSourceCodeAccessor::GetStyleSet

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 282 · function

```
FName FRiderSourceCodeAccessor::GetStyleSet() const
```

AST · строки 282–285

```
284 Возвращает FRiderSourceCodeAccessStyleSet::StyleName
```

<a id="sym-157483"></a>

## FRiderSourceCodeAccessor::Init

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 287 · function

```
void FRiderSourceCodeAccessor::Init(const FInstallInfo & Info,EProjectModel ProjectModel,EAccessType Type)
```

AST · строки 287–318

```
289 Записывает в Model значение ProjectModel
290 Записывает в ExecutablePath значение Info.Path
291 Объявляет — FString SuffixText = "";
292 Выбор ветви — switch (Info.InstallType)
293   Ветка FInstallInfo::EInstallType::Installed
293     Записывает в SuffixText значение TEXT("(installed)")
293     Выходит из ближайшего цикла или switch — break;
294   Ветка FInstallInfo::EInstallType::Toolbox
294     Записывает в SuffixText значение TEXT("(toolbox)")
294     Выходит из ближайшего цикла или switch — break;
295   Ветка FInstallInfo::EInstallType::Custom
295     Записывает в SuffixText значение TEXT("(custom)")
295     Выходит из ближайшего цикла или switch — break;
296   Ветка default
296     Операция — ;
298 Объявляет — FString UprojectSuffix = "";
299 Если (ProjectModel == EProjectModel::Uproject)
301   Обновляет UprojectSuffix операцией += с " Uproject"
302   Если (Info.SupportUprojectState == FInstallInfo::ESupportUproject::Beta)
303     Обновляет UprojectSuffix операцией += с " (experimental)"
305 Объявляет — FString NewName;
306 Если (Type == EAccessType::Direct)
308   Записывает в NewName значение *FString::Format(TEXT("Rider {0} {1}{2}"), { Info.Version.ToString(), SuffixText, UprojectSuffix })
310 Иначе
312   Записывает в NewName значение *FString::Format(TEXT("Rider{0}"), { UprojectSuffix })
315 Записывает в RiderName значение *NewName
317 Вызывает RefreshAvailability()
```

<a id="sym-157484"></a>

## FRiderSourceCodeAccessor::CachePathToUproject

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 321 · function

```
void FRiderSourceCodeAccessor::CachePathToUproject() const
```

AST · строки 321–324

```
323 Записывает в CachedSolutionPath значение FPaths::GetProjectFilePath()
```

<a id="sym-157485"></a>

## FRiderSourceCodeAccessor::CachePathToSln

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 326 · function

```
void FRiderSourceCodeAccessor::CachePathToSln() const
```

AST · строки 326–360

```
328 Если (CachedSolutionPathOverride.Len() > 0)
330   Записывает в CachedSolutionPath значение CachedSolutionPathOverride + TEXT(".sln")
332 Иначе
334   Записывает в CachedSolutionPath значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
336   Если (!FUProjectDictionary(FPaths::RootDir()).IsForeignProject(CachedSolutionPath))
338     Объявляет — FString PrimaryProjectName;
339     Если (!FFileHelper::LoadFileToString(PrimaryProjectName, *(FPaths::EngineIntermediateDir() / TEXT("ProjectFiles/PrimaryProjectName.txt"))))
341       Записывает в PrimaryProjectName значение "UE5"
343     Записывает в CachedSolutionPath значение FPaths::Combine(FPaths::RootDir(), PrimaryProjectName + TEXT(".sln"))
345   Иначе
347     Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
349     Если (CurrentProject == nullptr || CurrentProject->Modules.Num() == 0)
351       Записывает в CachedSolutionPath значение TEXT("")
353     Иначе
355       Объявляет — const FString BaseName = FApp::HasProjectName() ? FApp::GetProjectName() : FPaths::GetBaseFilename(CachedSolutionPath);
356       Записывает в CachedSolutionPath значение FPaths::Combine(CachedSolutionPath, BaseName + TEXT(".sln"))
```

<a id="sym-157486"></a>

## FRiderSourceCodeAccessor::CachePathToSolution

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 362 · function

```
void FRiderSourceCodeAccessor::CachePathToSolution() const
```

AST · строки 362–375

```
364 Если (IsInGameThread())
366   Если (Model == EProjectModel::Sln)
368     Вызывает CachePathToSln()
370   Иначе
370     Если (Model == EProjectModel::Uproject)
372       Вызывает CachePathToUproject()
```

<a id="sym-157487"></a>

## FRiderSourceCodeAccessor::TryGenerateSlnFile

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 377 · function

```
bool FRiderSourceCodeAccessor::TryGenerateSlnFile() const
```

AST · строки 377–396

```
379 Ветка препроцессора — #if WITH_EDITOR
380   Объявляет — const FText Message = LOCTEXT("RSCA_AskGenerateSolutionFile", "Project file is not available.\nGenerate project file?");
381   Если (FMessageDialog::Open(EAppMsgType::YesNo, Message) == EAppReturnType::No)
383     Возвращает false
386   Объявляет — FText FailReason, FailLog;
387   Если (!FGameProjectGenerationModule::Get().UpdateCodeProject(FailReason, FailLog))
389     Вызывает SOutputLogDialog::Open(LOCTEXT("RSCA_GenerateSolutionFile", "Generating Project"), FailReason, FailLog, FText::GetEmpty())
390     Возвращает false
392   Возвращает true
393   Ветка препроцессора — #else
394     Возвращает false
```

<a id="sym-157488"></a>

## FRiderSourceCodeAccessor::TryGenerateSolutionFile

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 398 · function

```
bool FRiderSourceCodeAccessor::TryGenerateSolutionFile() const
```

AST · строки 398–406

```
400 Если (Model == EProjectModel::Sln)
401   Возвращает TryGenerateSlnFile()
403 Если (Model == EProjectModel::Uproject)
404   Возвращает true
405 Возвращает false
```

<a id="sym-157489"></a>

## FRiderSourceCodeAccessor::GetSolutionPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.cpp, строка 408 · function

```
TOptional<FString> FRiderSourceCodeAccessor::GetSolutionPath() const
```

AST · строки 408–423

```
410 Объявляет — FScopeLock Lock(&CachedSolutionPathCriticalSection);
412 Вызывает CachePathToSolution()
414 Если (!FPaths::FileExists(CachedSolutionPath))
416   Если (!TryGenerateSolutionFile())
416     Возвращает {}
417   Вызывает CachePathToSolution()
418   Если (!FPaths::FileExists(CachedSolutionPath))
418     Возвращает {}
422 Возвращает CachedSolutionPath
```

<a id="sym-157490"></a>

## FRiderSourceCodeAccessor::FeatureType

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 15 · function

```
FName FRiderSourceCodeAccessor::FeatureType()
```

Возвращает результат TEXT с аргументами "SourceCodeAccessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает TEXT("SourceCodeAccessor")
```

<a id="sym-157491"></a>

## FRiderSourceCodeAccessor::Init

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 29 · prototype

```
void FRiderSourceCodeAccessor::Init(const FInstallInfo & Info,EProjectModel ProjectModel,EAccessType Type=EAccessType::Direct)
```

[Разбор связанной реализации](symbols-0158.md#sym-157483)

<a id="sym-157492"></a>

## FRiderSourceCodeAccessor::RefreshAvailability

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 32 · prototype

```
void FRiderSourceCodeAccessor::RefreshAvailability()
```

[Разбор связанной реализации](symbols-0158.md#sym-157463)

Комментарий исходника

```
ISourceCodeAccessor implementation
```

<a id="sym-157493"></a>

## FRiderSourceCodeAccessor::CanAccessSourceCode

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 33 · prototype

```
bool FRiderSourceCodeAccessor::CanAccessSourceCode() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157465)

<a id="sym-157494"></a>

## FRiderSourceCodeAccessor::DoesSolutionExist

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 34 · prototype

```
bool FRiderSourceCodeAccessor::DoesSolutionExist() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157466)

<a id="sym-157495"></a>

## FRiderSourceCodeAccessor::GetFName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 35 · prototype

```
FName FRiderSourceCodeAccessor::GetFName() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157468)

<a id="sym-157496"></a>

## FRiderSourceCodeAccessor::GetNameText

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 36 · prototype

```
FText FRiderSourceCodeAccessor::GetNameText() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157469)

<a id="sym-157497"></a>

## FRiderSourceCodeAccessor::GetDescriptionText

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 37 · prototype

```
FText FRiderSourceCodeAccessor::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157467)

<a id="sym-157498"></a>

## FRiderSourceCodeAccessor::OpenSolution

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 38 · prototype

```
bool FRiderSourceCodeAccessor::OpenSolution()
```

[Разбор связанной реализации](symbols-0158.md#sym-157472)

<a id="sym-157499"></a>

## FRiderSourceCodeAccessor::OpenSolutionAtPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 39 · prototype

```
bool FRiderSourceCodeAccessor::OpenSolutionAtPath(const FString & InSolutionPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157474)

<a id="sym-157500"></a>

## FRiderSourceCodeAccessor::OpenFileAtLine

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 40 · prototype

```
bool FRiderSourceCodeAccessor::OpenFileAtLine(const FString & FullPath,int32 LineNumber,int32 ColumnNumber=0)
```

[Разбор связанной реализации](symbols-0158.md#sym-157470)

<a id="sym-157501"></a>

## FRiderSourceCodeAccessor::OpenSourceFiles

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 41 · prototype

```
bool FRiderSourceCodeAccessor::OpenSourceFiles(const TArray<FString> & AbsoluteSourcePaths)
```

[Разбор связанной реализации](symbols-0158.md#sym-157477)

<a id="sym-157502"></a>

## FRiderSourceCodeAccessor::AddSourceFiles

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 42 · prototype

```
bool FRiderSourceCodeAccessor::AddSourceFiles(const TArray<FString> & AbsoluteSourcePaths,const TArray<FString> & AvailableModules)
```

[Разбор связанной реализации](symbols-0158.md#sym-157464)

<a id="sym-157503"></a>

## FRiderSourceCodeAccessor::SaveAllOpenDocuments

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 43 · prototype

```
bool FRiderSourceCodeAccessor::SaveAllOpenDocuments() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157479)

<a id="sym-157504"></a>

## FRiderSourceCodeAccessor::Tick

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 44 · function

```
void FRiderSourceCodeAccessor::Tick(const float)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-157505"></a>

## FRiderSourceCodeAccessor::GetOpenIconName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 45 · prototype

```
FName FRiderSourceCodeAccessor::GetOpenIconName() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157480)

<a id="sym-157506"></a>

## FRiderSourceCodeAccessor::GetRefreshIconName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 46 · prototype

```
FName FRiderSourceCodeAccessor::GetRefreshIconName() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157481)

<a id="sym-157507"></a>

## FRiderSourceCodeAccessor::GetStyleSet

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 47 · prototype

```
FName FRiderSourceCodeAccessor::GetStyleSet() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157482)

<a id="sym-157508"></a>

## FRiderSourceCodeAccessor::CachePathToUproject

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 49 · prototype

```
void FRiderSourceCodeAccessor::CachePathToUproject() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157484)

<a id="sym-157509"></a>

## FRiderSourceCodeAccessor::CachePathToSln

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 50 · prototype

```
void FRiderSourceCodeAccessor::CachePathToSln() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157485)

<a id="sym-157510"></a>

## FRiderSourceCodeAccessor::CachePathToSolution

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 51 · prototype

```
void FRiderSourceCodeAccessor::CachePathToSolution() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157486)

<a id="sym-157511"></a>

## FRiderSourceCodeAccessor::TryGenerateSlnFile

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 52 · prototype

```
bool FRiderSourceCodeAccessor::TryGenerateSlnFile() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157487)

<a id="sym-157512"></a>

## FRiderSourceCodeAccessor::HandleOpeningRider

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 53 · prototype

```
bool FRiderSourceCodeAccessor::HandleOpeningRider(TFunction<bool ()> Callback) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 187](symbols-0158.md#sym-157470) · [строка 206](symbols-0158.md#sym-157472) · [строка 223](symbols-0158.md#sym-157474) · [строка 261](symbols-0158.md#sym-157477)

<a id="sym-157513"></a>

## FRiderSourceCodeAccessor::TryGenerateSolutionFile

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 55 · prototype

```
bool FRiderSourceCodeAccessor::TryGenerateSolutionFile() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157488)

<a id="sym-157514"></a>

## FRiderSourceCodeAccessor::GetSolutionPath

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessor.h, строка 56 · prototype

```
TOptional<FString> FRiderSourceCodeAccessor::GetSolutionPath() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157489)

<a id="sym-157515"></a>

## IMPLEMENT_MODULE

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FRiderSourceCodeAccessModule,RiderSourceCodeAccess)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-157516"></a>

## FRiderSourceCodeAccessModule::StartupModule

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.cpp, строка 16 · function

```
void FRiderSourceCodeAccessModule::StartupModule()
```

AST · строки 16–24

```
18 Вызывает FRiderSourceCodeAccessStyleSet::Initialize()
20 Объявляет — TArray<FInstallInfo> InstallInfos = FRiderPathLocator::CollectAllPaths().Array();
21 Вызывает InstallInfos.Sort()
22 Вызывает GenerateUprojectAccessors(InstallInfos)
23 Вызывает GenerateSlnAccessors(InstallInfos)
```

<a id="sym-157517"></a>

## FRiderSourceCodeAccessModule::SupportsDynamicReloading

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.cpp, строка 26 · function

```
bool FRiderSourceCodeAccessModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-157518"></a>

## FRiderSourceCodeAccessModule::ShutdownModule

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.cpp, строка 31 · function

```
void FRiderSourceCodeAccessModule::ShutdownModule()
```

AST · строки 31–40

```
33 Перебор — for (auto& RiderSourceCodeAccessor : RiderSourceCodeAccessors)
36   Вызывает IModularFeatures::Get().UnregisterModularFeature(FRiderSourceCodeAccessor::FeatureType(), &(RiderSourceCodeAccessor.Value.Get()))
39 Вызывает FRiderSourceCodeAccessStyleSet::Shutdown()
```

<a id="sym-157519"></a>

## FRiderSourceCodeAccessModule::GenerateSlnAccessors

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.cpp, строка 42 · function

```
void FRiderSourceCodeAccessModule::GenerateSlnAccessors(const TArray<FInstallInfo> & InstallInfos)
```

AST · строки 42–65

```
44 Ветка препроцессора — #if PLATFORM_WINDOWS
45   Если (InstallInfos.Num() == 0)
45     Завершает вызов без значения
47   Если (InstallInfos.Num() > 1)
49     Перебор — for (const FInstallInfo& InstallInfo : InstallInfos)
51       Объявляет — TSharedRef<FRiderSourceCodeAccessor> RiderSourceCodeAccessor = MakeShareable(new FRiderSourceCodeAccessor());
52       Вызывает RiderSourceCodeAccessor->Init(InstallInfo, FRiderSourceCodeAccessor::EProjectModel::Sln)
53       Вызывает IModularFeatures::Get().RegisterModularFeature(FRiderSourceCodeAccessor::FeatureType(), &RiderSourceCodeAccessor.Get())
54       Вызывает RiderSourceCodeAccessors.Add(RiderSourceCodeAccessor->GetFName(), RiderSourceCodeAccessor)
59   Объявляет — const TSharedRef<FRiderSourceCodeAccessor> RiderSourceCodeAccessor = MakeShareable(new FRiderSourceCodeAccessor());
60   Вызывает RiderSourceCodeAccessor->Init(InstallInfos.Last(), FRiderSourceCodeAccessor::EProjectModel::Sln, FRiderSourceCodeAccessor::EAccessType::Aggregate)
62   Вызывает IModularFeatures::Get().RegisterModularFeature(FRiderSourceCodeAccessor::FeatureType(), &RiderSourceCodeAccessor.Get())
63   Вызывает RiderSourceCodeAccessors.Add(TEXT("Rider"), RiderSourceCodeAccessor)
```

<a id="sym-157520"></a>

## FRiderSourceCodeAccessModule::GenerateUprojectAccessors

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.cpp, строка 67 · function

```
void FRiderSourceCodeAccessModule::GenerateUprojectAccessors(const TArray<FInstallInfo> & InstallInfos)
```

AST · строки 67–96

```
69 Объявляет — TArray<TArray<FInstallInfo>::ElementType> UprojectInfos = InstallInfos.FilterByPredicate([](const FInstallInfo& Item) -> bool { return Item.SupportUprojectState != FInstallInfo::ESupportUproject::None; });
74 Если (UprojectInfos.Num() == 0)
74   Завершает вызов без значения
76 Если (UprojectInfos.Num() > 1)
78   Перебор — for (const FInstallInfo& UprojectInfo : UprojectInfos)
80     Объявляет — TSharedRef<FRiderSourceCodeAccessor> RiderSourceCodeAccessor = MakeShareable(new FRiderSourceCodeAccessor());
81     Вызывает RiderSourceCodeAccessor->Init(UprojectInfo, FRiderSourceCodeAccessor::EProjectModel::Uproject)
82     Вызывает IModularFeatures::Get().RegisterModularFeature(FRiderSourceCodeAccessor::FeatureType(), &RiderSourceCodeAccessor.Get())
83     Вызывает RiderSourceCodeAccessors.Add(RiderSourceCodeAccessor->GetFName(), RiderSourceCodeAccessor)
87 Объявляет — const TSharedRef<FRiderSourceCodeAccessor> RiderSourceCodeAccessor = MakeShareable(new FRiderSourceCodeAccessor());
88 Вызывает RiderSourceCodeAccessor->Init(InstallInfos.Last(), FRiderSourceCodeAccessor::EProjectModel::Uproject, FRiderSourceCodeAccessor::EAccessType::Aggregate)
90 Вызывает IModularFeatures::Get().RegisterModularFeature(FRiderSourceCodeAccessor::FeatureType(), &RiderSourceCodeAccessor.Get())
91 Объявляет — FString AccessorName = TEXT("Rider uproject");
92 Если (InstallInfos.Last().SupportUprojectState == FInstallInfo::ESupportUproject::Beta)
93   Обновляет AccessorName операцией += с TEXT(" (experimental)")
95 Вызывает RiderSourceCodeAccessors.Add(*AccessorName, RiderSourceCodeAccessor)
```

<a id="sym-157521"></a>

## FRiderSourceCodeAccessModule::GenerateUprojectAccessors::__anonae86fc070102

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.cpp, строка 70 · function

```
bool FRiderSourceCodeAccessModule::GenerateUprojectAccessors::__anonae86fc070102(const FInstallInfo& Item)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Возвращает Item.SupportUprojectState != FInstallInfo::ESupportUproject::None
```

<a id="sym-157522"></a>

## FRiderSourceCodeAccessModule::StartupModule

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.h, строка 11 · prototype

```
void FRiderSourceCodeAccessModule::StartupModule()
```

[Разбор связанной реализации](symbols-0158.md#sym-157516)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-157523"></a>

## FRiderSourceCodeAccessModule::ShutdownModule

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.h, строка 12 · prototype

```
void FRiderSourceCodeAccessModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0158.md#sym-157518)

<a id="sym-157524"></a>

## FRiderSourceCodeAccessModule::SupportsDynamicReloading

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.h, строка 13 · prototype

```
bool FRiderSourceCodeAccessModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-0158.md#sym-157517)

<a id="sym-157525"></a>

## FRiderSourceCodeAccessModule::GenerateSlnAccessors

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.h, строка 15 · prototype

```
void FRiderSourceCodeAccessModule::GenerateSlnAccessors(const TArray<struct FInstallInfo> & InstallInfos)
```

[Разбор связанной реализации](symbols-0158.md#sym-157519)

<a id="sym-157526"></a>

## FRiderSourceCodeAccessModule::GenerateUprojectAccessors

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/RiderSourceCodeAccessorModule.h, строка 16 · prototype

```
void FRiderSourceCodeAccessModule::GenerateUprojectAccessors(const TArray<struct FInstallInfo> & InstallInfos)
```

[Разбор связанной реализации](symbols-0158.md#sym-157520)

<a id="sym-157527"></a>

## FRiderSourceCodeAccessStyleSet::Inst

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.cpp, строка 13 · prototype

```
TUniquePtr<FRiderSourceCodeAccessStyleSet> FRiderSourceCodeAccessStyleSet::Inst(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-157528"></a>

## FRiderSourceCodeAccessStyleSet::Get

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.cpp, строка 16 · function

```
const FRiderSourceCodeAccessStyleSet & FRiderSourceCodeAccessStyleSet::Get()
```

Границы Ctags · строки 16–20

```
18 Вызывает ensure(Inst.IsValid())
19 Возвращает *(Inst.Get())
```

<a id="sym-157529"></a>

## FRiderSourceCodeAccessStyleSet::Initialize

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.cpp, строка 22 · function

```
void FRiderSourceCodeAccessStyleSet::Initialize()
```

AST · строки 22–28

```
24 Если (!Inst.IsValid())
26   Записывает в Inst значение TUniquePtr<FRiderSourceCodeAccessStyleSet>(new FRiderSourceCodeAccessStyleSet)
```

<a id="sym-157530"></a>

## FRiderSourceCodeAccessStyleSet::Shutdown

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.cpp, строка 30 · function

```
void FRiderSourceCodeAccessStyleSet::Shutdown()
```

AST · строки 30–37

```
32 Если (Inst.IsValid())
34   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*Inst.Get())
35   Вызывает Inst.Reset()
```

<a id="sym-157531"></a>

## FRiderSourceCodeAccessStyleSet::FRiderSourceCodeAccessStyleSet

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.cpp, строка 39 · function

```
FRiderSourceCodeAccessStyleSet::FRiderSourceCodeAccessStyleSet()
```

AST · строки 39–49

```
39 Инициализирует — : FSlateStyleSet(StyleName)
41 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
42 Объявляет — FString Path = IPluginManager::Get().FindPlugin(TEXT("RiderSourceCodeAccess"))->GetBaseDir() / TEXT("Resources");
43 Вызывает FSlateStyleSet::SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("RiderSourceCodeAccess"))->GetBaseDir() / TEXT("Resources"))
45 Вызывает Set(RiderRefreshIconName, new FSlateVectorImageBrush(FSlateStyleSet::RootToContentDir(TEXT("RiderRefresh.svg")), CoreStyleConstants::Icon16x16))
46 Вызывает Set(RiderIconName, new FSlateVectorImageBrush(FSlateStyleSet::RootToContentDir(TEXT("Rider.svg")), CoreStyleConstants::Icon16x16))
48 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-157532"></a>

## FRiderSourceCodeAccessStyleSet::GetStyleSetName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.cpp, строка 51 · function

```
const FName & FRiderSourceCodeAccessStyleSet::GetStyleSetName() const
```

Границы Ctags · строки 51–54

```
53 Возвращает StyleName
```

<a id="sym-157533"></a>

## FRiderSourceCodeAccessStyleSet::Get

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.h, строка 11 · prototype

```
const FRiderSourceCodeAccessStyleSet & FRiderSourceCodeAccessStyleSet::Get()
```

[Разбор связанной реализации](symbols-0158.md#sym-157528)

<a id="sym-157534"></a>

## FRiderSourceCodeAccessStyleSet::Initialize

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.h, строка 13 · prototype

```
void FRiderSourceCodeAccessStyleSet::Initialize()
```

[Разбор связанной реализации](symbols-0158.md#sym-157529)

<a id="sym-157535"></a>

## FRiderSourceCodeAccessStyleSet::Shutdown

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.h, строка 15 · prototype

```
void FRiderSourceCodeAccessStyleSet::Shutdown()
```

[Разбор связанной реализации](symbols-0158.md#sym-157530)

<a id="sym-157536"></a>

## FRiderSourceCodeAccessStyleSet::FRiderSourceCodeAccessStyleSet

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.h, строка 22 · prototype

```
FRiderSourceCodeAccessStyleSet::FRiderSourceCodeAccessStyleSet()
```

[Разбор связанной реализации](symbols-0158.md#sym-157531)

<a id="sym-157537"></a>

## FRiderSourceCodeAccessStyleSet::GetStyleSetName

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/Private/Style/RiderSourceCodeAccessStyleSet.h, строка 24 · prototype

```
const FName & FRiderSourceCodeAccessStyleSet::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157532)

<a id="sym-157538"></a>

## FFileSandboxCore_AbsoluteFilePathArray::GetFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/AbsoluteFilePathArray.h, строка 14 · function

```
const TArray<FString> & FFileSandboxCore_AbsoluteFilePathArray::GetFiles() const
```

Границы Ctags · строки 14–14

```
14 Возвращает Files
```

<a id="sym-157539"></a>

## FFileSandboxCore_AbsoluteFilePathArray::Add

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/AbsoluteFilePathArray.h, строка 17 · function

```
bool FFileSandboxCore_AbsoluteFilePathArray::Add(const FString & InPath)
```

AST · строки 17–22

```
19 Объявляет — const int32 NumBefore = Files.Num();
20 Вызывает Files.AddUnique(FPaths::ConvertRelativePathToFull(InPath))
21 Возвращает NumBefore != Files.Num()
```

<a id="sym-157540"></a>

## FFileSandboxCore_AbsoluteFilePathArray::Remove

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/AbsoluteFilePathArray.h, строка 25 · function

```
bool FFileSandboxCore_AbsoluteFilePathArray::Remove(const FString & InPath)
```

AST · строки 25–29

```
27 Объявляет — const int32 NumRemoved = Files.RemoveSingle(FPaths::ConvertRelativePathToFull(InPath));
28 Возвращает NumRemoved > 0
```

<a id="sym-157541"></a>

## FFileSandboxCore_AbsoluteFilePathArray::Empty

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/AbsoluteFilePathArray.h, строка 31 · function

```
void FFileSandboxCore_AbsoluteFilePathArray::Empty()
```

Передаёт управление Files.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Files.Empty()
```

<a id="sym-157542"></a>

## FFileSandboxCore_ManifestData::Empty

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/ManifestData.h, строка 56 · function

```
void FFileSandboxCore_ManifestData::Empty()
```

AST · строки 56–61

```
58 Вызывает DeletedFiles.Empty()
59 Вызывает ModifiedFiles.Empty()
60 Вызывает AddedFiles.Empty()
```

<a id="sym-157543"></a>

## FFileSandboxCore_ManifestData::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/ManifestData.h, строка 63 · function

```
void FFileSandboxCore_ManifestData::Initialize()
```

AST · строки 63–67

```
65 Вызывает VersionInfo.Initialize()
66 Вызывает MountPoints.Initialize()
```

<a id="sym-157544"></a>

## FFileSandboxCore_MountPointsInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/MountPointInfo.cpp, строка 8 · function

```
void FFileSandboxCore_MountPointsInfo::Initialize()
```

AST · строки 8–24

```
10 Вызывает check(MountPoints.IsEmpty())
12 Объявляет — TArray<FString> RootContentPaths;
13 Вызывает FPackageName::QueryRootContentPaths(RootContentPaths)
15 Вызывает MountPoints.Reserve(RootContentPaths.Num())
16 Перебор — for (FString& MountPointName : RootContentPaths)
18   Объявляет — FString FilesystemPath = FPackageName::LongPackageNameToFilename(MountPointName);
19   Вызывает MountPoints.Emplace( MountPointName, FPaths::ConvertRelativePathToFull(FilesystemPath) )
```

<a id="sym-157545"></a>

## FFileSandboxCore_MountPoint::FFileSandboxCore_MountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/MountPointInfo.h, строка 23 · prototype

```
FFileSandboxCore_MountPoint::FFileSandboxCore_MountPoint()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-157546"></a>

## FFileSandboxCore_MountPoint::FFileSandboxCore_MountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/MountPointInfo.h, строка 24 · function

```
FFileSandboxCore_MountPoint::FFileSandboxCore_MountPoint(FString InMountName,FString InRootPath)
```

AST · строки 24–24

```
24 Инициализирует — : MountName(MoveTemp(InMountName)), RootPath(MoveTemp(InRootPath))
24 Пустое тело функции.
```

<a id="sym-157547"></a>

## FFileSandboxCore_MountPointsInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/MountPointInfo.h, строка 37 · prototype

```
void FFileSandboxCore_MountPointsInfo::Initialize()
```

[Разбор связанной реализации](symbols-0158.md#sym-157544)

Комментарий исходника

```
Adds all mount points currently active to MountPoints.
```

<a id="sym-157548"></a>

## FFileSandboxCore_TimedAbsoluteFilePathArray::GetFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/TimedAbsoluteFilePathArray.h, строка 15 · function

```
const TArray<FString> & FFileSandboxCore_TimedAbsoluteFilePathArray::GetFiles() const
```

Границы Ctags · строки 15–15

```
15 Возвращает Files
```

<a id="sym-157549"></a>

## FFileSandboxCore_TimedAbsoluteFilePathArray::GetTimestamps

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/TimedAbsoluteFilePathArray.h, строка 17 · function

```
const TArray<FDateTime> & FFileSandboxCore_TimedAbsoluteFilePathArray::GetTimestamps() const
```

Границы Ctags · строки 17–17

```
17 Возвращает Timestamps
```

<a id="sym-157550"></a>

## FFileSandboxCore_TimedAbsoluteFilePathArray::AreTimestampsValid

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/TimedAbsoluteFilePathArray.h, строка 18 · function

```
bool FFileSandboxCore_TimedAbsoluteFilePathArray::AreTimestampsValid() const
```

AST · строки 18–18

```
18 Возвращает Files.Num() == Timestamps.Num()
```

<a id="sym-157551"></a>

## FFileSandboxCore_TimedAbsoluteFilePathArray::GetTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/TimedAbsoluteFilePathArray.h, строка 21 · function

```
TOptional<FDateTime> FFileSandboxCore_TimedAbsoluteFilePathArray::GetTimestamp(const FString & InPath) const
```

AST · строки 21–26

```
23 Объявляет — const FString Path = FPaths::ConvertRelativePathToFull(InPath);
24 Объявляет — const int32 Index = Files.IndexOfByKey(Path);
25 Возвращает Index != INDEX_NONE ? Timestamps[Index] : TOptional<FDateTime>()
```

<a id="sym-157552"></a>

## FFileSandboxCore_TimedAbsoluteFilePathArray::Add

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/TimedAbsoluteFilePathArray.h, строка 29 · function

```
bool FFileSandboxCore_TimedAbsoluteFilePathArray::Add(const FString & InPath,const FDateTime & InTimestamp=FDateTime::UtcNow ())
```

AST · строки 29–41

```
31 Объявляет — const int32 NumBefore = Files.Num();
32 Объявляет — const FString Path = FPaths::ConvertRelativePathToFull(InPath);
34 Если (!Files.Contains(Path))
36   Вызывает Files.Add(Path)
37   Вызывает Timestamps.Add(InTimestamp)
40 Возвращает NumBefore != Files.Num()
```

<a id="sym-157553"></a>

## FFileSandboxCore_TimedAbsoluteFilePathArray::Remove

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/TimedAbsoluteFilePathArray.h, строка 44 · function

```
bool FFileSandboxCore_TimedAbsoluteFilePathArray::Remove(const FString & InPath)
```

AST · строки 44–61

```
46 Объявляет — const int32 Index = Files.IndexOfByKey(FPaths::ConvertRelativePathToFull(InPath));
48 Объявляет — const bool bRemove = Files.IsValidIndex(Index);
49 Если (bRemove)
51   Вызывает Files.RemoveAt(Index)
55 Если (bRemove && ensure(Timestamps.IsValidIndex(Index)))
57   Вызывает Timestamps.RemoveAt(Index)
60 Возвращает bRemove
```

<a id="sym-157554"></a>

## FFileSandboxCore_TimedAbsoluteFilePathArray::Empty

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/TimedAbsoluteFilePathArray.h, строка 63 · function

```
void FFileSandboxCore_TimedAbsoluteFilePathArray::Empty()
```

AST · строки 63–67

```
65 Вызывает Files.Empty()
66 Вызывает Timestamps.Empty()
```

<a id="sym-157555"></a>

## FFileSandboxCore_FileVersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 9 · function

```
void FFileSandboxCore_FileVersionInfo::Initialize()
```

AST · строки 9–13

```
11 Записывает в FileVersionUE5 значение GPackageFileUEVersion.FileVersionUE5
12 Записывает в FileVersionLicensee значение GPackageFileLicenseeUEVersion
```

<a id="sym-157556"></a>

## FFileSandboxCore_FileVersionInfo::ToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 15 · function

```
FString FFileSandboxCore_FileVersionInfo::ToString() const
```

AST · строки 15–18

```
17 Возвращает FString::Printf(TEXT("FileVersionUE5=%d Licensee=%d"), FileVersionUE5, FileVersionLicensee)
```

<a id="sym-157557"></a>

## FFileSandboxCore_EngineVersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 20 · function

```
void FFileSandboxCore_EngineVersionInfo::Initialize(const FEngineVersion & InVersion)
```

AST · строки 20–26

```
22 Записывает в Major значение InVersion.GetMajor()
23 Записывает в Minor значение InVersion.GetMinor()
24 Записывает в Patch значение InVersion.GetPatch()
25 Записывает в Changelist значение InVersion.GetChangelist()
```

<a id="sym-157558"></a>

## FFileSandboxCore_EngineVersionInfo::ToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 28 · function

```
FString FFileSandboxCore_EngineVersionInfo::ToString(bool bIncludeChangelist) const
```

AST · строки 28–33

```
30 Возвращает bIncludeChangelist ? FString::Printf(TEXT("%u.%u.%u-%u"), Major, Minor, Patch, Changelist) : FString::Printf(TEXT("%u.%u.%u"), Major, Minor, Patch)
```

<a id="sym-157559"></a>

## FFileSandboxCore_EngineVersionInfo::IsCompatibleWith

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 35 · function

```
bool FFileSandboxCore_EngineVersionInfo::IsCompatibleWith(const FFileSandboxCore_EngineVersionInfo & InCurrentVersion) const
```

AST · строки 35–70

```
38 Если (Major > InCurrentVersion.Major)
40   Возвращает false
42 Если (Major < InCurrentVersion.Major)
44   Возвращает true
48 Если (Minor > InCurrentVersion.Minor)
50   Возвращает false
52 Если (Minor < InCurrentVersion.Minor)
54   Возвращает true
58 Если (Patch > InCurrentVersion.Patch)
60   Возвращает false
62 Если (Patch < InCurrentVersion.Patch)
64   Возвращает true
69 Возвращает Changelist <= InCurrentVersion.Changelist
```

<a id="sym-157560"></a>

## FFileSandboxCore_CustomVersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 72 · function

```
void FFileSandboxCore_CustomVersionInfo::Initialize(const FCustomVersion & InVersion)
```

AST · строки 72–77

```
74 Записывает в FriendlyName значение InVersion.GetFriendlyName()
75 Записывает в Key значение InVersion.Key
76 Записывает в Version значение InVersion.Version
```

<a id="sym-157561"></a>

## FFileSandboxCore_VersionInfo::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 79 · function

```
void FFileSandboxCore_VersionInfo::Initialize()
```

AST · строки 79–91

```
81 Вызывает FileVersion.Initialize()
82 Вызывает EngineVersion.Initialize(FEngineVersion::Current())
84 Вызывает CustomVersions.Empty(CustomVersions.Num())
85 Объявляет — FCustomVersionContainer AllCurrentVersions = FCurrentCustomVersions::GetAll();
86 Перебор — for (const FCustomVersion& EngineCustomVersion : AllCurrentVersions.GetAllVersions())
88   Объявляет — FFileSandboxCore_CustomVersionInfo& CustomVersion = CustomVersions.AddDefaulted_GetRef();
89   Вызывает CustomVersion.Initialize(EngineCustomVersion)
```

<a id="sym-157562"></a>

## FFileSandboxCore_VersionInfo::IsInitialized

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 93 · function

```
bool FFileSandboxCore_VersionInfo::IsInitialized() const
```

AST · строки 93–96

```
95 Возвращает CustomVersions.Num() > 0
```

<a id="sym-157563"></a>

## FFileSandboxCore_VersionInfo::ToString

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Data/VersionInfo.cpp, строка 98 · function

```
FString FFileSandboxCore_VersionInfo::ToString() const
```

AST · строки 98–101

```
100 Возвращает FString::Printf(TEXT("%s %s"), *EngineVersion.ToString(), *FileVersion.ToString())
```

<a id="sym-157564"></a>

## UE::FileSandboxCore::FFileSandboxCoreModule::StartupModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/FileSandboxCoreModule.cpp, строка 16 · function

```
void UE::FileSandboxCore::FFileSandboxCoreModule::StartupModule()
```

AST · строки 16–27

```
18 Записывает в SandboxManager значение MakeUnique<FSandboxManager>()
20 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
21   Записывает в DefaultRepository значение MakeUnique<FWatchedSandboxRepository>(GetBaseSandboxDirectory(), *SandboxManager)
22   Ветка препроцессора — #else
23     Записывает в DefaultRepository значение MakeUnique<FNaiveSandboxRepository>(GetBaseSandboxDirectory(), *SandboxManager)
26 Вызывает RegisterStartupCommandLineDelegate()
```

<a id="sym-157565"></a>

## UE::FileSandboxCore::FFileSandboxCoreModule::ShutdownModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/FileSandboxCoreModule.cpp, строка 29 · function

```
void UE::FileSandboxCore::FFileSandboxCoreModule::ShutdownModule()
```

AST · строки 29–33

```
31 Вызывает DefaultRepository.Reset()
32 Вызывает SandboxManager.Reset()
```

<a id="sym-157566"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/FileSandboxCoreModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(UE::FileSandboxCore::FFileSandboxCoreModule,FileSandboxCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-157567"></a>

## UE::FileSandboxCore::FFileSandboxCoreModule::StartupModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/FileSandboxCoreModule.h, строка 15 · prototype

```
void UE::FileSandboxCore::FFileSandboxCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0158.md#sym-157564)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-157568"></a>

## UE::FileSandboxCore::FFileSandboxCoreModule::ShutdownModule

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/FileSandboxCoreModule.h, строка 16 · prototype

```
void UE::FileSandboxCore::FFileSandboxCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0158.md#sym-157565)

<a id="sym-157569"></a>

## UE::FileSandboxCore::FFileSandboxCoreModule::GetSandboxManager

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/FileSandboxCoreModule.h, строка 20 · function

```
ISandboxManager & UE::FileSandboxCore::FFileSandboxCoreModule::GetSandboxManager()
```

Границы Ctags · строки 20–20

```
20 Возвращает *SandboxManager
```

<a id="sym-157570"></a>

## UE::FileSandboxCore::FFileSandboxCoreModule::GetDefaultSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/FileSandboxCoreModule.h, строка 21 · function

```
ISandboxRepository & UE::FileSandboxCore::FFileSandboxCoreModule::GetDefaultSandboxRepository()
```

Границы Ctags · строки 21–21

```
21 Возвращает *DefaultRepository
```

<a id="sym-157571"></a>

## UE::FileSandboxCore::ISandboxManager::LoadNamedSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/ISandboxManager.cpp, строка 20 · function

```
FLoadSandboxResult UE::FileSandboxCore::ISandboxManager::LoadNamedSandbox(const FLoadSandboxByNameArgs & InArgs)
```

AST · строки 20–31

```
22 Объявляет — TOptional<FString> FullPath = FindSandboxByName(InArgs.Name, InArgs.BaseDirectory);
23 Если (!FullPath)
25   Возвращает { MakeError<FLoadSandboxError>(FLoadSandboxError{ ELoadSandboxLoadErrorReason::InvalidName }) }
28 Объявляет — FLoadSandboxByDirectoryArgs LoadByDirArgs(MoveTemp(*FullPath));
29 Записывает в LoadByDirArgs.InitArgs значение InArgs.InitArgs
30 Возвращает LoadSandbox(LoadByDirArgs)
```

<a id="sym-157572"></a>

## UE::FileSandboxCore::ISandboxManager::DeleteNamedSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/ISandboxManager.cpp, строка 33 · function

```
FDeleteSandboxResult UE::FileSandboxCore::ISandboxManager::DeleteNamedSandbox(const FDeleteSandboxByNameArgs & InArgs)
```

AST · строки 33–42

```
35 Объявляет — TOptional<FString> FullPath = FindSandboxByName(InArgs.Name, InArgs.BaseDirectory);
36 Если (!FullPath)
38   Возвращает FDeleteSandboxResult(EDeleteSandboxErrorCode::InvalidName)
41 Возвращает DeleteSandbox(MoveTemp(*FullPath))
```

<a id="sym-157573"></a>

## UE::FileSandboxCore::ISandboxManager::CanLeaveSandboxWithReason

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/ISandboxManager.cpp, строка 44 · function

```
ELeaveSandboxErrorCode UE::FileSandboxCore::ISandboxManager::CanLeaveSandboxWithReason() const
```

AST · строки 44–54

```
46 Объявляет — ISandboxLock* ActiveLock = GetActiveLock();
47 Объявляет — const bool bCanLeaveDueToLock = !ActiveLock || ActiveLock->CanLeaveSandbox();
48 Если (!bCanLeaveDueToLock)
50   Возвращает ELeaveSandboxErrorCode::Locked
53 Возвращает ELeaveSandboxErrorCode::Success
```

<a id="sym-157574"></a>

## UE::FileSandboxCore::ISandboxManager::EnumerateFileChangesByName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/ISandboxManager.cpp, строка 56 · function

```
void UE::FileSandboxCore::ISandboxManager::EnumerateFileChangesByName(const FString & InSandboxName,TFunctionRef<FProcessFileChangeSignature> InProcess,const FString & InBaseDirectory) const
```

AST · строки 56–64

```
60 Если (const TOptional<FString> FullPath = FindSandboxByName(InSandboxName, InBaseDirectory))
62   Вызывает EnumerateFileChanges(*FullPath, InProcess)
```

<a id="sym-157575"></a>

## UE::FileSandboxCore::FDefaultPackageReloadHandler::PurgePackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Interface/DefaultPackageReloadHandler.cpp, строка 11 · function

```
void UE::FileSandboxCore::FDefaultPackageReloadHandler::PurgePackages(const FPurgePackageArgs & InArgs)
```

Передаёт управление FileSandboxCore::PurgePackages с аргументами InArgs.PackageNames. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает FileSandboxCore::PurgePackages(InArgs.PackageNames)
```

<a id="sym-157576"></a>

## UE::FileSandboxCore::FDefaultPackageReloadHandler::HotReloadPackages

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Interface/DefaultPackageReloadHandler.cpp, строка 16 · function

```
void UE::FileSandboxCore::FDefaultPackageReloadHandler::HotReloadPackages(const FHotReloadPackageArgs & InArgs)
```

Передаёт управление FileSandboxCore::HotReloadPackages с аргументами InArgs.PackageNames. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FileSandboxCore::HotReloadPackages(InArgs.PackageNames)
```

<a id="sym-157577"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/LogFileSandbox.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogFileSandbox)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-157578"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/LogFileSandbox.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFileSandbox,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-157579"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::FNaiveSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 14 · function

```
UE::FileSandboxCore::FNaiveSandboxRepository::FNaiveSandboxRepository(FString InBaseDirectory,ISandboxManager & InManager)
```

AST · строки 14–19

```
15 Инициализирует — : BaseDirectory(MoveTemp(InBaseDirectory)) , Manager(InManager)
18 Вызывает Manager.OnPostSandboxStartup().AddRaw(this, &FNaiveSandboxRepository::OnSandboxStartup)
```

<a id="sym-157580"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::~FNaiveSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 21 · function

```
UE::FileSandboxCore::FNaiveSandboxRepository::~FNaiveSandboxRepository()
```

AST · строки 21–24

```
23 Вызывает Manager.OnPostSandboxStartup().RemoveAll(this)
```

<a id="sym-157581"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 26 · function

```
void UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox(TFunctionRef<EBreakBehavior (const FString & InRootPath,const FSandboxMetaInfo &)> InProcessSandboxes)
```

AST · строки 26–38

```
28 Вызывает FileSandboxCore::ForEachSandbox([this, &InProcessSandboxes](const FString& InRootPath) { EBreakBehavior Behavior = EBreakBehavior::Continue; ReadMetaData(InRootPath, [&InRootPath, &InProcessSandboxes, &Behavior](const FSandboxMetaInfo& InMetaData) { Behavior = InProcessSandboxes(InRootPath, InMetaData); }); return Behavior; } , BaseDirectory)
```

<a id="sym-157582"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox::__anon48c990ba0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 29 · function

```
UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox::__anon48c990ba0102(const FString& InRootPath)
```

Лямбда AST · строки 29–36

```
28 Захват лямбды — [this, &InProcessSandboxes]
30 Объявляет — EBreakBehavior Behavior = EBreakBehavior::Continue;
31 Вызывает ReadMetaData(InRootPath, [&InRootPath, &InProcessSandboxes, &Behavior](const FSandboxMetaInfo& InMetaData) { Behavior = InProcessSandboxes(InRootPath, InMetaData); })
35 Возвращает Behavior
```

<a id="sym-157583"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox::__anon48c990ba0102::__anon48c990ba0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 32 · function

```
UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox::__anon48c990ba0102::__anon48c990ba0202(const FSandboxMetaInfo& InMetaData)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&InRootPath, &InProcessSandboxes, &Behavior]
33 Записывает в Behavior значение InProcessSandboxes(InRootPath, InMetaData)
```

<a id="sym-157584"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::NumSandboxes

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 40 · function

```
int32 UE::FileSandboxCore::FNaiveSandboxRepository::NumSandboxes() const
```

AST · строки 40–45

```
42 Объявляет — int32 Num = 0;
43 Вызывает FileSandboxCore::ForEachSandbox([&Num](auto){ ++Num; return EBreakBehavior::Continue; }, BaseDirectory)
44 Возвращает Num
```

<a id="sym-157585"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::NumSandboxes::__anon48c990ba0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 43 · function

```
UE::FileSandboxCore::FNaiveSandboxRepository::NumSandboxes::__anon48c990ba0302(auto)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [&Num]
43 Операция — ++Num
43 Возвращает EBreakBehavior::Continue
```

<a id="sym-157586"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::ReadMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 47 · function

```
bool UE::FileSandboxCore::FNaiveSandboxRepository::ReadMetaData(const FString & InRootPath,TFunctionRef<void (const FSandboxMetaInfo &)> InProcessMetadata)
```

AST · строки 47–58

```
49 Объявляет — const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InRootPath);
50 Объявляет — const FDateTime DateTime = GetLastModified(InRootPath);
51 Объявляет — const FFileSandboxCore_VersionInfo VersionInfo = LoadVersionInfo(InRootPath);
52 Если (MetaData && DateTime != FDateTime::MinValue() && VersionInfo.IsInitialized())
54   Вызывает InProcessMetadata(FSandboxMetaInfo(*MetaData, DateTime, VersionInfo))
55   Возвращает true
57 Возвращает false
```

<a id="sym-157587"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxStartup

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.cpp, строка 60 · function

```
void UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxStartup(ISandboxInstance & SandboxInstance) const
```

AST · строки 60–64

```
62 Объявляет — const FString RootDir(SandboxInstance.GetRootDirectory());
63 Вызывает OnSandboxesChangedDelegate.Broadcast(FRepositoryChangedEvent{ .AddedSandboxPaths = MakeArrayView(&RootDir, 1) })
```

<a id="sym-157588"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::FNaiveSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 24 · prototype

```
UE::FileSandboxCore::FNaiveSandboxRepository::FNaiveSandboxRepository(FString InBaseDirectory,ISandboxManager & InManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-157589"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::~FNaiveSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 25 · prototype

```
UE::FileSandboxCore::FNaiveSandboxRepository::~FNaiveSandboxRepository()
```

[Разбор связанной реализации](symbols-0158.md#sym-157580)

<a id="sym-157590"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 28 · prototype

```
void UE::FileSandboxCore::FNaiveSandboxRepository::ForEachSandbox(TFunctionRef<EBreakBehavior (const FString & InRootPath,const FSandboxMetaInfo &)> InProcessSandboxes)
```

[Разбор связанной реализации](symbols-0158.md#sym-157581)

Комментарий исходника

```
~ Begin ISandboxRepository Interface
```

<a id="sym-157591"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::NumSandboxes

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 29 · prototype

```
int32 UE::FileSandboxCore::FNaiveSandboxRepository::NumSandboxes() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157584)

<a id="sym-157592"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::ReadMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 30 · prototype

```
bool UE::FileSandboxCore::FNaiveSandboxRepository::ReadMetaData(const FString & InRootPath,TFunctionRef<void (const FSandboxMetaInfo &)> InProcessMetadata)
```

[Разбор связанной реализации](symbols-0158.md#sym-157586)

<a id="sym-157593"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxesChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 31 · function

```
FOnSandboxesChanged & UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxesChanged()
```

Границы Ctags · строки 31–31

```
31 Возвращает OnSandboxesChangedDelegate
```

<a id="sym-157594"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxMetaDataChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 32 · function

```
FOnSandboxMetaDataChanged & UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxMetaDataChanged()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnSandboxMetaDataChangedDelegate
```

<a id="sym-157595"></a>

## UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxStartup

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/NaiveSandboxRepository.h, строка 49 · prototype

```
void UE::FileSandboxCore::FNaiveSandboxRepository::OnSandboxStartup(ISandboxInstance & SandboxInstance) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157587)

Комментарий исходника

```
Callback when a sandbox is started.
```

<a id="sym-157596"></a>

## UE::FileSandboxCore::__anon8c16a0a70102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 26 · function

```
UE::FileSandboxCore::__anon8c16a0a70102()
```

Лямбда AST · строки 26–54

```
25 Захват лямбды — [this]
27 Объявляет — IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcher();
28 Если (!DirectoryWatcher)
30   Возвращает FScopedWatchedDirectory{}
30   Операция — ;
35 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
36 Объявляет — const bool bDirectoryExistedAlready = PlatformFile.DirectoryExists(*BaseDirectory);
37 Объявляет — const bool bHasCreatedDirectory = !bDirectoryExistedAlready && PlatformFile.CreateDirectoryTree(*BaseDirectory);
39 Объявляет — const bool bCanSetupWatcher = bHasCreatedDirectory || bDirectoryExistedAlready;
40 Если (bCanSetupWatcher)
42   Объявляет — FDelegateHandle Handle;
43   Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( BaseDirectory, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FWatchedSandboxRepository::OnBaseDirectoryChanged), Handle, // We only care for the direct directories. Ignore stuff in the sandbox sub-directories. IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges | IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree )
50   Возвращает FScopedWatchedDirectory(BaseDirectory, Handle)
53 Возвращает FScopedWatchedDirectory{}
```

<a id="sym-157597"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::FWatchedSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 22 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::FWatchedSandboxRepository(FString InBaseDirectory,ISandboxManager & InSandboxManager)
```

AST · строки 22–61

```
23 Инициализирует — : BaseDirectory(MoveTemp(InBaseDirectory)) , SandboxManager(InSandboxManager) , WatchedBaseDirectory([this]() { IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcher(); if (!DirectoryWatcher) { return FScopedWatchedDirectory{};; } // Would be etter to wait until a user action causes directory to be created. // However, it's easier implementation-wise to always create this folder. IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); const bool bDirectoryExistedAlready = PlatformFile.DirectoryExists(*BaseDirectory); const bool bHasCreatedDirectory = !bDirectoryExistedAlready && PlatformFile.CreateDirectoryTree(*BaseDirectory); const bool bCanSetupWatcher = bHasCreatedDirectory || bDirectoryExistedAlready; if (bCanSetupWatcher) { FDelegateHandle Handle; DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( BaseDirectory, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FWatchedSandboxRepository::OnBaseDirectoryChanged), Handle, // We only care for the direct directories. Ignore stuff in the sandbox sub-directories. IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges | IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree ); return FScopedWatchedDirectory(BaseDirectory, Handle); } return FScopedWatchedDirectory{}; }())
56 Вызывает RescanBaseDirectory()
57 Вызывает UpdateWatchedDirectories()
59 Вызывает SandboxManager.OnPostSandboxStartup().AddRaw(this, &FWatchedSandboxRepository::OnSandboxStartup)
60 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FWatchedSandboxRepository::OnEndOfFrame)
```

<a id="sym-157598"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::~FWatchedSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 63 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::~FWatchedSandboxRepository()
```

AST · строки 63–67

```
65 Вызывает SandboxManager.OnPostSandboxStartup().RemoveAll(this)
66 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-157599"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::ForEachSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 69 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::ForEachSandbox(TFunctionRef<EBreakBehavior (const FString & InRootPath,const FSandboxMetaInfo & MetaData)> InProcessSandboxes)
```

AST · строки 69–78

```
71 Перебор — for (const FSandboxData& SandboxData : CachedSandboxData)
73   Если (InProcessSandboxes(SandboxData.AbsPath, SandboxData.CachedData) == EBreakBehavior::Break)
75     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-157600"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::ReadMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 80 · function

```
bool UE::FileSandboxCore::FWatchedSandboxRepository::ReadMetaData(const FString & InRootPath,TFunctionRef<void (const FSandboxMetaInfo &)> InProcessMetadata)
```

AST · строки 80–89

```
82 Объявляет — const int32 Index = IndexOf(InRootPath);
83 Если (CachedSandboxData.IsValidIndex(Index))
85   Вызывает InProcessMetadata(CachedSandboxData[Index].CachedData)
86   Возвращает true
88 Возвращает false
```

<a id="sym-157601"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::RescanBaseDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 91 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::RescanBaseDirectory()
```

AST · строки 91–100

```
93 Вызывает CachedSandboxData.Reset()
95 Вызывает FileSandboxCore::ForEachSandbox([this](const FString& InBaseDirectory) { AddSandboxIfExists(InBaseDirectory); return EBreakBehavior::Continue; }, BaseDirectory)
```

<a id="sym-157602"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::RescanBaseDirectory::__anon8c16a0a70202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 96 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::RescanBaseDirectory::__anon8c16a0a70202(const FString& InBaseDirectory)
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [this]
97 Вызывает AddSandboxIfExists(InBaseDirectory)
98 Возвращает EBreakBehavior::Continue
```

<a id="sym-157603"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::AddSandboxIfExists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 102 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::AddSandboxIfExists(const FString & InDirectory)
```

AST · строки 102–130

```
104 Если (!IsRootSandboxDirectory(InDirectory))
106   Завершает вызов без значения
109 Объявляет — const FString AbsPath = FPaths::ConvertRelativePathToFull(InDirectory);
110 Объявляет — TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(AbsPath);
111 Объявляет — FDateTime LastModified = GetLastModified(AbsPath);
112 Объявляет — FFileSandboxCore_VersionInfo VersionInfo = LoadVersionInfo(AbsPath);
113 Если (!MetaData || LastModified == FDateTime::MinValue() || !VersionInfo.IsInitialized())
115   Завершает вызов без значения
118 Объявляет — const int32 ExistingIndex = IndexOf(AbsPath);
119 Объявляет — FSandboxMetaInfo MetaInfo(MoveTemp(*MetaData), LastModified, MoveTemp(VersionInfo));
120 Если (CachedSandboxData.IsValidIndex(ExistingIndex))
122   Записывает в CachedSandboxData[ExistingIndex].CachedData значение MoveTemp(MetaInfo)
123   Вызывает OnSandboxMetaDataChangedDelegate.Broadcast(AbsPath)
125 Иначе
127   Вызывает CachedSandboxData.Emplace(FSandboxData{ AbsPath, MoveTemp(MetaInfo) })
128   Вызывает OnSandboxesChanged().Broadcast(FRepositoryChangedEvent{ .AddedSandboxPaths = MakeArrayView(&AbsPath, 1) })
```

<a id="sym-157604"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::IndexOf

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 132 · function

```
int32 UE::FileSandboxCore::FWatchedSandboxRepository::IndexOf(const FString & InDirectory) const
```

AST · строки 132–138

```
134 Возвращает CachedSandboxData.IndexOfByPredicate([&InDirectory](const FSandboxData& Data) { return FPaths::IsSamePath(Data.AbsPath, InDirectory); })
```

<a id="sym-157605"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::IndexOf::__anon8c16a0a70302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 135 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::IndexOf::__anon8c16a0a70302(const FSandboxData& Data)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&InDirectory]
136 Возвращает FPaths::IsSamePath(Data.AbsPath, InDirectory)
```

<a id="sym-157606"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnBaseDirectoryChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 140 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnBaseDirectoryChanged(const TArray<FFileChangeData> & InChanges)
```

AST · строки 140–146

```
142 Вызывает check(IsInGameThread())
144 Вызывает UpdateCacheFromChangedBaseDirectory(InChanges)
145 Вызывает UpdateWatchedDirectories()
```

<a id="sym-157607"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxDirectoryChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 148 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxDirectoryChanged(const TArray<FFileChangeData> & InChanges,FString InSandboxPath)
```

AST · строки 148–181

```
150 Вызывает check(IsInGameThread())
152 Объявляет — const int32 Index = IndexOf(InSandboxPath);
154 Объявляет — const bool bWasSandboxDirectoryBefore = CachedSandboxData.IsValidIndex(Index);
155 Объявляет — const bool bIsSandboxDirectory = IsRootSandboxDirectory(InSandboxPath);
156 Если (bIsSandboxDirectory && !bWasSandboxDirectoryBefore)
158   Вызывает AddSandboxIfExists(InSandboxPath)
159   Завершает вызов без значения
161 Если (!bWasSandboxDirectoryBefore)
163   Завершает вызов без значения
166 Если (!bIsSandboxDirectory)
168   Вызывает CachedSandboxData.RemoveAt(Index)
169   Вызывает OnSandboxesChanged().Broadcast(FRepositoryChangedEvent{ .RemovedSandboxPaths = MakeArrayView(&InSandboxPath, 1) })
170   Завершает вызов без значения
173 Объявляет — bool bChangedMetaData = false;
174 Объявляет — const auto SandboxNotRemoved = [this, &InSandboxPath, Index] { return CachedSandboxData.IsValidIndex(Index) && CachedSandboxData[Index].AbsPath == InSandboxPath; };
175 Обновляет bChangedMetaData операцией |= с DetectMetaDataFileChange(Index, InChanges, InSandboxPath)
176 Обновляет bChangedMetaData операцией |= с SandboxNotRemoved() && DetectManifestFileChange(Index, InChanges, InSandboxPath)
177 Если (bChangedMetaData)
179   Вызывает OnSandboxMetaDataChangedDelegate.Broadcast(InSandboxPath)
```

<a id="sym-157608"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxDirectoryChanged::__anon8c16a0a70402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 174 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxDirectoryChanged::__anon8c16a0a70402
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this, &InSandboxPath, Index]
174 Возвращает CachedSandboxData.IsValidIndex(Index) && CachedSandboxData[Index].AbsPath == InSandboxPath
```

<a id="sym-157609"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 183 · function

```
bool UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange(int32 InSandboxIndex,const TArray<FFileChangeData> & InChanges,const FString & InSandboxPath)
```

AST · строки 183–211

```
185 Объявляет — const bool bContainsUnknownOrRescan = InChanges.ContainsByPredicate([](const FFileChangeData& Change) { return Change.Action == FFileChangeData::FCA_RescanRequired || Change.Action == FFileChangeData::FCA_Unknown; });
189 Объявляет — const int32 MetadataFileChangeIndex = InChanges.IndexOfByPredicate([](const FFileChangeData& Change) { return FPaths::GetCleanFilename(Change.Filename) == GetMetadataFileName(); });
194 Если (!bContainsUnknownOrRescan && !InChanges.IsValidIndex(MetadataFileChangeIndex))
196   Возвращает false
199 Если (TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InSandboxPath))
201   Записывает в CachedSandboxData[InSandboxIndex].CachedData.UserMetaData значение MoveTemp(*MetaData)
202   Возвращает true
204 Иначе
207   Вызывает CachedSandboxData.RemoveAtSwap(InSandboxIndex)
208   Вызывает OnSandboxesChangedDelegate.Broadcast(FRepositoryChangedEvent{ .RemovedSandboxPaths = MakeArrayView(&InSandboxPath, 1) })
209   Возвращает false
```

<a id="sym-157610"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange::__anon8c16a0a70502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 186 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange::__anon8c16a0a70502(const FFileChangeData& Change)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — []
187 Возвращает Change.Action == FFileChangeData::FCA_RescanRequired || Change.Action == FFileChangeData::FCA_Unknown
```

<a id="sym-157611"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange::__anon8c16a0a70602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 190 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange::__anon8c16a0a70602(const FFileChangeData& Change)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — []
191 Возвращает FPaths::GetCleanFilename(Change.Filename) == GetMetadataFileName()
```

<a id="sym-157612"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 213 · function

```
bool UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange(int32 InSandboxIndex,const TArray<FFileChangeData> & InChanges,const FString & InSandboxPath)
```

AST · строки 213–242

```
215 Объявляет — const bool bContainsUnknownOrRescan = InChanges.ContainsByPredicate([](const FFileChangeData& Change) { return Change.Action == FFileChangeData::FCA_RescanRequired || Change.Action == FFileChangeData::FCA_Unknown; });
219 Объявляет — const int32 ManifestFileChangeIndex = InChanges.IndexOfByPredicate([](const FFileChangeData& Change) { return FPaths::GetCleanFilename(Change.Filename) == GetManifestFileName(); });
224 Если (!bContainsUnknownOrRescan && !InChanges.IsValidIndex(ManifestFileChangeIndex))
226   Возвращает false
229 Объявляет — const FDateTime LastModified = GetLastModified(InSandboxPath);
230 Если (LastModified != FDateTime::MinValue())
232   Записывает в CachedSandboxData[InSandboxIndex].CachedData.LastModified значение LastModified
233   Возвращает true
235 Иначе
238   Вызывает CachedSandboxData.RemoveAtSwap(InSandboxIndex)
239   Вызывает OnSandboxesChangedDelegate.Broadcast(FRepositoryChangedEvent{ .RemovedSandboxPaths = MakeArrayView(&InSandboxPath, 1) })
240   Возвращает false
```

<a id="sym-157613"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange::__anon8c16a0a70702

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 216 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange::__anon8c16a0a70702(const FFileChangeData& Change)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — []
217 Возвращает Change.Action == FFileChangeData::FCA_RescanRequired || Change.Action == FFileChangeData::FCA_Unknown
```

<a id="sym-157614"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange::__anon8c16a0a70802

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 220 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange::__anon8c16a0a70802(const FFileChangeData& Change)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Возвращает FPaths::GetCleanFilename(Change.Filename) == GetManifestFileName()
```

<a id="sym-157615"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnEndOfFrame

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 244 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnEndOfFrame()
```

Передаёт управление PendingDirectoryWatchersToUnregister.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает PendingDirectoryWatchersToUnregister.Reset()
```

<a id="sym-157616"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::UpdateCacheFromChangedBaseDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 249 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::UpdateCacheFromChangedBaseDirectory(const TArray<FFileChangeData> & InChanges)
```

AST · строки 249–292

```
251 Объявляет — const bool bDoFullRescan = Algo::AnyOf(InChanges, [](const FFileChangeData& Change) { const bool bIsDirectoryChange = FPaths::DirectoryExists(Change.Filename); return bIsDirectoryChange && (Change.Action == FFileChangeData::FCA_Unknown || Change.Action == FFileChangeData::FCA_RescanRequired); });
256 Если (bDoFullRescan)
258   Вызывает RescanBaseDirectory()
259   Завершает вызов без значения
262 Объявляет — TSet<FString> AlreadyProcessed;
265 Цикл — for (int32 FileIndex = InChanges.Num() - 1; FileIndex >= 0; --FileIndex)
267   Объявляет — const FFileChangeData& Change = InChanges[FileIndex];
268   Объявляет — const FString& Path = Change.Filename;
271   Если (AlreadyProcessed.Contains(Path))
273     Переходит к следующей итерации — continue;
275   Вызывает AlreadyProcessed.Add(Path)
277   Выбор ветви — switch (Change.Action)
279     Ветка FFileChangeData::FCA_Added
279       Вызывает AddSandboxIfExists(Path)
279       Выходит из ближайшего цикла или switch — break;
280     Ветка FFileChangeData::FCA_Removed
281       Если (const int32 SandboxIndex = IndexOf(Path); CachedSandboxData.IsValidIndex(SandboxIndex))
283         Вызывает CachedSandboxData.RemoveAtSwap(SandboxIndex)
284         Вызывает OnSandboxesChanged().Broadcast(FRepositoryChangedEvent{ .RemovedSandboxPaths = MakeArrayView(&Path, 1) })
286       Выходит из ближайшего цикла или switch — break;
288     Ветка FFileChangeData::FCA_Modified
288       Выходит из ближайшего цикла или switch — break;
289     Ветка default
289       Вызывает checkNoEntry()
```

<a id="sym-157617"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::UpdateCacheFromChangedBaseDirectory::__anon8c16a0a70902

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 252 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::UpdateCacheFromChangedBaseDirectory::__anon8c16a0a70902(const FFileChangeData& Change)
```

Лямбда AST · строки 252–255

```
251 Захват лямбды — []
253 Объявляет — const bool bIsDirectoryChange = FPaths::DirectoryExists(Change.Filename);
254 Возвращает bIsDirectoryChange && (Change.Action == FFileChangeData::FCA_Unknown || Change.Action == FFileChangeData::FCA_RescanRequired)
```

<a id="sym-157618"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 294 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories()
```

AST · строки 294–346

```
296 Объявляет — IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcher();
297 Если (!DirectoryWatcher)
299   Завершает вызов без значения
303 Объявляет — TArray<FScopedWatchedDirectory> Old = MoveTemp(WatchedSubDirectories);
305 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
306 Вызывает PlatformFile.IterateDirectory(*BaseDirectory, [this, &Old, DirectoryWatcher](const TCHAR* FilenameOrDirectory, const bool bIsDirectory) { if (!bIsDirectory) { return true; } const int32 ExistingIndex = Old.IndexOfByPredicate([&FilenameOrDirectory](const FScopedWatchedDirectory& WatchedDirectory) { return FPaths::IsSamePath(WatchedDirectory.GetWatchedDirectory(), FilenameOrDirectory); }); if (Old.IsValidIndex(ExistingIndex)) { WatchedSubDirectories.Emplace(MoveTemp(Old[ExistingIndex])); } else { FDelegateHandle Handle; DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( FilenameOrDirectory, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FWatchedSandboxRepository::OnSandboxDirectoryChanged, FString(FilenameOrDirectory)), Handle, IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree // We only care for the manifest and metadata file ); WatchedSubDirectories.Emplace(FilenameOrDirectory, Handle); } return true; })
339 Перебор — for (FScopedWatchedDirectory& WatchedDirectory : Old)
341   Если (WatchedDirectory.IsValid())
343     Вызывает PendingDirectoryWatchersToUnregister.Emplace(MoveTemp(WatchedDirectory))
```

<a id="sym-157619"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories::__anon8c16a0a70a02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 307 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories::__anon8c16a0a70a02(const TCHAR* FilenameOrDirectory, const bool bIsDirectory)
```

Лямбда AST · строки 307–335

```
306 Захват лямбды — [this, &Old, DirectoryWatcher]
308 Если (!bIsDirectory)
310   Возвращает true
313 Объявляет — const int32 ExistingIndex = Old.IndexOfByPredicate([&FilenameOrDirectory](const FScopedWatchedDirectory& WatchedDirectory) { return FPaths::IsSamePath(WatchedDirectory.GetWatchedDirectory(), FilenameOrDirectory); });
318 Если (Old.IsValidIndex(ExistingIndex))
320   Вызывает WatchedSubDirectories.Emplace(MoveTemp(Old[ExistingIndex]))
322 Иначе
324   Объявляет — FDelegateHandle Handle;
325   Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( FilenameOrDirectory, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FWatchedSandboxRepository::OnSandboxDirectoryChanged, FString(FilenameOrDirectory)), Handle, IDirectoryWatcher::WatchOptions::IgnoreChangesInSubtree // We only care for the manifest and metadata file )
331   Вызывает WatchedSubDirectories.Emplace(FilenameOrDirectory, Handle)
334 Возвращает true
```

<a id="sym-157620"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories::__anon8c16a0a70a02::__anon8c16a0a70b02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 314 · function

```
UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories::__anon8c16a0a70a02::__anon8c16a0a70b02(const FScopedWatchedDirectory& WatchedDirectory)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [&FilenameOrDirectory]
315 Возвращает FPaths::IsSamePath(WatchedDirectory.GetWatchedDirectory(), FilenameOrDirectory)
```

<a id="sym-157621"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxStartup

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.cpp, строка 348 · function

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxStartup(ISandboxInstance & SandboxInstance)
```

AST · строки 348–351

```
350 Вызывает AddSandboxIfExists(SandboxInstance.GetRootDirectory())
```

<a id="sym-157622"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::FWatchedSandboxRepository

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 24 · prototype

```
UE::FileSandboxCore::FWatchedSandboxRepository::FWatchedSandboxRepository(FString InBaseDirectory,ISandboxManager & InSandboxManager UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-157623"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::ForEachSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 28 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::ForEachSandbox(TFunctionRef<EBreakBehavior (const FString & InRootPath,const FSandboxMetaInfo & MetaData)> InProcessSandboxes)
```

[Разбор связанной реализации](symbols-0158.md#sym-157599)

Комментарий исходника

```
~ Begin ISandboxRepository Interface
```

<a id="sym-157624"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::NumSandboxes

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 29 · function

```
int32 UE::FileSandboxCore::FWatchedSandboxRepository::NumSandboxes() const
```

Возвращает результат CachedSandboxData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает CachedSandboxData.Num()
```

<a id="sym-157625"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::ReadMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 30 · prototype

```
bool UE::FileSandboxCore::FWatchedSandboxRepository::ReadMetaData(const FString & InRootPath,TFunctionRef<void (const FSandboxMetaInfo &)> InProcessMetadata)
```

[Разбор связанной реализации](symbols-0158.md#sym-157600)

<a id="sym-157626"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxesChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 31 · function

```
FOnSandboxesChanged & UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxesChanged()
```

Границы Ctags · строки 31–31

```
31 Возвращает OnSandboxesChangedDelegate
```

<a id="sym-157627"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxMetaDataChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 32 · function

```
FOnSandboxMetaDataChanged & UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxMetaDataChanged()
```

Границы Ctags · строки 32–32

```
32 Возвращает OnSandboxMetaDataChangedDelegate
```

<a id="sym-157628"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::RescanBaseDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 70 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::RescanBaseDirectory()
```

[Разбор связанной реализации](symbols-0158.md#sym-157601)

Комментарий исходника

```
Fully rebuilds all directory data, analzying all directory, parsing all metadata files, etc.
```

<a id="sym-157629"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::AddSandboxIfExists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 72 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::AddSandboxIfExists(const FString & InDirectory)
```

[Разбор связанной реализации](symbols-0158.md#sym-157603)

Комментарий исходника

```
Adds CachedSandboxData entry if it contains a sandbox. Also starts listening for file changes.
```

<a id="sym-157630"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::IndexOf

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 75 · prototype

```
int32 UE::FileSandboxCore::FWatchedSandboxRepository::IndexOf(const FString & InDirectory) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157604)

Комментарий исходника

```
@return Index to CachedSandboxData entry that contains the InDirectory (relative or absolute).
```

<a id="sym-157631"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnBaseDirectoryChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 78 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnBaseDirectoryChanged(const TArray<FFileChangeData> & InChanges)
```

[Разбор связанной реализации](symbols-0158.md#sym-157606)

Комментарий исходника

```
Invoked when a change is made in the base directory.
```

<a id="sym-157632"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::UpdateCacheFromChangedBaseDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 80 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::UpdateCacheFromChangedBaseDirectory(const TArray<FFileChangeData> & InChanges)
```

[Разбор связанной реализации](symbols-0158.md#sym-157616)

Комментарий исходника

```
Checks all reported changes made to directories with the goal of detecting added or removed sandboxes.
```

<a id="sym-157633"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 82 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::UpdateWatchedDirectories()
```

[Разбор связанной реализации](symbols-0158.md#sym-157618)

Комментарий исходника

```
Ensures all direct sub-directories in the base directory have a directory watcher set up.
```

<a id="sym-157634"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxDirectoryChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 85 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxDirectoryChanged(const TArray<FFileChangeData> & InChanges,FString InSandboxPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157607)

Комментарий исходника

```
Invoked when a change is made in any of the sandbox directories. Used to update metadata.
```

<a id="sym-157635"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 87 · prototype

```
bool UE::FileSandboxCore::FWatchedSandboxRepository::DetectMetaDataFileChange(int32 InSandboxIndex,const TArray<FFileChangeData> & InChanges,const FString & InSandboxPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157609)

Комментарий исходника

```
Checks whether a change has been reported on the metadata file.
```

<a id="sym-157636"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 89 · prototype

```
bool UE::FileSandboxCore::FWatchedSandboxRepository::DetectManifestFileChange(int32 InSandboxIndex,const TArray<FFileChangeData> & InChanges,const FString & InSandboxPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157612)

Комментарий исходника

```
Checks whether a change has been reported for the manifest file.
```

<a id="sym-157637"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxStartup

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 92 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnSandboxStartup(ISandboxInstance & SandboxInstance)
```

[Разбор связанной реализации](symbols-0158.md#sym-157621)

Комментарий исходника

```
Handles a sandbox being created.
```

<a id="sym-157638"></a>

## UE::FileSandboxCore::FWatchedSandboxRepository::OnEndOfFrame

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Repository/WatchedSandboxRepository.h, строка 93 · prototype

```
void UE::FileSandboxCore::FWatchedSandboxRepository::OnEndOfFrame()
```

[Разбор связанной реализации](symbols-0158.md#sym-157615)

<a id="sym-157639"></a>

## UE::FileSandboxCore::ISandboxInstance::PersistAll

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/ISandboxInstance.cpp, строка 14 · function

```
bool UE::FileSandboxCore::ISandboxInstance::PersistAll()
```

AST · строки 14–20

```
16 Объявляет — const FGatheredFileChanges FileChanges = GatherChangedFiles(EFileChangeGatherFlags::None);
17 Объявляет — const TArray<FString>& ChangedFiles = FileChanges.NonSandboxPaths;
18 Объявляет — FPersistResult Result = PersistSandbox(FPersistArgs{ ChangedFiles });
19 Возвращает Result.PersistStatus == EPersistStatus::Success
```

<a id="sym-157640"></a>

## UE::FileSandboxCore::ISandboxInstance::GatherChangedFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/ISandboxInstance.cpp, строка 22 · function

```
FGatheredFileChanges UE::FileSandboxCore::ISandboxInstance::GatherChangedFiles(EFileChangeGatherFlags InFlags) const
```

AST · строки 22–41

```
24 Объявляет — FGatheredFileChanges Result;
25 Объявляет — const EFileEnumerationFlags EnumerationFlags = EnumHasAnyFlags(InFlags, EFileChangeGatherFlags::IncludeTimestamps) ? EFileEnumerationFlags::IncludeTimestamps : EFileEnumerationFlags::None;
27 Вызывает EnumerateFileChanges([this, InFlags, &Result](const FSandboxedFileChangeInfo& InChange) { Result.NonSandboxPaths.Add(InChange.Path); if (EnumHasAnyFlags(InFlags, EFileChangeGatherFlags::IncludeChangeTypes)) { Result.FileActions.Add(InChange.Action); } if (EnumHasAnyFlags(InFlags, EFileChangeGatherFlags::IncludeTimestamps)) { Result.Timestamps.Add(InChange.Timestamp); } return EBreakBehavior::Continue; }, EnumerationFlags)
40 Возвращает Result
```

<a id="sym-157641"></a>

## UE::FileSandboxCore::ISandboxInstance::GatherChangedFiles::__anond2315d140102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/ISandboxInstance.cpp, строка 28 · function

```
UE::FileSandboxCore::ISandboxInstance::GatherChangedFiles::__anond2315d140102(const FSandboxedFileChangeInfo& InChange)
```

Лямбда AST · строки 28–39

```
27 Захват лямбды — [this, InFlags, &Result]
29 Вызывает Result.NonSandboxPaths.Add(InChange.Path)
30 Если (EnumHasAnyFlags(InFlags, EFileChangeGatherFlags::IncludeChangeTypes))
32   Вызывает Result.FileActions.Add(InChange.Action)
34 Если (EnumHasAnyFlags(InFlags, EFileChangeGatherFlags::IncludeTimestamps))
36   Вызывает Result.Timestamps.Add(InChange.Timestamp)
38 Возвращает EBreakBehavior::Continue
```

<a id="sym-157642"></a>

## UE::FileSandboxCore::ISandboxInstance::HasFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/ISandboxInstance.cpp, строка 43 · function

```
bool UE::FileSandboxCore::ISandboxInstance::HasFileChanges() const
```

AST · строки 43–52

```
45 Объявляет — bool bHasChanges = false;
46 Вызывает EnumerateFileChanges([&bHasChanges](const FSandboxedFileChangeInfo& InChange) { bHasChanges = true; return EBreakBehavior::Break; })
51 Возвращает bHasChanges
```

<a id="sym-157643"></a>

## UE::FileSandboxCore::ISandboxInstance::HasFileChanges::__anond2315d140202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/ISandboxInstance.cpp, строка 47 · function

```
UE::FileSandboxCore::ISandboxInstance::HasFileChanges::__anond2315d140202(const FSandboxedFileChangeInfo& InChange)
```

Лямбда AST · строки 47–50

```
46 Захват лямбды — [&bHasChanges]
48 Записывает в bHasChanges значение true
49 Возвращает EBreakBehavior::Break
```

<a id="sym-157644"></a>

## UE::FileSandboxCore::DiffDetail::AnalyzeFilesMarkedRemoved

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 24 · function

```
void UE::FileSandboxCore::DiffDetail::AnalyzeFilesMarkedRemoved(IPlatformFile & InPlatformFile,const TRangeType & InFilesMarkedForRemove,TFunctionRef<EBreakBehavior (const FNonSandboxPath &)> InHandleRemovedFile)
```

AST · строки 24–37

```
29 Перебор — for (const FNonSandboxPath& PathMarkedRemoved : InFilesMarkedForRemove)
31   Если (InPlatformFile.FileExists(*PathMarkedRemoved) && InHandleRemovedFile(PathMarkedRemoved) == EBreakBehavior::Break)
34     Завершает вызов без значения
```

<a id="sym-157645"></a>

## UE::FileSandboxCore::AnalyzeFilesMarkedRemoved

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 40 · function

```
void UE::FileSandboxCore::AnalyzeFilesMarkedRemoved(IPlatformFile & InPlatformFile,const TSet<FNonSandboxPath> & InFilesMarkedForRemove,TFunctionRef<EBreakBehavior (const FNonSandboxPath &)> InHandleRemovedFile)
```

Передаёт управление DiffDetail::AnalyzeFilesMarkedRemoved с аргументами InPlatformFile, InFilesMarkedForRemove, InHandleRemovedFile. Сам вызов записан как отдельная инструкция.

AST · строки 40–47

```
46 Вызывает DiffDetail::AnalyzeFilesMarkedRemoved(InPlatformFile, InFilesMarkedForRemove, InHandleRemovedFile)
```

<a id="sym-157646"></a>

## UE::FileSandboxCore::AnalyzeFilesMarkedRemoved

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 49 · function

```
void UE::FileSandboxCore::AnalyzeFilesMarkedRemoved(IPlatformFile & InPlatformFile,const TConstArrayView<FNonSandboxPath> & InFilesMarkedForRemove,TFunctionRef<EBreakBehavior (const FNonSandboxPath &)> InHandleRemovedFile)
```

Передаёт управление DiffDetail::AnalyzeFilesMarkedRemoved с аргументами InPlatformFile, InFilesMarkedForRemove, InHandleRemovedFile. Сам вызов записан как отдельная инструкция.

AST · строки 49–55

```
54 Вызывает DiffDetail::AnalyzeFilesMarkedRemoved(InPlatformFile, InFilesMarkedForRemove, InHandleRemovedFile)
```

<a id="sym-157647"></a>

## UE::FileSandboxCore::ScanForEditedOrAddedFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 57 · function

```
void UE::FileSandboxCore::ScanForEditedOrAddedFiles(IPlatformFile & InPlatformFile,const FSandboxedPlatformFilePath & InSandboxMountPoint,TFunctionRef<FHandleFilePathSignature> InHandleEditedFile,TFunctionRef<FHandleFilePathSignature> InHandleAddedFile)
```

AST · строки 57–88

```
64 Вызывает InPlatformFile.IterateDirectoryRecursively(*InSandboxMountPoint.GetSandboxPath(), [&InPlatformFile, &InSandboxMountPoint, &InHandleEditedFile, &InHandleAddedFile] (const TCHAR* InFilenameOrDirectory, const bool InIsDirectory) -> bool { if (InIsDirectory) { return true; } const FSandboxedPlatformFilePath Path = FSandboxedPlatformFilePath::CreateNonSandboxPath( FPaths::ConvertRelativePathToFull(InFilenameOrDirectory), InSandboxMountPoint ); const FString& NonSandboxPath = Path.GetNonSandboxPath(); const bool bWasEdited = InPlatformFile.FileExists(*NonSandboxPath); if (bWasEdited) { return InHandleEditedFile(Path) == EBreakBehavior::Continue; } else { return InHandleAddedFile(Path) == EBreakBehavior::Continue; } })
```

<a id="sym-157648"></a>

## UE::FileSandboxCore::ScanForEditedOrAddedFiles::__anon7f0b9c2a0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 67 · function

```
bool UE::FileSandboxCore::ScanForEditedOrAddedFiles::__anon7f0b9c2a0102(const TCHAR* InFilenameOrDirectory, const bool InIsDirectory)
```

Лямбда AST · строки 67–87

```
65 Захват лямбды — [&InPlatformFile, &InSandboxMountPoint, &InHandleEditedFile, &InHandleAddedFile]
68 Если (InIsDirectory)
70   Возвращает true
73 Объявляет — const FSandboxedPlatformFilePath Path = FSandboxedPlatformFilePath::CreateNonSandboxPath( FPaths::ConvertRelativePathToFull(InFilenameOrDirectory), InSandboxMountPoint );
76 Объявляет — const FString& NonSandboxPath = Path.GetNonSandboxPath();
78 Объявляет — const bool bWasEdited = InPlatformFile.FileExists(*NonSandboxPath);
79 Если (bWasEdited)
81   Возвращает InHandleEditedFile(Path) == EBreakBehavior::Continue
83 Иначе
85   Возвращает InHandleAddedFile(Path) == EBreakBehavior::Continue
```

<a id="sym-157649"></a>

## UE::FileSandboxCore::ScanForEditedOrAddedFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 90 · function

```
void UE::FileSandboxCore::ScanForEditedOrAddedFiles(IPlatformFile & InPlatformFile,TConstArrayView<FSandboxMountPoint> InSandboxMountPoints,TFunctionRef<FHandleFilePathSignature> InHandleEditedFile,TFunctionRef<FHandleFilePathSignature> InHandleAddedFile)
```

AST · строки 90–101

```
97 Перебор — for (const FSandboxMountPoint& MountPoint : InSandboxMountPoints)
99   Вызывает ScanForEditedOrAddedFiles(InPlatformFile, MountPoint.Path, InHandleEditedFile, InHandleAddedFile)
```

<a id="sym-157650"></a>

## UE::FileSandboxCore::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 103 · function

```
void UE::FileSandboxCore::EnumerateFileChanges(IPlatformFile & InPlatformFile,const FString & InSandboxRootPath,const FFileSandboxCore_ManifestData & InManifest,TFunctionRef<FProcessFileChangeSignature> InProcess,EFileEnumerationFlags InFlags)
```

AST · строки 103–154

```
111 Объявляет — const auto ProcessChange = [&InSandboxRootPath, &InManifest, &InProcess, InFlags](const FString& InNonSandboxPath, ESandboxFileChange InAction) { FSandboxedFileChangeInfo Info{ InNonSandboxPath, InAction }; if (EnumHasAnyFlags(InFlags, EFileEnumerationFlags::IncludeTimestamps)) { Info.Timestamp = GetSandboxTimestamp(InNonSandboxPath, InSandboxRootPath, InManifest).Get(FDateTime::MinValue()); } return InProcess(Info); };
121 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
122 Вызывает AnalyzeFilesMarkedRemoved(InPlatformFile, InManifest.DeletedFiles.GetFiles(), [&ProcessChange, &BreakBehavior](const FString& InFile) { BreakBehavior = ProcessChange(InFile, ESandboxFileChange::Removed); return BreakBehavior; })
127 Если (BreakBehavior == EBreakBehavior::Break)
129   Завершает вызов без значения
132 Объявляет — const auto ProcessMountPoint = [&InSandboxRootPath, &ProcessChange, &InPlatformFile, &BreakBehavior] (const FString& InAssetPath, const FString& InFilesystemPath) { const FSandboxedPlatformFilePath MountPoint = FSandboxedPlatformFilePath::CreateMountPoint( GetSandboxMountPointRoot(InSandboxRootPath), InAssetPath, InFilesystemPath ); const auto HandleEdited = [&ProcessChange, &BreakBehavior](const FSandboxedPlatformFilePath& InPath) { BreakBehavior = ProcessChange(InPath.GetNonSandboxPath(), ESandboxFileChange::Edited); return BreakBehavior; }; const auto HandleAdded = [&ProcessChange, &BreakBehavior](const FSandboxedPlatformFilePath& InPath) { BreakBehavior = ProcessChange(InPath.GetNonSandboxPath(), ESandboxFileChange::Added); return BreakBehavior; }; ScanForEditedOrAddedFiles(InPlatformFile, MountPoint, HandleEdited, HandleAdded); return BreakBehavior; };
153 Вызывает EnumerateMountPoints(ProcessMountPoint)
```

<a id="sym-157651"></a>

## UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 112 · function

```
UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0202(const FString& InNonSandboxPath, ESandboxFileChange InAction)
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — [&InSandboxRootPath, &InManifest, &InProcess, InFlags]
113 Объявляет — FSandboxedFileChangeInfo Info{ InNonSandboxPath, InAction };
114 Если (EnumHasAnyFlags(InFlags, EFileEnumerationFlags::IncludeTimestamps))
116   Записывает в Info.Timestamp значение GetSandboxTimestamp(InNonSandboxPath, InSandboxRootPath, InManifest).Get(FDateTime::MinValue())
118 Возвращает InProcess(Info)
```

<a id="sym-157652"></a>

## UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 123 · function

```
UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0302(const FString& InFile)
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [&ProcessChange, &BreakBehavior]
124 Записывает в BreakBehavior значение ProcessChange(InFile, ESandboxFileChange::Removed)
125 Возвращает BreakBehavior
```

<a id="sym-157653"></a>

## UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 134 · function

```
UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0402(const FString& InAssetPath, const FString& InFilesystemPath)
```

Лямбда AST · строки 134–152

```
132 Захват лямбды — [&InSandboxRootPath, &ProcessChange, &InPlatformFile, &BreakBehavior]
135 Объявляет — const FSandboxedPlatformFilePath MountPoint = FSandboxedPlatformFilePath::CreateMountPoint( GetSandboxMountPointRoot(InSandboxRootPath), InAssetPath, InFilesystemPath );
139 Объявляет — const auto HandleEdited = [&ProcessChange, &BreakBehavior](const FSandboxedPlatformFilePath& InPath) { BreakBehavior = ProcessChange(InPath.GetNonSandboxPath(), ESandboxFileChange::Edited); return BreakBehavior; };
144 Объявляет — const auto HandleAdded = [&ProcessChange, &BreakBehavior](const FSandboxedPlatformFilePath& InPath) { BreakBehavior = ProcessChange(InPath.GetNonSandboxPath(), ESandboxFileChange::Added); return BreakBehavior; };
150 Вызывает ScanForEditedOrAddedFiles(InPlatformFile, MountPoint, HandleEdited, HandleAdded)
151 Возвращает BreakBehavior
```

<a id="sym-157654"></a>

## UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0402::__anon7f0b9c2a0502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 140 · function

```
UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0402::__anon7f0b9c2a0502(const FSandboxedPlatformFilePath& InPath)
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [&ProcessChange, &BreakBehavior]
141 Записывает в BreakBehavior значение ProcessChange(InPath.GetNonSandboxPath(), ESandboxFileChange::Edited)
142 Возвращает BreakBehavior
```

<a id="sym-157655"></a>

## UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0402::__anon7f0b9c2a0602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.cpp, строка 145 · function

```
UE::FileSandboxCore::EnumerateFileChanges::__anon7f0b9c2a0402::__anon7f0b9c2a0602(const FSandboxedPlatformFilePath& InPath)
```

Лямбда AST · строки 145–148

```
144 Захват лямбды — [&ProcessChange, &BreakBehavior]
146 Записывает в BreakBehavior значение ProcessChange(InPath.GetNonSandboxPath(), ESandboxFileChange::Added)
147 Возвращает BreakBehavior
```

<a id="sym-157656"></a>

## UE::FileSandboxCore::AnalyzeFilesMarkedRemoved

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.h, строка 31 · prototype

```
void UE::FileSandboxCore::AnalyzeFilesMarkedRemoved(IPlatformFile & InPlatformFile,const TSet<FNonSandboxPath> & InFilesMarkedForRemove,TFunctionRef<EBreakBehavior (const FNonSandboxPath &)> InHandleRemovedFile)
```

[Разбор связанной реализации](symbols-0158.md#sym-157645)

Комментарий исходника

```
Analyzes the file action the sandbox system would perform on files previously marked for remove.
This compares whether the non-sandbox path still exists, i.e. whether the file was already removed (externally).

This is useful if you're the state from the manifest file and need to compare against the current disk state.

@param InPlatformFile The lower level platform file, i.e. the one that FSandboxPlatformFile wraps.
@param InFilesMarkedForRemove The files to analyze.
@param InHandleRemovedFile Invoked for each file that still should be marked as removed.
```

<a id="sym-157657"></a>

## UE::FileSandboxCore::AnalyzeFilesMarkedRemoved

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.h, строка 36 · prototype

```
void UE::FileSandboxCore::AnalyzeFilesMarkedRemoved(IPlatformFile & InPlatformFile,const TConstArrayView<FNonSandboxPath> & InFilesMarkedForRemove,TFunctionRef<EBreakBehavior (const FNonSandboxPath &)> InHandleRemovedFile)
```

[Разбор связанной реализации](symbols-0158.md#sym-157646)

<a id="sym-157658"></a>

## UE::FileSandboxCore::ScanForEditedOrAddedFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.h, строка 53 · prototype

```
void UE::FileSandboxCore::ScanForEditedOrAddedFiles(IPlatformFile & InPlatformFile,const FSandboxedPlatformFilePath & InSandboxMountPoint,TFunctionRef<FHandleFilePathSignature> InHandleEditedFile,TFunctionRef<FHandleFilePathSignature> InHandleAddedFile)
```

[Разбор связанной реализации](symbols-0158.md#sym-157647)

Комментарий исходника

```
Recursively iterates the files in the mount point and determines whether the present files would be
- editing the non-sandbox counterpart, or
- adding a new file to the non-sandbox.
This is useful if you're the state from the manifest file and need to compare against the current disk state.

@param InPlatformFile The lower level platform file, i.e. the one that FSandboxPlatformFile wraps.
@param InSandboxMountPoint The sandbox mountpoint
@param InHandleEditedFile Invoked for each file that should be marked as edited.
@param InHandleAddedFile Invoked for each file that should be marked as added.
```

<a id="sym-157659"></a>

## UE::FileSandboxCore::ScanForEditedOrAddedFiles

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.h, строка 61 · prototype

```
void UE::FileSandboxCore::ScanForEditedOrAddedFiles(IPlatformFile & InPlatformFile,TConstArrayView<FSandboxMountPoint> InSandboxMountPoints,TFunctionRef<FHandleFilePathSignature> InHandleEditedFile,TFunctionRef<FHandleFilePathSignature> InHandleAddedFile)
```

[Разбор связанной реализации](symbols-0158.md#sym-157649)

Комментарий исходника

```
Utility overload for FSandboxPlatformFile to pass in all of its mount points.
```

<a id="sym-157660"></a>

## UE::FileSandboxCore::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiffUtils.h, строка 73 · prototype

```
void UE::FileSandboxCore::EnumerateFileChanges(IPlatformFile & InPlatformFile,const FString & InSandboxRootPath,const FFileSandboxCore_ManifestData & InManifest,TFunctionRef<EBreakBehavior (const FSandboxedFileChangeInfo & InFileInfo)> InProcess,EFileEnumerationFlags InFlags=EFileEnumerationFlags::All)
```

Комментарий исходника

```
Shared logic for determining the effective file changes.
@see ISandboxInstance::EnumerateFileChanges.
@see ISandboxManager::EnumerateFileChanges.
```

<a id="sym-157661"></a>

## UE::FileSandboxCore::DiscardDetail::ShouldDiscardFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.cpp, строка 20 · function

```
bool UE::FileSandboxCore::DiscardDetail::ShouldDiscardFile(TConstArrayView<FString> InFilesToDiscard,const FString & InFile)
```

AST · строки 20–26

```
22 Возвращает InFilesToDiscard.IsEmpty() || InFilesToDiscard.ContainsByPredicate([&InFile](const FString& InDiscardableFile) { return FPaths::IsSamePath(InDiscardableFile, InFile); })
```

<a id="sym-157662"></a>

## UE::FileSandboxCore::DiscardDetail::ShouldDiscardFile::__anon053efd6b0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.cpp, строка 23 · function

```
UE::FileSandboxCore::DiscardDetail::ShouldDiscardFile::__anon053efd6b0102(const FString& InDiscardableFile)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [&InFile]
24 Возвращает FPaths::IsSamePath(InDiscardableFile, InFile)
```

<a id="sym-157663"></a>

## UE::FileSandboxCore::DiscardDetail::ShouldDiscardFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.cpp, строка 27 · function

```
bool UE::FileSandboxCore::DiscardDetail::ShouldDiscardFile(TConstArrayView<FString> InFilesToDiscard,const FSandboxedPlatformFilePath & InFile)
```

AST · строки 27–30

```
29 Возвращает ShouldDiscardFile(InFilesToDiscard, InFile.GetNonSandboxPath())
```

<a id="sym-157664"></a>

## UE::FileSandboxCore::DiscardAddedAndModifiedPaths

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.cpp, строка 33 · function

```
void UE::FileSandboxCore::DiscardAddedAndModifiedPaths(TConstArrayView<FString> InFilesToDiscard,TConstArrayView<FSandboxMountPoint> InMountPoints,IPlatformFile & InLowerLevel,TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FSandboxedPlatformFilePath & Path,EFileChangeAction Action)> InProcessFileChangeCallback)
```

AST · строки 33–100

```
40 Объявляет — const auto HandleEditedFile = [&](const FSandboxedPlatformFilePath& InPath) { if (!DiscardDetail::ShouldDiscardFile(InFilesToDiscard, InPath)) { return EBreakBehavior::Continue; } // If this file maps to a package then we need to flush its linker so that we can remove the file from the sandbox FName PackageName; FlushPackageFile(InPath.GetNonSandboxPath(), &PackageName, false); if (!PackageName.IsNone()) { OutPackagesPendingPurge.Remove(PackageName); OutPackagesPendingHotReload.Add(PackageName); } InProcessFileChangeCallback(InPath, EFileChangeAction::Modified); return EBreakBehavior::Continue; };
61 Объявляет — const auto HandleAddedFile = [&](const FSandboxedPlatformFilePath& InPath) { if (!DiscardDetail::ShouldDiscardFile(InFilesToDiscard, InPath)) { return EBreakBehavior::Continue; } // If this file maps to a package then we need to flush its linker so that we can remove the file from the sandbox FName PackageName; FlushPackageFile(InPath.GetNonSandboxPath(), &PackageName, false); if (!PackageName.IsNone()) { OutPackagesPendingPurge.Add(PackageName); OutPackagesPendingHotReload.Remove(PackageName); } InProcessFileChangeCallback(InPath, EFileChangeAction::Removed); return EBreakBehavior::Continue; };
82 Вызывает ScanForEditedOrAddedFiles(InLowerLevel, InMountPoints, HandleEditedFile, HandleAddedFile)
```

<a id="sym-157665"></a>

## UE::FileSandboxCore::DiscardAddedAndModifiedPaths::__anon053efd6b0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.cpp, строка 41 · function

```
UE::FileSandboxCore::DiscardAddedAndModifiedPaths::__anon053efd6b0202(const FSandboxedPlatformFilePath& InPath)
```

Лямбда AST · строки 41–59

```
40 Захват лямбды — [&]
42 Если (!DiscardDetail::ShouldDiscardFile(InFilesToDiscard, InPath))
44   Возвращает EBreakBehavior::Continue
48 Объявляет — FName PackageName;
49 Вызывает FlushPackageFile(InPath.GetNonSandboxPath(), &PackageName, false)
51 Если (!PackageName.IsNone())
53   Вызывает OutPackagesPendingPurge.Remove(PackageName)
54   Вызывает OutPackagesPendingHotReload.Add(PackageName)
57 Вызывает InProcessFileChangeCallback(InPath, EFileChangeAction::Modified)
58 Возвращает EBreakBehavior::Continue
```

<a id="sym-157666"></a>

## UE::FileSandboxCore::DiscardAddedAndModifiedPaths::__anon053efd6b0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.cpp, строка 62 · function

```
UE::FileSandboxCore::DiscardAddedAndModifiedPaths::__anon053efd6b0302(const FSandboxedPlatformFilePath& InPath)
```

Лямбда AST · строки 62–80

```
61 Захват лямбды — [&]
63 Если (!DiscardDetail::ShouldDiscardFile(InFilesToDiscard, InPath))
65   Возвращает EBreakBehavior::Continue
69 Объявляет — FName PackageName;
70 Вызывает FlushPackageFile(InPath.GetNonSandboxPath(), &PackageName, false)
72 Если (!PackageName.IsNone())
74   Вызывает OutPackagesPendingPurge.Add(PackageName)
75   Вызывает OutPackagesPendingHotReload.Remove(PackageName)
78 Вызывает InProcessFileChangeCallback(InPath, EFileChangeAction::Removed)
79 Возвращает EBreakBehavior::Continue
```

<a id="sym-157667"></a>

## UE::FileSandboxCore::__anon130bcfd00102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.h, строка 24 · function

```
UE::FileSandboxCore::__anon130bcfd00102(const FSandboxedPlatformFilePath&, EFileChangeAction)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Пустое тело функции.
```

<a id="sym-157668"></a>

## UE::FileSandboxCore::DiscardAddedAndModifiedPaths

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/DiscardUtils.h, строка 20 · prototype

```
void UE::FileSandboxCore::DiscardAddedAndModifiedPaths(TConstArrayView<FString> InFilesToDiscard,TConstArrayView<FSandboxMountPoint> InMountPoints,IPlatformFile & InLowerLevel,TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FSandboxedPlatformFilePath & Path,EFileChangeAction Action)> InProcessFileChangeCallback=[](const FSandboxedPlatformFilePath &,EFileChangeAction){})
```

[Разбор связанной реализации](symbols-0158.md#sym-157664)

Комментарий исходника

```
Discards files that have been added or edited in the sandbox.
@param InFilesToDiscard Relative or absolute non-sandbox paths. If left empty, revert all files.
```

<a id="sym-157669"></a>

## UE::FileSandboxCore::FLogPersistFeedback::StartFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 17 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::StartFile(const TCHAR * InFilename)
```

Передаёт управление UE_LOGF с аргументами LogFileSandbox, Verbose, "Starting persist for file '%ls'", InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UE_LOGF(LogFileSandbox, Verbose, "Starting persist for file '%ls'", InFilename)
```

<a id="sym-157670"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleSuccess

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 21 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleSuccess(const TCHAR * InFilename)
```

Передаёт управление UE_LOGF с аргументами LogFileSandbox, Verbose, "Persisted file '%ls'", InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает UE_LOGF(LogFileSandbox, Verbose, "Persisted file '%ls'", InFilename)
```

<a id="sym-157671"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_CheckoutNotAllowed

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 25 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_CheckoutNotAllowed(const TCHAR * InFilename)
```

Передаёт управление UE_LOGF с аргументами LogFileSandbox, Warning, "Checkout of file '%ls' from revision control was not allowed when persisting sandbox state!", InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает UE_LOGF(LogFileSandbox, Warning, "Checkout of file '%ls' from revision control was not allowed when persisting sandbox state!", InFilename)
```

<a id="sym-157672"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_Checkout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 29 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_Checkout(const TCHAR * InFilename)
```

Передаёт управление UE_LOGF с аргументами LogFileSandbox, Warning, "Failed to checkout file '%ls' from revision control when persisting sandbox state!", InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает UE_LOGF(LogFileSandbox, Warning, "Failed to checkout file '%ls' from revision control when persisting sandbox state!", InFilename)
```

<a id="sym-157673"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_Revert

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 33 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_Revert(const TCHAR * InFilename)
```

Передаёт управление UE_LOGF с аргументами LogFileSandbox, Warning, "Failed to revert file '%ls' from revision control when persisting sandbox state!", InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает UE_LOGF(LogFileSandbox, Warning, "Failed to revert file '%ls' from revision control when persisting sandbox state!", InFilename)
```

<a id="sym-157674"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_MarkForAdd

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 37 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_MarkForAdd(const TCHAR * InFilename)
```

Передаёт управление UE_LOGF с аргументами LogFileSandbox, Warning, "Failed to add file '%ls' to revision control when persisting sandbox state!", InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает UE_LOGF(LogFileSandbox, Warning, "Failed to add file '%ls' to revision control when persisting sandbox state!", InFilename)
```

<a id="sym-157675"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_DeleteSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 41 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_DeleteSCC(const TCHAR * InFilename)
```

Передаёт управление UE_LOGF с аргументами LogFileSandbox, Warning, "Failed to delete file '%ls' from revision control when persisting sandbox state!", InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает UE_LOGF(LogFileSandbox, Warning, "Failed to delete file '%ls' from revision control when persisting sandbox state!", InFilename)
```

<a id="sym-157676"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_MakeWritable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 45 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_MakeWritable(const TCHAR * InFilename)
```

AST · строки 45–48

```
47 Вызывает UE_LOGF(LogFileSandbox, Warning, "Failed to make '%ls' writeable using file system when persisting sandbox state! %ls", InFilename, *GetErrorMessage())
```

<a id="sym-157677"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 49 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_MoveFile(const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

AST · строки 49–53

```
51 Объявляет — const uint32 LastErrorCode = FPlatformMisc::GetLastError();
52 Вызывает UE_LOGF(LogFileSandbox, Warning, "Failed to move file '%ls' to '%ls' using file system when persisting sandbox state! %ls", InFromFilename, InToFilename, *GetErrorMessage())
```

<a id="sym-157678"></a>

## UE::FileSandboxCore::FLogPersistFeedback::HandleError_DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 54 · function

```
void UE::FileSandboxCore::FLogPersistFeedback::HandleError_DeleteFile(const TCHAR * InFilename)
```

AST · строки 54–58

```
56 Объявляет — const uint32 LastErrorCode = FPlatformMisc::GetLastError();
57 Вызывает UE_LOGF(LogFileSandbox, Warning, "Failed to delete file '%ls' using file system when persisting sandbox state! %ls", InFilename, *GetErrorMessage())
```

<a id="sym-157679"></a>

## UE::FileSandboxCore::FLogPersistFeedback::GetErrorMessage

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/LogPersistFeedback.h, строка 63 · function

```
FString UE::FileSandboxCore::FLogPersistFeedback::GetErrorMessage()
```

AST · строки 63–69

```
65 Объявляет — const uint32 LastErrorCode = FPlatformMisc::GetLastError();
66 Объявляет — TCHAR ErrorBuffer[1024];
67 Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastErrorCode)
68 Возвращает FString::Printf(TEXT("GetLastError: %d - %s"), LastErrorCode, ErrorBuffer)
```

<a id="sym-157680"></a>

## UE::FileSandboxCore::PersistDetail::TryCheckout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.cpp, строка 17 · function

```
bool UE::FileSandboxCore::PersistDetail::TryCheckout(ISourceControlProvider & InSourceControlProvider,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const FSourceControlStateRef & ToFileSCCState)
```

AST · строки 17–43

```
23 Объявляет — const bool bIsCheckoutDisallowed = InSourceControlProvider.UsesCheckout() && !ToFileSCCState->IsCheckedOut() && !ToFileSCCState->CanCheckout();
24 Если (bIsCheckoutDisallowed)
26   Вызывает InErrorHandler.HandleError_CheckoutNotAllowed(InToFilename)
27   Возвращает false
30 Если (ToFileSCCState->CanCheckout() && InSourceControlProvider.UsesCheckout())
32   Объявляет — TArray<FString> FilesToBeCheckedOut;
33   Вызывает FilesToBeCheckedOut.Add(InToFilename)
35   Если (InSourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), FilesToBeCheckedOut) != ECommandResult::Succeeded)
37     Вызывает InErrorHandler.HandleError_Checkout(InToFilename)
38     Возвращает false
42 Возвращает true
```

<a id="sym-157681"></a>

## UE::FileSandboxCore::AddFileWithSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.cpp, строка 46 · function

```
bool UE::FileSandboxCore::AddFileWithSCC(IPlatformFile & InPlatformFile,ISourceControlProvider & InSourceControlProvider,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename,EPersistFlags InFlags)
```

AST · строки 46–82

```
52 Если (!MoveSandboxFileToNonSandbox(InPlatformFile, InErrorHandler, InToFilename, InFromFilename, InFlags))
54   Возвращает false
58 Объявляет — const FSourceControlStatePtr ToFileSCCState = InSourceControlProvider.IsEnabled() ? InSourceControlProvider.GetState(InToFilename, EStateCacheUsage::ForceUpdate) : nullptr;
60 Если (ToFileSCCState && !ToFileSCCState->IsSourceControlled())
62   Объявляет — const TArray<FString> FilesToBeAdded { InToFilename };
63   Если (InSourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), FilesToBeAdded) != ECommandResult::Succeeded)
65     Вызывает InErrorHandler.HandleError_MarkForAdd(InToFilename)
66     Возвращает false
70 Иначе
70   Если (ToFileSCCState && ToFileSCCState->IsDeleted())
72     Если (InSourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), InToFilename) != ECommandResult::Succeeded)
74       Вызывает InErrorHandler.HandleError_Revert(InToFilename)
75       Возвращает false
78     Возвращает PersistDetail::TryCheckout(InSourceControlProvider, InErrorHandler, InToFilename, ToFileSCCState.ToSharedRef())
81 Возвращает true
```

<a id="sym-157682"></a>

## UE::FileSandboxCore::EditFileWithSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.cpp, строка 84 · function

```
bool UE::FileSandboxCore::EditFileWithSCC(IPlatformFile & InPlatformFile,ISourceControlProvider & InSourceControlProvider,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename,bool bMarkWriteable,EPersistFlags InFlags)
```

AST · строки 84–113

```
91 Объявляет — const FSourceControlStatePtr ToFileSCCState = InSourceControlProvider.IsEnabled() ? InSourceControlProvider.GetState(InToFilename, EStateCacheUsage::ForceUpdate) : nullptr;
94 Если (ToFileSCCState && ToFileSCCState->IsSourceControlled())
97   Если (!ToFileSCCState->IsAdded() && !PersistDetail::TryCheckout(InSourceControlProvider, InErrorHandler, InToFilename, ToFileSCCState.ToSharedRef()))
100     Возвращает false
103 Иначе
103   Если (bMarkWriteable)
105     Если (InPlatformFile.FileExists(InToFilename) && !InPlatformFile.SetReadOnly(InToFilename, false))
107       Вызывает InErrorHandler.HandleError_MakeWritable(InToFilename)
108       Возвращает false
112 Возвращает MoveSandboxFileToNonSandbox(InPlatformFile, InErrorHandler, InToFilename, InFromFilename, InFlags)
```

<a id="sym-157683"></a>

## UE::FileSandboxCore::DeleteFileWithSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.cpp, строка 115 · function

```
bool UE::FileSandboxCore::DeleteFileWithSCC(IPlatformFile & InPlatformFile,ISourceControlProvider & InSourceControlProvider,IPersistFeedback & InErrorHandler,const TCHAR * InFilename)
```

AST · строки 115–152

```
120 Вызывает FlushPackageFile(InFilename)
123 Объявляет — const FSourceControlStatePtr FileSCCState = InSourceControlProvider.IsEnabled() ? InSourceControlProvider.GetState(InFilename, EStateCacheUsage::ForceUpdate) : nullptr;
126 Если (FileSCCState && FileSCCState->IsSourceControlled())
128   Объявляет — const bool bAdded = FileSCCState->IsAdded();
130   Объявляет — const bool bCanRevert = bAdded || FileSCCState->IsCheckedOut();
131   Если (bCanRevert && InSourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), InFilename) != ECommandResult::Succeeded)
133     Вызывает InErrorHandler.HandleError_Revert(InFilename)
134     Возвращает false
138   Если (!bAdded && InSourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), InFilename) != ECommandResult::Succeeded)
140     Вызывает InErrorHandler.HandleError_DeleteSCC(InFilename)
141     Возвращает false
146 Если (InPlatformFile.FileExists(InFilename) && !InPlatformFile.DeleteFile(InFilename))
148   Вызывает InErrorHandler.HandleError_DeleteFile(InFilename)
149   Возвращает false
151 Возвращает true
```

<a id="sym-157684"></a>

## UE::FileSandboxCore::PersistDetail::CopyFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.cpp, строка 156 · function

```
bool UE::FileSandboxCore::PersistDetail::CopyFile(IPlatformFile & InPlatformFile,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

AST · строки 156–164

```
158 Если (!InPlatformFile.CopyFile(InToFilename, InFromFilename, EPlatformFileRead::None, EPlatformFileWrite::AttemptDeleteAndCreate))
160   Вызывает InErrorHandler.HandleError_MoveFile(InToFilename, InFromFilename)
161   Возвращает false
163 Возвращает true
```

<a id="sym-157685"></a>

## UE::FileSandboxCore::PersistDetail::MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.cpp, строка 166 · function

```
bool UE::FileSandboxCore::PersistDetail::MoveFile(IPlatformFile & InPlatformFile,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename)
```

AST · строки 166–189

```
168 Объявляет — bool bSuccess = true;
171 Вызывает FlushPackageFile(InToFilename)
174 Если (InPlatformFile.FileExists(InToFilename))
177   Обновляет bSuccess операцией &= с !InPlatformFile.IsReadOnly(InToFilename) || InPlatformFile.SetReadOnly(InToFilename, false)
178   Обновляет bSuccess операцией &= с InPlatformFile.DeleteFile(InToFilename)
181 Обновляет bSuccess операцией &= с InPlatformFile.MoveFile(InToFilename, InFromFilename)
183 Если (!bSuccess)
185   Вызывает InErrorHandler.HandleError_MoveFile(InToFilename, InFromFilename)
188 Возвращает bSuccess
```

<a id="sym-157686"></a>

## UE::FileSandboxCore::MoveSandboxFileToNonSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.cpp, строка 192 · function

```
bool UE::FileSandboxCore::MoveSandboxFileToNonSandbox(IPlatformFile & InPlatformFile,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename,EPersistFlags InFlags)
```

AST · строки 192–208

```
198 Объявляет — const FString ToFileDir = FPaths::GetPath(InToFilename);
199 Если (!InPlatformFile.CreateDirectoryTree(*ToFileDir))
201   Вызывает InErrorHandler.HandleError_MoveFile(InToFilename, InFromFilename)
202   Возвращает false
205 Возвращает EnumHasAnyFlags(InFlags, EPersistFlags::RetainChangedFiles) ? PersistDetail::CopyFile(InPlatformFile, InErrorHandler, InToFilename, InFromFilename) : PersistDetail::MoveFile(InPlatformFile, InErrorHandler, InToFilename, InFromFilename)
```

<a id="sym-157687"></a>

## UE::FileSandboxCore::ENUM_CLASS_FLAGS

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.h, строка 28 · prototype

```
UE::FileSandboxCore::ENUM_CLASS_FLAGS(EPersistFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-157688"></a>

## UE::FileSandboxCore::AddFileWithSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.h, строка 31 · prototype

```
bool UE::FileSandboxCore::AddFileWithSCC(IPlatformFile & InPlatformFile,ISourceControlProvider & InSourceControlProvider,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename,EPersistFlags InFlags=EPersistFlags::None)
```

[Разбор связанной реализации](symbols-0158.md#sym-157681)

Комментарий исходника

```
Persists a file that is missing from the non-sandbox but exists in the sandbox. Registers the changes with Source Control if enabled.
```

<a id="sym-157689"></a>

## UE::FileSandboxCore::EditFileWithSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.h, строка 37 · prototype

```
bool UE::FileSandboxCore::EditFileWithSCC(IPlatformFile & InPlatformFile,ISourceControlProvider & InSourceControlProvider,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename,bool bMarkWriteable,EPersistFlags InFlags=EPersistFlags::None)
```

[Разбор связанной реализации](symbols-0158.md#sym-157682)

Комментарий исходника

```
Persists a file that exists in both the non-sandbox and sandbox. Registers the changes with Source Control if enabled.
```

<a id="sym-157690"></a>

## UE::FileSandboxCore::DeleteFileWithSCC

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.h, строка 44 · prototype

```
bool UE::FileSandboxCore::DeleteFileWithSCC(IPlatformFile & InPlatformFile,ISourceControlProvider & InSourceControlProvider,IPersistFeedback & InErrorHandler,const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157683)

Комментарий исходника

```
Persists a file that exists in non-sandbox but was removed in the sandbox. Registers the changes with Source Control if enabled.
```

<a id="sym-157691"></a>

## UE::FileSandboxCore::MoveSandboxFileToNonSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Persist/PersistUtils.h, строка 55 · prototype

```
bool UE::FileSandboxCore::MoveSandboxFileToNonSandbox(IPlatformFile & PlatformFile,IPersistFeedback & InErrorHandler,const TCHAR * InToFilename,const TCHAR * InFromFilename,EPersistFlags InFlags=EPersistFlags::None)
```

[Разбор связанной реализации](symbols-0158.md#sym-157686)

Комментарий исходника

```
Moves InFromFilename to InToFileName. 

After successful operation, InToFileName has the file content that InFromFilename previously had. 
Depending on the flags InFromFilename stays in the sandbox, and continues to be tracked as change, or is removed.
```

<a id="sym-157692"></a>

## UE::FileSandboxCore::IsFileInMountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SanboxedFilePathUtils.cpp, строка 10 · function

```
bool UE::FileSandboxCore::IsFileInMountPoint(const FString & InNonSandboxFilePath,const FSandboxedPlatformFilePath & InMountPointRoot)
```

AST · строки 10–20

```
14 Объявляет — const FString& PathStr = InMountPointRoot.GetNonSandboxPath();
15 Объявляет — int32 PathStrNoSlashLength = PathStr.Len() - 1;
16 Возвращает FCString::Strnicmp(*InNonSandboxFilePath, *PathStr, PathStrNoSlashLength) == 0 && (InNonSandboxFilePath.Len() == PathStrNoSlashLength || InNonSandboxFilePath[PathStrNoSlashLength] == TEXT('/') )
```

<a id="sym-157693"></a>

## UE::FileSandboxCore::MakeSandboxedFilePathIfInMountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SanboxedFilePathUtils.cpp, строка 22 · function

```
TOptional<FSandboxedPlatformFilePath> UE::FileSandboxCore::MakeSandboxedFilePathIfInMountPoint(const FString & InNonSandboxFilePath,const FSandboxedPlatformFilePath & InMountPointRoot)
```

AST · строки 22–29

```
26 Возвращает IsFileInMountPoint(InNonSandboxFilePath, InMountPointRoot) ? FSandboxedPlatformFilePath::CreateSandboxPath(FString(InNonSandboxFilePath), InMountPointRoot) : TOptional<FSandboxedPlatformFilePath>()
```

<a id="sym-157694"></a>

## UE::FileSandboxCore::IsFileInMountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SanboxedFilePathUtils.h, строка 14 · prototype

```
bool UE::FileSandboxCore::IsFileInMountPoint(const FString & InNonSandboxFilePath,const FSandboxedPlatformFilePath & InMountPointRoot)
```

[Разбор связанной реализации](symbols-0158.md#sym-157692)

Комментарий исходника

```
@return Whether InNonSandboxFilePath is a file path to InMountPointRoot
```

<a id="sym-157695"></a>

## UE::FileSandboxCore::MakeSandboxedFilePathIfInMountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SanboxedFilePathUtils.h, строка 17 · prototype

```
TOptional<FSandboxedPlatformFilePath> UE::FileSandboxCore::MakeSandboxedFilePathIfInMountPoint(const FString & InNonSandboxFilePath,const FSandboxedPlatformFilePath & InMountPointRoot)
```

[Разбор связанной реализации](symbols-0158.md#sym-157693)

Комментарий исходника

```
@return Sandboxed file path if InNonSandboxFilePath is under InMountPointRoot.
```

<a id="sym-157696"></a>

## UE::FileSandboxCore::FScopedRegisterExternalFileChanges::~FScopedRegisterExternalFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 63 · function

```
UE::FileSandboxCore::FScopedRegisterExternalFileChanges::~FScopedRegisterExternalFileChanges()
```

AST · строки 63–73

```
65 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
66   Объявляет — FDirectoryWatcherModule* DirectoryWatcherModule = GetDirectoryWatcherModuleIfLoaded();
67   Если (DirectoryWatcherModule && FileChanges.Num() > 0)
69     Вызывает DirectoryWatcherModule->RegisterExternalChanges(FileChanges)
70     Вызывает SynchronizeAssetRegistry()
```

<a id="sym-157697"></a>

## UE::FileSandboxCore::FScopedRegisterExternalFileChanges::RegisterFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 75 · function

```
void UE::FileSandboxCore::FScopedRegisterExternalFileChanges::RegisterFileChange(const FFileChange & Change)
```

AST · строки 75–80

```
77 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
78   Вызывает FileChanges.Emplace(Change.ToDirectoryWatcherChange())
```

<a id="sym-157698"></a>

## UE::FileSandboxCore::RegisterAddedOrEditedOnPersist

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 84 · function

```
void UE::FileSandboxCore::RegisterAddedOrEditedOnPersist(FScopedRegisterExternalFileChanges & InChanges,ESandboxFileChange InActionPerformed,const FSandboxedPlatformFilePath & InFilePath)
```

AST · строки 84–96

```
88 Если (InActionPerformed == ESandboxFileChange::Added)
90   Вызывает InChanges.RegisterFileChange(FFileChange(InFilePath.GetNonSandboxPath(), EFileChangeAction::Added))
92 Иначе
92   Если (InActionPerformed == ESandboxFileChange::Edited)
94     Вызывает InChanges.RegisterFileChange(FFileChange(InFilePath.GetNonSandboxPath(), EFileChangeAction::Modified))
```

<a id="sym-157699"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FSandboxPlatformFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 98 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::FSandboxPlatformFile(const FString & InSandboxRootPath)
```

AST · строки 98–103

```
99 Инициализирует — : RootPath(InSandboxRootPath) , LowerLevel(nullptr) , bSandboxEnabled(false)
102 Пустое тело функции.
```

<a id="sym-157700"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::~FSandboxPlatformFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 105 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::~FSandboxPlatformFile()
```

AST · строки 105–129

```
107 Объявляет — IPlatformFile& CurrentPlatformFile = FPlatformFileManager::Get().GetPlatformFile();
108 Если (LowerLevel && this == &CurrentPlatformFile)
110   Вызывает FPlatformFileManager::Get().SetPlatformFile(*LowerLevel)
113 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
114 Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
116 Ветка препроцессора — #if WITH_EDITOR
117   Если (IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcherIfLoaded())
119     Перебор — for (FSandboxMountPoint& SandboxMountPoint : SandboxMountPoints)
121       Если (SandboxMountPoint.OnDirectoryChangedHandle.IsValid())
123         Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(SandboxMountPoint.Path.GetSandboxPath(), SandboxMountPoint.OnDirectoryChangedHandle)
124         Вызывает SandboxMountPoint.OnDirectoryChangedHandle.Reset()
```

<a id="sym-157701"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetSandboxRootPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 131 · function

```
FString UE::FileSandboxCore::FSandboxPlatformFile::GetSandboxRootPath() const
```

Возвращает результат GetSandboxMountPointRoot с аргументами RootPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает GetSandboxMountPointRoot(RootPath)
```

<a id="sym-157702"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetSandboxEnabled

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 136 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetSandboxEnabled(bool bInEnabled)
```

Выполняет присваивание bSandboxEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в bSandboxEnabled значение bInEnabled
```

<a id="sym-157703"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IsSandboxEnabled

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 141 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IsSandboxEnabled() const
```

AST · строки 141–144

```
143 Возвращает bSandboxEnabled
```

<a id="sym-157704"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 146 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 146–171

```
148 Вызывает SetLowerLevel(Inner)
150 Вызывает LowerLevel->CreateDirectoryTree(*GetSandboxRootPath())
153 Вызывает EnumerateMountPoints([this](const FString& InAssetPath, const FString& InFilesystemPath) { RegisterContentMountPath(InAssetPath, InFilesystemPath); return EBreakBehavior::Continue; })
160 Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FSandboxPlatformFile::OnContentPathMounted)
161 Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FSandboxPlatformFile::OnContentPathDismounted)
163 Записывает в bSandboxEnabled значение true
164 Вызывает FPlatformFileManager::Get().SetPlatformFile(*this)
166 Ветка препроцессора — #if WITH_EDITOR
167   Вызывает SynchronizeAssetRegistry()
170 Возвращает true
```

<a id="sym-157705"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::Initialize::__anon6e5cd6cf0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 154 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::Initialize::__anon6e5cd6cf0102(const FString& InAssetPath, const FString& InFilesystemPath)
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [this]
155 Вызывает RegisterContentMountPath(InAssetPath, InFilesystemPath)
156 Возвращает EBreakBehavior::Continue
```

<a id="sym-157706"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::Tick

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 173 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::Tick()
```

AST · строки 173–175

```
174 Пустое тело функции.
```

<a id="sym-157707"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetLowerLevel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 177 · function

```
IPlatformFile * UE::FileSandboxCore::FSandboxPlatformFile::GetLowerLevel()
```

AST · строки 177–180

```
179 Возвращает LowerLevel
```

<a id="sym-157708"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetLowerLevel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 182 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

AST · строки 182–186

```
184 Вызывает check(NewLowerLevel && NewLowerLevel != this)
185 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-157709"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 188 · function

```
const TCHAR * UE::FileSandboxCore::FSandboxPlatformFile::GetName() const
```

Возвращает результат TEXT с аргументами "FSandboxPlatformFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает TEXT("FSandboxPlatformFile")
```

<a id="sym-157710"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FileExists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 193 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 193–211

```
195 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
197 Если (ResolvedPath.HasSandboxPath())
199   Если (IsPathDeleted(ResolvedPath))
201     Возвращает false
204   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
206     Возвращает true
210 Возвращает LowerLevel->FileExists(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157711"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FileSize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 213 · function

```
int64 UE::FileSandboxCore::FSandboxPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 213–231

```
215 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
217 Если (ResolvedPath.HasSandboxPath())
219   Если (IsPathDeleted(ResolvedPath))
221     Возвращает -1
224   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
226     Возвращает LowerLevel->FileSize(*ResolvedPath.GetSandboxPath())
230 Возвращает LowerLevel->FileSize(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157712"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 233 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 233–271

```
235 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
237 Если (ResolvedPath.HasSandboxPath())
240   Если (IsPathDeleted(ResolvedPath))
242     Возвращает false
246   Объявляет — const bool bIsDeletingNonSandboxFile = LowerLevel->FileExists(*ResolvedPath.GetNonSandboxPath());
247   Если (bIsDeletingNonSandboxFile)
249     Вызывает MarkPathDeleted(ResolvedPath)
253   Объявляет — const bool bIsDeletingFileCreatedInSandbox = LowerLevel->DeleteFile(*ResolvedPath.GetSandboxPath());
255   Объявляет — const bool bPerformedDeleteOp = bIsDeletingNonSandboxFile || bIsDeletingFileCreatedInSandbox;
256   Если (bPerformedDeleteOp)
258     Вызывает NotifyFileDeleted(ResolvedPath)
260     Объявляет — const bool bWasEdit = bIsDeletingNonSandboxFile && bIsDeletingFileCreatedInSandbox;
261     Объявляет — const bool bWasAdd = !bIsDeletingNonSandboxFile && bIsDeletingFileCreatedInSandbox;
263     Объявляет — const ESandboxFileChange OldState = bWasEdit ? ESandboxFileChange::Edited : (bWasAdd ? ESandboxFileChange::Added : ESandboxFileChange::None);
264     Вызывает BroadcastFileChange(ResolvedPath, OldState, ESandboxFileChange::Removed)
267   Возвращает bPerformedDeleteOp
270 Возвращает LowerLevel->DeleteFile(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157713"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IsReadOnly

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 273 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 273–293

```
275 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
277 Если (ResolvedPath.HasSandboxPath())
279   Если (IsPathDeleted(ResolvedPath))
281     Возвращает false
284   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
286     Возвращает LowerLevel->IsReadOnly(*ResolvedPath.GetSandboxPath())
289   Возвращает false
292 Возвращает LowerLevel->IsReadOnly(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157714"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetReadOnly

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 295 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 295–320

```
297 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
299 Если (ResolvedPath.HasSandboxPath())
301   Если (IsPathDeleted(ResolvedPath))
303     Возвращает false
306   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
308     Если (bNewReadOnlyValue)
310       Возвращает true
313     Возвращает LowerLevel->SetReadOnly(*ResolvedPath.GetSandboxPath(), bNewReadOnlyValue)
316   Возвращает false
319 Возвращает LowerLevel->SetReadOnly(*ResolvedPath.GetNonSandboxPath(), bNewReadOnlyValue)
```

<a id="sym-157715"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 322 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 322–418

```
324 Объявляет — const FSandboxedPlatformFilePath ResolvedToPath = ToSandboxPath(To);
325 Объявляет — const FSandboxedPlatformFilePath ResolvedFromPath = ToSandboxPath(From);
327 Если (ResolvedToPath.HasSandboxPath())
330   Вызывает MigrateFileToSandbox(ResolvedToPath)
332   Если (ResolvedFromPath.HasSandboxPath())
335     Если (IsPathDeleted(ResolvedFromPath))
338       Возвращает false
341     Объявляет — bool bSuccess = false;
342     Если (LowerLevel->FileExists(*ResolvedFromPath.GetSandboxPath()))
345       Записывает в bSuccess значение LowerLevel->MoveFile(*ResolvedToPath.GetSandboxPath(), *ResolvedFromPath.GetSandboxPath())
347     Иначе
350       Записывает в bSuccess значение LowerLevel->CopyFile(*ResolvedToPath.GetSandboxPath(), *ResolvedFromPath.GetNonSandboxPath())
353     Если (bSuccess)
355       Вызывает ClearPathDeleted(ResolvedToPath)
356       Вызывает MarkPathDeleted(ResolvedFromPath)
357       Вызывает NotifyFileDeleted(ResolvedFromPath)
360     Возвращает bSuccess
362   Иначе
365     Если (LowerLevel->MoveFile(*ResolvedToPath.GetSandboxPath(), *ResolvedFromPath.GetNonSandboxPath()))
367       Объявляет — const bool bIsEdit = LowerLevel->FileExists(*ResolvedToPath.GetNonSandboxPath());
368       Если (IsPathDeleted(ResolvedToPath))
370         Объявляет — constexpr bool bBroadcast = false;
371         Вызывает ClearPathDeleted(ResolvedToPath, bBroadcast)
372         Вызывает BroadcastFileChange(ResolvedToPath, ESandboxFileChange::Removed, bIsEdit ? ESandboxFileChange::Edited : ESandboxFileChange::None)
374       Иначе
376         Вызывает BroadcastFileChange(ResolvedToPath, ESandboxFileChange::None, bIsEdit ? ESandboxFileChange::Edited : ESandboxFileChange::Added)
378       Возвращает true
380     Возвращает false
383 Иначе
383   Если (ResolvedFromPath.HasSandboxPath())
386     Если (IsPathDeleted(ResolvedFromPath))
389       Возвращает false
392     Объявляет — bool bSuccess = false;
393     Если (LowerLevel->FileExists(*ResolvedFromPath.GetSandboxPath()))
396       Записывает в bSuccess значение LowerLevel->MoveFile(*ResolvedToPath.GetNonSandboxPath(), *ResolvedFromPath.GetSandboxPath())
398     Иначе
401       Записывает в bSuccess значение LowerLevel->CopyFile(*ResolvedToPath.GetNonSandboxPath(), *ResolvedFromPath.GetNonSandboxPath())
406     Объявляет — const bool bNeedsMarkForRemove = LowerLevel->FileExists(*ResolvedFromPath.GetNonSandboxPath());
407     Если (bSuccess && bNeedsMarkForRemove)
409       Вызывает MarkPathDeleted(ResolvedFromPath)
410       Вызывает NotifyFileDeleted(ResolvedFromPath)
413     Возвращает bSuccess
417 Возвращает LowerLevel->MoveFile(*ResolvedToPath.GetNonSandboxPath(), *ResolvedFromPath.GetNonSandboxPath())
```

<a id="sym-157716"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetTimeStamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 420 · function

```
FDateTime UE::FileSandboxCore::FSandboxPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 420–438

```
422 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
424 Если (ResolvedPath.HasSandboxPath())
426   Если (IsPathDeleted(ResolvedPath))
428     Возвращает FDateTime::MinValue()
431   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
433     Возвращает LowerLevel->GetTimeStamp(*ResolvedPath.GetSandboxPath())
437 Возвращает LowerLevel->GetTimeStamp(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157717"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetTimeStamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 440 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 440–460

```
442 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
444 Если (ResolvedPath.HasSandboxPath())
446   Если (IsPathDeleted(ResolvedPath))
448     Завершает вызов без значения
451   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
453     Возвращает LowerLevel->SetTimeStamp(*ResolvedPath.GetSandboxPath(), DateTime)
456   Завершает вызов без значения
459 Возвращает LowerLevel->SetTimeStamp(*ResolvedPath.GetNonSandboxPath(), DateTime)
```

<a id="sym-157718"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetAccessTimeStamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 462 · function

```
FDateTime UE::FileSandboxCore::FSandboxPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 462–480

```
464 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
466 Если (ResolvedPath.HasSandboxPath())
468   Если (IsPathDeleted(ResolvedPath))
470     Возвращает FDateTime::MinValue()
473   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
475     Возвращает LowerLevel->GetAccessTimeStamp(*ResolvedPath.GetSandboxPath())
479 Возвращает LowerLevel->GetAccessTimeStamp(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157719"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetFilenameOnDisk

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 482 · function

```
FString UE::FileSandboxCore::FSandboxPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 482–486

```
484 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
485 Возвращает LowerLevel->GetFilenameOnDisk(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157720"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenRead

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 488 · function

```
IFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 488–511

```
490 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
492 Если (ResolvedPath.HasSandboxPath())
494   Если (IsPathDeleted(ResolvedPath))
496     Возвращает nullptr
499   Если (bAllowWrite)
501     Вызывает MigrateFileToSandbox(ResolvedPath)
504   Если (bAllowWrite || LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
506     Возвращает LowerLevel->OpenRead(*ResolvedPath.GetSandboxPath(), bAllowWrite)
510 Возвращает LowerLevel->OpenRead(*ResolvedPath.GetNonSandboxPath(), bAllowWrite)
```

<a id="sym-157721"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenReadNoBuffering

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 513 · function

```
IFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 513–536

```
515 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
517 Если (ResolvedPath.HasSandboxPath())
519   Если (IsPathDeleted(ResolvedPath))
521     Возвращает nullptr
524   Если (bAllowWrite)
526     Вызывает MigrateFileToSandbox(ResolvedPath)
529   Если (bAllowWrite || LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
531     Возвращает LowerLevel->OpenReadNoBuffering(*ResolvedPath.GetSandboxPath(), bAllowWrite)
535 Возвращает LowerLevel->OpenReadNoBuffering(*ResolvedPath.GetNonSandboxPath(), bAllowWrite)
```

<a id="sym-157722"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenWrite

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 538 · function

```
IFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 538–555

```
540 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
542 Если (ResolvedPath.HasSandboxPath())
544   Вызывает MigrateFileToSandbox(ResolvedPath)
546   Объявляет — IFileHandle* Handle = LowerLevel->OpenWrite(*ResolvedPath.GetSandboxPath(), bAppend, bAllowRead);
547   Если (Handle)
549     Вызывает ClearPathDeleted(ResolvedPath)
551   Возвращает Handle
554 Возвращает LowerLevel->OpenWrite(*ResolvedPath.GetNonSandboxPath(), bAppend, bAllowRead)
```

<a id="sym-157723"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DirectoryExists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 557 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 557–575

```
559 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Directory);
561 Если (ResolvedPath.HasSandboxPath())
563   Если (IsPathDeleted(ResolvedPath))
565     Возвращает false
568   Если (LowerLevel->DirectoryExists(*ResolvedPath.GetSandboxPath()))
570     Возвращает true
574 Возвращает LowerLevel->DirectoryExists(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157724"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::CreateDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 577 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 577–593

```
579 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Directory);
581 Если (ResolvedPath.HasSandboxPath())
583   Если (LowerLevel->CreateDirectory(*ResolvedPath.GetSandboxPath()))
585     Вызывает ClearPathDeleted(ResolvedPath)
586     Возвращает true
589   Возвращает false
592 Возвращает LowerLevel->CreateDirectory(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157725"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DeleteDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 595 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 595–618

```
597 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Directory);
599 Если (ResolvedPath.HasSandboxPath())
601   Если (IsPathDeleted(ResolvedPath))
603     Возвращает true
607   Объявляет — const TArray<FDirectoryItem> DirectoryItems = GetDirectoryContents(ResolvedPath, Directory);
608   Если (DirectoryItems.Num() == 0 && (!LowerLevel->DirectoryExists(*ResolvedPath.GetSandboxPath()) || LowerLevel->DeleteDirectory(*ResolvedPath.GetSandboxPath())))
610     Вызывает MarkPathDeleted(ResolvedPath)
611     Возвращает true
614   Возвращает false
617 Возвращает LowerLevel->DeleteDirectory(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157726"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetStatData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 620 · function

```
FFileStatData UE::FileSandboxCore::FSandboxPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 620–643

```
622 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(FilenameOrDirectory);
624 Если (ResolvedPath.HasSandboxPath())
626   Если (IsPathDeleted(ResolvedPath))
628     Возвращает FFileStatData()
631   Если (LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
633     Возвращает LowerLevel->GetStatData(*ResolvedPath.GetSandboxPath())
636   Объявляет — FFileStatData StatData = LowerLevel->GetStatData(*ResolvedPath.GetNonSandboxPath());
638   Записывает в StatData.bIsReadOnly значение false
639   Возвращает StatData
642 Возвращает LowerLevel->GetStatData(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157727"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 645 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST · строки 645–669

```
647 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Directory);
649 Если (ResolvedPath.HasSandboxPath())
651   Если (IsPathDeleted(ResolvedPath))
653     Возвращает false
656   Объявляет — const TArray<FDirectoryItem> DirectoryItems = GetDirectoryContents(ResolvedPath, Directory);
657   Перебор — for (const FDirectoryItem& DirectoryItem : DirectoryItems)
659     Если (!Visitor.CallShouldVisitAndVisit(*DirectoryItem.Path, DirectoryItem.StatData.bIsDirectory))
661       Возвращает false
665   Возвращает true
668 Возвращает LowerLevel->IterateDirectory(Directory, Visitor)
```

<a id="sym-157728"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectoryStat

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 671 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 671–695

```
673 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Directory);
675 Если (ResolvedPath.HasSandboxPath())
677   Если (IsPathDeleted(ResolvedPath))
679     Возвращает false
682   Объявляет — const TArray<FDirectoryItem> DirectoryItems = GetDirectoryContents(ResolvedPath, Directory);
683   Перебор — for (const FDirectoryItem& DirectoryItem : DirectoryItems)
685     Если (!Visitor.CallShouldVisitAndVisit(*DirectoryItem.Path, DirectoryItem.StatData))
687       Возвращает false
691   Возвращает true
694 Возвращает LowerLevel->IterateDirectoryStat(Directory, Visitor)
```

<a id="sym-157729"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenAsyncRead

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 697 · function

```
IAsyncReadFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 697–710

```
699 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
701 Если (ResolvedPath.HasSandboxPath())
703   Если (IsPathDeleted(ResolvedPath) || LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
705     Возвращает LowerLevel->OpenAsyncRead(*ResolvedPath.GetSandboxPath(), bAllowWrite)
709 Возвращает LowerLevel->OpenAsyncRead(*ResolvedPath.GetNonSandboxPath(), bAllowWrite)
```

<a id="sym-157730"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetAsyncMinimumPriority

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 712 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags MinPriority)
```

Передаёт управление LowerLevel->SetAsyncMinimumPriority с аргументами MinPriority. Сам вызов записан как отдельная инструкция.

AST · строки 712–715

```
714 Вызывает LowerLevel->SetAsyncMinimumPriority(MinPriority)
```

<a id="sym-157731"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 717 · function

```
FString UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 717–730

```
719 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
721 Если (ResolvedPath.HasSandboxPath())
723   Если (IsPathDeleted(ResolvedPath) || LowerLevel->FileExists(*ResolvedPath.GetSandboxPath()))
725     Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(*ResolvedPath.GetSandboxPath())
729 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157732"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 732 · function

```
FString UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

AST · строки 732–742

```
734 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(Filename);
736 Если (ResolvedPath.HasSandboxPath())
738   Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForWrite(*ResolvedPath.GetSandboxPath())
741 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForWrite(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157733"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::PersistItem

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 744 · function

```
ESandboxFileChange UE::FileSandboxCore::FSandboxPlatformFile::PersistItem(const FSandboxedPlatformFilePath & InFile,ISourceControlProvider & InSourceControlProvider,const FPersistArgs & InParams,IPersistFeedback & InErrorHandler)
```

AST · строки 744–768

```
749 Если (IsPathDeleted(InFile))
751   Возвращает DeleteFileWithSCC(*LowerLevel, InSourceControlProvider, InErrorHandler, *InFile.GetNonSandboxPath()) ? ESandboxFileChange::Removed : ESandboxFileChange::None
756 Объявляет — const TCHAR* InToFilename = *InFile.GetNonSandboxPath();
757 Объявляет — const bool bExistsInNonSandbox = LowerLevel->FileExists(InToFilename);
758 Объявляет — const bool bIsAddOp = !bExistsInNonSandbox;
759 Если (bIsAddOp)
761   Возвращает AddFileWithSCC(*LowerLevel, InSourceControlProvider, InErrorHandler, InToFilename, *InFile.GetSandboxPath()) ? ESandboxFileChange::Added : ESandboxFileChange::None
765 Возвращает EditFileWithSCC(*LowerLevel, InSourceControlProvider, InErrorHandler, InToFilename, *InFile.GetSandboxPath(), InParams.bShouldMakeWritableIfNoSourceControl) ? ESandboxFileChange::Edited : ESandboxFileChange::None
```

<a id="sym-157734"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::PersistSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 770 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::PersistSandbox(ISourceControlProvider & InSourceControlProvider,const FPersistArgs & InParams,TFunctionRef<void (const FSandboxedPlatformFilePath &,ESandboxFileChange)> InOnPersistFile,IPersistFeedback & InPersistFeedback)
```

AST · строки 770–805

```
778 Объявляет — bool bFullOperationSuccess = true;
779 Объявляет — TGuardValue<TAtomic<bool>, bool> DisableSandboxGuard(bSandboxEnabled, false);
781 Объявляет — FScopedRegisterExternalFileChanges FileChanges;
782 Перебор — for (const FString& File : InParams.Files)
784   Вызывает InPersistFeedback.StartFile(*File)
786   Объявляет — const FSandboxedPlatformFilePath FilePath = ToSandboxPath(File, true);
787   Объявляет — const ESandboxFileChange ActionPerformed = PersistItem(FilePath, InSourceControlProvider, InParams, InPersistFeedback);
788   Объявляет — const bool bSuccess = ActionPerformed != ESandboxFileChange::None;
791   Если (bSuccess)
793     Вызывает InPersistFeedback.HandleSuccess(*File)
794     Вызывает InOnPersistFile(FilePath, ActionPerformed)
798     Вызывает RegisterAddedOrEditedOnPersist(FileChanges, ActionPerformed, FilePath)
801   Обновляет bFullOperationSuccess операцией &= с bSuccess
804 Возвращает bFullOperationSuccess
```

<a id="sym-157735"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardAll

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 807 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::DiscardAll(TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FFileChange &)> InProcessFileChangeCallback)
```

AST · строки 807–819

```
812 Вызывает DiscardSandboxInternal( OutPackagesPendingHotReload, OutPackagesPendingPurge, InProcessFileChangeCallback, [&InProcessFileChangeCallback](const FSandboxedPlatformFilePath& Path, EFileChangeAction Action) { InProcessFileChangeCallback(FFileChange(Path.GetNonSandboxPath(), Action)); })
```

<a id="sym-157736"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardAll::__anon6e5cd6cf0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 816 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::DiscardAll::__anon6e5cd6cf0202(const FSandboxedPlatformFilePath& Path, EFileChangeAction Action)
```

Лямбда AST · строки 816–818

```
815 Захват лямбды — [&InProcessFileChangeCallback]
817 Вызывает InProcessFileChangeCallback(FFileChange(Path.GetNonSandboxPath(), Action))
```

<a id="sym-157737"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::RevertSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 821 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::RevertSandbox(TConstArrayView<FString> InFilesToRevert,TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FFileChange &)> InProcessFileChangeCallback)
```

AST · строки 821–844

```
828 Объявляет — const auto HandleRevertAddedOrEditedFile =[this, &InProcessFileChangeCallback](const FSandboxedPlatformFilePath& Path, EFileChangeAction Action) { const FString& SandboxPath = Path.GetSandboxPath(); if (ensure(LowerLevel->FileExists(*SandboxPath))) { LowerLevel->DeleteFile(*SandboxPath); } InProcessFileChangeCallback(FFileChange(Path.GetNonSandboxPath(), Action)); };
839 Вызывает DiscardSandboxInternal( OutPackagesPendingHotReload, OutPackagesPendingPurge, InProcessFileChangeCallback, HandleRevertAddedOrEditedFile, InFilesToRevert )
```

<a id="sym-157738"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::RevertSandbox::__anon6e5cd6cf0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 829 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::RevertSandbox::__anon6e5cd6cf0302(const FSandboxedPlatformFilePath& Path, EFileChangeAction Action)
```

Лямбда AST · строки 829–837

```
828 Захват лямбды — [this, &InProcessFileChangeCallback]
830 Объявляет — const FString& SandboxPath = Path.GetSandboxPath();
831 Если (ensure(LowerLevel->FileExists(*SandboxPath)))
833   Вызывает LowerLevel->DeleteFile(*SandboxPath)
836 Вызывает InProcessFileChangeCallback(FFileChange(Path.GetNonSandboxPath(), Action))
```

<a id="sym-157739"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DeletedPackageExistsInNonSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 846 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DeletedPackageExistsInNonSandbox(FString InFilename) const
```

AST · строки 846–852

```
848 Объявляет — const FSandboxedPlatformFilePath ResolvedPath = ToSandboxPath(MoveTemp(InFilename));
849 Возвращает ResolvedPath.HasSandboxPath() && IsPathDeleted(ResolvedPath) && LowerLevel->FileExists(*ResolvedPath.GetNonSandboxPath())
```

<a id="sym-157740"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 854 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal(TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FFileChange &)> InProcessRemoved,TFunctionRef<void (const FSandboxedPlatformFilePath & Path,EFileChangeAction Action)> InProcessAddedOrEdited,TConstArrayView<FString> InFilesToDiscard)
```

AST · строки 854–885

```
862 Объявляет — const TGuardValue<TAtomic<bool>, bool> DisableSandboxGuard(bSandboxEnabled, false);
865 Объявляет — FScopedRegisterExternalFileChanges FileChanges;
868 Вызывает DiscardRemoved(InFilesToDiscard, OutPackagesPendingPurge, [&](const FString& NonSandboxPath) { const FFileChange Change(NonSandboxPath, EFileChangeAction::Added); FileChanges.RegisterFileChange(Change); InProcessRemoved(Change); })
876 Объявляет — const FScopeLock SandboxMountPointsLock(&SandboxMountPointsCS);
877 Вызывает DiscardAddedAndModifiedPaths( InFilesToDiscard, SandboxMountPoints, *LowerLevel, OutPackagesPendingHotReload, OutPackagesPendingPurge, [&](const FSandboxedPlatformFilePath& Path, EFileChangeAction Action) { FileChanges.RegisterFileChange(FFileChange(Path.GetNonSandboxPath(), Action)); InProcessAddedOrEdited(Path, Action); })
```

<a id="sym-157741"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal::__anon6e5cd6cf0402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 869 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal::__anon6e5cd6cf0402(const FString& NonSandboxPath)
```

Лямбда AST · строки 869–873

```
868 Захват лямбды — [&]
870 Объявляет — const FFileChange Change(NonSandboxPath, EFileChangeAction::Added);
871 Вызывает FileChanges.RegisterFileChange(Change)
872 Вызывает InProcessRemoved(Change)
```

<a id="sym-157742"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal::__anon6e5cd6cf0502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 880 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal::__anon6e5cd6cf0502(const FSandboxedPlatformFilePath& Path, EFileChangeAction Action)
```

Лямбда AST · строки 880–883

```
879 Захват лямбды — [&]
881 Вызывает FileChanges.RegisterFileChange(FFileChange(Path.GetNonSandboxPath(), Action))
882 Вызывает InProcessAddedOrEdited(Path, Action)
```

<a id="sym-157743"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardRemoved

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 887 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::DiscardRemoved(TConstArrayView<FString> InFilesToDiscard,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FString &)> InProcessRemoved)
```

AST · строки 887–930

```
893 Объявляет — const FScopeLock DeletedSandboxPathsLock(&DeletedSandboxPathsCS);
894 Объявляет — const auto DiscardSingle = [&OutPackagesPendingPurge, &InProcessRemoved](const FString& NonSandboxPath) { // If this file maps to a package then we need to flush its linker so that we can remove the file from the sandbox FName PackageName; FlushPackageFile(NonSandboxPath, &PackageName); if (!PackageName.IsNone()) { OutPackagesPendingPurge.Add(PackageName); } InProcessRemoved(NonSandboxPath); };
908 Объявляет — const bool bClearAll = InFilesToDiscard.IsEmpty();
909 Если (bClearAll)
911   Перебор — for (const FString& NonSandboxPath : DeletedSandboxPaths)
913     Вызывает DiscardSingle(NonSandboxPath)
915   Вызывает DeletedSandboxPaths.Empty()
917 Иначе
919   Перебор — for (const FString& NonSandboxPath : InFilesToDiscard)
921     Объявляет — const FString AbsPath = FPaths::ConvertRelativePathToFull(NonSandboxPath);
922     Объявляет — const bool bIsMarkedRemoved = DeletedSandboxPaths.Contains(AbsPath);
923     Если (bIsMarkedRemoved)
925       Вызывает DiscardSingle(AbsPath)
926       Вызывает DeletedSandboxPaths.Remove(AbsPath)
```

<a id="sym-157744"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardRemoved::__anon6e5cd6cf0602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 895 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::DiscardRemoved::__anon6e5cd6cf0602(const FString& NonSandboxPath)
```

Лямбда AST · строки 895–906

```
894 Захват лямбды — [&OutPackagesPendingPurge, &InProcessRemoved]
897 Объявляет — FName PackageName;
898 Вызывает FlushPackageFile(NonSandboxPath, &PackageName)
900 Если (!PackageName.IsNone())
902   Вызывает OutPackagesPendingPurge.Add(PackageName)
905 Вызывает InProcessRemoved(NonSandboxPath)
```

<a id="sym-157745"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathMounted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 932 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

Передаёт управление RegisterContentMountPath с аргументами InAssetPath, InFilesystemPath. Сам вызов записан как отдельная инструкция.

AST · строки 932–935

```
934 Вызывает RegisterContentMountPath(InAssetPath, InFilesystemPath)
```

<a id="sym-157746"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathDismounted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 937 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

Передаёт управление UnregisterContentMountPath с аргументами InAssetPath, InFilesystemPath. Сам вызов записан как отдельная инструкция.

AST · строки 937–940

```
939 Вызывает UnregisterContentMountPath(InAssetPath, InFilesystemPath)
```

<a id="sym-157747"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::RegisterContentMountPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 942 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::RegisterContentMountPath(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 942–969

```
944 Объявляет — const FSandboxedPlatformFilePath MountPointPath = FSandboxedPlatformFilePath::CreateMountPoint( GetSandboxRootPath(), InAssetPath, InFilesystemPath );
947 Объявляет — const bool bCreatedDirectory = LowerLevel->CreateDirectory(*MountPointPath.GetSandboxPath());
948 Вызывает UE_CLOGF(!bCreatedDirectory, LogFileSandbox, Error, "Failed to create sandboxed mount directory %ls for mount point %ls", *MountPointPath.GetSandboxPath(), *MountPointPath.GetNonSandboxPath() )
953 Если (bCreatedDirectory)
955   Объявляет — const FScopeLock SandboxMountPointsLock(&SandboxMountPointsCS);
957   Объявляет — FSandboxMountPoint& SandboxMountPoint = SandboxMountPoints.Add_GetRef(FSandboxMountPoint{ MountPointPath });
958   Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
959     Если (IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcher())
961       Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( SandboxMountPoint.Path.GetSandboxPath(), IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FSandboxPlatformFile::OnSandboxDirectoryChanged, SandboxMountPoint.Path), SandboxMountPoint.OnDirectoryChangedHandle, IDirectoryWatcher::IncludeDirectoryChanges )
```

<a id="sym-157748"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::UnregisterContentMountPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 971 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::UnregisterContentMountPath(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 971–1006

```
973 Объявляет — const FString AbsoluteSandboxPath = FPaths::ConvertRelativePathToFull(GetSandboxRootPath() / InAssetPath) / TEXT("");
975 Объявляет — const FScopeLock DeletedSandboxPathsLock(&DeletedSandboxPathsCS);
976 Цикл — for (auto It = DeletedSandboxPaths.CreateIterator(); It; ++It)
978   Объявляет — const FSandboxedPlatformFilePath SandboxPath = ToSandboxPath_Absolute(*It);
979   Если (SandboxPath.GetSandboxPath().StartsWith(AbsoluteSandboxPath))
981     Вызывает It.RemoveCurrent()
982     Переходит к следующей итерации — continue;
988 Объявляет — const FScopeLock SandboxMountPointsLock(&SandboxMountPointsCS);
989 Вызывает SandboxMountPoints.RemoveAll([&AbsoluteSandboxPath](FSandboxMountPoint& InSandboxMountPoint) -> bool { const bool bShouldRemove = InSandboxMountPoint.Path.GetSandboxPath() == AbsoluteSandboxPath; #if UE_SANDBOX_WITH_DIRECTORY_WATCHER if (bShouldRemove && InSandboxMountPoint.OnDirectoryChangedHandle.IsValid()) { if (IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcherIfLoaded()) { DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(InSandboxMountPoint.Path.GetSandboxPath(), InSandboxMountPoint.OnDirectoryChangedHandle); InSandboxMountPoint.OnDirectoryChangedHandle.Reset(); } } #endif return bShouldRemove; })
1005 Вызывает LowerLevel->DeleteDirectoryRecursively(*AbsoluteSandboxPath)
```

<a id="sym-157749"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::UnregisterContentMountPath::__anon6e5cd6cf0702

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 990 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::UnregisterContentMountPath::__anon6e5cd6cf0702(FSandboxMountPoint& InSandboxMountPoint)
```

Лямбда AST · строки 990–1003

```
989 Захват лямбды — [&AbsoluteSandboxPath]
991 Объявляет — const bool bShouldRemove = InSandboxMountPoint.Path.GetSandboxPath() == AbsoluteSandboxPath;
992 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
993   Если (bShouldRemove && InSandboxMountPoint.OnDirectoryChangedHandle.IsValid())
995     Если (IDirectoryWatcher* DirectoryWatcher = GetDirectoryWatcherIfLoaded())
997       Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(InSandboxMountPoint.Path.GetSandboxPath(), InSandboxMountPoint.OnDirectoryChangedHandle)
998       Вызывает InSandboxMountPoint.OnDirectoryChangedHandle.Reset()
1002 Возвращает bShouldRemove
```

<a id="sym-157750"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1008 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath(FString InFilename,const bool bEvenIfDisabled) const
```

AST · строки 1008–1011

```
1010 Возвращает ToSandboxPath_Absolute(FPaths::ConvertRelativePathToFull(MoveTemp(InFilename)), bEvenIfDisabled)
```

<a id="sym-157751"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath_Absolute

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1013 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath_Absolute(FString InFilename,const bool bEvenIfDisabled) const
```

AST · строки 1013–1028

```
1015 Если (bEvenIfDisabled || IsSandboxEnabled())
1017   Объявляет — FScopeLock SandboxMountPointsLock(&SandboxMountPointsCS);
1018   Перебор — for (const FSandboxMountPoint& SandboxMountPoint : SandboxMountPoints)
1020     Если (const TOptional<FSandboxedPlatformFilePath> Path = MakeSandboxedFilePathIfInMountPoint(InFilename, SandboxMountPoint.Path))
1022       Возвращает *Path
1027 Возвращает FSandboxedPlatformFilePath(MoveTemp(InFilename))
```

<a id="sym-157752"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1030 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath(FString InFilename) const
```

AST · строки 1030–1033

```
1032 Возвращает FromSandboxPath_Absolute(FPaths::ConvertRelativePathToFull(MoveTemp(InFilename)))
```

<a id="sym-157753"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath_Absolute

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1035 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath_Absolute(FString InFilename) const
```

AST · строки 1035–1052

```
1037 Объявляет — FScopeLock SandboxMountPointsLock(&SandboxMountPointsCS);
1039 Перебор — for (const FSandboxMountPoint& SandboxMountPoint : SandboxMountPoints)
1043   Объявляет — const FString& PathStr = SandboxMountPoint.Path.GetSandboxPath();
1044   Объявляет — int32 PathStrNoSlashLength = PathStr.Len() - 1;
1045   Если (FCString::Strnicmp(*InFilename, *PathStr, PathStrNoSlashLength) == 0 && (InFilename.Len() == PathStrNoSlashLength || InFilename[PathStrNoSlashLength] == TEXT('/')))
1047     Возвращает FSandboxedPlatformFilePath::CreateNonSandboxPath(MoveTemp(InFilename), SandboxMountPoint.Path)
1051 Возвращает FSandboxedPlatformFilePath(MoveTemp(InFilename))
```

<a id="sym-157754"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IsPathDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1054 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IsPathDeleted(const FSandboxedPlatformFilePath & InPath) const
```

AST · строки 1054–1058

```
1056 Объявляет — FScopeLock DeletedSandboxPathsLock(&DeletedSandboxPathsCS);
1057 Возвращает DeletedSandboxPaths.Contains(InPath.GetNonSandboxPath())
```

<a id="sym-157755"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::MarkPathDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1060 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::MarkPathDeleted(const FSandboxedPlatformFilePath & InPath)
```

AST · строки 1060–1084

```
1062 Объявляет — const FNonSandboxPath& NonSandboxPath = InPath.GetNonSandboxPath();
1063 Объявляет — const bool bIsNonSandbox = LowerLevel->FileExists(*NonSandboxPath) || LowerLevel->DirectoryExists(*NonSandboxPath);
1065 Если (!ensureAlways(bIsNonSandbox))
1067   Завершает вызов без значения
1070 Объявляет — const bool bMadeChanges = [this, &InPath] { const FScopeLock DeletedSandboxPathsLock(&DeletedSandboxPathsCS); bool bAlreadyInSet = false; DeletedSandboxPaths.Add(InPath.GetNonSandboxPath(), &bAlreadyInSet); const bool bMadeChanges = !bAlreadyInSet; return bMadeChanges; }();
1080 Если (bMadeChanges)
1082   Вызывает BroadcastFileChange(InPath, ESandboxFileChange::None, ESandboxFileChange::Removed)
```

<a id="sym-157756"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::MarkPathDeleted::__anon6e5cd6cf0802

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1071 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::MarkPathDeleted::__anon6e5cd6cf0802
```

Лямбда AST · строки 1071–1078

```
1070 Захват лямбды — [this, &InPath]
1072 Объявляет — const FScopeLock DeletedSandboxPathsLock(&DeletedSandboxPathsCS);
1073 Объявляет — bool bAlreadyInSet = false;
1074 Вызывает DeletedSandboxPaths.Add(InPath.GetNonSandboxPath(), &bAlreadyInSet)
1076 Объявляет — const bool bMadeChanges = !bAlreadyInSet;
1077 Возвращает bMadeChanges
```

<a id="sym-157757"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ClearPathDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1086 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::ClearPathDeleted(const FSandboxedPlatformFilePath & InPath,bool bBroadcast)
```

AST · строки 1086–1099

```
1088 Объявляет — const bool bMadeChanges = [this, &InPath] { const FScopeLock DeletedSandboxPathsLock(&DeletedSandboxPathsCS); const int32 NumRemoved = DeletedSandboxPaths.Remove(InPath.GetNonSandboxPath()); return NumRemoved > 0; }();
1095 Если (bMadeChanges && bBroadcast)
1097   Вызывает BroadcastFileChange(InPath, ESandboxFileChange::Removed, ESandboxFileChange::None)
```

<a id="sym-157758"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ClearPathDeleted::__anon6e5cd6cf0902

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1089 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::ClearPathDeleted::__anon6e5cd6cf0902
```

Лямбда AST · строки 1089–1093

```
1088 Захват лямбды — [this, &InPath]
1090 Объявляет — const FScopeLock DeletedSandboxPathsLock(&DeletedSandboxPathsCS);
1091 Объявляет — const int32 NumRemoved = DeletedSandboxPaths.Remove(InPath.GetNonSandboxPath());
1092 Возвращает NumRemoved > 0
```

<a id="sym-157759"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::NotifyFileDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1101 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::NotifyFileDeleted(const FSandboxedPlatformFilePath & InPath)
```

AST · строки 1101–1115

```
1103 Если (!IsSandboxEnabled())
1105   Завершает вызов без значения
1108 Ветка препроцессора — #if UE_SANDBOX_WITH_DIRECTORY_WATCHER
1109   Если (FDirectoryWatcherModule* DirectoryWatcherModule = GetDirectoryWatcherModuleIfLoaded())
1111     Объявляет — FFileChangeData FileChange(InPath.GetNonSandboxPath(), FFileChangeData::FCA_Removed);
1112     Вызывает DirectoryWatcherModule->RegisterExternalChanges(TArrayView<const FFileChangeData>(&FileChange, 1))
```

<a id="sym-157760"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::MigrateFileToSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1117 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::MigrateFileToSandbox(const FSandboxedPlatformFilePath & InPath) const
```

AST · строки 1117–1172

```
1119 Вызывает checkf(InPath.HasSandboxPath(), TEXT("MigrateFileToSandbox requires a sandbox path to be set!"))
1123 Объявляет — const FString SandboxDirectoryPath = FPaths::GetPath(InPath.GetSandboxPath());
1126 Объявляет — bool bCreateDirectory = true;
1129 Объявляет — FSandboxedPlatformFilePath TmpSandboxFilePath(FPaths::GetPath(InPath.GetNonSandboxPath()), CopyTemp(SandboxDirectoryPath));
1130 Цикл с условием — while (FPaths::GetBaseFilename(TmpSandboxFilePath.GetNonSandboxPath()) == FPaths::GetBaseFilename(TmpSandboxFilePath.GetSandboxPath()))
1132   Если (IsPathDeleted(TmpSandboxFilePath))
1134     Записывает в bCreateDirectory значение false
1135     Выходит из ближайшего цикла или switch — break;
1137   Записывает в TmpSandboxFilePath значение FSandboxedPlatformFilePath(FPaths::GetPath(TmpSandboxFilePath.GetNonSandboxPath()), FPaths::GetPath(TmpSandboxFilePath.GetSandboxPath()))
1140 Если (bCreateDirectory)
1142   Вызывает LowerLevel->CreateDirectoryTree(*SandboxDirectoryPath)
1146 Если (IsPathDeleted(InPath))
1149   Завершает вызов без значения
1152 Если (LowerLevel->FileExists(*InPath.GetSandboxPath()))
1154   Вызывает UE_LOGF(LogFileSandbox, Verbose, "MigrateFileToSandbox: Sandbox has the file %ls already at this location. Nothing to do.", *InPath.GetSandboxPath() )
1156   Завершает вызов без значения
1159 Если (!LowerLevel->FileExists(*InPath.GetNonSandboxPath()))
1161   Вызывает UE_LOGF(LogFileSandbox, Verbose, "MigrateFileToSandbox: There is no file %ls at this location. Nothing to do.", *InPath.GetNonSandboxPath() )
1163   Завершает вызов без значения
1166 Вызывает UE_LOGF(LogFileSandbox, Verbose, "MigrateFileToSandbox: Copying file %ls into the sandbox.", *InPath.GetNonSandboxPath() )
1168 Вызывает LowerLevel->CopyFile(*InPath.GetSandboxPath(), *InPath.GetNonSandboxPath())
1171 Вызывает LowerLevel->SetReadOnly(*InPath.GetSandboxPath(), false)
```

<a id="sym-157761"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1174 · function

```
TArray<FSandboxPlatformFile::FDirectoryItem> UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents(const FSandboxedPlatformFilePath & InPath,const TCHAR * InDirBase) const
```

AST · строки 1174–1215

```
1176 Вызывает checkf(InPath.HasSandboxPath(), TEXT("GetDirectoryContents requires a sandbox path to be set!"))
1177 Объявляет — TMap<FString, FFileStatData> FoundItems;
1180 Вызывает LowerLevel->IterateDirectoryStat(*InPath.GetSandboxPath(), [&FoundItems](const TCHAR* FilenameOrDirectory, const FFileStatData& StatData) { FoundItems.Add(FPaths::GetCleanFilename(FilenameOrDirectory), StatData); return true; })
1186 Вызывает LowerLevel->IterateDirectoryStat(*InPath.GetNonSandboxPath(), [this, &InPath, &FoundItems](const TCHAR* FilenameOrDirectory, const FFileStatData& StatData) { FString SandboxFilenameOrDirectory = FilenameOrDirectory; FString CleanFilenameOrDir = FPaths::GetCleanFilename(SandboxFilenameOrDirectory); if (!FoundItems.Contains(CleanFilenameOrDir) && !IsPathDeleted(FSandboxedPlatformFilePath::CreateSandboxPath(MoveTemp(SandboxFilenameOrDirectory), InPath))) { FoundItems.Add(MoveTemp(CleanFilenameOrDir), StatData); } return true; })
1200 Объявляет — FString DirBase(InDirBase);
1201 Объявляет — TArray<FDirectoryItem> DirectoryContents;
1202 Вызывает DirectoryContents.Reserve(FoundItems.Num())
1203 Перебор — for (const auto& FoundItemPair : FoundItems)
1205   Вызывает DirectoryContents.Add(FDirectoryItem{ DirBase / FoundItemPair.Key, FoundItemPair.Value })
1209 Вызывает DirectoryContents.Sort([](const FDirectoryItem& InOne, const FDirectoryItem& InTwo) -> bool { return InOne.Path < InTwo.Path; })
1214 Возвращает DirectoryContents
```

<a id="sym-157762"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents::__anon6e5cd6cf0a02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1181 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents::__anon6e5cd6cf0a02(const TCHAR* FilenameOrDirectory, const FFileStatData& StatData)
```

Лямбда AST · строки 1181–1184

```
1180 Захват лямбды — [&FoundItems]
1182 Вызывает FoundItems.Add(FPaths::GetCleanFilename(FilenameOrDirectory), StatData)
1183 Возвращает true
```

<a id="sym-157763"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents::__anon6e5cd6cf0b02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1187 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents::__anon6e5cd6cf0b02(const TCHAR* FilenameOrDirectory, const FFileStatData& StatData)
```

Лямбда AST · строки 1187–1197

```
1186 Захват лямбды — [this, &InPath, &FoundItems]
1188 Объявляет — FString SandboxFilenameOrDirectory = FilenameOrDirectory;
1189 Объявляет — FString CleanFilenameOrDir = FPaths::GetCleanFilename(SandboxFilenameOrDirectory);
1191 Если (!FoundItems.Contains(CleanFilenameOrDir) && !IsPathDeleted(FSandboxedPlatformFilePath::CreateSandboxPath(MoveTemp(SandboxFilenameOrDirectory), InPath)))
1194   Вызывает FoundItems.Add(MoveTemp(CleanFilenameOrDir), StatData)
1196 Возвращает true
```

<a id="sym-157764"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents::__anon6e5cd6cf0c02

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1210 · function

```
bool UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents::__anon6e5cd6cf0c02(const FDirectoryItem& InOne, const FDirectoryItem& InTwo)
```

Лямбда AST · строки 1210–1212

```
1209 Захват лямбды — []
1211 Возвращает InOne.Path < InTwo.Path
```

<a id="sym-157765"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OnSandboxDirectoryChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1218 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::OnSandboxDirectoryChanged(const TArray<FFileChangeData> & FileChanges,FSandboxedPlatformFilePath MountPath)
```

AST · строки 1218–1256

```
1220 Если (!IsSandboxEnabled())
1222   Завершает вызов без значения
1225 Если (FDirectoryWatcherModule* DirectoryWatcherModule = GetDirectoryWatcherModuleIfLoaded())
1227   Объявляет — TArray<FFileChangeData> RemappedFileChanges;
1228   Вызывает RemappedFileChanges.Reserve(FileChanges.Num())
1231   Перебор — for (const FFileChangeData& FileChange : FileChanges)
1233     Объявляет — const FSandboxedPlatformFilePath RemappedFilePath = FSandboxedPlatformFilePath::CreateNonSandboxPath( FPaths::ConvertRelativePathToFull(FileChange.Filename), MountPath );
1240     Объявляет — const FFileChangeData::EFileChangeAction RemappedAction = (FileChange.Action == FFileChangeData::FCA_Removed && LowerLevel->FileExists(*RemappedFilePath.GetNonSandboxPath())) ? FFileChangeData::FCA_Modified : FileChange.Action;
1245     Вызывает RemappedFileChanges.Emplace(RemappedFilePath.GetNonSandboxPath(), RemappedAction)
1248     Если (FileChange.Action == FFileChangeData::FCA_Added)
1250       Вызывает ClearPathDeleted(RemappedFilePath)
1254   Вызывает DirectoryWatcherModule->RegisterExternalChanges(RemappedFileChanges)
```

<a id="sym-157766"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::BroadcastFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.cpp, строка 1260 · function

```
void UE::FileSandboxCore::FSandboxPlatformFile::BroadcastFileChange(const FSandboxedPlatformFilePath & InPath,ESandboxFileChange InOldState,ESandboxFileChange InNewState)
```

AST · строки 1260–1265

```
1263 Вызывает ensure(InOldState != InNewState)
1264 Вызывает OnFileStateChangedDelegate.Broadcast(InPath, InOldState, InNewState)
```

<a id="sym-157767"></a>

## UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 28 · prototype

```
UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_TwoParams(FDeletionStateChanged,const FSandboxedPlatformFilePath &,bool)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FDeletionStateChanged,const FSandboxedPlatformFilePath &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-157768"></a>

## UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 29 · prototype

```
UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_OneParam(FSandboxedFilePathDelegate,const FSandboxedPlatformFilePath &)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FSandboxedFilePathDelegate,const FSandboxedPlatformFilePath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-157769"></a>

## UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 31 · prototype

```
UE::FileSandboxCore::DECLARE_MULTICAST_DELEGATE_ThreeParams(FFileStateChangeDelegate,const FSandboxedPlatformFilePath &,ESandboxFileChange,ESandboxFileChange)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FFileStateChangeDelegate,const FSandboxedPlatformFilePath &,ESandboxFileChange,ESandboxFileChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-157770"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FSandboxPlatformFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 37 · prototype

```
UE::FileSandboxCore::FSandboxPlatformFile::FSandboxPlatformFile(const FString & InSandboxRootPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157699)

<a id="sym-157771"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetSandboxEnabled

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 45 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetSandboxEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0158.md#sym-157702)

Комментарий исходника

```
~ begin IPlatformFile overrides
```

<a id="sym-157772"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IsSandboxEnabled

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 46 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IsSandboxEnabled() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157703)

<a id="sym-157773"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::Initialize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 47 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-0158.md#sym-157704)

<a id="sym-157774"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::Tick

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 48 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::Tick()
```

[Разбор связанной реализации](symbols-0158.md#sym-157706)

<a id="sym-157775"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetLowerLevel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 49 · prototype

```
IPlatformFile * UE::FileSandboxCore::FSandboxPlatformFile::GetLowerLevel()
```

[Разбор связанной реализации](symbols-0158.md#sym-157707)

<a id="sym-157776"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetLowerLevel

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 50 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

[Разбор связанной реализации](symbols-0158.md#sym-157708)

<a id="sym-157777"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 51 · prototype

```
const TCHAR * UE::FileSandboxCore::FSandboxPlatformFile::GetName() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157709)

<a id="sym-157778"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FileExists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 52 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157710)

<a id="sym-157779"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FileSize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 53 · prototype

```
int64 UE::FileSandboxCore::FSandboxPlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157711)

<a id="sym-157780"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DeleteFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 54 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157712)

<a id="sym-157781"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IsReadOnly

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 55 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157713)

<a id="sym-157782"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetReadOnly

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 56 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-0158.md#sym-157714)

<a id="sym-157783"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::MoveFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 57 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-0158.md#sym-157715)

<a id="sym-157784"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetTimeStamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 58 · prototype

```
FDateTime UE::FileSandboxCore::FSandboxPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157716)

<a id="sym-157785"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetTimeStamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 59 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

[Разбор связанной реализации](symbols-0158.md#sym-157717)

<a id="sym-157786"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetAccessTimeStamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 60 · prototype

```
FDateTime UE::FileSandboxCore::FSandboxPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157718)

<a id="sym-157787"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetFilenameOnDisk

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 61 · prototype

```
FString UE::FileSandboxCore::FSandboxPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157719)

<a id="sym-157788"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenRead

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 62 · prototype

```
IFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-0158.md#sym-157720)

<a id="sym-157789"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenReadNoBuffering

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 63 · prototype

```
IFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-0158.md#sym-157721)

<a id="sym-157790"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenWrite

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 64 · prototype

```
IFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-0158.md#sym-157722)

<a id="sym-157791"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DirectoryExists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 65 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-0158.md#sym-157723)

<a id="sym-157792"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::CreateDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 66 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-0158.md#sym-157724)

<a id="sym-157793"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DeleteDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 67 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-0158.md#sym-157725)

<a id="sym-157794"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetStatData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 68 · prototype

```
FFileStatData UE::FileSandboxCore::FSandboxPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-0158.md#sym-157726)

<a id="sym-157795"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 69 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-0158.md#sym-157727)

<a id="sym-157796"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectoryStat

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 70 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-0158.md#sym-157728)

<a id="sym-157797"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OpenAsyncRead

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 71 · prototype

```
IAsyncReadFileHandle * UE::FileSandboxCore::FSandboxPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-0158.md#sym-157729)

<a id="sym-157798"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::SetAsyncMinimumPriority

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 72 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags MinPriority)
```

[Разбор связанной реализации](symbols-0158.md#sym-157730)

<a id="sym-157799"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 73 · prototype

```
FString UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157731)

<a id="sym-157800"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 74 · prototype

```
FString UE::FileSandboxCore::FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0158.md#sym-157732)

<a id="sym-157801"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::PersistSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 86 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::PersistSandbox(ISourceControlProvider & InSourceControlProvider,const FPersistArgs & InParams,TFunctionRef<void (const FSandboxedPlatformFilePath &,ESandboxFileChange)> InOnPersistFile,IPersistFeedback & InPersistFeedback)
```

[Разбор связанной реализации](symbols-0158.md#sym-157734)

Комментарий исходника

```
Persist the file list from the sandbox state onto the real files Will mark files for which the operation was
successful as persisted.
@param InSourceControlProvider The source control provider to register the changes with
@param InParams	Parameters controlling the persist options specified by the user.
@param InOnPersistFile Invoked for each file successfully persisted.
@param InPersistFeedback Handles any errors that occur during persist
@return Whether the persist operation succeeded completely. False if there were errors.
```

<a id="sym-157802"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 109 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340102(const FFileChange&)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — []
109 Пустое тело функции.
```

<a id="sym-157803"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardAll

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 107 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::DiscardAll(TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FFileChange &)> InProcessFileChangeCallback=[](const FFileChange &){})
```

[Разбор связанной реализации](symbols-0158.md#sym-157735)

Комментарий исходника

```
Brings all files back to the state they had before the sandbox:
- notifies the asset registry of the file change
- unloads any FLinker instances that may depend on it
- you'll have to manually hot-reload and purge packages.
This function is useful if the user is leaving the sandbox so when the sandbox is reloaded removed, added & edited files are retained.

@see RevertSandbox: The difference to RevertSandbox is that added and edited files remain in the sandbox-internal file system, 
e.g. Intermediate/Sandboxes. This means the next time this sandbox is reloaded, the changes can be discovered.

@param OutPackagesPendingHotReload Packages that need to be hot reloaded.
@param OutPackagesPendingPurge Packages that need to be purged.
@param InProcessFileChangeCallback Invoked on non-sandbox paths, and with the file action that reverts the sandbox action. 
E.g. a file removed in sandbox would be EFileChangeAction::Added.
```

<a id="sym-157804"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 131 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340202(const FFileChange&)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — []
131 Пустое тело функции.
```

<a id="sym-157805"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::RevertSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 128 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::RevertSandbox(TConstArrayView<FString> InFilesToRevert,TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FFileChange &)> InProcessFileChangeCallback=[](const FFileChange &){})
```

[Разбор связанной реализации](symbols-0158.md#sym-157737)

Комментарий исходника

```
Brings all files back to the state they had before the sandbox:
- notifies the asset registry of the file change
- unloads any FLinker instances that may depend on it
- you'll have to manually hot-reload and purge packages.
This function is useful if the user remains in the sandbox and wants to undo a file action.

@see DiscardAll: The difference to DiscardAll is that added and edited files are removed from the sandbox-internal file system, 
e.g. Intermediate/Sandboxes. This means the next time this sandbox is reloaded, the changes will NOT be discovered.

@param InFilesToRevert Absolute or relative non-sandbox paths. If empty, discard all changes.
@param OutPackagesPendingHotReload Packages that need to be hot reloaded.
@param OutPackagesPendingPurge Packages that need to be purged.
@param InProcessFileChangeCallback Invoked on non-sandbox paths, and with the file action that reverts the sandbox action. 
E.g. a file removed in sandbox would be EFileChangeAction::Added.
```

<a id="sym-157806"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DeletedPackageExistsInNonSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 135 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::DeletedPackageExistsInNonSandbox(FString InFilename) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157739)

Комментарий исходника

```
@return Whether the given package file was deleted and exists on non sandbox path.
```

<a id="sym-157807"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OnFileStateChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 138 · function

```
FFileStateChangeDelegate & UE::FileSandboxCore::FSandboxPlatformFile::OnFileStateChanged()
```

Границы Ctags · строки 138–138

```
138 Возвращает OnFileStateChangedDelegate
```

<a id="sym-157808"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 162 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340302(const FFileChange&)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Пустое тело функции.
```

<a id="sym-157809"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 163 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340402(const FSandboxedPlatformFilePath&, EFileChangeAction)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — []
163 Пустое тело функции.
```

<a id="sym-157810"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 164 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340502(const FSandboxedPlatformFilePath&, EFileChangeAction)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-157810)

<a id="sym-157811"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 160 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::DiscardSandboxInternal(TArray<FName> & OutPackagesPendingHotReload,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FFileChange &)> InProcessRemoved=[](const FFileChange &){},TFunctionRef<void (const FSandboxedPlatformFilePath & Path,EFileChangeAction Action)> InProcessAddedOrEdited=[](const FSandboxedPlatformFilePath &,EFileChangeAction){},TConstArrayView<FString> InFilesToDiscard={})
```

[Разбор связанной реализации](symbols-0158.md#sym-157740)

Комментарий исходника

```
Brings all files back to the state they had before the sandbox:
- notifies the asset registry of the file change
- unloads any FLinker instances that may depend on it
- you'll have to manually hot-reload and purge packages.

@param OutPackagesPendingHotReload Packages that need to be hot reloaded.
@param OutPackagesPendingPurge Packages that need to be purged.
@param InProcessRemoved Invoked on non-sandbox paths, and with the file action that reverts the sandbox action. 
@param InProcessAddedOrEdited Invoked with the file action that reverts the sandbox action. 
@param InFilesToDiscard Absolute or relative non-sandbox paths to discard. If empty, discard all files.
```

<a id="sym-157812"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 171 · function

```
UE::FileSandboxCore::FSandboxPlatformFile::__anon275c00340602(const FString&)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Пустое тело функции.
```

<a id="sym-157813"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::DiscardRemoved

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 168 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::DiscardRemoved(TConstArrayView<FString> InFilesToDiscard,TArray<FName> & OutPackagesPendingPurge,TFunctionRef<void (const FString &)> InProcessRemoved=[](const FString &){})
```

[Разбор связанной реализации](symbols-0158.md#sym-157743)

Комментарий исходника

```
Utility for discarding files marked as removed.
```

<a id="sym-157814"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathMounted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 175 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157745)

Комментарий исходника

```
Callback when a new content path is mounted
```

<a id="sym-157815"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathDismounted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 177 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::OnContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157746)

Комментарий исходника

```
Callback when an existing content path is unmounted
```

<a id="sym-157816"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::RegisterContentMountPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 180 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::RegisterContentMountPath(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157747)

Комментарий исходника

```
Register a mount path from a source content path
```

<a id="sym-157817"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::UnregisterContentMountPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 182 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::UnregisterContentMountPath(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157748)

Комментарий исходника

```
Unregister a mount path from a source content path
```

<a id="sym-157818"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 185 · prototype

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath(FString InFilename,const bool bEvenIfDisabled=false) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157750)

Комментарий исходника

```
Resolve the given path to its sandbox path (if any)
```

<a id="sym-157819"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath_Absolute

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 187 · prototype

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::ToSandboxPath_Absolute(FString InFilename,const bool bEvenIfDisabled=false) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157751)

Комментарий исходника

```
Resolve the given path to its sandbox path (if any) from an absolute filename
```

<a id="sym-157820"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 189 · prototype

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath(FString InFilename) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157752)

Комментарий исходника

```
Resolve the given path to its non-sandbox path (if any)
```

<a id="sym-157821"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath_Absolute

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 191 · prototype

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxPlatformFile::FromSandboxPath_Absolute(FString InFilename) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157753)

Комментарий исходника

```
Resolve the given path to its non-sandbox path (if any) from an absolute filename
```

<a id="sym-157822"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::IsPathDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 194 · prototype

```
bool UE::FileSandboxCore::FSandboxPlatformFile::IsPathDeleted(const FSandboxedPlatformFilePath & InPath) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157754)

Комментарий исходника

```
@return Whether a file or directory that existed in the non-sandbox has been explicitly deleted by the sandbox.
```

<a id="sym-157823"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::MarkPathDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 196 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::MarkPathDeleted(const FSandboxedPlatformFilePath & InPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157755)

Комментарий исходника

```
Set that the non-sandbox file or directory is explicitly deleted by the sandbox.
```

<a id="sym-157824"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::ClearPathDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 198 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::ClearPathDeleted(const FSandboxedPlatformFilePath & InPath,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0158.md#sym-157757)

Комментарий исходника

```
Clears the deletion state. The file or directory is no longer explicitly deleted by the sandbox.
```

<a id="sym-157825"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::NotifyFileDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 201 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::NotifyFileDeleted(const FSandboxedPlatformFilePath & InPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157759)

Комментарий исходника

```
Notify that a file has been explicitly deleted from the sandbox
```

<a id="sym-157826"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::MigrateFileToSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 204 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::MigrateFileToSandbox(const FSandboxedPlatformFilePath & InPath) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157760)

Комментарий исходника

```
Helper function to ensure that a sandbox contains a copy of the non-sandbox file (eg, prior to opening an existing file for writing) - does nothing if the sandbox already has the file, or if there is no non-sandbox file to copy
```

<a id="sym-157827"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 207 · prototype

```
TArray<FDirectoryItem> UE::FileSandboxCore::FSandboxPlatformFile::GetDirectoryContents(const FSandboxedPlatformFilePath & InPath,const TCHAR * InDirBase) const
```

Комментарий исходника

```
Helper function to get the contents of a directory, taking into account the sandbox state - paths are returned relative to InDirBase
```

<a id="sym-157828"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::OnSandboxDirectoryChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 211 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::OnSandboxDirectoryChanged(const TArray<FFileChangeData> & FileChanges,FSandboxedPlatformFilePath MountPath)
```

[Разбор связанной реализации](symbols-0158.md#sym-157765)

Комментарий исходника

```
Called when a file in a sandbox directory changes on disk
```

<a id="sym-157829"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::BroadcastFileChange

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 215 · prototype

```
void UE::FileSandboxCore::FSandboxPlatformFile::BroadcastFileChange(const FSandboxedPlatformFilePath & InPath,ESandboxFileChange InOldState,ESandboxFileChange InNewState)
```

[Разбор связанной реализации](symbols-0158.md#sym-157766)

Комментарий исходника

```
Broadcasts OnFileStateChangedDelegate and checks invariants.
```

<a id="sym-157830"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::PersistItem

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 218 · prototype

```
ESandboxFileChange UE::FileSandboxCore::FSandboxPlatformFile::PersistItem(const FSandboxedPlatformFilePath & InFile,ISourceControlProvider & InSourceControlProvider,const FPersistArgs & InParams,IPersistFeedback & InErrorHandler)
```

[Разбор связанной реализации](symbols-0158.md#sym-157733)

Комментарий исходника

```
Attempts to persist the file.
```

<a id="sym-157831"></a>

## UE::FileSandboxCore::FSandboxPlatformFile::GetSandboxRootPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxPlatformFile.h, строка 223 · prototype

```
FString UE::FileSandboxCore::FSandboxPlatformFile::GetSandboxRootPath() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157701)

<a id="sym-157832"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 18 · function

```
UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath(FString && InNonSandboxPath)
```

AST · строки 18–22

```
19 Инициализирует — : SandboxPath() , NonSandboxPath(MoveTemp(InNonSandboxPath))
21 Пустое тело функции.
```

<a id="sym-157833"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 24 · function

```
UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath(FString && InNonSandboxPath,FString && InSandboxPath)
```

AST · строки 24–28

```
25 Инициализирует — : SandboxPath(MoveTemp(InSandboxPath)) , NonSandboxPath(MoveTemp(InNonSandboxPath))
27 Пустое тело функции.
```

<a id="sym-157834"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateMountPoint

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 36 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateMountPoint(const FString & InSandboxMountPointPath,const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 36–43

```
40 Объявляет — FString AbsoluteSandboxPath = FPaths::ConvertRelativePathToFull(InSandboxMountPointPath / InAssetPath) / TEXT("");
41 Объявляет — FString AbsoluteNonSandboxPath = FPaths::ConvertRelativePathToFull(InFilesystemPath) / TEXT("");
42 Возвращает FSandboxedPlatformFilePath(MoveTemp(AbsoluteNonSandboxPath), MoveTemp(AbsoluteSandboxPath))
```

<a id="sym-157835"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 45 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateSandboxPath(FString && InNonSandboxPath,const FSandboxedPlatformFilePath & InRootPath)
```

AST · строки 45–49

```
47 Вызывает checkf(InRootPath.HasSandboxPath(), TEXT("Root '%s' had no sandbox path set!"), *InRootPath.GetNonSandboxPath())
48 Возвращает CreateSandboxPath(MoveTemp(InNonSandboxPath), InRootPath.GetSandboxPath(), InRootPath.GetNonSandboxPath())
```

<a id="sym-157836"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 51 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateSandboxPath(FString && InNonSandboxPath,const FString & InRootSandboxPath,const FString & InRootNonSandboxPath)
```

AST · строки 51–60

```
55 Объявляет — FString ResolvedSandboxPath = InNonSandboxPath + TEXT("/");
56 Вызывает checkf(ResolvedSandboxPath.StartsWith(InRootNonSandboxPath), TEXT("Path '%s' was not under the root '%s'!"), *InNonSandboxPath, *InRootNonSandboxPath)
57 Вызывает ResolvedSandboxPath.ReplaceInline(*InRootNonSandboxPath, *InRootSandboxPath)
58 Вызывает ResolvedSandboxPath.RemoveAt(ResolvedSandboxPath.Len() - 1, EAllowShrinking::No)
59 Возвращает FSandboxedPlatformFilePath(MoveTemp(InNonSandboxPath), MoveTemp(ResolvedSandboxPath))
```

<a id="sym-157837"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateNonSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 62 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateNonSandboxPath(FString && InSandboxPath,const FSandboxedPlatformFilePath & InRootPath)
```

AST · строки 62–66

```
64 Вызывает checkf(InRootPath.HasSandboxPath(), TEXT("Root '%s' had no sandbox path set!"), *InRootPath.GetNonSandboxPath())
65 Возвращает CreateNonSandboxPath(MoveTemp(InSandboxPath), InRootPath.GetSandboxPath(), InRootPath.GetNonSandboxPath())
```

<a id="sym-157838"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateNonSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 68 · function

```
FSandboxedPlatformFilePath UE::FileSandboxCore::FSandboxedPlatformFilePath::CreateNonSandboxPath(FString && InSandboxPath,const FString & InRootSandboxPath,const FString & InRootNonSandboxPath)
```

AST · строки 68–77

```
72 Объявляет — FString ResolvedNonSandboxPath = InSandboxPath + TEXT("/");
73 Вызывает checkf(ResolvedNonSandboxPath.StartsWith(InRootSandboxPath), TEXT("Path '%s' was not under the root '%s'!"), *InRootSandboxPath, *InRootSandboxPath)
74 Вызывает ResolvedNonSandboxPath.ReplaceInline(*InRootSandboxPath, *InRootNonSandboxPath)
75 Вызывает ResolvedNonSandboxPath.RemoveAt(ResolvedNonSandboxPath.Len() - 1, EAllowShrinking::No)
76 Возвращает FSandboxedPlatformFilePath(MoveTemp(ResolvedNonSandboxPath), MoveTemp(InSandboxPath))
```

<a id="sym-157839"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 80 · prototype

```
UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath(const FSandboxedPlatformFilePath &)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-157840"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::operator =

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 81 · prototype

```
FSandboxedPlatformFilePath & UE::FileSandboxCore::FSandboxedPlatformFilePath::operator =(const FSandboxedPlatformFilePath &)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-157841"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 84 · prototype

```
UE::FileSandboxCore::FSandboxedPlatformFilePath::FSandboxedPlatformFilePath(FSandboxedPlatformFilePath &&)
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-157842"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::operator =

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 85 · prototype

```
FSandboxedPlatformFilePath & UE::FileSandboxCore::FSandboxedPlatformFilePath::operator =(FSandboxedPlatformFilePath &&)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-157843"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::operator ==

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 87 · function

```
bool UE::FileSandboxCore::FSandboxedPlatformFilePath::operator ==(const FSandboxedPlatformFilePath & Rhs) const
```

AST · строки 87–90

```
89 Возвращает GetSandboxPath() == Rhs.GetSandboxPath() && GetNonSandboxPath() == Rhs.GetNonSandboxPath()
```

<a id="sym-157844"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::HasSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 93 · function

```
bool UE::FileSandboxCore::FSandboxedPlatformFilePath::HasSandboxPath() const
```

AST · строки 93–96

```
95 Возвращает SandboxPath.Len() > 0
```

<a id="sym-157845"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::GetSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 99 · function

```
const FSandboxPath & UE::FileSandboxCore::FSandboxedPlatformFilePath::GetSandboxPath() const
```

Границы Ctags · строки 99–102

```
101 Возвращает SandboxPath
```

<a id="sym-157846"></a>

## UE::FileSandboxCore::FSandboxedPlatformFilePath::GetNonSandboxPath

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 105 · function

```
const FNonSandboxPath & UE::FileSandboxCore::FSandboxedPlatformFilePath::GetNonSandboxPath() const
```

Границы Ctags · строки 105–108

```
107 Возвращает NonSandboxPath
```

<a id="sym-157847"></a>

## UE::FileSandboxCore::GetTypeHash

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/Platform/SandboxedPlatformFilePath.h, строка 110 · function

```
uint32 UE::FileSandboxCore::GetTypeHash(const FSandboxedPlatformFilePath & InPath)
```

AST · строки 110–113

```
112 Возвращает HashCombine(GetTypeHash(InPath.SandboxPath), GetTypeHash(InPath.NonSandboxPath))
```

<a id="sym-157848"></a>

## UE::FileSandboxCore::Private::AddDiscardedFileChangeInManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 33 · function

```
void UE::FileSandboxCore::Private::AddDiscardedFileChangeInManifest(FFileSandboxCore_ManifestData & OutManifestData,const FFileChange & InChange,const FFileSandboxCore_TimedAbsoluteFilePathArray & InDeletedFiles)
```

AST · строки 33–50

```
38 Выбор ветви — switch (InChange.Action)
40   Ветка EFileChangeAction::Added
42     Объявляет — const TOptional<FDateTime> Time = InDeletedFiles.GetTimestamp(InChange.Filename);
43     Вызывает OutManifestData.DeletedFiles.Add(InChange.Filename, Time.Get(FDateTime::UtcNow()))
44     Выходит из ближайшего цикла или switch — break;
46   Ветка EFileChangeAction::Modified
46     Вызывает OutManifestData.ModifiedFiles.Add(InChange.Filename)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка EFileChangeAction::Removed
47     Вызывает OutManifestData.AddedFiles.Add(InChange.Filename)
47     Выходит из ближайшего цикла или switch — break;
48   Ветка default
48     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-157849"></a>

## UE::FileSandboxCore::Private::RemoveRevertedFileChangeFromManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 56 · function

```
void UE::FileSandboxCore::Private::RemoveRevertedFileChangeFromManifest(FFileSandboxCore_ManifestData & OutManifestData,const FFileChange & InChange)
```

AST · строки 56–65

```
58 Выбор ветви — switch (InChange.Action)
60   Ветка EFileChangeAction::Added
60     Вызывает OutManifestData.DeletedFiles.Remove(InChange.Filename)
60     Выходит из ближайшего цикла или switch — break;
61   Ветка EFileChangeAction::Modified
61     Вызывает OutManifestData.ModifiedFiles.Remove(InChange.Filename)
61     Выходит из ближайшего цикла или switch — break;
62   Ветка EFileChangeAction::Removed
62     Вызывает OutManifestData.AddedFiles.Remove(InChange.Filename)
62     Выходит из ближайшего цикла или switch — break;
63   Ветка default
63     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-157850"></a>

## UE::FileSandboxCore::Private::TrackFileChangeInManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 67 · function

```
void UE::FileSandboxCore::Private::TrackFileChangeInManifest(FFileSandboxCore_ManifestData & OutManifestData,const FSandboxedFileChangeInfo & InChange)
```

AST · строки 67–81

```
69 Выбор ветви — switch (InChange.Action)
71   Ветка ESandboxFileChange::Added
71     Вызывает OutManifestData.AddedFiles.Add(InChange.Path)
71     Выходит из ближайшего цикла или switch — break;
72   Ветка ESandboxFileChange::Edited
72     Вызывает OutManifestData.ModifiedFiles.Add(InChange.Path)
72     Выходит из ближайшего цикла или switch — break;
73   Ветка ESandboxFileChange::Removed
75     Объявляет — FDateTime Timestamp = InChange.Timestamp != FDateTime::MinValue() ? InChange.Timestamp : FDateTime::UtcNow();
76     Вызывает OutManifestData.DeletedFiles.Add(InChange.Path, Timestamp)
77     Выходит из ближайшего цикла или switch — break;
79   Ветка default
79     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-157851"></a>

## UE::FileSandboxCore::Private::AppendPackagesWithInMemoryChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 89 · function

```
void UE::FileSandboxCore::Private::AppendPackagesWithInMemoryChanges(TArray<FName> & OutPackagesPendingHotReload)
```

AST · строки 89–96

```
91 Объявляет — const TArray<UPackage*> DirtyPackages = GetDirtyPackages();
92 Вызывает Algo::TransformIf(DirtyPackages, OutPackagesPendingHotReload, [&](UPackage* Package) { return !OutPackagesPendingHotReload.Contains(Package->GetFName()); }, [&](UPackage* Package) { return Package->GetFName(); } )
```

<a id="sym-157852"></a>

## UE::FileSandboxCore::Private::AppendPackagesWithInMemoryChanges::__anonacc664ab0102

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 93 · function

```
UE::FileSandboxCore::Private::AppendPackagesWithInMemoryChanges::__anonacc664ab0102(UPackage* Package)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [&]
93 Возвращает !OutPackagesPendingHotReload.Contains(Package->GetFName())
```

<a id="sym-157853"></a>

## UE::FileSandboxCore::Private::AppendPackagesWithInMemoryChanges::__anonacc664ab0202

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 94 · function

```
UE::FileSandboxCore::Private::AppendPackagesWithInMemoryChanges::__anonacc664ab0202(UPackage* Package)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [&]
94 Возвращает Package->GetFName()
```

<a id="sym-157854"></a>

## UE::FileSandboxCore::FSandboxInstance::CreateNewSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 99 · function

```
TUniquePtr<FSandboxInstance> UE::FileSandboxCore::FSandboxInstance::CreateNewSandbox(FString InRootDirectory,const FSandboxInitArgs & InInitArgs,const FFileSandboxCore_SandboxMetaData & InMetaData)
```

AST · строки 99–108

```
103 Объявляет — FFileSandboxCore_ManifestData ManifestData;
104 Вызывает ManifestData.Initialize()
106 Объявляет — const bool bSuccess = FileSandboxCore::SaveManifest(ManifestData, *InRootDirectory) && SaveMetaData(InMetaData, InRootDirectory);
107 Возвращает bSuccess ? MakeUnique<FSandboxInstance>(MoveTemp(InRootDirectory), InInitArgs, ManifestData, InMetaData) : nullptr
```

<a id="sym-157855"></a>

## UE::FileSandboxCore::FSandboxInstance::LoadSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 110 · function

```
TUniquePtr<FSandboxInstance> UE::FileSandboxCore::FSandboxInstance::LoadSandbox(FString InRootDirectory,const FSandboxInitArgs & InInitArgs)
```

AST · строки 110–122

```
112 Объявляет — TOptional<FFileSandboxCore_ManifestData> ManifestData = LoadManifest(InRootDirectory);
113 Объявляет — TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InRootDirectory);
114 Объявляет — const bool bSuccess = ManifestData && MetaData;
115 Если (!bSuccess)
117   Возвращает nullptr
120 Вызывает MigrateManifestFilePaths(*ManifestData)
121 Возвращает bSuccess ? MakeUnique<FSandboxInstance>(MoveTemp(InRootDirectory), InInitArgs, MoveTemp(*ManifestData), MoveTemp(*MetaData)) : nullptr
```

<a id="sym-157856"></a>

## UE::FileSandboxCore::FSandboxInstance::FSandboxInstance

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 124 · function

```
UE::FileSandboxCore::FSandboxInstance::FSandboxInstance(FString InRootDirectory,const FSandboxInitArgs & InitArgs,FFileSandboxCore_ManifestData InManifestData,FFileSandboxCore_SandboxMetaData InMetaData)
```

AST · строки 124–144

```
128 Инициализирует — : RootDirectory(FPaths::ConvertRelativePathToFull(MoveTemp(InRootDirectory))) , ManifestContent(MoveTemp(InManifestData)) , MetaData(MoveTemp(InMetaData)) , PackageReloadHandler(InitArgs.ReloadHandler ? InitArgs.ReloadHandler.ToSharedRef() : MakeShared<FDefaultPackageReloadHandler>()) , PlatformFile(MakeUnique<FSandboxPlatformFile>(RootDirectory)) , SourceControlSandbox(*this, MakeConfigFromInitArgs(InitArgs))
135 Вызывает PlatformFile->Initialize(&InitArgs.GetPlatformFile(), TEXT(""))
136 Вызывает ReplayChanges( *PackageReloadHandler, ManifestContent.DeletedFiles.GetFiles(), ManifestContent.ModifiedFiles.GetFiles(), ManifestContent.AddedFiles.GetFiles() )
141 Вызывает PlatformFile->OnFileStateChanged().AddRaw(this, &FSandboxInstance::OnFileDeletionStateChanged)
143 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FSandboxInstance::OnEndOfFrame)
```

<a id="sym-157857"></a>

## UE::FileSandboxCore::FSandboxInstance::~FSandboxInstance

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 146 · function

```
UE::FileSandboxCore::FSandboxInstance::~FSandboxInstance()
```

AST · строки 146–179

```
148 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
150 Объявляет — FFileSandboxCore_TimedAbsoluteFilePathArray DeletedFiles = MoveTemp(ManifestContent.DeletedFiles);
151 Вызывает ManifestContent.Empty()
152 Объявляет — TArray<FName> PackagesPendingHotReload, PackagesPendingPurge;
153 Вызывает PlatformFile->DiscardAll(PackagesPendingHotReload, PackagesPendingPurge, [this, &DeletedFiles](const FFileChange& Change) { Private::AddDiscardedFileChangeInManifest(ManifestContent, Change, DeletedFiles); })
157 Вызывает PlatformFile.Reset()
160 Вызывает SaveManifest()
162 Если (!FPaths::FileExists(RootDirectory / GetMetadataFileName()))
164   Вызывает SaveMetaData(MetaData, RootDirectory)
167 Если (!IsEngineExitRequested())
169   Вызывает Private::AppendPackagesWithInMemoryChanges(PackagesPendingHotReload)
173   Вызывает AppendExternalPersistentLevelForReload(PackagesPendingHotReload, PackagesPendingPurge)
176   Вызывает PackageReloadHandler->PurgePackages(FPurgePackageArgs(ESandboxPackageReloadPhase::Shutdown, PackagesPendingPurge))
177   Вызывает PackageReloadHandler->HotReloadPackages(FHotReloadPackageArgs(ESandboxPackageReloadPhase::Shutdown, PackagesPendingHotReload))
```

<a id="sym-157858"></a>

## UE::FileSandboxCore::FSandboxInstance::~FSandboxInstance::__anonacc664ab0302

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 154 · function

```
UE::FileSandboxCore::FSandboxInstance::~FSandboxInstance::__anonacc664ab0302(const FFileChange& Change)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this, &DeletedFiles]
155 Вызывает Private::AddDiscardedFileChangeInManifest(ManifestContent, Change, DeletedFiles)
```

<a id="sym-157859"></a>

## UE::FileSandboxCore::FSandboxInstance::PersistSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 181 · function

```
FPersistResult UE::FileSandboxCore::FSandboxInstance::PersistSandbox(const FPersistArgs & InArgs)
```

AST · строки 181–220

```
183 Объявляет — bool bManifestNeedsSave = false;
184 Объявляет — const auto HandleFileOp = [this, &bManifestNeedsSave](const FSandboxedPlatformFilePath& InPath, ESandboxFileChange InPersistType) { switch (InPersistType) { case ESandboxFileChange::Removed: bManifestNeedsSave |= ManifestContent.DeletedFiles.Remove(InPath.GetNonSandboxPath()); break; case ESandboxFileChange::Added: bManifestNeedsSave |= ManifestContent.AddedFiles.Remove(InPath.GetNonSandboxPath()); break; case ESandboxFileChange::Edited: bManifestNeedsSave |= ManifestContent.ModifiedFiles.Remove(InPath.GetNonSandboxPath()); break; default: checkNoEntry(); break; } };
202 Объявляет — FLogPersistFeedback ErrorLogger;
203 Объявляет — FAggregatePersistFeedback Aggregate({ InArgs.Feedback, &ErrorLogger });
204 Объявляет — const bool bFullSuccess = PlatformFile->PersistSandbox( SourceControlSandbox.GetProxiedSourceControl(), InArgs, HandleFileOp, Aggregate );
208 Если (bManifestNeedsSave)
210   Вызывает SaveManifest()
213   Вызывает OnSandboxedFilesChangedDelegate.Broadcast()
216 Возвращает FPersistResult { bFullSuccess ? EPersistStatus::Success : EPersistStatus::Failure }
```

<a id="sym-157860"></a>

## UE::FileSandboxCore::FSandboxInstance::PersistSandbox::__anonacc664ab0402

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 185 · function

```
UE::FileSandboxCore::FSandboxInstance::PersistSandbox::__anonacc664ab0402(const FSandboxedPlatformFilePath& InPath, ESandboxFileChange InPersistType)
```

Лямбда AST · строки 185–200

```
184 Захват лямбды — [this, &bManifestNeedsSave]
186 Выбор ветви — switch (InPersistType)
188   Ветка ESandboxFileChange::Removed
189     Обновляет bManifestNeedsSave операцией |= с ManifestContent.DeletedFiles.Remove(InPath.GetNonSandboxPath())
190     Выходит из ближайшего цикла или switch — break;
191   Ветка ESandboxFileChange::Added
192     Обновляет bManifestNeedsSave операцией |= с ManifestContent.AddedFiles.Remove(InPath.GetNonSandboxPath())
193     Выходит из ближайшего цикла или switch — break;
194   Ветка ESandboxFileChange::Edited
195     Обновляет bManifestNeedsSave операцией |= с ManifestContent.ModifiedFiles.Remove(InPath.GetNonSandboxPath())
196     Выходит из ближайшего цикла или switch — break;
198   Ветка default
198     Вызывает checkNoEntry()
198     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-157861"></a>

## UE::FileSandboxCore::FSandboxInstance::RevertAll

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 223 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FRevertResult UE::FileSandboxCore::FSandboxInstance::RevertAll()
```

AST · строки 223–229

```
225 Объявляет — const FRevertResult Result = RevertSandbox(FRevertArgs());
226 Вызывает PackageReloadHandler->PurgePackages(FPurgePackageArgs(ESandboxPackageReloadPhase::Sandboxed, Result.PackagesPendingPurge))
227 Вызывает PackageReloadHandler->HotReloadPackages(FHotReloadPackageArgs(ESandboxPackageReloadPhase::Sandboxed, Result.PackagesPendingHotReload))
228 Возвращает Result
```

<a id="sym-157862"></a>

## UE::FileSandboxCore::FSandboxInstance::RevertSpecified

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 233 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FRevertResult UE::FileSandboxCore::FSandboxInstance::RevertSpecified(const TConstArrayView<FString> & InFiles)
```

AST · строки 233–239

```
235 Объявляет — const FRevertResult Result = RevertSandbox(FRevertArgs(InFiles));
236 Вызывает PackageReloadHandler->PurgePackages(FPurgePackageArgs(ESandboxPackageReloadPhase::Sandboxed, Result.PackagesPendingPurge))
237 Вызывает PackageReloadHandler->HotReloadPackages(FHotReloadPackageArgs(ESandboxPackageReloadPhase::Sandboxed, Result.PackagesPendingHotReload))
238 Возвращает Result
```

<a id="sym-157863"></a>

## UE::FileSandboxCore::FSandboxInstance::RevertSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 243 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FRevertResult UE::FileSandboxCore::FSandboxInstance::RevertSandbox(const FRevertArgs & InArgs)
```

AST · строки 243–261

```
245 Объявляет — FRevertResult Result;
246 Вызывает PlatformFile->RevertSandbox( InArgs.FilesToRevert, Result.PackagesPendingHotReload, Result.PackagesPendingPurge, [this](const FFileChange& Change) { Private::RemoveRevertedFileChangeFromManifest(ManifestContent, Change);} )
250 Вызывает SaveManifest()
253 Вызывает OnSandboxedFilesChangedDelegate.Broadcast()
255 Если (!IsEngineExitRequested())
257   Вызывает Private::AppendPackagesWithInMemoryChanges(Result.PackagesPendingHotReload)
258   Вызывает AppendExternalPersistentLevelForReload(Result.PackagesPendingHotReload, Result.PackagesPendingPurge)
260 Возвращает Result
```

<a id="sym-157864"></a>

## UE::FileSandboxCore::FSandboxInstance::RevertSandbox::__anonacc664ab0502

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 248 · function

```
UE::FileSandboxCore::FSandboxInstance::RevertSandbox::__anonacc664ab0502(const FFileChange& Change)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Вызывает Private::RemoveRevertedFileChangeFromManifest(ManifestContent, Change)
```

<a id="sym-157865"></a>

## UE::FileSandboxCore::FSandboxInstance::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 264 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS void UE::FileSandboxCore::FSandboxInstance::EnumerateFileChanges(TFunctionRef<FProcessFileChangeSignature> InProcess,EFileEnumerationFlags InFlags) const
```

AST · строки 264–267

```
266 Вызывает FileSandboxCore::EnumerateFileChanges(*PlatformFile->GetLowerLevel(), GetRootDirectory(), ManifestContent, InProcess, InFlags)
```

<a id="sym-157866"></a>

## UE::FileSandboxCore::FSandboxInstance::GetSandboxedFileTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 269 · function

```
TOptional<FDateTime> UE::FileSandboxCore::FSandboxInstance::GetSandboxedFileTimestamp(const FString & InFilePath) const
```

AST · строки 269–272

```
271 Возвращает GetSandboxTimestamp(InFilePath, GetRootDirectory(), ManifestContent)
```

<a id="sym-157867"></a>

## UE::FileSandboxCore::FSandboxInstance::DeletedPackageExistsInNonSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 274 · function

```
bool UE::FileSandboxCore::FSandboxInstance::DeletedPackageExistsInNonSandbox(const FString & InFilename) const
```

Возвращает результат PlatformFile->DeletedPackageExistsInNonSandbox с аргументами InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает PlatformFile->DeletedPackageExistsInNonSandbox(InFilename)
```

<a id="sym-157868"></a>

## UE::FileSandboxCore::FSandboxInstance::OnFileDeletionStateChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 279 · function

```
void UE::FileSandboxCore::FSandboxInstance::OnFileDeletionStateChanged(const FSandboxedPlatformFilePath & InFile,ESandboxFileChange InOldState,ESandboxFileChange InNewState)
```

AST · строки 279–308

```
281 Объявляет — const FNonSandboxPath NonSandboxPath = InFile.GetNonSandboxPath();
283 Объявляет — const ESandboxRefreshFlags CurrentFlags = RefreshFlags.load();
284 Объявляет — const bool bWasDeleted = InNewState == ESandboxFileChange::Removed;
285 Если (bWasDeleted)
287   Вызывает ManifestContent.ModifiedFiles.Remove(NonSandboxPath)
288   Объявляет — const bool bWasAdded = ManifestContent.AddedFiles.Remove(NonSandboxPath);
289   Если (!bWasAdded)
291     Вызывает ManifestContent.DeletedFiles.Add(NonSandboxPath)
293   Вызывает SaveManifest()
294   Записывает в RefreshFlags значение CurrentFlags | ESandboxRefreshFlags::BroadcastChanges
295   Завершает вызов без значения
297 Иначе
297   Если (InOldState == ESandboxFileChange::Removed && InNewState == ESandboxFileChange::Edited)
300     Вызывает ManifestContent.DeletedFiles.Remove(NonSandboxPath)
301     Вызывает ManifestContent.ModifiedFiles.Add(NonSandboxPath)
302     Вызывает SaveManifest()
303     Записывает в RefreshFlags значение CurrentFlags | ESandboxRefreshFlags::BroadcastChanges
304     Завершает вызов без значения
307 Записывает в RefreshFlags значение CurrentFlags | ESandboxRefreshFlags::UpdateManifest | ESandboxRefreshFlags::BroadcastChanges
```

<a id="sym-157869"></a>

## UE::FileSandboxCore::FSandboxInstance::SaveManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 310 · function

```
bool UE::FileSandboxCore::FSandboxInstance::SaveManifest()
```

AST · строки 310–314

```
312 Вызывает TrimToReferencedMountPoints(ManifestContent)
313 Возвращает FileSandboxCore::SaveManifest(ManifestContent, GetRootDirectory())
```

<a id="sym-157870"></a>

## UE::FileSandboxCore::FSandboxInstance::OnEndOfFrame

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 316 · function

```
void UE::FileSandboxCore::FSandboxInstance::OnEndOfFrame()
```

AST · строки 316–345

```
318 Объявляет — const ESandboxRefreshFlags CurrentFlags = RefreshFlags.exchange(ESandboxRefreshFlags::None);
319 Если (CurrentFlags == ESandboxRefreshFlags::None)
321   Завершает вызов без значения
327 Если (EnumHasAnyFlags(CurrentFlags, ESandboxRefreshFlags::UpdateManifest))
329   Объявляет — FFileSandboxCore_ManifestData NewManifest;
330   Вызывает NewManifest.Initialize()
331   Вызывает EnumerateFileChanges([&NewManifest](const FSandboxedFileChangeInfo& Change) { Private::TrackFileChangeInManifest(NewManifest, Change); return EBreakBehavior::Continue; }, EFileEnumerationFlags::IncludeTimestamps)
337   Записывает в ManifestContent значение MoveTemp(NewManifest)
338   Вызывает SaveManifest()
341 Если (EnumHasAnyFlags(CurrentFlags, ESandboxRefreshFlags::BroadcastChanges))
343   Вызывает OnSandboxedFilesChangedDelegate.Broadcast()
```

<a id="sym-157871"></a>

## UE::FileSandboxCore::FSandboxInstance::OnEndOfFrame::__anonacc664ab0602

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.cpp, строка 332 · function

```
UE::FileSandboxCore::FSandboxInstance::OnEndOfFrame::__anonacc664ab0602(const FSandboxedFileChangeInfo& Change)
```

Лямбда AST · строки 332–335

```
331 Захват лямбды — [&NewManifest]
333 Вызывает Private::TrackFileChangeInManifest(NewManifest, Change)
334 Возвращает EBreakBehavior::Continue
```

<a id="sym-157872"></a>

## UE::FileSandboxCore::FSandboxInstance::CreateNewSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 23 · prototype

```
TUniquePtr<FSandboxInstance> UE::FileSandboxCore::FSandboxInstance::CreateNewSandbox(FString InRootDirectory,const FSandboxInitArgs & InInitArgs,const FFileSandboxCore_SandboxMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-0158.md#sym-157854)

Комментарий исходника

```
Initializes InRootDirectory with a new sandbox.
```

<a id="sym-157873"></a>

## UE::FileSandboxCore::FSandboxInstance::LoadSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 27 · prototype

```
TUniquePtr<FSandboxInstance> UE::FileSandboxCore::FSandboxInstance::LoadSandbox(FString InRootDirectory,const FSandboxInitArgs & InInitArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157855)

Комментарий исходника

```
Loads a preexisting sandbox from InRootDirectory.
```

<a id="sym-157874"></a>

## UE::FileSandboxCore::FSandboxInstance::FSandboxInstance

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 29 · prototype

```
UE::FileSandboxCore::FSandboxInstance::FSandboxInstance(FString InRootDirectory,const FSandboxInitArgs & InitArgs,FFileSandboxCore_ManifestData InManifestData,FFileSandboxCore_SandboxMetaData InMetaData)
```

[Разбор связанной реализации](symbols-0158.md#sym-157856)

<a id="sym-157875"></a>

## UE::FileSandboxCore::FSandboxInstance::GetManifestContent

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 39 · function

```
const FFileSandboxCore_ManifestData & UE::FileSandboxCore::FSandboxInstance::GetManifestContent() const
```

Границы Ctags · строки 39–39

```
39 Возвращает ManifestContent
```

<a id="sym-157876"></a>

## UE::FileSandboxCore::FSandboxInstance::GetLowerLevelPlatformFile

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 40 · function

```
IPlatformFile & UE::FileSandboxCore::FSandboxInstance::GetLowerLevelPlatformFile() const
```

Границы Ctags · строки 40–40

```
40 Возвращает *PlatformFile->GetLowerLevel()
```

<a id="sym-157877"></a>

## UE::FileSandboxCore::FSandboxInstance::PersistSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 43 · prototype

```
FPersistResult UE::FileSandboxCore::FSandboxInstance::PersistSandbox(const FPersistArgs & InArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157859)

Комментарий исходника

```
~ Begin ISandboxInstance Interface
```

<a id="sym-157878"></a>

## UE::FileSandboxCore::FSandboxInstance::RevertAll

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 44 · prototype

```
FRevertResult UE::FileSandboxCore::FSandboxInstance::RevertAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-157879"></a>

## UE::FileSandboxCore::FSandboxInstance::RevertSpecified

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 45 · prototype

```
FRevertResult UE::FileSandboxCore::FSandboxInstance::RevertSpecified(const TConstArrayView<FString> & InFiles)
```

Реализация для этой записи пока не установлена.

<a id="sym-157880"></a>

## UE::FileSandboxCore::FSandboxInstance::RevertSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 47 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FRevertResult UE::FileSandboxCore::FSandboxInstance::RevertSandbox(const FRevertArgs & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-157881"></a>

## UE::FileSandboxCore::FSandboxInstance::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 49 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS void UE::FileSandboxCore::FSandboxInstance::EnumerateFileChanges(TFunctionRef<FProcessFileChangeSignature> InProcess,EFileEnumerationFlags InFlags) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157865)

<a id="sym-157882"></a>

## UE::FileSandboxCore::FSandboxInstance::GetSandboxedFileTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 50 · prototype

```
TOptional<FDateTime> UE::FileSandboxCore::FSandboxInstance::GetSandboxedFileTimestamp(const FString & InFilePath) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157866)

<a id="sym-157883"></a>

## UE::FileSandboxCore::FSandboxInstance::DeletedPackageExistsInNonSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 51 · prototype

```
bool UE::FileSandboxCore::FSandboxInstance::DeletedPackageExistsInNonSandbox(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157867)

<a id="sym-157884"></a>

## UE::FileSandboxCore::FSandboxInstance::GetInitialMetaData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 52 · function

```
const FFileSandboxCore_SandboxMetaData & UE::FileSandboxCore::FSandboxInstance::GetInitialMetaData() const
```

Границы Ctags · строки 52–52

```
52 Возвращает MetaData
```

<a id="sym-157885"></a>

## UE::FileSandboxCore::FSandboxInstance::GetRootDirectory

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 53 · function

```
const TCHAR * UE::FileSandboxCore::FSandboxInstance::GetRootDirectory() const
```

AST · строки 53–53

```
53 Возвращает *RootDirectory
```

<a id="sym-157886"></a>

## UE::FileSandboxCore::FSandboxInstance::OnSandboxedFilesChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 54 · function

```
FSimpleMulticastDelegate & UE::FileSandboxCore::FSandboxInstance::OnSandboxedFilesChanged()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnSandboxedFilesChangedDelegate
```

<a id="sym-157887"></a>

## UE::FileSandboxCore::FSandboxInstance::OnFileDeletionStateChanged

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 88 · prototype

```
void UE::FileSandboxCore::FSandboxInstance::OnFileDeletionStateChanged(const FSandboxedPlatformFilePath & InFile,ESandboxFileChange InOldState,ESandboxFileChange InNewState)
```

[Разбор связанной реализации](symbols-0158.md#sym-157868)

Комментарий исходника

```
Marks the file as deleted in the manifest.
```

<a id="sym-157888"></a>

## UE::FileSandboxCore::FSandboxInstance::SaveManifest

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 91 · prototype

```
bool UE::FileSandboxCore::FSandboxInstance::SaveManifest()
```

[Разбор связанной реализации](symbols-0158.md#sym-157869)

Комментарий исходника

```
Saves the manifest file.
```

<a id="sym-157889"></a>

## UE::FileSandboxCore::FSandboxInstance::OnEndOfFrame

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxInstance.h, строка 94 · prototype

```
void UE::FileSandboxCore::FSandboxInstance::OnEndOfFrame()
```

[Разбор связанной реализации](symbols-0158.md#sym-157870)

Комментарий исходника

```
Processes pending work.
```

<a id="sym-157890"></a>

## UE::FileSandboxCore::FSandboxManager::FSandboxManager

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 31 · function

```
UE::FileSandboxCore::FSandboxManager::FSandboxManager()
```

Передаёт управление FCoreDelegates::OnEnginePreExit.AddRaw с аргументами this, &FSandboxManager::OnEngineExit. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FSandboxManager::OnEngineExit)
```

<a id="sym-157891"></a>

## UE::FileSandboxCore::FSandboxManager::~FSandboxManager

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 36 · function

```
UE::FileSandboxCore::FSandboxManager::~FSandboxManager()
```

Передаёт управление FCoreDelegates::OnEnginePreExit.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-157892"></a>

## UE::FileSandboxCore::FSandboxManager::CreateNewSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 41 · function

```
FNewSandboxResult UE::FileSandboxCore::FSandboxManager::CreateNewSandbox(const FNewSandboxArgs & InArgs)
```

AST · строки 41–67

```
43 Объявляет — const FString AbsoluteRoot = FPaths::ConvertRelativePathToFull(InArgs.SandboxBasePath);
45 Объявляет — const FString& Name = InArgs.MetaData.Name;
46 Если (DetermineDirectorySuitability(Name, InArgs.SandboxBasePath) != EDirectorySuitability::Suitable)
48   Возвращает { MakeError(FNewSandboxError{ ENewSandboxErrorReason::UnsuitablePath }) }
51 Если (!LeaveSandbox())
53   Возвращает { MakeError(FNewSandboxError{ ENewSandboxErrorReason::CannotLeaveSandbox }) }
56 Объявляет — const FString NewDirectory = FPaths::Combine(InArgs.SandboxBasePath, Name);
57 Объявляет — TUniquePtr<FSandboxInstance> NewSandbox = FSandboxInstance::CreateNewSandbox(NewDirectory, InArgs.InitArgs, InArgs.MetaData);
58 Объявляет — ISandboxInstance* SandboxRaw = NewSandbox.Get();
59 Если (!SandboxRaw)
61   Возвращает { MakeError(FNewSandboxError{ ENewSandboxErrorReason::IOError }) }
64 Вызывает ActiveSandboxData.Emplace(MoveTemp(NewSandbox), InArgs.InitArgs.Lock)
65 Вызывает OnPostSandboxStartupDelegate.Broadcast(*SandboxRaw)
66 Возвращает { MakeValue(SandboxRaw) }
```

<a id="sym-157893"></a>

## UE::FileSandboxCore::FSandboxManager::LoadSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 69 · function

```
FLoadSandboxResult UE::FileSandboxCore::FSandboxManager::LoadSandbox(const FLoadSandboxByDirectoryArgs & InLoadArgs)
```

AST · строки 69–119

```
71 Объявляет — const FString AbsoluteRoot = FPaths::ConvertRelativePathToFull(InLoadArgs.SandboxRootPath);
72 Если (!IsRootSandboxDirectory(AbsoluteRoot))
74   Вызывает UE_LOGF(LogFileSandbox, Error, "Directory %ls does not contain any sandbox", *AbsoluteRoot)
75   Возвращает { MakeError(FLoadSandboxError{ ELoadSandboxLoadErrorReason::InvalidDirectory }) }
82 Объявляет — const FString LastDirectoryName = FPaths::GetPathLeaf(AbsoluteRoot);
83 Вызывает UE_CLOGF(LastDirectoryName.IsEmpty(), LogFileSandbox, Warning, "Sandbox placed %ls will not have any name.", *AbsoluteRoot)
84 Объявляет — const TOptional<FString> SandboxName = LastDirectoryName.IsEmpty() ? LastDirectoryName : TOptional<FString>{};
88 Объявляет — const FFileSandboxCore_VersionInfo SandboxVersionInfo = LoadVersionInfo(AbsoluteRoot);
89 Если (SandboxVersionInfo.IsInitialized())
91   Объявляет — FFileSandboxCore_EngineVersionInfo CurrentVersion;
92   Вызывает CurrentVersion.Initialize(FEngineVersion::Current())
94   Если (!SandboxVersionInfo.EngineVersion.IsCompatibleWith(CurrentVersion))
96     Вызывает UE_LOGF(LogFileSandbox, Error, "Cannot load sandbox at %ls: Sandbox was created with version %ls but current version is %ls", *AbsoluteRoot, *SandboxVersionInfo.EngineVersion.ToString(), *CurrentVersion.ToString())
100     Возвращает { MakeError(FLoadSandboxError{ ELoadSandboxLoadErrorReason::IncompatibleVersion }) }
104 Если (!LeaveSandbox())
106   Возвращает { MakeError(FLoadSandboxError{ ELoadSandboxLoadErrorReason::CannotLeaveSandbox }) }
109 Объявляет — TUniquePtr<FSandboxInstance> NewSandbox = FSandboxInstance::LoadSandbox(AbsoluteRoot, InLoadArgs.InitArgs);
110 Объявляет — ISandboxInstance* SandboxRaw = NewSandbox.Get();
111 Если (!SandboxRaw)
113   Возвращает { MakeError(FLoadSandboxError{ ELoadSandboxLoadErrorReason::IOError }) }
116 Вызывает ActiveSandboxData.Emplace(MoveTemp(NewSandbox), InLoadArgs.InitArgs.Lock)
117 Вызывает OnPostSandboxStartupDelegate.Broadcast(*SandboxRaw)
118 Возвращает { MakeValue(SandboxRaw) }
```

<a id="sym-157894"></a>

## UE::FileSandboxCore::FSandboxManager::DeleteSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 121 · function

```
FDeleteSandboxResult UE::FileSandboxCore::FSandboxManager::DeleteSandbox(const FDeleteSandboxByDirectoryArgs & InArgs)
```

AST · строки 121–139

```
123 Если (!IsRootSandboxDirectory(InArgs.Directory))
125   Возвращает EDeleteSandboxErrorCode::InvalidDirectory
128 Объявляет — ISandboxInstance* ActiveSandbox = GetActiveSandboxInstance();
129 Объявляет — const bool bNeedsLeave = ActiveSandbox && FPaths::IsSamePath(ActiveSandbox->GetRootDirectory(), InArgs.Directory);
130 Если (bNeedsLeave && !LeaveSandbox())
132   Возвращает EDeleteSandboxErrorCode::CannotLeaveSandbox
135 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
136 Возвращает PlatformFile.DeleteDirectoryRecursively(*InArgs.Directory) ? EDeleteSandboxErrorCode::Success : EDeleteSandboxErrorCode::IOError
```

<a id="sym-157895"></a>

## UE::FileSandboxCore::FSandboxManager::LeaveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 141 · function

```
FLeaveSandboxResult UE::FileSandboxCore::FSandboxManager::LeaveSandbox(const FLeaveSandboxArgs & InLeaveArgs)
```

AST · строки 141–158

```
143 Если (!ActiveSandboxData)
145   Возвращает ELeaveSandboxErrorCode::Success
148 Если (const ELeaveSandboxErrorCode ErrorCode = CanLeaveSandboxWithReason() ; ErrorCode != ELeaveSandboxErrorCode::Success)
151   Возвращает ErrorCode
154 Вызывает OnPreSandboxShutdownDelegate.Broadcast(*ActiveSandboxData->Sandbox.Get())
155 Вызывает ActiveSandboxData.Reset()
156 Вызывает OnPostSandboxShutdownDelegate.Broadcast()
157 Возвращает ELeaveSandboxErrorCode::Success
```

<a id="sym-157896"></a>

## UE::FileSandboxCore::FSandboxManager::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 160 · function

```
void UE::FileSandboxCore::FSandboxManager::EnumerateFileChanges(const FString & InSandboxRootPath,TFunctionRef<FProcessFileChangeSignature> InProcess,EFileEnumerationFlags InFlags) const
```

AST · строки 160–178

```
162 Объявляет — FSandboxInstance* Instance = GetSandboxInstanceInternal();
163 Если (Instance && FPaths::IsSamePath(Instance->GetRootDirectory(), InSandboxRootPath))
165   Вызывает FileSandboxCore::EnumerateFileChanges( Instance->GetLowerLevelPlatformFile(), Instance->GetRootDirectory(), Instance->GetManifestContent(), InProcess, InFlags )
168   Завершает вызов без значения
171 Если (const TOptional<FFileSandboxCore_ManifestData> Manifest = LoadManifest(InSandboxRootPath))
173   Объявляет — IPlatformFile& PlatformFile = Instance ? *FPlatformFileManager::Get().GetPlatformFile().GetLowerLevel() : FPlatformFileManager::Get().GetPlatformFile();
176   Вызывает FileSandboxCore::EnumerateFileChanges(PlatformFile, InSandboxRootPath, *Manifest, InProcess, InFlags)
```

<a id="sym-157897"></a>

## UE::FileSandboxCore::FSandboxManager::GetSandboxedFileTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 180 · function

```
TOptional<FDateTime> UE::FileSandboxCore::FSandboxManager::GetSandboxedFileTimestamp(const FString & InSandboxRootPath,const FString & InFilePath) const
```

AST · строки 180–190

```
182 Объявляет — FSandboxInstance* Instance = GetSandboxInstanceInternal();
183 Если (Instance && FPaths::IsSamePath(Instance->GetRootDirectory(), InSandboxRootPath))
185   Возвращает GetSandboxTimestamp(InFilePath, InSandboxRootPath, Instance->GetManifestContent())
188 Объявляет — const TOptional<FFileSandboxCore_ManifestData> Manifest = LoadManifest(InSandboxRootPath);
189 Возвращает Manifest ? GetSandboxTimestamp(InFilePath, InSandboxRootPath, *Manifest) : TOptional<FDateTime>()
```

<a id="sym-157898"></a>

## UE::FileSandboxCore::FSandboxManager::OnEngineExit

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.cpp, строка 192 · function

```
void UE::FileSandboxCore::FSandboxManager::OnEngineExit()
```

Передаёт управление LeaveSandbox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает LeaveSandbox()
```

<a id="sym-157899"></a>

## UE::FileSandboxCore::FSandboxManager::FSandboxManager

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 16 · prototype

```
UE::FileSandboxCore::FSandboxManager::FSandboxManager()
```

[Разбор связанной реализации](symbols-0158.md#sym-157890)

<a id="sym-157900"></a>

## UE::FileSandboxCore::FSandboxManager::CreateNewSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 20 · prototype

```
FNewSandboxResult UE::FileSandboxCore::FSandboxManager::CreateNewSandbox(const FNewSandboxArgs & InArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157892)

Комментарий исходника

```
~ Begin ISandboxManager Interface
```

<a id="sym-157901"></a>

## UE::FileSandboxCore::FSandboxManager::LoadSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 21 · prototype

```
FLoadSandboxResult UE::FileSandboxCore::FSandboxManager::LoadSandbox(const FLoadSandboxByDirectoryArgs & InLoadArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157893)

<a id="sym-157902"></a>

## UE::FileSandboxCore::FSandboxManager::DeleteSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 22 · prototype

```
FDeleteSandboxResult UE::FileSandboxCore::FSandboxManager::DeleteSandbox(const FDeleteSandboxByDirectoryArgs & InArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157894)

<a id="sym-157903"></a>

## UE::FileSandboxCore::FSandboxManager::LeaveSandbox

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 23 · prototype

```
FLeaveSandboxResult UE::FileSandboxCore::FSandboxManager::LeaveSandbox(const FLeaveSandboxArgs & InLeaveArgs=FLeaveSandboxArgs ())
```

[Разбор связанной реализации](symbols-0158.md#sym-157895)

<a id="sym-157904"></a>

## UE::FileSandboxCore::FSandboxManager::GetActiveLock

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 24 · function

```
ISandboxLock * UE::FileSandboxCore::FSandboxManager::GetActiveLock() const
```

AST · строки 24–24

```
24 Возвращает ActiveSandboxData ? ActiveSandboxData->Lock.Get() : nullptr
```

<a id="sym-157905"></a>

## UE::FileSandboxCore::FSandboxManager::GetActiveSandboxInstance

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 25 · function

```
ISandboxInstance * UE::FileSandboxCore::FSandboxManager::GetActiveSandboxInstance() const
```

AST · строки 25–25

```
25 Возвращает ActiveSandboxData ? ActiveSandboxData->Sandbox.Get() : nullptr
```

<a id="sym-157906"></a>

## UE::FileSandboxCore::FSandboxManager::EnumerateFileChanges

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 26 · prototype

```
void UE::FileSandboxCore::FSandboxManager::EnumerateFileChanges(const FString & InSandboxRootPath,TFunctionRef<FProcessFileChangeSignature> InProcess,EFileEnumerationFlags InFlags) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157896)

<a id="sym-157907"></a>

## UE::FileSandboxCore::FSandboxManager::GetSandboxedFileTimestamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 27 · prototype

```
TOptional<FDateTime> UE::FileSandboxCore::FSandboxManager::GetSandboxedFileTimestamp(const FString & InSandboxRootPath,const FString & InFilePath) const
```

[Разбор связанной реализации](symbols-0158.md#sym-157897)

<a id="sym-157908"></a>

## UE::FileSandboxCore::FSandboxManager::OnPostSandboxStartup

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 28 · function

```
FSandboxInstanceEvent & UE::FileSandboxCore::FSandboxManager::OnPostSandboxStartup()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnPostSandboxStartupDelegate
```

<a id="sym-157909"></a>

## UE::FileSandboxCore::FSandboxManager::OnPreSandboxShutdown

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 29 · function

```
FSandboxInstanceEvent & UE::FileSandboxCore::FSandboxManager::OnPreSandboxShutdown()
```

Границы Ctags · строки 29–29

```
29 Возвращает OnPreSandboxShutdownDelegate
```

<a id="sym-157910"></a>

## UE::FileSandboxCore::FSandboxManager::OnPostSandboxShutdown

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 30 · function

```
FSandboxShutdownEvent & UE::FileSandboxCore::FSandboxManager::OnPostSandboxShutdown()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnPostSandboxShutdownDelegate
```

<a id="sym-157911"></a>

## UE::FileSandboxCore::FSandboxManager::FActiveSandboxData::FActiveSandboxData

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 43 · function

```
UE::FileSandboxCore::FSandboxManager::FActiveSandboxData::FActiveSandboxData(TUniquePtr<FSandboxInstance> Sandbox,TSharedPtr<ISandboxLock> InLock)
```

AST · строки 43–46

```
44 Инициализирует — : Sandbox(MoveTemp(Sandbox)) , Lock(InLock)
46 Пустое тело функции.
```

<a id="sym-157912"></a>

## UE::FileSandboxCore::FSandboxManager::OnEngineExit

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 59 · prototype

```
void UE::FileSandboxCore::FSandboxManager::OnEngineExit()
```

[Разбор связанной реализации](symbols-0158.md#sym-157898)

Комментарий исходника

```
Stops the current sandbox.
```

<a id="sym-157913"></a>

## UE::FileSandboxCore::FSandboxManager::GetSandboxInstanceInternal

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxManager.h, строка 61 · function

```
FSandboxInstance * UE::FileSandboxCore::FSandboxManager::GetSandboxInstanceInternal() const
```

AST · строки 61–61

```
61 Возвращает ActiveSandboxData ? ActiveSandboxData->Sandbox.Get() : nullptr
```

<a id="sym-157914"></a>

## UE::FileSandboxCore::ENUM_CLASS_FLAGS

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/Sandbox/SandboxRefreshFlags.h, строка 20 · prototype

```
UE::FileSandboxCore::ENUM_CLASS_FLAGS(ESandboxRefreshFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-157915"></a>

## UE::FileSandboxCore::Private::IsProhibitedOp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 15 · function

```
bool UE::FileSandboxCore::Private::IsProhibitedOp(const FSourceControlOperationRef & InOperation)
```

AST · строки 15–23

```
17 Объявляет — const FName OpName = InOperation->GetName();
20 Возвращает OpName == TEXT("Revert") // This would show a popup a status update widget, don't show it in sandbox. || OpName == TEXT("UpdateStatus")
```

<a id="sym-157916"></a>

## UE::FileSandboxCore::Private::HandleSandboxedOp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 25 · function

```
TOptional<ECommandResult::Type> UE::FileSandboxCore::Private::HandleSandboxedOp(const FSourceControlOperationRef & InOperation,const TArray<FString> & InFiles)
```

AST · строки 25–67

```
27 Объявляет — const FName OpName = InOperation->GetName();
30 Если (OpName == TEXT("CheckOut"))
32   Возвращает ECommandResult::Succeeded
36 Если (OpName == TEXT("MarkForAdd"))
38   Возвращает ECommandResult::Succeeded
43 Если (OpName == TEXT("Delete"))
45   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
46   Объявляет — bool bAllSuccessful = true;
47   Перебор — for (const FString& InFile : InFiles)
49     Обновляет bAllSuccessful операцией &= с PlatformFile.DeleteFile(*InFile)
51   Возвращает bAllSuccessful ? ECommandResult::Succeeded : ECommandResult::Failed
54 Если (OpName == TEXT("Copy"))
56   Если (ensure(InFiles.Num() == 1))
58     Объявляет — TSharedRef<FCopy> CopyOp = StaticCastSharedRef<FCopy>(InOperation);
59     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
60     Объявляет — const bool bSuccess = PlatformFile.MoveFile(*CopyOp->GetDestination(), *InFiles[0]);
61     Возвращает bSuccess ? ECommandResult::Succeeded : ECommandResult::Failed
63   Возвращает ECommandResult::Failed
66 Возвращает {}
```

<a id="sym-157917"></a>

## UE::FileSandboxCore::Private::InterceptSourceControlOp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 69 · function

```
TOptional<ECommandResult::Type> UE::FileSandboxCore::Private::InterceptSourceControlOp(const FSourceControlOperationRef & InOperation,const TArray<FString> & InFiles)
```

AST · строки 69–91

```
74 Если (!IFileManager::Get().IsSandboxEnabled())
76   Возвращает {}
80 Если (const TOptional<ECommandResult::Type> Result = HandleSandboxedOp(InOperation, InFiles))
82   Возвращает *Result
85 Если (IsProhibitedOp(InOperation))
87   Возвращает ECommandResult::Succeeded
90 Возвращает {}
```

<a id="sym-157918"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::FSandboxSourceControlProviderProxy

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 94 · function

```
UE::FileSandboxCore::FSandboxSourceControlProviderProxy::FSandboxSourceControlProviderProxy(FSandboxInstance & InInstance,const FSourceControlProxyConfig & InStateProxyConfig)
```

AST · строки 94–102

```
97 Инициализирует — : Super(&ISourceControlModule::Get().GetProvider()) , Instance(InInstance) , StateProxyConfig(InStateProxyConfig)
101 Вызывает IModularFeatures::Get().RegisterModularFeature("SourceControl", this)
```

<a id="sym-157919"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::~FSandboxSourceControlProviderProxy

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 104 · function

```
UE::FileSandboxCore::FSandboxSourceControlProviderProxy::~FSandboxSourceControlProviderProxy()
```

AST · строки 104–107

```
106 Вызывает IModularFeatures::Get().UnregisterModularFeature("SourceControl", this)
```

<a id="sym-157920"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 109 · function

```
const FName & UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetName() const
```

Границы Ctags · строки 109–113

```
111 Объявляет — static FName Name(TEXT("File Sandbox"));
112 Возвращает Name
```

<a id="sym-157921"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::Execute

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 115 · function

```
ECommandResult::Type UE::FileSandboxCore::FSandboxSourceControlProviderProxy::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 115–128

```
121 Если (const TOptional<ECommandResult::Type> Result = Private::InterceptSourceControlOp(InOperation, InFiles))
123   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, *Result)
124   Возвращает *Result
127 Возвращает Super::Execute(InOperation, InChangelist, InFiles, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-157922"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetState

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.cpp, строка 130 · function

```
ECommandResult::Type UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 130–161

```
134 Объявляет — ECommandResult::Type Result = ECommandResult::Failed;
136 Если (UnderlyingProvider)
138   Записывает в Result значение UnderlyingProvider->GetState(InFiles, OutState, InStateCacheUsage)
141 Если (Result == ECommandResult::Failed)
144   Записывает в Result значение ECommandResult::Succeeded
146   Вызывает OutState.Reset()
147   Перебор — for (const FString& File : InFiles)
149     Вызывает OutState.Add(MakeShared<FSandboxSourceControlStateProxy, ESPMode::ThreadSafe>(File, StateProxyConfig))
152 Иначе
154   Перебор — for (FSourceControlStateRef& State : OutState)
156     Записывает в State значение MakeShared<FSandboxSourceControlStateProxy, ESPMode::ThreadSafe>(State, StateProxyConfig)
160 Возвращает Result
```

<a id="sym-157923"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::FSandboxSourceControlProviderProxy

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.h, строка 31 · prototype

```
UE::FileSandboxCore::FSandboxSourceControlProviderProxy::FSandboxSourceControlProviderProxy(FSandboxInstance & InInstance UE_LIFETIMEBOUND,const FSourceControlProxyConfig & InStateProxyConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-157924"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::~FSandboxSourceControlProviderProxy

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.h, строка 32 · prototype

```
UE::FileSandboxCore::FSandboxSourceControlProviderProxy::~FSandboxSourceControlProviderProxy()
```

[Разбор связанной реализации](symbols-0158.md#sym-157919)

<a id="sym-157925"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::SetUnderlyingSourceControlProvider

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.h, строка 34 · function

```
void UE::FileSandboxCore::FSandboxSourceControlProviderProxy::SetUnderlyingSourceControlProvider(ISourceControlProvider * InProvider)
```

Выполняет присваивание UnderlyingProvider из InProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в UnderlyingProvider значение InProvider
```

<a id="sym-157926"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.h, строка 37 · prototype

```
const FName & UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetName() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157920)

Комментарий исходника

```
~ Begin ISourceControlProvider Interface
```

<a id="sym-157927"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::Execute

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.h, строка 38 · prototype

```
ECommandResult::Type UE::FileSandboxCore::FSandboxSourceControlProviderProxy::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0158.md#sym-157921)

<a id="sym-157928"></a>

## UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetState

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlProviderProxy.h, строка 43 · prototype

```
ECommandResult::Type UE::FileSandboxCore::FSandboxSourceControlProviderProxy::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0158.md#sym-157922)

<a id="sym-157929"></a>

## UE::FileSandboxCore::FSandboxSourceControlStateProxy::IsLocal

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlStateProxy.cpp, строка 21 · function

```
bool UE::FileSandboxCore::FSandboxSourceControlStateProxy::IsLocal() const
```

AST · строки 21–30

```
23 Выбор ветви — switch (CVarOverrideIsLocal.GetValueOnAnyThread())
25   Ветка EIsLocalOverrideMode::ForceLocal
25     Возвращает true
26   Ветка EIsLocalOverrideMode::ForceNonLocal
26     Возвращает false
27   Ветка EIsLocalOverrideMode::NoOverride
27     Операция — [[fallthrough]];
28   Ветка default
28     Возвращает Config.IsLocalOverride ? *Config.IsLocalOverride : Super::IsLocal()
```

<a id="sym-157930"></a>

## UE::FileSandboxCore::FSandboxSourceControlStateProxy::FSandboxSourceControlStateProxy

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlStateProxy.h, строка 19 · function

```
UE::FileSandboxCore::FSandboxSourceControlStateProxy::FSandboxSourceControlStateProxy(FSourceControlStatePtr InProxyState,const FSourceControlProxyConfig & InConfig)
```

AST · строки 19–22

```
20 Инициализирует — : FSourceControlStateProxyBase(MoveTemp(InProxyState)) , Config(InConfig)
22 Пустое тело функции.
```

<a id="sym-157931"></a>

## UE::FileSandboxCore::FSandboxSourceControlStateProxy::FSandboxSourceControlStateProxy

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlStateProxy.h, строка 23 · function

```
UE::FileSandboxCore::FSandboxSourceControlStateProxy::FSandboxSourceControlStateProxy(FString InFilename,const FSourceControlProxyConfig & InConfig)
```

AST · строки 23–26

```
24 Инициализирует — : FSourceControlStateProxyBase(MoveTemp(InFilename)) , Config(InConfig)
26 Пустое тело функции.
```

<a id="sym-157932"></a>

## UE::FileSandboxCore::FSandboxSourceControlStateProxy::IsLocal

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SandboxSourceControlStateProxy.h, строка 29 · prototype

```
bool UE::FileSandboxCore::FSandboxSourceControlStateProxy::IsLocal() const
```

[Разбор связанной реализации](symbols-0158.md#sym-157929)

Комментарий исходника

```
~ Begin ISourceControlState Interface
```

<a id="sym-157933"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::FBaseSourceControlProviderProxy

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 24 · function

```
UE::FileSandboxCore::FBaseSourceControlProviderProxy::FBaseSourceControlProviderProxy(ISourceControlProvider * InActualProvider)
```

AST · строки 24–26

```
25 Инициализирует — : UnderlyingProvider(InActualProvider)
26 Пустое тело функции.
```

<a id="sym-157934"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::Init

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 29 · function

```
void UE::FileSandboxCore::FBaseSourceControlProviderProxy::Init(bool bForceConnection=true)
```

Текст тела в диапазоне Ctags · строки 29–32

```
31 Строка реализации — WRAP(Init, bForceConnection)
```

<a id="sym-157935"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::Close

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 33 · function

```
void UE::FileSandboxCore::FBaseSourceControlProviderProxy::Close()
```

Передаёт управление WRAP с аргументами Close. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает WRAP(Close)
```

<a id="sym-157936"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStatusText

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 37 · function

```
FText UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStatusText() const
```

Текст тела в диапазоне Ctags · строки 37–40

```
39 Строка реализации — WRAP_RET(FText::GetEmpty(), GetStatusText)
```

<a id="sym-157937"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStatus

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 41 · function

```
TMap<EStatus,FString> UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStatus() const
```

Текст тела в диапазоне Ctags · строки 41–44

```
43 Строка реализации — WRAP_RET({}, GetStatus)
```

<a id="sym-157938"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::IsEnabled

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 45 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::IsEnabled() const
```

Текст тела в диапазоне Ctags · строки 45–48

```
47 Строка реализации — WRAP_RET(true, IsEnabled)
```

<a id="sym-157939"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::IsAvailable

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 49 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::IsAvailable() const
```

Текст тела в диапазоне Ctags · строки 49–52

```
51 Строка реализации — WRAP_RET(true, IsAvailable)
```

<a id="sym-157940"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::QueryStateBranchConfig

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 53 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

Текст тела в диапазоне Ctags · строки 53–56

```
55 Строка реализации — WRAP_RET(false, QueryStateBranchConfig, ConfigSrc, ConfigDest)
```

<a id="sym-157941"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::RegisterStateBranches

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 57 · function

```
void UE::FileSandboxCore::FBaseSourceControlProviderProxy::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRoot)
```

Текст тела в диапазоне Ctags · строки 57–60

```
59 Строка реализации — WRAP(RegisterStateBranches, BranchNames, ContentRoot)
```

<a id="sym-157942"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStateBranchIndex

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 61 · function

```
int32 UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStateBranchIndex(const FString & BranchName) const
```

Передаёт управление WRAP_RET с аргументами INDEX_NONE, GetStateBranchIndex, BranchName. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает WRAP_RET(INDEX_NONE, GetStateBranchIndex, BranchName)
```

<a id="sym-157943"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStateBranchAtIndex

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 65 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

Передаёт управление WRAP_RET с аргументами false, GetStateBranchAtIndex, BranchIndex, OutBranchName. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает WRAP_RET(false, GetStateBranchAtIndex, BranchIndex, OutBranchName)
```

<a id="sym-157944"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetState

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 69 · function

```
ECommandResult::Type UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Текст тела в диапазоне Ctags · строки 69–72

```
71 Строка реализации — WRAP_RET(ECommandResult::Failed, GetState, InFiles, OutState, InStateCacheUsage)
```

<a id="sym-157945"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetState

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 73 · function

```
ECommandResult::Type UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Текст тела в диапазоне Ctags · строки 73–76

```
75 Строка реализации — WRAP_RET(ECommandResult::Failed, GetState, InChangelists, OutState, InStateCacheUsage)
```

<a id="sym-157946"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetCachedStateByPredicate

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 77 · function

```
TArray<FSourceControlStateRef> UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

Текст тела в диапазоне Ctags · строки 77–80

```
79 Строка реализации — WRAP_RET({}, GetCachedStateByPredicate, Predicate)
```

<a id="sym-157947"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::RegisterSourceControlStateChanged_Handle

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 81 · function

```
FDelegateHandle UE::FileSandboxCore::FBaseSourceControlProviderProxy::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

Текст тела в диапазоне Ctags · строки 81–84

```
83 Строка реализации — WRAP_RET({}, RegisterSourceControlStateChanged_Handle, SourceControlStateChanged)
```

<a id="sym-157948"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 85 · function

```
void UE::FileSandboxCore::FBaseSourceControlProviderProxy::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

Текст тела в диапазоне Ctags · строки 85–88

```
87 Строка реализации — WRAP(UnregisterSourceControlStateChanged_Handle, Handle)
```

<a id="sym-157949"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::Execute

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 89 · function

```
ECommandResult::Type UE::FileSandboxCore::FBaseSourceControlProviderProxy::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

Текст тела в диапазоне Ctags · строки 89–92

```
91 Строка реализации — WRAP_RET(ECommandResult::Failed, Execute, InOperation, InChangelist, InFiles, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-157950"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::CanExecuteOperation

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 93 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

Текст тела в диапазоне Ctags · строки 93–96

```
95 Строка реализации — WRAP_RET(false, CanExecuteOperation, InOperation)
```

<a id="sym-157951"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::CanCancelOperation

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 97 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

Текст тела в диапазоне Ctags · строки 97–100

```
99 Строка реализации — WRAP_RET(false, CanCancelOperation, InOperation)
```

<a id="sym-157952"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::CancelOperation

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 101 · function

```
void UE::FileSandboxCore::FBaseSourceControlProviderProxy::CancelOperation(const FSourceControlOperationRef & InOperation)
```

Текст тела в диапазоне Ctags · строки 101–104

```
103 Строка реализации — WRAP(CancelOperation, InOperation)
```

<a id="sym-157953"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetLabels

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 105 · function

```
TArray<TSharedRef<class ISourceControlLabel>> UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetLabels(const FString & InMatchingSpec) const
```

Текст тела в диапазоне Ctags · строки 105–108

```
107 Строка реализации — WRAP_RET({}, GetLabels, InMatchingSpec)
```

<a id="sym-157954"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetChangelists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 109 · function

```
TArray<FSourceControlChangelistRef> UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

Текст тела в диапазоне Ctags · строки 109–112

```
111 Строка реализации — WRAP_RET({}, GetChangelists, InStateCacheUsage)
```

<a id="sym-157955"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesLocalReadOnlyState

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 113 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesLocalReadOnlyState() const
```

Текст тела в диапазоне Ctags · строки 113–116

```
115 Строка реализации — WRAP_RET(false, UsesLocalReadOnlyState)
```

<a id="sym-157956"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesChangelists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 117 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesChangelists() const
```

Текст тела в диапазоне Ctags · строки 117–120

```
119 Строка реализации — WRAP_RET(false, UsesChangelists)
```

<a id="sym-157957"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesUncontrolledChangelists

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 121 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesUncontrolledChangelists() const
```

Текст тела в диапазоне Ctags · строки 121–124

```
123 Строка реализации — WRAP_RET(false, UsesUncontrolledChangelists)
```

<a id="sym-157958"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesCheckout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 125 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesCheckout() const
```

Текст тела в диапазоне Ctags · строки 125–128

```
127 Строка реализации — WRAP_RET(false, UsesCheckout)
```

<a id="sym-157959"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesFileRevisions

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 129 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesFileRevisions() const
```

Текст тела в диапазоне Ctags · строки 129–132

```
131 Строка реализации — WRAP_RET(false, UsesFileRevisions)
```

<a id="sym-157960"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesSnapshots

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 133 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesSnapshots() const
```

Текст тела в диапазоне Ctags · строки 133–136

```
135 Строка реализации — WRAP_RET(false, UsesSnapshots)
```

<a id="sym-157961"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesSoftRevertOnDelete

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 137 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::UsesSoftRevertOnDelete() const
```

Текст тела в диапазоне Ctags · строки 137–140

```
139 Строка реализации — WRAP_RET(false, UsesSoftRevertOnDelete)
```

<a id="sym-157962"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::AllowsDiffAgainstDepot

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 141 · function

```
bool UE::FileSandboxCore::FBaseSourceControlProviderProxy::AllowsDiffAgainstDepot() const
```

Текст тела в диапазоне Ctags · строки 141–144

```
143 Строка реализации — WRAP_RET(false, AllowsDiffAgainstDepot)
```

<a id="sym-157963"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::HasChangesToSync

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 145 · function

```
TOptional<bool> UE::FileSandboxCore::FBaseSourceControlProviderProxy::HasChangesToSync() const
```

Текст тела в диапазоне Ctags · строки 145–148

```
147 Строка реализации — WRAP_RET({}, HasChangesToSync)
```

<a id="sym-157964"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::HasChangesToCheckIn

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 149 · function

```
TOptional<bool> UE::FileSandboxCore::FBaseSourceControlProviderProxy::HasChangesToCheckIn() const
```

Текст тела в диапазоне Ctags · строки 149–152

```
151 Строка реализации — WRAP_RET({}, HasChangesToCheckIn)
```

<a id="sym-157965"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::Tick

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 153 · function

```
void UE::FileSandboxCore::FBaseSourceControlProviderProxy::Tick()
```

Текст тела в диапазоне Ctags · строки 153–156

```
155 Строка реализации — WRAP(Tick)
```

<a id="sym-157966"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::MakeSettingsWidget

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 158 · function

```
TSharedRef<class SWidget> UE::FileSandboxCore::FBaseSourceControlProviderProxy::MakeSettingsWidget() const
```

Текст тела в диапазоне Ctags · строки 158–161

```
160 Строка реализации — WRAP_RET(SNullWidget::NullWidget, MakeSettingsWidget)
```

<a id="sym-157967"></a>

## UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetUnderlyingProvider

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProviderProxyBase.h, строка 169 · function

```
ISourceControlProvider * UE::FileSandboxCore::FBaseSourceControlProviderProxy::GetUnderlyingProvider() const
```

AST · строки 169–172

```
171 Возвращает UnderlyingProvider
```

<a id="sym-157968"></a>

## UE::FileSandboxCore::MakeConfigFromInitArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProxyConfig.h, строка 17 · prototype

```
FSourceControlProxyConfig UE::FileSandboxCore::MakeConfigFromInitArgs(const FSandboxInitArgs & InInitArgs)
```

[Разбор связанной реализации](symbols-0158.md#sym-157969)

Комментарий исходника

```
@return Source control proxy config constructed from the sandbox init args.
```

<a id="sym-157969"></a>

## UE::FileSandboxCore::MakeConfigFromInitArgs

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlProxyConfig.h, строка 22 · function

```
FSourceControlProxyConfig UE::FileSandboxCore::MakeConfigFromInitArgs(const FSandboxInitArgs & InInitArgs)
```

AST · строки 22–29

```
24 Объявляет — const bool bForceNonLocal = EnumHasAnyFlags(InInitArgs.Flags, ESandboxInitFlags::ForceRedirectorsOnRenameInSourceControl);
25 Возвращает FSourceControlProxyConfig { .IsLocalOverride = bForceNonLocal ? false : TOptional<bool>{} }
```

<a id="sym-157970"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::FSourceControlStateProxyBase

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 18 · function

```
UE::FileSandboxCore::FSourceControlStateProxyBase::FSourceControlStateProxyBase(FSourceControlStatePtr InProxyState)
```

AST · строки 18–18

```
18 Инициализирует — : ActualState(MoveTemp(InProxyState))
18 Пустое тело функции.
```

<a id="sym-157971"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::FSourceControlStateProxyBase

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 19 · function

```
UE::FileSandboxCore::FSourceControlStateProxyBase::FSourceControlStateProxyBase(FString InFilename)
```

AST · строки 19–23

```
20 Инициализирует — : ActualState(nullptr) , CachedFilename(MoveTemp(InFilename)) , CachedTimestamp(IFileManager::Get().GetTimeStamp(*CachedFilename))
23 Пустое тело функции.
```

<a id="sym-157972"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetHistorySize

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 26 · function

```
int32 UE::FileSandboxCore::FSourceControlStateProxyBase::GetHistorySize() const
```

AST · строки 26–26

```
26 Возвращает ActualState.IsValid() ? ActualState->GetHistorySize() : 0
```

<a id="sym-157973"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetHistoryItem

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 27 · function

```
TSharedPtr<ISourceControlRevision> UE::FileSandboxCore::FSourceControlStateProxyBase::GetHistoryItem(int32 HistoryIndex) const
```

AST · строки 27–30

```
29 Возвращает ActualState.IsValid() ? ActualState->GetHistoryItem(HistoryIndex) : TSharedPtr<ISourceControlRevision>()
```

<a id="sym-157974"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::FindHistoryRevision

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 31 · function

```
TSharedPtr<ISourceControlRevision> UE::FileSandboxCore::FSourceControlStateProxyBase::FindHistoryRevision(int32 RevisionNumber) const
```

AST · строки 31–34

```
33 Возвращает ActualState.IsValid() ? ActualState->FindHistoryRevision(RevisionNumber) : TSharedPtr<ISourceControlRevision>()
```

<a id="sym-157975"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::FindHistoryRevision

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 35 · function

```
TSharedPtr<ISourceControlRevision> UE::FileSandboxCore::FSourceControlStateProxyBase::FindHistoryRevision(const FString & InRevision) const
```

AST · строки 35–38

```
37 Возвращает ActualState.IsValid() ? ActualState->FindHistoryRevision(InRevision) : TSharedPtr<ISourceControlRevision>()
```

<a id="sym-157976"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetCurrentRevision

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 39 · function

```
TSharedPtr<ISourceControlRevision> UE::FileSandboxCore::FSourceControlStateProxyBase::GetCurrentRevision() const
```

AST · строки 39–42

```
41 Возвращает ActualState.IsValid() ? ActualState->GetCurrentRevision() : TSharedPtr<ISourceControlRevision>()
```

<a id="sym-157977"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetResolveInfo

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 43 · function

```
FResolveInfo UE::FileSandboxCore::FSourceControlStateProxyBase::GetResolveInfo() const
```

AST · строки 43–46

```
45 Возвращает ActualState.IsValid() ? ActualState->GetResolveInfo() : FResolveInfo()
```

<a id="sym-157978"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetIcon

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 47 · function

```
FSlateIcon UE::FileSandboxCore::FSourceControlStateProxyBase::GetIcon() const
```

AST · строки 47–50

```
49 Возвращает ActualState.IsValid() ? ActualState->GetIcon() : FSlateIcon()
```

<a id="sym-157979"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetDisplayName

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 51 · function

```
FText UE::FileSandboxCore::FSourceControlStateProxyBase::GetDisplayName() const
```

AST · строки 51–54

```
53 Возвращает ActualState.IsValid() ? ActualState->GetDisplayName() : FText::GetEmpty()
```

<a id="sym-157980"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetDisplayTooltip

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 55 · function

```
FText UE::FileSandboxCore::FSourceControlStateProxyBase::GetDisplayTooltip() const
```

AST · строки 55–58

```
57 Возвращает ActualState.IsValid() ? ActualState->GetDisplayTooltip() : FText::GetEmpty()
```

<a id="sym-157981"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetFilename

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 59 · function

```
const FString & UE::FileSandboxCore::FSourceControlStateProxyBase::GetFilename() const
```

Границы Ctags · строки 59–62

```
61 Возвращает ActualState.IsValid() ? ActualState->GetFilename() : CachedFilename
```

<a id="sym-157982"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetTimeStamp

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 63 · function

```
const FDateTime & UE::FileSandboxCore::FSourceControlStateProxyBase::GetTimeStamp() const
```

Границы Ctags · строки 63–66

```
65 Возвращает ActualState.IsValid() ? ActualState->GetTimeStamp() : CachedTimestamp
```

<a id="sym-157983"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::CanCheckIn

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 67 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::CanCheckIn() const
```

AST · строки 67–70

```
69 Возвращает ActualState.IsValid() && ActualState->CanCheckIn()
```

<a id="sym-157984"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::CanCheckout

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 71 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::CanCheckout() const
```

AST · строки 71–74

```
73 Возвращает ActualState.IsValid() && ActualState->CanCheckout()
```

<a id="sym-157985"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOut

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 75 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOut() const
```

AST · строки 75–78

```
77 Возвращает ActualState.IsValid() && ActualState->IsCheckedOut()
```

<a id="sym-157986"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOutOther

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 79 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOutOther(FString * Who=0) const
```

AST · строки 79–82

```
81 Возвращает ActualState.IsValid() && ActualState->IsCheckedOutOther(Who)
```

<a id="sym-157987"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOutInOtherBranch

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 83 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOutInOtherBranch(const FString & CurrentBranch=FString ()) const
```

AST · строки 83–86

```
85 Возвращает ActualState.IsValid() && ActualState->IsCheckedOutInOtherBranch(CurrentBranch)
```

<a id="sym-157988"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsModifiedInOtherBranch

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 87 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

AST · строки 87–90

```
89 Возвращает ActualState.IsValid() && ActualState->IsModifiedInOtherBranch(CurrentBranch)
```

<a id="sym-157989"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOutOrModifiedInOtherBranch

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 91 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsCheckedOutOrModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

AST · строки 91–94

```
93 Возвращает ActualState.IsValid() && ActualState->IsCheckedOutOrModifiedInOtherBranch(CurrentBranch)
```

<a id="sym-157990"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetCheckedOutBranches

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 95 · function

```
TArray<FString> UE::FileSandboxCore::FSourceControlStateProxyBase::GetCheckedOutBranches() const
```

AST · строки 95–98

```
97 Возвращает ActualState.IsValid() ? ActualState->GetCheckedOutBranches() : TArray<FString>()
```

<a id="sym-157991"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetOtherUserBranchCheckedOuts

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 99 · function

```
FString UE::FileSandboxCore::FSourceControlStateProxyBase::GetOtherUserBranchCheckedOuts() const
```

AST · строки 99–102

```
101 Возвращает ActualState.IsValid() ? ActualState->GetOtherUserBranchCheckedOuts() : FString()
```

<a id="sym-157992"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::GetOtherBranchHeadModification

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 103 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

AST · строки 103–106

```
105 Возвращает ActualState.IsValid() && ActualState->GetOtherBranchHeadModification(HeadBranchOut, ActionOut, HeadChangeListOut)
```

<a id="sym-157993"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsCurrent

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 107 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsCurrent() const
```

AST · строки 107–110

```
109 Возвращает ActualState.IsValid() && ActualState->IsCurrent()
```

<a id="sym-157994"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsSourceControlled

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 111 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsSourceControlled() const
```

AST · строки 111–114

```
113 Возвращает ActualState.IsValid() && ActualState->IsSourceControlled()
```

<a id="sym-157995"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsLocal

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 115 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsLocal() const
```

AST · строки 115–118

```
117 Возвращает ActualState.IsValid() && ActualState->IsLocal()
```

<a id="sym-157996"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsAdded

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 119 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsAdded() const
```

AST · строки 119–122

```
121 Возвращает ActualState.IsValid() && ActualState->IsAdded()
```

<a id="sym-157997"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsDeleted

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 123 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsDeleted() const
```

AST · строки 123–126

```
125 Возвращает ActualState.IsValid() && ActualState->IsDeleted()
```

<a id="sym-157998"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::IsIgnored

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 127 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::IsIgnored() const
```

AST · строки 127–130

```
129 Возвращает ActualState.IsValid() && ActualState->IsIgnored()
```

<a id="sym-157999"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::CanEdit

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 131 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::CanEdit() const
```

AST · строки 131–134

```
133 Возвращает ActualState.IsValid() && ActualState->CanEdit()
```

<a id="sym-158000"></a>

## UE::FileSandboxCore::FSourceControlStateProxyBase::CanDelete

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/Private/SourceControl/Proxy/SourceControlStateProxyBase.h, строка 135 · function

```
bool UE::FileSandboxCore::FSourceControlStateProxyBase::CanDelete() const
```

AST · строки 135–138

```
137 Возвращает ActualState.IsValid() && ActualState->CanDelete()
```

