# Записи 1138001–1139000

[По модулям](README.md) · [Предыдущий том](symbols-1138.md) · [Следующий том](symbols-1140.md)

<a id="sym-1138001"></a>

## FEditorBuildUtils::FEditorBuildUtils

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 373 · prototype

```
FEditorBuildUtils::FEditorBuildUtils()
```

Комментарий исходника

```
Intentionally hide constructors, etc. to prevent instantiation
```

<a id="sym-1138002"></a>

## FEditorBuildUtils::~FEditorBuildUtils

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 374 · prototype

```
FEditorBuildUtils::~FEditorBuildUtils()
```

Реализация для этой записи пока не установлена.

<a id="sym-1138003"></a>

## FEditorBuildUtils::FEditorBuildUtils

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 375 · prototype

```
FEditorBuildUtils::FEditorBuildUtils(const FEditorBuildUtils &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1138004"></a>

## FEditorBuildUtils::operator =

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 376 · prototype

```
FEditorBuildUtils FEditorBuildUtils::operator =(const FEditorBuildUtils &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1138005"></a>

## FEditorBuildUtils::FCustomBuildType::FCustomBuildType

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 396 · function

```
FEditorBuildUtils::FCustomBuildType::FCustomBuildType(const FDoEditorBuildDelegate & InDoBuild,const FName InBuildAllExtensionPoint,const FText & InMenuEntryLabel,const FText & InMenuSectionLabel,bool bInExternalProcess)
```

AST · строки 396–407

```
402 Инициализирует — : DoBuild(InDoBuild) , BuildAllExtensionPoint(InBuildAllExtensionPoint) , MenuEntryLabel(InMenuEntryLabel) , MenuSectionLabel(InMenuSectionLabel) , bExternalProcess(bInExternalProcess)
407 Пустое тело функции.
```

<a id="sym-1138006"></a>

## FEditorBuildUtils::FCustomBuildType::FCustomBuildType

Source/Editor/UnrealEd/Public/EditorBuildUtils.h, строка 409 · function

```
FEditorBuildUtils::FCustomBuildType::FCustomBuildType(const FCanDoEditorBuildDelegate & InCanDoBuild,const FDoEditorBuildDelegate & InDoBuild,const FName InBuildAllExtensionPoint,const FText & InMenuEntryLabel,const FText & InMenuSectionLabel,bool bInExternalProcess)
```

AST · строки 409–419

```
416 Инициализирует — : FCustomBuildType(InDoBuild, InBuildAllExtensionPoint, InMenuEntryLabel, InMenuSectionLabel, bInExternalProcess)
418 Записывает в CanDoBuild значение InCanDoBuild
```

<a id="sym-1138007"></a>

## FEditorCategoryUtils::RegisterCategoryKey

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 83 · prototype

```
void FEditorCategoryUtils::RegisterCategoryKey(const FString & Key,const FText & Category,const FText & Tooltip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124314)

Комментарий исходника

```
To facilitate simple category renaming/reordering, we offer a key 
replacement system, where users can specify a key in their category 
metadata that will evaluate to some fully qualified category. Use this
function to register key/category mappings, or to override existing ones
(like those pre-registered for all the "common" categories).

In metadata, keys are denoted by braces, like {Utilities} here: 
UFUNCTION(Category="{Utilities}|MySubCategory")

@param  Key		A string key that people will use in metadata to reflect this category mapping.
@param  Category	The qualified category path that you want the key expanded to.
@param  Tooltip  An optional tooltip text to use for the category.  If not specified an attempt to find it from the NodeCategories UDN file will be made
```

<a id="sym-1138008"></a>

## FEditorCategoryUtils::RegisterCategoryKey

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 91 · prototype

```
void FEditorCategoryUtils::RegisterCategoryKey(const FString & Key,const FText & Category,const FString & DocLink,const FString & DocExcerpt)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124315)

Комментарий исходника

```
@param  Key			A string key that people will use in metadata to reflect this category mapping.
@param  Category		The qualified category path that you want the key expanded to.
@param  DocLink		Path to the document page that contains the excerpt for this category
@param  DocExcerpt	Name of the excerpt within the document page for this category
```

<a id="sym-1138009"></a>

## FEditorCategoryUtils::GetCommonCategory

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 99 · prototype

```
const FText & FEditorCategoryUtils::GetCommonCategory(const FCommonEditorCategory::EValue CategoryId)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124316)

Комментарий исходника

```
Retrieves a qualified category path for the desired common category.

@param  CategoryId	The common category you want a path for.
@return A text string, (empty if the common category was not registered)
```

<a id="sym-1138010"></a>

## FEditorCategoryUtils::BuildCategoryString

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 109 · prototype

```
FText FEditorCategoryUtils::BuildCategoryString(const FCommonEditorCategory::EValue RootCategory,const FText & SubCategory)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124317)

Комментарий исходника

```
Utility function that concatenates the supplied sub-category with one 
that matches the root category id.

@param  RootCategory	An id denoting the root category that you want prefixed onto the sub-category.
@param  SubCategory	A sub-category that you want postfixed to the root category.
@return A concatenated text string, with the two categories separated by a pipe, '|', character.
```

<a id="sym-1138011"></a>

## FEditorCategoryUtils::GetCategoryDisplayString

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 119 · prototype

```
FText FEditorCategoryUtils::GetCategoryDisplayString(const FText & UnsanitizedCategory)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124318)

Комментарий исходника

```
Expands any keys found in the category string (any terms found in square 
brackets), and sanitizes the name (spacing individual words, etc.).

@param  RootCategory	An id denoting the root category that you want prefixing the result.
@param  SubCategory	A sub-category that you want postfixing the result.
@return A concatenated text string, with the two categories separated by a pipe, '|', character.
```

<a id="sym-1138012"></a>

## FEditorCategoryUtils::GetCategoryDisplayString

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 129 · prototype

```
FString FEditorCategoryUtils::GetCategoryDisplayString(const FString & UnsanitizedCategory)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124319)

Комментарий исходника

```
Expands any keys found in the category string (any terms found in square 
brackets), and sanitizes the name (spacing individual words, etc.).

@param  RootCategory	An id denoting the root category that you want prefixing the result.
@param  SubCategory	A sub-category that you want postfixing the result.
@return A concatenated string, with the two categories separated by a pipe, '|', character.
```

<a id="sym-1138013"></a>

## FEditorCategoryUtils::GetClassHideCategories

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 139 · prototype

```
void FEditorCategoryUtils::GetClassHideCategories(const UStruct * Class,TArray<FString> & CategoriesOut,bool bHomogenize=true)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124320)

Комментарий исходника

```
Parses out the class's "HideCategories" metadata, and returns it 
segmented and sanitized.

@param  Class			The class you want to pull data from.
@param  CategoriesOut	An array that will be filled with a list of hidden categories.
@param  bHomogenize		Determines if the categories should be ran through expansion and display sanitation (useful even when not being displayed, for comparisons)
```

<a id="sym-1138014"></a>

## FEditorCategoryUtils::GetClassShowCategories

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 148 · prototype

```
void FEditorCategoryUtils::GetClassShowCategories(const UStruct * Class,TArray<FString> & CategoriesOut)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124321)

Комментарий исходника

```
Parses out the class's "ShowCategories" metadata, and returns it 
segmented and sanitized.

@param  Class			The class you want to pull data from.
@param  CategoriesOut	An array that will be filled with a list of shown categories.
```

<a id="sym-1138015"></a>

## FEditorCategoryUtils::IsCategoryHiddenFromClass

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 158 · prototype

```
bool FEditorCategoryUtils::IsCategoryHiddenFromClass(const UStruct * Class,const FCommonEditorCategory::EValue CategoryId)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124322)

Комментарий исходника

```
Checks to see if the category associated with the supplied common 
category id is hidden from the specified class.

@param  Class		The class you want to query.
@param  CategoryId	An id associated with a category that you want to check.
@return True if the common category is hidden, false if not.
```

<a id="sym-1138016"></a>

## FEditorCategoryUtils::IsCategoryHiddenFromClass

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 167 · prototype

```
bool FEditorCategoryUtils::IsCategoryHiddenFromClass(const UStruct * Class,const FText & Category)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124323)

Комментарий исходника

```
Checks to see if the specified category is hidden from the supplied class.

@param  Class	The class you want to query.
@param  Category A category path that you want to check.
@return True if the category is hidden, false if not.
```

<a id="sym-1138017"></a>

## FEditorCategoryUtils::IsCategoryHiddenFromClass

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 176 · prototype

```
bool FEditorCategoryUtils::IsCategoryHiddenFromClass(const UStruct * Class,const FString & Category)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124324)

Комментарий исходника

```
Checks to see if the specified category is hidden from the supplied class.

@param  Class	The class you want to query.
@param  Category A category path that you want to check.
@return True if the category is hidden, false if not.
```

<a id="sym-1138018"></a>

## FEditorCategoryUtils::IsCategoryHiddenFromClass

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 187 · prototype

```
bool FEditorCategoryUtils::IsCategoryHiddenFromClass(const TArray<FString> & ClassHideCategories,const UStruct * Class,const FString & Category)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124325)

Комментарий исходника

```
Checks to see if the specified category is hidden from the supplied Class, avoids recalculation of ClassHideCategories.
Useful when checking the same class over and over again with different categories.

@param ClassHideCategories	The categories tht have been hidden for the class
@param  Class	The class you want to query.
@param  Category A category path that you want to check.
@return True if the category is hidden, false if not.
```

<a id="sym-1138019"></a>

## FEditorCategoryUtils::GetCategoryTooltipInfo

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 196 · prototype

```
void FEditorCategoryUtils::GetCategoryTooltipInfo(const FString & Category,FText & Tooltip,FString & DocLink,FString & DocExcerpt)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124326)

Комментарий исходника

```
Returns tooltip information for the specified category

@param  Category		The category that you want to tooltip details for.
@param  Tooltip		[OUT] The tooltip to display for this category.
@param  DocLink		[OUT] The link to the documentation page for this category.
@param  DocExcerpt	[OUT] A category path that you want to check.
```

<a id="sym-1138020"></a>

## FEditorCategoryUtils::GetHiddenCategories

Source/Editor/UnrealEd/Public/EditorCategoryUtils.h, строка 207 · prototype

```
TSet<FString> FEditorCategoryUtils::GetHiddenCategories(const UStruct * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124327)

Комментарий исходника

```
Returns the set of categories that should be hidden, categories that are both
explicitly hidden and explicitly shown will not be included in this list (current
behavior is that such categories should be shown). This occurs when you show
a class that your parent has hidden.

@param  Class		The class you want to query.
@return  The set of categories that should be hidden.
```

<a id="sym-1138021"></a>

## FEditorClassUtils::GetDocumentationPage

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 21 · prototype

```
FString FEditorClassUtils::GetDocumentationPage(const UClass * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124328)

Комментарий исходника

```
Gets the page that documentation for this class is contained on

@param	InClass		Class we want to find the documentation page of
@return				Path to the documentation page
```

<a id="sym-1138022"></a>

## FEditorClassUtils::GetDocumentationExcerpt

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 30 · prototype

```
FString FEditorClassUtils::GetDocumentationExcerpt(const UClass * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124329)

Комментарий исходника

```
Gets the excerpt to use for this class
Excerpt will be contained on the page returned by GetDocumentationPage

@param	InClass		Class we want to find the documentation excerpt of
@return				Name of the to the documentation excerpt
```

<a id="sym-1138023"></a>

## FEditorClassUtils::GetTooltip

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 38 · prototype

```
TSharedRef<SToolTip> FEditorClassUtils::GetTooltip(const UClass * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124330)

Комментарий исходника

```
Gets the tooltip to display for a given class

@param	InClass		Class we want to build a tooltip for
@return				Shared reference to the constructed tooltip
```

<a id="sym-1138024"></a>

## FEditorClassUtils::GetTooltip

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 47 · prototype

```
TSharedRef<SToolTip> FEditorClassUtils::GetTooltip(const UClass * Class,const TAttribute<FText> & OverrideText)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124331)

Комментарий исходника

```
Gets the tooltip to display for a given class with specified text for the tooltip

@param	InClass			Class we want to build a tooltip for
@param	OverrideText	The text to display on the standard tooltip
@return					Shared reference to the constructed tooltip
```

<a id="sym-1138025"></a>

## FEditorClassUtils::GetDocumentationLink

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 55 · prototype

```
FString FEditorClassUtils::GetDocumentationLink(const UClass * Class,const FString & OverrideExcerpt=FString ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124334)

Комментарий исходника

```
Returns the link path to the documentation for a given class

@param	Class		Class we want to build a link for
@return				The path to the documentation for the class
```

<a id="sym-1138026"></a>

## FEditorClassUtils::GetDocumentationLinkFromExcerpt

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 60 · prototype

```
FString FEditorClassUtils::GetDocumentationLinkFromExcerpt(const FString & DocLink,const FString DocExcerpt)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124332)

Комментарий исходника

```
Return link path from a specified excerpt
```

<a id="sym-1138027"></a>

## FEditorClassUtils::GetDocumentationLinkBaseUrl

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 68 · prototype

```
FString FEditorClassUtils::GetDocumentationLinkBaseUrl(const UClass * Class,const FString & OverrideExcerpt=FString ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124335)

Комментарий исходника

```
Returns the ID of the base documentation URL set for this class in its documentation excerpt.

@param	Class		Class we want to build a link for
@return				The ID of the base URL
```

<a id="sym-1138028"></a>

## FEditorClassUtils::GetDocumentationLinkBaseUrlFromExcerpt

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 73 · prototype

```
FString FEditorClassUtils::GetDocumentationLinkBaseUrlFromExcerpt(const FString & DocLink,const FString DocExcerpt)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124333)

Комментарий исходника

```
Returns the ID of the base documentation URL set in the specified excerpt.
```

<a id="sym-1138029"></a>

## FEditorClassUtils::GetDocumentationLinkWidget

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 81 · prototype

```
TSharedRef<SWidget> FEditorClassUtils::GetDocumentationLinkWidget(const UClass * Class)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124336)

Комментарий исходника

```
Creates a link widget to the documentation for a given class

@param	Class		Class we want to build a link for
@return				Shared pointer to the constructed tooltip
```

<a id="sym-1138030"></a>

## FEditorClassUtils::GetDynamicDocumentationLinkWidget

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 87 · prototype

```
TSharedRef<SWidget> FEditorClassUtils::GetDynamicDocumentationLinkWidget(const TAttribute<const UClass * > & ClassAttribute)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124337)

Комментарий исходника

```
Create a link widget to the documentation for a potentially dynamic link widget.
@param	Class		The attribute of the class to show documentation for.
```

<a id="sym-1138031"></a>

## FEditorClassUtils::GetSourceLink

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 122 · prototype

```
TSharedRef<SWidget> FEditorClassUtils::GetSourceLink(const UClass * Class,const FSourceLinkParams & Params=FSourceLinkParams ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124340)

Комментарий исходника

```
Creates an hyperlink to the source code or blueprint for a given class
(or a text block/spacer if the link is unavailable for some reason)

@param	Class	Class we want to build a link for
@param	Params	See FSourceLinkOptionalParams
@return			Shared pointer to the constructed widget
```

<a id="sym-1138032"></a>

## FEditorClassUtils::GetSourceLink

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 132 · prototype

```
TSharedRef<SWidget> FEditorClassUtils::GetSourceLink(const UClass * Class,const TWeakObjectPtr<UObject> ObjectWeakPtr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124351)

Комментарий исходника

```
Creates an hyperlink to the source code or blueprint for a given class
(or a spacer if the link is unavailable for some reason)

@param	Class			Class we want to build a link for
@param	ObjectWeakPtr	Optional object to set blueprint debugging to in the case we are choosing a blueprint
@return					Shared pointer to the constructed widget
```

<a id="sym-1138033"></a>

## FEditorClassUtils::GetSourceLinkFormatted

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 144 · prototype

```
TSharedRef<SWidget> FEditorClassUtils::GetSourceLinkFormatted(const UClass * Class,const TWeakObjectPtr<UObject> ObjectWeakPtr,const FText & BlueprintFormat,const FText & CodeFormat)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124352)

Комментарий исходника

```
Creates an hyperlink to the source code or blueprint for a given class formatted however you need. Example "Edit {0}"
(or a spacer if the link is unavailable for some reason)

@param	Class			Class we want to build a link for
@param	ObjectWeakPtr	Optional object to set blueprint debugging to in the case we are choosing a blueprint
@param	BlueprintFormat	The text format for blueprint links
@param	CodeFormat		The text format for C++ code file links
@return					Shared pointer to the constructed widget
```

<a id="sym-1138034"></a>

## FEditorClassUtils::GetClassFromString

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 152 · prototype

```
UClass * FEditorClassUtils::GetClassFromString(const FString & ClassName)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124353)

Комментарий исходника

```
Fetches a UClass from the string name of the class

@param	ClassName		Name of the class we want the UClass for
@return					UClass pointer if it exists
```

<a id="sym-1138035"></a>

## FEditorClassUtils::IsBlueprintAsset

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 161 · prototype

```
bool FEditorClassUtils::IsBlueprintAsset(const FAssetData & InAssetData,bool * bOutIsBPGC=nullptr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124354)

Комментарий исходника

```
Returns whether the specified asset is a UBlueprint or UBlueprintGeneratedClass (or any of their derived classes)

@param	InAssetData		Reference to an asset data entry
@param	bOutIsBPGC		Outputs whether the asset is a BlueprintGeneratedClass (or any of its derived classes)
@return					Whether the specified asset is a UBlueprint or UBlueprintGeneratedClass (or any of their derived classes)
```

<a id="sym-1138036"></a>

## FEditorClassUtils::GetClassPathNameFromAssetTag

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 169 · prototype

```
FTopLevelAssetPath FEditorClassUtils::GetClassPathNameFromAssetTag(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124355)

Комментарий исходника

```
Gets the class path from the asset tag (i.e. GeneratedClassPath tag on blueprints)

@param	InAssetData		Reference to an asset data entry.
@return					Class path or None if the asset cannot or doesn't have a class associated with it
```

<a id="sym-1138037"></a>

## FEditorClassUtils::GetClassPathNameFromAsset

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 179 · prototype

```
FTopLevelAssetPath FEditorClassUtils::GetClassPathNameFromAsset(const FAssetData & InAssetData,bool bGenerateClassPathIfMissing=false)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124356)

Комментарий исходника

```
Gets the object path of the class associated with the specified asset 
(i.e. the BlueprintGeneratedClass of a Blueprint asset or the BlueprintGeneratedClass asset itself)

@param	InAssetData					Reference to an asset data entry
@param	bGenerateClassPathIfMissing	Whether to generate a class path if the class is missing (and the asset can have a class associated with it)
@return								Class path or None if the asset cannot or doesn't have a class associated with it
```

<a id="sym-1138038"></a>

## FEditorClassUtils::GetImplementedInterfaceClassPathsFromAsset

Source/Editor/UnrealEd/Public/EditorClassUtils.h, строка 187 · prototype

```
void FEditorClassUtils::GetImplementedInterfaceClassPathsFromAsset(const FAssetData & InAssetData,TArray<FString> & OutClassPaths)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124357)

Комментарий исходника

```
Fetches the set of interface class object paths from an asset data entry containing the appropriate asset tag(s).

@param	InAssetData		Reference to an asset data entry.
@param	OutClassPaths	One or more interface class object paths, or empty if the corresponding asset tag(s) were not found.
```

<a id="sym-1138039"></a>

## FEditorCommandLineUtils::ProcessEditorCommands

Source/Editor/UnrealEd/Public/EditorCommandLineUtils.h, строка 19 · prototype

```
void FEditorCommandLineUtils::ProcessEditorCommands(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124411)

Комментарий исходника

```
Parses commands from the supplied command-line and invokes any tools/
settings that we're specified.

@param  CommandLine	The string to parse for command-line switches/params
```

<a id="sym-1138040"></a>

## FEditorCommandLineUtils::ParseGameProjectPath

Source/Editor/UnrealEd/Public/EditorCommandLineUtils.h, строка 34 · prototype

```
bool FEditorCommandLineUtils::ParseGameProjectPath(const TCHAR * EditorCmdLine,FString & ProjPathOut,FString & GameNameOut)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124410)

Комментарий исходника

```
Generally, users supply the project path/name as the second argument of 
the editor command-line, but in some cases (like for the -diff command), 
we can infer the project from elements elsewhere in the command-line...
This function serves as a fallback for determining the launching project
path, and does special processing based off of commands that are found in
the command-line.

@param  EditorCmdLine	The string to parse a project path from.
@param  ProjPathOut		[out] Will be filled out with a full .uproject file path (if one was successfully parsed out) from the command-line.
@param  GameNameOut		[out] Will be filled out with a game name (if a project path was successfully parsed out) from the command-line.
@return True if the command-line contained enough info to pull a .uproject file from.
```

<a id="sym-1138041"></a>

## FGridWidget::FGridWidget

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 21 · prototype

```
FGridWidget::FGridWidget()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124413)

<a id="sym-1138042"></a>

## FGridWidget::DrawNewGrid

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 23 · prototype

```
void FGridWidget::DrawNewGrid(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124419)

<a id="sym-1138043"></a>

## FGridWidget::AddReferencedObjects

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 30 · prototype

```
void FGridWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124414)

Комментарий исходника

```
FGCObject interface: Serializes the widget reference so they dont get garbage collected.

@param Ar	FArchive to serialize with
```

<a id="sym-1138044"></a>

## FGridWidget::GetReferencerName

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 31 · function

```
FString FGridWidget::GetReferencerName() const
```

AST · строки 31–34

```
33 Возвращает "FGridWidget"
```

<a id="sym-1138045"></a>

## FGridWidget::GetActiveLevelGridMaterial

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 37 · prototype

```
UMaterial * FGridWidget::GetActiveLevelGridMaterial()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124415)

<a id="sym-1138046"></a>

## FGridWidget::GetActiveLevelGridMID

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 38 · prototype

```
UMaterialInstanceDynamic * FGridWidget::GetActiveLevelGridMID()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124416)

<a id="sym-1138047"></a>

## FEditorCommonDrawHelper::FEditorCommonDrawHelper

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 55 · prototype

```
FEditorCommonDrawHelper::FEditorCommonDrawHelper()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124420)

<a id="sym-1138048"></a>

## FEditorCommonDrawHelper::~FEditorCommonDrawHelper

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 56 · prototype

```
FEditorCommonDrawHelper::~FEditorCommonDrawHelper()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124421)

<a id="sym-1138049"></a>

## FEditorCommonDrawHelper::Draw

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 59 · prototype

```
void FEditorCommonDrawHelper::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124422)

Комментарий исходника

```
Renders the grid, pivot, and base info.
```

<a id="sym-1138050"></a>

## FEditorCommonDrawHelper::DrawPivot

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 64 · prototype

```
void FEditorCommonDrawHelper::DrawPivot(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124427)

Комментарий исходника

```
Renders the editor's pivot.
```

<a id="sym-1138051"></a>

## FEditorCommonDrawHelper::DrawBaseInfo

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 67 · prototype

```
void FEditorCommonDrawHelper::DrawBaseInfo(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124423)

Комментарий исходника

```
Draw green lines to indicate what the selected actor(s) are based on.
```

<a id="sym-1138052"></a>

## FEditorCommonDrawHelper::DrawGridSection

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 88 · prototype

```
void FEditorCommonDrawHelper::DrawGridSection(double ViewportGridY,double MaxSize,FVector * A,FVector * B,FVector::FReal * AX,FVector::FReal * BX,int32 Axis,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124425)

Комментарий исходника

```
Draws a section(vertical lines or horizontal lines) of a viewport's grid.
```

<a id="sym-1138053"></a>

## FEditorCommonDrawHelper::DrawOriginAxisLine

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 93 · prototype

```
void FEditorCommonDrawHelper::DrawOriginAxisLine(FVector * A,FVector * B,FVector::FReal * AX,FVector::FReal * BX,const FSceneView * View,FPrimitiveDrawInterface * PDI,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124426)

Комментарий исходника

```
Draws an origin axis line for the orthographic grid
```

<a id="sym-1138054"></a>

## FEditorCommonDrawHelper::DrawOldGrid

Source/Editor/UnrealEd/Public/EditorComponents.h, строка 97 · prototype

```
void FEditorCommonDrawHelper::DrawOldGrid(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124424)

Комментарий исходника

```
Draws the viewport grid.
```

<a id="sym-1138055"></a>

## FEditorDirectories::FEditorDirectories

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 33 · prototype

```
FEditorDirectories::FEditorDirectories()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124498)

<a id="sym-1138056"></a>

## FEditorDirectories::Get

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 35 · prototype

```
FEditorDirectories & FEditorDirectories::Get()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124497)

<a id="sym-1138057"></a>

## FEditorDirectories::LoadLastDirectories

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 38 · prototype

```
void FEditorDirectories::LoadLastDirectories()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124499)

Комментарий исходника

```
Initializes the "LastDir" array with default directories for loading/saving files
```

<a id="sym-1138058"></a>

## FEditorDirectories::SaveLastDirectories

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 41 · prototype

```
void FEditorDirectories::SaveLastDirectories()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124500)

Комментарий исходника

```
Writes the current "LastDir" array back out to the config files
```

<a id="sym-1138059"></a>

## FEditorDirectories::GetLastDirectory

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 49 · prototype

```
FString FEditorDirectories::GetLastDirectory(ELastDirectory::Type InLastDir) const
```

[Разбор связанной реализации](symbols-1125.md#sym-1124501)

Комментарий исходника

```
Fetches the last directory used for the specified type

@param	InLastDir	the identifier for the directory type
@return	FString		the string that was last set
```

<a id="sym-1138060"></a>

## FEditorDirectories::SetLastDirectory

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 58 · prototype

```
void FEditorDirectories::SetLastDirectory(ELastDirectory::Type InLastDir,const FString & InLastStr)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124502)

Комментарий исходника

```
Sets the last directory used for the specified type

@param	InLastDir	the identifier for the directory type
@param	InLastStr	the string to set it as
```

<a id="sym-1138061"></a>

## FEditorDirectories::SetOverride

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 67 · prototype

```
void FEditorDirectories::SetOverride(const FString & InConfigFile,const FString & InConfigSectionName,const FString & InDefaultDir)
```

[Разбор связанной реализации](symbols-1125.md#sym-1124503)

Комментарий исходника

```
Overrides how configuration is saved and the default directory

@param	InConfigFile	config file to save and load with
@param	InConfigSectionName	section name to use inside config file
@param	InDefaultDir	default directory to use if config file did not have saved directory
```

<a id="sym-1138062"></a>

## FEditorDirectories::ResetOverride

Source/Editor/UnrealEd/Public/EditorDirectories.h, строка 70 · prototype

```
void FEditorDirectories::ResetOverride()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124504)

Комментарий исходника

```
Removes override of config file, config section and default directory
```

<a id="sym-1138063"></a>

## FDragTool::FDragTool

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 21 · prototype

```
FDragTool::FDragTool(FEditorModeTools * InModeTools)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125092)

<a id="sym-1138064"></a>

## FDragTool::~FDragTool

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 22 · prototype

```
FDragTool::~FDragTool()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1138065"></a>

## FDragTool::AddDelta

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 30 · prototype

```
void FDragTool::AddDelta(const FVector & InDelta)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125093)

Комментарий исходника

```
Updates the drag tool's end location with the specified delta.  The end location is
snapped to the editor constraints if bUseSnapping is true.

@param	InDelta		A delta of mouse movement.
```

<a id="sym-1138066"></a>

## FDragTool::StartDrag

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 38 · prototype

```
void FDragTool::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStartWorld,const FVector2D & InStartScreen)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125094)

Комментарий исходника

```
Starts a mouse drag behavior.  The start location is snapped to the editor constraints if bUseSnapping is true.

@param	InViewportClient	The viewport client in which the drag event occurred.
@param	InStart				Where the mouse was when the drag started.
```

<a id="sym-1138067"></a>

## FDragTool::EndDrag

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 43 · prototype

```
void FDragTool::EndDrag()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125095)

Комментарий исходника

```
Ends a mouse drag behavior (the user has let go of the mouse button).
```

<a id="sym-1138068"></a>

## FDragTool::Render3D

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 44 · function

```
void FDragTool::Render3D(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1138069"></a>

## FDragTool::Render

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 45 · function

```
void FDragTool::Render(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1138070"></a>

## FDragTool::Render

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 50 · function

```
void FDragTool::Render(FCanvas * Canvas)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1138071"></a>

## FDragTool::IsDragging

Source/Editor/UnrealEd/Public/EditorDragTools.h, строка 53 · function

```
bool FDragTool::IsDragging() const
```

AST · строки 53–53

```
53 Возвращает bIsDragging
```

<a id="sym-1138072"></a>

## FEditorFolderUtils::GetLeafName

Source/Editor/UnrealEd/Public/EditorFolderUtils.h, строка 16 · prototype

```
FName FEditorFolderUtils::GetLeafName(const FName & InPath)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125421)

Комментарий исходника

```
Get the leaf name of a specified folder path
```

<a id="sym-1138073"></a>

## FEditorFolderUtils::GetParentPath

Source/Editor/UnrealEd/Public/EditorFolderUtils.h, строка 19 · function

```
FName FEditorFolderUtils::GetParentPath(const FName & InPath)
```

AST · строки 19–22

```
21 Возвращает FName(*FPaths::GetPath(InPath.ToString()))
```

<a id="sym-1138074"></a>

## FEditorFolderUtils::PathIsChildOf

Source/Editor/UnrealEd/Public/EditorFolderUtils.h, строка 25 · prototype

```
bool FEditorFolderUtils::PathIsChildOf(const FString & PotentialChild,const FString & Parent)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125422)

Комментарий исходника

```
Check if the specified path is a child of the specified parent
```

<a id="sym-1138075"></a>

## FEditorFolderUtils::PathIsChildOf

Source/Editor/UnrealEd/Public/EditorFolderUtils.h, строка 26 · prototype

```
bool FEditorFolderUtils::PathIsChildOf(const FName & PotentialChild,const FName & Parent)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125423)

<a id="sym-1138076"></a>

## FEditorFolderUtils::RenameFolder

Source/Editor/UnrealEd/Public/EditorFolderUtils.h, строка 27 · prototype

```
void FEditorFolderUtils::RenameFolder(const FFolder & InFolder,const FText & NewFolderName,UWorld * World)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125424)

<a id="sym-1138077"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLevelTools,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1138078"></a>

## UEditorLevelUtils::CreateNewStreamingLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 44 · prototype

```
ULevelStreaming * UEditorLevelUtils::CreateNewStreamingLevel(TSubclassOf<ULevelStreaming> LevelStreamingClass,const FString & NewLevelPath=TEXT (""),bool bMoveSelectedActorsIntoNewLevel=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125447)

Комментарий исходника

```
Creates a new streaming level in the current world

@param	LevelStreamingClass					The streaming class type instead to use for the level.
@param	NewLevelPath						Optional path to the level package path format ("e.g /Game/MyLevel").  If empty, the user will be prompted during the save process.
@param	bMoveSelectedActorsIntoNewLevel		If true, move any selected actors into the new level.

@return	Returns the newly created level, or NULL on failure
```

<a id="sym-1138079"></a>

## UEditorLevelUtils::MakeLevelCurrent

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 53 · prototype

```
void UEditorLevelUtils::MakeLevelCurrent(ULevelStreaming * InStreamingLevel)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125444)

Комментарий исходника

```
Makes the specified streaming level the current level for editing.
The current level is where actors are spawned to when calling SpawnActor

@return	true	If a level was removed.
```

<a id="sym-1138080"></a>

## UEditorLevelUtils::MoveActorsToLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 65 · prototype

```
int32 UEditorLevelUtils::MoveActorsToLevel(const TArray<AActor * > & ActorsToMove,ULevelStreaming * DestStreamingLevel,bool bWarnAboutReferences=true,bool bWarnAboutRenaming=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125431)

Комментарий исходника

```
Moves the specified list of actors to the specified streaming level. The new actors will be selected

@param	ActorsToMove			List of actors to move
@param	DestStreamingLevel		The destination streaming level of the current world to move the actors to
@param	bWarnAboutReferences	Whether or not to show a modal warning about referenced actors that may no longer function after being moved
@return							The number of actors that were successfully moved to the new level
```

<a id="sym-1138081"></a>

## UEditorLevelUtils::MoveSelectedActorsToLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 75 · prototype

```
int32 UEditorLevelUtils::MoveSelectedActorsToLevel(ULevelStreaming * DestLevel,bool bWarnAboutReferences=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125436)

Комментарий исходника

```
Moves the currently selected actors to the specified streaming level. The new actors will be selected

@param	DestStreamingLevel		The destination streaming level of the current world to move the actors to
@param	bWarnAboutReferences	Whether or not to show a modal warning about referenced actors that may no longer function after being moved
@return							The number of actors that were successfully moved to the new level
```

<a id="sym-1138082"></a>

## UEditorLevelUtils::MakeLevelCurrent

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 86 · prototype

```
void UEditorLevelUtils::MakeLevelCurrent(ULevel * InLevel,bool bEvenIfLocked=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125443)

Комментарий исходника

```
Makes the specified level the current level for editing.
The current level is where actors are spawned to when calling SpawnActor
@param InLevel			The level to make current
@param bForceOperation	True if the operation should succeed even if the level is locked.  In certian circumstances (like removing the current level, we must be able to set a new current level even if the only one left is locked)

@return	true	If a level was removed.
```

<a id="sym-1138083"></a>

## UEditorLevelUtils::MoveActorsToLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 100 · prototype

```
int32 UEditorLevelUtils::MoveActorsToLevel(const TArray<AActor * > & ActorsToMove,ULevel * DestLevel,bool bWarnAboutReferences=true,bool bWarnAboutRenaming=true,bool bMoveAllOrFail=false,TArray<AActor * > * OutActors=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125432)

Комментарий исходника

```
Move provided actors to destination level.

@param	ActorsToMove						Actors to move.
@param	DestLevel							Destination level to move the actors to.
@param	bWarnAboutReferences				Whether or not to show a modal warning about referenced actors that may no longer function after being moved.
@param	bWarnAboutRenaming					Whether or not to show a model warning for asset rename.
@param	bMoveAllOrFail						Whether operation should fail if any of the actors fails to be moved.
@param	OutActors							Optional, if not null the array will be filled with the newly moved actors.

@return	Returns the number of actors moved.
```

<a id="sym-1138084"></a>

## UEditorLevelUtils::CopyActorsToLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 114 · prototype

```
int32 UEditorLevelUtils::CopyActorsToLevel(const TArray<AActor * > & ActorsToMove,ULevel * DestLevel,bool bWarnAboutReferences=true,bool bWarnAboutRenaming=true,bool bMoveAllOrFail=false,TArray<AActor * > * OutActors=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125433)

Комментарий исходника

```
Copy provided actors to destination level.

@param	ActorsToMove						Actors to copy.
@param	DestLevel							Destination level to copy the actors to.
@param	bWarnAboutReferences				Whether or not to show a modal warning about referenced actors that may no longer function after being copied.
@param	bWarnAboutRenaming					Whether or not to show a model warning for asset rename.
@param	bMoveAllOrFail						Whether operation should fail if any of the actors fails to be copied.
@param	OutActors							Optional, if not null the array will be filled with the newly copied actors.

@return	Returns the number of actors copied.
```

<a id="sym-1138085"></a>

## UEditorLevelUtils::MoveSelectedActorsToLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 124 · prototype

```
int32 UEditorLevelUtils::MoveSelectedActorsToLevel(ULevel * DestLevel,bool bWarnAboutReferences=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125437)

Комментарий исходника

```
Move selected actors to destination level.

@param	DestLevel							Destination level to move the actors to.
@param	bWarnAboutReferences				Whether or not to show a modal warning about referenced actors that may no longer function after being copied.

