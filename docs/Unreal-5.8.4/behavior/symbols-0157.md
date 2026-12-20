# Записи 156001–157000

[По модулям](README.md) · [Предыдущий том](symbols-0156.md) · [Следующий том](symbols-0158.md)

<a id="sym-156001"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnInitialMapChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1643 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnInitialMapChanged(TSharedPtr<FString> InitialMap,ESelectInfo::Type)
```

Границы Ctags · строки 1643–1655

```
1645 Если (InitialMap.IsValid())
1647   Вызывает BuildCookRun->GetDefaultLaunchRole()->SetInitialMap(*InitialMap)
1649 Иначе
1651   Вызывает BuildCookRun->GetDefaultLaunchRole()->SetInitialMap(FString())
1654 Вызывает Owner.OnPropertyChanged()
```

<a id="sym-156002"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetInitialMap

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1657 · function

```
TSharedPtr<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetInitialMap() const
```

Границы Ctags · строки 1657–1675

```
1659 Вызывает Owner.CacheStartupMapList()
1661 Объявляет — FString InitialMap = BuildCookRun->GetDefaultLaunchRole()->GetInitialMap();
1662 Объявляет — const TSharedPtr<FString>* FoundMapPtr = Owner.CachedStartupMaps.FindByPredicate( [InitialMap]( const TSharedPtr<FString>& Map ) { return Map.IsValid() && (InitialMap == *Map); });
1667 Если (FoundMapPtr)
1669   Возвращает *FoundMapPtr
1671 Иначе
1673   Возвращает MakeShared<FString>()
```

<a id="sym-156003"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetInitialMap::__anon4a7aa54b8902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1663 · function

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetInitialMap::__anon4a7aa54b8902( const TSharedPtr<FString>& Map )
```

Лямбда AST · строки 1663–1665

```
1662 Захват лямбды — [InitialMap]
1664 Возвращает Map.IsValid() && (InitialMap == *Map)
```

<a id="sym-156004"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetHasAdvancedPlatformTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1678 · function

```
void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetHasAdvancedPlatformTargets(bool bEnable)
```

Границы Ctags · строки 1678–1720

```
1680 Если (bHasAdvancedPlatformTargets && !bEnable)
1682   Если (BuildCookRun->GetCookedPlatforms().Num() > 1 || BuildCookRun->GetBuildTargets().Num() > 1)
1684     Объявляет — FText MessageText = LOCTEXT("ClearAdvancedPlatformTargets", "You have multiple platform/targets selected - are you sure you want to go back to single platform/target??");
1685     Если (!ProjectLauncher::GetUserConfirmation(MessageText, ProjectLauncher::ProjectLauncherText, false))
1687       Завершает вызов без значения
1691   Записывает в bHasAdvancedPlatformTargets значение bEnable
1693   Если (BuildCookRun->GetBuildTargets().Num() > 1)
1695     Объявляет — FString BuildTarget = BuildCookRun->GetBuildTargets()[0];
1696     Вызывает BuildCookRun->ClearBuildTargets()
1697     Вызывает BuildCookRun->AddBuildTarget(BuildTarget)
1700   Вызывает Model->UpdateCookedPlatformsFromBuildTarget(Owner.Profile, BuildCookRun)
1702   Если (BuildCookRun->GetCookedPlatforms().Num() > 0)
1704     Объявляет — TArray<FString> Platforms{BuildCookRun->GetCookedPlatforms()[0]};
1705     Вызывает SetSelectedPlatforms(Platforms)
1708   Вызывает CacheBuildTargets()
1710 Иначе
1712   Записывает в bHasAdvancedPlatformTargets значение bEnable
1713   Вызывает Owner.OnPropertyChanged()
1716 Если (PlatformCombo)
1718   Вызывает PlatformCombo->RefreshPlatformsList()
```

<a id="sym-156005"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::HasAdvancedPlatformTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1722 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::HasAdvancedPlatformTargets() const
```

Границы Ctags · строки 1722–1725

```
1724 Возвращает bHasAdvancedPlatformTargets
```

<a id="sym-156006"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::Get

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/GenericProfileTreeBuilder.cpp, строка 1728 · function

```
FGenericProfileTreeBuilder::FBuildCookRun & ProjectLauncher::FGenericProfileTreeBuilder::Get(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

Границы Ctags · строки 1728–1731

```
1730 Возвращает BuildCookRunData.FindChecked(BuildCookRun).Get()
```

<a id="sym-156007"></a>

## ProjectLauncher::FEmptyProfileTreeBuilder::FEmptyProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 17 · function

```
ProjectLauncher::FEmptyProfileTreeBuilder::FEmptyProfileTreeBuilder(const ILauncherProfilePtr & InProfile,TSharedRef<FModel> InModel)
```

AST · строки 17–20

```
18 Инициализирует — : TreeData(MakeShared<FLaunchProfileTreeData>(InProfile, InModel, this))
19 Пустое тело функции.
```

<a id="sym-156008"></a>

## ProjectLauncher::FEmptyProfileTreeBuilder::~FEmptyProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 21 · prototype

```
ProjectLauncher::FEmptyProfileTreeBuilder::~FEmptyProfileTreeBuilder()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-156009"></a>

## ProjectLauncher::FEmptyProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 23 · function

```
void ProjectLauncher::FEmptyProfileTreeBuilder::Construct()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-156010"></a>

## ProjectLauncher::FEmptyProfileTreeBuilder::GetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 27 · function

```
FString ProjectLauncher::FEmptyProfileTreeBuilder::GetName() const
```

Возвращает результат TEXT с аргументами "Empty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("Empty")
```

<a id="sym-156011"></a>

## ProjectLauncher::FEmptyProfileTreeBuilder::GetProfileTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 32 · function

```
FLaunchProfileTreeDataRef ProjectLauncher::FEmptyProfileTreeBuilder::GetProfileTree()
```

AST · строки 32–35

```
34 Возвращает TreeData
```

<a id="sym-156012"></a>

## ProjectLauncher::FEmptyProfileTreeBuilder::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 37 · function

```
void ProjectLauncher::FEmptyProfileTreeBuilder::OnPropertyChanged()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-156013"></a>

## ProjectLauncher::FEmptyProfileTreeBuilder::AllowExtensionsUI

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 41 · function

```
bool ProjectLauncher::FEmptyProfileTreeBuilder::AllowExtensionsUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-156014"></a>

## ProjectLauncher::RegisterTreeBuilderFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 54 · function

```
void ProjectLauncher::RegisterTreeBuilderFactory(TSharedRef<ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

AST · строки 54–64

```
56 Объявляет — FScopeLock Lock(&GTreeBuilderFactoriesCS);
58 Вызывает GTreeBuilderFactories.Add(TreeBuilderFactory)
59 Вызывает GTreeBuilderFactories.Sort( []( TSharedPtr<ILaunchProfileTreeBuilderFactory> A, TSharedPtr<ILaunchProfileTreeBuilderFactory> B) { return A->GetPriority() > B->GetPriority(); })
```

<a id="sym-156015"></a>

## ProjectLauncher::RegisterTreeBuilderFactory::__anon89ad94120102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 60 · function

```
ProjectLauncher::RegisterTreeBuilderFactory::__anon89ad94120102( TSharedPtr<ILaunchProfileTreeBuilderFactory> A, TSharedPtr<ILaunchProfileTreeBuilderFactory> B)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — []
61 Возвращает A->GetPriority() > B->GetPriority()
```

<a id="sym-156016"></a>

## ProjectLauncher::UnregisterTreeBuilderFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 66 · function

```
void ProjectLauncher::UnregisterTreeBuilderFactory(TSharedRef<ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

AST · строки 66–71

```
68 Объявляет — FScopeLock Lock(&GTreeBuilderFactoriesCS);
70 Вызывает GTreeBuilderFactories.Remove(TreeBuilderFactory)
```

<a id="sym-156017"></a>

## ProjectLauncher::CreateTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/ILaunchProfileTreeBuilder.cpp, строка 74 · function

```
TSharedRef<ILaunchProfileTreeBuilder> ProjectLauncher::CreateTreeBuilder(const ILauncherProfilePtr & InProfile,TSharedRef<FModel> InModel)
```

AST · строки 74–109

```
76 Если (InProfile.IsValid())
78   Объявляет — EProfileType ProfileType = InModel->GetProfileType(InProfile.ToSharedRef());
80   Объявляет — FScopeLock Lock(&GTreeBuilderFactoriesCS);
83   Перебор — for (const TSharedPtr<ILaunchProfileTreeBuilderFactory>& Factory : GTreeBuilderFactories)
85     Если (!Factory->IsProfileTypeSupported(ProfileType))
87       Переходит к следующей итерации — continue;
90     Объявляет — TSharedPtr<ILaunchProfileTreeBuilder> TreeBuilder = Factory->TryCreateTreeBuilder(InProfile.ToSharedRef(), InModel);
91     Если (TreeBuilder.IsValid())
93       Вызывает TreeBuilder->Construct()
95       Если (TreeBuilder->AllowExtensionsUI())
97         Вызывает TreeBuilder->GetProfileTree()->CreateExtensionsUI()
100       Возвращает TreeBuilder.ToSharedRef()
106 Объявляет — TSharedRef<ILaunchProfileTreeBuilder> EmptyTreeBuilder = MakeShared<FEmptyProfileTreeBuilder>(InProfile, InModel);
107 Вызывает EmptyTreeBuilder->Construct()
108 Возвращает EmptyTreeBuilder
```

<a id="sym-156018"></a>

## ProjectLauncher::FValidation::FValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 31 · function

```
ProjectLauncher::FValidation::FValidation(std::initializer_list<ELauncherProfileValidationErrors::Type> InAssociatedErrors)
```

AST · строки 31–35

```
32 Инициализирует — : AssociatedErrors(InAssociatedErrors)
34 Записывает в bIsSet значение true
```

<a id="sym-156019"></a>

## ProjectLauncher::FValidation::FValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 37 · function

```
ProjectLauncher::FValidation::FValidation(std::initializer_list<ELauncherProfileValidationErrors::Type> InAssociatedErrors,std::initializer_list<FString> InAssociatedCustomErrors)
```

AST · строки 37–42

```
38 Инициализирует — : AssociatedErrors(InAssociatedErrors) , AssociatedCustomErrors(InAssociatedCustomErrors)
41 Записывает в bIsSet значение true
```

<a id="sym-156020"></a>

## ProjectLauncher::FValidation::FValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 44 · function

```
ProjectLauncher::FValidation::FValidation(std::initializer_list<FString> InAssociatedCustomErrors)
```

AST · строки 44–48

```
45 Инициализирует — : AssociatedCustomErrors(InAssociatedCustomErrors)
47 Записывает в bIsSet значение true
```

<a id="sym-156021"></a>

## ProjectLauncher::FValidation::IsSet

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 51 · function

```
bool ProjectLauncher::FValidation::IsSet() const
```

AST · строки 51–54

```
53 Возвращает bIsSet
```

<a id="sym-156022"></a>

## ProjectLauncher::FValidation::HasError

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 56 · function

```
bool ProjectLauncher::FValidation::HasError(ILauncherProfileRef Profile,ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 56–86

```
58 Если (Profile->HasValidationError(UATCommand))
60   Перебор — for (ELauncherProfileValidationErrors::Type Error : AssociatedErrors)
62     Если (Profile->HasValidationError(Error, UATCommand))
64       Возвращает true
69 Перебор — for (const FString& CustomError : AssociatedCustomErrors)
71   Если (Profile->HasCustomError(CustomError, UATCommand))
73     Возвращает true
77 Перебор — for (const FString& CustomError : AssociatedCustomErrors)
79   Если (Profile->HasCustomWarning(CustomError, UATCommand))
81     Возвращает true
85 Возвращает false
```

<a id="sym-156023"></a>

## ProjectLauncher::FValidation::GetErrorText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 88 · function

```
void ProjectLauncher::FValidation::GetErrorText(ILauncherProfileRef Profile,ILauncherProfileUATCommandPtr UATCommand,TArray<FString> & ErrorLines) const
```

AST · строки 88–113

```
90 Перебор — for (ELauncherProfileValidationErrors::Type Error : AssociatedErrors)
92   Если (Profile->HasValidationError(Error, UATCommand))
94     Вызывает ErrorLines.AddUnique(LexToStringLocalized(Error))
98 Перебор — for (const FString& CustomError : AssociatedCustomErrors)
100   Если (Profile->HasCustomError(CustomError, UATCommand))
102     Вызывает ErrorLines.AddUnique(Profile->GetCustomErrorText(CustomError, UATCommand).ToString())
106 Перебор — for (const FString& CustomWarning : AssociatedCustomErrors)
108   Если (Profile->HasCustomWarning(CustomWarning, UATCommand))
110     Вызывает ErrorLines.AddUnique(Profile->GetCustomWarningText(CustomWarning, UATCommand).ToString())
```

<a id="sym-156024"></a>

## ProjectLauncher::FLaunchProfileTreeData::FLaunchProfileTreeData

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 119 · function

```
ProjectLauncher::FLaunchProfileTreeData::FLaunchProfileTreeData(ILauncherProfilePtr InProfile,TSharedRef<ProjectLauncher::FModel> InModel,ILaunchProfileTreeBuilder * InTreeBuilder)
```

AST · строки 119–135

```
120 Инициализирует — : Profile(InProfile) , Model(InModel) , TreeBuilder(InTreeBuilder)
124 Вызывает check(TreeBuilder)
126 Если (InProfile.IsValid())
128   Записывает в ExtensionInstances значение FLaunchExtension::CreateExtensionInstancesForProfile(Profile.ToSharedRef(), InModel, *this)
130   Перебор — for (const TSharedPtr<FLaunchExtensionInstance>& ExtensionInstance : ExtensionInstances)
132     Вызывает ExtensionInstance->GetPropertyChangedDelegate().AddRaw(TreeBuilder, &ILaunchProfileTreeBuilder::OnPropertyChanged )
```

<a id="sym-156025"></a>

## ProjectLauncher::FLaunchProfileTreeData::~FLaunchProfileTreeData

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 137 · function

```
ProjectLauncher::FLaunchProfileTreeData::~FLaunchProfileTreeData()
```

AST · строки 137–141

```
139 Вызывает FLaunchExtension::DestroyExtensionInstancesForProfile(Profile)
140 Вызывает ExtensionInstances.Reset()
```

<a id="sym-156026"></a>

## ProjectLauncher::FLaunchProfileTreeData::AddHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 144 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeData::AddHeading(const TCHAR * InName,FText InDisplayName,int32 InSortOrder)
```

Границы Ctags · строки 144–164

```
146 Если (HeadingNodes.Contains(InName))
148   Возвращает GetHeading(InName)
151 Объявляет — FLaunchProfileTreeNodePtr TreeNode = MakeShared<FLaunchProfileTreeNode>(this);
152 Записывает в TreeNode->Name значение InDisplayName
153 Записывает в TreeNode->SortOrder значение InSortOrder
154 Записывает в TreeNode->Depth значение 0
155 Вызывает Nodes.Add(TreeNode)
156 Вызывает RequestExpandHeadings.Add(TreeNode)
159 Вызывает HeadingNodes.Add(InName, TreeNode)
161 Вызывает SortNodes()
163 Возвращает *TreeNode.Get()
```

<a id="sym-156027"></a>

## ProjectLauncher::FLaunchProfileTreeData::GetHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 166 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeData::GetHeading(const TCHAR * InName) const
```

Границы Ctags · строки 166–170

```
168 Объявляет — FLaunchProfileTreeNodePtr TreeNode = HeadingNodes.FindChecked(InName);
169 Возвращает *TreeNode.Get()
```

<a id="sym-156028"></a>

## ProjectLauncher::FLaunchProfileTreeData::FindOrAddHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 172 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeData::FindOrAddHeading(ILauncherProfileUATCommandRef InUATCommand,bool bIsPrimaryHeading)
```

Границы Ctags · строки 172–188

```
174 Если (HeadingNodes.Contains(InUATCommand->GetInternalName()))
176   Возвращает GetHeading(InUATCommand->GetInternalName())
179 Объявляет — FLaunchProfileTreeNode& TreeNode = AddHeading(InUATCommand->GetInternalName(), FText::FromString(*InUATCommand->GetDescription()), InUATCommand->GetOrder());
180 Записывает в TreeNode.UATCommand значение InUATCommand
182 Если (bIsPrimaryHeading)
184   Вызывает UATCommandHeadings.Add(TreeNode.AsShared())
187 Возвращает TreeNode
```

<a id="sym-156029"></a>

## ProjectLauncher::FLaunchProfileTreeData::SortNodes

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 190 · function

```
void ProjectLauncher::FLaunchProfileTreeData::SortNodes()
```

AST · строки 190–196

```
192 Вызывает Nodes.StableSort( []( const FLaunchProfileTreeNodePtr& A, const FLaunchProfileTreeNodePtr& B) { return A->SortOrder < B->SortOrder; })
```

<a id="sym-156030"></a>

## ProjectLauncher::FLaunchProfileTreeData::SortNodes::__anon934a0a7c0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 193 · function

```
ProjectLauncher::FLaunchProfileTreeData::SortNodes::__anon934a0a7c0102( const FLaunchProfileTreeNodePtr& A, const FLaunchProfileTreeNodePtr& B)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — []
194 Возвращает A->SortOrder < B->SortOrder
```

<a id="sym-156031"></a>

## ProjectLauncher::FLaunchProfileTreeData::CreateExtensionsUI

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 198 · function

```
void ProjectLauncher::FLaunchProfileTreeData::CreateExtensionsUI()
```

AST · строки 198–204

```
200 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : ExtensionInstances)
202   Вызывает ExtensionInstance->CustomizeTree()
```

<a id="sym-156032"></a>

## ProjectLauncher::FLaunchProfileTreeData::RequestTreeRefresh

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 206 · function

```
void ProjectLauncher::FLaunchProfileTreeData::RequestTreeRefresh()
```

AST · строки 206–210

```
208 Записывает в bRequestTreeRefresh значение true
209 Вызывает Profile->RefreshCustomWarningsAndErrors()
```

<a id="sym-156033"></a>

## ProjectLauncher::FLaunchProfileTreeData::RequestFullTreeRebuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 212 · function

```
void ProjectLauncher::FLaunchProfileTreeData::RequestFullTreeRebuild()
```

Выполняет присваивание bRequestTreeFullRebuild из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–215

```
214 Записывает в bRequestTreeFullRebuild значение true
```

<a id="sym-156034"></a>

## ProjectLauncher::FLaunchProfileTreeData::OnLaunchExtensionToggle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 217 · function

```
void ProjectLauncher::FLaunchProfileTreeData::OnLaunchExtensionToggle(const TSharedRef<FLaunchExtensionInstance> & ExtensionInstance,bool bAdded)
```

AST · строки 217–267

```
219 Объявляет — ProjectLauncher::ICmdLineParametersExtensionFactory* CmdLineFactory = ExtensionInstance->AsCmdLineParametersFactory();
220 Если (CmdLineFactory)
222   Объявляет — FString TypeName = CmdLineFactory->GetCmdLineType();
225   Перебор — for ( const FCommandLineField& CommandLineField : AllCommandLineFields )
227     Если (CommandLineField.TypeName == TypeName)
230       Объявляет — static const bool bOnlyRemoveDefaultCmdLineParameters = false;
232       Объявляет — TArray<FString> Parameters;
233       Если (bAdded || bOnlyRemoveDefaultCmdLineParameters)
235         Вызывает CmdLineFactory->GetDefaultCmdLineParameters( Parameters )
237       Иначе
239         Вызывает CmdLineFactory->GetCmdLineParameters( Parameters )
243       Если (Parameters.Num() > 0)
245         Объявляет — FString CommandLine = CommandLineField.GetValue();
246         Перебор — for (const FString& Parameter : Parameters)
248           Если (bAdded)
250             Вызывает CmdLineUtils::AddParameter(CommandLine, Parameter)
252           Иначе
254             Вызывает CmdLineUtils::RemoveParameter(CommandLine, Parameter)
257         Вызывает CommandLineField.SetValue(CommandLine)
263 Если (bAdded)
265   Вызывает RequestFullTreeRebuild()
```

<a id="sym-156035"></a>

## ProjectLauncher::FLaunchProfileTreeData::OnCommandLineFieldCreated

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 269 · function

```
void ProjectLauncher::FLaunchProfileTreeData::OnCommandLineFieldCreated(FLaunchProfileTreeNode & InNode,const FLaunchProfileTreeNode::FStringCallbacks & InStringCallbacks,const FString & InTypeName)
```

Передаёт управление AllCommandLineFields.Emplace с аргументами  FLaunchProfileTreeData::FCommandLineField { .GetValue = InStringCallbacks.GetValue, .SetValue = InStringCallbacks.SetValue, .TypeName = InTypeName, }. Сам вызов записан как отдельная инструкция.

AST · строки 269–278

```
272 Вызывает AllCommandLineFields.Emplace( FLaunchProfileTreeData::FCommandLineField { .GetValue = InStringCallbacks.GetValue, .SetValue = InStringCallbacks.SetValue, .TypeName = InTypeName, })
```

<a id="sym-156036"></a>

## ProjectLauncher::FLaunchProfileTreeData::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 280 · function

```
void ProjectLauncher::FLaunchProfileTreeData::OnPropertyChanged()
```

AST · строки 280–288

```
282 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : ExtensionInstances)
284   Вызывает ExtensionInstance->OnPropertyChanged()
287 Вызывает RequestTreeRefresh()
```

<a id="sym-156037"></a>

## ProjectLauncher::FLaunchProfileTreeNode::FLaunchProfileTreeNode

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 292 · function

```
ProjectLauncher::FLaunchProfileTreeNode::FLaunchProfileTreeNode(FLaunchProfileTreeData * InTreeData)
```

AST · строки 292–295

```
293 Инициализирует — : TreeData(InTreeData)
294 Пустое тело функции.
```

<a id="sym-156038"></a>

## ProjectLauncher::FLaunchProfileTreeNode::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 297 · function

```
void ProjectLauncher::FLaunchProfileTreeNode::OnPropertyChanged()
```

Передаёт управление TreeData->TreeBuilder->OnPropertyChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает TreeData->TreeBuilder->OnPropertyChanged()
```

<a id="sym-156039"></a>

## ProjectLauncher::FLaunchProfileTreeNode::ContainsNodeRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 302 · function

```
bool ProjectLauncher::FLaunchProfileTreeNode::ContainsNodeRecursive(const FLaunchProfileTreeNodePtr & TargetNode) const
```

AST · строки 302–318

```
304 Если (TargetNode.Get() == this)
306   Возвращает true
309 Перебор — for (const ProjectLauncher::FLaunchProfileTreeNodePtr& Child : Children)
311   Если (Child->ContainsNodeRecursive(TargetNode))
313     Возвращает true
317 Возвращает false
```

<a id="sym-156040"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddSubHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 321 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddSubHeading(const TCHAR * InName,FText InDisplayName,int32 InSortOrder)
```

Границы Ctags · строки 321–344

```
323 Если (SubHeadingNodes.Contains(InName))
325   Возвращает GetSubHeading(InName)
328 Объявляет — FLaunchProfileTreeNodePtr TreeNode = MakeShared<FLaunchProfileTreeNode>(TreeData);
329 Записывает в TreeNode->Name значение InDisplayName
330 Записывает в TreeNode->SortOrder значение InSortOrder
331 Записывает в TreeNode->Depth значение Depth+1
332 Записывает в TreeNode->UATCommand значение UATCommand
333 Вызывает Children.Add(TreeNode)
334 Вызывает TreeData->RequestExpandHeadings.Add(TreeNode)
336 Вызывает SubHeadingNodes.Add(InName, TreeNode)
338 Вызывает Children.StableSort( []( const FLaunchProfileTreeNodePtr& A, const FLaunchProfileTreeNodePtr& B) { return A->SortOrder < B->SortOrder; })
343 Возвращает *TreeNode.Get()
```

<a id="sym-156041"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddSubHeading::__anon934a0a7c0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 339 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddSubHeading::__anon934a0a7c0202( const FLaunchProfileTreeNodePtr& A, const FLaunchProfileTreeNodePtr& B)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — []
340 Возвращает A->SortOrder < B->SortOrder
```

<a id="sym-156042"></a>

## ProjectLauncher::FLaunchProfileTreeNode::GetSubHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 347 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::GetSubHeading(const TCHAR * InName) const
```

Границы Ctags · строки 347–351

```
349 Объявляет — FLaunchProfileTreeNodePtr TreeNode = SubHeadingNodes.FindChecked(InName);
350 Возвращает *TreeNode.Get()
```

<a id="sym-156043"></a>

## ProjectLauncher::FLaunchProfileTreeNode::FindOrAddSubHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 353 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::FindOrAddSubHeading(ILauncherProfileUATCommandRef InUATCommand)
```

Границы Ctags · строки 353–364

```
355 Если (SubHeadingNodes.Contains(InUATCommand->GetInternalName()))
357   Возвращает GetSubHeading(InUATCommand->GetInternalName())
360 Объявляет — FLaunchProfileTreeNode& TreeNode = AddSubHeading(InUATCommand->GetInternalName(), FText::FromString(*InUATCommand->GetDescription()), InUATCommand->GetOrder());
361 Записывает в TreeNode.UATCommand значение InUATCommand
363 Возвращает TreeNode
```

<a id="sym-156044"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 366 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddWidget(FText InName,FCallbacks && InWidgetCallbacks,TSharedRef<SWidget> InValueWidget)
```

Границы Ctags · строки 366–385

```
368 Объявляет — FLaunchProfileTreeNodePtr TreeNode = MakeShared<FLaunchProfileTreeNode>(TreeData);
369 Записывает в TreeNode->Name значение InName
370 Записывает в TreeNode->SortOrder значение 0
371 Записывает в TreeNode->Depth значение Depth+1
372 Записывает в TreeNode->Widget значение InValueWidget
373 Записывает в TreeNode->Callbacks значение InWidgetCallbacks
374 Записывает в TreeNode->UATCommand значение UATCommand
375 Вызывает Children.Add(TreeNode)
377 Вызывает Children.StableSort( []( const FLaunchProfileTreeNodePtr& A, const FLaunchProfileTreeNodePtr& B) { return A->SortOrder < B->SortOrder; })
383 Вызывает TreeData->RequestTreeRefresh()
384 Возвращает *this
```

<a id="sym-156045"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddWidget::__anon934a0a7c0302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 378 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddWidget::__anon934a0a7c0302( const FLaunchProfileTreeNodePtr& A, const FLaunchProfileTreeNodePtr& B)
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — []
379 Возвращает A->SortOrder < B->SortOrder
```

<a id="sym-156046"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 387 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddWidget(FText InName,TSharedRef<SWidget> InValueWidget)
```

Возвращает результат AddWidget с аргументами  InName, {}, InValueWidget . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 387–390

```
389 Возвращает AddWidget( InName, {}, InValueWidget )
```

<a id="sym-156047"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 393 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddBoolean(FText InName,FBooleanCallbacks && BooleanCallbacks,FText ToolTipText)
```

Границы Ctags · строки 393–446

```
395 Вызывает check(BooleanCallbacks.GetValue)
396 Вызывает check(BooleanCallbacks.SetValue)
398 Объявляет — FCallbacks WidgetCallbacks { .IsVisible = BooleanCallbacks.IsVisible, .Validation = BooleanCallbacks.Validation, };
403 Если (BooleanCallbacks.GetDefaultValue != nullptr)
405   Записывает в WidgetCallbacks.IsDefault значение [BooleanCallbacks]() { return BooleanCallbacks.GetValue() == BooleanCallbacks.GetDefaultValue(); }
410   Записывает в WidgetCallbacks.SetToDefault значение [BooleanCallbacks]() { BooleanCallbacks.SetValue(BooleanCallbacks.GetDefaultValue()); // nb. OnPropertyChanged is called via SCustomLaunchWidgetTableRow's set to default }
415 Операция — ;
417 Объявляет — auto SetCheckState = [this, BooleanCallbacks]( ECheckBoxState CheckState ) { BooleanCallbacks.SetValue( (CheckState == ECheckBoxState::Checked) ); OnPropertyChanged(); };
423 Объявляет — auto GetCheckState = [BooleanCallbacks]() { return BooleanCallbacks.GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
428 Объявляет — auto IsEnabled = [BooleanCallbacks]() { return !BooleanCallbacks.IsEnabled.IsSet() || BooleanCallbacks.IsEnabled(); };
433 Объявляет — auto GetToolTipText = [ToolTipText]() { return ToolTipText; };
438 Возвращает AddWidget( InName, MoveTemp(WidgetCallbacks), SNew(SCheckBox) .OnCheckStateChanged_Lambda(SetCheckState) .IsChecked_Lambda(GetCheckState) .IsEnabled_Lambda(IsEnabled) .ToolTipText_Lambda(GetToolTipText) )
```

<a id="sym-156048"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 406 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0402()
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [BooleanCallbacks]
407 Возвращает BooleanCallbacks.GetValue() == BooleanCallbacks.GetDefaultValue()
```

<a id="sym-156049"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 411 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0502()
```

Лямбда AST · строки 411–414

```
410 Захват лямбды — [BooleanCallbacks]
412 Вызывает BooleanCallbacks.SetValue(BooleanCallbacks.GetDefaultValue())
```

<a id="sym-156050"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 418 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0602( ECheckBoxState CheckState )
```

Лямбда AST · строки 418–421

```
417 Захват лямбды — [this, BooleanCallbacks]
419 Вызывает BooleanCallbacks.SetValue( (CheckState == ECheckBoxState::Checked) )
420 Вызывает OnPropertyChanged()
```

<a id="sym-156051"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 424 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0702()
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [BooleanCallbacks]
425 Возвращает BooleanCallbacks.GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156052"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 429 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0802()
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [BooleanCallbacks]
430 Возвращает !BooleanCallbacks.IsEnabled.IsSet() || BooleanCallbacks.IsEnabled()
```

<a id="sym-156053"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 434 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddBoolean::__anon934a0a7c0902()
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [ToolTipText]
435 Возвращает ToolTipText
```

<a id="sym-156054"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 448 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddString(FText InName,FStringCallbacks && StringCallbacks,FText ToolTipText,FText HintText)
```

Границы Ctags · строки 448–511

```
450 Вызывает check(StringCallbacks.GetValue)
451 Вызывает check(StringCallbacks.SetValue)
453 Объявляет — FCallbacks WidgetCallbacks { .IsVisible = StringCallbacks.IsVisible, .Validation = StringCallbacks.Validation, };
458 Если (StringCallbacks.GetDefaultValue != nullptr)
460   Записывает в WidgetCallbacks.IsDefault значение [StringCallbacks]() { return StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue(); }
465   Записывает в WidgetCallbacks.SetToDefault значение [StringCallbacks]() { StringCallbacks.SetValue(StringCallbacks.GetDefaultValue()); // nb. OnPropertyChanged is called via SCustomLaunchWidgetTableRow's set to default }
470 Операция — ;
472 Объявляет — auto SetString = [this, StringCallbacks]( const FText& InText, ETextCommit::Type InTextCommit ) { StringCallbacks.SetValue( InText.ToString() ); OnPropertyChanged(); };
478 Объявляет — auto GetString = [StringCallbacks]() { return FText::FromString(StringCallbacks.GetValue()); };
483 Объявляет — auto IsReadOnly = [StringCallbacks]() { return StringCallbacks.IsEnabled && !StringCallbacks.IsEnabled(); };
488 Объявляет — auto GetHintText = [HintText]() { return HintText; };
493 Объявляет — auto GetToolTipText = [ToolTipText]() { return ToolTipText; };
498 Возвращает AddWidget( InName, MoveTemp(WidgetCallbacks), SNew(SMultiLineEditableTextBox) .AllowMultiLine(false) .AutoWrapText(true) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text_Lambda( GetString ) .OnTextCommitted_Lambda( SetString ) .IsReadOnly_Lambda( IsReadOnly ) .HintText_Lambda(GetHintText) .ToolTipText_Lambda(GetToolTipText) )
```

<a id="sym-156055"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 461 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0a02()
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [StringCallbacks]
462 Возвращает StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue()
```

<a id="sym-156056"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 466 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0b02()
```

Лямбда AST · строки 466–469

```
465 Захват лямбды — [StringCallbacks]
467 Вызывает StringCallbacks.SetValue(StringCallbacks.GetDefaultValue())
```

<a id="sym-156057"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 473 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0c02( const FText& InText, ETextCommit::Type InTextCommit )
```

Лямбда AST · строки 473–476

```
472 Захват лямбды — [this, StringCallbacks]
474 Вызывает StringCallbacks.SetValue( InText.ToString() )
475 Вызывает OnPropertyChanged()
```

<a id="sym-156058"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 479 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0d02()
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — [StringCallbacks]
480 Возвращает FText::FromString(StringCallbacks.GetValue())
```

<a id="sym-156059"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 484 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0e02()
```

Лямбда AST · строки 484–486

```
483 Захват лямбды — [StringCallbacks]
485 Возвращает StringCallbacks.IsEnabled && !StringCallbacks.IsEnabled()
```

<a id="sym-156060"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 489 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c0f02()
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [HintText]
490 Возвращает HintText
```

<a id="sym-156061"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c1002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 494 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddString::__anon934a0a7c1002()
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [ToolTipText]
495 Возвращает ToolTipText
```

<a id="sym-156062"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 513 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString(FText InName,FStringCallbacks && StringCallbacks,bool InMakeRelative,FText TooltipText)
```

Границы Ctags · строки 513–623

```
515 Вызывает check(StringCallbacks.GetValue)
516 Вызывает check(StringCallbacks.SetValue)
518 Объявляет — FCallbacks WidgetCallbacks { .IsVisible = StringCallbacks.IsVisible, .Validation = StringCallbacks.Validation, };
523 Если (StringCallbacks.GetDefaultValue != nullptr)
525   Записывает в WidgetCallbacks.IsDefault значение [StringCallbacks]() { return StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue(); }
530   Записывает в WidgetCallbacks.SetToDefault значение [StringCallbacks]() { StringCallbacks.SetValue(StringCallbacks.GetDefaultValue()); // nb. OnPropertyChanged is called via SCustomLaunchWidgetTableRow's set to default }
535 Операция — ;
537 Объявляет — auto GetTooltipText = [TooltipText]() { return TooltipText; };
542 Объявляет — auto SetString = [this, StringCallbacks]( const FText& InText, ETextCommit::Type InTextCommit ) { StringCallbacks.SetValue( InText.ToString() ); OnPropertyChanged(); };
548 Объявляет — auto GetString = [StringCallbacks]() { return FText::FromString(StringCallbacks.GetValue()); };
553 Объявляет — auto OnBrowse = [this,StringCallbacks, InMakeRelative]() { FString InitialDirectory = StringCallbacks.GetValue(); if (InitialDirectory.IsEmpty()) { InitialDirectory = this->TreeData->Profile->GetProjectBasePath(); } if (!InitialDirectory.IsEmpty() && FPaths::IsRelative(InitialDirectory)) { InitialDirectory = FPaths::Combine( FPaths::RootDir(), InitialDirectory ); } const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr); FString OutDirectory; if (FDesktopPlatformModule::Get()->OpenDirectoryDialog(ParentWindowHandle, LOCTEXT("FolderDialogTitle", "Choose a directory").ToString(), InitialDirectory, OutDirectory)) { if (FPaths::IsUnderDirectory(OutDirectory, FPaths::RootDir()) && InMakeRelative) { FPaths::MakePathRelativeTo(OutDirectory, *FPaths::RootDir()); } StringCallbacks.SetValue( OutDirectory ); OnPropertyChanged(); } return FReply::Handled(); };
581 Объявляет — auto IsEnabled = [StringCallbacks]() { return !StringCallbacks.IsEnabled.IsSet() || StringCallbacks.IsEnabled(); };
586 Возвращает AddWidget( InName, MoveTemp(WidgetCallbacks), SNew(SHorizontalBox) // path field +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text_Lambda( GetString ) .OnTextCommitted_Lambda( SetString ) .IsEnabled_Lambda( IsEnabled ) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ToolTipText_Lambda(GetTooltipText) ] // browse button +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4, 0, 0, 0)) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FProjectLauncherStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("DirBrowseTip", "Browse for a folder")) .OnClicked_Lambda(OnBrowse) .IsEnabled_Lambda(IsEnabled) .ContentPadding(2) [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("PathPickerButton")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] )
```

<a id="sym-156063"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 526 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1102()
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [StringCallbacks]
527 Возвращает StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue()
```

<a id="sym-156064"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 531 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1202()
```

Лямбда AST · строки 531–534

```
530 Захват лямбды — [StringCallbacks]
532 Вызывает StringCallbacks.SetValue(StringCallbacks.GetDefaultValue())
```

<a id="sym-156065"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 538 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1302()
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [TooltipText]
539 Возвращает TooltipText
```

<a id="sym-156066"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 543 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1402( const FText& InText, ETextCommit::Type InTextCommit )
```

Лямбда AST · строки 543–546

```
542 Захват лямбды — [this, StringCallbacks]
544 Вызывает StringCallbacks.SetValue( InText.ToString() )
545 Вызывает OnPropertyChanged()
```

<a id="sym-156067"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 549 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1502()
```

Лямбда AST · строки 549–551

```
548 Захват лямбды — [StringCallbacks]
550 Возвращает FText::FromString(StringCallbacks.GetValue())
```

<a id="sym-156068"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 554 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1602()
```

Лямбда AST · строки 554–579

```
553 Захват лямбды — [this,StringCallbacks, InMakeRelative]
555 Объявляет — FString InitialDirectory = StringCallbacks.GetValue();
556 Если (InitialDirectory.IsEmpty())
558   Записывает в InitialDirectory значение this->TreeData->Profile->GetProjectBasePath()
560 Если (!InitialDirectory.IsEmpty() && FPaths::IsRelative(InitialDirectory))
562   Записывает в InitialDirectory значение FPaths::Combine( FPaths::RootDir(), InitialDirectory )
565 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
566 Объявляет — FString OutDirectory;
567 Если (FDesktopPlatformModule::Get()->OpenDirectoryDialog(ParentWindowHandle, LOCTEXT("FolderDialogTitle", "Choose a directory").ToString(), InitialDirectory, OutDirectory))
569   Если (FPaths::IsUnderDirectory(OutDirectory, FPaths::RootDir()) && InMakeRelative)
571     Вызывает FPaths::MakePathRelativeTo(OutDirectory, *FPaths::RootDir())
574   Вызывает StringCallbacks.SetValue( OutDirectory )
575   Вызывает OnPropertyChanged()
578 Возвращает FReply::Handled()
```

<a id="sym-156069"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 582 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddDirectoryString::__anon934a0a7c1702()
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [StringCallbacks]
583 Возвращает !StringCallbacks.IsEnabled.IsSet() || StringCallbacks.IsEnabled()
```

<a id="sym-156070"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 626 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddFileString(FText InName,FStringCallbacks && StringCallbacks,FString FileFilter)
```

Границы Ctags · строки 626–739

```
631 Вызывает check(StringCallbacks.GetValue)
632 Вызывает check(StringCallbacks.SetValue)
634 Объявляет — FCallbacks WidgetCallbacks { .IsVisible = StringCallbacks.IsVisible, };
639 Если (StringCallbacks.GetDefaultValue != nullptr)
641   Записывает в WidgetCallbacks.IsDefault значение [StringCallbacks]() { return StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue(); }
646   Записывает в WidgetCallbacks.SetToDefault значение [StringCallbacks]() { StringCallbacks.SetValue(StringCallbacks.GetDefaultValue()); // nb. OnPropertyChanged is called via SCustomLaunchWidgetTableRow's set to default }
651 Операция — ;
653 Объявляет — auto SetString = [this, StringCallbacks]( const FText& InText, ETextCommit::Type InTextCommit ) { StringCallbacks.SetValue( InText.ToString() ); TreeData->TreeBuilder->OnPropertyChanged(); };
659 Объявляет — auto GetString = [StringCallbacks]() { return FText::FromString(StringCallbacks.GetValue()); };
664 Объявляет — auto OnBrowse = [this,StringCallbacks, FileFilter]() { FString InitialDirectory = StringCallbacks.GetValue(); if (InitialDirectory.IsEmpty()) { InitialDirectory = this->TreeData->Profile->GetProjectBasePath(); } if (!InitialDirectory.IsEmpty() && FPaths::IsRelative(InitialDirectory)) { InitialDirectory = FPaths::Combine( FPaths::RootDir(), InitialDirectory ); } const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr); TArray<FString> OutFiles; FString OutDirectory; if (FDesktopPlatformModule::Get()->OpenFileDialog(ParentWindowHandle, LOCTEXT("FileDialogTitle", "Choose a file").ToString(), InitialDirectory, "", FileFilter, EFileDialogFlags::None, OutFiles)) { if (OutFiles.Num() > 0) { FString& FilePath = OutFiles[0]; if (FPaths::IsUnderDirectory(FilePath, FPaths::RootDir())) { FPaths::MakePathRelativeTo(FilePath, *FPaths::RootDir()); } StringCallbacks.SetValue(FilePath); TreeData->TreeBuilder->OnPropertyChanged(); } } return FReply::Handled(); };
698 Объявляет — auto IsEnabled = [StringCallbacks]() { return !StringCallbacks.IsEnabled.IsSet() || StringCallbacks.IsEnabled(); };
703 Возвращает AddWidget( InName, MoveTemp(WidgetCallbacks), SNew(SHorizontalBox) // path field +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text_Lambda( GetString ) .OnTextCommitted_Lambda( SetString ) .IsEnabled_Lambda( IsEnabled ) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] // browse button +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4, 0, 0, 0)) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FProjectLauncherStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("FileBrowseTip", "Browse for a file")) .OnClicked_Lambda(OnBrowse) .IsEnabled_Lambda(IsEnabled) .ContentPadding(2) [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("PathPickerButton")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] )
```

<a id="sym-156071"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 642 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1802()
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — [StringCallbacks]
643 Возвращает StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue()
```

<a id="sym-156072"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 647 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1902()
```

Лямбда AST · строки 647–650

```
646 Захват лямбды — [StringCallbacks]
648 Вызывает StringCallbacks.SetValue(StringCallbacks.GetDefaultValue())
```

<a id="sym-156073"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 654 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1a02( const FText& InText, ETextCommit::Type InTextCommit )
```

Лямбда AST · строки 654–657

```
653 Захват лямбды — [this, StringCallbacks]
655 Вызывает StringCallbacks.SetValue( InText.ToString() )
656 Вызывает TreeData->TreeBuilder->OnPropertyChanged()
```

<a id="sym-156074"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 660 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1b02()
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [StringCallbacks]
661 Возвращает FText::FromString(StringCallbacks.GetValue())
```

<a id="sym-156075"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 665 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1c02()
```

Лямбда AST · строки 665–696

```
664 Захват лямбды — [this,StringCallbacks, FileFilter]
666 Объявляет — FString InitialDirectory = StringCallbacks.GetValue();
667 Если (InitialDirectory.IsEmpty())
669   Записывает в InitialDirectory значение this->TreeData->Profile->GetProjectBasePath()
671 Если (!InitialDirectory.IsEmpty() && FPaths::IsRelative(InitialDirectory))
673   Записывает в InitialDirectory значение FPaths::Combine( FPaths::RootDir(), InitialDirectory )
676 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
677 Объявляет — TArray<FString> OutFiles;
678 Объявляет — FString OutDirectory;
680 Если (FDesktopPlatformModule::Get()->OpenFileDialog(ParentWindowHandle, LOCTEXT("FileDialogTitle", "Choose a file").ToString(), InitialDirectory, "", FileFilter, EFileDialogFlags::None, OutFiles))
682   Если (OutFiles.Num() > 0)
684     Объявляет — FString& FilePath = OutFiles[0];
685     Если (FPaths::IsUnderDirectory(FilePath, FPaths::RootDir()))
687       Вызывает FPaths::MakePathRelativeTo(FilePath, *FPaths::RootDir())
690     Вызывает StringCallbacks.SetValue(FilePath)
691     Вызывает TreeData->TreeBuilder->OnPropertyChanged()
695 Возвращает FReply::Handled()
```

<a id="sym-156076"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 699 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddFileString::__anon934a0a7c1d02()
```

Лямбда AST · строки 699–701

```
698 Захват лямбды — [StringCallbacks]
700 Возвращает !StringCallbacks.IsEnabled.IsSet() || StringCallbacks.IsEnabled()
```

<a id="sym-156077"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 741 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString(FText InName,FStringCallbacks && StringCallbacks,const TCHAR * InType)
```

Границы Ctags · строки 741–892

```
743 Если (!TreeData->Model->AreExtensionsEnabled())
745   Возвращает AddString(InName, MoveTemp(StringCallbacks))
748 Если (InType == nullptr)
750   Записывает в InType значение ProjectLauncher::CmdLineType::Launch
753 Объявляет — static std::atomic<uint64> UniqueInstanceID = 0;
754 Объявляет — uint64 InstanceID = UniqueInstanceID.fetch_add(1, std::memory_order_relaxed) + 1;
754 Операция — ;
756 Вызывает check(StringCallbacks.GetValue)
757 Вызывает check(StringCallbacks.SetValue)
758 Вызывает TreeData->OnCommandLineFieldCreated( *this, StringCallbacks, InType )
760 Объявляет — FCallbacks WidgetCallbacks { .IsVisible = StringCallbacks.IsVisible, .Validation = StringCallbacks.Validation, };
765 Если (StringCallbacks.GetDefaultValue != nullptr)
767   Записывает в WidgetCallbacks.IsDefault значение [StringCallbacks]() { return StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue(); }
772   Записывает в WidgetCallbacks.SetToDefault значение [StringCallbacks]() { StringCallbacks.SetValue(StringCallbacks.GetDefaultValue()); // nb. OnPropertyChanged is called via SCustomLaunchWidgetTableRow's set to default }
777 Операция — ;
779 Объявляет — auto SetString = [this, StringCallbacks]( const FText& InText, ETextCommit::Type InTextCommit ) { StringCallbacks.SetValue( InText.ToString() ); OnPropertyChanged(); };
785 Объявляет — auto GetString = [StringCallbacks]() { return FText::FromString(StringCallbacks.GetValue()); };
790 Объявляет — auto OnGetCmdlineParameterMenuContent = [this, StringCallbacks, InstanceID, TypeName = FString(InType)]() { const bool bShouldCloseWindowAfterMenuSelection = false; const bool bCloseSelfOnly = false; const bool bSearchable = false; FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable ); for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : TreeData->ExtensionInstances) { ProjectLauncher::ICmdLineParametersExtensionFactory* CmdLineParametersFactory = ExtensionInstance->AsCmdLineParametersFactory(); if (CmdLineParametersFactory == nullptr || CmdLineParametersFactory->GetCmdLineType() != TypeName) { continue; } auto MakeCommandLineSubmenu = [this, StringCallbacks, InstanceID, TypeName, ExtensionInstance]( FMenuBuilder& MenuBuilder ) { ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu(MenuBuilder, InstanceID, TypeName, GetTreeData()->Model, ExtensionInstance.ToSharedRef(), StringCallbacks.SetValue, StringCallbacks.GetValue); }; #if 1 // flat list of extensions - easier to see but risks getting cluttered later on MenuBuilder.BeginSection(NAME_None, ExtensionInstance->GetExtension()->GetDisplayName()); MakeCommandLineSubmenu(MenuBuilder); MenuBuilder.EndSection(); #else // extensions in submenus - more scalable, but harder to see everything at a glance const bool bInOpenSubMenuOnClick = false; MenuBuilder.AddSubMenu( ExtensionInstance->GetExtension()->GetDisplayName(), FText::GetEmpty(), FNewMenuDelegate::CreateLambda(MakeCommandLineSubmenu), bInOpenSubMenuOnClick, FSlateIcon(), bShouldCloseWindowAfterMenuSelection ); #endif } return MenuBuilder.MakeWidget(); };
832 Объявляет — auto GetExtensionButtonVisibility = [this, TypeName = FString(InType)]() { // see if there's an extension that can support our command line type for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : TreeData->ExtensionInstances) { ProjectLauncher::ICmdLineParametersExtensionFactory* CmdLineParametersFactory = ExtensionInstance->AsCmdLineParametersFactory(); if (CmdLineParametersFactory != nullptr && CmdLineParametersFactory->GetCmdLineType() == TypeName) { return EVisibility::Visible; } } return EVisibility::Collapsed; };
847 Объявляет — auto IsEnabled = [StringCallbacks]() { return !StringCallbacks.IsEnabled.IsSet() || StringCallbacks.IsEnabled(); };
852 Возвращает AddWidget( InName, MoveTemp(WidgetCallbacks), SNew(SHorizontalBox) // path field +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SMultiLineEditableTextBox) .AllowMultiLine(false) .AutoWrapText(true) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text_Lambda( GetString ) .OnTextCommitted_Lambda( SetString ) .IsEnabled_Lambda(IsEnabled) ] // command line parameters button +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4, 0, 0, 0)) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("CmdLineOptionsLabel", "Add a special parameter to command line")) .OnGetMenuContent_Lambda(OnGetCmdlineParameterMenuContent) .Visibility_Lambda(GetExtensionButtonVisibility) .MenuPlacement(MenuPlacement_BelowRightAnchor) .IsEnabled_Lambda(IsEnabled) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.AddCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] )
```

<a id="sym-156078"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c1e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 768 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c1e02()
```

Лямбда AST · строки 768–770

```
767 Захват лямбды — [StringCallbacks]
769 Возвращает StringCallbacks.GetValue() == StringCallbacks.GetDefaultValue()
```

<a id="sym-156079"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c1f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 773 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c1f02()
```

Лямбда AST · строки 773–776

```
772 Захват лямбды — [StringCallbacks]
774 Вызывает StringCallbacks.SetValue(StringCallbacks.GetDefaultValue())
```

<a id="sym-156080"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 780 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2002( const FText& InText, ETextCommit::Type InTextCommit )
```

Лямбда AST · строки 780–783

```
779 Захват лямбды — [this, StringCallbacks]
781 Вызывает StringCallbacks.SetValue( InText.ToString() )
782 Вызывает OnPropertyChanged()
```

<a id="sym-156081"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 786 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2102()
```

Лямбда AST · строки 786–788

```
785 Захват лямбды — [StringCallbacks]
787 Возвращает FText::FromString(StringCallbacks.GetValue())
```

<a id="sym-156082"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 791 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2202()
```

Лямбда AST · строки 791–830

```
790 Захват лямбды — [this, StringCallbacks, InstanceID, TypeName = FString(InType)]
792 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
793 Объявляет — const bool bCloseSelfOnly = false;
794 Объявляет — const bool bSearchable = false;
795 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable );
797 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : TreeData->ExtensionInstances)
799   Объявляет — ProjectLauncher::ICmdLineParametersExtensionFactory* CmdLineParametersFactory = ExtensionInstance->AsCmdLineParametersFactory();
800   Если (CmdLineParametersFactory == nullptr || CmdLineParametersFactory->GetCmdLineType() != TypeName)
802     Переходит к следующей итерации — continue;
805   Объявляет — auto MakeCommandLineSubmenu = [this, StringCallbacks, InstanceID, TypeName, ExtensionInstance]( FMenuBuilder& MenuBuilder ) { ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu(MenuBuilder, InstanceID, TypeName, GetTreeData()->Model, ExtensionInstance.ToSharedRef(), StringCallbacks.SetValue, StringCallbacks.GetValue); };
810   Ветка препроцессора — #if 1
812     Вызывает MenuBuilder.BeginSection(NAME_None, ExtensionInstance->GetExtension()->GetDisplayName())
813     Вызывает MakeCommandLineSubmenu(MenuBuilder)
814     Вызывает MenuBuilder.EndSection()
815     Ветка препроцессора — #else
817       Объявляет — const bool bInOpenSubMenuOnClick = false;
818       Вызывает MenuBuilder.AddSubMenu( ExtensionInstance->GetExtension()->GetDisplayName(), FText::GetEmpty(), FNewMenuDelegate::CreateLambda(MakeCommandLineSubmenu), bInOpenSubMenuOnClick, FSlateIcon(), bShouldCloseWindowAfterMenuSelection )
829 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156083"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2202::__anon934a0a7c2302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 806 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2202::__anon934a0a7c2302( FMenuBuilder& MenuBuilder )
```

Лямбда AST · строки 806–808

```
805 Захват лямбды — [this, StringCallbacks, InstanceID, TypeName, ExtensionInstance]
807 Вызывает ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu(MenuBuilder, InstanceID, TypeName, GetTreeData()->Model, ExtensionInstance.ToSharedRef(), StringCallbacks.SetValue, StringCallbacks.GetValue)
```

<a id="sym-156084"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 833 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2402()
```

Лямбда AST · строки 833–845

```
832 Захват лямбды — [this, TypeName = FString(InType)]
835 Перебор — for (TSharedPtr<FLaunchExtensionInstance> ExtensionInstance : TreeData->ExtensionInstances)
837   Объявляет — ProjectLauncher::ICmdLineParametersExtensionFactory* CmdLineParametersFactory = ExtensionInstance->AsCmdLineParametersFactory();
838   Если (CmdLineParametersFactory != nullptr && CmdLineParametersFactory->GetCmdLineType() == TypeName)
840     Возвращает EVisibility::Visible
844 Возвращает EVisibility::Collapsed
```

<a id="sym-156085"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 848 · function

```
ProjectLauncher::FLaunchProfileTreeNode::AddCommandLineString::__anon934a0a7c2502()
```

Лямбда AST · строки 848–850

```
847 Захват лямбды — [StringCallbacks]
849 Возвращает !StringCallbacks.IsEnabled.IsSet() || StringCallbacks.IsEnabled()
```

<a id="sym-156086"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 903 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddInteger(FText InName,TTypeCallbacks<int32> && TypeCallbacks,FInt32Interval Range,bool bShowSpinner)
```

Границы Ctags · строки 903–906

```
905 Возвращает AddValue<int32>(InName, MoveTemp(TypeCallbacks), Range, bShowSpinner)
```

<a id="sym-156087"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProfileTree/LaunchProfileTreeData.cpp, строка 909 · function

```
FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddFloat(FText InName,TTypeCallbacks<float> && TypeCallbacks,FFloatInterval Range,bool bShowSpinner)
```

Границы Ctags · строки 909–912

```
911 Возвращает AddValue<float>(InName, MoveTemp(TypeCallbacks), Range, bShowSpinner)
```

<a id="sym-156088"></a>

## ProjectLauncher::RegisterTreeBuilderFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 25 · prototype

```
void ProjectLauncher::RegisterTreeBuilderFactory(TSharedRef<ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

[Разбор связанной реализации](symbols-0157.md#sym-156014)

<a id="sym-156089"></a>

## ProjectLauncher::UnregisterTreeBuilderFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 26 · prototype

```
void ProjectLauncher::UnregisterTreeBuilderFactory(TSharedRef<ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

[Разбор связанной реализации](symbols-0157.md#sym-156016)

<a id="sym-156090"></a>

## ProjectLauncher::RegisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 28 · prototype

```
void ProjectLauncher::RegisterExtension(TSharedRef<FLaunchExtension> Extension)
```

[Разбор связанной реализации](symbols-0156.md#sym-155636)

<a id="sym-156091"></a>

## ProjectLauncher::UnregisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 29 · prototype

```
void ProjectLauncher::UnregisterExtension(TSharedRef<FLaunchExtension> Extension)
```

[Разбор связанной реализации](symbols-0156.md#sym-155637)

<a id="sym-156092"></a>

## ProjectLauncher::ShutdownLaunchExtensions

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 31 · prototype

```
void ProjectLauncher::ShutdownLaunchExtensions()
```

[Разбор связанной реализации](symbols-0156.md#sym-155635)

<a id="sym-156093"></a>

## FProjectLauncherModule::StartupModule

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 40 · function

```
void FProjectLauncherModule::StartupModule()
```

AST · строки 40–62

```
43 Вызывает RegisterTreeBuilder( MakeShared<ProjectLauncher::FBasicProfileTreeBuilderFactory>() )
44 Вызывает RegisterTreeBuilder( MakeShared<ProjectLauncher::FCustomProfileTreeBuilderFactory>() )
47 Вызывает RegisterExtension( MakeShared<ProjectLauncher::FBuildCookRunLaunchExtension>() )
50 Вызывает FProjectLauncherStyle::Initialize()
51 Если (!FDialogCommands::IsRegistered())
53   Вызывает FDialogCommands::Register()
57 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateRaw(this, &FProjectLauncherModule::HandleSpawnTab)) .SetDisplayName(LOCTEXT("SpawnTabLabel", "Project Launcher")) .SetTooltipText(LOCTEXT("SpawnTabToolTip", "Configure custom launch profiles for advanced packaging, deploying and launching of your project")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Launcher.TabIcon")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
```

<a id="sym-156094"></a>

## FProjectLauncherModule::ShutdownModule

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 64 · function

```
void FProjectLauncherModule::ShutdownModule()
```

AST · строки 64–70

```
66 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabName)
67 Вызывает FProjectLauncherStyle::Shutdown()
68 Вызывает ProjectLauncher::ShutdownLaunchExtensions()
69 Вызывает Model.Reset()
```

<a id="sym-156095"></a>

## FProjectLauncherModule::RegisterTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 72 · function

```
void FProjectLauncherModule::RegisterTreeBuilder(TSharedRef<ProjectLauncher::ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

Передаёт управление ProjectLauncher::RegisterTreeBuilderFactory с аргументами TreeBuilderFactory. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает ProjectLauncher::RegisterTreeBuilderFactory(TreeBuilderFactory)
```

<a id="sym-156096"></a>

## FProjectLauncherModule::UnregisterTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 77 · function

```
void FProjectLauncherModule::UnregisterTreeBuilder(TSharedRef<ProjectLauncher::ILaunchProfileTreeBuilderFactory> TreeBuilderFactory)
```

Передаёт управление ProjectLauncher::UnregisterTreeBuilderFactory с аргументами TreeBuilderFactory. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ProjectLauncher::UnregisterTreeBuilderFactory(TreeBuilderFactory)
```

<a id="sym-156097"></a>

## FProjectLauncherModule::RegisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 83 · function

```
void FProjectLauncherModule::RegisterExtension(TSharedRef<ProjectLauncher::FLaunchExtension> Extension)
```

Передаёт управление ProjectLauncher::RegisterExtension с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает ProjectLauncher::RegisterExtension(Extension)
```

<a id="sym-156098"></a>

## FProjectLauncherModule::UnregisterExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 88 · function

```
void FProjectLauncherModule::UnregisterExtension(TSharedRef<ProjectLauncher::FLaunchExtension> Extension)
```

Передаёт управление ProjectLauncher::UnregisterExtension с аргументами Extension. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает ProjectLauncher::UnregisterExtension(Extension)
```

<a id="sym-156099"></a>

## FProjectLauncherModule::HandleSpawnTab

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 98 · function

```
TSharedRef<SDockTab> FProjectLauncherModule::HandleSpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 98–128

```
100 Объявляет — ILauncherServicesModule& LauncherServicesModule = FModuleManager::LoadModuleChecked<ILauncherServicesModule>("LauncherServices");
101 Объявляет — ITargetDeviceServicesModule& TargetDeviceServicesModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>("TargetDeviceServices");
103 Если (!Model.IsValid())
105   Записывает в Model значение MakeShared<ProjectLauncher::FModel>(TargetDeviceServicesModule.GetDeviceProxyManager(), LauncherServicesModule.CreateLauncher(), LauncherServicesModule.GetProfileManager() )
106   Вызывает Model->Init()
109 Объявляет — auto OnTabActivated = [this](TSharedRef<SDockTab>, ETabActivationCause Cause) { if (Cause == ETabActivationCause::UserClickedOnTab) { ILauncherProfilePtr Profile = Model->GetSelectedProfile(); if (Profile.IsValid()) { Profile->RefreshCustomWarningsAndErrors(); } } };
122 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) .OnTabActivated_Lambda(OnTabActivated) [ SNew(SProjectLauncher, Model.ToSharedRef()) ]
```

<a id="sym-156100"></a>

## FProjectLauncherModule::HandleSpawnTab::__anonaa54db050102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 110 · function

```
FProjectLauncherModule::HandleSpawnTab::__anonaa54db050102(TSharedRef<SDockTab>, ETabActivationCause Cause)
```

Лямбда AST · строки 110–119

```
109 Захват лямбды — [this]
111 Если (Cause == ETabActivationCause::UserClickedOnTab)
113   Объявляет — ILauncherProfilePtr Profile = Model->GetSelectedProfile();
114   Если (Profile.IsValid())
116     Вызывает Profile->RefreshCustomWarningsAndErrors()
```

<a id="sym-156101"></a>

## IMPLEMENT_MODULE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/ProjectLauncherModule.cpp, строка 134 · prototype

```
IMPLEMENT_MODULE(FProjectLauncherModule,ProjectLauncher)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-156102"></a>

## FProjectLauncherStyle::Initialize

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.cpp, строка 34 · function

```
void FProjectLauncherStyle::Initialize()
```

AST · строки 34–118

```
36 Если (StyleSet.IsValid())
38   Завершает вызов без значения
41 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("ProjectLauncherStyle") )
43 Вызывает StyleSet->SetParentStyleName("CoreStyle")
44 Вызывает StyleSet->SetContentRoot(IPluginManager::Get().FindPlugin("ProjectLauncher")->GetBaseDir() / TEXT("Resources"))
45 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
47 Вызывает StyleSet->Set("WhiteGroupBorder", new CORE_BOX_BRUSH(TEXT("Common/WhiteGroupBorder"), FMargin(4.0f/16.0f)))
49 Вызывает StyleSet->Set("SidePanelRightClose", new IMAGE_BRUSH_SVG(TEXT("SidePanelRightClose"), Icon16x16))
50 Вызывает StyleSet->Set("Icons.ClearLog", new IMAGE_BRUSH_SVG(TEXT("ClearLog"), Icon16x16))
52 Вызывает StyleSet->Set("BadgeOutlined.Error", new IMAGE_BRUSH_SVG(TEXT("BadgeOutlinedError_15"), Icon15x15))
53 Вызывает StyleSet->Set("BadgeOutlined.AllComplete", new IMAGE_BRUSH_SVG(TEXT("BadgeOutlinedSuccess_15-1"), Icon15x15))
54 Вызывает StyleSet->Set("BadgeOutlined.Success", new IMAGE_BRUSH_SVG(TEXT("BadgeOutlinedSuccess_15"), Icon15x15))
55 Вызывает StyleSet->Set("OuterCircle", new IMAGE_BRUSH_SVG(TEXT("outer_circle_white"), Icon36x36))
57 Вызывает StyleSet->Set("OuterCircle.Busy", new IMAGE_BRUSH(TEXT("outer_circle_busy_512px"), Icon512x512))
58 Вызывает StyleSet->Set("FullCircle", new IMAGE_BRUSH_SVG(TEXT("full_circle_white"), Icon36x36))
60 Объявляет — FButtonStyle HoverHintOnly = FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(CORE_BOX_BRUSH("../Editor/Slate/Common/ButtonHoverHint", FMargin(4.f/16.0f), FLinearColor(1.f,1.f,1.f,0.15f))) .SetPressed(CORE_BOX_BRUSH("../Editor/Slate/Common/ButtonHoverHint", FMargin(4.f/16.0f), FLinearColor(1.f,1.f,1.f,0.25f))) .SetNormalPadding(FMargin(0.f,0.f,0.f,1.f)) .SetPressedPadding(FMargin(0.f,1.f,0.f,0.f));
66 Вызывает StyleSet->Set( "HoverHintOnly", HoverHintOnly )
68 Записывает в ProgressBarStyle значение FSegmentedProgressBarStyle() .SetBusyColor(FLinearColor(FColor(0xFF0070E0))) .SetPendingColor(FLinearColor(FColor(0xFF1A1A1A))) .SetErrorColor(FLinearColor(FColor(0xFFEF3535))) .SetCompleteColor(FLinearColor(FColor(0xFF0070E0))) .SetCanceledColor(FLinearColor(FColor(0xFF383838))) .SetAllCompleteColor(FLinearColor(FColor(0xFF0070E0))) .SetFullCircleBrush(StyleSet->GetBrush("FullCircle")) .SetOuterCircleBrush(StyleSet->GetBrush("OuterCircle")) .SetOuterCircleBusyBrush(StyleSet->GetBrush("OuterCircle.Busy")) .SetBadgeSuccessBrush(StyleSet->GetBrush("BadgeOutlined.Success")) .SetBadgeErrorBrush(StyleSet->GetBrush("BadgeOutlined.Error")) .SetBadgeAllCompleteBrush(StyleSet->GetBrush("BadgeOutlined.AllComplete"))
82 Вызывает StyleSet->Set("Icons.DiffersFromDefault", new CORE_IMAGE_BRUSH_SVG( "../Editor/Slate/Starship/Common/ResetToDefault", Icon16x16) )
83 Вызывает StyleSet->Set("Icons.DeviceManager", new CORE_IMAGE_BRUSH_SVG( "../Editor/Slate/Starship/Common/DeviceManager", Icon16x16) )
84 Вызывает StyleSet->Set("Icons.Plugins", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Plugins", Icon16x16))
85 Вызывает StyleSet->Set("Icons.Extensions", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/EditorViewport/menu", Icon16x16))
87 Вызывает StyleSet->Set("Icons.Asset", new CORE_IMAGE_BRUSH( "../Editor/Slate/Icons/doc_16x", Icon16x16 ) )
88 Вызывает StyleSet->Set("Icons.WarningWithColor.Small", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/AlertTriangleSolid", Icon16x16, FStyleColors::Warning))
90 Вызывает StyleSet->Set( "PathPickerButton", new CORE_IMAGE_BRUSH( "Icons/ellipsis_12x", Icon12x12 ) )
91 Вызывает StyleSet->Set( "OverflowButton", new CORE_IMAGE_BRUSH_SVG("Starship/Common/ellipsis-vertical-narrow", FVector2f(6.f, 24.f)))
94 Вызывает StyleSet->Set("Icons.Task.Run", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Timecode", Icon16x16))
95 Вызывает StyleSet->Set("Icons.Task.Cleanup", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/GraphEditors/CleanUp", Icon16x16))
96 Вызывает StyleSet->Set("Icons.Task.Launch", new CORE_IMAGE_BRUSH_SVG("Starship/Common/ProjectLauncher", Icon16x16))
97 Вызывает StyleSet->Set("Icons.Task.Build", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Adjust", Icon16x16))
98 Вызывает StyleSet->Set("Icons.Task.Zen", new IMAGE_BRUSH_SVG("Zen_16", Icon16x16))
99 Вызывает StyleSet->Set("Icons.Task.Cook", new CORE_IMAGE_BRUSH_SVG( "../Editor/Slate/Starship/Common/CookContent", Icon16x16 ) )
100 Вызывает StyleSet->Set("Icons.Task.Deploy", new CORE_IMAGE_BRUSH_SVG( "../Editor/Slate/Starship/Common/DeviceManager", Icon16x16 ) )
101 Вызывает StyleSet->Set("Icons.Task.Archive", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/SaveCurrent", Icon16x16))
102 Вызывает StyleSet->Set("Icons.Task.Package", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/ProjectPackage", Icon16x16))
103 Вызывает StyleSet->Set("Icons.Task.TestAutomation", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Test", Icon16x16))
106 Вызывает StyleSet->Set("Profile.NoPlatform", new CORE_IMAGE_BRUSH_SVG("Starship/Launcher/PaperAirplane", Icon24x24))
107 Вызывает StyleSet->Set("Profile.NoPlatform.Large", new CORE_IMAGE_BRUSH_SVG("Starship/Launcher/PaperAirplane", Icon64x64))
109 Объявляет — const FTextBlockStyle NormalText = FAppStyle::GetWidgetStyle<FTextBlockStyle>("NormalText");
110 Объявляет — FTextBlockStyle BoldText = FTextBlockStyle(NormalText) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetHighlightColor(FLinearColor(0.3f, 0.3f, 0.3f)) .SetFont(DEFAULT_FONT("Bold", 10));
115 Вызывает StyleSet->Set("RichTextBlock.Bold", BoldText)
117 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-156103"></a>

## FProjectLauncherStyle::Shutdown

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.cpp, строка 123 · function

```
void FProjectLauncherStyle::Shutdown()
```

AST · строки 123–131

```
125 Если (StyleSet.IsValid())
127   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
128   Вызывает ensure( StyleSet.IsUnique() )
129   Вызывает StyleSet.Reset()
```

<a id="sym-156104"></a>

## FProjectLauncherStyle::Get

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.cpp, строка 133 · function

```
const ISlateStyle & FProjectLauncherStyle::Get()
```

Границы Ctags · строки 133–136

```
135 Возвращает *(StyleSet.Get())
```

<a id="sym-156105"></a>

## FProjectLauncherStyle::GetStyleSetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.cpp, строка 138 · function

```
const FName & FProjectLauncherStyle::GetStyleSetName()
```

Возвращает результат StyleSet->GetStyleSetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–141

```
140 Возвращает StyleSet->GetStyleSetName()
```

<a id="sym-156106"></a>

## FProjectLauncherStyle::GetBrushForTask

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.cpp, строка 145 · function

```
const FSlateBrush * FProjectLauncherStyle::GetBrushForTask(ILauncherTaskPtr Task)
```

AST · строки 145–193

```
147 Если (Task.IsValid())
149   Объявляет — FString TaskName = Task->GetName();
150   Если (TaskName.Contains(TEXT("Cooking in the editor")))
152     Возвращает GetBrush("Icons.Task.Run")
154   Иначе
154     Если (TaskName.Contains(TEXT("Post Launch")))
156       Возвращает GetBrush("Icons.Task.Cleanup")
158     Иначе
158       Если (TaskName.Contains(TEXT("Launch")))
160         Возвращает GetBrush("Icons.Task.Launch")
162       Иначе
162         Если (TaskName.Contains(TEXT("Build")))
164           Возвращает GetBrush("Icons.Task.Build")
166         Иначе
166           Если (TaskName.Contains(TEXT("Snapshot")))
168             Возвращает GetBrush("Icons.Task.Zen")
170           Иначе
170             Если (TaskName.Contains(TEXT("Cook")))
172               Возвращает GetBrush("Icons.Task.Cook")
174             Иначе
174               Если (TaskName.Contains(TEXT("Deploy")))
176                 Возвращает GetBrush("Icons.Task.Deploy")
178               Иначе
178                 Если (TaskName.Contains(TEXT("Archive")))
180                   Возвращает GetBrush("Icons.Task.Archive")
182                 Иначе
182                   Если (TaskName.Contains(TEXT("Run")))
184                     Возвращает GetBrush("Icons.Task.Run")
186                   Иначе
186                     Если (TaskName.Contains(TEXT("Automated Testing")))
188                       Возвращает GetBrush("Icons.Task.TestAutomation")
192 Возвращает GetBrush("Icons.Task.Package")
```

<a id="sym-156107"></a>

## FProjectLauncherStyle::GetProfileBrushForPlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.cpp, строка 196 · function

```
const FSlateBrush * FProjectLauncherStyle::GetProfileBrushForPlatform(const PlatformInfo::FTargetPlatformInfo * PlatformInfo,EPlatformIconSize IconSize)
```

AST · строки 196–211

```
198 Если (PlatformInfo != nullptr)
200   Возвращает FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(IconSize))
203 Если (IconSize == EPlatformIconSize::Normal)
205   Возвращает GetBrush("Profile.NoPlatform")
207 Иначе
209   Возвращает GetBrush("Profile.NoPlatform.Large")
```

<a id="sym-156108"></a>

## FProjectLauncherStyle::GetProfileBrushForPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.cpp, строка 213 · function

```
const FSlateBrush * FProjectLauncherStyle::GetProfileBrushForPlatforms(TArray<const PlatformInfo::FTargetPlatformInfo * > PlatformInfos,EPlatformIconSize IconSize)
```

AST · строки 213–224

```
215 Если (PlatformInfos.Num() == 0)
217   Возвращает GetProfileBrushForPlatform(nullptr, IconSize)
219 Иначе
222   Возвращает GetProfileBrushForPlatform(PlatformInfos[0], IconSize)
```

<a id="sym-156109"></a>

## FProjectLauncherStyle::Initialize

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 18 · prototype

```
void FProjectLauncherStyle::Initialize()
```

[Разбор связанной реализации](symbols-0157.md#sym-156102)

<a id="sym-156110"></a>

## FProjectLauncherStyle::Shutdown

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 19 · prototype

```
void FProjectLauncherStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0157.md#sym-156103)

<a id="sym-156111"></a>

## FProjectLauncherStyle::Get

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 21 · prototype

```
const ISlateStyle & FProjectLauncherStyle::Get()
```

[Разбор связанной реализации](symbols-0157.md#sym-156104)

<a id="sym-156112"></a>

## FProjectLauncherStyle::GetStyleSetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 22 · prototype

```
const FName & FProjectLauncherStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0157.md#sym-156105)

<a id="sym-156113"></a>

## FProjectLauncherStyle::GetBrush

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 23 · function

```
const FSlateBrush * FProjectLauncherStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-156114"></a>

## FProjectLauncherStyle::GetBrushForTask

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 28 · prototype

```
const FSlateBrush * FProjectLauncherStyle::GetBrushForTask(ILauncherTaskPtr Task)
```

[Разбор связанной реализации](symbols-0157.md#sym-156106)

<a id="sym-156115"></a>

## FProjectLauncherStyle::GetProfileBrushForPlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 29 · prototype

```
const FSlateBrush * FProjectLauncherStyle::GetProfileBrushForPlatform(const PlatformInfo::FTargetPlatformInfo * PlatformInfo,EPlatformIconSize IconSize)
```

[Разбор связанной реализации](symbols-0157.md#sym-156107)

<a id="sym-156116"></a>

## FProjectLauncherStyle::GetProfileBrushForPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 30 · prototype

```
const FSlateBrush * FProjectLauncherStyle::GetProfileBrushForPlatforms(TArray<const PlatformInfo::FTargetPlatformInfo * > PlatformInfos,EPlatformIconSize IconSize)
```

[Разбор связанной реализации](symbols-0157.md#sym-156108)

<a id="sym-156117"></a>

## FProjectLauncherStyle::GetProgressBarStyle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Styling/ProjectLauncherStyle.h, строка 32 · function

```
const FSegmentedProgressBarStyle & FProjectLauncherStyle::GetProgressBarStyle()
```

Границы Ctags · строки 32–35

```
34 Возвращает ProgressBarStyle
```

<a id="sym-156118"></a>

## ProjectLauncher::CmdLineUtils::IsParameterGroup

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 11 · function

```
bool ProjectLauncher::CmdLineUtils::IsParameterGroup(const FString & InCmdLine,const FString & InParameter)
```

AST · строки 11–26

```
14 Объявляет — FString ParsedParameter = InParameter;
15 Объявляет — FString ParamKey, ParamValue;
16 Если (InParameter.Split(TEXT("="), &ParamKey, &ParamValue))
18   Обновляет ParamKey операцией += с TEXT("=")
19   Если (FParse::Value(*InParameter, *ParamKey, ParamValue, false))
21     Записывает в ParsedParameter значение ParamKey + ParamValue
25 Возвращает (ParsedParameter.TrimStartAndEnd() != InParameter.TrimStartAndEnd())
```

<a id="sym-156119"></a>

## ProjectLauncher::CmdLineUtils::TryRemoveParameterGroup

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 29 · function

```
bool ProjectLauncher::CmdLineUtils::TryRemoveParameterGroup(FString & InOutCmdLine,const FString & InParameter)
```

AST · строки 29–46

```
31 Если (!IsParameterGroup(InOutCmdLine, InParameter))
33   Возвращает false
37 Объявляет — const TCHAR* Ptr = InParameter.GetCharArray().GetData();
38 Объявляет — FString SubParameter = FParse::Token(Ptr, false);
39 Цикл с условием — while (!SubParameter.IsEmpty())
41   Вызывает RemoveParameter(InOutCmdLine, SubParameter)
42   Записывает в SubParameter значение FParse::Token(Ptr, false)
45 Возвращает true
```

<a id="sym-156120"></a>

## ProjectLauncher::CmdLineUtils::GetParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 49 · function

```
FString ProjectLauncher::CmdLineUtils::GetParameterValue(const FString & InCmdLine,const FString & InParameter)
```

AST · строки 49–72

```
51 Объявляет — FString CommandLine = InCmdLine;
54 Объявляет — FString ParamValue;
55 Если (FParse::Value(*CommandLine, *InParameter, ParamValue, false))
57   Возвращает ParamValue
61 Объявляет — FString ParamKey;
62 Если (InParameter.Split(TEXT("="), &ParamKey, &ParamValue))
64   Обновляет ParamKey операцией += с TEXT("=")
65   Если (FParse::Value(*CommandLine, *ParamKey, ParamValue, false))
67     Возвращает ParamValue
71 Возвращает FString()
```

<a id="sym-156121"></a>

## ProjectLauncher::CmdLineUtils::UpdateParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 75 · function

```
bool ProjectLauncher::CmdLineUtils::UpdateParameterValue(FString & InOutCmdLine,const FString & InParameter,const FString & NewValue)
```

AST · строки 75–89

```
77 Объявляет — FString ParamKey, ParamValue;
78 Если (InParameter.Split(TEXT("="), &ParamKey, &ParamValue))
80   Вызывает RemoveParameter(InOutCmdLine, InParameter)
82   Объявляет — FString NewParameter = ParamKey + "=" + NewValue;
83   Вызывает AddParameter(InOutCmdLine, NewParameter)
84   Возвращает true
87 Возвращает false
```

<a id="sym-156122"></a>

## ProjectLauncher::CmdLineUtils::GetFinalParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 92 · function

```
FString ProjectLauncher::CmdLineUtils::GetFinalParameter(const FString & InCmdLine,const FString & InParameter)
```

AST · строки 92–120

```
94 Объявляет — FString CommandLine = InCmdLine;
97 Объявляет — FString ParamName, ParamValue;
98 Объявляет — bool bParameterHasValue = InParameter.Split(TEXT("="), &ParamName, &ParamValue);
99 Если (!bParameterHasValue)
101   Записывает в ParamName значение InParameter
105 Объявляет — FString ParamKey = ParamName + TEXT("=");
106 Если (FParse::Value(*CommandLine, *ParamKey, ParamValue, false))
108   Возвращает ParamKey + ParamValue
112 Объявляет — FString Param = ParamName;
113 Если (Param.RemoveFromStart(TEXT("-")) && FParse::Param(*CommandLine, *Param))
115   Возвращает ParamName
119 Возвращает InParameter
```

<a id="sym-156123"></a>

## ProjectLauncher::CmdLineUtils::AddParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 123 · function

```
void ProjectLauncher::CmdLineUtils::AddParameter(FString & InOutCmdLine,const FString & InParameter)
```

AST · строки 123–127

```
125 Объявляет — FString CommandLine = InOutCmdLine + TEXT(" ") + InParameter;
126 Записывает в InOutCmdLine значение CommandLine
```

<a id="sym-156124"></a>

## ProjectLauncher::CmdLineUtils::RemoveParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 130 · function

```
bool ProjectLauncher::CmdLineUtils::RemoveParameter(FString & InOutCmdLine,const FString & InParameter)
```

AST · строки 130–164

```
132 Если (TryRemoveParameterGroup(InOutCmdLine, InParameter))
134   Возвращает true
137 Объявляет — FString Parameter = GetFinalParameter(InOutCmdLine, InParameter);
138 Объявляет — FString CommandLine = InOutCmdLine;
141 Объявляет — FString ParameterWithSpace = TEXT(" ") + Parameter;
142 Если (CommandLine.ReplaceInline(*ParameterWithSpace, TEXT(""), ESearchCase::IgnoreCase) > 0)
144   Записывает в InOutCmdLine значение CommandLine
145   Возвращает true
149 Записывает в ParameterWithSpace значение Parameter + TEXT(" ")
150 Если (CommandLine.ReplaceInline(*ParameterWithSpace, TEXT(""), ESearchCase::IgnoreCase) > 0)
152   Записывает в InOutCmdLine значение CommandLine
153   Возвращает true
157 Если (CommandLine.ReplaceInline(*Parameter, TEXT(""), ESearchCase::IgnoreCase) > 0)
159   Записывает в InOutCmdLine значение CommandLine
160   Возвращает true
163 Возвращает false
```

<a id="sym-156125"></a>

## ProjectLauncher::CmdLineUtils::IsParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 167 · function

```
bool ProjectLauncher::CmdLineUtils::IsParameterUsed(const FString & InCmdLine,const FString & InParameter)
```

AST · строки 167–171

```
169 Объявляет — FString Parameter = GetFinalParameter(InCmdLine, InParameter);
170 Возвращает InCmdLine.Contains(Parameter, ESearchCase::IgnoreCase)
```

<a id="sym-156126"></a>

## ProjectLauncher::CmdLineUtils::SetParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Utils/LauncherCmdLineUtils.cpp, строка 174 · function

```
void ProjectLauncher::CmdLineUtils::SetParameterUsed(FString & InOutCmdLine,const FString & InParameter,bool bUsed)
```

AST · строки 174–188

```
176 Объявляет — bool bIsUsed = IsParameterUsed(InOutCmdLine, InParameter);
177 Если (bIsUsed != bUsed)
179   Если (bIsUsed)
181     Вызывает RemoveParameter(InOutCmdLine, InParameter)
183   Иначе
185     Вызывает AddParameter(InOutCmdLine, InParameter)
```

<a id="sym-156127"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::FLaunchLogTextLayoutMarshaller

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 13 · function

```
ProjectLauncher::FLaunchLogTextLayoutMarshaller::FLaunchLogTextLayoutMarshaller(const TSharedRef<ProjectLauncher::FModel> & InModel)
```

AST · строки 13–41

```
14 Инициализирует — : Model(InModel) , TextLayout(nullptr)
17 Записывает в MessageStyle значение FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("MonospacedText")
19 Объявляет — static const FSlateColor DisplayColors[] = { FSlateColor(FColorList::White), FSlateColor(FColorList::Green), FSlateColor(FColorList::Magenta), FSlateColor(FColorList::Cyan), FSlateColor(FColorList::LimeGreen), FSlateColor(FColorList::NeonPink), FSlateColor(FColorList::NeonBlue), };
30 Перебор — for (const FSlateColor& DisplayColor : DisplayColors)
32   Объявляет — FTextBlockStyle& DisplayStyle = DisplayStyles.Add_GetRef(MessageStyle);
33   Записывает в DisplayStyle.ColorAndOpacity значение DisplayColor
36 Записывает в WarningStyle значение MessageStyle
37 Записывает в WarningStyle.ColorAndOpacity значение FSlateColor(FColor::Yellow)
39 Записывает в ErrorStyle значение MessageStyle
40 Записывает в ErrorStyle.ColorAndOpacity значение FSlateColor(FColor::Red)
```

<a id="sym-156128"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 44 · function

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

AST · строки 44–49

```
46 Записывает в DisplayStyleIndex значение 0
47 Записывает в TextLayout значение &TargetTextLayout
48 Вызывает FlushPendingLogMessages()
```

<a id="sym-156129"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 52 · function

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

Передаёт управление SourceTextLayout.GetAsText с аргументами TargetString. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает SourceTextLayout.GetAsText(TargetString)
```

<a id="sym-156130"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::MakeDirty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 58 · function

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::MakeDirty()
```

AST · строки 58–62

```
60 Вызывает FBaseTextLayoutMarshaller::MakeDirty()
61 Записывает в NumFilteredMessages значение 0
```

<a id="sym-156131"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::AddPendingLogMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 65 · function

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::AddPendingLogMessage(TSharedPtr<FLaunchLogMessage> Message)
```

Передаёт управление PendingMessages.Enqueue с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает PendingMessages.Enqueue(Message)
```

<a id="sym-156132"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::RefreshAllLogMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 71 · function

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::RefreshAllLogMessages()
```

AST · строки 71–80

```
73 Вызывает MakeDirty()
74 Записывает в DisplayStyleIndex значение 0
76 Перебор — for (TSharedPtr<FLaunchLogMessage> Message : Model->LaunchLogMessages)
78   Вызывает PendingMessages.Enqueue(Message)
```

<a id="sym-156133"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 83 · function

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilter(ELogFilter InLogFilter)
```

AST · строки 83–87

```
85 Записывает в LogFilter значение InLogFilter
86 Вызывает RefreshAllLogMessages()
```

<a id="sym-156134"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilterString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 90 · function

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilterString(const FString & InLogFilterString)
```

AST · строки 90–94

```
92 Записывает в LogFilterString значение InLogFilterString
93 Вызывает RefreshAllLogMessages()
```

<a id="sym-156135"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::FlushPendingLogMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 97 · function

```
bool ProjectLauncher::FLaunchLogTextLayoutMarshaller::FlushPendingLogMessages()
```

AST · строки 97–131

```
99 Объявляет — bool bRefreshLog = false;
101 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
103 Объявляет — TSharedPtr<FLaunchLogMessage> Message;
104 Цикл с условием — while (PendingMessages.Dequeue(Message))
106   Если (LogFilter == ELogFilter::Errors && Message->Verbosity != ELogVerbosity::Error && Message->Verbosity != ELogVerbosity::Fatal)
108     Переходит к следующей итерации — continue;
110   Иначе
110     Если (LogFilter == ELogFilter::WarningsAndErrors && Message->Verbosity != ELogVerbosity::Warning && Message->Verbosity != ELogVerbosity::Error && Message->Verbosity != ELogVerbosity::Fatal)
112       Переходит к следующей итерации — continue;
114     Иначе
114       Если (!LogFilterString.IsEmpty() && !Message->Message->Contains(LogFilterString))
116         Переходит к следующей итерации — continue;
119   Операция — NumFilteredMessages++
120   Вызывает LinesToAdd.Emplace(MoveTemp(Message->Message), GetRun(Message))
122   Записывает в bRefreshLog значение true
125 Если (bRefreshLog)
127   Вызывает TextLayout->AddLines(LinesToAdd)
130 Возвращает bRefreshLog
```

<a id="sym-156136"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 134 · function

```
TArray<TSharedRef<IRun>> ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetRun(TSharedPtr<FLaunchLogMessage> Message)
```

AST · строки 134–168

```
136 Объявляет — TArray<TSharedRef<IRun>> Runs;
138 Если (Message->Verbosity == ELogVerbosity::Display)
142   Объявляет — const TCHAR* CommandLinePtr = Message->Message->GetCharArray().GetData();
144   Объявляет — FTextRange Range(0,0);
145   Цикл с условием — while(ParseUATCommand(CommandLinePtr, Range))
147     Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), Message->Message, DisplayStyles[DisplayStyleIndex], Range))
148     Записывает в DisplayStyleIndex значение (DisplayStyleIndex+1) % DisplayStyles.Num()
151 Иначе
153   Объявляет — const FTextBlockStyle* TextStyle = &MessageStyle;
155   Если (Message->Verbosity == ELogVerbosity::Warning)
157     Записывает в TextStyle значение &WarningStyle
159   Иначе
159     Если (Message->Verbosity == ELogVerbosity::Error || Message->Verbosity == ELogVerbosity::Fatal)
161       Записывает в TextStyle значение &ErrorStyle
164   Вызывает Runs.Add(FSlateTextRun::Create(FRunInfo(), Message->Message, *TextStyle))
167 Возвращает MoveTemp(Runs)
```

<a id="sym-156137"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::ParseUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.cpp, строка 170 · function

```
bool ProjectLauncher::FLaunchLogTextLayoutMarshaller::ParseUATCommand(const TCHAR * & CommandLinePtr,FTextRange & TextRange) const
```

AST · строки 170–197

```
172 Объявляет — const TCHAR* StartCommandLinePtr = CommandLinePtr;
174 Объявляет — const TCHAR* KnownPrefix = TEXT("Parsing command line: ");
175 Объявляет — const int32 KnownPrefixLength = FCString::Strlen(KnownPrefix);
176 Если (FCString::Strnicmp(CommandLinePtr, KnownPrefix, KnownPrefixLength) == 0)
178   Обновляет CommandLinePtr операцией += с KnownPrefixLength
181 Объявляет — const TCHAR* PrevCommandLinePtr = nullptr;
182 Объявляет — FString Token;
183 Цикл с условием — while (CommandLinePtr != nullptr && *CommandLinePtr != TEXT('\0') && FParse::Token(CommandLinePtr, Token, false))
185   Если (PrevCommandLinePtr != nullptr && !Token.StartsWith(TEXT("-")))
187     Записывает в CommandLinePtr значение PrevCommandLinePtr
188     Выходит из ближайшего цикла или switch — break;
191   Записывает в PrevCommandLinePtr значение CommandLinePtr
194 Записывает в TextRange.BeginIndex значение TextRange.EndIndex
195 Записывает в TextRange.EndIndex значение TextRange.BeginIndex + (CommandLinePtr - StartCommandLinePtr)
196 Возвращает TextRange.EndIndex > TextRange.BeginIndex
```

<a id="sym-156138"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::FLaunchLogTextLayoutMarshaller

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 31 · prototype

```
ProjectLauncher::FLaunchLogTextLayoutMarshaller::FLaunchLogTextLayoutMarshaller(const TSharedRef<ProjectLauncher::FModel> & InModel)
```

[Разбор связанной реализации](symbols-0157.md#sym-156127)

<a id="sym-156139"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 32 · prototype

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

[Разбор связанной реализации](symbols-0157.md#sym-156128)

<a id="sym-156140"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 33 · prototype

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

[Разбор связанной реализации](symbols-0157.md#sym-156129)

<a id="sym-156141"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::MakeDirty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 34 · prototype

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::MakeDirty()
```

[Разбор связанной реализации](symbols-0157.md#sym-156130)

<a id="sym-156142"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetFilter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 36 · function

```
ELogFilter ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetFilter() const
```

AST · строки 36–36

```
36 Возвращает LogFilter
```

<a id="sym-156143"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 37 · prototype

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilter(ELogFilter InLogFilter)
```

[Разбор связанной реализации](symbols-0157.md#sym-156133)

<a id="sym-156144"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetFilterString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 39 · function

```
FString ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetFilterString() const
```

AST · строки 39–39

```
39 Возвращает LogFilterString
```

<a id="sym-156145"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilterString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 40 · prototype

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::SetFilterString(const FString & InLogFilterString)
```

[Разбор связанной реализации](symbols-0157.md#sym-156134)

<a id="sym-156146"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::AddPendingLogMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 42 · prototype

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::AddPendingLogMessage(TSharedPtr<FLaunchLogMessage> Message)
```

[Разбор связанной реализации](symbols-0157.md#sym-156131)

<a id="sym-156147"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::FlushPendingLogMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 43 · prototype

```
bool ProjectLauncher::FLaunchLogTextLayoutMarshaller::FlushPendingLogMessages()
```

[Разбор связанной реализации](symbols-0157.md#sym-156135)

<a id="sym-156148"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::RefreshAllLogMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 45 · prototype

```
void ProjectLauncher::FLaunchLogTextLayoutMarshaller::RefreshAllLogMessages()
```

[Разбор связанной реализации](symbols-0157.md#sym-156132)

<a id="sym-156149"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetNumFilteredMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 46 · function

```
int32 ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetNumFilteredMessages() const
```

AST · строки 46–46

```
46 Возвращает NumFilteredMessages
```

<a id="sym-156150"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 48 · prototype

```
TArray<TSharedRef<class IRun>> ProjectLauncher::FLaunchLogTextLayoutMarshaller::GetRun(TSharedPtr<FLaunchLogMessage> Message)
```

[Разбор связанной реализации](symbols-0157.md#sym-156136)

<a id="sym-156151"></a>

## ProjectLauncher::FLaunchLogTextLayoutMarshaller::ParseUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/CustomLaunchOutputLogMarshaller.h, строка 49 · prototype

```
bool ProjectLauncher::FLaunchLogTextLayoutMarshaller::ParseUATCommand(const TCHAR * & CommandLinePtr,FTextRange & TextRange) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156137)

<a id="sym-156152"></a>

## SCustomLaunchLaunchPanel::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 26 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchLaunchPanel::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

AST с фрагментами · строки 26–337

```
28 Записывает в Model значение InModel
29 Записывает в OnCloseClicked значение InArgs._OnCloseClicked
30 Записывает в OnRerunClicked значение InArgs._OnRerunClicked
32 Записывает в LaunchLogTextMarshaller значение MakeShared<ProjectLauncher::FLaunchLogTextLayoutMarshaller>(InModel)
33 Записывает в OutputLog значение SNew(SCustomLaunchOutputLog, InModel, LaunchLogTextMarshaller.ToSharedRef())
35 Операция — ChildSlot [ SNew(SVerticalBox) // top banner +SVerticalBox::Slot() .AutoHeight() .Padding(8) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) .Padding(16) [ SNew(SVerticalBox) // profile details & control buttons +SVerticalBox::Slot() .Padding(0) [ SNew(SHorizontalBox) // profile icon +SHorizontalBox::Slot() .AutoWidth() .Padding(4,0) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(44,44)) .Image( this, &SCustomLaunchLaunchPanel::GetProfileImage ) ] // profile details +SHorizontalBox::Slot() .AutoWidth() .Padding(4) .VAlign(VAlign_Center) [ SNew(SVerticalBox) // profile name +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetProfileName ) ] // profile description +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetProfileDescription ) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] // spacer +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] // control buttons +SHorizontalBox::Slot() .Padding(4,0,0,0) .AutoWidth() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) // cancel button +SHorizontalBox::Slot() .Padding(FMargin(4,0,0,0)) [ SNew(SButton) .OnClicked( this, &SCustomLaunchLaunchPanel::OnCancelButtonClicked ) .Visibility_Lambda( [this]() { return !IsIdle() ? EVisibility::Visible : EVisibility::Collapsed; } ) .IsEnabled_Lambda( [this]() { return IsBuilding(); } ) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .ContentPadding(4) ] // retry button +SHorizontalBox::Slot() .Padding(FMargin(4,0,0,0)) [ SNew(SButton) .OnClicked( this, &SCustomLaunchLaunchPanel::OnRetryButtonClicked ) .Visibility_Lambda( [this]() { return IsIdle() ? EVisibility::Visible : EVisibility::Collapsed; } ) .Text(LOCTEXT("RetryButtonLabel", "Retry")) .ContentPadding(4) ] // done button +SHorizontalBox::Slot() .Padding(FMargin(4,0,0,0)) [ SNew(SButton) .OnClicked( this, &SCustomLaunchLaunchPanel::OnDoneButtonClicked ) .Visibility_Lambda( [this]() { return IsIdle() ? EVisibility::Visible : EVisibility::Collapsed; } ) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .Text(LOCTEXT("DoneButtonLabel", "Done")) .ContentPadding(4) ] ] ] #if 0 // overall progress bar (only per-task granulatity) +SVerticalBox::Slot() .Padding(0,16) .AutoHeight() [ SNew(SProgressBar) .Percent(this, &SCustomLaunchLaunchPanel::GetProgressPercent) ] #else // experimental subway progress bar +SVerticalBox::Slot() .Padding(0,16) .AutoHeight() [ SAssignNew(SubwayProgressBar, SSegmentedProgressBar) .Style(FProjectLauncherStyle::GetProgressBarStyle()) ] #endif // progress description +SVerticalBox::Slot() .Padding(0) .AutoHeight() [ SNew(SGridPanel) .FillColumn(2, 1.0f) // project name +SGridPanel::Slot(0,0) .Padding(0,2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,6,0) [ SNew(STextBlock) .Text(LOCTEXT("ProjectLabel", "Project")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetProfileProjectName ) ] ] // configuration +SGridPanel::Slot(1,0) .Padding(32,2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,6,0) [ SNew(STextBlock) .Text(LOCTEXT("ConfigurationLabel", "Configuration")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetProfileConfigurationName ) ] ] // task progress +SGridPanel::Slot(2,0) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(0,0,6,0) [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetCurrentTaskDescription ) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetProgressDescription ) ] ] // target name +SGridPanel::Slot(0,1) .Padding(0,2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,6,0) [ SNew(STextBlock) .Text(LOCTEXT("TargetLabel", "Target")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetProfileTargetName ) ] ] // content scheme +SGridPanel::Slot(1,1) .Padding(32,2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,6,0) [ SNew(STextBlock) .Text(LOCTEXT("ContentLabel", "Content")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetProfileContentSchemeName ) ] ] // overall build duration +SGridPanel::Slot(2,1) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text( this, &SCustomLaunchLaunchPanel::GetTotalDurationDescription ) ] ] ] ] // output log +SVerticalBox::Slot() .AutoHeight() .Padding(0,4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) [ SNew(SHorizontalBox) // output log title +SHorizontalBox::Slot() .FillWidth(1) .Padding(4,2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OutputLogAreaTitle", "Output Log")) ] // filter button +SHorizontalBox::Slot() .AutoWidth() .Padding(4,2) .VAlign(VAlign_Center) [ OutputLog->CreateFilterWidget() ] ] ] // main output log +SVerticalBox::Slot() .FillHeight(1) [ OutputLog.ToSharedRef() ] ]
```

<a id="sym-156153"></a>

## SCustomLaunchLaunchPanel::Construct::__anonca2b9b900102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 116 · function

```
SCustomLaunchLaunchPanel::Construct::__anonca2b9b900102()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Возвращает !IsIdle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-156154"></a>

## SCustomLaunchLaunchPanel::Construct::__anonca2b9b900202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 117 · function

```
SCustomLaunchLaunchPanel::Construct::__anonca2b9b900202()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает IsBuilding()
```

<a id="sym-156155"></a>

## SCustomLaunchLaunchPanel::Construct::__anonca2b9b900302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 128 · function

```
SCustomLaunchLaunchPanel::Construct::__anonca2b9b900302()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [this]
128 Возвращает IsIdle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-156156"></a>

## SCustomLaunchLaunchPanel::Construct::__anonca2b9b900402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 139 · function

```
SCustomLaunchLaunchPanel::Construct::__anonca2b9b900402()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Возвращает IsIdle() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-156157"></a>

## SCustomLaunchLaunchPanel::SetLauncherWorker

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 342 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchLaunchPanel::SetLauncherWorker(const ILauncherWorkerRef & Worker)
```

AST · строки 342–364

```
344 Записывает в LauncherWorker значение Worker
346 Вызывает Worker->GetTasks(TaskList)
348 Если (SubwayProgressBar.IsValid())
350   Вызывает SubwayProgressBar->ClearChildren()
351   Перебор — for (ILauncherTaskPtr Task : TaskList)
353     Вызывает SubwayProgressBar->AddSlot() .Image(FProjectLauncherStyle::GetBrushForTask(Task)) .State(this, &SCustomLaunchLaunchPanel::GetSegmentedProgressBarState, Task) .ToolTipText(FText::FromString(Task->GetDesc()))
361 Вызывает OutputLog->RefreshLog()
363 Вызывает Worker->OnOutputReceived().AddRaw(this, &SCustomLaunchLaunchPanel::HandleOutputReceived)
```

<a id="sym-156158"></a>

## SCustomLaunchLaunchPanel::ClearLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 366 · function

```
void SCustomLaunchLaunchPanel::ClearLog()
```

AST · строки 366–371

```
368 Вызывает Model->ClearLogMessages()
369 Вызывает LaunchLogTextMarshaller->RefreshAllLogMessages()
370 Вызывает OutputLog->RefreshLog()
```

<a id="sym-156159"></a>

## SCustomLaunchLaunchPanel::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 374 · function

```
void SCustomLaunchLaunchPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 374–380

```
376 Если (LaunchLogTextMarshaller->FlushPendingLogMessages())
378   Вызывает OutputLog->RequestForceScroll(true)
```

<a id="sym-156160"></a>

## SCustomLaunchLaunchPanel::HandleOutputReceived

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 383 · function

```
void SCustomLaunchLaunchPanel::HandleOutputReceived(const FString & InMessage)
```

AST · строки 383–408

```
385 Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::Log;
387 Если (InMessage.StartsWith(TEXT("Parsing command line:"), ESearchCase::CaseSensitive))
389   Записывает в Verbosity значение ELogVerbosity::Display
391 Иначе
391   Если ( InMessage.Contains(TEXT("Fatal error"), ESearchCase::IgnoreCase) )
393     Записывает в Verbosity значение ELogVerbosity::Fatal
395   Иначе
395     Если ( InMessage.Contains(TEXT("Error:"), ESearchCase::IgnoreCase) || InMessage.StartsWith(TEXT("Result: Failed "), ESearchCase::IgnoreCase ) )
397       Записывает в Verbosity значение ELogVerbosity::Error
399     Иначе
399       Если ( InMessage.Contains(TEXT("Warning:"), ESearchCase::IgnoreCase) )
401         Записывает в Verbosity значение ELogVerbosity::Warning
406 Объявляет — TSharedPtr<ProjectLauncher::FLaunchLogMessage> Message = Model->AddLogMessage(InMessage, Verbosity);
407 Вызывает LaunchLogTextMarshaller->AddPendingLogMessage(Message)
```

<a id="sym-156161"></a>

## SCustomLaunchLaunchPanel::IsBuilding

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 411 · function

```
bool SCustomLaunchLaunchPanel::IsBuilding() const
```

AST · строки 411–420

```
413 Объявляет — ILauncherWorkerPtr LauncherWorkerPtr = LauncherWorker.Pin();
414 Если (LauncherWorkerPtr != nullptr)
416   Возвращает LauncherWorkerPtr->GetStatus() == ELauncherWorkerStatus::Busy
419 Возвращает false
```

<a id="sym-156162"></a>

## SCustomLaunchLaunchPanel::IsIdle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 422 · function

```
bool SCustomLaunchLaunchPanel::IsIdle() const
```

AST · строки 422–431

```
424 Объявляет — ILauncherWorkerPtr LauncherWorkerPtr = LauncherWorker.Pin();
425 Если (LauncherWorkerPtr != nullptr)
427   Возвращает LauncherWorkerPtr->GetStatus() == ELauncherWorkerStatus::Canceled || LauncherWorkerPtr->GetStatus() == ELauncherWorkerStatus::Completed
430 Возвращает false
```

<a id="sym-156163"></a>

## SCustomLaunchLaunchPanel::GetProfileImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 433 · function

```
const FSlateBrush * SCustomLaunchLaunchPanel::GetProfileImage() const
```

AST · строки 433–444

```
435 Объявляет — ILauncherProfilePtr LauncherProfile = GetLauncherProfile();
436 Если (LauncherProfile != nullptr)
439   Объявляет — TArray<const PlatformInfo::FTargetPlatformInfo*> PlatformInfos = Model->GetPlatformInfosForAllCommands(LauncherProfile);
440   Возвращает FProjectLauncherStyle::GetProfileBrushForPlatforms(PlatformInfos, EPlatformIconSize::Large)
443 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-156164"></a>

## SCustomLaunchLaunchPanel::GetProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 447 · function

```
FText SCustomLaunchLaunchPanel::GetProfileName() const
```

AST · строки 447–456

```
449 Объявляет — ILauncherProfilePtr LauncherProfile = GetLauncherProfile();
450 Если (LauncherProfile != nullptr)
452   Возвращает FText::FromString(LauncherProfile->GetName())
455 Возвращает FText::GetEmpty()
```

<a id="sym-156165"></a>

## SCustomLaunchLaunchPanel::GetProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 459 · function

```
FText SCustomLaunchLaunchPanel::GetProfileDescription() const
```

AST · строки 459–479

```
461 Объявляет — ILauncherProfilePtr LauncherProfile = GetLauncherProfile();
462 Если (LauncherProfile != nullptr)
464   Если (Model->IsBasicLaunchProfile(LauncherProfile))
466     Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = Model->GetDeviceProxy(Model->GetBasicLaunchProfile()->GetFirstBuildCookRun().ToSharedRef());
467     Если (DeviceProxy.IsValid())
469       Возвращает FText::FromString(DeviceProxy->GetName())
472   Иначе
474     Возвращает FText::FromString(LauncherProfile->GetDescription())
478 Возвращает FText::GetEmpty()
```

<a id="sym-156166"></a>

## SCustomLaunchLaunchPanel::GetProfileProjectName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 482 · function

```
FText SCustomLaunchLaunchPanel::GetProfileProjectName() const
```

AST · строки 482–491

```
484 Объявляет — ILauncherProfilePtr LauncherProfile = GetLauncherProfile();
485 Если (LauncherProfile != nullptr)
487   Возвращает FText::FromString(LauncherProfile->GetProjectName())
490 Возвращает FText::GetEmpty()
```

<a id="sym-156167"></a>

## SCustomLaunchLaunchPanel::GetProfileConfigurationName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 492 · function

```
FText SCustomLaunchLaunchPanel::GetProfileConfigurationName() const
```

AST · строки 492–501

```
494 Объявляет — ILauncherProfilePtr LauncherProfile = GetLauncherProfile();
495 Если (LauncherProfile != nullptr && LauncherProfile->GetFirstBuildCookRun().IsValid())
497   Возвращает EBuildConfigurations::ToText(LauncherProfile->GetFirstBuildCookRun()->GetBuildConfiguration())
500 Возвращает FText::GetEmpty()
```

<a id="sym-156168"></a>

## SCustomLaunchLaunchPanel::GetProfileTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 502 · function

```
FText SCustomLaunchLaunchPanel::GetProfileTargetName() const
```

AST · строки 502–519

```
504 Объявляет — ILauncherProfilePtr LauncherProfile = GetLauncherProfile();
505 Если (LauncherProfile != nullptr && LauncherProfile->GetFirstBuildCookRun().IsValid())
507   Объявляет — TArray<FString> BuildTargets = LauncherProfile->GetFirstBuildCookRun()->GetBuildTargets();
508   Если (BuildTargets.Num() == 0 || BuildTargets.Contains(FString()))
510     Возвращает LOCTEXT("DefaultTargetName", "Target Default")
512   Иначе
514     Возвращает FText::FromString(FString::Join(BuildTargets, TEXT(", ")))
518 Возвращает FText::GetEmpty()
```

<a id="sym-156169"></a>

## SCustomLaunchLaunchPanel::GetProfileContentSchemeName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 522 · function

```
FText SCustomLaunchLaunchPanel::GetProfileContentSchemeName() const
```

AST · строки 522–548

```
524 Объявляет — ILauncherProfilePtr LauncherProfile = GetLauncherProfile();
525 Если (LauncherProfile != nullptr)
527   Если (Model->IsAdvancedProfile(LauncherProfile.ToSharedRef()))
529     Возвращает LOCTEXT("AdvancedProfileInfo", "Advanced/Legacy Profile")
531   Иначе
531     Если (LauncherProfile->GetBuildCookRunCommands().Num() > 1)
533       Возвращает LOCTEXT("MultipleContentSchemeLabel", "Multiple")
535     Иначе
535       Если (LauncherProfile->GetFirstBuildCookRun().IsValid())
537         Объявляет — ProjectLauncher::EContentScheme ContentScheme = Model->DetermineProfileContentScheme(LauncherProfile->GetFirstBuildCookRun().ToSharedRef());
538         Возвращает ProjectLauncher::GetContentSchemeDisplayName(ContentScheme)
540       Иначе
540         Если (LauncherProfile->GetUATCommands().Num() > 0)
542           Возвращает LOCTEXT("NoBuildCookRunsLabel", "Custom Profile")
547 Возвращает FText::GetEmpty()
```

<a id="sym-156170"></a>

## SCustomLaunchLaunchPanel::GetCurrentTaskDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 551 · function

```
FText SCustomLaunchLaunchPanel::GetCurrentTaskDescription() const
```

AST · строки 551–574

```
553 Если (TaskList.Num() > 0 && LauncherWorker.IsValid())
555   Если (TaskList.Last()->GetStatus() == ELauncherTaskStatus::Completed)
557     Возвращает LOCTEXT("TaskStatusAllCompleted", "Completed All Tasks")
560   Объявляет — ILauncherTaskPtr LatestLauncherTask = TaskList[0];
561   Перебор — for (const ILauncherTaskPtr& LauncherTask : TaskList)
563     Если (LauncherTask->GetStatus() == ELauncherTaskStatus::Canceled || LauncherTask->GetStatus() == ELauncherTaskStatus::Pending)
565       Выходит из ближайшего цикла или switch — break;
567     Записывает в LatestLauncherTask значение LauncherTask
570   Возвращает FText::FromString(LatestLauncherTask->GetDesc())
573 Возвращает FText::GetEmpty()
```

<a id="sym-156171"></a>

## SCustomLaunchLaunchPanel::GetTotalDurationDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 576 · function

```
FText SCustomLaunchLaunchPanel::GetTotalDurationDescription() const
```

AST · строки 576–590

```
578 Если (TaskList.Num() > 0 && LauncherWorker.IsValid())
580   Объявляет — FTimespan Duration;
581   Перебор — for (const ILauncherTaskPtr& LauncherTask : TaskList)
583     Обновляет Duration операцией += с LauncherTask->GetDuration()
586   Возвращает FText::AsTimespan(Duration)
589 Возвращает FText::GetEmpty()
```

<a id="sym-156172"></a>

## SCustomLaunchLaunchPanel::GetProgressDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 592 · function

```
FText SCustomLaunchLaunchPanel::GetProgressDescription() const
```

AST · строки 592–618

```
594 Если (TaskList.Num() > 0 && LauncherWorker.IsValid())
596   Объявляет — TOptional<float> ProgressPercent = GetProgressPercent();
598   Перебор — for (const ILauncherTaskPtr& LauncherTask : TaskList)
600     Если (LauncherTask->GetStatus() == ELauncherTaskStatus::Busy && ProgressPercent.IsSet())
602       Возвращает FText::AsPercent(ProgressPercent.GetValue())
604     Иначе
604       Если (LauncherTask->GetStatus() == ELauncherTaskStatus::Failed)
606         Возвращает LOCTEXT("TaskStatusFailed", "Failed")
610   Выбор ветви — switch (TaskList.Last()->GetStatus())
612     Ветка ELauncherTaskStatus::Canceled
612       Возвращает LOCTEXT("TaskStatusCanceled", "Canceled")
617 Возвращает FText::GetEmpty()
```

<a id="sym-156173"></a>

## SCustomLaunchLaunchPanel::GetProgressPercent

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 620 · function

```
TOptional<float> SCustomLaunchLaunchPanel::GetProgressPercent() const
```

AST · строки 620–638

```
622 Если (TaskList.Num() > 0 && LauncherWorker.IsValid())
624   Объявляет — int32 NumFinished = 0;
625   Цикл — for (int32 TaskIndex = 0; TaskIndex < TaskList.Num(); ++TaskIndex)
627     Если (TaskList[TaskIndex]->IsFinished())
629       Операция — ++NumFinished
633   Возвращает ((float)NumFinished / TaskList.Num())
636 Объявляет — TOptional<float> Result;
637 Возвращает Result
```

<a id="sym-156174"></a>

## SCustomLaunchLaunchPanel::GetSegmentedProgressBarState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 640 · function

```
SSegmentedProgressBar::EState SCustomLaunchLaunchPanel::GetSegmentedProgressBarState(ILauncherTaskPtr Task) const
```

AST · строки 640–655

```
642 Если (Task.IsValid())
644   Выбор ветви — switch (Task->GetStatus())
646     Ветка ELauncherTaskStatus::Busy
646       Возвращает SSegmentedProgressBar::EState::Pending
647     Ветка ELauncherTaskStatus::Canceled
647       Возвращает SSegmentedProgressBar::EState::Canceled
648     Ветка ELauncherTaskStatus::Completed
648       Возвращает SSegmentedProgressBar::EState::Completed
649     Ветка ELauncherTaskStatus::Failed
649       Возвращает SSegmentedProgressBar::EState::Failed
650     Ветка ELauncherTaskStatus::Pending
650       Возвращает SSegmentedProgressBar::EState::Pending
654 Возвращает SSegmentedProgressBar::EState::None
```

<a id="sym-156175"></a>

## SCustomLaunchLaunchPanel::OnCancelButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 657 · function

```
FReply SCustomLaunchLaunchPanel::OnCancelButtonClicked()
```

AST · строки 657–666

```
659 Объявляет — ILauncherWorkerPtr LauncherWorkerPtr = LauncherWorker.Pin();
660 Если (LauncherWorkerPtr != nullptr && LauncherWorkerPtr->GetStatus() == ELauncherWorkerStatus::Busy)
662   Вызывает LauncherWorkerPtr->Cancel()
665 Возвращает FReply::Handled()
```

<a id="sym-156176"></a>

## SCustomLaunchLaunchPanel::OnRetryButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 669 · function

```
FReply SCustomLaunchLaunchPanel::OnRetryButtonClicked()
```

AST · строки 669–677

```
671 Вызывает check(IsIdle())
672 Если (OnRerunClicked.IsBound())
674   Вызывает OnRerunClicked.Execute()
676 Возвращает FReply::Handled()
```

<a id="sym-156177"></a>

## SCustomLaunchLaunchPanel::OnDoneButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 680 · function

```
FReply SCustomLaunchLaunchPanel::OnDoneButtonClicked()
```

AST · строки 680–688

```
682 Вызывает check(IsIdle())
683 Если (OnCloseClicked.IsBound())
685   Вызывает OnCloseClicked.Execute()
687 Возвращает FReply::Handled()
```

<a id="sym-156178"></a>

## SCustomLaunchLaunchPanel::GetLauncherProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.cpp, строка 690 · function

```
ILauncherProfilePtr SCustomLaunchLaunchPanel::GetLauncherProfile() const
```

AST · строки 690–694

```
692 Объявляет — ILauncherWorkerPtr LauncherWorkerPtr = LauncherWorker.Pin();
693 Возвращает (LauncherWorkerPtr != nullptr) ? LauncherWorkerPtr->GetLauncherProfile() : nullptr
```

<a id="sym-156179"></a>

## SCustomLaunchLaunchPanel::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 24 · function

```
SCustomLaunchLaunchPanel::SLATE_BEGIN_ARGS(SCustomLaunchLaunchPanel)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-156180"></a>

## SCustomLaunchLaunchPanel::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 30 · prototype

```
void SCustomLaunchLaunchPanel::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-156181"></a>

## SCustomLaunchLaunchPanel::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 31 · prototype

```
void SCustomLaunchLaunchPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0157.md#sym-156159)

<a id="sym-156182"></a>

## SCustomLaunchLaunchPanel::SetLauncherWorker

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 34 · prototype

```
void SCustomLaunchLaunchPanel::SetLauncherWorker(const ILauncherWorkerRef & Worker)
```

Реализация для этой записи пока не установлена.

<a id="sym-156183"></a>

## SCustomLaunchLaunchPanel::ClearLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 35 · prototype

```
void SCustomLaunchLaunchPanel::ClearLog()
```

[Разбор связанной реализации](symbols-0157.md#sym-156158)

<a id="sym-156184"></a>

## SCustomLaunchLaunchPanel::IsBuilding

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 38 · prototype

```
bool SCustomLaunchLaunchPanel::IsBuilding() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156161)

<a id="sym-156185"></a>

## SCustomLaunchLaunchPanel::IsIdle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 39 · prototype

```
bool SCustomLaunchLaunchPanel::IsIdle() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156162)

<a id="sym-156186"></a>

## SCustomLaunchLaunchPanel::GetProfileImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 40 · prototype

```
const FSlateBrush * SCustomLaunchLaunchPanel::GetProfileImage() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156163)

<a id="sym-156187"></a>

## SCustomLaunchLaunchPanel::GetProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 41 · prototype

```
FText SCustomLaunchLaunchPanel::GetProfileName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156164)

<a id="sym-156188"></a>

## SCustomLaunchLaunchPanel::GetProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 42 · prototype

```
FText SCustomLaunchLaunchPanel::GetProfileDescription() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156165)

<a id="sym-156189"></a>

## SCustomLaunchLaunchPanel::GetProfileProjectName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 43 · prototype

```
FText SCustomLaunchLaunchPanel::GetProfileProjectName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156166)

<a id="sym-156190"></a>

## SCustomLaunchLaunchPanel::GetProfileConfigurationName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 44 · prototype

```
FText SCustomLaunchLaunchPanel::GetProfileConfigurationName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156167)

<a id="sym-156191"></a>

## SCustomLaunchLaunchPanel::GetProfileTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 45 · prototype

```
FText SCustomLaunchLaunchPanel::GetProfileTargetName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156168)

<a id="sym-156192"></a>

## SCustomLaunchLaunchPanel::GetProfileContentSchemeName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 46 · prototype

```
FText SCustomLaunchLaunchPanel::GetProfileContentSchemeName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156169)

<a id="sym-156193"></a>

## SCustomLaunchLaunchPanel::GetCurrentTaskDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 47 · prototype

```
FText SCustomLaunchLaunchPanel::GetCurrentTaskDescription() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156170)

<a id="sym-156194"></a>

## SCustomLaunchLaunchPanel::GetProgressDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 48 · prototype

```
FText SCustomLaunchLaunchPanel::GetProgressDescription() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156172)

<a id="sym-156195"></a>

## SCustomLaunchLaunchPanel::GetTotalDurationDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 49 · prototype

```
FText SCustomLaunchLaunchPanel::GetTotalDurationDescription() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156171)

<a id="sym-156196"></a>

## SCustomLaunchLaunchPanel::GetProgressPercent

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 50 · prototype

```
TOptional<float> SCustomLaunchLaunchPanel::GetProgressPercent() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156173)

<a id="sym-156197"></a>

## SCustomLaunchLaunchPanel::GetSegmentedProgressBarState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 51 · prototype

```
SSegmentedProgressBar::EState SCustomLaunchLaunchPanel::GetSegmentedProgressBarState(ILauncherTaskPtr Task) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156174)

<a id="sym-156198"></a>

## SCustomLaunchLaunchPanel::OnCancelButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 52 · prototype

```
FReply SCustomLaunchLaunchPanel::OnCancelButtonClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156175)

<a id="sym-156199"></a>

## SCustomLaunchLaunchPanel::OnRetryButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 53 · prototype

```
FReply SCustomLaunchLaunchPanel::OnRetryButtonClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156176)

<a id="sym-156200"></a>

## SCustomLaunchLaunchPanel::OnDoneButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 54 · prototype

```
FReply SCustomLaunchLaunchPanel::OnDoneButtonClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156177)

<a id="sym-156201"></a>

## SCustomLaunchLaunchPanel::GetLauncherProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 56 · prototype

```
ILauncherProfilePtr SCustomLaunchLaunchPanel::GetLauncherProfile() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156178)

<a id="sym-156202"></a>

## SCustomLaunchLaunchPanel::HandleOutputReceived

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchLaunchPanel.h, строка 58 · prototype

```
void SCustomLaunchLaunchPanel::HandleOutputReceived(const FString & InMessage)
```

[Разбор связанной реализации](symbols-0157.md#sym-156160)

<a id="sym-156203"></a>

## SCustomLaunchOutputLog::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 30 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchOutputLog::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel,const TSharedRef<ProjectLauncher::FLaunchLogTextLayoutMarshaller> & InLaunchLogTextMarshaller)
```

AST · строки 30–137

```
32 Записывает в Model значение InModel
33 Записывает в LaunchLogTextMarshaller значение InLaunchLogTextMarshaller
35 Записывает в LogMessageTextBox значение SNew(SMultiLineEditableTextBox) .Style(FAppStyle::Get(), "Log.TextBox") .Marshaller(LaunchLogTextMarshaller) .IsReadOnly(true) .AlwaysShowScrollbars(true) .AutoWrapText_Lambda( [this] () { return bWordWrap;} ) .OnVScrollBarUserScrolled(this, &SCustomLaunchOutputLog::OnUserScrolled) .ContextMenuExtender(this, &SCustomLaunchOutputLog::ExtendTextBoxMenu)
43 Операция — ;
45 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .Padding(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ LogMessageTextBox.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) [ SNew(SHorizontalBox) // padding +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] // copy button +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4,2) [ SAssignNew(CopyButton, SButton) .OnClicked(this, &SCustomLaunchOutputLog::OnCopyClicked) .IsEnabled_Lambda([InModel]() { return (InModel->GetNumLogMessages() > 0); } ) .ToolTipText(LOCTEXT("CopyButtonTip", "Copy entire log to the clipboard")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericCommands.Copy")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] // clear button +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4,2) [ SAssignNew(ClearButton, SButton) .OnClicked(this, &SCustomLaunchOutputLog::OnClearClicked) .IsEnabled_Lambda([InModel]() { return (InModel->GetNumLogMessages() > 0); } ) .ToolTipText(LOCTEXT("ClearButtonTip", "Clear all messages")) [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("Icons.ClearLog")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] // save button +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4,2) [ SAssignNew(SaveButton, SButton) .OnClicked(this, &SCustomLaunchOutputLog::OnSaveClicked) .Visibility( FDesktopPlatformModule::Get() != nullptr ? EVisibility::Visible : EVisibility::Collapsed ) .IsEnabled_Lambda([InModel]() { return (InModel->GetNumLogMessages() > 0); } ) .ToolTipText(LOCTEXT("SaveButtonTip", "Save log to file")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Save")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] ] ]
135 Записывает в bIsUserScrolled значение false
136 Вызывает RequestForceScroll()
```

<a id="sym-156204"></a>

## SCustomLaunchOutputLog::Construct::__anon5b51b6180102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 40 · function

```
SCustomLaunchOutputLog::Construct::__anon5b51b6180102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Возвращает bWordWrap
```

<a id="sym-156205"></a>

## SCustomLaunchOutputLog::Construct::__anon5b51b6180202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 86 · function

```
SCustomLaunchOutputLog::Construct::__anon5b51b6180202()
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [InModel]
86 Возвращает (InModel->GetNumLogMessages() > 0)
```

<a id="sym-156206"></a>

## SCustomLaunchOutputLog::Construct::__anon5b51b6180302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 104 · function

```
SCustomLaunchOutputLog::Construct::__anon5b51b6180302()
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [InModel]
104 Возвращает (InModel->GetNumLogMessages() > 0)
```

<a id="sym-156207"></a>

## SCustomLaunchOutputLog::Construct::__anon5b51b6180402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 123 · function

```
SCustomLaunchOutputLog::Construct::__anon5b51b6180402()
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [InModel]
123 Возвращает (InModel->GetNumLogMessages() > 0)
```

<a id="sym-156208"></a>

## SCustomLaunchOutputLog::CreateFilterWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 143 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchOutputLog::CreateFilterWidget()
```

AST · строки 143–192

```
145 Возвращает SNew(SHorizontalBox) .Visibility_Lambda( [this]() { return GetParentWidget()->GetVisibility(); } ) // search/filter box +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSearchBox) .OnTextChanged(this, &SCustomLaunchOutputLog::OnFilterTextChanged) .OnTextCommitted(this, &SCustomLaunchOutputLog::OnFilterTextCommitted) .HintText(LOCTEXT("FilterTextHint", "Text Filter")) .InitialText(CurrentFilterText) .MinDesiredWidth(128) .ToolTipText(LOCTEXT("FilterTextTip", "Only show lines that contain the specified search text") ) .DelayChangeNotificationsWhileTyping(true) ] // filter button +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("AddFilterToolTip", "Add an output log filter.")) .OnGetMenuContent(this, &SCustomLaunchOutputLog::MakeFilterMenu) .MenuPlacement(MenuPlacement_BelowRightAnchor) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("Filters", "Filters")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-156209"></a>

## SCustomLaunchOutputLog::CreateFilterWidget::__anon5b51b6180502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 146 · function

```
SCustomLaunchOutputLog::CreateFilterWidget::__anon5b51b6180502()
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [this]
146 Возвращает GetParentWidget()->GetVisibility()
```

<a id="sym-156210"></a>

## SCustomLaunchOutputLog::MakeFilterMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 197 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchOutputLog::MakeFilterMenu()
```

AST · строки 197–267

```
199 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
200 Объявляет — const bool bCloseSelfOnly = false;
201 Объявляет — const bool bSearchable = false;
202 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable );
204 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterAllLabel", "All Messages"), LOCTEXT("FilterAllTip", "Show all messages"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchOutputLog::OnFilterChanged, ProjectLauncher::ELogFilter::All), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this]() { return (LaunchLogTextMarshaller->GetFilter() == ProjectLauncher::ELogFilter::All) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
216 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterWarningsAndErrorsLabel", "Warnings & Errors"), LOCTEXT("FilterWarningsAndErrorsTip", "Show only warnings and errors"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchOutputLog::OnFilterChanged, ProjectLauncher::ELogFilter::WarningsAndErrors), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this]() { return (LaunchLogTextMarshaller->GetFilter() == ProjectLauncher::ELogFilter::WarningsAndErrors) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
228 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterErrorsLabel", "Errors"), LOCTEXT("FilterErrorsTip", "Show only errors"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchOutputLog::OnFilterChanged, ProjectLauncher::ELogFilter::Errors), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this]() { return (LaunchLogTextMarshaller->GetFilter() == ProjectLauncher::ELogFilter::Errors) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::RadioButton)
240 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SearchFiltersLogLabel", "Only Matching Lines"), LOCTEXT("SearchFiltersLogTip", "Only show log lines that match the text search filter"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchOutputLog::OnSearchBoxFiltersLogToggle ), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this]() { return bSearchBoxFiltersLog ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) ), NAME_None, EUserInterfaceActionType::Check)
252 Вызывает MenuBuilder.AddMenuSeparator()
254 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("WordWrapLabel", "Enable Word Wrapping"), LOCTEXT("WordWrapTip", "Split long log entries across multiple lines"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchOutputLog::OnWordWrapToggle ), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this]() { return bWordWrap ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) ), NAME_None, EUserInterfaceActionType::Check)
266 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156211"></a>

## SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 211 · function

```
SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180602()
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [this]
211 Возвращает (LaunchLogTextMarshaller->GetFilter() == ProjectLauncher::ELogFilter::All) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156212"></a>

## SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 223 · function

```
SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180702()
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [this]
223 Возвращает (LaunchLogTextMarshaller->GetFilter() == ProjectLauncher::ELogFilter::WarningsAndErrors) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156213"></a>

## SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 235 · function

```
SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180802()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [this]
235 Возвращает (LaunchLogTextMarshaller->GetFilter() == ProjectLauncher::ELogFilter::Errors) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156214"></a>

## SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 247 · function

```
SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180902()
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — [this]
247 Возвращает bSearchBoxFiltersLog ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156215"></a>

## SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 261 · function

```
SCustomLaunchOutputLog::MakeFilterMenu::__anon5b51b6180a02()
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this]
261 Возвращает bWordWrap ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156216"></a>

## SCustomLaunchOutputLog::ExtendTextBoxMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 270 · function

```
void SCustomLaunchOutputLog::ExtendTextBoxMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 270–298

```
272 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LogMenuSectionLabel", "Output Log"))
274 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearLogLabel", "Clear"), LOCTEXT("ClearLogTip", "Clears all log messages"), FSlateIcon(FProjectLauncherStyle::GetStyleSetName(), "Icons.ClearLog"), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchOutputLog::ClearLog ), FCanExecuteAction::CreateLambda([this]() { return Model->GetNumLogMessages() > 0; } ), FGetActionCheckState() ), NAME_None, EUserInterfaceActionType::Check)
287 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SageLogLabel", "Save As..."), LOCTEXT("SageLogTip", "Save log to file"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchOutputLog::SaveLog ), FCanExecuteAction::CreateLambda([this]() { return Model->GetNumLogMessages() > 0; } ), FGetActionCheckState() ))
297 Вызывает MenuBuilder.EndSection()
```

<a id="sym-156217"></a>

## SCustomLaunchOutputLog::ExtendTextBoxMenu::__anon5b51b6180b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 280 · function

```
SCustomLaunchOutputLog::ExtendTextBoxMenu::__anon5b51b6180b02()
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [this]
280 Возвращает Model->GetNumLogMessages() > 0
```

<a id="sym-156218"></a>

## SCustomLaunchOutputLog::ExtendTextBoxMenu::__anon5b51b6180c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 293 · function

```
SCustomLaunchOutputLog::ExtendTextBoxMenu::__anon5b51b6180c02()
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — [this]
293 Возвращает Model->GetNumLogMessages() > 0
```

<a id="sym-156219"></a>

## SCustomLaunchOutputLog::OnFilterTextChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 302 · function

```
void SCustomLaunchOutputLog::OnFilterTextChanged(const FText & FilterText)
```

AST · строки 302–317

```
304 Записывает в CurrentFilterText значение FilterText
307 Если (bSearchBoxFiltersLog)
309   Вызывает LogMessageTextBox->GoTo(FTextLocation(0))
310   Вызывает LaunchLogTextMarshaller->SetFilterString(FilterText.ToString())
311   Вызывает LogMessageTextBox->Refresh()
312   Вызывает RequestForceScroll()
316 Вызывает LogMessageTextBox->BeginSearch(FilterText)
```

<a id="sym-156220"></a>

## SCustomLaunchOutputLog::OnFilterTextCommitted

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 319 · function

```
void SCustomLaunchOutputLog::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

AST · строки 319–332

```
321 Объявляет — bool bFilterChanged = !InFilterText.EqualTo(CurrentFilterText);
322 Если (bFilterChanged)
324   Вызывает OnFilterTextChanged(InFilterText)
326 Иначе
326   Если (InCommitType == ETextCommit::OnEnter)
328     Объявляет — bool bReverse = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
329     Записывает в bIsUserScrolled значение true
330     Вызывает LogMessageTextBox->AdvanceSearch(bReverse)
```

<a id="sym-156221"></a>

## SCustomLaunchOutputLog::OnFilterChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 334 · function

```
void SCustomLaunchOutputLog::OnFilterChanged(ProjectLauncher::ELogFilter Filter)
```

AST · строки 334–340

```
336 Вызывает LogMessageTextBox->GoTo(FTextLocation(0))
337 Вызывает LaunchLogTextMarshaller->SetFilter(Filter)
338 Вызывает LogMessageTextBox->Refresh()
339 Вызывает RequestForceScroll()
```

<a id="sym-156222"></a>

## SCustomLaunchOutputLog::OnWordWrapToggle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 342 · function

```
void SCustomLaunchOutputLog::OnWordWrapToggle()
```

AST · строки 342–346

```
344 Записывает в bWordWrap значение !bWordWrap
345 Вызывает RequestForceScroll(true)
```

<a id="sym-156223"></a>

## SCustomLaunchOutputLog::OnSearchBoxFiltersLogToggle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 348 · function

```
void SCustomLaunchOutputLog::OnSearchBoxFiltersLogToggle()
```

AST · строки 348–360

```
350 Записывает в bSearchBoxFiltersLog значение !bSearchBoxFiltersLog
351 Если (!bSearchBoxFiltersLog)
353   Вызывает LaunchLogTextMarshaller->SetFilterString(FString())
355 Иначе
357   Вызывает LaunchLogTextMarshaller->SetFilterString(CurrentFilterText.ToString())
359 Вызывает RefreshLog()
```

<a id="sym-156224"></a>

## SCustomLaunchOutputLog::OnUserScrolled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 362 · function

```
void SCustomLaunchOutputLog::OnUserScrolled(float ScrollOffset)
```

AST · строки 362–365

```
364 Записывает в bIsUserScrolled значение ScrollOffset < 1.0 && !FMath::IsNearlyEqual(ScrollOffset, 1.0f)
```

<a id="sym-156225"></a>

## SCustomLaunchOutputLog::RefreshLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 369 · function

```
void SCustomLaunchOutputLog::RefreshLog()
```

AST · строки 369–375

```
371 Вызывает LogMessageTextBox->GoTo(FTextLocation(0))
372 Вызывает LaunchLogTextMarshaller->RefreshAllLogMessages()
373 Вызывает LogMessageTextBox->Refresh()
374 Вызывает RequestForceScroll()
```

<a id="sym-156226"></a>

## SCustomLaunchOutputLog::RequestForceScroll

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 377 · function

```
void SCustomLaunchOutputLog::RequestForceScroll(bool bIfUserHasNotScrolledUp)
```

AST · строки 377–386

```
379 Если (LaunchLogTextMarshaller->GetNumFilteredMessages() > 0 && !LogMessageTextBox->AnyTextSelected() && (!bIfUserHasNotScrolledUp || !bIsUserScrolled))
383   Вызывает LogMessageTextBox->ScrollTo(ETextLocation::EndOfDocument)
384   Записывает в bIsUserScrolled значение false
```

<a id="sym-156227"></a>

## SCustomLaunchOutputLog::OnSaveClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 391 · function

```
FReply SCustomLaunchOutputLog::OnSaveClicked()
```

AST · строки 391–395

```
393 Вызывает SaveLog()
394 Возвращает FReply::Handled()
```

<a id="sym-156228"></a>

## SCustomLaunchOutputLog::OnClearClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 399 · function

```
FReply SCustomLaunchOutputLog::OnClearClicked()
```

AST · строки 399–403

```
401 Вызывает ClearLog()
402 Возвращает FReply::Handled()
```

<a id="sym-156229"></a>

## SCustomLaunchOutputLog::OnCopyClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 407 · function

```
FReply SCustomLaunchOutputLog::OnCopyClicked()
```

AST · строки 407–411

```
409 Вызывает CopyLog()
410 Возвращает FReply::Handled()
```

<a id="sym-156230"></a>

## SCustomLaunchOutputLog::GetLogAsString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 414 · function

```
FString SCustomLaunchOutputLog::GetLogAsString(bool bSelectedLinesOnly) const
```

AST · строки 414–424

```
416 Если (bSelectedLinesOnly)
418   Возвращает LogMessageTextBox->GetSelectedText().ToString()
420 Иначе
422   Возвращает LogMessageTextBox->GetPlainText().ToString()
```

<a id="sym-156231"></a>

## SCustomLaunchOutputLog::ClearLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 429 · function

```
void SCustomLaunchOutputLog::ClearLog()
```

AST · строки 429–434

```
431 Вызывает Model->ClearLogMessages()
432 Вызывает RefreshLog()
433 Записывает в bIsUserScrolled значение false
```

<a id="sym-156232"></a>

## SCustomLaunchOutputLog::CopyLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 436 · function

```
void SCustomLaunchOutputLog::CopyLog()
```

AST · строки 436–443

```
438 Объявляет — FString LogText = GetLogAsString(false);
439 Если (!LogText.IsEmpty())
441   Вызывает FPlatformApplicationMisc::ClipboardCopy( *LogText )
```

<a id="sym-156233"></a>

## SCustomLaunchOutputLog::SaveLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.cpp, строка 447 · function

```
void SCustomLaunchOutputLog::SaveLog()
```

AST · строки 447–482

```
449 Объявляет — static FString LastSavePath;
452 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
453 Если (DesktopPlatform != nullptr)
455   Объявляет — TArray<FString> FileNames;
457   Если (DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("SaveLogDialogTitle", "Save Log As...").ToString(), *LastSavePath, TEXT("BuildCookRun.log"), TEXT("Log Files (*.log)|*.log"), EFileDialogFlags::None, FileNames))
466     Если (FileNames.Num() > 0)
468       Объявляет — FString FileName = FileNames[0];
469       Записывает в LastSavePath значение FPaths::GetPath(FileName)
470       Если (FPaths::GetExtension(FileName).IsEmpty())
472         Обновляет FileName операцией += с TEXT(".log")
475       Если (!FFileHelper::SaveStringToFile( GetLogAsString(false), *FileName))
477         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SaveLogDialogFail", "Failed to save the log"))
```

<a id="sym-156234"></a>

## SCustomLaunchOutputLog::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 19 · function

```
SCustomLaunchOutputLog::SLATE_BEGIN_ARGS(SCustomLaunchOutputLog)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-156235"></a>

## SCustomLaunchOutputLog::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 23 · prototype

```
void SCustomLaunchOutputLog::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel,const TSharedRef<ProjectLauncher::FLaunchLogTextLayoutMarshaller> & InLaunchLogTextMarshaller)
```

Реализация для этой записи пока не установлена.

<a id="sym-156236"></a>

## SCustomLaunchOutputLog::CopyLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 25 · prototype

```
void SCustomLaunchOutputLog::CopyLog()
```

[Разбор связанной реализации](symbols-0157.md#sym-156232)

<a id="sym-156237"></a>

## SCustomLaunchOutputLog::SaveLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 26 · prototype

```
void SCustomLaunchOutputLog::SaveLog()
```

[Разбор связанной реализации](symbols-0157.md#sym-156233)

<a id="sym-156238"></a>

## SCustomLaunchOutputLog::ClearLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 27 · prototype

```
void SCustomLaunchOutputLog::ClearLog()
```

[Разбор связанной реализации](symbols-0157.md#sym-156231)

<a id="sym-156239"></a>

## SCustomLaunchOutputLog::GetLogAsString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 28 · prototype

```
FString SCustomLaunchOutputLog::GetLogAsString(bool bSelectedLinesOnly=false) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156230)

<a id="sym-156240"></a>

## SCustomLaunchOutputLog::RefreshLog

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 30 · prototype

```
void SCustomLaunchOutputLog::RefreshLog()
```

[Разбор связанной реализации](symbols-0157.md#sym-156225)

<a id="sym-156241"></a>

## SCustomLaunchOutputLog::RequestForceScroll

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 32 · prototype

```
void SCustomLaunchOutputLog::RequestForceScroll(bool bIfUserHasNotScrolledUp=false)
```

[Разбор связанной реализации](symbols-0157.md#sym-156226)

<a id="sym-156242"></a>

## SCustomLaunchOutputLog::CreateFilterWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 34 · prototype

```
TSharedRef<SWidget> SCustomLaunchOutputLog::CreateFilterWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-156243"></a>

## SCustomLaunchOutputLog::MakeFilterMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 37 · prototype

```
TSharedRef<SWidget> SCustomLaunchOutputLog::MakeFilterMenu()
```

Реализация для этой записи пока не установлена.

<a id="sym-156244"></a>

## SCustomLaunchOutputLog::OnSaveClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 38 · prototype

```
FReply SCustomLaunchOutputLog::OnSaveClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156227)

<a id="sym-156245"></a>

## SCustomLaunchOutputLog::OnClearClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 39 · prototype

```
FReply SCustomLaunchOutputLog::OnClearClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156228)

<a id="sym-156246"></a>

## SCustomLaunchOutputLog::OnCopyClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 40 · prototype

```
FReply SCustomLaunchOutputLog::OnCopyClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156229)

<a id="sym-156247"></a>

## SCustomLaunchOutputLog::OnFilterTextChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 42 · prototype

```
void SCustomLaunchOutputLog::OnFilterTextChanged(const FText & FilterText)
```

[Разбор связанной реализации](symbols-0157.md#sym-156219)

<a id="sym-156248"></a>

## SCustomLaunchOutputLog::OnFilterTextCommitted

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 43 · prototype

```
void SCustomLaunchOutputLog::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0157.md#sym-156220)

<a id="sym-156249"></a>

## SCustomLaunchOutputLog::OnFilterChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 44 · prototype

```
void SCustomLaunchOutputLog::OnFilterChanged(ProjectLauncher::ELogFilter Filter)
```

[Разбор связанной реализации](symbols-0157.md#sym-156221)

<a id="sym-156250"></a>

## SCustomLaunchOutputLog::OnWordWrapToggle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 45 · prototype

```
void SCustomLaunchOutputLog::OnWordWrapToggle()
```

[Разбор связанной реализации](symbols-0157.md#sym-156222)

<a id="sym-156251"></a>

## SCustomLaunchOutputLog::OnSearchBoxFiltersLogToggle

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 46 · prototype

```
void SCustomLaunchOutputLog::OnSearchBoxFiltersLogToggle()
```

[Разбор связанной реализации](symbols-0157.md#sym-156223)

<a id="sym-156252"></a>

## SCustomLaunchOutputLog::OnUserScrolled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 47 · prototype

```
void SCustomLaunchOutputLog::OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0157.md#sym-156224)

<a id="sym-156253"></a>

## SCustomLaunchOutputLog::ExtendTextBoxMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Output/SCustomLaunchOutputLog.h, строка 48 · prototype

```
void SCustomLaunchOutputLog::ExtendTextBoxMenu(class FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-0157.md#sym-156216)

<a id="sym-156254"></a>

## ProjectLauncher::CreateTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 46 · prototype

```
TSharedRef<ILaunchProfileTreeBuilder> ProjectLauncher::CreateTreeBuilder(const ILauncherProfilePtr & InProfile,TSharedRef<ProjectLauncher::FModel> InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-156255"></a>

## FProfileSectionDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 52 · function

```
FProfileSectionDragDropOp::DRAG_DROP_OPERATOR_TYPE(FProfileSectionDragDropOp,FDragDropOperation)
```

Границы Ctags · строки 52–60

```
56 Объявляет — TSharedRef<FProfileSectionDragDropOp> Operation = MakeShared<FProfileSectionDragDropOp>();
57 Записывает в Operation->DraggedNode значение InDraggedNode
58 Вызывает Operation->Construct()
59 Возвращает Operation
```

<a id="sym-156256"></a>

## FProfileSectionDragDropOp::GetDraggeedNode

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 62 · function

```
ProjectLauncher::FLaunchProfileTreeNodePtr FProfileSectionDragDropOp::GetDraggeedNode() const
```

AST · строки 62–62

```
62 Возвращает DraggedNode
```

<a id="sym-156257"></a>

## FProfileSectionDragDropOp::GetDefaultDecorator

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 64 · function

```
TSharedPtr<SWidget> FProfileSectionDragDropOp::GetDefaultDecorator() const
```

AST · строки 64–76

```
66 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) .Padding(8, 8, 200, 8) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(DraggedNode->UATCommand->GetDescription())) .Font(FCoreStyle::Get().GetFontStyle("SmallFontBold")) ]
```

<a id="sym-156258"></a>

## SLaunchProfileCategoryTreeRow::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 88 · function

```
SLaunchProfileCategoryTreeRow::SLATE_BEGIN_ARGS(SLaunchProfileCategoryTreeRow)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-156259"></a>

## SLaunchProfileCategoryTreeRow::SLATE_END_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 89 · prototype

```
SLaunchProfileCategoryTreeRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-156260"></a>

## SLaunchProfileCategoryTreeRow::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 96 · function

```
void SLaunchProfileCategoryTreeRow::Construct(const FArguments & InArgs,ProjectLauncher::FLaunchProfileTreeNodePtr InTreeNode,SCustomLaunchCustomProfileEditor * InProfileEditor,bool bInIsPrimaryHeading,bool bInIsRootHeading,bool bPinned)
```

AST · строки 96–315

```
98 Записывает в TreeNode значение InTreeNode
99 Записывает в ProfileEditor значение InProfileEditor
100 Записывает в bIsPrimaryHeading значение bInIsPrimaryHeading
101 Записывает в bIsRootHeading значение bInIsRootHeading
103 Объявляет — auto GetErrorVisibility = [this]() { if (!IsItemExpanded()) { for (ProjectLauncher::FLaunchProfileTreeNodePtr ChildNode : TreeNode->Children) { if (ChildNode->Callbacks.Validation.HasError( TreeNode->GetTreeData()->Profile.ToSharedRef(), ChildNode->UATCommand )) { return EVisibility::Visible; } } } return EVisibility::Collapsed; };
119 Объявляет — auto GetErrorToolTipText = [this]() { TArray<FString> ErrorLines; for (ProjectLauncher::FLaunchProfileTreeNodePtr ChildNode : TreeNode->Children) { ChildNode->Callbacks.Validation.GetErrorText( TreeNode->GetTreeData()->Profile.ToSharedRef(), ChildNode->UATCommand, ErrorLines ); } FTextBuilder TextBuilder; for (const FString& ErrorLine : ErrorLines) { TextBuilder.AppendLine(FText::FromString(ErrorLine)); } return TextBuilder.ToText(); };
136 Объявляет — auto GetUATCommandEnabledCheckState = [this]() { if (TreeNode->UATCommand->IsEnabled()) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; };
146 Объявляет — auto SetUATCommandEnabledCheckState = [this](ECheckBoxState State) { TreeNode->UATCommand->SetEnabled( State == ECheckBoxState::Checked); ProfileEditor->TreeBuilder->OnPropertyChanged(); };
152 Объявляет — auto GetUATCommandDescription = [this]() { return FText::FromString(TreeNode->UATCommand->GetDescription()); };
157 Объявляет — auto SetUATCommandDescription = [this]( const FText& NewValue, ETextCommit::Type ) { TreeNode->UATCommand->SetDescription(NewValue.ToString()); ProfileEditor->TreeBuilder->OnPropertyChanged(); };
163 Объявляет — auto OnRenameUATCommandClicked = [this]() { ProfileEditor->BeginRenameUATCommand(TreeNode->UATCommand.ToSharedRef()); return FReply::Handled(); };
169 Объявляет — auto GetUATCommandBrush = [this]() { return ProfileEditor->GetIconForUATCommand(TreeNode->UATCommand.ToSharedRef()).GetIcon(); };
175 Объявляет — TSharedPtr<SHorizontalBox> HeaderBar;
176 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) .Padding(FMargin(0, bIsPrimaryHeading ? 8 : 0, 0, 1)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(bPinned ? "Brushes.Panel" : "Brushes.Header")) .Padding(8*TreeNode->Depth, 0, bPinned ? 8 : 0, 0) [ SNew(SBox) .MinDesiredHeight(26.0f) [ SAssignNew(HeaderBar, SHorizontalBox) // tree expander arrow +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .StyleSet( &FCoreStyle::Get() ) .Visibility( bPinned ? EVisibility::Hidden : EVisibility::Visible ) ] ] ] ] ]
207 Если (bIsPrimaryHeading && !bPinned)
210   Операция — HeaderBar->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4,0,0,0) .AutoWidth() [ SNew(SCheckBox) .IsEnabled_Lambda([this]() { return TreeNode->GetTreeData()->Profile->GetUATCommands().Num() > 1; }) .IsChecked_Lambda(GetUATCommandEnabledCheckState) .OnCheckStateChanged_Lambda(SetUATCommandEnabledCheckState) ]
224 Операция — HeaderBar->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0) .AutoWidth() [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("Icons.WarningWithColor.Small")) .Visibility_Lambda(GetErrorVisibility) .ToolTipText_Lambda(GetErrorToolTipText) ]
237 Если (bIsPrimaryHeading)
240   Операция — HeaderBar->AddSlot() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) .AutoWidth() [ SNew(SImage) .Image(GetUATCommandBrush()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
251   Объявляет — TSharedPtr<SInlineEditableTextBlock> RenameBox;
252   Операция — HeaderBar->AddSlot() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) .AutoWidth() [ SAssignNew(RenameBox,SInlineEditableTextBlock) .Text_Lambda(GetUATCommandDescription) .OnTextCommitted_Lambda(SetUATCommandDescription) .Font(FCoreStyle::Get().GetFontStyle("SmallFontBold")) ]
262   Вызывает ProfileEditor->UATCommandNameFields.Add(TreeNode->UATCommand, RenameBox)
264 Иначе
267   Операция — HeaderBar->AddSlot() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text(TreeNode->Name) .Font(FCoreStyle::Get().GetFontStyle("SmallFontBold")) ]
278 Если (bIsRootHeading && !bPinned)
281   Операция — HeaderBar->AddSlot() .FillWidth(1) [ SNew(SSpacer) ]
288   Операция — HeaderBar->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2, 0, 6, 0) .AutoWidth() [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HasDownArrow(false) .OnGetMenuContent( ProfileEditor, &SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenuWidget, TreeNode) .ButtonContent() [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("OverflowButton")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
307 Вызывает SLaunchProfileTreeRow::ConstructInternal( STableRow::FArguments() .OnDragDetected(this, &SLaunchProfileCategoryTreeRow::HandleDragDetected) .OnCanAcceptDrop(this, &SLaunchProfileCategoryTreeRow::HandleCanAcceptDrop) .OnAcceptDrop(this, &SLaunchProfileCategoryTreeRow::HandleAcceptDrop) .ShowSelection(false), ProfileEditor->GetTreeView() )
```

<a id="sym-156261"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 104 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0102()
```

Лямбда AST · строки 104–117

```
103 Захват лямбды — [this]
105 Если (!IsItemExpanded())
107   Перебор — for (ProjectLauncher::FLaunchProfileTreeNodePtr ChildNode : TreeNode->Children)
109     Если (ChildNode->Callbacks.Validation.HasError( TreeNode->GetTreeData()->Profile.ToSharedRef(), ChildNode->UATCommand ))
111       Возвращает EVisibility::Visible
116 Возвращает EVisibility::Collapsed
```

<a id="sym-156262"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 120 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0202()
```

Лямбда AST · строки 120–134

```
119 Захват лямбды — [this]
121 Объявляет — TArray<FString> ErrorLines;
122 Перебор — for (ProjectLauncher::FLaunchProfileTreeNodePtr ChildNode : TreeNode->Children)
124   Вызывает ChildNode->Callbacks.Validation.GetErrorText( TreeNode->GetTreeData()->Profile.ToSharedRef(), ChildNode->UATCommand, ErrorLines )
127 Объявляет — FTextBuilder TextBuilder;
128 Перебор — for (const FString& ErrorLine : ErrorLines)
130   Вызывает TextBuilder.AppendLine(FText::FromString(ErrorLine))
133 Возвращает TextBuilder.ToText()
```

<a id="sym-156263"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 137 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0302()
```

Лямбда AST · строки 137–144

```
136 Захват лямбды — [this]
138 Если (TreeNode->UATCommand->IsEnabled())
140   Возвращает ECheckBoxState::Checked
143 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-156264"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 147 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0402(ECheckBoxState State)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [this]
148 Вызывает TreeNode->UATCommand->SetEnabled( State == ECheckBoxState::Checked)
149 Вызывает ProfileEditor->TreeBuilder->OnPropertyChanged()
```

<a id="sym-156265"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 153 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0502()
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [this]
154 Возвращает FText::FromString(TreeNode->UATCommand->GetDescription())
```

<a id="sym-156266"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 158 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0602( const FText& NewValue, ETextCommit::Type )
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [this]
159 Вызывает TreeNode->UATCommand->SetDescription(NewValue.ToString())
160 Вызывает ProfileEditor->TreeBuilder->OnPropertyChanged()
```

<a id="sym-156267"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 164 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0702()
```

Лямбда AST · строки 164–167

```
163 Захват лямбды — [this]
165 Вызывает ProfileEditor->BeginRenameUATCommand(TreeNode->UATCommand.ToSharedRef())
166 Возвращает FReply::Handled()
```

<a id="sym-156268"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 170 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0802()
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Возвращает ProfileEditor->GetIconForUATCommand(TreeNode->UATCommand.ToSharedRef()).GetIcon()
```

<a id="sym-156269"></a>

## SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 217 · function

```
SLaunchProfileCategoryTreeRow::Construct::__anon684b9d2b0902()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [this]
217 Возвращает TreeNode->GetTreeData()->Profile->GetUATCommands().Num() > 1
```

<a id="sym-156270"></a>

## SLaunchProfileCategoryTreeRow::OnMouseButtonUp

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 317 · function

```
FReply SLaunchProfileCategoryTreeRow::OnMouseButtonUp(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 317–334

```
319 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && bIsRootHeading)
321   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
322   Вызывает ProfileEditor->MakeTreeNodeSubMenu(MenuBuilder, TreeNode)
324   Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
330   Возвращает FReply::Handled()
333 Возвращает SLaunchProfileTreeRow::OnMouseButtonUp(Geometry, MouseEvent)
```

<a id="sym-156271"></a>

## SLaunchProfileCategoryTreeRow::HandleDragDetected

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 336 · function

```
FReply SLaunchProfileCategoryTreeRow::HandleDragDetected(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

AST · строки 336–345

```
338 Если (bIsPrimaryHeading && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
340   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = FProfileSectionDragDropOp::New(TreeNode);
341   Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
344 Возвращает FReply::Unhandled()
```

<a id="sym-156272"></a>

## SLaunchProfileCategoryTreeRow::HandleCanAcceptDrop

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 347 · function

```
TOptional<EItemDropZone> SLaunchProfileCategoryTreeRow::HandleCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,ProjectLauncher::FLaunchProfileTreeNodePtr InTreeItem)
```

AST · строки 347–356

```
349 Объявляет — TSharedPtr<FProfileSectionDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FProfileSectionDragDropOp>();
350 Если (DragDropOp.IsValid() && bIsPrimaryHeading && InItemDropZone != EItemDropZone::OntoItem)
352   Возвращает TOptional<EItemDropZone>(InItemDropZone)
355 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-156273"></a>

## SLaunchProfileCategoryTreeRow::HandleAcceptDrop

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 359 · function

```
FReply SLaunchProfileCategoryTreeRow::HandleAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InItemDropZone,ProjectLauncher::FLaunchProfileTreeNodePtr InTreeItem)
```

AST · строки 359–369

```
361 Объявляет — TSharedPtr<FProfileSectionDragDropOp> DragDropOp = InDragDropEvent.GetOperationAs<FProfileSectionDragDropOp>();
362 Если (DragDropOp.IsValid())
364   Вызывает ProfileEditor->ReorderNodes(DragDropOp->GetDraggeedNode(), TreeNode, InItemDropZone)
365   Возвращает FReply::Handled()
368 Возвращает FReply::Unhandled()
```

<a id="sym-156274"></a>

## SLaunchProfileFullWidthTreeRow::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 376 · function

```
SLaunchProfileFullWidthTreeRow::SLATE_BEGIN_ARGS(SLaunchProfileFullWidthTreeRow)
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-156275"></a>

## SLaunchProfileFullWidthTreeRow::SLATE_END_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 377 · function

```
SLaunchProfileFullWidthTreeRow::SLATE_END_ARGS()
```

Границы Ctags · строки 377–406

```
381 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(0, 0, 1, 0)) [ SNew(SBorder) .BorderImage_Lambda( [this]() { return IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Header") : FAppStyle::Get().GetBrush("Brushes.Panel"); } ) .Padding(1) [ SNew(SBox) .Padding( FMargin(24*TreeNode->Depth, 1, 24, 1)) .VAlign(VAlign_Center) [ TreeNode->Widget.ToSharedRef() ] ] ] ]
401 Вызывает SLaunchProfileTreeRow::ConstructInternal( STableRow::FArguments() .ShowSelection(false), ProfileEditor->GetTreeView() )
```

<a id="sym-156276"></a>

## SLaunchProfileFullWidthTreeRow::SLATE_END_ARGS::__anon684b9d2b0a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 388 · function

```
SLaunchProfileFullWidthTreeRow::SLATE_END_ARGS::__anon684b9d2b0a02()
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [this]
388 Возвращает IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Header") : FAppStyle::Get().GetBrush("Brushes.Panel")
```

<a id="sym-156277"></a>

## SLaunchProfilePropertyTreeRow::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 413 · prototype

```
SLaunchProfilePropertyTreeRow::DECLARE_DELEGATE_OneParam(FOnSplitterResized,float)
```

Явное объявление · строки 413–413

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSplitterResized,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-156278"></a>

## SLaunchProfilePropertyTreeRow::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 416 · function

```
SLaunchProfilePropertyTreeRow::SLATE_BEGIN_ARGS(SLaunchProfilePropertyTreeRow)
```

AST · строки 416–416

```
416 Пустое тело функции.
```

<a id="sym-156279"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 417 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE(float,SplitterValue)
```

Границы Ctags · строки 417–606

```
424 Записывает в SplitterValue значение InArgs._SplitterValue
425 Записывает в OnSplitterResized значение InArgs._OnSplitterResized
428 Объявляет — TSharedRef<SWidget> OptionalResetToDefaultWidget = SNullWidget::NullWidget;
429 Если (TreeNode->Callbacks.IsDefault != nullptr && TreeNode->Callbacks.SetToDefault != nullptr)
431   Объявляет — auto IsVisible = [TreeNode]() { if (TreeNode->Callbacks.IsDefault()) { return false; } if (TreeNode->Callbacks.IsEnabled && !TreeNode->Callbacks.IsEnabled()) { return false; } return true; };
446   Объявляет — auto SetToDefault = [TreeNode]() { TreeNode->Callbacks.SetToDefault(); TreeNode->GetTreeData()->TreeBuilder->OnPropertyChanged(); return FReply::Handled(); };
453   Записывает в OptionalResetToDefaultWidget значение SNew(SButton) .ButtonStyle(FProjectLauncherStyle::Get(), "HoverHintOnly") .ToolTipText( LOCTEXT("ResetToDefaultToolTip", "Reset this property to its default value.") ) .Visibility_Lambda( [IsVisible]() { return IsVisible() ? EVisibility::Visible : EVisibility::Collapsed; } ) .OnClicked_Lambda(SetToDefault) .ContentPadding(0) [ SNew(SImage) .Image( FProjectLauncherStyle::Get().GetBrush("Icons.DiffersFromDefault") ) .DesiredSizeOverride(FVector2D(16,16)) .ColorAndOpacity( FSlateColor::UseForeground() ) ]
468 Объявляет — auto GetErrorVisibility = [TreeNode]() { if (TreeNode->Callbacks.Validation.HasError( TreeNode->GetTreeData()->Profile.ToSharedRef(), TreeNode->UATCommand )) { return EVisibility::Visible; } return EVisibility::Collapsed; };
478 Объявляет — auto GetErrorToolTipText = [TreeNode]() { TArray<FString> ErrorLines; TreeNode->Callbacks.Validation.GetErrorText( TreeNode->GetTreeData()->Profile.ToSharedRef(), TreeNode->UATCommand, ErrorLines ); FTextBuilder TextBuilder; for (const FString& ErrorLine : ErrorLines) { TextBuilder.AppendLine(FText::FromString(ErrorLine)); } return TextBuilder.ToText(); };
492 Объявляет — auto MakeSplitterSlot = [this]( TSharedRef<SWidget> SlotContent ) { return SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew( SBorder ) .BorderImage_Lambda( [this]() { return IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Header") : FAppStyle::Get().GetBrush("Brushes.Panel"); } ) .Padding(0) [ SlotContent ] ] ]; };
513 Объявляет — TSharedPtr<SHorizontalBox> PropertyNameBox;
516 Операция — this->ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(1.0) .HitDetectionSplitterHandleSize(5.0) .MinimumSlotHeight(26.0f) // property name +SSplitter::Slot() .Value_Lambda( [this]() { return 1.0f - SplitterValue.Get(); } ) .OnSlotResized_Lambda( [this](float NewPos) { OnSplitterResized.ExecuteIfBound(1.0f - FMath::Clamp(NewPos,0.0f, 1.0f)); } ) .MinSize(8) [ MakeSplitterSlot( SNew(SBox) .Padding( FMargin(8 + (16*TreeNode->Depth), 1, 4, 0)) .VAlign(VAlign_Top) [ SAssignNew(PropertyNameBox, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0,4) [ SNew(STextBlock) .Text(TreeNode->Name) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ] ) ] // property value +SSplitter::Slot() .Value_Lambda( [this](){ return SplitterValue.Get(); } ) .OnSlotResized_Lambda( [this](float NewPos) { OnSplitterResized.ExecuteIfBound(FMath::Clamp(NewPos,0.0f, 1.0f)); } ) .MinSize(32) [ MakeSplitterSlot( SNew(SBox) .Padding( FMargin(8, 1, 1, 1)) .VAlign(VAlign_Center) .IsEnabled_Lambda( [TreeNode]() { return TreeNode->Callbacks.IsEnabled ? TreeNode->Callbacks.IsEnabled() : true; } ) [ TreeNode->Widget.ToSharedRef() ] ) ] // reset to default button +SSplitter::Slot() .MinSize(24) .Resizable(false) .Value(0) [ MakeSplitterSlot( SNew(SBox) .Padding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ OptionalResetToDefaultWidget ] ) ] ]
585 Если (TreeNode->Callbacks.Validation.IsSet() )
587   Операция — PropertyNameBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 1, 0, 0) [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("Icons.WarningWithColor.Small")) .Visibility_Lambda(GetErrorVisibility) .ToolTipText_Lambda(GetErrorToolTipText) ]
601 Вызывает SLaunchProfileTreeRow::ConstructInternal( STableRow::FArguments() .ShowSelection(false), ProfileEditor->GetTreeView() )
```

<a id="sym-156280"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 432 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0b02()
```

Лямбда AST · строки 432–444

```
431 Захват лямбды — [TreeNode]
433 Если (TreeNode->Callbacks.IsDefault())
435   Возвращает false
438 Если (TreeNode->Callbacks.IsEnabled && !TreeNode->Callbacks.IsEnabled())
440   Возвращает false
443 Возвращает true
```

<a id="sym-156281"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 447 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0c02()
```

Лямбда AST · строки 447–451

```
446 Захват лямбды — [TreeNode]
448 Вызывает TreeNode->Callbacks.SetToDefault()
449 Вызывает TreeNode->GetTreeData()->TreeBuilder->OnPropertyChanged()
450 Возвращает FReply::Handled()
```

<a id="sym-156282"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 456 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0d02()
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — [IsVisible]
456 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-156283"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 469 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0e02()
```

Лямбда AST · строки 469–476

```
468 Захват лямбды — [TreeNode]
470 Если (TreeNode->Callbacks.Validation.HasError( TreeNode->GetTreeData()->Profile.ToSharedRef(), TreeNode->UATCommand ))
472   Возвращает EVisibility::Visible
475 Возвращает EVisibility::Collapsed
```

<a id="sym-156284"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 479 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b0f02()
```

Лямбда AST · строки 479–490

```
478 Захват лямбды — [TreeNode]
480 Объявляет — TArray<FString> ErrorLines;
481 Вызывает TreeNode->Callbacks.Validation.GetErrorText( TreeNode->GetTreeData()->Profile.ToSharedRef(), TreeNode->UATCommand, ErrorLines )
483 Объявляет — FTextBuilder TextBuilder;
484 Перебор — for (const FString& ErrorLine : ErrorLines)
486   Вызывает TextBuilder.AppendLine(FText::FromString(ErrorLine))
489 Возвращает TextBuilder.ToText()
```

<a id="sym-156285"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 493 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1002( TSharedRef<SWidget> SlotContent )
```

Лямбда AST · строки 493–511

```
492 Захват лямбды — [this]
494 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew( SBorder ) .BorderImage_Lambda( [this]() { return IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Header") : FAppStyle::Get().GetBrush("Brushes.Panel"); } ) .Padding(0) [ SlotContent ] ] ]
```

<a id="sym-156286"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1002::__anon684b9d2b1102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 504 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1002::__anon684b9d2b1102()
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — [this]
504 Возвращает IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Header") : FAppStyle::Get().GetBrush("Brushes.Panel")
```

<a id="sym-156287"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 526 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1202()
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [this]
526 Возвращает 1.0f - SplitterValue.Get()
```

<a id="sym-156288"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 527 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1302(float NewPos)
```

Лямбда AST · строки 527–527

```
527 Захват лямбды — [this]
527 Вызывает OnSplitterResized.ExecuteIfBound(1.0f - FMath::Clamp(NewPos,0.0f, 1.0f))
```

<a id="sym-156289"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 552 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1402()
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [this]
552 Возвращает SplitterValue.Get()
```

<a id="sym-156290"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 553 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1502(float NewPos)
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — [this]
553 Вызывает OnSplitterResized.ExecuteIfBound(FMath::Clamp(NewPos,0.0f, 1.0f))
```

<a id="sym-156291"></a>

## SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 560 · function

```
SLaunchProfilePropertyTreeRow::SLATE_ATTRIBUTE::__anon684b9d2b1602()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [TreeNode]
560 Возвращает TreeNode->Callbacks.IsEnabled ? TreeNode->Callbacks.IsEnabled() : true
```

<a id="sym-156292"></a>

## SCustomLaunchCustomProfileEditor::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 617 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchCustomProfileEditor::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

AST · строки 617–704

```
619 Записывает в Model значение InModel
621 Записывает в TreeBuilder значение ProjectLauncher::CreateTreeBuilder( nullptr, InModel )
623 Объявляет — auto GetErrorVisibility = [this]() { if (CurrentProfile.IsValid() && (!CurrentProfile->IsValidForLaunch() || CurrentProfile->GetAllCustomWarnings().Num() > 0)) { return EVisibility::Visible; } return EVisibility::Collapsed; };
633 Объявляет — auto GetErrorText = [this]() { return ProjectLauncher::GetProfileLaunchErrorMessage(CurrentProfile); };
640 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ChildWindow.Background")) .Padding(2) [ SNew(SVerticalBox) // main property tree +SVerticalBox::Slot() .FillHeight(1) .Padding(2) [ SAssignNew(TreeView, SLaunchProfileTreeView) .TreeItemsSource(&TreeBuilder->GetProfileTree()->Nodes) .SelectionMode( ESelectionMode::Single ) .OnGenerateRow( this, &SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode, false ) .OnGeneratePinnedRow( this, &SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode, true ) .OnGetChildren( this, &SCustomLaunchCustomProfileEditor::OnGetChildren) .HandleDirectionalNavigation(false) //.ShouldStackHierarchyHeaders(true) // keep headings at the top when scrolling (@todo: disabled as it causes scrolling judder - bug in STreeView) ] // error banner +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(2) [ SNew(SBorder) .Visibility_Lambda(GetErrorVisibility) .Padding(8) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) .DesiredSizeOverride(FVector2D(24,24)) ] +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4) [ SNew(STextBlock) .AutoWrapText(true) .Text_Lambda(GetErrorText) ] ] ] ] ]
```

<a id="sym-156293"></a>

## SCustomLaunchCustomProfileEditor::Construct::__anon684b9d2b1702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 624 · function

```
SCustomLaunchCustomProfileEditor::Construct::__anon684b9d2b1702()
```

Лямбда AST · строки 624–631

```
623 Захват лямбды — [this]
625 Если (CurrentProfile.IsValid() && (!CurrentProfile->IsValidForLaunch() || CurrentProfile->GetAllCustomWarnings().Num() > 0))
627   Возвращает EVisibility::Visible
630 Возвращает EVisibility::Collapsed
```

<a id="sym-156294"></a>

## SCustomLaunchCustomProfileEditor::Construct::__anon684b9d2b1802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 634 · function

```
SCustomLaunchCustomProfileEditor::Construct::__anon684b9d2b1802()
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [this]
635 Возвращает ProjectLauncher::GetProfileLaunchErrorMessage(CurrentProfile)
```

<a id="sym-156295"></a>

## SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 707 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

AST · строки 707–728

```
709 Если (TreeNode->Name.IsEmpty() && TreeNode->Widget.IsValid())
711   Возвращает SNew(SLaunchProfileFullWidthTreeRow, TreeNode, this) .IsEnabled_Lambda( [TreeNode]() { return TreeNode->Callbacks.IsEnabled ? TreeNode->Callbacks.IsEnabled() : true; } )
715 Иначе
715   Если (TreeNode->Widget.IsValid())
717     Возвращает SNew(SLaunchProfilePropertyTreeRow, TreeNode, this) .SplitterValue_Lambda( [this]() { return SplitterPos; } ) .OnSplitterResized_Lambda( [this](float NewPos) { SplitterPos = FMath::Clamp(NewPos, 0.0f, 1.0f); } )
722   Иначе
724     Объявляет — bool bIsPrimaryHeading = TreeNode->UATCommand.IsValid() && TreeBuilder->GetProfileTree()->UATCommandHeadings.Contains(TreeNode);
725     Объявляет — bool bIsRootHeading = TreeBuilder->GetProfileTree()->Nodes.Contains(TreeNode);
726     Возвращает SNew(SLaunchProfileCategoryTreeRow, TreeNode, this, bIsPrimaryHeading, bIsRootHeading, bPinned)
```

<a id="sym-156296"></a>

## SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode::__anon684b9d2b1902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 712 · function

```
SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode::__anon684b9d2b1902()
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — [TreeNode]
712 Возвращает TreeNode->Callbacks.IsEnabled ? TreeNode->Callbacks.IsEnabled() : true
```

<a id="sym-156297"></a>

## SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode::__anon684b9d2b1a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 718 · function

```
SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode::__anon684b9d2b1a02()
```

Лямбда AST · строки 718–718

```
718 Захват лямбды — [this]
718 Возвращает SplitterPos
```

<a id="sym-156298"></a>

## SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode::__anon684b9d2b1b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 719 · function

```
SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode::__anon684b9d2b1b02(float NewPos)
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — [this]
719 Записывает в SplitterPos значение FMath::Clamp(NewPos, 0.0f, 1.0f)
```

<a id="sym-156299"></a>

## SCustomLaunchCustomProfileEditor::ReorderNodes

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 730 · function

```
void SCustomLaunchCustomProfileEditor::ReorderNodes(ProjectLauncher::FLaunchProfileTreeNodePtr SourceNode,ProjectLauncher::FLaunchProfileTreeNodePtr TargetNode,EItemDropZone DropZone)
```

AST · строки 730–772

```
733 Если (SourceNode == TargetNode)
735   Завершает вызов без значения
738 Объявляет — TArray<ProjectLauncher::FLaunchProfileTreeNodePtr>& Nodes = TreeBuilder->GetProfileTree()->Nodes;
739 Если (!Nodes.Contains(SourceNode) || !Nodes.Contains(TargetNode))
741   Завершает вызов без значения
745 Вызывает Nodes.Remove(SourceNode)
746 Объявляет — int32 TargetIndex = Nodes.IndexOfByKey(TargetNode);
747 Если (DropZone != EItemDropZone::AboveItem)
749   Операция — TargetIndex++
751 Вызывает Nodes.Insert(SourceNode, TargetIndex)
755 Объявляет — int32 PrevSortOrder = INT32_MIN;
756 Перебор — for ( const ProjectLauncher::FLaunchProfileTreeNodePtr& Node : Nodes)
758   Если (Node->SortOrder <= PrevSortOrder && Node->SortOrder != INT32_MIN)
760     Записывает в Node->SortOrder значение PrevSortOrder+1
761     Если (Node->UATCommand.IsValid())
763       Вызывает Node->UATCommand->SetOrder(Node->SortOrder)
767   Записывает в PrevSortOrder значение Node->SortOrder
770 Вызывает TreeBuilder->OnPropertyChanged()
771 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-156300"></a>

## SCustomLaunchCustomProfileEditor::BeginRenameUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 774 · function

```
void SCustomLaunchCustomProfileEditor::BeginRenameUATCommand(const ILauncherProfileUATCommandRef & UATCommand) const
```

AST · строки 774–787

```
776 Объявляет — const TWeakPtr<SInlineEditableTextBlock>* RenameBoxPtr = UATCommandNameFields.Find(UATCommand.ToSharedPtr());
777 Если (RenameBoxPtr != nullptr)
779   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [RenameBox = (*RenameBoxPtr)] { if (RenameBox.IsValid()) { RenameBox.Pin()->EnterEditingMode(); } })
```

<a id="sym-156301"></a>

## SCustomLaunchCustomProfileEditor::BeginRenameUATCommand::__anon684b9d2b1c02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 780 · function

```
SCustomLaunchCustomProfileEditor::BeginRenameUATCommand::__anon684b9d2b1c02
```

Лямбда AST · строки 780–785

```
779 Захват лямбды — [RenameBox = (*RenameBoxPtr)]
781 Если (RenameBox.IsValid())
783   Вызывает RenameBox.Pin()->EnterEditingMode()
```

<a id="sym-156302"></a>

## SCustomLaunchCustomProfileEditor::IsHierarchyVisible

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 789 · function

```
bool SCustomLaunchCustomProfileEditor::IsHierarchyVisible(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode) const
```

AST · строки 789–819

```
792 Если (!TreeNode->Name.IsEmpty() && !TreeNode->Widget.IsValid() && TreeNode->Children.Num() == 0)
794   Возвращает false
798 Если (TreeNode->Callbacks.IsVisible.IsSet() && !TreeNode->Callbacks.IsVisible() )
800   Возвращает false
804 Если (TreeNode->Children.Num() == 0)
806   Возвращает true
810 Перебор — for ( const ProjectLauncher::FLaunchProfileTreeNodePtr& Child : TreeNode->Children)
812   Если (IsHierarchyVisible(Child))
814     Возвращает true
818 Возвращает false
```

<a id="sym-156303"></a>

## SCustomLaunchCustomProfileEditor::OnGetChildren

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 822 · function

```
void SCustomLaunchCustomProfileEditor::OnGetChildren(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode,TArray<ProjectLauncher::FLaunchProfileTreeNodePtr> & OutChildren)
```

AST · строки 822–831

```
824 Перебор — for ( const ProjectLauncher::FLaunchProfileTreeNodePtr& Child : TreeNode->Children)
826   Если (IsHierarchyVisible(Child))
828     Вызывает OutChildren.Add(Child)
```

<a id="sym-156304"></a>

## SCustomLaunchCustomProfileEditor::GetScrollDistance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 833 · function

```
FVector2D SCustomLaunchCustomProfileEditor::GetScrollDistance()
```

AST · строки 833–841

```
835 Если (!TreeView.IsValid() || !TreeBuilder.IsValid())
837   Возвращает FVector2D::ZeroVector
840 Возвращает TreeView->GetScrollDistance()
```

<a id="sym-156305"></a>

## SCustomLaunchCustomProfileEditor::GetScrollDistanceRemaining

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 843 · function

```
FVector2D SCustomLaunchCustomProfileEditor::GetScrollDistanceRemaining()
```

AST · строки 843–851

```
845 Если (!TreeView.IsValid() || !TreeBuilder.IsValid())
847   Возвращает FVector2D::ZeroVector
850 Возвращает TreeView->GetScrollDistanceRemaining()
```

<a id="sym-156306"></a>

## SCustomLaunchCustomProfileEditor::GetScrollWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 853 · function

```
TSharedRef<SWidget> SCustomLaunchCustomProfileEditor::GetScrollWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–856

```
855 Возвращает SharedThis(this)
```

<a id="sym-156307"></a>

## SCustomLaunchCustomProfileEditor::SetProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 859 · function

```
void SCustomLaunchCustomProfileEditor::SetProfile(const ILauncherProfilePtr & Profile)
```

AST · строки 859–891

```
862 Если (CurrentProfile.IsValid() && TreeBuilder.IsValid())
864   Объявляет — TSet<FString>& CollapsedState = CachedCollapsedNodes.Add(CurrentProfile);
865   Перебор — for ( TTuple<FString,ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : TreeBuilder->GetProfileTree()->HeadingNodes)
867     Вызывает CacheCollapsedRecursive(CollapsedState, Pair.Key, Pair.Value)
872 Записывает в CurrentProfile значение Profile
873 Записывает в TreeBuilder значение ProjectLauncher::CreateTreeBuilder( Profile, Model.ToSharedRef() )
874 Вызывает TreeView->SetTreeItemsSource( &TreeBuilder->GetProfileTree()->Nodes )
875 Вызывает TreeView->RequestTreeRefresh()
878 Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [this] { TSet<FString> CollapsedState; if (CachedCollapsedNodes.Contains(CurrentProfile)) { CollapsedState = CachedCollapsedNodes.FindAndRemoveChecked(CurrentProfile); } for ( TTuple<FString,ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : TreeBuilder->GetProfileTree()->HeadingNodes) { ApplyCollapsedRecusive(CollapsedState, Pair.Key, Pair.Value); } })
```

<a id="sym-156308"></a>

## SCustomLaunchCustomProfileEditor::SetProfile::__anon684b9d2b1d02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 879 · function

```
SCustomLaunchCustomProfileEditor::SetProfile::__anon684b9d2b1d02
```

Лямбда AST · строки 879–889

```
878 Захват лямбды — [this]
880 Объявляет — TSet<FString> CollapsedState;
881 Если (CachedCollapsedNodes.Contains(CurrentProfile))
883   Записывает в CollapsedState значение CachedCollapsedNodes.FindAndRemoveChecked(CurrentProfile)
885 Перебор — for ( TTuple<FString,ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : TreeBuilder->GetProfileTree()->HeadingNodes)
887   Вызывает ApplyCollapsedRecusive(CollapsedState, Pair.Key, Pair.Value)
```

<a id="sym-156309"></a>

## SCustomLaunchCustomProfileEditor::RebuildTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 893 · function

```
void SCustomLaunchCustomProfileEditor::RebuildTree()
```

AST · строки 893–916

```
895 Если (!CurrentProfile.IsValid() || !TreeView.IsValid())
897   Завершает вызов без значения
901 Объявляет — TSet<FString> CurrentlyCollapsed;
902 Перебор — for ( TTuple<FString,ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : TreeBuilder->GetProfileTree()->HeadingNodes)
904   Вызывает CacheCollapsedRecursive(CurrentlyCollapsed, Pair.Key, Pair.Value)
907 Вызывает TreeView->ClearRootItemsSource()
908 Вызывает TreeBuilder.Reset()
910 Записывает в TreeBuilder значение ProjectLauncher::CreateTreeBuilder( CurrentProfile, Model.ToSharedRef() )
911 Вызывает TreeView->SetTreeItemsSource( &TreeBuilder->GetProfileTree()->Nodes )
912 Вызывает TreeView->RequestTreeRefresh()
915 Записывает в PendingCollapseHeadings значение MoveTemp(CurrentlyCollapsed)
```

<a id="sym-156310"></a>

## SCustomLaunchCustomProfileEditor::CacheCollapsedRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 918 · function

```
void SCustomLaunchCustomProfileEditor::CacheCollapsedRecursive(TSet<FString> & Collapsed,const FString & NodeName,ProjectLauncher::FLaunchProfileTreeNodePtr Node) const
```

AST · строки 918–931

```
920 Если (TreeView->IsItemExpanded(Node))
922   Перебор — for ( TTuple<FString, ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : Node->SubHeadingNodes)
924     Вызывает CacheCollapsedRecursive(Collapsed, NodeName + TEXT(":") + Pair.Key, Pair.Value)
927 Иначе
929   Вызывает Collapsed.Add(NodeName)
```

<a id="sym-156311"></a>

## SCustomLaunchCustomProfileEditor::ApplyCollapsedRecusive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 933 · function

```
void SCustomLaunchCustomProfileEditor::ApplyCollapsedRecusive(const TSet<FString> & Collapsed,const FString & NodeName,ProjectLauncher::FLaunchProfileTreeNodePtr Node) const
```

AST · строки 933–948

```
935 Если (!Collapsed.Contains(NodeName))
937   Вызывает TreeView->SetItemExpansion(Node, true)
939   Перебор — for ( TTuple<FString, ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : Node->SubHeadingNodes)
941     Вызывает ApplyCollapsedRecusive(Collapsed, NodeName + TEXT(":") + Pair.Key, Pair.Value)
944 Иначе
946   Вызывает TreeView->SetItemExpansion(Node, false)
```

<a id="sym-156312"></a>

## SCustomLaunchCustomProfileEditor::MakeMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 951 · function

```
void SCustomLaunchCustomProfileEditor::MakeMenu(FMenuBuilder & MenuBuilder,EMenuType MenuType,ILauncherProfileBuildCookRunPtr BuildCookRun)
```

AST · строки 951–1086

```
953 Объявляет — ProjectLauncher::FLaunchProfileTreeDataRef TreeData = TreeBuilder->GetProfileTree();
955 Если (Model->CanUseSimplifiedLayout(CurrentProfile.ToSharedRef()) && !BuildCookRun.IsValid())
957   Записывает в BuildCookRun значение CurrentProfile->GetFirstBuildCookRun()
962 Операция — struct FExtensionMenuSubMenu { FText MenuEntryName; FText DisplayName; TArray<TSharedRef<ProjectLauncher::FLaunchExtension>> Extensions; }
969 Операция — struct FExtensionMenuSection { FText DisplayName; TMap<FString,TSharedPtr<FExtensionMenuSubMenu>> SubMenus; TArray<TSharedRef<ProjectLauncher::FLaunchExtension>> Extensions; bool bIsDefault = false; }
977 Объявляет — TMap<FString,FExtensionMenuSection> Sections;
979 Объявляет — TArray<TSharedRef<ProjectLauncher::FLaunchExtension>> Extensions = ProjectLauncher::FLaunchExtension::GetExtensions();
980 Перебор — for (const TSharedRef<ProjectLauncher::FLaunchExtension>& Extension : Extensions)
982   Объявляет — ProjectLauncher::FLaunchExtension::FExtensionsMenuEntry ExtensionMenuEntry;
983   Вызывает Extension->GetExtensionsMenuEntry(ExtensionMenuEntry)
984   Если (ExtensionMenuEntry.Type == ProjectLauncher::FLaunchExtension::FExtensionsMenuEntry::Type_None)
986     Переходит к следующей итерации — continue;
990   Объявляет — bool bIsUATCommand = Extension->IsUATCommandManager();
991   Если (bIsUATCommand != (MenuType == EMenuType::UATCommands))
993     Переходит к следующей итерации — continue;
997   Объявляет — FString SectionName = ExtensionMenuEntry.SectionName;
998   Объявляет — FText SectionDisplayName = ExtensionMenuEntry.SectionDisplayName;
999   Если (SectionName.IsEmpty())
1001     Записывает в SectionName значение Extension->GetInternalName()
1002     Записывает в SectionDisplayName значение Extension->GetDisplayName()
1004   Объявляет — FExtensionMenuSection* Section = Sections.Find(SectionName);
1005   Если (Section == nullptr)
1007     Записывает в Section значение &Sections.Add(SectionName)
1008     Записывает в Section->DisplayName значение SectionDisplayName
1011   Если (ExtensionMenuEntry.Type == ProjectLauncher::FLaunchExtension::FExtensionsMenuEntry::Type_SubMenu)
1014     Объявляет — TSharedPtr<FExtensionMenuSubMenu>* SubMenu = Section->SubMenus.Find(ExtensionMenuEntry.SubmenuName);
1015     Если (SubMenu == nullptr)
1017       Записывает в SubMenu значение &Section->SubMenus.Add(ExtensionMenuEntry.SubmenuName, MakeShared<FExtensionMenuSubMenu>())
1018       Записывает в (*SubMenu)->DisplayName значение ExtensionMenuEntry.SubmenuDisplayName
1021     Вызывает (*SubMenu)->Extensions.Add(Extension)
1023   Иначе
1025     Обновляет Section->bIsDefault операцией |= с ExtensionMenuEntry.bIsDefault
1026     Вызывает Section->Extensions.Add(Extension)
1032 Вызывает Sections.ValueSort([](const FExtensionMenuSection& A, const FExtensionMenuSection& B) { if (A.bIsDefault != B.bIsDefault) { return A.bIsDefault; } return A.DisplayName.CompareToCaseIgnored(B.DisplayName) < 0; })
1046 Перебор — for (const auto& SectionItr : Sections)
1049   Вызывает MenuBuilder.BeginSection(NAME_None, SectionItr.Value.DisplayName)
1052   Перебор — for (TSharedRef<ProjectLauncher::FLaunchExtension> Extension : SectionItr.Value.Extensions)
1054     Вызывает MakeExtensionMenu(MenuBuilder, MenuType, Extension, BuildCookRun)
1058   Перебор — for (const auto& SubMenuItr : SectionItr.Value.SubMenus)
1060     Объявляет — auto MakeExtensionSubMenu = [this, MenuType, BuildCookRun](FMenuBuilder& MenuBuilder, TSharedPtr<FExtensionMenuSubMenu> SubMenu) { MenuBuilder.SetSearchable(false); for (TSharedRef<ProjectLauncher::FLaunchExtension> Extension : SubMenu->Extensions) { MakeExtensionMenu(MenuBuilder, MenuType, Extension, BuildCookRun); } };
1069     Объявляет — const bool bInOpenSubMenuOnClick = false;
1070     Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1072     Вызывает MenuBuilder.AddSubMenu( SubMenuItr.Value->DisplayName, FText::GetEmpty(), FNewMenuDelegate::CreateLambda( MakeExtensionSubMenu, SubMenuItr.Value), bInOpenSubMenuOnClick, FSlateIcon(), bShouldCloseWindowAfterMenuSelection )
1083   Вызывает MenuBuilder.EndSection()
```

<a id="sym-156313"></a>

## SCustomLaunchCustomProfileEditor::MakeMenu::__anon684b9d2b1e02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1033 · function

```
SCustomLaunchCustomProfileEditor::MakeMenu::__anon684b9d2b1e02(const FExtensionMenuSection& A, const FExtensionMenuSection& B)
```

Лямбда AST · строки 1033–1040

```
1032 Захват лямбды — []
1034 Если (A.bIsDefault != B.bIsDefault)
1036   Возвращает A.bIsDefault
1039 Возвращает A.DisplayName.CompareToCaseIgnored(B.DisplayName) < 0
```

<a id="sym-156314"></a>

## SCustomLaunchCustomProfileEditor::MakeMenu::__anon684b9d2b1f02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1061 · function

```
SCustomLaunchCustomProfileEditor::MakeMenu::__anon684b9d2b1f02(FMenuBuilder& MenuBuilder, TSharedPtr<FExtensionMenuSubMenu> SubMenu)
```

Лямбда AST · строки 1061–1067

```
1060 Захват лямбды — [this, MenuType, BuildCookRun]
1062 Вызывает MenuBuilder.SetSearchable(false)
1063 Перебор — for (TSharedRef<ProjectLauncher::FLaunchExtension> Extension : SubMenu->Extensions)
1065   Вызывает MakeExtensionMenu(MenuBuilder, MenuType, Extension, BuildCookRun)
```

<a id="sym-156315"></a>

## SCustomLaunchCustomProfileEditor::MakeExtensionMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1088 · function

```
void SCustomLaunchCustomProfileEditor::MakeExtensionMenu(FMenuBuilder & MenuBuilder,EMenuType MenuType,TSharedRef<ProjectLauncher::FLaunchExtension> Extension,ILauncherProfileBuildCookRunPtr BuildCookRun)
```

AST · строки 1088–1194

```
1090 Объявляет — TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ExtensionInstance = ProjectLauncher::FLaunchExtension::GetExtensionInstance(Extension, CurrentProfile.ToSharedRef());
1092 Если (MenuType == EMenuType::UATCommands && Extension->IsUATCommandManager() && Extension->CanBeCreated(CurrentProfile.ToSharedRef(), Model.ToSharedRef()) )
1094   Вызывает MenuBuilder.AddMenuEntry( Extension->GetDisplayName(), FText::GetEmpty(), FSlateIcon(Extension->GetIcon()), FUIAction( FExecuteAction::CreateLambda( [this, Extension]() { TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> Instance = Extension->AsUATCommandFactory()->CreateUATCommandExtensionInstance(CurrentProfile.ToSharedRef(), Model.ToSharedRef(), TreeBuilder->GetProfileTree().Get()); if (Instance.IsValid()) { TreeBuilder->GetProfileTree()->OnLaunchExtensionToggle(Instance.ToSharedRef(), true); PendingNewHeadingAdded = Instance->GetUATCommand()->GetInternalName(); } }) ), NAME_None)
1111 Иначе
1111   Если (MenuType == EMenuType::ProfileExtensions && !Extension->IsUATCommandManager() && !Extension->IsAlwaysCreated(CurrentProfile.ToSharedRef(), Model.ToSharedRef()))
1113     Объявляет — auto OnToggleExtension = [this, Extension, ExtensionInstance]() { if (ExtensionInstance.IsValid()) { TreeBuilder->GetProfileTree()->OnLaunchExtensionToggle(ExtensionInstance.ToSharedRef(), false); // defer the delete until the next tick PendingExtensionDeletes.AddUnique(ExtensionInstance.ToSharedRef()); } else { TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> Instance = ProjectLauncher::FLaunchExtension::CreateExtensionInstance(Extension, CurrentProfile.ToSharedRef(), Model.ToSharedRef(), TreeBuilder->GetProfileTree().Get()); if (Instance.IsValid()) { TreeBuilder->GetProfileTree()->OnLaunchExtensionToggle(Instance.ToSharedRef(), true); TreeBuilder->OnPropertyChanged(); CurrentProfile->RefreshCustomWarningsAndErrors(); } } };
1135     Объявляет — auto CanToggleExtension = [this, Extension, ExtensionInstance] { if (ExtensionInstance.IsValid()) { return ExtensionInstance->CanBeRemoved(); } else { return Extension->CanBeCreated(CurrentProfile.ToSharedRef(), Model.ToSharedRef()); } };
1147     Объявляет — auto GetToolTipText = [this, Extension, ExtensionInstance] { if (ExtensionInstance.IsValid() && !ExtensionInstance->CanBeRemoved()) { return LOCTEXT("CannotRemoveExtensionTooltip", "The extension cannot be removed at this time"); } else if (!ExtensionInstance.IsValid() && !Extension->CanBeCreated(CurrentProfile.ToSharedRef(), Model.ToSharedRef())) { return LOCTEXT("CannotAddExtensionTooltip", "The extension cannot be added at this time"); } return FText::GetEmpty(); };
1161     Вызывает MenuBuilder.AddMenuEntry( Extension->GetDisplayName(), GetToolTipText(), Extension->GetIcon(), FUIAction( FExecuteAction::CreateLambda(OnToggleExtension), FCanExecuteAction::CreateLambda(CanToggleExtension), FIsActionChecked::CreateLambda( [ExtensionInstance]() { return ExtensionInstance.IsValid(); } ) ), NAME_None, EUserInterfaceActionType::Check)
1174 Если (ExtensionInstance)
1176   Если (BuildCookRun.IsValid())
1178     Если (ProjectLauncher::IBuildCookRunExtensionFactory* BuildCookRunFactory = ExtensionInstance->AsBuildCookRunFactory())
1180       Вызывает BuildCookRunFactory->CustomizeBuildCookRunExtensionMenu(MenuBuilder, BuildCookRun.ToSharedRef())
1184   Если (MenuType == EMenuType::ProfileExtensions)
1186     Вызывает ExtensionInstance->MakeCustomExtensionSubmenu(MenuBuilder)
1190 Если (MenuType == EMenuType::ProfileExtensions)
1192   Вызывает Extension->MakeCustomExtensionSubmenu(MenuBuilder, CurrentProfile.ToSharedRef(), Model.ToSharedRef())
```

<a id="sym-156316"></a>

## SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2002

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1100 · function

```
SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2002()
```

Лямбда AST · строки 1100–1107

```
1099 Захват лямбды — [this, Extension]
1101 Объявляет — TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> Instance = Extension->AsUATCommandFactory()->CreateUATCommandExtensionInstance(CurrentProfile.ToSharedRef(), Model.ToSharedRef(), TreeBuilder->GetProfileTree().Get());
1102 Если (Instance.IsValid())
1104   Вызывает TreeBuilder->GetProfileTree()->OnLaunchExtensionToggle(Instance.ToSharedRef(), true)
1105   Записывает в PendingNewHeadingAdded значение Instance->GetUATCommand()->GetInternalName()
```

<a id="sym-156317"></a>

## SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1114 · function

```
SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2102()
```

Лямбда AST · строки 1114–1133

```
1113 Захват лямбды — [this, Extension, ExtensionInstance]
1115 Если (ExtensionInstance.IsValid())
1117   Вызывает TreeBuilder->GetProfileTree()->OnLaunchExtensionToggle(ExtensionInstance.ToSharedRef(), false)
1120   Вызывает PendingExtensionDeletes.AddUnique(ExtensionInstance.ToSharedRef())
1122 Иначе
1124   Объявляет — TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> Instance = ProjectLauncher::FLaunchExtension::CreateExtensionInstance(Extension, CurrentProfile.ToSharedRef(), Model.ToSharedRef(), TreeBuilder->GetProfileTree().Get());
1125   Если (Instance.IsValid())
1127     Вызывает TreeBuilder->GetProfileTree()->OnLaunchExtensionToggle(Instance.ToSharedRef(), true)
1128     Вызывает TreeBuilder->OnPropertyChanged()
1129     Вызывает CurrentProfile->RefreshCustomWarningsAndErrors()
```

<a id="sym-156318"></a>

## SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1136 · function

```
SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2202
```

Лямбда AST · строки 1136–1145

```
1135 Захват лямбды — [this, Extension, ExtensionInstance]
1137 Если (ExtensionInstance.IsValid())
1139   Возвращает ExtensionInstance->CanBeRemoved()
1141 Иначе
1143   Возвращает Extension->CanBeCreated(CurrentProfile.ToSharedRef(), Model.ToSharedRef())
```

<a id="sym-156319"></a>

## SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1148 · function

```
SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2302
```

Лямбда AST · строки 1148–1159

```
1147 Захват лямбды — [this, Extension, ExtensionInstance]
1149 Если (ExtensionInstance.IsValid() && !ExtensionInstance->CanBeRemoved())
1151   Возвращает LOCTEXT("CannotRemoveExtensionTooltip", "The extension cannot be removed at this time")
1153 Иначе
1153   Если (!ExtensionInstance.IsValid() && !Extension->CanBeCreated(CurrentProfile.ToSharedRef(), Model.ToSharedRef()))
1155     Возвращает LOCTEXT("CannotAddExtensionTooltip", "The extension cannot be added at this time")
1158 Возвращает FText::GetEmpty()
```

<a id="sym-156320"></a>

## SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1168 · function

```
SCustomLaunchCustomProfileEditor::MakeExtensionMenu::__anon684b9d2b2402()
```

Лямбда AST · строки 1168–1168

```
1168 Захват лямбды — [ExtensionInstance]
1168 Возвращает ExtensionInstance.IsValid()
```

<a id="sym-156321"></a>

## SCustomLaunchCustomProfileEditor::MakeCommandsMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1201 · function

```
TSharedRef<SWidget> SCustomLaunchCustomProfileEditor::MakeCommandsMenu()
```

AST · строки 1201–1212

```
1203 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1204 Объявляет — const bool bCloseSelfOnly = true;
1205 Объявляет — const bool bSearchable = false;
1206 Объявляет — const bool bInOpenSubMenuOnClick = false;
1207 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable );
1209 Вызывает MakeMenu( MenuBuilder, EMenuType::UATCommands )
1211 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156322"></a>

## SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1214 · function

```
void SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu(FMenuBuilder & MenuBuilder,ILauncherProfileUATCommandRef UATCommand)
```

AST · строки 1214–1293

```
1216 Объявляет — ProjectLauncher::FLaunchProfileTreeDataRef TreeData = TreeBuilder->GetProfileTree();
1218 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1219 Объявляет — const bool bSearchable = false;
1220 Объявляет — const bool bInOpenSubMenuOnClick = false;
1222 Вызывает MenuBuilder.SetSearchable(bSearchable)
1223 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableCommandLabel", "Enabled"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, UATCommand]() { UATCommand->SetEnabled( !UATCommand->IsEnabled() ); TreeBuilder->OnPropertyChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [UATCommand]() { return UATCommand->IsEnabled(); } ) ), NAME_None, EUserInterfaceActionType::Check)
1239 Если (UATCommandNameFields.Contains(UATCommand.ToSharedPtr()))
1241   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameCommandLabel", "Rename"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, UATCommand]() { BeginRenameUATCommand(UATCommand); }) ), NAME_None)
1254 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveCommandLabel", "Delete"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, TreeData, UATCommand]() { if (ProjectLauncher::GetUserConfirmation(LOCTEXT("DeleteTaskMsg","Confirm task deletion?"), LOCTEXT("DeleteTaskTitle","Delete task"), false)) { // see if there is an extension associated with this UAT command TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ExtensionInstance = GetExtensionForUATCommand(UATCommand); if (ExtensionInstance.IsValid()) { TreeData->OnLaunchExtensionToggle(ExtensionInstance.ToSharedRef(), false); } TreeData->Profile->RemoveUATCommand(UATCommand->GetInternalName()); if (ExtensionInstance.IsValid()) { // defer the delete until the next tick PendingExtensionDeletes.AddUnique(ExtensionInstance.ToSharedRef()); } else { // likely a BuildCookRun TreeBuilder->OnPropertyChanged(); TreeData->RequestFullTreeRebuild(); } } }) ), NAME_None)
1288 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = UATCommand->AsBuildCookRun();
1289 Если (BuildCookRun.IsValid())
1291   Вызывает MakeMenu(MenuBuilder, EMenuType::BuildCookRunExtensions, BuildCookRun)
```

<a id="sym-156323"></a>

## SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1229 · function

```
SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2502()
```

Лямбда AST · строки 1229–1232

```
1228 Захват лямбды — [this, UATCommand]
1230 Вызывает UATCommand->SetEnabled( !UATCommand->IsEnabled() )
1231 Вызывает TreeBuilder->OnPropertyChanged()
```

<a id="sym-156324"></a>

## SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1234 · function

```
SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2602()
```

Лямбда AST · строки 1234–1234

```
1234 Захват лямбды — [UATCommand]
1234 Возвращает UATCommand->IsEnabled()
```

<a id="sym-156325"></a>

## SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1247 · function

```
SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2702()
```

Лямбда AST · строки 1247–1249

```
1246 Захват лямбды — [this, UATCommand]
1248 Вызывает BeginRenameUATCommand(UATCommand)
```

<a id="sym-156326"></a>

## SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1260 · function

```
SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu::__anon684b9d2b2802()
```

Лямбда AST · строки 1260–1284

```
1259 Захват лямбды — [this, TreeData, UATCommand]
1261 Если (ProjectLauncher::GetUserConfirmation(LOCTEXT("DeleteTaskMsg","Confirm task deletion?"), LOCTEXT("DeleteTaskTitle","Delete task"), false))
1264   Объявляет — TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ExtensionInstance = GetExtensionForUATCommand(UATCommand);
1265   Если (ExtensionInstance.IsValid())
1267     Вызывает TreeData->OnLaunchExtensionToggle(ExtensionInstance.ToSharedRef(), false)
1270   Вызывает TreeData->Profile->RemoveUATCommand(UATCommand->GetInternalName())
1272   Если (ExtensionInstance.IsValid())
1275     Вызывает PendingExtensionDeletes.AddUnique(ExtensionInstance.ToSharedRef())
1277   Иначе
1280     Вызывает TreeBuilder->OnPropertyChanged()
1281     Вызывает TreeData->RequestFullTreeRebuild()
```

<a id="sym-156327"></a>

## SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1296 · function

```
void SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenu(FMenuBuilder & MenuBuilder,ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode)
```

AST · строки 1296–1306

```
1298 Если (TreeNode->UATCommand.IsValid() && (!Model->CanUseSimplifiedLayout(CurrentProfile.ToSharedRef()) || UATCommandNameFields.Contains(TreeNode->UATCommand)))
1300   Вызывает MakeUATCommandSubMenu(MenuBuilder, TreeNode->UATCommand.ToSharedRef())
1302 Иначе
1304   Вызывает MakeMenu(MenuBuilder, EMenuType::ProfileExtensions)
```

<a id="sym-156328"></a>

## SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenuWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1308 · function

```
TSharedRef<SWidget> SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenuWidget(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode)
```

AST · строки 1308–1319

```
1310 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1311 Объявляет — const bool bCloseSelfOnly = true;
1312 Объявляет — const bool bSearchable = false;
1313 Объявляет — const bool bInOpenSubMenuOnClick = false;
1314 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, nullptr, bCloseSelfOnly, &FCoreStyle::Get(), bSearchable );
1316 Вызывает MakeTreeNodeSubMenu(MenuBuilder, TreeNode)
1318 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156329"></a>

## SCustomLaunchCustomProfileEditor::GetExtensionForUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1321 · function

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> SCustomLaunchCustomProfileEditor::GetExtensionForUATCommand(ILauncherProfileUATCommandRef UATCommand) const
```

AST · строки 1321–1336

```
1323 Объявляет — ProjectLauncher::FLaunchProfileTreeDataRef TreeData = TreeBuilder->GetProfileTree();
1325 Объявляет — TSharedPtr<ProjectLauncher::FLaunchExtensionInstance>* ExtensionInstancePtr = TreeData->ExtensionInstances.FindByPredicate( [UATCommand]( TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ExtensionInstance ) { return ExtensionInstance->ManagesUATCommand(UATCommand); });
1330 Если ( ExtensionInstancePtr != nullptr)
1332   Возвращает *ExtensionInstancePtr
1335 Возвращает nullptr
```

<a id="sym-156330"></a>

## SCustomLaunchCustomProfileEditor::GetExtensionForUATCommand::__anon684b9d2b2902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1326 · function

```
SCustomLaunchCustomProfileEditor::GetExtensionForUATCommand::__anon684b9d2b2902( TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ExtensionInstance )
```

Лямбда AST · строки 1326–1328

```
1325 Захват лямбды — [UATCommand]
1327 Возвращает ExtensionInstance->ManagesUATCommand(UATCommand)
```

<a id="sym-156331"></a>

## SCustomLaunchCustomProfileEditor::GetIconForUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1339 · function

```
FSlateIcon SCustomLaunchCustomProfileEditor::GetIconForUATCommand(ILauncherProfileUATCommandPtr UATCommand) const
```

AST · строки 1339–1356

```
1341 Если (UATCommand.IsValid())
1343   Объявляет — TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ExtensionInstance = GetExtensionForUATCommand(UATCommand.ToSharedRef());
1344   Если (ExtensionInstance.IsValid())
1346     Возвращает ExtensionInstance->GetExtension()->GetIcon()
1349   Если (UATCommand->AsBuildCookRun() != nullptr)
1351     Возвращает FSlateIcon(FProjectLauncherStyle::GetStyleSetName(), "Icons.Task.Launch")
1355 Возвращает FSlateIcon()
```

<a id="sym-156332"></a>

## SCustomLaunchCustomProfileEditor::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1359 · function

```
void SCustomLaunchCustomProfileEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1359–1436

```
1361 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1363 Если (TreeBuilder.IsValid())
1366   Если (!TreeBuilder->GetProfileTree()->RequestExpandHeadings.IsEmpty())
1368     Перебор — for (const ProjectLauncher::FLaunchProfileTreeNodePtr& Node : TreeBuilder->GetProfileTree()->RequestExpandHeadings)
1370       Вызывает TreeView->SetItemExpansion(Node, true)
1372     Вызывает TreeBuilder->GetProfileTree()->RequestExpandHeadings.Reset()
1376   Если (TreeBuilder->GetProfileTree()->bRequestTreeFullRebuild || PendingExtensionDeletes.Num() > 0)
1378     Записывает в TreeBuilder->GetProfileTree()->bRequestTreeFullRebuild значение false
1381     Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION,[this, PendingDeletes = MoveTemp(PendingExtensionDeletes)]() { bool bProfileDirty = false; for (const TSharedRef<ProjectLauncher::FLaunchExtensionInstance>& ExtensionInstance : PendingDeletes) { ProjectLauncher::FLaunchExtension::DestroyExtensionInstance(ExtensionInstance, CurrentProfile.ToSharedRef(), Model.ToSharedRef()); bProfileDirty = true; } RebuildTree(); if (bProfileDirty) { TreeBuilder->OnPropertyChanged(); CurrentProfile->RefreshCustomWarningsAndErrors(); } })
1399   Иначе
1399     Если (TreeBuilder->GetProfileTree()->bRequestTreeRefresh)
1401       Вызывает TreeView->RequestTreeRefresh()
1402       Записывает в TreeBuilder->GetProfileTree()->bRequestTreeRefresh значение false
1404     Иначе
1404       Если (!PendingNewHeadingAdded.IsEmpty())
1407         Перебор — for ( TTuple<FString,ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : TreeBuilder->GetProfileTree()->HeadingNodes)
1409           Если (Pair.Key == PendingNewHeadingAdded)
1411             Вызывает TreeView->RequestScrollIntoView(Pair.Value)
1414             Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, UATCommand = Pair.Value->UATCommand.ToSharedRef()]() { BeginRenameUATCommand(UATCommand); })
1419             Выходит из ближайшего цикла или switch — break;
1422         Вызывает PendingNewHeadingAdded.Reset()
1425   Если (PendingCollapseHeadings.Num() > 0)
1427     Перебор — for ( TTuple<FString,ProjectLauncher::FLaunchProfileTreeNodePtr> Pair : TreeBuilder->GetProfileTree()->HeadingNodes)
1429       Вызывает ApplyCollapsedRecusive(PendingCollapseHeadings, Pair.Key, Pair.Value)
1432     Вызывает PendingCollapseHeadings.Reset()
```

<a id="sym-156333"></a>

## SCustomLaunchCustomProfileEditor::Tick::__anon684b9d2b2a02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1382 · function

```
SCustomLaunchCustomProfileEditor::Tick::__anon684b9d2b2a02()
```

Лямбда AST · строки 1382–1397

```
1381 Захват лямбды — [this, PendingDeletes = MoveTemp(PendingExtensionDeletes)]
1383 Объявляет — bool bProfileDirty = false;
1384 Перебор — for (const TSharedRef<ProjectLauncher::FLaunchExtensionInstance>& ExtensionInstance : PendingDeletes)
1386   Вызывает ProjectLauncher::FLaunchExtension::DestroyExtensionInstance(ExtensionInstance, CurrentProfile.ToSharedRef(), Model.ToSharedRef())
1387   Записывает в bProfileDirty значение true
1390 Вызывает RebuildTree()
1392 Если (bProfileDirty)
1394   Вызывает TreeBuilder->OnPropertyChanged()
1395   Вызывает CurrentProfile->RefreshCustomWarningsAndErrors()
```

<a id="sym-156334"></a>

## SCustomLaunchCustomProfileEditor::Tick::__anon684b9d2b2b02

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.cpp, строка 1415 · function

```
SCustomLaunchCustomProfileEditor::Tick::__anon684b9d2b2b02()
```

Лямбда AST · строки 1415–1417

```
1414 Захват лямбды — [this, UATCommand = Pair.Value->UATCommand.ToSharedRef()]
1416 Вызывает BeginRenameUATCommand(UATCommand)
```

<a id="sym-156335"></a>

## SCustomLaunchCustomProfileEditor::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 31 · function

```
SCustomLaunchCustomProfileEditor::SLATE_BEGIN_ARGS(SCustomLaunchCustomProfileEditor)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-156336"></a>

## SCustomLaunchCustomProfileEditor::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 35 · prototype

```
void SCustomLaunchCustomProfileEditor::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-156337"></a>

## SCustomLaunchCustomProfileEditor::SetProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 37 · prototype

```
void SCustomLaunchCustomProfileEditor::SetProfile(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156307)

<a id="sym-156338"></a>

## SCustomLaunchCustomProfileEditor::GetProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 38 · function

```
ILauncherProfilePtr SCustomLaunchCustomProfileEditor::GetProfile() const
```

AST · строки 38–38

```
38 Возвращает CurrentProfile
```

<a id="sym-156339"></a>

## SCustomLaunchCustomProfileEditor::MakeCommandsMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 40 · prototype

```
TSharedRef<SWidget> SCustomLaunchCustomProfileEditor::MakeCommandsMenu()
```

[Разбор связанной реализации](symbols-0157.md#sym-156321)

<a id="sym-156340"></a>

## SCustomLaunchCustomProfileEditor::RebuildTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 42 · prototype

```
void SCustomLaunchCustomProfileEditor::RebuildTree()
```

[Разбор связанной реализации](symbols-0157.md#sym-156309)

<a id="sym-156341"></a>

## SCustomLaunchCustomProfileEditor::GetTreeView

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 43 · function

```
TSharedRef<SLaunchProfileTreeView> SCustomLaunchCustomProfileEditor::GetTreeView() const
```

Возвращает результат TreeView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает TreeView.ToSharedRef()
```

<a id="sym-156342"></a>

## SCustomLaunchCustomProfileEditor::GetScrollDistance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 46 · prototype

```
FVector2D SCustomLaunchCustomProfileEditor::GetScrollDistance()
```

[Разбор связанной реализации](symbols-0157.md#sym-156304)

Комментарий исходника

```
IScrollableWidget interface
```

<a id="sym-156343"></a>

## SCustomLaunchCustomProfileEditor::GetScrollDistanceRemaining

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 47 · prototype

```
FVector2D SCustomLaunchCustomProfileEditor::GetScrollDistanceRemaining()
```

[Разбор связанной реализации](symbols-0157.md#sym-156305)

<a id="sym-156344"></a>

## SCustomLaunchCustomProfileEditor::GetScrollWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 48 · prototype

```
TSharedRef<SWidget> SCustomLaunchCustomProfileEditor::GetScrollWidget()
```

[Разбор связанной реализации](symbols-0157.md#sym-156306)

<a id="sym-156345"></a>

## SCustomLaunchCustomProfileEditor::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 51 · prototype

```
void SCustomLaunchCustomProfileEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0157.md#sym-156332)

<a id="sym-156346"></a>

## SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 53 · prototype

```
TSharedRef<ITableRow> SCustomLaunchCustomProfileEditor::OnGenerateWidgetForTreeNode(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

Реализация для этой записи пока не установлена.

<a id="sym-156347"></a>

## SCustomLaunchCustomProfileEditor::OnGetChildren

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 54 · prototype

```
void SCustomLaunchCustomProfileEditor::OnGetChildren(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode,TArray<ProjectLauncher::FLaunchProfileTreeNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0157.md#sym-156303)

<a id="sym-156348"></a>

## SCustomLaunchCustomProfileEditor::CacheCollapsedRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 56 · prototype

```
void SCustomLaunchCustomProfileEditor::CacheCollapsedRecursive(TSet<FString> & Collapsed,const FString & NodeName,ProjectLauncher::FLaunchProfileTreeNodePtr Node) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156310)

<a id="sym-156349"></a>

## SCustomLaunchCustomProfileEditor::ApplyCollapsedRecusive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 57 · prototype

```
void SCustomLaunchCustomProfileEditor::ApplyCollapsedRecusive(const TSet<FString> & Collapsed,const FString & NodeName,ProjectLauncher::FLaunchProfileTreeNodePtr Node) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156311)

<a id="sym-156350"></a>

## SCustomLaunchCustomProfileEditor::ReorderNodes

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 58 · prototype

```
void SCustomLaunchCustomProfileEditor::ReorderNodes(ProjectLauncher::FLaunchProfileTreeNodePtr SourceNode,ProjectLauncher::FLaunchProfileTreeNodePtr TargetNode,EItemDropZone DropZone)
```

[Разбор связанной реализации](symbols-0157.md#sym-156299)

<a id="sym-156351"></a>

## SCustomLaunchCustomProfileEditor::IsHierarchyVisible

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 60 · prototype

```
bool SCustomLaunchCustomProfileEditor::IsHierarchyVisible(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156302)

<a id="sym-156352"></a>

## SCustomLaunchCustomProfileEditor::MakeMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 68 · prototype

```
void SCustomLaunchCustomProfileEditor::MakeMenu(FMenuBuilder & MenuBuilder,EMenuType MenuType,ILauncherProfileBuildCookRunPtr BuildCookRun=nullptr)
```

[Разбор связанной реализации](symbols-0157.md#sym-156312)

<a id="sym-156353"></a>

## SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 70 · prototype

```
void SCustomLaunchCustomProfileEditor::MakeUATCommandSubMenu(FMenuBuilder & MenuBuilder,ILauncherProfileUATCommandRef UATCommand)
```

[Разбор связанной реализации](symbols-0157.md#sym-156322)

<a id="sym-156354"></a>

## SCustomLaunchCustomProfileEditor::MakeExtensionMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 71 · prototype

```
void SCustomLaunchCustomProfileEditor::MakeExtensionMenu(FMenuBuilder & MenuBuilder,EMenuType MenuType,TSharedRef<ProjectLauncher::FLaunchExtension> Extension,ILauncherProfileBuildCookRunPtr BuildCookRun=nullptr)
```

[Разбор связанной реализации](symbols-0157.md#sym-156315)

<a id="sym-156355"></a>

## SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 73 · prototype

```
void SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenu(FMenuBuilder & MenuBuilder,ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0157.md#sym-156327)

<a id="sym-156356"></a>

## SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenuWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 74 · prototype

```
TSharedRef<SWidget> SCustomLaunchCustomProfileEditor::MakeTreeNodeSubMenuWidget(ProjectLauncher::FLaunchProfileTreeNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0157.md#sym-156328)

<a id="sym-156357"></a>

## SCustomLaunchCustomProfileEditor::GetExtensionForUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 76 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> SCustomLaunchCustomProfileEditor::GetExtensionForUATCommand(ILauncherProfileUATCommandRef UATCommand) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156329)

<a id="sym-156358"></a>

## SCustomLaunchCustomProfileEditor::GetIconForUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 77 · prototype

```
FSlateIcon SCustomLaunchCustomProfileEditor::GetIconForUATCommand(ILauncherProfileUATCommandPtr UATCommand) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156331)

<a id="sym-156359"></a>

## SCustomLaunchCustomProfileEditor::BeginRenameUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileEditor.h, строка 90 · prototype

```
void SCustomLaunchCustomProfileEditor::BeginRenameUATCommand(const ILauncherProfileUATCommandRef & UATCommand) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156300)

<a id="sym-156360"></a>

## SCustomLaunchCustomProfileSelector::~SCustomLaunchCustomProfileSelector

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 39 · function

```
SCustomLaunchCustomProfileSelector::~SCustomLaunchCustomProfileSelector()
```

AST · строки 39–52

```
41 Если (Model.IsValid())
43   Вызывает Model->OnProfileSelected().RemoveAll(this)
45   Вызывает Model->GetProfileManager()->OnProfileAdded().RemoveAll(this)
46   Вызывает Model->GetProfileManager()->OnProfileRemoved().RemoveAll(this)
48   Объявляет — const TSharedRef<ITargetDeviceProxyManager>& DeviceProxyManager = Model->GetDeviceProxyManager();
49   Вызывает DeviceProxyManager->OnProxyAdded().RemoveAll(this)
50   Вызывает DeviceProxyManager->OnProxyRemoved().RemoveAll(this)
```

<a id="sym-156361"></a>

## SCustomLaunchCustomProfileSelector::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 57 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchCustomProfileSelector::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

AST · строки 57–100

```
59 Записывает в Model значение InModel
60 Записывает в OnProfileAdd значение InArgs._OnProfileAdd
61 Записывает в OnProfileDelete значение InArgs._OnProfileDelete
62 Записывает в OnProfileDuplicate значение InArgs._OnProfileDuplicate
63 Записывает в OnProfileEdit значение InArgs._OnProfileEdit
64 Записывает в OnProfileRename значение InArgs._OnProfileRename
65 Записывает в OnProfileEditDescription значение InArgs._OnProfileEditDescription
66 Записывает в OnProfileModified значение InArgs._OnProfileModified
67 Записывает в ChangeProfileEditorVisibility значение InArgs._ChangeProfileEditorVisibility
68 Записывает в EditPanelVisible значение InArgs._EditPanelVisible
70 Записывает в CustomProfileListView значение SNew(SListView<ILauncherProfilePtr>) .ListItemsSource(&Model->GetAllProfiles()) .ClearSelectionOnClick(false) .SelectionMode(ESelectionMode::Single) .OnMouseButtonDoubleClick(this, &SCustomLaunchCustomProfileSelector::EditProfile) .OnSelectionChanged(this, &SCustomLaunchCustomProfileSelector::OnSelectionChanged) .OnGenerateRow(this, &SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow) .OnContextMenuOpening(this, &SCustomLaunchCustomProfileSelector::MakeContextMenu)
80 Операция — ChildSlot [ // main content SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SNew(SScrollBorder, CustomProfileListView.ToSharedRef()) [ CustomProfileListView.ToSharedRef() ] ] ]
95 Вызывает Model->GetProfileManager()->OnProfileAdded().AddSP(this, &SCustomLaunchCustomProfileSelector::OnCustomProfileAdded)
96 Вызывает Model->GetProfileManager()->OnProfileRemoved().AddSP(this, &SCustomLaunchCustomProfileSelector::OnCustomProfileRemoved)
98 Вызывает Model->OnProfileSelected().AddSP(this, &SCustomLaunchCustomProfileSelector::OnProfileSelected)
99 Вызывает OnProfileSelected(Model->GetSelectedProfile(), nullptr)
```

<a id="sym-156362"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 114 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow(ILauncherProfilePtr Profile,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 114–323

```
116 Объявляет — bool bIsBasicLaunchProfile = Model->IsBasicLaunchProfile(Profile);
118 Объявляет — auto GetErrorVisibility = [Profile]() { if (Profile->HasValidationError()) { return EVisibility::Visible; } return EVisibility::Collapsed; };
128 Объявляет — auto GetErrorToolTipText = [Profile]() { return ProjectLauncher::GetProfileLaunchErrorMessage(Profile); };
134 Объявляет — TSharedPtr<SVerticalBox> DetailsBox;
135 Объявляет — TSharedPtr<SVerticalBox> ButtonsBox;
136 Объявляет — TSharedPtr<SHorizontalBox> MainBox;
137 Объявляет — TSharedPtr<SBorder> CustomSelectionBorder;
138 Объявляет — TSharedRef<SLauncherTableRow> RowContent = SNew(SLauncherTableRow, OwnerTable) .ShowSelection(false) [ SNew(SBorder) .Padding(FMargin(4,4,4,0)) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SAssignNew(CustomSelectionBorder, SBorder) .BorderImage(FProjectLauncherStyle::GetBrush("WhiteGroupBorder")) [ SAssignNew(MainBox, SHorizontalBox) // platform icon +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4) [ SNew(SImage) .DesiredSizeOverride(FVector2D(48,48)) .Image(this, &SCustomLaunchCustomProfileSelector::GetProfileImage, Profile) ] // name and description etc. +SHorizontalBox::Slot() .FillWidth(1) .Padding(4) [ SAssignNew(DetailsBox, SVerticalBox) ] ] ] ];
173 Вызывает CustomSelectionBorder->SetBorderBackgroundColor(TAttribute<FSlateColor>::CreateSP(this, &SCustomLaunchCustomProfileSelector::GetRowColor, RowContent) )
175 Объявляет — TSharedPtr<SHorizontalBox> NameBox;
178 Если (bIsBasicLaunchProfile)
181   Операция — DetailsBox->AddSlot() .Padding(4) .AutoHeight() [ SAssignNew(NameBox, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FColor::White) .Text_Lambda( [Profile]() { return FText::FromString(Profile->GetName()); }) ] ]
197   Операция — DetailsBox->AddSlot() .Padding(4) .AutoHeight() [ SNew(SHorizontalBox) // device picker +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCustomLaunchDeviceCombo) .OnSelectionChanged(this, &SCustomLaunchCustomProfileSelector::SetSelectedDevices, Profile) .SelectedDevices(this, &SCustomLaunchCustomProfileSelector::GetSelectedDevices, Profile) .AllPlatforms(true) ] // device manager button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(SButton) .OnClicked(this, &SCustomLaunchCustomProfileSelector::OnOpenDeviceManagerClicked) .ButtonStyle(FProjectLauncherStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("OpenDeviceManagerToolTip", "Open the Device Manager window, where you can setup and claim devices connected to your machine or shared on the network.")) [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("Icons.DeviceManager")) .ColorAndOpacity(FColor::White) ] ] ]
234 Иначе
236   Объявляет — TSharedPtr<SInlineEditableTextBlock> NameEditTextBox;
237   Объявляет — TSharedPtr<SInlineEditableTextBlock> DescriptionEditTextBox;
240   Операция — DetailsBox->AddSlot() .Padding(4) .AutoHeight() [ SAssignNew(NameBox, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(NameEditTextBox, SInlineEditableTextBlock) .Text_Lambda( [Profile]() { return FText::FromString(Profile->GetName()); }) .ColorAndOpacity(FColor::White) .OnTextCommitted( this, &SCustomLaunchCustomProfileSelector::SetProfileName, Profile ) ] ]
257   Операция — DetailsBox->AddSlot() .Padding(4) .AutoHeight() [ SAssignNew(DescriptionEditTextBox, SInlineEditableTextBlock) .Text_Lambda( [Profile]() { return FText::FromString(Profile->GetDescription()); }) .OnTextCommitted( this, &SCustomLaunchCustomProfileSelector::SetProfileDescription, Profile ) .OnExitEditingMode_Lambda( [this]() { Model->SortProfiles(); RefreshCustomProfileList(); } ) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .HintText(LOCTEXT("DescriptionHintText", "Enter a description for this profile")) ]
269   Вызывает NameEditTextBoxes.Add(Profile, NameEditTextBox)
270   Вызывает DescriptionEditTextBoxes.Add(Profile, DescriptionEditTextBox)
274 Операция — NameBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 0) .AutoWidth() [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("Icons.WarningWithColor.Small")) .Visibility_Lambda(GetErrorVisibility) .ToolTipText_Lambda(GetErrorToolTipText) ]
289 Операция — MainBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(8) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SCustomLaunchCustomProfileSelector::OnEditProfileClicked, Profile) .ButtonStyle(FProjectLauncherStyle::Get(), "HoverHintOnly") .Visibility( this, &SCustomLaunchCustomProfileSelector::GetInlineEditButtonVisibility, RowContent->AsWidget(), Profile ) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Edit")) ] ]
306 Операция — MainBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(8) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SCustomLaunchCustomProfileSelector::OnCloseEditorClicked) .ButtonStyle(FProjectLauncherStyle::Get(), "HoverHintOnly") .Visibility( this, &SCustomLaunchCustomProfileSelector::GetCloseEditorButtonVisibility, Profile) [ SNew(SImage) .Image(FProjectLauncherStyle::Get().GetBrush("SidePanelRightClose")) ] ]
322 Возвращает RowContent
```

<a id="sym-156363"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 119 · function

```
SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50102()
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — [Profile]
120 Если (Profile->HasValidationError())
122   Возвращает EVisibility::Visible
125 Возвращает EVisibility::Collapsed
```

<a id="sym-156364"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 129 · function

```
SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50202()
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [Profile]
130 Возвращает ProjectLauncher::GetProfileLaunchErrorMessage(Profile)
```

<a id="sym-156365"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 192 · function

```
SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50302()
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [Profile]
192 Возвращает FText::FromString(Profile->GetName())
```

<a id="sym-156366"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 250 · function

```
SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50402()
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [Profile]
250 Возвращает FText::FromString(Profile->GetName())
```

<a id="sym-156367"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 262 · function

```
SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50502()
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [Profile]
262 Возвращает FText::FromString(Profile->GetDescription())
```

<a id="sym-156368"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 264 · function

```
SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow::__anon34915ec50602()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Вызывает Model->SortProfiles()
264 Вызывает RefreshCustomProfileList()
```

<a id="sym-156369"></a>

## SCustomLaunchCustomProfileSelector::GetProfileImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 326 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const FSlateBrush * SCustomLaunchCustomProfileSelector::GetProfileImage(ILauncherProfilePtr Profile) const
```

AST · строки 326–337

```
328 Если (Profile.IsValid() && Model->IsAdvancedProfile(Profile.ToSharedRef()))
330   Возвращает FAppStyle::GetBrush("Icons.Warning.Large")
332 Иначе
334   Объявляет — TArray<const PlatformInfo::FTargetPlatformInfo*> PlatformInfos = Model->GetPlatformInfosForAllCommands(Profile);
335   Возвращает FProjectLauncherStyle::GetProfileBrushForPlatforms(PlatformInfos, EPlatformIconSize::Large)
```

<a id="sym-156370"></a>

## SCustomLaunchCustomProfileSelector::GetRowColor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 339 · function

```
FSlateColor SCustomLaunchCustomProfileSelector::GetRowColor(TSharedRef<SLauncherTableRow> TableRow) const
```

AST · строки 339–367

```
341 Если (TableRow->IsItemSelected())
343   Ветка препроцессора — #if 1 // always maintain active state, as per UX design
344     Возвращает FStyleColors::Select
345     Ветка препроцессора — #else
346       Если (CustomProfileListView->HasKeyboardFocus())
348         Возвращает FStyleColors::Select
350       Иначе
352         Возвращает FStyleColors::SelectInactive
356 Иначе
358   Если (TableRow->IsHovered())
360     Возвращает FStyleColors::Hover
362   Иначе
364     Возвращает FStyleColors::Panel
```

<a id="sym-156371"></a>

## SCustomLaunchCustomProfileSelector::OnSelectionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 369 · function

```
void SCustomLaunchCustomProfileSelector::OnSelectionChanged(ILauncherProfilePtr Profile,ESelectInfo::Type SelectionMode)
```

AST · строки 369–375

```
371 Если (Profile.IsValid() && ensure(CustomProfileListView->IsItemSelected(Profile)))
373   Вызывает Model->SelectProfile(Profile)
```

<a id="sym-156372"></a>

## SCustomLaunchCustomProfileSelector::OnProfileSelected

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 377 · function

```
void SCustomLaunchCustomProfileSelector::OnProfileSelected(const ILauncherProfilePtr & NewProfile,const ILauncherProfilePtr & OldProfile)
```

AST · строки 377–392

```
379 Если (OldProfile.IsValid() && CustomProfileListView->IsItemSelected(OldProfile))
381   Вызывает CustomProfileListView->SetItemSelection(OldProfile, false, ESelectInfo::Direct)
384 Если (NewProfile.IsValid())
386   Если (!CustomProfileListView->IsItemSelected(NewProfile))
388     Вызывает CustomProfileListView->SetItemSelection(NewProfile, true, ESelectInfo::Direct)
389     Вызывает CustomProfileListView->RequestScrollIntoView(NewProfile)
```

<a id="sym-156373"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 395 · function

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileAdded(const ILauncherProfileRef & AddedProfile)
```

Передаёт управление RefreshCustomProfileList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает RefreshCustomProfileList()
```

<a id="sym-156374"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 402 · function

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileRemoved(const ILauncherProfileRef & RemovedProfile)
```

AST · строки 402–408

```
404 Вызывает NameEditTextBoxes.Remove(RemovedProfile.ToSharedPtr())
405 Вызывает DescriptionEditTextBoxes.Remove(RemovedProfile.ToSharedPtr())
407 Вызывает RefreshCustomProfileList()
```

<a id="sym-156375"></a>

## SCustomLaunchCustomProfileSelector::RefreshCustomProfileList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 412 · function

```
void SCustomLaunchCustomProfileSelector::RefreshCustomProfileList()
```

Передаёт управление CustomProfileListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает CustomProfileListView->RequestListRefresh()
```

<a id="sym-156376"></a>

## SCustomLaunchCustomProfileSelector::MakeContextMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 418 · function

```
TSharedPtr<SWidget> SCustomLaunchCustomProfileSelector::MakeContextMenu()
```

AST · строки 418–492

```
420 Объявляет — ILauncherProfilePtr Profile = Model->GetSelectedProfile();
421 Объявляет — bool bIsBasicLaunchProfile = Model->IsBasicLaunchProfile(Profile);
423 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
424 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
426 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomProfileAddLabel", "Add Profile"), LOCTEXT("CustomProfileAddToolTip", "Add a new profile"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Plus"), FUIAction( FExecuteAction::CreateLambda( [this]() { OnProfileAdd.Execute(); } ) ), NAME_None)
435 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomProfileEditLabel", "Edit Profile"), LOCTEXT("CustomProfileEditToolTip", "Edit this profile"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Edit"), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchCustomProfileSelector::OnCustomProfileEditClicked, Profile), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SCustomLaunchCustomProfileSelector::GetCustomProfileEditCheckState, Profile) ), NAME_None, EUserInterfaceActionType::Check)
447 Если (!bIsBasicLaunchProfile)
449   Вызывает MenuBuilder.AddMenuSeparator()
451   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomProfileRenameLabel", "Rename Profile"), LOCTEXT("CustomProfileRenameToolTip", "Rename this profile"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Edit"), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchCustomProfileSelector::OnCustomProfileRenameClicked, Profile) ), NAME_None)
460   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomProfileEditDescLabel", "Edit Description"), LOCTEXT("CustomProfileEditDescToolTip", "Edit the description of this profile"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Edit"), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchCustomProfileSelector::OnCustomProfileEditDescriptionClicked, Profile) ), NAME_None)
469   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomProfileDuplicateLabel", "Duplicate Profile"), LOCTEXT("CustomProfileDuplicateToolTip", "Duplicate this profile"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Duplicate"), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchCustomProfileSelector::OnCustomProfileDuplicateClicked, Profile) ), NAME_None)
478   Вызывает MenuBuilder.AddMenuSeparator()
480   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CustomProfileDeleteLabel", "Delete Profile"), LOCTEXT("CustomProfileDeleteToolTip", "Deletes this profile"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchCustomProfileSelector::OnCustomProfileDeleteClicked, Profile) ), NAME_None)
491 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156377"></a>

## SCustomLaunchCustomProfileSelector::MakeContextMenu::__anon34915ec50702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 431 · function

```
SCustomLaunchCustomProfileSelector::MakeContextMenu::__anon34915ec50702()
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [this]
431 Вызывает OnProfileAdd.Execute()
```

<a id="sym-156378"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileEditClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 494 · function

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileEditClicked(ILauncherProfilePtr Profile)
```

AST · строки 494–504

```
496 Если ( EditPanelVisible.Get() && Model->GetSelectedProfile() == Profile)
498   Вызывает ChangeProfileEditorVisibility.ExecuteIfBound(false)
500 Иначе
502   Вызывает EditProfile(Profile)
```

<a id="sym-156379"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileDuplicateClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 506 · function

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileDuplicateClicked(ILauncherProfilePtr Profile)
```

Передаёт управление OnProfileDuplicate.ExecuteIfBound с аргументами Profile. Сам вызов записан как отдельная инструкция.

AST · строки 506–509

```
508 Вызывает OnProfileDuplicate.ExecuteIfBound(Profile)
```

<a id="sym-156380"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileDeleteClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 511 · function

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileDeleteClicked(ILauncherProfilePtr Profile)
```

Передаёт управление OnProfileDelete.ExecuteIfBound с аргументами Profile. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает OnProfileDelete.ExecuteIfBound(Profile)
```

<a id="sym-156381"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileRenameClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 516 · function

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileRenameClicked(ILauncherProfilePtr Profile)
```

Передаёт управление OnProfileRename.ExecuteIfBound с аргументами Profile. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает OnProfileRename.ExecuteIfBound(Profile)
```

<a id="sym-156382"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileEditDescriptionClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 521 · function

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileEditDescriptionClicked(ILauncherProfilePtr Profile)
```

Передаёт управление OnProfileEditDescription.ExecuteIfBound с аргументами Profile. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает OnProfileEditDescription.ExecuteIfBound(Profile)
```

<a id="sym-156383"></a>

## SCustomLaunchCustomProfileSelector::SetSelectedDevices

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 526 · function

```
void SCustomLaunchCustomProfileSelector::SetSelectedDevices(const TArray<FString> DeviceIDs,ILauncherProfilePtr Profile)
```

AST · строки 526–544

```
528 Вызывает check(Model->IsBasicLaunchProfile(Profile))
530 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = Profile->GetFirstBuildCookRun();
531 Вызывает check(BuildCookRun.IsValid())
533 Если (ensure(BuildCookRun->GetDeployedDeviceGroup() != nullptr))
535   Вызывает BuildCookRun->GetDeployedDeviceGroup()->RemoveAllDevices()
536   Перебор — for (const FString& DeviceID : DeviceIDs)
538     Вызывает BuildCookRun->GetDeployedDeviceGroup()->AddDevice(DeviceID)
540   Вызывает Model->UpdatedCookedPlatformsFromDeployDeviceProxy(Profile.ToSharedRef(), BuildCookRun.ToSharedRef())
542   Вызывает OnProfileModified.ExecuteIfBound(Profile)
```

<a id="sym-156384"></a>

## SCustomLaunchCustomProfileSelector::GetSelectedDevices

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 546 · function

```
TArray<FString> SCustomLaunchCustomProfileSelector::GetSelectedDevices(const ILauncherProfilePtr Profile) const
```

AST · строки 546–559

```
548 Вызывает check(Model->IsBasicLaunchProfile(Profile))
550 Объявляет — ILauncherProfileBuildCookRunPtr BuildCookRun = Profile->GetFirstBuildCookRun();
551 Вызывает check(BuildCookRun.IsValid())
553 Если (ensure(BuildCookRun->GetDeployedDeviceGroup() != nullptr))
555   Возвращает BuildCookRun->GetDeployedDeviceGroup()->GetDeviceIDs()
558 Возвращает TArray<FString>()
```

<a id="sym-156385"></a>

## SCustomLaunchCustomProfileSelector::OnOpenDeviceManagerClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 561 · function

```
FReply SCustomLaunchCustomProfileSelector::OnOpenDeviceManagerClicked()
```

AST · строки 561–565

```
563 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("DeviceManager"))
564 Возвращает FReply::Handled()
```

<a id="sym-156386"></a>

## SCustomLaunchCustomProfileSelector::OnEditProfileClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 567 · function

```
FReply SCustomLaunchCustomProfileSelector::OnEditProfileClicked(ILauncherProfilePtr Profile)
```

AST · строки 567–572

```
569 Вызывает EditProfile(Profile)
571 Возвращает FReply::Handled()
```

<a id="sym-156387"></a>

## SCustomLaunchCustomProfileSelector::OnCloseEditorClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 574 · function

```
FReply SCustomLaunchCustomProfileSelector::OnCloseEditorClicked()
```

AST · строки 574–579

```
576 Вызывает ChangeProfileEditorVisibility.ExecuteIfBound(false)
578 Возвращает FReply::Handled()
```

<a id="sym-156388"></a>

## SCustomLaunchCustomProfileSelector::GetCloseEditorButtonVisibility

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 581 · function

```
EVisibility SCustomLaunchCustomProfileSelector::GetCloseEditorButtonVisibility(ILauncherProfilePtr Profile) const
```

AST · строки 581–591

```
583 Если ( EditPanelVisible.Get() && Model->GetSelectedProfile() == Profile)
585   Возвращает EVisibility::Visible
587 Иначе
589   Возвращает EVisibility::Collapsed
```

<a id="sym-156389"></a>

## SCustomLaunchCustomProfileSelector::GetCustomProfileEditCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 593 · function

```
ECheckBoxState SCustomLaunchCustomProfileSelector::GetCustomProfileEditCheckState(ILauncherProfilePtr Profile) const
```

AST · строки 593–603

```
595 Если ( EditPanelVisible.Get() && Model->GetSelectedProfile() == Profile)
597   Возвращает ECheckBoxState::Checked
599 Иначе
601   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-156390"></a>

## SCustomLaunchCustomProfileSelector::EditProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 606 · function

```
void SCustomLaunchCustomProfileSelector::EditProfile(ILauncherProfilePtr Profile)
```

AST · строки 606–616

```
608 Если ( EditPanelVisible.Get() && Model->GetSelectedProfile() == Profile)
610   Вызывает ChangeProfileEditorVisibility.ExecuteIfBound(false)
612 Иначе
614   Вызывает OnProfileEdit.ExecuteIfBound(Profile)
```

<a id="sym-156391"></a>

## SCustomLaunchCustomProfileSelector::GetInlineEditButtonVisibility

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 618 · function

```
EVisibility SCustomLaunchCustomProfileSelector::GetInlineEditButtonVisibility(TSharedRef<SWidget> RowWidget,ILauncherProfilePtr Profile) const
```

AST · строки 618–632

```
620 Если (EditPanelVisible.Get())
622   Возвращает EVisibility::Collapsed
624 Иначе
624   Если (RowWidget->IsHovered())
626     Возвращает EVisibility::Visible
628   Иначе
630     Возвращает EVisibility::Hidden
```

<a id="sym-156392"></a>

## SCustomLaunchCustomProfileSelector::StartEditProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 635 · function

```
void SCustomLaunchCustomProfileSelector::StartEditProfileName(ILauncherProfilePtr Profile)
```

AST · строки 635–641

```
637 Если (Profile.IsValid() && NameEditTextBoxes.Contains(Profile))
639   Вызывает NameEditTextBoxes.FindRef(Profile)->EnterEditingMode()
```

<a id="sym-156393"></a>

## SCustomLaunchCustomProfileSelector::StartEditProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 643 · function

```
void SCustomLaunchCustomProfileSelector::StartEditProfileDescription(ILauncherProfilePtr Profile)
```

AST · строки 643–649

```
645 Если (Profile.IsValid() && DescriptionEditTextBoxes.Contains(Profile))
647   Вызывает DescriptionEditTextBoxes.FindRef(Profile)->EnterEditingMode()
```

<a id="sym-156394"></a>

## SCustomLaunchCustomProfileSelector::SetProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 652 · function

```
void SCustomLaunchCustomProfileSelector::SetProfileName(const FText & NewText,ETextCommit::Type InTextCommit,ILauncherProfilePtr Profile)
```

AST · строки 652–668

```
654 Если (Profile.IsValid())
656   Вызывает Model->GetProfileManager()->ChangeProfileName(Profile.ToSharedRef(), NewText.ToString())
658   Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
660     Вызывает StartEditProfileDescription(Profile)
662   Иначе
664     Вызывает Model->SortProfiles()
665     Вызывает RefreshCustomProfileList()
```

<a id="sym-156395"></a>

## SCustomLaunchCustomProfileSelector::SetProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.cpp, строка 670 · function

```
void SCustomLaunchCustomProfileSelector::SetProfileDescription(const FText & NewText,ETextCommit::Type InTextCommit,ILauncherProfilePtr Profile)
```

AST · строки 670–677

```
672 Если (Profile.IsValid())
674   Вызывает Profile->SetDescription(NewText.ToString())
675   Вызывает Model->GetProfileManager()->SaveJSONProfile(Profile.ToSharedRef())
```

<a id="sym-156396"></a>

## SCustomLaunchCustomProfileSelector::DECLARE_DELEGATE_OneParam

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 22 · function

```
SCustomLaunchCustomProfileSelector::DECLARE_DELEGATE_OneParam(FSetProfileEditorVisible,bool)
```

Границы Ctags · строки 22–24

```
24 Пустое тело функции.
```

<a id="sym-156397"></a>

## SCustomLaunchCustomProfileSelector::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 37 · prototype

```
void SCustomLaunchCustomProfileSelector::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-156398"></a>

## SCustomLaunchCustomProfileSelector::~SCustomLaunchCustomProfileSelector

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 38 · prototype

```
SCustomLaunchCustomProfileSelector::~SCustomLaunchCustomProfileSelector()
```

[Разбор связанной реализации](symbols-0157.md#sym-156360)

<a id="sym-156399"></a>

## SCustomLaunchCustomProfileSelector::StartEditProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 40 · prototype

```
void SCustomLaunchCustomProfileSelector::StartEditProfileName(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156392)

<a id="sym-156400"></a>

## SCustomLaunchCustomProfileSelector::StartEditProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 41 · prototype

```
void SCustomLaunchCustomProfileSelector::StartEditProfileDescription(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156393)

<a id="sym-156401"></a>

## SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 56 · prototype

```
TSharedRef<ITableRow> SCustomLaunchCustomProfileSelector::GenerateCustomProfileRow(ILauncherProfilePtr Profile,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-156402"></a>

## SCustomLaunchCustomProfileSelector::GetProfileImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 57 · prototype

```
const FSlateBrush * SCustomLaunchCustomProfileSelector::GetProfileImage(ILauncherProfilePtr Profile) const
```

Реализация для этой записи пока не установлена.

<a id="sym-156403"></a>

## SCustomLaunchCustomProfileSelector::GetRowColor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 58 · prototype

```
FSlateColor SCustomLaunchCustomProfileSelector::GetRowColor(TSharedRef<SLauncherTableRow> TableRow) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156370)

<a id="sym-156404"></a>

## SCustomLaunchCustomProfileSelector::OnSelectionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 60 · prototype

```
void SCustomLaunchCustomProfileSelector::OnSelectionChanged(ILauncherProfilePtr Profile,ESelectInfo::Type SelectionMode)
```

[Разбор связанной реализации](symbols-0157.md#sym-156371)

<a id="sym-156405"></a>

## SCustomLaunchCustomProfileSelector::OnProfileSelected

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 61 · prototype

```
void SCustomLaunchCustomProfileSelector::OnProfileSelected(const ILauncherProfilePtr & NewProfile,const ILauncherProfilePtr & OldProfile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156372)

<a id="sym-156406"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 62 · prototype

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileAdded(const ILauncherProfileRef & AddedProfile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156373)

<a id="sym-156407"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 63 · prototype

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileRemoved(const ILauncherProfileRef & RemovedProfile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156374)

<a id="sym-156408"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileEditClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 64 · prototype

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileEditClicked(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156378)

<a id="sym-156409"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileDuplicateClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 65 · prototype

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileDuplicateClicked(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156379)

<a id="sym-156410"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileDeleteClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 66 · prototype

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileDeleteClicked(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156380)

<a id="sym-156411"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileRenameClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 67 · prototype

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileRenameClicked(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156381)

<a id="sym-156412"></a>

## SCustomLaunchCustomProfileSelector::OnCustomProfileEditDescriptionClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 68 · prototype

```
void SCustomLaunchCustomProfileSelector::OnCustomProfileEditDescriptionClicked(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156382)

<a id="sym-156413"></a>

## SCustomLaunchCustomProfileSelector::OnOpenDeviceManagerClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 69 · prototype

```
FReply SCustomLaunchCustomProfileSelector::OnOpenDeviceManagerClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156385)

<a id="sym-156414"></a>

## SCustomLaunchCustomProfileSelector::OnEditProfileClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 70 · prototype

```
FReply SCustomLaunchCustomProfileSelector::OnEditProfileClicked(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156386)

<a id="sym-156415"></a>

## SCustomLaunchCustomProfileSelector::OnCloseEditorClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 71 · prototype

```
FReply SCustomLaunchCustomProfileSelector::OnCloseEditorClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156387)

<a id="sym-156416"></a>

## SCustomLaunchCustomProfileSelector::GetInlineEditButtonVisibility

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 72 · prototype

```
EVisibility SCustomLaunchCustomProfileSelector::GetInlineEditButtonVisibility(TSharedRef<SWidget> RowWidget,ILauncherProfilePtr Profile) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156391)

<a id="sym-156417"></a>

## SCustomLaunchCustomProfileSelector::GetCloseEditorButtonVisibility

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 73 · prototype

```
EVisibility SCustomLaunchCustomProfileSelector::GetCloseEditorButtonVisibility(ILauncherProfilePtr Profile) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156388)

<a id="sym-156418"></a>

## SCustomLaunchCustomProfileSelector::GetCustomProfileEditCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 74 · prototype

```
ECheckBoxState SCustomLaunchCustomProfileSelector::GetCustomProfileEditCheckState(ILauncherProfilePtr Profile) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156389)

<a id="sym-156419"></a>

## SCustomLaunchCustomProfileSelector::RefreshCustomProfileList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 76 · prototype

```
void SCustomLaunchCustomProfileSelector::RefreshCustomProfileList()
```

[Разбор связанной реализации](symbols-0157.md#sym-156375)

<a id="sym-156420"></a>

## SCustomLaunchCustomProfileSelector::SetSelectedDevices

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 78 · prototype

```
void SCustomLaunchCustomProfileSelector::SetSelectedDevices(const TArray<FString> DeviceIDs,ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156383)

<a id="sym-156421"></a>

## SCustomLaunchCustomProfileSelector::GetSelectedDevices

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 79 · prototype

```
TArray<FString> SCustomLaunchCustomProfileSelector::GetSelectedDevices(const ILauncherProfilePtr Profile) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156384)

<a id="sym-156422"></a>

## SCustomLaunchCustomProfileSelector::MakeContextMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 81 · prototype

```
TSharedPtr<SWidget> SCustomLaunchCustomProfileSelector::MakeContextMenu()
```

[Разбор связанной реализации](symbols-0157.md#sym-156376)

<a id="sym-156423"></a>

## SCustomLaunchCustomProfileSelector::EditProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 82 · prototype

```
void SCustomLaunchCustomProfileSelector::EditProfile(ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156390)

<a id="sym-156424"></a>

## SCustomLaunchCustomProfileSelector::SetProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 84 · prototype

```
void SCustomLaunchCustomProfileSelector::SetProfileName(const FText & NewText,ETextCommit::Type InTextCommit,ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156394)

<a id="sym-156425"></a>

## SCustomLaunchCustomProfileSelector::SetProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchCustomProfileSelector.h, строка 85 · prototype

```
void SCustomLaunchCustomProfileSelector::SetProfileDescription(const FText & NewText,ETextCommit::Type InTextCommit,ILauncherProfilePtr Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156395)

<a id="sym-156426"></a>

## SCustomLaunchProfilesPanel::SCustomLaunchProfilesPanel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 43 · function

```
SCustomLaunchProfilesPanel::SCustomLaunchProfilesPanel()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-156427"></a>

## SCustomLaunchProfilesPanel::~SCustomLaunchProfilesPanel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 48 · function

```
SCustomLaunchProfilesPanel::~SCustomLaunchProfilesPanel()
```

AST · строки 48–54

```
50 Если (Model.IsValid())
52   Вызывает Model->OnProfileSelected().RemoveAll(this)
```

<a id="sym-156428"></a>

## SCustomLaunchProfilesPanel::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 58 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchProfilesPanel::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

AST · строки 58–139

```
60 Записывает в Model значение InModel
61 Записывает в OnProfileLaunchClicked значение InArgs._OnProfileLaunchClicked
63 Объявляет — TSharedPtr<ProjectLauncher::FLaunchLogTextLayoutMarshaller> LaunchLogTextMarshaller = MakeShared<ProjectLauncher::FLaunchLogTextLayoutMarshaller>(InModel);
64 Записывает в OutputLog значение SNew(SCustomLaunchOutputLog, InModel, LaunchLogTextMarshaller.ToSharedRef())
65 Операция — ChildSlot [ SAssignNew(LogAreaSplitter, SSplitter) .Orientation(Orient_Vertical) .PhysicalSplitterHandleSize(8) .Style(FAppStyle::Get(), "SplitterPanel") // profile editor +SSplitter::Slot() .Resizable(false) [ CreateProfilesPanel() ] // bottom-docked log, for referencing the most recently completed build +SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::SizeToContent) .Resizable(false) [ SAssignNew(LogExpandableArea, SExpandableArea) .InitiallyCollapsed(true) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) .OnAreaExpansionChanged(this, &SCustomLaunchProfilesPanel::OnLogAreaExpansionChanged) .Padding(FMargin(0,8,0,0)) .HeaderContent() [ SNew(SHorizontalBox) // output log title +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("OutputLogAreaTitle", "Output Log")) ] // output log filter box +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ OutputLog->CreateFilterWidget() ] ] .BodyContent() [ OutputLog.ToSharedRef() ] ] ]
120 Записывает в bIsEditorOpen значение GConfig->GetBoolOrDefault(Model->GetConfigSection(), WasEditorOpenKey, false, Model->GetConfigIni())
121 Вызывает SetProfileEditorVisible(bIsEditorOpen)
124 Вызывает Model->OnProfileSelected().AddSP(this, &SCustomLaunchProfilesPanel::OnProfileSelected)
127 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { ILauncherProfilePtr SelectedProfile = Model->GetSelectedProfile(); if (!SelectedProfile.IsValid()) { Model->SelectProfile(Model->GetBasicLaunchProfile()); } else { PropertyEditor->SetProfile(SelectedProfile); } })
```

<a id="sym-156429"></a>

## SCustomLaunchProfilesPanel::Construct::__anona030ccac0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 128 · function

```
SCustomLaunchProfilesPanel::Construct::__anona030ccac0202()
```

Лямбда AST · строки 128–138

```
127 Захват лямбды — [this]
129 Объявляет — ILauncherProfilePtr SelectedProfile = Model->GetSelectedProfile();
130 Если (!SelectedProfile.IsValid())
132   Вызывает Model->SelectProfile(Model->GetBasicLaunchProfile())
134 Иначе
136   Вызывает PropertyEditor->SetProfile(SelectedProfile)
```

<a id="sym-156430"></a>

## SCustomLaunchProfilesPanel::CreateProfilesPanel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 144 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfilesPanel()
```

AST · строки 144–252

```
146 Объявляет — TSharedPtr<SVerticalBox> ProfilesPanel = SNew(SVerticalBox);
149 Если (!GIsEditor)
151   Операция — ProfilesPanel->AddSlot() .AutoHeight() .Padding(8,8,8,0) [ SNew(SHorizontalBox) // Default Project selector label +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(STextBlock) .Text(LOCTEXT("DefaultProjectSelectLabel", "Default Project")) ] // Default Project selector +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2,0) [ SNew(SCustomLaunchProjectCombo) .OnSelectionChanged(this, &SCustomLaunchProfilesPanel::SetDefaultProjectPath) .SelectedProject(this, &SCustomLaunchProfilesPanel::GetDefaultProjectPath) .ShowAnyProjectOption(false) ] // Default Build Target selector +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2,0) [ SNew(SCustomLaunchBuildTargetCombo, Model.ToSharedRef()) .OnSelectionChanged(this, &SCustomLaunchProfilesPanel::SetDefaultBuildTarget) .SelectedBuildTargets(this, &SCustomLaunchProfilesPanel::GetDefaultBuildTarget) .SelectedProject(this, &SCustomLaunchProfilesPanel::GetDefaultProjectPath) .IsEnabled_Lambda( [this]() { return !Model->GetSelectedProfile().IsValid() || Model->AreProjectSettingsReady(Model->GetSelectedProfile().ToSharedRef() ); } ) ] // Spacing +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] // Link to legacy Project Launcher +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(SHyperlink) .OnNavigate_Lambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FTabId("LegacyProjectLauncher")); } ) .Text(LOCTEXT("OpenLegacyProjectLauncher","Open Legacy Project Launcher (deprecated)")) .ToolTipText(LOCTEXT("OpenLegacyProjectLauncherTip", "Opens the legacy Project Launcher tab (note: this tool is deprecated)")) ] ]
215 Операция — ProfilesPanel->AddSlot() .AutoHeight() .Padding(8,8,8,0) [ CreateProfileEditorToolbarWidget() ]
223 Операция — ProfilesPanel->AddSlot() .FillHeight(1) .Padding(8,8,8,0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ChildWindow.Background")) .Padding(0) [ SAssignNew(ProfileEditorSplitter, SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(8) .Style(FAppStyle::Get(), "SplitterPanel") // current profile selection panel +SSplitter::Slot() [ CreateProfileSelectorWidget() ] // Profile editor panel +SSplitter::Slot() [ CreateProfileEditorWidget() ] ] ]
250 Возвращает ProfilesPanel.ToSharedRef()
```

<a id="sym-156431"></a>

## SCustomLaunchProfilesPanel::CreateProfilesPanel::__anona030ccac0302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 190 · function

```
SCustomLaunchProfilesPanel::CreateProfilesPanel::__anona030ccac0302()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает !Model->GetSelectedProfile().IsValid() || Model->AreProjectSettingsReady(Model->GetSelectedProfile().ToSharedRef() )
```

<a id="sym-156432"></a>

## SCustomLaunchProfilesPanel::CreateProfilesPanel::__anona030ccac0402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 207 · function

```
SCustomLaunchProfilesPanel::CreateProfilesPanel::__anona030ccac0402()
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — []
207 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("LegacyProjectLauncher"))
```

<a id="sym-156433"></a>

## SCustomLaunchProfilesPanel::CreateProfileSelectorWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 258 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfileSelectorWidget()
```

AST · строки 258–333

```
260 Возвращает SNew(SVerticalBox) // top banner +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) [ SNew(SHorizontalBox) // bannel label +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(6,2) [ SNew(STextBlock) .Text(LOCTEXT("ProfilesLabel", "Launch Profiles")) ] // new profile button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4,2) [ SNew(SButton) .OnClicked(this, &SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked) .ToolTipText(LOCTEXT("NewProfileToolTip", "Create a new custom profile")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1) [ SNew(STextBlock) .Text(LOCTEXT("CustomizeProfileLabel", "Create Launch Profile")) ] ] ] ] ] // profiles list +SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(ProfileSelector, SCustomLaunchCustomProfileSelector, Model.ToSharedRef()) .OnProfileAdd(this, &SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked) .OnProfileDelete(this, &SCustomLaunchProfilesPanel::OnProfileDelete) .OnProfileDuplicate(this, &SCustomLaunchProfilesPanel::OnProfileDuplicate) .OnProfileEdit(this, &SCustomLaunchProfilesPanel::OnProfileEdit) .OnProfileRename(this, &SCustomLaunchProfilesPanel::OnProfileRename) .OnProfileEditDescription(this, &SCustomLaunchProfilesPanel::OnProfileEditDescription) .OnProfileModified(this, &SCustomLaunchProfilesPanel::OnProfileModified) .ChangeProfileEditorVisibility(this, &SCustomLaunchProfilesPanel::SetProfileEditorVisible) .EditPanelVisible(this, &SCustomLaunchProfilesPanel::IsProfileEditorVisible) ]
```

<a id="sym-156434"></a>

## SCustomLaunchProfilesPanel::CreateProfileEditorWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 338 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfileEditorWidget()
```

AST · строки 338–425

```
340 Записывает в PropertyEditor значение SNew(SCustomLaunchCustomProfileEditor, Model.ToSharedRef())
342 Возвращает SNew(SVerticalBox) .Visibility_Lambda( [this] { return Model->GetSelectedProfile().IsValid() && IsProfileEditorVisible() ? EVisibility::Visible :EVisibility::Collapsed; } ) // extensions button bar +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) .Visibility(this, &SCustomLaunchProfilesPanel::GetExtensionsBarVisibility) [ SNew(SHorizontalBox) // bannel label +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(6,2) [ SNew(STextBlock) .Text(LOCTEXT("TasksLabel", "Launch Tasks")) ] // new task button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4,2) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "ComboButton") .ButtonStyle(FAppStyle::Get(), "Button") .ToolTipText(LOCTEXT("CommandsToolTip", "Configure the commands to run.")) .OnGetMenuContent(PropertyEditor.ToSharedRef(), &SCustomLaunchCustomProfileEditor::MakeCommandsMenu) .MenuPlacement(MenuPlacement_ComboBoxRight) .HasDownArrow(false) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1,3) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1,3) [ SNew(STextBlock) .Text(LOCTEXT("CommandsLabel", "Add Task")) ] ] ] ] ] // advanced profile warning banner +SVerticalBox::Slot() .AutoHeight() [ CreateAdvancedProfileWarningWidget() ] // profile property editor +SVerticalBox::Slot() .FillHeight(1) [ SNew(SScrollBorder, PropertyEditor.ToSharedRef()) [ PropertyEditor.ToSharedRef() ] ]
```

<a id="sym-156435"></a>

## SCustomLaunchProfilesPanel::CreateProfileEditorWidget::__anona030ccac0502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 343 · function

```
SCustomLaunchProfilesPanel::CreateProfileEditorWidget::__anona030ccac0502
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [this]
343 Возвращает Model->GetSelectedProfile().IsValid() && IsProfileEditorVisible() ? EVisibility::Visible :EVisibility::Collapsed
```

<a id="sym-156436"></a>

## SCustomLaunchProfilesPanel::CreateProfileEditorToolbarWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 429 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfileEditorToolbarWidget()
```

AST · строки 429–520

```
431 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) .Padding(16) [ SNew(SVerticalBox) // profile details & control buttons +SVerticalBox::Slot() .Padding(0) [ SNew(SHorizontalBox) // profile icon +SHorizontalBox::Slot() .AutoWidth() .Padding(4,0) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(44,44)) .Image( this, &SCustomLaunchProfilesPanel::GetSelectedProfileImage ) ] // profile details +SHorizontalBox::Slot() .FillWidth(1) .Padding(4) [ SNew(SVerticalBox) // profile name +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text( this, &SCustomLaunchProfilesPanel::GetSelectedProfileName ) .OverflowPolicy(ETextOverflowPolicy::Clip) ] // profile description +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text( this, &SCustomLaunchProfilesPanel::GetSelectedProfileDescription ) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] // launch button +SHorizontalBox::Slot() .AutoWidth() .Padding(4,0,0,0) .VAlign(VAlign_Top) [ SNew(SButton) .OnClicked( this, &SCustomLaunchProfilesPanel::OnLaunchButtonClicked ) .IsEnabled( this, &SCustomLaunchProfilesPanel::IsLaunchButtonEnabled ) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .ToolTipText( this, &SCustomLaunchProfilesPanel::GetLaunchButtonToolTipText ) .ContentPadding(4) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1,0) [ SNew(SImage) .Image( this, &SCustomLaunchProfilesPanel::GetLaunchButtonImage ) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1,0) [ SNew(STextBlock) .Text(LOCTEXT("DeviceProxyLaunchButton", "Launch")) ] ] ] ] ]
```

<a id="sym-156437"></a>

## SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 524 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget()
```

AST · строки 524–578

```
526 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.LightGroupBorder")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Warning")) .Visibility_Lambda( [this]() { return Model->GetSelectedProfile().IsValid() && Model->IsAdvancedProfile(Model->GetSelectedProfile().ToSharedRef()) ? EVisibility::Visible : EVisibility::Collapsed; }) .Padding(4) [ SNew(SHorizontalBox) // Notice +SHorizontalBox::Slot() .FillWidth(1) .Padding(16, 0) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .Text(LOCTEXT("AdvancedProfileWarning", "Profile contains advanced/legacy settings")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .Text(LOCTEXT("AdvancedProfileWarningDetail", "These settings may be multiple cook platforms or unsupported packaging, deployment or launch modes. Please use Legacy Project Launcher to edit the advanced properties in this profile.")) .AutoWrapText(true) ] ] // Button +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked_Lambda( []() { FGlobalTabmanager::Get()->TryInvokeTab(FTabId("LegacyProjectLauncher")); return FReply::Handled(); }) .ButtonStyle(FProjectLauncherStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("OpenDeviceProjectLauncherTip", "Open the legacy Project Launcher.")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Launcher.TabIcon")) ] ] ]
```

<a id="sym-156438"></a>

## SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget::__anona030ccac0602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 529 · function

```
SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget::__anona030ccac0602()
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — [this]
529 Возвращает Model->GetSelectedProfile().IsValid() && Model->IsAdvancedProfile(Model->GetSelectedProfile().ToSharedRef()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-156439"></a>

## SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget::__anona030ccac0702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 568 · function

```
SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget::__anona030ccac0702()
```

Лямбда AST · строки 568–568

```
568 Захват лямбды — []
568 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("LegacyProjectLauncher"))
568 Возвращает FReply::Handled()
```

<a id="sym-156440"></a>

## SCustomLaunchProfilesPanel::GetExtensionsBarVisibility

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 582 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION EVisibility SCustomLaunchProfilesPanel::GetExtensionsBarVisibility() const
```

AST · строки 582–592

```
584 Если (IsProfileEditorVisible() && Model->AreExtensionsEnabled())
586   Возвращает EVisibility::Visible
588 Иначе
590   Возвращает EVisibility::Collapsed
```

<a id="sym-156441"></a>

## SCustomLaunchProfilesPanel::OnProfileEdit

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 595 · function

```
void SCustomLaunchProfilesPanel::OnProfileEdit(const ILauncherProfilePtr & Profile)
```

AST · строки 595–599

```
597 Вызывает Model->SelectProfile(Profile)
598 Вызывает SetProfileEditorVisible(true)
```

<a id="sym-156442"></a>

## SCustomLaunchProfilesPanel::OnProfileDelete

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 604 · function

```
void SCustomLaunchProfilesPanel::OnProfileDelete(const ILauncherProfilePtr & Profile)
```

AST · строки 604–615

```
606 Если (Profile.IsValid() && !Model->IsBasicLaunchProfile(Profile))
608   Объявляет — FText MessageText = LOCTEXT("ProfileDeleteConfirm", "Are you sure you want to delete this profile?");
609   Если (ProjectLauncher::GetUserConfirmation(MessageText, FText::FromString(*Profile->GetName()), false))
611     Вызывает Model->GetProfileManager()->RemoveProfile(Profile.ToSharedRef())
612     Вызывает Model->SelectProfile(Model->GetBasicLaunchProfile())
```

<a id="sym-156443"></a>

## SCustomLaunchProfilesPanel::OnProfileDuplicate

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 618 · function

```
void SCustomLaunchProfilesPanel::OnProfileDuplicate(const ILauncherProfilePtr & Profile)
```

AST · строки 618–634

```
620 Если (Profile.IsValid() && !Model->IsBasicLaunchProfile(Profile))
622   Объявляет — ILauncherProfilePtr NewProfile = Model->CloneCustomProfile(Profile.ToSharedRef());
624   Если (NewProfile.IsValid())
626     Вызывает Model->GetProfileManager()->AddProfile(NewProfile.ToSharedRef())
628     Вызывает Model->SelectProfile(NewProfile)
629     Вызывает SetProfileEditorVisible(true)
631     Вызывает ProfileSelector->StartEditProfileName(NewProfile)
```

<a id="sym-156444"></a>

## SCustomLaunchProfilesPanel::OnProfileRename

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 636 · function

```
void SCustomLaunchProfilesPanel::OnProfileRename(const ILauncherProfilePtr & Profile)
```

AST · строки 636–644

```
638 Если (Profile.IsValid() && !Model->IsBasicLaunchProfile(Profile))
640   Вызывает Model->SelectProfile(Profile)
642   Вызывает ProfileSelector->StartEditProfileName(Profile)
```

<a id="sym-156445"></a>

## SCustomLaunchProfilesPanel::OnProfileEditDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 646 · function

```
void SCustomLaunchProfilesPanel::OnProfileEditDescription(const ILauncherProfilePtr & Profile)
```

AST · строки 646–654

```
648 Если (Profile.IsValid() && !Model->IsBasicLaunchProfile(Profile))
650   Вызывает Model->SelectProfile(Profile)
652   Вызывает ProfileSelector->StartEditProfileDescription(Profile)
```

<a id="sym-156446"></a>

## SCustomLaunchProfilesPanel::OnProfileSave

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 657 · function

```
void SCustomLaunchProfilesPanel::OnProfileSave(const ILauncherProfilePtr & Profile)
```

AST · строки 657–667

```
659 Если (Profile.IsValid() && !Model->IsBasicLaunchProfile(Profile))
661   Вызывает Model->GetProfileManager()->AddProfile(Profile.ToSharedRef())
663 Иначе
665   Вызывает checkNoEntry()
```

<a id="sym-156447"></a>

## SCustomLaunchProfilesPanel::OnLaunchButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 671 · function

```
FReply SCustomLaunchProfilesPanel::OnLaunchButtonClicked()
```

AST · строки 671–675

```
673 Вызывает OnProfileLaunchClicked.ExecuteIfBound(Model->GetSelectedProfile())
674 Возвращает FReply::Handled()
```

<a id="sym-156448"></a>

## SCustomLaunchProfilesPanel::IsLaunchButtonEnabled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 677 · function

```
bool SCustomLaunchProfilesPanel::IsLaunchButtonEnabled() const
```

AST · строки 677–681

```
679 Объявляет — ILauncherProfilePtr Profile = Model->GetSelectedProfile();
680 Возвращает Profile.IsValid() && Profile->IsValidForLaunch()
```

<a id="sym-156449"></a>

## SCustomLaunchProfilesPanel::GetLaunchButtonToolTipText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 683 · function

```
FText SCustomLaunchProfilesPanel::GetLaunchButtonToolTipText() const
```

AST · строки 683–687

```
685 Объявляет — ILauncherProfilePtr Profile = Model->GetSelectedProfile();
686 Возвращает ProjectLauncher::GetProfileLaunchErrorMessage(Profile, true)
```

<a id="sym-156450"></a>

## SCustomLaunchProfilesPanel::GetLaunchButtonImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 689 · function

```
const FSlateBrush * SCustomLaunchProfilesPanel::GetLaunchButtonImage() const
```

AST · строки 689–734

```
691 Объявляет — ILauncherProfilePtr Profile = Model->GetSelectedProfile();
693 Если (!IsLaunchButtonEnabled())
695   Возвращает FAppStyle::Get().GetBrush("Icons.Error")
697 Иначе
697   Если (Profile->GetAutomatedTests().Num() > 0)
699     Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.TestAutomation")
701   Иначе
701     Если (Profile->GetBuildCookRunCommands().Num() != 1)
703       Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Launch")
706     Иначе
706       Если (Profile->GetFirstBuildCookRun()->GetLaunchMode() != ELauncherProfileLaunchModes::DoNotLaunch)
708         Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Launch")
710       Иначе
710         Если (Profile->GetFirstBuildCookRun()->GetDeploymentMode() != ELauncherProfileDeploymentModes::DoNotDeploy)
712           Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Deploy")
714         Иначе
714           Если (Profile->GetFirstBuildCookRun()->GetPackagingMode() != ELauncherProfilePackagingModes::DoNotPackage)
716             Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Package")
718           Иначе
718             Если (Profile->GetFirstBuildCookRun()->GetCookMode() != ELauncherProfileCookModes::DoNotCook)
720               Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Cook")
722             Иначе
722               Если (Profile->GetFirstBuildCookRun()->GetBuildMode() != ELauncherProfileBuildModes::DoNotBuild)
724                 Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Build")
726               Иначе
726                 Если (Profile->GetFirstBuildCookRun()->IsImportingZenSnapshot())
728                   Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Zen")
730                 Иначе
732                   Возвращает FProjectLauncherStyle::Get().GetBrush("Icons.Task.Launch")
```

<a id="sym-156451"></a>

## SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 738 · function

```
FReply SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked()
```

AST · строки 738–754

```
741 Объявляет — ILauncherProfileRef NewProfile = Model->CreateCustomProfile(TEXT("New Profile"));
742 Вызывает NewProfile->AssignId()
743 Вызывает Model->GetProfileManager()->AddProfile(NewProfile)
745 Вызывает Model->SelectProfile(NewProfile)
748 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, NewProfile]() { ProfileSelector->StartEditProfileName(NewProfile.ToSharedPtr()); })
753 Возвращает FReply::Handled()
```

<a id="sym-156452"></a>

## SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked::__anona030ccac0802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 749 · function

```
SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked::__anona030ccac0802()
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this, NewProfile]
750 Вызывает ProfileSelector->StartEditProfileName(NewProfile.ToSharedPtr())
```

<a id="sym-156453"></a>

## SCustomLaunchProfilesPanel::OnOpenDeviceManagerClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 756 · function

```
FReply SCustomLaunchProfilesPanel::OnOpenDeviceManagerClicked()
```

AST · строки 756–760

```
758 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("DeviceManager"))
759 Возвращает FReply::Handled()
```

<a id="sym-156454"></a>

## SCustomLaunchProfilesPanel::OnProfileSelected

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 762 · function

```
void SCustomLaunchProfilesPanel::OnProfileSelected(const ILauncherProfilePtr & NewProfile,const ILauncherProfilePtr & OldProfile)
```

AST · строки 762–772

```
764 Если (NewProfile.IsValid() && !Model->IsAdvancedProfile(NewProfile.ToSharedRef()))
766   Вызывает PropertyEditor->SetProfile(NewProfile)
768 Иначе
770   Вызывает PropertyEditor->SetProfile(nullptr)
```

<a id="sym-156455"></a>

## SCustomLaunchProfilesPanel::OnProfileModified

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 774 · function

```
void SCustomLaunchProfilesPanel::OnProfileModified(const ILauncherProfilePtr & Profile)
```

AST · строки 774–780

```
776 Если (!Model->IsBasicLaunchProfile(Profile.ToSharedRef()))
778   Вызывает Model->GetProfileManager()->SaveJSONProfile(Profile.ToSharedRef())
```

<a id="sym-156456"></a>

## SCustomLaunchProfilesPanel::OnProfileLaunchComplete

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 784 · function

```
void SCustomLaunchProfilesPanel::OnProfileLaunchComplete()
```

Передаёт управление OutputLog->RefreshLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 784–787

```
786 Вызывает OutputLog->RefreshLog()
```

<a id="sym-156457"></a>

## SCustomLaunchProfilesPanel::OnLogAreaExpansionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 790 · function

```
void SCustomLaunchProfilesPanel::OnLogAreaExpansionChanged(bool bExpanded)
```

AST · строки 790–796

```
792 Вызывает LogAreaSplitter->SlotAt(1).SetSizingRule( bExpanded ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent )
794 Вызывает LogAreaSplitter->SlotAt(0).SetResizable(bExpanded)
795 Вызывает LogAreaSplitter->SlotAt(1).SetResizable(bExpanded)
```

<a id="sym-156458"></a>

## SCustomLaunchProfilesPanel::GetSelectedProfileImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 798 · function

```
const FSlateBrush * SCustomLaunchProfilesPanel::GetSelectedProfileImage() const
```

AST · строки 798–809

```
800 Если (Model->GetSelectedProfile().IsValid() && Model->IsAdvancedProfile(Model->GetSelectedProfile().ToSharedRef()))
802   Возвращает FAppStyle::GetBrush("Icons.Warning.Large")
804 Иначе
806   Объявляет — TArray<const PlatformInfo::FTargetPlatformInfo*> PlatformInfos = Model->GetPlatformInfosForAllCommands(Model->GetSelectedProfile());
807   Возвращает FProjectLauncherStyle::GetProfileBrushForPlatforms(PlatformInfos, EPlatformIconSize::Large)
```

<a id="sym-156459"></a>

## SCustomLaunchProfilesPanel::IsSelectedProfileReadOnly

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 811 · function

```
bool SCustomLaunchProfilesPanel::IsSelectedProfileReadOnly() const
```

AST · строки 811–814

```
813 Возвращает !Model->GetSelectedProfile().IsValid() || Model->IsBasicLaunchProfile(Model->GetSelectedProfile())
```

<a id="sym-156460"></a>

## SCustomLaunchProfilesPanel::GetSelectedProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 816 · function

```
FText SCustomLaunchProfilesPanel::GetSelectedProfileName() const
```

AST · строки 816–836

```
818 Если (Model->IsBasicLaunchProfile(Model->GetSelectedProfile()))
820   Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = Model->GetDeviceProxy(Model->GetSelectedProfile()->GetFirstBuildCookRun().ToSharedRef());
821   Если (DeviceProxy.IsValid())
823     Возвращает FText::FromString(DeviceProxy->GetName())
825   Иначе
827     Возвращает LOCTEXT("NoDevice", "No Device")
830 Иначе
830   Если (Model->GetSelectedProfile().IsValid())
832     Возвращает FText::FromString(Model->GetSelectedProfile()->GetName())
835 Возвращает FText::GetEmpty()
```

<a id="sym-156461"></a>

## SCustomLaunchProfilesPanel::GetSelectedProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 840 · function

```
FText SCustomLaunchProfilesPanel::GetSelectedProfileDescription() const
```

AST · строки 840–860

```
842 Если (Model->IsBasicLaunchProfile(Model->GetSelectedProfile()))
844   Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = Model->GetDeviceProxy(Model->GetSelectedProfile()->GetFirstBuildCookRun().ToSharedRef());
845   Если (DeviceProxy.IsValid())
847     Возвращает DeviceProxy->GetPlatformDisplayName(NAME_None)
849   Иначе
851     Возвращает FText::GetEmpty()
854 Иначе
854   Если (Model->GetSelectedProfile().IsValid())
856     Возвращает FText::FromString(Model->GetSelectedProfile()->GetDescription())
859 Возвращает FText::GetEmpty()
```

<a id="sym-156462"></a>

## SCustomLaunchProfilesPanel::SetProfileEditorVisibleCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 866 · function

```
void SCustomLaunchProfilesPanel::SetProfileEditorVisibleCheckState(const ECheckBoxState NewCheckState)
```

Передаёт управление SetProfileEditorVisible с аргументами  NewCheckState == ECheckBoxState::Checked . Сам вызов записан как отдельная инструкция.

AST · строки 866–869

```
868 Вызывает SetProfileEditorVisible( NewCheckState == ECheckBoxState::Checked )
```

<a id="sym-156463"></a>

## SCustomLaunchProfilesPanel::GetProfileEditorVisibleCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 871 · function

```
ECheckBoxState SCustomLaunchProfilesPanel::GetProfileEditorVisibleCheckState() const
```

AST · строки 871–874

```
873 Возвращает IsProfileEditorVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156464"></a>

## SCustomLaunchProfilesPanel::SetProfileEditorVisible

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 876 · function

```
void SCustomLaunchProfilesPanel::SetProfileEditorVisible(bool bVisible)
```

AST · строки 876–891

```
878 Если (ProfileEditorSplitter.IsValid())
880   Вызывает ProfileEditorSplitter->SlotAt(1).SetSizingRule( bVisible ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent )
882   Вызывает ProfileEditorSplitter->SlotAt(0).SetResizable(bVisible)
883   Вызывает ProfileEditorSplitter->SlotAt(1).SetResizable(bVisible)
885   Если (bIsEditorOpen != bVisible)
887     Записывает в bIsEditorOpen значение bVisible
888     Вызывает GConfig->SetBool(Model->GetConfigSection(), WasEditorOpenKey, bIsEditorOpen, Model->GetConfigIni())
```

<a id="sym-156465"></a>

## SCustomLaunchProfilesPanel::IsProfileEditorVisible

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 893 · function

```
bool SCustomLaunchProfilesPanel::IsProfileEditorVisible() const
```

AST · строки 893–897

```
895 Возвращает !ProfileEditorSplitter.IsValid() || ProfileEditorSplitter->SlotAt(1).CanBeResized()
```

<a id="sym-156466"></a>

## SCustomLaunchProfilesPanel::SetDefaultProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 900 · function

```
void SCustomLaunchProfilesPanel::SetDefaultProjectPath(FString ProjectPath)
```

AST · строки 900–904

```
902 Вызывает Model->GetProfileManager()->SetProjectPath(ProjectPath)
903 Вызывает Model->GetProfileManager()->SetBuildTarget(FString())
```

<a id="sym-156467"></a>

## SCustomLaunchProfilesPanel::GetDefaultProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 906 · function

```
FString SCustomLaunchProfilesPanel::GetDefaultProjectPath() const
```

AST · строки 906–909

```
908 Возвращает Model->GetProfileManager()->GetProjectPath()
```

<a id="sym-156468"></a>

## SCustomLaunchProfilesPanel::SetDefaultBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 911 · function

```
void SCustomLaunchProfilesPanel::SetDefaultBuildTarget(TArray<FString> BuildTargets)
```

AST · строки 911–924

```
913 Объявляет — FString BuildTarget = (BuildTargets.Num() > 0) ? BuildTargets[0] : FString();
915 Вызывает Model->GetProfileManager()->SetBuildTarget(BuildTarget)
917 Если (Model->GetSelectedProfile().IsValid())
919   Перебор — for (const ILauncherProfileBuildCookRunRef& BuildCookRun : Model->GetSelectedProfile()->GetBuildCookRunCommands())
921     Вызывает Model->UpdateCookedPlatformsFromBuildTarget(Model->GetSelectedProfile().ToSharedRef(), BuildCookRun)
```

<a id="sym-156469"></a>

## SCustomLaunchProfilesPanel::GetDefaultBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.cpp, строка 926 · function

```
TArray<FString> SCustomLaunchProfilesPanel::GetDefaultBuildTarget() const
```

AST · строки 926–929

```
928 Возвращает TArray<FString>{Model->GetProfileManager()->GetBuildTarget()}
```

<a id="sym-156470"></a>

## SCustomLaunchProfilesPanel::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 18 · function

```
SCustomLaunchProfilesPanel::SLATE_BEGIN_ARGS(SCustomLaunchProfilesPanel)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-156471"></a>

## SCustomLaunchProfilesPanel::SCustomLaunchProfilesPanel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 23 · prototype

```
SCustomLaunchProfilesPanel::SCustomLaunchProfilesPanel()
```

[Разбор связанной реализации](symbols-0157.md#sym-156426)

<a id="sym-156472"></a>

## SCustomLaunchProfilesPanel::~SCustomLaunchProfilesPanel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 24 · prototype

```
SCustomLaunchProfilesPanel::~SCustomLaunchProfilesPanel()
```

[Разбор связанной реализации](symbols-0157.md#sym-156427)

<a id="sym-156473"></a>

## SCustomLaunchProfilesPanel::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 27 · prototype

```
void SCustomLaunchProfilesPanel::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-156474"></a>

## SCustomLaunchProfilesPanel::OnProfileLaunchComplete

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 29 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileLaunchComplete()
```

[Разбор связанной реализации](symbols-0157.md#sym-156456)

<a id="sym-156475"></a>

## SCustomLaunchProfilesPanel::CreateProfilesPanel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 32 · prototype

```
TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfilesPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-156476"></a>

## SCustomLaunchProfilesPanel::CreateProfileSelectorWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 34 · prototype

```
TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfileSelectorWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-156477"></a>

## SCustomLaunchProfilesPanel::CreateProfileEditorWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 35 · prototype

```
TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfileEditorWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-156478"></a>

## SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 36 · prototype

```
TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateAdvancedProfileWarningWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-156479"></a>

## SCustomLaunchProfilesPanel::CreateProfileEditorToolbarWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 37 · prototype

```
TSharedRef<SWidget> SCustomLaunchProfilesPanel::CreateProfileEditorToolbarWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-156480"></a>

## SCustomLaunchProfilesPanel::GetExtensionsBarVisibility

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 39 · prototype

```
EVisibility SCustomLaunchProfilesPanel::GetExtensionsBarVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-156481"></a>

## SCustomLaunchProfilesPanel::OnProfileEdit

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 41 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileEdit(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156441)

<a id="sym-156482"></a>

## SCustomLaunchProfilesPanel::OnProfileDelete

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 42 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileDelete(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156442)

<a id="sym-156483"></a>

## SCustomLaunchProfilesPanel::OnProfileSave

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 43 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileSave(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156446)

<a id="sym-156484"></a>

## SCustomLaunchProfilesPanel::OnProfileDuplicate

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 44 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileDuplicate(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156443)

<a id="sym-156485"></a>

## SCustomLaunchProfilesPanel::OnProfileRename

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 45 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileRename(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156444)

<a id="sym-156486"></a>

## SCustomLaunchProfilesPanel::OnProfileEditDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 46 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileEditDescription(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156445)

<a id="sym-156487"></a>

## SCustomLaunchProfilesPanel::OnProfileSelected

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 47 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileSelected(const ILauncherProfilePtr & NewProfile,const ILauncherProfilePtr & OldProfile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156454)

<a id="sym-156488"></a>

## SCustomLaunchProfilesPanel::OnProfileModified

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 48 · prototype

```
void SCustomLaunchProfilesPanel::OnProfileModified(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0157.md#sym-156455)

<a id="sym-156489"></a>

## SCustomLaunchProfilesPanel::OnLogAreaExpansionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 50 · prototype

```
void SCustomLaunchProfilesPanel::OnLogAreaExpansionChanged(bool bExpanded)
```

[Разбор связанной реализации](symbols-0157.md#sym-156457)

<a id="sym-156490"></a>

## SCustomLaunchProfilesPanel::OnLaunchButtonClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 52 · prototype

```
FReply SCustomLaunchProfilesPanel::OnLaunchButtonClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156447)

<a id="sym-156491"></a>

## SCustomLaunchProfilesPanel::IsLaunchButtonEnabled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 53 · prototype

```
bool SCustomLaunchProfilesPanel::IsLaunchButtonEnabled() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156448)

<a id="sym-156492"></a>

## SCustomLaunchProfilesPanel::GetLaunchButtonToolTipText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 54 · prototype

```
FText SCustomLaunchProfilesPanel::GetLaunchButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156449)

<a id="sym-156493"></a>

## SCustomLaunchProfilesPanel::GetLaunchButtonImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 55 · prototype

```
const FSlateBrush * SCustomLaunchProfilesPanel::GetLaunchButtonImage() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156450)

<a id="sym-156494"></a>

## SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 57 · prototype

```
FReply SCustomLaunchProfilesPanel::OnCreateNewCustomProfileClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156451)

<a id="sym-156495"></a>

## SCustomLaunchProfilesPanel::OnOpenDeviceManagerClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 59 · prototype

```
FReply SCustomLaunchProfilesPanel::OnOpenDeviceManagerClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156453)

<a id="sym-156496"></a>

## SCustomLaunchProfilesPanel::GetSelectedProfileImage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 61 · prototype

```
const FSlateBrush * SCustomLaunchProfilesPanel::GetSelectedProfileImage() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156458)

<a id="sym-156497"></a>

## SCustomLaunchProfilesPanel::IsSelectedProfileReadOnly

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 62 · prototype

```
bool SCustomLaunchProfilesPanel::IsSelectedProfileReadOnly() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156459)

<a id="sym-156498"></a>

## SCustomLaunchProfilesPanel::GetSelectedProfileName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 64 · prototype

```
FText SCustomLaunchProfilesPanel::GetSelectedProfileName() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156460)

<a id="sym-156499"></a>

## SCustomLaunchProfilesPanel::GetSelectedProfileDescription

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 65 · prototype

```
FText SCustomLaunchProfilesPanel::GetSelectedProfileDescription() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156461)

<a id="sym-156500"></a>

## SCustomLaunchProfilesPanel::SetProfileEditorVisibleCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 67 · prototype

```
void SCustomLaunchProfilesPanel::SetProfileEditorVisibleCheckState(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0157.md#sym-156462)

<a id="sym-156501"></a>

## SCustomLaunchProfilesPanel::GetProfileEditorVisibleCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 68 · prototype

```
ECheckBoxState SCustomLaunchProfilesPanel::GetProfileEditorVisibleCheckState() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156463)

<a id="sym-156502"></a>

## SCustomLaunchProfilesPanel::SetProfileEditorVisible

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 70 · prototype

```
void SCustomLaunchProfilesPanel::SetProfileEditorVisible(bool bVisible)
```

[Разбор связанной реализации](symbols-0157.md#sym-156464)

<a id="sym-156503"></a>

## SCustomLaunchProfilesPanel::IsProfileEditorVisible

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 71 · prototype

```
bool SCustomLaunchProfilesPanel::IsProfileEditorVisible() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156465)

<a id="sym-156504"></a>

## SCustomLaunchProfilesPanel::SetDefaultProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 73 · prototype

```
void SCustomLaunchProfilesPanel::SetDefaultProjectPath(FString ProjectPath)
```

[Разбор связанной реализации](symbols-0157.md#sym-156466)

<a id="sym-156505"></a>

## SCustomLaunchProfilesPanel::GetDefaultProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 74 · prototype

```
FString SCustomLaunchProfilesPanel::GetDefaultProjectPath() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156467)

<a id="sym-156506"></a>

## SCustomLaunchProfilesPanel::SetDefaultBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 76 · prototype

```
void SCustomLaunchProfilesPanel::SetDefaultBuildTarget(TArray<FString> BuildTarget)
```

[Разбор связанной реализации](symbols-0157.md#sym-156468)

<a id="sym-156507"></a>

## SCustomLaunchProfilesPanel::GetDefaultBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Profiles/SCustomLaunchProfilesPanel.h, строка 77 · prototype

```
TArray<FString> SCustomLaunchProfilesPanel::GetDefaultBuildTarget() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156469)

<a id="sym-156508"></a>

## SProjectLauncher::SProjectLauncher

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.cpp, строка 16 · function

```
SProjectLauncher::SProjectLauncher()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-156509"></a>

## SProjectLauncher::~SProjectLauncher

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.cpp, строка 21 · function

```
SProjectLauncher::~SProjectLauncher()
```

AST · строки 21–28

```
23 Если (LauncherWorker.IsValid())
25   Вызывает LauncherWorker->Cancel()
26   Вызывает FPlatformProcess::Sleep(0.5f)
```

<a id="sym-156510"></a>

## SProjectLauncher::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.cpp, строка 32 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SProjectLauncher::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

AST · строки 32–61

```
34 Записывает в Model значение InModel
36 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0) [ SAssignNew(LauncherPanelWidgetSwitcher, SWidgetSwitcher) .WidgetIndex(Panel_Profiles) // Profiles panel +SWidgetSwitcher::Slot() [ SAssignNew(ProfileSelectorPanel, SCustomLaunchProfilesPanel, Model.ToSharedRef()) .OnProfileLaunchClicked(this, &SProjectLauncher::OnProfileRun) ] // Progress Panel +SWidgetSwitcher::Slot() [ SAssignNew(LaunchProgressPanel, SCustomLaunchLaunchPanel, Model.ToSharedRef()) .OnCloseClicked(this, &SProjectLauncher::OnProgressClose) .OnRerunClicked(this, &SProjectLauncher::OnRerunClicked) ] ] ]
```

<a id="sym-156511"></a>

## SProjectLauncher::OnProfileRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.cpp, строка 65 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SProjectLauncher::OnProfileRun(const ILauncherProfilePtr & Profile)
```

AST · строки 65–83

```
67 Вызывает LaunchProgressPanel->ClearLog()
69 Записывает в LauncherProfile значение Profile
70 Если (LauncherProfile.IsValid())
72   Вызывает Model->UpdateDeployDeviceProxyFromCookedPlatforms(LauncherProfile.ToSharedRef())
75   Записывает в LauncherWorker значение Model->GetLauncher()->Launch(Model->GetDeviceProxyManager(), LauncherProfile.ToSharedRef())
77   Если (LauncherWorker.IsValid())
79     Вызывает LaunchProgressPanel->SetLauncherWorker(LauncherWorker.ToSharedRef())
80     Вызывает LauncherPanelWidgetSwitcher->SetActiveWidgetIndex(Panel_Progress)
```

<a id="sym-156512"></a>

## SProjectLauncher::OnProgressClose

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.cpp, строка 87 · function

```
FReply SProjectLauncher::OnProgressClose()
```

AST · строки 87–99

```
89 Если (LauncherWorker.IsValid())
91   Вызывает LauncherWorker->Cancel()
93 Вызывает LauncherProfile.Reset()
95 Вызывает LauncherPanelWidgetSwitcher->SetActiveWidgetIndex(Panel_Profiles)
96 Вызывает ProfileSelectorPanel->OnProfileLaunchComplete()
98 Возвращает FReply::Handled()
```

<a id="sym-156513"></a>

## SProjectLauncher::OnRerunClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.cpp, строка 103 · function

```
FReply SProjectLauncher::OnRerunClicked()
```

AST · строки 103–119

```
105 Вызывает LaunchProgressPanel->ClearLog()
107 Если (LauncherWorker.IsValid())
109   Вызывает LauncherWorker->Cancel()
111 Записывает в LauncherWorker значение Model->GetLauncher()->Launch(Model->GetDeviceProxyManager(), LauncherProfile.ToSharedRef())
113 Если (LauncherWorker.IsValid())
115   Вызывает LaunchProgressPanel->SetLauncherWorker(LauncherWorker.ToSharedRef())
118 Возвращает FReply::Handled()
```

<a id="sym-156514"></a>

## SProjectLauncher::SLATE_BEGIN_ARGS

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.h, строка 17 · function

```
SProjectLauncher::SLATE_BEGIN_ARGS(SProjectLauncher)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-156515"></a>

## SProjectLauncher::SProjectLauncher

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.h, строка 21 · prototype

```
SProjectLauncher::SProjectLauncher()
```

[Разбор связанной реализации](symbols-0157.md#sym-156508)

<a id="sym-156516"></a>

## SProjectLauncher::~SProjectLauncher

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.h, строка 22 · prototype

```
SProjectLauncher::~SProjectLauncher()
```

[Разбор связанной реализации](symbols-0157.md#sym-156509)

<a id="sym-156517"></a>

## SProjectLauncher::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.h, строка 25 · prototype

```
void SProjectLauncher::Construct(const FArguments & InArgs,const TSharedRef<ProjectLauncher::FModel> & InModel)
```

Реализация для этой записи пока не установлена.

<a id="sym-156518"></a>

## SProjectLauncher::OnProfileRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.h, строка 28 · prototype

```
void SProjectLauncher::OnProfileRun(const ILauncherProfilePtr & Profile)
```

Реализация для этой записи пока не установлена.

<a id="sym-156519"></a>

## SProjectLauncher::OnProgressClose

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.h, строка 29 · prototype

```
FReply SProjectLauncher::OnProgressClose()
```

[Разбор связанной реализации](symbols-0157.md#sym-156512)

<a id="sym-156520"></a>

## SProjectLauncher::OnRerunClicked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/SProjectLauncher.h, строка 30 · prototype

```
FReply SProjectLauncher::OnRerunClicked()
```

[Разбор связанной реализации](symbols-0157.md#sym-156513)

<a id="sym-156521"></a>

## SCustomLaunchBuildTargetCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 16 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchBuildTargetCombo::Construct(const FArguments & InArgs,TSharedRef<ProjectLauncher::FModel> InModel)
```

AST · строки 16–38

```
18 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
19 Записывает в SelectedProject значение InArgs._SelectedProject
20 Записывает в SelectedBuildTargets значение InArgs._SelectedBuildTargets
21 Записывает в SetAdvancedPlatformsOption значение InArgs._SetAdvancedPlatformsOption
22 Записывает в GetAdvancedPlatformsOption значение InArgs._GetAdvancedPlatformsOption
23 Записывает в Model значение InModel
25 Объявляет — FSlateFontInfo Font = InArgs._Font.IsSet() ? InArgs._Font.Get() : InArgs._TextStyle->Font;
27 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(this, &SCustomLaunchBuildTargetCombo::GetBuildTargetName) .Font(Font) ] .OnGetMenuContent(this, &SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget) ]
```

<a id="sym-156522"></a>

## SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 44 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget()
```

AST · строки 44–114

```
46 Объявляет — bool bAutoClose = !GetAdvancedPlatformsOption.IsSet() || !GetAdvancedPlatformsOption.Get();
47 Объявляет — FMenuBuilder MenuBuilder(bAutoClose, nullptr);
49 Объявляет — EUserInterfaceActionType UIType = GetAdvancedPlatformsOption.Get() ? EUserInterfaceActionType::Check : EUserInterfaceActionType::RadioButton;
51 Объявляет — FString DefaultBuildTarget = GetDefaultBuildTargetName();
52 Объявляет — FText DefaultBuildTargetName = DefaultBuildTarget.IsEmpty() ? LOCTEXT("DefaultBuildTargetName", "Not Specified") : FText::Format(LOCTEXT("CurProjectDefaultBuildTargetName", "{0} (Project Default)"), FText::FromString(DefaultBuildTarget));
53 Вызывает MenuBuilder.AddMenuEntry( DefaultBuildTargetName, LOCTEXT("DefaultBuildTargetActionHint", "Use the project default build target."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchBuildTargetCombo::SetBuildTargetName, FString()), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this]() { return SelectedBuildTargets.Get().IsEmpty() || SelectedBuildTargets.Get().Contains(FString()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, UIType)
66 Если (SelectedProject.IsSet())
68   Вызывает MenuBuilder.AddMenuSeparator()
70   Объявляет — const TArray<FTargetInfo>& BuildTargets = FDesktopPlatformModule::Get()->GetTargetsForProject(SelectedProject.Get());
71   Перебор — for (const FTargetInfo& BuildTarget : BuildTargets)
73     Если (BuildTarget.Type == EBuildTargetType::Program || BuildTarget.Type == EBuildTargetType::Editor)
75       Переходит к следующей итерации — continue;
78     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(BuildTarget.Name), FText::FromString(BuildTarget.Path), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchBuildTargetCombo::SetBuildTargetName, BuildTarget.Name), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SCustomLaunchBuildTargetCombo::GetBuildTargetCheckState, BuildTarget.Name) ), NAME_None, UIType)
92 Если (SetAdvancedPlatformsOption.IsBound())
94   Вызывает MenuBuilder.AddMenuSeparator()
95   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AdvancedPlatformLabel", "Advanced build target selection..."), LOCTEXT("AdvancedPlatformTip", "Select multiple platforms & build targets"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ComboButton->SetIsOpen(false); // always close the popup menu when changing build target mode SetAdvancedPlatformsOption.ExecuteIfBound(!GetAdvancedPlatformsOption.Get()); } ), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return GetAdvancedPlatformsOption.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) ), NAME_None, EUserInterfaceActionType::Check)
113 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156523"></a>

## SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget::__anon8ba37f520102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 60 · function

```
SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget::__anon8ba37f520102()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает SelectedBuildTargets.Get().IsEmpty() || SelectedBuildTargets.Get().Contains(FString()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156524"></a>

## SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget::__anon8ba37f520202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 101 · function

```
SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget::__anon8ba37f520202()
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [this]
102 Вызывает ComboButton->SetIsOpen(false)
103 Вызывает SetAdvancedPlatformsOption.ExecuteIfBound(!GetAdvancedPlatformsOption.Get())
```

<a id="sym-156525"></a>

## SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget::__anon8ba37f520302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 106 · function

```
SCustomLaunchBuildTargetCombo::MakeBuildTargetSelectionWidget::__anon8ba37f520302()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает GetAdvancedPlatformsOption.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156526"></a>

## SCustomLaunchBuildTargetCombo::GetBuildTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 118 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SCustomLaunchBuildTargetCombo::GetBuildTargetName() const
```

AST · строки 118–150

```
120 Если (SelectedProject.IsSet() && !Model->AreProjectSettingsReady(SelectedProject.Get()))
122   Возвращает FText::Format( LOCTEXT("TargetRefreshingLabel", "(loading {0} configuration...)"), FText::FromString(FPaths::GetBaseFilename(SelectedProject.Get())))
125 Объявляет — TArray<FString> BuildTargetNames = SelectedBuildTargets.Get();
127 Если (BuildTargetNames.Num() > 1)
129   Возвращает FText::Format( LOCTEXT("MultipleTargets", "Multiple Build Targets ({0})"), FText::FromString(FString::Join(BuildTargetNames, TEXT(", "))))
131 Иначе
133   Объявляет — FString BuildTargetName = (BuildTargetNames.Num() > 0) ? BuildTargetNames[0] : FString();
135   Если (BuildTargetName.IsEmpty())
137     Объявляет — FString DefaultBuildTarget = GetDefaultBuildTargetName();
138     Если (DefaultBuildTarget.IsEmpty())
140       Возвращает LOCTEXT("DefaultBuildTargetName", "Not Specified")
142     Иначе
144       Возвращает FText::Format(LOCTEXT("CurProjectDefaultBuildTargetName", "{0} (Project Default)"), FText::FromString(DefaultBuildTarget))
148   Возвращает FText::FromString(BuildTargetName)
```

<a id="sym-156527"></a>

## SCustomLaunchBuildTargetCombo::SetBuildTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 152 · function

```
void SCustomLaunchBuildTargetCombo::SetBuildTargetName(FString BuildTargetName)
```

AST · строки 152–174

```
154 Объявляет — TArray<FString> BuildTargets;
155 Если (!BuildTargetName.IsEmpty())
157   Если (GetAdvancedPlatformsOption.Get())
159     Записывает в BuildTargets значение SelectedBuildTargets.Get()
162   Вызывает BuildTargets.Remove(FString())
163   Если (BuildTargets.Contains(BuildTargetName))
165     Вызывает BuildTargets.Remove(BuildTargetName)
167   Иначе
169     Вызывает BuildTargets.Add(BuildTargetName)
173 Вызывает OnSelectionChanged.ExecuteIfBound(BuildTargets)
```

<a id="sym-156528"></a>

## SCustomLaunchBuildTargetCombo::GetDefaultBuildTargetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 176 · function

```
FString SCustomLaunchBuildTargetCombo::GetDefaultBuildTargetName() const
```

AST · строки 176–184

```
178 Если (SelectedProject.IsSet())
180   Возвращает Model->GetProjectSettings(SelectedProject.Get()).DefaultBuildTargetName
183 Возвращает FString()
```

<a id="sym-156529"></a>

## SCustomLaunchBuildTargetCombo::GetBuildTargetCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchBuildTargetCombo.cpp, строка 186 · function

```
ECheckBoxState SCustomLaunchBuildTargetCombo::GetBuildTargetCheckState(FString BuildTargetName) const
```

AST · строки 186–201

```
188 Объявляет — bool bResult = false;
189 Объявляет — const TArray<FString>& BuildTargets = SelectedBuildTargets.Get();
191 Если (BuildTargetName.IsEmpty())
193   Записывает в bResult значение (BuildTargets.Num() == 0)
195 Иначе
197   Записывает в bResult значение BuildTargets.Contains(BuildTargetName)
200 Возвращает bResult ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156530"></a>

## SCustomLaunchContentSchemeCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchContentSchemeCombo.cpp, строка 14 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchContentSchemeCombo::Construct(const FArguments & InArgs)
```

AST · строки 14–33

```
16 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
17 Записывает в IsContentSchemeAvailable значение InArgs._IsContentSchemeAvailable
18 Записывает в SelectedContentScheme значение InArgs._SelectedContentScheme
20 Объявляет — FSlateFontInfo Font = InArgs._Font.IsSet() ? InArgs._Font.Get() : InArgs._TextStyle->Font;
22 Операция — ChildSlot [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(this, &SCustomLaunchContentSchemeCombo::GetContentSchemeName) .Font(Font) ] .OnGetMenuContent(this, &SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget) ]
```

<a id="sym-156531"></a>

## SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchContentSchemeCombo.cpp, строка 39 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget()
```

AST · строки 39–85

```
41 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
43 Перебор — for (ProjectLauncher::EContentScheme ContentScheme : ProjectLauncher::GetAllContentSchemes())
45   Объявляет — FText Reason = FText::GetEmpty();
46   Объявляет — bool bIsAvailable = !IsContentSchemeAvailable.IsBound() || IsContentSchemeAvailable.Execute(ContentScheme, Reason);
48   Если (bIsAvailable)
50     Вызывает MenuBuilder.AddMenuEntry( ProjectLauncher::GetContentSchemeDisplayName(ContentScheme), ProjectLauncher::GetContentSchemeToolTip(ContentScheme), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SCustomLaunchContentSchemeCombo::SetContentScheme, ContentScheme), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this, ContentScheme]() { return (SelectedContentScheme.Get() == ContentScheme) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check)
62   Иначе
62     Если (Reason.IsEmpty())
65       Переходит к следующей итерации — continue;
67     Иначе
69       Вызывает MenuBuilder.AddMenuEntry( ProjectLauncher::GetContentSchemeDisplayName(ContentScheme), Reason, FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda( []() { return false; } ), FGetActionCheckState::CreateLambda( [this, ContentScheme]() { return (SelectedContentScheme.Get() == ContentScheme) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check)
84 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156532"></a>

## SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget::__anonab9864ab0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchContentSchemeCombo.cpp, строка 57 · function

```
SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget::__anonab9864ab0102()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this, ContentScheme]
57 Возвращает (SelectedContentScheme.Get() == ContentScheme) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156533"></a>

## SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget::__anonab9864ab0202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchContentSchemeCombo.cpp, строка 75 · function

```
SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget::__anonab9864ab0202()
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает false
```

<a id="sym-156534"></a>

## SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget::__anonab9864ab0302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchContentSchemeCombo.cpp, строка 76 · function

```
SCustomLaunchContentSchemeCombo::MakeContentSchemeSelectionWidget::__anonab9864ab0302()
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this, ContentScheme]
76 Возвращает (SelectedContentScheme.Get() == ContentScheme) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156535"></a>

## SCustomLaunchContentSchemeCombo::GetContentSchemeName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchContentSchemeCombo.cpp, строка 89 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SCustomLaunchContentSchemeCombo::GetContentSchemeName() const
```

AST · строки 89–93

```
91 Объявляет — ProjectLauncher::EContentScheme ContentScheme = SelectedContentScheme.Get();
92 Возвращает ProjectLauncher::GetContentSchemeDisplayName(ContentScheme)
```

<a id="sym-156536"></a>

## SCustomLaunchContentSchemeCombo::SetContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchContentSchemeCombo.cpp, строка 95 · function

```
void SCustomLaunchContentSchemeCombo::SetContentScheme(ProjectLauncher::EContentScheme ContentScheme)
```

Передаёт управление OnSelectionChanged.ExecuteIfBound с аргументами ContentScheme. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает OnSelectionChanged.ExecuteIfBound(ContentScheme)
```

<a id="sym-156537"></a>

## SCustomLaunchCultureListView::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 33 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchCultureListView::Construct(const FArguments & InArgs,TSharedRef<ProjectLauncher::FModel> InModel)
```

AST · строки 33–64

```
35 Записывает в Model значение InModel.ToSharedPtr()
36 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
37 Записывает в SelectedCultures значение InArgs._SelectedCultures
38 Записывает в ProjectPath значение InArgs._ProjectPath
41 Записывает в LocalizationGroupFilter значение SelectedCultures.Get().Num() == 0 ? ELocalizationGroupFilter::All : ELocalizationGroupFilter::Selected
43 Вызывает LocalizationGroupDetails.Emplace(ELocalizationGroupFilter::All, FLocalizationGroup(LOCTEXT("LocGroupName_All", "All"), Group_Empty ))
44 Вызывает LocalizationGroupDetails.Emplace(ELocalizationGroupFilter::Selected, FLocalizationGroup(LOCTEXT("LocGroupName_Selected","Selected Cultures"), Group_Empty ))
45 Вызывает LocalizationGroupDetails.Emplace(ELocalizationGroupFilter::EFIGS, FLocalizationGroup(LOCTEXT("LocGroupName_EFIGS", "EFIGS"), Group_EFIGS ))
46 Вызывает LocalizationGroupDetails.Emplace(ELocalizationGroupFilter::CJK, FLocalizationGroup(LOCTEXT("LocGroupName_CJK", "CJK"), Group_CJK ))
47 Вызывает LocalizationGroupDetails.Emplace(ELocalizationGroupFilter::Nordics, FLocalizationGroup(LOCTEXT("LocGroupName_Nordics", "Nordics"), Group_Nordics ))
48 Вызывает check(LocalizationGroupDetails.Num() == (int32)ELocalizationGroupFilter::MAX)
50 Операция — ChildSlot [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SAssignNew(CultureListView, STreeView<FCultureTreeNodePtr>) .TreeItemsSource(&CultureListViewItemsSource) .OnGenerateRow(this, &SCustomLaunchCultureListView::GenerateCultureTreeNodeRow) .OnGetChildren(this, &SCustomLaunchCultureListView::GetCultureTreeNodeChildren) ] ]
63 Вызывает RefreshCultureList()
```

<a id="sym-156538"></a>

## SCustomLaunchCultureListView::MakeControlsWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 73 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchCultureListView::MakeControlsWidget()
```

AST · строки 73–123

```
75 Объявляет — FMenuBuilder LocalizationGroupMenuBuilder(true, nullptr);
76 Цикл — for (int32 GroupIndex = 0; GroupIndex < (int32)ELocalizationGroupFilter::MAX; GroupIndex++)
78   Объявляет — ELocalizationGroupFilter Group = (ELocalizationGroupFilter)GroupIndex;
80   Объявляет — FUIAction Action( FExecuteAction::CreateLambda( [this,Group]() { LocalizationGroupFilter = Group; RefreshCultureList(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda( [this,Group]() { return (LocalizationGroupFilter == Group) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) );
93   Вызывает LocalizationGroupMenuBuilder.AddMenuEntry(LocalizationGroupDetails[Group].DisplayName, LOCTEXT("LocGroup_Tip", "Show only cultures in this group"), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::RadioButton)
97 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text_Lambda( [this]() { return LocalizationGroupDetails[LocalizationGroupFilter].DisplayName; } ) ] .MenuContent() [ LocalizationGroupMenuBuilder.MakeWidget() ] ] +SHorizontalBox::Slot() .FillWidth(1) .Padding(4,0) [ SNew(SSearchBox) .OnTextCommitted(this, &SCustomLaunchCultureListView::OnSearchFilterTextCommitted) .OnTextChanged(this, &SCustomLaunchCultureListView::OnSearchFilterTextChanged) ]
```

<a id="sym-156539"></a>

## SCustomLaunchCultureListView::MakeControlsWidget::__anon0a9370c60202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 82 · function

```
SCustomLaunchCultureListView::MakeControlsWidget::__anon0a9370c60202()
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [this,Group]
83 Записывает в LocalizationGroupFilter значение Group
84 Вызывает RefreshCultureList()
```

<a id="sym-156540"></a>

## SCustomLaunchCultureListView::MakeControlsWidget::__anon0a9370c60302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 88 · function

```
SCustomLaunchCultureListView::MakeControlsWidget::__anon0a9370c60302()
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [this,Group]
89 Возвращает (LocalizationGroupFilter == Group) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156541"></a>

## SCustomLaunchCultureListView::MakeControlsWidget::__anon0a9370c60402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 105 · function

```
SCustomLaunchCultureListView::MakeControlsWidget::__anon0a9370c60402()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает LocalizationGroupDetails[LocalizationGroupFilter].DisplayName
```

<a id="sym-156542"></a>

## SCustomLaunchCultureListView::GetCultureTreeNodeChildren

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 127 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchCultureListView::GetCultureTreeNodeChildren(FCultureTreeNodePtr Node,TArray<FCultureTreeNodePtr> & OutChildren)
```

Выполняет присваивание OutChildren из Node->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в OutChildren значение Node->Children
```

<a id="sym-156543"></a>

## SCustomLaunchCultureListView::GenerateCultureTreeNodeRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 135 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SCustomLaunchCultureListView::GenerateCultureTreeNodeRow(FCultureTreeNodePtr Node,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 135–149

```
137 Возвращает SNew(STableRow<FCultureTreeNodePtr>, OwnerTable) .ToolTipText(this, &SCustomLaunchCultureListView::GetCultureDisplayName, Node) [ SNew(SCheckBox) .Padding(2) .IsChecked(this, &SCustomLaunchCultureListView::GetCultureTreeNodeCheckState, Node) .OnCheckStateChanged(this, &SCustomLaunchCultureListView::SetCultureTreeNodeCheckState, Node) [ SNew(STextBlock) .Text(FText::FromString(*Node->Name)) ] ]
```

<a id="sym-156544"></a>

## SCustomLaunchCultureListView::GetCultureDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 154 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SCustomLaunchCultureListView::GetCultureDisplayName(FCultureTreeNodePtr Item) const
```

AST · строки 154–163

```
156 Объявляет — const FCulturePtr CulturePtr = FInternationalization::Get().GetCulture(Item->Name);
157 Если (CulturePtr == nullptr)
159   Возвращает FText::GetEmpty()
162 Возвращает FText::FromString(CulturePtr->GetDisplayName())
```

<a id="sym-156545"></a>

## SCustomLaunchCultureListView::GetCultureTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 165 · function

```
ECheckBoxState SCustomLaunchCultureListView::GetCultureTreeNodeCheckState(FCultureTreeNodePtr Node) const
```

AST · строки 165–168

```
167 Возвращает SelectedCultures.Get().Contains(Node->Name) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156546"></a>

## SCustomLaunchCultureListView::SetCultureTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 172 · function

```
void SCustomLaunchCultureListView::SetCultureTreeNodeCheckState(ECheckBoxState CheckBoxState,FCultureTreeNodePtr Node)
```

AST · строки 172–186

```
174 Объявляет — TArray<FString> CheckedCultures = SelectedCultures.Get();
176 Если (CheckBoxState == ECheckBoxState::Checked)
178   Вызывает CheckedCultures.Add(Node->Name)
180 Иначе
182   Вызывает CheckedCultures.Remove(Node->Name)
185 Вызывает OnSelectionChanged.ExecuteIfBound(CheckedCultures)
```

<a id="sym-156547"></a>

## SCustomLaunchCultureListView::OnSearchFilterTextCommitted

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 190 · function

```
void SCustomLaunchCultureListView::OnSearchFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitType)
```

AST · строки 190–194

```
192 Записывает в CurrentFilterText значение SearchText.ToString()
193 Вызывает RefreshCultureList()
```

<a id="sym-156548"></a>

## SCustomLaunchCultureListView::OnSearchFilterTextChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 198 · function

```
void SCustomLaunchCultureListView::OnSearchFilterTextChanged(const FText & SearchText)
```

AST · строки 198–205

```
200 Записывает в CurrentFilterText значение SearchText.ToString()
201 Если (CurrentFilterText.IsEmpty())
203   Вызывает RefreshCultureList()
```

<a id="sym-156549"></a>

## SCustomLaunchCultureListView::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 209 · function

```
void SCustomLaunchCultureListView::OnProjectChanged()
```

Передаёт управление RefreshCultureList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает RefreshCultureList()
```

<a id="sym-156550"></a>

## SCustomLaunchCultureListView::RefreshCultureList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 216 · function

```
void SCustomLaunchCultureListView::RefreshCultureList()
```

Выполняет присваивание bCultureListDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в bCultureListDirty значение true
```

<a id="sym-156551"></a>

## SCustomLaunchCultureListView::RefreshCultureListInternal

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 221 · function

```
void SCustomLaunchCultureListView::RefreshCultureListInternal()
```

AST · строки 221–313

```
223 Записывает в bCultureListDirty значение false
225 Записывает в CultureTreeRoot значение MakeShared<FCultureTreeNode>()
227 Объявляет — TArray<FString> SelectedCultureNames = SelectedCultures.Get();
229 Объявляет — TArray<FString> CultureNames;
230 Вызывает FInternationalization::Get().GetCultureNames(CultureNames)
231 Вызывает CultureNames.Sort()
233 Перебор — for (const FString& Culture : CultureNames)
235   Объявляет — FString Language, Region;
236   Если (!Culture.Split(TEXT("-"), &Language, &Region))
238     Записывает в Language значение Culture
242   Если (!CurrentFilterText.IsEmpty())
244     Объявляет — const FCulturePtr CulturePtr = FInternationalization::Get().GetCulture(Culture);
245     Если (!Culture.Contains(CurrentFilterText) && (CulturePtr == nullptr || !CulturePtr->GetDisplayName().Contains(CurrentFilterText)))
247       Переходит к следующей итерации — continue;
252   Если (LocalizationGroupFilter == ELocalizationGroupFilter::Selected)
254     Если (!SelectedCultureNames.Contains(Culture))
256       Переходит к следующей итерации — continue;
259   Иначе
259     Если (LocalizationGroupFilter != ELocalizationGroupFilter::All)
261       Если (!LocalizationGroupDetails[LocalizationGroupFilter].Languages.Contains(Language))
263         Переходит к следующей итерации — continue;
269   Если (Region.IsEmpty())
271     Объявляет — FCultureTreeNodePtr LanguageNode = CultureTreeRoot->Children.Add_GetRef(MakeShared<FCultureTreeNode>());
272     Записывает в LanguageNode->Name значение Culture
274   Иначе
277     Объявляет — FCultureTreeNodePtr LanguageNode = nullptr;
278     Если (FCultureTreeNodePtr* ChildPtr = CultureTreeRoot->Children.FindByPredicate( [Language]( const FCultureTreeNodePtr Node ) { return Node->Name == Language; } ))
280       Записывает в LanguageNode значение *ChildPtr
282     Иначе
284       Записывает в LanguageNode значение CultureTreeRoot->Children.Add_GetRef(MakeShared<FCultureTreeNode>())
285       Записывает в LanguageNode->Name значение Language
289     Объявляет — FCultureTreeNodePtr RegionNode = LanguageNode->Children.Add_GetRef(MakeShared<FCultureTreeNode>());
290     Записывает в RegionNode->Name значение Culture
295 Записывает в CultureListViewItemsSource значение CultureTreeRoot->Children
296 Если (CultureListView.IsValid())
298   Вызывает CultureListView->RequestTreeRefresh()
302 Перебор — for (FCultureTreeNodePtr LanguageNode : CultureTreeRoot->Children)
304   Перебор — for (FCultureTreeNodePtr RegionNode : LanguageNode->Children)
306     Если (SelectedCultureNames.Contains(RegionNode->Name))
308       Вызывает CultureListView->SetItemExpansion(LanguageNode, true)
309       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-156552"></a>

## SCustomLaunchCultureListView::RefreshCultureListInternal::__anon0a9370c60502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 278 · function

```
SCustomLaunchCultureListView::RefreshCultureListInternal::__anon0a9370c60502( const FCultureTreeNodePtr Node )
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [Language]
278 Возвращает Node->Name == Language
```

<a id="sym-156553"></a>

## SCustomLaunchCultureListView::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 317 · function

```
void SCustomLaunchCultureListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 317–326

```
319 Если (bCultureListDirty && bHasPaintedThisFrame)
321   Вызывает RefreshCultureListInternal()
324 Записывает в bHasPaintedThisFrame значение false
325 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-156554"></a>

## SCustomLaunchCultureListView::OnPaint

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchCultureListView.cpp, строка 328 · function

```
int32 SCustomLaunchCultureListView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 328–332

```
330 Записывает в bHasPaintedThisFrame значение true
331 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-156555"></a>

## SCustomLaunchDeviceCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceCombo.cpp, строка 22 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchDeviceCombo::Construct(const FArguments & InArgs)
```

AST · строки 22–67

```
24 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
25 Записывает в SelectedDevices значение InArgs._SelectedDevices
26 Записывает в Platforms значение InArgs._Platforms
27 Записывает в bAllPlatforms значение InArgs._AllPlatforms
29 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(DeviceComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&AllDeviceIDs) .OnGenerateWidget(this, &SCustomLaunchDeviceCombo::GenerateDeviceListWidget) .OnSelectionChanged( this, &SCustomLaunchDeviceCombo::OnDeviceSelectionChanged) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image(this, &SCustomLaunchDeviceCombo::GetSelectedDeviceBrush) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(STextBlock) //.TextStyle( FAppStyle::Get(), "SmallText") .Text(this, &SCustomLaunchDeviceCombo::GetSelectedDeviceName) ] ] ] ]
66 Вызывает SCustomLaunchDeviceWidgetBase::Construct()
```

<a id="sym-156556"></a>

## SCustomLaunchDeviceCombo::GenerateDeviceListWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceCombo.cpp, строка 76 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchDeviceCombo::GenerateDeviceListWidget(TSharedPtr<FString> DeviceID) const
```

AST · строки 76–105

```
78 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = GetPlatformInfoForDeviceID(*DeviceID);
79 Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(*DeviceID);
81 Возвращает SNew(SHorizontalBox) // platform icon +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image(PlatformInfo ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ] // device name +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(STextBlock) .Text(GetDisplayNameForDevice(DeviceID)) .ColorAndOpacity( DeviceProxy.IsValid() ? GetForegroundColor() : GetDisabledForegroundColor() ) ]
```

<a id="sym-156557"></a>

## SCustomLaunchDeviceCombo::GetSelectedDeviceBrush

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceCombo.cpp, строка 109 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const FSlateBrush * SCustomLaunchDeviceCombo::GetSelectedDeviceBrush() const
```

AST · строки 109–132

```
111 Объявляет — TArray<FString> DeviceIDs = SelectedDevices.Get();
113 Если (DeviceIDs.Num() == 1)
115   Объявляет — FString DeviceID = DeviceIDs[0];
116   Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(DeviceID);
117   Если (DeviceProxy.IsValid())
119     Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(*DeviceProxy->GetTargetPlatformName(NAME_None));
120     Если (PlatformInfo != nullptr)
122       Возвращает FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal))
126 Иначе
126   Если (DeviceIDs.Num() > 1)
128     Возвращает FAppStyle::Get().GetBrush("Icons.WarningWithColor")
131 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-156558"></a>

## SCustomLaunchDeviceCombo::GetSelectedDeviceName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceCombo.cpp, строка 134 · function

```
FText SCustomLaunchDeviceCombo::GetSelectedDeviceName() const
```

AST · строки 134–153

```
136 Объявляет — TArray<FString> DeviceIDs = SelectedDevices.Get();
138 Если (DeviceIDs.Num() == 1)
140   Объявляет — FString DeviceID = DeviceIDs[0];
141   Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(DeviceID);
142   Если (DeviceProxy.IsValid())
144     Возвращает FText::FromString(*DeviceProxy->GetName())
147 Иначе
147   Если (DeviceIDs.Num() > 1)
149     Возвращает LOCTEXT("TooManyDevices", "Multiple devices (unsupported)")
152 Возвращает LOCTEXT("NoDevice", "(no device)")
```

<a id="sym-156559"></a>

## SCustomLaunchDeviceCombo::OnDeviceSelectionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceCombo.cpp, строка 155 · function

```
void SCustomLaunchDeviceCombo::OnDeviceSelectionChanged(TSharedPtr<FString> DeviceID,ESelectInfo::Type InSelectInfo)
```

AST · строки 155–167

```
157 Если (!DeviceID.IsValid())
159   Завершает вызов без значения
162 Объявляет — TArray<FString> DeviceIDs;
164 Вызывает DeviceIDs.Add(*DeviceID)
166 Вызывает OnSelectionChanged.ExecuteIfBound(DeviceIDs)
```

<a id="sym-156560"></a>

## SCustomLaunchDeviceListView::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceListView.cpp, строка 23 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchDeviceListView::Construct(const FArguments & InArgs)
```

AST · строки 23–44

```
25 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
26 Записывает в SelectedDevices значение InArgs._SelectedDevices
27 Записывает в Platforms значение InArgs._Platforms
28 Записывает в bAllPlatforms значение InArgs._AllPlatforms
29 Записывает в bSingleSelect значение InArgs._SingleSelect
31 Операция — ChildSlot [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SAssignNew(DeviceListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&AllDeviceIDs) .OnGenerateRow(this, &SCustomLaunchDeviceListView::GenerateDeviceRow) ] ]
43 Вызывает SCustomLaunchDeviceWidgetBase::Construct()
```

<a id="sym-156561"></a>

## SCustomLaunchDeviceListView::GenerateDeviceRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceListView.cpp, строка 51 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SCustomLaunchDeviceListView::GenerateDeviceRow(TSharedPtr<FString> DeviceID,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 51–91

```
53 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = GetPlatformInfoForDeviceID(*DeviceID);
54 Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(*DeviceID);
56 Объявляет — TSharedPtr<SWidget> DeviceSelectorCheckbox = SNew(SCheckBox) .IsChecked(this, &SCustomLaunchDeviceListView::IsDeviceChecked, DeviceID) .OnCheckStateChanged(this, &SCustomLaunchDeviceListView::OnDeviceCheckStateChanged, DeviceID) .Style(FAppStyle::Get(), bSingleSelect ? "RadioButton" : "Checkbox") [ SNew(SHorizontalBox) // platform icon +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image(PlatformInfo ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ] // device name +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(STextBlock) .Text(GetDisplayNameForDevice(DeviceID)) .ColorAndOpacity( DeviceProxy.IsValid() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground() ) ] ];
86 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Padding(FMargin(4,1)) [ DeviceSelectorCheckbox.ToSharedRef() ]
```

<a id="sym-156562"></a>

## SCustomLaunchDeviceListView::IsDeviceChecked

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceListView.cpp, строка 95 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION ECheckBoxState SCustomLaunchDeviceListView::IsDeviceChecked(TSharedPtr<FString> DeviceID) const
```

AST · строки 95–105

```
97 Если (SelectedDevices.Get().Contains(*DeviceID))
99   Возвращает ECheckBoxState::Checked
101 Иначе
103   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-156563"></a>

## SCustomLaunchDeviceListView::OnDeviceCheckStateChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceListView.cpp, строка 109 · function

```
void SCustomLaunchDeviceListView::OnDeviceCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FString> DeviceID)
```

AST · строки 109–132

```
111 Объявляет — TArray<FString> Devices;
112 Если (!bSingleSelect)
114   Записывает в Devices значение SelectedDevices.Get()
116 Иначе
116   Если (NewState != ECheckBoxState::Checked)
119     Завершает вызов без значения
122 Если (NewState == ECheckBoxState::Checked)
124   Вызывает Devices.Add(*DeviceID)
126 Иначе
128   Вызывает Devices.Remove(*DeviceID)
131 Вызывает OnSelectionChanged.ExecuteIfBound(Devices)
```

<a id="sym-156564"></a>

## SCustomLaunchDeviceListView::OnDeviceListRefreshed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceListView.cpp, строка 135 · function

```
void SCustomLaunchDeviceListView::OnDeviceListRefreshed()
```

Передаёт управление DeviceListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает DeviceListView->RequestListRefresh()
```

<a id="sym-156565"></a>

## SCustomLaunchDeviceWidgetBase::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 13 · function

```
void SCustomLaunchDeviceWidgetBase::Construct()
```

AST · строки 13–20

```
15 Объявляет — const TSharedRef<ITargetDeviceProxyManager> DeviceProxyManager = GetDeviceProxyManager();
16 Вызывает DeviceProxyManager->OnProxyAdded().AddSP(this, &SCustomLaunchDeviceWidgetBase::OnDeviceProxyAdded)
17 Вызывает DeviceProxyManager->OnProxyRemoved().AddSP(this, &SCustomLaunchDeviceWidgetBase::OnDeviceProxyRemoved)
19 Вызывает RefreshDeviceList()
```

<a id="sym-156566"></a>

## SCustomLaunchDeviceWidgetBase::~SCustomLaunchDeviceWidgetBase

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 23 · function

```
SCustomLaunchDeviceWidgetBase::~SCustomLaunchDeviceWidgetBase()
```

AST · строки 23–28

```
25 Объявляет — const TSharedRef<ITargetDeviceProxyManager>& DeviceProxyManager = GetDeviceProxyManager();
26 Вызывает DeviceProxyManager->OnProxyAdded().RemoveAll(this)
27 Вызывает DeviceProxyManager->OnProxyRemoved().RemoveAll(this)
```

<a id="sym-156567"></a>

## SCustomLaunchDeviceWidgetBase::OnDeviceProxyAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 31 · function

```
void SCustomLaunchDeviceWidgetBase::OnDeviceProxyAdded(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

Передаёт управление RefreshDeviceList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает RefreshDeviceList()
```

<a id="sym-156568"></a>

## SCustomLaunchDeviceWidgetBase::OnDeviceProxyRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 38 · function

```
void SCustomLaunchDeviceWidgetBase::OnDeviceProxyRemoved(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

Передаёт управление RefreshDeviceList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает RefreshDeviceList()
```

<a id="sym-156569"></a>

## SCustomLaunchDeviceWidgetBase::RefreshDeviceList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 45 · function

```
void SCustomLaunchDeviceWidgetBase::RefreshDeviceList()
```

AST · строки 45–118

```
48 Объявляет — TArray<FString> RequiredPlatforms = Platforms.Get();
49 Объявляет — TArray<TSharedPtr<ITargetDeviceProxy>> DeviceProxyList;
50 Если (bAllPlatforms)
52   Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : PlatformInfo::GetVanillaPlatformInfoArray())
54     Объявляет — TArray<TSharedPtr<ITargetDeviceProxy>> PlatformDeviceProxyList;
55     Вызывает GetDeviceProxyManager()->GetProxies(PlatformInfo->Name, false, PlatformDeviceProxyList)
57     Перебор — for (TSharedPtr<ITargetDeviceProxy> DeviceProxy : PlatformDeviceProxyList)
59       Вызывает DeviceProxyList.AddUnique(DeviceProxy)
63 Иначе
65   Перебор — for (const FString& Platform : RequiredPlatforms)
67     Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(Platform));
68     Если (PlatformInfo != nullptr)
70       Объявляет — TArray<TSharedPtr<ITargetDeviceProxy>> PlatformDeviceProxyList;
71       Вызывает GetDeviceProxyManager()->GetProxies(PlatformInfo->Name, false, PlatformDeviceProxyList)
73       Перебор — for (TSharedPtr<ITargetDeviceProxy> DeviceProxy : PlatformDeviceProxyList)
75         Вызывает DeviceProxyList.AddUnique(DeviceProxy)
82 Перебор — for (const FString& DeviceID : SelectedDevices.Get())
84   Вызывает KnownDeviceIDs.Add(DeviceID)
88 Объявляет — TArray<FString> DeviceIDs;
89 Перебор — for (const TSharedPtr<ITargetDeviceProxy>& DeviceProxy : DeviceProxyList)
91   Объявляет — FString DeviceID = DeviceProxy->GetTargetDeviceId(NAME_None);
92   Вызывает DeviceIDs.Add(DeviceID)
93   Вызывает KnownDeviceIDs.Add(DeviceID)
97 Перебор — for (const FString& DeviceID : KnownDeviceIDs)
99   Если (!DeviceIDs.Contains(DeviceID))
101     Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = GetPlatformInfoForDeviceID(DeviceID);
102     Если (bAllPlatforms || PlatformInfo == nullptr || RequiredPlatforms.Contains(PlatformInfo->Name))
104       Вызывает DeviceIDs.Add(DeviceID)
110 Вызывает Algo::StableSort(DeviceIDs)
111 Вызывает AllDeviceIDs.Reset()
112 Перебор — for (const FString& DeviceID : DeviceIDs)
114   Вызывает AllDeviceIDs.Add(MakeShared<FString>(DeviceID))
117 Вызывает OnDeviceListRefreshed()
```

<a id="sym-156570"></a>

## SCustomLaunchDeviceWidgetBase::OnSelectedPlatformChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 121 · function

```
void SCustomLaunchDeviceWidgetBase::OnSelectedPlatformChanged()
```

AST · строки 121–155

```
124 Объявляет — TArray<FString> ValidPlatformDevices;
125 Перебор — for (const FString& Platform : Platforms.Get())
127   Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(Platform));
128   Если (PlatformInfo != nullptr)
130     Объявляет — TArray<TSharedPtr<ITargetDeviceProxy>> PlatformDeviceProxyList;
131     Вызывает GetDeviceProxyManager()->GetProxies(PlatformInfo->Name, false, PlatformDeviceProxyList)
133     Перебор — for (TSharedPtr<ITargetDeviceProxy> PlatformDeviceProxy : PlatformDeviceProxyList)
135       Вызывает ValidPlatformDevices.Add(PlatformDeviceProxy->GetTargetDeviceId(NAME_None))
141 Вызывает KnownDeviceIDs.Reset()
142 Объявляет — TArray<FString> ValidSelectedDevices = SelectedDevices.Get();
143 Объявляет — int32 InvalidCount = ValidSelectedDevices.RemoveAll( [ValidPlatformDevices]( const FString& Device ) { return !ValidPlatformDevices.Contains(Device); });
148 Если (InvalidCount > 0)
150   Вызывает OnSelectionChanged.ExecuteIfBound(ValidSelectedDevices)
154 Вызывает RefreshDeviceList()
```

<a id="sym-156571"></a>

## SCustomLaunchDeviceWidgetBase::OnSelectedPlatformChanged::__anonb045077a0102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 144 · function

```
SCustomLaunchDeviceWidgetBase::OnSelectedPlatformChanged::__anonb045077a0102( const FString& Device )
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [ValidPlatformDevices]
145 Возвращает !ValidPlatformDevices.Contains(Device)
```

<a id="sym-156572"></a>

## SCustomLaunchDeviceWidgetBase::GetDeviceProxyManager

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 158 · function

```
const TSharedRef<ITargetDeviceProxyManager> SCustomLaunchDeviceWidgetBase::GetDeviceProxyManager() const
```

AST · строки 158–162

```
160 Объявляет — ITargetDeviceServicesModule& TargetDeviceServicesModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>("TargetDeviceServices");
161 Возвращает TargetDeviceServicesModule.GetDeviceProxyManager()
```

<a id="sym-156573"></a>

## SCustomLaunchDeviceWidgetBase::GetPlatformInfoForDeviceID

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 165 · function

```
const PlatformInfo::FTargetPlatformInfo * SCustomLaunchDeviceWidgetBase::GetPlatformInfoForDeviceID(const FString & DeviceID) const
```

AST · строки 165–180

```
167 Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(DeviceID);
168 Если (DeviceProxy.IsValid())
170   Возвращает PlatformInfo::FindPlatformInfo(*DeviceProxy->GetTargetPlatformName(NAME_None))
173 Объявляет — FString PlatformName;
174 Если (DeviceID.Split(TEXT("@"), &PlatformName, nullptr))
176   Возвращает PlatformInfo::FindPlatformInfo(FName(*PlatformName))
179 Возвращает nullptr
```

<a id="sym-156574"></a>

## SCustomLaunchDeviceWidgetBase::GetDisplayNameForDevice

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchDeviceWidgetBase.cpp, строка 183 · function

```
FText SCustomLaunchDeviceWidgetBase::GetDisplayNameForDevice(const TSharedPtr<FString> & DeviceID) const
```

AST · строки 183–198

```
185 Объявляет — const TSharedPtr<ITargetDeviceProxy> DeviceProxy = GetDeviceProxyManager()->FindProxyDeviceForTargetDevice(*DeviceID);
186 Если (DeviceProxy.IsValid())
188   Возвращает FText::FromString(DeviceProxy->GetName())
191 Объявляет — FString DeviceName;
192 Если (!DeviceID->Split(TEXT("@"), nullptr, &DeviceName))
194   Записывает в DeviceName значение *DeviceID
197 Возвращает FText::FromString(DeviceName)
```

<a id="sym-156575"></a>

## SCustomLaunchMapListView::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 25 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchMapListView::Construct(const FArguments & InArgs,TSharedRef<ProjectLauncher::FModel> InModel)
```

AST · строки 25–48

```
27 Записывает в Model значение InModel.ToSharedPtr()
28 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
29 Записывает в SelectedMaps значение InArgs._SelectedMaps
30 Записывает в ProjectPath значение InArgs._ProjectPath
31 Записывает в OnMapFilterChanged значение InArgs._OnMapFilterChanged
32 Записывает в MapSourceFlags значение InArgs._MapSourceFlags
34 Операция — ChildSlot [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("Brushes.Background")) [ SAssignNew(MapTreeView, STreeView<FMapTreeNodePtr>) .TreeItemsSource(&MapTreeViewItemsSource) .OnGenerateRow(this, &SCustomLaunchMapListView::GenerateMapTreeNodeRow) .OnGetChildren(this, &SCustomLaunchMapListView::GetMapTreeNodeChildren) ] ]
47 Вызывает RefreshMapList()
```

<a id="sym-156576"></a>

## SCustomLaunchMapListView::MakeControlsWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 57 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchMapListView::MakeControlsWidget()
```

AST · строки 57–113

```
59 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style( FAppStyle::Get(), "ToggleButtonCheckBox" ) .IsChecked_Lambda( [this]() { return bShowFolders ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda( [this](ECheckBoxState CheckBoxState) { bShowFolders = CheckBoxState == ECheckBoxState::Checked; RefreshMapList(); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image( FAppStyle::GetBrush("Icons.FolderClosed")) // @todo: not the best image ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8, 0, 0, 0) [ SNew(SComboButton) .HasDownArrow(true) .ToolTipText(LOCTEXT("FilterMenuTooltip", "Toggle visibility of additional map sources")) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .OnGetMenuContent_Lambda([this]() { return MakeFilterMenuContent(); }) .ButtonContent() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image(FAppStyle::GetBrush("Icons.Filter")) .ColorAndOpacity_Lambda([this]() { return HasAnyFilterEnabled() ? FAppStyle::Get().GetSlateColor("Colors.AccentBlue") : FSlateColor::UseForeground(); }) ] ] +SHorizontalBox::Slot() .FillWidth(1) .Padding(4,0) [ SNew(SSearchBox) .OnTextCommitted(this, &SCustomLaunchMapListView::OnSearchFilterTextCommitted) .OnTextChanged(this, &SCustomLaunchMapListView::OnSearchFilterTextChanged) ]
```

<a id="sym-156577"></a>

## SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 65 · function

```
SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000102()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает bShowFolders ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156578"></a>

## SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 67 · function

```
SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000202(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [this]
68 Записывает в bShowFolders значение CheckBoxState == ECheckBoxState::Checked
69 Вызывает RefreshMapList()
```

<a id="sym-156579"></a>

## SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 87 · function

```
SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000302()
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this]
88 Возвращает MakeFilterMenuContent()
```

<a id="sym-156580"></a>

## SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 96 · function

```
SCustomLaunchMapListView::MakeControlsWidget::__anona39c84000402()
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — [this]
97 Возвращает HasAnyFilterEnabled() ? FAppStyle::Get().GetSlateColor("Colors.AccentBlue") : FSlateColor::UseForeground()
```

<a id="sym-156581"></a>

## SCustomLaunchMapListView::HasAnyFilterEnabled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 116 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SCustomLaunchMapListView::HasAnyFilterEnabled() const
```

Результат определяет оператор != для левого операнда MapSourceFlags и правого операнда EMapSourceFlags::None.

AST · строки 116–119

```
118 Возвращает MapSourceFlags != EMapSourceFlags::None
```

<a id="sym-156582"></a>

## SCustomLaunchMapListView::MakeFilterMenuContent

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 121 · function

```
TSharedRef<SWidget> SCustomLaunchMapListView::MakeFilterMenuContent()
```

AST · строки 121–171

```
123 Объявляет — TFunction<TSharedRef<SWidget>(const FText&, EMapSourceFlags)> MakeFilterCheckBox = [this](const FText& Label, EMapSourceFlags Flag) -> TSharedRef<SWidget> { return SNew(SCheckBox) .IsChecked_Lambda([this, Flag]() { return EnumHasAnyFlags(MapSourceFlags, Flag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, Flag](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { MapSourceFlags |= Flag; } else { MapSourceFlags &= ~Flag; } RefreshMapList(); OnMapFilterChanged.ExecuteIfBound(MapSourceFlags); }) [ SNew(STextBlock) .Text(Label) ]; };
146 Возвращает SNew(SBox) .Padding(FMargin(0, 4)) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(8, 4) [ MakeFilterCheckBox(LOCTEXT("FilterMyDevContent", "My Developer Content"), EMapSourceFlags::MyDeveloperContent) ] + SVerticalBox::Slot().AutoHeight().Padding(8, 4) [ MakeFilterCheckBox(LOCTEXT("FilterOtherDevContent", "Other Developers Content"), EMapSourceFlags::OtherDeveloperContent) ] + SVerticalBox::Slot().AutoHeight().Padding(8, 4) [ MakeFilterCheckBox(LOCTEXT("FilterProjectPlugins", "Project Plugins"), EMapSourceFlags::ProjectPlugins) ] + SVerticalBox::Slot().AutoHeight().Padding(8, 4) [ MakeFilterCheckBox(LOCTEXT("FilterEngineContent", "Engine Content"), EMapSourceFlags::EngineContent) ] + SVerticalBox::Slot().AutoHeight().Padding(8, 4) [ MakeFilterCheckBox(LOCTEXT("FilterEnginePlugins", "Engine Plugins"), EMapSourceFlags::EnginePlugins) ] ]
```

<a id="sym-156583"></a>

## SCustomLaunchMapListView::MakeFilterMenuContent::__anona39c84000502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 124 · function

```
TSharedRef<SWidget> SCustomLaunchMapListView::MakeFilterMenuContent::__anona39c84000502(const FText& Label, EMapSourceFlags Flag)
```

Лямбда AST · строки 124–144

```
123 Захват лямбды — [this]
125 Возвращает SNew(SCheckBox) .IsChecked_Lambda([this, Flag]() { return EnumHasAnyFlags(MapSourceFlags, Flag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, Flag](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { MapSourceFlags |= Flag; } else { MapSourceFlags &= ~Flag; } RefreshMapList(); OnMapFilterChanged.ExecuteIfBound(MapSourceFlags); }) [ SNew(STextBlock) .Text(Label) ]
```

<a id="sym-156584"></a>

## SCustomLaunchMapListView::MakeFilterMenuContent::__anona39c84000502::__anona39c84000602

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 126 · function

```
SCustomLaunchMapListView::MakeFilterMenuContent::__anona39c84000502::__anona39c84000602()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this, Flag]
126 Возвращает EnumHasAnyFlags(MapSourceFlags, Flag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156585"></a>

## SCustomLaunchMapListView::MakeFilterMenuContent::__anona39c84000502::__anona39c84000702

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 128 · function

```
SCustomLaunchMapListView::MakeFilterMenuContent::__anona39c84000502::__anona39c84000702(ECheckBoxState NewState)
```

Лямбда AST · строки 128–139

```
127 Захват лямбды — [this, Flag]
129 Если (NewState == ECheckBoxState::Checked)
131   Обновляет MapSourceFlags операцией |= с Flag
133 Иначе
135   Обновляет MapSourceFlags операцией &= с ~Flag
137 Вызывает RefreshMapList()
138 Вызывает OnMapFilterChanged.ExecuteIfBound(MapSourceFlags)
```

<a id="sym-156586"></a>

## SCustomLaunchMapListView::GetMapTreeNodeChildren

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 173 · function

```
void SCustomLaunchMapListView::GetMapTreeNodeChildren(FMapTreeNodePtr Node,TArray<FMapTreeNodePtr> & OutChildren)
```

Выполняет присваивание OutChildren из Node->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в OutChildren значение Node->Children
```

<a id="sym-156587"></a>

## SCustomLaunchMapListView::GenerateMapTreeNodeRow

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 181 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SCustomLaunchMapListView::GenerateMapTreeNodeRow(FMapTreeNodePtr Node,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 181–213

```
183 Возвращает SNew(STableRow<FMapTreeNodePtr>, OwnerTable) [ SNew(SCheckBox) .Padding(2) .IsChecked(this, &SCustomLaunchMapListView::GetMapTreeNodeCheckState, Node) .OnCheckStateChanged(this, &SCustomLaunchMapListView::SetMapTreeNodeCheckState, Node) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image(this, &SCustomLaunchMapListView::GetMapTreeNodeIcon, Node) .ColorAndOpacity(this, &SCustomLaunchMapListView::GetMapTreeNodeColor, Node) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0) [ SNew(STextBlock) .Text(FText::FromString(*Node->Name)) ] ] ]
```

<a id="sym-156588"></a>

## SCustomLaunchMapListView::GetMapTreeNodeIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 218 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const FSlateBrush * SCustomLaunchMapListView::GetMapTreeNodeIcon(FMapTreeNodePtr Node) const
```

AST · строки 218–232

```
220 Если (Node->Children.Num() == 0)
222   Возвращает FProjectLauncherStyle::GetBrush("Icons.Asset")
224 Иначе
224   Если (MapTreeView->IsItemExpanded(Node))
226     Возвращает FAppStyle::GetBrush("Icons.FolderOpen")
228   Иначе
230     Возвращает FAppStyle::GetBrush("Icons.FolderClosed")
```

<a id="sym-156589"></a>

## SCustomLaunchMapListView::GetMapTreeNodeColor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 236 · function

```
FSlateColor SCustomLaunchMapListView::GetMapTreeNodeColor(FMapTreeNodePtr Node) const
```

AST · строки 236–247

```
238 Если (Node->Children.Num() == 0)
240   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentOrange")
243 Иначе
245   Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentFolder")
```

<a id="sym-156590"></a>

## SCustomLaunchMapListView::GetMapTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 251 · function

```
ECheckBoxState SCustomLaunchMapListView::GetMapTreeNodeCheckState(FMapTreeNodePtr Node) const
```

AST · строки 251–254

```
253 Возвращает Node->CheckBoxState
```

<a id="sym-156591"></a>

## SCustomLaunchMapListView::SetMapTreeNodeCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 258 · function

```
void SCustomLaunchMapListView::SetMapTreeNodeCheckState(ECheckBoxState CheckBoxState,FMapTreeNodePtr Node)
```

AST · строки 258–266

```
260 Объявляет — TArray<FString> CheckedMaps = SelectedMaps.Get();
261 Вызывает SetCheckBoxStateRecursive(Node, CheckBoxState, CheckedMaps)
263 Вызывает OnSelectionChanged.ExecuteIfBound(CheckedMaps)
265 Вызывает RefreshCheckBoxState()
```

<a id="sym-156592"></a>

## SCustomLaunchMapListView::OnSearchFilterTextCommitted

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 270 · function

```
void SCustomLaunchMapListView::OnSearchFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitType)
```

AST · строки 270–274

```
272 Записывает в CurrentFilterText значение SearchText.ToString()
273 Вызывает RefreshMapList()
```

<a id="sym-156593"></a>

## SCustomLaunchMapListView::OnSearchFilterTextChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 278 · function

```
void SCustomLaunchMapListView::OnSearchFilterTextChanged(const FText & SearchText)
```

AST · строки 278–285

```
280 Записывает в CurrentFilterText значение SearchText.ToString()
281 Если (CurrentFilterText.IsEmpty())
283   Вызывает RefreshMapList()
```

<a id="sym-156594"></a>

## SCustomLaunchMapListView::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 289 · function

```
void SCustomLaunchMapListView::OnProjectChanged()
```

Передаёт управление RefreshMapList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает RefreshMapList()
```

<a id="sym-156595"></a>

## SCustomLaunchMapListView::RefreshMapList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 296 · function

```
void SCustomLaunchMapListView::RefreshMapList()
```

Выполняет присваивание bMapListDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в bMapListDirty значение true
```

<a id="sym-156596"></a>

## SCustomLaunchMapListView::RefreshMapListInternal

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 301 · function

```
void SCustomLaunchMapListView::RefreshMapListInternal()
```

AST · строки 301–466

```
303 Записывает в bMapListDirty значение false
306 Записывает в MapTreeRoot значение MakeShared<FMapTreeNode>()
307 Объявляет — auto AddMapPath = [this]( const FString& Path ) { // ignore this file if it isn't filtered if (!CurrentFilterText.IsEmpty() && !FPaths::GetBaseFilename(Path).Contains(CurrentFilterText)) { return; } if (bShowFolders) { TArray<FString> PathItems; Path.ParseIntoArray(PathItems, TEXT("/")); FMapTreeNodePtr Node = MapTreeRoot; for (const FString& PathItem : PathItems) { if (FMapTreeNodePtr* ChildPtr = Node->Children.FindByPredicate( [PathItem]( const FMapTreeNodePtr Node ) { return Node->Name == PathItem; } )) { Node = *ChildPtr; } else { FMapTreeNodePtr Child = Node->Children.Add_GetRef(MakeShared<FMapTreeNode>()); Child->Name = FPaths::GetBaseFilename(PathItem); Node = Child; } } } else { FMapTreeNodePtr Child = MapTreeRoot->Children.Add_GetRef(MakeShared<FMapTreeNode>()); Child->Name = FPaths::GetBaseFilename(Path); } };
343 Объявляет — bool bShowProjectMaps = !ProjectPath.Get().IsEmpty();
345 Объявляет — TArray<FString> AvailableMaps;
346 Объявляет — const FString WildCard = FString::Printf(TEXT("*%s"), *FPackageName::GetMapPackageExtension());
349 Если (bShowProjectMaps)
351   Объявляет — FString ProjectBasePath = FPaths::GetPath(FPaths::ConvertRelativePathToFull(ProjectPath.Get()));
352   Объявляет — FString ProjectName = FPaths::GetBaseFilename(ProjectPath.Get());
354   Объявляет — FString ProjectContentDir = FPaths::Combine( ProjectBasePath, TEXT("Content") );
355   Если (FPaths::IsRelative(ProjectContentDir))
357     Записывает в ProjectContentDir значение FPaths::Combine(FPaths::RootDir(), ProjectContentDir)
361   Объявляет — const FString DevelopersSubDir = FString(TEXT("/")) + FString(FPaths::DevelopersFolderName()) + TEXT("/");
362   Объявляет — const FString MyDeveloperSubDir = FString(TEXT("/")) + FString(FPaths::DevelopersFolderName()) + TEXT("/") + FPaths::GameUserDeveloperFolderName() + TEXT("/");
364   Объявляет — TArray<FString> ProjectMaps = Model->GetAvailableProjectMapPaths(ProjectBasePath);
365   Перебор — for (FString& ProjectMap : ProjectMaps)
368     Объявляет — FString RelativePath = ProjectMap;
369     Вызывает RelativePath.RemoveFromStart(*ProjectContentDir)
370     Вызывает RelativePath.ReplaceCharInline('\\', '/')
372     Объявляет — const bool bIsInDevelopersDir = RelativePath.StartsWith(*DevelopersSubDir);
373     Если (bIsInDevelopersDir)
375       Объявляет — const bool bIsMyDeveloperContent = RelativePath.StartsWith(*MyDeveloperSubDir);
377       Если (bIsMyDeveloperContent && !EnumHasAnyFlags(MapSourceFlags, EMapSourceFlags::MyDeveloperContent))
379         Переходит к следующей итерации — continue;
382       Если (!bIsMyDeveloperContent && !EnumHasAnyFlags(MapSourceFlags, EMapSourceFlags::OtherDeveloperContent))
384         Переходит к следующей итерации — continue;
388     Вызывает AvailableMaps.AddUnique(FPaths::GetBaseFilename(ProjectMap))
390     Вызывает ProjectMap.RemoveFromStart(*ProjectContentDir)
391     Вызывает ProjectMap.ReplaceCharInline('\\', '/')
392     Вызывает AddMapPath(ProjectName / ProjectMap)
398 Если (EnumHasAnyFlags(MapSourceFlags, EMapSourceFlags::EngineContent) || !bShowProjectMaps)
400   Объявляет — FString EngineContentDir = FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir());
401   Объявляет — TArray<FString> EngineMaps = Model->GetAvailableEngineMapPaths();
402   Перебор — for (FString& EngineMap : EngineMaps)
404     Вызывает AvailableMaps.AddUnique(FPaths::GetBaseFilename(EngineMap))
406     Записывает в EngineMap значение FPaths::ConvertRelativePathToFull(EngineMap)
407     Вызывает EngineMap.RemoveFromStart(*EngineContentDir)
408     Вызывает EngineMap.ReplaceCharInline('\\', '/')
409     Вызывает AddMapPath(TEXT("Engine") / EngineMap)
414 Если (EnumHasAnyFlags(MapSourceFlags, EMapSourceFlags::ProjectPlugins | EMapSourceFlags::EnginePlugins))
416   Объявляет — TArray<TSharedRef<IPlugin>> Plugins = IPluginManager::Get().GetEnabledPluginsWithContent();
417   Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
419     Объявляет — FString ContentDir = FPaths::ConvertRelativePathToFull(Plugin->GetContentDir());
420     Если (ContentDir.IsEmpty())
422       Переходит к следующей итерации — continue;
425     Объявляет — EPluginType PluginType = Plugin->GetType();
426     Объявляет — const bool bIsProjectPlugin = (PluginType == EPluginType::Project || PluginType == EPluginType::Mod || PluginType == EPluginType::External);
427     Объявляет — const bool bIsEnginePlugin = (PluginType == EPluginType::Engine || PluginType == EPluginType::Enterprise);
429     Если (!(bIsProjectPlugin && EnumHasAnyFlags(MapSourceFlags, EMapSourceFlags::ProjectPlugins)) && !(bIsEnginePlugin && EnumHasAnyFlags(MapSourceFlags, EMapSourceFlags::EnginePlugins)))
432       Переходит к следующей итерации — continue;
435     Объявляет — FString PluginName = Plugin->GetFriendlyName();
436     Объявляет — TArray<FString> PluginMaps = Model->GetAvailablePluginMapPaths(ContentDir);
437     Перебор — for (const FString& MapPath : PluginMaps)
439       Вызывает AvailableMaps.AddUnique(FPaths::GetBaseFilename(MapPath))
441       Объявляет — FString RelativeMap = FPaths::ConvertRelativePathToFull(MapPath);
442       Вызывает RelativeMap.RemoveFromStart(*ContentDir)
443       Вызывает RelativeMap.ReplaceCharInline('\\', '/')
444       Вызывает AddMapPath(PluginName / RelativeMap)
450 Перебор — for (const FString& CookedMap : SelectedMaps.Get() )
452   Если (!AvailableMaps.Contains(CookedMap))
454     Вызывает AddMapPath(TEXT("Missing") / CookedMap)
458 Вызывает RefreshCheckBoxState(true)
460 Записывает в MapTreeViewItemsSource значение MapTreeRoot->Children
461 Если (MapTreeView.IsValid())
463   Вызывает MapTreeView->RequestTreeRefresh()
```

<a id="sym-156597"></a>

## SCustomLaunchMapListView::RefreshMapListInternal::__anona39c84000802

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 308 · function

```
SCustomLaunchMapListView::RefreshMapListInternal::__anona39c84000802( const FString& Path )
```

Лямбда AST · строки 308–340

```
307 Захват лямбды — [this]
310 Если (!CurrentFilterText.IsEmpty() && !FPaths::GetBaseFilename(Path).Contains(CurrentFilterText))
312   Завершает вызов без значения
315 Если (bShowFolders)
317   Объявляет — TArray<FString> PathItems;
318   Вызывает Path.ParseIntoArray(PathItems, TEXT("/"))
320   Объявляет — FMapTreeNodePtr Node = MapTreeRoot;
321   Перебор — for (const FString& PathItem : PathItems)
323     Если (FMapTreeNodePtr* ChildPtr = Node->Children.FindByPredicate( [PathItem]( const FMapTreeNodePtr Node ) { return Node->Name == PathItem; } ))
325       Записывает в Node значение *ChildPtr
327     Иначе
329       Объявляет — FMapTreeNodePtr Child = Node->Children.Add_GetRef(MakeShared<FMapTreeNode>());
330       Записывает в Child->Name значение FPaths::GetBaseFilename(PathItem)
331       Записывает в Node значение Child
335 Иначе
337   Объявляет — FMapTreeNodePtr Child = MapTreeRoot->Children.Add_GetRef(MakeShared<FMapTreeNode>());
338   Записывает в Child->Name значение FPaths::GetBaseFilename(Path)
```

<a id="sym-156598"></a>

## SCustomLaunchMapListView::RefreshMapListInternal::__anona39c84000802::__anona39c84000902

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 323 · function

```
SCustomLaunchMapListView::RefreshMapListInternal::__anona39c84000802::__anona39c84000902( const FMapTreeNodePtr Node )
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [PathItem]
323 Возвращает Node->Name == PathItem
```

<a id="sym-156599"></a>

## SCustomLaunchMapListView::RefreshCheckBoxState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 470 · function

```
void SCustomLaunchMapListView::RefreshCheckBoxState(bool bExpand)
```

Передаёт управление RefreshCheckBoxStateRecursive с аргументами MapTreeRoot, bExpand. Сам вызов записан как отдельная инструкция.

AST · строки 470–473

```
472 Вызывает RefreshCheckBoxStateRecursive(MapTreeRoot, bExpand)
```

<a id="sym-156600"></a>

## SCustomLaunchMapListView::RefreshCheckBoxStateRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 477 · function

```
ECheckBoxState SCustomLaunchMapListView::RefreshCheckBoxStateRecursive(FMapTreeNodePtr Node,bool bExpand)
```

AST · строки 477–518

```
480 Записывает в Node->bFiltered значение !CurrentFilterText.IsEmpty() && Node->Name.Contains(CurrentFilterText)
483 Если (Node->Children.Num() == 0)
485   Возвращает SelectedMaps.Get().Contains(Node->Name) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
489 Объявляет — ECheckBoxState LastBoxState = ECheckBoxState::Undetermined;
490 Цикл — for (int32 Index = 0; Index < Node->Children.Num(); Index++)
493   Объявляет — FMapTreeNodePtr Child = Node->Children[Index];
494   Записывает в Child->CheckBoxState значение RefreshCheckBoxStateRecursive(Child, bExpand)
497   Если (bExpand && (Child->bFiltered || Child->CheckBoxState != ECheckBoxState::Unchecked))
499     Вызывает MapTreeView->SetItemExpansion(Child, true)
503   Если (Index > 0 && Child->CheckBoxState != LastBoxState)
505     Записывает в LastBoxState значение ECheckBoxState::Undetermined
507   Иначе
509     Записывает в LastBoxState значение Child->CheckBoxState
513   Обновляет Node->bFiltered операцией |= с Child->bFiltered
517 Возвращает LastBoxState
```

<a id="sym-156601"></a>

## SCustomLaunchMapListView::SetCheckBoxStateRecursive

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 522 · function

```
void SCustomLaunchMapListView::SetCheckBoxStateRecursive(FMapTreeNodePtr Node,ECheckBoxState CheckBoxState,TArray<FString> & CheckedMaps)
```

AST · строки 522–544

```
524 Записывает в Node->CheckBoxState значение CheckBoxState
526 Если (Node->Children.Num() == 0)
528   Если (CheckBoxState == ECheckBoxState::Checked)
530     Вызывает CheckedMaps.Add(Node->Name)
532   Иначе
534     Вызывает CheckedMaps.Remove(Node->Name)
537 Иначе
539   Перебор — for (FMapTreeNodePtr Child : Node->Children)
541     Вызывает SetCheckBoxStateRecursive(Child, CheckBoxState, CheckedMaps)
```

<a id="sym-156602"></a>

## SCustomLaunchMapListView::Tick

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 547 · function

```
void SCustomLaunchMapListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 547–556

```
549 Если (bMapListDirty && bHasPaintedThisFrame)
551   Вызывает RefreshMapListInternal()
554 Записывает в bHasPaintedThisFrame значение false
555 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-156603"></a>

## SCustomLaunchMapListView::OnPaint

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchMapListView.cpp, строка 558 · function

```
int32 SCustomLaunchMapListView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 558–562

```
560 Записывает в bHasPaintedThisFrame значение true
561 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-156604"></a>

## SCustomLaunchPlatformCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 19 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchPlatformCombo::Construct(const FArguments & InArgs)
```

AST · строки 19–62

```
21 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
22 Записывает в SelectedPlatforms значение InArgs._SelectedPlatforms
23 Записывает в GetAdvancedPlatformsOption значение InArgs._GetAdvancedPlatformsOption
24 Записывает в SupportedBuildTargets значение InArgs._SupportedBuildTargets
27 Объявляет — FSlateFontInfo Font = InArgs._Font.IsSet() ? InArgs._Font.Get() : InArgs._TextStyle->Font;
29 Операция — ChildSlot [ SAssignNew(PlatformsComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&PlatformsList) .OnGenerateWidget( this, &SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget ) .OnSelectionChanged( this, &SCustomLaunchPlatformCombo::OnPlatformSelectionChanged ) .MaxListHeight(1024) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4,0, 4, 0) [ SNew(SImage) .Visibility_Lambda([this]() { return (SelectedPlatforms.Get().Num() <= 1) ? EVisibility::Visible : EVisibility::Collapsed; } ) .DesiredSizeOverride(FVector2D(16,16)) .Image(this, &SCustomLaunchPlatformCombo::GetSelectedPlatformBrush) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCustomLaunchPlatformCombo::GetSelectedPlatformName) .Font(Font) ] ] ]
61 Вызывает RefreshPlatformsList()
```

<a id="sym-156605"></a>

## SCustomLaunchPlatformCombo::Construct::__anonf520a3600102

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 45 · function

```
SCustomLaunchPlatformCombo::Construct::__anonf520a3600102()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Возвращает (SelectedPlatforms.Get().Num() <= 1) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-156606"></a>

## SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 68 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget(TSharedPtr<FString> Platform)
```

AST · строки 68–119

```
70 Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = (!Platform.IsValid() || Platform->IsEmpty()) ? nullptr : PlatformInfo::FindPlatformInfo(FName(*Platform));
71 Если (PlatformInfo != nullptr)
73   Объявляет — bool bIsGroupStart = BuildTargetGroupStarts.Contains(*Platform);
74   Объявляет — int32 GroupPadding = bIsGroupStart ? 16 : 0;
75   Объявляет — int32 Indent = PlatformInfo->IsVanilla() ? 0 : 16;
77   Возвращает SNew(SBox) .Padding(0,GroupPadding,0,0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Visibility_Lambda( [this]() { return GetAdvancedPlatformsOption.Get() ? EVisibility::Visible : EVisibility::Collapsed; } ) .IsChecked( this, &SCustomLaunchPlatformCombo::GetPlatformCheckState, Platform ) .OnCheckStateChanged( this, &SCustomLaunchPlatformCombo::SetPlatformCheckState, Platform ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4+Indent,2,4,2) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16,16)) .Image(FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2,2,2,2) [ SNew(STextBlock) .Text(PlatformInfo->DisplayName) .ColorAndOpacity_Lambda( [this, PlatformInfo] { return SCustomLaunchPlatformCombo::GetPlatformTextColor(PlatformInfo); } ) ] ]
115 Иначе
117   Возвращает SNullWidget::NullWidget
```

<a id="sym-156607"></a>

## SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget::__anonf520a3600202

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 87 · function

```
SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget::__anonf520a3600202()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Возвращает GetAdvancedPlatformsOption.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-156608"></a>

## SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget::__anonf520a3600302

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 109 · function

```
SCustomLaunchPlatformCombo::OnGeneratePlatformListWidget::__anonf520a3600302
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [this, PlatformInfo]
109 Возвращает SCustomLaunchPlatformCombo::GetPlatformTextColor(PlatformInfo)
```

<a id="sym-156609"></a>

## SCustomLaunchPlatformCombo::OnPlatformSelectionChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 124 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchPlatformCombo::OnPlatformSelectionChanged(TSharedPtr<FString> Platform,ESelectInfo::Type InSelectInfo)
```

AST · строки 124–138

```
126 Если (!Platform.IsValid())
128   Завершает вызов без значения
131 Объявляет — TArray<FString> Platforms;
132 Если (!Platform->IsEmpty())
134   Вызывает Platforms.Add(*Platform)
137 Вызывает OnSelectionChanged.ExecuteIfBound(Platforms)
```

<a id="sym-156610"></a>

## SCustomLaunchPlatformCombo::GetSelectedPlatformBrush

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 142 · function

```
const FSlateBrush * SCustomLaunchPlatformCombo::GetSelectedPlatformBrush() const
```

AST · строки 142–160

```
144 Объявляет — const TArray<FString>& Platforms = SelectedPlatforms.Get();
146 Если (Platforms.Num() == 1)
148   Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(Platforms[0]));
149   Если (PlatformInfo != nullptr)
151     Возвращает FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal))
154 Иначе
154   Если (Platforms.Num() == 0)
156     Возвращает FAppStyle::Get().GetBrush("Icons.WarningWithColor")
159 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-156611"></a>

## SCustomLaunchPlatformCombo::GetSelectedPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 164 · function

```
FText SCustomLaunchPlatformCombo::GetSelectedPlatformName() const
```

AST · строки 164–182

```
166 Объявляет — const TArray<FString>& Platforms = SelectedPlatforms.Get();
168 Если (Platforms.Num() == 1)
170   Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = PlatformInfo::FindPlatformInfo(FName(Platforms[0]));
171   Если (PlatformInfo != nullptr)
173     Возвращает PlatformInfo->DisplayName
176 Иначе
176   Если (Platforms.Num() > 1)
178     Возвращает FText::Format( LOCTEXT("MultiplePlatforms", "Multiple Platforms ({0})"), FText::FromString(FString::Join(Platforms, TEXT(", "))))
181 Возвращает LOCTEXT("NoPlatform", "(no platform)")
```

<a id="sym-156612"></a>

## SCustomLaunchPlatformCombo::GetPlatformCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 185 · function

```
ECheckBoxState SCustomLaunchPlatformCombo::GetPlatformCheckState(const TSharedPtr<FString> Platform) const
```

AST · строки 185–194

```
187 Если (!Platform.IsValid() || Platform->IsEmpty())
189   Возвращает ECheckBoxState::Unchecked
192 Объявляет — const TArray<FString>& Platforms = SelectedPlatforms.Get();
193 Возвращает Platforms.Contains(*Platform) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-156613"></a>

## SCustomLaunchPlatformCombo::SetPlatformCheckState

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 196 · function

```
void SCustomLaunchPlatformCombo::SetPlatformCheckState(ECheckBoxState CheckState,TSharedPtr<FString> Platform)
```

AST · строки 196–214

```
198 Если (!Platform.IsValid() || Platform->IsEmpty())
200   Завершает вызов без значения
203 Объявляет — TArray<FString> Platforms = SelectedPlatforms.Get();
204 Если (CheckState == ECheckBoxState::Checked)
206   Вызывает Platforms.AddUnique(*Platform)
208 Иначе
210   Вызывает Platforms.Remove(*Platform)
213 Вызывает OnSelectionChanged.ExecuteIfBound(Platforms)
```

<a id="sym-156614"></a>

## SCustomLaunchPlatformCombo::GetPlatformTextColor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 216 · function

```
FSlateColor SCustomLaunchPlatformCombo::GetPlatformTextColor(const PlatformInfo::FTargetPlatformInfo * PlatformInfo)
```

AST · строки 216–241

```
218 Объявляет — TSet<EBuildTargetType> BuildTargets = SupportedBuildTargets.Get();
219 Если (PlatformInfo != nullptr && BuildTargets.Num() > 0)
221   Объявляет — bool bHasSupportedBuildTarget;
223   Записывает в bHasSupportedBuildTarget значение BuildTargets.Contains(PlatformInfo->PlatformType)
224   Если (!GetAdvancedPlatformsOption.Get() && !bHasSupportedBuildTarget)
226     Записывает в bHasSupportedBuildTarget значение PlatformInfo->VanillaInfo->Flavors.ContainsByPredicate( [BuildTargets]( const PlatformInfo::FTargetPlatformInfo* Info ) { return BuildTargets.Contains(Info->PlatformType); })
233   Если (!bHasSupportedBuildTarget)
235     Возвращает FSlateColor::UseSubduedForeground()
240 Возвращает FSlateColor::UseForeground()
```

<a id="sym-156615"></a>

## SCustomLaunchPlatformCombo::GetPlatformTextColor::__anonf520a3600402

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 228 · function

```
SCustomLaunchPlatformCombo::GetPlatformTextColor::__anonf520a3600402( const PlatformInfo::FTargetPlatformInfo* Info )
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [BuildTargets]
229 Возвращает BuildTargets.Contains(Info->PlatformType)
```

<a id="sym-156616"></a>

## SCustomLaunchPlatformCombo::RefreshPlatformsList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 243 · function

```
void SCustomLaunchPlatformCombo::RefreshPlatformsList()
```

AST · строки 243–309

```
245 Вызывает PlatformsList.Reset()
246 Вызывает BuildTargetGroupStarts.Reset()
248 Если (GetAdvancedPlatformsOption.Get())
251   Объявляет — TArray<PlatformInfo::FTargetPlatformInfo*> SortedPlatformInfos = PlatformInfo::GetPlatformInfoArray();
252   Вызывает SortedPlatformInfos.Sort( [](const PlatformInfo::FTargetPlatformInfo& A, const PlatformInfo::FTargetPlatformInfo& B) { if (A.PlatformType != B.PlatformType) { return (int)A.PlatformType < (int)B.PlatformType; } if (A.IniPlatformName != B.IniPlatformName) { return A.IniPlatformName.ToString() < B.IniPlatformName.ToString(); } if (A.IsVanilla() != B.IsVanilla()) { return A.IsVanilla(); } return A.Name.ToString() < B.Name.ToString(); // fallback - should not get here })
273   Объявляет — EBuildTargetType PrevPlatformType = (SortedPlatformInfos.Num() > 0) ? SortedPlatformInfos[0]->PlatformType : EBuildTargetType::Unknown;
274   Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : SortedPlatformInfos)
276     Если (PlatformInfo->PlatformType == EBuildTargetType::Program || PlatformInfo->PlatformType == EBuildTargetType::Editor)
278       Переходит к следующей итерации — continue;
282     Объявляет — FString PlatformName = PlatformInfo->Name.ToString();
284     Вызывает PlatformsList.Add(MakeShared<FString>(PlatformName))
287     Если (PlatformInfo->PlatformType != PrevPlatformType)
289       Вызывает BuildTargetGroupStarts.Add(PlatformName)
290       Записывает в PrevPlatformType значение PlatformInfo->PlatformType
295 Иначе
297   Перебор — for (const PlatformInfo::FTargetPlatformInfo* PlatformInfo : PlatformInfo::GetPlatformInfoArray())
299     Если ( PlatformInfo->PlatformType != EBuildTargetType::Game)
301       Переходит к следующей итерации — continue;
304     Вызывает PlatformsList.Add(MakeShared<FString>(PlatformInfo->Name.ToString()))
308 Вызывает PlatformsComboBox->RefreshOptions()
```

<a id="sym-156617"></a>

## SCustomLaunchPlatformCombo::RefreshPlatformsList::__anonf520a3600502

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchPlatformCombo.cpp, строка 253 · function

```
SCustomLaunchPlatformCombo::RefreshPlatformsList::__anonf520a3600502(const PlatformInfo::FTargetPlatformInfo& A, const PlatformInfo::FTargetPlatformInfo& B)
```

Лямбда AST · строки 253–270

```
252 Захват лямбды — []
254 Если (A.PlatformType != B.PlatformType)
256   Возвращает (int)A.PlatformType < (int)B.PlatformType
259 Если (A.IniPlatformName != B.IniPlatformName)
261   Возвращает A.IniPlatformName.ToString() < B.IniPlatformName.ToString()
264 Если (A.IsVanilla() != B.IsVanilla())
266   Возвращает A.IsVanilla()
269 Возвращает A.Name.ToString() < B.Name.ToString()
```

<a id="sym-156618"></a>

## SCustomLaunchProjectCombo::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchProjectCombo.cpp, строка 18 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchProjectCombo::Construct(const FArguments & InArgs)
```

AST · строки 18–42

```
20 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
21 Записывает в SelectedProject значение InArgs._SelectedProject
22 Записывает в HasProject значение InArgs._HasProject
23 Записывает в bShowAnyProjectOption значение InArgs._ShowAnyProjectOption
24 Записывает в CurrentProjectOption значение InArgs._CurrentProjectOption
26 Объявляет — FSlateFontInfo Font = InArgs._Font.IsSet() ? InArgs._Font.Get() : InArgs._TextStyle->Font;
28 Операция — ChildSlot [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(this, &SCustomLaunchProjectCombo::GetProjectName) .Font(Font) ] .MenuContent() [ MakeProjectSelectionWidget() ] ]
```

<a id="sym-156619"></a>

## SCustomLaunchProjectCombo::MakeProjectSelectionWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchProjectCombo.cpp, строка 48 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCustomLaunchProjectCombo::MakeProjectSelectionWidget()
```

AST · строки 48–112

```
50 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
53 Если (bShowAnyProjectOption)
55   Объявляет — FUIAction AnyProjectAction(FExecuteAction::CreateSP(this, &SCustomLaunchProjectCombo::SetProjectPath, FString()));
56   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AnyProjectAction", "Any Project"), LOCTEXT("AnyProjectActionHint", "This profile can be used on any project. Build target selection will not be available."), FSlateIcon(), AnyProjectAction)
57   Вызывает MenuBuilder.AddMenuSeparator()
61 Объявляет — FString ProjectName;
62 Если (CurrentProjectOption != ECurrentProjectOption::None)
64   Объявляет — FString ProjectPath;
65   Если (FPaths::IsProjectFilePathSet())
67     Записывает в ProjectName значение FPaths::GetBaseFilename(FPaths::GetProjectFilePath())
68     Если (CurrentProjectOption == ECurrentProjectOption::ActualProject)
70       Записывает в ProjectPath значение FPaths::GetProjectFilePath()
74   Если (ProjectName.IsEmpty() && GIsEditor)
76     Объявляет — FUIAction CurrentProjectAction(FExecuteAction::CreateSP(this, &SCustomLaunchProjectCombo::SetProjectPath, FString()));
77     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CurrentProjectAction", "Current Project"), LOCTEXT("CurrentProjectHint", "Use the current project"), FSlateIcon(), CurrentProjectAction)
79   Иначе
79     Если (CurrentProjectOption == ECurrentProjectOption::Empty && !ProjectName.IsEmpty() )
81       Объявляет — FUIAction CurrentProjectAction(FExecuteAction::CreateSP(this, &SCustomLaunchProjectCombo::SetProjectPath, FString()));
82       Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("CurrentProjectActionFmt", "Current Project ({0})"), FText::FromString(ProjectName)), LOCTEXT("CurrentProjectHint", "Use the current project"), FSlateIcon(), CurrentProjectAction)
84     Иначе
84       Если (!ProjectName.IsEmpty())
86         Объявляет — FUIAction CurrentProjectAction(FExecuteAction::CreateSP(this, &SCustomLaunchProjectCombo::SetProjectPath, ProjectPath));
87         Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("CurrentProjectActionFmt", "Current Project ({0})"), FText::FromString(ProjectName)), LOCTEXT("CurrentProjectHint", "Use the current project"), FSlateIcon(), CurrentProjectAction)
92 Объявляет — const TArray<FString>& AvailableGames = FGameProjectHelper::GetAvailableGames();
93 Цикл — for (int32 Index = 0; Index < AvailableGames.Num(); ++Index)
95   Объявляет — FString ProjectPath = FPaths::RootDir() / AvailableGames[Index] / AvailableGames[Index] + TEXT(".uproject");
96   Если (CurrentProjectOption == ECurrentProjectOption::ActualProject && !ProjectName.IsEmpty() && AvailableGames[Index] == ProjectName)
98     Переходит к следующей итерации — continue;
101   Объявляет — FUIAction ProjectAction(FExecuteAction::CreateSP(this, &SCustomLaunchProjectCombo::SetProjectPath, ProjectPath));
102   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(AvailableGames[Index]), FText::FromString(ProjectPath), FSlateIcon(), ProjectAction)
106 Вызывает MenuBuilder.AddMenuSeparator()
107 Объявляет — FUIAction BrowseAction(FExecuteAction::CreateSP(this, &SCustomLaunchProjectCombo::OnBrowseForProject));
108 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("BrowseAction", "Browse..."), LOCTEXT("BrowseActionHint", "Browse for a project on your computer"), FSlateIcon(), BrowseAction)
111 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-156620"></a>

## SCustomLaunchProjectCombo::OnBrowseForProject

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchProjectCombo.cpp, строка 116 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCustomLaunchProjectCombo::OnBrowseForProject()
```

AST · строки 116–127

```
118 Объявляет — FString DefaultPath = FPaths::RootDir();
120 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
122 Объявляет — TArray<FString> OutFiles;
123 Если (FDesktopPlatformModule::Get()->OpenFileDialog(ParentWindowHandle, LOCTEXT("SelectProjectDialogTitle", "Select a project").ToString(), DefaultPath, TEXT(""), TEXT("Project files (*.uproject)|*.uproject"), EFileDialogFlags::None, OutFiles))
125   Вызывает SetProjectPath(OutFiles[0])
```

<a id="sym-156621"></a>

## SCustomLaunchProjectCombo::GetProjectName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchProjectCombo.cpp, строка 129 · function

```
FText SCustomLaunchProjectCombo::GetProjectName() const
```

AST · строки 129–150

```
131 Объявляет — FString ProjectPath = SelectedProject.Get();
133 Если (!ProjectPath.IsEmpty() && (HasProject.Get() || CurrentProjectOption == ECurrentProjectOption::None))
135   Возвращает FText::FromString(FPaths::GetBaseFilename(ProjectPath))
138 Если (!ProjectPath.IsEmpty() && CurrentProjectOption == ECurrentProjectOption::Empty)
140   Возвращает LOCTEXT("CurrentProjectAction", "Current Project")
142 Иначе
142   Если (ProjectPath.IsEmpty() && bShowAnyProjectOption)
144     Возвращает LOCTEXT("AnyProjectAction", "Any Project")
146   Иначе
148     Возвращает LOCTEXT("SelectProjectAction", "Select...")
```

<a id="sym-156622"></a>

## SCustomLaunchProjectCombo::SetProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Private/Widgets/Shared/SCustomLaunchProjectCombo.cpp, строка 152 · function

```
void SCustomLaunchProjectCombo::SetProjectPath(FString ProjectPath)
```

Передаёт управление OnSelectionChanged.ExecuteIfBound с аргументами ProjectPath. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает OnSelectionChanged.ExecuteIfBound(ProjectPath)
```

<a id="sym-156623"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::FAutomatedTestLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 19 · prototype

```
UE_API ProjectLauncher::FAutomatedTestLaunchExtensionInstance::FAutomatedTestLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155570)

<a id="sym-156624"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 22 · prototype

```
UE_API void ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnAdded()
```

[Разбор связанной реализации](symbols-0156.md#sym-155571)

<a id="sym-156625"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 23 · prototype

```
UE_API void ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnRemoved()
```

[Разбор связанной реализации](symbols-0156.md#sym-155572)

<a id="sym-156626"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnTestAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 28 · prototype

```
void ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnTestAdded(ILauncherProfileAutomatedTestRef InAutomatedTest)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156627"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnTestRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 33 · function

```
void ProjectLauncher::FAutomatedTestLaunchExtensionInstance::OnTestRemoved(ILauncherProfileAutomatedTestRef InAutomatedTest)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-156628"></a>

## ProjectLauncher::FAutomatedTestLaunchExtensionInstance::GetTest

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 38 · prototype

```
UE_API ILauncherProfileAutomatedTestPtr ProjectLauncher::FAutomatedTestLaunchExtensionInstance::GetTest() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155573)

Комментарий исходника

```
Access this extension's automated test if it has been created
```

<a id="sym-156629"></a>

## ProjectLauncher::FAutomatedTestLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 45 · prototype

```
UE_API void ProjectLauncher::FAutomatedTestLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155574)

<a id="sym-156630"></a>

## ProjectLauncher::FAutomatedTestLaunchExtension::GetIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 46 · prototype

```
UE_API FSlateIcon ProjectLauncher::FAutomatedTestLaunchExtension::GetIcon() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155575)

<a id="sym-156631"></a>

## ProjectLauncher::FAutomatedTestLaunchExtension::CreateUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/AutomatedTestLaunchExtension.h, строка 49 · prototype

```
UE_API ILauncherProfileUATCommandRef ProjectLauncher::FAutomatedTestLaunchExtension::CreateUATCommand(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155576)

<a id="sym-156632"></a>

## ProjectLauncher::FBuildCookRunExtension::FBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 30 · prototype

```
UE_API ProjectLauncher::FBuildCookRunExtension::FBuildCookRunExtension(const FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155577)

<a id="sym-156633"></a>

## ProjectLauncher::FBuildCookRunExtension::~FBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 31 · prototype

```
UE_API ProjectLauncher::FBuildCookRunExtension::~FBuildCookRunExtension()
```

[Разбор связанной реализации](symbols-0156.md#sym-155578)

<a id="sym-156634"></a>

## ProjectLauncher::FBuildCookRunExtension::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 37 · function

```
void ProjectLauncher::FBuildCookRunExtension::CustomizeTree(FLaunchProfileTreeNode & ProfileTreeNode)
```

Границы Ctags · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-156635"></a>

## ProjectLauncher::FBuildCookRunExtension::AddDefaultHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 42 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FBuildCookRunExtension::AddDefaultHeading(FLaunchProfileTreeNode & ProfileTreeNode) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155580)

Комментарий исходника

```
Create the default heading for this extension
```

<a id="sym-156636"></a>

## ProjectLauncher::FBuildCookRunExtension::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 49 · function

```
void ProjectLauncher::FBuildCookRunExtension::CustomizeUATCommandLine(FString & InOutCommandLine)
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-156637"></a>

## ProjectLauncher::FBuildCookRunExtension::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 54 · function

```
void ProjectLauncher::FBuildCookRunExtension::OnPropertyChanged()
```

Границы Ctags · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-156638"></a>

## ProjectLauncher::FBuildCookRunExtension::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 59 · function

```
void ProjectLauncher::FBuildCookRunExtension::OnProjectChanged()
```

Границы Ctags · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-156639"></a>

## ProjectLauncher::FBuildCookRunExtension::OnValidate

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 64 · function

```
void ProjectLauncher::FBuildCookRunExtension::OnValidate()
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-156640"></a>

## ProjectLauncher::FBuildCookRunExtension::GetExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 69 · function

```
TSharedRef<FLaunchExtension> ProjectLauncher::FBuildCookRunExtension::GetExtension() const
```

AST · строки 69–69

```
69 Возвращает Extension
```

<a id="sym-156641"></a>

## ProjectLauncher::FBuildCookRunExtension::GetExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 74 · function

```
TSharedRef<FLaunchExtensionInstance> ProjectLauncher::FBuildCookRunExtension::GetExtensionInstance() const
```

AST · строки 74–74

```
74 Возвращает ExtensionInstance
```

<a id="sym-156642"></a>

## ProjectLauncher::FBuildCookRunExtension::GetProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 80 · function

```
ILauncherProfileRef ProjectLauncher::FBuildCookRunExtension::GetProfile() const
```

AST · строки 80–80

```
80 Возвращает Profile
```

<a id="sym-156643"></a>

## ProjectLauncher::FBuildCookRunExtension::GetBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 85 · function

```
ILauncherProfileBuildCookRunRef ProjectLauncher::FBuildCookRunExtension::GetBuildCookRun() const
```

AST · строки 85–85

```
85 Возвращает BuildCookRun
```

<a id="sym-156644"></a>

## ProjectLauncher::FBuildCookRunExtension::GetDefaultBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 90 · function

```
ILauncherProfileBuildCookRunRef ProjectLauncher::FBuildCookRunExtension::GetDefaultBuildCookRun() const
```

AST · строки 90–90

```
90 Возвращает DefaultBuildCookRun
```

<a id="sym-156645"></a>

## ProjectLauncher::FBuildCookRunExtension::GetModel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 95 · function

```
TSharedRef<FModel> ProjectLauncher::FBuildCookRunExtension::GetModel() const
```

AST · строки 95–95

```
95 Возвращает Model
```

<a id="sym-156646"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 106 · prototype

```
UE_API FString ProjectLauncher::FBuildCookRunExtension::GetConfigString(EConfig Config,const TCHAR * Name,const TCHAR * DefaultValue=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155581)

Комментарий исходника

```
Read a configuration string value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the property, or DefaultValue if it isn't found
```

<a id="sym-156647"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 116 · prototype

```
UE_API bool ProjectLauncher::FBuildCookRunExtension::GetConfigBool(EConfig Config,const TCHAR * Name,bool DefaultValue=false) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155582)

Комментарий исходника

```
Read a configuration bool value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the property, or DefaultValue if it isn't found
```

<a id="sym-156648"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 126 · prototype

```
UE_API int32 ProjectLauncher::FBuildCookRunExtension::GetConfigInteger(EConfig Config,const TCHAR * Name,int32 DefaultValue=0) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155583)

Комментарий исходника

```
Read a configuration int value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the property, or DefaultValue if it isn't found
```

<a id="sym-156649"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 136 · prototype

```
UE_API float ProjectLauncher::FBuildCookRunExtension::GetConfigFloat(EConfig Config,const TCHAR * Name,float DefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155584)

Комментарий исходника

```
Read a configuration float value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the property, or DefaultValue if it isn't found
```

<a id="sym-156650"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 145 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunExtension::SetConfigString(EConfig Config,const TCHAR * Name,const FString & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155585)

Комментарий исходника

```
Write a configuration string value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156651"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 154 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunExtension::SetConfigBool(EConfig Config,const TCHAR * Name,const bool & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155586)

Комментарий исходника

```
Write a configuration bool value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156652"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 163 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunExtension::SetConfigInteger(EConfig Config,const TCHAR * Name,const int32 & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155587)

Комментарий исходника

```
Write a configuration int value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156653"></a>

## ProjectLauncher::FBuildCookRunExtension::SetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 172 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunExtension::SetConfigFloat(EConfig Config,const TCHAR * Name,const float & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155588)

Комментарий исходника

```
Write a configuration float value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156654"></a>

## ProjectLauncher::FBuildCookRunExtension::OnUATCommandValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 175 · prototype

```
void ProjectLauncher::FBuildCookRunExtension::OnUATCommandValidation(ILauncherProfileUATCommandRef UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155579)

<a id="sym-156655"></a>

## ProjectLauncher::FBuildCookRunExtension::GetConfigKeyName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 176 · prototype

```
UE_API FString ProjectLauncher::FBuildCookRunExtension::GetConfigKeyName(const TCHAR * Name) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155589)

<a id="sym-156656"></a>

## ProjectLauncher::IBuildCookRunExtensionFactory::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 201 · prototype

```
TSharedRef<FBuildCookRunExtension> ProjectLauncher::IBuildCookRunExtensionFactory::CreateBuildCookRunExtension(const FBuildCookRunExtension::FArgs & InArgs)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156657"></a>

## ProjectLauncher::IBuildCookRunExtensionFactory::HasActiveBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 206 · prototype

```
bool ProjectLauncher::IBuildCookRunExtensionFactory::HasActiveBuildCookRunExtension() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156658"></a>

## ProjectLauncher::IBuildCookRunExtensionFactory::CustomizeBuildCookRunExtensionMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 211 · prototype

```
void ProjectLauncher::IBuildCookRunExtensionFactory::CustomizeBuildCookRunExtensionMenu(FMenuBuilder & InMenuBuilder,const ILauncherProfileBuildCookRunRef & InBuildCookRun)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156659"></a>

## ProjectLauncher::IBuildCookRunExtensionFactory::IsBuildCookRunExtensionEnabledByDefault

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 217 · prototype

```
bool ProjectLauncher::IBuildCookRunExtensionFactory::IsBuildCookRunExtensionEnabledByDefault(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156660"></a>

## ProjectLauncher::IBuildCookRunExtensionFactory::CanToggleBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 222 · prototype

```
bool ProjectLauncher::IBuildCookRunExtensionFactory::CanToggleBuildCookRunExtension(const ILauncherProfileBuildCookRunRef & InBuildCookRun,bool bWantToEnable) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156661"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::FBuildCookRunCommandExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 232 · prototype

```
UE_API ProjectLauncher::FBuildCookRunCommandExtensionInstance::FBuildCookRunCommandExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155590)

<a id="sym-156662"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::~FBuildCookRunCommandExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 233 · prototype

```
UE_API ProjectLauncher::FBuildCookRunCommandExtensionInstance::~FBuildCookRunCommandExtensionInstance()
```

[Разбор связанной реализации](symbols-0156.md#sym-155591)

<a id="sym-156663"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 235 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunCommandExtensionInstance::InternalInitialize()
```

[Разбор связанной реализации](symbols-0156.md#sym-155592)

<a id="sym-156664"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::AsBuildCookRunFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 238 · function

```
UE_API IBuildCookRunExtensionFactory * ProjectLauncher::FBuildCookRunCommandExtensionInstance::AsBuildCookRunFactory()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 238–238

```
238 Возвращает this
```

<a id="sym-156665"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::HasActiveBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 240 · prototype

```
UE_API bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::HasActiveBuildCookRunExtension() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155595)

<a id="sym-156666"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 242 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeBuildCookRunExtensionMenu(FMenuBuilder & InMenuBuilder,const ILauncherProfileBuildCookRunRef & InBuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155598)

<a id="sym-156667"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 244 · prototype

```
UE_API TSharedRef<FBuildCookRunExtension> ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtension(const FBuildCookRunExtension::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155596)

<a id="sym-156668"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 246 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeTree(FLaunchProfileTreeData & ProfileTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155593)

<a id="sym-156669"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 247 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0156.md#sym-155608)

<a id="sym-156670"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CanBeRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 250 · function

```
bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::CanBeRemoved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-156671"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::GetConfigKeyName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 262 · prototype

```
UE_API FString ProjectLauncher::FBuildCookRunCommandExtensionInstance::GetConfigKeyName(const TCHAR * Name,const ILauncherProfileBuildCookRunRef & BuildCookRun) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155594)

Комментарий исходника

```
Get the key name to use for reading & writing a configuration value for the given BuildCookRun, expected to be passed as Name to the GetConfigXXX/SetConfigXXX functions

@param Config where the value is stored
@param Name name of the value
@param BuildCookRun the build cook run command

@returns namespaced version of Name
```

<a id="sym-156672"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::IsBuildCookRunExtensionEnabledByDefault

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 264 · prototype

```
UE_API bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::IsBuildCookRunExtensionEnabledByDefault(const ILauncherProfileBuildCookRunRef & InBuildCookRun) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155603)

<a id="sym-156673"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CanToggleBuildCookRunExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 265 · prototype

```
UE_API bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::CanToggleBuildCookRunExtension(const ILauncherProfileBuildCookRunRef & InBuildCookRun,bool bWantToEnable) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155604)

<a id="sym-156674"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 266 · prototype

```
UE_API bool ProjectLauncher::FBuildCookRunCommandExtensionInstance::CustomizeUATCommandLine(const ILauncherProfileUATCommandRef & InUATCommand,FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155607)

<a id="sym-156675"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 268 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandAdded(const ILauncherProfileUATCommandRef & UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155605)

<a id="sym-156676"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 269 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunCommandExtensionInstance::OnUATCommandRemoved(const ILauncherProfileUATCommandRef & UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155606)

<a id="sym-156677"></a>

## ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtensionInternal

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 270 · prototype

```
UE_API TSharedRef<FBuildCookRunExtension> ProjectLauncher::FBuildCookRunCommandExtensionInstance::CreateBuildCookRunExtensionInternal(const ILauncherProfileBuildCookRunRef & InBuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155597)

<a id="sym-156678"></a>

## ProjectLauncher::FBuildCookRunCommandExtension::IsAlwaysCreated

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunCommandExtension.h, строка 282 · function

```
bool ProjectLauncher::FBuildCookRunCommandExtension::IsAlwaysCreated(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 282–282

```
282 Возвращает true
```

<a id="sym-156679"></a>

## ProjectLauncher::FBuildCookRunLaunchExtensionInstance::FBuildCookRunLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 14 · prototype

```
UE_API ProjectLauncher::FBuildCookRunLaunchExtensionInstance::FBuildCookRunLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155609)

<a id="sym-156680"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 20 · prototype

```
UE_API void ProjectLauncher::FBuildCookRunLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155610)

<a id="sym-156681"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 21 · prototype

```
UE_API FSlateIcon ProjectLauncher::FBuildCookRunLaunchExtension::GetIcon() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155611)

<a id="sym-156682"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 22 · prototype

```
UE_API const TCHAR * ProjectLauncher::FBuildCookRunLaunchExtension::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155613)

<a id="sym-156683"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 23 · prototype

```
UE_API FText ProjectLauncher::FBuildCookRunLaunchExtension::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155614)

<a id="sym-156684"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 25 · prototype

```
UE_API TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ProjectLauncher::FBuildCookRunLaunchExtension::CreateInstanceForProfile(ProjectLauncher::FLaunchExtensionInstance::FArgs & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-156685"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::CanBeCreated

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 26 · prototype

```
UE_API bool ProjectLauncher::FBuildCookRunLaunchExtension::CanBeCreated(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155616)

<a id="sym-156686"></a>

## ProjectLauncher::FBuildCookRunLaunchExtension::CreateUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/BuildCookRunLaunchExtension.h, строка 29 · prototype

```
UE_API ILauncherProfileUATCommandRef ProjectLauncher::FBuildCookRunLaunchExtension::CreateUATCommand(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155612)

<a id="sym-156687"></a>

## ProjectLauncher::FCmdLineParametersExtension::FCmdLineParametersExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 35 · prototype

```
UE_API ProjectLauncher::FCmdLineParametersExtension::FCmdLineParametersExtension(const FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155617)

<a id="sym-156688"></a>

## ProjectLauncher::FCmdLineParametersExtension::~FCmdLineParametersExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 36 · prototype

```
UE_API ProjectLauncher::FCmdLineParametersExtension::~FCmdLineParametersExtension()
```

[Разбор связанной реализации](symbols-0156.md#sym-155618)

<a id="sym-156689"></a>

## ProjectLauncher::FCmdLineParametersExtension::GetExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 41 · function

```
TSharedRef<FLaunchExtension> ProjectLauncher::FCmdLineParametersExtension::GetExtension() const
```

AST · строки 41–41

```
41 Возвращает Extension
```

<a id="sym-156690"></a>

## ProjectLauncher::FCmdLineParametersExtension::GetExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 46 · function

```
TSharedRef<FLaunchExtensionInstance> ProjectLauncher::FCmdLineParametersExtension::GetExtensionInstance() const
```

AST · строки 46–46

```
46 Возвращает ExtensionInstance
```

<a id="sym-156691"></a>

## ProjectLauncher::FCmdLineParametersExtension::CustomizeParametersSubmenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 52 · function

```
void ProjectLauncher::FCmdLineParametersExtension::CustomizeParametersSubmenu(FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-156692"></a>

## ProjectLauncher::FCmdLineParametersExtension::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 57 · function

```
void ProjectLauncher::FCmdLineParametersExtension::OnProjectChanged()
```

Границы Ctags · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-156693"></a>

## ProjectLauncher::FCmdLineParametersExtension::GetProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 62 · function

```
ILauncherProfileRef ProjectLauncher::FCmdLineParametersExtension::GetProfile() const
```

AST · строки 62–62

```
62 Возвращает Profile
```

<a id="sym-156694"></a>

## ProjectLauncher::FCmdLineParametersExtension::GetModel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 67 · function

```
TSharedRef<FModel> ProjectLauncher::FCmdLineParametersExtension::GetModel() const
```

AST · строки 67–67

```
67 Возвращает Model
```

<a id="sym-156695"></a>

## ProjectLauncher::FCmdLineParametersExtension::SetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 72 · prototype

```
UE_API void ProjectLauncher::FCmdLineParametersExtension::SetCommandLine(const FString & InCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155619)

Комментарий исходника

```
Update the command line
```

<a id="sym-156696"></a>

## ProjectLauncher::FCmdLineParametersExtension::GetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 77 · prototype

```
UE_API FString ProjectLauncher::FCmdLineParametersExtension::GetCommandLine() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155620)

Комментарий исходника

```
Get the current command line
```

<a id="sym-156697"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::~ICmdLineParametersExtensionFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 98 · prototype

```
ProjectLauncher::ICmdLineParametersExtensionFactory::~ICmdLineParametersExtensionFactory()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-156698"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::Create

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 103 · prototype

```
UE_API TSharedRef<FCmdLineParametersExtension> ProjectLauncher::ICmdLineParametersExtensionFactory::Create(const FCmdLineParametersExtension::FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155625)

Комментарий исходника

```
Create an instance of a command line extension. A launch extension can override this to customize the command line menu
```

<a id="sym-156699"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineType

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 108 · function

```
FString ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineType() const
```

AST · строки 108–108

```
108 Возвращает CmdLineType::Launch
```

<a id="sym-156700"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineParameterDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 113 · prototype

```
UE_API FText ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineParameterDisplayName(const FString & InParameter) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155626)

Комментарий исходника

```
Returns the user-facing name for the given parameter. It will default to the parameter itself.
```

<a id="sym-156701"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineParameters

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 118 · prototype

```
void ProjectLauncher::ICmdLineParametersExtensionFactory::GetCmdLineParameters(TArray<FString> & OutParameters) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156702"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::GetDefaultCmdLineParameters

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 124 · function

```
void ProjectLauncher::ICmdLineParametersExtensionFactory::GetDefaultCmdLineParameters(TArray<FString> & OutParameters) const
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-156703"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 131 · prototype

```
UE_API void ProjectLauncher::ICmdLineParametersExtensionFactory::MakeCmdLineParametersSubmenu(FMenuBuilder & MenuBuilder,uint64 InstanceID,const FString & TypeName,TSharedRef<FModel> Model,TSharedRef<FLaunchExtensionInstance> Instance,const FLaunchProfileTreeNode::FSetString & SetValue,const FLaunchProfileTreeNode::FGetString & GetValue)
```

[Разбор связанной реализации](symbols-0156.md#sym-155621)

Комментарий исходника

```
Create the command line parameters menu for the given extension
```

<a id="sym-156704"></a>

## ProjectLauncher::ICmdLineParametersExtensionFactory::DestroyCmdLineParametersExtensions

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CmdLineParametersExtension.h, строка 136 · prototype

```
UE_API void ProjectLauncher::ICmdLineParametersExtensionFactory::DestroyCmdLineParametersExtensions(TSharedPtr<FLaunchExtensionInstance> Instance)
```

[Разбор связанной реализации](symbols-0156.md#sym-155627)

Комментарий исходника

```
Remove any command line extensions from the given launch extension
```

<a id="sym-156705"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::FCustomUATCommandLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CustomUATCommandLaunchExtension.h, строка 17 · prototype

```
UE_API ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::FCustomUATCommandLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155629)

<a id="sym-156706"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CustomUATCommandLaunchExtension.h, строка 20 · prototype

```
UE_API void ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnAdded()
```

[Разбор связанной реализации](symbols-0156.md#sym-155630)

<a id="sym-156707"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CustomUATCommandLaunchExtension.h, строка 21 · prototype

```
UE_API void ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnRemoved()
```

[Разбор связанной реализации](symbols-0156.md#sym-155631)

<a id="sym-156708"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CustomUATCommandLaunchExtension.h, строка 26 · prototype

```
void ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnUATCommandAdded(ILauncherProfileUATCommandRef InUATCommand)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156709"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnUATCommandRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CustomUATCommandLaunchExtension.h, строка 31 · function

```
void ProjectLauncher::FCustomUATCommandLaunchExtensionInstance::OnUATCommandRemoved(ILauncherProfileUATCommandRef InUATCommand)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-156710"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CustomUATCommandLaunchExtension.h, строка 39 · prototype

```
UE_API void ProjectLauncher::FCustomUATCommandLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155632)

<a id="sym-156711"></a>

## ProjectLauncher::FCustomUATCommandLaunchExtension::CreateUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/CustomUATCommandLaunchExtension.h, строка 42 · prototype

```
UE_API ILauncherProfileUATCommandRef ProjectLauncher::FCustomUATCommandLaunchExtension::CreateUATCommand(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155633)

<a id="sym-156712"></a>

## ProjectLauncher::FLaunchExtensionInstance::FLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 44 · prototype

```
UE_API ProjectLauncher::FLaunchExtensionInstance::FLaunchExtensionInstance(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155652)

<a id="sym-156713"></a>

## ProjectLauncher::FLaunchExtensionInstance::~FLaunchExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 45 · prototype

```
UE_API ProjectLauncher::FLaunchExtensionInstance::~FLaunchExtensionInstance()
```

[Разбор связанной реализации](symbols-0156.md#sym-155653)

<a id="sym-156714"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameters

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 51 · prototype

```
UE_API bool ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameters(TArray<FString> & OutParameters) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155660)

Комментарий исходника

```
Returns the parameters that this extension provides. They will be added to the submenu.
```

<a id="sym-156715"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameterDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 57 · prototype

```
UE_API FText ProjectLauncher::FLaunchExtensionInstance::GetExtensionParameterDisplayName(const FString & InParameter) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155659)

Комментарий исходника

```
Returns the user-facing name for the given parameter. It will default to the parameter itself.
```

<a id="sym-156716"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariables

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 62 · prototype

```
UE_API bool ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariables(TArray<FString> & OutVariables) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155657)

Комментарий исходника

```
Returns the user facing variables that this extension provides, in "$(name)" format
```

<a id="sym-156717"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariableValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 67 · prototype

```
UE_API bool ProjectLauncher::FLaunchExtensionInstance::GetExtensionVariableValue(const FString & InParameter,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155658)

Комментарий исходника

```
Returns the current value for the given variable
```

<a id="sym-156718"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeParametersSubmenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 73 · function

```
void ProjectLauncher::FLaunchExtensionInstance::CustomizeParametersSubmenu(FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-156719"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 79 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::CustomizeTree(FLaunchProfileTreeData & ProfileTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155656)

Комментарий исходника

```
Hook to allow the extension to add extra fields to the property editing tree, if the tree builder allows it
Property tree items should be hidden until the user has selected something to make it relevent, to avoid cluttering the UI.
```

<a id="sym-156720"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeLaunchCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 84 · function

```
void ProjectLauncher::FLaunchExtensionInstance::CustomizeLaunchCommandLine(FString & InOutCommandLine)
```

Границы Ctags · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-156721"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeTargetLaunchCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 89 · function

```
void ProjectLauncher::FLaunchExtensionInstance::CustomizeTargetLaunchCommandLine(FString & InOutCommandLine,EBuildTargetType InBuildTargetType)
```

Границы Ctags · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-156722"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 94 · prototype

```
UE_API bool ProjectLauncher::FLaunchExtensionInstance::CustomizeUATCommandLine(const ILauncherProfileUATCommandRef & InUATCommand,FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155685)

Комментарий исходника

```
Advanced hook to allow any advanced modification of the command line when a UAT command test is launched
```

<a id="sym-156723"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 99 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0156.md#sym-155686)

Комментарий исходника

```
Notification callback when a property has been changed in our profile
```

<a id="sym-156724"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 104 · function

```
void ProjectLauncher::FLaunchExtensionInstance::OnProjectChanged()
```

Границы Ctags · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-156725"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnValidateProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 109 · function

```
void ProjectLauncher::FLaunchExtensionInstance::OnValidateProfile()
```

Границы Ctags · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-156726"></a>

## ProjectLauncher::FLaunchExtensionInstance::AddDefaultHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 114 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchExtensionInstance::AddDefaultHeading(ProjectLauncher::FLaunchProfileTreeData & ProfileTreeData) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155684)

Комментарий исходника

```
Create the default heading for this extension
```

<a id="sym-156727"></a>

## ProjectLauncher::FLaunchExtensionInstance::MakeCustomExtensionSubmenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 120 · function

```
void ProjectLauncher::FLaunchExtensionInstance::MakeCustomExtensionSubmenu(FMenuBuilder & MenuBuilder)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-156728"></a>

## ProjectLauncher::FLaunchExtensionInstance::CanBeRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 125 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::CanBeRemoved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-156729"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 130 · function

```
TSharedRef<FLaunchExtension> ProjectLauncher::FLaunchExtensionInstance::GetExtension() const
```

AST · строки 130–130

```
130 Возвращает Extension
```

<a id="sym-156730"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 135 · function

```
ILauncherProfileRef ProjectLauncher::FLaunchExtensionInstance::GetProfile() const
```

AST · строки 135–135

```
135 Возвращает Profile
```

<a id="sym-156731"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetDefaultProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 140 · function

```
ILauncherProfileRef ProjectLauncher::FLaunchExtensionInstance::GetDefaultProfile() const
```

AST · строки 140–140

```
140 Возвращает DefaultProfile
```

<a id="sym-156732"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetModel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 145 · function

```
TSharedRef<FModel> ProjectLauncher::FLaunchExtensionInstance::GetModel() const
```

AST · строки 145–145

```
145 Возвращает Model
```

<a id="sym-156733"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetPropertyChangedDelegate

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 150 · function

```
FPropertyChangedDelegate & ProjectLauncher::FLaunchExtensionInstance::GetPropertyChangedDelegate()
```

Границы Ctags · строки 150–150

```
150 Возвращает PropertyChangedDelegate
```

<a id="sym-156734"></a>

## ProjectLauncher::FLaunchExtensionInstance::AsBuildCookRunFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 155 · function

```
class:IBuildCookRunExtensionFactory * ProjectLauncher::FLaunchExtensionInstance::AsBuildCookRunFactory()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 155–155

```
155 Возвращает nullptr
```

<a id="sym-156735"></a>

## ProjectLauncher::FLaunchExtensionInstance::AsCmdLineParametersFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 160 · function

```
class:ICmdLineParametersExtensionFactory * ProjectLauncher::FLaunchExtensionInstance::AsCmdLineParametersFactory()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 160–160

```
160 Возвращает nullptr
```

<a id="sym-156736"></a>

## ProjectLauncher::FLaunchExtensionInstance::ManagesUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 165 · function

```
bool ProjectLauncher::FLaunchExtensionInstance::ManagesUATCommand(const ILauncherProfileUATCommandRef & UATCommand) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–165

```
165 Возвращает false
```

<a id="sym-156737"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 170 · function

```
ILauncherProfileUATCommandPtr ProjectLauncher::FLaunchExtensionInstance::GetUATCommand() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 170–170

```
170 Возвращает nullptr
```

<a id="sym-156738"></a>

## ProjectLauncher::FLaunchExtensionInstance::InternalInitialize

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 175 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::InternalInitialize()
```

[Разбор связанной реализации](symbols-0156.md#sym-155654)

Комментарий исходника

```
Internal intitialization function, called immediately after construction - don't call directly
```

<a id="sym-156739"></a>

## ProjectLauncher::FLaunchExtensionInstance::CustomizeTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 181 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::CustomizeTree()
```

[Разбор связанной реализации](symbols-0156.md#sym-155655)

Комментарий исходника

```
Internal property tree customization function - don't call directly
```

<a id="sym-156740"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 183 · function

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::OnAdded()
```

Границы Ctags · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-156741"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 184 · function

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::OnRemoved()
```

Границы Ctags · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-156742"></a>

## ProjectLauncher::FLaunchExtensionInstance::BroadcastEvent

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 189 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::BroadcastEvent(const FString & EventName,void * EventData=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155689)

Комментарий исходника

```
Broadcast an event to all other extension instances associated to the same profile.
```

<a id="sym-156743"></a>

## ProjectLauncher::FLaunchExtensionInstance::HandleEventCallback

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 194 · function

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::HandleEventCallback(const FString & EventName,void * EventData)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-156744"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetProfileExtensionInstancesByName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 199 · prototype

```
UE_API TArray<TSharedPtr<FLaunchExtensionInstance>> ProjectLauncher::FLaunchExtensionInstance::GetProfileExtensionInstancesByName(const FString & ExtensionName,ILauncherProfileRef InProfile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155690)

Комментарий исходника

```
Search for the extension instances associated with the given profile by name
```

<a id="sym-156745"></a>

## ProjectLauncher::FLaunchExtensionInstance::IsParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 204 · prototype

```
UE_API bool ProjectLauncher::FLaunchExtensionInstance::IsParameterUsed(const FString & InParameter) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155666)

<a id="sym-156746"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetParameterUsed

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 207 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::SetParameterUsed(const FString & InParameter,bool bUsed)
```

[Разбор связанной реализации](symbols-0156.md#sym-155667)

<a id="sym-156747"></a>

## ProjectLauncher::FLaunchExtensionInstance::AddParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 210 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::AddParameter(const FString & InParameter)
```

[Разбор связанной реализации](symbols-0156.md#sym-155664)

<a id="sym-156748"></a>

## ProjectLauncher::FLaunchExtensionInstance::RemoveParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 213 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::RemoveParameter(const FString & InParameter)
```

[Разбор связанной реализации](symbols-0156.md#sym-155665)

<a id="sym-156749"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 216 · prototype

```
UE_API FString ProjectLauncher::FLaunchExtensionInstance::GetParameterValue(const FString & InParameter) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155661)

<a id="sym-156750"></a>

## ProjectLauncher::FLaunchExtensionInstance::UpdateParameterValue

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 219 · prototype

```
UE_API bool ProjectLauncher::FLaunchExtensionInstance::UpdateParameterValue(const FString & InParameter,const FString & InNewValue)
```

[Разбор связанной реализации](symbols-0156.md#sym-155662)

<a id="sym-156751"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetFinalParameter

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 222 · prototype

```
UE_API FString ProjectLauncher::FLaunchExtensionInstance::GetFinalParameter(const FString & InParameter) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155663)

<a id="sym-156752"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 230 · prototype

```
UE_API FString ProjectLauncher::FLaunchExtensionInstance::GetCommandLine() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155668)

Комментарий исходника

```
Get the current command line

@returns the current command line string
```

<a id="sym-156753"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 238 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::SetCommandLine(const FString & CommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155669)

Комментарий исходника

```
Update the current command line

@param CommandLine the new command line
```

<a id="sym-156754"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetOwnerTreeData

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 243 · function

```
FLaunchProfileTreeData & ProjectLauncher::FLaunchExtensionInstance::GetOwnerTreeData() const
```

Границы Ctags · строки 243–243

```
243 Возвращает OwnerTreeData
```

<a id="sym-156755"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetLaunchPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 250 · prototype

```
UE_API FName ProjectLauncher::FLaunchExtensionInstance::GetLaunchPlatformName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155670)

Комментарий исходника

```
Get the name of the platform to launch on. this is the highest priority platform/target in the list of platforms
```

<a id="sym-156756"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 270 · prototype

```
UE_API FString ProjectLauncher::FLaunchExtensionInstance::GetConfigString(EConfig Config,const TCHAR * Name,const TCHAR * DefaultValue=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155672)

Комментарий исходника

```
Read a configuration string value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the string, or DefaultValue if it isn't found
```

<a id="sym-156757"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 280 · prototype

```
UE_API bool ProjectLauncher::FLaunchExtensionInstance::GetConfigBool(EConfig Config,const TCHAR * Name,bool DefaultValue=false) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155673)

Комментарий исходника

```
Read a configuration bool value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the bool, or DefaultValue if it isn't found
```

<a id="sym-156758"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 290 · prototype

```
UE_API int32 ProjectLauncher::FLaunchExtensionInstance::GetConfigInteger(EConfig Config,const TCHAR * Name,int32 DefaultValue=0) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155674)

Комментарий исходника

```
Read a configuration int value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the bool, or DefaultValue if it isn't found
```

<a id="sym-156759"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 300 · prototype

```
UE_API float ProjectLauncher::FLaunchExtensionInstance::GetConfigFloat(EConfig Config,const TCHAR * Name,float DefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155675)

Комментарий исходника

```
Read a configuration float value

@param Config where the value is stored
@param Name name of the value to read
@param DefaultValue value to return if the value isn't found
@returns the value of the bool, or DefaultValue if it isn't found
```

<a id="sym-156760"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 309 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::SetConfigString(EConfig Config,const TCHAR * Name,const FString & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155676)

Комментарий исходника

```
Write a configuration string value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156761"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigBool

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 318 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::SetConfigBool(EConfig Config,const TCHAR * Name,const bool & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155677)

Комментарий исходника

```
Write a configuration bool value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156762"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigInteger

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 327 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::SetConfigInteger(EConfig Config,const TCHAR * Name,const int32 & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155678)

Комментарий исходника

```
Write a configuration int value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156763"></a>

## ProjectLauncher::FLaunchExtensionInstance::SetConfigFloat

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 336 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::SetConfigFloat(EConfig Config,const TCHAR * Name,const float & Value) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155679)

Комментарий исходника

```
Write a configuration float value

@param Config where the value is stored
@param Name name of the value to write
@param Value value to write
```

<a id="sym-156764"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetConfigKeyName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 348 · prototype

```
UE_API FString ProjectLauncher::FLaunchExtensionInstance::GetConfigKeyName(EConfig Config,const TCHAR * Name) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155680)

Комментарий исходника

```
Get the final key name to use for reading & writing a configuration value

@param Config where the value is stored
@param Name name of the value

@returns namespaced version of Name
```

<a id="sym-156765"></a>

## ProjectLauncher::FLaunchExtensionInstance::BroadcastPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 353 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::BroadcastPropertyChanged() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155681)

Комментарий исходника

```
Signal to any listeners that a property in the profile has changed
```

<a id="sym-156766"></a>

## ProjectLauncher::FLaunchExtensionInstance::RequestTreeRefresh

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 359 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0156.md#sym-155682)

Комментарий исходника

```
Request that the property tree should be refreshed - such as when a widget has changed size
```

<a id="sym-156767"></a>

## ProjectLauncher::FLaunchExtensionInstance::RequestFullTreeRebuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 364 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::RequestFullTreeRebuild()
```

[Разбор связанной реализации](symbols-0156.md#sym-155683)

Комментарий исходника

```
Request that the enture property tree is rebuilt - such as when adding or removing top-level sections
```

<a id="sym-156768"></a>

## ProjectLauncher::FLaunchExtensionInstance::OnCustomValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 368 · prototype

```
UE_API void ProjectLauncher::FLaunchExtensionInstance::OnCustomValidation()
```

[Разбор связанной реализации](symbols-0156.md#sym-155687)

<a id="sym-156769"></a>

## ProjectLauncher::FLaunchExtensionInstance::GetInternalName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 370 · prototype

```
UE_API const TCHAR * ProjectLauncher::FLaunchExtensionInstance::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155688)

<a id="sym-156770"></a>

## ProjectLauncher::FLaunchExtension::~FLaunchExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 396 · prototype

```
ProjectLauncher::FLaunchExtension::~FLaunchExtension()
```

Явное объявление · строки 396–396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-156771"></a>

## ProjectLauncher::FLaunchExtension::GetInternalName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 401 · prototype

```
const TCHAR * ProjectLauncher::FLaunchExtension::GetInternalName() const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156772"></a>

## ProjectLauncher::FLaunchExtension::GetDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 406 · prototype

```
FText ProjectLauncher::FLaunchExtension::GetDisplayName() const
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156773"></a>

## ProjectLauncher::FLaunchExtension::GetIcon

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 411 · prototype

```
UE_API FSlateIcon ProjectLauncher::FLaunchExtension::GetIcon() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155651)

Комментарий исходника

```
Returns the icon to use for this extension in menus etc
```

<a id="sym-156774"></a>

## ProjectLauncher::FLaunchExtension::IsAlwaysCreated

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 416 · function

```
bool ProjectLauncher::FLaunchExtension::IsAlwaysCreated(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 416–416

```
416 Возвращает false
```

<a id="sym-156775"></a>

## ProjectLauncher::FLaunchExtension::IsCreatedByDefault

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 421 · function

```
bool ProjectLauncher::FLaunchExtension::IsCreatedByDefault(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 421–421

```
421 Возвращает false
```

<a id="sym-156776"></a>

## ProjectLauncher::FLaunchExtension::IsUATCommandManager

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 426 · function

```
bool ProjectLauncher::FLaunchExtension::IsUATCommandManager() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 426–426

```
426 Возвращает false
```

<a id="sym-156777"></a>

## ProjectLauncher::FLaunchExtension::CanBeCreated

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 431 · function

```
bool ProjectLauncher::FLaunchExtension::CanBeCreated(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 431–431

```
431 Возвращает true
```

<a id="sym-156778"></a>

## ProjectLauncher::FLaunchExtension::AsBuildCookRunLaunchExtension

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 437 · function

```
class:FBuildCookRunLaunchExtension * ProjectLauncher::FLaunchExtension::AsBuildCookRunLaunchExtension()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 437–437

```
437 Возвращает nullptr
```

<a id="sym-156779"></a>

## ProjectLauncher::FLaunchExtension::AsUATCommandFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 442 · function

```
class:IUATCommandExtensionFactory * ProjectLauncher::FLaunchExtension::AsUATCommandFactory()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 442–442

```
442 Возвращает nullptr
```

<a id="sym-156780"></a>

## ProjectLauncher::FLaunchExtension::CreateExtensionInstancesForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 452 · prototype

```
UE_API TArray<TSharedPtr<FLaunchExtensionInstance>> ProjectLauncher::FLaunchExtension::CreateExtensionInstancesForProfile(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel,FLaunchProfileTreeData & InOwnerTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155644)

Комментарий исходника

```
Instantiate all compatible extensions

@param InProfile the current profile 
@param InModel helper class
@param InOwnerTreeData the property tree data associated with the profile
@returns array of all compatible extensions
```

<a id="sym-156781"></a>

## ProjectLauncher::FLaunchExtension::CreateExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 454 · prototype

```
UE_API TSharedPtr<FLaunchExtensionInstance> ProjectLauncher::FLaunchExtension::CreateExtensionInstance(TSharedRef<FLaunchExtension> InExtension,ILauncherProfileRef InProfile,TSharedRef<FModel> InModel,FLaunchProfileTreeData & InOwnerTreeData,ILauncherProfileUATCommandPtr InUATCommand=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155645)

<a id="sym-156782"></a>

## ProjectLauncher::FLaunchExtension::DestroyExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 455 · prototype

```
UE_API void ProjectLauncher::FLaunchExtension::DestroyExtensionInstance(TSharedRef<FLaunchExtensionInstance> InExtensionInstance,ILauncherProfileRef InProfile,TSharedRef<FModel> InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155646)

<a id="sym-156783"></a>

## ProjectLauncher::FLaunchExtension::GetExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 457 · prototype

```
UE_API TSharedPtr<FLaunchExtensionInstance> ProjectLauncher::FLaunchExtension::GetExtensionInstance(TSharedRef<FLaunchExtension> InExtension,ILauncherProfileRef InProfile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155649)

<a id="sym-156784"></a>

## ProjectLauncher::FLaunchExtension::GetExtensionInstances

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 458 · prototype

```
UE_API TArray<TSharedRef<FLaunchExtensionInstance>> ProjectLauncher::FLaunchExtension::GetExtensionInstances(TSharedRef<FLaunchExtension> InExtension,ILauncherProfileRef InProfile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155648)

<a id="sym-156785"></a>

## ProjectLauncher::FLaunchExtension::GetExtensions

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 460 · prototype

```
UE_API TArray<TSharedRef<FLaunchExtension>> ProjectLauncher::FLaunchExtension::GetExtensions()
```

[Разбор связанной реализации](symbols-0156.md#sym-155643)

<a id="sym-156786"></a>

## ProjectLauncher::FLaunchExtension::GetExtensionsMenuEntry

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 495 · prototype

```
UE_API void ProjectLauncher::FLaunchExtension::GetExtensionsMenuEntry(FExtensionsMenuEntry & MenuEntry) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155650)

<a id="sym-156787"></a>

## ProjectLauncher::FLaunchExtension::MakeCustomExtensionSubmenu

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 497 · function

```
void ProjectLauncher::FLaunchExtension::MakeCustomExtensionSubmenu(FMenuBuilder & MenuBuilder,ILauncherProfileRef InProfile,TSharedRef<FModel> InModel)
```

AST · строки 497–497

```
497 Пустое тело функции.
```

<a id="sym-156788"></a>

## ProjectLauncher::FLaunchExtension::DestroyExtensionInstancesForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 504 · prototype

```
UE_API void ProjectLauncher::FLaunchExtension::DestroyExtensionInstancesForProfile(ILauncherProfilePtr InProfile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155647)

Комментарий исходника

```
Destroy all extension instances for the given profile

@param InProfile the profile who's extension instances to return
```

<a id="sym-156789"></a>

## ProjectLauncher::FLaunchExtension::CreateInstanceForProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/LaunchExtension.h, строка 512 · prototype

```
TSharedPtr<FLaunchExtensionInstance> ProjectLauncher::FLaunchExtension::CreateInstanceForProfile(FLaunchExtensionInstance::FArgs & InArgs)
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156790"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::FUATCommandLaunchExtensionInstanceBase

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 17 · prototype

```
UE_API ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::FUATCommandLaunchExtensionInstanceBase(FArgs & InArgs)
```

[Разбор связанной реализации](symbols-0156.md#sym-155691)

<a id="sym-156791"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::ManagesUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 19 · prototype

```
UE_API bool ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::ManagesUATCommand(const ILauncherProfileUATCommandRef & InUATCommand) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155692)

<a id="sym-156792"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 20 · prototype

```
UE_API ILauncherProfileUATCommandPtr ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetUATCommand() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155693)

<a id="sym-156793"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 25 · function

```
void ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::CustomizeUATCommandLine(FString & InOutCommandLine)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-156794"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::CustomizeUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 30 · prototype

```
UE_API bool ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::CustomizeUATCommandLine(const ILauncherProfileUATCommandRef & InUATCommand,FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155695)

<a id="sym-156795"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::OnCustomValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 31 · prototype

```
UE_API void ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::OnCustomValidation()
```

[Разбор связанной реализации](symbols-0156.md#sym-155694)

<a id="sym-156796"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::AddDefaultHeading

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 32 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::AddDefaultHeading(FLaunchProfileTreeData & ProfileTreeData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-156797"></a>

## ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetInternalName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 33 · prototype

```
UE_API const TCHAR * ProjectLauncher::FUATCommandLaunchExtensionInstanceBase::GetInternalName() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155697)

<a id="sym-156798"></a>

## ProjectLauncher::IUATCommandExtensionFactory::CreateUATCommandExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 42 · prototype

```
TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ProjectLauncher::IUATCommandExtensionFactory::CreateUATCommandExtensionInstance(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel,FLaunchProfileTreeData & InOwnerTreeData)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156799"></a>

## ProjectLauncher::IUATCommandExtensionFactory::CreateUATCommand

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 45 · prototype

```
ILauncherProfileUATCommandRef ProjectLauncher::IUATCommandExtensionFactory::CreateUATCommand(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156800"></a>

## ProjectLauncher::FUATCommandLaunchExtensionBase::IsUATCommandManager

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 53 · function

```
bool ProjectLauncher::FUATCommandLaunchExtensionBase::IsUATCommandManager() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-156801"></a>

## ProjectLauncher::FUATCommandLaunchExtensionBase::AsUATCommandFactory

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 55 · function

```
IUATCommandExtensionFactory * ProjectLauncher::FUATCommandLaunchExtensionBase::AsUATCommandFactory()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 55–55

```
55 Возвращает this
```

<a id="sym-156802"></a>

## ProjectLauncher::FUATCommandLaunchExtensionBase::CreateUATCommandExtensionInstance

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Extension/UATCommandLaunchExtension.h, строка 58 · prototype

```
UE_API TSharedPtr<ProjectLauncher::FLaunchExtensionInstance> ProjectLauncher::FUATCommandLaunchExtensionBase::CreateUATCommandExtensionInstance(ILauncherProfileRef InProfile,TSharedRef<FModel> InModel,FLaunchProfileTreeData & InOwnerTreeData)
```

[Разбор связанной реализации](symbols-0156.md#sym-155698)

<a id="sym-156803"></a>

## ProjectLauncher::GetAllContentSchemes

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 48 · prototype

```
TArray<EContentScheme> ProjectLauncher::GetAllContentSchemes()
```

[Разбор связанной реализации](symbols-0156.md#sym-155775)

Комментарий исходника

```
Returns all possible content schemes
```

<a id="sym-156804"></a>

## ProjectLauncher::GetContentSchemeDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 51 · prototype

```
FText ProjectLauncher::GetContentSchemeDisplayName(EContentScheme ContentScheme)
```

[Разбор связанной реализации](symbols-0156.md#sym-155776)

Комментарий исходника

```
Get user-visible display name for a content scheme
```

<a id="sym-156805"></a>

## ProjectLauncher::GetContentSchemeToolTip

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 54 · prototype

```
FText ProjectLauncher::GetContentSchemeToolTip(EContentScheme ContentScheme)
```

[Разбор связанной реализации](symbols-0156.md#sym-155777)

Комментарий исходника

```
Get tooltip text describing a content scheme
```

<a id="sym-156806"></a>

## ProjectLauncher::GetProfileLaunchErrorMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 57 · prototype

```
FText ProjectLauncher::GetProfileLaunchErrorMessage(ILauncherProfilePtr Profile,bool bWithAnnotations=false)
```

[Разбор связанной реализации](symbols-0156.md#sym-155781)

Комментарий исходника

```
Returns a launch error message for a given profile, optionally with annotations
```

<a id="sym-156807"></a>

## ProjectLauncher::LexToString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 60 · prototype

```
const TCHAR * ProjectLauncher::LexToString(const ProjectLauncher::EContentScheme & ContentScheme)
```

[Разбор связанной реализации](symbols-0156.md#sym-155778)

Комментарий исходника

```
Convert a content scheme to string
```

<a id="sym-156808"></a>

## ProjectLauncher::LexTryParseString

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 63 · prototype

```
bool ProjectLauncher::LexTryParseString(ProjectLauncher::EContentScheme & OutContentScheme,const TCHAR * String)
```

[Разбор связанной реализации](symbols-0156.md#sym-155779)

Комментарий исходника

```
Try to parse a string into a content scheme enum value
```

<a id="sym-156809"></a>

## ProjectLauncher::GetUserConfirmation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 66 · prototype

```
UE_API bool ProjectLauncher::GetUserConfirmation(const FText & Message,const FText & Title=ProjectLauncherText,bool bDefaultValue=true)
```

[Разбор связанной реализации](symbols-0156.md#sym-155782)

Комментарий исходника

```
Message box helper
```

<a id="sym-156810"></a>

## ProjectLauncher::FLaunchLogMessage::FLaunchLogMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 83 · function

```
ProjectLauncher::FLaunchLogMessage::FLaunchLogMessage(const FString & InMessage,ELogVerbosity::Type InVerbosity)
```

AST · строки 83–86

```
84 Инициализирует — : Message(MakeShared<FString>(InMessage)) , Verbosity(InVerbosity)
86 Пустое тело функции.
```

<a id="sym-156811"></a>

## ProjectLauncher::FModel::FModel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 153 · prototype

```
UE_API ProjectLauncher::FModel::FModel(const TSharedRef<ITargetDeviceProxyManager> & InDeviceProxyManager,const TSharedRef<ILauncher> & InLauncher,const TSharedRef<ILauncherProfileManager> & InProfileManager)
```

[Разбор связанной реализации](symbols-0156.md#sym-155699)

Комментарий исходника

```
Constructor/destructor/one-time init
```

<a id="sym-156812"></a>

## ProjectLauncher::FModel::~FModel

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 154 · prototype

```
UE_API ProjectLauncher::FModel::~FModel()
```

[Разбор связанной реализации](symbols-0156.md#sym-155702)

<a id="sym-156813"></a>

## ProjectLauncher::FModel::Init

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 155 · prototype

```
UE_API void ProjectLauncher::FModel::Init()
```

[Разбор связанной реализации](symbols-0156.md#sym-155700)

<a id="sym-156814"></a>

## ProjectLauncher::FModel::GetDeviceProxyManager

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 158 · function

```
const TSharedRef<ITargetDeviceProxyManager> & ProjectLauncher::FModel::GetDeviceProxyManager() const
```

Границы Ctags · строки 158–161

```
160 Возвращает DeviceProxyManager
```

<a id="sym-156815"></a>

## ProjectLauncher::FModel::GetLauncher

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 164 · function

```
const TSharedRef<ILauncher> & ProjectLauncher::FModel::GetLauncher() const
```

Границы Ctags · строки 164–167

```
166 Возвращает Launcher
```

<a id="sym-156816"></a>

## ProjectLauncher::FModel::GetProfileManager

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 170 · function

```
const TSharedRef<ILauncherProfileManager> & ProjectLauncher::FModel::GetProfileManager() const
```

Границы Ctags · строки 170–173

```
172 Возвращает ProfileManager
```

<a id="sym-156817"></a>

## ProjectLauncher::FModel::GetAllProfiles

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 176 · function

```
const TArray<ILauncherProfilePtr> & ProjectLauncher::FModel::GetAllProfiles() const
```

Границы Ctags · строки 176–179

```
178 Возвращает AllProfiles
```

<a id="sym-156818"></a>

## ProjectLauncher::FModel::GetBasicLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 182 · function

```
ILauncherProfilePtr ProjectLauncher::FModel::GetBasicLaunchProfile() const
```

AST · строки 182–185

```
184 Возвращает BasicLaunchProfile
```

<a id="sym-156819"></a>

## ProjectLauncher::FModel::GetSelectedProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 188 · function

```
const ILauncherProfilePtr & ProjectLauncher::FModel::GetSelectedProfile() const
```

Границы Ctags · строки 188–191

```
190 Возвращает SelectedProfile
```

<a id="sym-156820"></a>

## ProjectLauncher::FModel::OnProfileSelected

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 194 · function

```
FOnSelectedProfileChanged & ProjectLauncher::FModel::OnProfileSelected()
```

Границы Ctags · строки 194–197

```
196 Возвращает ProfileSelectedDelegate
```

<a id="sym-156821"></a>

## ProjectLauncher::FModel::SelectProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 200 · prototype

```
UE_API void ProjectLauncher::FModel::SelectProfile(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155703)

Комментарий исходника

```
Change the selected profile
```

<a id="sym-156822"></a>

## ProjectLauncher::FModel::SortProfiles

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 203 · prototype

```
UE_API void ProjectLauncher::FModel::SortProfiles()
```

[Разбор связанной реализации](symbols-0156.md#sym-155723)

Комментарий исходника

```
Sort all profiles alphabetically, keeping the basic profile first in the list
```

<a id="sym-156823"></a>

## ProjectLauncher::FModel::GetProfileType

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 206 · prototype

```
UE_API EProfileType ProjectLauncher::FModel::GetProfileType(const ILauncherProfileRef & Profile) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155704)

Комментарий исходника

```
Get the type of a profile (basic, custom, advanced)
```

<a id="sym-156824"></a>

## ProjectLauncher::FModel::IsAdvancedProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 209 · prototype

```
UE_API bool ProjectLauncher::FModel::IsAdvancedProfile(const ILauncherProfileRef & Profile) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155705)

Комментарий исходника

```
Returns true if the given profile is advanced (multiple platforms/cultures, DLC, patches, etc)
```

<a id="sym-156825"></a>

## ProjectLauncher::FModel::IsBasicLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 212 · prototype

```
UE_API bool ProjectLauncher::FModel::IsBasicLaunchProfile(const ILauncherProfilePtr & Profile) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155754)

Комментарий исходника

```
Returns true if the given profile is the basic launch profile
```

<a id="sym-156826"></a>

## ProjectLauncher::FModel::CreateCustomProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 215 · prototype

```
UE_API ILauncherProfileRef ProjectLauncher::FModel::CreateCustomProfile(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0156.md#sym-155734)

Комментарий исходника

```
Create a new custom profile with the given name
```

<a id="sym-156827"></a>

## ProjectLauncher::FModel::CreateBasicLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 218 · prototype

```
UE_API ILauncherProfileRef ProjectLauncher::FModel::CreateBasicLaunchProfile()
```

[Разбор связанной реализации](symbols-0156.md#sym-155736)

Комментарий исходника

```
Create a new basic launch profile
```

<a id="sym-156828"></a>

## ProjectLauncher::FModel::CloneCustomProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 221 · prototype

```
UE_API ILauncherProfilePtr ProjectLauncher::FModel::CloneCustomProfile(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155741)

Комментарий исходника

```
Clone an existing custom profile
```

<a id="sym-156829"></a>

## ProjectLauncher::FModel::GetDefaultBasicLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 224 · prototype

```
UE_API const ILauncherProfileRef ProjectLauncher::FModel::GetDefaultBasicLaunchProfile() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155755)

Комментарий исходника

```
Get the default basic launch profile - used for "reset to default"
```

<a id="sym-156830"></a>

## ProjectLauncher::FModel::GetDefaultCustomLaunchProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 227 · prototype

```
UE_API const ILauncherProfileRef ProjectLauncher::FModel::GetDefaultCustomLaunchProfile() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155756)

Комментарий исходника

```
Get the default custom launch profile - used for "reset to default"
```

<a id="sym-156831"></a>

## ProjectLauncher::FModel::GetBasicDefaultBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 230 · prototype

```
UE_API const ILauncherProfileBuildCookRunRef ProjectLauncher::FModel::GetBasicDefaultBuildCookRun() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155757)

Комментарий исходника

```
Get the default build cook run for the basic profile - used for "reset to default"
```

<a id="sym-156832"></a>

## ProjectLauncher::FModel::GetCustomDefaultBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 233 · prototype

```
UE_API const ILauncherProfileBuildCookRunRef ProjectLauncher::FModel::GetCustomDefaultBuildCookRun() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155758)

Комментарий исходника

```
Get the default build cook run for the custom profile - used for "reset to default"
```

<a id="sym-156833"></a>

## ProjectLauncher::FModel::DetermineProfileContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 237 · prototype

```
UE_API EContentScheme ProjectLauncher::FModel::DetermineProfileContentScheme(const ILauncherProfileBuildCookRunRef & BuildCookRun) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155742)

Комментарий исходника

```
Determine the content scheme for a profile
```

<a id="sym-156834"></a>

## ProjectLauncher::FModel::SetProfileContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 240 · prototype

```
UE_API void ProjectLauncher::FModel::SetProfileContentScheme(EContentScheme ContentScheme,const FProjectSettings & ProjectSettings,const ILauncherProfileBuildCookRunRef & BuildCookRun,bool bWantToCook=true,ELauncherProfileDeploymentModes::Type DefaultDeploymentMode=ELauncherProfileDeploymentModes::CopyToDevice)
```

[Разбор связанной реализации](symbols-0156.md#sym-155743)

Комментарий исходника

```
Apply a content scheme to a profile, setting cook/deploy/packaging options etc
```

<a id="sym-156835"></a>

## ProjectLauncher::FModel::AddLogMessage

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 245 · prototype

```
UE_API TSharedPtr<FLaunchLogMessage> ProjectLauncher::FModel::AddLogMessage(const FString & InMessage,ELogVerbosity::Type InVerbosity=ELogVerbosity::Log)
```

[Разбор связанной реализации](symbols-0156.md#sym-155759)

Комментарий исходника

```
Record a new log message from launching
```

<a id="sym-156836"></a>

## ProjectLauncher::FModel::ClearLogMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 248 · prototype

```
UE_API void ProjectLauncher::FModel::ClearLogMessages()
```

[Разбор связанной реализации](symbols-0156.md#sym-155760)

Комментарий исходника

```
Clear all log messages
```

<a id="sym-156837"></a>

## ProjectLauncher::FModel::GetNumLogMessages

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 251 · function

```
int32 ProjectLauncher::FModel::GetNumLogMessages() const
```

Возвращает результат LaunchLogMessages.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает LaunchLogMessages.Num()
```

<a id="sym-156838"></a>

## ProjectLauncher::FModel::GetPlatformInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 258 · prototype

```
UE_API const PlatformInfo::FTargetPlatformInfo * ProjectLauncher::FModel::GetPlatformInfo(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155710)

Комментарий исходника

```
Get platform info for a profile or platform name
```

<a id="sym-156839"></a>

## ProjectLauncher::FModel::GetPlatformInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 259 · prototype

```
UE_API const PlatformInfo::FTargetPlatformInfo * ProjectLauncher::FModel::GetPlatformInfo(FName PlatformName,const FTargetInfo & BuildTargetInfo)
```

[Разбор связанной реализации](symbols-0156.md#sym-155713)

<a id="sym-156840"></a>

## ProjectLauncher::FModel::GetPlatformInfos

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 260 · prototype

```
UE_API TArray<const PlatformInfo::FTargetPlatformInfo * > ProjectLauncher::FModel::GetPlatformInfos(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155711)

<a id="sym-156841"></a>

## ProjectLauncher::FModel::GetPlatformInfosForAllCommands

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 261 · prototype

```
UE_API TArray<const PlatformInfo::FTargetPlatformInfo * > ProjectLauncher::FModel::GetPlatformInfosForAllCommands(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155712)

<a id="sym-156842"></a>

## ProjectLauncher::FModel::IsHostPlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 265 · prototype

```
UE_API bool ProjectLauncher::FModel::IsHostPlatform(const ILauncherProfilePtr & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155714)

Комментарий исходника

```
Returns true if profile or platform name refers to host platform
```

<a id="sym-156843"></a>

## ProjectLauncher::FModel::IsHostPlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 266 · prototype

```
UE_API bool ProjectLauncher::FModel::IsHostPlatform(FName PlatformName)
```

[Разбор связанной реализации](symbols-0156.md#sym-155715)

<a id="sym-156844"></a>

## ProjectLauncher::FModel::IsUsingRemotePlatform

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 267 · prototype

```
UE_API bool ProjectLauncher::FModel::IsUsingRemotePlatform(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155716)

<a id="sym-156845"></a>

## ProjectLauncher::FModel::GetBuildTargetInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 270 · prototype

```
UE_API FTargetInfo ProjectLauncher::FModel::GetBuildTargetInfo(FString BuildTargetName,const FString & ProjectPath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155717)

Комментарий исходника

```
Get build target info for a project path or profile
```

<a id="sym-156846"></a>

## ProjectLauncher::FModel::GetBuildTargetInfo

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 272 · prototype

```
UE_API FTargetInfo ProjectLauncher::FModel::GetBuildTargetInfo(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155718)

<a id="sym-156847"></a>

## ProjectLauncher::FModel::GetBuildTargetInfos

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 273 · prototype

```
UE_API TArray<FTargetInfo> ProjectLauncher::FModel::GetBuildTargetInfos(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155719)

<a id="sym-156848"></a>

## ProjectLauncher::FModel::GetDeviceProxy

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 276 · prototype

```
UE_API TSharedPtr<ITargetDeviceProxy> ProjectLauncher::FModel::GetDeviceProxy(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155733)

Комментарий исходника

```
Get a device proxy for a profile
```

<a id="sym-156849"></a>

## ProjectLauncher::FModel::UpdateDeployDeviceProxyFromCookedPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 279 · prototype

```
UE_API void ProjectLauncher::FModel::UpdateDeployDeviceProxyFromCookedPlatforms(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155737)

Комментарий исходника

```
Update device proxies based on the current cook platforms
```

<a id="sym-156850"></a>

## ProjectLauncher::FModel::UpdatedCookedPlatformsFromDeployDeviceProxy

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 282 · prototype

```
UE_API void ProjectLauncher::FModel::UpdatedCookedPlatformsFromDeployDeviceProxy(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun,TSharedPtr<ITargetDeviceProxy> DeviceProxy=nullptr)
```

[Разбор связанной реализации](symbols-0156.md#sym-155738)

Комментарий исходника

```
Update cooked platforms based on selected device proxy
```

<a id="sym-156851"></a>

## ProjectLauncher::FModel::UpdateCookedPlatformsFromBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 285 · prototype

```
UE_API void ProjectLauncher::FModel::UpdateCookedPlatformsFromBuildTarget(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155739)

Комментарий исходника

```
Update cooked platforms based on build target
```

<a id="sym-156852"></a>

## ProjectLauncher::FModel::EnsureValidBuildTarget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 288 · prototype

```
UE_API void ProjectLauncher::FModel::EnsureValidBuildTarget(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155740)

Комментарий исходника

```
Attempts to set a valid build target if one has not been specified
```

<a id="sym-156853"></a>

## ProjectLauncher::FModel::GetVanillaPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 291 · prototype

```
UE_API FString ProjectLauncher::FModel::GetVanillaPlatformName(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0156.md#sym-155720)

Комментарий исходника

```
Utility functions for resolving platform names
```

<a id="sym-156854"></a>

## ProjectLauncher::FModel::GetPlatformNameWithFlavor

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 292 · prototype

```
UE_API FString ProjectLauncher::FModel::GetPlatformNameWithFlavor(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0156.md#sym-155721)

<a id="sym-156855"></a>

## ProjectLauncher::FModel::GetBuildTargetPlatformName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 293 · prototype

```
UE_API FString ProjectLauncher::FModel::GetBuildTargetPlatformName(const FString & PlatformName,const FTargetInfo & BuildTargetInfo)
```

[Разбор связанной реализации](symbols-0156.md#sym-155722)

<a id="sym-156856"></a>

## ProjectLauncher::FModel::GetProjectSettings

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 296 · prototype

```
UE_API const FProjectSettings ProjectLauncher::FModel::GetProjectSettings(const FString & ProjectPath,bool bWait=true)
```

[Разбор связанной реализации](symbols-0156.md#sym-155749)

Комментарий исходника

```
Retrieve project settings from a project path or profile
```

<a id="sym-156857"></a>

## ProjectLauncher::FModel::GetProjectSettings

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 297 · prototype

```
UE_API const FProjectSettings ProjectLauncher::FModel::GetProjectSettings(const ILauncherProfileRef & Profile,bool bWait=true)
```

[Разбор связанной реализации](symbols-0156.md#sym-155752)

<a id="sym-156858"></a>

## ProjectLauncher::FModel::AreProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 298 · prototype

```
UE_API bool ProjectLauncher::FModel::AreProjectSettingsReady(const FString & ProjectPath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155747)

<a id="sym-156859"></a>

## ProjectLauncher::FModel::AreProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 299 · prototype

```
UE_API bool ProjectLauncher::FModel::AreProjectSettingsReady(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155748)

<a id="sym-156860"></a>

## ProjectLauncher::FModel::GetProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 300 · prototype

```
UE_API FString ProjectLauncher::FModel::GetProjectPath(const ILauncherProfileRef & Profile) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155753)

<a id="sym-156861"></a>

## ProjectLauncher::FModel::OnProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 303 · function

```
FOnProjectSettingsReady & ProjectLauncher::FModel::OnProjectSettingsReady()
```

Границы Ctags · строки 303–306

```
305 Возвращает ProjectSettingsReady
```

<a id="sym-156862"></a>

## ProjectLauncher::FModel::GetConfigSection

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 310 · prototype

```
UE_API const TCHAR * ProjectLauncher::FModel::GetConfigSection() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155706)

Комментарий исходника

```
Get config section and ini file used for storing project launcher state
```

<a id="sym-156863"></a>

## ProjectLauncher::FModel::GetConfigIni

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 311 · prototype

```
UE_API const FString & ProjectLauncher::FModel::GetConfigIni() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155707)

<a id="sym-156864"></a>

## ProjectLauncher::FModel::AreExtensionsEnabled

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 314 · prototype

```
UE_API bool ProjectLauncher::FModel::AreExtensionsEnabled() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155765)

Комментарий исходника

```
Returns true if extensions are enabled for project launcher
```

<a id="sym-156865"></a>

## ProjectLauncher::FModel::CanUseSimplifiedLayout

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 317 · prototype

```
UE_API bool ProjectLauncher::FModel::CanUseSimplifiedLayout(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155766)

Комментарий исходника

```
Returns true if we can use a simplified layout for this profile
```

<a id="sym-156866"></a>

## ProjectLauncher::FModel::GetAvailableProjectMapNames

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 320 · prototype

```
UE_API TArray<FString> ProjectLauncher::FModel::GetAvailableProjectMapNames(const FString & InProjectPath,bool bIncludeNonContentDirMaps=false)
```

[Разбор связанной реализации](symbols-0156.md#sym-155768)

Комментарий исходника

```
Get available maps for a project, engine, or plugin
```

<a id="sym-156867"></a>

## ProjectLauncher::FModel::GetAvailableProjectMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 321 · prototype

```
UE_API TArray<FString> ProjectLauncher::FModel::GetAvailableProjectMapPaths(const FString & InProjectPath,bool bIncludeNonContentDirMaps=false)
```

[Разбор связанной реализации](symbols-0156.md#sym-155769)

<a id="sym-156868"></a>

## ProjectLauncher::FModel::GetAvailableEngineMapNames

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 322 · prototype

```
UE_API TArray<FString> ProjectLauncher::FModel::GetAvailableEngineMapNames()
```

[Разбор связанной реализации](symbols-0156.md#sym-155770)

<a id="sym-156869"></a>

## ProjectLauncher::FModel::GetAvailableEngineMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 323 · prototype

```
UE_API TArray<FString> ProjectLauncher::FModel::GetAvailableEngineMapPaths()
```

[Разбор связанной реализации](symbols-0156.md#sym-155771)

<a id="sym-156870"></a>

## ProjectLauncher::FModel::GetAvailablePluginMapNames

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 324 · prototype

```
UE_API TArray<FString> ProjectLauncher::FModel::GetAvailablePluginMapNames(const FString & PluginContentDir)
```

[Разбор связанной реализации](symbols-0156.md#sym-155772)

<a id="sym-156871"></a>

## ProjectLauncher::FModel::GetAvailablePluginMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 325 · prototype

```
UE_API TArray<FString> ProjectLauncher::FModel::GetAvailablePluginMapPaths(const FString & PluginContentDir)
```

[Разбор связанной реализации](symbols-0156.md#sym-155773)

<a id="sym-156872"></a>

## ProjectLauncher::FModel::GetUATCommandsDetail

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 334 · prototype

```
UE_API void ProjectLauncher::FModel::GetUATCommandsDetail(const ILauncherProfileRef & Profile,FUATCommandsDetail & OutUATCommandsDetail)
```

[Разбор связанной реализации](symbols-0156.md#sym-155774)

<a id="sym-156873"></a>

## ProjectLauncher::FModel::SetDefaults

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 337 · prototype

```
void ProjectLauncher::FModel::SetDefaults(const ILauncherProfileRef & Profile,const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155735)

Комментарий исходника

```
Set the defaults for this BuildCookRun
```

<a id="sym-156874"></a>

## ProjectLauncher::FModel::LoadConfig

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 341 · prototype

```
UE_API void ProjectLauncher::FModel::LoadConfig()
```

[Разбор связанной реализации](symbols-0156.md#sym-155708)

Комментарий исходника

```
Load and save config state
```

<a id="sym-156875"></a>

## ProjectLauncher::FModel::SaveConfig

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 342 · prototype

```
UE_API void ProjectLauncher::FModel::SaveConfig()
```

[Разбор связанной реализации](symbols-0156.md#sym-155709)

<a id="sym-156876"></a>

## ProjectLauncher::FModel::HandleProfileManagerProfileAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 345 · prototype

```
UE_API void ProjectLauncher::FModel::HandleProfileManagerProfileAdded(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155725)

Комментарий исходника

```
Handlers for profile manager and device proxy events
```

<a id="sym-156877"></a>

## ProjectLauncher::FModel::HandleProfileManagerProfileRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 346 · prototype

```
UE_API void ProjectLauncher::FModel::HandleProfileManagerProfileRemoved(const ILauncherProfileRef & Profile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155727)

<a id="sym-156878"></a>

## ProjectLauncher::FModel::HandleProfileManagerFallbackProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 347 · prototype

```
UE_API void ProjectLauncher::FModel::HandleProfileManagerFallbackProjectChanged()
```

[Разбор связанной реализации](symbols-0156.md#sym-155728)

<a id="sym-156879"></a>

## ProjectLauncher::FModel::HandleDeviceProxyAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 348 · prototype

```
UE_API void ProjectLauncher::FModel::HandleDeviceProxyAdded(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

[Разбор связанной реализации](symbols-0156.md#sym-155730)

<a id="sym-156880"></a>

## ProjectLauncher::FModel::HandleDeviceProxyRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 349 · prototype

```
UE_API void ProjectLauncher::FModel::HandleDeviceProxyRemoved(const TSharedRef<ITargetDeviceProxy> & DeviceProxy)
```

[Разбор связанной реализации](symbols-0156.md#sym-155731)

<a id="sym-156881"></a>

## ProjectLauncher::FModel::HandleProfileProjectChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 352 · prototype

```
UE_API void ProjectLauncher::FModel::HandleProfileProjectChanged(ILauncherProfilePtr InProfile)
```

[Разбор связанной реализации](symbols-0156.md#sym-155732)

Комментарий исходника

```
Handler for profile properties changing
```

<a id="sym-156882"></a>

## ProjectLauncher::FModel::HandleProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 353 · prototype

```
UE_API void ProjectLauncher::FModel::HandleProjectSettingsReady(const FString & ProjectPath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155729)

<a id="sym-156883"></a>

## ProjectLauncher::FModel::ReadProjectSettingsFromConfig

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 356 · prototype

```
UE_API void ProjectLauncher::FModel::ReadProjectSettingsFromConfig(FConfigCacheIni & InConfig,const FString & InProjectPath,FProjectSettings & OutResult)
```

[Разбор связанной реализации](symbols-0156.md#sym-155744)

Комментарий исходника

```
Helper for reading project settings from config
```

<a id="sym-156884"></a>

## ProjectLauncher::FModel::OnModifyLaunchCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 359 · prototype

```
UE_API void ProjectLauncher::FModel::OnModifyLaunchCommandLine(const ILauncherProfileRef & InProfile,EBuildTargetType InBuildTargetType,FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-0156.md#sym-155762)

Комментарий исходника

```
Modify launch command lines to inject extension variables
```

<a id="sym-156885"></a>

## ProjectLauncher::FModel::OnModifyUATCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 360 · prototype

```
UE_API void ProjectLauncher::FModel::OnModifyUATCommandLine(FUATCommandPostProcessParameters & PostProcessParameters)
```

[Разбор связанной реализации](symbols-0156.md#sym-155764)

<a id="sym-156886"></a>

## ProjectLauncher::FModel::GetAndCacheMapPaths

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/Model/ProjectLauncherModel.h, строка 363 · prototype

```
UE_API TArray<FString> ProjectLauncher::FModel::GetAndCacheMapPaths(const FString & InContentDir,bool bIncludeNonContentDirMaps=false)
```

[Разбор связанной реализации](symbols-0156.md#sym-155767)

Комментарий исходника

```
Get map paths under a content directory, caching results
```

<a id="sym-156887"></a>

## ProjectLauncher::FBasicProfileTreeBuilder::FBasicProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/BasicProfileTreeBuilder.h, строка 15 · prototype

```
ProjectLauncher::FBasicProfileTreeBuilder::FBasicProfileTreeBuilder(const ILauncherProfileRef & Profile,const TSharedRef<FModel> & InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155783)

<a id="sym-156888"></a>

## ProjectLauncher::FBasicProfileTreeBuilder::~FBasicProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/BasicProfileTreeBuilder.h, строка 16 · prototype

```
ProjectLauncher::FBasicProfileTreeBuilder::~FBasicProfileTreeBuilder()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-156889"></a>

## ProjectLauncher::FBasicProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/BasicProfileTreeBuilder.h, строка 18 · prototype

```
void ProjectLauncher::FBasicProfileTreeBuilder::Construct()
```

[Разбор связанной реализации](symbols-0156.md#sym-155784)

<a id="sym-156890"></a>

## ProjectLauncher::FBasicProfileTreeBuilder::GetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/BasicProfileTreeBuilder.h, строка 20 · function

```
FString ProjectLauncher::FBasicProfileTreeBuilder::GetName() const
```

Возвращает результат TEXT с аргументами "BasicProfile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("BasicProfile")
```

<a id="sym-156891"></a>

## ProjectLauncher::FBasicProfileTreeBuilderFactory::TryCreateTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/BasicProfileTreeBuilder.h, строка 32 · prototype

```
UE_API TSharedPtr<ILaunchProfileTreeBuilder> ProjectLauncher::FBasicProfileTreeBuilderFactory::TryCreateTreeBuilder(const ILauncherProfileRef & InProfile,const TSharedRef<FModel> & InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155785)

<a id="sym-156892"></a>

## ProjectLauncher::FBasicProfileTreeBuilderFactory::IsProfileTypeSupported

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/BasicProfileTreeBuilder.h, строка 34 · function

```
bool ProjectLauncher::FBasicProfileTreeBuilderFactory::IsProfileTypeSupported(EProfileType ProfileType) const
```

Результат определяет оператор == для левого операнда ProfileType и правого операнда EProfileType::Basic.

AST · строки 34–34

```
34 Возвращает ProfileType == EProfileType::Basic
```

<a id="sym-156893"></a>

## ProjectLauncher::FCustomProfileTreeBuilder::FCustomProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/CustomProfileTreeBuilder.h, строка 14 · prototype

```
UE_API ProjectLauncher::FCustomProfileTreeBuilder::FCustomProfileTreeBuilder(const ILauncherProfileRef & Profile,const TSharedRef<FModel> & InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155786)

<a id="sym-156894"></a>

## ProjectLauncher::FCustomProfileTreeBuilder::~FCustomProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/CustomProfileTreeBuilder.h, строка 15 · prototype

```
ProjectLauncher::FCustomProfileTreeBuilder::~FCustomProfileTreeBuilder()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-156895"></a>

## ProjectLauncher::FCustomProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/CustomProfileTreeBuilder.h, строка 17 · prototype

```
UE_API void ProjectLauncher::FCustomProfileTreeBuilder::Construct()
```

[Разбор связанной реализации](symbols-0156.md#sym-155787)

<a id="sym-156896"></a>

## ProjectLauncher::FCustomProfileTreeBuilder::GetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/CustomProfileTreeBuilder.h, строка 19 · function

```
FString ProjectLauncher::FCustomProfileTreeBuilder::GetName() const
```

Возвращает результат TEXT с аргументами "CustomProfile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("CustomProfile")
```

<a id="sym-156897"></a>

## ProjectLauncher::FCustomProfileTreeBuilderFactory::TryCreateTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/CustomProfileTreeBuilder.h, строка 29 · prototype

```
UE_API TSharedPtr<ILaunchProfileTreeBuilder> ProjectLauncher::FCustomProfileTreeBuilderFactory::TryCreateTreeBuilder(const ILauncherProfileRef & Profile,const TSharedRef<FModel> & InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155789)

<a id="sym-156898"></a>

## ProjectLauncher::FCustomProfileTreeBuilderFactory::IsProfileTypeSupported

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/CustomProfileTreeBuilder.h, строка 31 · function

```
bool ProjectLauncher::FCustomProfileTreeBuilderFactory::IsProfileTypeSupported(EProfileType ProfileType) const
```

Результат определяет оператор == для левого операнда ProfileType и правого операнда EProfileType::Custom.

AST · строки 31–31

```
31 Возвращает ProfileType == EProfileType::Custom
```

<a id="sym-156899"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FGenericProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 34 · prototype

```
UE_API ProjectLauncher::FGenericProfileTreeBuilder::FGenericProfileTreeBuilder(const ILauncherProfileRef & Profile,const ILauncherProfileRef & InDefaultProfile,const TSharedRef<FModel> & InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155790)

<a id="sym-156900"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::~FGenericProfileTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 35 · prototype

```
ProjectLauncher::FGenericProfileTreeBuilder::~FGenericProfileTreeBuilder()
```

[Разбор связанной реализации](symbols-0156.md#sym-155791)

<a id="sym-156901"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 37 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::Construct()
```

[Разбор связанной реализации](symbols-0156.md#sym-155806)

<a id="sym-156902"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::GetProfileTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 39 · function

```
FLaunchProfileTreeDataRef ProjectLauncher::FGenericProfileTreeBuilder::GetProfileTree()
```

AST · строки 39–42

```
41 Возвращает TreeData
```

<a id="sym-156903"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::AllowExtensionsUI

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 44 · function

```
bool ProjectLauncher::FGenericProfileTreeBuilder::AllowExtensionsUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-156904"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::AddProjectProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 51 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::AddProjectProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155808)

Комментарий исходника

```
default property creation functions
```

<a id="sym-156905"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::GetProjectPath

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 53 · prototype

```
UE_API FString ProjectLauncher::FGenericProfileTreeBuilder::GetProjectPath() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155966)

<a id="sym-156906"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::SetProjectName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 54 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::SetProjectName(FString ProjectPath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155967)

<a id="sym-156907"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::HasProject

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 55 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::HasProject() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155968)

<a id="sym-156908"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::ValidateBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 56 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::ValidateBuildTargets(const FString & ProjectPath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155969)

<a id="sym-156909"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 61 · prototype

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::FBuildCookRun(FGenericProfileTreeBuilder & InOwner,ILauncherProfileBuildCookRunRef InBuildCookRun,const TSharedRef<FModel> & InModel)
```

[Разбор связанной реализации](symbols-0156.md#sym-155792)

<a id="sym-156910"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::~FBuildCookRun

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 62 · prototype

```
ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::~FBuildCookRun()
```

[Разбор связанной реализации](symbols-0156.md#sym-155805)

<a id="sym-156911"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 64 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155809)

<a id="sym-156912"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 65 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddPlatformProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155816)

<a id="sym-156913"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddConfigurationProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 66 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddConfigurationProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155819)

<a id="sym-156914"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddContentSchemeProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 67 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddContentSchemeProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155820)

<a id="sym-156915"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 68 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCompressPakFilesProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155822)

<a id="sym-156916"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 69 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddGenerateChunksProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155826)

<a id="sym-156917"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenSnapshotProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 70 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenSnapshotProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155830)

<a id="sym-156918"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 71 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddImportZenSnapshotProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155833)

<a id="sym-156919"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 72 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddZenPakStreamingPathProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155837)

<a id="sym-156920"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 73 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddSubmissionPackageProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155840)

<a id="sym-156921"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 74 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalCookProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155893)

<a id="sym-156922"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 75 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCookProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155897)

<a id="sym-156923"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 76 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddBuildProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155901)

<a id="sym-156924"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 77 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddForceBuildProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155905)

<a id="sym-156925"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 78 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchitectureProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155909)

<a id="sym-156926"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 79 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddStagingDirectoryProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155914)

<a id="sym-156927"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 80 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155917)

<a id="sym-156928"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 81 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddArchiveBuildDirectoryProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155921)

<a id="sym-156929"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 82 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddDeployProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155925)

<a id="sym-156930"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 83 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddIncrementalDeployProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155930)

<a id="sym-156931"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetDeviceProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 84 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddTargetDeviceProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155935)

<a id="sym-156932"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 85 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddRunProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155937)

<a id="sym-156933"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 86 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddInitialMapProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155942)

<a id="sym-156934"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 87 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::AddCommandLineProperty(FLaunchProfileTreeNode & HeadingNode)
```

[Разбор связанной реализации](symbols-0156.md#sym-155947)

<a id="sym-156935"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 96 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::Construct()
```

[Разбор связанной реализации](symbols-0156.md#sym-155807)

<a id="sym-156936"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 99 · prototype

```
UE_API TArray<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildTargets() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155970)

<a id="sym-156937"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 100 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildTargets(TArray<FString> BuildTargets)
```

[Разбор связанной реализации](symbols-0156.md#sym-155971)

<a id="sym-156938"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildConfiguration

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 102 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuildConfiguration(EBuildConfiguration BuildConfiguration)
```

[Разбор связанной реализации](symbols-0156.md#sym-155972)

<a id="sym-156939"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildConfiguration

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 103 · prototype

```
UE_API EBuildConfiguration ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuildConfiguration() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155973)

<a id="sym-156940"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 105 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetContentScheme(EContentScheme ContentScheme)
```

[Разбор связанной реализации](symbols-0156.md#sym-155975)

<a id="sym-156941"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::IsContentSchemeAvailable

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 106 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::IsContentSchemeAvailable(EContentScheme,FText & OutReason) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155976)

<a id="sym-156942"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 108 · prototype

```
UE_API FString ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCommandLine(EBuildTargetType BuildTarget) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155977)

<a id="sym-156943"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCommandLine

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 109 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCommandLine(const FString & NewCommandLine,EBuildTargetType BuildTarget)
```

[Разбор связанной реализации](symbols-0156.md#sym-155978)

<a id="sym-156944"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetSelectedPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 111 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetSelectedPlatforms(TArray<FString> SelectedPlatforms)
```

[Разбор связанной реализации](symbols-0156.md#sym-155964)

<a id="sym-156945"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetSelectedPlatforms

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 112 · prototype

```
UE_API TArray<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetSelectedPlatforms() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155965)

<a id="sym-156946"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCook

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 114 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetCook(bool bCook)
```

[Разбор связанной реализации](symbols-0156.md#sym-155979)

<a id="sym-156947"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCook

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 115 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetCook(ILauncherProfileBuildCookRunPtr InBuildCookRun=nullptr) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155980)

<a id="sym-156948"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceIDs

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 117 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceIDs(TArray<FString> DeployDeviceIDs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1454](symbols-0156.md#sym-155988)

<a id="sym-156949"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceIDs

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 118 · prototype

```
UE_API TArray<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceIDs() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155984)

<a id="sym-156950"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceOption

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 119 · prototype

```
UE_API EDeployDeviceOption ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceOption() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155987)

<a id="sym-156951"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceOption

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 120 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceOption(EDeployDeviceOption DeployDeviceOption)
```

[Разбор связанной реализации](symbols-0156.md#sym-155988)

<a id="sym-156952"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceListHeight

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 121 · prototype

```
UE_API float ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployDeviceListHeight() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155985)

<a id="sym-156953"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceListHeight

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 122 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployDeviceListHeight(float NewHeight)
```

[Разбор связанной реализации](symbols-0156.md#sym-155986)

<a id="sym-156954"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnDeviceRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 123 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnDeviceRemoved(FString DeviceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-156955"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CreateDeployDeviceWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 124 · prototype

```
UE_API TSharedRef<SWidget> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CreateDeployDeviceWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-156956"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 126 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetBuild(bool bBuild)
```

[Разбор связанной реализации](symbols-0156.md#sym-155989)

<a id="sym-156957"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 127 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetBuild(ILauncherProfileBuildCookRunPtr InBuildCookRun=nullptr) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155990)

<a id="sym-156958"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetForceBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 129 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetForceBuild(bool bForceBuild)
```

[Разбор связанной реализации](symbols-0156.md#sym-155991)

<a id="sym-156959"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetForceBuild

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 130 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetForceBuild(ILauncherProfileBuildCookRunPtr InBuildCookRun=nullptr) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155992)

<a id="sym-156960"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetArchitecture

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 132 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetArchitecture(FString Architecture,EBuildTargetType TargetType)
```

[Разбор связанной реализации](symbols-0156.md#sym-155993)

<a id="sym-156961"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitecture

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 133 · prototype

```
UE_API FString ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitecture(EBuildTargetType TargetType) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155994)

<a id="sym-156962"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitectureDisplayName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 134 · prototype

```
UE_API FText ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetArchitectureDisplayName(FString Architecture)
```

[Разбор связанной реализации](symbols-0156.md#sym-155995)

<a id="sym-156963"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployToDevice

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 136 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetDeployToDevice(bool bDeployToDevice)
```

[Разбор связанной реализации](symbols-0156.md#sym-155997)

<a id="sym-156964"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployToDevice

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 137 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetDeployToDevice(ILauncherProfileBuildCookRunPtr InBuildCookRun=nullptr) const
```

[Разбор связанной реализации](symbols-0156.md#sym-155998)

<a id="sym-156965"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetIsRunning

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 139 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetIsRunning(bool bRun)
```

[Разбор связанной реализации](symbols-0156.md#sym-155999)

<a id="sym-156966"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetIsRunning

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 140 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetIsRunning(ILauncherProfileBuildCookRunPtr InBuildCookRun=nullptr) const
```

[Разбор связанной реализации](symbols-0156.md#sym-156000)

<a id="sym-156967"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnInitialMapChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 142 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnInitialMapChanged(TSharedPtr<FString> InitialMap,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0157.md#sym-156001)

<a id="sym-156968"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetInitialMap

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 143 · prototype

```
UE_API TSharedPtr<FString> ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetInitialMap() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156002)

<a id="sym-156969"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetHasAdvancedPlatformTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 146 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::SetHasAdvancedPlatformTargets(bool bEnable)
```

[Разбор связанной реализации](symbols-0157.md#sym-156004)

<a id="sym-156970"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::HasAdvancedPlatformTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 147 · prototype

```
UE_API bool ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::HasAdvancedPlatformTargets() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156005)

<a id="sym-156971"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::RefreshContentScheme

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 149 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::RefreshContentScheme()
```

[Разбор связанной реализации](symbols-0156.md#sym-155974)

<a id="sym-156972"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::ValidateArchitectures

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 150 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::ValidateArchitectures()
```

[Разбор связанной реализации](symbols-0156.md#sym-155996)

<a id="sym-156973"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnValidateProfile

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 151 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnValidateProfile(ILauncherProfileUATCommandRef UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155954)

<a id="sym-156974"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnProjectSettingsReady

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 152 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::OnProjectSettingsReady(const FString & ProjectPath)
```

[Разбор связанной реализации](symbols-0156.md#sym-155955)

<a id="sym-156975"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheArchitectures

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 154 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheArchitectures()
```

[Разбор связанной реализации](symbols-0156.md#sym-155960)

<a id="sym-156976"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheBuildTargets

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 155 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::CacheBuildTargets()
```

[Разбор связанной реализации](symbols-0156.md#sym-155962)

<a id="sym-156977"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetZenSnapshotText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 157 · prototype

```
FText ProjectLauncher::FGenericProfileTreeBuilder::FBuildCookRun::GetZenSnapshotText() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155832)

<a id="sym-156978"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandAdded

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 195 · prototype

```
void ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandAdded(const ILauncherProfileUATCommandRef & UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155956)

<a id="sym-156979"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandRemoved

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 196 · prototype

```
void ProjectLauncher::FGenericProfileTreeBuilder::OnUATCommandRemoved(const ILauncherProfileUATCommandRef & UATCommand)
```

[Разбор связанной реализации](symbols-0156.md#sym-155957)

<a id="sym-156980"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 197 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0156.md#sym-155958)

<a id="sym-156981"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::CacheStartupMapList

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 198 · prototype

```
UE_API void ProjectLauncher::FGenericProfileTreeBuilder::CacheStartupMapList() const
```

[Разбор связанной реализации](symbols-0156.md#sym-155959)

<a id="sym-156982"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::OnGenerateComboWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 199 · prototype

```
UE_API TSharedRef<SWidget> ProjectLauncher::FGenericProfileTreeBuilder::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

[Разбор связанной реализации](symbols-0156.md#sym-155963)

<a id="sym-156983"></a>

## ProjectLauncher::FGenericProfileTreeBuilder::Get

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/GenericProfileTreeBuilder.h, строка 213 · prototype

```
FBuildCookRun & ProjectLauncher::FGenericProfileTreeBuilder::Get(const ILauncherProfileBuildCookRunRef & BuildCookRun)
```

[Разбор связанной реализации](symbols-0157.md#sym-156006)

<a id="sym-156984"></a>

## ProjectLauncher::ILaunchProfileTreeBuilder::Construct

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 28 · prototype

```
void ProjectLauncher::ILaunchProfileTreeBuilder::Construct()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156985"></a>

## ProjectLauncher::ILaunchProfileTreeBuilder::GetProfileTree

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 35 · prototype

```
FLaunchProfileTreeDataRef ProjectLauncher::ILaunchProfileTreeBuilder::GetProfileTree()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156986"></a>

## ProjectLauncher::ILaunchProfileTreeBuilder::GetName

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 42 · prototype

```
FString ProjectLauncher::ILaunchProfileTreeBuilder::GetName() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156987"></a>

## ProjectLauncher::ILaunchProfileTreeBuilder::OnPropertyChanged

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 48 · prototype

```
void ProjectLauncher::ILaunchProfileTreeBuilder::OnPropertyChanged()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156988"></a>

## ProjectLauncher::ILaunchProfileTreeBuilder::AllowExtensionsUI

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 53 · prototype

```
bool ProjectLauncher::ILaunchProfileTreeBuilder::AllowExtensionsUI() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156989"></a>

## ProjectLauncher::ILaunchProfileTreeBuilderFactory::TryCreateTreeBuilder

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 75 · prototype

```
TSharedPtr<ILaunchProfileTreeBuilder> ProjectLauncher::ILaunchProfileTreeBuilderFactory::TryCreateTreeBuilder(const ILauncherProfileRef & Profile,const TSharedRef<ProjectLauncher::FModel> & Model)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156990"></a>

## ProjectLauncher::ILaunchProfileTreeBuilderFactory::GetPriority

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 83 · function

```
int ProjectLauncher::ILaunchProfileTreeBuilderFactory::GetPriority() const
```

AST · строки 83–83

```
83 Возвращает 0
```

<a id="sym-156991"></a>

## ProjectLauncher::ILaunchProfileTreeBuilderFactory::IsProfileTypeSupported

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/ILaunchProfileTreeBuilder.h, строка 91 · prototype

```
bool ProjectLauncher::ILaunchProfileTreeBuilderFactory::IsProfileTypeSupported(ProjectLauncher::EProfileType ProfileType) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-156992"></a>

## ProjectLauncher::FValidation::FValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 47 · function

```
ProjectLauncher::FValidation::FValidation()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-156993"></a>

## ProjectLauncher::FValidation::FValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 48 · prototype

```
UE_API ProjectLauncher::FValidation::FValidation(std::initializer_list<ELauncherProfileValidationErrors::Type> InAssociatedErrors)
```

[Разбор связанной реализации](symbols-0157.md#sym-156018)

<a id="sym-156994"></a>

## ProjectLauncher::FValidation::FValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 49 · prototype

```
UE_API ProjectLauncher::FValidation::FValidation(std::initializer_list<ELauncherProfileValidationErrors::Type> InAssociatedErrors,std::initializer_list<FString> InAssociatedCustomErrors)
```

[Разбор связанной реализации](symbols-0157.md#sym-156019)

<a id="sym-156995"></a>

## ProjectLauncher::FValidation::FValidation

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 50 · prototype

```
UE_API ProjectLauncher::FValidation::FValidation(std::initializer_list<FString> InAssociatedCustomErrors)
```

[Разбор связанной реализации](symbols-0157.md#sym-156020)

<a id="sym-156996"></a>

## ProjectLauncher::FValidation::IsSet

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 53 · prototype

```
bool ProjectLauncher::FValidation::IsSet() const
```

[Разбор связанной реализации](symbols-0157.md#sym-156021)

Комментарий исходника

```
Returns true if any validation rules are set.
```

<a id="sym-156997"></a>

## ProjectLauncher::FValidation::HasError

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 56 · prototype

```
bool ProjectLauncher::FValidation::HasError(ILauncherProfileRef Profile,ILauncherProfileUATCommandPtr UATCommand) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156022)

Комментарий исходника

```
Returns true if the given profile has one of the associated errors.
```

<a id="sym-156998"></a>

## ProjectLauncher::FValidation::GetErrorText

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 59 · prototype

```
void ProjectLauncher::FValidation::GetErrorText(ILauncherProfileRef Profile,ILauncherProfileUATCommandPtr UATCommand,TArray<FString> & ErrorLines) const
```

[Разбор связанной реализации](symbols-0157.md#sym-156023)

Комментарий исходника

```
Collects error text from the profile for display.
```

<a id="sym-156999"></a>

## ProjectLauncher::FLaunchProfileTreeNode::FLaunchProfileTreeNode

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 74 · prototype

```
UE_API ProjectLauncher::FLaunchProfileTreeNode::FLaunchProfileTreeNode(FLaunchProfileTreeData * InTreeData)
```

[Разбор связанной реализации](symbols-0157.md#sym-156037)

Комментарий исходника

```
Construct a node bound to a tree.
```

<a id="sym-157000"></a>

## ProjectLauncher::FLaunchProfileTreeNode::AddWidget

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/Public/ProfileTree/LaunchProfileTreeData.h, строка 97 · prototype

```
UE_API FLaunchProfileTreeNode & ProjectLauncher::FLaunchProfileTreeNode::AddWidget(FText InName,FCallbacks && InWidgetCallbacks,TSharedRef<SWidget> InValueWidget)
```

[Разбор связанной реализации](symbols-0157.md#sym-156044)

Комментарий исходника

```
Add a generic widget with callbacks.
```