@return	Returns the number of actors copied.
```

<a id="sym-1138086"></a>

## UEditorLevelUtils::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 129 · prototype

```
UEditorLevelUtils::DECLARE_MULTICAST_DELEGATE_ThreeParams(FCanMoveActorToLevelDelegate,const AActor *,const ULevel *,bool &)
```

Явное объявление · строки 129–129

```
Объявляет многоадресный делегат. Аргументы объявления — (FCanMoveActorToLevelDelegate,const AActor *,const ULevel *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1138087"></a>

## UEditorLevelUtils::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 135 · prototype

```
UEditorLevelUtils::DECLARE_EVENT_TwoParams(UEditorLevelUtils,FOnMoveActorsToLevelEvent,const TArray<AActor * > &,const ULevel *)
```

Явное объявление · строки 135–135

```
Объявляет событие. Аргументы объявления — (UEditorLevelUtils,FOnMoveActorsToLevelEvent,const TArray<AActor * > &,const ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1138088"></a>

## UEditorLevelUtils::CreateNewStreamingLevelForWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 152 · prototype

```
ULevelStreaming * UEditorLevelUtils::CreateNewStreamingLevelForWorld(UWorld & World,TSubclassOf<ULevelStreaming> LevelStreamingClass,const FString & DefaultFilename=TEXT (""),bool bMoveSelectedActorsIntoNewLevel=false,UWorld * InTemplateWorld=nullptr,bool bInUseSaveAs=true,TFunction<void (ULevel *)> InPreSaveLevelOperation=TFunction<void (ULevel *)> (),const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125450)

Комментарий исходника

```
Creates a new streaming level and adds it to a world

@param	InWorld								The world to add the streaming level to
@param	LevelStreamingClass					The streaming class type instead to use for the level.
@param	DefaultFilename						Optional file name for level.  If empty, the user will be prompted during the save process.
@param	bMoveSelectedActorsIntoNewLevel		If true, move any selected actors into the new level.
@param	InTemplateWorld						If valid, the new level will be a copy of the template world.
@param	bInUseSaveAs						If true, show SaveAs dialog instead of Save with DefaultFilename
@param	InPreSaveLevelOperation				Optional function to call before saving the created level
@param	InTransform							The transform to apply to the streaming level.

@return	Returns the newly created level, or NULL on failure
```

<a id="sym-1138089"></a>

## UEditorLevelUtils::CreateNewStreamingLevelForWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 170 · prototype

```
ULevelStreaming * UEditorLevelUtils::CreateNewStreamingLevelForWorld(UWorld & World,TSubclassOf<ULevelStreaming> LevelStreamingClass,bool bUseExternalActors,const FString & DefaultFilename,const TArray<AActor * > * ActorsToMove=nullptr,UWorld * InTemplateWorld=nullptr,bool bInUseSaveAs=true,bool bIsPartitioned=false,TFunction<void (ULevel *)> InPreSaveLevelOperation=TFunction<void (ULevel *)> (),const FTransform & InTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125451)

Комментарий исходника

```
Creates a new streaming level and adds it to a world

@param	InWorld								The world to add the streaming level to
@param	LevelStreamingClass					The streaming class type instead to use for the level.
@param	bUseExternalActors					If level should use external actors.
@param	DefaultFilename						file name for level.  If empty, the user will be prompted during the save process.
@param	ActorsToMove						Optional, move provided actors into the new level.
@param	InTemplateWorld						If valid, the new level will be a copy of the template world.
@param	bInUseSaveAs						If true, show SaveAs dialog instead of Save with DefaultFilename
@param	bIsPartitioned						If level should be partitioned (has precedence over bUseExternalActors).
@param	InPreSaveLevelOperation				Optional function to call before saving the created level
@param	InTransform							The transform to apply to the streaming level.

@return	Returns the newly created level, or NULL on failure
```

<a id="sym-1138090"></a>

## UEditorLevelUtils::FCreateNewStreamingLevelForWorldParams::FCreateNewStreamingLevelForWorldParams

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 174 · function

```
UEditorLevelUtils::FCreateNewStreamingLevelForWorldParams::FCreateNewStreamingLevelForWorldParams(TSubclassOf<ULevelStreaming> InLevelStreamingClass,FString InDefaultFilename)
```

AST · строки 174–175

```
175 Инициализирует — : LevelStreamingClass(InLevelStreamingClass), DefaultFilename(InDefaultFilename)
175 Пустое тело функции.
```

<a id="sym-1138091"></a>

## UEditorLevelUtils::CreateNewStreamingLevelForWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 219 · prototype

```
ULevelStreaming * UEditorLevelUtils::CreateNewStreamingLevelForWorld(UWorld & InWorld,const FCreateNewStreamingLevelForWorldParams & InCreateParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125452)

Комментарий исходника

```
Creates a new streaming level and adds it to a world

@param	InWorld			The world to add the streaming level to
@param	InCreateParams	Parameters used to create this new streaming world

@return	Returns the newly created level, or NULL on failure
```

<a id="sym-1138092"></a>

## UEditorLevelUtils::AddLevelsToWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 230 · prototype

```
ULevel * UEditorLevelUtils::AddLevelsToWorld(UWorld * InWorld,TArray<FString> LevelPackageNames,TSubclassOf<ULevelStreaming> LevelStreamingClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125438)

Комментарий исходника

```
Adds the named level packages to the world.  Does nothing if all the levels already exist in the world.

@param	InWorld				World in which to add the level
@param	LevelPackageName	The base filename of the level package to add.
@param	LevelStreamingClass	The streaming class type instead to use for the level.

@return								The new level, or NULL if the level couldn't added.
```

<a id="sym-1138093"></a>

## UEditorLevelUtils::K2_AddLevelToWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 244 · function

```
ULevelStreaming * UEditorLevelUtils::K2_AddLevelToWorld(UWorld * World,const FString & LevelPackageName,TSubclassOf<ULevelStreaming> LevelStreamingClass)
```

Возвращает результат AddLevelToWorld с аргументами World, *LevelPackageName, LevelStreamingClass, FTransform::Identity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает AddLevelToWorld(World, *LevelPackageName, LevelStreamingClass, FTransform::Identity)
```

<a id="sym-1138094"></a>

## UEditorLevelUtils::K2_RemoveLevelFromWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 261 · function

```
bool UEditorLevelUtils::K2_RemoveLevelFromWorld(ULevel * InLevel,bool bClearSelection=true,bool bResetTransactionBuffer=true)
```

Возвращает результат RemoveLevelFromWorld с аргументами InLevel, bClearSelection, bResetTransactionBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает RemoveLevelFromWorld(InLevel, bClearSelection, bResetTransactionBuffer)
```

<a id="sym-1138095"></a>

## UEditorLevelUtils::K2_AddLevelToWorldWithTransform

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 277 · function

```
ULevelStreaming * UEditorLevelUtils::K2_AddLevelToWorldWithTransform(UWorld * World,const FString & LevelPackageName,TSubclassOf<ULevelStreaming> LevelStreamingClass,const FTransform & LevelTransform)
```

Возвращает результат AddLevelToWorld с аргументами World, *LevelPackageName, LevelStreamingClass, LevelTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает AddLevelToWorld(World, *LevelPackageName, LevelStreamingClass, LevelTransform)
```

<a id="sym-1138096"></a>

## UEditorLevelUtils::AddLevelToWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 292 · prototype

```
ULevelStreaming * UEditorLevelUtils::AddLevelToWorld(UWorld * InWorld,const TCHAR * LevelPackageName,TSubclassOf<ULevelStreaming> LevelStreamingClass,const FTransform & LevelTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125439)

Комментарий исходника

```
Adds the named level package to the world.  Does nothing if the level already exists in the world.

@param	InWorld				World in which to add the level
@param	LevelPackageName	The base filename of the level package to add.
@param	LevelStreamingClass	The streaming class type instead to use for the level.
@param	InTransform			The transform to apply to the streaming level.

@return								The new level, or NULL if the level couldn't added.
```

<a id="sym-1138097"></a>

## UEditorLevelUtils::FAddLevelToWorldParams::FAddLevelToWorldParams

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 296 · function

```
UEditorLevelUtils::FAddLevelToWorldParams::FAddLevelToWorldParams(TSubclassOf<ULevelStreaming> InLevelStreamingClass,FName InLevelPackageName)
```

AST · строки 296–298

```
297 Инициализирует — : LevelStreamingClass(InLevelStreamingClass), PackageName(InLevelPackageName)
298 Пустое тело функции.
```

<a id="sym-1138098"></a>

## UEditorLevelUtils::AddLevelToWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 313 · prototype

```
ULevelStreaming * UEditorLevelUtils::AddLevelToWorld(UWorld * InWorld,const FAddLevelToWorldParams & InParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125440)

<a id="sym-1138099"></a>

## UEditorLevelUtils::AddLevelToWorld_Internal

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 317 · prototype

```
ULevelStreaming * UEditorLevelUtils::AddLevelToWorld_Internal(UWorld * InWorld,const FAddLevelToWorldParams & InParams)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125441)

<a id="sym-1138100"></a>

## UEditorLevelUtils::CopyOrMoveActorsToLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 319 · prototype

```
int32 UEditorLevelUtils::CopyOrMoveActorsToLevel(const TArray<AActor * > & ActorsToMove,ULevel * DestLevel,bool bMoveActors,bool bWarnAboutReferences=true,bool bWarnAboutRenaming=true,bool bMoveAllOrFail=false,TArray<AActor * > * OutActors=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125434)

<a id="sym-1138101"></a>

## UEditorLevelUtils::SetStreamingClassForLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 328 · prototype

```
ULevelStreaming * UEditorLevelUtils::SetStreamingClassForLevel(ULevelStreaming * InLevel,TSubclassOf<ULevelStreaming> LevelStreamingClass)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125442)

Комментарий исходника

```
Sets the LevelStreamingClass for the specified Level 
@param	InLevel				The level for which to change the streaming class
@param	LevelStreamingClass	The desired streaming class

@return	The new streaming level object
```

<a id="sym-1138102"></a>

## UEditorLevelUtils::RemoveLevelFromWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 337 · prototype

```
bool UEditorLevelUtils::RemoveLevelFromWorld(ULevel * InLevel,bool bClearSelection=true,bool bResetTransBuffer=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125456)

Комментарий исходника

```
Removes the specified level from the world.  Refreshes.
@param InLevel			The level to remove.
@param bClearSlection	If editor selection should be cleared. 

@return	true	If a level was removed.
```

<a id="sym-1138103"></a>

## UEditorLevelUtils::RemoveLevelsFromWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 346 · prototype

```
bool UEditorLevelUtils::RemoveLevelsFromWorld(TArray<ULevel * > InLevels,bool bClearSelection=true,bool bResetTransBuffer=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125453)

Комментарий исходника

```
Removes the specified levels from the world.  Refreshes.
@param InLevels			The levels to remove.
@param bClearSlection	If editor selection should be cleared.

@return	true	If all levels were removed.
```

<a id="sym-1138104"></a>

## UEditorLevelUtils::RemoveInvalidLevelFromWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 354 · prototype

```
bool UEditorLevelUtils::RemoveInvalidLevelFromWorld(ULevelStreaming * InLevelStreaming)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125446)

Комментарий исходника

```
Removes the specified LevelStreaming from the world, and Refreshes.
Used to Clean up references of missing levels.

@return	true	If a level was removed.
```

<a id="sym-1138105"></a>

## UEditorLevelUtils::SetLevelVisibilityTemporarily

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 361 · prototype

```
void UEditorLevelUtils::SetLevelVisibilityTemporarily(ULevel * Level,bool bShouldBeVisible)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125460)

Комментарий исходника

```
Sets the actors within a level's visibility via bHiddenEdLevel.  
Warning: modifies ULevel::bIsVisible and bHiddenEdLevel without marking packages dirty or supporting undo.  
Calling code must restore to the original state before the user can interact with the levels.
```

<a id="sym-1138106"></a>

## UEditorLevelUtils::SetLevelVisibility

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 372 · prototype

```
void UEditorLevelUtils::SetLevelVisibility(ULevel * Level,const bool bShouldBeVisible,const bool bForceLayersVisible,const ELevelVisibilityDirtyMode ModifyMode=ELevelVisibilityDirtyMode::ModifyOnChange)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125463)

Комментарий исходника

```
Sets a level's visibility in the editor. Less efficient than SetLevelsVisibility when changing the visibility of multiple levels simultaneously.

@param	Level					The level to modify.
@param	bShouldBeVisible		The level's new visibility state.
@param	bForceLayersVisible		If true and the level is visible, force the level's layers to be visible.
@param	ModifyMode				ELevelVisibilityDirtyMode mode value.
```

<a id="sym-1138107"></a>

## UEditorLevelUtils::SetLevelsVisibility

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 383 · prototype

```
void UEditorLevelUtils::SetLevelsVisibility(const TArray<ULevel * > & Levels,const TArray<bool> & bShouldBeVisible,const bool bForceLayersVisible,const ELevelVisibilityDirtyMode ModifyMode=ELevelVisibilityDirtyMode::ModifyOnChange)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125464)

Комментарий исходника

```
Sets a level's visibility in the editor. More efficient than SetLevelsVisibility when changing the visibility of multiple levels simultaneously.

@param	Levels					The levels to modify.
@param	bShouldBeVisible		The level's new visibility state for each level.
@param	bForceLayersVisible		If true and the level is visible, force the level's layers to be visible.
@param	ModifyMode				ELevelVisibilityDirtyMode mode value.
```

<a id="sym-1138108"></a>

## UEditorLevelUtils::DeselectAllSurfacesInLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 391 · prototype

```
void UEditorLevelUtils::DeselectAllSurfacesInLevel(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125459)

Комментарий исходника

```
Deselects all BSP surfaces in this level 

@param InLevel		The level to deselect the surfaces of.
```

<a id="sym-1138109"></a>

## UEditorLevelUtils::ForEachWorlds

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 401 · prototype

```
void UEditorLevelUtils::ForEachWorlds(UWorld * InWorld,TFunctionRef<bool (UWorld *)> Operation,bool bIncludeInWorld,bool bOnlyEditorVisible=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125465)

Комментарий исходника

```
Executes an operation on the set of all referenced worlds.

@param	InWorld				World containing streaming levels
@param	Operation			The operation to execute on the referenced worlds, return false to break iteration
@param	bIncludeInWorld		If true, include the InWorld in the output list.
@param	bOnlyEditorVisible	If true, only sub-levels that should be visible in-editor are included
```

<a id="sym-1138110"></a>

## UEditorLevelUtils::GetWorlds

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 411 · prototype

```
void UEditorLevelUtils::GetWorlds(UWorld * InWorld,TArray<UWorld * > & OutWorlds,bool bIncludeInWorld,bool bOnlyEditorVisible=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125466)

Комментарий исходника

```
Assembles the set of all referenced worlds.

@param	InWorld				World containing streaming levels
@param	Worlds				[out] The set of referenced worlds.
@param	bIncludeInWorld		If true, include the InWorld in the output list.
@param	bOnlyEditorVisible	If true, only sub-levels that should be visible in-editor are included
```

<a id="sym-1138111"></a>

## UEditorLevelUtils::GetLevels

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 420 · prototype

```
const TArray<ULevel * > UEditorLevelUtils::GetLevels(UWorld * World)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125468)

Комментарий исходника

```
Returns all levels for a world.

@param	World				World containing levels
@return						Set of all levels
```

<a id="sym-1138112"></a>

## UEditorLevelUtils::PrivateRemoveLevelFromWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 426 · prototype

```
void UEditorLevelUtils::PrivateRemoveLevelFromWorld(ULevel * Level)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125457)

Комментарий исходника

```
Utility methods used by RemoveLevelsFromWorld
```

<a id="sym-1138113"></a>

## UEditorLevelUtils::PrivateDestroyLevel

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 427 · prototype

```
void UEditorLevelUtils::PrivateDestroyLevel(ULevel * Level)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125458)

<a id="sym-1138114"></a>

## UEditorLevelUtils::PrivateRemoveInvalidLevelFromWorld

Source/Editor/UnrealEd/Public/EditorLevelUtils.h, строка 429 · prototype

```
bool UEditorLevelUtils::PrivateRemoveInvalidLevelFromWorld(ULevelStreaming * InLevelStreaming)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125445)

<a id="sym-1138115"></a>

## FEditorModeTools::FEditorModeTools

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 45 · prototype

```
FEditorModeTools::FEditorModeTools()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125469)

<a id="sym-1138116"></a>

## FEditorModeTools::~FEditorModeTools

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 46 · prototype

```
FEditorModeTools::~FEditorModeTools()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125470)

<a id="sym-1138117"></a>

## FEditorModeTools::SetDefaultMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 53 · prototype

```
void FEditorModeTools::SetDefaultMode(const FEditorModeID DefaultModeID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125542)

Комментарий исходника

```
Set the default editor mode for these tools

@param	DefaultModeID		The mode ID for the new default mode
```

<a id="sym-1138118"></a>

## FEditorModeTools::AddDefaultMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 60 · prototype

```
void FEditorModeTools::AddDefaultMode(const FEditorModeID DefaultModeID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125543)

Комментарий исходника

```
Adds a new default mode to this tool's list of default modes.  You can have multiple default modes, but they all must be compatible with each other.

@param	DefaultModeID		The mode ID for the new default mode
```

<a id="sym-1138119"></a>

## FEditorModeTools::RemoveDefaultMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 67 · prototype

```
void FEditorModeTools::RemoveDefaultMode(const FEditorModeID DefaultModeID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125544)

Комментарий исходника

```
Removes a default mode

@param	DefaultModeID		The mode ID for the default mode to remove
```

<a id="sym-1138120"></a>

## FEditorModeTools::IsDefaultMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 72 · function

```
bool FEditorModeTools::IsDefaultMode(const FEditorModeID ModeID) const
```

Возвращает результат DefaultModeIDs.Contains с аргументами ModeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает DefaultModeIDs.Contains(ModeID)
```

<a id="sym-1138121"></a>

## FEditorModeTools::ActivateDefaultMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 77 · prototype

```
void FEditorModeTools::ActivateDefaultMode()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125545)

Комментарий исходника

```
Activates the default modes defined by this class.  Note that there can be more than one default mode, and this call will activate them all in sequence.
```

<a id="sym-1138122"></a>

## FEditorModeTools::IsDefaultModeActive

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 82 · prototype

```
bool FEditorModeTools::IsDefaultModeActive() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125662)

Комментарий исходника

```
Returns true if the default modes are active.  Note that there can be more than one default mode, and this will only return true if all default modes are active.
```

<a id="sym-1138123"></a>

## FEditorModeTools::ActivateMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 90 · prototype

```
void FEditorModeTools::ActivateMode(FEditorModeID InID,bool bToggle=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125556)

Комментарий исходника

```
Activates an editor mode. Shuts down all other active modes which cannot run with the passed in mode.

@param InID		The ID of the editor mode to activate.
@param bToggle	true if the passed in editor mode should be toggled off if it is already active.
```

<a id="sym-1138124"></a>

## FEditorModeTools::DeactivateMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 97 · prototype

```
void FEditorModeTools::DeactivateMode(FEditorModeID InID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125552)

Комментарий исходника

```
Deactivates an editor mode. 

@param InID		The ID of the editor mode to deactivate.
```

<a id="sym-1138125"></a>

## FEditorModeTools::DestroyMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 102 · prototype

```
void FEditorModeTools::DestroyMode(FEditorModeID InID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125554)

Комментарий исходника

```
Deactivate the mode and entirely purge it from memory. Used when a mode type is unregistered
```

<a id="sym-1138126"></a>

## FEditorModeTools::ShouldShowModeToolbox

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 110 · prototype

```
bool FEditorModeTools::ShouldShowModeToolbox() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125555)

Комментарий исходника

```
Whether or not the mode toolbox (where mode details panels and some tools are) should be shown.
```

<a id="sym-1138127"></a>

## FEditorModeTools::ExitMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 113 · prototype

```
void FEditorModeTools::ExitMode(UEdMode * InMode)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125546)

Комментарий исходника

```
Exits the given editor mode
```

<a id="sym-1138128"></a>

## FEditorModeTools::OnModeUnregistered

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 116 · prototype

```
void FEditorModeTools::OnModeUnregistered(FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125547)

Комментарий исходника

```
Removes the mode ID from the tools manager when a mode is unregistered
```

<a id="sym-1138129"></a>

## FEditorModeTools::DeactivateModeAtIndex

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 118 · prototype

```
void FEditorModeTools::DeactivateModeAtIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125551)

<a id="sym-1138130"></a>

## FEditorModeTools::DeactivateAllModes

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 124 · prototype

```
void FEditorModeTools::DeactivateAllModes()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125553)

Комментарий исходника

```
Deactivates all modes, note some modes can never be deactivated.
```

<a id="sym-1138131"></a>

## FEditorModeTools::GetActiveScriptableMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 126 · prototype

```
UEdMode * FEditorModeTools::GetActiveScriptableMode(FEditorModeID InID) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125558)

<a id="sym-1138132"></a>

## FEditorModeTools::GetVertexTexture

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 128 · prototype

```
UTexture2D * FEditorModeTools::GetVertexTexture() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125560)

<a id="sym-1138133"></a>

## FEditorModeTools::EnsureNotInMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 138 · prototype

```
bool FEditorModeTools::EnsureNotInMode(FEditorModeID ModeID,const FText & ErrorMsg=FText::GetEmpty (),bool bNotifyUser=false) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125557)

Комментарий исходника

```
Returns true if the current mode is not the specified ModeID.  Also optionally warns the user.

@param	ModeID			The editor mode to query.
@param	ErrorMsg		If specified, inform the user the reason why this is a problem
@param	bNotifyUser		If true, display the error as a notification, instead of a dialog
@return					true if the current mode is not the specified mode.
```

<a id="sym-1138134"></a>

## FEditorModeTools::GetCustomDrawingCoordinateSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 140 · prototype

```
FMatrix FEditorModeTools::GetCustomDrawingCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125561)

<a id="sym-1138135"></a>

## FEditorModeTools::GetCustomInputCoordinateSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 141 · prototype

```
FMatrix FEditorModeTools::GetCustomInputCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125562)

<a id="sym-1138136"></a>

## FEditorModeTools::GetLocalCoordinateSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 142 · prototype

```
FMatrix FEditorModeTools::GetLocalCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125563)

<a id="sym-1138137"></a>

## FEditorModeTools::GetParentSpaceCoordinateSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 143 · prototype

```
FMatrix FEditorModeTools::GetParentSpaceCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125565)

<a id="sym-1138138"></a>

## FEditorModeTools::GetExplicitCoordinateSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 144 · prototype

```
FMatrix FEditorModeTools::GetExplicitCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125567)

<a id="sym-1138139"></a>

## FEditorModeTools::IsModeActive

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 149 · prototype

```
bool FEditorModeTools::IsModeActive(FEditorModeID InID) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125661)

Комментарий исходника

```
Returns true if the passed in editor mode is active
```

<a id="sym-1138140"></a>

## FEditorModeTools::GetActiveMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 155 · prototype

```
FEdMode * FEditorModeTools::GetActiveMode(FEditorModeID InID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125658)

Комментарий исходника

```
Returns a pointer to an active mode specified by the passed in ID
If the editor mode is not active, NULL is returned
```

<a id="sym-1138141"></a>

## FEditorModeTools::GetActiveMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 156 · prototype

```
const FEdMode * FEditorModeTools::GetActiveMode(FEditorModeID InID) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125659)

<a id="sym-1138142"></a>

## FEditorModeTools::GetActiveModeTyped

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 159 · function

```
SpecificModeType * FEditorModeTools::GetActiveModeTyped(FEditorModeID InID)
```

AST · строки 159–162

```
161 Возвращает static_cast<SpecificModeType*>(GetActiveMode(InID))
```

<a id="sym-1138143"></a>

## FEditorModeTools::GetActiveModeTyped

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 165 · function

```
const SpecificModeType * FEditorModeTools::GetActiveModeTyped(FEditorModeID InID) const
```

AST · строки 165–168

```
167 Возвращает static_cast<SpecificModeType*>(GetActiveMode(InID))
```

<a id="sym-1138144"></a>

## FEditorModeTools::GetActiveTool

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 174 · prototype

```
const FModeTool * FEditorModeTools::GetActiveTool(FEditorModeID InID) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125660)

Комментарий исходника

```
Returns the active tool of the passed in editor mode.
If the passed in editor mode is not active or the mode has no active tool, NULL is returned
```

<a id="sym-1138145"></a>

## FEditorModeTools::SetShowWidget

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 176 · function

```
void FEditorModeTools::SetShowWidget(bool InShowWidget)
```

Выполняет присваивание bShowWidget из InShowWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в bShowWidget значение InShowWidget
```

<a id="sym-1138146"></a>

## FEditorModeTools::GetShowWidget

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 177 · prototype

```
bool FEditorModeTools::GetShowWidget() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125646)

<a id="sym-1138147"></a>

## FEditorModeTools::CycleWidgetMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 180 · prototype

```
void FEditorModeTools::CycleWidgetMode(void)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125648)

Комментарий исходника

```
Cycle the widget mode, forwarding queries to modes
```

<a id="sym-1138148"></a>

## FEditorModeTools::CanCycleWidgetMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 183 · prototype

```
bool FEditorModeTools::CanCycleWidgetMode() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125663)

Комментарий исходника

```
Check with modes to see if the widget mode can be cycled
```

<a id="sym-1138149"></a>

## FEditorModeTools::SaveWidgetSettings

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 186 · prototype

```
void FEditorModeTools::SaveWidgetSettings()
```

Комментарий исходника

```
Save Widget Settings to Ini file
```

<a id="sym-1138150"></a>

## FEditorModeTools::LoadWidgetSettings

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 188 · prototype

```
void FEditorModeTools::LoadWidgetSettings()
```

Комментарий исходника

```
Load Widget Settings from Ini file
```

<a id="sym-1138151"></a>

## FEditorModeTools::GetWidgetAxisToDraw

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 191 · prototype

```
EAxisList::Type FEditorModeTools::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125571)

Комментарий исходника

```
Gets the widget axis to be drawn
```

<a id="sym-1138152"></a>

## FEditorModeTools::StartTracking

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 194 · prototype

```
bool FEditorModeTools::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125572)

Комментарий исходника

```
Mouse tracking interface.  Passes tracking messages to all active modes
```

<a id="sym-1138153"></a>

## FEditorModeTools::EndTracking

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 195 · prototype

```
bool FEditorModeTools::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125574)

<a id="sym-1138154"></a>

## FEditorModeTools::IsTracking

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 196 · function

```
bool FEditorModeTools::IsTracking() const
```

AST · строки 196–196

```
196 Возвращает bIsTracking
```

<a id="sym-1138155"></a>

## FEditorModeTools::AllowsViewportDragTool

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 198 · prototype

```
bool FEditorModeTools::AllowsViewportDragTool() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125576)

<a id="sym-1138156"></a>

## FEditorModeTools::MapChangeNotify

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 201 · prototype

```
void FEditorModeTools::MapChangeNotify()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125578)

Комментарий исходника

```
Notifies all active modes that a map change has occured
```

<a id="sym-1138157"></a>

## FEditorModeTools::SelectNone

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 204 · prototype

```
void FEditorModeTools::SelectNone()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125580)

Комментарий исходника

```
Notifies all active modes to empty their selections
```

<a id="sym-1138158"></a>

## FEditorModeTools::BoxSelect

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 207 · prototype

```
bool FEditorModeTools::BoxSelect(FBox & InBox,bool InSelect)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125582)

Комментарий исходника

```
Notifies all active modes of box selection attempts
```

<a id="sym-1138159"></a>

## FEditorModeTools::FrustumSelect

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 210 · prototype

```
bool FEditorModeTools::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125584)

Комментарий исходника

```
Notifies all active modes of frustum selection attempts
```

<a id="sym-1138160"></a>

## FEditorModeTools::UsesTransformWidget

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 213 · prototype

```
bool FEditorModeTools::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125586)

Комментарий исходника

```
true if any active mode uses a transform widget
```

<a id="sym-1138161"></a>

## FEditorModeTools::UsesTransformWidget

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 216 · prototype

```
bool FEditorModeTools::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125588)

Комментарий исходника

```
true if any active mode uses the passed in transform widget
```

<a id="sym-1138162"></a>

## FEditorModeTools::SetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 219 · prototype

```
void FEditorModeTools::SetCurrentWidgetAxis(EAxisList::Type NewAxis)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125590)

Комментарий исходника

```
Sets the current widget axis
```

<a id="sym-1138163"></a>

## FEditorModeTools::HandleClick

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 222 · prototype

```
bool FEditorModeTools::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125592)

Комментарий исходника

```
Notifies all active modes of mouse click messages.
```

<a id="sym-1138164"></a>

## FEditorModeTools::ComputeBoundingBoxForViewportFocus

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 232 · prototype

```
bool FEditorModeTools::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125594)

Комментарий исходника

```
Allows editor modes to override the bounding box used to focus the viewport on a selection

@param Actor			The selected actor that is being considered for focus
@param PrimitiveComponent	The component in the actor being considered for focus
@param InOutBox		The box that should be computed for the actor and component
@return bool			true if a mode overrides the box and populated InOutBox, false if it did not populate InOutBox
```

<a id="sym-1138165"></a>

## FEditorModeTools::ShouldDrawBrushWireframe

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 235 · prototype

```
bool FEditorModeTools::ShouldDrawBrushWireframe(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125595)

Комментарий исходника

```
true if the passed in brush actor should be drawn in wireframe
```

<a id="sym-1138166"></a>

## FEditorModeTools::ShouldDrawBrushVertices

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 238 · prototype

```
bool FEditorModeTools::ShouldDrawBrushVertices() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125596)

Комментарий исходника

```
true if brush vertices should be drawn
```

<a id="sym-1138167"></a>

## FEditorModeTools::Tick

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 241 · prototype

```
void FEditorModeTools::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125598)

Комментарий исходника

```
Ticks all active modes
```

<a id="sym-1138168"></a>

## FEditorModeTools::PropagateInvalidations

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 244 · prototype

```
void FEditorModeTools::PropagateInvalidations(FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125597)

Комментарий исходника

```
Convert any pending tools-context invalidations into ViewportClient->Invalidate() calls
```

<a id="sym-1138169"></a>

## FEditorModeTools::InputDelta

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 247 · prototype

```
bool FEditorModeTools::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125600)

Комментарий исходника

```
Notifies all active modes of any change in mouse movement
```

<a id="sym-1138170"></a>

## FEditorModeTools::CapturedMouseMove

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 250 · prototype

```
bool FEditorModeTools::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125602)

Комментарий исходника

```
Notifies all active modes of captured mouse movement
```

<a id="sym-1138171"></a>

## FEditorModeTools::ProcessCapturedMouseMoves

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 253 · prototype

```
bool FEditorModeTools::ProcessCapturedMouseMoves(FEditorViewportClient * InViewportClient,FViewport * InViewport,const TArrayView<FIntPoint> & CapturedMouseMoves)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125604)

Комментарий исходника

```
Notifies all active modes of all captured mouse movement
```

<a id="sym-1138172"></a>

## FEditorModeTools::InputKey

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 262 · prototype

```
bool FEditorModeTools::InputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event,bool bRouteToToolsContext=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125606)

Комментарий исходника

```
Notifies all active modes of keyboard input 
@param bRouteToToolsContext If true, routes to the tools context and its input router before routing
 to modes (and does not route to modes if tools context handles it). We currently need the ability to
 set this to false due to some behaviors being routed in different conditions to legacy modes compared
 to the input router (see its use in EditorViewportClient.cpp).
```

<a id="sym-1138173"></a>

## FEditorModeTools::InputAxis

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 265 · prototype

```
bool FEditorModeTools::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125608)

Комментарий исходника

```
Notifies all active modes of axis movement
```

<a id="sym-1138174"></a>

## FEditorModeTools::MouseEnter

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 267 · prototype

```
bool FEditorModeTools::MouseEnter(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125612)

<a id="sym-1138175"></a>

## FEditorModeTools::MouseLeave

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 269 · prototype

```
bool FEditorModeTools::MouseLeave(FEditorViewportClient * InViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125614)

<a id="sym-1138176"></a>

## FEditorModeTools::MouseMove

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 272 · prototype

```
bool FEditorModeTools::MouseMove(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125616)

Комментарий исходника

```
Notifies all active modes that the mouse has moved
```

<a id="sym-1138177"></a>

## FEditorModeTools::ReceivedFocus

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 275 · prototype

```
bool FEditorModeTools::ReceivedFocus(FEditorViewportClient * InViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125618)

Комментарий исходника

```
Notifies all active modes that a viewport has received focus
```

<a id="sym-1138178"></a>

## FEditorModeTools::LostFocus

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 278 · prototype

```
bool FEditorModeTools::LostFocus(FEditorViewportClient * InViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125620)

Комментарий исходника

```
Notifies all active modes that a viewport has lost focus
```

<a id="sym-1138179"></a>

## FEditorModeTools::DrawActiveModes

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 281 · prototype

```
void FEditorModeTools::DrawActiveModes(const FSceneView * InView,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125622)

Комментарий исходника

```
Draws all active modes
```

<a id="sym-1138180"></a>

## FEditorModeTools::Render

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 284 · prototype

```
void FEditorModeTools::Render(const FSceneView * InView,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125624)

Комментарий исходника

```
Renders all active modes
```

<a id="sym-1138181"></a>

## FEditorModeTools::DrawHUD

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 287 · prototype

```
void FEditorModeTools::DrawHUD(FEditorViewportClient * InViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125626)

Комментарий исходника

```
Draws the HUD for all active modes
```

<a id="sym-1138182"></a>

## FEditorModeTools::GetPivotForOrbit

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 294 · prototype

```
bool FEditorModeTools::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125610)

Комментарий исходника

```
Get a pivot point specified by any active modes around which the camera should orbit
@param	OutPivot	The custom pivot point returned by the mode/tool
@return	true if a custom pivot point was specified, false otherwise.
```

<a id="sym-1138183"></a>

## FEditorModeTools::PostUndo

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 298 · prototype

```
void FEditorModeTools::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125629)

Комментарий исходника

```
Begin FEditorUndoClient
```

<a id="sym-1138184"></a>

## FEditorModeTools::PostRedo

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 299 · prototype

```
void FEditorModeTools::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125631)

<a id="sym-1138185"></a>

## FEditorModeTools::AllowWidgetMove

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 303 · prototype

```
bool FEditorModeTools::AllowWidgetMove() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125632)

Комментарий исходника

```
True if we should allow widget move
```

<a id="sym-1138186"></a>

## FEditorModeTools::DisallowMouseDeltaTracking

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 306 · prototype

```
bool FEditorModeTools::DisallowMouseDeltaTracking() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125634)

Комментарий исходника

```
True if we should disallow mouse delta tracking.
```

<a id="sym-1138187"></a>

## FEditorModeTools::RequiresLegacyViewportInteractions

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 309 · prototype

```
bool FEditorModeTools::RequiresLegacyViewportInteractions() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125636)

Комментарий исходника

```
True if legacy gizmos are required
```

<a id="sym-1138188"></a>

## FEditorModeTools::GetCursor

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 312 · prototype

```
bool FEditorModeTools::GetCursor(EMouseCursor::Type & OutCursor) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125638)

Комментарий исходника

```
Get a cursor to override the default with, if any
```

<a id="sym-1138189"></a>

## FEditorModeTools::MapCursor

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 319 · prototype

```
TSharedPtr<SWidget> FEditorModeTools::MapCursor() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125639)

Комментарий исходника

```
Called to map a cursor reply to an actual widget to render.

@return	the widget that should be rendered for this cursor, if any.
```

<a id="sym-1138190"></a>

## FEditorModeTools::GetOverrideCursorVisibility

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 323 · prototype

```
bool FEditorModeTools::GetOverrideCursorVisibility(bool & bWantsOverride,bool & bHardwareCursorVisible,bool bSoftwareCursorVisible) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125640)

Комментарий исходника

```
Get override cursor visibility settings
```

<a id="sym-1138191"></a>

## FEditorModeTools::GetCursorVisibilityOverride

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 326 · prototype

```
bool FEditorModeTools::GetCursorVisibilityOverride(bool & bOutWantsOverride,bool & bOutHardwareCursorVisible,bool & bOutSoftwareCursorVisible) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125641)

Комментарий исходника

```
Get override cursor visibility settings
```

<a id="sym-1138192"></a>

## FEditorModeTools::PreConvertMouseMovement

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 329 · prototype

```
bool FEditorModeTools::PreConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125642)

Комментарий исходника

```
Called before converting mouse movement to drag/rot
```

<a id="sym-1138193"></a>

## FEditorModeTools::PostConvertMouseMovement

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 332 · prototype

```
bool FEditorModeTools::PostConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125644)

Комментарий исходника

```
Called after converting mouse movement to drag/rot
```

<a id="sym-1138194"></a>

## FEditorModeTools::GetWidgetLocation

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 337 · prototype

```
FVector FEditorModeTools::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125651)

Комментарий исходника

```
Returns a good location to draw the widget at.
```

<a id="sym-1138195"></a>

## FEditorModeTools::SetWidgetMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 342 · prototype

```
void FEditorModeTools::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125652)

Комментарий исходника

```
Changes the current widget mode.
```

<a id="sym-1138196"></a>

## FEditorModeTools::SetWidgetModeOverride

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 348 · prototype

```
void FEditorModeTools::SetWidgetModeOverride(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125653)

Комментарий исходника

```
Allows you to temporarily override the widget mode.  Call this function again
with WM_None to turn off the override.
```

<a id="sym-1138197"></a>

## FEditorModeTools::GetWidgetMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 353 · prototype

```
UE::Widget::EWidgetMode FEditorModeTools::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125654)

Комментарий исходника

```
Retrieves the current widget mode, taking overrides into account.
```

<a id="sym-1138198"></a>

## FEditorModeTools::SetWidgetScale

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 359 · prototype

```
void FEditorModeTools::SetWidgetScale(float InScale)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125655)

Комментарий исходника

```
Set Scale On The Widget
```

<a id="sym-1138199"></a>

## FEditorModeTools::GetWidgetScale

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 364 · prototype

```
float FEditorModeTools::GetWidgetScale() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125656)

Комментарий исходника

```
Get Widget Scale
```

<a id="sym-1138200"></a>

## FEditorModeTools::AddReferencedObjects

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 367 · prototype

```
void FEditorModeTools::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125657)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1138201"></a>

## FEditorModeTools::GetReferencerName

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 368 · function

```
FString FEditorModeTools::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEditorModeTools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает TEXT("FEditorModeTools")
```

<a id="sym-1138202"></a>

## FEditorModeTools::LoadConfig

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 377 · prototype

```
void FEditorModeTools::LoadConfig(void)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125471)

Комментарий исходника

```
Loads the state that was saved in the INI file
```

<a id="sym-1138203"></a>

## FEditorModeTools::SaveConfig

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 382 · prototype

```
void FEditorModeTools::SaveConfig(void)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125472)

Комментарий исходника

```
Saves the current state to the INI file
```

<a id="sym-1138204"></a>

## FEditorModeTools::SetPivotLocation

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 390 · prototype

```
void FEditorModeTools::SetPivotLocation(const FVector & Location,const bool bIncGridBase)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125539)

Комментарий исходника

```
Sets the pivot locations

@param Location 		The location to set
@param bIncGridBase	Whether or not to also set the GridBase
```

<a id="sym-1138205"></a>

## FEditorModeTools::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 398 · prototype

```
FEditorModeTools::DECLARE_EVENT_TwoParams(FEditorModeTools,FEditorModeIDChangedEvent,const FEditorModeID &,bool)
```

Явное объявление · строки 398–398

```
Объявляет событие. Аргументы объявления — (FEditorModeTools,FEditorModeIDChangedEvent,const FEditorModeID &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1138206"></a>

## FEditorModeTools::OnEditorModeIDChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 399 · function

```
FEditorModeIDChangedEvent & FEditorModeTools::OnEditorModeIDChanged()
```

Границы Ctags · строки 399–399

```
399 Возвращает EditorModeIDChangedEvent
```

<a id="sym-1138207"></a>

## FEditorModeTools::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 402 · prototype

```
FEditorModeTools::DECLARE_EVENT_OneParam(FEditorModeTools,FWidgetModeChangedEvent,UE::Widget::EWidgetMode)
```

Явное объявление · строки 402–402

```
Объявляет событие. Аргументы объявления — (FEditorModeTools,FWidgetModeChangedEvent,UE::Widget::EWidgetMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1138208"></a>

## FEditorModeTools::OnWidgetModeChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 403 · function

```
FWidgetModeChangedEvent & FEditorModeTools::OnWidgetModeChanged()
```

Границы Ctags · строки 403–403

```
403 Возвращает WidgetModeChangedEvent
```

<a id="sym-1138209"></a>

## FEditorModeTools::BroadcastWidgetModeChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 406 · function

```
void FEditorModeTools::BroadcastWidgetModeChanged(UE::Widget::EWidgetMode InWidgetMode)
```

Передаёт управление WidgetModeChangedEvent.Broadcast с аргументами InWidgetMode. Сам вызов записан как отдельная инструкция.

AST · строки 406–406

```
406 Вызывает WidgetModeChangedEvent.Broadcast(InWidgetMode)
```

<a id="sym-1138210"></a>

## FEditorModeTools::BroadcastEditorModeIDChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 409 · function

```
void FEditorModeTools::BroadcastEditorModeIDChanged(const FEditorModeID & ModeID,bool IsEnteringMode)
```

Передаёт управление EditorModeIDChangedEvent.Broadcast с аргументами ModeID, IsEnteringMode. Сам вызов записан как отдельная инструкция.

AST · строки 409–409

```
409 Вызывает EditorModeIDChangedEvent.Broadcast(ModeID, IsEnteringMode)
```

<a id="sym-1138211"></a>

## FEditorModeTools::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 412 · prototype

```
FEditorModeTools::DECLARE_EVENT_OneParam(FEditorModeTools,FCoordSystemChangedEvent,ECoordSystem)
```

Явное объявление · строки 412–412

```
Объявляет событие. Аргументы объявления — (FEditorModeTools,FCoordSystemChangedEvent,ECoordSystem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1138212"></a>

## FEditorModeTools::OnCoordSystemChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 413 · function

```
FCoordSystemChangedEvent & FEditorModeTools::OnCoordSystemChanged()
```

Границы Ctags · строки 413–413

```
413 Возвращает CoordSystemChangedEvent
```

<a id="sym-1138213"></a>

## FEditorModeTools::BroadcastCoordSystemChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 416 · function

```
void FEditorModeTools::BroadcastCoordSystemChanged(ECoordSystem InCoordSystem)
```

Передаёт управление CoordSystemChangedEvent.Broadcast с аргументами InCoordSystem. Сам вызов записан как отдельная инструкция.

AST · строки 416–416

```
416 Вызывает CoordSystemChangedEvent.Broadcast(InCoordSystem)
```

<a id="sym-1138214"></a>

## FEditorModeTools::DECLARE_EVENT

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 419 · prototype

```
FEditorModeTools::DECLARE_EVENT(FEditorModeTools,FIsEditingDisallowedChangedEvent)
```

Явное объявление · строки 419–419

```
Объявляет событие. Аргументы объявления — (FEditorModeTools,FIsEditingDisallowedChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1138215"></a>

## FEditorModeTools::OnIsEditingDisallowedChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 420 · function

```
FIsEditingDisallowedChangedEvent & FEditorModeTools::OnIsEditingDisallowedChanged()
```

Границы Ctags · строки 420–420

```
420 Возвращает IsEditingDisallowedChangedEvent
```

<a id="sym-1138216"></a>

## FEditorModeTools::BroadcastIsEditingDisallowedChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 423 · function

```
void FEditorModeTools::BroadcastIsEditingDisallowedChanged()
```

Передаёт управление IsEditingDisallowedChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 423–423

```
423 Вызывает IsEditingDisallowedChangedEvent.Broadcast()
```

<a id="sym-1138217"></a>

## FEditorModeTools::GetCoordSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 430 · prototype

```
ECoordSystem FEditorModeTools::GetCoordSystem(bool bGetRawValue=false) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125540)

Комментарий исходника

```
Returns the current CoordSystem

@param bGetRawValue true when you want the actual value of CoordSystem, not the value modified by the state.
```

<a id="sym-1138218"></a>

## FEditorModeTools::SetCoordSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 433 · prototype

```
void FEditorModeTools::SetCoordSystem(ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125541)

Комментарий исходника

```
Sets the current CoordSystem
```

<a id="sym-1138219"></a>

## FEditorModeTools::SetHideViewportUI

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 436 · function

```
void FEditorModeTools::SetHideViewportUI(bool bInHideViewportUI)
```

Выполняет присваивание bHideViewportUI из bInHideViewportUI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 436–436

```
436 Записывает в bHideViewportUI значение bInHideViewportUI
```

<a id="sym-1138220"></a>

## FEditorModeTools::IsViewportUIHidden

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 439 · function

```
bool FEditorModeTools::IsViewportUIHidden() const
```

AST · строки 439–439

```
439 Возвращает bHideViewportUI
```

<a id="sym-1138221"></a>

## FEditorModeTools::OnRequestClose

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 442 · prototype

```
bool FEditorModeTools::OnRequestClose()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125667)

Комментарий исходника

```
Called by Editors when they are about to close
```

<a id="sym-1138222"></a>

## FEditorModeTools::SetToolkitHost

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 463 · prototype

```
void FEditorModeTools::SetToolkitHost(TSharedRef<IToolkitHost> Host)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125475)

Комментарий исходника

```
Sets the host for toolkits created via modes from this mode manager (can only be called once)
```

<a id="sym-1138223"></a>

## FEditorModeTools::GetToolkitHost

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 466 · prototype

```
TSharedPtr<IToolkitHost> FEditorModeTools::GetToolkitHost() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125473)

Комментарий исходника

```
Returns the host for toolkits created via modes from this mode manager
```

<a id="sym-1138224"></a>

## FEditorModeTools::HasToolkitHost

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 469 · prototype

```
bool FEditorModeTools::HasToolkitHost() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125474)

Комментарий исходника

```
Check if toolkit host exists
```

<a id="sym-1138225"></a>

## FEditorModeTools::GetSelectedActors

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 474 · prototype

```
USelection * FEditorModeTools::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125476)

Комментарий исходника

```
Returns the set of selected actors.
```

<a id="sym-1138226"></a>

## FEditorModeTools::GetSelectedObjects

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 479 · prototype

```
USelection * FEditorModeTools::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125477)

Комментарий исходника

```
@return the set of selected non-actor objects.
```

<a id="sym-1138227"></a>

## FEditorModeTools::GetSelectedComponents

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 484 · prototype

```
USelection * FEditorModeTools::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125478)

Комментарий исходника

```
Returns the set of selected components.
```

<a id="sym-1138228"></a>

## FEditorModeTools::GetEditorSelectionSet

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 490 · prototype

```
UTypedElementSelectionSet * FEditorModeTools::GetEditorSelectionSet() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125479)

Комментарий исходника

```
Returns the selection set for the toolkit host.
(i.e. the selection set for the level editor)
```

<a id="sym-1138229"></a>

## FEditorModeTools::StoreSelection

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 495 · prototype

```
void FEditorModeTools::StoreSelection(FName SelectionStoreKey,bool bClearSelection=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125480)

Комментарий исходника

```
Stores the current selection under the given key, and clears the current selection state if requested.
```

<a id="sym-1138230"></a>

## FEditorModeTools::RestoreSelection

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 500 · prototype

```
void FEditorModeTools::RestoreSelection(FName SelectionStoreKey)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125481)

Комментарий исходника

```
Restores the selection to the state that was stored using the given key.
```

<a id="sym-1138231"></a>

## FEditorModeTools::GetWorld

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 505 · prototype

```
UWorld * FEditorModeTools::GetWorld() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125482)

Комментарий исходника

```
Returns the world that is being edited by this mode manager
```

<a id="sym-1138232"></a>

## FEditorModeTools::GetHoveredViewportClient

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 510 · prototype

```
FEditorViewportClient * FEditorModeTools::GetHoveredViewportClient() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125483)

Комментарий исходника

```
Returns the currently hovered viewport client
```

<a id="sym-1138233"></a>

## FEditorModeTools::GetFocusedViewportClient

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 515 · prototype

```
FEditorViewportClient * FEditorModeTools::GetFocusedViewportClient() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125484)

Комментарий исходника

```
Returns the currently focused viewport client
```

<a id="sym-1138234"></a>

## FEditorModeTools::SelectionHasSceneComponent

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 520 · prototype

```
bool FEditorModeTools::SelectionHasSceneComponent() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125485)

Комментарий исходника

```
Whether or not the current selection has a scene component selected
```

<a id="sym-1138235"></a>

## FEditorModeTools::SetSelectionHasSceneComponent

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 521 · prototype

```
void FEditorModeTools::SetSelectionHasSceneComponent(bool bHasSceneComponent)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125486)

<a id="sym-1138236"></a>

## FEditorModeTools::IsSelectionAllowed

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 523 · prototype

```
bool FEditorModeTools::IsSelectionAllowed(AActor * InActor,const bool bInSelected) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125488)

<a id="sym-1138237"></a>

## FEditorModeTools::IsSelectionHandled

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 525 · prototype

```
bool FEditorModeTools::IsSelectionHandled(AActor * InActor,const bool bInSelected) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125489)

<a id="sym-1138238"></a>

## FEditorModeTools::IsEditingDisallowed

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 527 · prototype

```
bool FEditorModeTools::IsEditingDisallowed(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125487)

<a id="sym-1138239"></a>

## FEditorModeTools::ProcessEditDuplicate

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 529 · prototype

```
bool FEditorModeTools::ProcessEditDuplicate()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125491)

<a id="sym-1138240"></a>

## FEditorModeTools::ProcessEditDelete

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 530 · prototype

```
bool FEditorModeTools::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125493)

<a id="sym-1138241"></a>

## FEditorModeTools::ProcessEditCut

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 531 · prototype

```
bool FEditorModeTools::ProcessEditCut()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125495)

<a id="sym-1138242"></a>

## FEditorModeTools::ProcessEditCopy

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 532 · prototype

```
bool FEditorModeTools::ProcessEditCopy()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125497)

<a id="sym-1138243"></a>

## FEditorModeTools::ProcessEditPaste

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 533 · prototype

```
bool FEditorModeTools::ProcessEditPaste()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125499)

<a id="sym-1138244"></a>

## FEditorModeTools::GetActionEditDuplicate

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 534 · prototype

```
EEditAction::Type FEditorModeTools::GetActionEditDuplicate()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125501)

<a id="sym-1138245"></a>

## FEditorModeTools::GetActionEditDelete

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 535 · prototype

```
EEditAction::Type FEditorModeTools::GetActionEditDelete()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125505)

<a id="sym-1138246"></a>

## FEditorModeTools::GetActionEditCut

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 536 · prototype

```
EEditAction::Type FEditorModeTools::GetActionEditCut()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125507)

<a id="sym-1138247"></a>

## FEditorModeTools::GetActionEditCopy

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 537 · prototype

```
EEditAction::Type FEditorModeTools::GetActionEditCopy()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125509)

<a id="sym-1138248"></a>

## FEditorModeTools::GetActionEditPaste

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 538 · prototype

```
EEditAction::Type FEditorModeTools::GetActionEditPaste()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125511)

<a id="sym-1138249"></a>

## FEditorModeTools::GetActionDragDuplicate

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 539 · prototype

```
EEditAction::Type FEditorModeTools::GetActionDragDuplicate()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125503)

<a id="sym-1138250"></a>

## FEditorModeTools::DeactivateOtherVisibleModes

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 542 · prototype

```
void FEditorModeTools::DeactivateOtherVisibleModes(FEditorModeID InMode)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125513)

<a id="sym-1138251"></a>

## FEditorModeTools::IsSnapRotationEnabled

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 543 · prototype

```
bool FEditorModeTools::IsSnapRotationEnabled() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125515)

<a id="sym-1138252"></a>

## FEditorModeTools::SnapRotatorToGridOverride

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 544 · prototype

```
bool FEditorModeTools::SnapRotatorToGridOverride(FRotator & InRotation) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125517)

<a id="sym-1138253"></a>

## FEditorModeTools::ActorsDuplicatedNotify

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 545 · prototype

```
void FEditorModeTools::ActorsDuplicatedNotify(TArray<AActor * > & InPreDuplicateSelection,TArray<AActor * > & InPostDuplicateSelection,const bool bOffsetLocations)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125519)

<a id="sym-1138254"></a>

## FEditorModeTools::ActorMoveNotify

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 546 · prototype

```
void FEditorModeTools::ActorMoveNotify()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125521)

<a id="sym-1138255"></a>

## FEditorModeTools::ActorSelectionChangeNotify

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 547 · prototype

```
void FEditorModeTools::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125523)

<a id="sym-1138256"></a>

## FEditorModeTools::ElementSelectionChangeNotify

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 548 · prototype

```
void FEditorModeTools::ElementSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125525)

<a id="sym-1138257"></a>

## FEditorModeTools::ActorPropChangeNotify

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 549 · prototype

```
void FEditorModeTools::ActorPropChangeNotify()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125527)

<a id="sym-1138258"></a>

## FEditorModeTools::UpdateInternalData

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 550 · prototype

```
void FEditorModeTools::UpdateInternalData()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125529)

<a id="sym-1138259"></a>

## FEditorModeTools::IsOnlyVisibleActiveMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 551 · prototype

```
bool FEditorModeTools::IsOnlyVisibleActiveMode(FEditorModeID InMode) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125531)

<a id="sym-1138260"></a>

## FEditorModeTools::IsOnlyActiveMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 552 · prototype

```
bool FEditorModeTools::IsOnlyActiveMode(FEditorModeID InMode) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125533)

<a id="sym-1138261"></a>

## FEditorModeTools::CanAutoSave

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 560 · prototype

```
bool FEditorModeTools::CanAutoSave() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125665)

Комментарий исходника

```
returns true if all active EdModes are OK with an AutoSave happening now
```

<a id="sym-1138262"></a>

## FEditorModeTools::IsOperationSupportedForCurrentAsset

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 563 · prototype

```
bool FEditorModeTools::IsOperationSupportedForCurrentAsset(EAssetOperation InOperation) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125669)

Комментарий исходника

```
returns true if all active EdModes are OK support operation on current asset
```

<a id="sym-1138263"></a>

## FEditorModeTools::RemoveAllDelegateHandlers

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 565 · prototype

```
void FEditorModeTools::RemoveAllDelegateHandlers()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125550)

<a id="sym-1138264"></a>

## FEditorModeTools::GetInteractiveToolsContext

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 568 · prototype

```
UModeManagerInteractiveToolsContext * FEditorModeTools::GetInteractiveToolsContext() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125671)

Комментарий исходника

```
@return ToolsContext for this Mode Manager
```

<a id="sym-1138265"></a>

## FEditorModeTools::UsesViewportITF

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 571 · prototype

```
bool FEditorModeTools::UsesViewportITF() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125672)

Комментарий исходника

```
Begin New TRS Gizmo interface
```

<a id="sym-1138266"></a>

## FEditorModeTools::SetSupportsViewportITF

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 572 · prototype

```
void FEditorModeTools::SetSupportsViewportITF(bool bIsSupported)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125673)

<a id="sym-1138267"></a>

## FEditorModeTools::SupportsViewportITF

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 573 · prototype

```
bool FEditorModeTools::SupportsViewportITF() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125674)

<a id="sym-1138268"></a>

## FEditorModeTools::GetGizmoStateTarget

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 574 · prototype

```
IGizmoStateTarget * FEditorModeTools::GetGizmoStateTarget()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125675)

<a id="sym-1138269"></a>

## FEditorModeTools::BeginTransform

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 575 · prototype

```
bool FEditorModeTools::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125678)

<a id="sym-1138270"></a>

## FEditorModeTools::EndTransform

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 576 · prototype

```
bool FEditorModeTools::EndTransform(const FGizmoState & InState) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125680)

<a id="sym-1138271"></a>

## FEditorModeTools::OnTransformCanceled

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 577 · prototype

```
bool FEditorModeTools::OnTransformCanceled(const FGizmoState & InState) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125682)

<a id="sym-1138272"></a>

## FEditorModeTools::HasOngoingTransform

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 578 · prototype

```
bool FEditorModeTools::HasOngoingTransform() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125684)

<a id="sym-1138273"></a>

## FEditorModeTools::GetGizmoContext

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 579 · prototype

```
UEditorTransformGizmoContextObject * FEditorModeTools::GetGizmoContext() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125676)

<a id="sym-1138274"></a>

## FEditorModeTools::GetRotationContext

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 580 · prototype

```
const FRotationContext & FEditorModeTools::GetRotationContext() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125677)

<a id="sym-1138275"></a>

## FEditorModeTools::OnWorldCleanup

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 587 · prototype

```
void FEditorModeTools::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125548)

Комментарий исходника

```
Handles the notification when a world is going through GC to clean up any modes pending deactivation.
```

<a id="sym-1138276"></a>

## FEditorModeTools::OnViewportListChanged

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 589 · prototype

```
void FEditorModeTools::OnViewportListChanged()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125549)

<a id="sym-1138277"></a>

## FEditorModeTools::DrawBrackets

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 591 · prototype

```
void FEditorModeTools::DrawBrackets(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125534)

<a id="sym-1138278"></a>

## FEditorModeTools::ForEachEdMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 593 · prototype

```
void FEditorModeTools::ForEachEdMode(TFunctionRef<bool (UEdMode *)> InCalllback) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125536)

<a id="sym-1138279"></a>

## FEditorModeTools::TestAllModes

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 594 · prototype

```
bool FEditorModeTools::TestAllModes(TFunctionRef<bool (UEdMode *)> InCalllback,bool bExpected) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125537)

<a id="sym-1138280"></a>

## FEditorModeTools::ForEachEdMode

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 597 · function

```
void FEditorModeTools::ForEachEdMode(TFunctionRef<bool (InterfaceToCastTo *)> InCallback) const
```

AST · строки 597–608

```
599 Вызывает ForEachEdMode([InCallback](UEdMode* Mode) { if (InterfaceToCastTo* CastedMode = Cast<InterfaceToCastTo>(Mode)) { return InCallback(CastedMode); } return true; })
```

<a id="sym-1138281"></a>

## FEditorModeTools::ForEachEdMode::__anonc590aaa50102

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 600 · function

```
FEditorModeTools::ForEachEdMode::__anonc590aaa50102(UEdMode* Mode)
```

Лямбда AST · строки 600–607

```
599 Захват лямбды — [InCallback]
601 Если (InterfaceToCastTo* CastedMode = Cast<InterfaceToCastTo>(Mode))
603   Возвращает InCallback(CastedMode)
606 Возвращает true
```

<a id="sym-1138282"></a>

## FEditorModeTools::GetCustomCoordinateSystem

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 611 · prototype

```
FMatrix FEditorModeTools::GetCustomCoordinateSystem(TUniqueFunction<void (const TTypedElement<ITypedElementWorldInterface> &,FTransform &)> && InGetTransformFunc) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125569)

Комментарий исходника

```
Returns the custom coordinate matrix using a callback-type request.
```

<a id="sym-1138283"></a>

## FEditorModeTools::ExitAllModesPendingDeactivate

Source/Editor/UnrealEd/Public/EditorModeManager.h, строка 613 · prototype

```
void FEditorModeTools::ExitAllModesPendingDeactivate()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125538)

<a id="sym-1138284"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<FEdMode>,FEditorModeFactoryCallback)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FEdMode>,FEditorModeFactoryCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1138285"></a>

## IEditorModeFactory::~IEditorModeFactory

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 38 · prototype

```
IEditorModeFactory::~IEditorModeFactory()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1138286"></a>

## IEditorModeFactory::OnSelectionChanged

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 46 · function

```
void IEditorModeFactory::OnSelectionChanged(FEditorModeTools & Tools,UObject * ItemUndergoingChange) const
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1138287"></a>

## IEditorModeFactory::GetModeInfo

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 51 · prototype

```
FEditorModeInfo IEditorModeFactory::GetModeInfo() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1138288"></a>

## IEditorModeFactory::CreateMode

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 56 · prototype

```
TSharedRef<FEdMode> IEditorModeFactory::CreateMode() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1138289"></a>

## FEditorModeFactory::FEditorModeFactory

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 62 · prototype

```
FEditorModeFactory::FEditorModeFactory(const FEditorModeInfo & InModeInfo)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125685)

<a id="sym-1138290"></a>

## FEditorModeFactory::FEditorModeFactory

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 63 · prototype

```
FEditorModeFactory::FEditorModeFactory(FEditorModeInfo && InModeInfo)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125686)

<a id="sym-1138291"></a>

## FEditorModeFactory::~FEditorModeFactory

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 64 · prototype

```
FEditorModeFactory::~FEditorModeFactory()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125687)

<a id="sym-1138292"></a>

## FEditorModeFactory::GetModeInfo

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 75 · prototype

```
FEditorModeInfo FEditorModeFactory::GetModeInfo() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125688)

Комментарий исходника

```
Gets the information pertaining to the mode type that this factory creates
```

<a id="sym-1138293"></a>

## FEditorModeFactory::CreateMode

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 77 · prototype

```
TSharedRef<FEdMode> FEditorModeFactory::CreateMode() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125689)

<a id="sym-1138294"></a>

## FEditorModeRegistry::Get

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 93 · prototype

```
FEditorModeRegistry & FEditorModeRegistry::Get()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125692)

Комментарий исходника

```
Singleton access
```

<a id="sym-1138295"></a>

## FEditorModeRegistry::GetSortedModeInfo

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 99 · prototype

```
TArray<FEditorModeInfo> FEditorModeRegistry::GetSortedModeInfo() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125693)

Комментарий исходника

```
Get a list of information for all currently registered modes, sorted by UI priority order
```

<a id="sym-1138296"></a>

## FEditorModeRegistry::GetModeInfo

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 105 · prototype

```
FEditorModeInfo FEditorModeRegistry::GetModeInfo(FEditorModeID ModeID) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125694)

Комментарий исходника

```
Get a currently registered mode information for specified ID
```

<a id="sym-1138297"></a>

## FEditorModeRegistry::RegisterMode

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 112 · prototype

```
void FEditorModeRegistry::RegisterMode(FEditorModeID ModeID,TSharedRef<IEditorModeFactory> Factory)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125696)

Комментарий исходника

```
Registers an editor mode. Typically called from a module's StartupModule() routine.

@param ModeID	ID of the mode to register
```

<a id="sym-1138298"></a>

## FEditorModeRegistry::RegisterMode

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 120 · function

```
void FEditorModeRegistry::RegisterMode(FEditorModeID ModeID,FText Name=FText (),FSlateIcon IconBrush=FSlateIcon (),bool bVisible=false,int32 PriorityOrder=MAX_int32)
```

AST · строки 120–128

```
122 Объявляет — TSharedRef<FEditorModeFactory> Factory = MakeShareable( new FEditorModeFactory(FEditorModeInfo(ModeID, Name, IconBrush, bVisible, PriorityOrder)) );
124 Записывает в Factory->FactoryCallback значение FEditorModeFactoryCallback::CreateStatic([]() -> TSharedRef<FEdMode>{ return MakeShareable(new T); })
127 Вызывает RegisterMode(ModeID, Factory)
```

<a id="sym-1138299"></a>

## FEditorModeRegistry::RegisterMode::__anon6ce03be30102

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 124 · function

```
TSharedRef<FEdMode> FEditorModeRegistry::RegisterMode::__anon6ce03be30102()
```

Лямбда AST · строки 124–126

```
124 Захват лямбды — []
125 Возвращает MakeShareable(new T)
```

<a id="sym-1138300"></a>

## FEditorModeRegistry::UnregisterMode

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 136 · prototype

```
void FEditorModeRegistry::UnregisterMode(FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125697)

Комментарий исходника

```
Unregisters an editor mode. Typically called from a module's ShutdownModule() routine.
Note: will exit the edit mode if it is currently active.

@param ModeID	ID of the mode to unregister
```

<a id="sym-1138301"></a>

## FEditorModeRegistry::OnRegisteredModesChanged

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 142 · prototype

```
FRegisteredModesChangedEvent & FEditorModeRegistry::OnRegisteredModesChanged()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125698)

Комментарий исходника

```
Event that is triggered whenever a mode is registered or unregistered
```

<a id="sym-1138302"></a>

## FEditorModeRegistry::OnModeRegistered

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 148 · prototype

```
FOnModeRegistered & FEditorModeRegistry::OnModeRegistered()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125699)

Комментарий исходника

```
Event that is triggered whenever a mode is registered
```

<a id="sym-1138303"></a>

## FEditorModeRegistry::OnModeUnregistered

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 154 · prototype

```
FOnModeUnregistered & FEditorModeRegistry::OnModeUnregistered()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125700)

Комментарий исходника

```
Event that is triggered whenever a mode is unregistered
```

<a id="sym-1138304"></a>

## FEditorModeRegistry::GetFactoryMap

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 159 · function

```
const FactoryMap & FEditorModeRegistry::GetFactoryMap() const
```

Границы Ctags · строки 159–159

```
159 Возвращает ModeFactories
```

<a id="sym-1138305"></a>

## FEditorModeRegistry::Initialize

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 166 · prototype

```
void FEditorModeRegistry::Initialize()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125690)

Комментарий исходника

```
Initialize this registry
```

<a id="sym-1138306"></a>

## FEditorModeRegistry::Shutdown

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 171 · prototype

```
void FEditorModeRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125691)

Комментарий исходника

```
Shutdown this registry
```

<a id="sym-1138307"></a>

## FEditorModeRegistry::CreateMode

Source/Editor/UnrealEd/Public/EditorModeRegistry.h, строка 176 · prototype

```
TSharedPtr<FEdMode> FEditorModeRegistry::CreateMode(FEditorModeID ModeID,FEditorModeTools & Owner)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125695)

Комментарий исходника

```
Create a new instance of the mode registered under the specified ID
```

<a id="sym-1138308"></a>

## FModeTool::FModeTool

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 53 · prototype

```
FModeTool::FModeTool()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125701)

<a id="sym-1138309"></a>

## FModeTool::~FModeTool

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 54 · prototype

```
FModeTool::~FModeTool()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125702)

<a id="sym-1138310"></a>

## FModeTool::GetName

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 57 · function

```
FString FModeTool::GetName() const
```

Возвращает результат TEXT с аргументами "Default". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает TEXT("Default")
```

<a id="sym-1138311"></a>

## FModeTool::MouseEnter

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 61 · function

```
bool FModeTool::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1138312"></a>

## FModeTool::MouseLeave

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 63 · function

```
bool FModeTool::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1138313"></a>

## FModeTool::MouseMove

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 65 · function

```
bool FModeTool::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1138314"></a>

## FModeTool::ReceivedFocus

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 67 · function

```
bool FModeTool::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1138315"></a>

## FModeTool::LostFocus

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 69 · function

```
bool FModeTool::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1138316"></a>

## FModeTool::CapturedMouseMove

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 81 · function

```
bool FModeTool::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1138317"></a>

## FModeTool::InputAxis

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 87 · function

```
bool FModeTool::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-1138318"></a>

## FModeTool::InputDelta

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 95 · function

```
bool FModeTool::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-1138319"></a>

## FModeTool::InputKey

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 103 · function

```
bool FModeTool::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–106

```
105 Возвращает false
```

<a id="sym-1138320"></a>

## FModeTool::Render

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 108 · prototype

```
void FModeTool::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125704)

<a id="sym-1138321"></a>

## FModeTool::DrawHUD

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 109 · prototype

```
void FModeTool::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125703)

<a id="sym-1138322"></a>

## FModeTool::StartModify

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 112 · function

```
bool FModeTool::StartModify()
```

AST · строки 112–112

```
112 Возвращает 0
```

<a id="sym-1138323"></a>

## FModeTool::EndModify

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 113 · function

```
bool FModeTool::EndModify()
```

AST · строки 113–113

```
113 Возвращает 0
```

<a id="sym-1138324"></a>

## FModeTool::StartTrans

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 117 · function

```
void FModeTool::StartTrans()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1138325"></a>

## FModeTool::EndTrans

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 118 · function

```
void FModeTool::EndTrans()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1138326"></a>

## FModeTool::Tick

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 122 · function

```
void FModeTool::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1138327"></a>

## FModeTool::SelectNone

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 126 · function

```
void FModeTool::SelectNone()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1138328"></a>

## FModeTool::BoxSelect

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 128 · function

```
bool FModeTool::BoxSelect(FBox & InBox,bool InSelect=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–131

```
130 Возвращает false
```

<a id="sym-1138329"></a>

## FModeTool::FrustumSelect

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 134 · function

```
bool FModeTool::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–137

```
136 Возвращает false
```

<a id="sym-1138330"></a>

## FModeTool::GetID

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 140 · function

```
EModeTools FModeTool::GetID() const
```

AST · строки 140–140

```
140 Возвращает ID
```

<a id="sym-1138331"></a>

## FModeTool::UseWidget

Source/Editor/UnrealEd/Public/EditorModeTools.h, строка 143 · function

```
bool FModeTool::UseWidget() const
```

AST · строки 143–143

```
143 Возвращает bUseWidget
```

<a id="sym-1138332"></a>

## FReimportManager::Instance

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 28 · prototype

```
FReimportManager * FReimportManager::Instance()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123961)

Комментарий исходника

```
Singleton function, provides access to the only instance of the class

@return	Singleton instance of the manager
```

<a id="sym-1138333"></a>

## FReimportManager::RegisterHandler

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 35 · prototype

```
void FReimportManager::RegisterHandler(FReimportHandler & InHandler)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123962)

Комментарий исходника

```
Register a reimport handler with the manager

@param	InHandler	Handler to register with the manager
```

<a id="sym-1138334"></a>

## FReimportManager::UnregisterHandler

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 42 · prototype

```
void FReimportManager::UnregisterHandler(FReimportHandler & InHandler)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123963)

Комментарий исходника

```
Unregister a reimport handler from the manager

@param	InHandler	Handler to unregister from the manager
```

<a id="sym-1138335"></a>

## FReimportManager::CanReimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 51 · prototype

```
bool FReimportManager::CanReimport(UObject * Obj,TArray<FString> * ReimportSourceFilenames=nullptr) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123964)

Комментарий исходника

```
Check to see if we have a handler to manage the reimporting of the object

@param	Obj	Object we want to reimport

@return	true if the object is capable of reimportatio
```

<a id="sym-1138336"></a>

## FReimportManager::Reimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 66 · prototype

```
bool FReimportManager::Reimport(UObject * Obj,bool bAskForNewFileIfMissing=false,bool bShowNotification=true,FString PreferredReimportFile=TEXT (""),FReimportHandler * SpecifiedReimportHandler=nullptr,int32 SourceFileIndex=INDEX_NONE,bool bForceNewFile=false,bool bAutomated=false,bool bInForceShowDialog=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123969)

Комментарий исходника

```
Attempt to reimport the specified object from its source by giving registered reimport
handlers a chance to try to reimport the object

@param	Obj	Object to try reimporting
@param	bAskForNewFileIfMissing If the file is missing, open a dialog to ask for a new one
@param	bShowNotification True to show a notification when complete, false otherwise
@param	PreferredReimportFile if not empty, will be use in case the original file is missing and bAskForNewFileIfMissing is set to false
@param	SourceFileIndex		which source file index you want to reimport default is INDEX_NONE(the factory will choose)
@param	bAutomated		True to skip dialog prompts

@return	true if the object was handled by one of the reimport handlers; false otherwise
```

<a id="sym-1138337"></a>

## FReimportManager::ReimportAsync

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 81 · prototype

```
UE::Interchange::FAssetImportResultRef FReimportManager::ReimportAsync(UObject * Obj,bool bAskForNewFileIfMissing=false,bool bShowNotification=true,FString PreferredReimportFile=TEXT (""),FReimportHandler * SpecifiedReimportHandler=nullptr,int32 SourceFileIndex=INDEX_NONE,bool bInForceNewFile=false,bool bAutomated=false,bool bForceShowDialog=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123970)

Комментарий исходника

```
Attempt to reimport the specified object from its source by giving registered reimport
handlers a chance to try to reimport the object

@param	Obj	Object to try reimporting
@param	bAskForNewFileIfMissing If the file is missing, open a dialog to ask for a new one
@param	bShowNotification True to show a notification when complete, false otherwise
@param	PreferredReimportFile if not empty, will be use in case the original file is missing and bAskForNewFileIfMissing is set to false
@param	SourceFileIndex		which source file index you want to reimport default is INDEX_NONE(the factory will choose)
@param	bAutomated		True to skip dialog prompts

@return	FAssetImportResultRef
```

<a id="sym-1138338"></a>

## FReimportManager::ValidateAllSourceFileAndReimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 96 · prototype

```
void FReimportManager::ValidateAllSourceFileAndReimport(TArray<UObject * > & ToImportObjects,bool bShowNotification=true,int32 SourceFileIndex=INDEX_NONE,bool bForceNewFile=false,bool bAutomated=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123974)

Комментарий исходника

```
Attemp to reimport all specified objects. This function will verify that all source file exist and ask the user
to decide on how the system will handle asset with missing source file path.
Choice are:
1. Browse every missing source file path before starting the import process
2. Skip all asset that have a missing source file path
3. Cancel the whole reimport command

* @param	ToImportObjects		Objects to try reimporting
* @param	bShowNotification	True to show a notification when complete, false otherwise
* @param	SourceFileIndex		which source file index you want to reimport default is INDEX_NONE(the factory will chooseP)
* @param	bAutomated			True to skip dialog prompts
```

<a id="sym-1138339"></a>

## FReimportManager::ReimportMultiple

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 111 · prototype

```
bool FReimportManager::ReimportMultiple(TArrayView<UObject * > Objects,bool bAskForNewFileIfMissing=false,bool bShowNotification=true,FString PreferredReimportFile=TEXT (""),FReimportHandler * SpecifiedReimportHandler=nullptr,int32 SourceFileIndex=INDEX_NONE,bool bForceNewFile=false,bool bAutomated=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123980)

Комментарий исходника

```
Attempt to reimport multiple objects from its source by giving registered reimport
handlers a chance to try to reimport the object

@param	Objects	Objects to try reimporting
@param	bAskForNewFileIfMissing If the file is missing, open a dialog to ask for a new one
@param	bShowNotification True to show a notification when complete, false otherwise
@param	PreferredReimportFile if not empty, will be use in case the original file is missing and bAskForNewFileIfMissing is set to false
@param	SourceFileIndex which source file index you want to reimport default is INDEX_NONE(the factory will choose)
@param	bAutomated	True to skip dialog prompts

@return	true if the objects all imported successfully, for more granular success reporting use FReimportManager::Reimport
```

<a id="sym-1138340"></a>

## FReimportManager::UpdateReimportPaths

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 119 · prototype

```
void FReimportManager::UpdateReimportPaths(UObject * Obj,const TArray<FString> & InFilenames)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123965)

Комментарий исходника

```
Update the reimport paths for the specified object

@param	Obj	Object to update
@param	InFilenames The files we want to set to its import paths
```

<a id="sym-1138341"></a>

## FReimportManager::UpdateReimportPath

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 128 · prototype

```
void FReimportManager::UpdateReimportPath(UObject * Obj,const FString & Filename,int32 SourceFileIndex)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123967)

Комментарий исходника

```
Update the reimport paths for the specified object

@param	Obj	Object to update
@param	Filename The files we want to set to its import paths
@param	SourceFileIndex the source file index to set the filename
```

<a id="sym-1138342"></a>

## FReimportManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 135 · prototype

```
FReimportManager::DECLARE_MULTICAST_DELEGATE_OneParam(FPreReimportNotification,UObject *)
```

Явное объявление · строки 135–135

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreReimportNotification,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1138343"></a>

## FReimportManager::OnPreReimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 136 · function

```
FPreReimportNotification & FReimportManager::OnPreReimport()
```

Границы Ctags · строки 136–136

```
136 Возвращает PreReimport
```

<a id="sym-1138344"></a>

## FReimportManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 144 · prototype

```
FReimportManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FPostReimportNotification,UObject *,bool)
```

Явное объявление · строки 144–144

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostReimportNotification,UObject *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1138345"></a>

## FReimportManager::OnPostReimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 145 · function

```
FPostReimportNotification & FReimportManager::OnPostReimport()
```

Границы Ctags · строки 145–145

```
145 Возвращает PostReimport
```

<a id="sym-1138346"></a>

## FReimportManager::GetNewReimportPath

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 148 · prototype

```
void FReimportManager::GetNewReimportPath(UObject * Obj,TArray<FString> & InOutFilenames,int32 SourceFileIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123981)

Комментарий исходника

```
Opens a file dialog to request a new reimport path
```

<a id="sym-1138347"></a>

## FReimportManager::AddReferencedObjects

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 151 · prototype

```
void FReimportManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123976)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1138348"></a>

## FReimportManager::GetReferencerName

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 152 · function

```
FString FReimportManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FReimportManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TEXT("FReimportManager")
```

<a id="sym-1138349"></a>

## FReimportManager::SortHandlersIfNeeded

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 159 · prototype

```
void FReimportManager::SortHandlersIfNeeded()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123977)

Комментарий исходника

```
Sort Reimport handlers by priority if they are unsorted
```

<a id="sym-1138350"></a>

## FReimportManager::OnInterchangePostReimported

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 161 · prototype

```
void FReimportManager::OnInterchangePostReimported(UObject * ReimportAsset) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123979)

<a id="sym-1138351"></a>

## FReimportManager::FReimportManager

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 178 · prototype

```
FReimportManager::FReimportManager()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123983)

Комментарий исходника

```
Constructor
```

<a id="sym-1138352"></a>

## FReimportManager::~FReimportManager

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 181 · prototype

```
FReimportManager::~FReimportManager()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123985)

Комментарий исходника

```
Destructor
```

<a id="sym-1138353"></a>

## FReimportManager::FReimportManager

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 184 · prototype

```
FReimportManager::FReimportManager(const FReimportManager &)
```

Комментарий исходника

```
Copy constructor; intentionally left unimplemented
```

<a id="sym-1138354"></a>

## FReimportManager::operator =

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 187 · prototype

```
FReimportManager & FReimportManager::operator =(const FReimportManager &)
```

Комментарий исходника

```
Assignment operator; intentionally left unimplemented
```

<a id="sym-1138355"></a>

## FReimportHandler::FReimportHandler

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 210 · function

```
FReimportHandler::FReimportHandler()
```

AST · строки 210–210

```
210 Инициализирует — : bAutomatedReimport(false)
210 Вызывает FReimportManager::Instance()->RegisterHandler( *this )
```

<a id="sym-1138356"></a>

## FReimportHandler::~FReimportHandler

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 212 · function

```
FReimportHandler::~FReimportHandler()
```

AST · строки 212–212

```
212 Вызывает FReimportManager::Instance()->UnregisterHandler( *this )
```

<a id="sym-1138357"></a>

## FReimportHandler::CanReimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 222 · prototype

```
bool FReimportHandler::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1138358"></a>

## FReimportHandler::SetReimportPaths

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 230 · prototype

```
void FReimportHandler::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1138359"></a>

## FReimportHandler::SetReimportPaths

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 239 · function

```
void FReimportHandler::SetReimportPaths(UObject * Obj,const FString & NewReimportPath,const int32 SourceIndex)
```

AST · строки 239–244

```
241 Объявляет — TArray<FString> NewReimportPaths;
242 Вызывает NewReimportPaths.Add(NewReimportPath)
243 Вызывает SetReimportPaths(Obj, NewReimportPaths)
```

<a id="sym-1138360"></a>

## FReimportHandler::SetReimportSourceIndex

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 252 · function

```
void FReimportHandler::SetReimportSourceIndex(UObject * Obj,const int32 SourceIndex)
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-1138361"></a>

## FReimportHandler::Reimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 265 · prototype

```
EReimportResult::Type FReimportHandler::Reimport(UObject * Obj)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1138362"></a>

## FReimportHandler::Reimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 277 · function

```
EReimportResult::Type FReimportHandler::Reimport(UObject * Obj,int32 SourceFileIndex)
```

Возвращает результат Reimport с аргументами Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает Reimport(Obj)
```

<a id="sym-1138363"></a>

## FReimportHandler::GetPriority

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 286 · prototype

```
int32 FReimportHandler::GetPriority() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123986)

Комментарий исходника

```
Get the import priority for this handler.
Import handlers with higher priority values will take precedent over lower priorities.
```

<a id="sym-1138364"></a>

## FReimportHandler::GetFactoryObject

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 289 · function

```
TObjectPtr<UObject> * FReimportHandler::GetFactoryObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 289–292

```
291 Возвращает nullptr
```

<a id="sym-1138365"></a>

## FReimportHandler::PostImportCleanUp

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 295 · function

```
void FReimportHandler::PostImportCleanUp()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1138366"></a>

## FReimportHandler::SetPreferredReimportPath

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 300 · function

```
void FReimportHandler::SetPreferredReimportPath(const FString & Path)
```

Выполняет присваивание PreferredReimportPath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–300

```
300 Записывает в PreferredReimportPath значение Path
```

<a id="sym-1138367"></a>

## FReimportHandler::SetAutomatedReimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 303 · function

```
void FReimportHandler::SetAutomatedReimport(const bool InAutomatedReimport)
```

Выполняет присваивание bAutomatedReimport из InAutomatedReimport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в bAutomatedReimport значение InAutomatedReimport
```

<a id="sym-1138368"></a>

## FReimportHandler::IsAutomatedReimport

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 309 · function

```
bool FReimportHandler::IsAutomatedReimport() const
```

AST · строки 309–312

```
311 Возвращает bAutomatedReimport
```

<a id="sym-1138369"></a>

## FReimportHandler::IsInterchangeFactory

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 314 · function

```
bool FReimportHandler::IsInterchangeFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 314–317

```
316 Возвращает false
```

<a id="sym-1138370"></a>

## FReimportHandler::SetForceShowDialog

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 320 · function

```
void FReimportHandler::SetForceShowDialog(const bool InbForceShowDialog)
```

Выполняет присваивание bForceShowDialog из InbForceShowDialog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–323

```
322 Записывает в bForceShowDialog значение InbForceShowDialog
```

<a id="sym-1138371"></a>

## FReimportHandler::IsForceShowDialog

Source/Editor/UnrealEd/Public/EditorReimportHandler.h, строка 326 · function

```
bool FReimportHandler::IsForceShowDialog() const
```

AST · строки 326–329

```
328 Возвращает bForceShowDialog
```

<a id="sym-1138372"></a>

## EditorScriptingHelpers::CheckIfInEditorAndPIE

Source/Editor/UnrealEd/Public/EditorScriptingHelpers.h, строка 12 · prototype

```
bool EditorScriptingHelpers::CheckIfInEditorAndPIE()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125751)

Комментарий исходника

```
Check if the editor is in a valid state to run a command.
```

<a id="sym-1138373"></a>

## EditorScriptingHelpers::HasValidRoot

Source/Editor/UnrealEd/Public/EditorScriptingHelpers.h, строка 17 · prototype

```
bool EditorScriptingHelpers::HasValidRoot(const FString & ObjectPath)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125753)

Комментарий исходника

```
Check if the Path have a valid root
```

<a id="sym-1138374"></a>

## EditorScriptingHelpers::IsAValidPath

Source/Editor/UnrealEd/Public/EditorScriptingHelpers.h, строка 22 · prototype

```
bool EditorScriptingHelpers::IsAValidPath(const FString & Path,const TCHAR * InvalidChar,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125754)

Комментарий исходника

```
Check if the Path is a valid ContentBrowser Path
```

<a id="sym-1138375"></a>

## EditorScriptingHelpers::IsAValidPathForCreateNewAsset

Source/Editor/UnrealEd/Public/EditorScriptingHelpers.h, строка 27 · prototype

```
bool EditorScriptingHelpers::IsAValidPathForCreateNewAsset(const FString & ObjectPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125755)

Комментарий исходника

```
Check if the AssetPath can be used to create a new asset
```

<a id="sym-1138376"></a>

## EditorScriptingHelpers::ConvertAnyPathToLongPackagePath

Source/Editor/UnrealEd/Public/EditorScriptingHelpers.h, строка 33 · prototype

```
FString EditorScriptingHelpers::ConvertAnyPathToLongPackagePath(const FString & AnyPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125752)

Комментарий исходника

```
From "AssetClass'/Game/Folder/MyAsset.MyAsset', "AssetClass /Game/Folder/MyAsset.MyAsset, "/Game/Folder/MyAsset.MyAsset", "/Game/Folder/", "/Game/Folder" "/Game/Folder/MyAsset.MyAsset:InnerAsset.2ndInnerAsset"
and convert to "/Game/Folder"
```

<a id="sym-1138377"></a>

## EditorScriptingHelpers::ConvertAnyPathToObjectPath

Source/Editor/UnrealEd/Public/EditorScriptingHelpers.h, строка 40 · prototype

```
FString EditorScriptingHelpers::ConvertAnyPathToObjectPath(const FString & AssetPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125756)

Комментарий исходника

```
From "AssetClass'/Game/Folder/Package.Asset'", "AssetClass /Game/Folder/Package.Asset", "/Game/Folder/Package.Asset", "/Game/Folder/MyAsset" "/Game/Folder/Package.Asset:InnerAsset.2ndInnerAsset"
and convert to "/Game/Folder/Package.Asset"
@note: Object name is inferred from package name when missing
```

<a id="sym-1138378"></a>

## EditorScriptingHelpers::ConvertAnyPathToSubObjectPath

Source/Editor/UnrealEd/Public/EditorScriptingHelpers.h, строка 47 · prototype

```
FString EditorScriptingHelpers::ConvertAnyPathToSubObjectPath(const FString & AssetPath,FString & OutFailureReason)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125757)

Комментарий исходника

```
From "AssetClass'/Game/Folder/Package.Asset'", "AssetClass /Game/Folder/Package.Asset", "/Game/Folder/Package.Asset", "/Game/Folder/MyAsset" "/Game/Folder/Package.Asset:InnerAsset.2ndInnerAsset"
and convert to "/Game/Folder/Package.Asset" or "/Game/Folder/Package.Asset:InnerAsset"
@note: Object name is inferred from package name when missing
```

<a id="sym-1138379"></a>

## FShowFlagData::FShowFlagData

Source/Editor/UnrealEd/Public/EditorShowFlags.h, строка 38 · prototype

```
FShowFlagData::FShowFlagData(const FString & InName,const FText & InDisplayName,const uint32 InEngineShowFlagIndex,EShowFlagGroup InGroup=SFG_Normal)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125940)

Комментарий исходника

```
FShowFlagData constructor with no chord associated

@param InName				The non-localized flag name string
@param InDisplayName			The localized display name for the flag
@param InEngineShowFlagIndex	Index on this flag in the array of flags in FEngineShowFlags
@param InGroup				The group that the flag belongs to (default: SFG_Normal)
```

<a id="sym-1138380"></a>

## FShowFlagData::FShowFlagData

Source/Editor/UnrealEd/Public/EditorShowFlags.h, строка 49 · prototype

```
FShowFlagData::FShowFlagData(const FString & InName,const FText & InDisplayName,const uint32 InEngineShowFlagIndex,EShowFlagGroup InGroup,const FInputChord & InInputChord)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125941)

Комментарий исходника

```
FShowFlagData constructor with no chord associated

@param InName				The non-localized flag name string
@param InDisplayName			The localized display name for the flag
@param InEngineShowFlagIndex	Index on this flag in the array of flags in FEngineShowFlags
@param InGroup				The group that the flag belongs to (default: SFG_Normal)
@param InInputChord			InputChord to be used for the flag
```

<a id="sym-1138381"></a>

## FShowFlagData::IsEnabled

Source/Editor/UnrealEd/Public/EditorShowFlags.h, строка 51 · prototype

```
bool FShowFlagData::IsEnabled(const FLevelEditorViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125942)

<a id="sym-1138382"></a>

## FShowFlagData::ToggleState

Source/Editor/UnrealEd/Public/EditorShowFlags.h, строка 53 · prototype

```
void FShowFlagData::ToggleState(FLevelEditorViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125943)

<a id="sym-1138383"></a>

## GetShowFlagMenuItems

Source/Editor/UnrealEd/Public/EditorShowFlags.h, строка 56 · prototype

```
TArray<FShowFlagData> & GetShowFlagMenuItems()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125944)

<a id="sym-1138384"></a>

## UActorEditorContextEditorState::GetCategoryText

Source/Editor/UnrealEd/Public/EditorState/ActorEditorContextEditorState.h, строка 17 · prototype

```
FText UActorEditorContextEditorState::GetCategoryText() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125953)

Комментарий исходника

```
~ Begin UEditorState Interface
```

<a id="sym-1138385"></a>

## UActorEditorContextEditorState::CaptureState

Source/Editor/UnrealEd/Public/EditorState/ActorEditorContextEditorState.h, строка 20 · prototype

```
FOperationResult UActorEditorContextEditorState::CaptureState()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125954)

<a id="sym-1138386"></a>

## UActorEditorContextEditorState::RestoreState

Source/Editor/UnrealEd/Public/EditorState/ActorEditorContextEditorState.h, строка 21 · prototype

```
FOperationResult UActorEditorContextEditorState::RestoreState() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125955)

<a id="sym-1138387"></a>

## UEditorState::FOperationResult::FOperationResult

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 30 · function

```
UEditorState::FOperationResult::FOperationResult(EResult InResult,const FText & InResultText=FText ())
```

AST · строки 30–34

```
31 Инициализирует — : Result(InResult) , ResultText(InResultText)
33 Пустое тело функции.
```

<a id="sym-1138388"></a>

## UEditorState::FOperationResult::operator ==

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 36 · function

```
bool UEditorState::FOperationResult::operator ==(EResult InResult) const
```

Результат определяет оператор == для левого операнда Result и правого операнда InResult.

AST · строки 36–39

```
38 Возвращает Result == InResult
```

<a id="sym-1138389"></a>

## UEditorState::FOperationResult::operator !=

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 41 · function

```
bool UEditorState::FOperationResult::operator !=(EResult InResult) const
```

Результат определяет оператор == для левого операнда Result и правого операнда InResult.

AST · строки 41–44

```
43 Возвращает Result == InResult
```

<a id="sym-1138390"></a>

## UEditorState::FOperationResult::GetResult

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 46 · function

```
EResult UEditorState::FOperationResult::GetResult() const
```

AST · строки 46–49

```
48 Возвращает Result
```

<a id="sym-1138391"></a>

## UEditorState::FOperationResult::GetResultText

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 51 · function

```
const FText & UEditorState::FOperationResult::GetResultText() const
```

Границы Ctags · строки 51–54

```
53 Возвращает ResultText
```

<a id="sym-1138392"></a>

## UEditorState::GetCategoryText

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 63 · prototype

```
FText UEditorState::GetCategoryText() const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1138393"></a>

## UEditorState::GetDependencies

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 66 · function

```
TArray<TSubclassOf<UEditorState>> UEditorState::GetDependencies() const
```

AST · строки 66–66

```
66 Возвращает {}
```

<a id="sym-1138394"></a>

## UEditorState::CaptureState

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 70 · prototype

```
FOperationResult UEditorState::CaptureState()
```

Явное объявление · строки 70–70

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1138395"></a>

## UEditorState::RestoreState

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 73 · prototype

```
FOperationResult UEditorState::RestoreState() const
```

Явное объявление · строки 73–73

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1138396"></a>

## UEditorState::GetWorld

Source/Editor/UnrealEd/Public/EditorState/EditorState.h, строка 77 · function

```
class:UWorld * UEditorState::GetWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–80

```
79 Возвращает nullptr
```

<a id="sym-1138397"></a>

## FEditorStateCollection::HasState

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 19 · function

```
TEnableIf<TIsDerivedFrom<TEditorStateType,UEditorState>::IsDerived,bool>::Type FEditorStateCollection::HasState() const
```

AST · строки 19–22

```
21 Возвращает GetState(TEditorStateType::StaticClass()) != nullptr
```

<a id="sym-1138398"></a>

## FEditorStateCollection::GetState

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 25 · function

```
TEnableIf<TIsDerivedFrom<TEditorStateType,UEditorState>::IsDerived,const TEditorStateType * >::Type FEditorStateCollection::GetState() const
```

AST · строки 25–29

```
27 Объявляет — const UEditorState* EditorState = GetState(TEditorStateType::StaticClass());
28 Возвращает EditorState ? CastChecked<TEditorStateType>(EditorState) : nullptr
```

<a id="sym-1138399"></a>

## FEditorStateCollection::GetStateChecked

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 32 · function

```
TEnableIf<TIsDerivedFrom<TEditorStateType,UEditorState>::IsDerived,const TEditorStateType &>::Type FEditorStateCollection::GetStateChecked() const
```

AST · строки 32–36

```
34 Объявляет — const UEditorState* EditorState = GetState(TEditorStateType::StaticClass());
35 Возвращает *CastChecked<TEditorStateType>(EditorState)
```

<a id="sym-1138400"></a>

## FEditorStateCollection::ForEachState

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 39 · function

```
void FEditorStateCollection::ForEachState(TFunctionRef<bool (const UEditorState *,bool)> InFunc,const TArray<TSubclassOf<UEditorState>> & InEditorStateTypeFilter={}) const
```

Передаёт управление ForEachState с аргументами this, InFunc, InEditorStateTypeFilter. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ForEachState(this, InFunc, InEditorStateTypeFilter)
```

<a id="sym-1138401"></a>

## FEditorStateCollection::ForEachState

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 45 · function

```
void FEditorStateCollection::ForEachState(TFunctionRef<bool (UEditorState *,bool)> InFunc,const TArray<TSubclassOf<UEditorState>> & InEditorStateTypeFilter={})
```

Передаёт управление ForEachState с аргументами this, InFunc, InEditorStateTypeFilter. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ForEachState(this, InFunc, InEditorStateTypeFilter)
```

<a id="sym-1138402"></a>

## FEditorStateCollection::HasStates

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 50 · function

```
bool FEditorStateCollection::HasStates() const
```

AST · строки 50–53

```
52 Возвращает !States.IsEmpty()
```

<a id="sym-1138403"></a>

## FEditorStateCollection::GetStates

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 55 · function

```
TArray<UEditorState * > FEditorStateCollection::GetStates() const
```

AST · строки 55–58

```
57 Возвращает States
```

<a id="sym-1138404"></a>

## FEditorStateCollection::PostSerialize

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 60 · function

```
void FEditorStateCollection::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 60–69

```
62 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
67 Вызывает EditorStates_DEPRECATED.Reset()
68 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1138405"></a>

## FEditorStateCollection::ForEachState

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 73 · function

```
void FEditorStateCollection::ForEachState(ThisType * Self,FuncType InFunc,const TArray<TSubclassOf<UEditorState>> & InEditorStateTypeFilter={})
```

AST · строки 73–123

```
76 Объявляет — TMap<TSubclassOf<UEditorState>, bool> ProcessedStates;
78 Объявляет — const auto ProcessState = [&ProcessedStates, &InFunc, Self](UEditorState* StateToProcess) { auto ProcessStateImpl = [&ProcessedStates, &InFunc, Self](UEditorState* StateToProcess, auto& ProcessStateRef) -> bool { // Avoid processing dependencies twice bool* bProcessedStateResult = ProcessedStates.Find(StateToProcess->GetClass()); if (!bProcessedStateResult) { bool bProcessedDependenciesSuccessfully = true; // Process the dependencies - Stop if any error is encountered for (TSubclassOf<UEditorState> DependencyType : StateToProcess->GetDependencies()) { UEditorState* DependencyState = Self->GetState(DependencyType); bProcessedDependenciesSuccessfully = DependencyState && ProcessStateRef(DependencyState, ProcessStateRef); if (!bProcessedDependenciesSuccessfully) { break; } } // Process the state itself bool bSuccess = InFunc(StateToProcess, bProcessedDependenciesSuccessfully); ProcessedStates.Add(StateToProcess->GetClass(), bSuccess); return bSuccess; } else { return *bProcessedStateResult; } }; return ProcessStateImpl(StateToProcess, ProcessStateImpl); };
114 Перебор — for (const TObjectPtr<UEditorState>& State : Self->States)
116   Если (!InEditorStateTypeFilter.IsEmpty() && !InEditorStateTypeFilter.Contains(State->GetClass()))
118     Переходит к следующей итерации — continue;
121   Вызывает ProcessState(State.Get())
```

<a id="sym-1138406"></a>

## FEditorStateCollection::ForEachState::__anon2af047e90102

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 79 · function

```
FEditorStateCollection::ForEachState::__anon2af047e90102(UEditorState* StateToProcess)
```

Лямбда AST · строки 79–112

```
78 Захват лямбды — [&ProcessedStates, &InFunc, Self]
80 Объявляет — auto ProcessStateImpl = [&ProcessedStates, &InFunc, Self](UEditorState* StateToProcess, auto& ProcessStateRef) -> bool { // Avoid processing dependencies twice bool* bProcessedStateResult = ProcessedStates.Find(StateToProcess->GetClass()); if (!bProcessedStateResult) { bool bProcessedDependenciesSuccessfully = true; // Process the dependencies - Stop if any error is encountered for (TSubclassOf<UEditorState> DependencyType : StateToProcess->GetDependencies()) { UEditorState* DependencyState = Self->GetState(DependencyType); bProcessedDependenciesSuccessfully = DependencyState && ProcessStateRef(DependencyState, ProcessStateRef); if (!bProcessedDependenciesSuccessfully) { break; } } // Process the state itself bool bSuccess = InFunc(StateToProcess, bProcessedDependenciesSuccessfully); ProcessedStates.Add(StateToProcess->GetClass(), bSuccess); return bSuccess; } else { return *bProcessedStateResult; } };
111 Возвращает ProcessStateImpl(StateToProcess, ProcessStateImpl)
```

<a id="sym-1138407"></a>

## FEditorStateCollection::ForEachState::__anon2af047e90102::__anon2af047e90202

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 81 · function

```
bool FEditorStateCollection::ForEachState::__anon2af047e90102::__anon2af047e90202(UEditorState* StateToProcess, auto& ProcessStateRef)
```

Лямбда AST · строки 81–109

```
80 Захват лямбды — [&ProcessedStates, &InFunc, Self]
83 Объявляет — bool* bProcessedStateResult = ProcessedStates.Find(StateToProcess->GetClass());
84 Если (!bProcessedStateResult)
86   Объявляет — bool bProcessedDependenciesSuccessfully = true;
89   Перебор — for (TSubclassOf<UEditorState> DependencyType : StateToProcess->GetDependencies())
91     Объявляет — UEditorState* DependencyState = Self->GetState(DependencyType);
92     Записывает в bProcessedDependenciesSuccessfully значение DependencyState && ProcessStateRef(DependencyState, ProcessStateRef)
94     Если (!bProcessedDependenciesSuccessfully)
96       Выходит из ближайшего цикла или switch — break;
101   Объявляет — bool bSuccess = InFunc(StateToProcess, bProcessedDependenciesSuccessfully);
102   Вызывает ProcessedStates.Add(StateToProcess->GetClass(), bSuccess)
103   Возвращает bSuccess
105 Иначе
107   Возвращает *bProcessedStateResult
```

<a id="sym-1138408"></a>

## FEditorStateCollection::GetState

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 125 · function

```
UEditorState * FEditorStateCollection::GetState(TSubclassOf<UEditorState> InStateType) const
```

AST · строки 125–132

```
127 Объявляет — const TObjectPtr<UEditorState>* Result = States.FindByPredicate([&InStateType](const TObjectPtr<UEditorState> InEditorState) { return InEditorState && InEditorState->IsA(InStateType); });
131 Возвращает Result ? *Result : nullptr
```

<a id="sym-1138409"></a>

## FEditorStateCollection::GetState::__anon2af047e90302

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 128 · function

```
FEditorStateCollection::GetState::__anon2af047e90302(const TObjectPtr<UEditorState> InEditorState)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [&InStateType]
129 Возвращает InEditorState && InEditorState->IsA(InStateType)
```

<a id="sym-1138410"></a>

## FEditorStateCollection::GetStateChecked

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 134 · function

```
TObjectPtr<UEditorState> & FEditorStateCollection::GetStateChecked(TSubclassOf<UEditorState> InStateType)
```

Границы Ctags · строки 134–142

```
136 Объявляет — TObjectPtr<UEditorState>* Result = States.FindByPredicate([&InStateType](TObjectPtr<UEditorState> InEditorState) { return InEditorState && InEditorState->IsA(InStateType); });
140 Вызывает check(Result)
141 Возвращает *Result
```

<a id="sym-1138411"></a>

## FEditorStateCollection::GetStateChecked::__anon2af047e90402

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 137 · function

```
FEditorStateCollection::GetStateChecked::__anon2af047e90402(TObjectPtr<UEditorState> InEditorState)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [&InStateType]
138 Возвращает InEditorState && InEditorState->IsA(InStateType)
```

<a id="sym-1138412"></a>

## FEditorStateCollectionGCObject::AddReferencedObjects

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 171 · function

```
void FEditorStateCollectionGCObject::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 171–174

```
173 Вызывает Collector.AddPropertyReferences(FEditorStateCollection::StaticStruct(), &EditorStateCollection)
```

<a id="sym-1138413"></a>

## FEditorStateCollectionGCObject::GetReferencerName

Source/Editor/UnrealEd/Public/EditorState/EditorStateCollection.h, строка 176 · function

```
FString FEditorStateCollectionGCObject::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEditorStateCollection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает TEXT("FEditorStateCollection")
```

<a id="sym-1138414"></a>

## UEditorStateSubsystem::Get

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 21 · prototype

```
UEditorStateSubsystem * UEditorStateSubsystem::Get()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125957)

Комментарий исходника

```
Utility method to retrieve the subsystem. Editor must have been initialized before this can be used.
```

<a id="sym-1138415"></a>

## UEditorStateSubsystem::Initialize

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 23 · prototype

```
void UEditorStateSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125958)

<a id="sym-1138416"></a>

## UEditorStateSubsystem::Deinitialize

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 24 · prototype

```
void UEditorStateSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125959)

<a id="sym-1138417"></a>

## UEditorStateSubsystem::RegisterEditorStateType

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 28 · function

```
TEnableIf<TIsDerivedFrom<TEditorStateType,UEditorState>::IsDerived,void>::Type UEditorStateSubsystem::RegisterEditorStateType()
```

AST · строки 28–31

```
30 Вызывает UEditorStateSubsystem::Get()->RegisterEditorStateType(TEditorStateType::StaticClass())
```

<a id="sym-1138418"></a>

## UEditorStateSubsystem::UnregisterEditorStateType

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 35 · function

```
TEnableIf<TIsDerivedFrom<TEditorStateType,UEditorState>::IsDerived,void>::Type UEditorStateSubsystem::UnregisterEditorStateType()
```

AST · строки 35–38

```
37 Вызывает UEditorStateSubsystem::Get()->UnregisterEditorStateType(TEditorStateType::StaticClass())
```

<a id="sym-1138419"></a>

## UEditorStateSubsystem::CaptureEditorState

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 45 · prototype

```
void UEditorStateSubsystem::CaptureEditorState(FEditorStateCollection & OutState,UObject * InStateOuter)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125963)

Комментарий исходника

```
Captures the state of the editor using all the registered EditorState subclasses.
@param OutState		Collection of states that will be populated with state data.
@param InStateOuter	Outer to use for the UEditorState objects that may be created by this method.
```

<a id="sym-1138420"></a>

## UEditorStateSubsystem::CaptureEditorState

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 52 · prototype

```
void UEditorStateSubsystem::CaptureEditorState(FEditorStateCollection & OutState,const TArray<TSubclassOf<UEditorState>> & InEditorStateTypeFilter,UObject * InStateOuter)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125964)

Комментарий исходника

```
Captures the state of the editor using all the registered EditorState subclasses.
@param OutState		Collection of states that will be populated with state data.
@param InStateOuter	Outer to use for the UEditorState objects that may be created by this method.
```

<a id="sym-1138421"></a>

## UEditorStateSubsystem::RestoreEditorState

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 58 · prototype

```
void UEditorStateSubsystem::RestoreEditorState(const FEditorStateCollection & InState)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125966)

Комментарий исходника

```
Restore the state of the editor using a state collection previously captured with CaptureEditorState().
@param InState		Collection of states to restore.
```

<a id="sym-1138422"></a>

## UEditorStateSubsystem::RestoreEditorState

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 64 · prototype

```
void UEditorStateSubsystem::RestoreEditorState(const FEditorStateCollection & InState,const TArray<TSubclassOf<UEditorState>> & InEditorStateTypeFilter)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125967)

Комментарий исходника

```
Restore the state of the editor using a state collection previously captured with CaptureEditorState().
@param InState		Collection of states to restore.
```

<a id="sym-1138423"></a>

## UEditorStateSubsystem::IsRestoringEditorState

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 69 · prototype

```
bool UEditorStateSubsystem::IsRestoringEditorState() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125969)

Комментарий исходника

```
Returns true if the subsystem is currently restoring an editor state.
```

<a id="sym-1138424"></a>

## UEditorStateSubsystem::RegisterEditorStateType

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 72 · prototype

```
void UEditorStateSubsystem::RegisterEditorStateType(TSubclassOf<UEditorState> InEditorStateType)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125960)

<a id="sym-1138425"></a>

## UEditorStateSubsystem::UnregisterEditorStateType

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 73 · prototype

```
void UEditorStateSubsystem::UnregisterEditorStateType(TSubclassOf<UEditorState> InEditorStateType)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125961)

<a id="sym-1138426"></a>

## UEditorStateSubsystem::OutputOperationResult

Source/Editor/UnrealEd/Public/EditorState/EditorStateSubsystem.h, строка 75 · prototype

```
void UEditorStateSubsystem::OutputOperationResult(const UEditorState * InState,bool bRestore,const UEditorState::FOperationResult & InOperationResult) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125962)

<a id="sym-1138427"></a>

## UWorldEditorState::GetStateWorld

Source/Editor/UnrealEd/Public/EditorState/WorldEditorState.h, строка 15 · prototype

```
TSoftObjectPtr<UWorld> UWorldEditorState::GetStateWorld() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125972)

<a id="sym-1138428"></a>

## UWorldEditorState::GetCategoryText

Source/Editor/UnrealEd/Public/EditorState/WorldEditorState.h, строка 18 · prototype

```
FText UWorldEditorState::GetCategoryText() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125971)

Комментарий исходника

```
~ Begin UEditorState Interface
```

<a id="sym-1138429"></a>

## UWorldEditorState::CaptureState

Source/Editor/UnrealEd/Public/EditorState/WorldEditorState.h, строка 20 · prototype

```
FOperationResult UWorldEditorState::CaptureState()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125973)

<a id="sym-1138430"></a>

## UWorldEditorState::RestoreState

Source/Editor/UnrealEd/Public/EditorState/WorldEditorState.h, строка 21 · prototype

```
FOperationResult UWorldEditorState::RestoreState() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125974)

<a id="sym-1138431"></a>

## UWorldDependantEditorState::GetStateWorld

Source/Editor/UnrealEd/Public/EditorState/WorldEditorState.h, строка 35 · prototype

```
UWorld * UWorldDependantEditorState::GetStateWorld() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125976)

<a id="sym-1138432"></a>

## UWorldDependantEditorState::GetDependencies

Source/Editor/UnrealEd/Public/EditorState/WorldEditorState.h, строка 39 · prototype

```
TArray<TSubclassOf<UEditorState>> UWorldDependantEditorState::GetDependencies() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125977)

Комментарий исходника

```
~ Begin UEditorState Interface
```

<a id="sym-1138433"></a>

## FEditorUndoClient::~FEditorUndoClient

Source/Editor/UnrealEd/Public/EditorUndoClient.h, строка 21 · prototype

```
FEditorUndoClient::~FEditorUndoClient()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126063)

Комментарий исходника

```
Always unregister for undo on destruction, just in case.
```

<a id="sym-1138434"></a>

## FEditorUndoClient::MatchesContext

Source/Editor/UnrealEd/Public/EditorUndoClient.h, строка 32 · function

```
bool FEditorUndoClient::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1138435"></a>

## FEditorUndoClient::PostUndo

Source/Editor/UnrealEd/Public/EditorUndoClient.h, строка 38 · function

```
void FEditorUndoClient::PostUndo(bool bSuccess)
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1138436"></a>

## FEditorUndoClient::PostRedo

Source/Editor/UnrealEd/Public/EditorUndoClient.h, строка 44 · function

```
void FEditorUndoClient::PostRedo(bool bSuccess)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1138437"></a>

## FEditorUndoClient::GetTransactionContext

Source/Editor/UnrealEd/Public/EditorUndoClient.h, строка 47 · function

```
FString FEditorUndoClient::GetTransactionContext() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FString()
```

<a id="sym-1138438"></a>

## FSelfRegisteringEditorUndoClient::FSelfRegisteringEditorUndoClient

Source/Editor/UnrealEd/Public/EditorUndoClient.h, строка 55 · prototype

```
FSelfRegisteringEditorUndoClient::FSelfRegisteringEditorUndoClient()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126064)

Комментарий исходника

```
Register in constructor
```

<a id="sym-1138439"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FViewportStateGetter)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FViewportStateGetter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1138440"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 54 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorViewport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1138441"></a>

## FViewportNavigationCommands::FViewportNavigationCommands

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 76 · prototype

```
FViewportNavigationCommands::FViewportNavigationCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1138442"></a>

## FViewportNavigationCommands::RegisterCommands

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 81 · prototype

```
void FViewportNavigationCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126374)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1138443"></a>

## FPrioritizedInputChord::FPrioritizedInputChord

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 112 · function

```
FPrioritizedInputChord::FPrioritizedInputChord(const int32 InPriority,const FName InName,const EModifierKey::Type InModifierKeyFlags,const FKey InKey=EKeys::Invalid)
```

AST · строки 112–116

```
113 Инициализирует — : InputChord(InModifierKeyFlags, InKey) , Name(InName) , Priority(InPriority)
116 Пустое тело функции.
```

<a id="sym-1138444"></a>

## FInputEventState::FInputEventState

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 126 · function

```
FInputEventState::FInputEventState(FViewport * InViewport,FKey InKey,EInputEvent InInputEvent)
```

AST · строки 126–130

```
127 Инициализирует — : Viewport( InViewport ) , Key( InKey ) , InputEvent( InInputEvent )
130 Пустое тело функции.
```

<a id="sym-1138445"></a>

## FInputEventState::GetViewport

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 132 · function

```
FViewport * FInputEventState::GetViewport() const
```

AST · строки 132–132

```
132 Возвращает Viewport
```

<a id="sym-1138446"></a>

## FInputEventState::GetInputEvent

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 133 · function

```
EInputEvent FInputEventState::GetInputEvent() const
```

AST · строки 133–133

```
133 Возвращает InputEvent
```

<a id="sym-1138447"></a>

## FInputEventState::GetKey

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 134 · function

```
FKey FInputEventState::GetKey() const
```

AST · строки 134–134

```
134 Возвращает Key
```

<a id="sym-1138448"></a>

## FInputEventState::IsCtrlButtonEvent

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 137 · function

```
bool FInputEventState::IsCtrlButtonEvent() const
```

AST · строки 137–137

```
137 Возвращает (Key == EKeys::LeftControl || Key == EKeys::RightControl)
```

<a id="sym-1138449"></a>

## FInputEventState::IsShiftButtonEvent

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 138 · function

```
bool FInputEventState::IsShiftButtonEvent() const
```

AST · строки 138–138

```
138 Возвращает (Key == EKeys::LeftShift || Key == EKeys::RightShift)
```

<a id="sym-1138450"></a>

## FInputEventState::IsAltButtonEvent

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 139 · function

```
bool FInputEventState::IsAltButtonEvent() const
```

AST · строки 139–139

```
139 Возвращает (Key == EKeys::LeftAlt || Key == EKeys::RightAlt)
```

<a id="sym-1138451"></a>

## FInputEventState::IsCommandButtonEvent

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 140 · function

```
bool FInputEventState::IsCommandButtonEvent() const
```

AST · строки 140–140

```
140 Возвращает (Key == EKeys::LeftCommand || Key == EKeys::RightCommand)
```

<a id="sym-1138452"></a>

## FInputEventState::IsLeftMouseButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 142 · function

```
bool FInputEventState::IsLeftMouseButtonPressed() const
```

Возвращает результат IsButtonPressed с аргументами  EKeys::LeftMouseButton . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает IsButtonPressed( EKeys::LeftMouseButton )
```

<a id="sym-1138453"></a>

## FInputEventState::IsMiddleMouseButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 143 · function

```
bool FInputEventState::IsMiddleMouseButtonPressed() const
```

Возвращает результат IsButtonPressed с аргументами  EKeys::MiddleMouseButton . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает IsButtonPressed( EKeys::MiddleMouseButton )
```

<a id="sym-1138454"></a>

## FInputEventState::IsRightMouseButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 144 · function

```
bool FInputEventState::IsRightMouseButtonPressed() const
```

Возвращает результат IsButtonPressed с аргументами  EKeys::RightMouseButton . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает IsButtonPressed( EKeys::RightMouseButton )
```

<a id="sym-1138455"></a>

## FInputEventState::IsMouseButtonEvent

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 146 · function

```
bool FInputEventState::IsMouseButtonEvent() const
```

AST · строки 146–146

```
146 Возвращает (Key == EKeys::LeftMouseButton || Key == EKeys::MiddleMouseButton || Key == EKeys::RightMouseButton)
```

<a id="sym-1138456"></a>

## FInputEventState::IsButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 147 · function

```
bool FInputEventState::IsButtonPressed(FKey InKey) const
```

Возвращает результат Viewport->KeyState с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает Viewport->KeyState(InKey)
```

<a id="sym-1138457"></a>

## FInputEventState::IsAnyMouseButtonDown

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 148 · function

```
bool FInputEventState::IsAnyMouseButtonDown() const
```

AST · строки 148–148

```
148 Возвращает IsButtonPressed(EKeys::LeftMouseButton) || IsButtonPressed(EKeys::MiddleMouseButton) || IsButtonPressed(EKeys::RightMouseButton)
```

<a id="sym-1138458"></a>

## FInputEventState::IsAltButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 151 · function

```
bool FInputEventState::IsAltButtonPressed() const
```

AST · строки 151–151

```
151 Возвращает !( IsAltButtonEvent() && InputEvent == IE_Released ) && ( IsButtonPressed( EKeys::LeftAlt ) || IsButtonPressed( EKeys::RightAlt ) )
```

<a id="sym-1138459"></a>

## FInputEventState::IsShiftButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 152 · function

```
bool FInputEventState::IsShiftButtonPressed() const
```

AST · строки 152–152

```
152 Возвращает !( IsShiftButtonEvent() && InputEvent == IE_Released ) && ( IsButtonPressed( EKeys::LeftShift ) || IsButtonPressed( EKeys::RightShift ) )
```

<a id="sym-1138460"></a>

## FInputEventState::IsCtrlButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 153 · function

```
bool FInputEventState::IsCtrlButtonPressed() const
```

AST · строки 153–153

```
153 Возвращает !( IsCtrlButtonEvent() && InputEvent == IE_Released ) && ( IsButtonPressed( EKeys::LeftControl ) || IsButtonPressed( EKeys::RightControl ) )
```

<a id="sym-1138461"></a>

## FInputEventState::IsCommandButtonPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 154 · function

```
bool FInputEventState::IsCommandButtonPressed() const
```

AST · строки 154–154

```
154 Возвращает !(IsCommandButtonEvent() && InputEvent == IE_Released) && (IsButtonPressed( EKeys::LeftCommand ) || IsButtonPressed( EKeys::RightCommand ) )
```

<a id="sym-1138462"></a>

## FInputEventState::IsSpaceBarPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 155 · function

```
bool FInputEventState::IsSpaceBarPressed() const
```

Возвращает результат IsButtonPressed с аргументами  EKeys::SpaceBar . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает IsButtonPressed( EKeys::SpaceBar )
```

<a id="sym-1138463"></a>

## FViewportCursorLocation::FViewportCursorLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 174 · prototype

```
FViewportCursorLocation::FViewportCursorLocation(const FSceneView * View,FEditorViewportClient * InViewportClient,int32 X,int32 Y,const bool bInClampToBounds=true)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126071)

<a id="sym-1138464"></a>

## FViewportCursorLocation::~FViewportCursorLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 175 · prototype

```
FViewportCursorLocation::~FViewportCursorLocation()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126072)

<a id="sym-1138465"></a>

## FViewportCursorLocation::GetOrigin

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 177 · function

```
const FVector & FViewportCursorLocation::GetOrigin() const
```

Границы Ctags · строки 177–177

```
177 Возвращает Origin
```

<a id="sym-1138466"></a>

## FViewportCursorLocation::GetDirection

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 178 · function

```
const FVector & FViewportCursorLocation::GetDirection() const
```

Границы Ctags · строки 178–178

```
178 Возвращает Direction
```

<a id="sym-1138467"></a>

## FViewportCursorLocation::GetCursorPos

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 179 · function

```
const FIntPoint & FViewportCursorLocation::GetCursorPos() const
```

Границы Ctags · строки 179–179

```
179 Возвращает CursorPos
```

<a id="sym-1138468"></a>

## FViewportCursorLocation::GetViewportType

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 180 · prototype

```
ELevelViewportType FViewportCursorLocation::GetViewportType() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126073)

<a id="sym-1138469"></a>

## FViewportCursorLocation::GetViewportClient

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 181 · function

```
FEditorViewportClient * FViewportCursorLocation::GetViewportClient() const
```

AST · строки 181–181

```
181 Возвращает ViewportClient
```

<a id="sym-1138470"></a>

## FViewportClick::FViewportClick

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 193 · prototype

```
FViewportClick::FViewportClick(const FSceneView * View,FEditorViewportClient * ViewportClient,FKey InKey,EInputEvent InEvent,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126074)

<a id="sym-1138471"></a>

## FViewportClick::~FViewportClick

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 194 · prototype

```
FViewportClick::~FViewportClick()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126075)

<a id="sym-1138472"></a>

## FViewportClick::GetClickPos

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 197 · function

```
const FIntPoint & FViewportClick::GetClickPos() const
```

Возвращает результат GetCursorPos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 197–197

```
197 Возвращает GetCursorPos()
```

<a id="sym-1138473"></a>

## FViewportClick::GetKey

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 198 · function

```
const FKey & FViewportClick::GetKey() const
```

Границы Ctags · строки 198–198

```
198 Возвращает Key
```

<a id="sym-1138474"></a>

## FViewportClick::GetEvent

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 199 · function

```
EInputEvent FViewportClick::GetEvent() const
```

AST · строки 199–199

```
199 Возвращает Event
```

<a id="sym-1138475"></a>

## FViewportClick::IsControlDown

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 201 · function

```
bool FViewportClick::IsControlDown() const
```

AST · строки 201–201

```
201 Возвращает ControlDown
```

<a id="sym-1138476"></a>

## FViewportClick::IsShiftDown

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 202 · function

```
bool FViewportClick::IsShiftDown() const
```

AST · строки 202–202

```
202 Возвращает ShiftDown
```

<a id="sym-1138477"></a>

## FViewportClick::IsAltDown

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 203 · function

```
bool FViewportClick::IsAltDown() const
```

AST · строки 203–203

```
203 Возвращает AltDown
```

<a id="sym-1138478"></a>

## FDropQuery::FDropQuery

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 216 · function

```
FDropQuery::FDropQuery()
```

AST · строки 216–218

```
217 Инициализирует — : bCanDrop(false)
218 Пустое тело функции.
```

<a id="sym-1138479"></a>

## FViewportCameraTransform::FViewportCameraTransform

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 234 · prototype

```
FViewportCameraTransform::FViewportCameraTransform()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126076)

<a id="sym-1138480"></a>

## FViewportCameraTransform::SetLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 237 · prototype

```
void FViewportCameraTransform::SetLocation(const FVector & Position)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126077)

Комментарий исходника

```
Sets the transform's location
```

<a id="sym-1138481"></a>

## FViewportCameraTransform::SetRotation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 240 · function

```
void FViewportCameraTransform::SetRotation(const FRotator & Rotation)
```

Выполняет присваивание ViewRotation из Rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в ViewRotation значение Rotation
```

<a id="sym-1138482"></a>

## FViewportCameraTransform::SetLookAt

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 246 · function

```
void FViewportCameraTransform::SetLookAt(const FVector & InLookAt)
```

Выполняет присваивание LookAt из InLookAt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в LookAt значение InLookAt
```

<a id="sym-1138483"></a>

## FViewportCameraTransform::SetOrthoZoom

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 252 · function

```
void FViewportCameraTransform::SetOrthoZoom(float InOrthoZoom)
```

AST · строки 252–256

```
254 Вызывает ensure(InOrthoZoom >= MIN_ORTHOZOOM && InOrthoZoom <= MAX_ORTHOZOOM)
255 Записывает в OrthoZoom значение InOrthoZoom
```

<a id="sym-1138484"></a>

## FViewportCameraTransform::SetMaxLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 258 · function

```
void FViewportCameraTransform::SetMaxLocation(double InMaxLocation)
```

Выполняет присваивание MaxLocation из InMaxLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в MaxLocation значение InMaxLocation
```

<a id="sym-1138485"></a>

## FViewportCameraTransform::IsPlaying

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 264 · prototype

```
bool FViewportCameraTransform::IsPlaying()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126081)

Комментарий исходника

```
Check if transition curve is playing.
```

<a id="sym-1138486"></a>

## FViewportCameraTransform::GetLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 267 · function

```
const FVector & FViewportCameraTransform::GetLocation() const
```

Границы Ctags · строки 267–267

```
267 Возвращает ViewLocation
```

<a id="sym-1138487"></a>

## FViewportCameraTransform::GetRotation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 270 · function

```
const FRotator & FViewportCameraTransform::GetRotation() const
```

Границы Ctags · строки 270–270

```
270 Возвращает ViewRotation
```

<a id="sym-1138488"></a>

## FViewportCameraTransform::GetLookAt

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 273 · function

```
const FVector & FViewportCameraTransform::GetLookAt() const
```

Границы Ctags · строки 273–273

```
273 Возвращает LookAt
```

<a id="sym-1138489"></a>

## FViewportCameraTransform::GetOrthoZoom

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 276 · function

```
float FViewportCameraTransform::GetOrthoZoom() const
```

AST · строки 276–276

```
276 Возвращает OrthoZoom
```

<a id="sym-1138490"></a>

## FViewportCameraTransform::TransitionToLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 284 · prototype

```
void FViewportCameraTransform::TransitionToLocation(const FVector & InDesiredLocation,TWeakPtr<SWidget> EditorViewportWidget,bool bInstant)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126078)

Комментарий исходника

```
Animates from the current location to the desired location

@param InDesiredLocation	The location to transition to
@param bInstant			If the desired location should be set instantly rather than transitioned to over time
```

<a id="sym-1138491"></a>

## FViewportCameraTransform::UpdateTransition

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 291 · prototype

```
bool FViewportCameraTransform::UpdateTransition()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126079)

Комментарий исходника

```
Updates any current location transitions

@return true if there is currently a transition
```

<a id="sym-1138492"></a>

## FViewportCameraTransform::ComputeOrbitMatrix

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 296 · prototype

```
FMatrix FViewportCameraTransform::ComputeOrbitMatrix() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126080)

Комментарий исходника

```
Computes a matrix to use for viewport location and rotation when orbiting
```

<a id="sym-1138493"></a>

## FEditorViewportViewModifierParams::AddPostProcessBlend

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 327 · function

```
void FEditorViewportViewModifierParams::AddPostProcessBlend(const FPostProcessSettings & Settings,float Weight)
```

AST · строки 327–332

```
329 Вызывает check(PostProcessSettings.Num() == PostProcessBlendWeights.Num())
330 Вызывает PostProcessSettings.Add(Settings)
331 Вызывает PostProcessBlendWeights.Add(Weight)
```

<a id="sym-1138494"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 342 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FEditorViewportViewModifierDelegate,FEditorViewportViewModifierParams &)
```

Явное объявление · строки 342–342

```
Объявляет многоадресный делегат. Аргументы объявления — (FEditorViewportViewModifierDelegate,FEditorViewportViewModifierParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1138495"></a>

## FEditorViewportClient::FEditorViewportClient

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 350 · prototype

```
FEditorViewportClient::FEditorViewportClient(FEditorModeTools * InModeTools,FPreviewScene * InPreviewScene=nullptr,const TWeakPtr<SEditorViewport> & InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126092)

<a id="sym-1138496"></a>

## FEditorViewportClient::~FEditorViewportClient

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 352 · prototype

```
FEditorViewportClient::~FEditorViewportClient()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126093)

<a id="sym-1138497"></a>

## FEditorViewportClient::FEditorViewportClient

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 355 · prototype

```
FEditorViewportClient::FEditorViewportClient(const FEditorViewportClient &)
```

Явное объявление · строки 355–355

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1138498"></a>

## FEditorViewportClient::operator =

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 356 · prototype

```
FEditorViewportClient & FEditorViewportClient::operator =(const FEditorViewportClient &)
```

Явное объявление · строки 356–356

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1138499"></a>

## FEditorViewportClient::GetPreviewScene

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 363 · function

```
FPreviewScene * FEditorViewportClient::GetPreviewScene()
```

AST · строки 363–366

```
365 Возвращает PreviewScene
```

<a id="sym-1138500"></a>

## FEditorViewportClient::AddRealtimeOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 375 · prototype

```
void FEditorViewportClient::AddRealtimeOverride(bool bShouldBeRealtime,FText SystemDisplayName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126096)

Комментарий исходника

```
Overrides the realtime state of this viewport until RemoveViewportsRealtimeOverride is called.
The state of this override is not preserved between editor sessions. 

@param bShouldBeRealtime	If true, this viewport will be realtime, if false this viewport will not be realtime
@param SystemDisplayName	This display name of whatever system is overriding realtime. This name is displayed to users in the viewport options menu
```

<a id="sym-1138501"></a>

## FEditorViewportClient::HasRealtimeOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 380 · prototype

```
bool FEditorViewportClient::HasRealtimeOverride(FText SystemDisplayName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126097)

Комментарий исходника

```
Returns whether there's a realtime override registered with the given system name.
```

<a id="sym-1138502"></a>

## FEditorViewportClient::RemoveRealtimeOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 389 · prototype

```
bool FEditorViewportClient::RemoveRealtimeOverride(FText SystemDisplayName,bool bCheckMissingOverride=true)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126098)

Комментарий исходника

```
Removes the most recent realtime override registered with the given system name.

@param SystemDisplayName	The display name of the override to be removed.
@param bCheckMissingOverride Whether to assert if no matching realtime override was found. Should be `false` if users can operate within the viewport between enable/disable calls as they can remove overrides.
@return Whether any matching realtime override was found.
```

<a id="sym-1138503"></a>

## FEditorViewportClient::PopRealtimeOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 397 · prototype

```
bool FEditorViewportClient::PopRealtimeOverride()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126099)

Комментарий исходника

```
Removes the last added realtime override.
WARNING: it's recommended to use RemoveRealtimeOverride to prevent removing an override that belongs to another systems than yours.

@return   Whether there was any realtime override to be popped.
```

<a id="sym-1138504"></a>

## FEditorViewportClient::ToggleRealtime

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 405 · prototype

```
bool FEditorViewportClient::ToggleRealtime()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126100)

Комментарий исходника

```
Toggles whether or not the viewport updates in realtime and returns the updated state.
Note: This value is saved between editor sessions so it should not be used for temporary states.  For that see SetRealtimeOverride

@return		The current state of the realtime flag.
```

<a id="sym-1138505"></a>

## FEditorViewportClient::SetRealtime

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 411 · prototype

```
void FEditorViewportClient::SetRealtime(bool bInRealtime)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126101)

Комментарий исходника

```
Sets whether or not the viewport updates in realtime.
Note: This value is saved between editor sessions so it should not be used for temporary states.  For that see SetRealtimeOverride
```

<a id="sym-1138506"></a>

## FEditorViewportClient::IsRealtime

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 414 · function

```
bool FEditorViewportClient::IsRealtime() const
```

AST · строки 414–417

```
416 Возвращает (RealtimeOverrides.Num() > 0 ? RealtimeOverrides.Last().bIsRealtime : bIsRealtime) || GFrameCounter < RealTimeUntilFrameNumber
```

<a id="sym-1138507"></a>

## FEditorViewportClient::RequestRealTimeFrames

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 425 · function

```
void FEditorViewportClient::RequestRealTimeFrames(uint64 NumRealTimeFrames=1)
```

AST · строки 425–428

```
427 Записывает в RealTimeUntilFrameNumber значение FMath::Max(GFrameCounter + NumRealTimeFrames, RealTimeUntilFrameNumber)
```

<a id="sym-1138508"></a>

## FEditorViewportClient::SaveRealtimeStateToConfig

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 433 · prototype

```
void FEditorViewportClient::SaveRealtimeStateToConfig(bool & ConfigVar) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126106)

Комментарий исходника

```
Saves the realtime state to a config location.  Does not save any temp overrides
```

<a id="sym-1138509"></a>

## FEditorViewportClient::IsRealtimeOverrideSet

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 438 · function

```
bool FEditorViewportClient::IsRealtimeOverrideSet() const
```

AST · строки 438–438

```
438 Возвращает RealtimeOverrides.Num() > 0
```

<a id="sym-1138510"></a>

## FEditorViewportClient::DoRealtimeAndOverridesMatch

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 443 · prototype

```
bool FEditorViewportClient::DoRealtimeAndOverridesMatch(bool bInValue) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126102)

Комментарий исходника

```
@return true if the underlying realtime mode and the last override (if any) match the given value.
```

<a id="sym-1138511"></a>

## FEditorViewportClient::GetRealtimeOverrideMessage

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 448 · prototype

```
FText FEditorViewportClient::GetRealtimeOverrideMessage() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126103)

Комментарий исходника

```
@return  If an override is set this returns the message indicating what set it
```

<a id="sym-1138512"></a>

## FEditorViewportClient::SetRealtime

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 451 · prototype

```
void FEditorViewportClient::SetRealtime(bool bInRealtime,bool bStoreCurrentValue)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126104)

<a id="sym-1138513"></a>

## FEditorViewportClient::RestoreRealtime

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 458 · prototype

```
void FEditorViewportClient::RestoreRealtime(const bool bAllowDisable=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126105)

Комментарий исходника

```
Restores realtime setting to stored value. This will only enable realtime and 
never disable it (unless bAllowDisable is true)
```

<a id="sym-1138514"></a>

## FEditorViewportClient::SetCameraSetup

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 461 · prototype

```
void FEditorViewportClient::SetCameraSetup(const FVector & LocationForOrbiting,const FRotator & InOrbitRotation,const FVector & InOrbitZoom,const FVector & InOrbitLookAt,const FVector & InViewLocation,const FRotator & InViewRotation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126257)

Комментарий исходника

```
this set ups camera for both orbit and non orbit control
```

<a id="sym-1138515"></a>

## FEditorViewportClient::SetCameraLock

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 464 · prototype

```
void FEditorViewportClient::SetCameraLock()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126306)

Комментарий исходника

```
Callback for toggling the camera lock flag.
```

<a id="sym-1138516"></a>

## FEditorViewportClient::IsCameraLocked

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 467 · prototype

```
bool FEditorViewportClient::IsCameraLocked() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126307)

Комментарий исходника

```
Callback for checking the camera lock flag.
```

<a id="sym-1138517"></a>

## FEditorViewportClient::SetShowGrid

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 470 · prototype

```
void FEditorViewportClient::SetShowGrid()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126308)

Комментарий исходника

```
Callback for toggling the grid show flag.
```

<a id="sym-1138518"></a>

## FEditorViewportClient::IsSetShowGridChecked

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 473 · prototype

```
bool FEditorViewportClient::IsSetShowGridChecked() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126309)

Комментарий исходника

```
Callback for checking the grid show flag.
```

<a id="sym-1138519"></a>

## FEditorViewportClient::SetShowBounds

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 476 · prototype

```
void FEditorViewportClient::SetShowBounds(bool bShow)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126310)

Комментарий исходника

```
Sets the show bounds flag
```

<a id="sym-1138520"></a>

## FEditorViewportClient::ToggleShowBounds

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 479 · prototype

```
void FEditorViewportClient::ToggleShowBounds()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126311)

Комментарий исходника

```
Callback for toggling the bounds show flag.
```

<a id="sym-1138521"></a>

## FEditorViewportClient::IsSetShowBoundsChecked

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 482 · prototype

```
bool FEditorViewportClient::IsSetShowBoundsChecked() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126312)

Комментарий исходника

```
Callback for checking the bounds show flag.
```

<a id="sym-1138522"></a>

## FEditorViewportClient::SetShowCollision

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 485 · prototype

```
void FEditorViewportClient::SetShowCollision()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126314)

Комментарий исходника

```
Callback for toggling the collision geometry show flag.
```

<a id="sym-1138523"></a>

## FEditorViewportClient::IsSetShowCollisionChecked

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 488 · prototype

```
bool FEditorViewportClient::IsSetShowCollisionChecked() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126315)

Комментарий исходника

```
Callback for checking the collision geometry show flag.
```

<a id="sym-1138524"></a>

## FEditorViewportClient::ToggleGeometryInspectionShowWireframe

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 491 · prototype

```
void FEditorViewportClient::ToggleGeometryInspectionShowWireframe()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126316)

Комментарий исходника

```
Callback for toggling the geometry inspection show wireframe flag.
```

<a id="sym-1138525"></a>

## FEditorViewportClient::IsSetGeometryInspectionShowWireframe

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 494 · prototype

```
bool FEditorViewportClient::IsSetGeometryInspectionShowWireframe() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126317)

Комментарий исходника

```
Callback for checking the geometry inspection show wireframe flag.
```

<a id="sym-1138526"></a>

## FEditorViewportClient::SetChannelMask

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 497 · prototype

```
void FEditorViewportClient::SetChannelMask(EColorChannelMask InColorChannelMask)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126318)

Комментарий исходника

```
Callback for setting a specific channel mask flag
```

<a id="sym-1138527"></a>

## FEditorViewportClient::IsChannelBeingMasked

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 500 · prototype

```
bool FEditorViewportClient::IsChannelBeingMasked(EColorChannelMask InColorChannelMask) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126319)

Комментарий исходника

```
Callback for checking a specific channel mask flag
```

<a id="sym-1138528"></a>

## FEditorViewportClient::GetViewTransform

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 503 · function

```
FViewportCameraTransform & FEditorViewportClient::GetViewTransform()
```

Границы Ctags · строки 503–506

```
505 Возвращает IsPerspective() ? ViewTransformPerspective : ViewTransformOrthographic
```

<a id="sym-1138529"></a>

## FEditorViewportClient::GetViewTransform

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 508 · function

```
const FViewportCameraTransform & FEditorViewportClient::GetViewTransform() const
```

Границы Ctags · строки 508–511

```
510 Возвращает IsPerspective() ? ViewTransformPerspective : ViewTransformOrthographic
```

<a id="sym-1138530"></a>

## FEditorViewportClient::SetViewLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 514 · function

```
void FEditorViewportClient::SetViewLocation(const FVector & NewLocation)
```

AST · строки 514–518

```
516 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
517 Вызывает ViewTransform.SetLocation(NewLocation)
```

<a id="sym-1138531"></a>

## FEditorViewportClient::SetViewRotation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 521 · function

```
void FEditorViewportClient::SetViewRotation(const FRotator & NewRotation)
```

AST · строки 521–525

```
523 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
524 Вызывает ViewTransform.SetRotation(NewRotation)
```

<a id="sym-1138532"></a>

## FEditorViewportClient::SetLookAtLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 533 · function

```
void FEditorViewportClient::SetLookAtLocation(const FVector & LookAt,bool bRecalculateView=false)
```

AST · строки 533–547

```
535 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
537 Вызывает ViewTransform.SetLookAt(LookAt)
539 Если ( bRecalculateView )
541   Объявляет — FMatrix OrbitMatrix = ViewTransform.ComputeOrbitMatrix();
542   Записывает в OrbitMatrix значение OrbitMatrix.InverseFast()
544   Вызывает ViewTransform.SetRotation(OrbitMatrix.Rotator())
545   Вызывает ViewTransform.SetLocation(OrbitMatrix.GetOrigin())
```

<a id="sym-1138533"></a>

## FEditorViewportClient::PeformDefaultCameraMovement

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 549 · prototype

```
void FEditorViewportClient::PeformDefaultCameraMovement(FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126151)

Комментарий исходника

```
Perform default camera movement that would normally happen* This can be used by systems to override how the camera is triggered
```

<a id="sym-1138534"></a>

## FEditorViewportClient::SetOrthoZoom

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 552 · function

```
void FEditorViewportClient::SetOrthoZoom(float InOrthoZoom)
```

AST · строки 552–559

```
554 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
557 Вызывает check(InOrthoZoom != 0)
558 Вызывает ViewTransform.SetOrthoZoom(InOrthoZoom)
```

<a id="sym-1138535"></a>

## FEditorViewportClient::GetViewLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 562 · function

```
const FVector & FEditorViewportClient::GetViewLocation() const
```

Границы Ctags · строки 562–566

```
564 Объявляет — const FViewportCameraTransform& ViewTransform = GetViewTransform();
565 Возвращает ViewTransform.GetLocation()
```

<a id="sym-1138536"></a>

## FEditorViewportClient::GetViewRotation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 569 · function

```
const FRotator & FEditorViewportClient::GetViewRotation() const
```

Границы Ctags · строки 569–573

```
571 Объявляет — const FViewportCameraTransform& ViewTransform = GetViewTransform();
572 Возвращает ViewTransform.GetRotation()
```

<a id="sym-1138537"></a>

## FEditorViewportClient::GetLookAtLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 576 · function

```
const FVector & FEditorViewportClient::GetLookAtLocation() const
```

Границы Ctags · строки 576–580

```
578 Объявляет — const FViewportCameraTransform& ViewTransform = GetViewTransform();
579 Возвращает ViewTransform.GetLookAt()
```

<a id="sym-1138538"></a>

## FEditorViewportClient::GetOrthoZoom

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 583 · function

```
float FEditorViewportClient::GetOrthoZoom() const
```

AST · строки 583–587

```
585 Объявляет — const FViewportCameraTransform& ViewTransform = GetViewTransform();
586 Возвращает ViewTransform.GetOrthoZoom()
```

<a id="sym-1138539"></a>

## FEditorViewportClient::GetOrthoUnitsPerPixel

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 590 · prototype

```
float FEditorViewportClient::GetOrthoUnitsPerPixel(const FViewport * Viewport) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126112)

Комментарий исходника

```
@return The number of units per pixel displayed in this viewport
```

<a id="sym-1138540"></a>

## FEditorViewportClient::GetForwardVector

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 593 · prototype

```
FVector FEditorViewportClient::GetForwardVector() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126113)

Комментарий исходника

```
@return The forward vector of the camera view
```

<a id="sym-1138541"></a>

## FEditorViewportClient::UnrealUnitsToSiUnits

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 596 · prototype

```
FString FEditorViewportClient::UnrealUnitsToSiUnits(float UnrealUnits)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126228)

Комментарий исходника

```
Get a prettified string representation of the specified unreal units
```

<a id="sym-1138542"></a>

## FEditorViewportClient::RemoveCameraRoll

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 598 · function

```
void FEditorViewportClient::RemoveCameraRoll()
```

AST · строки 598–603

```
600 Объявляет — FRotator Rotation = GetViewRotation();
601 Записывает в Rotation.Roll значение 0
602 Вызывает SetViewRotation( Rotation )
```

<a id="sym-1138543"></a>

## FEditorViewportClient::SetInitialViewTransform

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 605 · prototype

```
void FEditorViewportClient::SetInitialViewTransform(ELevelViewportType ViewportType,const FVector & ViewLocation,const FRotator & ViewRotation,float InOrthoZoom)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126115)

<a id="sym-1138544"></a>

## FEditorViewportClient::TakeHighResScreenShot

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 607 · prototype

```
void FEditorViewportClient::TakeHighResScreenShot()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126342)

<a id="sym-1138545"></a>

## FEditorViewportClient::OnEditorModeIDChanged

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 610 · prototype

```
void FEditorViewportClient::OnEditorModeIDChanged(const FEditorModeID & EditorModeID,bool bIsEntering)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126111)

Комментарий исходника

```
Called when an editor mode has been (de)activated
```

<a id="sym-1138546"></a>

## FEditorViewportClient::Draw

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 613 · prototype

```
void FEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126253)

Комментарий исходника

```
FViewElementDrawer interface
```

<a id="sym-1138547"></a>

## FEditorViewportClient::Draw

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 614 · prototype

```
void FEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126251)

<a id="sym-1138548"></a>

## FEditorViewportClient::GetCursorWorldLocationFromMousePos

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 621 · prototype

```
FViewportCursorLocation FEditorViewportClient::GetCursorWorldLocationFromMousePos()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126334)

Комментарий исходника

```
Gets the world space cursor info from the current mouse position

@return					An FViewportCursorLocation containing information about the mouse position in world space.
```

<a id="sym-1138549"></a>

## FEditorViewportClient::ProcessScreenShots

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 624 · prototype

```
bool FEditorViewportClient::ProcessScreenShots(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126345)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-1138550"></a>

## FEditorViewportClient::RedrawRequested

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 625 · prototype

```
void FEditorViewportClient::RedrawRequested(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126109)

<a id="sym-1138551"></a>

## FEditorViewportClient::RequestInvalidateHitProxy

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 626 · prototype

```
void FEditorViewportClient::RequestInvalidateHitProxy(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126110)

<a id="sym-1138552"></a>

## FEditorViewportClient::InputKey

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 627 · prototype

```
bool FEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126206)

<a id="sym-1138553"></a>

## FEditorViewportClient::InputAxis

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 628 · prototype

```
bool FEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126259)

<a id="sym-1138554"></a>

## FEditorViewportClient::InputGesture

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 629 · prototype

```
bool FEditorViewportClient::InputGesture(FViewport * Viewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126264)

<a id="sym-1138555"></a>

## FEditorViewportClient::ReceivedFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 630 · prototype

```
void FEditorViewportClient::ReceivedFocus(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126121)

<a id="sym-1138556"></a>

## FEditorViewportClient::MouseEnter

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 631 · prototype

```
void FEditorViewportClient::MouseEnter(FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126331)

<a id="sym-1138557"></a>

## FEditorViewportClient::MouseMove

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 632 · prototype

```
void FEditorViewportClient::MouseMove(FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126332)

<a id="sym-1138558"></a>

## FEditorViewportClient::MouseLeave

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 633 · prototype

```
void FEditorViewportClient::MouseLeave(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126333)

<a id="sym-1138559"></a>

## FEditorViewportClient::GetCursor

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 634 · prototype

```
EMouseCursor::Type FEditorViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126126)

<a id="sym-1138560"></a>

## FEditorViewportClient::MapCursor

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 635 · prototype

```
TOptional<TSharedRef<SWidget>> FEditorViewportClient::MapCursor(FViewport * Viewport,const FCursorReply & CursorReply)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126127)

<a id="sym-1138561"></a>

## FEditorViewportClient::CapturedMouseMove

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 636 · prototype

```
void FEditorViewportClient::CapturedMouseMove(FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126335)

<a id="sym-1138562"></a>

## FEditorViewportClient::ProcessAccumulatedPointerInput

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 637 · prototype

```
void FEditorViewportClient::ProcessAccumulatedPointerInput(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126336)

<a id="sym-1138563"></a>

## FEditorViewportClient::IsOrtho

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 638 · prototype

```
bool FEditorViewportClient::IsOrtho() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126128)

<a id="sym-1138564"></a>

## FEditorViewportClient::LostFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 639 · prototype

```
void FEditorViewportClient::LostFocus(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126122)

<a id="sym-1138565"></a>

## FEditorViewportClient::GetStatUnitData

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 640 · prototype

```
FStatUnitData * FEditorViewportClient::GetStatUnitData() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126350)

<a id="sym-1138566"></a>

## FEditorViewportClient::GetStatHitchesData

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 641 · prototype

```
FStatHitchesData * FEditorViewportClient::GetStatHitchesData() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126351)

<a id="sym-1138567"></a>

## FEditorViewportClient::GetEnabledStats

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 642 · prototype

```
const TArray<FString> * FEditorViewportClient::GetEnabledStats() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126352)

<a id="sym-1138568"></a>

## FEditorViewportClient::SetEnabledStats

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 643 · prototype

```
void FEditorViewportClient::SetEnabledStats(const TArray<FString> & InEnabledStats)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126353)

<a id="sym-1138569"></a>

## FEditorViewportClient::IsStatEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 644 · prototype

```
bool FEditorViewportClient::IsStatEnabled(const FString & InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126354)

<a id="sym-1138570"></a>

## FEditorViewportClient::BeginTransform

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 646 · function

```
bool FEditorViewportClient::BeginTransform(const FGizmoState & InState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 646–646

```
646 Возвращает false
```

<a id="sym-1138571"></a>

## FEditorViewportClient::EndTransform

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 647 · function

```
bool FEditorViewportClient::EndTransform(const FGizmoState & InState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 647–647

```
647 Возвращает false
```

<a id="sym-1138572"></a>

## FEditorViewportClient::OnTransformCanceled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 648 · function

```
bool FEditorViewportClient::OnTransformCanceled(const FGizmoState & InState)
```

Возвращает результат EndTransform с аргументами InState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–648

```
648 Возвращает EndTransform(InState)
```

<a id="sym-1138573"></a>

## FEditorViewportClient::Internal_InputKey

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 652 · prototype

```
bool FEditorViewportClient::Internal_InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126207)

<a id="sym-1138574"></a>

## FEditorViewportClient::Internal_InputAxis

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 653 · prototype

```
bool FEditorViewportClient::Internal_InputAxis(FViewport * Viewport,FInputDeviceId DeviceID,FKey Key,float Delta,float DeltaTime,int32 NumSamples=1,bool bGamepad=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126260)

<a id="sym-1138575"></a>

## FEditorViewportClient::AddAssociation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 656 · prototype

```
void FEditorViewportClient::AddAssociation(FViewport & InViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126261)

<a id="sym-1138576"></a>

## FEditorViewportClient::RemoveAssociation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 657 · prototype

```
void FEditorViewportClient::RemoveAssociation(FViewport & InViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126262)

<a id="sym-1138577"></a>

## FEditorViewportClient::AddReferencedObjects

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 660 · prototype

```
void FEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126233)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1138578"></a>

## FEditorViewportClient::GetReferencerName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 661 · prototype

```
FString FEditorViewportClient::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126234)

<a id="sym-1138579"></a>

## FEditorViewportClient::ProcessClick

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 673 · prototype

```
void FEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126235)

Комментарий исходника

```
Called when the user clicks in the viewport

@param View			The view of the scene in the viewport
@param HitProxy		Any hit proxy that was clicked
@param Key			The key that caused the click event
@param Event			State of the pressed key
@param HitX			The X location of the mouse
@param HitY			The Y location of the mouse
```

<a id="sym-1138580"></a>

## FEditorViewportClient::SummonContextMenu

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 679 · function

```
void FEditorViewportClient::SummonContextMenu(const FTypedElementHandle & HitProxyElement=FTypedElementHandle ())
```

AST · строки 679–679

```
679 Пустое тело функции.
```

<a id="sym-1138581"></a>

## FEditorViewportClient::TrackingStarted

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 688 · function

```
void FEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bIsDraggingWidget,bool bNudge)
```

AST · строки 688–688

```
688 Пустое тело функции.
```

<a id="sym-1138582"></a>

## FEditorViewportClient::TrackingStopped

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 693 · function

```
void FEditorViewportClient::TrackingStopped()
```

AST · строки 693–693

```
693 Пустое тело функции.
```

<a id="sym-1138583"></a>

## FEditorViewportClient::InputWidgetDelta

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 704 · prototype

```
bool FEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type CurrentAxis,FVector & Drag,FRotator & Rot,FVector & Scale)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126236)

Комментарий исходника

```
Called to give the viewport client a chance to handle widgets being moved

@param InViewport	The viewport being rendered
@param CurrentAxis	The current widget axis being moved
@param Drag			The amount the widget was translated (the value depends on the coordinate system of the widget.  See GetWidgetCoordSystem )
@param Rot			The amount the widget was rotated  (the value depends on the coordinate system of the widget.  See GetWidgetCoordSystem )
@param Scale			The amount the widget was scaled (the value depends on the coordinate system of the widget.  See GetWidgetCoordSystem )
```

<a id="sym-1138584"></a>

## FEditorViewportClient::SetWidgetMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 709 · prototype

```
void FEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126237)

Комментарий исходника

```
Sets the current widget mode
```

<a id="sym-1138585"></a>

## FEditorViewportClient::CanSetWidgetMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 714 · prototype

```
bool FEditorViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126238)

Комментарий исходника

```
Whether or not the new widget mode can be set in this viewport
```

<a id="sym-1138586"></a>

## FEditorViewportClient::CanCycleWidgetMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 719 · function

```
bool FEditorViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 719–719

```
719 Возвращает true
```

<a id="sym-1138587"></a>

## FEditorViewportClient::GetWidgetMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 724 · prototype

```
UE::Widget::EWidgetMode FEditorViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126239)

Комментарий исходника

```
@return The current display mode for transform widget
```

<a id="sym-1138588"></a>

## FEditorViewportClient::GetWidgetLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 729 · prototype

```
FVector FEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126240)

Комментарий исходника

```
@return The world space location of the transform widget
```

<a id="sym-1138589"></a>

## FEditorViewportClient::GetWidgetCoordSystem

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 735 · prototype

```
FMatrix FEditorViewportClient::GetWidgetCoordSystem() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126241)

Комментарий исходника

```
@return The current coordinate system for drawing and input of the transform widget.  
For world coordiante system return the identity matrix
```

<a id="sym-1138590"></a>

## FEditorViewportClient::GetLocalCoordinateSystem

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 741 · prototype

```
FMatrix FEditorViewportClient::GetLocalCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126242)

Комментарий исходника

```
@return The local coordinate system for the transform widget.
For world coordiante system return the identity matrix
```

<a id="sym-1138591"></a>

## FEditorViewportClient::SetWidgetCoordSystemSpace

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 745 · prototype

```
void FEditorViewportClient::SetWidgetCoordSystemSpace(ECoordSystem NewCoordSystem)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126243)

Комментарий исходника

```
Sets the coordinate system space to use
```

<a id="sym-1138592"></a>

## FEditorViewportClient::GetWidgetCoordSystemSpace

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 750 · prototype

```
ECoordSystem FEditorViewportClient::GetWidgetCoordSystemSpace() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126244)

Комментарий исходника

```
@return The coordinate system space (world or local) to display the widget in
```

<a id="sym-1138593"></a>

## FEditorViewportClient::SetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 755 · prototype

```
void FEditorViewportClient::SetCurrentWidgetAxis(EAxisList::Type InAxis)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126284)

Комментарий исходника

```
Sets the current axis being manipulated by the transform widget
```

<a id="sym-1138594"></a>

## FEditorViewportClient::AdjustTransformWidgetSize

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 760 · prototype

```
void FEditorViewportClient::AdjustTransformWidgetSize(const int32 SizeDelta)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126285)

Комментарий исходника

```
Adjusts the current transform widget size by the provided delta value
```

<a id="sym-1138595"></a>

## FEditorViewportClient::SetupViewForRendering

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 768 · prototype

```
void FEditorViewportClient::SetupViewForRendering(FSceneViewFamily & ViewFamily,FSceneView & View)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126250)

Комментарий исходника

```
Called to do any additional set up of the view for rendering

@param ViewFamily	The view family being rendered
@param View			The view being rendered
```

<a id="sym-1138596"></a>

## FEditorViewportClient::DrawCanvas

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 777 · prototype

```
void FEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126249)

Комментарий исходника

```
Called to draw onto the viewports 2D canvas

@param InViewport	The viewport being rendered
@param View			The view of the scene to be rendered
@param Canvas		The canvas to draw on
```

<a id="sym-1138597"></a>

## FEditorViewportClient::DrawPreviewLightVisualization

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 780 · prototype

```
void FEditorViewportClient::DrawPreviewLightVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126254)

Комментарий исходника

```
Draws a visualization of the preview light if it was recently moved
```

<a id="sym-1138598"></a>

## FEditorViewportClient::RenderDragTool

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 785 · prototype

```
void FEditorViewportClient::RenderDragTool(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126255)

Комментарий исходника

```
Render the drag tool in the viewport
```

<a id="sym-1138599"></a>

## FEditorViewportClient::CalcSceneView

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 793 · prototype

```
FSceneView * FEditorViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126120)

Комментарий исходника

```
Configures the specified FSceneView object with the view and projection matrices for this viewport.
@param	View		The view to be configured.  Must be valid.
@param	StereoPass	Which eye we're drawing this view for when in stereo mode
@return	A pointer to the view within the view family which represents the viewport's primary view.
```

<a id="sym-1138600"></a>

## FEditorViewportClient::GetScene

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 798 · prototype

```
FSceneInterface * FEditorViewportClient::GetScene() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126247)

Комментарий исходника

```
@return The scene being rendered in this viewport
```

<a id="sym-1138601"></a>

## FEditorViewportClient::GetBackgroundColor

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 803 · prototype

```
FLinearColor FEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126256)

Комментарий исходника

```
@return The background color of the viewport
```

<a id="sym-1138602"></a>

## FEditorViewportClient::OverridePostProcessSettings

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 810 · function

```
void FEditorViewportClient::OverridePostProcessSettings(FSceneView & View)
```

Границы Ctags · строки 810–810

```
810 Пустое тело функции.
```

<a id="sym-1138603"></a>

## FEditorViewportClient::Tick

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 815 · prototype

```
void FEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126123)

Комментарий исходника

```
Ticks this viewport client
```

<a id="sym-1138604"></a>

## FEditorViewportClient::UpdateMouseDelta

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 820 · prototype

```
void FEditorViewportClient::UpdateMouseDelta()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126150)

Комментарий исходника

```
Called each frame to update the viewport based on delta mouse movements
```

<a id="sym-1138605"></a>

## FEditorViewportClient::UpdateGestureDelta

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 825 · prototype

```
void FEditorViewportClient::UpdateGestureDelta()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126265)

Комментарий исходника

```
Called each frame to update the viewport based on delta trackpad gestures
```

<a id="sym-1138606"></a>

## FEditorViewportClient::GetWorld

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 834 · prototype

```
UWorld * FEditorViewportClient::GetWorld() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126248)

Комментарий исходника

```
Use the viewports Scene to get a world. 
Will use Global world instance of the scene or its world is invalid.

@return 		A valid pointer to the viewports world scene.
```

<a id="sym-1138607"></a>

## FEditorViewportClient::IsLevelEditorClient

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 837 · function

```
bool FEditorViewportClient::IsLevelEditorClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 837–837

```
837 Возвращает false
```

<a id="sym-1138608"></a>

## FEditorViewportClient::MakeDragTool

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 845 · prototype

```
TSharedPtr<FDragTool> FEditorViewportClient::MakeDragTool(EDragTool::Type DragToolType)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126269)

Комментарий исходника

```
Called to make a drag tool when the user starts dragging in the viewport

@param DragToolType	The type of drag tool to make
@return The new drag tool
```

<a id="sym-1138609"></a>

## FEditorViewportClient::CanUseDragTool

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 848 · prototype

```
bool FEditorViewportClient::CanUseDragTool() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126270)

Комментарий исходника

```
@return true if a drag tool can be used
```

<a id="sym-1138610"></a>

## FEditorViewportClient::ShouldOrbitCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 851 · prototype

```
bool FEditorViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126271)

Комментарий исходника

```
@return Whether or not to orbit the camera
```

<a id="sym-1138611"></a>

## FEditorViewportClient::IsMovingCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 853 · prototype

```
bool FEditorViewportClient::IsMovingCamera() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126273)

<a id="sym-1138612"></a>

## FEditorViewportClient::UpdateLinkedOrthoViewports

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 855 · function

```
void FEditorViewportClient::UpdateLinkedOrthoViewports(bool bInvalidate=false)
```

AST · строки 855–855

```
855 Пустое тело функции.
```

<a id="sym-1138613"></a>

## FEditorViewportClient::ShouldLockPitch

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 860 · prototype

```
bool FEditorViewportClient::ShouldLockPitch() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126299)

Комментарий исходника

```
@return true to lock the pitch of the viewport camera
```

<a id="sym-1138614"></a>

## FEditorViewportClient::CheckHoveredHitProxy

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 867 · prototype

```
void FEditorViewportClient::CheckHoveredHitProxy(HHitProxy * HoveredHitProxy)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126300)

Комментарий исходника

```
Called when the mouse cursor is hovered over a hit proxy

@param HoveredHitProxy	The hit proxy currently hovered over
```

<a id="sym-1138615"></a>

## FEditorViewportClient::HasDropPreviewActors

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 871 · function

```
bool FEditorViewportClient::HasDropPreviewActors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 871–871

```
871 Возвращает false
```

<a id="sym-1138616"></a>

## FEditorViewportClient::UpdateDropPreviewActors

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 884 · function

```
bool FEditorViewportClient::UpdateDropPreviewActors(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,bool & out_bDroppedObjectsVisible,UActorFactory * FactoryToUse=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 884–884

```
884 Возвращает false
```

<a id="sym-1138617"></a>

## FEditorViewportClient::DestroyDropPreviewActors

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 890 · function

```
void FEditorViewportClient::DestroyDropPreviewActors()
```

AST · строки 890–890

```
890 Пустое тело функции.
```

<a id="sym-1138618"></a>

## FEditorViewportClient::HasDropPreviewElements

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 893 · function

```
bool FEditorViewportClient::HasDropPreviewElements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 893–893

```
893 Возвращает false
```

<a id="sym-1138619"></a>

## FEditorViewportClient::UpdateDropPreviewElements

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 905 · function

```
bool FEditorViewportClient::UpdateDropPreviewElements(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,bool & out_bDroppedObjectsVisible,TScriptInterface<IAssetFactoryInterface> Factory=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 905–907

```
907 Возвращает false
```

<a id="sym-1138620"></a>

## FEditorViewportClient::DestroyDropPreviewElements

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 912 · function

```
void FEditorViewportClient::DestroyDropPreviewElements()
```

AST · строки 912–912

```
912 Пустое тело функции.
```

<a id="sym-1138621"></a>

## FEditorViewportClient::CanDropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 921 · function

```
FDropQuery FEditorViewportClient::CanDropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const FAssetData & AssetInfo)
```

Возвращает результат FDropQuery без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–921

```
921 Возвращает FDropQuery()
```

<a id="sym-1138622"></a>

## FEditorViewportClient::FDropObjectOptions::FDropObjectOptions

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 929 · function

```
FEditorViewportClient::FDropObjectOptions::FDropObjectOptions()
```

AST · строки 929–929

```
929 Пустое тело функции.
```

<a id="sym-1138623"></a>

## FEditorViewportClient::DropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 950 · prototype

```
bool FEditorViewportClient::DropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,TArray<FTypedElementHandle> & OutNewObjects,const FDropObjectOptions & Options=FDropObjectOptions ())
```

[Разбор связанной реализации](symbols-1127.md#sym-1126274)

Комментарий исходника

```
Attempts to intelligently drop the given objects in the viewport, using the given mouse coordinates local to this viewport

@param MouseX			The position of the mouse's X coordinate
@param MouseY			The position of the mouse's Y coordinate
@param DroppedObjects	The Objects to be placed into the editor via this viewport
@param OutNewObjects		The new actor objects that were created
@param Options			Additional options
```

<a id="sym-1138624"></a>

## FEditorViewportClient::DropObjectsAtCoordinates

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 957 · function

```
bool FEditorViewportClient::DropObjectsAtCoordinates(int32 MouseX,int32 MouseY,const TArray<UObject * > & DroppedObjects,TArray<AActor * > & OutNewActors,bool bOnlyDropOnTarget=false,bool bCreateDropPreview=false,bool bSelectActors=true,UActorFactory * FactoryToUse=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 957–959

```
959 Возвращает false
```

<a id="sym-1138625"></a>

## FEditorViewportClient::AllowsCinematicControl

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 962 · function

```
bool FEditorViewportClient::AllowsCinematicControl() const
```

AST · строки 962–962

```
962 Возвращает bAllowCinematicControl
```

<a id="sym-1138626"></a>

## FEditorViewportClient::SetAllowCinematicControl

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 965 · function

```
void FEditorViewportClient::SetAllowCinematicControl(bool bInAllowCinematicControl)
```

Выполняет присваивание bAllowCinematicControl из bInAllowCinematicControl. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 965–965

```
965 Записывает в bAllowCinematicControl значение bInAllowCinematicControl
```

<a id="sym-1138627"></a>

## FEditorViewportClient::WantsDrawWhenAppIsHidden

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 972 · function

```
bool FEditorViewportClient::WantsDrawWhenAppIsHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 972–972

```
972 Возвращает false
```

<a id="sym-1138628"></a>

## FEditorViewportClient::UseAppTime

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 975 · function

```
bool FEditorViewportClient::UseAppTime() const
```

AST · строки 975–975

```
975 Возвращает IsRealtime() && !IsSimulateInEditorViewport()
```

<a id="sym-1138629"></a>

## FEditorViewportClient::IsVisible

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 978 · prototype

```
bool FEditorViewportClient::IsVisible() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126275)

Комментарий исходника

```
True if the window is maximized or floating
```

<a id="sym-1138630"></a>

## FEditorViewportClient::IsSimulateInEditorViewport

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 980 · function

```
bool FEditorViewportClient::IsSimulateInEditorViewport() const
```

AST · строки 980–983

```
982 Возвращает bIsSimulateInEditorViewport
```

<a id="sym-1138631"></a>

## FEditorViewportClient::ShouldShowStats

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 990 · function

```
bool FEditorViewportClient::ShouldShowStats() const
```

AST · строки 990–993

```
992 Возвращает bShowStats
```

<a id="sym-1138632"></a>

## FEditorViewportClient::SetShowStats

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1000 · prototype

```
void FEditorViewportClient::SetShowStats(bool bWantStats)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126107)

Комментарий исходника

```
Sets whether or not stats info is displayed over the viewport

@param	bWantStats	true if stats should be displayed
```

<a id="sym-1138633"></a>

## FEditorViewportClient::SetViewMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1007 · prototype

```
void FEditorViewportClient::SetViewMode(EViewModeIndex InViewModeIndex)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126320)

Комментарий исходника

```
Sets how the viewport is displayed (lit, wireframe, etc) for the current viewport type

@param	InViewModeIndex				View mode to set for the current viewport type
```

<a id="sym-1138634"></a>

## FEditorViewportClient::SetGeometryInspectionViewMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1014 · prototype

```
void FEditorViewportClient::SetGeometryInspectionViewMode(EViewModeIndex InViewModeIndex)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126321)

Комментарий исходника

```
Sets how the viewport is displayed (Geometry Inspection Modes) and displays warning

@param	InViewModeIndex				View mode to set for the current viewport type
```

<a id="sym-1138635"></a>

## FEditorViewportClient::SetZebraViewMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1021 · prototype

```
void FEditorViewportClient::SetZebraViewMode(bool bHorizontalZebraMode)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126322)

Комментарий исходника

```
Sets the viewport type to Geometry Inspection Zebra mode, horizontal or vertical type

@param	bHorizontalZebraMode		Controls if this is horizontal or vertical stripe type
```

<a id="sym-1138636"></a>

## FEditorViewportClient::SetZebraViewModeStripeCount

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1028 · prototype

```
void FEditorViewportClient::SetZebraViewModeStripeCount(uint8 InStripeCount)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126324)

Комментарий исходника

```
Sets Geometry Inspection Zebra mode stripe count

@param	InStripeCount				Number of stripes Zebra mode should have
```

<a id="sym-1138637"></a>

## FEditorViewportClient::SetViewModes

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1036 · prototype

```
void FEditorViewportClient::SetViewModes(const EViewModeIndex InPerspViewModeIndex,const EViewModeIndex InOrthoViewModeIndex)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126326)

Комментарий исходника

```
Sets how the viewport is displayed (lit, wireframe, etc)

@param	InPerspViewModeIndex		View mode to set when this viewport is of type LVT_Perspective
@param	InOrthoViewModeIndex		View mode to set when this viewport is not of type LVT_Perspective
```

<a id="sym-1138638"></a>

## FEditorViewportClient::SetViewModeParam

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1039 · prototype

```
void FEditorViewportClient::SetViewModeParam(int32 InViewModeParam)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126327)

Комментарий исходника

```
Set the viewmode param.
```

<a id="sym-1138639"></a>

## FEditorViewportClient::GetViewMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1044 · prototype

```
EViewModeIndex FEditorViewportClient::GetViewMode() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126329)

Комментарий исходника

```
@return The current view mode in this viewport, for the current viewport type
```

<a id="sym-1138640"></a>

## FEditorViewportClient::GetPerspViewMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1049 · function

```
EViewModeIndex FEditorViewportClient::GetPerspViewMode() const
```

AST · строки 1049–1052

```
1051 Возвращает PerspViewModeIndex
```

<a id="sym-1138641"></a>

## FEditorViewportClient::GetOrthoViewMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1057 · function

```
EViewModeIndex FEditorViewportClient::GetOrthoViewMode() const
```

AST · строки 1057–1060

```
1059 Возвращает OrthoViewModeIndex
```

<a id="sym-1138642"></a>

## FEditorViewportClient::IsViewModeEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1063 · function

```
bool FEditorViewportClient::IsViewModeEnabled(EViewModeIndex InViewModeIndex) const
```

AST · строки 1063–1066

```
1065 Возвращает GetViewMode() == InViewModeIndex
```

<a id="sym-1138643"></a>

## FEditorViewportClient::IsZebraViewModeEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1069 · prototype

```
bool FEditorViewportClient::IsZebraViewModeEnabled(bool bHorizontal) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126323)

Комментарий исходника

```
@return True if ViewMode is Geometry Inspection Zebra in specified orientation
```

<a id="sym-1138644"></a>

## FEditorViewportClient::GetZebraViewModeStripeCount

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1072 · prototype

```
uint8 FEditorViewportClient::GetZebraViewModeStripeCount()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126325)

Комментарий исходника

```
@return Configured number of stripes in Geometry Inspection Zebra view mode
```

<a id="sym-1138645"></a>

## FEditorViewportClient::IsViewModeParam

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1075 · prototype

```
bool FEditorViewportClient::IsViewModeParam(int32 InViewModeParam) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126328)

Комментарий исходника

```
@return True if InViewModeIndex is the current view mode param
```

<a id="sym-1138646"></a>

## FEditorViewportClient::Invalidate

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1083 · prototype

```
void FEditorViewportClient::Invalidate(bool bInvalidateChildViews=true,bool bInvalidateHitProxies=true)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126330)

Комментарий исходника

```
Invalidates this viewport and optionally child views.

@param	bInvalidateChildViews		[opt] If true (the default), invalidate views that see this viewport as their parent.
@param	bInvalidateHitProxies		[opt] If true (the default), invalidates cached hit proxies too.
```

<a id="sym-1138647"></a>

## FEditorViewportClient::GetViewportDimensions

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1088 · prototype

```
void FEditorViewportClient::GetViewportDimensions(FIntPoint & OutOrigin,FIntPoint & OutSize)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126276)

Комментарий исходника

```
Gets the dimensions of the viewport
```

<a id="sym-1138648"></a>

## FEditorViewportClient::TranslateDelta

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1096 · prototype

```
FVector FEditorViewportClient::TranslateDelta(FKey InKey,float InDelta,bool InNudge)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126258)

Комментарий исходника

```
Determines which axis InKey and InDelta most refer to and returns a corresponding FVector.  This
vector represents the mouse movement translated into the viewports/widgets axis space.

@param	InNudge		If 1, this delta is coming from a keyboard nudge and not the mouse
```

<a id="sym-1138649"></a>

## FEditorViewportClient::GetViewportType

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1101 · prototype

```
ELevelViewportType FEditorViewportClient::GetViewportType() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126131)

Комментарий исходника

```
Returns the effective viewport type (taking into account any actor locking or camera possession)
```

<a id="sym-1138650"></a>

## FEditorViewportClient::SetViewportType

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1108 · prototype

```
void FEditorViewportClient::SetViewportType(ELevelViewportType InViewportType)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126132)

Комментарий исходника

```
Set the viewport type of the client

@param InViewportType	The viewport type to set the client to
```

<a id="sym-1138651"></a>

## FEditorViewportClient::RotateViewportType

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1113 · prototype

```
void FEditorViewportClient::RotateViewportType()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126133)

Комментарий исходника

```
Rotate through viewport view options
```

<a id="sym-1138652"></a>

## FEditorViewportClient::IsActiveViewportTypeInRotation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1118 · prototype

```
bool FEditorViewportClient::IsActiveViewportTypeInRotation() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126134)

Комментарий исходника

```
@return If the viewport option in the array is the active viewport type
```

<a id="sym-1138653"></a>

## FEditorViewportClient::IsActiveViewportType

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1123 · prototype

```
bool FEditorViewportClient::IsActiveViewportType(ELevelViewportType InViewportType) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126135)

Комментарий исходника

```
@return If InViewportType is the active viewport type
```

<a id="sym-1138654"></a>

## FEditorViewportClient::IsPerspective

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1126 · prototype

```
bool FEditorViewportClient::IsPerspective() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126129)

Комментарий исходника

```
Returns true if this viewport is perspective.
```

<a id="sym-1138655"></a>

## FEditorViewportClient::IsAspectRatioConstrained

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1129 · prototype

```
bool FEditorViewportClient::IsAspectRatioConstrained() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126130)

Комментарий исходника

```
Is the aspect ratio currently constrained?
```

<a id="sym-1138656"></a>

## FEditorViewportClient::FocusViewportOnBox

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1137 · prototype

```
void FEditorViewportClient::FocusViewportOnBox(const FBox & BoundingBox,bool bInstant=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126117)

Комментарий исходника

```
Focuses the viewport to the center of the bounding box ensuring that the entire box is in view 

@param BoundingBox			The box to focus
@param bInstant			Whether or not to focus the viewport instantly or over time
```

<a id="sym-1138657"></a>

## FEditorViewportClient::GetClipToSelectionOnFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1142 · function

```
bool FEditorViewportClient::GetClipToSelectionOnFocus() const
```

AST · строки 1142–1142

```
1142 Возвращает bClipToSelectionOnFocus
```

<a id="sym-1138658"></a>

## FEditorViewportClient::SetClipToSelectionOnFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1147 · prototype

```
void FEditorViewportClient::SetClipToSelectionOnFocus(bool bInClipToSelection)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126118)

Комментарий исходника

```
Sets whether focusing on a box should clip to selection.
```

<a id="sym-1138659"></a>

## FEditorViewportClient::CenterViewportAtPoint

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1155 · prototype

```
void FEditorViewportClient::CenterViewportAtPoint(const FVector & NewLookAt,bool bInstant=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126119)

Комментарий исходника

```
Translates the viewport so that the given LookAt point is at the center of viewport, while maintaining current Location/LookAt distance

@param NewLookAt			The new NewLookAt point to focus on
@param bInstant			Whether or not to focus the viewport instantly or over time
```

<a id="sym-1138660"></a>

## FEditorViewportClient::GetCameraController

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1157 · function

```
FEditorCameraController * FEditorViewportClient::GetCameraController(void)
```

AST · строки 1157–1157

```
1157 Возвращает CameraController
```

<a id="sym-1138661"></a>

## FEditorViewportClient::InputAxisForOrbit

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1159 · prototype

```
void FEditorViewportClient::InputAxisForOrbit(FViewport * Viewport,const FVector & DragDelta,FVector & Drag,FRotator & Rot)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126156)

<a id="sym-1138662"></a>

## FEditorViewportClient::InputTakeScreenshot

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1164 · prototype

```
bool FEditorViewportClient::InputTakeScreenshot(FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126341)

Комментарий исходника

```
Implements screenshot capture for editor viewports.  Should be called by derived class' InputKey.
```

<a id="sym-1138663"></a>

## FEditorViewportClient::OpenScreenshot

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1169 · prototype

```
void FEditorViewportClient::OpenScreenshot(FString SourceFilePath)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126337)

Комментарий исходника

```
Opens the screenshot in the uses default bitmap viewer (determined by OS)
```

<a id="sym-1138664"></a>

## FEditorViewportClient::TakeScreenshot

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1177 · prototype

```
void FEditorViewportClient::TakeScreenshot(FViewport * Viewport,bool bInvalidateViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126338)

Комментарий исходника

```
Takes the screenshot capture, this is called by keybinded events as well InputTakeScreenshot

@param Viewport				The viewport to take a screenshot of.
@param bInvalidateViewport	Some methods already invalidate the viewport before calling this method.
```

<a id="sym-1138665"></a>

## FEditorViewportClient::ConvertMovementToDragRot

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1182 · prototype

```
void FEditorViewportClient::ConvertMovementToDragRot(const FVector & InDelta,FVector & InDragDelta,FRotator & InRotDelta) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126266)

Комментарий исходника

```
Converts a generic movement delta into drag/rotation deltas based on the viewport and keys held down.
```

<a id="sym-1138666"></a>

## FEditorViewportClient::ConvertMovementToOrbitDragRot

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1183 · prototype

```
void FEditorViewportClient::ConvertMovementToOrbitDragRot(const FVector & InDelta,FVector & InDragDelta,FRotator & InRotDelta) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126267)

<a id="sym-1138667"></a>

## FEditorViewportClient::ToggleOrbitCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1187 · prototype

```
void FEditorViewportClient::ToggleOrbitCamera(bool bEnableOrbitCamera)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126116)

Комментарий исходника

```
Toggle between orbit camera and fly camera
```

<a id="sym-1138668"></a>

## FEditorViewportClient::SetViewLocationForOrbiting

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1192 · prototype

```
void FEditorViewportClient::SetViewLocationForOrbiting(const FVector & LookAtPoint,float DistanceToCamera=256.f)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126114)

Комментарий исходника

```
Sets the camera view location such that the LookAtPoint point is at the specified location.
```

<a id="sym-1138669"></a>

## FEditorViewportClient::MoveViewportCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1197 · prototype

```
void FEditorViewportClient::MoveViewportCamera(const FVector & InDrag,const FRotator & InRot,bool bDollyCamera=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126298)

Комментарий исходника

```
Moves the viewport Scamera according to the specified drag and rotation.
```

<a id="sym-1138670"></a>

## FEditorViewportClient::GetPivotForOrbit

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1204 · prototype

```
bool FEditorViewportClient::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126155)

Комментарий исходника

```
Get the custom pivot point around which the camera should orbit for this viewport
@param	OutPivot	The custom pivot point specified by the viewport
@return	true if a custom pivot point was specified, false otherwise.
```

<a id="sym-1138671"></a>

## FEditorViewportClient::IsAltPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1207 · prototype

```
bool FEditorViewportClient::IsAltPressed() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126213)

Комментарий исходника

```
Utility functions to return the modifier key states
```

<a id="sym-1138672"></a>

## FEditorViewportClient::IsCtrlPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1208 · prototype

```
bool FEditorViewportClient::IsCtrlPressed() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126214)

<a id="sym-1138673"></a>

## FEditorViewportClient::IsShiftPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1209 · prototype

```
bool FEditorViewportClient::IsShiftPressed() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126215)

<a id="sym-1138674"></a>

## FEditorViewportClient::IsCmdPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1210 · prototype

```
bool FEditorViewportClient::IsCmdPressed() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126216)

<a id="sym-1138675"></a>

## FEditorViewportClient::RegisterPrioritizedInputChord

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1216 · prototype

```
void FEditorViewportClient::RegisterPrioritizedInputChord(const FPrioritizedInputChord & InInputCord)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126218)

Комментарий исходника

```
Functions for registering and evaluating prioritized input chords.
When a prioritized chord evaluates true its required keys are
ignored by all lower priority chords, providing a way to resolve
conflict between input key combinations.
```

<a id="sym-1138676"></a>

## FEditorViewportClient::UnregisterPrioritizedInputChord

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1217 · prototype

```
void FEditorViewportClient::UnregisterPrioritizedInputChord(const FName InInputCordName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126220)

<a id="sym-1138677"></a>

## FEditorViewportClient::IsPrioritizedInputChordPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1218 · prototype

```
bool FEditorViewportClient::IsPrioritizedInputChordPressed(const FName InInputCordName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126222)

<a id="sym-1138678"></a>

## FEditorViewportClient::IsCommandChordPressed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1226 · prototype

```
bool FEditorViewportClient::IsCommandChordPressed(const TSharedPtr<FUICommandInfo> InCommand,FKey InOptionalKey=FKey ()) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126217)

Комментарий исходника

```
Utility function to return whether the command accepts the key states
@param InCommand The command being checked
@param InOptionalKey (Optional) input key being tested against. If not specified, the current viewport's key state's key will be used
@return True if one of the command's chords accepts the input :
```

<a id="sym-1138679"></a>

## FEditorViewportClient::IsInImmersiveViewport

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1229 · prototype

```
bool FEditorViewportClient::IsInImmersiveViewport() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126210)

Комментарий исходника

```
@return True if the window is in an immersive viewport
```

<a id="sym-1138680"></a>

## FEditorViewportClient::ClearAudioFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1231 · function

```
void FEditorViewportClient::ClearAudioFocus()
```

Выполняет присваивание bHasAudioFocus из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1231–1231

```
1231 Записывает в bHasAudioFocus значение false
```

<a id="sym-1138681"></a>

## FEditorViewportClient::SetAudioFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1233 · function

```
void FEditorViewportClient::SetAudioFocus()
```

Выполняет присваивание bHasAudioFocus из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1233–1233

```
1233 Записывает в bHasAudioFocus значение true
```

<a id="sym-1138682"></a>

## FEditorViewportClient::MarkMouseMovedSinceClick

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1235 · prototype

```
void FEditorViewportClient::MarkMouseMovedSinceClick()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126157)

<a id="sym-1138683"></a>

## FEditorViewportClient::IsUsingAbsoluteTranslation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1238 · prototype

```
bool FEditorViewportClient::IsUsingAbsoluteTranslation(bool bAlsoCheckAbsoluteRotation=false) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126158)

Комментарий исходника

```
Determines whether this viewport is currently allowed to use Absolute Movement
```

<a id="sym-1138684"></a>

## FEditorViewportClient::IsForcedRealtimeAudio

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1240 · function

```
bool FEditorViewportClient::IsForcedRealtimeAudio() const
```

AST · строки 1240–1240

```
1240 Возвращает bForceAudioRealtime
```

<a id="sym-1138685"></a>

## FEditorViewportClient::SetForcedAudioRealtime

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1243 · function

```
void FEditorViewportClient::SetForcedAudioRealtime(bool bShouldForceAudioRealtime)
```

Выполняет присваивание bForceAudioRealtime из bShouldForceAudioRealtime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1243–1246

```
1245 Записывает в bForceAudioRealtime значение bShouldForceAudioRealtime
```

<a id="sym-1138686"></a>

## FEditorViewportClient::IsTracking

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1249 · function

```
bool FEditorViewportClient::IsTracking() const
```

AST · строки 1249–1249

```
1249 Возвращает bIsTracking
```

<a id="sym-1138687"></a>

## FEditorViewportClient::GetCurrentWidgetAxis

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1251 · prototype

```
EAxisList::Type FEditorViewportClient::GetCurrentWidgetAxis() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126283)

<a id="sym-1138688"></a>

## FEditorViewportClient::SetRequiredCursorOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1254 · prototype

```
void FEditorViewportClient::SetRequiredCursorOverride(bool WantOverride,EMouseCursor::Type RequiredCursor=EMouseCursor::Default)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126281)

Комментарий исходника

```
Overrides current cursor.
```

<a id="sym-1138689"></a>

## FEditorViewportClient::SetWidgetModeOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1257 · prototype

```
void FEditorViewportClient::SetWidgetModeOverride(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126282)

Комментарий исходника

```
Overrides current widget mode
```

<a id="sym-1138690"></a>

## FEditorViewportClient::GetCameraSpeed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1260 · prototype

```
float FEditorViewportClient::GetCameraSpeed() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126082)

Комментарий исходника

```
Get the camera speed for this viewport
```

<a id="sym-1138691"></a>

## FEditorViewportClient::GetCameraSpeedSettings

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1263 · prototype

```
const FEditorViewportCameraSpeedSettings & FEditorViewportClient::GetCameraSpeedSettings() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126083)

Комментарий исходника

```
Gets the settings that control camera speed for this viewport
```

<a id="sym-1138692"></a>

## FEditorViewportClient::SetCameraSpeedSettings

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1266 · prototype

```
void FEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126084)

Комментарий исходника

```
Sets the camera speed settings for this viewport
```

<a id="sym-1138693"></a>

## FEditorViewportClient::GetCameraSpeed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1270 · prototype

```
float FEditorViewportClient::GetCameraSpeed(int32 SpeedSetting) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126085)

Комментарий исходника

```
Get the camera speed for this viewport based on the specified speed setting
```

<a id="sym-1138694"></a>

## FEditorViewportClient::SetCameraSpeedSetting

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1274 · prototype

```
void FEditorViewportClient::SetCameraSpeedSetting(int32 SpeedSetting)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126086)

Комментарий исходника

```
Set the speed setting for the camera in this viewport
```

<a id="sym-1138695"></a>

## FEditorViewportClient::GetCameraSpeedSetting

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1278 · prototype

```
int32 FEditorViewportClient::GetCameraSpeedSetting() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126087)

Комментарий исходника

```
Get the camera speed setting for this viewport
```

<a id="sym-1138696"></a>

## FEditorViewportClient::GetCameraSpeedScalar

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1282 · prototype

```
float FEditorViewportClient::GetCameraSpeedScalar() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126088)

Комментарий исходника

```
Get the camera speed scalar for this viewport
```

<a id="sym-1138697"></a>

## FEditorViewportClient::SetCameraSpeedScalar

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1286 · prototype

```
void FEditorViewportClient::SetCameraSpeedScalar(float SpeedScalar)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126089)

Комментарий исходника

```
Set the camera speed scalar for this viewport
```

<a id="sym-1138698"></a>

## FEditorViewportClient::GetModeTools

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1289 · function

```
FEditorModeTools * FEditorViewportClient::GetModeTools() const
```

Возвращает результат ModeTools.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1292

```
1291 Возвращает ModeTools.Get()
```

<a id="sym-1138699"></a>

## FEditorViewportClient::TakeOwnershipOfModeManager

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1296 · prototype

```
void FEditorViewportClient::TakeOwnershipOfModeManager(TSharedPtr<FEditorModeTools> & ModeManagerPtr)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126090)

Комментарий исходника

```
Legacy adapter for a toolkit to take ownership of a mode manager that may have been created by this viewport client
```

<a id="sym-1138700"></a>

## FEditorViewportClient::GetEditorViewportWidget

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1299 · function

```
TSharedPtr<SEditorViewport> FEditorViewportClient::GetEditorViewportWidget() const
```

Возвращает результат EditorViewportWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1299

```
1299 Возвращает EditorViewportWidget.Pin()
```

<a id="sym-1138701"></a>

## FEditorViewportClient::CalcViewRotationMatrixForControllingActorView

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1302 · prototype

```
FMatrix FEditorViewportClient::CalcViewRotationMatrixForControllingActorView(const FRotator & InViewRotation) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126356)

<a id="sym-1138702"></a>

## FEditorViewportClient::CalcViewRotationMatrix

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1307 · prototype

```
FMatrix FEditorViewportClient::CalcViewRotationMatrix(const FRotator & InViewRotation) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126357)

Комментарий исходника

```
Computes a matrix to use for viewport location and rotation
```

<a id="sym-1138703"></a>

## FEditorViewportClient::DrawBoundingBox

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1327 · prototype

```
void FEditorViewportClient::DrawBoundingBox(FBox & Box,FCanvas * InCanvas,const FSceneView * InView,const FViewport * InViewport,const FLinearColor & InColor,const bool bInDrawBracket,const FString & InLabelText)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126346)

<a id="sym-1138704"></a>

## FEditorViewportClient::DrawActorScreenSpaceBoundingBox

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1340 · prototype

```
void FEditorViewportClient::DrawActorScreenSpaceBoundingBox(FCanvas * InCanvas,const FSceneView * InView,FViewport * InViewport,AActor * InActor,const FLinearColor & InColor,const bool bInDrawBracket,const FString & InLabelText=TEXT (""))
```

[Разбор связанной реализации](symbols-1127.md#sym-1126347)

Комментарий исходника

```
Draws a screen space bounding box around the specified actor

@param	InCanvas		Canvas to draw on
@param	InView			View to render
@param	InViewport		Viewport we're rendering into
@param	InActor			Actor to draw a bounding box for
@param	InColor			Color of bounding box
@param	bInDrawBracket	True to draw a bracket, otherwise a box will be rendered
@param	bInLabelText	Optional label text to draw
```

<a id="sym-1138705"></a>

## FEditorViewportClient::SetGameView

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1342 · prototype

```
void FEditorViewportClient::SetGameView(bool bGameViewEnable)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126348)

<a id="sym-1138706"></a>

## FEditorViewportClient::SetVREditView

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1344 · prototype

```
void FEditorViewportClient::SetVREditView(bool bGameViewEnable)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126349)

<a id="sym-1138707"></a>

## FEditorViewportClient::IsInGameView

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1348 · function

```
bool FEditorViewportClient::IsInGameView() const
```

AST · строки 1348–1348

```
1348 Возвращает bInGameViewMode
```

<a id="sym-1138708"></a>

## FEditorViewportClient::SetShowAspectRatioBarDisplay

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1353 · function

```
void FEditorViewportClient::SetShowAspectRatioBarDisplay(bool bEnable)
```

AST · строки 1353–1357

```
1355 Вызывает EngineShowFlags.SetCameraAspectRatioBars(bEnable)
1356 Вызывает Invalidate(false,false)
```

<a id="sym-1138709"></a>

## FEditorViewportClient::SetShowSafeFrameBoxDisplay

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1359 · function

```
void FEditorViewportClient::SetShowSafeFrameBoxDisplay(bool bEnable)
```

AST · строки 1359–1363

```
1361 Вызывает EngineShowFlags.SetCameraSafeFrames(bEnable)
1362 Вызывает Invalidate(false,false)
```

<a id="sym-1138710"></a>

## FEditorViewportClient::IsShowingAspectRatioBarDisplay

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1365 · function

```
bool FEditorViewportClient::IsShowingAspectRatioBarDisplay() const
```

Результат определяет оператор == для левого операнда EngineShowFlags.CameraAspectRatioBars и правого операнда 1.

AST · строки 1365–1368

```
1367 Возвращает EngineShowFlags.CameraAspectRatioBars == 1
```

<a id="sym-1138711"></a>

## FEditorViewportClient::IsShowingSafeFrameBoxDisplay

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1370 · function

```
bool FEditorViewportClient::IsShowingSafeFrameBoxDisplay() const
```

Результат определяет оператор == для левого операнда EngineShowFlags.CameraSafeFrames и правого операнда 1.

AST · строки 1370–1373

```
1372 Возвращает EngineShowFlags.CameraSafeFrames == 1
```

<a id="sym-1138712"></a>

## FEditorViewportClient::GetNearClipPlane

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1376 · prototype

```
float FEditorViewportClient::GetNearClipPlane() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126286)

Комментарий исходника

```
Get the near clipping plane for this viewport.
```

<a id="sym-1138713"></a>

## FEditorViewportClient::OverrideNearClipPlane

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1379 · prototype

```
void FEditorViewportClient::OverrideNearClipPlane(float InNearPlane)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126287)

Комментарий исходника

```
Override the near clipping plane. Set to a negative value to disable the override.
```

<a id="sym-1138714"></a>

## FEditorViewportClient::GetFarClipPlaneOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1382 · prototype

```
float FEditorViewportClient::GetFarClipPlaneOverride() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126288)

Комментарий исходника

```
Get the far clipping plane override for this viewport.
```

<a id="sym-1138715"></a>

## FEditorViewportClient::OverrideFarClipPlane

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1385 · prototype

```
void FEditorViewportClient::OverrideFarClipPlane(const float InFarPlane)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126289)

Комментарий исходника

```
Override the far clipping plane. Set to a negative value to disable the override.
```

<a id="sym-1138716"></a>

## FEditorViewportClient::GetOrthographicNearPlaneOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1388 · prototype

```
TOptional<double> FEditorViewportClient::GetOrthographicNearPlaneOverride() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126290)

Комментарий исходника

```
Get the orthographic near plane override for this viewport.
```

<a id="sym-1138717"></a>

## FEditorViewportClient::SetOrthographicNearPlaneOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1391 · prototype

```
void FEditorViewportClient::SetOrthographicNearPlaneOverride(const TOptional<double> & InValue)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126291)

Комментарий исходника

```
Set the orthographic near plane override for this viewport.
```

<a id="sym-1138718"></a>

## FEditorViewportClient::GetOrthographicFarPlaneOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1394 · prototype

```
TOptional<double> FEditorViewportClient::GetOrthographicFarPlaneOverride() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126292)

Комментарий исходника

```
Get the orthographic far plane override for this viewport.
```

<a id="sym-1138719"></a>

## FEditorViewportClient::SetOrthographicFarPlaneOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1397 · prototype

```
void FEditorViewportClient::SetOrthographicFarPlaneOverride(const TOptional<double> & InValue)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126293)

Комментарий исходника

```
Set the orthographic far plane override for this viewport.
```

<a id="sym-1138720"></a>

## FEditorViewportClient::GetWorldBounds

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1400 · prototype

```
FBox FEditorViewportClient::GetWorldBounds() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126294)

Комментарий исходника

```
Gets the bounds of the world being represented.
```

<a id="sym-1138721"></a>

## FEditorViewportClient::UpdateHiddenCollisionDrawing

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1403 · prototype

```
void FEditorViewportClient::UpdateHiddenCollisionDrawing()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126313)

Комментарий исходника

```
When collision draw mode changes, this function allows hidden objects to be drawn, so hidden colliding objects can be seen
```

<a id="sym-1138722"></a>

## FEditorViewportClient::GetSceneDepthAtLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1405 · prototype

```
float FEditorViewportClient::GetSceneDepthAtLocation(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126295)

Комментарий исходника

```
Returns the scene depth at the given viewport X,Y
```

<a id="sym-1138723"></a>

## FEditorViewportClient::GetHitProxyObjectLocation

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1408 · prototype

```
FVector FEditorViewportClient::GetHitProxyObjectLocation(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126296)

Комментарий исходника

```
Returns the location of the object at the given viewport X,Y
```

<a id="sym-1138724"></a>

## FEditorViewportClient::GetViewModeParamNameMap

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1411 · function

```
TMap<int32,FName> & FEditorViewportClient::GetViewModeParamNameMap()
```

Границы Ctags · строки 1411–1411

```
1411 Возвращает ViewModeParamNameMap
```

<a id="sym-1138725"></a>

## FEditorViewportClient::ShowWidget

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1414 · prototype

```
void FEditorViewportClient::ShowWidget(const bool bShow)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126297)

Комментарий исходника

```
Show or hide the widget.
```

<a id="sym-1138726"></a>

## FEditorViewportClient::GetShowWidget

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1415 · function

```
bool FEditorViewportClient::GetShowWidget() const
```

AST · строки 1415–1415

```
1415 Возвращает bShowWidget
```

<a id="sym-1138727"></a>

## FEditorViewportClient::IsFlightCameraActive

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1422 · prototype

```
bool FEditorViewportClient::IsFlightCameraActive() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126159)

Комментарий исходника

```
Returns whether or not the flight camera is active

@return true if the flight camera is active
```

<a id="sym-1138728"></a>

## FEditorViewportClient::HandleToggleShowFlag

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1425 · prototype

```
void FEditorViewportClient::HandleToggleShowFlag(FEngineShowFlags::EShowFlag EngineShowFlagIndex)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126160)

Комментарий исходника

```
Delegate handler fired when a show flag is toggled
```

<a id="sym-1138729"></a>

## FEditorViewportClient::HandleIsShowFlagEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1428 · prototype

```
bool FEditorViewportClient::HandleIsShowFlagEnabled(FEngineShowFlags::EShowFlag EngineShowFlagIndex) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126161)

Комментарий исходника

```
Delegate handler fired to determine the state of a show flag
```

<a id="sym-1138730"></a>

## FEditorViewportClient::ChangeBufferVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1435 · prototype

```
void FEditorViewportClient::ChangeBufferVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126162)

Комментарий исходника

```
Changes the buffer visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138731"></a>

## FEditorViewportClient::IsBufferVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1443 · prototype

```
bool FEditorViewportClient::IsBufferVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126163)

Комментарий исходника

```
Checks if a buffer visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied buffer visualization mode is checked
```

<a id="sym-1138732"></a>

## FEditorViewportClient::GetCurrentBufferVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1448 · prototype

```
FText FEditorViewportClient::GetCurrentBufferVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126164)

Комментарий исходника

```
Returns the FText display name associated with CurrentBufferVisualizationMode.
```

<a id="sym-1138733"></a>

## FEditorViewportClient::ChangeNaniteVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1455 · prototype

```
void FEditorViewportClient::ChangeNaniteVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126165)

Комментарий исходника

```
Changes the Nanite visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138734"></a>

## FEditorViewportClient::IsNaniteVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1463 · prototype

```
bool FEditorViewportClient::IsNaniteVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126166)

Комментарий исходника

```
Checks if a Nanite visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied Nanite visualization mode is checked
```

<a id="sym-1138735"></a>

## FEditorViewportClient::GetCurrentNaniteVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1468 · prototype

```
FText FEditorViewportClient::GetCurrentNaniteVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126167)

Комментарий исходника

```
Returns the FText display name associated with CurrentNaniteVisualizationMode.
```

<a id="sym-1138736"></a>

## FEditorViewportClient::ChangeLumenVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1475 · prototype

```
void FEditorViewportClient::ChangeLumenVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126168)

Комментарий исходника

```
Changes the Lumen visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138737"></a>

## FEditorViewportClient::IsLumenVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1483 · prototype

```
bool FEditorViewportClient::IsLumenVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126169)

Комментарий исходника

```
Checks if a Lumen visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied Lumen visualization mode is checked
```

<a id="sym-1138738"></a>

## FEditorViewportClient::GetCurrentLumenVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1488 · prototype

```
FText FEditorViewportClient::GetCurrentLumenVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126170)

Комментарий исходника

```
Returns the FText display name associated with CurrentLumenVisualizationMode.
```

<a id="sym-1138739"></a>

## FEditorViewportClient::ChangeMegaLightsVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1495 · prototype

```
void FEditorViewportClient::ChangeMegaLightsVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126171)

Комментарий исходника

```
Changes the MegaLights visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138740"></a>

## FEditorViewportClient::IsMegaLightsVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1503 · prototype

```
bool FEditorViewportClient::IsMegaLightsVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126172)

Комментарий исходника

```
Checks if a MegaLights visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied MegaLights visualization mode is checked
```

<a id="sym-1138741"></a>

## FEditorViewportClient::GetCurrentMegaLightsVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1508 · prototype

```
FText FEditorViewportClient::GetCurrentMegaLightsVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126173)

Комментарий исходника

```
Returns the FText display name associated with CurrentMegaLightsVisualizationMode.
```

<a id="sym-1138742"></a>

## FEditorViewportClient::ChangeSubstrateVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1515 · prototype

```
void FEditorViewportClient::ChangeSubstrateVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126183)

Комментарий исходника

```
Changes the Substrate visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138743"></a>

## FEditorViewportClient::IsSubstrateVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1523 · prototype

```
bool FEditorViewportClient::IsSubstrateVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126184)

Комментарий исходника

```
Checks if a Substrate visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied Substrate visualization mode is checked
```

<a id="sym-1138744"></a>

## FEditorViewportClient::GetCurrentSubstrateVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1528 · prototype

```
FText FEditorViewportClient::GetCurrentSubstrateVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126185)

Комментарий исходника

```
Returns the FText display name associated with CurrentSubstrateVisualizationMode.
```

<a id="sym-1138745"></a>

## FEditorViewportClient::ChangeGroomVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1535 · prototype

```
void FEditorViewportClient::ChangeGroomVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126186)

Комментарий исходника

```
Changes the Groom visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138746"></a>

## FEditorViewportClient::IsGroomVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1543 · prototype

```
bool FEditorViewportClient::IsGroomVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126187)

Комментарий исходника

```
Checks if a Groom visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied Groom visualization mode is checked
```

<a id="sym-1138747"></a>

## FEditorViewportClient::GetCurrentGroomVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1548 · prototype

```
FText FEditorViewportClient::GetCurrentGroomVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126188)

Комментарий исходника

```
Returns the FText display name associated with CurrentGroomVisualizationMode.
```

<a id="sym-1138748"></a>

## FEditorViewportClient::ChangeVirtualShadowMapVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1555 · prototype

```
void FEditorViewportClient::ChangeVirtualShadowMapVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126174)

Комментарий исходника

```
Changes the virtual shadow map visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138749"></a>

## FEditorViewportClient::IsVirtualShadowMapVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1563 · prototype

```
bool FEditorViewportClient::IsVirtualShadowMapVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126175)

Комментарий исходника

```
Checks if a virtual shadow map visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied virtual shadow map visualization mode is checked
```

<a id="sym-1138750"></a>

## FEditorViewportClient::GetCurrentVirtualShadowMapVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1568 · prototype

```
FText FEditorViewportClient::GetCurrentVirtualShadowMapVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126176)

Комментарий исходника

```
Returns the FText display name associated with CurrentVirtualShadowMapVisualizationMode.
```

<a id="sym-1138751"></a>

## FEditorViewportClient::ChangeVirtualTextureVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1575 · prototype

```
void FEditorViewportClient::ChangeVirtualTextureVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126177)

Комментарий исходника

```
Changes the virtual texture visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138752"></a>

## FEditorViewportClient::IsVirtualTextureVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1583 · prototype

```
bool FEditorViewportClient::IsVirtualTextureVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126178)

Комментарий исходника

```
Checks if a virtual texture visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied virtual texture visualization mode is checked
```

<a id="sym-1138753"></a>

## FEditorViewportClient::GetCurrentVirtualTextureVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1588 · prototype

```
FText FEditorViewportClient::GetCurrentVirtualTextureVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126179)

Комментарий исходника

```
Returns the FText display name associated with CurrentVirtualTextureVisualizationMode.
```

<a id="sym-1138754"></a>

## FEditorViewportClient::ChangeActorColorationVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1595 · prototype

```
void FEditorViewportClient::ChangeActorColorationVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126180)

Комментарий исходника

```
Changes the actor coloration visualization mode for this viewport.

@param InName	The ID of the required visualization mode
```

<a id="sym-1138755"></a>

## FEditorViewportClient::IsActorColorationVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1603 · prototype

```
bool FEditorViewportClient::IsActorColorationVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126181)

Комментарий исходника

```
Checks if an actor coloration visualization mode is selected.

@param InName	The ID of the required visualization mode
@return	true if the supplied actor coloration visualization mode is checked
```

<a id="sym-1138756"></a>

## FEditorViewportClient::GetCurrentActorColorationVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1608 · prototype

```
FText FEditorViewportClient::GetCurrentActorColorationVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126182)

Комментарий исходника

```
Returns the FText display name associated with current actor coloration visualization mode.
```

<a id="sym-1138757"></a>

## FEditorViewportClient::IsVisualizeCalibrationMaterialEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1613 · prototype

```
bool FEditorViewportClient::IsVisualizeCalibrationMaterialEnabled() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126189)

Комментарий исходника

```
Returns whether visualize debug material is enabled.
```

<a id="sym-1138758"></a>

## FEditorViewportClient::ChangeRayTracingDebugVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1620 · prototype

```
void FEditorViewportClient::ChangeRayTracingDebugVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126190)

Комментарий исходника

```
Changes the ray tracing debug visualization mode for this viewport

@param InName	The ID of the required ray tracing debug visualization mode
```

<a id="sym-1138759"></a>

## FEditorViewportClient::IsRayTracingDebugVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1628 · prototype

```
bool FEditorViewportClient::IsRayTracingDebugVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126191)

Комментарий исходника

```
Checks if a ray tracing debug visualization mode is selected

@param InName	The ID of the required ray tracing debug visualization mode
@return	true if the supplied ray tracing debug visualization mode is checked
```

<a id="sym-1138760"></a>

## FEditorViewportClient::ChangeGPUSkinCacheVisualizationMode

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1635 · prototype

```
void FEditorViewportClient::ChangeGPUSkinCacheVisualizationMode(FName InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126192)

Комментарий исходника

```
Changes the GPU Skin Cache visualization mode for this viewport

@param InName	The ID of the required GPU Skin Cache visualization mode
```

<a id="sym-1138761"></a>

## FEditorViewportClient::IsGPUSkinCacheVisualizationModeSelected

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1643 · prototype

```
bool FEditorViewportClient::IsGPUSkinCacheVisualizationModeSelected(FName InName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126193)

Комментарий исходника

```
Checks if a GPU Skin Cache visualization mode is selected

@param InName	The ID of the required GPU Skin Cache visualization mode
@return	true if the supplied GPU Skin Cache visualization mode is checked
```

<a id="sym-1138762"></a>

## FEditorViewportClient::GetCurrentGPUSkinCacheVisualizationModeDisplayName

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1648 · prototype

```
FText FEditorViewportClient::GetCurrentGPUSkinCacheVisualizationModeDisplayName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126194)

Комментарий исходника

```
Returns the FText display name associated with CurrentGPUSkinCacheVisualizationMode.
```

<a id="sym-1138763"></a>

## FEditorViewportClient::SupportsPreviewResolutionFraction

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1651 · prototype

```
bool FEditorViewportClient::SupportsPreviewResolutionFraction() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126195)

Комментарий исходника

```
@return True if PreviewResolutionFraction is supported.
```

<a id="sym-1138764"></a>

## FEditorViewportClient::GetViewStatusForScreenPercentage

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1654 · prototype

```
EViewStatusForScreenPercentage FEditorViewportClient::GetViewStatusForScreenPercentage() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126196)

Комментарий исходника

```
@return the view status to select the corresponding default screen percentage behavior
```

<a id="sym-1138765"></a>

## FEditorViewportClient::GetDefaultPrimaryResolutionFractionTarget

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1657 · prototype

```
float FEditorViewportClient::GetDefaultPrimaryResolutionFractionTarget() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126197)

Комментарий исходника

```
@return default resolution fraction for UI based on display resolution and user settings.
```

<a id="sym-1138766"></a>

## FEditorViewportClient::IsPreviewingScreenPercentage

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1660 · prototype

```
bool FEditorViewportClient::IsPreviewingScreenPercentage() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126198)

Комментарий исходника

```
@return whether preview screen percentage for UI.
```

<a id="sym-1138767"></a>

## FEditorViewportClient::SetPreviewingScreenPercentage

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1663 · prototype

```
void FEditorViewportClient::SetPreviewingScreenPercentage(bool bIsPreviewing)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126199)

Комментарий исходника

```
Sets whether preview screen percentage for UI.
```

<a id="sym-1138768"></a>

## FEditorViewportClient::GetPreviewScreenPercentage

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1666 · prototype

```
int32 FEditorViewportClient::GetPreviewScreenPercentage() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126200)

Комментарий исходника

```
@return preview screen percentage for UI.
```

<a id="sym-1138769"></a>

## FEditorViewportClient::SetPreviewScreenPercentage

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1669 · prototype

```
void FEditorViewportClient::SetPreviewScreenPercentage(int32 PreviewScreenPercentage)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126201)

Комментарий исходника

```
Set preview screen percentage on UI behalf.
```

<a id="sym-1138770"></a>

## FEditorViewportClient::SupportsLowDPIPreview

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1672 · prototype

```
bool FEditorViewportClient::SupportsLowDPIPreview() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126202)

Комментарий исходника

```
@return True if DPI preview is supported.
```

<a id="sym-1138771"></a>

## FEditorViewportClient::IsLowDPIPreview

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1675 · prototype

```
bool FEditorViewportClient::IsLowDPIPreview() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126203)

Комментарий исходника

```
@return whether previewing for low DPI.
```

<a id="sym-1138772"></a>

## FEditorViewportClient::SetLowDPIPreview

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1678 · prototype

```
void FEditorViewportClient::SetLowDPIPreview(bool LowDPIPreview)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126204)

Комментарий исходника

```
Set whether previewing for low DPI.
```

<a id="sym-1138773"></a>

## FEditorViewportClient::GetMouseDeltaTracker

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1681 · function

```
FMouseDeltaTracker * FEditorViewportClient::GetMouseDeltaTracker() const
```

AST · строки 1681–1681

```
1681 Возвращает MouseDeltaTracker
```

<a id="sym-1138774"></a>

## FEditorViewportClient::GetCachedMouseX

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1683 · function

```
uint32 FEditorViewportClient::GetCachedMouseX() const
```

AST · строки 1683–1683

```
1683 Возвращает CachedMouseX
```

<a id="sym-1138775"></a>

## FEditorViewportClient::GetCachedMouseY

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1684 · function

```
uint32 FEditorViewportClient::GetCachedMouseY() const
```

AST · строки 1684–1684

```
1684 Возвращает CachedMouseY
```

<a id="sym-1138776"></a>

## FEditorViewportClient::ShouldScaleCameraSpeedByDistance

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1687 · prototype

```
bool FEditorViewportClient::ShouldScaleCameraSpeedByDistance() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126205)

Комментарий исходника

```
@return True if the camera speed should be scaled by its view distance.
```

<a id="sym-1138777"></a>

## FEditorViewportClient::EnableOverrideEngineShowFlags

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1695 · prototype

```
void FEditorViewportClient::EnableOverrideEngineShowFlags(TUniqueFunction<void (FEngineShowFlags &)> OverrideFunc)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126358)

Комментарий исходника

```
Enable customization of the EngineShowFlags for rendering. After calling this function,
the provided OverrideFunc will be passed a copy of .EngineShowFlags in ::Draw() just before rendering setup.
Changes made to the ShowFlags will be used for that frame but .EngineShowFlags will not be modified.
@param OverrideFunc custom override function that will be called every frame until override is disabled.
```

<a id="sym-1138778"></a>

## FEditorViewportClient::DisableOverrideEngineShowFlags

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1698 · prototype

```
void FEditorViewportClient::DisableOverrideEngineShowFlags()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126359)

Комментарий исходника

```
Disable EngineShowFlags override if enabled
```

<a id="sym-1138779"></a>

## FEditorViewportClient::IsEngineShowFlagsOverrideEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1701 · function

```
bool FEditorViewportClient::IsEngineShowFlagsOverrideEnabled() const
```

AST · строки 1701–1701

```
1701 Возвращает !! OverrideShowFlagsFunc
```

<a id="sym-1138780"></a>

## FEditorViewportClient::GetIsCurrentLevelEditingFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1703 · function

```
bool FEditorViewportClient::GetIsCurrentLevelEditingFocus() const
```

AST · строки 1703–1703

```
1703 Возвращает bIsCurrentLevelEditingFocus
```

<a id="sym-1138781"></a>

## FEditorViewportClient::SetIsCurrentLevelEditingFocus

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1704 · function

```
void FEditorViewportClient::SetIsCurrentLevelEditingFocus(bool bInIsCurrentLevelEditingFocus)
```

Выполняет присваивание bIsCurrentLevelEditingFocus из bInIsCurrentLevelEditingFocus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1704–1704

```
1704 Записывает в bIsCurrentLevelEditingFocus значение bInIsCurrentLevelEditingFocus
```

<a id="sym-1138782"></a>

## FEditorViewportClient::GetViewportNavigationHelper

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1706 · function

```
FViewportClientNavigationHelper * FEditorViewportClient::GetViewportNavigationHelper() const
```

AST · строки 1706–1709

```
1708 Возвращает ViewportNavigationHelper
```

<a id="sym-1138783"></a>

## FEditorViewportClient::TranslateViewportCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1714 · prototype

```
void FEditorViewportClient::TranslateViewportCamera(const FVector & InTranslation)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126302)

Комментарий исходника

```
Translates the viewport camera by the specified amount.
```

<a id="sym-1138784"></a>

## FEditorViewportClient::InvalidateViewportWidget

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1718 · prototype

```
void FEditorViewportClient::InvalidateViewportWidget()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126108)

Комментарий исходника

```
Invalidates the viewport widget (if valid) to register its active timer
```

<a id="sym-1138785"></a>

## FEditorViewportClient::PerspectiveCameraMoved

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1725 · function

```
void FEditorViewportClient::PerspectiveCameraMoved()
```

AST · строки 1725–1725

```
1725 Пустое тело функции.
```

<a id="sym-1138786"></a>

## FEditorViewportClient::ApplyDeltaToRotateWidget

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1728 · prototype

```
void FEditorViewportClient::ApplyDeltaToRotateWidget(const FRotator & InRot)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126245)

Комментарий исходника

```
Updates the rotate widget with the passed in delta rotation.
```

<a id="sym-1138787"></a>

## FEditorViewportClient::RedrawAllViewportsIntoThisScene

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1731 · prototype

```
void FEditorViewportClient::RedrawAllViewportsIntoThisScene()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126246)

Комментарий исходника

```
Invalidates this and other linked viewports (anything viewing the same scene)
```

<a id="sym-1138788"></a>

## FEditorViewportClient::UpdateViewportClientWindowDPIScale

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1734 · prototype

```
float FEditorViewportClient::UpdateViewportClientWindowDPIScale() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126355)

Комментарий исходника

```
FCommonViewportClient interface
```

<a id="sym-1138789"></a>

## FEditorViewportClient::UpdateAndApplyCursorVisibility

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1760 · prototype

```
void FEditorViewportClient::UpdateAndApplyCursorVisibility()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126277)

Комментарий исходника

```
Updates the visibility of the hardware and software cursors according to the viewport's state.
```

<a id="sym-1138790"></a>

## FEditorViewportClient::UpdateRequiredCursorVisibility

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1763 · prototype

```
void FEditorViewportClient::UpdateRequiredCursorVisibility()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126278)

Комментарий исходника

```
Setup the cursor visibility state we require and store in RequiredCursorVisibiltyAndAppearance struct
```

<a id="sym-1138791"></a>

## FEditorViewportClient::SetRequiredCursor

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1766 · prototype

```
void FEditorViewportClient::SetRequiredCursor(const bool bHardwareCursorVisible,const bool bSoftwareCursorVisible)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126279)

Комментарий исходника

```
Sets the required hardware and software cursor.
```

<a id="sym-1138792"></a>

## FEditorViewportClient::ApplyRequiredCursorVisibility

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1772 · prototype

```
void FEditorViewportClient::ApplyRequiredCursorVisibility(bool bUpdateSoftwareCursorPostion=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126280)

Комментарий исходника

```
Apply the required cursor visibility states from the RequiredCursorVisibiltyAndAppearance struct 
@param	View				True - Set the position of the software cursor if being made visible. This defaults to FALSE.
```

<a id="sym-1138793"></a>

## FEditorViewportClient::ShouldUseMoveCanvasMovement

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1774 · prototype

```
bool FEditorViewportClient::ShouldUseMoveCanvasMovement() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126224)

<a id="sym-1138794"></a>

## FEditorViewportClient::DrawAxes

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1785 · prototype

```
void FEditorViewportClient::DrawAxes(FViewport * Viewport,FCanvas * Canvas,const FRotator * InRotation=nullptr,EAxisList::Type InAxis=EAxisList::XYZ)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126225)

Комментарий исходника

```
Draws viewport axes

@param	InViewport		Viewport we're rendering into
@param	InCanvas		Canvas to draw on
@param	InRotation		Specifies the rotation to apply to the axes
@param	InAxis			Specifies which axes to draw
```

<a id="sym-1138795"></a>

## FEditorViewportClient::DrawScaleUnits

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1794 · prototype

```
void FEditorViewportClient::DrawScaleUnits(FViewport * Viewport,FCanvas * Canvas,const FSceneView & InView)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126229)

Комментарий исходника

```
Draws viewport scale units

@param	InViewport		Viewport we're rendering into
@param	InCanvas		Canvas to draw on
@param	InView			Scene view used for rendering
```

<a id="sym-1138796"></a>

## FEditorViewportClient::StartTrackingDueToInput

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1802 · prototype

```
void FEditorViewportClient::StartTrackingDueToInput(const struct FInputEventState & InputState,FSceneView & View)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126211)

Комментарий исходника

```
Starts tracking the mouse due to mouse input

@param InputState	The mouse and keyboard input state at the time the mouse input happened
@param View			The view of the scene in this viewport
```

<a id="sym-1138797"></a>

## FEditorViewportClient::ProcessClickInViewport

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1810 · prototype

```
void FEditorViewportClient::ProcessClickInViewport(const FInputEventState & InputState,FSceneView & View)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126212)

Комментарий исходника

```
Handles clicking in the viewport

@param InputState	The mouse and keyboard input state at the time the click happened
@param View			The view of the scene in this viewport
```

<a id="sym-1138798"></a>

## FEditorViewportClient::ProcessDoubleClickInViewport

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1818 · prototype

```
void FEditorViewportClient::ProcessDoubleClickInViewport(const struct FInputEventState & InputState,FSceneView & View)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126223)

Комментарий исходника

```
Handles double clicking in the viewport

@param InputState	The mouse and keyboard input state at the time the click happened
@param View			The view of the scene in this viewport
```

<a id="sym-1138799"></a>

## FEditorViewportClient::OnOrthoZoom

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1826 · prototype

```
void FEditorViewportClient::OnOrthoZoom(const struct FInputEventState & InputState,float Scale=1.0f)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126230)

Комментарий исходника

```
Called when a user zooms the ortho viewport

@param InputState	The current state of mouse and keyboard buttons
@param Scale			Allows modifying the default amount of zoom
```

<a id="sym-1138800"></a>

## FEditorViewportClient::OnDollyPerspectiveCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1833 · prototype

```
void FEditorViewportClient::OnDollyPerspectiveCamera(const struct FInputEventState & InputState)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126231)

Комментарий исходника

```
Called when a user dollys the perspective camera

@param InputState	The current state of mouse and keyboard buttons
```

<a id="sym-1138801"></a>

## FEditorViewportClient::OnChangeCameraSpeed

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1840 · prototype

```
void FEditorViewportClient::OnChangeCameraSpeed(const struct FInputEventState & InputState)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126232)

Комментарий исходника

```
Called when a user changes the camera speed

@param InputState	The current state of mouse and keyboard buttons
```

<a id="sym-1138802"></a>

## FEditorViewportClient::StopTracking

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1845 · prototype

```
void FEditorViewportClient::StopTracking()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126208)

Комментарий исходника

```
Stops any mouse tracking
```

<a id="sym-1138803"></a>

## FEditorViewportClient::AbortTracking

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1850 · prototype

```
void FEditorViewportClient::AbortTracking()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126209)

Комментарий исходника

```
Aborts mouse tracking (stop and cancel)
```

<a id="sym-1138804"></a>

## FEditorViewportClient::EnableCameraLock

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1853 · prototype

```
void FEditorViewportClient::EnableCameraLock(bool bEnable)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126304)

Комментарий исходника

```
Enables or disables camera lock *
```

<a id="sym-1138805"></a>

## FEditorViewportClient::GetJoystickState

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1858 · prototype

```
FCachedJoystickState * FEditorViewportClient::GetJoystickState(const uint32 InControllerID)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126305)

Комментарий исходника

```
Gets a joystick state cache for the specified controller ID
```

<a id="sym-1138806"></a>

## FEditorViewportClient::GetActiveSafeFrame

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1861 · function

```
bool FEditorViewportClient::GetActiveSafeFrame(float & OutAspectRatio) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1861–1861

```
1861 Возвращает false
```

<a id="sym-1138807"></a>

## FEditorViewportClient::CalculateEditorConstrainedViewRect

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1864 · prototype

```
bool FEditorViewportClient::CalculateEditorConstrainedViewRect(FSlateRect & OutSafeFrameRect,FViewport * InViewport,const float DPIScale)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126141)

Комментарий исходника

```
Helper function to calculate the safe frame rectangle on the current viewport
```

<a id="sym-1138808"></a>

## FEditorViewportClient::NudgeSelectedObjects

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1866 · function

```
void FEditorViewportClient::NudgeSelectedObjects(const struct FInputEventState & InputState)
```

AST · строки 1866–1866

```
1866 Пустое тело функции.
```

<a id="sym-1138809"></a>

## FEditorViewportClient::ShouldPanOrDollyCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1870 · prototype

```
bool FEditorViewportClient::ShouldPanOrDollyCamera() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126268)

Комментарий исходника

```
@return Whether or not the camera should be panned or dollied
```

<a id="sym-1138810"></a>

## FEditorViewportClient::ConditionalCheckHoveredHitProxy

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1872 · prototype

```
void FEditorViewportClient::ConditionalCheckHoveredHitProxy()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126301)

<a id="sym-1138811"></a>

## FEditorViewportClient::IsFlightCameraInputModeActive

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1875 · prototype

```
bool FEditorViewportClient::IsFlightCameraInputModeActive() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126272)

Комментарий исходника

```
Returns true if perspective flight camera input mode is currently active in this viewport
```

<a id="sym-1138812"></a>

## FEditorViewportClient::MoveViewportPerspectiveCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1879 · prototype

```
void FEditorViewportClient::MoveViewportPerspectiveCamera(const FVector & InDrag,const FRotator & InRot,bool bDollyCamera=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126303)

Комментарий исходника

```
Moves a perspective camera
```

<a id="sym-1138813"></a>

## FEditorViewportClient::UpdateCameraMovementFromJoystick

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1883 · prototype

```
void FEditorViewportClient::UpdateCameraMovementFromJoystick(const bool bRelativeMovement,FCameraControllerConfig & InConfig)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126125)

Комментарий исходника

```
Applies Joystick axis control to camera movement
```

<a id="sym-1138814"></a>

## FEditorViewportClient::UpdateCameraMovement

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1890 · prototype

```
void FEditorViewportClient::UpdateCameraMovement(float DeltaTime)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126136)

Комментарий исходника

```
Updates real-time camera movement.  Should be called every viewport tick!

@param	DeltaTime	Time interval in seconds since last update
```

<a id="sym-1138815"></a>

## FEditorViewportClient::ConsumeExternalCameraMovement

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1895 · prototype

```
bool FEditorViewportClient::ConsumeExternalCameraMovement()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126137)

Комментарий исходника

```
Updates the camera based on external movement sources.
```

<a id="sym-1138816"></a>

## FEditorViewportClient::OrbitPerspectiveCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1900 · prototype

```
void FEditorViewportClient::OrbitPerspectiveCamera(const FRotator & InOrbit)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126138)

Комментарий исходника

```
Directs the camera to orbit based on a screen space movement delta
```

<a id="sym-1138817"></a>

## FEditorViewportClient::DollyPerspectiveCamera

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1905 · prototype

```
void FEditorViewportClient::DollyPerspectiveCamera(double InDelta)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126139)

Комментарий исходника

```
Dollies the camera towards or away from its orbit point
```

<a id="sym-1138818"></a>

## FEditorViewportClient::UpdateLightingShowFlags

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1911 · prototype

```
void FEditorViewportClient::UpdateLightingShowFlags(FEngineShowFlags & InOutShowFlags)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126140)

Комментарий исходника

```
Forcibly disables lighting show flags if there are no lights in the scene, or restores lighting show
flags if lights are added to the scene.
```

<a id="sym-1138819"></a>

## FEditorViewportClient::ApplyEditorViewModeAdjustments

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1914 · prototype

```
void FEditorViewportClient::ApplyEditorViewModeAdjustments(FEngineShowFlags & InOut) const
```

Комментарий исходника

```
InOut might get adjusted depending on viewmode or viewport type
```

<a id="sym-1138820"></a>

## FEditorViewportClient::DrawSafeFrames

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1917 · prototype

```
void FEditorViewportClient::DrawSafeFrames(FViewport & Viewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126142)

Комментарий исходника

```
Renders the safe frame lines.
```

<a id="sym-1138821"></a>

## FEditorViewportClient::DrawSafeFrameQuad

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1919 · prototype

```
void FEditorViewportClient::DrawSafeFrameQuad(FCanvas & Canvas,FVector2D V1,FVector2D V2)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126143)

<a id="sym-1138822"></a>

## FEditorViewportClient::GetEngineShowFlags

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1921 · function

```
FEngineShowFlags * FEditorViewportClient::GetEngineShowFlags()
```

Применяет унарный оператор & к EngineShowFlags и возвращает результат.

AST · строки 1921–1924

```
1923 Возвращает &EngineShowFlags
```

<a id="sym-1138823"></a>

## FEditorViewportClient::SetStatEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1929 · prototype

```
int32 FEditorViewportClient::SetStatEnabled(const TCHAR * InName,const bool bEnable,const bool bAll=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126144)

Комментарий исходника

```
Set a specific stat to either enabled or disabled (returns true if there are any stats enabled)
```

<a id="sym-1138824"></a>

## FEditorViewportClient::HandleViewportStatCheckEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1932 · prototype

```
void FEditorViewportClient::HandleViewportStatCheckEnabled(const TCHAR * InName,bool & bOutCurrentEnabled,bool & bOutOthersEnabled)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126145)

Комментарий исходника

```
Delegate handler to see if a stat is enabled on this viewport
```

<a id="sym-1138825"></a>

## FEditorViewportClient::HandleViewportStatEnabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1935 · prototype

```
void FEditorViewportClient::HandleViewportStatEnabled(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126146)

Комментарий исходника

```
Delegate handler for when stats are enabled in a viewport
```

<a id="sym-1138826"></a>

## FEditorViewportClient::HandleViewportStatDisabled

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1938 · prototype

```
void FEditorViewportClient::HandleViewportStatDisabled(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126147)

Комментарий исходника

```
Delegate handler for when stats are disabled in a viewport
```

<a id="sym-1138827"></a>

## FEditorViewportClient::HandleViewportStatDisableAll

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1941 · prototype

```
void FEditorViewportClient::HandleViewportStatDisableAll(const bool bInAnyViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126148)

Комментарий исходника

```
Delegate handler for when all stats are disabled in a viewport
```

<a id="sym-1138828"></a>

## FEditorViewportClient::HandleWindowDPIScaleChanged

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1944 · prototype

```
void FEditorViewportClient::HandleWindowDPIScaleChanged(TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126149)

Комментарий исходника

```
Delegate handler for when a window DPI changes and we might need to adjust the scenes resolution
```

<a id="sym-1138829"></a>

## FEditorViewportClient::BeginCameraMovement

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1947 · function

```
void FEditorViewportClient::BeginCameraMovement(bool bHasMovement)
```

AST · строки 1947–1947

```
1947 Пустое тело функции.
```

<a id="sym-1138830"></a>

## FEditorViewportClient::EndCameraMovement

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1948 · function

```
void FEditorViewportClient::EndCameraMovement()
```

AST · строки 1948–1948

```
1948 Пустое тело функции.
```

<a id="sym-1138831"></a>

## FEditorViewportClient::GetMinimumOrthoZoom

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 1950 · prototype

```
float FEditorViewportClient::GetMinimumOrthoZoom() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126360)

<a id="sym-1138832"></a>

## FEditorViewportClient::FColorChannelMaskParams::FColorChannelMaskParams

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2065 · prototype

```
FEditorViewportClient::FColorChannelMaskParams::FColorChannelMaskParams()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126094)

<a id="sym-1138833"></a>

## FEditorViewportClient::FRealtimeOverride::FRealtimeOverride

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2223 · prototype

```
FEditorViewportClient::FRealtimeOverride::FRealtimeOverride(bool bInIsRealtime,FText InSystemDisplayName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1138834"></a>

## FEditorViewportClient::ICustomTemporalUpscalerData::~ICustomTemporalUpscalerData

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2262 · prototype

```
FEditorViewportClient::ICustomTemporalUpscalerData::~ICustomTemporalUpscalerData()
```

Явное объявление · строки 2262–2262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1138835"></a>

## FEditorViewportClient::GetCustomTemporalUpscalerData

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2265 · function

```
TSharedPtr<ICustomTemporalUpscalerData> FEditorViewportClient::GetCustomTemporalUpscalerData() const
```

AST · строки 2265–2268

```
2267 Возвращает CustomTemporalUpscalerData
```

<a id="sym-1138836"></a>

## FEditorViewportClient::SetCustomTemporalUpscalerData

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2270 · function

```
void FEditorViewportClient::SetCustomTemporalUpscalerData(TSharedPtr<ICustomTemporalUpscalerData> InCustomTemporalUpscalerData)
```

Выполняет присваивание CustomTemporalUpscalerData из InCustomTemporalUpscalerData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2270–2273

```
2272 Записывает в CustomTemporalUpscalerData значение InCustomTemporalUpscalerData
```

<a id="sym-1138837"></a>

## FEditorViewportClient::OnObjectTransacted

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2277 · prototype

```
void FEditorViewportClient::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & Event)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126361)

<a id="sym-1138838"></a>

## FEditorViewportClient::OnPostLoadMap

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2278 · prototype

```
void FEditorViewportClient::OnPostLoadMap(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126362)

<a id="sym-1138839"></a>

## FEditorViewportStats::Used

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2404 · prototype

```
void FEditorViewportStats::Used(Category InCategory)
```

Комментарий исходника

```
Used commits a single usage record for whichever category is sent to it.
```

<a id="sym-1138840"></a>

## FEditorViewportStats::BeginFrame

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2410 · prototype

```
void FEditorViewportStats::BeginFrame()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126368)

Комментарий исходника

```
Begins the frame for capturing using statements.  If nothing is logged between the begin and
end frame we reset the last using tracking variable in EndFrame.
```

<a id="sym-1138841"></a>

## FEditorViewportStats::Using

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2417 · prototype

```
void FEditorViewportStats::Using(Category InCategory)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126369)

Комментарий исходника

```
Using commits a single usage record for whichever category is sent to it only if it's different
from the last category that was sent to Using.  This should be used to capture usage data for modes
where it's difficult to tell when they ended.
```

<a id="sym-1138842"></a>

## FEditorViewportStats::NoOpUsing

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2422 · prototype

```
void FEditorViewportStats::NoOpUsing()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126370)

Комментарий исходника

```
Doesn't use anything, but ensures that the last using item is not reset.
```

<a id="sym-1138843"></a>

## FEditorViewportStats::EndFrame

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2428 · prototype

```
void FEditorViewportStats::EndFrame()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126371)

Комментарий исходника

```
Use EndEndUsing to manually reset the Using state so that the next call to Using will commit a new record.
Useful when you know a transition has occurred like the mouse button has been released.
```

<a id="sym-1138844"></a>

## FEditorViewportStats::SendUsageData

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2430 · prototype

```
void FEditorViewportStats::SendUsageData()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126372)

<a id="sym-1138845"></a>

## FEditorViewportStats::Initialize

Source/Editor/UnrealEd/Public/EditorViewportClient.h, строка 2433 · prototype

```
void FEditorViewportStats::Initialize()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126366)

<a id="sym-1138846"></a>

## FEditorViewportCommands::FEditorViewportCommands

Source/Editor/UnrealEd/Public/EditorViewportCommands.h, строка 25 · prototype

```
FEditorViewportCommands::FEditorViewportCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1138847"></a>

## FEditorViewportCommands::RegisterCommands

Source/Editor/UnrealEd/Public/EditorViewportCommands.h, строка 318 · prototype

```
void FEditorViewportCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126376)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-1138848"></a>

## GetViewModeOptionsMenuLabel

Source/Editor/UnrealEd/Public/EditorViewportCommands.h, строка 328 · prototype

```
FText GetViewModeOptionsMenuLabel(EViewModeIndex ViewModeIndex)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126377)

Комментарий исходника

```
Get the viewmode otions menu label.

@param	ViewModeIndex	The current viewmode, as the options change  per viewmode.

@return	The label.
```

<a id="sym-1138849"></a>

## BuildViewModeOptionsMenu

Source/Editor/UnrealEd/Public/EditorViewportCommands.h, строка 341 · prototype

```
TSharedRef<SWidget> BuildViewModeOptionsMenu(TSharedPtr<FUICommandList> CommandList,EViewModeIndex ViewModeIndex,ERHIFeatureLevel::Type FeatureLevel,TMap<int32,FName> & ParamNameMap)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126381)

Комментарий исходника

```
Build the viewmode otions menu.

@param	CommandList		The command list to be used with the menu builder.
@param	ViewModeIndex	The current viewmode, as the options change  per viewmode.
@param	FeatureLevel	The feature level to build the option menu for.
@param	ParamNameMaps	A map allowing to convert from each menu index to an asset name.

@return	The widget containing the viewmode options.
```

<a id="sym-1138850"></a>

## UE::UnrealEd::BuildViewModeOptionsMenu

Source/Editor/UnrealEd/Public/EditorViewportCommands.h, строка 359 · prototype

```
void UE::UnrealEd::BuildViewModeOptionsMenu(FMenuBuilder & InMenuBuilder,const FViewModeOptionsArgs & InArgs)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126382)

Комментарий исходника

```
Build the viewmode otions menu.

@param FMenuBuilder The menu builder to create the menu
@param FViewModeArgs The parameters to customize the view mode menu
```

<a id="sym-1138851"></a>

## FEditorViewportLayout2x2::MakeViewportLayout

Source/Editor/UnrealEd/Public/EditorViewportLayout2x2.h, строка 16 · prototype

```
TSharedRef<SWidget> FEditorViewportLayout2x2::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126384)

Комментарий исходника

```
IAssetEditorViewportLayoutConfiguration overrides
```

<a id="sym-1138852"></a>

## FEditorViewportLayout2x2::ReplaceWidget

Source/Editor/UnrealEd/Public/EditorViewportLayout2x2.h, строка 17 · prototype

```
void FEditorViewportLayout2x2::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126385)

<a id="sym-1138853"></a>

## FEditorViewportLayout2x2::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayout2x2.h, строка 18 · prototype

```
const FName & FEditorViewportLayout2x2::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126386)

<a id="sym-1138854"></a>

## FEditorViewportLayout2x2::SaveLayoutString

Source/Editor/UnrealEd/Public/EditorViewportLayout2x2.h, строка 19 · prototype

```
void FEditorViewportLayout2x2::SaveLayoutString(const FString & SpecificLayoutString) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126387)

<a id="sym-1138855"></a>

## FEditorViewportLayoutFourPanes::MakeViewportLayout

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 15 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanes::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126406)

Комментарий исходника

```
IAssetEditorViewportLayoutConfiguration overrides
```

<a id="sym-1138856"></a>

## FEditorViewportLayoutFourPanes::SaveLayoutString

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 16 · prototype

```
void FEditorViewportLayoutFourPanes::SaveLayoutString(const FString & SpecificLayoutString) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126407)

<a id="sym-1138857"></a>

## FEditorViewportLayoutFourPanes::ReplaceWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 17 · prototype

```
void FEditorViewportLayoutFourPanes::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126408)

<a id="sym-1138858"></a>

## FEditorViewportLayoutFourPanes::MakeFourPanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 20 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanes::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1138859"></a>

## FEditorViewportLayoutFourPanesLeft::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 35 · prototype

```
const FName & FEditorViewportLayoutFourPanesLeft::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126409)

<a id="sym-1138860"></a>

## FEditorViewportLayoutFourPanesLeft::MakeFourPanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 38 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesLeft::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126410)

<a id="sym-1138861"></a>

## FEditorViewportLayoutFourPanesRight::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 49 · prototype

```
const FName & FEditorViewportLayoutFourPanesRight::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126411)

<a id="sym-1138862"></a>

## FEditorViewportLayoutFourPanesRight::MakeFourPanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 52 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesRight::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126412)

<a id="sym-1138863"></a>

## FEditorViewportLayoutFourPanesTop::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 63 · prototype

```
const FName & FEditorViewportLayoutFourPanesTop::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126413)

<a id="sym-1138864"></a>

## FEditorViewportLayoutFourPanesTop::MakeFourPanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 66 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesTop::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126414)

<a id="sym-1138865"></a>

## FEditorViewportLayoutFourPanesBottom::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 77 · prototype

```
const FName & FEditorViewportLayoutFourPanesBottom::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126415)

<a id="sym-1138866"></a>

## FEditorViewportLayoutFourPanesBottom::MakeFourPanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutFourPanes.h, строка 80 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutFourPanesBottom::MakeFourPanelWidget(TSharedRef<SWidget> Viewport0,TSharedRef<SWidget> Viewport1,TSharedRef<SWidget> Viewport2,TSharedRef<SWidget> Viewport3,float PrimarySplitterPercentage,float SecondarySplitterPercentage0,float SecondarySplitterPercentage1)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126416)

<a id="sym-1138867"></a>

## FEditorViewportLayoutOnePane::MakeViewportLayout

Source/Editor/UnrealEd/Public/EditorViewportLayoutOnePane.h, строка 17 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutOnePane::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126417)

Комментарий исходника

```
IAssetEditorViewportLayoutConfiguration overrides
```

<a id="sym-1138868"></a>

## FEditorViewportLayoutOnePane::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutOnePane.h, строка 18 · prototype

```
const FName & FEditorViewportLayoutOnePane::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126418)

<a id="sym-1138869"></a>

## FEditorViewportLayoutOnePane::SaveLayoutString

Source/Editor/UnrealEd/Public/EditorViewportLayoutOnePane.h, строка 19 · prototype

```
void FEditorViewportLayoutOnePane::SaveLayoutString(const FString & SpecificLayoutString) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126419)

<a id="sym-1138870"></a>

## FEditorViewportLayoutOnePane::ReplaceWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutOnePane.h, строка 20 · prototype

```
void FEditorViewportLayoutOnePane::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126420)

<a id="sym-1138871"></a>

## FEditorViewportLayoutThreePanes::MakeViewportLayout

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 17 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanes::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126421)

Комментарий исходника

```
Creates the viewports and splitter for the two panes vertical layout
```

<a id="sym-1138872"></a>

## FEditorViewportLayoutThreePanes::SaveLayoutString

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 18 · prototype

```
void FEditorViewportLayoutThreePanes::SaveLayoutString(const FString & SpecificLayoutString) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126422)

<a id="sym-1138873"></a>

## FEditorViewportLayoutThreePanes::ReplaceWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 19 · prototype

```
void FEditorViewportLayoutThreePanes::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126423)

<a id="sym-1138874"></a>

## FEditorViewportLayoutThreePanes::MakeThreePanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 22 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanes::MakeThreePanelWidget(const TSharedRef<SWidget> & ViewportKey0,const TSharedRef<SWidget> & ViewportKey1,const TSharedRef<SWidget> & ViewportKey2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1138875"></a>

## FEditorViewportLayoutThreePanesLeft::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 37 · prototype

```
const FName & FEditorViewportLayoutThreePanesLeft::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126424)

<a id="sym-1138876"></a>

## FEditorViewportLayoutThreePanesLeft::MakeThreePanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 40 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesLeft::MakeThreePanelWidget(const TSharedRef<SWidget> & ViewportKey0,const TSharedRef<SWidget> & ViewportKey1,const TSharedRef<SWidget> & ViewportKey2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126425)

<a id="sym-1138877"></a>

## FEditorViewportLayoutThreePanesRight::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 51 · prototype

```
const FName & FEditorViewportLayoutThreePanesRight::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126426)

<a id="sym-1138878"></a>

## FEditorViewportLayoutThreePanesRight::MakeThreePanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 54 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesRight::MakeThreePanelWidget(const TSharedRef<SWidget> & ViewportKey0,const TSharedRef<SWidget> & ViewportKey1,const TSharedRef<SWidget> & ViewportKey2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126427)

<a id="sym-1138879"></a>

## FEditorViewportLayoutThreePanesTop::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 65 · prototype

```
const FName & FEditorViewportLayoutThreePanesTop::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126428)

<a id="sym-1138880"></a>

## FEditorViewportLayoutThreePanesTop::MakeThreePanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 68 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesTop::MakeThreePanelWidget(const TSharedRef<SWidget> & ViewportKey0,const TSharedRef<SWidget> & ViewportKey1,const TSharedRef<SWidget> & ViewportKey2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126429)

<a id="sym-1138881"></a>

## FEditorViewportLayoutThreePanesBottom::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 79 · prototype

```
const FName & FEditorViewportLayoutThreePanesBottom::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126430)

<a id="sym-1138882"></a>

## FEditorViewportLayoutThreePanesBottom::MakeThreePanelWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutThreePanes.h, строка 82 · prototype

```
TSharedRef<SWidget> FEditorViewportLayoutThreePanesBottom::MakeThreePanelWidget(const TSharedRef<SWidget> & ViewportKey0,const TSharedRef<SWidget> & ViewportKey1,const TSharedRef<SWidget> & ViewportKey2,float PrimarySplitterPercentage,float SecondarySplitterPercentage)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126431)

<a id="sym-1138883"></a>

## TEditorViewportLayoutTwoPanes::MakeViewportLayout

Source/Editor/UnrealEd/Public/EditorViewportLayoutTwoPanes.h, строка 17 · prototype

```
TSharedRef<SWidget> TEditorViewportLayoutTwoPanes::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126432)

<a id="sym-1138884"></a>

## TEditorViewportLayoutTwoPanes::ReplaceWidget

Source/Editor/UnrealEd/Public/EditorViewportLayoutTwoPanes.h, строка 18 · prototype

```
void TEditorViewportLayoutTwoPanes::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126433)

<a id="sym-1138885"></a>

## TEditorViewportLayoutTwoPanes::SaveLayoutString

Source/Editor/UnrealEd/Public/EditorViewportLayoutTwoPanes.h, строка 19 · prototype

```
void TEditorViewportLayoutTwoPanes::SaveLayoutString(const FString & SpecificLayoutString) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126434)

<a id="sym-1138886"></a>

## FEditorViewportLayoutTwoPanesVert::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutTwoPanes.h, строка 30 · prototype

```
const FName & FEditorViewportLayoutTwoPanesVert::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126435)

<a id="sym-1138887"></a>

## FEditorViewportLayoutTwoPanesHoriz::GetLayoutTypeName

Source/Editor/UnrealEd/Public/EditorViewportLayoutTwoPanes.h, строка 38 · prototype

```
const FName & FEditorViewportLayoutTwoPanesHoriz::GetLayoutTypeName() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126436)

<a id="sym-1138888"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal(UWorld *,FOnGetWorld)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (UWorld *,FOnGetWorld). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1138889"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsObjectSelectableInViewport,UObject *)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsObjectSelectableInViewport,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1138890"></a>

## FEditorViewportSelectability::RegisterObjectSelectablePredicate

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 40 · prototype

```
UE_API FDelegateHandle FEditorViewportSelectability::RegisterObjectSelectablePredicate(const FOnIsObjectSelectableInViewport & InPredicate)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126437)

Комментарий исходника

```
Registers an additional viewport selectability predicate that is ANDed with the primary predicate.
```

<a id="sym-1138891"></a>

## FEditorViewportSelectability::UnregisterObjectSelectablePredicate

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 43 · prototype

```
UE_API void FEditorViewportSelectability::UnregisterObjectSelectablePredicate(const FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126438)

Комментарий исходника

```
Unregisters a predicate previously registered with RegisterObjectSelectablePredicate.
```

<a id="sym-1138892"></a>

## FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 46 · prototype

```
UE_API bool FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates(UObject * const InObject)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126439)

Комментарий исходника

```
Evaluates the registered additional viewport selectability predicates for an object.
```

<a id="sym-1138893"></a>

## FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 49 · prototype

```
UE_API bool FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates(HHitProxy * const InHitProxy)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126440)

Комментарий исходника

```
Evaluates the registered additional viewport selectability predicates for an hit proxy.
```

<a id="sym-1138894"></a>

## FEditorViewportSelectability::UpdatePrimitiveVisuals

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 52 · prototype

```
UE_API void FEditorViewportSelectability::UpdatePrimitiveVisuals(const bool bInSelectedLimited,UPrimitiveComponent * const InPrimitive,const TOptional<FColor> & InColor=TOptional<FColor> ())
```

[Разбор связанной реализации](symbols-1127.md#sym-1126445)

Комментарий исходника

```
Updates a single primitive component's hovered state and visuals.
```

<a id="sym-1138895"></a>

## FEditorViewportSelectability::UpdateHoveredPrimitive

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 55 · prototype

```
UE_API bool FEditorViewportSelectability::UpdateHoveredPrimitive(const bool bInSelectedLimited,UPrimitiveComponent * const InPrimitiveComponent,TMap<TWeakObjectPtr<UPrimitiveComponent>,TOptional<FColor>> & InOutHoveredPrimitiveComponents,const TFunctionRef<bool (UObject *)> & InSelectablePredicate)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126446)

Комментарий исходника

```
Updates a list of hovered primitive component's hovered state and visuals
```

<a id="sym-1138896"></a>

## FEditorViewportSelectability::UpdateHoveredActorPrimitives

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 61 · prototype

```
UE_API bool FEditorViewportSelectability::UpdateHoveredActorPrimitives(const bool bInSelectedLimited,AActor * const InActor,TMap<TWeakObjectPtr<UPrimitiveComponent>,TOptional<FColor>> & InOutHoveredPrimitiveComponents,const TFunctionRef<bool (UObject *)> & InSelectablePredicate)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126447)

Комментарий исходника

```
Updates an actors hovered state and visuals.
```

<a id="sym-1138897"></a>

## FEditorViewportSelectability::GetLimitedSelectionText

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 66 · prototype

```
UE_API FText FEditorViewportSelectability::GetLimitedSelectionText(const TSharedPtr<FUICommandInfo> & InToggleAction,const FText & InDefaultText=DefaultLimitedSelectionText)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126476)

<a id="sym-1138898"></a>

## FEditorViewportSelectability::DrawEnabledTextNotice

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 68 · prototype

```
UE_API void FEditorViewportSelectability::DrawEnabledTextNotice(FCanvas * const InCanvas,const FText & InText)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126475)

<a id="sym-1138899"></a>

## FEditorViewportSelectability::FEditorViewportSelectability

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 70 · prototype

```
FEditorViewportSelectability::FEditorViewportSelectability()
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1138900"></a>

## FEditorViewportSelectability::FEditorViewportSelectability

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 71 · prototype

```
UE_API FEditorViewportSelectability::FEditorViewportSelectability(const FOnGetWorld & InOnGetWorld,const FOnIsObjectSelectableInViewport & InOnIsObjectSelectableInViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126442)

<a id="sym-1138901"></a>

## FEditorViewportSelectability::EnableLimitedSelection

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 74 · prototype

```
UE_API void FEditorViewportSelectability::EnableLimitedSelection(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126443)

Комментарий исходника

```
Enables or disables the selectability tool
```

<a id="sym-1138902"></a>

## FEditorViewportSelectability::IsSelectionLimited

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 76 · function

```
bool FEditorViewportSelectability::IsSelectionLimited() const
```

AST · строки 76–79

```
78 Возвращает bSelectionLimited
```

<a id="sym-1138903"></a>

## FEditorViewportSelectability::IsObjectSelectableInViewport

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 82 · prototype

```
UE_API bool FEditorViewportSelectability::IsObjectSelectableInViewport(UObject * const InObject) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126444)

Комментарий исходника

```
@return True if the specified object is selectable in the viewport and not made unselectable by the Sequencer selection limiting.
```

<a id="sym-1138904"></a>

## FEditorViewportSelectability::UpdateSelectionLimitedVisuals

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 85 · prototype

```
UE_API void FEditorViewportSelectability::UpdateSelectionLimitedVisuals(const bool bInClearHovered)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126451)

Комментарий исходника

```
Updates hover visual states based on current selection limiting settings
```

<a id="sym-1138905"></a>

## FEditorViewportSelectability::DeselectNonSelectableActors

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 87 · prototype

```
UE_API void FEditorViewportSelectability::DeselectNonSelectableActors()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126452)

<a id="sym-1138906"></a>

## FEditorViewportSelectability::GetCursorForHovered

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 89 · prototype

```
UE_API bool FEditorViewportSelectability::GetCursorForHovered(EMouseCursor::Type & OutCursor) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126459)

<a id="sym-1138907"></a>

## FEditorViewportSelectability::UpdateHoverFromHitProxy

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 91 · prototype

```
UE_API void FEditorViewportSelectability::UpdateHoverFromHitProxy(HHitProxy * const InHitProxy)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126460)

<a id="sym-1138908"></a>

## FEditorViewportSelectability::HandleClick

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 93 · prototype

```
UE_API bool FEditorViewportSelectability::HandleClick(FEditorViewportClient * const InViewportClient,HHitProxy * const InHitProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126461)

<a id="sym-1138909"></a>

## FEditorViewportSelectability::StartTracking

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 95 · prototype

```
UE_API void FEditorViewportSelectability::StartTracking(FEditorViewportClient * const InViewportClient,FViewport * const InViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126463)

<a id="sym-1138910"></a>

## FEditorViewportSelectability::EndTracking

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 96 · prototype

```
UE_API void FEditorViewportSelectability::EndTracking(FEditorViewportClient * const InViewportClient,FViewport * const InViewport)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126464)

<a id="sym-1138911"></a>

## FEditorViewportSelectability::BoxSelectWorldActors

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 99 · prototype

```
UE_API bool FEditorViewportSelectability::BoxSelectWorldActors(FBox & InBox,FEditorViewportClient * const InEditorViewportClient,const bool bInSelect)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126465)

Комментарий исходника

```
Selects or deselects all actors in a level world that are inside a defined box.
```

<a id="sym-1138912"></a>

## FEditorViewportSelectability::FrustumSelectWorldActors

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 101 · prototype

```
UE_API bool FEditorViewportSelectability::FrustumSelectWorldActors(const FConvexVolume & InFrustum,FEditorViewportClient * const InEditorViewportClient,const bool bInSelect)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126470)

Комментарий исходника

```
Selects or deselects all actors in a level world that are inside a defined convex volume.
```

<a id="sym-1138913"></a>

## FEditorViewportSelectability::GetAdditionalObjectSelectablePredicates

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 104 · prototype

```
UE_API TMap<FDelegateHandle,FOnIsObjectSelectableInViewport> & FEditorViewportSelectability::GetAdditionalObjectSelectablePredicates()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126441)

<a id="sym-1138914"></a>

## FEditorViewportSelectability::IsActorSelectableClass

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 106 · prototype

```
UE_API bool FEditorViewportSelectability::IsActorSelectableClass(const AActor & InActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126456)

<a id="sym-1138915"></a>

## FEditorViewportSelectability::IsActorInLevelHiddenLayer

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 108 · prototype

```
UE_API bool FEditorViewportSelectability::IsActorInLevelHiddenLayer(const AActor & InActor,FLevelEditorViewportClient * const InLevelEditorViewportClient)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126457)

<a id="sym-1138916"></a>

## FEditorViewportSelectability::GetTypedWorldElementFromActor

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 110 · prototype

```
UE_API TTypedElement<ITypedElementWorldInterface> FEditorViewportSelectability::GetTypedWorldElementFromActor(const AActor & InActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126458)

<a id="sym-1138917"></a>

## FEditorViewportSelectability::SelectActorsByPredicate

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 121 · prototype

```
UE_API bool FEditorViewportSelectability::SelectActorsByPredicate(UWorld * const InWorld,const bool bInSelect,const bool bInClearSelection,const TFunctionRef<bool (AActor *)> InPredicate,const TArray<AActor * > & InActors={})
```

[Разбор связанной реализации](symbols-1127.md#sym-1126454)

Комментарий исходника

```
Selects or deselects actors in a world. If no actors are specified, uses all the actors in the level.

@param InPredicate Function to use to check if the actor should be selected/deselected
@param InActors Optional list of actors to selected/deselected
@param bInSelect If true, selects the actors. If false, deselects the actors
@param bInClearSelection If true, clears the current selection before selecting the new actors
@return True if atleast one new actor was selected/deselected
```

<a id="sym-1138918"></a>

## FEditorViewportSelectability::UpdateHoveredActorPrimitives

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 128 · prototype

```
UE_API void FEditorViewportSelectability::UpdateHoveredActorPrimitives(AActor * const InActor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126449)

Комментарий исходника

```
Updates an actors hovered state and visuals.
```

<a id="sym-1138919"></a>

## FEditorViewportSelectability::GetLevelEditorSelectionSet

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 130 · prototype

```
UE_API UTypedElementSelectionSet * FEditorViewportSelectability::GetLevelEditorSelectionSet()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126477)

<a id="sym-1138920"></a>

## FEditorViewportSelectability::IsTypedElementSelectable

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 132 · prototype

```
UE_API bool FEditorViewportSelectability::IsTypedElementSelectable(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126478)

<a id="sym-1138921"></a>

## FEditorViewportSelectability::GetSelectionElements

Source/Editor/UnrealEd/Public/EditorViewportSelectability.h, строка 134 · prototype

```
UE_API void FEditorViewportSelectability::GetSelectionElements(AActor * const InActor,const TFunctionRef<void (const TTypedElement<ITypedElementWorldInterface> &)> InPredicate)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126479)

<a id="sym-1138922"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 12 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnIsViewportSelectionLimited)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsViewportSelectionLimited). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1138923"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsObjectSelectableInViewport,UObject *)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsObjectSelectableInViewport,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1138924"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(FText,FOnGetViewportSelectionLimitedText)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetViewportSelectionLimitedText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1138925"></a>

## FEditorViewportSelectabilityBridge::FEditorViewportSelectabilityBridge

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 23 · prototype

```
FEditorViewportSelectabilityBridge::FEditorViewportSelectabilityBridge()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1138926"></a>

## FEditorViewportSelectabilityBridge::FEditorViewportSelectabilityBridge

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 24 · prototype

```
UE_API FEditorViewportSelectabilityBridge::FEditorViewportSelectabilityBridge(const TWeakPtr<FEditorViewportClient> & InEditorViewportClientWeak)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126480)

<a id="sym-1138927"></a>

## FEditorViewportSelectabilityBridge::OnIsViewportSelectionLimited

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 27 · prototype

```
UE_API FOnIsViewportSelectionLimited & FEditorViewportSelectabilityBridge::OnIsViewportSelectionLimited()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126481)

Комментарий исходника

```
@return Delegate used to check if viewport selection is limited
```

<a id="sym-1138928"></a>

## FEditorViewportSelectabilityBridge::IsViewportSelectionLimited

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 28 · prototype

```
UE_API bool FEditorViewportSelectabilityBridge::IsViewportSelectionLimited() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126484)

<a id="sym-1138929"></a>

## FEditorViewportSelectabilityBridge::OnGetIsObjectSelectableInViewport

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 31 · prototype

```
UE_API FOnIsObjectSelectableInViewport & FEditorViewportSelectabilityBridge::OnGetIsObjectSelectableInViewport()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126482)

Комментарий исходника

```
@return Delegate used to check if an object is selectable in the viewport
```

<a id="sym-1138930"></a>

## FEditorViewportSelectabilityBridge::IsObjectSelectableInViewport

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 33 · prototype

```
UE_API bool FEditorViewportSelectabilityBridge::IsObjectSelectableInViewport(UObject * const InObject) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126485)

Комментарий исходника

```
@return True if the specified object is selectable in the viewport and not made unselectable by the Sequencer selection limiting
```

<a id="sym-1138931"></a>

## FEditorViewportSelectabilityBridge::OnGetViewportSelectionLimitedText

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 36 · prototype

```
UE_API FOnGetViewportSelectionLimitedText & FEditorViewportSelectabilityBridge::OnGetViewportSelectionLimitedText()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126483)

Комментарий исходника

```
@return Delegate used to get the text to display in the viewport when selection is limited
```

<a id="sym-1138932"></a>

## FEditorViewportSelectabilityBridge::GetViewportSelectionLimitedText

Source/Editor/UnrealEd/Public/EditorViewportSelectabilityBridge.h, строка 37 · prototype

```
UE_API FText FEditorViewportSelectabilityBridge::GetViewportSelectionLimitedText() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126486)

<a id="sym-1138933"></a>

## FEditorViewportTabContent::GetLayoutString

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 21 · function

```
const FString & FEditorViewportTabContent::GetLayoutString() const
```

Границы Ctags · строки 21–24

```
23 Возвращает LayoutString
```

<a id="sym-1138934"></a>

## FEditorViewportTabContent::GetActiveViewportLayout

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 26 · function

```
const TSharedPtr<FEditorViewportLayout> FEditorViewportTabContent::GetActiveViewportLayout() const
```

AST · строки 26–29

```
28 Возвращает ActiveViewportLayout
```

<a id="sym-1138935"></a>

## FEditorViewportTabContent::ConstructViewportLayoutByTypeName

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 31 · prototype

```
TSharedPtr<FEditorViewportLayout> FEditorViewportTabContent::ConstructViewportLayoutByTypeName(const FName & TypeName,bool bSwitchingLayouts)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126487)

<a id="sym-1138936"></a>

## FEditorViewportTabContent::Initialize

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 33 · prototype

```
void FEditorViewportTabContent::Initialize(AssetEditorViewportFactoryFunction Func,TSharedPtr<SDockTab> InParentTab,const FString & InLayoutString)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126488)

<a id="sym-1138937"></a>

## FEditorViewportTabContent::CreateSlateViewport

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 35 · prototype

```
TSharedPtr<SAssetEditorViewport> FEditorViewportTabContent::CreateSlateViewport(FName InTypeName,const FAssetEditorViewportConstructionArgs & ConstructionArgs) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126489)

<a id="sym-1138938"></a>

## FEditorViewportTabContent::SetViewportConfiguration

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 42 · prototype

```
void FEditorViewportTabContent::SetViewportConfiguration(const FName & ConfigurationName)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126490)

Комментарий исходника

```
Sets the current layout by changing the contained layout object

@param ConfigurationName		The name of the layout (for the names in namespace EditorViewportConfigurationNames)
```

<a id="sym-1138939"></a>

## FEditorViewportTabContent::GetFirstViewport

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 44 · prototype

```
TSharedPtr<SEditorViewport> FEditorViewportTabContent::GetFirstViewport()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126492)

<a id="sym-1138940"></a>

## FEditorViewportTabContent::UpdateViewportTabWidget

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 46 · prototype

```
void FEditorViewportTabContent::UpdateViewportTabWidget()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126493)

<a id="sym-1138941"></a>

## FEditorViewportTabContent::SaveConfig

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 49 · prototype

```
void FEditorViewportTabContent::SaveConfig() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126491)

Комментарий исходника

```
Save any configuration required to persist state for this viewport layout
```

<a id="sym-1138942"></a>

## FEditorViewportTabContent::RefreshViewportConfiguration

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 55 · prototype

```
void FEditorViewportTabContent::RefreshViewportConfiguration()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126494)

Комментарий исходника

```
Refresh the current layout.
@note Does not save config
```

<a id="sym-1138943"></a>

## FEditorViewportTabContent::FindViewportCreationFactory

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 63 · prototype

```
const AssetEditorViewportFactoryFunction * FEditorViewportTabContent::FindViewportCreationFactory(FName InTypeName) const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126495)

Комментарий исходника

```
Attempt to find a viewport creation factory function in the set of registered factory functions.

@param InTypeName The name of the viewport creation factory to find.
@returns the creation function if one is found with the given typename, otherwise nullptr.
```

<a id="sym-1138944"></a>

## FEditorViewportTabContent::FactoryViewportLayout

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 66 · prototype

```
TSharedPtr<FEditorViewportLayout> FEditorViewportTabContent::FactoryViewportLayout(bool bIsSwitchingLayouts)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126497)

<a id="sym-1138945"></a>

## FEditorViewportTabContent::GetLayoutTypeNameFromLayoutString

Source/Editor/UnrealEd/Public/EditorViewportTabContent.h, строка 67 · prototype

```
FName FEditorViewportTabContent::GetLayoutTypeNameFromLayoutString() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126496)

<a id="sym-1138946"></a>

## FEditorViewportTypeDefinition::FromType

Source/Editor/UnrealEd/Public/EditorViewportTypeDefinition.h, строка 17 · function

```
FEditorViewportTypeDefinition FEditorViewportTypeDefinition::FromType(const TSharedPtr<FUICommandInfo> & ActivationCommand)
```

AST · строки 17–22

```
19 Возвращает FViewportTypeDefinition([](const FAssetEditorViewportConstructionArgs& Args) -> TSharedRef<IEditorViewportLayoutEntity> { return MakeShareable(new T(Args)); }, ActivationCommand)
```

<a id="sym-1138947"></a>

## FEditorViewportTypeDefinition::FromType::__anonff1dae700102

Source/Editor/UnrealEd/Public/EditorViewportTypeDefinition.h, строка 19 · function

```
TSharedRef<IEditorViewportLayoutEntity> FEditorViewportTypeDefinition::FromType::__anonff1dae700102(const FAssetEditorViewportConstructionArgs& Args)
```

Лямбда AST · строки 19–21

```
19 Захват лямбды — []
20 Возвращает MakeShareable(new T(Args))
```

<a id="sym-1138948"></a>

## FEditorViewportTypeDefinition::FEditorViewportTypeDefinition

Source/Editor/UnrealEd/Public/EditorViewportTypeDefinition.h, строка 24 · function

```
FEditorViewportTypeDefinition::FEditorViewportTypeDefinition(const FFactoryFunctionType & InFactoryFunction,const TSharedPtr<FUICommandInfo> & InActivationCommand)
```

AST · строки 24–27

```
25 Инициализирует — : ActivationCommand(InActivationCommand) , FactoryFunction(InFactoryFunction)
27 Пустое тело функции.
```

<a id="sym-1138949"></a>

## UEditorWorldExtension::UEditorWorldExtension

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 50 · prototype

```
UEditorWorldExtension::UEditorWorldExtension()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126498)

Комментарий исходника

```
Default constructor
```

<a id="sym-1138950"></a>

## UEditorWorldExtension::~UEditorWorldExtension

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 53 · prototype

```
UEditorWorldExtension::~UEditorWorldExtension()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126499)

Комментарий исходника

```
Default destructor
```

<a id="sym-1138951"></a>

## UEditorWorldExtension::Init

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 56 · function

```
void UEditorWorldExtension::Init()
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1138952"></a>

## UEditorWorldExtension::Shutdown

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 59 · function

```
void UEditorWorldExtension::Shutdown()
```

Границы Ctags · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1138953"></a>

## UEditorWorldExtension::Tick

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 62 · function

```
void UEditorWorldExtension::Tick(float DeltaSeconds)
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1138954"></a>

## UEditorWorldExtension::InputKey

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 64 · prototype

```
bool UEditorWorldExtension::InputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126500)

<a id="sym-1138955"></a>

## UEditorWorldExtension::InputAxis

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 65 · prototype

```
bool UEditorWorldExtension::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126501)

<a id="sym-1138956"></a>

## UEditorWorldExtension::GetWorld

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 68 · prototype

```
UWorld * UEditorWorldExtension::GetWorld() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126502)

Комментарий исходника

```
Gets the world owning this extension
```

<a id="sym-1138957"></a>

## UEditorWorldExtension::GetLastEditorWorld

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 71 · prototype

```
UWorld * UEditorWorldExtension::GetLastEditorWorld() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126503)

Комментарий исходника

```
Gets the world owning this extension's non-PIE valid actors when current world is a play world
```

<a id="sym-1138958"></a>

## UEditorWorldExtension::SpawnTransientSceneActor

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 75 · function

```
T * UEditorWorldExtension::SpawnTransientSceneActor(const FString & ActorName,const bool bWithSceneComponent=false,const EObjectFlags InObjectFlags=EObjectFlags::RF_Transient|EObjectFlags::RF_DuplicateTransient,const bool bValidForPIE=false)
```

AST · строки 75–78

```
77 Возвращает CastChecked<T>(SpawnTransientSceneActor(T::StaticClass(), ActorName, bWithSceneComponent, InObjectFlags, bValidForPIE))
```

<a id="sym-1138959"></a>

## UEditorWorldExtension::SpawnTransientSceneActor

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 81 · prototype

```
AActor * UEditorWorldExtension::SpawnTransientSceneActor(TSubclassOf<AActor> ActorClass,const FString & ActorName,const bool bWithSceneComponent=false,const EObjectFlags InObjectFlags=EObjectFlags::RF_Transient|EObjectFlags::RF_DuplicateTransient,const bool bValidForPIE=false)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126504)

Комментарий исходника

```
Spawns a transient actor that we can use in the current world of this extension
```

<a id="sym-1138960"></a>

## UEditorWorldExtension::DestroyTransientActor

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 84 · prototype

```
void UEditorWorldExtension::DestroyTransientActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126505)

Комментарий исходника

```
Destroys a transient actor we created earlier
```

<a id="sym-1138961"></a>

## UEditorWorldExtension::SetActive

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 87 · prototype

```
void UEditorWorldExtension::SetActive(const bool bInActive)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126506)

Комментарий исходника

```
Sets if this extension should be ticked.
```

<a id="sym-1138962"></a>

## UEditorWorldExtension::IsActive

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 90 · prototype

```
bool UEditorWorldExtension::IsActive() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126507)

Комментарий исходника

```
If this extension is currently being ticked.
```

<a id="sym-1138963"></a>

## UEditorWorldExtension::GetOwningCollection

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 93 · prototype

```
UEditorWorldExtensionCollection * UEditorWorldExtension::GetOwningCollection()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126508)

Комментарий исходника

```
Get the owning collection of extensions
```

<a id="sym-1138964"></a>

## UEditorWorldExtension::ExecCommand

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 96 · prototype

```
bool UEditorWorldExtension::ExecCommand(const FString & InCommand)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126509)

Комментарий исходника

```
Executes command
```

<a id="sym-1138965"></a>

## UEditorWorldExtension::TransitionWorld

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 101 · prototype

```
void UEditorWorldExtension::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126510)

Комментарий исходника

```
Reparent actors to a new world
```

<a id="sym-1138966"></a>

## UEditorWorldExtension::EnteredSimulateInEditor

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 104 · function

```
void UEditorWorldExtension::EnteredSimulateInEditor()
```

Границы Ctags · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1138967"></a>

## UEditorWorldExtension::LeftSimulateInEditor

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 107 · function

```
void UEditorWorldExtension::LeftSimulateInEditor(UWorld * SimulateWorld)
```

Границы Ctags · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1138968"></a>

## UEditorWorldExtension::ReparentActor

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 115 · prototype

```
void UEditorWorldExtension::ReparentActor(AActor * Actor,UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126511)

Комментарий исходника

```
Reparent the actors to a new world.
```

<a id="sym-1138969"></a>

## UEditorWorldExtension::InitInternal

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 118 · prototype

```
void UEditorWorldExtension::InitInternal(UEditorWorldExtensionCollection * InOwningExtensionsCollection)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126512)

Комментарий исходника

```
Let the FEditorWorldExtensionCollection set the world of this extension before init
```

<a id="sym-1138970"></a>

## UEditorWorldExtensionCollection::UEditorWorldExtensionCollection

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 139 · prototype

```
UEditorWorldExtensionCollection::UEditorWorldExtensionCollection()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126513)

Комментарий исходника

```
Default constructor
```

<a id="sym-1138971"></a>

## UEditorWorldExtensionCollection::~UEditorWorldExtensionCollection

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 142 · prototype

```
UEditorWorldExtensionCollection::~UEditorWorldExtensionCollection()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126514)

Комментарий исходника

```
Default destructor
```

<a id="sym-1138972"></a>

## UEditorWorldExtensionCollection::GetWorld

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 145 · prototype

```
UWorld * UEditorWorldExtensionCollection::GetWorld() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126515)

Комментарий исходника

```
Gets the world from the world context
```

<a id="sym-1138973"></a>

## UEditorWorldExtensionCollection::GetLastEditorWorld

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 148 · prototype

```
UWorld * UEditorWorldExtensionCollection::GetLastEditorWorld() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126516)

Комментарий исходника

```
Gets the last editor world, will only be non-null when current world is a play world.
```

<a id="sym-1138974"></a>

## UEditorWorldExtensionCollection::AddExtension

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 154 · prototype

```
UEditorWorldExtension * UEditorWorldExtensionCollection::AddExtension(TSubclassOf<UEditorWorldExtension> EditorExtensionClass)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126517)

Комментарий исходника

```
Checks if the passed extension already exists and creates one if it doesn't.
@param EditorExtensionClass the subclass of an extension to create if necessary and add.
```

<a id="sym-1138975"></a>

## UEditorWorldExtensionCollection::AddExtension

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 160 · prototype

```
void UEditorWorldExtensionCollection::AddExtension(UEditorWorldExtension * EditorExtension)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126518)

Комментарий исходника

```
Adds an extension to the collection
@param	EditorExtension			The UEditorExtension that will be created, initialized and added to the collection.
```

<a id="sym-1138976"></a>

## UEditorWorldExtensionCollection::RemoveExtension

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 166 · prototype

```
void UEditorWorldExtensionCollection::RemoveExtension(UEditorWorldExtension * EditorExtension)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126520)

Комментарий исходника

```
Removes an extension from the collection and calls Shutdown() on the extension
@param	EditorExtension			The UEditorExtension to remove.  It must already have been added.
```

<a id="sym-1138977"></a>

## UEditorWorldExtensionCollection::FindExtension

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 173 · prototype

```
UEditorWorldExtension * UEditorWorldExtensionCollection::FindExtension(TSubclassOf<UEditorWorldExtension> EditorExtensionClass)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126522)

Комментарий исходника

```
Find an extension based on the class
@param	EditorExtensionClass	The class to find an extension with
@return							The first extension that is found based on class
```

<a id="sym-1138978"></a>

## UEditorWorldExtensionCollection::Tick

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 176 · prototype

```
void UEditorWorldExtensionCollection::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126523)

Комментарий исходника

```
Ticks all extensions
```

<a id="sym-1138979"></a>

## UEditorWorldExtensionCollection::InputKey

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 179 · prototype

```
bool UEditorWorldExtensionCollection::InputKey(FEditorViewportClient * InViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126524)

Комментарий исходника

```
Notifies all extensions of keyboard input
```

<a id="sym-1138980"></a>

## UEditorWorldExtensionCollection::InputAxis

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 182 · prototype

```
bool UEditorWorldExtensionCollection::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126525)

Комментарий исходника

```
Notifies all extensions of axis movement
```

<a id="sym-1138981"></a>

## UEditorWorldExtensionCollection::ShowAllActors

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 185 · prototype

```
void UEditorWorldExtensionCollection::ShowAllActors(const bool bShow)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126526)

Комментарий исходника

```
Show or hide all the actors of extensions that belong to this collection.
```

<a id="sym-1138982"></a>

## UEditorWorldExtensionCollection::SetWorld

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 190 · prototype

```
void UEditorWorldExtensionCollection::SetWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126532)

Комментарий исходника

```
Sets the world for this collection and gives every extension an opportunity to transition
```

<a id="sym-1138983"></a>

## UEditorWorldExtensionCollection::TransitionWorld

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 193 · prototype

```
void UEditorWorldExtensionCollection::TransitionWorld(UWorld * NewWorld,EEditorWorldExtensionTransitionState TransitionState)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126531)

Комментарий исходника

```
Transitions actors in every extension to the specified world
```

<a id="sym-1138984"></a>

## UEditorWorldExtensionCollection::PostPIEStarted

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 196 · prototype

```
void UEditorWorldExtensionCollection::PostPIEStarted(bool bIsSimulatingInEditor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126527)

Комментарий исходника

```
Called by the editor after PIE or Simulate is started
```

<a id="sym-1138985"></a>

## UEditorWorldExtensionCollection::OnPreEndPIE

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 199 · prototype

```
void UEditorWorldExtensionCollection::OnPreEndPIE(bool bWasSimulatingInEditor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126528)

Комментарий исходника

```
Called just before PIE or Simulate ends
```

<a id="sym-1138986"></a>

## UEditorWorldExtensionCollection::OnEndPIE

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 202 · prototype

```
void UEditorWorldExtensionCollection::OnEndPIE(bool bWasSimulatingInEditor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126529)

Комментарий исходника

```
Called when PIE or Simulate ends
```

<a id="sym-1138987"></a>

## UEditorWorldExtensionCollection::SwitchPIEAndSIE

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 205 · prototype

```
void UEditorWorldExtensionCollection::SwitchPIEAndSIE(bool bIsSimulatingInEditor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126530)

Комментарий исходника

```
Called when switching between play and simulate
```

<a id="sym-1138988"></a>

## UEditorWorldExtensionManager::UEditorWorldExtensionManager

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 230 · prototype

```
UEditorWorldExtensionManager::UEditorWorldExtensionManager()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126533)

Комментарий исходника

```
Default constructor
```

<a id="sym-1138989"></a>

## UEditorWorldExtensionManager::~UEditorWorldExtensionManager

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 233 · prototype

```
UEditorWorldExtensionManager::~UEditorWorldExtensionManager()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126534)

Комментарий исходника

```
Default destructor
```

<a id="sym-1138990"></a>

## UEditorWorldExtensionManager::GetEditorWorldExtensions

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 237 · prototype

```
UEditorWorldExtensionCollection * UEditorWorldExtensionManager::GetEditorWorldExtensions(UWorld * InWorld,const bool bCreateIfNeeded=true)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126535)

Комментарий исходника

```
Gets the editor world wrapper that is found with the world passed.
Adds one for this world if there was non found.
```

<a id="sym-1138991"></a>

## UEditorWorldExtensionManager::Tick

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 240 · prototype

```
void UEditorWorldExtensionManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126539)

Комментарий исходника

```
Ticks all the collections
```

<a id="sym-1138992"></a>

## UEditorWorldExtensionManager::OnWorldAdd

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 245 · prototype

```
UEditorWorldExtensionCollection * UEditorWorldExtensionManager::OnWorldAdd(UWorld * World)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126536)

Комментарий исходника

```
Adds a new editor world wrapper when a new world context was created
```

<a id="sym-1138993"></a>

## UEditorWorldExtensionManager::OnWorldContextRemove

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 248 · prototype

```
void UEditorWorldExtensionManager::OnWorldContextRemove(FWorldContext & InWorldContext)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126537)

Комментарий исходника

```
Adds a new editor world wrapper when a new world context was created
```

<a id="sym-1138994"></a>

## UEditorWorldExtensionManager::FindExtensionCollection

Source/Editor/UnrealEd/Public/EditorWorldExtension.h, строка 250 · prototype

```
UEditorWorldExtensionCollection * UEditorWorldExtensionManager::FindExtensionCollection(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126538)

<a id="sym-1138995"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 26 · prototype

```
FScopedEditorWorld::FScopedEditorWorld(UWorld * InWorld,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType=EWorldType::Editor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126542)

Комментарий исходника

```
Constructor - Initialize the provided world as an editor world.
@param InWorld					The world to manage.
@param InInitializationValues	The initialization values to use for the world.
```

<a id="sym-1138996"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 33 · prototype

```
FScopedEditorWorld::FScopedEditorWorld(const FStringView InLongPackageName,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType=EWorldType::Editor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126543)

Комментарий исходника

```
FStringView Constructor - Load the specified package & initialize the world as an editor world.
@param InLongPackageName			Path to a package containing a world.
@param InInitializationValues	The initialization values to use for the world.
```

<a id="sym-1138997"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 40 · prototype

```
FScopedEditorWorld::FScopedEditorWorld(const TSoftObjectPtr<UWorld> & InSoftWorld,const UWorld::InitializationValues & InInitializationValues,EWorldType::Type InWorldType=EWorldType::Editor)
```

[Разбор связанной реализации](symbols-1127.md#sym-1126544)

Комментарий исходника

```
SoftObjectPtr Constructor - Initialize the provided world as an editor world.
@param InWorld					World soft object pointer.
@param InInitializationValues	The initialization values to use for the world.
```

<a id="sym-1138998"></a>

## FScopedEditorWorld::~FScopedEditorWorld

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 45 · prototype

```
FScopedEditorWorld::~FScopedEditorWorld()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126547)

Комментарий исходника

```
Destructor - Destroy the provided world.
```

<a id="sym-1138999"></a>

## FScopedEditorWorld::GetWorld

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 50 · prototype

```
UWorld * FScopedEditorWorld::GetWorld() const
```

[Разбор связанной реализации](symbols-1127.md#sym-1126546)

Комментарий исходника

```
Obtain the world managed by this scope, or null if the initialization failed.
```

<a id="sym-1139000"></a>

## FScopedEditorWorld::FScopedEditorWorld

Source/Editor/UnrealEd/Public/EditorWorldUtils.h, строка 53 · prototype

```
FScopedEditorWorld::FScopedEditorWorld()
```

[Разбор связанной реализации](symbols-1127.md#sym-1126541)

