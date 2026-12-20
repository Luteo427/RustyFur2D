# Записи 1248001–1249000

[По модулям](README.md) · [Предыдущий том](symbols-1248.md) · [Следующий том](symbols-1250.md)

<a id="sym-1248001"></a>

## FStructScriptLoader::FStructScriptLoader

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.h, строка 29 · prototype

```
FStructScriptLoader::FStructScriptLoader(UStruct * TargetScriptContainer,FArchive & Loader)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247995)

Комментарий исходника

```
Caches data regarding the script's serialized form (archiver offset, 
serialized size, etc.), so that given the same archiver later (in 
LoadStructWithScript) it can seek and serialize the target's bytecode.

NOTE: This expects that the supplied archiver is already positioned to 
      read the start of the script's "header" (the script's BytecodeBufferSize).

@param  TargetScriptContainer    The target struct (will have its current script cleared).
@param  Loader					The archiver that holds serialized script data (expected to be seeked to the proper place).
```

<a id="sym-1248002"></a>

## FStructScriptLoader::IsPrimed

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.h, строка 37 · prototype

```
bool FStructScriptLoader::IsPrimed()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247996)

Комментарий исходника

```
Checks to see if this was created from a valid archiver with script code
to serialize in.

@return True if the cached serialization info is valid, otherwise false.
```

<a id="sym-1248003"></a>

## FStructScriptLoader::ShouldDeferScriptSerialization

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.h, строка 47 · prototype

```
bool FStructScriptLoader::ShouldDeferScriptSerialization(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247997)

Комментарий исходника

```
Can be used to determine if the specified archiver wants possible 
dependency load points (such as bytecode) deferred (until after class 
serialization).

@param  Ar    The archiver to check.
@return True if the specified archiver has LOAD_DeferDependencyLoads set, otherwise false.
```

<a id="sym-1248004"></a>

## FStructScriptLoader::LoadStructWithScript

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.h, строка 64 · prototype

```
bool FStructScriptLoader::LoadStructWithScript(UStruct * DestScriptContainer,FArchive & Loader,bool bAllowDeferredSerialization=true)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247998)

Комментарий исходника

```
Attempts to load the specified target struct with bytecode contained in 
the supplied archiver (expects the archiver to be the same one that this
was created from).

NOTE: Serialization could be skipped if: 1) this isn't properly "primed",
      2) we've opted to skip bytecode serialization (for editor builds), 
      or 3) the Loader wishes to have dependency link points deferred 
      (unless bAllowDeferredSerialization is set false)

@param  DestScriptContainer			The target struct that you want script code loaded in to.	
@param  Loader						The archiver that holds the serialized script code meant for the target.
@param  bAllowDeferredSerialization	If false, then serialization will be forced through regardless of ShouldDeferScriptSerialization().
@return
```

<a id="sym-1248005"></a>

## FStructScriptLoader::ResolveDeferredScriptLoads

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.h, строка 74 · prototype

```
int32 FStructScriptLoader::ResolveDeferredScriptLoads(FLinkerLoad * Linker)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247999)

Комментарий исходника

```
Looks for any struct scripts that were deferred as part of a 
LoadStructWithScript() call, and attempts to serialize the original 
targets with the deferred load.

@param  Linker    The linker/archiver that the structs were originally meant to be loaded by.
@return The number of structs that were loaded with new bytecode.
```

<a id="sym-1248006"></a>

## FStructScriptLoader::ClearScriptCode

Source/Runtime/CoreUObject/Private/UObject/StructScriptLoader.h, строка 83 · prototype

```
void FStructScriptLoader::ClearScriptCode(UStruct * ScriptContainer)
```

[Разбор связанной реализации](symbols-1248.md#sym-1248000)

Комментарий исходника

```
Empties the specified struct's Script array, as well as its 
ScriptAndPropertyObjectReferences container.

@param  ScriptContainer    The struct you want emptied.
```

<a id="sym-1248007"></a>

## FTemplateString::IsValid

Source/Runtime/CoreUObject/Private/UObject/TemplateString.cpp, строка 10 · function

```
bool FTemplateString::IsValid(const TArray<FString> & InValidArgs) const
```

AST · строки 10–53

```
12 Объявляет — constexpr static TCHAR OpenBrace = '{';
13 Объявляет — constexpr static TCHAR CloseBrace = '}';
15 Если (InValidArgs.IsEmpty())
17   Объявляет — int32 OpenBraceCount = 0;
18   Объявляет — int32 CloseBraceCount = 0;
19   Перебор — for(const TCHAR& Char : Template)
21     Если (Char == OpenBrace)
23       Операция — ++OpenBraceCount
25     Иначе
25       Если (Char == CloseBrace)
27         Операция — ++CloseBraceCount
32   Возвращает OpenBraceCount == CloseBraceCount
34 Иначе
36   Объявляет — const TSet<FString> ValidArgSet(InValidArgs);
38   Объявляет — TArray<FString> ArgsFound;
39   Объявляет — const FTextFormat TextFormat(FText::FromString(Template));
41   Если (!TextFormat.IsValid())
43     Возвращает false
46   Вызывает TextFormat.GetFormatArgumentNames(ArgsFound)
48   Объявляет — const TSet<FString> ArgsFoundSet(ArgsFound);
51   Возвращает ValidArgSet.Includes(ArgsFoundSet)
```

<a id="sym-1248008"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 13 · function

```
IMPLEMENT_FIELD(FTextProperty)
```

Границы Ctags · строки 13–18

```
17 Пустое тело функции.
```

<a id="sym-1248009"></a>

## FTextProperty::FTextProperty

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 20 · function

```
FTextProperty::FTextProperty(FFieldVariant InOwner,const UECodeGen_Private::FTextPropertyParams & Prop)
```

AST · строки 20–23

```
21 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
22 Пустое тело функции.
```

<a id="sym-1248010"></a>

## FTextProperty::FTextProperty

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 26 · function

```
FTextProperty::FTextProperty(UField * InField)
```

AST · строки 26–29

```
27 Инициализирует — : Super(InField)
28 Пустое тело функции.
```

<a id="sym-1248011"></a>

## FTextProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 32 · function

```
EConvertFromTypeResult FTextProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 32–61

```
35 Если (Tag.Type==NAME_StrProperty)
37   Объявляет — FString Str;
38   Операция — Slot << Str
40   Объявляет — FText Text = FText::FromString(MoveTemp(Str));
41   Обновляет Text.Flags операцией |= с ETextFlag::ConvertedProperty
43   Вызывает SetPropertyValue_InContainer(Data, Text, Tag.ArrayIndex)
44   Возвращает EConvertFromTypeResult::Converted
48 Если (Tag.Type==NAME_NameProperty)
50   Объявляет — FName Name;
51   Операция — Slot << Name
53   Объявляет — FText Text = FText::FromName(Name);
54   Обновляет Text.Flags операцией |= с ETextFlag::ConvertedProperty
56   Вызывает SetPropertyValue_InContainer(Data, Text, Tag.ArrayIndex)
57   Возвращает EConvertFromTypeResult::Converted
60 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1248012"></a>

## FTextProperty::Identical_Implementation

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 63 · function

```
bool FTextProperty::Identical_Implementation(const FText & ValueA,const FText & ValueB,uint32 PortFlags)
```

Возвращает результат Identical_Implementation с аргументами ValueA, ValueB, PortFlags, GIsEditor ? EIdenticalLexicalCompareMethod::DisplayString : EIdenticalLexicalCompareMethod::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–67

```
66 Возвращает Identical_Implementation(ValueA, ValueB, PortFlags, GIsEditor ? EIdenticalLexicalCompareMethod::DisplayString : EIdenticalLexicalCompareMethod::None)
```

<a id="sym-1248013"></a>

## FTextProperty::Identical_Implementation

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 69 · function

```
bool FTextProperty::Identical_Implementation(const FText & ValueA,const FText & ValueB,uint32 PortFlags,EIdenticalLexicalCompareMethod LexicalCompareMethod)
```

AST · строки 69–121

```
75 Если (ValueA.IsCultureInvariant() != ValueB.IsCultureInvariant() || ValueA.IsTransient() != ValueB.IsTransient() || ValueA.IsEmpty() != ValueB.IsEmpty() || ValueA.IsFromStringTable() != ValueB.IsFromStringTable())
77   Возвращает false
81 Если (ValueA.IsEmpty())
83   Возвращает true
87 Если (ValueA.IsFromStringTable())
89   Объявляет — FName ValueAStringTableId;
90   Объявляет — FTextKey ValueAStringTableEntryKey;
91   Вызывает FTextInspector::GetTableIdAndKey(ValueA, ValueAStringTableId, ValueAStringTableEntryKey)
93   Объявляет — FName ValueBStringTableId;
94   Объявляет — FTextKey ValueBStringTableEntryKey;
95   Вызывает FTextInspector::GetTableIdAndKey(ValueB, ValueBStringTableId, ValueBStringTableEntryKey)
97   Возвращает ValueAStringTableId == ValueBStringTableId && ValueAStringTableEntryKey == ValueBStringTableEntryKey
101 Если (ValueA.IdenticalTo(ValueB))
103   Возвращает true
108 Если (LexicalCompareMethod == EIdenticalLexicalCompareMethod::DisplayString || ValueA.IsCultureInvariant() || ValueA.IsTransient())
110   Возвращает FTextInspector::GetDisplayString(ValueA).Equals(FTextInspector::GetDisplayString(ValueB), ESearchCase::CaseSensitive)
114 Если (LexicalCompareMethod == EIdenticalLexicalCompareMethod::SourceString)
116   Возвращает FTextInspector::GetSourceString(ValueA)->Equals(*FTextInspector::GetSourceString(ValueB), ESearchCase::CaseSensitive)
120 Возвращает false
```

<a id="sym-1248014"></a>

## FTextProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 123 · function

```
bool FTextProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 123–133

```
125 Объявляет — const TCppType ValueA = GetPropertyValue(A);
126 Если ( B )
128   Объявляет — const TCppType ValueB = GetPropertyValue(B);
129   Возвращает Identical_Implementation(ValueA, ValueB, PortFlags)
132 Возвращает FTextInspector::GetDisplayString(ValueA).IsEmpty()
```

<a id="sym-1248015"></a>

## FTextProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 135 · function

```
void FTextProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 135–139

```
137 Объявляет — TCppType* TextPtr = GetPropertyValuePtr(Value);
138 Операция — Slot << *TextPtr
```

<a id="sym-1248016"></a>

## FTextProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 141 · function

```
void FTextProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 141–196

```
144 Объявляет — FText TextValue;
145 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
147   Вызывает GetValue_InContainer(PropertyValueOrContainer, &TextValue)
149 Иначе
151   Записывает в TextValue значение GetPropertyValue(PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType))
155 Объявляет — auto WriteSimpleTextToBuffer = [&ValueStr, &TextValue, PortFlags]() { if (PortFlags & PPF_Delimited) { ValueStr += TEXT("\""); ValueStr += TextValue.ToString(); ValueStr += TEXT("\""); } else { ValueStr += TextValue.ToString(); } };
169 Объявляет — auto WriteComplexTextToBuffer = [&ValueStr, &TextValue, PortFlags]() { FTextStringHelper::WriteToBuffer(ValueStr, TextValue, !!(PortFlags & PPF_Delimited)); };
174 Если (PortFlags & PPF_ForDiff)
176   Если (TextValue.IsCultureInvariant() || TextValue.IsFromStringTable())
180     Вызывает WriteComplexTextToBuffer()
182   Иначе
185     Вызывает WriteSimpleTextToBuffer()
188 Иначе
188   Если (PortFlags & PPF_PropertyWindow)
190     Вызывает WriteSimpleTextToBuffer()
192   Иначе
194     Вызывает WriteComplexTextToBuffer()
```

<a id="sym-1248017"></a>

## FTextProperty::ExportText_Internal::__anon1128505c0102

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 156 · function

```
FTextProperty::ExportText_Internal::__anon1128505c0102()
```

Лямбда AST · строки 156–167

```
155 Захват лямбды — [&ValueStr, &TextValue, PortFlags]
157 Если (PortFlags & PPF_Delimited)
159   Обновляет ValueStr операцией += с TEXT("\"")
160   Обновляет ValueStr операцией += с TextValue.ToString()
161   Обновляет ValueStr операцией += с TEXT("\"")
163 Иначе
165   Обновляет ValueStr операцией += с TextValue.ToString()
```

<a id="sym-1248018"></a>

## FTextProperty::ExportText_Internal::__anon1128505c0202

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 170 · function

```
FTextProperty::ExportText_Internal::__anon1128505c0202()
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [&ValueStr, &TextValue, PortFlags]
171 Вызывает FTextStringHelper::WriteToBuffer(ValueStr, TextValue, !!(PortFlags & PPF_Delimited))
```

<a id="sym-1248019"></a>

## FTextProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/TextProperty.cpp, строка 198 · function

```
const TCHAR * FTextProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 198–252

```
200 Объявляет — FText ImportedText;
202 Объявляет — FString TextNamespace;
203 Если (Parent && HasAnyPropertyFlags(CPF_Config))
205   Объявляет — const bool bPerObject = UsesPerObjectConfig(Parent);
206   Если (bPerObject)
208     Объявляет — FString PathNameString;
209     Объявляет — UPackage* ParentOutermost = Parent->GetOutermost();
210     Если (ParentOutermost == GetTransientPackage())
212       Записывает в PathNameString значение Parent->GetName()
214     Иначе
216       Записывает в PathNameString значение Parent->GetPathName(ParentOutermost)
218     Записывает в TextNamespace значение PathNameString + TEXT(" ") + Parent->GetClass()->GetName()
220     Вызывает Parent->OverridePerObjectConfigSection(TextNamespace)
222   Иначе
224     Объявляет — const bool bGlobalConfig = HasAnyPropertyFlags(CPF_GlobalConfig);
225     Объявляет — UClass* ConfigClass = bGlobalConfig ? GetOwnerClass() : Parent->GetClass();
226     Записывает в TextNamespace значение ConfigClass->GetPathName()
230 Объявляет — FString PackageNamespace;
231 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
232   Если (GIsEditor && !(PortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
234     Записывает в PackageNamespace значение TextNamespaceUtil::EnsurePackageNamespace(Parent)
238 Объявляет — const TCHAR* Result = FTextStringHelper::ReadFromBuffer(Buffer, ImportedText, *TextNamespace, *PackageNamespace, !!(PortFlags & PPF_Delimited));
239 Если (Result)
241   Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
243     Вызывает SetValue_InContainer(ContainerOrPropertyPtr, ImportedText)
245   Иначе
247     Объявляет — FText* TextPtr = GetPropertyValuePtr(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType));
248     Записывает в *TextPtr значение ImportedText
251 Возвращает Result
```

<a id="sym-1248020"></a>

## FTopLevelAssetPath::AppendString

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 21 · function

```
void FTopLevelAssetPath::AppendString(FWideStringBuilderBase & Builder) const
```

AST · строки 21–31

```
23 Если (!IsNull())
25   Операция — Builder << PackageName
26   Если (!AssetName.IsNone())
28     Операция — Builder << '.' << AssetName
```

<a id="sym-1248021"></a>

## FTopLevelAssetPath::AppendString

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 33 · function

```
void FTopLevelAssetPath::AppendString(FUtf8StringBuilderBase & Builder) const
```

AST · строки 33–43

```
35 Если (!IsNull())
37   Операция — Builder << PackageName
38   Если (!AssetName.IsNone())
40     Операция — Builder << '.' << AssetName
```

<a id="sym-1248022"></a>

## FTopLevelAssetPath::AppendString

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 45 · function

```
void FTopLevelAssetPath::AppendString(FString & Builder) const
```

AST · строки 45–56

```
47 Если (!IsNull())
49   Вызывает PackageName.AppendString(Builder)
50   Если ( !AssetName.IsNone() )
52     Обновляет Builder операцией += с TEXT(".")
53     Вызывает AssetName.AppendString(Builder)
```

<a id="sym-1248023"></a>

## FTopLevelAssetPath::ToString

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 58 · function

```
FString FTopLevelAssetPath::ToString() const
```

AST · строки 58–63

```
60 Объявляет — TStringBuilder<256> Builder;
61 Вызывает AppendString(Builder)
62 Возвращает FString(Builder)
```

<a id="sym-1248024"></a>

## FTopLevelAssetPath::ToString

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 65 · function

```
void FTopLevelAssetPath::ToString(FString & OutString) const
```

AST · строки 65–69

```
67 Вызывает OutString.Reset()
68 Вызывает AppendString(OutString)
```

<a id="sym-1248025"></a>

## FTopLevelAssetPath::RemapPackage

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 71 · function

```
bool FTopLevelAssetPath::RemapPackage(FName OldPackageName,FName NewPackageName)
```

AST · строки 71–79

```
73 Если (PackageName == OldPackageName)
75   Записывает в PackageName значение NewPackageName
76   Возвращает true
78 Возвращает false
```

<a id="sym-1248026"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 81 · function

```
bool FTopLevelAssetPath::TrySetPath(FName InPackageName,FName InAssetName)
```

AST · строки 81–86

```
83 Записывает в PackageName значение InPackageName
84 Записывает в AssetName значение InAssetName
85 Возвращает !PackageName.IsNone()
```

<a id="sym-1248027"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 88 · function

```
bool FTopLevelAssetPath::TrySetPath(const UObject * InObject)
```

AST · строки 88–113

```
90 Если (InObject == nullptr)
92   Вызывает Reset()
93   Возвращает false
95 Иначе
95   Если (!InObject->GetOuter())
97     Вызывает check(Cast<UPackage>(InObject) != nullptr)
98     Записывает в PackageName значение InObject->GetFName()
99     Записывает в AssetName значение FName()
100     Возвращает true
102   Иначе
102     Если (InObject->GetOuter()->GetOuter() != nullptr)
104       Вызывает Reset()
105       Возвращает false
107     Иначе
109       Записывает в PackageName значение InObject->GetOuter()->GetFName()
110       Записывает в AssetName значение InObject->GetFName()
111       Возвращает true
```

<a id="sym-1248028"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 115 · function

```
bool FTopLevelAssetPath::TrySetPath(FWideStringView Path)
```

AST с фрагментами · строки 115–167

```
117 Если (Path.IsEmpty() || Path.Equals(TEXT("None"), ESearchCase::CaseSensitive))
120   Вызывает Reset()
121   Возвращает false
123 Иначе
125   Если (Path[0] != '/' || Path[Path.Len() - 1] == '\'')
128     Записывает в Path значение FPackageName::ExportTextPathToObjectPath(Path)
130     Если (Path.IsEmpty() || Path[0] != '/')
132       Вызывает ensureAlwaysMsgf(false, TEXT("Short asset name used to create FTopLevelAssetPath: \"%.*s\""), Path.Len(), Path.GetData())
133       Вызывает Reset()
134       Возвращает false
138   Объявляет — FAsciiSet Delim1(".");
139   Объявляет — FWideStringView PackageNameView = FAsciiSet::FindPrefixWithout(Path, Delim1);
140   Если (PackageNameView.IsEmpty())
142     Вызывает Reset()
143     Возвращает false
146   Объявляет — FWideStringView AssetNameView = Path.Mid(PackageNameView.Len() + 1);
147   Если (AssetNameView.IsEmpty())
150     Записывает в PackageName значение FName(PackageNameView)
151     Записывает в AssetName значение FName()
152     Возвращает true
155   Объявляет — FAsciiSet Delim2(TEXT("." SUBOBJECT_DELIMITER_ANSI));
156   Если (FAsciiSet::HasAny(AssetNameView, Delim2))
159     Вызывает Reset()
160     Возвращает false
163   Записывает в PackageName значение FName(PackageNameView)
164   Записывает в AssetName значение FName(AssetNameView)
165   Возвращает true
```

<a id="sym-1248029"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 169 · function

```
bool FTopLevelAssetPath::TrySetPath(FUtf8StringView Path)
```

AST · строки 169–174

```
171 Объявляет — TStringBuilder<FName::StringBufferSize> Wide;
172 Операция — Wide << Path
173 Возвращает TrySetPath(Wide)
```

<a id="sym-1248030"></a>

## FTopLevelAssetPath::TrySetPath

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 176 · function

```
bool FTopLevelAssetPath::TrySetPath(FAnsiStringView Path)
```

AST · строки 176–181

```
178 Объявляет — TStringBuilder<FName::StringBufferSize> Wide;
179 Операция — Wide << Path
180 Возвращает TrySetPath(Wide)
```

<a id="sym-1248031"></a>

## FTopLevelAssetPath::ExportTextItem

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 183 · function

```
bool FTopLevelAssetPath::ExportTextItem(FString & ValueStr,FTopLevelAssetPath const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 183–203

```
185 Если (!IsNull())
187   Если (PortFlags & PPF_Delimited)
189     Обновляет ValueStr операцией += с TEXT("\"")
190     Обновляет ValueStr операцией += с ToString().ReplaceQuotesWithEscapedQuotes()
191     Обновляет ValueStr операцией += с TEXT("\"")
193   Иначе
195     Обновляет ValueStr операцией += с ToString()
198 Иначе
200   Обновляет ValueStr операцией += с TEXT("None")
202 Возвращает true
```

<a id="sym-1248032"></a>

## UE::TopLevelAssetPath::Private::SkipWhitespace

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 207 · function

```
void UE::TopLevelAssetPath::Private::SkipWhitespace(const TCHAR * & Str)
```

AST · строки 207–213

```
209 Цикл с условием — while(FChar::IsWhitespace(*Str))
211   Операция — Str++
```

<a id="sym-1248033"></a>

## UE::TopLevelAssetPath::Private::ImportName

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 216 · function

```
const TCHAR * UE::TopLevelAssetPath::Private::ImportName(const TCHAR * Buffer,FName & OutName,int32 PortFlags)
```

AST · строки 216–244

```
222 Объявляет — FName ImportedName;
223 Если (!(PortFlags & PPF_Delimited))
225   Записывает в ImportedName значение FName(Buffer)
228   Обновляет Buffer операцией += с FCString::Strlen(Buffer)
230 Иначе
232   Объявляет — TStringBuilder<256> Token;
233   Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, /* out */ Token, true)
234   Если (!Buffer)
236     Возвращает nullptr
239   Записывает в ImportedName значение FName(Token)
242 Записывает в OutName значение ImportedName
243 Возвращает Buffer
```

<a id="sym-1248034"></a>

## UE::TopLevelAssetPath::Private::ImportSingleProperty

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 247 · function

```
const TCHAR * UE::TopLevelAssetPath::Private::ImportSingleProperty(const TCHAR * Str,TOptional<FName> & OutPackageName,TOptional<FName> & OutAssetName,UObject * SubobjectOuter,int32 PortFlags,FOutputDevice * Warn)
```

AST · строки 247–328

```
256 Объявляет — constexpr FAsciiSet Whitespaces(" \t");
257 Объявляет — constexpr FAsciiSet Delimiters("=([.");
259 Объявляет — static const FName NAME_PackageName("PackageName");
260 Объявляет — static const FName NAME_AssetName("AssetName");
263 Объявляет — const TCHAR* Start = FAsciiSet::Skip(Str, Whitespaces);
265 Записывает в Str значение FAsciiSet::FindFirstOrEnd(Start, Delimiters)
267 Если (*Str)
270   Объявляет — int32 Len = UE_PTRDIFF_TO_INT32(Str - Start);
271   Цикл с условием — while (Len > 0 && Whitespaces.Contains(Start[Len - 1]))
273     Операция — --Len
276   Объявляет — const FName PropertyName(Len, Start);
277   Объявляет — TOptional<FName>* Destination = nullptr;
278   Если (PropertyName == NAME_PackageName)
280     Записывает в Destination значение &OutPackageName
282   Иначе
282     Если (PropertyName == NAME_AssetName)
284       Записывает в Destination значение &OutAssetName
288   Если (Destination && Destination->IsSet())
290     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("redundant data: %s"), Start)
291     Возвращает Str
293   Иначе
293     Если (Destination == nullptr)
295       Вызывает UE_SUPPRESS(LogExec, Verbose, Warn->Logf(TEXT("Unknown property in TopLevelAssetPath: %s "), Start))
296       Возвращает Str
300   Вызывает SkipWhitespace(Str)
301   Если (*Str++ != '=')
303     Вызывает Warn->Logf(ELogVerbosity::Warning, TEXT("Missing '=' in default properties assignment: %s"), Start )
304     Возвращает Str
307   Вызывает SkipWhitespace(Str)
309   Если (*Str == TCHAR('\0') || *Str == TCHAR(',') || *Str == TCHAR(')'))
312     Возвращает Str
315   Объявляет — const TCHAR* Result = ImportName(Str, Destination->Emplace(NAME_None), PortFlags);
316   Если (Result == NULL || Result == Str)
318     Вызывает UE_SUPPRESS(LogExec, Verbose, Warn->Logf(TEXT("Unknown property in TopLevelAssetPath: %s "), Start))
322   Если (Result != NULL)
324     Записывает в Str значение Result
327 Возвращает Str
```

<a id="sym-1248035"></a>

## UE::TopLevelAssetPath::Private::ImportFormattedStruct

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 332 · function

```
const TCHAR * UE::TopLevelAssetPath::Private::ImportFormattedStruct(const TCHAR * InBuffer,TOptional<FName> & OutPackageName,TOptional<FName> & OutAssetName,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText)
```

AST · строки 332–422

```
342 Объявляет — int32 ErrorCount = 0;
343 Объявляет — const TCHAR* Buffer = InBuffer;
344 Если (*Buffer++ == TCHAR('('))
347   Цикл с условием — while (*Buffer != TCHAR(')'))
350     Записывает в Buffer значение ImportSingleProperty(Buffer, OutPackageName, OutAssetName, OwnerObject, PortFlags | PPF_Delimited, ErrorText)
353     Вызывает SkipWhitespace(Buffer)
354     Объявляет — int32 SubCount = 0;
355     Цикл с условием — while (*Buffer && *Buffer != TCHAR('\r') && *Buffer != TCHAR('\n') && (SubCount > 0 || *Buffer != TCHAR(')')) && (SubCount > 0 || *Buffer != TCHAR(',')))
358       Вызывает SkipWhitespace(Buffer)
359       Если (*Buffer == TCHAR('\"'))
361         Тело цикла — do
363           Операция — Buffer++
361         Условие продолжения — (*Buffer && *Buffer != TCHAR('\"') && *Buffer != TCHAR('\n') && *Buffer != TCHAR('\r'))
366         Если (*Buffer != TCHAR('\"'))
368           Вызывает ErrorText->Logf(TEXT("%sImportText (TopLevelAssetPath): Bad quoted string at: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), Buffer)
370           Возвращает nullptr
373       Иначе
373         Если (*Buffer == TCHAR('('))
375           Операция — SubCount++
377         Иначе
377           Если (*Buffer == TCHAR(')'))
379             Операция — SubCount--
380             Если (SubCount < 0)
382               Вызывает ErrorText->Logf(TEXT("%sImportText (TopLevelAssetPath): Too many closing parenthesis in: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), InBuffer)
384               Возвращает nullptr
387       Операция — Buffer++
389     Если (SubCount > 0)
391       Вызывает ErrorText->Logf(TEXT("%sImportText(TopLevelAssetPath): Not enough closing parenthesis in: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), InBuffer)
393       Возвращает nullptr
397     Если (*Buffer == TCHAR(','))
400       Операция — Buffer++
402     Иначе
402       Если (*Buffer != TCHAR(')'))
404         Вызывает ErrorText->Logf(TEXT("%sImportText (TopLevelAssetPath): Missing closing parenthesis: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), InBuffer)
406         Возвращает nullptr
409     Вызывает SkipWhitespace(Buffer)
413   Операция — Buffer++
415 Иначе
417   Вызывает ErrorText->Logf(TEXT("%sImportText (TopLevelAssetPath): Missing opening parenthesis: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), InBuffer)
419   Возвращает nullptr
421 Возвращает Buffer
```

<a id="sym-1248036"></a>

## FTopLevelAssetPath::ImportTextItem

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 425 · function

```
bool FTopLevelAssetPath::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

AST · строки 425–502

```
427 Объявляет — const TCHAR* OriginalBuffer = Buffer;
428 Объявляет — TStringBuilder<256> ImportedPath;
430 Если (const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, /* out */ ImportedPath, /* dotted names */ true))
432   Записывает в Buffer значение NewBuffer
434 Иначе
436   Возвращает false
439 Если (ImportedPath == TEXTVIEW("None"))
441   Вызывает Reset()
442   Возвращает true
444 Иначе
444   Если (*Buffer == TCHAR('('))
447     Операция — Buffer++
449     Если (*Buffer == TCHAR(')'))
451       Операция — Buffer++
452       Вызывает Reset()
453       Возвращает true
455     Иначе
457       Операция — Buffer--
459       Объявляет — TOptional<FName> NewPackageName, NewAssetName;
460       Если (const TCHAR* NewBuffer = UE::TopLevelAssetPath::Private::ImportFormattedStruct(Buffer, NewPackageName, NewAssetName, Parent, PortFlags, ErrorText))
463         Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("Struct format for FTopLevelAssetPath is deprecated. Imported struct: %.*s"), (NewBuffer - Buffer), Buffer)
466         Записывает в Buffer значение NewBuffer
467         Вызывает TrySetPath(NewPackageName.Get({}), NewAssetName.Get({}))
468         Возвращает true
470       Иначе
472         Записывает в Buffer значение OriginalBuffer
473         Возвращает false
478   Иначе
478     Если (*Buffer == TCHAR('\''))
482       Операция — Buffer++
483       Вызывает ImportedPath.Reset()
484       Если (const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, /* out */ ImportedPath, /* dotted names */ true))
486         Записывает в Buffer значение NewBuffer
488       Иначе
490         Записывает в Buffer значение OriginalBuffer
491         Возвращает false
493       Если (*Buffer++ != TCHAR('\''))
495         Записывает в Buffer значение OriginalBuffer
496         Возвращает false
500 Вызывает TrySetPath(ImportedPath)
501 Возвращает true
```

<a id="sym-1248037"></a>

## FTopLevelAssetPath::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 504 · function

```
bool FTopLevelAssetPath::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 504–528

```
506 Если (Tag.Type == NAME_NameProperty)
508   Объявляет — FName Name;
509   Операция — Slot << Name
511   Объявляет — FNameBuilder NameBuilder(Name);
512   Вызывает TrySetPath(NameBuilder.ToView())
514   Возвращает true
517 Если (Tag.Type == NAME_StrProperty)
519   Объявляет — FString String;
520   Операция — Slot << String
522   Вызывает TrySetPath(String)
524   Возвращает true
527 Возвращает false
```

<a id="sym-1248038"></a>

## SerializeForLog

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 530 · function

```
void SerializeForLog(FCbWriter & Writer,const FTopLevelAssetPath & Value)
```

AST · строки 530–538

```
532 Вызывает Writer.BeginObject()
533 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("TopLevelAssetPath"))
534 Вызывает Writer.AddString(ANSITEXTVIEW("$text"), WriteToUtf8String<256>(Value))
535 Вызывает Writer.AddString(ANSITEXTVIEW("PackageName"), WriteToUtf8String<256>(Value.GetPackageName()))
536 Вызывает Writer.AddString(ANSITEXTVIEW("AssetName"), WriteToUtf8String<256>(Value.GetAssetName()))
537 Вызывает Writer.EndObject()
```

<a id="sym-1248039"></a>

## FTopLevelAssetPath::WriteCompactBinary

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 540 · function

```
void FTopLevelAssetPath::WriteCompactBinary(FCbWriter & Writer) const
```

AST · строки 540–543

```
542 Операция — Writer << WriteToUtf8String<FName::StringBufferSize>(*this).ToView()
```

<a id="sym-1248040"></a>

## LoadFromCompactBinary

Source/Runtime/CoreUObject/Private/UObject/TopLevelAssetPath.cpp, строка 545 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FTopLevelAssetPath & OutPath)
```

AST · строки 545–549

```
547 Записывает в OutPath значение FTopLevelAssetPath(Field.AsString())
548 Возвращает !Field.HasError()
```

<a id="sym-1248041"></a>

## FUObjectAllocator::DisablePersistentAllocator

Source/Runtime/CoreUObject/Private/UObject/UObjectAllocator.cpp, строка 20 · function

```
void FUObjectAllocator::DisablePersistentAllocator()
```

Выполняет присваивание GPersistentAllocatorIsDisabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в GPersistentAllocatorIsDisabled значение true
```

<a id="sym-1248042"></a>

## FUObjectAllocator::AllocateUObject

Source/Runtime/CoreUObject/Private/UObject/UObjectAllocator.cpp, строка 34 · function

```
UE_AUTORTFM_ALWAYS_OPEN UObjectBase * FUObjectAllocator::AllocateUObject(int32 Size,int32 Alignment,bool bAllowPermanent,int32 OffsetToObject)
```

AST · строки 34–50

```
36 Объявляет — void* Result = nullptr;
39 Если (bAllowPermanent && !GPersistentAllocatorIsDisabled)
42   Записывает в Result значение GetPersistentLinearAllocator().Allocate(Size, Alignment)
44 Иначе
46   Записывает в Result значение FMemory::Malloc(Size, Alignment)
49 Возвращает (UObjectBase*)(((uint8*)Result) + OffsetToObject)
```

<a id="sym-1248043"></a>

## FUObjectAllocator::FreeUObject

Source/Runtime/CoreUObject/Private/UObject/UObjectAllocator.cpp, строка 57 · function

```
void FUObjectAllocator::FreeUObject(UObjectBase * Object,int32 OffsetToObject) const
```

AST · строки 57–70

```
59 Вызывает check(Object)
61 Если (FPermanentObjectPoolExtents().Contains(Object) == false)
63   Вызывает FMemory::Free(((uint8*)Object) - OffsetToObject)
66 Иначе
68   Вызывает check(GExitPurge)
```

<a id="sym-1248044"></a>

## FArchetypeInfo::FArchetypeInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 29 · function

```
FArchetypeInfo::FArchetypeInfo()
```

AST · строки 29–33

```
30 Инициализирует — : ArchetypeIndex(INDEX_NONE) , SerialNumber(INDEX_NONE)
32 Пустое тело функции.
```

<a id="sym-1248045"></a>

## FArchetypeInfo::IsDefault

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 38 · function

```
bool FArchetypeInfo::IsDefault() const
```

Результат определяет оператор == для левого операнда ArchetypeIndex и правого операнда INDEX_NONE.

AST · строки 38–41

```
40 Возвращает ArchetypeIndex == INDEX_NONE
```

<a id="sym-1248046"></a>

## FArchetypeInfo::FArchetypeInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 47 · function

```
FArchetypeInfo::FArchetypeInfo(int32 InArchetypeIndex,int32 InSerialNumber)
```

AST · строки 47–51

```
48 Инициализирует — : ArchetypeIndex(InArchetypeIndex) , SerialNumber(InSerialNumber)
50 Пустое тело функции.
```

<a id="sym-1248047"></a>

## FEditorCacheArchetypeManager::Get

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 75 · function

```
FEditorCacheArchetypeManager & FEditorCacheArchetypeManager::Get()
```

Границы Ctags · строки 75–79

```
77 Объявляет — static FEditorCacheArchetypeManager Manager;
78 Возвращает Manager
```

<a id="sym-1248048"></a>

## GetArchetypeImpl

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 82 · prototype

```
UObject * GetArchetypeImpl(const UObject * InObject,const FObjectArchetypeHelper::IObjectArchetypePolicy * Policy)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248052)

<a id="sym-1248049"></a>

## FindArchetypeFromRequiredInfoImpl

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 85 · function

```
FORCENOINLINE UObject * FindArchetypeFromRequiredInfoImpl(const UClass * Class,const UObject * Outer,FName Name,EObjectFlags ObjectFlags,bool bUseUpToDateClass,const FObjectArchetypeHelper::IObjectArchetypePolicy * Policy)
```

AST с фрагментами · строки 85–190

```
87 Объявляет — UObject* Result = nullptr;
88 Объявляет — const bool bIsCDO = !!(ObjectFlags & RF_ClassDefaultObject);
89 Если (bIsCDO)
91   Записывает в Result значение bUseUpToDateClass ? Class->GetAuthoritativeClass()->GetArchetypeForCDO() : Class->GetArchetypeForCDO()
93 Иначе
95   Если (Outer && Cast<UPackage>(Outer) == nullptr)
98     Объявляет — FScopedUObjectHashTablesLock HashTablesLock;
100     Объявляет — UObject* ArchetypeToSearch = nullptr;
102     Если (bUseArchetypeCache)
104       Записывает в ArchetypeToSearch значение GetArchetypeImpl(Outer, Policy)
105       Ветка препроцессора — #if UE_VERIFY_CACHED_ARCHETYPE
107         Объявляет — UObject* VerifyArchetype = FindArchetypeFromRequiredInfoImpl<bUseImmutableArchetype, bUseArchetypeCache>(Outer->GetClass(), Outer->GetOuter(), Outer->GetFName(), Outer->GetFlags(), bUseUpToDateClass, Policy);
108         Вызывает checkf(ArchetypeToSearch == VerifyArchetype, TEXT("Cached archetype mismatch, expected: %s, cached: %s"), *GetFullNameSafe(VerifyArchetype), *GetFullNameSafe(ArchetypeToSearch))
112     Иначе
114       Ветка препроцессора — #if WITH_EDITOR
115         Записывает в ArchetypeToSearch значение Policy ? Policy->GetArchetype(Outer) : nullptr
116         Если (!ArchetypeToSearch)
118           Записывает в ArchetypeToSearch значение FEditorCacheArchetypeManager::Get().GetCachedArchetype(Outer)
120         Если (!ArchetypeToSearch)
120           Операция — 
123       Записывает в ArchetypeToSearch значение FindArchetypeFromRequiredInfoImpl<bUseImmutableArchetype, bUseArchetypeCache>(Outer->GetClass(), Outer->GetOuter(), Outer->GetFName(), Outer->GetFlags(), bUseUpToDateClass, Policy)
127     Объявляет — UObject* MyArchetype = static_cast<UObject*>(FindObjectWithOuter(ArchetypeToSearch, Class, Name));
128     Если (MyArchetype)
130       Записывает в Result значение MyArchetype
132     Иначе
132       Если (!!(ObjectFlags & RF_InheritableComponentTemplate) && Outer->IsA<UClass>())
134         Объявляет — const UClass* OuterSuperClass = static_cast<const UClass*>(Outer)->GetSuperClass();
135         Цикл — for (const UClass* SuperClassArchetype = bUseUpToDateClass && OuterSuperClass ? OuterSuperClass->GetAuthoritativeClass() : OuterSuperClass; SuperClassArchetype && SuperClassArchetype->HasAllClassFlags(CLASS_CompiledFromBlueprint); SuperClassArchetype = SuperClassArchetype->GetSuperClass())
139           Записывает в Result значение static_cast<UObject*>(FindObjectWithOuter(SuperClassArchetype, Class, Name))
141           Если (IsValid(Result) && !Result->HasAnyFlags(RF_Transient))
143             Выходит из ближайшего цикла или switch — break;
147       Иначе
149         Записывает в Result значение ArchetypeToSearch->GetClass()->FindArchetype(Class, Name)
152     Если (!Result)
157       Объявляет — static const FName DefaultSceneRootSCS("DefaultSceneRoot_GEN_VARIABLE");
158       Объявляет — static const FName ICHDefaultSceneRoot("ICH-DefaultSceneRoot_GEN_VARIABLE");
160       Если (Name == DefaultSceneRootSCS || Name == ICHDefaultSceneRoot)
162         Если (const UClass* OuterClass = Cast<UClass>(Outer))
164           Если (const UClass* SuperClass = OuterClass->GetSuperClass())
166             Записывает в Result значение SuperClass->FindArchetype(Class, Name)
173   Если (!Result)
176     Ветка препроцессора — #if UE_WITH_IMMUTABLE_CDO
177       Если (bUseImmutableArchetype)
179         Записывает в Result значение const_cast<UObject*>(Class->GetImmutableDefaultObject())
181       Фрагмент с неоднозначным синтаксисом — else
184     Записывает в Result значение bUseUpToDateClass ? Class->GetAuthoritativeClass()->GetDefaultObject() : Class->GetDefaultObject()
189 Возвращает Result
```

<a id="sym-1248050"></a>

## FObjectArchetypeHelper::CacheArchetypeForObject

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 192 · function

```
void FObjectArchetypeHelper::CacheArchetypeForObject(UObject * Object,UObject * Archetype)
```

AST · строки 192–203

```
194 Ветка препроцессора — #if UE_CACHE_ARCHETYPE
195   Ветка препроцессора — #if UE_VERIFY_CACHED_ARCHETYPE
196     Объявляет — bool bUseUpToDateClass = false;
197     Объявляет — UObject* VerifyArchetype = FindArchetypeFromRequiredInfoImpl(Object->GetClass(), Object->GetOuter(), Object->GetFName(), Object->GetFlags(), bUseUpToDateClass);
198     Вызывает checkf(Archetype == VerifyArchetype, TEXT("Cached archetype mismatch, expected: %s, cached: %s"), *GetFullNameSafe(VerifyArchetype), *GetFullNameSafe(Archetype))
200   Объявляет — int32 ArchetypeIndex = GUObjectArray.ObjectToIndex(Archetype);
201   Вызывает ArchetypeAnnotation.AddAnnotation(Object, FArchetypeInfo{ ArchetypeIndex, GUObjectArray.AllocateSerialNumber(ArchetypeIndex) })
```

<a id="sym-1248051"></a>

## UObject::GetArchetypeFromRequiredInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 205 · function

```
UObject * UObject::GetArchetypeFromRequiredInfo(const UClass * Class,const UObject * Outer,FName Name,EObjectFlags ObjectFlags)
```

AST · строки 205–209

```
207 Объявляет — bool bUseUpToDateClass = false;
208 Возвращает FindArchetypeFromRequiredInfoImpl(Class, Outer, Name, ObjectFlags, bUseUpToDateClass, nullptr)
```

<a id="sym-1248052"></a>

## GetArchetypeImpl

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 213 · function

```
UObject * GetArchetypeImpl(const UObject * InObject,const FObjectArchetypeHelper::IObjectArchetypePolicy * Policy)
```

AST · строки 213–275

```
217 Ветка препроцессора — #if WITH_EDITOR
218   Если (Policy)
220     Если (UObject* Archetype = Policy->GetArchetype(InObject))
222       Возвращает Archetype
226   Если (UObject* CacheArchetype = FEditorCacheArchetypeManager::Get().GetCachedArchetype(InObject))
229     Возвращает CacheArchetype
234 Объявляет — bool bUseUpToDateClass = false;
235 Ветка препроцессора — #if UE_CACHE_ARCHETYPE
236   Если (!bEnableArchetypeCache)
238     Возвращает FindArchetypeFromRequiredInfoImpl(InObject->GetClass(), InObject->GetOuter(), InObject->GetFName(), InObject->GetFlags(), bUseUpToDateClass, Policy)
241   Объявляет — UObject* Archetype = nullptr;
242   Объявляет — FArchetypeInfo Annoatation = ArchetypeAnnotation.GetAnnotation(InObject);
243   Объявляет — int32 ArchetypeIndex = Annoatation.ArchetypeIndex;
244   Объявляет — int32 SerialNumber = ArchetypeIndex == INDEX_NONE ? INDEX_NONE : GUObjectArray.GetSerialNumber(ArchetypeIndex);
245   Если ((ArchetypeIndex == INDEX_NONE) || (SerialNumber != Annoatation.SerialNumber))
247     Записывает в Archetype значение FindArchetypeFromRequiredInfoImpl(InObject->GetClass(), InObject->GetOuter(), InObject->GetFName(), InObject->GetFlags(), bUseUpToDateClass, Policy)
249     Если (Archetype && !(InObject->GetOuter() && InObject->GetOuter()->HasAnyFlags(RF_NeedLoad)))
251       Записывает в ArchetypeIndex значение GUObjectArray.ObjectToIndex(Archetype)
252       Вызывает ArchetypeAnnotation.AddAnnotation(InObject, FArchetypeInfo{ ArchetypeIndex, GUObjectArray.AllocateSerialNumber(ArchetypeIndex) })
255   Иначе
257     Объявляет — FUObjectItem* ArchetypeItem = GUObjectArray.IndexToObject(ArchetypeIndex);
258     Вызывает check(ArchetypeItem != nullptr)
259     Записывает в Archetype значение static_cast<UObject*>(ArchetypeItem->GetObject())
260     Ветка препроцессора — #if UE_VERIFY_CACHED_ARCHETYPE
261       Объявляет — UObject* ExpectedArchetype = FindArchetypeFromRequiredInfoImpl(InObject->GetClass(), InObject->GetOuter(), InObject->GetFName(), InObject->GetFlags(), bUseUpToDateClass, Policy);
262       Если (ExpectedArchetype != Archetype)
264         Вызывает UE_LOGF(LogClass, Fatal, "Cached archetype mismatch, expected: %ls, cached: %ls", *GetFullNameSafe(ExpectedArchetype), *GetFullNameSafe(Archetype))
269   Вызывает check(Archetype == nullptr || GIsInitialLoad || Archetype->IsValidLowLevelFast())
271   Возвращает Archetype
272   Ветка препроцессора — #else
273     Возвращает FindArchetypeFromRequiredInfoImpl(InObject->GetClass(), InObject->GetOuter(), InObject->GetFName(), InObject->GetFlags(), bUseUpToDateClass, Policy)
```

<a id="sym-1248053"></a>

## UObject::GetArchetype

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 277 · function

```
UObject * UObject::GetArchetype() const
```

Возвращает результат GetArchetypeImpl с аргументами this, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает GetArchetypeImpl(this, nullptr)
```

<a id="sym-1248054"></a>

## FObjectArchetypeHelper::GetArchetype

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 282 · function

```
UObject * FObjectArchetypeHelper::GetArchetype(const UObject * InObject,const FObjectArchetypeHelper::IObjectArchetypePolicy * Policy)
```

Возвращает результат GetArchetypeImpl с аргументами InObject, Policy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает GetArchetypeImpl(InObject, Policy)
```

<a id="sym-1248055"></a>

## FObjectArchetypeHelper::CleanupCachedArchetypes

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 287 · function

```
void FObjectArchetypeHelper::CleanupCachedArchetypes()
```

AST · строки 287–292

```
289 Ветка препроцессора — #if UE_CACHE_ARCHETYPE
290   Вызывает ArchetypeAnnotation.RemoveAllAnnotations()
```

<a id="sym-1248056"></a>

## FObjectArchetypeHelper::InvalidateArchetypeCache

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 294 · function

```
void FObjectArchetypeHelper::InvalidateArchetypeCache(const UObject * Object)
```

AST · строки 294–299

```
296 Ветка препроцессора — #if UE_CACHE_ARCHETYPE
297   Вызывает ArchetypeAnnotation.RemoveAnnotation(Object)
```

<a id="sym-1248057"></a>

## FindImmutableArchetype

Source/Runtime/CoreUObject/Private/UObject/UObjectArchetype.cpp, строка 305 · function

```
const UObject * FindImmutableArchetype(const UObject * InObj)
```

AST · строки 305–320

```
307 Объявляет — const bool bUseUpToDateClass = true;
308 Объявляет — const UObject* ImmutableArchetype = FindArchetypeFromRequiredInfoImpl</*bUseImmutableArchetype=*/true, /*bUseArchetypeCache=*/false>(InObj->GetClass(), InObj->GetOuter(), InObj->GetFName(), InObj->GetFlags(), bUseUpToDateClass, nullptr);
309 Ветка препроцессора — #if UE_WITH_IMMUTABLEARCHETYPE_DEBUGGING
310   Объявляет — const UObject* Archetype = InObj->GetArchetype();
311   Вызывает checkf(ImmutableArchetype, TEXT("Unable to find immutable archetype for %s"), *InObj->GetFullName())
312   Вызывает checkf(ImmutableArchetype->HasAnyFlags(RF_ArchetypeObject), TEXT("Immutable archetype is not an archetype"))
313   Вызывает checkf(ImmutableArchetype->GetFName() == Archetype->GetFName(), TEXT("Immutable archetype name mismatch: expected: %s, got: %s"), *Archetype->GetName(), *ImmutableArchetype->GetName())
314   Вызывает checkf(ImmutableArchetype->GetClass() == Archetype->GetClass(), TEXT("Immutable archetype class mismatch: expected: %s, got: %s"), *Archetype->GetClass()->GetPathName(), *ImmutableArchetype->GetClass()->GetPathName())
315   Вызывает checkf(ImmutableArchetype->HasAnyFlags(RF_ClassDefaultObject) == Archetype->HasAnyFlags(RF_ClassDefaultObject), TEXT("Immutable archetype flags mismatch"))
317   Вызывает checkf(ImmutableArchetype->HasAnyFlags(RF_ClassDefaultObject) || ImmutableArchetype->GetOuter()->GetClass() == Archetype->GetOuter()->GetClass(), TEXT("Immutable archetype outer class mismatch: expected: %s, got: %s"), *Archetype->GetOuter()->GetClass()->GetPathName(), *ImmutableArchetype->GetOuter()->GetClass()->GetPathName())
319 Возвращает ImmutableArchetype
```

<a id="sym-1248058"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUObjectArray,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1248059"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 25 · prototype

```
LLM_DEFINE_TAG(UObject_UObjectArray)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1248060"></a>

## FUObjectItem::CreateStatID

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 30 · function

```
void FUObjectItem::CreateStatID() const
```

AST · строки 30–104

```
32 Вызывает LLM_SCOPE_BYNAME(TEXT("Debug/CreateStatID"))
33 Вызывает SCOPE_CYCLE_COUNTER(CreateStatId)
35 Объявляет — FString LongName;
36 Вызывает LongName.Reserve(255)
37 Объявляет — TArray<UObjectBase const*, TInlineAllocator<24>> ClassChain;
40 Объявляет — UObjectBase const* Target = GetObject();
41 Тело цикла — do
43   Вызывает ClassChain.Add(Target)
44   Записывает в Target значение Target->GetOuter()
41 Условие продолжения — (Target)
48 Если (GetObject()->GetClass())
50   Вызывает GetObject()->GetClass()->GetFName().GetDisplayNameEntry()->AppendNameToString(LongName)
54 Объявляет — bool bFirstEntry = true;
55 Цикл — for (int32 i = ClassChain.Num() - 1; i >= 0; i--)
57   Записывает в Target значение ClassChain[i]
58   Объявляет — const FNameEntry* NameEntry = Target->GetFNameForStatID().GetDisplayNameEntry();
59   Если (bFirstEntry)
61     Вызывает NameEntry->AppendNameToPathString(LongName)
63   Иначе
65     Если (!LongName.IsEmpty())
67       Обновляет LongName операцией += с TEXT(".")
69     Вызывает NameEntry->AppendNameToString(LongName)
71   Записывает в bFirstEntry значение false
74 Ветка препроцессора — #if STATS
75   Записывает в StatID значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_UObjects>(LongName)
76   Ветка препроцессора — #else // ENABLE_STATNAMEDEVENTS
77     Объявляет — const auto& ConversionData = StringCast<PROFILER_CHAR>(*LongName);
78     Объявляет — const int32 NumStorageChars = (ConversionData.Length() + 1);
80     Объявляет — PROFILER_CHAR* const StoragePtr = new PROFILER_CHAR[NumStorageChars];
81     Вызывает FMemory::Memcpy(StoragePtr, ConversionData.Get(), NumStorageChars * sizeof(PROFILER_CHAR))
83     Объявляет — bool bExchanged = AutoRTFM::Open([&] { return FPlatformAtomics::InterlockedCompareExchangePointer((void**)&StatIDStringStorage, StoragePtr, nullptr) == nullptr; });
88     Если (bExchanged)
92       Вызывает AutoRTFM::PushOnAbortHandler(StoragePtr, [this, StoragePtr] { FPlatformAtomics::InterlockedCompareExchangePointer((void**)&StatIDStringStorage, nullptr, StoragePtr); })
97     Иначе
99       Операция — delete[] StoragePtr
102     Записывает в StatID значение TStatId(StatIDStringStorage)
```

<a id="sym-1248061"></a>

## FUObjectItem::CreateStatID::__anon9be8a0dd0102

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 84 · function

```
FUObjectItem::CreateStatID::__anon9be8a0dd0102
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [&]
85 Возвращает FPlatformAtomics::InterlockedCompareExchangePointer((void**)&StatIDStringStorage, StoragePtr, nullptr) == nullptr
```

<a id="sym-1248062"></a>

## FUObjectItem::CreateStatID::__anon9be8a0dd0202

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 93 · function

```
FUObjectItem::CreateStatID::__anon9be8a0dd0202
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this, StoragePtr]
94 Вызывает FPlatformAtomics::InterlockedCompareExchangePointer((void**)&StatIDStringStorage, nullptr, StoragePtr)
```

<a id="sym-1248063"></a>

## FUObjectArray::FUObjectArray

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 106 · function

```
FUObjectArray::FUObjectArray()
```

AST · строки 106–114

```
107 Инициализирует — : ObjFirstGCIndex(0) , ObjLastNonGCIndex(-1) , MaxObjectsNotConsideredByGC(0) , OpenForDisregardForGC(true) , PrimarySerialNumber(START_SERIAL_NUMBER)
113 Записывает в GCoreObjectArrayForDebugVisualizers значение &GUObjectArray.ObjObjects
```

<a id="sym-1248064"></a>

## FUObjectArray::AllocateObjectPool

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 116 · function

```
void FUObjectArray::AllocateObjectPool(int32 InMaxUObjects,int32 InMaxObjectsNotConsideredByGC,bool bPreAllocateObjectArray)
```

AST · строки 116–136

```
118 Вызывает check(IsInGameThread())
120 Записывает в MaxObjectsNotConsideredByGC значение InMaxObjectsNotConsideredByGC
125 Записывает в ObjFirstGCIndex значение DisregardForGCEnabled() ? -1 : 0
128 Вызывает check(ObjObjects.Num() == 0)
129 Вызывает UE_CLOG(InMaxUObjects <= 0, LogUObjectArray, Fatal, TEXT("Max UObject count is invalid. It must be a number that is greater than 0."))
130 Вызывает ObjObjects.PreAllocate(InMaxUObjects, bPreAllocateObjectArray)
132 Если (MaxObjectsNotConsideredByGC > 0)
134   Вызывает ObjObjects.AddRange(MaxObjectsNotConsideredByGC)
```

<a id="sym-1248065"></a>

## FUObjectArray::OpenDisregardForGC

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 138 · function

```
void FUObjectArray::OpenDisregardForGC()
```

AST · строки 138–144

```
140 Вызывает check(IsInGameThread())
141 Вызывает check(!OpenForDisregardForGC)
142 Записывает в OpenForDisregardForGC значение true
143 Вызывает UE_LOGF(LogUObjectArray, Log, "OpenDisregardForGC: %d/%d objects in disregard for GC pool", ObjLastNonGCIndex + 1, MaxObjectsNotConsideredByGC)
```

<a id="sym-1248066"></a>

## FUObjectArray::CloseDisregardForGC

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 146 · function

```
void FUObjectArray::CloseDisregardForGC()
```

AST · строки 146–204

```
148 Ветка препроцессора — #if THREADSAFE_UOBJECTS
149   Объявляет — UE::TScopeLock ObjObjectsLock(ObjObjectsCritical);
150   Ветка препроцессора — #else
152     Вызывает check(IsInGameThread())
155 Вызывает check(OpenForDisregardForGC)
158 Если (!IsEngineExitRequested())
160   Вызывает ProcessNewlyLoadedUObjects()
162   Вызывает UClass::AssembleReferenceTokenStreams()
164   Если (GIsInitialLoad)
167     Объявляет — int32 NumAlwaysLoadedObjects = 0;
168     Объявляет — int32 NumRootObjects = 0;
169     Цикл — for (FThreadSafeObjectIterator It; It; ++It)
171       Объявляет — UObject* Object = *It;
172       Если (Object->IsSafeForRootSet())
174         Операция — NumRootObjects++
175         Вызывает Object->AddToRoot()
177       Иначе
177         Если (Object->IsRooted())
179           Вызывает Object->RemoveFromRoot()
181       Операция — NumAlwaysLoadedObjects++
184     Вызывает UE_LOGF(LogUObjectArray, Log, "%i objects as part of root set at end of initial load.", NumAlwaysLoadedObjects)
185     Если (GUObjectArray.DisregardForGCEnabled())
187       Вызывает UE_LOGF(LogUObjectArray, Log, "%i objects are not in the root set, but can never be destroyed because they are in the DisregardForGC set.", NumAlwaysLoadedObjects - NumRootObjects)
195 Записывает в ObjFirstGCIndex значение FMath::Max(ObjFirstGCIndex, ObjLastNonGCIndex + 1)
197 Вызывает UE_LOGF(LogUObjectArray, Log, "CloseDisregardForGC: %d/%d objects in disregard for GC pool", ObjLastNonGCIndex + 1, MaxObjectsNotConsideredByGC)
199 Записывает в OpenForDisregardForGC значение false
200 Записывает в GIsInitialLoad значение false
202 Вызывает checkf(!DisregardForGCEnabled() || !GIsEditor, TEXT("Disregard For GC Set can't be enabled when running the editor"))
203 Вызывает checkf(DisregardForGCEnabled() || (ObjFirstGCIndex == 0 && ObjLastNonGCIndex == -1), TEXT("Disregard for GC Set is not properly disabled (FirstGCIndex = %d, LastNonGCIndex = %d"), ObjFirstGCIndex, ObjLastNonGCIndex)
```

<a id="sym-1248067"></a>

## FUObjectArray::DisableDisregardForGC

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 206 · function

```
void FUObjectArray::DisableDisregardForGC()
```

AST с фрагментами · строки 206–231

```
209 Объявляет — const int32 NumDisregardForGCObjects = ObjLastNonGCIndex + 1;
212 Записывает в MaxObjectsNotConsideredByGC значение 0
213 Вызывает GUObjectAllocator.DisablePersistentAllocator()
214 Записывает в ObjFirstGCIndex значение 0
215 Записывает в ObjLastNonGCIndex значение -1
216 Если (IsOpenForDisregardForGC())
218   Вызывает CloseDisregardForGC()
221 Если (!GExitPurge && NumDisregardForGCObjects > 0)
223   Вызывает checkf(!IsAsyncLoading(), TEXT("Disregard for GC Set can't be safely disabled while async loading. Consider calling FlushAsyncLoading() first or using gc.MaxObjectsNotConsideredByGC=0 ini setting instead."))
224   Вызывает checkf(!AutoRTFM::IsTransactional(), TEXT("Disregard for GC can't be changed while inside of a transaction."))
226   Вызывает AutoRTFM::UnreachableIfTransactional()
228   Объявляет — AUTORTFM_DISABLE void OnDisregardForGCSetDisabled(int32 NumObjects);
229   Вызывает OnDisregardForGCSetDisabled(NumDisregardForGCObjects)
```

<a id="sym-1248068"></a>

## FUObjectArray::AllocateUObjectIndex

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 233 · function

```
void FUObjectArray::AllocateUObjectIndex(UObjectBase * Object,EInternalObjectFlags InitialFlags,int32 AlreadyAllocatedIndex,int32 SerialNumber,FRemoteObjectId RemoteId)
```

AST · строки 233–340

```
235 Вызывает LLM_SCOPE(ELLMTag::UObject)
236 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectArray)
238 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
239 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
240 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
242 Объявляет — int32 Index = INDEX_NONE;
243 Вызывает check(Object->InternalIndex == INDEX_NONE)
245 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
246   Если (!RemoteId.IsValid())
248     Записывает в RemoteId значение FRemoteObjectId::Generate(Object, *Object->GetFName().ToString(), nullptr, InitialFlags)
250   Иначе
252     Записывает в RemoteId значение UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized(RemoteId)
256 Вызывает LockInternalArray()
258 Если (AlreadyAllocatedIndex >= 0)
260   Записывает в Index значение AlreadyAllocatedIndex
263 Иначе
263   Если (IsOpenForDisregardForGC() & GUObjectArray.DisregardForGCEnabled())
265     Записывает в Index значение ++ObjLastNonGCIndex
267     Вызывает UE_CLOGF(ObjLastNonGCIndex >= MaxObjectsNotConsideredByGC && ObjFirstGCIndex >= 0, LogUObjectArray, Fatal, "Unable to add more objects to disregard for GC pool (Max: %d)", MaxObjectsNotConsideredByGC)
269     Если (ObjLastNonGCIndex >= MaxObjectsNotConsideredByGC)
271       Записывает в Index значение ObjObjects.AddSingle()
272       Вызывает check(Index == ObjLastNonGCIndex)
274     Записывает в MaxObjectsNotConsideredByGC значение FMath::Max(MaxObjectsNotConsideredByGC, ObjLastNonGCIndex + 1)
277   Иначе
279     Если (ObjAvailableList.Num() > 0)
281       Записывает в Index значение ObjAvailableList.Pop()
282       Объявляет — const int32 AvailableCount = ObjAvailableList.Num();
283       Вызывает checkSlow(AvailableCount >= 0)
284       Записывает в ObjAvailableListEstimateCount значение AvailableCount
286     Иначе
289       Вызывает check(ObjFirstGCIndex >= 0)
290       Записывает в Index значение ObjObjects.AddSingle()
292     Вызывает check(Index >= ObjFirstGCIndex && Index > ObjLastNonGCIndex)
295 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
296 Вызывает UE_CLOGF(ObjectItem->GetObject() != nullptr, LogUObjectArray, Fatal, "Attempting to add %ls at index %d but another object (0x%016llx) exists at that index!", *Object->GetFName().ToString(), Index, (int64)(PTRINT)ObjectItem->GetObject())
298 Записывает в ObjectItem->FlagsAndRefCount значение (int64)((uint64)EInternalObjectFlags::PendingConstruction << 32)
300 Если (!IsIndexDisregardForGC(Index))
304   Обновляет ObjectItem->FlagsAndRefCount операцией |= с ((int64)UE::GC::Private::FGCFlags::GetReachableFlagValue_ForGC()) << 32
306 Вызывает ObjectItem->SetObject(Object)
307 Записывает в ObjectItem->ClusterRootIndex значение 0
310 Ветка препроцессора — #if USING_INSTRUMENTATION || USING_THREAD_SANITISER
314   Вызывает FPlatformAtomics::AtomicStore_Relaxed(&ObjectItem->SerialNumber, SerialNumber)
315   Ветка препроцессора — #else
316     Записывает в ObjectItem->SerialNumber значение SerialNumber
319 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
320   Вызывает ObjectItem->SetRemoteId(RemoteId)
322 Записывает в Object->InternalIndex значение Index
325 Если (InitialFlags != EInternalObjectFlags::None)
327   Вызывает ObjectItem->ThisThreadAtomicallySetFlag(InitialFlags)
330 Вызывает UnlockInternalArray()
332 Ветка препроцессора — #if THREADSAFE_UOBJECTS
333   Объявляет — UE::TScopeLock UObjectCreateListenersLock(UObjectCreateListenersCritical);
336 Цикл — for (int32 ListenerIndex = 0; ListenerIndex < UObjectCreateListeners.Num(); ListenerIndex++)
338   Вызывает UObjectCreateListeners[ListenerIndex]->NotifyUObjectCreated(Object,Index)
```

<a id="sym-1248069"></a>

## FUObjectArray::ResetSerialNumber

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 347 · function

```
void FUObjectArray::ResetSerialNumber(UObjectBase * Object)
```

AST · строки 347–356

```
349 Объявляет — int32 Index = Object->InternalIndex;
350 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
351 Вызывает checkSlow(ObjectItem)
352 Записывает в ObjectItem->SerialNumber значение 0
353 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
354   Записывает в ObjectItem->RemoteId значение FRemoteObjectId()
```

<a id="sym-1248070"></a>

## FUObjectArray::RemoveObjectFromDeleteListeners

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 363 · function

```
void FUObjectArray::RemoveObjectFromDeleteListeners(UObjectBase * Object)
```

AST · строки 363–375

```
365 Ветка препроцессора — #if THREADSAFE_UOBJECTS
366   Объявляет — UE::TScopeLock UObjectDeleteListenersLock(UObjectDeleteListenersCritical);
368 Объявляет — int32 Index = Object->InternalIndex;
369 Вызывает check(Index >= 0)
371 Цикл — for (int32 ListenerIndex = UObjectDeleteListeners.Num() - 1; ListenerIndex >= 0; --ListenerIndex)
373   Вызывает UObjectDeleteListeners[ListenerIndex]->NotifyUObjectDeleted(Object, Index)
```

<a id="sym-1248071"></a>

## FUObjectArray::FreeUObjectIndex

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 382 · function

```
void FUObjectArray::FreeUObjectIndex(UObjectBase * Object)
```

AST с фрагментами · строки 382–436

```
384 Вызывает LLM_SCOPE(ELLMTag::UObject)
385 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectArray)
389 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
390   Вызывает UE::CoreUObject::Private::FreeObjectHandle(Object)
394 Объявляет — int32 Index = Object->InternalIndex;
395 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
396 Вызывает UE_CLOGF(ObjectItem->GetObject() != Object, LogUObjectArray, Fatal, "Removing object (0x%016llx) at index %d but the index points to a different object (0x%016llx)!", (int64)(PTRINT)Object, Index, (int64)(PTRINT)ObjectItem->GetObject())
402 Вызывает check(IsInGameThread() || (IsInAsyncLoadingThread() && ObjectItem->HasAnyFlags(EInternalObjectFlags::AsyncLoadingPhase1)))
405 Вызывает check(ObjectItem->GetRefCount() == 0 || GExitPurge)
408 Если ((ObjectItem->GetFlagsInternal() & (int32)EInternalObjectFlags_RootFlags) != 0)
410   Вызывает ObjectItem->ThisThreadAtomicallyClearedFlag(EInternalObjectFlags_RootFlags)
416 Операция — UE_AUTORTFM_OPEN { ObjectItem->FlagsAndRefCount = 0; }
421 Вызывает ObjectItem->SetObject(nullptr)
422 Записывает в ObjectItem->ClusterRootIndex значение 0
423 Записывает в ObjectItem->SerialNumber значение 0
424 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
425   Записывает в ObjectItem->RemoteId значение FRemoteObjectId()
427 Записывает в Object->InternalIndex значение INDEX_NONE
431 Если (Index > ObjLastNonGCIndex && !GExitPurge && bShouldRecycleObjectIndices)
433   Вызывает ObjAvailableList.Add(Index)
434   Записывает в ObjAvailableListEstimateCount значение ObjAvailableList.Num()
```

<a id="sym-1248072"></a>

## FUObjectArray::AddUObjectCreateListener

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 443 · function

```
void FUObjectArray::AddUObjectCreateListener(FUObjectCreateListener * Listener)
```

AST · строки 443–451

```
445 Ветка препроцессора — #if THREADSAFE_UOBJECTS
446   Объявляет — UE::TScopeLock UObjectCreateListenersLock(UObjectCreateListenersCritical);
449 Вызывает check(!UObjectCreateListeners.Contains(Listener))
450 Вызывает UObjectCreateListeners.Add(Listener)
```

<a id="sym-1248073"></a>

## FUObjectArray::RemoveUObjectCreateListener

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 458 · function

```
void FUObjectArray::RemoveUObjectCreateListener(FUObjectCreateListener * Listener)
```

AST · строки 458–465

```
460 Ветка препроцессора — #if THREADSAFE_UOBJECTS
461   Объявляет — UE::TScopeLock UObjectCreateListenersLock(UObjectCreateListenersCritical);
463 Объявляет — int32 NumRemoved = UObjectCreateListeners.RemoveSingleSwap(Listener);
464 Вызывает check(NumRemoved==1)
```

<a id="sym-1248074"></a>

## FUObjectArray::AddUObjectDeleteListener

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 472 · function

```
void FUObjectArray::AddUObjectDeleteListener(FUObjectDeleteListener * Listener)
```

AST · строки 472–479

```
474 Ветка препроцессора — #if THREADSAFE_UOBJECTS
475   Объявляет — UE::TScopeLock UObjectDeleteListenersLock(UObjectDeleteListenersCritical);
477 Вызывает check(!UObjectDeleteListeners.Contains(Listener))
478 Вызывает UObjectDeleteListeners.Add(Listener)
```

<a id="sym-1248075"></a>

## FUObjectArray::RemoveUObjectDeleteListener

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 486 · function

```
void FUObjectArray::RemoveUObjectDeleteListener(FUObjectDeleteListener * Listener)
```

AST · строки 486–492

```
488 Ветка препроцессора — #if THREADSAFE_UOBJECTS
489   Объявляет — UE::TScopeLock UObjectDeleteListenersLock(UObjectDeleteListenersCritical);
491 Вызывает UObjectDeleteListeners.RemoveSingleSwap(Listener)
```

<a id="sym-1248076"></a>

## FUObjectArray::IsValid

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 502 · function

```
bool FUObjectArray::IsValid(const UObjectBase * Object) const
```

AST · строки 502–527

```
504 Объявляет — int32 Index = Object->InternalIndex;
505 Если ( Index == INDEX_NONE )
507   Вызывает UE_LOGF(LogUObjectArray, Warning, "Object is not in global object array" )
508   Возвращает false
510 Если ( !ObjObjects.IsValidIndex(Index))
512   Вызывает UE_LOGF(LogUObjectArray, Warning, "Invalid object index %i", Index )
513   Возвращает false
515 Объявляет — const FUObjectItem& Slot = ObjObjects[Index];
516 Если ( Slot.GetObject() == NULL )
518   Вызывает UE_LOGF(LogUObjectArray, Warning, "Empty slot" )
519   Возвращает false
521 Если ( Slot.GetObject() != Object )
523   Вызывает UE_LOGF(LogUObjectArray, Warning, "Other object in slot" )
524   Возвращает false
526 Возвращает true
```

<a id="sym-1248077"></a>

## FUObjectArray::AllocateSerialNumber

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 529 · function

```
int32 FUObjectArray::AllocateSerialNumber(int32 Index)
```

AST с фрагментами · строки 529–560

```
531 Объявляет — FUObjectItem* ObjectItem = IndexToObject(Index);
532 Вызывает checkSlow(ObjectItem)
534 Объявляет — volatile int32 *SerialNumberPtr = &ObjectItem->SerialNumber;
540 Объявляет — int32 SerialNumber;
541 Операция — UE_AUTORTFM_OPEN_NO_SANITIZE { SerialNumber = FPlatformAtomics::AtomicRead_Relaxed(SerialNumberPtr)
544 Если (!SerialNumber)
546   Записывает в SerialNumber значение PrimarySerialNumber.Increment()
547   Вызывает UE_CLOG(SerialNumber <= START_SERIAL_NUMBER, LogUObjectArray, Fatal, TEXT("UObject serial numbers overflowed (trying to allocate serial number %d)."), SerialNumber)
548   Вызывает AutoRTFM::RecordOpenWrite(const_cast<int32*>(SerialNumberPtr))
549   Объявляет — int32 ValueWas = FPlatformAtomics::InterlockedCompareExchange((int32*)SerialNumberPtr, SerialNumber, 0);
550   Если (ValueWas != 0)
553     Записывает в SerialNumber значение ValueWas
```

<a id="sym-1248078"></a>

## FUObjectArray::ShutdownUObjectArray

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 565 · function

```
void FUObjectArray::ShutdownUObjectArray()
```

AST · строки 565–589

```
568 Ветка препроцессора — #if THREADSAFE_UOBJECTS
569   Объявляет — UE::TScopeLock UObjectDeleteListenersLock(UObjectDeleteListenersCritical);
571 Цикл — for (int32 Index = UObjectDeleteListeners.Num() - 1; Index >= 0; --Index)
573   Объявляет — FUObjectDeleteListener* Listener = UObjectDeleteListeners[Index];
574   Вызывает Listener->OnUObjectArrayShutdown()
576 Вызывает UE_CLOGF(UObjectDeleteListeners.Num(), LogUObjectArray, Fatal, "All UObject delete listeners should be unregistered when shutting down the UObject array")
579 Ветка препроцессора — #if THREADSAFE_UOBJECTS
580   Объявляет — UE::TScopeLock UObjectCreateListenersLock(UObjectCreateListenersCritical);
582 Цикл — for (int32 Index = UObjectCreateListeners.Num() - 1; Index >= 0; --Index)
584   Объявляет — FUObjectCreateListener* Listener = UObjectCreateListeners[Index];
585   Вызывает Listener->OnUObjectArrayShutdown()
587 Вызывает UE_CLOGF(UObjectCreateListeners.Num(), LogUObjectArray, Fatal, "All UObject delete listeners should be unregistered when shutting down the UObject array")
```

<a id="sym-1248079"></a>

## FUObjectArray::DumpUObjectCountsToLog

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 591 · function

```
void FUObjectArray::DumpUObjectCountsToLog() const
```

AST · строки 591–666

```
593 Вызывает UE_LOGF(LogUObjectArray, Display, "Dumping allocated UObject counts to log:")
594 Операция — struct FClassEntry { UClass* Class = nullptr; int32 NumInstances = 0; }
599 Объявляет — int32 NumClasses = 0;
600 Объявляет — int32 NumUObjects = 0;
601 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < GetObjectArrayNum(); ++ObjectIndex)
603   Объявляет — const FUObjectItem& ObjectItem = GetObjectItemArrayUnsafe()[ObjectIndex];
604   Объявляет — UObject* Object = (UObject*)ObjectItem.GetObject();
605   Если (Object && Object->IsA(UClass::StaticClass()))
607     Операция — NumClasses++
611 Объявляет — TMap<UClass*, FClassEntry> ClassCountMap;
612 Вызывает ClassCountMap.Reserve(NumClasses)
614 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < GetObjectArrayNum(); ++ObjectIndex)
616   Объявляет — const FUObjectItem& ObjectItem = GetObjectItemArrayUnsafe()[ObjectIndex];
617   Если (ObjectItem.GetObject())
619     Объявляет — UObject* Object = (UObject*)ObjectItem.GetObject();
620     Объявляет — UClass* ObjectClass = Object->GetClass();
621     Объявляет — FClassEntry& ClassEntry = ClassCountMap.FindOrAdd(ObjectClass);
622     Записывает в ClassEntry.Class значение ObjectClass
623     Операция — ClassEntry.NumInstances++
624     Операция — NumUObjects++
628 Объявляет — TArray<FClassEntry> ClassArray;
629 Вызывает ClassCountMap.GenerateValueArray(ClassArray)
631 Вызывает ClassArray.Sort([](const FClassEntry& A, const FClassEntry& B) { return A.NumInstances > B.NumInstances; })
633 Объявляет — const int32 MinInstanceNum = 10;
634 Объявляет — const double MaxPrintedInstancePercent = 0.95;
635 Объявляет — int32 NumClassesSkipped = 0;
636 Объявляет — int32 NumInstancesSkipped = 0;
637 Объявляет — int32 NumInstancesPrinted = 0;
638 Объявляет — double PercentOfInstancesPrinted = 0.0;
640 Перебор — for (const FClassEntry& ClassEntry : ClassArray)
642   Если (ClassEntry.NumInstances > MinInstanceNum && PercentOfInstancesPrinted <= MaxPrintedInstancePercent)
644     Вызывает UE_LOGF(LogUObjectArray, Display, "%8d instances of %ls", ClassEntry.NumInstances, *ClassEntry.Class->GetPathName())
645     Обновляет NumInstancesPrinted операцией += с ClassEntry.NumInstances
646     Записывает в PercentOfInstancesPrinted значение (double)NumInstancesPrinted / NumUObjects
648   Иначе
650     Операция — NumClassesSkipped++
651     Обновляет NumInstancesSkipped операцией += с ClassEntry.NumInstances
654 Если (NumInstancesSkipped > 0)
656   Если (PercentOfInstancesPrinted > MaxPrintedInstancePercent)
658     Вызывает UE_LOGF(LogUObjectArray, Display, "%8d instances in the remaining %.3f%% of instances of %d classes", NumInstancesSkipped, (1.0f - PercentOfInstancesPrinted) * 100.0f, NumClassesSkipped)
660   Иначе
662     Вызывает UE_LOGF(LogUObjectArray, Display, "%8d instances of %d classes with less than %d instances per class", NumInstancesSkipped, NumClassesSkipped, MinInstanceNum)
665 Вызывает UE_LOGF(LogUObjectArray, Display, "%d total UObjects (%d classes)", NumUObjects, NumClasses)
```

<a id="sym-1248080"></a>

## FUObjectArray::DumpUObjectCountsToLog::__anon9be8a0dd0302

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 631 · function

```
FUObjectArray::DumpUObjectCountsToLog::__anon9be8a0dd0302(const FClassEntry& A, const FClassEntry& B)
```

Лямбда AST · строки 631–631

```
631 Захват лямбды — []
631 Возвращает A.NumInstances > B.NumInstances
```

<a id="sym-1248081"></a>

## UE::UObjectArrayPrivate::FailMaxUObjectCountExceeded

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 676 · function

```
void UE::UObjectArrayPrivate::FailMaxUObjectCountExceeded(const int32 MaxUObjects,const int32 NewUObjectCount)
```

Границы Ctags · строки 676–683

```
678 Если (GVarDumpObjectCountsToLogWhenMaxObjectLimitExceeded)
680   Вызывает GUObjectArray.DumpUObjectCountsToLog()
682 Вызывает UE_LOGF(LogUObjectArray, Fatal, "Maximum number of UObjects (%d) exceeded when trying to add %d object(s), make sure you update MaxObjectsInGame/MaxObjectsInEditor/MaxObjectsInProgram in project settings.", MaxUObjects, NewUObjectCount)
```

<a id="sym-1248082"></a>

## verse::CanAllocateUObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectArray.cpp, строка 685 · function

```
bool verse::CanAllocateUObjects()
```

AST · строки 685–697

```
693 Объявляет — static constexpr int32 MinAvailableObjectCount = 10 * 1024;
694 Объявляет — static constexpr int32 MinAvailableNameEntrySize = 5 * 1024 * 1024;
695 Возвращает GUObjectArray.GetObjectArrayEstimatedAvailable() >= MinAvailableObjectCount && FName::GetNameEntryMemoryEstimatedAvailable() >= MinAvailableNameEntrySize
```

<a id="sym-1248083"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUObjectBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1248084"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_UObjectsStatGroupTester)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248085"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 45 · prototype

```
DEFINE_LOG_CATEGORY(LogUObjectBootstrap)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1248086"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 47 · prototype

```
LLM_DEFINE_TAG(UObject_UObjectBase)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1248087"></a>

## Internal::GetUObjectSubsystemInitialised

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 59 · function

```
bool & Internal::GetUObjectSubsystemInitialised()
```

Границы Ctags · строки 59–63

```
61 Объявляет — static bool ObjInitialized = false;
62 Возвращает ObjInitialized
```

<a id="sym-1248088"></a>

## UObjectInitialized

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 65 · function

```
bool UObjectInitialized()
```

Возвращает результат Internal::GetUObjectSubsystemInitialised без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Internal::GetUObjectSubsystemInitialised()
```

<a id="sym-1248089"></a>

## FPendingRegistrantInfo::FPendingRegistrantInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 79 · prototype

```
FPendingRegistrantInfo::FPendingRegistrantInfo()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1248090"></a>

## FPendingRegistrantInfo::FPendingRegistrantInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 80 · function

```
FPendingRegistrantInfo::FPendingRegistrantInfo(class UClass * (* InStaticClassFn)(),const TCHAR * InName,const TCHAR * InPackageName,const FRemoteObjectId InRemoteId)
```

AST · строки 80–91

```
85 Инициализирует — : Name(InName) , PackageName(InPackageName) , StaticClassFn(InStaticClassFn) #if UE_WITH_REMOTE_OBJECT_HANDLE , RemoteId(InRemoteId)
91 Пустое тело функции.
```

<a id="sym-1248091"></a>

## FPendingRegistrantInfo::GetMap

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 92 · function

```
TStripedMap<4,UObjectBase *,FPendingRegistrantInfo> & FPendingRegistrantInfo::GetMap()
```

Границы Ctags · строки 92–96

```
94 Объявляет — static TStripedMap<4, UObjectBase*, FPendingRegistrantInfo> PendingRegistrantInfo;
95 Возвращает PendingRegistrantInfo
```

<a id="sym-1248092"></a>

## FPendingRegistrant::FPendingRegistrant

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 106 · function

```
FPendingRegistrant::FPendingRegistrant(UObjectBase * InObject)
```

AST · строки 106–109

```
107 Инициализирует — : Object(InObject) , NextAutoRegister(NULL)
109 Пустое тело функции.
```

<a id="sym-1248093"></a>

## GetPerModuleBootstrapMap

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 116 · function

```
TMap<FName,TArray<FPendingRegistrant * >> & GetPerModuleBootstrapMap()
```

Границы Ctags · строки 116–120

```
118 Объявляет — static TMap<FName, TArray<FPendingRegistrant*>> PendingRegistrantInfo;
119 Возвращает PendingRegistrantInfo
```

<a id="sym-1248094"></a>

## RemoveCompiledInUObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 125 · prototype

```
void RemoveCompiledInUObjects(TConstArrayView<FName> InModuleNames)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248147)

Комментарий исходника

```
Must be called before modules will unload that contains UObject classes
```

<a id="sym-1248095"></a>

## CheckLiveObjectsInModules

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 128 · prototype

```
bool CheckLiveObjectsInModules(TConstArrayView<FName> InModuleNames)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248144)

Комментарий исходника

```
Can be called to confirm full removal of UObjects in a list of modules
```

<a id="sym-1248096"></a>

## UObjectBase::UObjectBase

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 135 · function

```
UObjectBase::UObjectBase(EObjectFlags InFlags)
```

AST · строки 135–144

```
136 Инициализирует — : ObjectFlags (InFlags) , InternalIndex (INDEX_NONE) , ClassPrivate (nullptr) , OuterPrivate (nullptr)
141 Ветка препроцессора — #if CSV_PROFILER_STATS && CSV_TRACK_UOBJECT_COUNT
142   Вызывает UObjectStats::IncrementUObjectCount()
```

<a id="sym-1248097"></a>

## UObjectBase::UObjectBase

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 154 · function

```
UObjectBase::UObjectBase(UClass * InClass,EObjectFlags InFlags,EInternalObjectFlags InInternalFlags,UObject * InOuter,FName InName,int32 InInternalIndex,int32 InSerialNumber,FRemoteObjectId InRemoteId)
```

AST · строки 154–174

```
162 Инициализирует — : ObjectFlags (InFlags) , InternalIndex (INDEX_NONE) , ClassPrivate (InClass) , OuterPrivate (InOuter)
167 Вызывает check(ClassPrivate)
169 Вызывает AddObject(InName, InInternalFlags, InInternalIndex, InSerialNumber, InRemoteId)
171 Ветка препроцессора — #if CSV_PROFILER_STATS && CSV_TRACK_UOBJECT_COUNT
172   Вызывает UObjectStats::IncrementUObjectCount()
```

<a id="sym-1248098"></a>

## UObjectBase::~UObjectBase

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 180 · function

```
UObjectBase::~UObjectBase()
```

AST · строки 180–195

```
183 Если (UObjectInitialized() && ClassPrivate.GetNoResolve())
186   Вызывает check(IsValidLowLevelForDestruction())
187   Объявляет — constexpr EObjectFlags DestroyedFlags = RF_BeginDestroyed | RF_FinishDestroyed;
188   Вызывает checkf((GetFlags() & DestroyedFlags) == DestroyedFlags, TEXT("Object %s was not properly destroyed"), *GetFName().ToString())
189   Вызывает checkf(InternalIndex == INDEX_NONE, TEXT("Object %s destroyed outside of GC (InternalIndex=%d, expected %d)"), *GetFName().ToString(), InternalIndex, INDEX_NONE)
192 Ветка препроцессора — #if CSV_PROFILER_STATS && CSV_TRACK_UOBJECT_COUNT
193   Вызывает UObjectStats::DecrementUObjectCount()
```

<a id="sym-1248099"></a>

## UObjectBase::DeferredRegister

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 205 · function

```
void UObjectBase::DeferredRegister(UClass * UClassStaticClass,const TCHAR * PackageName,const TCHAR * InName,FRemoteObjectId RemoteId)
```

AST с фрагментами · строки 205–243

```
211 Вызывает check(UObjectInitialized())
213 Объявляет — UPackage* Package = CreatePackage(PackageName);
214 Вызывает check(Package)
215 Вызывает Package->SetPackageFlags(PKG_CompiledIn)
216 Записывает в OuterPrivate значение Package
218 Вызывает check(UClassStaticClass)
219 Вызывает check(!ClassPrivate)
220 Записывает в ClassPrivate значение UClassStaticClass
223 Вызывает AddObject(FName(InName), EInternalObjectFlags::None #if UE_WITH_REMOTE_OBJECT_HANDLE , /*IndernalIndex = */ -1, /*SerialNumber = */ 0, RemoteId #endif )
231 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(InternalIndex);
232 Вызывает ObjectItem->ClearFlags(EInternalObjectFlags::PendingConstruction)
234 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
235   Вызывает checkf(ObjectItem->GetRemoteId().IsValid() && (!RemoteId.IsValid() || RemoteId == ObjectItem->GetRemoteId()), TEXT("Native object %s %s has an unexpected RemoteId:%s (expected:%s)"), *GetClass()->GetName(), *GetFName().ToString(), *ObjectItem->GetRemoteId().ToString(), *RemoteId.ToString())
240 Вызывает check(!GUObjectArray.IsDisregardForGC(this) || GUObjectArray.IndexToObject(InternalIndex)->IsRootSet())
242 Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectBase::DeferredRegister %ls %ls", PackageName, InName)
```

<a id="sym-1248100"></a>

## UObjectBase::AddObject

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 251 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UObjectBase::AddObject(FName InName,EInternalObjectFlags InSetInternalFlags,int32 InInternalIndex,int32 InSerialNumber,FRemoteObjectId InRemoteId)
```

AST · строки 251–273

```
253 Операция — new (&NamePrivate) FNameAndObjectHashIndex(InName)
254 Объявляет — EInternalObjectFlags InternalFlagsToSet = InSetInternalFlags;
255 Если (!IsInGameThread())
257   Обновляет InternalFlagsToSet операцией |= с EInternalObjectFlags::Async
259 Если (ObjectFlags & RF_MarkAsRootSet)
261   Обновляет InternalFlagsToSet операцией |= с EInternalObjectFlags::RootSet
262   Обновляет ObjectFlags операцией &= с ~RF_MarkAsRootSet
264 Если (ObjectFlags & RF_MarkAsNative)
266   Обновляет InternalFlagsToSet операцией |= с EInternalObjectFlags::Native
267   Обновляет ObjectFlags операцией &= с ~RF_MarkAsNative
269 Вызывает GUObjectArray.AllocateUObjectIndex(this, InternalFlagsToSet, InInternalIndex, InSerialNumber, InRemoteId)
270 Вызывает check(InName != NAME_None && InternalIndex >= 0)
271 Вызывает HashObject(this)
272 Вызывает check(IsValidLowLevel())
```

<a id="sym-1248101"></a>

## UObjectBase::LowLevelRename

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 281 · function

```
void UObjectBase::LowLevelRename(FName NewName,UObject * NewOuter)
```

AST с фрагментами · строки 281–338

```
283 Вызывает checkfSlow(!EnumHasAllFlags((EObjectFlags)GetFlagsInternal(), RF_NeedInitialization|RF_MarkAsNative), TEXT("UObjectBase::LowLevelRename called on a native object which is not yet initialized."))
285 Если (AutoRTFM::IsClosed())
287   Объявляет — FName OldName = GetFName();
288   Объявляет — TObjectPtr<UObject> This = static_cast<UObject*>(this);
289   Объявляет — TObjectPtr<UObject> OldOuter = OuterPrivate;
290   Объявляет — TObjectPtr<UObject> NewOuterPtr = NewOuter;
291   Вложенное определение — UE_AUTORTFM_ONABORT(This, NewName, OldName, OldOuter, NewOuterPtr)
319   Операция — ;
320   Операция — UE_AUTORTFM_OPEN { LowLevelRename(NewName, NewOuter); }
324   Завершает вызов без значения
327 Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS_UOBJECT
328   Вызывает ((UObject*)this)->ResetStatID()
330 Вызывает UnhashObject(this)
331 Вызывает check(InternalIndex >= 0)
332 Записывает в NamePrivate.Name значение NewName
333 Если (NewOuter)
335   Записывает в OuterPrivate значение NewOuter
337 Вызывает HashObject(this)
```

<a id="sym-1248102"></a>

## UObjectBase::GetExternalPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 340 · function

```
UPackage * UObjectBase::GetExternalPackage() const
```

AST · строки 340–353

```
343 Если (UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(this) == nullptr)
345   Возвращает CastChecked<UPackage>((UObject*)(this))
347 Объявляет — UPackage* ExternalPackage = nullptr;
348 Если ((GetFlags() & RF_HasExternalPackage) != 0)
350   Записывает в ExternalPackage значение GetObjectExternalPackageThreadSafe(this)
352 Возвращает ExternalPackage
```

<a id="sym-1248103"></a>

## UObjectBase::GetExternalPackageInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 355 · function

```
UPackage * UObjectBase::GetExternalPackageInternal() const
```

AST · строки 355–363

```
358 Если (UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(this) == nullptr)
360   Возвращает CastChecked<UPackage>((UObject*)(this))
362 Возвращает (GetFlags() & RF_HasExternalPackage) != 0 ? GetObjectExternalPackageInternal(this) : nullptr
```

<a id="sym-1248104"></a>

## UObjectBase::SetExternalPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 365 · function

```
void UObjectBase::SetExternalPackage(UPackage * InPackage)
```

AST · строки 365–382

```
368 Если (UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(this) == nullptr)
371   Вызывает check(GetClass()->IsChildOf(UPackage::StaticClass()) && (InPackage == this || InPackage == nullptr))
372   Завершает вызов без значения
374 Если (InPackage)
376   Вызывает HashObjectExternalPackage(this, InPackage)
378 Иначе
380   Вызывает UnhashObjectExternalPackage(this)
```

<a id="sym-1248105"></a>

## UObjectBase::SetClass

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 385 · function

```
void UObjectBase::SetClass(UClass * NewClass)
```

AST · строки 385–398

```
387 Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS_UOBJECT
388   Вызывает ((UObject*)this)->ResetStatID()
391 Вызывает UnhashObject(this)
393 Объявляет — UClass* OldClass = ClassPrivate;
394 Вызывает ClassPrivate->DestroyPersistentUberGraphFrame((UObject*)this)
395 Записывает в ClassPrivate значение NewClass
396 Вызывает ClassPrivate->CreatePersistentUberGraphFrame((UObject*)this, /*bCreateOnlyIfEmpty =*/false, /*bSkipSuperClass =*/false, OldClass)
397 Вызывает HashObject(this)
```

<a id="sym-1248106"></a>

## UObjectBase::IsValidLowLevelForDestruction

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 401 · function

```
bool UObjectBase::IsValidLowLevelForDestruction() const
```

AST с фрагментами · строки 401–416

```
403 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
410 Если (!ClassPrivate.GetNoResolve())
412   Вызывает UE_LOGF(LogUObjectBase, Warning, "Object is not registered")
413   Возвращает false
415 Возвращает true
```

<a id="sym-1248107"></a>

## UObjectBase::IsValidLowLevel

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 422 · function

```
bool UObjectBase::IsValidLowLevel() const
```

AST · строки 422–425

```
424 Возвращает IsValidLowLevelForDestruction() && GUObjectArray.IsValid(this)
```

<a id="sym-1248108"></a>

## UObjectBase::IsValidLowLevelFast

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 427 · function

```
bool UObjectBase::IsValidLowLevelFast(bool bRecursive) const
```

AST с фрагментами · строки 427–486

```
430 Объявляет — const int32 AlignmentCheck = MIN_ALIGNMENT - 1;
433 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
440 Если ((UPTRINT)this & AlignmentCheck)
442   Вызывает UE_LOGF(LogUObjectBase, Error, "\'this\' pointer is misaligned.")
443   Возвращает false
445 Если (*(void**)this == nullptr)
447   Вызывает UE_LOGF(LogUObjectBase, Error, "Virtual functions table is invalid.")
448   Возвращает false
452 Объявляет — UObject* Outer = OuterPrivate.GetNoResolve();
453 Объявляет — UClass* Class = ClassPrivate.GetNoResolve();
454 Объявляет — const UPTRINT CheckZero = (GetFlagsInternal() & ~RF_AllFlags) | ((UPTRINT)Class & AlignmentCheck) | ((UPTRINT)Outer & AlignmentCheck);
455 Если (!!CheckZero)
457   Вызывает UE_LOGF(LogUObjectBase, Error, "Object flags are invalid or either Class or Outer is misaligned")
458   Возвращает false
461 Если (Class == nullptr || !Class->CheckDefaultObjectIsValidLowLevelFast(AlignmentCheck))
463   Ветка препроцессора — #if WITH_LIVE_CODING
466     Если (Class == nullptr || !Class->HasAnyClassFlags(CLASS_NewerVersionExists))
466       Операция — 
469   Вызывает UE_LOGF(LogUObjectBase, Error, "Class pointer is invalid or CDO is invalid.")
470   Возвращает false
474 Если (bRecursive && !Class->IsValidLowLevelFast(false))
476   Вызывает UE_LOGF(LogUObjectBase, Error, "Class object failed IsValidLowLevelFast test.")
477   Возвращает false
480 Если (!GUObjectArray.IsValidIndex(this) || !GetFName().IsValidIndexFast())
482   Вызывает UE_LOGF(LogUObjectBase, Error, "Object array index or name index is invalid.")
483   Возвращает false
485 Возвращает true
```

<a id="sym-1248109"></a>

## UObjectReleaseModuleRegistrants

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 489 · function

```
void UObjectReleaseModuleRegistrants(FName Module)
```

AST · строки 489–521

```
491 Объявляет — TMap<FName, TArray<FPendingRegistrant*>>& PerModuleMap = GetPerModuleBootstrapMap();
493 Объявляет — FName Package = IPluginManager::Get().PackageNameFromModuleName(Module);
495 Объявляет — FName ScriptName = *(FString("/Script/") + Package.ToString());
497 Объявляет — TArray<FPendingRegistrant*>* Array = PerModuleMap.Find(ScriptName);
498 Если (Array)
500   Вызывает SCOPED_BOOT_TIMING("UObjectReleaseModuleRegistrants")
501   Перебор — for (FPendingRegistrant* PendingRegistration : *Array)
503     Если (GLastPendingRegistrant)
505       Записывает в GLastPendingRegistrant->NextAutoRegister значение PendingRegistration
507     Иначе
509       Вызывает check(!GFirstPendingRegistrant)
510       Записывает в GFirstPendingRegistrant значение PendingRegistration
512     Записывает в GLastPendingRegistrant значение PendingRegistration
514   Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectReleaseModuleRegistrants %d items in %ls", Array->Num(), *ScriptName.ToString())
515   Вызывает PerModuleMap.Remove(ScriptName)
517 Иначе
519   Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectReleaseModuleRegistrants no items in %ls", *ScriptName.ToString())
```

<a id="sym-1248110"></a>

## UObjectReleaseAllModuleRegistrants

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 523 · function

```
void UObjectReleaseAllModuleRegistrants()
```

AST · строки 523–546

```
525 Вызывает SCOPED_BOOT_TIMING("UObjectReleaseAllModuleRegistrants")
526 Объявляет — TMap<FName, TArray<FPendingRegistrant*>>& PerModuleMap = GetPerModuleBootstrapMap();
527 Перебор — for (auto& Pair : PerModuleMap)
529   Перебор — for (FPendingRegistrant* PendingRegistration : Pair.Value)
531     Если (GLastPendingRegistrant)
533       Записывает в GLastPendingRegistrant->NextAutoRegister значение PendingRegistration
535     Иначе
537       Вызывает check(!GFirstPendingRegistrant)
538       Записывает в GFirstPendingRegistrant значение PendingRegistration
540     Записывает в GLastPendingRegistrant значение PendingRegistration
542   Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectReleaseAllModuleRegistrants %d items in %ls", Pair.Value.Num(), *Pair.Key.ToString())
544 Вызывает PerModuleMap.Empty()
545 Вызывает ProcessNewlyLoadedUObjects()
```

<a id="sym-1248111"></a>

## DumpPendingUObjectModules

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 548 · function

```
void DumpPendingUObjectModules(const TArray<FString> & Args)
```

AST · строки 548–555

```
550 Объявляет — TMap<FName, TArray<FPendingRegistrant*>>& PerModuleMap = GetPerModuleBootstrapMap();
551 Перебор — for (auto& Pair : PerModuleMap)
553   Вызывает UE_LOGF(LogUObjectBootstrap, Display, "Not yet loaded: %d items in %ls", Pair.Value.Num(), *Pair.Key.ToString())
```

<a id="sym-1248112"></a>

## UObjectBase::Register

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 566 · function

```
void UObjectBase::Register(class UClass * (* StaticClassFn)(),const TCHAR * PackageName,const TCHAR * InName)
```

AST с фрагментами · строки 566–600

```
568 Вызывает LLM_SCOPE(ELLMTag::UObject)
569 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectBase)
570 Объявляет — TStripedMap<4, UObjectBase*, FPendingRegistrantInfo>& PendingRegistrants = FPendingRegistrantInfo::GetMap();
572 Объявляет — FPendingRegistrant* PendingRegistration = new FPendingRegistrant(this);
573 Вызывает PendingRegistrants.Add(this, FPendingRegistrantInfo(StaticClassFn, InName, PackageName #if UE_WITH_REMOTE_OBJECT_HANDLE , FRemoteObjectId::Generate(this, InName, PackageName) #endif ))
579 Ветка препроцессора — #if USE_PER_MODULE_UOBJECT_BOOTSTRAP
580   Если (FName(PackageName) != FName("/Script/CoreUObject"))
582     Объявляет — TMap<FName, TArray<FPendingRegistrant*>>& PerModuleMap = GetPerModuleBootstrapMap();
584     Вызывает PerModuleMap.FindOrAdd(FName(PackageName)).Add(PendingRegistration)
586   Фрагмент с неоднозначным синтаксисом — else
589 Если (GLastPendingRegistrant)
591   Записывает в GLastPendingRegistrant->NextAutoRegister значение PendingRegistration
593 Иначе
595   Вызывает check(!GFirstPendingRegistrant)
596   Записывает в GFirstPendingRegistrant значение PendingRegistration
598 Записывает в GLastPendingRegistrant значение PendingRegistration
```

<a id="sym-1248113"></a>

## UObjectBase::GetPendingRegistrantRemoteId

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 604 · function

```
FRemoteObjectId UObjectBase::GetPendingRegistrantRemoteId() const
```

AST · строки 604–616

```
606 Объявляет — FRemoteObjectId RemoteId;
607 Объявляет — TStripedMap<4, UObjectBase*, FPendingRegistrantInfo>& PendingRegistrants = FPendingRegistrantInfo::GetMap();
608 Объявляет — bool bFound = PendingRegistrants.FindAndApply(this, [&RemoteId](const FPendingRegistrantInfo& Info) { RemoteId = Info.RemoteId; } );
614 Вызывает check(bFound)
615 Возвращает RemoteId
```

<a id="sym-1248114"></a>

## UObjectBase::GetPendingRegistrantRemoteId::__anonb008e0390102

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 610 · function

```
UObjectBase::GetPendingRegistrantRemoteId::__anonb008e0390102(const FPendingRegistrantInfo& Info)
```

Лямбда AST · строки 610–612

```
609 Захват лямбды — [&RemoteId]
611 Записывает в RemoteId значение Info.RemoteId
```

<a id="sym-1248115"></a>

## DequeuePendingAutoRegistrants

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 624 · function

```
void DequeuePendingAutoRegistrants(TArray<FPendingRegistrant> & OutPendingRegistrants)
```

AST · строки 624–638

```
628 Объявляет — FPendingRegistrant* NextPendingRegistrant = GFirstPendingRegistrant;
629 Записывает в GFirstPendingRegistrant значение NULL
630 Записывает в GLastPendingRegistrant значение NULL
631 Цикл с условием — while(NextPendingRegistrant)
633   Объявляет — FPendingRegistrant* PendingRegistrant = NextPendingRegistrant;
634   Вызывает OutPendingRegistrants.Add(*PendingRegistrant)
635   Записывает в NextPendingRegistrant значение PendingRegistrant->NextAutoRegister
636   Операция — delete PendingRegistrant
637 Операция — ;
```

<a id="sym-1248116"></a>

## UObjectProcessRegistrants

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 643 · function

```
void UObjectProcessRegistrants()
```

AST · строки 643–663

```
645 Вызывает SCOPED_BOOT_TIMING("UObjectProcessRegistrants")
647 Вызывает check(UObjectInitialized())
649 Объявляет — TArray<FPendingRegistrant> PendingRegistrants;
650 Вызывает DequeuePendingAutoRegistrants(PendingRegistrants)
652 Цикл — for(int32 RegistrantIndex = 0;RegistrantIndex < PendingRegistrants.Num();++RegistrantIndex)
654   Объявляет — const FPendingRegistrant& PendingRegistrant = PendingRegistrants[RegistrantIndex];
656   Вызывает UObjectForceRegistration(PendingRegistrant.Object, false)
658   Вызывает check(PendingRegistrant.Object->GetClass())
661   Вызывает DequeuePendingAutoRegistrants(PendingRegistrants)
```

<a id="sym-1248117"></a>

## UObjectForceRegistration

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 665 · function

```
void UObjectForceRegistration(UObjectBase * Object,bool bCheckForModuleRelease)
```

AST с фрагментами · строки 665–701

```
667 Вызывает LLM_SCOPE(ELLMTag::UObject)
668 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectBase)
669 Объявляет — TStripedMap<4, UObjectBase*, FPendingRegistrantInfo>& PendingRegistrants = FPendingRegistrantInfo::GetMap();
671 Объявляет — const TCHAR* Name;
672 Объявляет — const TCHAR* PackageName;
673 Объявляет — UClass* StaticClass;
674 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
675   Объявляет — FRemoteObjectId RemoteId;
677 Если (PendingRegistrants.RemoveIf(Object, [&](FPendingRegistrantInfo& Info) { PackageName = Info.PackageName; Name = Info.Name; StaticClass = Info.StaticClassFn(); #if UE_WITH_REMOTE_OBJECT_HANDLE RemoteId = Info.RemoteId; #endif return true; }))
689   Ветка препроцессора — #if USE_PER_MODULE_UOBJECT_BOOTSTRAP
690     Если (bCheckForModuleRelease)
692       Вызывает UObjectReleaseModuleRegistrants(FName(PackageName))
695   Вызывает Object->DeferredRegister(StaticClass, PackageName, Name #if UE_WITH_REMOTE_OBJECT_HANDLE , RemoteId #endif )
```

<a id="sym-1248118"></a>

## UObjectForceRegistration::__anonb008e0390202

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 679 · function

```
UObjectForceRegistration::__anonb008e0390202(FPendingRegistrantInfo& Info)
```

Лямбда AST · строки 679–687

```
678 Захват лямбды — [&]
680 Записывает в PackageName значение Info.PackageName
681 Записывает в Name значение Info.Name
682 Записывает в StaticClass значение Info.StaticClassFn()
683 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
684   Записывает в RemoteId значение Info.RemoteId
686 Возвращает true
```

<a id="sym-1248119"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 705 · function

```
void RegisterCompiledInInfo(class UScriptStruct * (* InOuterRegister)(ETypeConstructPhase),const TCHAR * InPackageName,const TCHAR * InName,FStructRegistrationInfo & InInfo,const FStructReloadVersionInfo & InVersionInfo)
```

AST · строки 705–710

```
707 Вызывает check(InOuterRegister)
708 Вызывает FStructDeferredRegistry::Get().AddRegistration(InOuterRegister, InPackageName, InName, InInfo, InVersionInfo)
709 Вызывает NotifyRegistrationEvent(InPackageName, InName, ENotifyRegistrationType::NRT_Struct, ENotifyRegistrationPhase::NRP_Added, (FTypeConstructFunc*)InOuterRegister, false)
```

<a id="sym-1248120"></a>

## GetStaticStruct

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 712 · function

```
class:UScriptStruct * GetStaticStruct(class UScriptStruct * (* InRegister)(ETypeConstructPhase),UObject * StructOuter,const TCHAR * StructName)
```

AST · строки 712–717

```
714 Объявляет — UScriptStruct *Result = (*InRegister)(ETypeConstructPhase::Inner);
715 Вызывает NotifyRegistrationEvent(*StructOuter->GetOutermost()->GetName(), StructName, ENotifyRegistrationType::NRT_Struct, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Result)
716 Возвращает Result
```

<a id="sym-1248121"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 721 · function

```
void RegisterCompiledInInfo(class UEnum * (* InOuterRegister)(ETypeConstructPhase),const TCHAR * InPackageName,const TCHAR * InName,FEnumRegistrationInfo & InInfo,const FEnumReloadVersionInfo & InVersionInfo)
```

AST · строки 721–726

```
723 Вызывает check(InOuterRegister)
724 Вызывает FEnumDeferredRegistry::Get().AddRegistration(InOuterRegister, InPackageName, InName, InInfo, InVersionInfo)
725 Вызывает NotifyRegistrationEvent(InPackageName, InName, ENotifyRegistrationType::NRT_Enum, ENotifyRegistrationPhase::NRP_Added, (FTypeConstructFunc*)InOuterRegister, false)
```

<a id="sym-1248122"></a>

## GetStaticEnum

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 728 · function

```
class:UEnum * GetStaticEnum(class UEnum * (* InRegister)(ETypeConstructPhase),UObject * EnumOuter,const TCHAR * EnumName)
```

AST · строки 728–733

```
730 Объявляет — UEnum *Result = (*InRegister)(ETypeConstructPhase::Inner);
731 Вызывает NotifyRegistrationEvent(*EnumOuter->GetOutermost()->GetName(), EnumName, ENotifyRegistrationType::NRT_Enum, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Result)
732 Возвращает Result
```

<a id="sym-1248123"></a>

## UObjectBase::GetFNameForStatID

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 736 · function

```
FName UObjectBase::GetFNameForStatID() const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает GetFName()
```

<a id="sym-1248124"></a>

## UObjectBase::RemoveClassPrefix

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 742 · function

```
FString UObjectBase::RemoveClassPrefix(const TCHAR * ClassName)
```

AST · строки 742–752

```
744 Объявляет — static const TCHAR* DeprecatedPrefix = TEXT("DEPRECATED_");
745 Объявляет — FString NameWithoutPrefix(ClassName);
746 Вызывает NameWithoutPrefix.MidInline(1, MAX_int32, EAllowShrinking::No)
747 Если (NameWithoutPrefix.StartsWith(DeprecatedPrefix))
749   Вызывает NameWithoutPrefix.MidInline(FCString::Strlen(DeprecatedPrefix), MAX_int32, EAllowShrinking::No)
751 Возвращает NameWithoutPrefix
```

<a id="sym-1248125"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 755 · function

```
void RegisterCompiledInInfo(class UClass * (* InRegister)(ETypeConstructPhase),const TCHAR * InPackageName,const TCHAR * InName,FClassRegistrationInfo & InInfo,const FClassReloadVersionInfo & InVersionInfo)
```

AST · строки 755–769

```
757 Вызывает check(InRegister)
758 Объявляет — FClassDeferredRegistry::AddResult result = FClassDeferredRegistry::Get().AddRegistration(InRegister, InPackageName, InName, InInfo, InVersionInfo);
759 Ветка препроцессора — #if WITH_RELOAD
760   Если (result == FClassDeferredRegistry::AddResult::ExistingChanged && !IsReloadActive())
763     Вызывает UE_LOGF(LogUObjectBase, Fatal, "Trying to recreate changed class '%ls' outside of hot reload and live coding!", InName)
766 Объявляет — FString NoPrefix(UObjectBase::RemoveClassPrefix(InName));
767 Вызывает NotifyRegistrationEvent(InPackageName, *NoPrefix, ENotifyRegistrationType::NRT_Class, ENotifyRegistrationPhase::NRP_Added, (FTypeConstructFunc*)InRegister, false)
768 Вызывает NotifyRegistrationEvent(InPackageName, *(FString(DEFAULT_OBJECT_PREFIX) + NoPrefix), ENotifyRegistrationType::NRT_ClassCDO, ENotifyRegistrationPhase::NRP_Added, (FTypeConstructFunc*)InRegister, false)
```

<a id="sym-1248126"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 773 · function

```
void RegisterCompiledInInfo(UPackage * (* InOuterRegister)(ETypeConstructPhase),const TCHAR * InPackageName,FPackageRegistrationInfo & InInfo,const FPackageReloadVersionInfo & InVersionInfo)
```

AST · строки 773–779

```
775 Ветка препроцессора — #if WITH_RELOAD
776   Вызывает check(InOuterRegister)
777   Вызывает FPackageDeferredRegistry::Get().AddRegistration(InOuterRegister, TEXT(""), InPackageName, InInfo, InVersionInfo)
```

<a id="sym-1248127"></a>

## RegisterCompiledInInfo

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 782 · function

```
void RegisterCompiledInInfo(const TCHAR * PackageName,const FClassRegisterCompiledInInfo * ClassInfo,size_t NumClassInfo,const FStructRegisterCompiledInInfo * StructInfo,size_t NumStructInfo,const FEnumRegisterCompiledInInfo * EnumInfo,size_t NumEnumInfo,const FPartialRegisterCompiledInInfo * PartialsInfo,size_t NumPartialsInfo)
```

AST · строки 782–814

```
784 Вызывает LLM_SCOPE(ELLMTag::UObject)
785 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectBase)
787 Цикл — for (size_t Index = 0; Index < NumClassInfo; ++Index)
789   Объявляет — const FClassRegisterCompiledInInfo& Info = ClassInfo[Index];
790   Вызывает RegisterCompiledInInfo(Info.Register, PackageName, Info.Name, *Info.Info, Info.VersionInfo)
793 Цикл — for (size_t Index = 0; Index < NumStructInfo; ++Index)
795   Объявляет — const FStructRegisterCompiledInInfo& Info = StructInfo[Index];
796   Вызывает RegisterCompiledInInfo(Info.OuterRegister, PackageName, Info.Name, *Info.Info, Info.VersionInfo)
797   Если (Info.CreateCppStructOps != nullptr)
799     Вызывает UScriptStruct::DeferCppStructOps(FTopLevelAssetPath(FName(PackageName), FName(Info.Name)), (UScriptStruct::ICppStructOps*)Info.CreateCppStructOps())
803 Цикл — for (size_t Index = 0; Index < NumEnumInfo; ++Index)
805   Объявляет — const FEnumRegisterCompiledInInfo& Info = EnumInfo[Index];
806   Вызывает RegisterCompiledInInfo(Info.OuterRegister, PackageName, Info.Name, *Info.Info, Info.VersionInfo)
809 Цикл — for (size_t Index = 0; Index < NumPartialsInfo; ++Index)
811   Объявляет — const FPartialRegisterCompiledInInfo& Info = PartialsInfo[Index];
812   Вызывает FPartialDeferredRegistry::Get().AddRegistration(Info.OuterRegister, PackageName, Info.Name, *Info.Info, Info.VersionInfo)
```

<a id="sym-1248128"></a>

## UClassRegisterAllCompiledInClasses

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 817 · function

```
void UClassRegisterAllCompiledInClasses()
```

AST · строки 817–847

```
819 Ветка препроцессора — #if WITH_RELOAD
820   Объявляет — TArray<UClass*> AddedClasses;
822 Вызывает SCOPED_BOOT_TIMING("UClassRegisterAllCompiledInClasses")
823 Вызывает LLM_SCOPE(ELLMTag::UObject)
824 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectBase)
826 Объявляет — FClassDeferredRegistry& Registry = FClassDeferredRegistry::Get();
828 Вызывает Registry.ProcessChangedObjects()
830 Перебор — for (const FClassDeferredRegistry::FRegistrant& Registrant : Registry.GetRegistrations())
832   Объявляет — UClass* RegisteredClass = FClassDeferredRegistry::InnerRegister(Registrant);
833   Ветка препроцессора — #if WITH_RELOAD
834     Если (IsReloadActive() && Registrant.OldSingleton == nullptr)
836       Вызывает AddedClasses.Add(RegisteredClass)
841 Ветка препроцессора — #if WITH_RELOAD
842   Если (AddedClasses.Num() > 0)
844     Вызывает FCoreUObjectDelegates::ReloadAddedClassesDelegate.Broadcast(AddedClasses)
```

<a id="sym-1248129"></a>

## UClassReplaceReloadClasses

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 852 · function

```
void UClassReplaceReloadClasses()
```

AST с фрагментами · строки 852–875

```
854 Перебор — for (const FClassDeferredRegistry::FRegistrant& Registrant : FClassDeferredRegistry::Get().GetRegistrations())
856   Если (Registrant.OldSingleton == nullptr)
858     Переходит к следующей итерации — continue;
861   Объявляет — UClass* RegisteredClass = nullptr;
862   Если (Registrant.bHasChanged)
864     Записывает в RegisteredClass значение FClassDeferredRegistry::InnerRegister(Registrant)
867   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCoreUObjectDelegates::RegisterClassForHotReloadReinstancingDelegate.Broadcast(Registrant.OldSingleton, RegisteredClass, Registrant.bHasChanged ? EHotReloadedClassFlags::Changed : EHotReloadedClassFlags::None);
869   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
872 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCoreUObjectDelegates::ReinstanceHotReloadedClassesDelegate.Broadcast();
874 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1248130"></a>

## UObjectLoadAllCompiledInDefaultProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 882 · function

```
void UObjectLoadAllCompiledInDefaultProperties(TArray<UClass * > & OutAllNewClasses)
```

AST · строки 882–1033

```
884 Вызывает TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("UObjectLoadAllCompiledInDefaultProperties"))
886 Объявляет — static FName LongEnginePackageName("/Script/Engine");
888 Объявляет — FClassDeferredRegistry& ClassRegistry = FClassDeferredRegistry::Get();
890 Если (ClassRegistry.HasPendingRegistrations())
892   Вызывает SCOPED_BOOT_TIMING("UObjectLoadAllCompiledInDefaultProperties")
893   Объявляет — TArray<UClass*> NewClasses;
894   Объявляет — TArray<UClass*> NewClassesInCoreUObject;
895   Объявляет — TArray<UClass*> NewClassesInEngine;
897   Вызывает SCOPED_BOOT_TIMING("DoPendingOuterRegistrations")
898   Вызывает ClassRegistry.DoPendingOuterRegistrations(true, [&OutAllNewClasses, &NewClasses, &NewClassesInCoreUObject, &NewClassesInEngine](const TCHAR* PackageName, UClass& Class) -> void { UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectLoadAllCompiledInDefaultProperties After Registrant %ls %ls", PackageName, *Class.GetName()); if (Class.GetOutermost()->GetFName() == GLongCoreUObjectPackageName) { NewClassesInCoreUObject.Add(&Class); } else if (Class.GetOutermost()->GetFName() == LongEnginePackageName) { NewClassesInEngine.Add(&Class); } else { NewClasses.Add(&Class); } OutAllNewClasses.Add(&Class); })
923   Вызывает SCOPED_BOOT_TIMING("SortClassesByDepth")
927   Объявляет — TMap<const UClass*, int32> DepthMemo;
928   Вызывает DepthMemo.Reserve(OutAllNewClasses.Num())
929   Объявляет — auto SortByClassDepth = [&DepthMemo](TArray<UClass*>& Classes) { Algo::StableSort(Classes, [&DepthMemo](const UClass* A, const UClass* B) { int32& ADepth = DepthMemo.FindOrAdd(A); if (ADepth == 0) { do { ADepth++; A = A->GetSuperClass(); } while (A); } int32& BDepth = DepthMemo.FindOrAdd(B); if (BDepth == 0) { do { BDepth++; B = B->GetSuperClass(); } while (B); } return ADepth < BDepth; }); };
954   Вызывает SortByClassDepth(NewClassesInCoreUObject)
955   Вызывает SortByClassDepth(NewClassesInEngine)
956   Вызывает SortByClassDepth(NewClasses)
957   Вызывает checkf(DepthMemo.Num() <= OutAllNewClasses.Num(), TEXT("If we've added more than we reserved initially, we resized while iterating which may indicate a use-after-free problem."))
960   Объявляет — auto NotifyClassFinishedRegistrationEvents = [](TArray<UClass*>& Classes) { for (UClass* Class : Classes) { TCHAR PackageName[FName::StringBufferSize]; TCHAR ClassName[FName::StringBufferSize]; Class->GetOutermost()->GetFName().ToString(PackageName); Class->GetFName().ToString(ClassName); NotifyRegistrationEvent(PackageName, ClassName, ENotifyRegistrationType::NRT_Class, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Class); } };
974   Вызывает SCOPED_BOOT_TIMING("NotifyClassFinishedRegistrationEvents")
975   Вызывает NotifyClassFinishedRegistrationEvents(NewClassesInCoreUObject)
976   Вызывает NotifyClassFinishedRegistrationEvents(NewClassesInEngine)
977   Вызывает NotifyClassFinishedRegistrationEvents(NewClasses)
981   Вызывает SCOPED_BOOT_TIMING("CoreUObject Classes")
982   Перебор — for (UClass* Class : NewClassesInCoreUObject) // we do these first because we assume these never trigger loads
984     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject Begin %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
985     Вызывает Class->GetDefaultObject()
986     Ветка препроцессора — #if UE_WITH_IMMUTABLE_CDO
987       Вызывает Class->GetImmutableDefaultObject()
989     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject End %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
993   Вызывает SCOPED_BOOT_TIMING("Engine Classes")
994   Перебор — for (UClass* Class : NewClassesInEngine) // we do these second because we want to bring the engine up before the game
996     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject Begin %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
997     Вызывает Class->GetDefaultObject()
998     Ветка препроцессора — #if UE_WITH_IMMUTABLE_CDO
999       Вызывает Class->GetImmutableDefaultObject()
1001     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject End %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
1005   Вызывает SCOPED_BOOT_TIMING("Other Classes")
1006   Перебор — for (UClass* Class : NewClasses)
1008     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject Begin %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
1009     Вызывает Class->GetDefaultObject()
1010     Ветка препроцессора — #if UE_WITH_IMMUTABLE_CDO
1011       Вызывает Class->GetImmutableDefaultObject()
1013     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject End %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
1016   Объявляет — FFeedbackContext& ErrorsFC = UClass::GetDefaultPropertiesFeedbackContext();
1017   Если (ErrorsFC.GetNumErrors() || ErrorsFC.GetNumWarnings())
1019     Объявляет — TArray<FString> AllErrorsAndWarnings;
1020     Вызывает ErrorsFC.GetErrorsAndWarningsAndEmpty(AllErrorsAndWarnings)
1022     Объявляет — FString AllInOne;
1023     Вызывает UE_LOGF(LogUObjectBase, Warning, "-------------- Default Property warnings and errors:")
1024     Перебор — for (const FString& ErrorOrWarning : AllErrorsAndWarnings)
1026       Вызывает UE_LOGF(LogUObjectBase, Warning, "%ls", *ErrorOrWarning)
1027       Обновляет AllInOne операцией += с ErrorOrWarning
1028       Обновляет AllInOne операцией += с TEXT("\n")
1030     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( NSLOCTEXT("Core", "DefaultPropertyWarningAndErrors", "Default Property warnings and errors:\n{0}"), FText::FromString( AllInOne ) ) )
```

<a id="sym-1248131"></a>

## UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390302

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 899 · function

```
void UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390302(const TCHAR* PackageName, UClass& Class)
```

Лямбда AST · строки 899–916

```
898 Захват лямбды — [&OutAllNewClasses, &NewClasses, &NewClassesInCoreUObject, &NewClassesInEngine]
900 Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectLoadAllCompiledInDefaultProperties After Registrant %ls %ls", PackageName, *Class.GetName())
902 Если (Class.GetOutermost()->GetFName() == GLongCoreUObjectPackageName)
904   Вызывает NewClassesInCoreUObject.Add(&Class)
906 Иначе
906   Если (Class.GetOutermost()->GetFName() == LongEnginePackageName)
908     Вызывает NewClassesInEngine.Add(&Class)
910   Иначе
912     Вызывает NewClasses.Add(&Class)
915 Вызывает OutAllNewClasses.Add(&Class)
```

<a id="sym-1248132"></a>

## UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390402

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 930 · function

```
UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390402(TArray<UClass*>& Classes)
```

Лямбда AST · строки 930–953

```
929 Захват лямбды — [&DepthMemo]
931 Вызывает Algo::StableSort(Classes, [&DepthMemo](const UClass* A, const UClass* B) { int32& ADepth = DepthMemo.FindOrAdd(A); if (ADepth == 0) { do { ADepth++; A = A->GetSuperClass(); } while (A); } int32& BDepth = DepthMemo.FindOrAdd(B); if (BDepth == 0) { do { BDepth++; B = B->GetSuperClass(); } while (B); } return ADepth < BDepth; })
```

<a id="sym-1248133"></a>

## UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390402::__anonb008e0390502

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 932 · function

```
UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390402::__anonb008e0390502(const UClass* A, const UClass* B)
```

Лямбда AST · строки 932–952

```
931 Захват лямбды — [&DepthMemo]
933 Объявляет — int32& ADepth = DepthMemo.FindOrAdd(A);
934 Если (ADepth == 0)
936   Тело цикла — do
938     Операция — ADepth++
939     Записывает в A значение A->GetSuperClass()
936   Условие продолжения — (A)
942 Объявляет — int32& BDepth = DepthMemo.FindOrAdd(B);
943 Если (BDepth == 0)
945   Тело цикла — do
947     Операция — BDepth++
948     Записывает в B значение B->GetSuperClass()
945   Условие продолжения — (B)
951 Возвращает ADepth < BDepth
```

<a id="sym-1248134"></a>

## UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390602

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 961 · function

```
UObjectLoadAllCompiledInDefaultProperties::__anonb008e0390602(TArray<UClass*>& Classes)
```

Лямбда AST · строки 961–970

```
960 Захват лямбды — []
962 Перебор — for (UClass* Class : Classes)
964   Объявляет — TCHAR PackageName[FName::StringBufferSize];
965   Объявляет — TCHAR ClassName[FName::StringBufferSize];
966   Вызывает Class->GetOutermost()->GetFName().ToString(PackageName)
967   Вызывает Class->GetFName().ToString(ClassName)
968   Вызывает NotifyRegistrationEvent(PackageName, ClassName, ENotifyRegistrationType::NRT_Class, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Class)
```

<a id="sym-1248135"></a>

## UObjectLoadAllCompiledInStructs

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1038 · function

```
void UObjectLoadAllCompiledInStructs()
```

AST · строки 1038–1054

```
1040 Вызывает SCOPED_BOOT_TIMING("UObjectLoadAllCompiledInStructs")
1042 Объявляет — FEnumDeferredRegistry& EnumRegistry = FEnumDeferredRegistry::Get();
1043 Объявляет — FStructDeferredRegistry& StructRegistry = FStructDeferredRegistry::Get();
1046 Вызывает SCOPED_BOOT_TIMING("UObjectLoadAllCompiledInStructs -  CreatePackages (could be optimized!)")
1047 Вызывает EnumRegistry.DoPendingPackageRegistrations()
1048 Вызывает StructRegistry.DoPendingPackageRegistrations()
1052 Вызывает EnumRegistry.DoPendingOuterRegistrations(true)
1053 Вызывает StructRegistry.DoPendingOuterRegistrations(true)
```

<a id="sym-1248136"></a>

## RegisterModularObjectsProcessing

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1057 · function

```
void RegisterModularObjectsProcessing()
```

AST · строки 1057–1070

```
1059 Вызывает UE_CALL_ONCE([]() { FModuleManager::Get().OnProcessLoadedObjectsCallback().AddStatic(ProcessNewlyLoadedUObjects); FModuleManager::Get().OnModulesUnloaded().AddStatic(RemoveCompiledInUObjects); FModuleManager::Get().OnCheckLiveObjectsInModulesCallback().BindStatic(CheckLiveObjectsInModules); FCoreUObjectDelegates::GarbageCollectComplete.AddLambda([]() { FModuleManager::Get().OnObjectCleanup(); }); })
```

<a id="sym-1248137"></a>

## RegisterModularObjectsProcessing::__anonb008e0390702

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1060 · function

```
RegisterModularObjectsProcessing::__anonb008e0390702()
```

Лямбда AST · строки 1060–1069

```
1059 Захват лямбды — []
1061 Вызывает FModuleManager::Get().OnProcessLoadedObjectsCallback().AddStatic(ProcessNewlyLoadedUObjects)
1062 Вызывает FModuleManager::Get().OnModulesUnloaded().AddStatic(RemoveCompiledInUObjects)
1063 Вызывает FModuleManager::Get().OnCheckLiveObjectsInModulesCallback().BindStatic(CheckLiveObjectsInModules)
1065 Вызывает FCoreUObjectDelegates::GarbageCollectComplete.AddLambda([]() { FModuleManager::Get().OnObjectCleanup(); })
```

<a id="sym-1248138"></a>

## RegisterModularObjectsProcessing::__anonb008e0390702::__anonb008e0390802

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1066 · function

```
RegisterModularObjectsProcessing::__anonb008e0390702::__anonb008e0390802()
```

Лямбда AST · строки 1066–1068

```
1065 Захват лямбды — []
1067 Вызывает FModuleManager::Get().OnObjectCleanup()
```

<a id="sym-1248139"></a>

## ProcessNewlyLoadedUObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1073 · function

```
void ProcessNewlyLoadedUObjects(FName InModuleName,bool bCanProcessNewlyLoadedObjects)
```

AST · строки 1073–1176

```
1075 Вызывает SCOPED_BOOT_TIMING("ProcessNewlyLoadedUObjects")
1076 Ветка препроцессора — #if USE_PER_MODULE_UOBJECT_BOOTSTRAP
1077   Если (InModuleName != NAME_None)
1079     Вызывает UObjectReleaseModuleRegistrants(InModuleName)
1082 Если (!bCanProcessNewlyLoadedObjects)
1084   Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.Broadcast(InModuleName, ECompiledInUObjectsRegisteredStatus::Delayed)
1085   Завершает вызов без значения
1087 Вызывает LLM_SCOPE(ELLMTag::UObject)
1088 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectBase)
1089 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ProcessNewlyLoadedUObjects"), STAT_ProcessNewlyLoadedUObjects, STATGROUP_ObjectVerbose)
1091 Объявляет — FPackageDeferredRegistry& PackageRegistry = FPackageDeferredRegistry::Get();
1092 Объявляет — FClassDeferredRegistry& ClassRegistry = FClassDeferredRegistry::Get();
1093 Объявляет — FStructDeferredRegistry& StructRegistry = FStructDeferredRegistry::Get();
1094 Объявляет — FEnumDeferredRegistry& EnumRegistry = FEnumDeferredRegistry::Get();
1095 Объявляет — FPartialDeferredRegistry& PartialRegistry = FPartialDeferredRegistry::Get();
1097 Вызывает PackageRegistry.ProcessChangedObjects(true)
1098 Вызывает StructRegistry.ProcessChangedObjects()
1099 Вызывает EnumRegistry.ProcessChangedObjects()
1101 Вызывает UClassRegisterAllCompiledInClasses()
1103 Объявляет — bool bNewUObjects = false;
1104 Объявляет — TArray<UClass*> AllNewClasses;
1105 Цикл с условием — while (GFirstPendingRegistrant || ClassRegistry.HasPendingRegistrations() || StructRegistry.HasPendingRegistrations() || EnumRegistry.HasPendingRegistrations() || PartialRegistry.HasPendingRegistrations())
1111   Если (bNewUObjects)
1117     Вызывает UClassRegisterAllCompiledInClasses()
1120   Записывает в bNewUObjects значение true
1123   Перебор — for (const FPartialDeferredRegistry::FRegistrant& Registrant : PartialRegistry.GetRegistrations())
1125     Объявляет — UE::CoreUObject::Private::FPartialClass* Params = Registrant.RegisterFn(ETypeConstructPhase::Outer);
1126     Вызывает Params->LinkToClass(*Params->Class(ETypeConstructPhase::Inner))
1128   Вызывает PartialRegistry.EmptyRegistrations()
1131   Вызывает UObjectProcessRegistrants()
1132   Вызывает UObjectLoadAllCompiledInStructs()
1134   Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.Broadcast(InModuleName, ECompiledInUObjectsRegisteredStatus::PreCDO)
1136   Вызывает UObjectLoadAllCompiledInDefaultProperties(AllNewClasses)
1139 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.Broadcast(InModuleName, ECompiledInUObjectsRegisteredStatus::PostCDO)
1141 Ветка препроцессора — #if WITH_RELOAD
1142   Объявляет — IReload* Reload = GetActiveReloadInterface();
1143   Если (Reload != nullptr)
1145     Вызывает UClassReplaceReloadClasses()
1146     Вызывает PackageRegistry.NotifyReload(*Reload)
1147     Вызывает EnumRegistry.NotifyReload(*Reload)
1148     Вызывает StructRegistry.NotifyReload(*Reload)
1149     Вызывает ClassRegistry.NotifyReload(*Reload)
1150     Вызывает Reload->Reinstance()
1154 Вызывает PackageRegistry.EmptyRegistrations()
1155 Вызывает EnumRegistry.EmptyRegistrations()
1156 Вызывает StructRegistry.EmptyRegistrations()
1157 Вызывает ClassRegistry.EmptyRegistrations()
1159 Объявляет — TStripedMap<4, UObjectBase*, FPendingRegistrantInfo>& PendingRegistrants = FPendingRegistrantInfo::GetMap();
1160 Если (PendingRegistrants.Num() == 0 && PendingRegistrants.GetAllocatedSize() > 0)
1162   Вызывает PendingRegistrants.Shrink()
1165 Если (bNewUObjects && !GIsInitialLoad)
1167   Перебор — for (UClass* Class : AllNewClasses)
1170     Если (!Class->HasAnyFlags(RF_ClassDefaultObject) && !Class->HasAnyClassFlags(CLASS_TokenStreamAssembled))
1172       Вызывает Class->AssembleReferenceTokenStream()
```

<a id="sym-1248140"></a>

## GetScriptPackagesFromModuleNames

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1179 · function

```
TArray<UPackage * > GetScriptPackagesFromModuleNames(TConstArrayView<FName> InModuleNames,TArray<FName> * OutPackageNames=nullptr)
```

AST · строки 1179–1222

```
1181 Объявляет — TArray<UPackage*> Packages;
1183 Вызывает Packages.Reserve(3 * InModuleNames.Num())
1184 Если (OutPackageNames)
1186   Вызывает OutPackageNames->Reserve(3 * InModuleNames.Num())
1189 Перебор — for (const FName ModuleName : InModuleNames)
1192   Объявляет — const FName ModulePackageName = WriteToString<256>(TEXT("/Script/"), ModuleName).ToString();
1193   Если (UPackage* Package = FindObjectFast<UPackage>(/* Outer */ nullptr, ModulePackageName))
1195     Вызывает Packages.Add(Package)
1199   Объявляет — const FName PluginName = IPluginManager::Get().PackageNameFromModuleName(ModuleName);
1200   Объявляет — const FName PluginPackageName = WriteToString<256>(TEXT("/Script/"), PluginName).ToString();
1201   Если (UPackage* Package = FindObjectFast<UPackage>(/* Outer */ nullptr, PluginPackageName))
1203     Вызывает Packages.AddUnique(Package)
1207   Объявляет — const FName VersePackageName = WriteToString<256>(TEXT("/"), PluginName, TEXT("/_Verse/VNI/"), ModuleName).ToString();
1208   Если (UPackage* Package = FindObjectFast<UPackage>(/* Outer */ nullptr, VersePackageName))
1210     Вызывает Packages.Add(Package)
1213   Если (OutPackageNames)
1215     Вызывает OutPackageNames->Add(ModulePackageName)
1216     Вызывает OutPackageNames->AddUnique(PluginPackageName)
1217     Вызывает OutPackageNames->Add(VersePackageName)
1221 Возвращает Packages
```

<a id="sym-1248141"></a>

## RemoveObjectsInPackages

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1224 · function

```
void RemoveObjectsInPackages(TConstArrayView<UPackage * > Packages,TArray<FName> PackageNames)
```

AST · строки 1224–1265

```
1226 Вызывает LLM_SCOPE(ELLMTag::UObject)
1227 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectBase)
1228 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("RemoveObjectsInPackages"), STAT_RemoveObjectsInModules, STATGROUP_ObjectVerbose)
1230 Объявляет — TSet<const UObject*> ObjectsToRemove;
1231 Объявляет — const FPermanentObjectPoolExtents PermanentPool;
1233 Перебор — for (UPackage* Package : Packages)
1235   Вызывает UE_LOGF(LogUObjectBase, Log, "RemoveObjectsInPackages: removing package %ls", *Package->GetName())
1237   Вызывает ForEachObjectWithPackage(Package, [&PermanentPool, &ObjectsToRemove](UObject* InObject) mutable -> bool { if (!PermanentPool.Contains(InObject) && !GUObjectArray.IsDisregardForGC(InObject)) { if (InObject->IsA<UClass>()) { ForEachObjectOfClass(Cast<UClass>(InObject), [InObject, &ObjectsToRemove](UObject* InClassObject) -> bool { ObjectsToRemove.Add(InClassObject); return true; }, true); } ObjectsToRemove.Add(InObject); } return true; }, EGetObjectsFlags::IncludeNestedObjects)
1256   Вызывает ObjectsToRemove.Add(Package)
1259 Перебор — for (const FName PackageName : PackageNames)
1261   Вызывает UScriptStruct::RemoveAllDeferredCppStructOps(PackageName)
1264 Вызывает UE::GC::Private::RemoveFromRootForUnload(ObjectsToRemove)
```

<a id="sym-1248142"></a>

## RemoveObjectsInPackages::__anonb008e0390902

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1238 · function

```
RemoveObjectsInPackages::__anonb008e0390902(UObject* InObject)
```

Лямбда AST · строки 1238–1254

```
1237 Захват лямбды — [&PermanentPool, &ObjectsToRemove]
1239 Если (!PermanentPool.Contains(InObject) && !GUObjectArray.IsDisregardForGC(InObject))
1241   Если (InObject->IsA<UClass>())
1243     Вызывает ForEachObjectOfClass(Cast<UClass>(InObject), [InObject, &ObjectsToRemove](UObject* InClassObject) -> bool { ObjectsToRemove.Add(InClassObject); return true; }, true)
1250   Вызывает ObjectsToRemove.Add(InObject)
1253 Возвращает true
```

<a id="sym-1248143"></a>

## RemoveObjectsInPackages::__anonb008e0390902::__anonb008e0390a02

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1244 · function

```
bool RemoveObjectsInPackages::__anonb008e0390902::__anonb008e0390a02(UObject* InClassObject)
```

Лямбда AST · строки 1244–1247

```
1243 Захват лямбды — [InObject, &ObjectsToRemove]
1245 Вызывает ObjectsToRemove.Add(InClassObject)
1246 Возвращает true
```

<a id="sym-1248144"></a>

## CheckLiveObjectsInModules

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1267 · function

```
bool CheckLiveObjectsInModules(TConstArrayView<FName> InModuleNames)
```

AST · строки 1267–1311

```
1269 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("CheckLiveObjectsInModules"), STAT_CheckLiveObjectsInModules, STATGROUP_ObjectVerbose)
1271 Объявляет — TArray<UObject*> ObjectsToRemoveStillLive;
1273 Объявляет — const TArray<UPackage*> Packages = GetScriptPackagesFromModuleNames(InModuleNames);
1274 Перебор — for (UPackage* Package : Packages)
1276   Вызывает ForEachObjectWithPackage(Package, [&Package, &ObjectsToRemoveStillLive](UObject* InObject) -> bool { UE_LOGF(LogUObjectBase, Warning, "CheckLiveObjectsInModules: object %ls in %ls should have been removed (0x%0lX 0x%0lX)", *InObject->GetName(), *Package->GetName(), uint32{EnumToUnderlyingType(InObject->GetFlags())}, uint32{EnumToUnderlyingType(InObject->GetInternalFlags())}); if (InObject->IsA<UClass>()) { ForEachObjectOfClass(Cast<UClass>(InObject), [InObject, &Package, &ObjectsToRemoveStillLive](UObject* InClassObject) -> bool { UE_LOGF(LogUObjectBase, Warning, "CheckLiveObjectsInModules: instance %ls in %ls should have been removed (0x%0lX 0x%0lX)", *InClassObject->GetName(), *Package->GetName(), uint32{EnumToUnderlyingType(InClassObject->GetFlags())}, uint32{EnumToUnderlyingType(InClassObject->GetInternalFlags())}); ObjectsToRemoveStillLive.Add(InClassObject); return true; }, /*bIncludeDerivedClasses*/true); } ObjectsToRemoveStillLive.Add(InObject); return true; }, EGetObjectsFlags::IncludeNestedObjects)
1298 Если (ObjectsToRemoveStillLive.Num() > 0)
1300   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1301     Вызывает FReferenceChainSearch::FindAndPrintStaleReferencesToObjects(ObjectsToRemoveStillLive, EPrintStaleReferencesOptions::Log)
1302     Вызывает UE_LOGF(LogUObjectBase, Fatal, "CheckLiveObjectsInModules: all marked objects need to be removed after GC")
1304   Возвращает true
1306 Иначе
1308   Вызывает UE_LOGF(LogUObjectBase, Log, "CheckLiveObjectsInModules: all objects were correctly removed")
1309   Возвращает false
```

<a id="sym-1248145"></a>

## CheckLiveObjectsInModules::__anonb008e0390b02

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1277 · function

```
bool CheckLiveObjectsInModules::__anonb008e0390b02(UObject* InObject)
```

Лямбда AST · строки 1277–1295

```
1276 Захват лямбды — [&Package, &ObjectsToRemoveStillLive]
1278 Вызывает UE_LOGF(LogUObjectBase, Warning, "CheckLiveObjectsInModules: object %ls in %ls should have been removed (0x%0lX 0x%0lX)", *InObject->GetName(), *Package->GetName(), uint32{EnumToUnderlyingType(InObject->GetFlags())}, uint32{EnumToUnderlyingType(InObject->GetInternalFlags())})
1281 Если (InObject->IsA<UClass>())
1283   Вызывает ForEachObjectOfClass(Cast<UClass>(InObject), [InObject, &Package, &ObjectsToRemoveStillLive](UObject* InClassObject) -> bool { UE_LOGF(LogUObjectBase, Warning, "CheckLiveObjectsInModules: instance %ls in %ls should have been removed (0x%0lX 0x%0lX)", *InClassObject->GetName(), *Package->GetName(), uint32{EnumToUnderlyingType(InClassObject->GetFlags())}, uint32{EnumToUnderlyingType(InClassObject->GetInternalFlags())}); ObjectsToRemoveStillLive.Add(InClassObject); return true; }, /*bIncludeDerivedClasses*/true)
1293 Вызывает ObjectsToRemoveStillLive.Add(InObject)
1294 Возвращает true
```

<a id="sym-1248146"></a>

## CheckLiveObjectsInModules::__anonb008e0390b02::__anonb008e0390c02

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1284 · function

```
bool CheckLiveObjectsInModules::__anonb008e0390b02::__anonb008e0390c02(UObject* InClassObject)
```

Лямбда AST · строки 1284–1290

```
1283 Захват лямбды — [InObject, &Package, &ObjectsToRemoveStillLive]
1285 Вызывает UE_LOGF(LogUObjectBase, Warning, "CheckLiveObjectsInModules: instance %ls in %ls should have been removed (0x%0lX 0x%0lX)", *InClassObject->GetName(), *Package->GetName(), uint32{EnumToUnderlyingType(InClassObject->GetFlags())}, uint32{EnumToUnderlyingType(InClassObject->GetInternalFlags())})
1287 Вызывает ObjectsToRemoveStillLive.Add(InClassObject)
1289 Возвращает true
```

<a id="sym-1248147"></a>

## RemoveCompiledInUObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1313 · function

```
void RemoveCompiledInUObjects(TConstArrayView<FName> InModuleNames)
```

AST · строки 1313–1325

```
1315 Вызывает LLM_SCOPE(ELLMTag::UObject)
1316 Вызывает LLM_SCOPE_BYTAG(UObject_UObjectBase)
1317 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("RemoveCompiledInUObjects"), STAT_RemoveCompiledInUObjects, STATGROUP_ObjectVerbose)
1319 Вызывает FlushAsyncLoading()
1321 Объявляет — TArray<FName> PackageNames;
1322 Объявляет — const TArray<UPackage*> Packages = GetScriptPackagesFromModuleNames(InModuleNames, &PackageNames);
1323 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.Broadcast(Packages)
1324 Вызывает RemoveObjectsInPackages(Packages, PackageNames)
```

<a id="sym-1248148"></a>

## UObjectBaseInit

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1357 · function

```
void UObjectBaseInit()
```

AST · строки 1357–1429

```
1359 Вызывает SCOPED_BOOT_TIMING("UObjectBaseInit")
1362 Объявляет — int32 MaxObjectsNotConsideredByGC = 0;
1363 Объявляет — int32 MaxUObjects = 2 * 1024 * 1024;
1364 Объявляет — bool bPreAllocateUObjectArray = false;
1371 Если (FPlatformProperties::RequiresCookedData())
1373   Если (IsRunningCookOnTheFly())
1375     Записывает в GCreateGCClusters значение false
1377   Иначе
1379     Вызывает GConfig->GetInt(TEXT("/Script/Engine.GarbageCollectionSettings"), TEXT("gc.MaxObjectsNotConsideredByGC"), MaxObjectsNotConsideredByGC, GEngineIni)
1383   Вызывает GConfig->GetInt(TEXT("/Script/Engine.GarbageCollectionSettings"), TEXT("gc.MaxObjectsInGame"), MaxUObjects, GEngineIni)
1384   Если (GMaxObjectsInGame > 0)
1386     Записывает в MaxUObjects значение GMaxObjectsInGame
1390   Вызывает GConfig->GetBool(TEXT("/Script/Engine.GarbageCollectionSettings"), TEXT("gc.PreAllocateUObjectArray"), bPreAllocateUObjectArray, GEngineIni)
1392 Иначе
1394   Ветка препроцессора — #if IS_PROGRAM
1396     Записывает в MaxUObjects значение 100000
1397     Вызывает GConfig->GetInt(TEXT("/Script/Engine.GarbageCollectionSettings"), TEXT("gc.MaxObjectsInProgram"), MaxUObjects, GEngineIni)
1398     Ветка препроцессора — #else
1400       Вызывает GConfig->GetInt(TEXT("/Script/Engine.GarbageCollectionSettings"), TEXT("gc.MaxObjectsInEditor"), MaxUObjects, GEngineIni)
1404 Если (MaxObjectsNotConsideredByGC == 0)
1407   Вызывает GUObjectAllocator.DisablePersistentAllocator()
1411 Вызывает UE_LOGF(LogInit, Log, "%ls for max %d objects, including %i objects not considered by GC.", bPreAllocateUObjectArray ? TEXT("Pre-allocating") : TEXT("Presizing"), MaxUObjects, MaxObjectsNotConsideredByGC)
1414 Вызывает GUObjectArray.AllocateObjectPool(MaxUObjects, MaxObjectsNotConsideredByGC, bPreAllocateUObjectArray)
1415 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
1416   Вызывает UE::CoreUObject::Private::InitObjectHandles(GUObjectArray.GetObjectArrayCapacity())
1419 Объявляет — void InitGarbageElimination();
1420 Вызывает InitGarbageElimination()
1422 Объявляет — void InitAsyncThread();
1423 Вызывает InitAsyncThread()
1426 Записывает в Internal::GetUObjectSubsystemInitialised() значение true
1428 Вызывает UObjectProcessRegistrants()
```

<a id="sym-1248149"></a>

## UObjectBaseShutdown

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1434 · function

```
void UObjectBaseShutdown()
```

AST · строки 1434–1441

```
1436 Объявляет — void ShutdownAsyncThread();
1437 Вызывает ShutdownAsyncThread()
1439 Вызывает GUObjectArray.ShutdownUObjectArray()
1440 Записывает в Internal::GetUObjectSubsystemInitialised() значение false
```

<a id="sym-1248150"></a>

## DebugFName

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1449 · function

```
const TCHAR * DebugFName(UObject * Object)
```

AST · строки 1449–1463

```
1451 Если ( Object )
1454   Объявляет — static TCHAR TempName[256];
1455   Объявляет — FName Name = Object->GetFName();
1456   Вызывает FCString::Strcpy(TempName, *FName::SafeString(Name.GetDisplayIndex(), Name.GetNumber()))
1457   Возвращает TempName
1459 Иначе
1461   Возвращает TEXT("NULL")
```

<a id="sym-1248151"></a>

## DebugPathName

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1471 · function

```
const TCHAR * DebugPathName(UObject * Object)
```

AST · строки 1471–1513

```
1473 Если ( Object )
1476   Объявляет — static TCHAR PathName[1024];
1477   Записывает в PathName[0] значение TCHAR('\0')
1480   Объявляет — UObject* TempObject = Object;
1481   Объявляет — int32 OuterCount = 0;
1482   Цикл с условием — while( TempObject )
1484     Записывает в TempObject значение TempObject->GetOuter()
1485     Операция — OuterCount++
1489   Цикл — for( int32 OuterIndex=OuterCount-1; OuterIndex>=0; OuterIndex-- )
1492     Записывает в TempObject значение Object
1493     Цикл — for( int32 i=0; i<OuterIndex; i++ )
1495       Записывает в TempObject значение TempObject->GetOuter()
1499     Если ( OuterIndex != OuterCount -1 )
1501       Вызывает FCString::Strcat( PathName, TEXT(".") )
1504     Вызывает FCString::Strcat( PathName, DebugFName( TempObject ) )
1507   Возвращает PathName
1509 Иначе
1511   Возвращает TEXT("None")
```

<a id="sym-1248152"></a>

## DebugFullName

Source/Runtime/CoreUObject/Private/UObject/UObjectBase.cpp, строка 1521 · function

```
const TCHAR * DebugFullName(UObject * Object)
```

AST · строки 1521–1540

```
1523 Если ( Object )
1526   Объявляет — static TCHAR FullName[1024];
1527   Записывает в FullName[0] значение TCHAR('\0')
1530   Вызывает FCString::Strcat( FullName, DebugFName(Object->GetClass()) )
1531   Вызывает FCString::Strcat( FullName, TEXT(" "))
1532   Вызывает FCString::Strcat( FullName, DebugPathName(Object) )
1534   Возвращает FullName
1536 Иначе
1538   Возвращает TEXT("None")
```

<a id="sym-1248153"></a>

## UObjectBaseUtility::GetPathName

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 38 · function

```
FString UObjectBaseUtility::GetPathName(const UObject * StopOuter) const
```

AST · строки 38–43

```
40 Объявляет — FString Result;
41 Вызывает GetPathName(StopOuter, Result)
42 Возвращает Result
```

<a id="sym-1248154"></a>

## UObjectBaseUtility::GetPathName

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 48 · function

```
void UObjectBaseUtility::GetPathName(const UObject * StopOuter,FString & ResultString) const
```

AST · строки 48–53

```
50 Объявляет — TStringBuilder<256> ResultBuilder;
51 Вызывает GetPathName(StopOuter, ResultBuilder)
52 Обновляет ResultString операцией += с FStringView(ResultBuilder)
```

<a id="sym-1248155"></a>

## UObjectBaseUtility::GetPathName

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 55 · function

```
void UObjectBaseUtility::GetPathName(const UObject * StopOuter,FStringBuilderBase & ResultString) const
```

AST с фрагментами · строки 55–83

```
57 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
79 Операция — else { ResultString << TEXT("None"); }
```

<a id="sym-1248156"></a>

## UObjectBaseUtility::GetFullName

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 94 · function

```
FString UObjectBaseUtility::GetFullName(const UObject * StopOuter,EObjectFullNameFlags Flags) const
```

AST · строки 94–99

```
96 Объявляет — FString Result;
97 Вызывает GetFullName(StopOuter, Result, Flags)
98 Возвращает Result
```

<a id="sym-1248157"></a>

## UObjectBaseUtility::GetFullName

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 104 · function

```
void UObjectBaseUtility::GetFullName(const UObject * StopOuter,FString & ResultString,EObjectFullNameFlags Flags) const
```

AST · строки 104–109

```
106 Объявляет — TStringBuilder<256> StringBuilder;
107 Вызывает GetFullName(StringBuilder, StopOuter, Flags)
108 Вызывает ResultString.Append(StringBuilder)
```

<a id="sym-1248158"></a>

## UObjectBaseUtility::GetFullName

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 111 · function

```
void UObjectBaseUtility::GetFullName(FStringBuilderBase & ResultString,const UObject * StopOuter,EObjectFullNameFlags Flags) const
```

AST с фрагментами · строки 111–132

```
113 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
128 Операция — else { ResultString += TEXT("None"); }
```

<a id="sym-1248159"></a>

## UObjectBaseUtility::GetFullGroupName

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 141 · function

```
FString UObjectBaseUtility::GetFullGroupName(bool bStartWithOuter) const
```

AST · строки 141–145

```
143 Объявляет — const UObjectBaseUtility* Obj = bStartWithOuter ? GetOuter() : this;
144 Возвращает Obj ? Obj->GetPathName(GetOutermost()) : TEXT("")
```

<a id="sym-1248160"></a>

## UObjectBaseUtility::IsPackageExternal

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 152 · function

```
bool UObjectBaseUtility::IsPackageExternal() const
```

Возвращает результат HasAnyFlags с аргументами RF_HasExternalPackage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает HasAnyFlags(RF_HasExternalPackage)
```

<a id="sym-1248161"></a>

## UObjectBaseUtility::DetachExternalPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 157 · function

```
void UObjectBaseUtility::DetachExternalPackage()
```

Передаёт управление ClearFlags с аргументами RF_HasExternalPackage. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает ClearFlags(RF_HasExternalPackage)
```

<a id="sym-1248162"></a>

## UObjectBaseUtility::ReattachExternalPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 162 · function

```
void UObjectBaseUtility::ReattachExternalPackage()
```

AST · строки 162–169

```
165 Если (!HasAnyFlags(RF_HasExternalPackage) && GetObjectExternalPackageThreadSafe(this))
167   Вызывает SetFlags(RF_HasExternalPackage)
```

<a id="sym-1248163"></a>

## UObjectBaseUtility::GetOutermostObject

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 176 · function

```
UObject * UObjectBaseUtility::GetOutermostObject() const
```

AST · строки 176–192

```
178 Объявляет — UObject* Top = (UObject*)(this);
179 Если (Cast<UPackage>(Top) != nullptr)
181   Возвращает nullptr
183 Цикл — for (;;)
185   Объявляет — UObject* CurrentOuter = Top->GetOuter();
186   Если (Cast<UPackage>(CurrentOuter) != nullptr)
188     Возвращает Top
190   Записывает в Top значение CurrentOuter
```

<a id="sym-1248164"></a>

## UObjectBaseUtility::GetPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 199 · function

```
UPackage * UObjectBaseUtility::GetPackage() const
```

AST · строки 199–211

```
201 Объявляет — const UObject* Top = static_cast<const UObject*>(this);
202 Цикл — for (;;)
205   Если (UPackage* Package = Top->GetExternalPackage())
207     Возвращает Package
209   Записывает в Top значение Top->GetOuter()
```

<a id="sym-1248165"></a>

## UObjectBaseUtility::GetVersePath

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 213 · function

```
UE::Core::FVersePath UObjectBaseUtility::GetVersePath() const
```

AST · строки 213–216

```
215 Возвращает FPackageName::GetVersePath(FTopLevelAssetPath(static_cast<const UObject*>(this)))
```

<a id="sym-1248166"></a>

## UObjectBaseUtility::GetOutermost

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 224 · function

```
UPackage * UObjectBaseUtility::GetOutermost() const
```

Возвращает результат GetPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GetPackage()
```

<a id="sym-1248167"></a>

## UObjectBaseUtility::MarkPackageDirty

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 232 · function

```
bool UObjectBaseUtility::MarkPackageDirty() const
```

AST с фрагментами · строки 232–284

```
234 Объявляет — UPackage* Package = nullptr;
239 Объявляет — const UObjectBaseUtility* Object = this;
240 Цикл с условием — while( Object && !Package )
242   Если ( Object->HasAnyFlags(RF_Transient) )
244     Возвращает true
246   Записывает в Package значение Object->GetExternalPackage()
247   Записывает в Object значение Object->GetOuter()
251 Если ( Package )
256   Если ( !IsRunningCookCommandlet() && (IsRunningCommandlet() || (!IsInAsyncLoadingThread() && GIsEditor && !UE::GetIsEditorLoadingPackage() && !GIsCookerLoadingPackage && !GIsPlayInEditorWorld && !IsReloadActive() #if WITH_EDITORONLY_DATA && !GIsTransacting && !Package->bIsCookedForEditor // Cooked packages can't be modified nor marked as dirty #endif )))
265     Объявляет — const bool bIsDirty = Package->IsDirty();
268     Если ( !bIsDirty )
270       Вызывает Package->SetDirtyFlag(true)
274     Вызывает Package->PackageMarkedDirtyEvent.Broadcast(Package, bIsDirty)
276     Возвращает true
280   Возвращает false
283 Возвращает true
```

<a id="sym-1248168"></a>

## UObjectBaseUtility::IsTemplate

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 291 · function

```
bool UObjectBaseUtility::IsTemplate(EObjectFlags TemplateTypes) const
```

AST · строки 291–300

```
293 Цикл — for (const UObjectBaseUtility* TestOuter = this; TestOuter; TestOuter = TestOuter->GetOuter() )
295   Если ( TestOuter->HasAnyFlags(TemplateTypes) )
296     Возвращает true
299 Возвращает false
```

<a id="sym-1248169"></a>

## UObjectBaseUtility::GetTypedOuter

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 309 · function

```
UObject * UObjectBaseUtility::GetTypedOuter(UClass * Target) const
```

AST · строки 309–322

```
311 Вызывает ensureMsgf(Target != UPackage::StaticClass(), TEXT("Calling GetTypedOuter to retrieve a package is now invalid, you should use GetPackage() instead."))
313 Объявляет — UObject* Result = NULL;
314 Цикл — for ( UObject* NextOuter = GetOuter(); Result == NULL && NextOuter != NULL; NextOuter = NextOuter->GetOuter() )
316   Если ( NextOuter->IsA(Target) )
318     Записывает в Result значение NextOuter
321 Возвращает Result
```

<a id="sym-1248170"></a>

## UObjectBaseUtility::GetImplementingOuterObject

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 324 · function

```
UObjectBaseUtility * UObjectBaseUtility::GetImplementingOuterObject(const UClass * InInterfaceClass) const
```

AST · строки 324–336

```
326 Цикл — for (UObject* NextOuter = GetOuter(); NextOuter != nullptr; NextOuter = NextOuter->GetOuter())
328   Объявляет — UClass* OuterClass = NextOuter->GetClass();
329   Если (OuterClass && OuterClass->ImplementsInterface(InInterfaceClass))
331     Возвращает NextOuter
335 Возвращает nullptr
```

<a id="sym-1248171"></a>

## UObjectBaseUtility::IsIn

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 345 · function

```
bool UObjectBaseUtility::IsIn(const UObject * SomeOuter) const
```

AST · строки 345–352

```
347 Если (const UPackage* OuterPackage = Cast<UPackage>(SomeOuter))
349   Возвращает IsInPackage(OuterPackage)
351 Возвращает IsInOuter(SomeOuter)
```

<a id="sym-1248172"></a>

## UObjectBaseUtility::IsIn

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 355 · function

```
bool UObjectBaseUtility::IsIn(const UPackage * SomePackage) const
```

Возвращает результат IsInPackage с аргументами SomePackage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–360

```
359 Возвращает IsInPackage(SomePackage)
```

<a id="sym-1248173"></a>

## UObjectBaseUtility::IsInOuter

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 362 · function

```
bool UObjectBaseUtility::IsInOuter(const UObject * SomeOuter) const
```

AST · строки 362–372

```
364 Цикл — for (UObject* It = GetOuter(); It; It = It->GetOuter())
366   Если (It == SomeOuter)
368     Возвращает true
371 Возвращает SomeOuter == nullptr
```

<a id="sym-1248174"></a>

## UObjectBaseUtility::IsInPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 377 · function

```
bool UObjectBaseUtility::IsInPackage(const UPackage * SomePackage) const
```

AST · строки 377–380

```
379 Возвращает SomePackage != this && GetPackage() == SomePackage
```

<a id="sym-1248175"></a>

## UObjectBaseUtility::IsInA

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 387 · function

```
bool UObjectBaseUtility::IsInA(const UClass * SomeBaseClass) const
```

AST · строки 387–397

```
389 Цикл — for (const UObjectBaseUtility* It=this; It; It = It->GetOuter())
391   Если (It->IsA(SomeBaseClass))
393     Возвращает true
396 Возвращает SomeBaseClass == NULL
```

<a id="sym-1248176"></a>

## UObjectBaseUtility::RootPackageHasAnyFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 406 · function

```
bool UObjectBaseUtility::RootPackageHasAnyFlags(uint32 CheckFlagMask) const
```

AST · строки 406–409

```
408 Возвращает GetOutermost()->HasAnyPackageFlags(CheckFlagMask)
```

<a id="sym-1248177"></a>

## UObjectBaseUtility::FindNearestCommonBaseClass

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 420 · function

```
const UClass * UObjectBaseUtility::FindNearestCommonBaseClass(const UClass * TestClass) const
```

AST · строки 420–455

```
422 Объявляет — const UClass* Result = NULL;
424 Если ( TestClass != NULL )
426   Объявляет — const UClass* CurrentClass = GetClass();
430   Если ( TestClass->IsChildOf(CurrentClass) )
432     Записывает в Result значение CurrentClass
434   Иначе
434     Если ( CurrentClass->IsChildOf(TestClass) )
436       Записывает в Result значение TestClass
438     Иначе
441       Цикл — for ( UClass* Cls = TestClass->GetSuperClass(); Cls; Cls = Cls->GetSuperClass() )
443         Если ( CurrentClass->IsChildOf(Cls) )
445           Записывает в Result значение Cls
446           Выходит из ближайшего цикла или switch — break;
453 Вызывает checkfSlow(Result != NULL || TestClass == NULL, TEXT("No common base class found for object '%s' with TestClass '%s'"), *GetFullName(), *TestClass->GetFullName())
454 Возвращает Result
```

<a id="sym-1248178"></a>

## UObjectBaseUtility::GetInterfaceAddress

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 467 · function

```
void * UObjectBaseUtility::GetInterfaceAddress(UClass * InterfaceClass)
```

AST · строки 467–502

```
469 Объявляет — void* Result = NULL;
471 Если ( InterfaceClass != NULL && InterfaceClass->HasAnyClassFlags(CLASS_Interface) && InterfaceClass != UInterface::StaticClass() )
474   Если ( !InterfaceClass->HasAnyClassFlags(CLASS_Native) )
476     Если ( GetClass()->ImplementsInterface(InterfaceClass) )
479       Записывает в Result значение this
483   Иначе
485     Цикл — for( UClass* CurrentClass=GetClass(); Result == NULL && CurrentClass != NULL; CurrentClass = CurrentClass->GetSuperClass() )
487       Цикл — for (TArray<FImplementedInterface>::TIterator It(CurrentClass->Interfaces); It; ++It)
490         Объявляет — FImplementedInterface& ImplInterface = *It;
491         Если ( !ImplInterface.bImplementedByK2 && ImplInterface.Class->IsChildOf(InterfaceClass) )
493           Записывает в Result значение (uint8*)this + It->PointerOffset
494           Выходит из ближайшего цикла или switch — break;
501 Возвращает Result
```

<a id="sym-1248179"></a>

## UObjectBaseUtility::GetNativeInterfaceAddress

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 504 · function

```
void * UObjectBaseUtility::GetNativeInterfaceAddress(UClass * InterfaceClass)
```

AST · строки 504–527

```
506 Вызывает check(InterfaceClass != NULL)
507 Вызывает check(InterfaceClass->HasAllClassFlags(CLASS_Interface | CLASS_Native))
508 Вызывает check(InterfaceClass != UInterface::StaticClass())
510 Цикл — for( UClass* CurrentClass=GetClass(); CurrentClass; CurrentClass = CurrentClass->GetSuperClass() )
512   Цикл — for (auto It = CurrentClass->Interfaces.CreateConstIterator(); It; ++It)
515     Объявляет — auto& ImplInterface = *It;
516     Если ( !ImplInterface.bImplementedByK2 && ImplInterface.Class->IsChildOf(InterfaceClass) )
518       Если ( It->PointerOffset )
520         Возвращает (uint8*)this + It->PointerOffset
526 Возвращает NULL
```

<a id="sym-1248180"></a>

## UObjectBaseUtility::IsTemplateForSubobjects

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 529 · function

```
bool UObjectBaseUtility::IsTemplateForSubobjects(EObjectFlags TemplateTypes) const
```

AST · строки 529–533

```
532 Возвращает HasAnyFlags(RF_ArchetypeObject) && !HasAnyFlags(RF_ClassDefaultObject) && IsTemplate(TemplateTypes)
```

<a id="sym-1248181"></a>

## UObjectBaseUtility::IsDefaultSubobject

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 535 · function

```
bool UObjectBaseUtility::IsDefaultSubobject() const
```

AST · строки 535–543

```
541 Возвращает !HasAnyFlags(RF_ClassDefaultObject) && GetOuter() && (GetOuter()->HasAnyFlags(RF_ClassDefaultObject) || ((UObject*)this)->GetArchetype() != GetClass()->GetDefaultObject(false))
```

<a id="sym-1248182"></a>

## UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 545 · function

```
void UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections(const FConfigModificationTracker * ChangeTracker)
```

AST · строки 545–680

```
547 Объявляет — TArray<const UClass*> ClassesToReload;
548 Объявляет — TArray<UObject*> ObjectsToReload;
550 Объявляет — static const FString NativeClassPrefix("/Script/");
551 Объявляет — static const FString BPClassPrefix("/Game/");
554 Перебор — for (const TPair<FName, TSet<FString>>& Pair : ChangeTracker->ModifiedSectionsPerBranch)
556   Перебор — for (const FString& SectionName : Pair.Value)
558     Вызывает UE_LOGF(LogConfig, Verbose, "Found modified section: %ls", *SectionName)
564     Объявляет — const int32 PerObjConfigDelimIdx = SectionName.Find(" ");
565     Если (PerObjConfigDelimIdx != INDEX_NONE)
567       Объявляет — const FString ObjectName = SectionName.Left(PerObjConfigDelimIdx);
568       Объявляет — const FString ClassName = SectionName.Mid(PerObjConfigDelimIdx + 1);
571       Объявляет — UClass* ObjClass = (UClass*)StaticFindFirstObject(UClass::StaticClass(), *ClassName, EFindFirstObjectOptions::EnsureIfAmbiguous | EFindFirstObjectOptions::NativeFirst, ELogVerbosity::Error, TEXT("UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections"));
572       Если (ObjClass && ObjClass->HasAnyClassFlags(CLASS_Config))
576         Объявляет — UObject* PerObjConfigObj = StaticFindFirstObject(ObjClass, *ObjectName, EFindFirstObjectOptions::ExactClass, ELogVerbosity::Warning, TEXT("UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections"));
577         Если (IsValid(PerObjConfigObj))
579           Вызывает ObjectsToReload.Add(PerObjConfigObj)
582       Иначе
584         Вызывает UE_LOGF(LogCore, Warning, "[%ls]: Couldn't find PerObjectConfig class %ls for %ls, config changes won't be reloaded.", *Pair.Key.ToString(), *ClassName, *ObjectName)
588     Иначе
590       Объявляет — UClass* ObjClass = nullptr;
593       Если (SectionName.StartsWith(NativeClassPrefix) || (ChangeTracker->bIsUnloadingPlugin && SectionName.StartsWith(BPClassPrefix)))
595         Записывает в ObjClass значение FindFirstObject<UClass>(*SectionName, EFindFirstObjectOptions::ExactClass | EFindFirstObjectOptions::EnsureIfAmbiguous | EFindFirstObjectOptions::NativeFirst)
597       Иначе
597         Если (SectionName.StartsWith(BPClassPrefix))
599           Записывает в ObjClass значение LoadObject<UClass>(nullptr, *SectionName)
605       Если (ObjClass && ObjClass->HasAnyClassFlags(CLASS_Config))
607         Вызывает ClassesToReload.Add(ObjClass)
614   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().Broadcast(Pair.Key.ToString(), Pair.Value)
618 Объявляет — int32 NumObjectsReloaded = 0;
619 Объявляет — const double StartTime = FPlatformTime::Seconds();
621 Объявляет — auto ReloadObjectImpl = [&NumObjectsReloaded](UObject* ReloadObject) { UE_LOGF(LogConfig, Verbose, "Reloading %ls", *ReloadObject->GetPathName()); // Intentionally using LoadConfig instead of ReloadConfig, since we do not want to call modify/preeditchange/posteditchange on the objects changed when GIsEditor ReloadObject->LoadConfig(nullptr, nullptr, UE::LCPF_ReloadingConfigData | UE::LCPF_ReadParentSections, nullptr); // ReloadObject->ReloadConfig(); NumObjectsReloaded++; };
632 Перебор — for (const UClass* ClassToReload : ClassesToReload)
634   Объявляет — bool bReloadInstances = true;
635   Объявляет — bool bReloadSubclasses = true;
637   Если (ChangeTracker->ClassesToSkipSubclasses.Num() || ChangeTracker->ClassesToSkipInstances.Num())
639     Объявляет — FString ClassPath = ClassToReload->GetPathName();
640     Записывает в bReloadInstances значение !ChangeTracker->ClassesToSkipInstances.Contains(ClassPath)
641     Записывает в bReloadSubclasses значение !ChangeTracker->ClassesToSkipSubclasses.Contains(ClassPath)
644   Объявляет — TArray<UObject*> ClassObjectsToReload;
645   Если (bReloadInstances)
647     Вызывает GetObjectsOfClass(ClassToReload, ClassObjectsToReload, bReloadSubclasses, RF_NoFlags)
648     Перебор — for (UObject* ReloadObject : ClassObjectsToReload)
650       Если (IsValid(ReloadObject))
652         Вызывает ReloadObjectImpl(ReloadObject)
656   Иначе
659     Вызывает ReloadObjectImpl(ClassToReload->GetDefaultObject())
660     Если (bReloadSubclasses)
662       Объявляет — TArray<UClass*> Results;
663       Вызывает GetDerivedClasses(ClassToReload, Results, true)
664       Перебор — for (UClass* Subclass : Results)
666         Вызывает ReloadObjectImpl(Subclass->GetDefaultObject())
673 Перебор — for (auto ReloadObject : ObjectsToReload)
675   Вызывает ReloadObjectImpl(ReloadObject)
678 Вызывает UE_LOGF(LogCore, Log, "Updating config from took %f seconds and reloaded %d objects", FPlatformTime::Seconds() - StartTime, NumObjectsReloaded)
```

<a id="sym-1248183"></a>

## UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections::__anoneb3bf22d0102

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 622 · function

```
UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections::__anoneb3bf22d0102(UObject* ReloadObject)
```

Лямбда AST · строки 622–629

```
621 Захват лямбды — [&NumObjectsReloaded]
623 Вызывает UE_LOGF(LogConfig, Verbose, "Reloading %ls", *ReloadObject->GetPathName())
625 Вызывает ReloadObject->LoadConfig(nullptr, nullptr, UE::LCPF_ReloadingConfigData | UE::LCPF_ReadParentSections, nullptr)
628 Операция — NumObjectsReloaded++
```

<a id="sym-1248184"></a>

## __anoneb3bf22d0202

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 684 · function

```
__anoneb3bf22d0202
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — []
685 Вызывает UE::DynamicConfig::ReloadObjects.AddStatic(&UObjectBaseUtility::ReloadObjectsFromModifiedConfigSections)
```

<a id="sym-1248185"></a>

## GetParentNativeClass

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 689 · function

```
UClass * GetParentNativeClass(UClass * Class)
```

AST · строки 689–697

```
691 Цикл с условием — while (Class && !Class->IsNative())
693   Записывает в Class значение Class->GetSuperClass()
696 Возвращает Class
```

<a id="sym-1248186"></a>

## GetTopMostNonNativeClass

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 699 · function

```
UClass * GetTopMostNonNativeClass(UClass * Class,bool bAllowReturnNativeClass)
```

AST · строки 699–717

```
701 Цикл с условием — while (Class && !Class->IsNative())
703   Объявляет — UClass* SuperClass = Class->GetSuperClass();
705   Если (SuperClass && SuperClass->IsNative())
708     Возвращает Class
712   Записывает в Class значение SuperClass
716 Возвращает bAllowReturnNativeClass ? Class : nullptr
```

<a id="sym-1248187"></a>

## FScopeCycleCounterUObject::ReportHitch

Source/Runtime/CoreUObject/Private/UObject/UObjectBaseUtility.cpp, строка 724 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FScopeCycleCounterUObject::ReportHitch()
```

AST · строки 724–746

```
726 Объявляет — float Delta = float(FGameThreadHitchHeartBeat::Get().GetCurrentTime() - FGameThreadHitchHeartBeat::Get().GetFrameStartTime()) * 1000.0f;
727 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
728 Объявляет — const FString& ThreadString = FThreadManager::GetThreadName(CurrentThreadId);
729 Объявляет — FString StackString;
730 Если (CurrentThreadId == GGameThreadId)
732   Если (StatObject->IsValidLowLevel() && StatObject->IsValidLowLevelFast())
734     Записывает в StackString значение GetFullNameSafe(StatObject)
736   Иначе
738     Записывает в StackString значение FString("[UObject was invalid]")
741 Иначе
743   Записывает в StackString значение FString("[Not grabbing UObject name from other threads]")
745 Вызывает UE_LOGF(LogCore, Error, "Leaving UObject scope on hitch (+%8.2fms) [%ls] %ls", Delta, *ThreadString, *StackString)
```

<a id="sym-1248188"></a>

## FUObjectClusterContainer::FUObjectClusterContainer

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 51 · function

```
FUObjectClusterContainer::FUObjectClusterContainer()
```

AST · строки 51–56

```
52 Инициализирует — : NumAllocatedClusters(0) , bClustersNeedDissolving(false)
54 Пустое тело функции.
```

<a id="sym-1248189"></a>

## FUObjectClusterContainer::AllocateCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 58 · function

```
int32 FUObjectClusterContainer::AllocateCluster(int32 InRootObjectIndex)
```

AST · строки 58–74

```
60 Объявляет — int32 ClusterIndex = INDEX_NONE;
61 Если (FreeClusterIndices.Num())
63   Записывает в ClusterIndex значение FreeClusterIndices.Pop(EAllowShrinking::No)
65 Иначе
67   Записывает в ClusterIndex значение Clusters.Add(FUObjectCluster())
69 Объявляет — FUObjectCluster& NewCluster = Clusters[ClusterIndex];
70 Вызывает check(NewCluster.RootIndex == INDEX_NONE)
71 Записывает в NewCluster.RootIndex значение InRootObjectIndex
72 Операция — NumAllocatedClusters++
73 Возвращает ClusterIndex
```

<a id="sym-1248190"></a>

## FUObjectClusterContainer::FreeCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 76 · function

```
void FUObjectClusterContainer::FreeCluster(int32 InClusterIndex)
```

AST · строки 76–110

```
78 Объявляет — FUObjectCluster& Cluster = Clusters[InClusterIndex];
79 Вызывает check(Cluster.RootIndex != INDEX_NONE)
80 Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObject(Cluster.RootIndex);
81 Вызывает check(RootItem->GetClusterIndex() == InClusterIndex)
82 Вызывает RootItem->SetOwnerIndex(0)
83 Вызывает RootItem->ClearFlags(EInternalObjectFlags::ClusterRoot)
85 Перебор — for (int32 ReferencedClusterRootIndex : Cluster.ReferencedClusters)
87   Если (ReferencedClusterRootIndex >= 0)
89     Объявляет — FUObjectItem* ReferencedClusterRootItem = GUObjectArray.IndexToObjectUnsafeForGC(ReferencedClusterRootIndex);
90     Если (ReferencedClusterRootItem->GetOwnerIndex() < 0)
92       Объявляет — FUObjectCluster& ReferencedCluster = Clusters[ReferencedClusterRootItem->GetClusterIndex()];
93       Вызывает ReferencedCluster.ReferencedByClusters.Remove(Cluster.RootIndex)
98 Записывает в Cluster.RootIndex значение INDEX_NONE
99 Вызывает Cluster.Objects.Reset()
100 Вызывает Cluster.MutableObjects.Reset()
101 Вызывает Cluster.ReferencedClusters.Reset()
102 Вызывает Cluster.ReferencedByClusters.Reset()
103 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
104   Вызывает Cluster.MutableCells.Reset()
106 Записывает в Cluster.bNeedsDissolving значение false
107 Вызывает FreeClusterIndices.Add(InClusterIndex)
108 Операция — NumAllocatedClusters--
109 Вызывает check(NumAllocatedClusters >= 0)
```

<a id="sym-1248191"></a>

## FUObjectClusterContainer::GetObjectCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 112 · function

```
FUObjectCluster * FUObjectClusterContainer::GetObjectCluster(UObjectBaseUtility * ClusterRootOrObjectFromCluster)
```

AST · строки 112–134

```
114 Вызывает check(ClusterRootOrObjectFromCluster)
116 Объявляет — const int32 OuterIndex = GUObjectArray.ObjectToIndex(ClusterRootOrObjectFromCluster);
117 Объявляет — FUObjectItem* OuterItem = GUObjectArray.IndexToObjectUnsafeForGC(OuterIndex);
118 Объявляет — int32 ClusterRootIndex = 0;
119 Если (OuterItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
121   Записывает в ClusterRootIndex значение OuterIndex
123 Иначе
125   Записывает в ClusterRootIndex значение OuterItem->GetOwnerIndex()
127 Объявляет — FUObjectCluster* Cluster = nullptr;
128 Если (ClusterRootIndex != 0)
130   Объявляет — const int32 ClusterIndex = ClusterRootIndex > 0 ? GUObjectArray.IndexToObject(ClusterRootIndex)->GetClusterIndex() : OuterItem->GetClusterIndex();
131   Записывает в Cluster значение &GUObjectClusters[ClusterIndex]
133 Возвращает Cluster
```

<a id="sym-1248192"></a>

## FUObjectClusterContainer::DissolveCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 136 · function

```
void FUObjectClusterContainer::DissolveCluster(UObjectBaseUtility * ClusterRootOrObjectFromCluster)
```

AST · строки 136–143

```
138 Объявляет — FUObjectCluster* Cluster = GetObjectCluster(ClusterRootOrObjectFromCluster);
139 Если (Cluster)
141   Вызывает DissolveCluster(*Cluster)
```

<a id="sym-1248193"></a>

## FUObjectClusterContainer::DissolveCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 145 · function

```
void FUObjectClusterContainer::DissolveCluster(FUObjectCluster & Cluster)
```

AST · строки 145–179

```
147 Объявляет — FUObjectItem* RootObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(Cluster.RootIndex);
150 Объявляет — TArray<int32> ReferencedByClusters = MoveTemp(Cluster.ReferencedByClusters);
153 Если (!UE::GC::Private::FGCFlags::IsMaybeUnreachable_ForGC(RootObjectItem))
155   Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
156     Объявляет — UObject* ClusterRootObject = static_cast<UObject*>(RootObjectItem->Object);
157     Вызывает UE_LOGF(LogObj, Log, "Dissolving cluster (%d) %ls", RootObjectItem->GetClusterIndex(), *ClusterRootObject->GetFullName())
160   Объявляет — const int32 OldClusterIndex = RootObjectItem->GetClusterIndex();
161   Перебор — for (int32 ClusterObjectIndex : Cluster.Objects)
163     Объявляет — FUObjectItem* ClusterObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterObjectIndex);
164     Вызывает ClusterObjectItem->SetOwnerIndex(0)
167   Вызывает FreeCluster(OldClusterIndex)
171 Перебор — for (int32 ReferencedByClusterRootIndex : ReferencedByClusters)
173   Объявляет — FUObjectItem* ReferencedByClusterRootObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ReferencedByClusterRootIndex);
174   Если (ReferencedByClusterRootObjectItem->GetOwnerIndex())
176     Вызывает DissolveCluster(Clusters[ReferencedByClusterRootObjectItem->GetClusterIndex()])
```

<a id="sym-1248194"></a>

## FUObjectClusterContainer::DissolveClusterAndMarkObjectsAsUnreachable

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 181 · function

```
void FUObjectClusterContainer::DissolveClusterAndMarkObjectsAsUnreachable(FUObjectItem * RootObjectItem)
```

AST · строки 181–218

```
183 Объявляет — const int32 OldClusterIndex = RootObjectItem->GetClusterIndex();
184 Объявляет — FUObjectCluster& Cluster = Clusters[OldClusterIndex];
187 Объявляет — TArray<int32> ReferencedByClusters = MoveTemp(Cluster.ReferencedByClusters);
189 Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
190   Объявляет — UObject* ClusterRootObject = static_cast<UObject*>(RootObjectItem->Object);
191   Вызывает UE_LOGF(LogObj, Log, "Dissolving cluster (%d) %ls", OldClusterIndex, *ClusterRootObject->GetFullName())
194 Перебор — for (int32 ClusterObjectIndex : Cluster.Objects)
196   Объявляет — FUObjectItem* ClusterObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterObjectIndex);
197   Вызывает ClusterObjectItem->SetOwnerIndex(0)
198   Вызывает UE::GC::Private::FGCFlags::SetMaybeUnreachable_ForGC(ClusterObjectItem)
201 Ветка препроцессора — #if !UE_GCCLUSTER_VERBOSE_LOGGING
202   Объявляет — UObject* ClusterRootObject = static_cast<UObject*>(RootObjectItem->GetObject());
204 Вызывает ClusterRootObject->OnClusterMarkedAsPendingKill()
206 Вызывает FreeCluster(OldClusterIndex)
209 Перебор — for (int32 ReferencedByClusterRootIndex : ReferencedByClusters)
211   Объявляет — FUObjectItem* ReferencedByClusterRootItem = GUObjectArray.IndexToObjectUnsafeForGC(ReferencedByClusterRootIndex);
212   Если (ReferencedByClusterRootItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
214     Вызывает UE::GC::Private::FGCFlags::SetMaybeUnreachable_ForGC(ReferencedByClusterRootItem)
215     Вызывает DissolveClusterAndMarkObjectsAsUnreachable(ReferencedByClusterRootItem)
```

<a id="sym-1248195"></a>

## FUObjectClusterContainer::DissolveClusters

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 220 · function

```
void FUObjectClusterContainer::DissolveClusters(bool bForceDissolveAllClusters)
```

AST · строки 220–230

```
222 Перебор — for (FUObjectCluster& Cluster : Clusters)
224   Если (Cluster.RootIndex >= 0 && (Cluster.bNeedsDissolving || bForceDissolveAllClusters))
226     Вызывает DissolveCluster(Cluster)
229 Записывает в bClustersNeedDissolving значение false
```

<a id="sym-1248196"></a>

## FUObjectClusterContainer::GetMinClusterSize

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 232 · function

```
int32 FUObjectClusterContainer::GetMinClusterSize() const
```

Возвращает результат FMath::Max с аргументами 1, GMinGCClusterSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FMath::Max(1, GMinGCClusterSize)
```

<a id="sym-1248197"></a>

## DoesClusterContainObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 239 · function

```
bool DoesClusterContainObjects(const FUObjectCluster & Cluster,const TArray<int32> & Objects)
```

AST · строки 239–257

```
241 Перебор — for (int32 ObjectIndex : Objects)
243   Если (Cluster.RootIndex == ObjectIndex)
245     Возвращает true
247   Если (Cluster.Objects.Contains(ObjectIndex))
249     Возвращает true
251   Иначе
251     Если (Cluster.MutableObjects.Contains(ObjectIndex))
253       Возвращает true
256 Возвращает false
```

<a id="sym-1248198"></a>

## ParseObjectNameArrayForClusters

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 259 · function

```
void ParseObjectNameArrayForClusters(TArray<int32> & OutIndexArray,const TArray<FString> & InNameArray,bool bWarn=true)
```

AST · строки 259–274

```
261 Перебор — for (const FString& ObjectName : InNameArray)
263   Объявляет — UObject* Res = StaticFindFirstObject(UObject::StaticClass(), *ObjectName, EFindFirstObjectOptions::NativeFirst, ELogVerbosity::Warning, TEXT("ParseObjectNameArrayForClusters"));
264   Если (Res)
266     Объявляет — int32 ObjectIndex = GUObjectArray.ObjectToIndex(Res);
267     Вызывает OutIndexArray.Add(ObjectIndex)
269   Иначе
271     Вызывает UE_CLOGF(bWarn, LogObj, Warning, "ParseObjectNameArrayForClusters can't find object \"%ls\"", *ObjectName)
```

<a id="sym-1248199"></a>

## DumpClusterToLog

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 276 · function

```
void DumpClusterToLog(const FUObjectCluster & Cluster,bool bHierarchy,bool bIndexOnly)
```

AST · строки 276–385

```
278 Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
279   Объявляет — static struct FVerboseClusterLoggingSettings { TArray<FString> WithObjects; FVerboseClusterLoggingSettings() { FString ObjectsList; FParse::Value(FCommandLine::Get(), TEXT("DumpClustersWithObjects="), ObjectsList); ObjectsList.ParseIntoArray(WithObjects, TEXT(",")); } bool DoesClusterContainRequestedObjects(const FUObjectCluster& InCluster) { bool bContainsObjects = true; if (WithObjects.Num()) { // We need to process the object name list each time we check it against a cluster because // the objects may get loaded in and out as we create new clusters TArray<int32> ObjectIndices; ParseObjectNameArrayForClusters(ObjectIndices, WithObjects, false); // If none of the objects is currently loaded and ObjectIndices is empty we will properly reject the cluster bContainsObjects = DoesClusterContainObjects(InCluster, ObjectIndices); } return bContainsObjects; } } VerboseClusterLoggingSettings;
304   Если (!VerboseClusterLoggingSettings.DoesClusterContainRequestedObjects(Cluster))
306     Завершает вызов без значения
310 Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObjectUnsafeForGC(Cluster.RootIndex);
311 Объявляет — UObject* RootObject = static_cast<UObject*>(RootItem->GetObject());
312 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
313   Объявляет — FString ExtraDetail = FString::Printf(TEXT(", MutableCells: %d"), Cluster.MutableCells.Num());
314   Ветка препроцессора — #else
315     Объявляет — FString ExtraDetail;
317 Вызывает UE_LOGF(LogObj, Display, "%ls (Index: %d), Size: %d, ReferencedClusters: %d, MutableObjects: %d%ls, ReferencedByClusters: %d", *RootObject->GetFullName(), Cluster.RootIndex, Cluster.Objects.Num(), Cluster.ReferencedClusters.Num(), Cluster.MutableObjects.Num(), *ExtraDetail, Cluster.ReferencedByClusters.Num())
319 Если (bHierarchy)
321   Объявляет — int32 Index = 0;
322   Перебор — for (int32 ObjectIndex : Cluster.Objects)
324     Если (!bIndexOnly)
326       Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ObjectIndex);
327       Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem->GetObject());
328       Вызывает UE_LOGF(LogObj, Display, "    [%.4d]: %ls (Index: %d)", Index++, *Object->GetFullName(), ObjectIndex)
330     Иначе
332       Вызывает UE_LOGF(LogObj, Display, "    [%.4d]: %d", Index++, ObjectIndex)
335   Вызывает UE_LOGF(LogObj, Display, "  Referenced clusters: %d", Cluster.ReferencedClusters.Num())
336   Перебор — for (int32 ClusterRootIndex : Cluster.ReferencedClusters)
338     Если (ClusterRootIndex >= 0)
340       Если (!bIndexOnly)
342         Объявляет — FUObjectItem* ClusterRootItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterRootIndex);
343         Объявляет — UObject* ClusterRootObject = static_cast<UObject*>(ClusterRootItem->GetObject());
344         Вызывает UE_LOGF(LogObj, Display, "    -> %ls (Index: %d)", *ClusterRootObject->GetFullName(), ClusterRootIndex)
346       Иначе
348         Вызывает UE_LOGF(LogObj, Display, "    -> %d", ClusterRootIndex)
351     Иначе
353       Вызывает UE_LOGF(LogObj, Display, "    -> nullptr")
356   Вызывает UE_LOGF(LogObj, Display, "  External (mutable) objects: %d", Cluster.MutableObjects.Num())
357   Перебор — for (int32 ObjectIndex : Cluster.MutableObjects)
359     Если (ObjectIndex >= 0)
361       Если (!bIndexOnly)
363         Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ObjectIndex);
364         Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem->GetObject());
365         Вызывает UE_LOGF(LogObj, Display, "    => %ls (Index: %d)", *Object->GetFullName(), ObjectIndex)
367       Иначе
369         Вызывает UE_LOGF(LogObj, Display, "    => %d", ObjectIndex)
372     Иначе
374       Вызывает UE_LOGF(LogObj, Display, "    => nullptr")
377   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
378     Вызывает UE_LOGF(LogObj, Display, "  External (mutable) cells: %d", Cluster.MutableCells.Num())
379     Перебор — for (Verse::VCell* Cell : Cluster.MutableCells)
381       Вызывает UE_LOGF(LogObj, Display, "    => %p", Cell)
```

<a id="sym-1248200"></a>

## DumpClusterToLog::FVerboseClusterLoggingSettings::FVerboseClusterLoggingSettings

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 282 · function

```
DumpClusterToLog::FVerboseClusterLoggingSettings::FVerboseClusterLoggingSettings()
```

AST · строки 282–287

```
284 Объявляет — FString ObjectsList;
285 Вызывает FParse::Value(FCommandLine::Get(), TEXT("DumpClustersWithObjects="), ObjectsList)
286 Вызывает ObjectsList.ParseIntoArray(WithObjects, TEXT(","))
```

<a id="sym-1248201"></a>

## DumpClusterToLog::FVerboseClusterLoggingSettings::DoesClusterContainRequestedObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 288 · function

```
bool DumpClusterToLog::FVerboseClusterLoggingSettings::DoesClusterContainRequestedObjects(const FUObjectCluster & InCluster)
```

AST · строки 288–301

```
290 Объявляет — bool bContainsObjects = true;
291 Если (WithObjects.Num())
295   Объявляет — TArray<int32> ObjectIndices;
296   Вызывает ParseObjectNameArrayForClusters(ObjectIndices, WithObjects, false)
298   Записывает в bContainsObjects значение DoesClusterContainObjects(InCluster, ObjectIndices)
300 Возвращает bContainsObjects
```

<a id="sym-1248202"></a>

## ListClusters

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 388 · function

```
void ListClusters(const TArray<FString> & Args)
```

AST с фрагментами · строки 388–484

```
390 Объявляет — const bool bHierarchy = Args.Contains(TEXT("Hierarchy"));
391 Объявляет — int32 MaxInterClusterReferences = 0;
392 Объявляет — int32 TotalInterClusterReferences = 0;
393 Объявляет — int32 MaxClusterSize = 0;
394 Объявляет — int32 TotalClusterObjects = 0;
396 Объявляет — TArray<FUObjectCluster*> AllClusters;
397 Перебор — for (FUObjectCluster& Cluster : GUObjectClusters.GetClustersUnsafe())
399   Если (Cluster.RootIndex != INDEX_NONE)
401     Вызывает AllClusters.Add(&Cluster)
405 Объявляет — TArray<int32> WithObjects;
406 Перебор — for (const FString& Arg : Args)
408   Если (Arg == TEXT("SortByName"))
410     Вызывает Algo::SortBy(AllClusters, [](FUObjectCluster* A) { return GUObjectArray.IndexToObject(A->RootIndex)->GetObject()->GetFName(); }, FNameLexicalLess())
415   Иначе
415     Если (Arg == TEXT("SortByObjectCount"))
417       Вызывает Algo::SortBy(AllClusters, [](FUObjectCluster* A) { return A->Objects.Num(); })
422     Иначе
422       Если (Arg == TEXT("SortByMutableObjectCount"))
424         Вызывает Algo::SortBy(AllClusters, [](FUObjectCluster* A) { return A->MutableObjects.Num(); })
429   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
430     Объявляет — else if (Arg == TEXT("SortByMutableCellCount"))
432     Вызывает Algo::SortBy(AllClusters, [](FUObjectCluster* A) { return A->MutableCells.Num(); })
438   Объявляет — else if (Arg == TEXT("SortByReferencedClustersCount"))
440   Вызывает Algo::SortBy(AllClusters, [](FUObjectCluster* A) { return A->ReferencedClusters.Num(); })
445   Объявляет — else if (Arg.StartsWith("With="))
447   Объявляет — FString ObjectsList = Arg.Mid(5);
448   Объявляет — TArray<FString> ObjectNames;
449   Вызывает ObjectsList.ParseIntoArray(ObjectNames, TEXT(","))
450   Вызывает ParseObjectNameArrayForClusters(WithObjects, ObjectNames)
454 Объявляет — int32 NumberOfClustersPrinted = 0;
456 Перебор — for (FUObjectCluster* Cluster : AllClusters)
458   Вызывает check(Cluster->RootIndex != INDEX_NONE)
460   Записывает в MaxInterClusterReferences значение FMath::Max(MaxInterClusterReferences, Cluster->ReferencedClusters.Num())
461   Обновляет TotalInterClusterReferences операцией += с Cluster->ReferencedClusters.Num()
462   Записывает в MaxClusterSize значение FMath::Max(MaxClusterSize, Cluster->Objects.Num())
463   Обновляет TotalClusterObjects операцией += с Cluster->Objects.Num()
465   Объявляет — bool bListCluster = true;
466   Если (WithObjects.Num())
468     Записывает в bListCluster значение DoesClusterContainObjects(*Cluster, WithObjects)
470   Если (bListCluster)
472     Вызывает DumpClusterToLog(*Cluster, bHierarchy, false)
473     Операция — NumberOfClustersPrinted++
476 Вызывает UE_LOGF(LogObj, Display, "Displayed %d clusters", NumberOfClustersPrinted)
477 Вызывает UE_LOGF(LogObj, Display, "Total number of clusters: %d", AllClusters.Num())
478 Вызывает UE_LOGF(LogObj, Display, "Maximum cluster size: %d", MaxClusterSize)
479 Вызывает UE_LOGF(LogObj, Display, "Average cluster size: %d", AllClusters.Num() ? (TotalClusterObjects / AllClusters.Num()) : 0)
480 Вызывает UE_LOGF(LogObj, Display, "Number of objects in GC clusters: %d", TotalClusterObjects)
481 Вызывает UE_LOGF(LogObj, Display, "Max number of gc objects: %d", GUObjectArray.GetObjectArrayNumPermanent())
482 Вызывает UE_LOGF(LogObj, Display, "Maximum number of custer-to-cluster references: %d", MaxInterClusterReferences)
483 Вызывает UE_LOGF(LogObj, Display, "Average number of custer-to-cluster references: %d", AllClusters.Num() ? (TotalInterClusterReferences / AllClusters.Num()) : 0)
```

<a id="sym-1248203"></a>

## ListClusters::__anond94303730102

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 411 · function

```
ListClusters::__anond94303730102(FUObjectCluster* A)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — []
412 Возвращает GUObjectArray.IndexToObject(A->RootIndex)->GetObject()->GetFName()
```

<a id="sym-1248204"></a>

## ListClusters::__anond94303730202

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 418 · function

```
ListClusters::__anond94303730202(FUObjectCluster* A)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — []
419 Возвращает A->Objects.Num()
```

<a id="sym-1248205"></a>

## ListClusters::__anond94303730302

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 425 · function

```
ListClusters::__anond94303730302(FUObjectCluster* A)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — []
426 Возвращает A->MutableObjects.Num()
```

<a id="sym-1248206"></a>

## ListClusters::__anond94303730402

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 433 · function

```
ListClusters::__anond94303730402(FUObjectCluster* A)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — []
434 Возвращает A->MutableCells.Num()
```

<a id="sym-1248207"></a>

## ListClusters::__anond94303730502

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 441 · function

```
ListClusters::__anond94303730502(FUObjectCluster* A)
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — []
442 Возвращает A->ReferencedClusters.Num()
```

<a id="sym-1248208"></a>

## FindStaleClusters

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 486 · function

```
void FindStaleClusters(const TArray<FString> & Args)
```

AST · строки 486–511

```
489 Вызывает UE_LOGF(LogObj, Display, "Searching for stale clusters. This may take a while...")
490 Объявляет — int32 NumStaleClusters = 0;
491 Объявляет — int32 TotalNumClusters = 0;
492 Цикл — for (FRawObjectIterator It(true); It; ++It)
494   Объявляет — FUObjectItem* ObjectItem = *It;
495   Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
497     Операция — TotalNumClusters++
499     Объявляет — UObject* ClusterRootObject = static_cast<UObject*>(ObjectItem->GetObject());
500     Объявляет — FReferenceChainSearch SearchRefs(ClusterRootObject, EReferenceChainSearchMode::ExternalOnly);
502     Если (SearchRefs.GetReferenceChains().Num() == 0)
504       Операция — NumStaleClusters++
505       Вызывает UE_LOGF(LogObj, Display, "Cluster %ls has no external references:", *ClusterRootObject->GetFullName())
506       Вызывает SearchRefs.PrintResults()
510 Вызывает UE_LOGF(LogObj, Display, "Found %d clusters, including %d stale.", TotalNumClusters, NumStaleClusters)
```

<a id="sym-1248209"></a>

## DumpRefsToCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 514 · function

```
void DumpRefsToCluster(FUObjectCluster * Cluster)
```

AST · строки 514–535

```
516 Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObject(Cluster->RootIndex);
518 Вызывает UE_LOGF(LogObj, Display, "Dumping references to objects in cluster %ls", *static_cast<UObject*>(RootItem->GetObject())->GetFullName())
520 Объявляет — bool bIsReferenced = false;
521 Перебор — for (int32 ObjectIndex : Cluster->Objects)
523   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
524   Объявляет — FReferenceChainSearch SearchRefs(static_cast<UObject*>(ObjectItem->GetObject()), EReferenceChainSearchMode::ExternalOnly | EReferenceChainSearchMode::Shortest);
525   Если (SearchRefs.GetReferenceChains().Num())
527     Записывает в bIsReferenced значение true
528     Вызывает SearchRefs.PrintResults(true)
531 Если (!bIsReferenced)
533   Вызывает UE_LOGF(LogObj, Display, "Cluster %ls is not currently referenced by anything.", *static_cast<UObject*>(RootItem->GetObject())->GetFullName())
```

<a id="sym-1248210"></a>

## DumpRefsToCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 537 · function

```
void DumpRefsToCluster(const TArray<FString> & Args)
```

AST · строки 537–563

```
540 Вызывает UE_LOGF(LogObj, Display, "Searching for references to clusteres. This may take a while...")
542 Объявляет — TArray<int32> RootObjects;
543 Перебор — for (const FString& Arg : Args)
545   Если (Arg.StartsWith("Root="))
547     Объявляет — FString ObjectsList = Arg.Mid(5);
548     Объявляет — TArray<FString> ObjectNames;
549     Вызывает ObjectsList.ParseIntoArray(ObjectNames, TEXT(","))
550     Вызывает ParseObjectNameArrayForClusters(RootObjects, ObjectNames)
554 Перебор — for (int32 RootIndex : RootObjects)
556   Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObject(RootIndex);
557   Если (RootItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
559     Объявляет — FUObjectCluster* Cluster = GUObjectClusters.GetObjectCluster(static_cast<UObject*>(RootItem->GetObject()));
560     Вызывает DumpRefsToCluster(Cluster)
```

<a id="sym-1248211"></a>

## SuggestClusters

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 565 · prototype

```
void SuggestClusters(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248218)

<a id="sym-1248212"></a>

## FClusterReferenceProcessor::FClusterReferenceProcessor

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 605 · function

```
FClusterReferenceProcessor::FClusterReferenceProcessor(int32 InClusterRootIndex,FUObjectCluster & InCluster,UObject * InOutermost)
```

AST · строки 605–609

```
606 Инициализирует — : ClusterRootIndex(InClusterRootIndex) , Cluster(InCluster) , Outermost(InOutermost)
609 Пустое тело функции.
```

<a id="sym-1248213"></a>

## FClusterReferenceProcessor::LoadFlagsToString

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 611 · function

```
FString FClusterReferenceProcessor::LoadFlagsToString(UObject * Obj)
```

AST · строки 611–634

```
613 Объявляет — FString Flags;
614 Если (Obj)
616   Если (Obj->HasAnyFlags(RF_NeedLoad))
618     Обновляет Flags операцией += с TEXT("RF_NeedLoad")
620   Если (Obj->HasAnyFlags(RF_NeedPostLoad))
622     Если (Flags.Len())
624       Обновляет Flags операцией += с TEXT("|")
626     Обновляет Flags операцией += с TEXT("RF_NeedPostLoad")
629 Иначе
631   Обновляет Flags операцией += с TEXT("null")
633 Возвращает Flags
```

<a id="sym-1248214"></a>

## FClusterReferenceProcessor::GetClusterRoot

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 636 · function

```
UObject * FClusterReferenceProcessor::GetClusterRoot()
```

AST · строки 636–639

```
638 Возвращает static_cast<UObject*>(GUObjectArray.IndexToObject(Cluster.RootIndex)->GetObject())
```

<a id="sym-1248215"></a>

## FClusterReferenceProcessor::AddObjectToCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 650 · function

```
void FClusterReferenceProcessor::AddObjectToCluster(int32 ObjectIndex,FUObjectItem * ObjectItem,UObject * Obj,FWorkerContext & Context,bool bOuterAndClass)
```

AST · строки 650–683

```
653 Вызывает checkf(!Obj->HasAnyFlags(RF_NeedLoad), TEXT("%s hasn't been loaded (%s) but is being added to cluster %s"), *Obj->GetFullName(), *LoadFlagsToString(Obj), *GetClusterRoot()->GetFullName())
658 Вызывает check(ObjectItem->GetOwnerIndex() == 0 || ObjectItem->GetOwnerIndex() == ClusterRootIndex || ObjectIndex == ClusterRootIndex || GUObjectArray.IsDisregardForGC(Obj))
659 Вызывает check(Obj->CanBeInCluster())
660 Если (ObjectIndex != ClusterRootIndex && ObjectItem->GetOwnerIndex() == 0 && !GUObjectArray.IsDisregardForGC(Obj) && !Obj->IsRooted())
662   Вызывает Context.ObjectsToSerialize.Add<Options>(Obj)
663   Вызывает check(!ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
664   Вызывает ObjectItem->SetOwnerIndex(ClusterRootIndex)
665   Вызывает Cluster.Objects.Add(ObjectIndex)
667   Если (bOuterAndClass)
669     Объявляет — UObject* ObjOuter = Obj->GetOuter();
670     Если (ObjOuter)
672       Вызывает HandleTokenStreamObjectReference(Context, Obj, ObjOuter, UE::GC::EMemberlessId::Outer, EOrigin::Other, true)
674     Если (!Obj->GetClass()->HasAllClassFlags(CLASS_Native))
676       Объявляет — UObject* ObjectClass = Obj->GetClass();
677       Вызывает HandleTokenStreamObjectReference(Context, Obj, ObjectClass, UE::GC::EMemberlessId::Class, EOrigin::Other, true)
678       Объявляет — UObject* ObjectClassOuter = Obj->GetClass()->GetOuter();
679       Вызывает HandleTokenStreamObjectReference(Context, Obj, ObjectClassOuter, UE::GC::EMemberlessId::ClassOuter, EOrigin::Other, true)
```

<a id="sym-1248216"></a>

## FClusterReferenceProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 695 · function

```
void FClusterReferenceProcessor::HandleTokenStreamObjectReference(FWorkerContext & Context,UObject * ReferencingObject,UObject * & Object,FMemberId MemberId,EOrigin Origin,bool bAllowReferenceElimination)
```

AST · строки 695–759

```
697 Если (!Object)
699   Завершает вызов без значения
702 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
704 Если (ObjectItem->GetOwnerIndex() == ClusterRootIndex)
706   Завершает вызов без значения
710 Вызывает UE_CLOGF(Object->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad), LogObj, Log, "%ls hasn't been loaded (%ls) but is being added to cluster %ls", *Object->GetFullName(), *LoadFlagsToString(Object), *GetClusterRoot()->GetFullName())
715 Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot) || ObjectItem->GetOwnerIndex() != 0)
718   Объявляет — const int32 OtherClusterRootIndex = ObjectItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot) ? GUObjectArray.ObjectToIndex(Object) : ObjectItem->GetOwnerIndex();
719   Объявляет — FUObjectItem* OtherClusterRootItem = GUObjectArray.IndexToObject(OtherClusterRootIndex);
720   Объявляет — const int32 OtherClusterIndex = OtherClusterRootItem->GetClusterIndex();
721   Объявляет — FUObjectCluster& OtherCluster = GUObjectClusters[OtherClusterIndex];
722   Вызывает Cluster.ReferencedClusters.AddUnique(OtherClusterRootIndex)
723   Вызывает OtherCluster.ReferencedByClusters.AddUnique(ClusterRootIndex)
725   Перебор — for (int32 OtherClusterReferencedCluster : OtherCluster.ReferencedClusters)
727     Если (OtherClusterReferencedCluster != ClusterRootIndex)
729       Вызывает Cluster.ReferencedClusters.AddUnique(OtherClusterReferencedCluster)
732   Перебор — for (int32 OtherClusterReferencedMutableObjectIndex : OtherCluster.MutableObjects)
734     Вызывает Cluster.MutableObjects.AddUnique(OtherClusterReferencedMutableObjectIndex)
737 Иначе
737   Если (GUObjectArray.IsDisregardForGC(Object))
741   Иначе
741     Если (!Object->CanBeInCluster() || Object->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad) || Object->IsRooted())
744       Вызывает Cluster.MutableObjects.AddUnique(GUObjectArray.ObjectToIndex(Object))
746     Иначе
746       Если (!Object->IsIn(Outermost) && Object != Outermost)
750         Вызывает Cluster.MutableObjects.AddUnique(GUObjectArray.ObjectToIndex(Object))
752       Иначе
754         Вызывает check(ObjectItem->GetOwnerIndex() == 0)
757         Вызывает AddObjectToCluster(GUObjectArray.ObjectToIndex(Object), ObjectItem, Object, Context, true)
```

<a id="sym-1248217"></a>

## FClusterReferenceProcessor::HandleTokenStreamVerseCellReference

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 771 · function

```
void FClusterReferenceProcessor::HandleTokenStreamVerseCellReference(FWorkerContext & Context,UObject * ReferencingObject,Verse::VCell * Cell,FMemberId MemberId,EOrigin Origin)
```

AST · строки 771–779

```
775 Если (Cell)
777   Вызывает Cluster.MutableCells.AddUnique(Cell)
```

<a id="sym-1248218"></a>

## SuggestClusters

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 783 · function

```
void SuggestClusters(const TArray<FString> & Args)
```

AST · строки 783–852

```
785 Операция — struct FStats { int32 NumAssets = 0; int32 NumObjects = 0; int32 NumClusterRefs = 0; int32 NumObjectRefs = 0; }
792 Объявляет — TMap<UClass*, FStats> SuggestedClasses;
793 Цикл — for (TObjectIterator<UPackage> It; It; ++It)
795   Объявляет — bool FoundCluster = false;
798   Если (GUObjectClusters.GetObjectCluster(*It) != nullptr)
800     Переходит к следующей итерации — continue;
803   Вызывает ForEachObjectWithOuter(*It, [&](UObject* Obj) { if (Obj->HasAllFlags(RF_Standalone)) { FUObjectItem* RootItem = GUObjectArray.ObjectToObjectItem(Obj); const int32 InternalIndex = GUObjectArray.ObjectToIndex(Obj); const int32 ClusterIndex = GUObjectClusters.AllocateCluster(InternalIndex); FUObjectCluster& Cluster = GUObjectClusters[ClusterIndex]; Cluster.Objects.Reserve(64); FClusterReferenceProcessor Processor(InternalIndex, Cluster, *It); FGCArrayStruct ArrayStruct; TArray<UObject*> ObjectsToProcess = {Obj}; ArrayStruct.SetInitialObjectsUnpadded(ObjectsToProcess); CollectReferences(Processor, ArrayStruct); RootItem->SetClusterIndex(ClusterIndex); RootItem->SetFlags(EInternalObjectFlags::ClusterRoot); if (Cluster.Objects.Num() >= GUObjectClusters.GetMinClusterSize()) { UE_LOGF(LogObj, Display, "Potential cluster root %ls with no cluster, %d internal objects, %d cluster refs, %d object refs.", *Obj->GetPathName(), Cluster.Objects.Num(), Cluster.ReferencedClusters.Num(), Cluster.MutableObjects.Num() ); FStats& Stats = SuggestedClasses.FindOrAdd(Obj->GetClass()); Stats.NumAssets++; Stats.NumObjects += Cluster.Objects.Num(); Stats.NumClusterRefs += Cluster.ReferencedClusters.Num(); Stats.NumObjectRefs += Cluster.MutableObjects.Num(); } for (int32 ClusterObjectIndex : Cluster.Objects) { FUObjectItem* ClusterObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterObjectIndex); ClusterObjectItem->SetOwnerIndex(0); } GUObjectClusters.FreeCluster(ClusterIndex); } })
844 Вызывает SuggestedClasses.ValueSort([](const FStats& A, const FStats& B) { return A.NumObjects > B.NumObjects; })
845 Перебор — for (const TPair<UClass*, FStats>& Pair : SuggestedClasses)
847   Объявляет — UClass* Class = Pair.Key;
848   Объявляет — FStats Stats = Pair.Value;
849   Вызывает UE_LOGF(LogObj, Display, "Suggested cluster class: %ls - %d assets - %d objects - %d cluster refs - %d object refs", *Class->GetPathName(), Stats.NumAssets, Stats.NumObjects, Stats.NumClusterRefs, Stats.NumObjectRefs)
```

<a id="sym-1248219"></a>

## SuggestClusters::__anond94303730602

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 804 · function

```
SuggestClusters::__anond94303730602(UObject* Obj)
```

Лямбда AST · строки 804–842

```
803 Захват лямбды — [&]
805 Если (Obj->HasAllFlags(RF_Standalone))
807   Объявляет — FUObjectItem* RootItem = GUObjectArray.ObjectToObjectItem(Obj);
808   Объявляет — const int32 InternalIndex = GUObjectArray.ObjectToIndex(Obj);
809   Объявляет — const int32 ClusterIndex = GUObjectClusters.AllocateCluster(InternalIndex);
810   Объявляет — FUObjectCluster& Cluster = GUObjectClusters[ClusterIndex];
811   Вызывает Cluster.Objects.Reserve(64)
813   Объявляет — FClusterReferenceProcessor Processor(InternalIndex, Cluster, *It);
814   Объявляет — FGCArrayStruct ArrayStruct;
815   Объявляет — TArray<UObject*> ObjectsToProcess = {Obj};
816   Вызывает ArrayStruct.SetInitialObjectsUnpadded(ObjectsToProcess)
817   Вызывает CollectReferences(Processor, ArrayStruct)
818   Вызывает RootItem->SetClusterIndex(ClusterIndex)
819   Вызывает RootItem->SetFlags(EInternalObjectFlags::ClusterRoot)
821   Если (Cluster.Objects.Num() >= GUObjectClusters.GetMinClusterSize())
823     Вызывает UE_LOGF(LogObj, Display, "Potential cluster root %ls with no cluster, %d internal objects, %d cluster refs, %d object refs.", *Obj->GetPathName(), Cluster.Objects.Num(), Cluster.ReferencedClusters.Num(), Cluster.MutableObjects.Num() )
829     Объявляет — FStats& Stats = SuggestedClasses.FindOrAdd(Obj->GetClass());
830     Операция — Stats.NumAssets++
831     Обновляет Stats.NumObjects операцией += с Cluster.Objects.Num()
832     Обновляет Stats.NumClusterRefs операцией += с Cluster.ReferencedClusters.Num()
833     Обновляет Stats.NumObjectRefs операцией += с Cluster.MutableObjects.Num()
835   Перебор — for (int32 ClusterObjectIndex : Cluster.Objects)
837     Объявляет — FUObjectItem* ClusterObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterObjectIndex);
838     Вызывает ClusterObjectItem->SetOwnerIndex(0)
840   Вызывает GUObjectClusters.FreeCluster(ClusterIndex)
```

<a id="sym-1248220"></a>

## SuggestClusters::__anond94303730702

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 844 · function

```
SuggestClusters::__anond94303730702(const FStats& A, const FStats& B)
```

Лямбда AST · строки 844–844

```
844 Захват лямбды — []
844 Возвращает A.NumObjects > B.NumObjects
```

<a id="sym-1248221"></a>

## CanCreateObjectClusters

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 854 · function

```
bool CanCreateObjectClusters()
```

AST · строки 854–857

```
856 Возвращает FPlatformProperties::RequiresCookedData() && !GIsInitialLoad && GCreateGCClusters && GAssetClustreringEnabled && !GUObjectArray.IsOpenForDisregardForGC()
```

<a id="sym-1248222"></a>

## CreateClustersFromPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 860 · function

```
void CreateClustersFromPackage(FLinkerLoad * PackageLinker,TArray<UObject * > & OutClusterObjects)
```

AST · строки 860–874

```
862 Если (CanCreateObjectClusters())
864   Вызывает check(PackageLinker)
866   Перебор — for (FObjectExport& Export : PackageLinker->ExportMap)
868     Если (Export.Object && Export.Object->CanBeClusterRoot())
870       Вызывает OutClusterObjects.Add(Export.Object)
```

<a id="sym-1248223"></a>

## UObjectBaseUtility::AddToCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 877 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UObjectBaseUtility::AddToCluster(UObjectBaseUtility * ClusterRootOrObjectFromCluster,bool bAddAsMutableObject)
```

AST · строки 877–920

```
879 Объявляет — FUObjectCluster* Cluster = GUObjectClusters.GetObjectCluster(ClusterRootOrObjectFromCluster);
880 Если (Cluster)
882   Объявляет — const int32 ClusterRootIndex = Cluster->RootIndex;
883   Если (!bAddAsMutableObject)
885     Объявляет — UObject* ClusterRootObject = static_cast<UObject*>(GUObjectArray.IndexToObjectUnsafeForGC(Cluster->RootIndex)->GetObject());
886     Объявляет — FClusterReferenceProcessor Processor(ClusterRootIndex, *Cluster, ClusterRootObject->GetOutermost());
887     Объявляет — UObject* ThisObject = static_cast<UObject*>(this);
888     Объявляет — UObject** ThisObjPtr = &ThisObject;
889     Объявляет — FGCArrayStruct ArrayStruct;
890     Записывает в ArrayStruct.InitialNativeReferences значение TConstArrayView<UObject**>( &ThisObjPtr, 1 )
891     Вызывает CollectReferences(Processor, ArrayStruct)
893     Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
894       Вызывает UE_LOGF(LogObj, Log, "Added %ls to cluster %ls:", *ThisObject->GetFullName(), *ClusterRootObject->GetFullName())
895       Вызывает DumpClusterToLog(*Cluster, true, false)
898   Иначе
901     Объявляет — const int32 ThisObjectIndex = GUObjectArray.ObjectToIndex(this);
902     Объявляет — int32 InsertedAt = INDEX_NONE;
903     Цикл — for (int32 MutableObjectIndex = 0; MutableObjectIndex < Cluster->MutableObjects.Num() && InsertedAt == INDEX_NONE; ++MutableObjectIndex)
905       Если (Cluster->MutableObjects[MutableObjectIndex] > ThisObjectIndex)
907         Записывает в InsertedAt значение Cluster->MutableObjects.Insert(ThisObjectIndex, MutableObjectIndex)
909       Иначе
909         Если (Cluster->MutableObjects[MutableObjectIndex] == ThisObjectIndex)
911           Записывает в InsertedAt значение MutableObjectIndex
914     Если (InsertedAt == INDEX_NONE)
916       Вызывает Cluster->MutableObjects.Add(ThisObjectIndex)
```

<a id="sym-1248224"></a>

## UObjectBaseUtility::CanBeInCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 922 · function

```
bool UObjectBaseUtility::CanBeInCluster() const
```

AST · строки 922–925

```
924 Возвращает OuterPrivate ? OuterPrivate->CanBeInCluster() : true
```

<a id="sym-1248225"></a>

## UObjectBaseUtility::CreateCluster

Source/Runtime/CoreUObject/Private/UObject/UObjectClusters.cpp, строка 927 · function

```
void UObjectBaseUtility::CreateCluster()
```

AST · строки 927–999

```
929 Вызывает check(GCreateGCClusters)
931 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UObjectBaseUtility::CreateCluster"), STAT_FArchiveRealtimeGC_CreateCluster, STATGROUP_GC)
933 Объявляет — FUObjectItem* RootItem = GUObjectArray.IndexToObject(InternalIndex);
934 Если (RootItem->GetOwnerIndex() != 0 || RootItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
936   Завершает вызов без значения
940 Вызывает check(!HasAnyFlags(RF_NeedLoad))
943 Объявляет — const int32 ClusterIndex = GUObjectClusters.AllocateCluster(InternalIndex);
944 Объявляет — FUObjectCluster& Cluster = GUObjectClusters[ClusterIndex];
945 Вызывает Cluster.Objects.Reserve(64)
948 Объявляет — FClusterReferenceProcessor Processor(InternalIndex, Cluster, GetOutermost());
949 Объявляет — FGCArrayStruct ArrayStruct;
950 Объявляет — TArray<UObject*> ObjectsToProcess = {static_cast<UObject*>(this)};
951 Вызывает ArrayStruct.SetInitialObjectsUnpadded(ObjectsToProcess)
952 Вызывает CollectReferences(Processor, ArrayStruct)
954 Вызывает check(RootItem->GetOwnerIndex() == 0)
955 Вызывает RootItem->SetClusterIndex(ClusterIndex)
956 Вызывает RootItem->SetFlags(EInternalObjectFlags::ClusterRoot)
958 Если (Cluster.Objects.Num() >= GUObjectClusters.GetMinClusterSize())
961   Вызывает Cluster.Objects.Sort()
962   Вызывает Cluster.ReferencedClusters.Sort()
963   Вызывает Cluster.MutableObjects.Sort()
965   Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
966     Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
967       Объявляет — FString ExtraDetail = FString::Printf(TEXT(", %d Verse cells"), Cluster.MutableCells.Num());
968       Ветка препроцессора — #else
969         Объявляет — FString ExtraDetail;
971     Вызывает UE_LOGF(LogObj, Log, "Created cluster (%d) with %d objects, %d referenced clusters%ls and %d mutable objects.", ClusterIndex, Cluster.Objects.Num(), Cluster.ReferencedClusters.Num(), *ExtraDetail, Cluster.MutableObjects.Num())
974     Вызывает DumpClusterToLog(Cluster, true, false)
977 Иначе
979   Ветка препроцессора — #if UE_GCCLUSTER_VERBOSE_LOGGING
980     Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
981       Объявляет — FString ExtraDetail = FString::Printf(TEXT(", %d Verse cells"), Cluster.MutableCells.Num());
982       Ветка препроцессора — #else
983         Объявляет — FString ExtraDetail;
985     Вызывает UE_LOGF(LogObj, Log, "Not creating cluster (%d) with %d objects, %d referenced clusters%ls and %d mutable objects.", ClusterIndex, Cluster.Objects.Num(), Cluster.ReferencedClusters.Num(), *ExtraDetail, Cluster.MutableObjects.Num())
988     Вызывает DumpClusterToLog(Cluster, true, false)
990   Перебор — for (int32 ClusterObjectIndex : Cluster.Objects)
992     Объявляет — FUObjectItem* ClusterObjectItem = GUObjectArray.IndexToObjectUnsafeForGC(ClusterObjectIndex);
993     Вызывает ClusterObjectItem->SetOwnerIndex(0)
995   Вызывает GUObjectClusters.FreeCluster(ClusterIndex)
996   Вызывает check(RootItem->GetOwnerIndex() == 0)
997   Вызывает check(!RootItem->HasAnyFlags(EInternalObjectFlags::ClusterRoot))
```

<a id="sym-1248226"></a>

## UECodeGen_Private::ConstructFProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectConstructInternal.h, строка 19 · prototype

```
void UECodeGen_Private::ConstructFProperties(UObject * Outer,const FPropertyParamsBase * const * PropertyArray,int32 NumProperties)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248488)

Комментарий исходника

```
Helper methods defined in UObjectGlobals.cpp
```

<a id="sym-1248227"></a>

## UECodeGen_Private::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/UObjectConstructInternal.h, строка 21 · prototype

```
void UECodeGen_Private::AddMetaData(UObject * Object,const FMetaDataPairParam * MetaDataArray,int32 NumMetaData)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248489)

<a id="sym-1248228"></a>

## UECodeGen_Private::ConstructUClassNoInitHelper

Source/Runtime/CoreUObject/Private/UObject/UObjectConstructInternal.h, строка 44 · function

```
void UECodeGen_Private::ConstructUClassNoInitHelper(const TCHAR * PackageName,const TCHAR * Name,UClass * & ReturnClass,void (* RegisterNativeFunc)(),uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,UClass::ClassConstructorType InClassConstructor,UClass::ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions,UClass::StaticClassFunctionType InSuperClassFn,UClass::StaticClassFunctionType InWithinClassFn,PostNewFn && InPostNewFn)
```

AST · строки 44–137

```
62 Ветка препроцессора — #if WITH_RELOAD
63   Если (IsReloadActive() && GetActiveReloadType() != EActiveReloadType::Reinstancing)
65     Объявляет — UPackage* Package = FindPackage(NULL, PackageName);
66     Если (Package)
68       Записывает в ReturnClass значение FindObject<UClassClass>((UObject*)Package, Name)
69       Если (ReturnClass)
71         Если (ReturnClass->HotReloadPrivateStaticClass( InSize, InClassFlags, InClassCastFlags, InConfigName, InClassConstructor, InClassVTableHelperCtorCaller, FUObjectCppClassStaticFunctions(InCppClassStaticFunctions), InSuperClassFn(), InWithinClassFn() ))
84           Если (RegisterNativeFunc)
86             Вызывает RegisterNativeFunc()
89         Завершает вызов без значения
91       Иначе
93         Вызывает UE_LOGF(LogClass, Log, "Could not find existing class %ls in package %ls for reload, assuming new or modified class", Name, PackageName)
96     Иначе
98       Вызывает UE_LOGF(LogClass, Log, "Could not find existing package %ls for reload of class %ls, assuming a new package.", PackageName, Name)
103 Объявляет — UClassClass* NewClass = (UClassClass*)GUObjectAllocator.AllocateUObject(sizeof(UClassClass), alignof(UClassClass), true);
104 Записывает в NewClass значение ::new (NewClass) UClassClass ( EC_StaticConstructor, Name, InSize, InAlignment, InClassFlags, InClassCastFlags, InConfigName, EObjectFlags(RF_Public | RF_Standalone | RF_Transient | RF_MarkAsNative | RF_MarkAsRootSet), InClassConstructor, InClassVTableHelperCtorCaller, MoveTemp(InCppClassStaticFunctions) )
119 Вызывает check(NewClass)
120 Записывает в ReturnClass значение NewClass
121 Вызывает InPostNewFn(NewClass)
123 Вызывает InitializePrivateStaticClass( UClassClass::StaticClass, InSuperClassFn(), NewClass, InWithinClassFn(), PackageName, Name )
133 Если (RegisterNativeFunc)
135   Вызывает RegisterNativeFunc()
```

<a id="sym-1248229"></a>

## UECodeGen_Private::ConstructUEnumHelper

Source/Runtime/CoreUObject/Private/UObject/UObjectConstructInternal.h, строка 143 · function

```
UE_DISABLE_UBSAN void UECodeGen_Private::ConstructUEnumHelper(UEnum * & OutEnum,const EnumParams & Params,PostNewFn && InPostNewFn)
```

AST · строки 143–177

```
145 Объявляет — FTypeConstructFunc* OuterFunc = Params.OuterFunc;
147 Объявляет — UObject* Outer = OuterFunc ? OuterFunc(ETypeConstructPhase::Outer) : nullptr;
149 Если (OutEnum)
151   Завершает вызов без значения
154 Объявляет — UEnumClass* NewEnum = new (EC_InternalUseOnlyConstructor, Outer, UTF8_TO_TCHAR(Params.NameUTF8), Params.ObjectFlags) UEnumClass(FObjectInitializer());
155 Записывает в OutEnum значение NewEnum
156 Вызывает InPostNewFn(NewEnum, Params)
158 Объявляет — TArray<TPair<FName, int64>> EnumNames;
159 Вызывает EnumNames.Reserve(Params.NumEnumerators)
160 Цикл — for (const FEnumeratorParam* Enumerator = Params.EnumeratorParams, *EnumeratorEnd = Enumerator + Params.NumEnumerators; Enumerator != EnumeratorEnd; ++Enumerator)
162   Вызывает EnumNames.Emplace(UTF8_TO_TCHAR(Enumerator->NameUTF8), Enumerator->Value)
165 Объявляет — const UEnum::EAddMaxKeyIfMissing AddMaxKeyIfMissing = UEnum::EAddMaxKeyIfMissing::Yes;
166 Вызывает NewEnum->SetEnums(EnumNames, (UEnum::ECppForm)Params.CppForm, (UEnum::EUnderlyingType)Params.UnderlyingType, Params.EnumFlags, AddMaxKeyIfMissing)
167 Записывает в NewEnum->CppType значение UTF8_TO_TCHAR(Params.CppTypeUTF8)
169 Если (Params.DisplayNameFunc)
171   Вызывает NewEnum->SetEnumDisplayNameFn(Params.DisplayNameFunc)
174 Ветка препроцессора — #if WITH_METADATA
175   Вызывает AddMetaData(NewEnum, Params.MetaDataArray, Params.NumMetaData)
```

<a id="sym-1248230"></a>

## UECodeGen_Private::ConstructUScriptStructHelper

Source/Runtime/CoreUObject/Private/UObject/UObjectConstructInternal.h, строка 183 · function

```
UE_DISABLE_UBSAN void UECodeGen_Private::ConstructUScriptStructHelper(UScriptStruct * & OutStruct,const StructParams & Params,PostNewFn && InPostNewFn)
```

AST · строки 183–207

```
185 Объявляет — FTypeConstructFunc* OuterFunc = Params.OuterFunc;
186 Операция — UScriptStruct* (*SuperFunc)(ETypeConstructPhase) = Params.SuperFunc
187 Операция — UScriptStruct::ICppStructOps* (*StructOpsFunc)() = (UScriptStruct::ICppStructOps * (*)())Params.StructOpsFunc
189 Объявляет — UObject* Outer = OuterFunc ? OuterFunc(ETypeConstructPhase::Outer) : nullptr;
190 Объявляет — UScriptStruct* Super = SuperFunc ? SuperFunc(ETypeConstructPhase::Outer) : nullptr;
191 Объявляет — UScriptStruct::ICppStructOps* StructOps = StructOpsFunc ? StructOpsFunc() : nullptr;
193 Если (OutStruct)
195   Завершает вызов без значения
198 Объявляет — UScriptStructClass* NewStruct = new(EC_InternalUseOnlyConstructor, Outer, UTF8_TO_TCHAR(Params.NameUTF8), Params.ObjectFlags) UScriptStructClass(FObjectInitializer(), Super, StructOps, (EStructFlags)Params.StructFlags, Params.SizeOf, Params.AlignOf);
199 Записывает в OutStruct значение NewStruct
200 Вызывает InPostNewFn(NewStruct, Params)
202 Вызывает ConstructFProperties(NewStruct, Params.PropertyArray, Params.NumProperties)
203 Вызывает NewStruct->StaticLink()
204 Ветка препроцессора — #if WITH_METADATA
205   Вызывает AddMetaData(NewStruct, Params.MetaDataArray, Params.NumMetaData)
```

<a id="sym-1248231"></a>

## UECodeGen_Private::ConstructUClassHelper

Source/Runtime/CoreUObject/Private/UObject/UObjectConstructInternal.h, строка 213 · function

```
UE_DISABLE_UBSAN void UECodeGen_Private::ConstructUClassHelper(UClass * & OutClass,const ClassParams & Params,PostNewFn && InPostNewFn)
```

AST · строки 213–283

```
215 Если (OutClass && (OutClass->ClassFlags & CLASS_Constructed))
217   Завершает вызов без значения
220 Цикл — for (FTypeConstructFunc* const* SingletonFunc = Params.DependencySingletonFuncArray, *const* SingletonFuncEnd = SingletonFunc + Params.NumDependencySingletons; SingletonFunc != SingletonFuncEnd; ++SingletonFunc)
222   Вызывает (*SingletonFunc)(ETypeConstructPhase::Outer)
225 Объявляет — UClass* NewClass = Params.ClassNoRegisterFunc(ETypeConstructPhase::Inner);
226 Записывает в OutClass значение NewClass
228 Если (NewClass->ClassFlags & CLASS_Constructed)
230   Завершает вызов без значения
233 Вызывает InPostNewFn(Cast<UClassClass>(NewClass), Params)
235 Вызывает UObjectForceRegistration(NewClass)
237 Объявляет — UClass* SuperClass = NewClass->GetSuperClass();
238 Если (SuperClass)
240   Обновляет NewClass->ClassFlags операцией |= с (SuperClass->ClassFlags & CLASS_Inherit)
243 Обновляет NewClass->ClassFlags операцией |= с (EClassFlags)(Params.ClassFlags | CLASS_Constructed)
246 Если ((NewClass->ClassFlags & CLASS_Intrinsic) != CLASS_Intrinsic)
248   Вызывает check((NewClass->ClassFlags & CLASS_TokenStreamAssembled) != CLASS_TokenStreamAssembled)
249   Вызывает NewClass->ReferenceSchema.Reset()
251 Вызывает NewClass->CreateLinkAndAddChildFunctionsToMap(Params.FunctionLinkArray, Params.NumFunctions)
253 Вызывает ConstructFProperties(NewClass, Params.PropertyArray, Params.NumProperties)
255 Вызывает UE::CoreUObject::Private::ConstructUClassPartials(*NewClass)
257 Если (Params.ClassConfigNameUTF8)
259   Записывает в NewClass->ClassConfigName значение FName(UTF8_TO_TCHAR(Params.ClassConfigNameUTF8))
262 Вызывает NewClass->SetCppTypeInfoStatic(Params.CppClassInfo)
264 Если (int32 NumImplementedInterfaces = Params.NumImplementedInterfaces)
266   Вызывает NewClass->Interfaces.Reserve(NumImplementedInterfaces)
267   Цикл — for (const FImplementedInterfaceParams* ImplementedInterface = Params.ImplementedInterfaceArray, *ImplementedInterfaceEnd = ImplementedInterface + NumImplementedInterfaces; ImplementedInterface != ImplementedInterfaceEnd; ++ImplementedInterface)
269     Операция — UClass* (*ClassFunc)(ETypeConstructPhase) = ImplementedInterface->ClassFunc
270     Объявляет — UClass* InterfaceClass = ClassFunc ? ClassFunc(ETypeConstructPhase::Outer) : nullptr;
272     Вызывает NewClass->Interfaces.Emplace(InterfaceClass, ImplementedInterface->Offset, ImplementedInterface->bImplementedByK2)
276 Ветка препроцессора — #if WITH_METADATA
277   Вызывает AddMetaData(NewClass, Params.MetaDataArray, Params.NumMetaData)
280 Вызывает NewClass->StaticLink()
282 Вызывает NewClass->SetSparseClassDataStruct(NewClass->GetSparseClassDataArchetypeStruct())
```

<a id="sym-1248232"></a>

## UECodeGen_Private::ConstructUFunctionHelper

Source/Runtime/CoreUObject/Private/UObject/UObjectConstructInternal.h, строка 289 · function

```
UE_DISABLE_UBSAN void UECodeGen_Private::ConstructUFunctionHelper(UFunction * & InOutFunction,const FunctionParams & Params,UFunction ** InSingletonPtr,NewFn && InNewFn)
```

AST · строки 289–343

```
291 Объявляет — FTypeConstructFunc* OuterFunc = Params.OuterFunc;
292 Операция — UFunction* (*SuperFunc)(ETypeConstructPhase) = Params.SuperFunc
294 Объявляет — UObject* Outer = OuterFunc ? OuterFunc(ETypeConstructPhase::Outer) : nullptr;
295 Объявляет — UFunction* Super = SuperFunc ? SuperFunc(ETypeConstructPhase::Outer) : nullptr;
297 Если (InOutFunction)
299   Завершает вызов без значения
302 Объявляет — FName FuncName(UTF8_TO_TCHAR(Params.NameUTF8));
304 Ветка препроцессора — #if WITH_LIVE_CODING
309   Объявляет — UField* PrevFunctionNextField = nullptr;
310   Объявляет — UFunction* PrevFunction = nullptr;
311   Если (UObject* PrevObject = StaticFindObjectFastInternal( /*Class=*/ nullptr, Outer, FuncName, EFindObjectFlags::ExactClass))
313     Записывает в PrevFunction значение Cast<UFunction>(PrevObject)
314     Если (PrevFunction != nullptr)
316       Записывает в PrevFunctionNextField значение PrevFunction->Next
321 Объявляет — UFunction* NewFunction = InNewFn(Outer, Super, FuncName, Params);
322 Вызывает check(NewFunction)
323 Записывает в InOutFunction значение NewFunction
325 Ветка препроцессора — #if WITH_LIVE_CODING
326   Записывает в NewFunction->SingletonPtr значение InSingletonPtr
327   Если (NewFunction == PrevFunction)
329     Записывает в NewFunction->Next значение PrevFunctionNextField
333 Ветка препроцессора — #if WITH_METADATA
334   Вызывает AddMetaData(NewFunction, Params.MetaDataArray, Params.NumMetaData)
336 Записывает в NewFunction->RPCId значение Params.RPCId
337 Записывает в NewFunction->RPCResponseId значение Params.RPCResponseId
339 Вызывает ConstructFProperties(NewFunction, Params.PropertyArray, Params.NumProperties)
341 Вызывает NewFunction->Bind()
342 Вызывает NewFunction->StaticLink()
```

<a id="sym-1248233"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 101 · prototype

```
DEFINE_LOG_CATEGORY(LogUObjectGlobals)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1248234"></a>

## EndLoad

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 133 · prototype

```
void EndLoad(FUObjectSerializeContext * LoadContext,TArray<UPackage * > * OutLoadedPackages)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248321)

<a id="sym-1248235"></a>

## GetAllowNativeComponentClassOverrides

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 135 · function

```
bool GetAllowNativeComponentClassOverrides()
```

AST · строки 135–144

```
137 Объявляет — static const bool bAllowNativeComponentClassOverrides = []() { bool bAllow; GConfig->GetBool(TEXT("Kismet"), TEXT("bAllowNativeComponentClassOverrides"), bAllow, GEngineIni); return bAllow; }();
143 Возвращает bAllowNativeComponentClassOverrides
```

<a id="sym-1248236"></a>

## GetAllowNativeComponentClassOverrides::__anon2974fa420102

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 138 · function

```
GetAllowNativeComponentClassOverrides::__anon2974fa420102()
```

Лямбда AST · строки 138–142

```
137 Захват лямбды — []
139 Объявляет — bool bAllow;
140 Вызывает GConfig->GetBool(TEXT("Kismet"), TEXT("bAllowNativeComponentClassOverrides"), bAllow, GEngineIni)
141 Возвращает bAllow
```

<a id="sym-1248237"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 145 · prototype

```
DEFINE_STAT(STAT_InitProperties)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248238"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 146 · prototype

```
DEFINE_STAT(STAT_ConstructObject)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248239"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 147 · prototype

```
DEFINE_STAT(STAT_AllocateObject)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248240"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 148 · prototype

```
DEFINE_STAT(STAT_PostConstructInitializeProperties)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248241"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 149 · prototype

```
DEFINE_STAT(STAT_LoadConfig)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248242"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 150 · prototype

```
DEFINE_STAT(STAT_LoadObject)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248243"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 151 · prototype

```
DEFINE_STAT(STAT_FindObject)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248244"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 152 · prototype

```
DEFINE_STAT(STAT_FindObjectFast)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248245"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 153 · prototype

```
DEFINE_STAT(STAT_NameTableEntries)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248246"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 154 · prototype

```
DEFINE_STAT(STAT_NameTableAnsiEntries)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248247"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 155 · prototype

```
DEFINE_STAT(STAT_NameTableWideEntries)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248248"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 156 · prototype

```
DEFINE_STAT(STAT_NameTableMemorySize)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248249"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 157 · prototype

```
DEFINE_STAT(STAT_DestroyObject)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248250"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 163 · prototype

```
CSV_DEFINE_CATEGORY(UObject,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1248251"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 165 · prototype

```
LLM_DEFINE_TAG(UObject_StaticConstructObjectInternal)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1248252"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 166 · prototype

```
LLM_DEFINE_TAG(UObject_StaticAllocateObject)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1248253"></a>

## LoadPackageStats::__anon2974fa420202

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 175 · function

```
LoadPackageStats::__anon2974fa420202(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — []
176 Вызывает AddStat(TEXT("Package.Load"), FCookStatsManager::CreateKeyValueArray( TEXT("LoadPackageTimeSec"), LoadPackageTimeSec))
```

<a id="sym-1248254"></a>

## FCoreUObjectDelegates::RegisterHotfixableAssetClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 231 · function

```
void FCoreUObjectDelegates::RegisterHotfixableAssetClass(UClass * Class)
```

AST · строки 231–240

```
233 Объявляет — FWriteScopeLock Lock(HotfixableAssetClassesLock);
234 Объявляет — uint32& RefCount = HotfixableAssetClasses.FindOrAdd(Class);
235 Если (RefCount == 0)
237   Вызывает HotfixableAssetClassCount.fetch_add(1, std::memory_order_release)
239 Операция — ++RefCount
```

<a id="sym-1248255"></a>

## FCoreUObjectDelegates::UnregisterHotfixableAssetClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 242 · function

```
void FCoreUObjectDelegates::UnregisterHotfixableAssetClass(UClass * Class)
```

AST · строки 242–257

```
244 Объявляет — FWriteScopeLock Lock(HotfixableAssetClassesLock);
245 Если (uint32* RefPtr = HotfixableAssetClasses.Find(Class))
247   Если (*RefPtr <= 1)
249     Вызывает HotfixableAssetClasses.Remove(Class)
250     Вызывает HotfixableAssetClassCount.fetch_sub(1, std::memory_order_release)
252   Иначе
254     Операция — --*RefPtr
```

<a id="sym-1248256"></a>

## FCoreUObjectDelegates::IsHotfixableAssetClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 259 · function

```
bool FCoreUObjectDelegates::IsHotfixableAssetClass(UClass * Class)
```

AST · строки 259–268

```
261 Если (HotfixableAssetClassCount.load(std::memory_order_acquire) == 0)
263   Возвращает false
266 Объявляет — FReadScopeLock Lock(HotfixableAssetClassesLock);
267 Возвращает HotfixableAssetClasses.Contains(Class)
```

<a id="sym-1248257"></a>

## FCoreUObjectDelegates::GetPreGarbageCollectDelegate

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 270 · function

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetPreGarbageCollectDelegate()
```

Границы Ctags · строки 270–274

```
272 Объявляет — static FSimpleMulticastDelegate Delegate;
273 Возвращает Delegate
```

<a id="sym-1248258"></a>

## FCoreUObjectDelegates::GetGarbageCollectStartedDelegate

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 276 · function

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetGarbageCollectStartedDelegate()
```

Границы Ctags · строки 276–280

```
278 Объявляет — static FSimpleMulticastDelegate Delegate;
279 Возвращает Delegate
```

<a id="sym-1248259"></a>

## FCoreUObjectDelegates::GetPostGarbageCollect

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 282 · function

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetPostGarbageCollect()
```

Границы Ctags · строки 282–286

```
284 Объявляет — static FSimpleMulticastDelegate Delegate;
285 Возвращает Delegate
```

<a id="sym-1248260"></a>

## FCoreUObjectDelegates::GetPostPurgeGarbageDelegate

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 288 · function

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetPostPurgeGarbageDelegate()
```

Границы Ctags · строки 288–292

```
290 Объявляет — static FSimpleMulticastDelegate Delegate;
291 Возвращает Delegate
```

<a id="sym-1248261"></a>

## FCoreUObjectDelegates::GetGarbageCollectReportGarbageReferencers

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 295 · function

```
FCoreUObjectDelegates::FOnReportGarbageReferencers & FCoreUObjectDelegates::GetGarbageCollectReportGarbageReferencers()
```

Границы Ctags · строки 295–299

```
297 Объявляет — static FCoreUObjectDelegates::FOnReportGarbageReferencers Delegate;
298 Возвращает Delegate
```

<a id="sym-1248262"></a>

## FCoreUObjectInternalDelegates::GetOnLeakedPackageRenameDelegate

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 302 · function

```
FCoreUObjectInternalDelegates::FPackageRename & FCoreUObjectInternalDelegates::GetOnLeakedPackageRenameDelegate()
```

Границы Ctags · строки 302–306

```
304 Объявляет — static FPackageRename Delegate;
305 Возвращает Delegate
```

<a id="sym-1248263"></a>

## TrashObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 308 · function

```
void TrashObject(TNotNull<UObject * const> Object)
```

AST · строки 308–332

```
314 Объявляет — const bool bIsBeingLoaded = Object->HasAnyFlags(EObjectFlags::RF_WillBeLoaded) || Object->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading);
317 Если (ensure(!bIsBeingLoaded))
319   Объявляет — const bool bIsAPackage = Object->IsA<UPackage>();
321   Объявляет — const FName BaseName = bIsAPackage ? NAME_TrashedPackage : NAME_None;
323   Объявляет — const FName NewName = MakeUniqueObjectName(Object->GetOuter(), Object->GetClass(), BaseName);
324   Вызывает Object->Rename(*NewName.ToString(), nullptr, REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
326   Если (bIsAPackage)
329     Вызывает Object->SetFlags(RF_Transient)
```

<a id="sym-1248264"></a>

## ShouldReportProgress

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 352 · function

```
bool ShouldReportProgress()
```

AST · строки 352–355

```
354 Возвращает GIsEditor && IsInGameThread() && !IsRunningCommandlet() && !IsAsyncLoading()
```

<a id="sym-1248265"></a>

## ShouldCreateThrottledSlowTask

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 357 · function

```
bool ShouldCreateThrottledSlowTask()
```

Возвращает результат ShouldReportProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает ShouldReportProgress()
```

<a id="sym-1248266"></a>

## __anon2974fa420311::StaticFindObjectWithChangedLegacyPath

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 384 · function

```
UObject * __anon2974fa420311::StaticFindObjectWithChangedLegacyPath(UClass * ObjectClass,UObject * ObjectPackage,FName ObjectName,EFindObjectFlags Flags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 384–437

```
386 Объявляет — UObject* MatchingObject = nullptr;
391 Если (!FPlatformProperties::RequiresCookedData() && // Cooked platforms will have all paths resolved. ObjectPackage != nullptr && ObjectPackage->IsA<UClass>())
395   Объявляет — bool bHasDelegateSignaturePostfix = ObjectName.ToString().EndsWith(HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX);
397   Объявляет — bool bExactPathChangedClass = ObjectClass == UEnum::StaticClass() // Enums || ObjectClass == UScriptStruct::StaticClass() || ObjectClass == UStruct::StaticClass() // Structs || (ObjectClass == UFunction::StaticClass() && bHasDelegateSignaturePostfix);
401   Объявляет — bool bSubclassOfPathChangedClass = !bExactPathChangedClass && !(Flags & EFindObjectFlags::ExactClass) && (ObjectClass == nullptr // Any class || UEnum::StaticClass()->IsChildOf(ObjectClass) // Enums || UScriptStruct::StaticClass()->IsChildOf(ObjectClass) || UStruct::StaticClass()->IsChildOf(ObjectClass) // Structs || (UFunction::StaticClass()->IsChildOf(ObjectClass) && bHasDelegateSignaturePostfix));
407   Если (!bExactPathChangedClass && !bSubclassOfPathChangedClass)
409     Возвращает nullptr
412   Записывает в MatchingObject значение StaticFindObject(ObjectClass, ObjectPackage->GetOutermost(), *ObjectName.ToString(), Flags)
414   Если (MatchingObject)
416     Если (MatchingObject->HasAnyInternalFlags(ExclusiveInternalFlags))
418       Возвращает nullptr
421     Если (bSubclassOfPathChangedClass)
424       Объявляет — UClass* MatchingObjectClass = MatchingObject->GetClass();
425       Если (!(MatchingObjectClass == UEnum::StaticClass() // Enums || MatchingObjectClass == UScriptStruct::StaticClass() || MatchingObjectClass == UStruct::StaticClass() // Structs || (MatchingObjectClass == UFunction::StaticClass() && bHasDelegateSignaturePostfix)) // Delegates )
430         Возвращает nullptr
436 Возвращает MatchingObject
```

<a id="sym-1248267"></a>

## LexToString

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 440 · function

```
FString LexToString(EObjectFlags Flags)
```

AST · строки 440–493

```
442 Если (Flags == RF_NoFlags)
444   Возвращает TEXT("None")
447 Объявляет — static const TCHAR* Names[] = { TEXT("Public"), TEXT("Standalone"), TEXT("MarkAsNative"), TEXT("Transactional"), TEXT("ClassDefaultObject"), TEXT("ArchetypeObject"), TEXT("Transient"), TEXT("MarkAsRootSet"), TEXT("TagGarbageTemp"), TEXT("NeedInitialization"), TEXT("NeedLoad"), TEXT("KeepForCooker"), TEXT("NeedPostLoad"), TEXT("NeedPostLoadSubobjects"), TEXT("NewerVersionExists"), TEXT("BeginDestroyed"), TEXT("FinishDestroyed"), TEXT("BeingRegenerated"), TEXT("DefaultSubObject"), TEXT("WasLoaded"), TEXT("TextExportTransient"), TEXT("LoadCompleted"), TEXT("InheritableComponentTemplate"), TEXT("DuplicateTransient"), TEXT("StrongRefOnFrame"), TEXT("NonPIEDuplicateTransient"), TEXT("Dynamic"), TEXT("WillBeLoaded"), TEXT("HasExternalPackage"), TEXT("MigratingAsset"), TEXT("Garbage"), TEXT("AllocatedInSharedPage"), };
482 Объявляет — TStringBuilder<1024> Builder;
483 Перебор — for (EObjectFlags Flag : MakeFlagsRange(Flags))
485   Объявляет — int32 Index = FMath::FloorLog2((uint32)Flag);
486   Если (Builder.Len() > 0)
488     Операция — Builder << TEXT(" | ")
490   Операция — Builder << Names[Index]
492 Возвращает Builder.ToString()
```

<a id="sym-1248268"></a>

## FPerClassNumberSuffixAnnotation::IsDefault

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 500 · function

```
bool FPerClassNumberSuffixAnnotation::IsDefault()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 500–503

```
502 Возвращает false
```

<a id="sym-1248269"></a>

## UpdateSuffixForNextNewObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 513 · function

```
int32 UpdateSuffixForNextNewObject(UObject * Parent,FName BaseName,TFunctionRef<void (int32 &)> IndexMutator)
```

AST · строки 513–523

```
515 Объявляет — static FCriticalSection PerClassNumberSuffixAnnotationMutex;
516 Объявляет — static FUObjectAnnotationDense<FPerClassNumberSuffixAnnotation, true> PerClassNumberSuffixAnnotation;
518 Объявляет — FScopeLock Lock(&PerClassNumberSuffixAnnotationMutex);
519 Объявляет — FPerClassNumberSuffixAnnotation& Annotation = PerClassNumberSuffixAnnotation.GetAnnotationRef(Parent);
520 Объявляет — int32& Result = Annotation.Suffixes.FindOrAdd(BaseName);
521 Вызывает IndexMutator(Result)
522 Возвращает Result
```

<a id="sym-1248270"></a>

## UpdateSuffixForNextNewObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 525 · function

```
int32 UpdateSuffixForNextNewObject(UObject * Parent,const UClass * Class,TFunctionRef<void (int32 &)> IndexMutator)
```

AST · строки 525–528

```
527 Возвращает UpdateSuffixForNextNewObject(Parent, *Class->GetPathName(), IndexMutator)
```

<a id="sym-1248271"></a>

## StaticFindObjectFast

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 533 · function

```
UObject * StaticFindObjectFast(UClass * ObjectClass,UObject * ObjectPackage,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExclusiveFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 533–548

```
535 Вызывает UE_CLOGF(UE::IsSavingPackage(nullptr), LogUObjectGlobals, Fatal, "Illegal call to StaticFindObjectFast() while serializing object data!")
536 Вызывает UE_CLOGF(IsGarbageCollectingAndLockingUObjectHashTables(), LogUObjectGlobals, Fatal, "Illegal call to StaticFindObjectFast() while garbage collecting!")
539 Обновляет ExclusiveInternalFlags операцией |= с UE::GetAsyncLoadingInternalFlagsExclusion()
540 Объявляет — UObject* FoundObject = StaticFindObjectFastInternal(ObjectClass, ObjectPackage, ObjectName, Flags, ExclusiveFlags, ExclusiveInternalFlags);
542 Если (!FoundObject)
544   Записывает в FoundObject значение StaticFindObjectWithChangedLegacyPath(ObjectClass, ObjectPackage, ObjectName, Flags, ExclusiveInternalFlags)
547 Возвращает FoundObject
```

<a id="sym-1248272"></a>

## StaticFindObjectFastSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 550 · function

```
UObject * StaticFindObjectFastSafe(UClass * ObjectClass,UObject * ObjectPackage,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExclusiveFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 550–566

```
552 Объявляет — UObject* FoundObject = nullptr;
554 Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
557   Обновляет ExclusiveInternalFlags операцией |= с UE::GetAsyncLoadingInternalFlagsExclusion()
557   Операция — ;
558   Записывает в FoundObject значение StaticFindObjectFastInternal(ObjectClass, ObjectPackage, ObjectName, Flags, ExclusiveFlags, ExclusiveInternalFlags)
559   Если (!FoundObject)
561     Записывает в FoundObject значение StaticFindObjectWithChangedLegacyPath(ObjectClass, ObjectPackage, ObjectName, Flags, ExclusiveInternalFlags)
565 Возвращает FoundObject
```

<a id="sym-1248273"></a>

## ConstructorHelpers_StripObjectClass2

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 569 · prototype

```
void ConstructorHelpers_StripObjectClass2(FStringBuilderBase & PathName,bool bAssertOnBadPath=false)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248420)

Комментарий исходника

```
TODO: Should these appear in public API?
```

<a id="sym-1248274"></a>

## ResolveName2

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 570 · prototype

```
bool ResolveName2(UObject * & InPackage,FStringBuilderBase & InOutName,bool Create,bool Throw,uint32 LoadFlags=LOAD_None,const FLinkerInstancingContext * InstancingContext=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248299)

<a id="sym-1248275"></a>

## LoadObjectWhenImportingT3D

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 574 · function

```
UObject * LoadObjectWhenImportingT3D(UClass * ObjectClass,FStringView OrigInName)
```

AST · строки 574–590

```
576 Объявляет — UObject* MatchingObject = nullptr;
577 Объявляет — static bool s_bCurrentlyLoading = false;
578 Если (s_bCurrentlyLoading == false)
580   Если (OrigInName.Contains(TEXT("."), ESearchCase::CaseSensitive) && !OrigInName.Contains(TEXT("'"), ESearchCase::CaseSensitive) && !OrigInName.Contains(TEXT(":"), ESearchCase::CaseSensitive))
584     Записывает в s_bCurrentlyLoading значение true
585     Записывает в MatchingObject значение StaticLoadObject(ObjectClass, nullptr, OrigInName, nullptr, LOAD_NoWarn, nullptr)
586     Записывает в s_bCurrentlyLoading значение false
589 Возвращает MatchingObject
```

<a id="sym-1248276"></a>

## StaticFindObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 596 · function

```
UObject * StaticFindObject(UClass * ObjectClass,UObject * InObjectPackage,FStringView OrigInName,EFindObjectFlags Flags)
```

AST с фрагментами · строки 596–630

```
598 Вызывает INC_DWORD_STAT(STAT_FindObject)
601 Объявляет — UObject* ObjectPackage = InObjectPackage;
603 Объявляет — UObject* MatchingObject = nullptr;
604 Ветка препроцессора — #if WITH_EDITOR
606   Если ((GIsEditor == true) && (GIsImportingT3D == true))
608     Записывает в MatchingObject значение LoadObjectWhenImportingT3D(ObjectClass, OrigInName)
609     Если (MatchingObject)
611       Возвращает MatchingObject
616 Объявляет — TStringBuilder<512> InName;
617 Записывает в InName значение OrigInName
620 Если (!ResolveName2(ObjectPackage, InName, false, false))
622   Возвращает nullptr
625 Объявляет — FName ObjectName(InName.ToView(), FNAME_Add);
627 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return StaticFindObjectFast(ObjectClass, ObjectPackage, ObjectName, Flags);
629 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1248277"></a>

## StaticFindObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 635 · function

```
UObject * StaticFindObject(UClass * Class,FTopLevelAssetPath ObjectPath,EFindObjectFlags Flags)
```

AST · строки 635–647

```
637 Объявляет — UObject* Result = nullptr;
638 Если (!ObjectPath.IsNull())
640   Объявляет — UObject* Package = StaticFindObjectFast(UPackage::StaticClass(), nullptr, ObjectPath.GetPackageName());
641   Если (Package)
643     Записывает в Result значение StaticFindObjectFast(Class, Package, ObjectPath.GetAssetName(), Flags)
646 Возвращает Result
```

<a id="sym-1248278"></a>

## StaticFindObjectSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 649 · function

```
UObject * StaticFindObjectSafe(UClass * Class,FTopLevelAssetPath ObjectPath,EFindObjectFlags Flags)
```

AST · строки 649–660

```
651 Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
653   Объявляет — FGCScopeGuard GCGuard;
654   Возвращает StaticFindObject(Class, ObjectPath, Flags)
656 Иначе
658   Возвращает nullptr
```

<a id="sym-1248279"></a>

## StaticFindObjectChecked

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 665 · function

```
UObject * StaticFindObjectChecked(UClass * ObjectClass,UObject * ObjectParent,FStringView InName,EFindObjectFlags Flags)
```

AST · строки 665–675

```
667 Объявляет — UObject* Result = StaticFindObject( ObjectClass, ObjectParent, InName, Flags );
668 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
669   Если ( !Result )
671     Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "Failed to find object '%ls %ls.%.*ls'", *ObjectClass->GetName(), ObjectParent ? *ObjectParent->GetName() : TEXT("None"), InName.Len(), InName.GetData())
674 Возвращает Result
```

<a id="sym-1248280"></a>

## StaticFindObjectSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 680 · function

```
UObject * StaticFindObjectSafe(UClass * ObjectClass,UObject * ObjectParent,FStringView InName,EFindObjectFlags Flags)
```

AST · строки 680–691

```
682 Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
684   Объявляет — FGCScopeGuard GCGuard;
685   Возвращает StaticFindObject( ObjectClass, ObjectParent, InName, Flags )
687 Иначе
689   Возвращает nullptr
```

<a id="sym-1248281"></a>

## StaticFindAllObjectsFast

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 693 · function

```
bool StaticFindAllObjectsFast(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExclusiveFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 693–700

```
695 Вызывает UE_CLOGF(UE::IsSavingPackage(nullptr) || IsGarbageCollectingAndLockingUObjectHashTables(), LogUObjectGlobals, Fatal, "Illegal call to StaticFindAllObjectsFast() while serializing object data or garbage collecting!")
698 Обновляет ExclusiveInternalFlags операцией |= с UE::GetAsyncLoadingInternalFlagsExclusion()
699 Возвращает StaticFindAllObjectsFastInternal(OutFoundObjects, ObjectClass, ObjectName, Flags, ExclusiveFlags, ExclusiveInternalFlags)
```

<a id="sym-1248282"></a>

## StaticFindAllObjectsFastSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 702 · function

```
bool StaticFindAllObjectsFastSafe(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExclusiveFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 702–712

```
704 Объявляет — bool bFoundObjects = false;
705 Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
708   Обновляет ExclusiveInternalFlags операцией |= с UE::GetAsyncLoadingInternalFlagsExclusion()
709   Записывает в bFoundObjects значение StaticFindAllObjectsFastInternal(OutFoundObjects, ObjectClass, ObjectName, Flags, ExclusiveFlags, ExclusiveInternalFlags)
711 Возвращает bFoundObjects
```

<a id="sym-1248283"></a>

## StaticFindAllObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 714 · function

```
bool StaticFindAllObjects(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,const TCHAR * OrigInName,EFindObjectFlags Flags)
```

AST · строки 714–741

```
716 Вызывает INC_DWORD_STAT(STAT_FindObject)
718 Вызывает UE_CLOGF(UE::IsSavingPackage(nullptr), LogUObjectGlobals, Fatal, "Illegal call to StaticFindAllObjects() while serializing object data!")
719 Вызывает UE_CLOGF(IsGarbageCollectingAndLockingUObjectHashTables(), LogUObjectGlobals, Fatal, "Illegal call to StaticFindAllObjects() while collecting garbage!")
721 Ветка препроцессора — #if WITH_EDITOR
723   Если ((GIsEditor == true) && (GIsImportingT3D == true))
725     Объявляет — UObject* MatchingObject = LoadObjectWhenImportingT3D(ObjectClass, OrigInName);
726     Если (MatchingObject != nullptr)
728       Вызывает OutFoundObjects.Add(MatchingObject)
729       Возвращает true
735 Объявляет — TStringBuilder<512> InName;
736 Записывает в InName значение OrigInName
737 Вызывает ConstructorHelpers_StripObjectClass2(InName)
738 Объявляет — FName ObjectName(InName.ToView(), FNAME_Add);
740 Возвращает StaticFindAllObjectsFast(OutFoundObjects, ObjectClass, ObjectName, Flags)
```

<a id="sym-1248284"></a>

## StaticFindAllObjectsSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 743 · function

```
bool StaticFindAllObjectsSafe(TArray<UObject * > & OutFoundObjects,UClass * ObjectClass,const TCHAR * OrigInName,EFindObjectFlags Flags)
```

AST · строки 743–751

```
745 Объявляет — bool bFoundObjects = false;
746 Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
748   Записывает в bFoundObjects значение StaticFindAllObjects(OutFoundObjects, ObjectClass, OrigInName, Flags)
750 Возвращает bFoundObjects
```

<a id="sym-1248285"></a>

## StaticFindFirstObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 753 · function

```
UObject * StaticFindFirstObject(UClass * Class,FStringView Name,EFindFirstObjectOptions Options,ELogVerbosity::Type AmbiguousMessageVerbosity,const TCHAR * InCurrentOperation)
```

AST · строки 753–861

```
755 Объявляет — UObject* Result = nullptr;
756 Объявляет — FName ObjectName;
757 Если (UE::String::FindFirstChar(Name, TCHAR('\'')) == INDEX_NONE)
760   Записывает в ObjectName значение FName(Name, FNAME_Add)
762 Иначе
764   Объявляет — TStringBuilder<512> InName;
765   Записывает в InName значение Name
766   Вызывает ConstructorHelpers_StripObjectClass2(InName)
767   Записывает в ObjectName значение FName(InName.ToView(), FNAME_Add)
770 Объявляет — EFindObjectFlags FindObjectFlags = !!(Options & EFindFirstObjectOptions::ExactClass) ? EFindObjectFlags::ExactClass : EFindObjectFlags::None;
771 Если (AmbiguousMessageVerbosity == ELogVerbosity::NoLogging && !(Options & (EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous)))
773   Записывает в Result значение StaticFindFirstObjectFastInternal(Class, ObjectName, FindObjectFlags)
775 Иначе
777   Объявляет — TArray<UObject*> FoundObjects;
778   Если (StaticFindAllObjectsFast(FoundObjects, Class, ObjectName, FindObjectFlags))
780     Если (FoundObjects.Num() > 1)
782       Если (!!(Options & EFindFirstObjectOptions::NativeFirst))
785         Перебор — for (UObject* FoundObject : FoundObjects)
787           Если (FoundObject)
789             Если (FoundObject->IsA<UField>())
792               Если (FoundObject->GetOutermost()->HasAnyPackageFlags(PKG_CompiledIn))
794                 Записывает в Result значение FoundObject
795                 Выходит из ближайшего цикла или switch — break;
798             Иначе
798               Если (!Result && FoundObject->GetClass()->GetOutermost()->HasAnyPackageFlags(PKG_CompiledIn))
800                 Записывает в Result значение FoundObject
806       Если (!Result)
808         Записывает в Result значение FoundObjects[0]
811       Если (AmbiguousMessageVerbosity != ELogVerbosity::NoLogging || !!(Options & EFindFirstObjectOptions::EnsureIfAmbiguous))
813         Объявляет — TStringBuilder<256> Message;
814         Вызывает Message.Append(TEXT("StaticFindFirstObject: Ambiguous object name "))
815         Вызывает Message.Append(Name)
816         Если (InCurrentOperation)
818           Вызывает Message.Append(TEXT(" while "))
819           Вызывает Message.Append(InCurrentOperation)
821         Вызывает Message.Append(TEXT(", will return "))
822         Вызывает Message.Append(Result->GetPathName())
823         Вызывает Message.Append(TEXT(" but could also be: "))
824         Объявляет — const int32 MaxObjectsToPrint = 1;
825         Объявляет — int32 PrintedObjects = 0;
826         Цикл — for (int32 ObjectIndex = 0; ObjectIndex < FoundObjects.Num() && PrintedObjects < MaxObjectsToPrint; ++ObjectIndex)
828           Если (FoundObjects[ObjectIndex] != Result)
830             Если (PrintedObjects > 0)
832               Вызывает Message.Append(TEXT(", "))
834             Вызывает Message.Append(FoundObjects[ObjectIndex]->GetPathName())
835             Операция — PrintedObjects++
838         Если (FoundObjects.Num() > (MaxObjectsToPrint + 1))
840           Вызывает Message.Appendf(TEXT(" or %d other object(s)"), FoundObjects.Num() - (MaxObjectsToPrint + 1))
842         Если (AmbiguousMessageVerbosity == ELogVerbosity::Fatal)
844           Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "%ls", Message.ToString())
846         Иначе
846           Если (AmbiguousMessageVerbosity != ELogVerbosity::NoLogging)
848             Вызывает GLog->CategorizedLogf(TEXT("LogUObjectGlobals"), AmbiguousMessageVerbosity, TEXT("%s"), Message.ToString())
851         Вызывает ensureAlwaysMsgf(!(Options & EFindFirstObjectOptions::EnsureIfAmbiguous), TEXT("%s"), Message.ToString())
854     Иначе
856       Записывает в Result значение FoundObjects[0]
860 Возвращает Result
```

<a id="sym-1248286"></a>

## StaticFindFirstObjectSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 863 · function

```
UObject * StaticFindFirstObjectSafe(UClass * Class,FStringView Name,EFindFirstObjectOptions Options,ELogVerbosity::Type AmbiguousMessageVerbosity,const TCHAR * InCurrentOperation)
```

AST · строки 863–871

```
865 Объявляет — UObject* Result = nullptr;
866 Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
868   Записывает в Result значение StaticFindFirstObject(Class, Name, Options, AmbiguousMessageVerbosity, InCurrentOperation)
870 Возвращает Result
```

<a id="sym-1248287"></a>

## GlobalSetProperty

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 876 · function

```
void GlobalSetProperty(const TCHAR * Value,UClass * Class,FProperty * Property,bool bNotifyObjectOfChange)
```

AST · строки 876–915

```
878 Если ( Property != NULL && Class != NULL )
881   Цикл — for( FThreadSafeObjectIterator It; It; ++It )
883     Объявляет — UObject* Object = *It;
884     Если ( Object->IsA(Class) && IsValidChecked(Object) )
887       Если ( !GIsPlayInEditorWorld || Object->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor) )
889         Ветка препроцессора — #if WITH_EDITOR
890           Если ( !Object->HasAnyFlags(RF_ClassDefaultObject) && bNotifyObjectOfChange )
892             Вызывает Object->PreEditChange(Property)
895         Вызывает Property->ImportText_InContainer(Value, Object, Object, 0)
896         Ветка препроцессора — #if WITH_EDITOR
897           Если ( !Object->HasAnyFlags(RF_ClassDefaultObject) && bNotifyObjectOfChange )
899             Объявляет — FPropertyChangedEvent PropertyEvent(Property);
900             Вызывает Object->PostEditChangeProperty(PropertyEvent)
907   Если (FPlatformProperties::HasEditorOnlyData())
910     Объявляет — UObject* DefaultObject = Class->GetDefaultObject();
911     Вызывает check(DefaultObject != NULL)
912     Вызывает DefaultObject->SaveConfig()
```

<a id="sym-1248288"></a>

## StaticTick

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 923 · function

```
void StaticTick(float DeltaTime,bool bUseFullTimeLimit,float AsyncLoadingTime)
```

AST · строки 923–976

```
925 Вызывает check(!IsLoading())
928 Вызывает ProcessAsyncLoading(true, bUseFullTimeLimit, AsyncLoadingTime)
931 Объявляет — extern int32 GNativeDuplicate;
932 Если ( GNativeDuplicate )
934   Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "Duplicate native registered: %i", GNativeDuplicate )
937 Ветка препроцессора — #if STATS
939   Объявляет — int32 NameTableAnsiEntries = FName::GetNumAnsiNames();
940   Объявляет — int32 NameTableWideEntries = FName::GetNumWideNames();
941   Объявляет — int32 NameTableEntries = NameTableAnsiEntries + NameTableWideEntries;
942   Объявляет — int64 NameTableMemorySize = FName::GetNameTableMemorySize();
943   Вызывает SET_DWORD_STAT( STAT_NameTableEntries, NameTableEntries )
944   Вызывает SET_DWORD_STAT( STAT_NameTableAnsiEntries, NameTableAnsiEntries )
945   Вызывает SET_DWORD_STAT( STAT_NameTableWideEntries, NameTableWideEntries)
946   Вызывает SET_MEMORY_STAT( STAT_NameTableMemorySize, NameTableMemorySize )
948   Ветка препроцессора — #if 0 // can't read stats with the new stats system
950     Объявляет — static uint32 PreviousReadSize = 0;
951     Объявляет — static uint32 PrevioudReadCount = 0;
952     Объявляет — static float PreviousReadTime = 0;
953     Объявляет — float ReadTime = GStatManager.GetStatValueFLOAT( STAT_AsyncIO_PlatformReadTime );
954     Объявляет — uint32 ReadSize = GStatManager.GetStatValueDWORD( STAT_AsyncIO_FulfilledReadSize );
955     Объявляет — uint32 ReadCount = GStatManager.GetStatValueDWORD( STAT_AsyncIO_FulfilledReadCount );
960     Если ( (ReadTime - PreviousReadTime ) > 0.f && (ReadSize - PreviousReadSize ) > 0 && (ReadCount - PrevioudReadCount) > 0 )
964       Объявляет — float Bandwidth = (ReadSize - PreviousReadSize) / (ReadTime - PreviousReadTime) / 1048576.f;
965       Вызывает SET_FLOAT_STAT( STAT_AsyncIO_Bandwidth, Bandwidth )
966       Записывает в PreviousReadTime значение ReadTime
967       Записывает в PreviousReadSize значение ReadSize
968       Записывает в PrevioudReadCount значение ReadCount
970     Иначе
972       Вызывает SET_FLOAT_STAT( STAT_AsyncIO_Bandwidth, 0.f )
```

<a id="sym-1248289"></a>

## SafeLoadError

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 987 · function

```
bool SafeLoadError(UObject * Outer,uint32 LoadFlags,const TCHAR * ErrorMessage)
```

AST · строки 987–1006

```
989 Объявляет — bool bRetVal = false;
990 Если ( FParse::Param( FCommandLine::Get(), TEXT("TREATLOADWARNINGSASERRORS") ) == true )
992   Вызывает UE_LOGF(LogUObjectGlobals, Error, "%ls", ErrorMessage)
993   Записывает в bRetVal значение true
995 Иначе
998   Если ( (LoadFlags & LOAD_Quiet) == 0 && (LoadFlags & LOAD_NoWarn) == 0)
1000     Вызывает UE_LOGF(LogUObjectGlobals, Warning, "%ls", ErrorMessage)
1001     Записывает в bRetVal значение true
1005 Возвращает bRetVal
```

<a id="sym-1248290"></a>

## FindPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1008 · function

```
UPackage * FindPackage(UObject * InOuter,const TCHAR * PackageName)
```

AST · строки 1008–1031

```
1010 Объявляет — TStringBuilder<512> InName;
1011 Если ( PackageName )
1013   Записывает в InName значение PackageName
1015 Иначе
1017   Вызывает MakeUniqueObjectName( InOuter, UPackage::StaticClass() ).ToString(InName)
1019 Вызывает ResolveName2( InOuter, InName, true, false )
1021 Объявляет — UPackage* Result = NULL;
1022 Если ( InName.ToView() != TEXT("None") )
1024   Записывает в Result значение FindObject<UPackage>( InOuter, *InName )
1026 Иначе
1028   Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "Attempted to find a package named 'None' - InName: %ls", PackageName)
1030 Возвращает Result
```

<a id="sym-1248291"></a>

## FCreatePackageDefaultFlagsMap::Find

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1036 · function

```
uint32 FCreatePackageDefaultFlagsMap::Find(FStringView MountPoint)
```

AST · строки 1036–1042

```
1038 Объявляет — FReadScopeLock ReadScopeLock(Lock);
1039 Объявляет — EPackageFlags* DefaultPackageFlags = MountPointToDefaultPackageFlags.FindByHash(GetTypeHash(MountPoint), MountPoint);
1041 Возвращает DefaultPackageFlags ? *DefaultPackageFlags : EPackageFlags::PKG_None
```

<a id="sym-1248292"></a>

## FCreatePackageDefaultFlagsMap::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1044 · function

```
void FCreatePackageDefaultFlagsMap::Add(const TMap<FString,EPackageFlags> & InMountPointToDefaultPackageFlags)
```

AST · строки 1044–1053

```
1046 Если (InMountPointToDefaultPackageFlags.IsEmpty())
1048   Завершает вызов без значения
1051 Объявляет — FWriteScopeLock WriteScopeLock(Lock);
1052 Вызывает MountPointToDefaultPackageFlags.Append(InMountPointToDefaultPackageFlags)
```

<a id="sym-1248293"></a>

## FCreatePackageDefaultFlagsMap::Remove

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1055 · function

```
void FCreatePackageDefaultFlagsMap::Remove(const TArrayView<FString> & InMountPoints)
```

AST · строки 1055–1067

```
1057 Если (InMountPoints.IsEmpty())
1059   Завершает вызов без значения
1062 Объявляет — FWriteScopeLock WriteScopeLock(Lock);
1063 Перебор — for (const FString& MountPoint : InMountPoints)
1065   Вызывает MountPointToDefaultPackageFlags.Remove(MountPoint)
```

<a id="sym-1248294"></a>

## SetMountPointDefaultPackageFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1075 · function

```
void SetMountPointDefaultPackageFlags(const TMap<FString,EPackageFlags> & InMountPointToDefaultPackageFlags)
```

Передаёт управление GCreatePackageDefaultFlagsMap.Add с аргументами InMountPointToDefaultPackageFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1078

```
1077 Вызывает GCreatePackageDefaultFlagsMap.Add(InMountPointToDefaultPackageFlags)
```

<a id="sym-1248295"></a>

## RemoveMountPointDefaultPackageFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1080 · function

```
void RemoveMountPointDefaultPackageFlags(const TArrayView<FString> InMountPoints)
```

Передаёт управление GCreatePackageDefaultFlagsMap.Remove с аргументами InMountPoints. Сам вызов записан как отдельная инструкция.

AST · строки 1080–1083

```
1082 Вызывает GCreatePackageDefaultFlagsMap.Remove(InMountPoints)
```

<a id="sym-1248296"></a>

## CreatePackage

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1086 · function

```
UPackage * CreatePackage(const TCHAR * PackageName)
```

AST · строки 1086–1155

```
1088 Объявляет — TStringBuilder<512> InName;
1090 Если ( PackageName )
1092   Записывает в InName значение PackageName
1094   Если ( InName.ToView().Contains(TEXT("//")))
1096     Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "Attempted to create a package with name containing double slashes. PackageName: %ls", PackageName)
1099   Если ( InName.ToView().EndsWith( TEXT( "." ) ) )
1101     Объявляет — FStringView InName2 = InName.ToView().Left( InName.Len() - 1 );
1102     Вызывает UE_LOGF(LogUObjectGlobals, Log, "Invalid Package Name entered - '%ls' renamed to '%ls'", *InName, InName2.GetData() )
1103     Записывает в InName значение InName2
1107 Если (InName.Len() == 0)
1109   Вызывает MakeUniqueObjectName( nullptr, UPackage::StaticClass() ).ToString(InName)
1112 Объявляет — UObject* Outer = nullptr;
1113 Вызывает ResolveName2(Outer, InName, true, false )
1116 Объявляет — UPackage* Result = NULL;
1117 Если ( InName.Len() == 0 )
1119   Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "%ls", TEXT("Attempted to create a package with an empty package name.") )
1122 Если ( InName.ToView() != TEXT("None") )
1124   Записывает в Result значение FindObject<UPackage>( nullptr, *InName )
1125   Если ( Result == NULL )
1127     Объявляет — FName NewPackageName(*InName, FNAME_Add);
1128     Если (FPackageName::IsShortPackageName(NewPackageName))
1130       Вызывает UE_LOGF(LogUObjectGlobals, Warning, "Attempted to create a package with a short package name: %ls Outer: %ls", PackageName, Outer ? *Outer->GetFullName() : TEXT("NullOuter"))
1132     Иначе
1134       Записывает в Result значение NewObject<UPackage>(nullptr, NewPackageName, RF_Public)
1135       Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE
1136         Если (Result->GetClass()->GetFName() != NAME_None)
1138           Вызывает UE::CoreUObject::Private::MakePackedObjectRef(Result)
1141       Ветка препроцессора — #if WITH_EDITOR
1142         Объявляет — FStringView PackageMountPoint = FPathViews::GetMountPointNameFromPath(InName);
1143         Объявляет — uint32 DefaultPackageFlags = GCreatePackageDefaultFlagsMap.Find(PackageMountPoint);
1144         Вызывает Result->SetPackageFlags(DefaultPackageFlags)
1149 Иначе
1151   Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "%ls", TEXT("Attempted to create a package named 'None'") )
1154 Возвращает Result
```

<a id="sym-1248297"></a>

## ResolveIniObjectsReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1157 · function

```
FString ResolveIniObjectsReference(const FString & ObjectReference,const FString * IniFilename,bool bThrow)
```

AST · строки 1157–1191

```
1159 Если (!IniFilename)
1161   Записывает в IniFilename значение GetIniFilenameFromObjectsReference(ObjectReference)
1164 Если (!IniFilename)
1166   Возвращает ObjectReference
1170 Объявляет — FString Section = ObjectReference.Mid(1 + ObjectReference.Find(TEXT(":"), ESearchCase::CaseSensitive));
1171 Объявляет — int32 i = Section.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
1172 Объявляет — FString Key;
1173 Если (i != -1)
1175   Записывает в Key значение Section.Mid(i + 1)
1176   Вызывает Section.LeftInline(i, EAllowShrinking::No)
1179 Объявляет — FString Output;
1182 Если (!GConfig->GetString(*Section, *Key, Output, *IniFilename))
1184   Если (bThrow == true)
1186     Вызывает UE_LOGF(LogUObjectGlobals, Error, " %ls %ls ", *FString::Printf(TEXT("Can't find '%s' in configuration file section=%s key=%s"), *ObjectReference, *Section, *Key), **IniFilename)
1190 Возвращает Output
```

<a id="sym-1248298"></a>

## GetIniFilenameFromObjectsReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1193 · function

```
const FString * GetIniFilenameFromObjectsReference(const FString & Name)
```

AST · строки 1193–1214

```
1196 Если (FCString::Strnicmp(*Name, TEXT("engine-ini:"), FCString::Strlen(TEXT("engine-ini:"))) == 0)
1198   Возвращает &GEngineIni
1200 Иначе
1200   Если (FCString::Strnicmp(*Name, TEXT("game-ini:"), FCString::Strlen(TEXT("game-ini:"))) == 0)
1202     Возвращает &GGameIni
1204   Иначе
1204     Если (FCString::Strnicmp(*Name, TEXT("input-ini:"), FCString::Strlen(TEXT("input-ini:"))) == 0)
1206       Возвращает &GInputIni
1208     Иначе
1208       Если (FCString::Strnicmp(*Name, TEXT("editor-ini:"), FCString::Strlen(TEXT("editor-ini:"))) == 0)
1210         Возвращает &GEditorIni
1213 Возвращает nullptr
```

<a id="sym-1248299"></a>

## ResolveName2

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1219 · function

```
bool ResolveName2(UObject * & InPackage,FStringBuilderBase & InOutName,bool Create,bool Throw,uint32 LoadFlags,const FLinkerInstancingContext * InstancingContext)
```

AST · строки 1219–1321

```
1222 Вызывает ConstructorHelpers_StripObjectClass2( InOutName )
1231 Объявляет — bool bSubobjectPath = false;
1234 Объявляет — constexpr FAsciiSet Delimiters = FAsciiSet(".") + (char)SUBOBJECT_DELIMITER_CHAR;
1235 Цикл с условием — while (true)
1237   Объявляет — const TCHAR* DelimiterOrEnd = FAsciiSet::FindFirstOrEnd(*InOutName, Delimiters);
1239   Если (*DelimiterOrEnd == '\0')
1241     Возвращает true
1243   Иначе
1243     Если (*DelimiterOrEnd == SUBOBJECT_DELIMITER_CHAR)
1245       Записывает в bSubobjectPath значение true
1246       Записывает в Create значение false
1249   Объявляет — const int32 DotIndex = static_cast<int32>(DelimiterOrEnd - *InOutName);
1251   Объявляет — TStringBuilder<FName::StringBufferSize> PartialName;
1252   Вызывает PartialName.Append(*InOutName, DotIndex)
1254   Объявляет — bool bIsScriptPackage = false;
1255   Если (!InPackage)
1257     Если (!bSubobjectPath)
1260       Объявляет — FName* ScriptPackageName = FPackageName::FindScriptPackageName(*PartialName);
1261       Если (ScriptPackageName)
1263         Вызывает ScriptPackageName->ToString(PartialName)
1265       Записывает в bIsScriptPackage значение ScriptPackageName || FPackageName::IsScriptPackage(FStringView(PartialName))
1270     Объявляет — const FCoreRedirectObjectName NewPackageName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(NAME_None, NAME_None, *PartialName));
1271     Вызывает NewPackageName.PackageName.ToString(PartialName)
1278   Если (!Create)
1280     Объявляет — UObject* NewPackage = InPackage ? nullptr : FindObject<UPackage>( InPackage, *PartialName );
1281     Если ( !NewPackage )
1283       Если (InPackage)
1285         Записывает в NewPackage значение FindObject<UObject>(InPackage, *PartialName)
1287       Иначе
1289         Записывает в NewPackage значение FindFirstObject<UObject>(*PartialName, EFindFirstObjectOptions::NativeFirst, ELogVerbosity::Warning, TEXT("ResolveName"))
1291       Если ( !NewPackage )
1293         Возвращает bSubobjectPath
1296     Записывает в InPackage значение NewPackage
1298   Иначе
1298     Если (!FPackageName::IsShortPackageName(FStringView(PartialName)))
1301       Записывает в InPackage значение InPackage ? nullptr : StaticFindObjectFast(UPackage::StaticClass(), InPackage, *PartialName)
1303       Если (!bIsScriptPackage && !InPackage)
1305         Записывает в InPackage значение LoadPackage(Cast<UPackage>(InPackage), *PartialName, LoadFlags, nullptr, InstancingContext)
1308       Если (!InPackage)
1310         Записывает в InPackage значение CreatePackage(*PartialName)
1311         Если (bIsScriptPackage)
1313           Вызывает Cast<UPackage>(InPackage)->SetPackageFlags(PKG_CompiledIn)
1317       Вызывает check(InPackage)
1319   Вызывает InOutName.RemoveAt(0, DotIndex + 1)
```

<a id="sym-1248300"></a>

## ResolveName

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1323 · function

```
bool ResolveName(UObject * & InPackage,FString & InOutName,bool Create,bool Throw,uint32 LoadFlags,const FLinkerInstancingContext * InstancingContext)
```

AST · строки 1323–1330

```
1325 Объявляет — TStringBuilder<512> Builder;
1326 Вызывает Builder.Append(InOutName)
1327 Объявляет — bool Result = ResolveName2(InPackage, Builder, Create, Throw, LoadFlags, InstancingContext);
1328 Записывает в InOutName значение Builder
1329 Возвращает Result
```

<a id="sym-1248301"></a>

## ParseObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1332 · function

```
bool ParseObject(const TCHAR * Stream,const TCHAR * Match,UClass * Class,UObject * & DestRes,UObject * InParent,EParseObjectLoadingPolicy LoadingPolicy,bool * bInvalidObject)
```

AST · строки 1332–1403

```
1334 Если (!GAllowParseObjectLoading)
1336   Записывает в LoadingPolicy значение EParseObjectLoadingPolicy::Find
1339 Объявляет — TCHAR TempStr[1024];
1340 Если (!FParse::Value(Stream, Match, TempStr, UE_ARRAY_COUNT(TempStr)))
1343   Возвращает false
1345 Иначе
1345   Если (FCString::Stricmp(TempStr, TEXT("NONE")) == 0)
1348     Записывает в DestRes значение nullptr
1349     Возвращает true
1351   Иначе
1353     Объявляет — auto ResolveObjectImpl = [Class, InParent, LoadingPolicy](const TCHAR* ObjNameOrPathName) { if (FPackageName::IsValidObjectPath(ObjNameOrPathName)) { // A fully qualified object path can be resolved with no parent return LoadingPolicy == EParseObjectLoadingPolicy::FindOrLoad ? StaticLoadObject(Class, nullptr, ObjNameOrPathName) : StaticFindObject(Class, nullptr, ObjNameOrPathName); } else if (InParent) { // Try to find the object within its parent return StaticFindObject(Class, InParent, ObjNameOrPathName); } else { // Try to find first object matching the provided name return StaticFindFirstObject(Class, ObjNameOrPathName, EFindFirstObjectOptions::EnsureIfAmbiguous); } };
1374     Объявляет — UObject* Res = nullptr;
1376     Записывает в Res значение ResolveObjectImpl(TempStr)
1377     Если (!Res)
1379       Если (Class->IsChildOf<UClass>())
1381         Объявляет — FString RedirectedObjectName = FLinkerLoad::FindNewPathNameForClass(TempStr, false);
1382         Если (!RedirectedObjectName.IsEmpty())
1384           Записывает в Res значение ResolveObjectImpl(*RedirectedObjectName)
1388       Если (!Res)
1391         Если (bInvalidObject)
1393           Записывает в *bInvalidObject значение true
1395         Возвращает false
1400     Записывает в DestRes значение Res
1401     Возвращает true
```

<a id="sym-1248302"></a>

## ParseObject::__anon2974fa420402

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1354 · function

```
ParseObject::__anon2974fa420402(const TCHAR* ObjNameOrPathName)
```

Лямбда AST · строки 1354–1372

```
1353 Захват лямбды — [Class, InParent, LoadingPolicy]
1355 Если (FPackageName::IsValidObjectPath(ObjNameOrPathName))
1358   Возвращает LoadingPolicy == EParseObjectLoadingPolicy::FindOrLoad ? StaticLoadObject(Class, nullptr, ObjNameOrPathName) : StaticFindObject(Class, nullptr, ObjNameOrPathName)
1362 Иначе
1362   Если (InParent)
1365     Возвращает StaticFindObject(Class, InParent, ObjNameOrPathName)
1367   Иначе
1370     Возвращает StaticFindFirstObject(Class, ObjNameOrPathName, EFindFirstObjectOptions::EnsureIfAmbiguous)
```

<a id="sym-1248303"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1405 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,LoadObject,NoSync)
```

Границы Ctags с фрагментами · строки 1405–1489

```
1411 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1412   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, LoadObject, CpuChannel) << LoadObject.AssetPath(InName.GetData(), InName.Len())
1415 Вызывает SCOPED_NAMED_EVENT(StaticLoadObjectInternal, FColor::Red)
1417 Объявляет — FScopedLoadingState ScopedLoadingState = FScopedLoadingState(FString(InName));
1418 Объявляет — TStringBuilder<512> StrName;
1419 Записывает в StrName значение InName
1420 Объявляет — UObject* Result = nullptr;
1421 Объявляет — const bool bContainsObjectName = UE::String::FindFirstChar(InName, TEXT('.')) != INDEX_NONE;
1423 Объявляет — uint32 ResolveFlags = LoadFlags;
1424 Обновляет ResolveFlags операцией &= с LOAD_EditorOnly | LOAD_NoVerify | LOAD_DeferDependencyLoads
1425 Обновляет ResolveFlags операцией |= с LOAD_Quiet | LOAD_NoWarn
1427 Вызывает ResolveName2(InOuter, StrName, true, true, ResolveFlags, InstancingContext)
1429 Если (InOuter)
1432   Если (bAllowObjectReconciliation && (bContainsObjectName #if WITH_EDITOR || GIsImportingT3D #endif ))
1438     Записывает в Result значение StaticFindObjectFast(ObjectClass, InOuter, *StrName)
1439     Если (Result && Result->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_WillBeLoaded))
1442       Записывает в Result значение nullptr
1446   Если (!Result)
1448     Если (!InOuter->GetOutermost()->HasAnyPackageFlags(PKG_CompiledIn))
1451       Вызывает LoadPackage(NULL, *InOuter->GetOutermost()->GetName(), LoadFlags & ~LOAD_Verify, nullptr, InstancingContext)
1455     Записывает в Result значение StaticFindObjectFast(ObjectClass, InOuter, *StrName)
1458     Если (!Result && !(LoadFlags & LOAD_NoRedirects))
1460       Объявляет — UObjectRedirector* Redirector = FindObjectFast<UObjectRedirector>(InOuter, *StrName);
1461       Если (Redirector && Redirector->DestinationObject && Redirector->DestinationObject->IsA(ObjectClass ? ObjectClass : UObject::StaticClass()))
1463         Если (UE::GC::GIsIncrementalReachabilityPending)
1465           Вызывает UE::GC::MarkAsReachable(Redirector)
1466           Вызывает UE::GC::MarkAsReachable(Redirector->DestinationObject)
1468         Возвращает Redirector->DestinationObject
1474 Если (!Result && !bContainsObjectName)
1478   Записывает в StrName значение InName
1479   Обновляет StrName операцией += с TEXT(".")
1480   Обновляет StrName операцией += с FPackageName::GetShortName(InName)
1481   Записывает в Result значение StaticLoadObjectInternal(ObjectClass, InOuter, StrName, Filename, LoadFlags, Sandbox, bAllowObjectReconciliation, InstancingContext)
1484 Если (Result && UE::GC::GIsIncrementalReachabilityPending)
1486   Вызывает UE::GC::MarkAsReachable(Result)
1488 Возвращает Result
```

<a id="sym-1248304"></a>

## StaticLoadObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1491 · function

```
UObject * StaticLoadObject(UClass * ObjectClass,UObject * InOuter,FStringView InName,FStringView Filename,uint32 LoadFlags,UPackageMap * Sandbox,bool bAllowObjectReconciliation,const FLinkerInstancingContext * InstancingContext)
```

AST · строки 1491–1530

```
1493 Объявляет — UObject* Result = StaticLoadObjectInternal(ObjectClass, InOuter, InName, Filename, LoadFlags | LOAD_NoWarn, Sandbox, bAllowObjectReconciliation, InstancingContext);
1494 Если (!Result)
1496   Объявляет — TStringBuilder<512> ObjectName;
1497   Записывает в ObjectName значение InName
1498   Вызывает ResolveName2(InOuter, ObjectName, true, true, LoadFlags & LOAD_EditorOnly, InstancingContext)
1500   Объявляет — bool bWarnIfMissing = (LoadFlags & (LOAD_NoWarn | LOAD_Quiet)) == 0;
1501   Объявляет — auto IsKnownMissing = [](UObject* Obj) { return Obj && FLinkerLoad::IsKnownMissingPackage(FName(*Obj->GetPathName())); };
1502   Если (bWarnIfMissing && !IsKnownMissing(InOuter))
1505     Объявляет — TStringBuilder<128> ObjectPath;
1506     Если (ObjectClass)
1508       Операция — ObjectPath << ObjectClass->GetFName() << TEXT(" ")
1510     Если (InOuter)
1512       Вызывает InOuter->GetPathName(nullptr, ObjectPath)
1513       Операция — ObjectPath << TEXT(".")
1515     Операция — ObjectPath << ObjectName
1517     Объявляет — FFormatNamedArguments Arguments;
1518     Вызывает Arguments.Add(TEXT("ObjectPath"), FText::FromStringView(ObjectPath.ToView()))
1519     Объявляет — const FString Error = FText::Format(NSLOCTEXT("Core", "ObjectNotFound", "Failed to find object '{ObjectPath}'"), Arguments).ToString();
1520     Вызывает SafeLoadError(InOuter, LoadFlags, *Error)
1522     Если (InOuter && !InOuter->HasAnyFlags(RF_WasLoaded))
1525       Вызывает FLinkerLoad::AddKnownMissingPackage(FName(*InOuter->GetPathName()))
1529 Возвращает Result
```

<a id="sym-1248305"></a>

## StaticLoadObject::__anon2974fa420502

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1501 · function

```
StaticLoadObject::__anon2974fa420502(UObject* Obj)
```

Лямбда AST · строки 1501–1501

```
1501 Захват лямбды — []
1501 Возвращает Obj && FLinkerLoad::IsKnownMissingPackage(FName(*Obj->GetPathName()))
```

<a id="sym-1248306"></a>

## StaticLoadClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1535 · function

```
UClass * StaticLoadClass(UClass * BaseClass,UObject * InOuter,FStringView InName,FStringView Filename,uint32 LoadFlags,UPackageMap * Sandbox)
```

AST · строки 1535–1552

```
1537 Вызывает check(BaseClass)
1539 Объявляет — UClass* Class = LoadObject<UClass>( InOuter, InName, Filename, LoadFlags, Sandbox );
1540 Если ( Class && !Class->IsChildOf(BaseClass) )
1542   Объявляет — FFormatNamedArguments Arguments;
1543   Вызывает Arguments.Add(TEXT("ClassName"), FText::FromString( Class->GetFullName() ))
1544   Вызывает Arguments.Add(TEXT("BaseClassName"), FText::FromString( BaseClass->GetFullName() ))
1545   Объявляет — const FString Error = FText::Format( NSLOCTEXT( "Core", "LoadClassMismatch", "{ClassName} is not a child class of {BaseClassName}" ), Arguments ).ToString();
1546   Вызывает SafeLoadError(InOuter, LoadFlags, *Error)
1549   Записывает в Class значение NULL
1551 Возвращает Class
```

<a id="sym-1248307"></a>

## StaticLoadAsset

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1554 · function

```
UObject * StaticLoadAsset(UClass * Class,FTopLevelAssetPath InPath,uint32 LoadFlags,const FLinkerInstancingContext * InstancingContext)
```

AST · строки 1554–1561

```
1558 Объявляет — TStringBuilder<256> ObjectNameString;
1559 Вызывает InPath.AppendString(ObjectNameString)
1560 Возвращает StaticLoadObject(Class, nullptr, *ObjectNameString, nullptr, LoadFlags, nullptr, true, InstancingContext)
```

<a id="sym-1248308"></a>

## LoadAssetAsync

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1563 · function

```
int32 LoadAssetAsync(FTopLevelAssetPath InAssetPath,FLoadAssetAsyncDelegate InCompletionDelegate,FLoadAssetAsyncOptionalParams InOptionalParams)
```

AST · строки 1563–1608

```
1566 Объявляет — FPackagePath PackagePath = FPackagePath::FromPackageNameChecked(InAssetPath.GetPackageName());
1567 Объявляет — uint32 LoadFlags = InOptionalParams.LoadFlags;
1569 Объявляет — FLoadPackageAsyncOptionalParams PackageParams{ .ProgressDelegate = InOptionalParams.ProgressDelegate, .PackagePriority = InOptionalParams.PackagePriority, .InstancingContext = InOptionalParams.InstancingContext, .LoadFlags = LoadFlags };
1576 Записывает в PackageParams.CompletionDelegate значение MakeUnique<FLoadPackageAsyncDelegate>(FLoadPackageAsyncDelegate::CreateLambda( [InAssetPath, LoadFlags, CompletionDelegate = MoveTemp(InCompletionDelegate)](const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result) mutable { UObject* LoadedObject = nullptr; if (Result == EAsyncLoadingResult::Succeeded && LoadedPackage) { LoadedObject = StaticFindObjectFast(UObject::StaticClass(), LoadedPackage, InAssetPath.GetAssetName()); // Package loaded but object was not found inside it, failure if (!LoadedObject) { Result = EAsyncLoadingResult::Failed; } else if (!(LoadFlags & LOAD_NoRedirects)) { // Follow any object redirectors while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(LoadedObject)) { LoadedObject = Redirector->DestinationObject; if (UE::GC::GIsIncrementalReachabilityPending && LoadedObject) { // This is handled in StaticFindObjectFast for the redirector itself UE::GC::MarkAsReachable(LoadedObject); } } } } CompletionDelegate.ExecuteIfBound(InAssetPath, LoadedObject, Result); }))
1607 Возвращает LoadPackageAsync(PackagePath, MoveTemp(PackageParams))
```

<a id="sym-1248309"></a>

## LoadAssetAsync::__anon2974fa420602

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1578 · function

```
LoadAssetAsync::__anon2974fa420602(const FName& LoadedPackageName, UPackage* LoadedPackage, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 1578–1605

```
1577 Захват лямбды — [InAssetPath, LoadFlags, CompletionDelegate = MoveTemp(InCompletionDelegate)]
1579 Объявляет — UObject* LoadedObject = nullptr;
1580 Если (Result == EAsyncLoadingResult::Succeeded && LoadedPackage)
1582   Записывает в LoadedObject значение StaticFindObjectFast(UObject::StaticClass(), LoadedPackage, InAssetPath.GetAssetName())
1585   Если (!LoadedObject)
1587     Записывает в Result значение EAsyncLoadingResult::Failed
1589   Иначе
1589     Если (!(LoadFlags & LOAD_NoRedirects))
1592       Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(LoadedObject))
1594         Записывает в LoadedObject значение Redirector->DestinationObject
1595         Если (UE::GC::GIsIncrementalReachabilityPending && LoadedObject)
1598           Вызывает UE::GC::MarkAsReachable(LoadedObject)
1604 Вызывает CompletionDelegate.ExecuteIfBound(InAssetPath, LoadedObject, Result)
```

<a id="sym-1248310"></a>

## FDiffFileArchive::FDiffFileArchive

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1621 · function

```
FDiffFileArchive::FDiffFileArchive(FArchive * InDiffArchive,FArchive * InInnerArchive)
```

AST · строки 1621–1623

```
1621 Инициализирует — : FArchiveProxy(*InInnerArchive), DiffArchive(InDiffArchive), InnerArchivePtr(InInnerArchive), bDisable(false)
1622 Пустое тело функции.
```

<a id="sym-1248311"></a>

## FDiffFileArchive::~FDiffFileArchive

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1625 · function

```
FDiffFileArchive::~FDiffFileArchive()
```

AST · строки 1625–1632

```
1627 Если (InnerArchivePtr)
1628   Операция — delete InnerArchivePtr
1630 Если (DiffArchive)
1631   Операция — delete DiffArchive
```

<a id="sym-1248312"></a>

## FDiffFileArchive::PushDebugDataString

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1634 · function

```
void FDiffFileArchive::PushDebugDataString(const FName & DebugData)
```

AST · строки 1634–1638

```
1636 Вызывает FArchiveProxy::PushDebugDataString(DebugData)
1637 Вызывает DebugDataStack.Add(DebugData)
```

<a id="sym-1248313"></a>

## FDiffFileArchive::PopDebugDataString

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1640 · function

```
void FDiffFileArchive::PopDebugDataString()
```

AST · строки 1640–1644

```
1642 Вызывает FArchiveProxy::PopDebugDataString()
1643 Вызывает DebugDataStack.Pop()
```

<a id="sym-1248314"></a>

## FDiffFileArchive::Serialize

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1646 · function

```
void FDiffFileArchive::Serialize(void * V,int64 Length)
```

AST · строки 1646–1685

```
1648 Объявляет — int64 Pos = InnerArchive.Tell();
1649 Вызывает InnerArchive.Serialize(V, Length)
1651 Если (DiffArchive && !bDisable)
1653   Объявляет — TArray64<uint8> Data;
1654   Вызывает Data.AddUninitialized(Length)
1655   Вызывает DiffArchive->Seek(Pos)
1656   Вызывает DiffArchive->Serialize(Data.GetData(), Length)
1658   Если (FMemory::Memcmp((const void*)Data.GetData(), V, Length) != 0)
1661     Объявляет — FString DebugStackString;
1662     Перебор — for (const FName& DebugData : DebugDataStack)
1664       Обновляет DebugStackString операцией += с DebugData.ToString()
1665       Обновляет DebugStackString операцией += с TEXT("->")
1668     Вызывает UE_LOGF(LogUObjectGlobals, Warning, "Diff cooked package archive recognized a difference %lld Filename %ls", Pos, *InnerArchive.GetArchiveName())
1670     Вызывает UE_LOGF(LogUObjectGlobals, Warning, "debug stack %ls", *DebugStackString)
1673     Объявляет — FStackTracker TempTracker(nullptr, nullptr, nullptr, true);
1674     Вызывает TempTracker.CaptureStackTrace(1)
1675     Вызывает TempTracker.DumpStackTraces(0, *GLog)
1676     Вызывает TempTracker.ResetTracking()
1679     Записывает в bDisable значение true
1681     Объявляет — static int i = 0;
1682     Операция — i++
```

<a id="sym-1248315"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1695 · function

```
UE_TRACE_EVENT_BEGIN(CUSTOM_LOADTIMER_LOG,LoadPackageInternal,NoSync)
```

Границы Ctags с фрагментами · строки 1695–1785

```
1702 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("LoadPackageInternal"), STAT_LoadPackageInternal, STATGROUP_ObjectVerbose)
1704 Объявляет — FString TracePackageName;
1705 Ветка препроцессора — #if LOADTIMEPROFILERTRACE_ENABLED
1706   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(LoadTimeChannel))
1708     Записывает в TracePackageName значение PackagePath.GetPackageNameOrFallback()
1711 Вызывает SCOPED_CUSTOM_LOADTIMER(LoadPackageInternal)
1712 Вызывает ADD_CUSTOM_LOADTIMER_META(LoadPackageInternal, PackageName, *TracePackageName)
1714 Если (PackagePath.IsEmpty())
1716   Вызывает UE_LOGF(LogUObjectGlobals, Warning, "Attempted to LoadPackage from empty PackagePath.")
1717   Возвращает nullptr
1720 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
1722 Вызывает checkf(!InOuter || !InOuter->GetOuter(), TEXT("Loading into subpackages is not implemented."))
1723 Объявляет — FName PackageName(InOuter ? InOuter->GetFName() : PackagePath.GetPackageFName());
1724 Если (PackageName.IsNone())
1726   Вызывает UE_LOGF(LogUObjectGlobals, Warning, "Attempted to LoadPackage from non-mounted path %ls. This is not supported.", *PackagePath.GetDebugName())
1727   Возвращает nullptr
1733 Если (IsInGameThread() && FCoreDelegates::OnSyncLoadPackage.IsBound())
1735   Вызывает FCoreDelegates::OnSyncLoadPackage.Broadcast(PackageName.ToString())
1738 Операция — ThreadContext.SyncLoadUsingAsyncLoaderCount++
1739 Объявляет — EPackageFlags PackageFlags = PKG_None;
1740 Ветка препроцессора — #if WITH_EDITOR
1742   Если (LoadFlags & LOAD_ForDiff)
1744     Обновляет PackageFlags операцией |= с PKG_ForDiffing
1746   Если ((!FApp::IsGame() || GIsEditor) && (LoadFlags & LOAD_PackageForPIE) != 0)
1748     Обновляет PackageFlags операцией |= с PKG_PlayInEditor
1751 Объявляет — FLoadPackageAsyncOptionalParams OptionalParams { .CustomPackageName = PackageName, .PackageFlags = PackageFlags, .PackagePriority = INT32_MAX, .InstancingContext = InstancingContext, .LoadFlags = LoadFlags };
1759 Объявляет — int32 RequestID = LoadPackageAsync(PackagePath, MoveTemp(OptionalParams));
1761 Если (RequestID != INDEX_NONE)
1763   Вызывает UE_SCOPED_IO_ACTIVITY(*WriteToString<512>(TEXT("Sync "), PackagePath.GetDebugName()))
1764   Вызывает FlushAsyncLoading(RequestID)
1766 Операция — ThreadContext.SyncLoadUsingAsyncLoaderCount--
1768 Если (InOuter)
1770   Возвращает InOuter
1773 Объявляет — UPackage* Result = FindObjectFast<UPackage>(nullptr, PackageName);
1774 Если (!Result)
1777   Объявляет — const FCoreRedirectObjectName NewPackageName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(NAME_None, NAME_None, PackageName));
1778   Если (NewPackageName.PackageName != PackageName)
1780     Записывает в Result значение FindObjectFast<UPackage>(nullptr, NewPackageName.PackageName)
1784 Возвращает Result
```

<a id="sym-1248316"></a>

## LoadPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1787 · function

```
UPackage * LoadPackage(UPackage * InOuter,const TCHAR * InLongPackageNameOrFilename,uint32 LoadFlags,FArchive * InReaderOverride,const FLinkerInstancingContext * InstancingContext)
```

AST с фрагментами · строки 1787–1849

```
1789 Объявляет — FPackagePath PackagePath;
1790 Объявляет — FPackagePath* DiffPackagePathPtr = nullptr;
1792 Ветка препроцессора — #if WITH_EDITOR
1793   Объявляет — FPackagePath DiffPackagePath;
1794   Если (LoadFlags & LOAD_ForFileDiff)
1796     Объявляет — FString TempFilenames = InLongPackageNameOrFilename;
1797     Объявляет — FString FileToLoad;
1798     Объявляет — FString DiffFileToLoad;
1799     Вызывает ensure(TempFilenames.Split(TEXT(";"), &FileToLoad, &DiffFileToLoad, ESearchCase::CaseSensitive))
1800     Записывает в PackagePath значение FPackagePath::FromLocalPath(FileToLoad)
1801     Записывает в DiffPackagePath значение FPackagePath::FromLocalPath(DiffFileToLoad)
1802     Записывает в DiffPackagePathPtr значение &DiffPackagePath
1804   Фрагмент с неоднозначным синтаксисом — else
1806 Если (InLongPackageNameOrFilename && InLongPackageNameOrFilename[0] != '\0')
1808   Объявляет — bool bWarnIfMissing = (LoadFlags & (LOAD_NoWarn | LOAD_Quiet)) == 0;
1810   Объявляет — FString BufferName;
1812   Если (FPackageName::IsShortPackageName(FStringView(InLongPackageNameOrFilename)))
1814     Записывает в BufferName значение InLongPackageNameOrFilename
1815     Объявляет — FName* ScriptPackageName = FPackageName::FindScriptPackageName(*BufferName);
1816     Если (ScriptPackageName)
1818       Вызывает UE_LOGF(LogUObjectGlobals, Warning, "LoadPackage: %ls is a short script package name.", InLongPackageNameOrFilename)
1819       Записывает в BufferName значение ScriptPackageName->ToString()
1820       Записывает в InLongPackageNameOrFilename значение *BufferName
1822     Иначе
1822       Если (FPackageName::SearchForPackageOnDisk(BufferName, &BufferName))
1824         Записывает в InLongPackageNameOrFilename значение *BufferName
1826       Иначе
1828         Вызывает UE_CLOGF(bWarnIfMissing, LogUObjectGlobals, Warning, "LoadPackage can't find package %ls.", InLongPackageNameOrFilename)
1829         Возвращает nullptr
1833   Если (!FPackagePath::TryFromMountedName(InLongPackageNameOrFilename, PackagePath))
1835     Вызывает UE_CLOGF(bWarnIfMissing, LogUObjectGlobals, Warning, "LoadPackage can't find package %ls.", InLongPackageNameOrFilename)
1836     Возвращает nullptr
1839 Иначе
1839   Если (InOuter)
1841     Записывает в PackagePath значение FPackagePath::FromPackageNameChecked(InOuter->GetName())
1843   Иначе
1845     Вызывает UE_LOGF(LogUObjectGlobals, Warning, "Empty name passed to LoadPackage.")
1846     Возвращает nullptr
1848 Возвращает LoadPackage(InOuter, PackagePath, LoadFlags, InReaderOverride, InstancingContext, DiffPackagePathPtr)
```

<a id="sym-1248317"></a>

## LoadPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1851 · function

```
UPackage * LoadPackage(UPackage * InOuter,const FPackagePath & PackagePath,uint32 LoadFlags,FArchive * InReaderOverride,const FLinkerInstancingContext * InstancingContext,const FPackagePath * DiffPackagePath)
```

AST с фрагментами · строки 1851–1874

```
1853 Фрагмент с неоднозначным синтаксисом — COOK_STAT(FScopedDurationTimer LoadTimer(LoadPackageStats::LoadPackageTimeSec))
1853 Операция — ;
1855 Ветка препроцессора — #if STATS && 0
1856   Объявляет — static FString Package = "Package";
1857   Объявляет — const FString LongName = Package / PackagePath.GetPackageNameOrFallback();
1858   Объявляет — const TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_UObjects>( LongName );
1859   Объявляет — FScopeCycleCounter CycleCounter( StatId );
1862 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(PackagePath.GetPackageFName(), ELLMTagSet::Assets)
1863 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(UPackage::StaticClass(), ELLMTagSet::AssetClasses)
1864 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(NAME_None, UPackage::StaticClass()->GetFName(), PackagePath.GetPackageFName())
1865 Вызывает TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("SyncLoad - %s"), *PackagePath.GetDebugName())
1868 Если (!ensure(!(LoadFlags & LOAD_ForDiff) || FPackageName::IsTempPackage(PackagePath.GetPackageName())))
1871   Обновляет LoadFlags операцией &= с ~LOAD_ForDiff
1873 Возвращает LoadPackageInternal(InOuter, PackagePath, LoadFlags, /*ImportLinker =*/ nullptr, InReaderOverride, InstancingContext, DiffPackagePath)
```

<a id="sym-1248318"></a>

## IsLoading

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1881 · function

```
bool IsLoading()
```

Результат определяет оператор > для левого операнда GGameThreadLoadCounter и правого операнда 0.

AST · строки 1881–1884

```
1883 Возвращает GGameThreadLoadCounter > 0
```

<a id="sym-1248319"></a>

## BeginLoad

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1890 · function

```
void BeginLoad(FUObjectSerializeContext * LoadContext,const TCHAR * DebugContext)
```

AST · строки 1890–1909

```
1892 Вызывает check(LoadContext)
1893 Если (!LoadContext->HasStartedLoading() && !IsInAsyncLoadingThread())
1895   Если (IsAsyncLoading() && (DebugContext != nullptr))
1897     Вызывает UE_LOGF(LogUObjectGlobals, Log, "BeginLoad(%ls) is flushing async loading", DebugContext)
1901   Вызывает FlushAsyncLoading()
1903 Если (IsInGameThread() && !IsInAsyncLoadingThread())
1905   Операция — GGameThreadLoadCounter++
1908 Вызывает LoadContext->IncrementBeginLoadCount()
```

<a id="sym-1248320"></a>

## FCompareUObjectByLinkerAndOffset::operator ()

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1914 · function

```
bool FCompareUObjectByLinkerAndOffset::operator ()(const UObject & A,const UObject & B) const
```

AST · строки 1914–1945

```
1916 Объявляет — FLinker* LinkerA = A.GetLinker();
1917 Объявляет — FLinker* LinkerB = B.GetLinker();
1920 Если ( LinkerA && LinkerB )
1923   Если ( LinkerA == LinkerB )
1925     Объявляет — FObjectExport& ExportA = LinkerA->ExportMap[ A.GetLinkerIndex() ];
1926     Объявляет — FObjectExport& ExportB = LinkerB->ExportMap[ B.GetLinkerIndex() ];
1927     Возвращает ExportA.SerialOffset < ExportB.SerialOffset
1930   Иначе
1932     Возвращает false
1936 Иначе
1936   Если ( LinkerA == LinkerB )
1938     Возвращает false
1941   Иначе
1943     Возвращает (LinkerA != NULL)
```

<a id="sym-1248321"></a>

## EndLoad

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 1951 · function

```
void EndLoad(FUObjectSerializeContext * LoadContext,TArray<UPackage * > * OutLoadedPackages)
```

AST · строки 1951–2235

```
1953 Если (OutLoadedPackages)
1955   Вызывает OutLoadedPackages->Reset()
1957 Вызывает check(LoadContext)
1959 Если (IsInAsyncLoadingThread())
1961   Вызывает LoadContext->DecrementBeginLoadCount()
1962   Завершает вызов без значения
1964 Вызывает SCOPED_LOADTIMER(EndLoad)
1966 Ветка препроцессора — #if WITH_EDITOR
1967   Объявляет — TOptional<FScopedSlowTask> SlowTask;
1968   Если (ShouldCreateThrottledSlowTask())
1970     Объявляет — static const FText PostLoadText = NSLOCTEXT("Core", "PerformingPostLoad", "Performing post-load...");
1971     Вызывает SlowTask.Emplace(0.0f, PostLoadText)
1974   Объявляет — int32 NumObjectsLoaded = 0, NumObjectsFound = 0;
1975   Объявляет — TSet<UObject*> AssetsLoaded;
1977 Объявляет — TSet<UObject*> HotfixableAssetsLoaded;
1978 Объявляет — TSet<UPackage*> LoadedPackages;
1980 Цикл с условием — while (LoadContext->DecrementBeginLoadCount() == 0 && (LoadContext->HasLoadedObjects() || LoadContext->HasPendingImportsOrForcedExports()))
1983   Объявляет — FExclusiveLoadPackageTimeTracker::FScopedEndLoadTracker Tracker;
1987   Вызывает LoadContext->IncrementBeginLoadCount()
1990   Объявляет — TArray<UObject*> ObjLoaded;
1991   Объявляет — TSet<FLinkerLoad*> LoadedLinkers;
1992   Цикл с условием — while (LoadContext->HasLoadedObjects())
1995     Вызывает LoadContext->AppendLoadedObjectsAndEmpty(ObjLoaded)
1998     Вызывает ObjLoaded.StableSort(FCompareUObjectByLinkerAndOffset())
2000     Вложенное определение — UE_MULTI_SCOPED_COOK_STAT_INIT()
2035     Если (LoadContext->HasLoadedObjects())
2037       Переходит к следующей итерации — continue;
2040     Ветка препроцессора — #if WITH_EDITOR
2041       Если (SlowTask)
2043         Записывает в SlowTask->CompletedWork значение SlowTask->TotalAmountOfWork
2044         Обновляет SlowTask->TotalAmountOfWork операцией += с static_cast<float>(ObjLoaded.Num())
2045         Записывает в SlowTask->CurrentFrameScope значение 0
2048       Цикл — for (int32 i = 0; i < ObjLoaded.Num(); i++)
2050         Объявляет — UObject* Obj = ObjLoaded[i];
2051         Если (OutLoadedPackages)
2053           Вызывает LoadedPackages.Add(Obj->GetPackage())
2055         Если (GIsEditor && Obj->GetLinker())
2057           Вызывает LoadedLinkers.Add(Obj->GetLinker())
2063     Вызывает SCOPED_LOADTIMER(PostLoad)
2065     Объявляет — TGuardValue<bool> GuardIsRoutingPostLoad(FUObjectThreadContext::Get().IsRoutingPostLoad, true);
2066     Объявляет — FLinkerLoad* VisitedLinkerLoad = nullptr;
2068     Цикл — for (int32 i = 0; i < ObjLoaded.Num(); i++)
2070       Объявляет — UObject* Obj = ObjLoaded[i];
2071       Вызывает check(Obj)
2072       Ветка препроцессора — #if WITH_EDITOR
2073         Если (SlowTask)
2075           Объявляет — static const FTextFormat FinalizingTextFormat = NSLOCTEXT("Core", "FinalizingUObject", "Finalizing load of {0}");
2076           Вызывает SlowTask->EnterProgressFrame(1, FText::Format(FinalizingTextFormat, FText::FromString(Obj->GetName())))
2080       Объявляет — FLinkerLoad* LinkerLoad = Obj->GetLinker();
2081       Если (LinkerLoad && LinkerLoad != VisitedLinkerLoad)
2083         Вызывает LinkerLoad->FinishExternalReadDependencies(0.0)
2084         Записывает в VisitedLinkerLoad значение LinkerLoad
2087       Вызывает Obj->ConditionalPostLoad()
2093     Вызывает SCOPED_LOADTIMER(PostLoadInstance)
2094     Перебор — for (UObject* Obj : ObjLoaded)
2096       Вызывает UE_MULTI_SCOPED_COOK_STAT(Obj->GetPackage()->GetFName(), EPackageEventStatType::LoadPackage)
2097       Объявляет — UClass* ObjClass = Obj->GetClass();
2098       Вызывает check(ObjClass)
2099       Вызывает ObjClass->PostLoadInstance(Obj)
2101     Вызывает UE_MULTI_SCOPED_COOK_STAT_RESET()
2105     Если (FPlatformProperties::RequiresCookedData() && !GIsInitialLoad && GCreateGCClusters && GAssetClustreringEnabled && !GUObjectArray.IsOpenForDisregardForGC())
2107       Перебор — for (UObject* Obj : ObjLoaded)
2109         Вызывает check(Obj)
2110         Если (Obj->CanBeClusterRoot())
2112           Вызывает Obj->CreateCluster()
2118     Цикл — for( int32 CurObjIndex=0; CurObjIndex<ObjLoaded.Num(); CurObjIndex++ )
2120       Объявляет — UObject* Obj = ObjLoaded[CurObjIndex];
2121       Вызывает check(Obj)
2122       Ветка препроцессора — #if WITH_EDITOR
2123         Если ( Obj->IsAsset() )
2125           Вызывает AssetsLoaded.Add(Obj)
2129       Если (FCoreUObjectDelegates::IsHotfixableAssetClass(Obj->GetClass()))
2132         Если (!FUObjectThreadContext::Get().AsyncPackageLoader)
2134           Вызывает HotfixableAssetsLoaded.Add(Obj)
2140     Вызывает ObjLoaded.Reset()
2143   Если ( GIsEditor && LoadedLinkers.Num() > 0 )
2145     Перебор — for (FLinkerLoad* LoadedLinker : LoadedLinkers)
2147       Вызывает check(LoadedLinker != nullptr)
2149       Вызывает LoadedLinker->FlushCache()
2151       Если (LoadedLinker->LinkerRoot != nullptr && !LoadedLinker->LinkerRoot->IsFullyLoaded())
2153         Объявляет — bool bAllExportsCreated = true;
2154         Цикл — for ( int32 ExportIndex = 0; ExportIndex < LoadedLinker->ExportMap.Num(); ExportIndex++ )
2156           Объявляет — FObjectExport& Export = LoadedLinker->ExportMap[ExportIndex];
2157           Если ( !Export.bForcedExport && Export.Object == nullptr )
2159             Записывает в bAllExportsCreated значение false
2160             Выходит из ближайшего цикла или switch — break;
2164         Если ( bAllExportsCreated )
2166           Вызывает LoadedLinker->LinkerRoot->MarkAsFullyLoaded()
2174   Вызывает FLinkerManager::Get().DissociateImportsAndForcedExports()
2177   Объявляет — TArray<FLinkerLoad*> PackagesToClose;
2178   Вызывает LoadContext->MoveDelayedLinkerClosePackages(PackagesToClose)
2179   Перебор — for (FLinkerLoad* Linker : PackagesToClose)
2181     Если (Linker)
2183       Если (Linker->HasLoader() && Linker->LinkerRoot)
2185         Вызывает ResetLoaders(Linker->LinkerRoot)
2187       Вызывает check(!Linker->HasLoader())
2192   Если (GGameThreadLoadCounter < 2)
2194     Вызывает FBlueprintSupport::FlushReinstancingQueue()
2198 Если (IsInGameThread())
2200   Операция — GGameThreadLoadCounter--
2201   Вызывает check(GGameThreadLoadCounter >= 0)
2204 Ветка препроцессора — #if WITH_EDITOR
2207   Перебор — for (UObject* LoadedAsset : AssetsLoaded)
2209     Вызывает check(LoadedAsset)
2210     Вызывает FCoreUObjectDelegates::OnAssetLoaded.Broadcast(LoadedAsset)
2212     Если (SlowTask)
2216       Вызывает SlowTask->TickProgress()
2221 Перебор — for (UObject* HotfixableAsset : HotfixableAssetsLoaded)
2223   Вызывает check(HotfixableAsset)
2224   Вызывает FCoreUObjectDelegates::OnHotfixableAssetLoaded.Broadcast(HotfixableAsset)
2227 Если (OutLoadedPackages)
2229   Вызывает OutLoadedPackages->Reserve(LoadedPackages.Num())
2230   Перебор — for (UPackage* Package : LoadedPackages)
2232     Вызывает OutLoadedPackages->Add(Package)
```

<a id="sym-1248322"></a>

## EndLoad

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2237 · function

```
void EndLoad(FUObjectSerializeContext * LoadContext)
```

Передаёт управление EndLoad с аргументами LoadContext, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 2237–2240

```
2239 Вызывает EndLoad(LoadContext, nullptr)
```

<a id="sym-1248323"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2249 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUniqueObjectName,Error,Error)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1248324"></a>

## NameReuse::CanUseNameInOuter

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2277 · function

```
bool NameReuse::CanUseNameInOuter(UObject * TestParent,FName TestName)
```

AST · строки 2277–2280

```
2279 Возвращает !DoesObjectPossiblyExist(TestParent, TestName)
```

<a id="sym-1248325"></a>

## NameReuse::FRecentNameCache::FEntry::FEntry

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2294 · function

```
NameReuse::FRecentNameCache::FEntry::FEntry(FNameEntryId InBaseName)
```

AST · строки 2294–2299

```
2295 Инициализирует — : BaseName(InBaseName)
2297 Вызывает LLM_SCOPE(ELLMTag::FName)
2298 Вызывает Names.Reserve(MaxNamesPerEntry)
```

<a id="sym-1248326"></a>

## NameReuse::FRecentNameCache::FEntry::FEntry

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2301 · prototype

```
NameReuse::FRecentNameCache::FEntry::FEntry(FEntry &&)
```

Явное объявление · строки 2301–2301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1248327"></a>

## NameReuse::FRecentNameCache::FEntry::operator =

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2302 · prototype

```
FEntry & NameReuse::FRecentNameCache::FEntry::operator =(FEntry &&)
```

Явное объявление · строки 2302–2302

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1248328"></a>

## NameReuse::FRecentNameCache::FEntry::Reset

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2304 · function

```
void NameReuse::FRecentNameCache::FEntry::Reset(FNameEntryId InBaseName)
```

AST · строки 2304–2308

```
2306 Записывает в BaseName значение InBaseName
2307 Вызывает Names.Reset()
```

<a id="sym-1248329"></a>

## NameReuse::FRecentNameCache::FEntry::Store

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2310 · function

```
void NameReuse::FRecentNameCache::FEntry::Store(UPTRINT Parent,FName Name)
```

AST · строки 2310–2328

```
2312 Вызывает LLM_SCOPE(ELLMTag::FName)
2314 Объявляет — int32 Index = Names.IndexOfByPredicate([&](const TTuple<UPTRINT, FName>& Pair) { return Pair.Get<1>() == Name; });
2315 Если (Index != INDEX_NONE)
2317   Вызывает Names.RemoveAt(Index, EAllowShrinking::No)
2319 Иначе
2321   Если (Names.Num() >= MaxNamesPerEntry)
2323     Вызывает Names.RemoveAt(0, EAllowShrinking::No)
2327 Вызывает Names.Emplace(Parent, Name)
```

<a id="sym-1248330"></a>

## NameReuse::FRecentNameCache::FEntry::Store::__anon2974fa420702

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2314 · function

```
NameReuse::FRecentNameCache::FEntry::Store::__anon2974fa420702(const TTuple<UPTRINT, FName>& Pair)
```

Лямбда AST · строки 2314–2314

```
2314 Захват лямбды — [&]
2314 Возвращает Pair.Get<1>() == Name
```

<a id="sym-1248331"></a>

## NameReuse::FRecentNameCache::FRecentNameCache

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2333 · function

```
NameReuse::FRecentNameCache::FRecentNameCache()
```

AST · строки 2333–2335

```
2334 Пустое тело функции.
```

<a id="sym-1248332"></a>

## NameReuse::FRecentNameCache::Find

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2337 · function

```
FName NameReuse::FRecentNameCache::Find(UObject * ForParent,FNameEntryId BaseId,FName BaseName)
```

AST · строки 2337–2355

```
2339 Объявляет — FEntry* Entry = Entries.FindByPredicate([BaseId](const FEntry& Entry) { return Entry.BaseName == BaseId; });
2340 Если (Entry)
2342   Перебор — for (TTuple<UPTRINT, FName> Pair : Entry->Names)
2344     Если (Pair.Get<1>() != BaseName && Pair.Get<0>() != reinterpret_cast<UPTRINT>(ForParent))
2346       Если (CanUseNameInOuter(ForParent, Pair.Get<1>()))
2348         Возвращает Pair.Get<1>()
2354 Возвращает FName()
```

<a id="sym-1248333"></a>

## NameReuse::FRecentNameCache::Find::__anon2974fa420802

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2339 · function

```
NameReuse::FRecentNameCache::Find::__anon2974fa420802(const FEntry& Entry)
```

Лямбда AST · строки 2339–2339

```
2339 Захват лямбды — [BaseId]
2339 Возвращает Entry.BaseName == BaseId
```

<a id="sym-1248334"></a>

## NameReuse::FRecentNameCache::Store

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2357 · function

```
void NameReuse::FRecentNameCache::Store(UObject * Parent,FNameEntryId BaseId,FName UsedName)
```

AST · строки 2357–2390

```
2359 Вызывает LLM_SCOPE(ELLMTag::FName)
2361 Объявляет — FEntry* Entry = Entries.FindByPredicate([BaseId](const FEntry& Entry) { return Entry.BaseName == BaseId; });
2362 Если (!Entry)
2364   Если (Entries.Num() < MaxEntries)
2367     Записывает в Entry значение &Entries.Emplace_GetRef(BaseId)
2369   Иначе
2371     Записывает в Entry значение &Entries[0]
2373     Вызывает UE_LOGF(LogUniqueObjectName, Log, "EVICT: %ls", *FName(Entry->BaseName, Entry->BaseName, NAME_NO_NUMBER_INTERNAL).ToString())
2374     Вызывает Entry->Reset(BaseId)
2377   Вызывает UE_LOGF(LogUniqueObjectName, Log, "STORE: %ls", *FName(BaseId, BaseId, NAME_NO_NUMBER_INTERNAL).ToString())
2380 Вызывает Entry->Store(reinterpret_cast<UPTRINT>(Parent), UsedName)
2383 Объявляет — int32 Index = UE_PTRDIFF_TO_INT32(Entry - Entries.GetData());
2384 Если (Index != Entries.Num() - 1)
2386   Объявляет — FEntry Removed = MoveTemp(*Entry);
2387   Вызывает Entries.RemoveAt(Index, EAllowShrinking::No)
2388   Вызывает Entries.Add(MoveTemp(Removed))
```

<a id="sym-1248335"></a>

## NameReuse::FRecentNameCache::Store::__anon2974fa420902

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2361 · function

```
NameReuse::FRecentNameCache::Store::__anon2974fa420902(const FEntry& Entry)
```

Лямбда AST · строки 2361–2361

```
2361 Захват лямбды — [BaseId]
2361 Возвращает Entry.BaseName == BaseId
```

<a id="sym-1248336"></a>

## NameReuse::FNameRangeCache::FNameRangeEntry::FNameRangeEntry

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2404 · function

```
NameReuse::FNameRangeCache::FNameRangeEntry::FNameRangeEntry()
```

AST · строки 2404–2408

```
2405 Инициализирует — : NextNewNumber(FirstNewNumber) , Iterator(FirstNewNumber - GNameRangeCycleCadence)
2407 Пустое тело функции.
```

<a id="sym-1248337"></a>

## NameReuse::FNameRangeCache::FNameRangeEntry::AllocateName

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2410 · function

```
FName NameReuse::FNameRangeCache::FNameRangeEntry::AllocateName(UObject * Parent,FNameEntryId BaseId,FName BaseName)
```

AST · строки 2410–2469

```
2412 Вызывает LLM_SCOPE(ELLMTag::FName)
2414 Вызывает checkSlow(BaseId == BaseName.GetComparisonIndex())
2415 Объявляет — int32 BaseNumber = BaseName.GetNumber();
2418 Если (Iterator > NextNewNumber)
2420   Объявляет — int32 Start = Iterator;
2421   Объявляет — int32 End = Start - GNameRangeMaxIterations;
2423   Цикл — for (int32 i = Start; i > NextNewNumber && i > End; --i)
2425     Если (i == BaseNumber)
2427       Переходит к следующей итерации — continue;
2430     Объявляет — FName TestName(BaseId, BaseId, i);
2431     Если (CanUseNameInOuter(Parent, TestName))
2433       Вызывает UE_LOGF(LogUniqueObjectName, Log, "HIT: %ls %ls", *Parent->GetPathName(), *TestName.ToString())
2434       Записывает в Iterator значение i - 1
2435       Возвращает TestName
2439   Если (Iterator == NextNewNumber)
2442     Записывает в Iterator значение NextNewNumber - GNameRangeCycleCadence
2447 Цикл — for (int32 i = NextNewNumber; i > 0; --i)
2449   Если (i == BaseNumber)
2451     Переходит к следующей итерации — continue;
2454   Объявляет — FName TestName(BaseId, BaseId, i);
2455   Если (CanUseNameInOuter(Parent, TestName))
2457     Записывает в NextNewNumber значение i - 1
2458     Если (NextNewNumber < Iterator)
2460       Записывает в Iterator значение FirstNewNumber
2463     Вызывает UE_LOGF(LogUniqueObjectName, Log, "MISS: %ls %ls", *Parent->GetPathName(), *TestName.ToString())
2464     Возвращает TestName
2468 Возвращает FName()
```

<a id="sym-1248338"></a>

## NameReuse::FNameRangeCache::Find

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2472 · function

```
FName NameReuse::FNameRangeCache::Find(UObject * Parent,FNameEntryId BaseId,FName BaseName)
```

AST с фрагментами · строки 2472–2515

```
2474 Объявляет — FName Result;
2476 Операция — UE_AUTORTFM_OPEN { Lock.ReadLock()
2479 Объявляет — FNameRangeEntry* Entry = Find(BaseId);
2481 Если (Entry)
2484   Вызывает Lock.ReadUnlock()
2486   Записывает в Result значение Entry->AllocateName(Parent, BaseId, BaseName)
2488 Иначе
2490   Вызывает Lock.ReadUnlock()
2493   Объявляет — FName TestName = FName::FindNumberedName(BaseId, FNameRangeEntry::FirstNewNumber + 1);
2494   Если (TestName.IsNone())
2496     Записывает в Result значение FName(BaseId, BaseId, FNameRangeEntry::FirstNewNumber + 1)
2498   Иначе
2500     Объявляет — FWriteScopeLock _(Lock);
2502     Записывает в Entry значение Find(BaseId)
2503     Если (!Entry)
2506       Записывает в Entry значение Add(BaseId)
2509     Записывает в Result значение Entry->AllocateName(Parent, BaseId, BaseName)
```

<a id="sym-1248339"></a>

## NameReuse::FNameRangeCache::Find

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2520 · function

```
FNameRangeEntry * NameReuse::FNameRangeCache::Find(FNameEntryId Id)
```

AST · строки 2520–2525

```
2522 Объявляет — TUniquePtr<FNameRangeEntry>* Ptr = Map.Find(Id);
2523 Если (Ptr)
2523   Возвращает Ptr->Get()
2524 Возвращает nullptr
```

<a id="sym-1248340"></a>

## NameReuse::FNameRangeCache::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2527 · function

```
FNameRangeEntry * NameReuse::FNameRangeCache::Add(FNameEntryId Id)
```

AST · строки 2527–2531

```
2529 Вызывает LLM_SCOPE(ELLMTag::FName)
2530 Возвращает Map.Emplace(Id, MakeUnique<FNameRangeEntry>()).Get()
```

<a id="sym-1248341"></a>

## NameReuse::MakeUniqueObjectNameReusingNumber

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2537 · function

```
FName NameReuse::MakeUniqueObjectNameReusingNumber(UObject * Parent,FName BaseName,EUniqueObjectNameOptions Options)
```

AST с фрагментами · строки 2537–2575

```
2539 Если (!GTryReuseNames)
2541   Возвращает FName()
2544 Объявляет — static const FName NamePackage(NAME_Package);
2545 Если (!Parent || !!(Options & EUniqueObjectNameOptions::GloballyUnique) || BaseName == NamePackage || FPlatformProperties::HasEditorOnlyData() || !GFastPathUniqueNameGeneration)
2547   Возвращает FName()
2550 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
2551 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
2552 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
2553 Вызывает LLM_SCOPE(ELLMTag::FName)
2555 Объявляет — FName ReturnName;
2557 Операция — UE_AUTORTFM_OPEN { FNameEntryId BaseId = BaseName.GetDisplayIndex()
2560 Записывает в ReturnName значение GRecentNameCache.Find(Parent, BaseId, BaseName)
2562 Если (ReturnName.IsNone())
2564   Записывает в ReturnName значение GNameRangeCache.Find(Parent, BaseId, BaseName)
2567 Если (!ReturnName.IsNone())
2570   Вызывает GRecentNameCache.Store(Parent, BaseId, ReturnName)
```

<a id="sym-1248342"></a>

## RecycleUniqueObjectSuffixAnnotation

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2580 · function

```
void RecycleUniqueObjectSuffixAnnotation(UObject * Parent,UClass * ForClass)
```

AST · строки 2580–2605

```
2582 Объявляет — int32 MaxIndex = 0;
2583 Объявляет — FName BaseName = ForClass->GetFName();
2584 Вызывает BaseName.SetNumber(0)
2586 Вызывает ForEachObjectWithOuter(Parent, [&MaxIndex, BaseName](UObject* Object) { FName ObjectName = Object->GetFName(); int32 Index = ObjectName.GetNumber(); ObjectName.SetNumber(0); if (BaseName == ObjectName) { if (Index > MaxIndex) { MaxIndex = Index; } } }, EGetObjectsFlags::None)
2601 Вызывает UpdateSuffixForNextNewObject(Parent, ForClass, [MaxIndex](int32& Index) { Index = MaxIndex; })
```

<a id="sym-1248343"></a>

## RecycleUniqueObjectSuffixAnnotation::__anon2974fa420a02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2587 · function

```
RecycleUniqueObjectSuffixAnnotation::__anon2974fa420a02(UObject* Object)
```

Лямбда AST · строки 2587–2599

```
2586 Захват лямбды — [&MaxIndex, BaseName]
2588 Объявляет — FName ObjectName = Object->GetFName();
2589 Объявляет — int32 Index = ObjectName.GetNumber();
2590 Вызывает ObjectName.SetNumber(0)
2592 Если (BaseName == ObjectName)
2594   Если (Index > MaxIndex)
2596     Записывает в MaxIndex значение Index
```

<a id="sym-1248344"></a>

## RecycleUniqueObjectSuffixAnnotation::__anon2974fa420b02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2602 · function

```
RecycleUniqueObjectSuffixAnnotation::__anon2974fa420b02(int32& Index)
```

Лямбда AST · строки 2602–2604

```
2601 Захват лямбды — [MaxIndex]
2603 Записывает в Index значение MaxIndex
```

<a id="sym-1248345"></a>

## ReleaseUniquelyNamedObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2607 · function

```
void ReleaseUniquelyNamedObject(UObject * Object)
```

AST · строки 2607–2617

```
2609 Объявляет — UObject* Outer = Object->GetOuter();
2610 Объявляет — UClass* Class = Object->GetClass();
2613 Вызывает Object->Rename(nullptr, GetTransientPackage())
2616 Вызывает RecycleUniqueObjectSuffixAnnotation(Outer, Class)
```

<a id="sym-1248346"></a>

## MakeUniqueObjectName

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2621 · function

```
FName MakeUniqueObjectName(UObject * Parent,const UClass * Class,FName InBaseName,EUniqueObjectNameOptions Options)
```

AST с фрагментами · строки 2621–2730

```
2623 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MakeUniqueObjectName)
2625 Вызывает CSV_SCOPED_TIMING_STAT(UObject, MakeUniqueObjectName)
2626 Вызывает check(Class)
2627 Объявляет — const FName BaseName = InBaseName.IsNone() ? #if UE_WITH_REMOTE_OBJECT_HANDLE UE::RemoteObject::Private::GetServerBaseNameForUniqueName(Class) #else Class->GetFName() #endif : InBaseName;
2635 Объявляет — const FName ClassPathName = InBaseName.IsNone() ? *Class->GetPathName() : InBaseName;
2637 Если (!!(Options & EUniqueObjectNameOptions::UniversallyUnique))
2639   Возвращает MakeUniversallyUniqueObjectName(Parent, BaseName)
2642 Ветка препроцессора — #if TRY_REUSE_NAMES
2643   Если (FName Result = NameReuse::MakeUniqueObjectNameReusingNumber(Parent, BaseName, Options); !Result.IsNone())
2645     Возвращает Result
2648 Операция — #undef TRY_REUSE_NAMES
2650 Объявляет — FName TestName;
2651 Тело цикла — do
2653   Объявляет — UObject* ExistingObject;
2655   Тело цикла — do { // create the next name in the sequence for this class static const FName NamePackage(NAME_Package); if (BaseName == NamePackage) { int32 NextClassUnique = 0; UE_AUTORTFM_OPEN { NextClassUnique = FPlatformAtomics::InterlockedIncrement((volatile int32*)&Class->ClassUnique); }; if (Parent == NULL) { //package names should default to "/Temp/Untitled" when their parent is NULL. Otherwise they are a group. TestName = FName(*FString::Printf(TEXT("/Temp/%s"), LexToString(NAME_Untitled)), NextClassUnique); } else { //package names should default to "Untitled" TestName = FName(NAME_Untitled, NextClassUnique); } } else { int32 NameNumber = 0; UE_AUTORTFM_OPEN { if (Parent && !(Options & EUniqueObjectNameOptions::GloballyUnique)) { if (!FPlatformProperties::HasEditorOnlyData() && GFastPathUniqueNameGeneration) { /* Fast Path Name Generation * A significant fraction of object creation time goes into verifying that the a chosen unique name is really unique. * The idea here is to generate unique names using very high numbers and only in situations where collisions are * impossible for other reasons. * * Rationale for uniqueness as used here. * - Consoles do not save objects in general, and certainly not animation trees. So we could never load an object that would later clash. * - We assume that we never load or create any object with a "name number" as large as, say, MAX_int32 / 2, other than via * HACK_FastPathUniqueNameGeneration. * - After using one of these large "name numbers", we decrement the static UniqueIndex, this no two names generated this way, during the * same run, could ever clash. * - We assume that we could never create anywhere near MAX_int32/2 total objects at runtime, within a single run. * - We require an outer for these items, thus outers must themselves be unique. Therefore items with unique names created on the fast path * could never clash with anything with a different outer. For animation trees, these outers are never saved or loaded, thus clashes are * impossible. */ NameNumber = --NameNumberUniqueIndex; } else { NameNumber = UpdateSuffixForNextNewObject(Parent, ClassPathName, [](int32& Index) { ++Index; }); } } else { NameNumber = FPlatformAtomics::InterlockedIncrement((volatile int32*)&Class->ClassUnique); } }; TestName = FName(BaseName, NameNumber); }
2718     Если (!!(Options & EUniqueObjectNameOptions::GloballyUnique))
2720       Записывает в ExistingObject значение StaticFindFirstObject(nullptr, *TestName.ToString())
2722     Иначе
2724       Записывает в ExistingObject значение StaticFindObjectFastInternal(nullptr, Parent, TestName)
2655   Условие продолжения — (ExistingObject)
2651 Условие продолжения — (TestName == BaseName)
2729 Возвращает TestName
```

<a id="sym-1248347"></a>

## MakeUniqueObjectName::__anon2974fa420c02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2707 · function

```
MakeUniqueObjectName::__anon2974fa420c02()
```

Лямбда AST · строки 2707–2707

```
2707 Захват лямбды — []
2707 Операция — ++Index
```

<a id="sym-1248348"></a>

## FUniversallyUniqueObjectNameGenerator::FUniversallyUniqueObjectNameGenerator

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2732 · function

```
FUniversallyUniqueObjectNameGenerator::FUniversallyUniqueObjectNameGenerator(const FGuid & Guid)
```

AST · строки 2732–2748

```
2734 Объявляет — uint64 Value = ((uint64)Guid.A << 32) | Guid.C;
2735 Объявляет — uint32 Index = 0;
2737 Цикл с условием — while (Value)
2739   Объявляет — const uint8 Remainder = uint8(Value % 36);
2740   Записывает в SessionIdBase36[Index++] значение NibbleToTCharLower(Remainder)
2741   Вызывает check(Index < (sizeof(SessionIdBase36) / sizeof(SessionIdBase36[0])))
2742   Обновляет Value операцией /= с 36
2745 Записывает в SessionIdBase36[Index] значение 0
2747 Записывает в Seed значение Guid.D
```

<a id="sym-1248349"></a>

## FUniversallyUniqueObjectNameGenerator::GetNewValue

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2750 · function

```
uint32 FUniversallyUniqueObjectNameGenerator::GetNewValue() const
```

AST · строки 2750–2760

```
2752 Цикл — for (uint32 CurValue = Seed.load(std::memory_order_relaxed);;)
2754   Объявляет — const uint32 NewValue = CurValue * 1664525 + 1013904223;
2755   Если (Seed.compare_exchange_weak(CurValue, NewValue))
2757     Возвращает NewValue
```

<a id="sym-1248350"></a>

## MakeUniversallyUniqueObjectName

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2762 · function

```
FName MakeUniversallyUniqueObjectName(UObject * InOuter,FName InBaseName,FUniversallyUniqueObjectNameGenerator const * Generator)
```

AST · строки 2762–2795

```
2765 Объявляет — static FUniversallyUniqueObjectNameGenerator const Context(FGuid::NewGuid());
2766 Если (!Generator)
2768   Записывает в Generator значение &Context
2771 Объявляет — TStringBuilder<NAME_SIZE> StringBuilder;
2774 Если (!InBaseName.IsNone())
2776   Обновляет StringBuilder операцией += с InBaseName.ToString()
2777   Вызывает StringBuilder.AppendChar(TEXT('_'))
2780 Обновляет StringBuilder операцией += с Generator->SessionIdBase36
2782 Объявляет — FName OutObjectName;
2783 Тело цикла — do
2789   Объявляет — const int32 OutObjectIndex = (Generator->GetNewValue() & 0x3fffffff) | 0x40000000;
2790   Записывает в OutObjectName значение FName(*StringBuilder, OutObjectIndex)
2783 Условие продолжения — (StaticFindObjectFast(nullptr, InOuter, OutObjectName))
2794 Возвращает OutObjectName
```

<a id="sym-1248351"></a>

## HasUniversallyUniqueObjectNameIdentifier

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2797 · function

```
bool HasUniversallyUniqueObjectNameIdentifier(FName Name)
```

AST · строки 2797–2801

```
2799 Объявляет — const int32 Number = Name.GetNumber();
2800 Возвращает (Number & 0x40000000) != 0
```

<a id="sym-1248352"></a>

## MakeObjectNameFromDisplayLabel

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2803 · function

```
FName MakeObjectNameFromDisplayLabel(const FString & DisplayLabel,const FName CurrentObjectName)
```

AST · строки 2803–2825

```
2805 Объявляет — FString GeneratedName = SlugStringForValidName(DisplayLabel);
2808 Если ( CurrentObjectName.GetPlainNameString() == GeneratedName )
2811   Возвращает CurrentObjectName
2816 Если ( GeneratedName.IsEmpty() )
2818   Возвращает CurrentObjectName
2821 Объявляет — const FName GeneratedFName( *GeneratedName );
2822 Вызывает check( GeneratedFName.IsValidXName( INVALID_OBJECTNAME_CHARACTERS ) )
2824 Возвращает GeneratedFName
```

<a id="sym-1248353"></a>

## UE::ObjectDuplication::GatherDefaultSubobjectsForDuplication

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2840 · function

```
void UE::ObjectDuplication::GatherDefaultSubobjectsForDuplication(UObject * SrcObject,UObject * DstObject,FDuplicatedObjectAnnotation & DuplicatedObjectAnnotation,FDuplicateDataWriter & Writer)
```

AST · строки 2840–2863

```
2842 Объявляет — TArray<UObject*> SrcDefaultSubobjects;
2843 Вызывает SrcObject->GetDefaultSubobjects(SrcDefaultSubobjects)
2846 Перебор — for (UObject* SrcDefaultSubobject : SrcDefaultSubobjects)
2848   Если (SrcDefaultSubobject)
2851     Объявляет — UObject* DupDefaultSubobject = DstObject->GetDefaultSubobjectByName(SrcDefaultSubobject->GetFName());
2852     Если (DupDefaultSubobject)
2855       Вызывает DuplicatedObjectAnnotation.AddAnnotation(SrcDefaultSubobject, FDuplicatedObject(DupDefaultSubobject))
2856       Вызывает Writer.UnserializedObjects.Add(SrcDefaultSubobject)
2859       Вызывает GatherDefaultSubobjectsForDuplication(SrcDefaultSubobject, DupDefaultSubobject, DuplicatedObjectAnnotation, Writer)
```

<a id="sym-1248354"></a>

## FObjectDuplicationParameters::FObjectDuplicationParameters

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2869 · function

```
FObjectDuplicationParameters::FObjectDuplicationParameters(UObject * InSourceObject,UObject * InDestOuter)
```

AST · строки 2869–2889

```
2870 Инициализирует — : SourceObject(InSourceObject) , DestOuter(InDestOuter) , DestName(NAME_None) , FlagMask(RF_AllFlags & ~(RF_MarkAsRootSet|RF_MarkAsNative|RF_HasExternalPackage)) , InternalFlagMask(EInternalObjectFlags_AllFlags) , ApplyFlags(RF_NoFlags) , ApplyInternalFlags(EInternalObjectFlags::None) , PortFlags(PPF_None) , DuplicateMode(EDuplicateMode::Normal) , bAssignExternalPackages(true) , bSkipPostLoad(false) , DestClass(nullptr) , CreatedObjects(nullptr)
2884 Вызывает checkSlow(SourceObject)
2885 Вызывает checkSlow(DestOuter)
2886 Вызывает checkSlow(SourceObject->IsValidLowLevel())
2887 Вызывает checkSlow(DestOuter->IsValidLowLevel())
2888 Записывает в DestClass значение SourceObject->GetClass()
```

<a id="sym-1248355"></a>

## InitStaticDuplicateObjectParams

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2891 · function

```
FObjectDuplicationParameters InitStaticDuplicateObjectParams(UObject const * SourceObject,UObject * DestOuter,const FName DestName,EObjectFlags FlagMask,UClass * DestClass,EDuplicateMode::Type DuplicateMode,EInternalObjectFlags InternalFlagsMask)
```

AST · строки 2891–2927

```
2894 Объявляет — FObjectDuplicationParameters Parameters(const_cast<UObject*>(SourceObject), DestOuter);
2895 Если (!DestName.IsNone())
2897   Записывает в Parameters.DestName значение DestName
2899 Иначе
2899   Если (SourceObject->GetOuter() != DestOuter)
2902     Если (FindObjectFast<UObject>(DestOuter, SourceObject->GetFName()) == nullptr)
2904       Записывает в Parameters.DestName значение SourceObject->GetFName()
2908 Если (DestClass == nullptr)
2910   Записывает в Parameters.DestClass значение SourceObject->GetClass()
2912 Иначе
2914   Записывает в Parameters.DestClass значение DestClass
2917 Записывает в Parameters.FlagMask значение FlagMask & ~(RF_MarkAsRootSet | RF_MarkAsNative | RF_HasExternalPackage)
2918 Записывает в Parameters.InternalFlagMask значение InternalFlagsMask
2919 Записывает в Parameters.DuplicateMode значение DuplicateMode
2921 Если (DuplicateMode == EDuplicateMode::PIE)
2923   Записывает в Parameters.PortFlags значение PPF_DuplicateForPIE
2926 Возвращает Parameters
```

<a id="sym-1248356"></a>

## StaticDuplicateObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2929 · function

```
UObject * StaticDuplicateObject(UObject const * SourceObject,UObject * DestOuter,const FName DestName,EObjectFlags FlagMask,UClass * DestClass,EDuplicateMode::Type DuplicateMode,EInternalObjectFlags InternalFlagsMask)
```

AST · строки 2929–2933

```
2931 Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(SourceObject, DestOuter, DestName, FlagMask, DestClass, DuplicateMode, InternalFlagsMask);
2932 Возвращает StaticDuplicateObjectEx(Parameters)
```

<a id="sym-1248357"></a>

## StaticDuplicateObjectEx

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2935 · function

```
UObject * StaticDuplicateObjectEx(FObjectDuplicationParameters & Parameters)
```

AST с фрагментами · строки 2935–3205

```
2937 Объявляет — using namespace UE::ObjectDuplication;
2939 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_StaticDuplicateObject)
2942 Вызывает checkf( (Parameters.DestClass->GetPropertiesSize() >= Parameters.SourceObject->GetClass()->GetPropertiesSize()), TEXT("Source and destination class sizes differ.  Source: %s (%i)   Destination: %s (%i)"), *Parameters.SourceObject->GetClass()->GetName(), Parameters.SourceObject->GetClass()->GetPropertiesSize(), *Parameters.DestClass->GetName(), Parameters.DestClass->GetPropertiesSize())
2947 Вызывает UE_CLOGF(FPlatformProperties::RequiresCookedData() && Parameters.SourceObject->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading), LogUObjectGlobals, Warning, "Duplicating object '%ls' that's still being async loaded", *Parameters.SourceObject->GetFullName())
2949 Обновляет Parameters.InternalFlagMask операцией &= с ~(EInternalObjectFlags::Async | EInternalObjectFlags::LoaderImport | EInternalObjectFlags_AsyncLoading #if UE_WITH_REMOTE_OBJECT_HANDLE | EInternalObjectFlags::RemoteReference #endif )
2957 Вызывает AutoRTFM::Open([&] { if (!IsAsyncLoading() && Parameters.SourceObject->HasAnyFlags(RF_ClassDefaultObject)) { // Detach linker for the outer if it already exists, to avoid problems with PostLoad checking the Linker version ResetLoaders(Parameters.DestOuter); } })
2966 Объявляет — FObjectInstancingGraph InstanceGraph;
2968 Если ( !GIsDuplicatingClassForReinstancing )
2972   Обновляет Parameters.FlagMask операцией &= с ~RF_ClassDefaultObject
2973   Обновляет Parameters.InternalFlagMask операцией &= с ~EInternalObjectFlags::RootSet
2977 Обновляет Parameters.FlagMask операцией &= с ~(RF_MarkAsRootSet | RF_MarkAsNative | RF_HasExternalPackage)
2981 Вызывает InstanceGraph.EnableSubobjectInstancing(false)
2986 Вызывает InstanceGraph.SetLoadingObject(true)
2988 Вызывает Parameters.SourceObject->PreDuplicate(Parameters)
2990 Объявляет — UObject* DupRootObject = Parameters.DuplicationSeed.FindRef(Parameters.SourceObject);
2991 Если ( DupRootObject == nullptr )
2993   Объявляет — FStaticConstructObjectParameters Params(Parameters.DestClass);
2994   Записывает в Params.Outer значение Parameters.DestOuter
2995   Записывает в Params.Name значение Parameters.DestName
2996   Записывает в Params.SetFlags значение Parameters.ApplyFlags | Parameters.SourceObject->GetMaskedFlags(Parameters.FlagMask)
2997   Записывает в Params.InternalSetFlags значение Parameters.ApplyInternalFlags | (Parameters.SourceObject->GetInternalFlags() & Parameters.InternalFlagMask)
2998   Записывает в Params.bCopyTransientsFromClassDefaults значение true
2999   Записывает в Params.InstanceGraph значение &InstanceGraph
3001   Объявляет — UObject* Archetype = Parameters.SourceObject->GetArchetype();
3002   Записывает в Params.Template значение Archetype->GetClass() == Parameters.DestClass ? Archetype : nullptr
3004   Записывает в DupRootObject значение StaticConstructObject_Internal(Params)
3007 Объявляет — FPooledLargeMemoryData ObjectData;
3009 Объявляет — FDuplicatedObjectAnnotation DuplicatedObjectAnnotation;
3010 Объявляет — Verse::FDuplicationContext DuplicatedCells;
3013 Если ( Parameters.DuplicationSeed.Num() > 0 )
3015   Цикл — for ( TMap<UObject*,UObject*>::TIterator It(Parameters.DuplicationSeed); It; ++It )
3017     Объявляет — UObject* Src = It.Key();
3018     Объявляет — UObject* Dup = It.Value();
3019     Вызывает checkSlow(Src)
3020     Вызывает checkSlow(Dup)
3023     Вызывает DuplicatedObjectAnnotation.AddAnnotation( Src, FDuplicatedObject( Dup ) )
3027 Объявляет — const bool bShouldForceTaggedPropertySerialization = Parameters.SourceObject->GetClass() != Parameters.DestClass;
3030 Объявляет — FDuplicateDataWriter Writer( DuplicatedObjectAnnotation, // Ref: Object annotation which stores the duplicated object for each source object ObjectData.Get(), // Out: Serialized object data Parameters.SourceObject, // Source object to copy DupRootObject, // Destination object to copy into Parameters.FlagMask, // Flags to be copied for duplicated objects Parameters.ApplyFlags, // Flags to always set on duplicated objects Parameters.InternalFlagMask, // Internal Flags to be copied for duplicated objects Parameters.ApplyInternalFlags, // Internal Flags to always set on duplicated objects &InstanceGraph, // Instancing graph Parameters.PortFlags, // PortFlags Parameters.bAssignExternalPackages);
3042 Вызывает Writer.SetDuplicatedCells(DuplicatedCells)
3044 Если (bShouldForceTaggedPropertySerialization)
3046   Вызывает Writer.SetUseUnversionedPropertySerialization(false)
3049 Объявляет — TArray<FSerializedObject> SerializedObjects;
3052 Если (GIsDuplicatingClassForReinstancing)
3054   Вызывает FBlueprintSupport::DuplicateAllFields(dynamic_cast<UStruct*>(Parameters.SourceObject), Writer)
3058 Вызывает GatherDefaultSubobjectsForDuplication(Parameters.SourceObject, DupRootObject, DuplicatedObjectAnnotation, Writer)
3060 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
3061   Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
3064 Вызывает InstanceGraph.SetDestinationRoot( DupRootObject )
3065 Цикл с условием — while(Writer.UnserializedObjects.Num())
3067   Объявляет — UObject* Object = Writer.UnserializedObjects.Pop();
3068   Объявляет — int64 ObjectOffset = Writer.Tell();
3069   Вызывает Object->Serialize(Writer)
3070   Вызывает SerializedObjects.Emplace(Object, ObjectOffset)
3075   Объявляет — FDuplicatedObject DupObj = DuplicatedObjectAnnotation.GetAnnotation(Object);
3076   Если (!DupObj.IsDefault())
3078     Вызывает GatherDefaultSubobjectsForDuplication(Object, DupObj.DuplicatedObject.GetEvenIfUnreachable(), DuplicatedObjectAnnotation, Writer)
3081   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
3082     Вызывает DuplicatedCells.WriteUnserializedCells(Context, Writer)
3086 Объявляет — TRefCountPtr<FUObjectSerializeContext> LoadContext(FUObjectThreadContext::Get().GetSerializeContext());
3087 Объявляет — FDuplicateDataReader Reader(DuplicatedObjectAnnotation, ObjectData.Get(), Parameters.PortFlags, Parameters.DestOuter);
3088 Вызывает Reader.SetDuplicatedCells(DuplicatedCells)
3090 Если (bShouldForceTaggedPropertySerialization)
3092   Вызывает Reader.SetUseUnversionedPropertySerialization(false)
3095 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
3096   Вызывает DuplicatedCells.CreateSerializedCells(Context, Reader)
3098 Перебор — for (const FSerializedObject& Entry : SerializedObjects)
3100   Объявляет — UObject* SerializedObject = Entry.Object;
3101   Вызывает Reader.Seek(Entry.Offset)
3103   Объявляет — FDuplicatedObject ObjectInfo = DuplicatedObjectAnnotation.GetAnnotation( SerializedObject );
3104   Вызывает checkSlow( !ObjectInfo.IsDefault() )
3106   Объявляет — UObject* DuplicatedObject = ObjectInfo.DuplicatedObject.GetEvenIfUnreachable();
3107   Вызывает check(DuplicatedObject)
3109   Объявляет — TGuardValue<UObject*> SerializedObjectGuard(LoadContext->SerializedObject, DuplicatedObject);
3110   Если ( !SerializedObject->HasAnyFlags(RF_ClassDefaultObject) )
3112     Вызывает DuplicatedObject->Serialize(Reader)
3114   Иначе
3119     Вызывает Reader.StartSerializingDefaults()
3120     Вызывает DuplicatedObject->Serialize(Reader)
3121     Вызывает Reader.StopSerializingDefaults()
3124 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
3125   Вызывает DuplicatedCells.ReadSerializedCells(Context, Reader)
3128 Вызывает InstanceGraph.EnableSubobjectInstancing(true)
3130 Перебор — for (const FSerializedObject& Entry : SerializedObjects)
3132   Объявляет — UObject* OrigObject = Entry.Object;
3138   Если ( Parameters.DuplicationSeed.Find(OrigObject) == nullptr )
3140     Объявляет — FDuplicatedObject DupObjectInfo = DuplicatedObjectAnnotation.GetAnnotation( OrigObject );
3142     Если (UObject* DuplicatedObject = DupObjectInfo.DuplicatedObject.GetEvenIfUnreachable())
3144       Объявляет — UObject* DupObjectArchetype = DuplicatedObject->GetArchetype();
3146       Объявляет — bool bDuplicateForPIE = (Parameters.PortFlags & PPF_DuplicateForPIE) != 0;
3149       Вызывает ensure(!(bDuplicateForPIE && DuplicatedObject->HasAnyFlags(RF_Standalone)))
3151       Вызывает DuplicatedObject->PostDuplicate(Parameters.DuplicateMode)
3152       Если (!Parameters.bSkipPostLoad && !DuplicatedObject->IsTemplate())
3155         Если (IsInGameThread())
3158           Объявляет — TGuardValue<bool> GuardIsRoutingPostLoad(FUObjectThreadContext::Get().IsRoutingPostLoad, true);
3159           Вызывает DuplicatedObject->ConditionalPostLoad()
3161         Иначе
3165           Вызывает check(IsInAsyncLoadingThread())
3169       Вызывает DuplicatedObject->CheckDefaultSubobjects()
3173       Вызывает DuplicatedObject->GetClass()->PostInitInstance(DuplicatedObject, &InstanceGraph)
3179 Если ( Parameters.CreatedObjects != nullptr )
3187   Перебор — for (const FSerializedObject& Entry : SerializedObjects)
3189     Объявляет — UObject* OrigObject = Entry.Object;
3193     Если ( Parameters.DuplicationSeed.Find(OrigObject) == nullptr )
3195       Объявляет — FDuplicatedObject DupObjectInfo = DuplicatedObjectAnnotation.GetAnnotation( OrigObject );
3196       Если (UObject* DuplicatedObject = DupObjectInfo.DuplicatedObject.GetEvenIfUnreachable())
3198         Вызывает Parameters.CreatedObjects->Add(OrigObject, DuplicatedObject)
3204 Возвращает DupRootObject
```

<a id="sym-1248358"></a>

## StaticDuplicateObjectEx::__anon2974fa420d02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 2958 · function

```
StaticDuplicateObjectEx::__anon2974fa420d02
```

Лямбда AST · строки 2958–2964

```
2957 Захват лямбды — [&]
2959 Если (!IsAsyncLoading() && Parameters.SourceObject->HasAnyFlags(RF_ClassDefaultObject))
2962   Вызывает ResetLoaders(Parameters.DestOuter)
```

<a id="sym-1248359"></a>

## SaveToTransactionBuffer

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3207 · function

```
bool SaveToTransactionBuffer(UObject * Object,bool bMarkDirty)
```

AST · строки 3207–3234

```
3209 Вызывает check(!Object->HasAnyInternalFlags(EInternalObjectFlags::Async | EInternalObjectFlags_AsyncLoading))
3210 Объявляет — bool bSavedToTransactionBuffer = false;
3215 Объявляет — const bool bIsTransactional = Object->HasAnyFlags(RF_Transactional);
3216 Объявляет — const bool bIsNotScriptPackage = (Object->GetOutermost()->HasAnyPackageFlags(PKG_ContainsScript) == false);
3218 Если ( GUndo && bIsTransactional && bIsNotScriptPackage)
3220   Вызывает check(IsInGameThread())
3223   Если ( bMarkDirty )
3225     Вызывает Object->MarkPackageDirty()
3229   Вызывает GUndo->SaveObject( Object )
3230   Записывает в bSavedToTransactionBuffer значение true
3233 Возвращает bSavedToTransactionBuffer
```

<a id="sym-1248360"></a>

## SnapshotTransactionBuffer

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3236 · function

```
void SnapshotTransactionBuffer(UObject * Object)
```

AST · строки 3236–3239

```
3238 Вызывает SnapshotTransactionBuffer(Object, TArrayView<const FProperty*>())
```

<a id="sym-1248361"></a>

## SnapshotTransactionBuffer

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3241 · function

```
void SnapshotTransactionBuffer(UObject * Object,TArrayView<const FProperty * > Properties)
```

AST · строки 3241–3253

```
3246 Объявляет — const bool bIsTransactional = Object->HasAnyFlags(RF_Transactional);
3247 Объявляет — const bool bIsNotScriptPackage = (Object->GetOutermost()->HasAnyPackageFlags(PKG_ContainsScript) == false);
3249 Если (GUndo && bIsTransactional && bIsNotScriptPackage)
3251   Вызывает GUndo->SnapshotObject(Object, Properties)
```

<a id="sym-1248362"></a>

## FScopedAllowAbstractClassAllocation::FScopedAllowAbstractClassAllocation

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3257 · function

```
FScopedAllowAbstractClassAllocation::FScopedAllowAbstractClassAllocation()
```

AST · строки 3257–3260

```
3259 Операция — ++AllowAbstractCount
```

<a id="sym-1248363"></a>

## FScopedAllowAbstractClassAllocation::~FScopedAllowAbstractClassAllocation

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3262 · function

```
FScopedAllowAbstractClassAllocation::~FScopedAllowAbstractClassAllocation()
```

AST · строки 3262–3265

```
3264 Операция — --AllowAbstractCount
```

<a id="sym-1248364"></a>

## FScopedAllowAbstractClassAllocation::IsDisallowedAbstractClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3267 · function

```
bool FScopedAllowAbstractClassAllocation::IsDisallowedAbstractClass(const UClass * InClass,EObjectFlags InFlags)
```

AST · строки 3267–3278

```
3269 Если (((InFlags& RF_ClassDefaultObject) == 0) && InClass->HasAnyClassFlags(CLASS_Abstract))
3271   Если (AllowAbstractCount == 0)
3273     Возвращает true
3277 Возвращает false
```

<a id="sym-1248365"></a>

## StaticAllocateObjectErrorTests

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3281 · function

```
bool StaticAllocateObjectErrorTests(const UClass * InClass,UObject * InOuter,FName InName,EObjectFlags InFlags)
```

AST · строки 3281–3325

```
3284 Если ( !InClass )
3286   Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "Empty class for object %ls", *InName.ToString() )
3287   Возвращает true
3290 Если (FScopedAllowAbstractClassAllocation::IsDisallowedAbstractClass(InClass, InFlags))
3292   Объявляет — const FString ErrorMsg = FString::Printf(TEXT("Class which was marked abstract was trying to be loaded in Outer %s.  It will be nulled out on save. %s %s"), *GetPathNameSafe(InOuter), *InName.ToString(), *InClass->GetName());
3294   Вызывает UE_LOGF(LogUObjectGlobals, Warning, "%ls", *ErrorMsg)
3295   Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMsg)
3298 Если ( InOuter == NULL )
3300   Если ( InClass != UPackage::StaticClass() )
3302     Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "%ls", *FString::Printf( TEXT("Object is not packaged: %s %s"), *InClass->GetName(), *InName.ToString()) )
3303     Возвращает true
3305   Иначе
3305     Если ( InName == NAME_None )
3307       Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "%ls", TEXT("Attempted to create a package named 'None'") )
3308       Возвращает true
3314 Если ( (InFlags & (RF_ClassDefaultObject|RF_ArchetypeObject)) == 0 && !GIsReinstancing )
3316   Если ( InOuter != nullptr && !InOuter->IsA(InClass->ClassWithin) )
3319     Объявляет — const FString ErrorMsg = FString::Printf(TEXT("Object %s of class %s with ClassWithin of %s was created in invalid Outer %s!"), *InName.ToString(), *InClass->GetPathName(), *InClass->ClassWithin->GetPathName(), *InOuter->GetClass()->GetPathName());
3320     Вызывает UE_LOGF(LogUObjectGlobals, Warning, "%ls", *ErrorMsg)
3321     Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMsg)
3324 Возвращает false
```

<a id="sym-1248366"></a>

## GetOutputCookingWarnings

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3338 · function

```
bool GetOutputCookingWarnings()
```

AST · строки 3338–3341

```
3340 Возвращает GOutputCookingWarnings
```

<a id="sym-1248367"></a>

## SetOutputCookingWarnings

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3343 · function

```
void SetOutputCookingWarnings(bool bValue)
```

Выполняет присваивание GOutputCookingWarnings из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3343–3346

```
3345 Записывает в GOutputCookingWarnings значение bValue
```

<a id="sym-1248368"></a>

## FGCReconstructionGuard::FGCReconstructionGuard

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3359 · prototype

```
FGCReconstructionGuard::FGCReconstructionGuard()
```

Явное объявление · строки 3359–3359

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1248369"></a>

## FGCReconstructionGuard::~FGCReconstructionGuard

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3360 · function

```
FGCReconstructionGuard::~FGCReconstructionGuard()
```

AST · строки 3360–3363

```
3362 Вызывает checkf(LockType == EReconstructionLockType::None, TEXT("FGCReconstructionGuard has not been unlocked"))
```

<a id="sym-1248370"></a>

## FGCReconstructionGuard::Lock

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3365 · function

```
void FGCReconstructionGuard::Lock()
```

AST с фрагментами · строки 3365–3383

```
3367 Операция — UE_AUTORTFM_OPEN { if (!FGCCSyncObject::Get().IsGCLocked()) // GC lock doesn't support recursive locks atm { FGCCSyncObject::Get().GCLock(); LockType = EReconstructionLockType::GC; } else { LockType = EReconstructionLockType::None; } }
3379 Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { this->Unlock(); })
```

<a id="sym-1248371"></a>

## FGCReconstructionGuard::Lock::__anon2974fa420e02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3380 · function

```
FGCReconstructionGuard::Lock::__anon2974fa420e02
```

Лямбда AST · строки 3380–3382

```
3379 Захват лямбды — [this]
3381 Вызывает this->Unlock()
```

<a id="sym-1248372"></a>

## FGCReconstructionGuard::Unlock

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3384 · function

```
void FGCReconstructionGuard::Unlock()
```

AST с фрагментами · строки 3384–3395

```
3386 Операция — UE_AUTORTFM_OPEN { if (LockType == EReconstructionLockType::GC) { FGCCSyncObject::Get().GCUnlock(); } LockType = EReconstructionLockType::None; }
3394 Вызывает AutoRTFM::PopOnAbortHandler(this)
```

<a id="sym-1248373"></a>

## __anon2974fa420f11::TryGetRemoteObjectOverrides

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3401 · function

```
FORCENOINLINE void __anon2974fa420f11::TryGetRemoteObjectOverrides(FName InName,UObject * InOuter,int32 & InOutSerialNumber,FRemoteObjectId & InOutRemoteId)
```

AST · строки 3401–3426

```
3403 Объявляет — using namespace UE::RemoteObject::Serialization;
3405 Объявляет — FRemoteObjectConstructionOverridesStack& OverridesStack = FRemoteObjectConstructionOverridesStack::Get();
3406 Если (!OverridesStack.IsEmpty())
3412   Если (const FRemoteObjectConstructionParams* ConstructionOverrides = OverridesStack.Find(InName, InOuter))
3414     Если (ConstructionOverrides->SerialNumber != 0)
3416       Вызывает checkf(InOutSerialNumber == 0 || InOutSerialNumber == ConstructionOverrides->SerialNumber, TEXT("Attempting to override valid SerialNumber of %s.%s (%d -> %d)"), *GetPathNameSafe(InOuter), *InName.ToString(), InOutSerialNumber, ConstructionOverrides->SerialNumber)
3417       Записывает в InOutSerialNumber значение ConstructionOverrides->SerialNumber
3419     Если (ConstructionOverrides->RemoteId.IsValid())
3421       Вызывает checkf(!InOutRemoteId.IsValid() || InOutRemoteId == ConstructionOverrides->RemoteId, TEXT("Attempting to override valid RemoteId of %s.%s (%s -> %s)"), *GetPathNameSafe(InOuter), *InName.ToString(), *InOutRemoteId.ToString(), *ConstructionOverrides->RemoteId.ToString())
3422       Записывает в InOutRemoteId значение ConstructionOverrides->RemoteId
```

<a id="sym-1248374"></a>

## StaticAllocateObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3431 · function

```
UE_AUTORTFM_ASSUME_SAFE UObject * StaticAllocateObject(const UClass * InClass,UObject * InOuter,FName InName,EObjectFlags InFlags,EInternalObjectFlags InternalSetFlags,bool bCanRecycleSubobjects,bool * bOutRecycledSubobject,UPackage * ExternalPackage,int32 SerialNumber,FRemoteObjectId RemoteId,FGCReconstructionGuard * GCGuard)
```

AST с фрагментами · строки 3431–3838

```
3445 Вызывает LLM_SCOPE(ELLMTag::UObject)
3446 Вызывает LLM_SCOPE_BYTAG(UObject_StaticAllocateObject)
3449 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
3450   Объявляет — FName LLMScope_Name;
3451   Объявляет — FString LLMClassNameString;
3452   Если (FLowLevelMemTracker::Get().IsTagSetActive(ELLMTagSet::UObjectClasses))
3454     Записывает в LLMClassNameString значение FString::Printf(TEXT("UObject/%s"), *InClass->GetName())
3455     Записывает в LLMScope_Name значение *LLMClassNameString
3457   Вызывает LLM_SCOPE_DYNAMIC(LLMScope_Name, ELLMTracker::Default, ELLMTagSet::UObjectClasses, FLLMDynamicTagConstructorStatString(LLMClassNameString))
3460 Вызывает SCOPE_CYCLE_COUNTER(STAT_AllocateObject)
3461 Вызывает checkSlow(InOuter != INVALID_OBJECT)
3462 Вызывает check(InClass && InClass->ClassWithin && InClass->ClassConstructor)
3464 Объявляет — const bool bCreatingCDO = (InFlags & RF_ClassDefaultObject) != 0 && (InFlags & RF_ImmutableDefaultObject) == 0;
3465 Объявляет — const bool bCreatingArchetype = (InFlags & RF_ArchetypeObject) != 0;
3466 Ветка препроцессора — #if WITH_EDITOR
3467   Если (GIsEditor)
3469     Если (StaticAllocateObjectErrorTests(InClass,InOuter,InName,InFlags))
3471       Возвращает NULL
3474   Фрагмент с неоднозначным синтаксисом — else
3478 Вызывает checkf(!FScopedAllowAbstractClassAllocation::IsDisallowedAbstractClass(InClass, InFlags), TEXT("Unable to create new object: %s %s.%s. Creating an instance of an abstract class is not allowed!"), *GetNameSafe(InClass), *GetPathNameSafe(InOuter), *InName.ToString())
3480 Вызывает check(bCreatingCDO || bCreatingArchetype || !InOuter || InOuter->IsA(InClass->ClassWithin))
3481 Вызывает check(InOuter || (InClass == UPackage::StaticClass() && InName != NAME_None))
3484 Вызывает checkf(!IsGarbageCollectingAndLockingUObjectHashTables(), TEXT("Unable to create new object: %s %s.%s. Creating UObjects while Collecting Garbage is not allowed!"), *GetNameSafe(InClass), *GetPathNameSafe(InOuter), *InName.ToString())
3487 Если (bCreatingCDO)
3489   Вызывает check(InClass->GetClass())
3490   Вызывает ensureMsgf(!GIsDuplicatingClassForReinstancing || InClass->HasAnyClassFlags(CLASS_Native), TEXT("GIsDuplicatingClassForReinstancing %d InClass %s"), (int)GIsDuplicatingClassForReinstancing, *InClass->GetPathName())
3491   Записывает в InName значение InClass->GetDefaultObjectName()
3493   Обновляет InFlags операцией &= с ~(RF_NeedPostLoad|RF_NeedPostLoadSubobjects)
3496 Объявляет — UObject* Obj = NULL;
3497 Если (InName == NAME_None)
3499   Фрагмент с неоднозначным синтаксисом — UE_AUTORTFM_OPEN {
3501   Ветка препроцессора — #if WITH_EDITOR
3502     Если ( GetOutputCookingWarnings() && GetTransientPackage() != InOuter->GetOutermost() )
3504       Записывает в InName значение MakeUniqueObjectName(InOuter, InClass, NAME_UniqueObjectNameForCooking)
3506     Фрагмент с неоднозначным синтаксисом — else
3509   Записывает в InName значение MakeUniqueObjectName(InOuter, InClass)
3511 Операция — ;
```

<a id="sym-1248375"></a>

## UObject::PostReinitProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3842 · function

```
void UObject::PostReinitProperties()
```

AST · строки 3842–3844

```
3843 Пустое тело функции.
```

<a id="sym-1248376"></a>

## UObject::PostInitProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3846 · function

```
void UObject::PostInitProperties()
```

AST с фрагментами · строки 3846–3869

```
3848 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3849   Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
3853   Операция — UE_AUTORTFM_OPEN { ThreadContext.PostInitPropertiesCheck.Push(this); }
3857   Вызывает AutoRTFM::PushOnAbortHandler(&ThreadContext.PostInitPropertiesCheck, [this] { UObject* Popped = FUObjectThreadContext::Get().PostInitPropertiesCheck.Pop(); check(this == Popped); })
3864 Вызывает GetClass()->CreatePersistentUberGraphFrame(this, true)
3865 Если (FOverridableManager* Manager = FOverridableManager::TryGet())
3867   Вызывает Manager->ClearOverrides(this)
```

<a id="sym-1248377"></a>

## UObject::PostInitProperties::__anon2974fa421002

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3858 · function

```
UObject::PostInitProperties::__anon2974fa421002
```

Лямбда AST · строки 3858–3861

```
3857 Захват лямбды — [this]
3859 Объявляет — UObject* Popped = FUObjectThreadContext::Get().PostInitPropertiesCheck.Pop();
3860 Вызывает check(this == Popped)
```

<a id="sym-1248378"></a>

## UObject::UObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3874 · function

```
UE_AUTORTFM_ALWAYS_OPEN_NO_SANITIZER UObject::UObject()
```

AST · строки 3874–3888

```
3876 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
3877   Вызывает checkf(UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(this).IsValid(), TEXT("Constructing an object %s with an invalid RemoteId. Did UObjectBase() constructor reset it?"), *GetPathName())
3880 Вызывает EnsureNotRetrievingVTablePtr()
3882 Объявляет — FObjectInitializer* ObjectInitializerPtr = FUObjectThreadContext::Get().TopInitializer();
3883 Вызывает UE_CLOGF(!ObjectInitializerPtr, LogUObjectGlobals, Fatal, "%ls is not being constructed with NewObject.", *GetName())
3884 Объявляет — FObjectInitializer& ObjectInitializer = *ObjectInitializerPtr;
3885 Вызывает UE_CLOGF(ObjectInitializer.Obj != nullptr && ObjectInitializer.Obj != this, LogUObjectGlobals, Fatal, "UObject() constructor called but it's not the object that's currently being constructed with NewObject. Maybe you are trying to construct it on the stack, which is not supported.")
3886 Записывает в const_cast<FObjectInitializer&>(ObjectInitializer).Obj значение this
3887 Вызывает const_cast<FObjectInitializer&>(ObjectInitializer).FinalizeSubobjectClassInitialization()
```

<a id="sym-1248379"></a>

## UObject::UObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3893 · function

```
UE_AUTORTFM_ALWAYS_OPEN_NO_SANITIZER UObject::UObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3893–3904

```
3895 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
3896   Вызывает checkf(UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(this).IsValid(), TEXT("Constructing an object %s with an invalid RemoteId. Did UObjectBase() constructor reset it?"), *GetPathName())
3899 Вызывает EnsureNotRetrievingVTablePtr()
3901 Вызывает UE_CLOGF(ObjectInitializer.Obj != nullptr && ObjectInitializer.Obj != this, LogUObjectGlobals, Fatal, "UObject(const FObjectInitializer&) constructor called but it's not the object that's currently being constructed with NewObject. Maybe you are trying to construct it on the stack, which is not supported.")
3902 Записывает в const_cast<FObjectInitializer&>(ObjectInitializer).Obj значение this
3903 Вызывает const_cast<FObjectInitializer&>(ObjectInitializer).FinalizeSubobjectClassInitialization()
```

<a id="sym-1248380"></a>

## __anon2974fa421102

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3921 · function

```
__anon2974fa421102()
```

Лямбда AST · строки 3921–3921

```
3921 Захват лямбды — []
3921 Пустое тело функции.
```

<a id="sym-1248381"></a>

## FObjectInitializer::FObjectInitializer

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3915 · function

```
FObjectInitializer::FObjectInitializer()
```

AST · строки 3915–3924

```
3916 Инициализирует — : Obj(nullptr) , ObjectArchetype(nullptr) , bCopyTransientsFromClassDefaults(false) , bShouldInitializePropsFromArchetype(false) , InstanceGraph(nullptr) , PropertyInitCallback([](){})
3923 Вызывает Construct_Internal()
```

<a id="sym-1248382"></a>

## FObjectInitializer::FObjectInitializer

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3926 · function

```
FObjectInitializer::FObjectInitializer(UObject * InObj,const FStaticConstructObjectParameters & StaticConstructParams)
```

AST · строки 3926–3940

```
3927 Инициализирует — : Obj(InObj) , ObjectArchetype(StaticConstructParams.Template) , bCopyTransientsFromClassDefaults(StaticConstructParams.bCopyTransientsFromClassDefaults) , bShouldInitializePropsFromArchetype(true) , InstanceGraph(StaticConstructParams.InstanceGraph) , PropertyInitCallback(StaticConstructParams.PropertyInitCallback)
3934 Если (StaticConstructParams.SubobjectOverrides)
3936   Записывает в SubobjectOverrides значение *StaticConstructParams.SubobjectOverrides
3939 Вызывает Construct_Internal()
```

<a id="sym-1248383"></a>

## __anon2974fa421202

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3949 · function

```
__anon2974fa421202()
```

Лямбда AST · строки 3949–3949

```
3949 Захват лямбды — []
3949 Пустое тело функции.
```

<a id="sym-1248384"></a>

## FObjectInitializer::FObjectInitializer

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3942 · function

```
FObjectInitializer::FObjectInitializer(UObject * InObj,UObject * InObjectArchetype,EObjectInitializerOptions InOptions,struct FObjectInstancingGraph * InInstanceGraph)
```

AST · строки 3942–3952

```
3943 Инициализирует — : Obj(InObj) , ObjectArchetype(InObjectArchetype) // if the SubobjectRoot NULL, then we want to copy the transients from the template, otherwise we are doing a duplicate and we want to copy the transients from the class defaults , bCopyTransientsFromClassDefaults(!!(InOptions & EObjectInitializerOptions::CopyTransientsFromClassDefaults)) , bShouldInitializePropsFromArchetype(!!(InOptions & EObjectInitializerOptions::InitializeProperties)) , InstanceGraph(InInstanceGraph) , PropertyInitCallback([](){})
3951 Вызывает Construct_Internal()
```

<a id="sym-1248385"></a>

## FObjectInitializer::Construct_Internal

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3954 · function

```
void FObjectInitializer::Construct_Internal()
```

AST с фрагментами · строки 3954–4005

```
3956 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
3960 Операция — UE_AUTORTFM_OPEN { // Mark we're in the constructor now. ThreadContext.IsInConstructor++
3964 Записывает в LastConstructedObject значение ThreadContext.ConstructedObject
3965 Записывает в ThreadContext.ConstructedObject значение Obj
3966 Вызывает ThreadContext.PushInitializer(this)
```

<a id="sym-1248386"></a>

## FObjectInitializer::Construct_Internal::__anon2974fa421302

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3969 · function

```
FObjectInitializer::Construct_Internal::__anon2974fa421302
```

Лямбда AST · строки 3969–3974

```
3968 Захват лямбды — [this]
3970 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
3971 Операция — ThreadContext.IsInConstructor--
3972 Вызывает check(ThreadContext.IsInConstructor >= 0)
3973 Записывает в ThreadContext.ConstructedObject значение LastConstructedObject
```

<a id="sym-1248387"></a>

## FObjectInitializer::Construct_Internal::__anon2974fa421402

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 3976 · function

```
FObjectInitializer::Construct_Internal::__anon2974fa421402
```

Лямбда AST · строки 3976–3980

```
3975 Захват лямбды — [this]
3977 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
3978 Вызывает check(ThreadContext.TopInitializer() == this)
3979 Вызывает ThreadContext.PopInitializer()
```

<a id="sym-1248388"></a>

## FObjectInitializer::OnGCObjectCreated

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4008 · function

```
void FObjectInitializer::OnGCObjectCreated(FGCObject * InGCObject)
```

AST · строки 4008–4020

```
4010 Вызывает check(Obj)
4011 Объявляет — uint8* ObjectAddress = (uint8*)Obj;
4012 Объявляет — uint8* GCObjectAddress = (uint8*)InGCObject;
4015 Если (GCObjectAddress >= ObjectAddress && GCObjectAddress < (ObjectAddress + Obj->GetClass()->GetPropertiesSize()))
4018   Вызывает CreatedGCObjects.Add(InGCObject)
```

<a id="sym-1248389"></a>

## FObjectInitializer::~FObjectInitializer

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4026 · function

```
FObjectInitializer::~FObjectInitializer()
```

AST с фрагментами · строки 4026–4131

```
4028 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4029   Если (OnGCObjectCreatedHandle.IsValid())
4031     Вызывает FGCObject::GGCObjectReferencer->GetGCObjectAddedDelegate().Remove(OnGCObjectCreatedHandle)
4032     Перебор — for (FGCObject* CreatedObj : CreatedGCObjects)
4036       Вызывает UE_LOGF(LogUObjectGlobals, Warning, "Class %ls contains an FGCObject (%ls) member or is derived from it", *Obj->GetClass()->GetPathName(), *CreatedObj->GetReferencerName())
4041 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
4043 Фрагмент с неоднозначным синтаксисом — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING if (!bIsDeferredInitializer) { #endif // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING // Always write to FUObjectThreadContext from the open, as writing to a // memory location in both the open and closed within the same transaction // can lead to state corruption. AutoRTFM::PopOnAbortHandler(&ThreadContext.IsInConstructor); UE_AUTORTFM_OPEN { // Let the FObjectFinders know we left the constructor. ThreadContext.IsInConstructor--; check(ThreadContext.IsInConstructor >= 0); ThreadContext.ConstructedObject = LastConstructedObject; }; check(Obj != nullptr); #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING } else if (Obj == nullptr) { // the deferred initialization has already been ran, we clear Obj once // PostConstructInit() has been executed return; } #endif // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING // At this point the object has had its native constructor called so it's safe to be used
	Obj->ClearInternalFlags(EInternalObjectFlags::PendingConstruction);

	const bool bIsCDO = Obj->HasAnyFlags(RF_ClassDefaultObject);
	UClass* Class = Obj->GetClass();

	if ( Class != UObject::StaticClass() )
	{
		// InClass->GetClass() == NULL when InClass hasn't been fully initialized yet (during static registration) if ( !ObjectArchetype && Class->GetClass() ) { ObjectArchetype = Class->GetDefaultObject(); } } else if (bIsCDO) { // for the Object CDO, make sure that we do not use an archetype check(ObjectArchetype == nullptr); } #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING bool bIsPostConstructInitDeferred = false; if (!FBlueprintSupport::IsDeferredCDOInitializationDisabled()) { if (FObjectInitializer* DeferredCopy = FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded(*this)) { DeferredCopy->bIsDeferredInitializer = true; // make sure this wasn't mistakenly pushed into ObjectInitializers
			// (the copy constructor should have been what was invoked, 
			// which doesn't push to ObjectInitializers) check(FUObjectThreadContext::Get().TopInitializer() != DeferredCopy); bIsPostConstructInitDeferred = true; } } if (!bIsPostConstructInitDeferred) #endif // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING { PostConstructInit(); } #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING // if we're not at the top of ObjectInitializers, then this is most 
	// likely a deferred FObjectInitializer that's a copy of one that was used // in a constructor (that has already been popped) // We're not popping this initializer from the stack in the same place where we decrement IsInConstructor // because we still want to be able to access the current initializer from PostConstructInit or any of its callbacks if (!bIsDeferredInitializer) #endif // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING { // Always write to FUObjectThreadContext from the open, as writing to a // memory location in both the open and closed within the same transaction // can lead to state corruption. AutoRTFM::PopOnAbortHandler(this); UE_AUTORTFM_OPEN { check(ThreadContext.TopInitializer() == this); ThreadContext.PopInitializer(); }; }
```

<a id="sym-1248390"></a>

## FObjectInitializer::PostConstructInit

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4134 · function

```
UE_AUTORTFM_ASSUME_SAFE void FObjectInitializer::PostConstructInit()
```

AST с фрагментами · строки 4134–4376

```
4138 Если (Obj == nullptr)
4140   Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
4141     Вызывает checkf(Obj != nullptr, TEXT("Looks like you're attempting to run FObjectInitializer::PostConstructInit() twice, and that should never happen."))
4143   Завершает вызов без значения
4146 Вызывает SCOPE_CYCLE_COUNTER(STAT_PostConstructInitializeProperties)
4147 Объявляет — const bool bIsCDO = Obj->HasAnyFlags(RF_ClassDefaultObject) && !Obj->HasAnyFlags(RF_ImmutableDefaultObject);
4148 Объявляет — UClass* Class = Obj->GetClass();
4149 Объявляет — UClass* SuperClass = Class->GetSuperClass();
4153 Объявляет — const bool bIsAnyKindOfCDO = Obj->HasAnyFlags(RF_ClassDefaultObject);
4154 Объявляет — TOptional<UE::ConfigAccessTracking::FIgnoreScope> IgnoreConfigAccessTracking;
4155 Если (bIsAnyKindOfCDO)
4157   Вызывает IgnoreConfigAccessTracking.Emplace()
4160 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
4161   Если (bIsDeferredInitializer)
4163     Объявляет — const bool bIsDeferredSubObject = Obj->HasAnyFlags(RF_InheritableComponentTemplate);
4164     Если (bIsDeferredSubObject)
4171       Если (ObjectArchetype->HasAnyFlags(RF_ClassDefaultObject))
4173         Записывает в ObjectArchetype значение UObject::GetArchetypeFromRequiredInfo(Class, Obj->GetOuter(), Obj->GetFName(), Obj->GetFlags())
4179     Объявляет — UClass* ArchetypeClass = ObjectArchetype->GetClass();
4180     Объявляет — const bool bSuperHasBeenRegenerated = ArchetypeClass->HasAnyClassFlags(CLASS_NewerVersionExists);
4181     Ветка препроцессора — #if USE_DEFERRED_DEPENDENCY_CHECK_VERIFICATION_TESTS
4182       Вызывает check(bIsCDO || bIsDeferredSubObject)
4183       Вызывает check(ObjectArchetype->GetOutermost() != GetTransientPackage())
4184       Вызывает check(!bIsCDO || (ArchetypeClass == SuperClass && !bSuperHasBeenRegenerated))
4187     Если ( !ensureMsgf(!bSuperHasBeenRegenerated, TEXT("The archetype for %s has been regenerated, we cannot properly initialize inherited properties, as the class layout may have changed."), *Obj->GetName()) )
4194       Цикл — for (int32 SubObjIndex = ComponentInits.SubobjectInits.Num() - 1; SubObjIndex >= 0; --SubObjIndex)
4196         Объявляет — FSubobjectsToInit::FSubobjectInit& SubObjInitInfo = ComponentInits.SubobjectInits[SubObjIndex];
4197         Объявляет — const FName SubObjName = SubObjInitInfo.Subobject->GetFName();
4199         Объявляет — UObject* OuterArchetype = SubObjInitInfo.Subobject->GetOuter()->GetArchetype();
4200         Объявляет — UObject* NewTemplate = OuterArchetype->GetClass()->GetDefaultSubobjectByName(SubObjName);
4202         Если (ensure(NewTemplate != nullptr))
4204           Записывает в SubObjInitInfo.Template значение NewTemplate
4206         Иначе
4208           Вызывает ComponentInits.SubobjectInits.RemoveAtSwap(SubObjIndex)
4215 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4216   Если (bUseAnnotationsForPropertyInitializedStateTracking)
4220     Если (UClass* ClassClass = Class->GetClass(); ClassClass && ClassClass->IsChildOf<UVerseClass>())
4222       Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::CloseIfTransactional([&] { UE::FInitializedPropertyValueState(Obj).ActivateTracking(); });
4226       Вызывает check(Status == AutoRTFM::ETransactionStatus::Executing)
4231 Вызывает UE::CoreUObject::Private::ConstructPartials(*Class, Obj)
4233 Если (bShouldInitializePropsFromArchetype)
4235   Объявляет — UClass* BaseClass = (bIsCDO && !GIsDuplicatingClassForReinstancing) ? SuperClass : Class;
4236   Если (BaseClass == NULL)
4238     Вызывает check(Class==UObject::StaticClass())
4239     Записывает в BaseClass значение Class
4242   Объявляет — UObject* Defaults = ObjectArchetype ? ObjectArchetype : BaseClass->GetDefaultObject(false);
4243   Вызывает InitProperties(Obj, BaseClass, Defaults, bCopyTransientsFromClassDefaults)
4246 Объявляет — const bool bAllowInstancing = IsInstancingAllowed();
4247 Объявляет — bool bNeedSubobjectInstancing = InitSubobjectProperties(bAllowInstancing);
4250 Если (ObjectRestoreAfterInitProps != nullptr)
4252   Вызывает ObjectRestoreAfterInitProps->Restore()
4253   Операция — delete ObjectRestoreAfterInitProps
4254   Записывает в ObjectRestoreAfterInitProps значение nullptr
4257 Объявляет — bool bNeedInstancing = false;
4259 Фрагмент с неоднозначным синтаксисом — #if !USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING if (!Obj->HasAnyFlags(RF_NeedLoad)) #else // we defer this initialization in special set of cases (when Obj is a CDO // and its parent hasn't been serialized yet)... in those cases, Obj (the 
	// CDO) wouldn't have had RF_NeedLoad set (not yet, because it is created // from Class->GetDefualtObject() without that flag); since we've deferred
	// all this, it is likely that this flag is now present... these steps 
	// (specifically sub-object instancing) is important for us to run on the
	// CDO, so we allow all this when the bIsDeferredInitializer is true as well
	if (!Obj->HasAnyFlags(RF_NeedLoad) || bIsDeferredInitializer)
#endif // !USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
	{
		if (bIsCDO || Class->HasAnyClassFlags(CLASS_PerObjectConfig))
		{
			Obj->LoadConfig(NULL, NULL, bIsCDO ? UE::LCPF_ReadParentSections : UE::LCPF_None);
		}
		if (bAllowInstancing)
		{
			// Instance subobject templates for non-cdo blueprint classes or when using non-CDO template.
			const bool bInitPropsWithArchetype = Class->GetDefaultObject(false) == NULL || Class->GetDefaultObject(false) != ObjectArchetype || Class->HasAnyClassFlags(CLASS_CompiledFromBlueprint);
			if ((!bIsCDO || bShouldInitializePropsFromArchetype) && Class->HasAnyClassFlags(CLASS_HasInstancedReference) && bInitPropsWithArchetype)
			{
				// Only blueprint generated CDOs can have their subobjects instanced.
				check(!bIsCDO || !Class->HasAnyClassFlags(CLASS_Intrinsic|CLASS_Native));

				bNeedInstancing = true;
			}
		}
	}

	// Allow custom property initialization to happen before PostInitProperties is called
	if (PropertyInitCallback)
	{
		PropertyInitCallback();
	}

	// After the call to `PropertyInitCallback` to allow the callback to modify the instancing graph
	if (bNeedInstancing || bNeedSubobjectInstancing)
	{
		InstanceSubobjects(Class, bNeedInstancing, bNeedSubobjectInstancing);
	}

	// Make sure subobjects knows that they had their properties overwritten
	for (int32 Index = 0; Index < ComponentInits.SubobjectInits.Num(); Index++)
	{
		SCOPE_CYCLE_COUNTER(STAT_PostReinitProperties);
		UObject* Subobject = ComponentInits.SubobjectInits[Index].Subobject;
		Subobject->PostReinitProperties();
	}

	for (TFunction<void()>& Callback : PropertyPostInitCallbacks)
	{
		if (Callback)
		{
			Callback();
		}
	}

	{
		SCOPE_CYCLE_COUNTER(STAT_PostInitProperties);
		Obj->PostInitProperties();
	}

#if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
	FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
	// Always write to FUObjectThreadContext from the open, as writing to a
	// memory location in both the open and closed within the same transaction
	// can lead to state corruption.
	AutoRTFM::PopOnAbortHandler(&ThreadContext.PostInitPropertiesCheck);
	UE_AUTORTFM_OPEN
	{
		if (ThreadContext.PostInitPropertiesCheck.IsEmpty() || ThreadContext.PostInitPropertiesCheck.Pop() != Obj)
		{
			UE_LOGF(LogUObjectGlobals, Fatal, "%ls failed to route PostInitProperties. Call Super::PostInitProperties() in %ls::PostInitProperties().", *Obj->GetClass()->GetName(), *Obj->GetClass()->GetName());
		}
	};
#endif // !(UE_BUILD_SHIPPING || UE_BUILD_TEST)

	// Only invoke the class initializer if subobject instancing is enabled. Since object properties may have been default-initialized to
	// reference archetypes before instancing, archetypes could end up being mutated by compiled bytecode if executed before fixup occurs.
	if (bAllowInstancing)
	{
		Class->PostInitInstance(Obj, InstanceGraph);
	}

#if !USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
	if (!Obj->HasAnyFlags(RF_NeedLoad) 
#else 
	// we defer this initialization in special set of cases (when Obj is a CDO 
	// and its parent hasn't been serialized yet)... in those cases, Obj (the // CDO) wouldn't have had RF_NeedLoad set (not yet, because it is created 
	// from Class->GetDefualtObject() without that flag); since we've deferred // all this, it is likely that this flag is now present... we want to run // all this as if the object was just created, so we check // bIsDeferredInitializer as well if ( (!Obj->HasAnyFlags(RF_NeedLoad) || bIsDeferredInitializer) #endif // !USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING // if component instancing is not enabled, then we leave the components in an invalid state, which will presumably be fixed by the caller && ((InstanceGraph == NULL) || InstanceGraph->IsSubobjectInstancingEnabled())) { Obj->CheckDefaultSubobjects(); } // If we want to be able to use RF_NeedInitialization from another thread // to know that Obj is fully constructed, then on weakly order platforms we // need a fence to guarantee that the cleared flag is only visible to other threads // after the other initialization-related writes std::atomic_thread_fence(std::memory_order_release); // TSAN doesn't recognize fence yet, so use annotations. // Any pointer would do as the fence is global, but needs to be paired with TSAN_AFTER // on the same pointer before consuming any object properties. TSAN_BEFORE(Obj); Obj->ClearFlags(RF_NeedInitialization); // clear the object pointer so we can guard against running this function again Obj = nullptr;
```

<a id="sym-1248391"></a>

## FObjectInitializer::PostConstructInit::__anon2974fa421502

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4223 · function

```
FObjectInitializer::PostConstructInit::__anon2974fa421502
```

Лямбда AST · строки 4223–4225

```
4222 Захват лямбды — [&]
4224 Вызывает UE::FInitializedPropertyValueState(Obj).ActivateTracking()
```

<a id="sym-1248392"></a>

## FObjectInitializer::IsInstancingAllowed

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4378 · function

```
bool FObjectInitializer::IsInstancingAllowed() const
```

AST · строки 4378–4381

```
4380 Возвращает (InstanceGraph == NULL) || InstanceGraph->IsSubobjectInstancingEnabled()
```

<a id="sym-1248393"></a>

## FObjectInitializer::InitSubobjectProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4383 · function

```
bool FObjectInitializer::InitSubobjectProperties(bool bAllowInstancing) const
```

AST · строки 4383–4403

```
4385 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
4386   Объявляет — bool bNeedSubobjectInstancing = bAllowInstancing && bIsDeferredInitializer;
4387   Ветка препроцессора — #else
4388     Объявляет — bool bNeedSubobjectInstancing = false;
4391 Цикл — for (int32 Index = 0; Index < ComponentInits.SubobjectInits.Num(); Index++)
4393   Объявляет — UObject* Subobject = ComponentInits.SubobjectInits[Index].Subobject;
4394   Объявляет — UObject* Template = ComponentInits.SubobjectInits[Index].Template;
4395   Вызывает InitProperties(Subobject, Template->GetClass(), Template, false)
4396   Если (bAllowInstancing && !Subobject->HasAnyFlags(RF_NeedLoad))
4398     Записывает в bNeedSubobjectInstancing значение true
4402 Возвращает bNeedSubobjectInstancing
```

<a id="sym-1248394"></a>

## FObjectInitializer::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4405 · function

```
void FObjectInitializer::InstanceSubobjects(UClass * Class,bool bNeedInstancing,bool bNeedSubobjectInstancing) const
```

AST с фрагментами · строки 4405–4442

```
4407 Вызывает SCOPE_CYCLE_COUNTER(STAT_InstanceSubobjects)
4409 Объявляет — FObjectInstancingGraph TempInstancingGraph;
4410 Объявляет — FObjectInstancingGraph* UseInstancingGraph = InstanceGraph ? InstanceGraph : &TempInstancingGraph;
4412 Вызывает UseInstancingGraph->AddNewObject(Obj, ObjectArchetype)
4415 Перебор — for (const FSubobjectsToInit::FSubobjectInit& SubobjectInit : ComponentInits.SubobjectInits)
4417   Вызывает UseInstancingGraph->AddNewObject(SubobjectInit.Subobject, SubobjectInit.Template)
4419 Если (bNeedInstancing)
4421   Объявляет — UObject* Archetype = ObjectArchetype ? ObjectArchetype : Obj->GetArchetype();
4422   Вызывает Class->InstanceSubobjectTemplates(Obj, Archetype, Archetype ? Archetype->GetClass() : NULL, Obj, UseInstancingGraph)
4424 Если (bNeedSubobjectInstancing)
4427   Цикл — for (int32 Index = 0; Index < ComponentInits.SubobjectInits.Num(); Index++)
4429     Объявляет — UObject* Subobject = ComponentInits.SubobjectInits[Index].Subobject;
4430     Объявляет — UObject* Template = ComponentInits.SubobjectInits[Index].Template;
4432     Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
4433       Если ( !Subobject->HasAnyFlags(RF_NeedLoad) || bIsDeferredInitializer )
4435         Если ( !Subobject->HasAnyFlags(RF_NeedLoad) )
4435           Операция — 
4438     Вызывает Subobject->GetClass()->InstanceSubobjectTemplates(Subobject, Template, Template->GetClass(), Subobject, UseInstancingGraph)
```

<a id="sym-1248395"></a>

## FObjectInitializer::GetClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4444 · function

```
UClass * FObjectInitializer::GetClass() const
```

Возвращает результат Obj->GetClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4444–4447

```
4446 Возвращает Obj->GetClass()
```

<a id="sym-1248396"></a>

## FObjectInitializer::InitProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4450 · function

```
void FObjectInitializer::InitProperties(UObject * Obj,UClass * DefaultsClass,UObject * DefaultData,bool bCopyTransientsFromClassDefaults)
```

AST · строки 4450–4579

```
4452 Вызывает SCOPE_CYCLE_COUNTER(STAT_InitProperties)
4454 Вызывает check(DefaultsClass && Obj)
4456 Если (FOverridableManager* Manager = FOverridableManager::TryGet())
4458   Вызывает Manager->InheritEnabledFrom(Obj, DefaultData)
4461 Объявляет — UClass* Class = Obj->GetClass();
4464 Объявляет — bool bNeedInitialize = !Class->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic);
4467 Объявляет — bool bCanUsePostConstructLink = !bCopyTransientsFromClassDefaults && DefaultsClass == Class;
4469 Если (Obj->HasAnyFlags(RF_NeedLoad))
4471   Записывает в bCopyTransientsFromClassDefaults значение false
4474 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4475   Объявляет — UE::FInitializedPropertyValueState InitializedState(Obj);
4476   Объявляет — auto SetUpPropertyInitializedFlag = [InitializedState, bTrackInitializedProperties = InitializedState.IsTracking()](UObject* Defaults, FProperty* Property) mutable { if (bTrackInitializedProperties) { UE::FInitializedPropertyValueState DefaultsInitializedState(Defaults); const bool bTrackingDefaults = DefaultsInitializedState.IsTracking(); for (int32 ArrayIndex = 0; ArrayIndex < Property->ArrayDim; ++ArrayIndex) { // A required property is only initialized if the copied default is initialized. const bool bInitialized = !Property->HasAllPropertyFlags(CPF_RequiredParm) || (bTrackingDefaults && DefaultsInitializedState.IsSet(Property, ArrayIndex)); InitializedState.SetTo(bInitialized, Property, ArrayIndex); } } };
4492 Если (!bNeedInitialize && bCanUsePostConstructLink)
4497   Если (DefaultData)
4499     Если (Class->GetDefaultObject(false) != DefaultData)
4501       Цикл — for (FProperty* P = Class->PropertyLink; P; P = P->PropertyLinkNext)
4503         Объявляет — bool bIsTransient = P->HasAnyPropertyFlags(CPF_Transient | CPF_DuplicateTransient | CPF_NonPIEDuplicateTransient);
4504         Если (!bIsTransient || !P->ContainsInstancedObjectProperty())
4506           Если (P->IsInContainer(DefaultsClass))
4508             Вызывает P->CopyCompleteValue_InContainer(Obj, DefaultData)
4509             Ветка препроцессора — #if WITH_EDITORONLY_DATA
4510               Вызывает SetUpPropertyInitializedFlag(DefaultData, P)
4516     Иначе
4519       Цикл — for (FProperty* P = Class->PostConstructLink; P; P = P->PostConstructLinkNext)
4521         Объявляет — bool bIsTransient = P->HasAnyPropertyFlags(CPF_Transient | CPF_DuplicateTransient | CPF_NonPIEDuplicateTransient);
4522         Если (!bIsTransient || !P->ContainsInstancedObjectProperty())
4524           Если (P->IsInContainer(DefaultsClass))
4526             Вызывает P->CopyCompleteValue_InContainer(Obj, DefaultData)
4527             Ветка препроцессора — #if WITH_EDITORONLY_DATA
4528               Вызывает SetUpPropertyInitializedFlag(DefaultData, P)
4536 Иначе
4539   Обновляет bCanUsePostConstructLink операцией &= с (DefaultData == Class->GetDefaultObject(false))
4541   Объявляет — UObject* ClassDefaults = bCopyTransientsFromClassDefaults ? DefaultsClass->GetDefaultObject() : NULL;
4543   Цикл — for (FProperty* P = bCanUsePostConstructLink ? Class->PostConstructLink : Class->PropertyLink; P; P = bCanUsePostConstructLink ? P->PostConstructLinkNext : P->PropertyLinkNext)
4545     Если (bNeedInitialize)
4547       Записывает в bNeedInitialize значение InitNonNativeProperty(P, Obj)
4550     Объявляет — bool bIsTransient = P->HasAnyPropertyFlags(CPF_Transient | CPF_DuplicateTransient | CPF_NonPIEDuplicateTransient);
4551     Если (!bIsTransient || !P->ContainsInstancedObjectProperty())
4553       Если (bCopyTransientsFromClassDefaults && bIsTransient)
4557         Вызывает P->CopyCompleteValue_InContainer(Obj, ClassDefaults)
4558         Ветка препроцессора — #if WITH_EDITORONLY_DATA
4559           Вызывает SetUpPropertyInitializedFlag(ClassDefaults, P)
4562       Иначе
4562         Если (P->IsInContainer(DefaultsClass))
4564           Вызывает P->CopyCompleteValue_InContainer(Obj, DefaultData)
4565           Ветка препроцессора — #if WITH_EDITORONLY_DATA
4566             Вызывает SetUpPropertyInitializedFlag(DefaultData, P)
4573   Если (bCanUsePostConstructLink)
4576     Вызывает Class->InitPropertiesFromCustomList((uint8*)Obj, (uint8*)DefaultData)
```

<a id="sym-1248397"></a>

## FObjectInitializer::InitProperties::__anon2974fa421602

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4477 · function

```
FObjectInitializer::InitProperties::__anon2974fa421602(UObject* Defaults, FProperty* Property)
```

Лямбда AST · строки 4477–4489

```
4476 Захват лямбды — [InitializedState, bTrackInitializedProperties = InitializedState.IsTracking()]
4478 Если (bTrackInitializedProperties)
4480   Объявляет — UE::FInitializedPropertyValueState DefaultsInitializedState(Defaults);
4481   Объявляет — const bool bTrackingDefaults = DefaultsInitializedState.IsTracking();
4482   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < Property->ArrayDim; ++ArrayIndex)
4485     Объявляет — const bool bInitialized = !Property->HasAllPropertyFlags(CPF_RequiredParm) || (bTrackingDefaults && DefaultsInitializedState.IsSet(Property, ArrayIndex));
4486     Вызывает InitializedState.SetTo(bInitialized, Property, ArrayIndex)
```

<a id="sym-1248398"></a>

## FObjectInitializer::FOverrides::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4581 · function

```
void FObjectInitializer::FOverrides::Add(FName InComponentName,const UClass * InComponentClass,const TArrayView<const FName> * InFullComponentPath)
```

Границы Ctags · строки 4581–4643

```
4583 Объявляет — auto GetSubobjectPath = [InComponentName, InFullComponentPath]() { if (InFullComponentPath) { FString SubobjectPath; for (FName SubobjectName : *InFullComponentPath) { SubobjectPath += (SubobjectPath.IsEmpty() ? TEXT("") : TEXT(".")); SubobjectPath += SubobjectName.ToString(); } return SubobjectPath; } return InComponentName.ToString(); };
4599 Объявляет — const int32 Index = Find(InComponentName);
4600 Если (Index == INDEX_NONE)
4602   Объявляет — FOverride& Override = Overrides.Emplace_GetRef(FOverride(InComponentName));
4603   Записывает в Override.ComponentClass значение InComponentClass
4604   Записывает в Override.bDoNotCreate значение (InComponentClass == nullptr)
4606 Иначе
4606   Если (InComponentClass)
4608     Если (Overrides[Index].ComponentClass)
4611       Если (!IsLegalOverride(Overrides[Index].ComponentClass, InComponentClass))
4613         Вызывает UE_LOGF(LogUObjectGlobals, Error, "%ls is not a legal override for component %ls because it does not derive from %ls. Will use %ls when constructing component.", *Overrides[Index].ComponentClass->GetFullName(), *GetSubobjectPath(), *InComponentClass->GetFullName(), *InComponentClass->GetFullName())
4616         Записывает в Overrides[Index].ComponentClass значение InComponentClass
4619     Иначе
4623       Записывает в Overrides[Index].ComponentClass значение InComponentClass
4626   Иначе
4630     Если (Overrides[Index].ComponentClass)
4632       Вызывает UE_LOGF(LogUObjectGlobals, Error, "%ls is not a legal override for component %ls because a parent class is marking it do not create.", *Overrides[Index].ComponentClass->GetFullName(), *GetSubobjectPath())
4635     Если (Overrides[Index].SubOverrides)
4637       Вызывает UE_LOGF(LogUObjectGlobals, Error, "Component %ls has recorded nested subobject overrides, but won't be created because a parent class is marking it do not create.", *GetSubobjectPath())
4641     Записывает в Overrides[Index].bDoNotCreate значение true
```

<a id="sym-1248399"></a>

## FObjectInitializer::FOverrides::Add::__anon2974fa421702

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4584 · function

```
FObjectInitializer::FOverrides::Add::__anon2974fa421702()
```

Лямбда AST · строки 4584–4597

```
4583 Захват лямбды — [InComponentName, InFullComponentPath]
4585 Если (InFullComponentPath)
4587   Объявляет — FString SubobjectPath;
4588   Перебор — for (FName SubobjectName : *InFullComponentPath)
4590     Обновляет SubobjectPath операцией += с (SubobjectPath.IsEmpty() ? TEXT("") : TEXT("."))
4591     Обновляет SubobjectPath операцией += с SubobjectName.ToString()
4593   Возвращает SubobjectPath
4596 Возвращает InComponentName.ToString()
```

<a id="sym-1248400"></a>

## FObjectInitializer::FOverrides::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4645 · function

```
void FObjectInitializer::FOverrides::Add(FStringView InComponentPath,const UClass * InComponentClass)
```

Границы Ctags · строки 4645–4659

```
4647 Объявляет — TArray<FName> ComponentPath;
4649 Объявляет — int32 PeriodIndex;
4650 Цикл с условием — while (InComponentPath.FindChar(TEXT('.'), PeriodIndex))
4652   Вызывает ComponentPath.Add(FName(PeriodIndex, InComponentPath.GetData()))
4653   Вызывает InComponentPath.RemovePrefix(PeriodIndex+1)
4655 Вызывает ComponentPath.Add(FName(InComponentPath.Len(), InComponentPath.GetData()))
4657 Объявляет — TArrayView<const FName> PathArrayView(ComponentPath);
4658 Вызывает Add(PathArrayView, InComponentClass, &PathArrayView)
```

<a id="sym-1248401"></a>

## FObjectInitializer::FOverrides::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4661 · function

```
void FObjectInitializer::FOverrides::Add(TArrayView<const FName> InComponentPath,const UClass * InComponentClass,const TArrayView<const FName> * InFullComponentPath)
```

Границы Ctags · строки 4661–4682

```
4663 Если (InComponentPath.Num() > 1)
4665   Объявляет — const FName ComponentName = InComponentPath[0];
4666   Объявляет — int32 Index = Find(ComponentName);
4667   Если (Index == INDEX_NONE)
4669     Записывает в Index значение Overrides.Emplace(FOverride(ComponentName))
4671   Если (!Overrides[Index].SubOverrides)
4673     Записывает в Overrides[Index].SubOverrides значение MakeUnique<FOverrides>()
4676   Вызывает Overrides[Index].SubOverrides->Add(InComponentPath.Slice(1, InComponentPath.Num()-1), InComponentClass, (InFullComponentPath ? InFullComponentPath : &InComponentPath))
4678 Иначе
4680   Вызывает Add(InComponentPath[0], InComponentClass, (InFullComponentPath ? InFullComponentPath : &InComponentPath))
```

<a id="sym-1248402"></a>

## FObjectInitializer::FOverrides::Get

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4685 · function

```
FObjectInitializer::FOverrides::FOverrideDetails FObjectInitializer::FOverrides::Get(FName InComponentName,const UClass * ReturnType,const UClass * ClassToConstructByDefault,bool bOptional) const
```

Границы Ctags · строки 4685–4736

```
4687 Объявляет — FOverrideDetails Result;
4689 Объявляет — const int32 Index = Find(InComponentName);
4690 Если (Index == INDEX_NONE)
4692   Записывает в Result.Class значение ClassToConstructByDefault
4693   Записывает в Result.SubOverrides значение nullptr
4695 Иначе
4695   Если (Overrides[Index].bDoNotCreate && bOptional)
4697     Записывает в Result.Class значение nullptr
4698     Записывает в Result.SubOverrides значение nullptr
4700   Иначе
4700     Если (Overrides[Index].ComponentClass)
4702       Если (IsLegalOverride(Overrides[Index].ComponentClass, ReturnType))
4704         Записывает в Result.Class значение Overrides[Index].ComponentClass
4706         Если (Overrides[Index].bDoNotCreate)
4708           Вызывает UE_LOGF(LogUObjectGlobals, Error, "Ignored DoNotCreateDefaultSubobject for %ls as it's marked as required. Creating %ls.", *InComponentName.ToString(), *Result.Class->GetName())
4711       Иначе
4713         Если (Overrides[Index].bDoNotCreate)
4715           Вызывает UE_LOGF(LogUObjectGlobals, Error, "Ignored DoNotCreateDefaultSubobject for %ls as it's marked as required. Creating %ls.", *InComponentName.ToString(), *ClassToConstructByDefault->GetName())
4717         Вызывает UE_LOGF(LogUObjectGlobals, Error, "%ls is not a legal override for component %ls because it does not derive from %ls. Using %ls to construct component.", *Overrides[Index].ComponentClass->GetFullName(), *InComponentName.ToString(), *ReturnType->GetFullName(), *ClassToConstructByDefault->GetFullName())
4720         Записывает в Result.Class значение ClassToConstructByDefault
4722       Записывает в Result.SubOverrides значение Overrides[Index].SubOverrides.Get()
4724     Иначе
4726       Если (Overrides[Index].bDoNotCreate)
4728         Вызывает UE_LOGF(LogUObjectGlobals, Error, "Ignored DoNotCreateDefaultSubobject for %ls as it's marked as required. Creating %ls.", *InComponentName.ToString(), *ClassToConstructByDefault->GetName())
4731       Записывает в Result.Class значение ClassToConstructByDefault
4732       Записывает в Result.SubOverrides значение Overrides[Index].SubOverrides.Get()
4735 Возвращает Result
```

<a id="sym-1248403"></a>

## FObjectInitializer::FOverrides::IsLegalOverride

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4737 · function

```
bool FObjectInitializer::FOverrides::IsLegalOverride(const UClass * DerivedComponentClass,const UClass * BaseComponentClass)
```

Границы Ctags · строки 4737–4744

```
4739 Если (DerivedComponentClass && BaseComponentClass && !DerivedComponentClass->IsChildOf(BaseComponentClass))
4741   Возвращает false
4743 Возвращает true
```

<a id="sym-1248404"></a>

## FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4746 · function

```
void FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed(const FName SubobjectName) const
```

AST · строки 4746–4750

```
4748 Вызывает UE_CLOGF(!bSubobjectClassInitializationAllowed, LogUObjectGlobals, Fatal, "%ls.%ls: Subobject class setup is only allowed in base class constructor call (in the initialization list)", Obj ? *Obj->GetFullName() : TEXT("NULL"), *SubobjectName.GetPlainNameString())
```

<a id="sym-1248405"></a>

## FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4752 · function

```
void FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed(const FStringView SubobjectName) const
```

AST · строки 4752–4756

```
4754 Вызывает UE_CLOGF(!bSubobjectClassInitializationAllowed, LogUObjectGlobals, Fatal, "%ls.%.*ls: Subobject class setup is only allowed in base class constructor call (in the initialization list)", Obj ? *Obj->GetFullName() : TEXT("NULL"), SubobjectName.Len(), SubobjectName.GetData())
```

<a id="sym-1248406"></a>

## FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4758 · function

```
void FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed(TArrayView<const FName> SubobjectNames) const
```

AST · строки 4758–4773

```
4760 Объявляет — auto MakeSubobjectPath = [&SubobjectNames]() { FString SubobjectPath; for (FName SubobjectName : SubobjectNames) { SubobjectPath += (SubobjectPath.IsEmpty() ? TEXT("") : TEXT(".")); SubobjectPath += SubobjectName.ToString(); } return SubobjectPath; };
4771 Вызывает UE_CLOGF(!bSubobjectClassInitializationAllowed, LogUObjectGlobals, Fatal, "%ls.%ls: Subobject class setup is only allowed in base class constructor call (in the initialization list)", Obj ? *Obj->GetFullName() : TEXT("NULL"), *MakeSubobjectPath())
```

<a id="sym-1248407"></a>

## FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed::__anon2974fa421802

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4761 · function

```
FObjectInitializer::AssertIfSubobjectSetupIsNotAllowed::__anon2974fa421802()
```

Лямбда AST · строки 4761–4769

```
4760 Захват лямбды — [&SubobjectNames]
4762 Объявляет — FString SubobjectPath;
4763 Перебор — for (FName SubobjectName : SubobjectNames)
4765   Обновляет SubobjectPath операцией += с (SubobjectPath.IsEmpty() ? TEXT("") : TEXT("."))
4766   Обновляет SubobjectPath операцией += с SubobjectName.ToString()
4768 Возвращает SubobjectPath
```

<a id="sym-1248408"></a>

## CheckIsClassChildOf_Internal

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4776 · function

```
void CheckIsClassChildOf_Internal(const UClass * Parent,const UClass * Child)
```

AST · строки 4776–4781

```
4779 Вызывает checkf(Child, TEXT("NewObject called with a nullptr class object"))
4780 Вызывает checkf(Child->IsChildOf(Parent), TEXT("NewObject called with invalid class, %s must be a child of %s"), *Child->GetName(), *Parent->GetName())
```

<a id="sym-1248409"></a>

## DuplicateObject_Internal

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4784 · function

```
UObject * DuplicateObject_Internal(UClass * Class,const UObject * SourceObject,UObject * Outer,FName Name)
```

AST · строки 4784–4795

```
4786 Если (SourceObject != nullptr)
4788   Если (Outer == nullptr || Outer == INVALID_OBJECT)
4790     Записывает в Outer значение (UObject*)GetTransientOuterForRename(Class)
4792   Возвращает StaticDuplicateObject(SourceObject,Outer,Name)
4794 Возвращает nullptr
```

<a id="sym-1248410"></a>

## FStaticConstructObjectParameters::FStaticConstructObjectParameters

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4797 · function

```
FStaticConstructObjectParameters::FStaticConstructObjectParameters(const UClass * InClass)
```

AST · строки 4797–4801

```
4798 Инициализирует — : Class(InClass) , Outer((UObject*)GetTransientPackage())
4800 Пустое тело функции.
```

<a id="sym-1248411"></a>

## StaticConstructObject_Internal

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4803 · function

```
UObject * StaticConstructObject_Internal(const FStaticConstructObjectParameters & Params)
```

AST с фрагментами · строки 4803–4875

```
4805 Объявляет — const UClass* InClass = Params.Class;
4806 Объявляет — UObject* InOuter = Params.Outer;
4807 Объявляет — const FName& InName = Params.Name;
4808 Объявляет — EObjectFlags InFlags = Params.SetFlags;
4809 Объявляет — UObject* InTemplate = Params.Template;
4810 Объявляет — int32 SerialNumber = Params.SerialNumber;
4811 Объявляет — FRemoteObjectId RemoteId;
4813 Вызывает LLM_SCOPE(ELLMTag::UObject)
4814 Вызывает LLM_SCOPE_BYTAG(UObject_StaticConstructObjectInternal)
4816 Вызывает SCOPE_CYCLE_COUNTER(STAT_ConstructObject)
4817 Объявляет — UObject* Result = NULL;
4819 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4821   Объявляет — bool bCanConstruct = InOuter == nullptr || !UE::IsSavingPackage(Params.ExternalPackage ? Params.ExternalPackage : InOuter->GetPackage());
4822   Вызывает UE_CLOGF(!bCanConstruct, LogUObjectGlobals, Fatal, "Illegal call to StaticConstructObject() while serializing object data! (Object will not be saved!)")
4825 Вызывает checkf(!InTemplate || InTemplate->IsA(InClass) || (InFlags & RF_ClassDefaultObject), TEXT("StaticConstructObject %s is not an instance of class %s and it is not a CDO."), *GetFullNameSafe(InTemplate), *GetFullNameSafe(InClass))
4829 Объявляет — const bool bIsNativeClass = InClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic);
4830 Объявляет — const bool bIsNativeFromCDO = bIsNativeClass && ( !InTemplate || (InName != NAME_None && (Params.bAssumeTemplateIsArchetype || InTemplate == UObject::GetArchetypeFromRequiredInfo(InClass, InOuter, InName, InFlags))) );
4836 Объявляет — const bool bCanRecycleSubobjects = bIsNativeFromCDO && (!(InFlags & RF_DefaultSubObject) || !FUObjectThreadContext::Get().IsInConstructor);
4839 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
4840   Записывает в RemoteId значение Params.RemoteId
4843 Объявляет — FGCReconstructionGuard GCGuard;
4844 Объявляет — bool bRecycledSubobject = false;
4845 Записывает в Result значение StaticAllocateObject(InClass, InOuter, InName, InFlags, Params.InternalSetFlags, bCanRecycleSubobjects, &bRecycledSubobject, Params.ExternalPackage, SerialNumber, RemoteId, &GCGuard)
4846 Вызывает check(Result != nullptr)
4848 Если (!bRecycledSubobject)
4850   Фрагмент с неоднозначным синтаксисом — STAT(FScopeCycleCounterUObject ConstructorScope(InClass->GetFName().IsNone() ? nullptr : InClass, GET_STATID(STAT_ConstructObject)))
4850   Операция — ;
4851   Вызывает (*InClass->ClassConstructor)(FObjectInitializer(Result, Params))
4854 Вызывает GCGuard.Unlock()
4856 Если (GIsEditor && // Do not consider object creation in transaction if the object is marked as async or in being async loaded !Result->HasAnyInternalFlags(EInternalObjectFlags::Async | EInternalObjectFlags_AsyncLoading) && // Read GUndo only if not having Async flags set to avoid making TSAN unhappy that we're trying to read an unsynchronized global GUndo && (InFlags & RF_Transactional) && !(InFlags & RF_NeedLoad) && !InClass->IsChildOf(UField::StaticClass()) )
4866   Вызывает Result->MarkAsGarbage()
4867   Вызывает SaveToTransactionBuffer(Result, false)
4868   Вызывает Result->ClearGarbage()
4871 Ветка препроцессора — #if WITH_EDITOR
4872   Вызывает FCoreUObjectDelegates::OnObjectConstructed.Broadcast(Result)
4874 Возвращает Result
```

<a id="sym-1248412"></a>

## FObjectInitializer::AssertIfInConstructor

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4877 · function

```
void FObjectInitializer::AssertIfInConstructor(UObject * Outer,const TCHAR * ErrorMessage)
```

AST · строки 4877–4881

```
4879 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
4880 Вызывает UE_CLOGF(ThreadContext.IsInConstructor && Outer == ThreadContext.ConstructedObject, LogUObjectGlobals, Fatal, "%ls", ErrorMessage)
```

<a id="sym-1248413"></a>

## FObjectInitializer::Get

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4883 · function

```
FObjectInitializer & FObjectInitializer::Get()
```

Границы Ctags · строки 4883–4888

```
4885 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
4886 Вызывает UE_CLOGF(!ThreadContext.IsInConstructor, LogUObjectGlobals, Fatal, "FObjectInitializer::Get() can only be used inside of UObject-derived class constructor.")
4887 Возвращает ThreadContext.TopInitializerChecked()
```

<a id="sym-1248414"></a>

## FScopedObjectFlagMarker::SaveObjectFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4893 · function

```
void FScopedObjectFlagMarker::SaveObjectFlags()
```

AST · строки 4893–4902

```
4895 Вызывает StoredObjectFlags.Empty()
4897 Цикл — for (FThreadSafeObjectIterator It; It; ++It)
4899   Объявляет — UObject* Obj = *It;
4900   Вызывает StoredObjectFlags.Add(*It, FStoredObjectFlags(Obj->GetFlags(), Obj->GetInternalFlags()))
```

<a id="sym-1248415"></a>

## FScopedObjectFlagMarker::RestoreObjectFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4907 · function

```
void FScopedObjectFlagMarker::RestoreObjectFlags()
```

AST · строки 4907–4930

```
4909 Цикл — for (TMap<UObject*, FStoredObjectFlags>::TIterator It(StoredObjectFlags); It; ++It)
4911   Объявляет — UObject* Object = It.Key();
4912   Объявляет — FStoredObjectFlags& PreviousObjectFlags = It.Value();
4915   Вызывает Object->ClearGarbage()
4916   Вызывает Object->ClearFlags(RF_AllFlags)
4917   Вызывает Object->ClearInternalFlags(EInternalObjectFlags_AllFlags)
4920   Если (!!(PreviousObjectFlags.InternalFlags & EInternalObjectFlags::Garbage) || !!(PreviousObjectFlags.Flags & RF_MirroredGarbage))
4923     Вызывает checkf(!!(PreviousObjectFlags.Flags & RF_MirroredGarbage), TEXT("%s had internal mirrored flag set but it was not matched in object flags"), *Object->GetFullName())
4924     Вызывает checkf(!!(PreviousObjectFlags.InternalFlags & EInternalObjectFlags::Garbage), TEXT("%s had object mirrored flag set but it was not matched in internal flags"), *Object->GetFullName())
4925     Вызывает Object->MarkAsGarbage()
4927   Вызывает Object->SetFlags(PreviousObjectFlags.Flags)
4928   Вызывает Object->SetInternalFlags(PreviousObjectFlags.InternalFlags)
```

<a id="sym-1248416"></a>

## ConstructorHelpers::FailedToFind

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4932 · function

```
void ConstructorHelpers::FailedToFind(const TCHAR * ObjectToFind)
```

AST · строки 4932–4945

```
4934 Объявляет — FObjectInitializer* CurrentInitializer = FUObjectThreadContext::Get().TopInitializer();
4935 Объявляет — const FString Message = FString::Printf(TEXT("CDO Constructor (%s): Failed to find %s\n"), (CurrentInitializer && CurrentInitializer->GetClass()) ? *CurrentInitializer->GetClass()->GetName() : TEXT("Unknown"), ObjectToFind);
4938 Вызывает FPlatformMisc::LowLevelOutputDebugString(*Message)
4939 Ветка препроцессора — #if !NO_LOGGING
4940   Если (UE_LOG_ACTIVE(LogUObjectGlobals, Error))
4942     Вызывает UClass::GetDefaultPropertiesFeedbackContext().Log(LogUObjectGlobals.GetCategoryName(), ELogVerbosity::Error, *Message)
```

<a id="sym-1248417"></a>

## ConstructorHelpers::CheckFoundViaRedirect

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4947 · function

```
void ConstructorHelpers::CheckFoundViaRedirect(UObject * Object,const FString & PathName,const TCHAR * ObjectToFind)
```

AST · строки 4947–4969

```
4949 Объявляет — UObjectRedirector* Redir = FindObject<UObjectRedirector>(nullptr, *PathName);
4950 Если (Redir && Redir->DestinationObject == Object)
4952   Объявляет — FString NewString = Object->GetFullName();
4953   Вызывает NewString.ReplaceInline(TEXT(" "), TEXT("'"), ESearchCase::CaseSensitive)
4954   Обновляет NewString операцией += с TEXT("'")
4956   Объявляет — FObjectInitializer* CurrentInitializer = FUObjectThreadContext::Get().TopInitializer();
4957   Объявляет — const FString Message = FString::Printf(TEXT("CDO Constructor (%s): Followed redirector (%s), change code to new path (%s)\n"), (CurrentInitializer && CurrentInitializer->GetClass()) ? *CurrentInitializer->GetClass()->GetName() : TEXT("Unknown"), ObjectToFind, *NewString);
4961   Вызывает FPlatformMisc::LowLevelOutputDebugString(*Message)
4962   Ветка препроцессора — #if !NO_LOGGING
4963     Если (UE_LOG_ACTIVE(LogUObjectGlobals, Warning))
4965       Вызывает UClass::GetDefaultPropertiesFeedbackContext().Log(LogUObjectGlobals.GetCategoryName(), ELogVerbosity::Warning, *Message)
```

<a id="sym-1248418"></a>

## ConstructorHelpers::CheckIfIsInConstructor

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4971 · function

```
void ConstructorHelpers::CheckIfIsInConstructor(const TCHAR * ObjectToFind)
```

AST · строки 4971–4975

```
4973 Объявляет — auto& ThreadContext = FUObjectThreadContext::Get();
4974 Вызывает UE_CLOGF(!ThreadContext.IsInConstructor, LogUObjectGlobals, Fatal, "FObjectFinders can't be used outside of constructors to find %ls", ObjectToFind)
```

<a id="sym-1248419"></a>

## ConstructorHelpers::StripObjectClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4977 · function

```
void ConstructorHelpers::StripObjectClass(FString & PathName,bool bAssertOnBadPath)
```

AST · строки 4977–4994

```
4979 Объявляет — int32 NameStartIndex = INDEX_NONE;
4980 Вызывает PathName.FindChar( TCHAR('\''), NameStartIndex )
4981 Если ( NameStartIndex != INDEX_NONE )
4983   Объявляет — int32 NameEndIndex = INDEX_NONE;
4984   Вызывает PathName.FindLastChar( TCHAR('\''), NameEndIndex )
4985   Если (NameEndIndex > NameStartIndex)
4987     Вызывает PathName.MidInline( NameStartIndex+1, NameEndIndex-NameStartIndex-1, EAllowShrinking::No)
4989   Иначе
4991     Вызывает UE_CLOGF( bAssertOnBadPath, LogUObjectGlobals, Fatal, "Bad path name: %ls, missing \' or an incorrect format", *PathName )
```

<a id="sym-1248420"></a>

## ConstructorHelpers_StripObjectClass2

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 4996 · function

```
void ConstructorHelpers_StripObjectClass2(FStringBuilderBase & PathName,bool bAssertOnBadPath)
```

AST · строки 4996–5016

```
4998 Объявляет — int32 NameStartIndex = INDEX_NONE;
4999 Вызывает PathName.ToView().FindChar( TCHAR('\''), NameStartIndex )
5000 Если ( NameStartIndex != INDEX_NONE )
5002   Объявляет — int32 NameEndIndex = INDEX_NONE;
5003   Вызывает PathName.ToView().FindLastChar( TCHAR('\''), NameEndIndex )
5004   Если (NameEndIndex > NameStartIndex)
5006     Объявляет — TStringBuilder<256> Temp;
5007     Вызывает Temp.Append(PathName.GetData() + NameStartIndex + 1, NameEndIndex - NameStartIndex - 1)
5008     Вызывает PathName.Reset()
5009     Вызывает PathName.Append(Temp)
5011   Иначе
5013     Вызывает UE_CLOGF( bAssertOnBadPath, LogUObjectGlobals, Fatal, "Bad path name: %ls, missing \' or an incorrect format", *PathName )
```

<a id="sym-1248421"></a>

## FReferenceCollectorArchive::FReferenceCollectorArchive

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5020 · function

```
FReferenceCollectorArchive::FReferenceCollectorArchive(const UObject * InSerializingObject,FReferenceCollector & InCollector)
```

AST · строки 5020–5027

```
5021 Инициализирует — : SerializingObject(InSerializingObject) , Collector(InCollector)
5024 Записывает в ArIsObjectReferenceCollector значение true
5025 Вызывает this->SetIsPersistent(InCollector.IsIgnoringTransient())
5026 Записывает в ArIgnoreArchetypeRef значение InCollector.IsIgnoringArchetypeRef()
```

<a id="sym-1248422"></a>

## FPropertyTrackingReferenceCollectorArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5034 · function

```
FArchive & FPropertyTrackingReferenceCollectorArchive::operator <<(UObject * & Object)
```

Границы Ctags · строки 5034–5045

```
5036 Если (Object)
5038   Объявляет — FReferenceCollector& CurrentCollector = GetCollector();
5039   Объявляет — FProperty* OldCollectorSerializedProperty = CurrentCollector.GetSerializedProperty();
5040   Вызывает CurrentCollector.SetSerializedProperty(GetSerializedProperty())
5041   Вызывает FReferenceCollector::AROPrivate::AddReferencedObject(CurrentCollector, Object, GetSerializingObject(), GetSerializedProperty())
5042   Вызывает CurrentCollector.SetSerializedProperty(OldCollectorSerializedProperty)
5044 Возвращает *this
```

<a id="sym-1248423"></a>

## FPropertyTrackingReferenceCollectorArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5047 · function

```
FArchive & FPropertyTrackingReferenceCollectorArchive::operator <<(FObjectPtr & Object)
```

Границы Ctags · строки 5047–5057

```
5049 Если (IsObjectHandleResolved_ForGC(Object.GetHandle()) && Object)
5053   Объявляет — UObject*& RawObjectPointer = *(UObject**)&Object.GetHandleRef();
5054   Операция — *this << RawObjectPointer
5056 Возвращает *this
```

<a id="sym-1248424"></a>

## FReferenceCollector::~FReferenceCollector

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5061 · prototype

```
FReferenceCollector::~FReferenceCollector()
```

Явное объявление · строки 5061–5061

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1248425"></a>

## FReferenceCollector::AddStableReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5063 · function

```
void FReferenceCollector::AddStableReference(UObject ** Object)
```

Передаёт управление AROPrivate::AddReferencedObject с аргументами *this, *Object. Сам вызов записан как отдельная инструкция.

AST · строки 5063–5066

```
5065 Вызывает AROPrivate::AddReferencedObject(*this, *Object)
```

<a id="sym-1248426"></a>

## FReferenceCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5068 · function

```
void FReferenceCollector::AddStableReferenceArray(TArray<UObject * > * Array)
```

Передаёт управление AROPrivate::AddReferencedObjects с аргументами *this, *Array. Сам вызов записан как отдельная инструкция.

AST · строки 5068–5071

```
5070 Вызывает AROPrivate::AddReferencedObjects(*this, *Array)
```

<a id="sym-1248427"></a>

## FReferenceCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5073 · function

```
void FReferenceCollector::AddStableReferenceSet(TSet<UObject * > * Objects)
```

Передаёт управление AROPrivate::AddReferencedObjects с аргументами *this, *Objects. Сам вызов записан как отдельная инструкция.

AST · строки 5073–5076

```
5075 Вызывает AROPrivate::AddReferencedObjects(*this, *Objects)
```

<a id="sym-1248428"></a>

## FReferenceCollector::AddStableReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5078 · function

```
void FReferenceCollector::AddStableReference(TObjectPtr<UObject> * Object)
```

Передаёт управление AddReferencedObject с аргументами *Object. Сам вызов записан как отдельная инструкция.

AST · строки 5078–5081

```
5080 Вызывает AddReferencedObject(*Object)
```

<a id="sym-1248429"></a>

## FReferenceCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5083 · function

```
void FReferenceCollector::AddStableReferenceArray(TArray<TObjectPtr<UObject>> * Array)
```

Передаёт управление AddReferencedObjects с аргументами *Array. Сам вызов записан как отдельная инструкция.

AST · строки 5083–5086

```
5085 Вызывает AddReferencedObjects(*Array)
```

<a id="sym-1248430"></a>

## FReferenceCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5088 · function

```
void FReferenceCollector::AddStableReferenceSet(TSet<TObjectPtr<UObject>> * Objects)
```

Передаёт управление AddReferencedObjects с аргументами *Objects. Сам вызов записан как отдельная инструкция.

AST · строки 5088–5091

```
5090 Вызывает AddReferencedObjects(*Objects)
```

<a id="sym-1248431"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5093 · function

```
void FReferenceCollector::AddReferencedObjects(const UScriptStruct * & ScriptStruct,void * StructMemory,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

Передаёт управление AROPrivate::AddReferencedObjects с аргументами *this, ScriptStruct, StructMemory, ReferencingObject, ReferencingProperty. Сам вызов записан как отдельная инструкция.

AST · строки 5093–5096

```
5095 Вызывает AROPrivate::AddReferencedObjects(*this, ScriptStruct, StructMemory, ReferencingObject, ReferencingProperty)
```

<a id="sym-1248432"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5098 · function

```
void FReferenceCollector::AddReferencedObjects(TWeakObjectPtr<const UScriptStruct> & ScriptStruct,void * Instance,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 5098–5103

```
5100 Объявляет — const UScriptStruct* Ptr = ScriptStruct.GetEvenIfUnreachable();
5101 Вызывает AROPrivate::AddReferencedObjects(*this, Ptr, Instance, ReferencingObject, ReferencingProperty)
5102 Записывает в ScriptStruct значение Ptr
```

<a id="sym-1248433"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5105 · function

```
void FReferenceCollector::AddReferencedObjects(TObjectPtr<const UScriptStruct> & ScriptStruct,void * Instance,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 5105–5108

```
5107 Вызывает AROPrivate::AddReferencedObjects(*this, UE::Core::Private::Unsafe::Decay(ScriptStruct), Instance, ReferencingObject, ReferencingProperty)
```

<a id="sym-1248434"></a>

## FReferenceCollector::AddReferencedObject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5110 · function

```
void FReferenceCollector::AddReferencedObject(FWeakObjectPtr & P,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 5110–5115

```
5112 Объявляет — UObject* Ptr = P.GetEvenIfUnreachable();
5113 Вызывает AROPrivate::AddReferencedObject(*this, Ptr, ReferencingObject, ReferencingProperty)
5114 Записывает в P значение Ptr
```

<a id="sym-1248435"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5117 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,const UScriptStruct * & ScriptStruct,void * StructMemory,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

Границы Ctags · строки 5117–5134

```
5122 Вызывает check(ScriptStruct != nullptr)
5123 Вызывает check(StructMemory != nullptr)
5125 Вызывает AROPrivate::AddReferencedObject(Coll, ScriptStruct, ReferencingObject, ReferencingProperty)
5128 Если (ScriptStruct->StructFlags & STRUCT_AddStructReferencedObjects)
5130   Вызывает ScriptStruct->GetCppStructOps()->AddStructReferencedObjects()(StructMemory, Coll)
5133 Вызывает Coll.AddPropertyReferences(ScriptStruct, StructMemory, ReferencingObject)
```

<a id="sym-1248436"></a>

## FReferenceCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5136 · function

```
void FReferenceCollector::HandleObjectReferences(FObjectPtr * InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 5136–5146

```
5138 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
5140   Объявляет — FObjectPtr& Object = InObjects[ObjectIndex];
5141   Если (IsObjectHandleResolved_ForGC(Object.GetHandle()))
5143     Вызывает HandleObjectReference(*reinterpret_cast<UObject**>(&Object), InReferencingObject, InReferencingProperty)
```

<a id="sym-1248437"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5158 · prototype

```
ENUM_CLASS_FLAGS(EPropertyCollectFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1248438"></a>

## GetCollectorPropertyFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5161 · function

```
EPropertyCollectFlags GetCollectorPropertyFlags(FReferenceCollector & Collector)
```

AST · строки 5161–5165

```
5163 Возвращает (Collector.IsIgnoringTransient() ? EPropertyCollectFlags::SkipTransient : EPropertyCollectFlags::None) | (Collector.NeedsPropertyReferencer() ? EPropertyCollectFlags::NeedsReferencer : EPropertyCollectFlags::None)
```

<a id="sym-1248439"></a>

## GetPropertyFlagsToSkip

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5167 · function

```
EPropertyFlags GetPropertyFlagsToSkip(EPropertyCollectFlags CollectFlags)
```

AST · строки 5167–5170

```
5169 Возвращает CPF_SkipSerialization | (EnumHasAnyFlags(CollectFlags, EPropertyCollectFlags::SkipTransient) ? CPF_Transient : CPF_None)
```

<a id="sym-1248440"></a>

## GetCastFlagsToSkip

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5207 · function

```
EClassCastFlags GetCastFlagsToSkip(EPropertyCollectFlags CollectFlags)
```

AST · строки 5207–5210

```
5209 Возвращает WeakCastFlags | (EnumHasAnyFlags(CollectFlags, EPropertyCollectFlags::OnlyObjectProperty) ? OtherStrongCastFlags : CASTCLASS_None)
```

<a id="sym-1248441"></a>

## MayContainStrongReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5212 · function

```
bool MayContainStrongReference(EClassCastFlags CastFlags)
```

AST · строки 5212–5215

```
5214 Возвращает !EnumHasAnyFlags(CastFlags, UnreferencingCastFlags | WeakCastFlags)
```

<a id="sym-1248442"></a>

## MayContainStrongReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5217 · function

```
bool MayContainStrongReference(const FProperty & Property)
```

AST · строки 5217–5220

```
5219 Возвращает MayContainStrongReference(static_cast<EClassCastFlags>(Property.GetClass()->GetCastFlags()))
```

<a id="sym-1248443"></a>

## CollectPropertyReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5223 · prototype

```
void CollectPropertyReferences(FReferenceCollector & Collector,FProperty & Property,void * Instance,const UObject * Referencer)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248453)

<a id="sym-1248444"></a>

## CollectStructReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5226 · function

```
void CollectStructReferences(FReferenceCollector & Collector,const StructType * Struct,void * Instance,const UObject * Referencer)
```

AST · строки 5226–5248

```
5229 Объявляет — static constexpr uint32 ExtraPrefetchBytes = PLATFORM_CACHE_LINE_SIZE - /* min alignment */ 16;
5231 Объявляет — static constexpr uint32 PropertyPrefetchBytes = offsetof(FProperty, NextRef) + ExtraPrefetchBytes;
5233 Вызывает FPlatformMisc::PrefetchBlock(Struct->RefLink, PropertyPrefetchBytes)
5235 Если (EnumHasAnyFlags(CollectFlags, EPropertyCollectFlags::CallStructARO) && std::is_same_v<StructType, UScriptStruct>)
5237   Если (Struct->StructFlags & STRUCT_AddStructReferencedObjects)
5239     Вызывает Struct->GetCppStructOps()->AddStructReferencedObjects()(Instance, Collector)
5243 Цикл — for (FProperty* It = Struct->RefLink; It; It = It->NextRef)
5245   Вызывает FPlatformMisc::PrefetchBlock(It->NextRef, PropertyPrefetchBytes)
5246   Вызывает CollectPropertyReferences<CollectFlags>(Collector, *It, Instance, Referencer)
```

<a id="sym-1248445"></a>

## CollectArrayReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5251 · function

```
void CollectArrayReferences(FReferenceCollector & Collector,FArrayProperty & Property,void * Instance,const UObject * Referencer)
```

AST с фрагментами · строки 5251–5295

```
5253 Объявляет — FProperty& InnerProperty = *Property.Inner;
5254 Объявляет — EClassCastFlags InnerCastFlags = static_cast<EClassCastFlags>(InnerProperty.GetClass()->GetCastFlags());
5255 Если (MayContainStrongReference(InnerCastFlags))
5257   Объявляет — bool bIsReferenceArray = EnumHasAnyFlags(InnerCastFlags, ObjectCastFlags) & !EnumHasAnyFlags(Property.ArrayFlags, EArrayPropertyFlags::UsesMemoryImageAllocator);
5259   Если (bIsReferenceArray && !EnumHasAnyFlags(CollectFlags, EPropertyCollectFlags::NeedsReferencer))
5261     Вызывает Collector.AddStableReferenceArray(reinterpret_cast<TArray<TObjectPtr<UObject>>*>(Instance))
5263   Иначе
5263     Если (FScriptArrayHelper Helper(&Property, Instance); int32 Num = Helper.Num())
5265       Если (bIsReferenceArray)
5267         Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_LATE_RESOLVE || UE_WITH_REMOTE_OBJECT_HANDLE
5268           Если (InnerProperty.HasAnyPropertyFlags(CPF_TObjectPtr))
5270             Вызывает Collector.AddReferencedObjects(*reinterpret_cast<TArray<TObjectPtr<UObject>>*>(Instance), Referencer, &Property)
5272           Фрагмент с неоднозначным синтаксисом — else
5275         Вызывает FReferenceCollector::AROPrivate::AddReferencedObjects(Collector, *reinterpret_cast<TArray<UObject*>*>(Instance), Referencer, &Property)
5278       Иначе
5278         Если (EnumHasAnyFlags(InnerCastFlags, CASTCLASS_FStructProperty))
5280           Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
5282             Вызывает CollectStructReferences<CollectFlags>(Collector, static_cast<FStructProperty&>(InnerProperty).Struct.Get(), Helper.GetRawPtr(Idx), Referencer)
5285         Иначе
5287           Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
5289             Вызывает CollectPropertyReferences<CollectFlags>(Collector, InnerProperty, Helper.GetRawPtr(Idx), Referencer)
```

<a id="sym-1248446"></a>

## CollectMapReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5298 · function

```
void CollectMapReferences(FReferenceCollector & Collector,FMapProperty & Property,void * Instance,const UObject * Referencer)
```

AST · строки 5298–5324

```
5300 Объявляет — FScriptMapHelper MapHelper(&Property, Instance);
5302 Если (MapHelper.Num() == 0)
5304   Завершает вызов без значения
5307 Объявляет — const bool bCollectKeys = MayContainStrongReference(*MapHelper.GetKeyProperty());
5308 Если (bCollectKeys)
5310   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
5312     Вызывает CollectPropertyReferences<CollectFlags>(Collector, *MapHelper.GetKeyProperty(), MapHelper.GetPairPtr(It), Referencer)
5316 Объявляет — const bool bCollectValues = MayContainStrongReference(*MapHelper.GetValueProperty());
5317 Если (bCollectValues)
5319   Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
5321     Вызывает CollectPropertyReferences<CollectFlags>(Collector, *MapHelper.GetValueProperty(), MapHelper.GetPairPtr(It), Referencer)
```

<a id="sym-1248447"></a>

## CollectSetReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5327 · function

```
void CollectSetReferences(FReferenceCollector & Collector,FSetProperty & Property,void * Instance,const UObject * Referencer)
```

AST · строки 5327–5337

```
5329 Объявляет — FScriptSetHelper SetHelper(&Property, Instance);
5330 Если (MayContainStrongReference(*SetHelper.GetElementProperty()))
5332   Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
5334     Вызывает CollectPropertyReferences<CollectFlags>(Collector, *SetHelper.GetElementProperty(), SetHelper.GetElementPtr(It), Referencer)
```

<a id="sym-1248448"></a>

## CollectOptionalReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5340 · function

```
void CollectOptionalReference(FReferenceCollector & Collector,FOptionalProperty & Property,void * Instance,const UObject * Referencer)
```

AST · строки 5340–5351

```
5342 Объявляет — FProperty& InnerProperty = *Property.GetValueProperty();
5343 Объявляет — EClassCastFlags InnerCastFlags = static_cast<EClassCastFlags>(InnerProperty.GetClass()->GetCastFlags());
5344 Если (MayContainStrongReference(InnerCastFlags))
5346   Если (void* ValueInstance = Property.GetValuePointerForReplaceIfSet(Instance))
5348     Вызывает CollectPropertyReferences<CollectFlags>(Collector, InnerProperty, ValueInstance, Referencer)
```

<a id="sym-1248449"></a>

## CollectObjectReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5356 · function

```
void CollectObjectReference(FReferenceCollector & Collector,FProperty & Property,void * Value,const UObject * Referencer)
```

AST · строки 5356–5372

```
5358 Объявляет — UObject*& Reference = *reinterpret_cast<UObject**>(Value);
5359 Если (EnumHasAnyFlags(CollectFlags, EPropertyCollectFlags::NeedsReferencer))
5362   Если ((!!Reference) & IsObjectHandleResolved_ForGC(*reinterpret_cast<FObjectHandle*>(Value)))
5364     Вызывает FReferenceCollector::AROPrivate::AddReferencedObject(Collector, Reference, Referencer, &Property)
5367 Иначе
5370   Вызывает Collector.AddStableReference(&ObjectPtrWrap(Reference))
```

<a id="sym-1248450"></a>

## CollectStackReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5375 · function

```
bool CollectStackReference(FReferenceCollector & Collector,FProperty & Property,UObject * & Reference,const UObject * Referencer)
```

AST · строки 5375–5383

```
5377 Если (Reference)
5379   Вызывает FReferenceCollector::AROPrivate::AddReferencedObject(Collector, Reference, Referencer, &Property)
5380   Возвращает !Reference
5382 Возвращает false
```

<a id="sym-1248451"></a>

## CollectInterfaceReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5385 · function

```
FORCENOINLINE void CollectInterfaceReference(FReferenceCollector & Collector,FInterfaceProperty & Property,FScriptInterface & Interface,const UObject * Referencer)
```

AST · строки 5385–5393

```
5388 Объявляет — UObject*& Ref = UE::Core::Private::Unsafe::Decay(Interface.GetObjectRef());
5389 Если (CollectStackReference(Collector, Property, Ref, Referencer))
5391   Вызывает Interface.SetInterface(nullptr)
```

<a id="sym-1248452"></a>

## CollectFieldPathReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5395 · function

```
FORCENOINLINE void CollectFieldPathReference(FReferenceCollector & Collector,FFieldPathProperty & Property,FFieldPath & FieldPath,const UObject * Referencer)
```

AST · строки 5395–5406

```
5397 Если (FUObjectItem* FieldOwnerItem = FGCInternals::GetResolvedOwner(FieldPath))
5400   Объявляет — UObject* Owner = static_cast<UObject*>(FieldOwnerItem->GetObject());
5401   Если (CollectStackReference(Collector, Property, Owner, Referencer))
5403     Вызывает FGCInternals::ClearCachedField(FieldPath)
```

<a id="sym-1248453"></a>

## CollectPropertyReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5409 · function

```
void CollectPropertyReferences(FReferenceCollector & Collector,FProperty & Property,void * Instance,const UObject * Referencer)
```

AST с фрагментами · строки 5409–5495

```
5411 Объявляет — FFieldClass* Class = Property.GetClass();
5412 Объявляет — const int32 ArrayDim = Property.ArrayDim;
5413 Объявляет — EPropertyFlags PropertyFlags = Property.GetPropertyFlags();
5414 Объявляет — const EClassCastFlags CastFlags = static_cast<EClassCastFlags>(Class->GetCastFlags());
5416 Если (EnumHasAnyFlags(CastFlags, GetCastFlagsToSkip(CollectFlags)) | //-V792 EnumHasAnyFlags(PropertyFlags, GetPropertyFlagsToSkip(CollectFlags)))
5419   Завершает вызов без значения
5422 Объявляет — int32 Idx = 0;
5423 Тело цикла — do
5425   Объявляет — void* Value = Property.ContainerPtrToValuePtr<void>(Instance, Idx);
5427   Если (EnumHasAnyFlags(CastFlags, ObjectCastFlags))
5429     Вызывает CollectObjectReference<CollectFlags>(Collector, Property, Value, Referencer)
5431   Иначе
5431     Если (EnumHasAnyFlags(CastFlags, CASTCLASS_FArrayProperty))
5433       Вызывает CollectArrayReferences<CollectFlags>(Collector, static_cast<FArrayProperty&>(Property), Value, Referencer)
5435     Иначе
5435       Если (EnumHasAnyFlags(CastFlags, CASTCLASS_FStructProperty))
5437         Вызывает CollectStructReferences<CollectFlags>(Collector, static_cast<FStructProperty&>(Property).Struct.Get(), Value, Referencer)
5439       Иначе
5439         Если (EnumHasAnyFlags(CastFlags, CASTCLASS_FMapProperty))
5441           Вызывает CollectMapReferences<CollectFlags>(Collector, static_cast<FMapProperty&>(Property), Value, Referencer)
5443         Иначе
5443           Если (EnumHasAnyFlags(CastFlags, CASTCLASS_FSetProperty))
5445             Вызывает CollectSetReferences<CollectFlags>(Collector, static_cast<FSetProperty&>(Property), Value, Referencer)
5447           Иначе
5447             Если (EnumHasAnyFlags(CastFlags, CASTCLASS_FFieldPathProperty))
5449               Вызывает CollectFieldPathReference(Collector, static_cast<FFieldPathProperty&>(Property), *reinterpret_cast<FFieldPath*>(Value), Referencer)
5451             Иначе
5451               Если (EnumHasAnyFlags(CastFlags, CASTCLASS_FInterfaceProperty))
5453                 Вызывает CollectInterfaceReference(Collector, static_cast<FInterfaceProperty&>(Property), *reinterpret_cast<FScriptInterface*>(Value), Referencer)
5455               Иначе
5455                 Если (EnumHasAnyFlags(CastFlags, CASTCLASS_FOptionalProperty))
5457                   Вызывает CollectOptionalReference<CollectFlags>(Collector, static_cast<FOptionalProperty&>(Property), Value, Referencer)
5459   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
5460     Вложенное определение — else if (EnumHasAnyFlags(CastFlags, CASTCLASS_FVValueProperty))
5464     Вложенное определение — else if (EnumHasAnyFlags(CastFlags, CASTCLASS_FVRestValueProperty))
5468     Вложенное определение — else if (EnumHasAnyFlags(CastFlags, CASTCLASS_FVCellProperty))
5473   Операция — else { // Fallback to virtual SerializeItem dispatch inside SerializeBin // for certain Epic plugins that actually add new FProperty types (not recommended) checkf(MayContainStrongReference(CastFlags), TEXT("Missing code to collect references from %s properties (%llx). " "Core property types part of RefLink chain / overloading ContainsObjectReference should be handled above."), *Class->GetFName().ToString(), CastFlags)
5481   Объявляет — FReferenceCollectorArchive& Archive = Collector.GetVerySlowReferenceCollectorArchive();
5483   Если (EnumHasAnyFlags(CollectFlags, EPropertyCollectFlags::NeedsReferencer))
5485     Объявляет — FVerySlowReferenceCollectorArchiveScope CollectorScope(Archive, Referencer, &Property);
5486     Вызывает Property.SerializeItem(FStructuredArchiveFromArchive(Archive).GetSlot(), Value, /* defaults */ nullptr)
5488   Иначе
5490     Вызывает Property.SerializeItem(FStructuredArchiveFromArchive(Archive).GetSlot(), Value, /* defaults */ nullptr)
5423 Условие продолжения — (++Idx < ArrayDim)
```

<a id="sym-1248454"></a>

## CallCollectStructReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5500 · function

```
void CallCollectStructReferences(FReferenceCollector & Collector,const StructType * Struct,void * Instance,const UObject * Referencer)
```

AST · строки 5500–5519

```
5502 Операция — static_assert(!EnumHasAnyFlags(NonCollectorFlag, AllCollectorFlags));
5503 Операция — static_assert(AllCollectorFlags == EPropertyCollectFlags(3));
5505 Объявляет — EPropertyCollectFlags CollectorFlags = GetCollectorPropertyFlags(Collector);
5507 Операция — using Func = void (*)(FReferenceCollector&, const StructType*, void*, const UObject*);
5508 Объявляет — static constexpr Func Funcs[] = { &CollectStructReferences<NonCollectorFlag | EPropertyCollectFlags(0), StructType>, &CollectStructReferences<NonCollectorFlag | EPropertyCollectFlags(1), StructType>, &CollectStructReferences<NonCollectorFlag | EPropertyCollectFlags(2), StructType>, &CollectStructReferences<NonCollectorFlag | EPropertyCollectFlags(3), StructType>, };
5516 Объявляет — uint32 Idx = static_cast<uint32>(CollectorFlags);
5517 Вызывает check(Idx < UE_ARRAY_COUNT(Funcs))
5518 Вызывает (*Funcs[Idx])(Collector, Struct, Instance, Referencer)
```

<a id="sym-1248455"></a>

## FReferenceCollector::AddPropertyReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5521 · function

```
void FReferenceCollector::AddPropertyReferences(const UStruct * Struct,void * Instance,const UObject * ReferencingObject)
```

AST · строки 5521–5524

```
5523 Вызывает CallCollectStructReferences<EPropertyCollectFlags::None>(*this, Struct, Instance, ReferencingObject)
```

<a id="sym-1248456"></a>

## FReferenceCollector::AddPropertyReferencesWithStructARO

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5526 · function

```
void FReferenceCollector::AddPropertyReferencesWithStructARO(const UScriptStruct * Struct,void * Instance,const UObject * ReferencingObject)
```

AST · строки 5526–5529

```
5528 Вызывает CallCollectStructReferences<EPropertyCollectFlags::CallStructARO>(*this, Struct, Instance, ReferencingObject)
```

<a id="sym-1248457"></a>

## FReferenceCollector::AddPropertyReferencesWithStructARO

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5531 · function

```
void FReferenceCollector::AddPropertyReferencesWithStructARO(const UClass * Class,void * Instance,const UObject * ReferencingObject)
```

AST · строки 5531–5534

```
5533 Вызывает CallCollectStructReferences<EPropertyCollectFlags::CallStructARO>(*this, Class, Instance, ReferencingObject)
```

<a id="sym-1248458"></a>

## FReferenceCollector::AddPropertyReferencesLimitedToObjectProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5536 · function

```
void FReferenceCollector::AddPropertyReferencesLimitedToObjectProperties(const UStruct * Struct,void * Instance,const UObject * ReferencingObject)
```

AST · строки 5536–5539

```
5538 Вызывает CallCollectStructReferences<EPropertyCollectFlags::OnlyObjectProperty>(*this, Struct, Instance, ReferencingObject)
```

<a id="sym-1248459"></a>

## FReferenceCollector::CreateVerySlowReferenceCollectorArchive

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5541 · function

```
void FReferenceCollector::CreateVerySlowReferenceCollectorArchive()
```

AST · строки 5541–5552

```
5543 Вызывает check(DefaultReferenceCollectorArchive == nullptr)
5544 Если (NeedsPropertyReferencer())
5546   Вызывает DefaultReferenceCollectorArchive.Reset(new FPropertyTrackingReferenceCollectorArchive(nullptr, *this))
5548 Иначе
5550   Вызывает DefaultReferenceCollectorArchive.Reset(new FReferenceCollectorArchive(nullptr, *this))
```

<a id="sym-1248460"></a>

## FReferenceCollectorArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5554 · function

```
FArchive & FReferenceCollectorArchive::operator <<(UObject * & Object)
```

Границы Ctags · строки 5554–5558

```
5556 Вызывает Collector.AddReferencedObject(ObjectPtrWrap(Object))
5557 Возвращает *this
```

<a id="sym-1248461"></a>

## FReferenceCollectorArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5560 · function

```
FArchive & FReferenceCollectorArchive::operator <<(FObjectPtr & Object)
```

Границы Ctags · строки 5560–5564

```
5562 Вызывает Collector.AddReferencedObject(reinterpret_cast<TObjectPtr<UObject>&>(Object))
5563 Возвращает *this
```

<a id="sym-1248462"></a>

## FCollectorTagUsedNonRecursive::FCollectorTagUsedNonRecursive

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5576 · function

```
FCollectorTagUsedNonRecursive::FCollectorTagUsedNonRecursive()
```

AST · строки 5576–5579

```
5577 Инициализирует — : CurrentObject(NULL)
5578 Пустое тело функции.
```

<a id="sym-1248463"></a>

## FCollectorTagUsedNonRecursive::IsUnreachable

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5581 · function

```
bool FCollectorTagUsedNonRecursive::IsUnreachable(const UObject * Object) const
```

AST · строки 5581–5584

```
5583 Возвращает !ReachabilityBits[GUObjectArray.ObjectToIndex(Object)]
```

<a id="sym-1248464"></a>

## FCollectorTagUsedNonRecursive::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5587 · function

```
bool FCollectorTagUsedNonRecursive::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5587–5590

```
5589 Возвращает false
```

<a id="sym-1248465"></a>

## FCollectorTagUsedNonRecursive::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5591 · function

```
bool FCollectorTagUsedNonRecursive::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5591–5594

```
5593 Возвращает false
```

<a id="sym-1248466"></a>

## FCollectorTagUsedNonRecursive::PerformReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5607 · function

```
void FCollectorTagUsedNonRecursive::PerformReachabilityAnalysis(EObjectFlags KeepFlags,EInternalObjectFlags InternalKeepFlags,EObjectFlags SearchFlags=RF_NoFlags,FReferencerInformationList * FoundReferences=NULL)
```

AST с фрагментами · строки 5607–5656

```
5609 Записывает в ReferenceSearchFlags значение SearchFlags
5610 Записывает в FoundReferencesList значение FoundReferences
5612 Вызывает ReachabilityBits.Init(false, GUObjectArray.GetObjectArrayNum())
5615 Цикл — for( FThreadSafeObjectIterator It; It; ++It )
5617   Объявляет — UObject* Object = *It;
5618   Вызывает checkSlow(Object->IsValidLowLevel())
5621   Если ( Object->IsRooted() )
5623     Вызывает SetReachable(Object)
5625     Вызывает checkSlow( Object->IsValidLowLevel() )
5627     Вызывает checkCode( if( !IsValidChecked(Object) ) { UE_LOGF(LogUObjectGlobals, Fatal, "Object %ls is part of root set though is invalid!", *Object->GetFullName() ); } )
5629     Вызывает ObjectsToSerialize.Add( Object )
5632   Иначе
5635     Если (!Object->HasAnyFlags(SearchFlags) && ((KeepFlags == RF_NoFlags && InternalKeepFlags == EInternalObjectFlags::None) || Object->HasAnyFlags(KeepFlags) || Object->HasAnyInternalFlags(InternalKeepFlags)) )
5639       Вызывает SetReachable(Object)
5640       Вызывает ObjectsToSerialize.Add(Object)
5647 Объявляет — int32 CurrentIndex = 0;
5648 Цикл с условием — while( CurrentIndex < ObjectsToSerialize.Num() )
5650   Записывает в CurrentObject значение ObjectsToSerialize[CurrentIndex++]
5651   Записывает в CurrentReferenceInfo значение NULL
5654   Вызывает FindReferences( CurrentObject )
```

<a id="sym-1248467"></a>

## FCollectorTagUsedNonRecursive::FindReferences

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5660 · function

```
void FCollectorTagUsedNonRecursive::FindReferences(UObject * Object)
```

AST · строки 5660–5670

```
5662 Вызывает check(Object != NULL)
5664 Если ( !Object->GetClass()->IsChildOf(UClass::StaticClass()) )
5666   Объявляет — FPropertyTrackingReferenceCollectorArchive CollectorArchive( Object, *this );
5667   Вызывает Object->SerializeScriptProperties( CollectorArchive )
5669 Вызывает Object->CallAddReferencedObjects(*this)
```

<a id="sym-1248468"></a>

## FCollectorTagUsedNonRecursive::AddToObjectList

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5678 · function

```
void FCollectorTagUsedNonRecursive::AddToObjectList(const UObject * ReferencingObject,const FProperty * ReferencingProperty,UObject * Object)
```

AST · строки 5678–5697

```
5681 Если ( GIsEditor && !GIsPlayInEditorWorld && !CurrentObject->HasAnyFlags(RF_Transient) && Object->RootPackageHasAnyFlags(PKG_PlayInEditor) )
5683   Объявляет — UPackage* ReferencingPackage = CurrentObject->GetOutermost();
5684   Если (!ReferencingPackage->HasAnyPackageFlags(PKG_PlayInEditor) && !ReferencingPackage->HasAnyFlags(RF_Transient))
5686     Вызывает UE_LOGF(LogGarbage, Warning, "GC detected illegal reference to PIE object from content [possibly via %ls]:", ReferencingProperty != nullptr ? *ReferencingProperty->GetFullName() : *FString())
5687     Вызывает UE_LOGF(LogGarbage, Warning, "      PIE object: %ls", *Object->GetFullName())
5688     Вызывает UE_LOGF(LogGarbage, Warning, "  NON-PIE object: %ls", *CurrentObject->GetFullName())
5693 Вызывает SetReachable(Object)
5696 Вызывает ObjectsToSerialize.Add( Object )
```

<a id="sym-1248469"></a>

## FCollectorTagUsedNonRecursive::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5699 · function

```
void FCollectorTagUsedNonRecursive::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 5699–5728

```
5701 Вызывает checkSlow(!InObject || InObject->IsValidLowLevel())
5702 Если (InObject)
5704   Если (InObject->HasAnyFlags(ReferenceSearchFlags))
5707     Если (FoundReferencesList)
5709       Если (!CurrentReferenceInfo)
5711         Записывает в CurrentReferenceInfo значение &FoundReferencesList->ExternalReferences.Emplace_GetRef(CurrentObject)
5713       Если (InReferencingProperty)
5715         Вызывает CurrentReferenceInfo->ReferencingProperties.AddUnique(InReferencingProperty)
5717       Операция — CurrentReferenceInfo->TotalReferences++
5720     Вызывает SetReachable(InObject)
5722   Иначе
5722     Если (IsUnreachable(InObject))
5725       Вызывает AddToObjectList(InReferencingObject, InReferencingProperty, InObject)
```

<a id="sym-1248470"></a>

## FCollectorTagUsedNonRecursive::SetReachable

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5730 · function

```
void FCollectorTagUsedNonRecursive::SetReachable(const UObject * Object)
```

AST · строки 5730–5733

```
5732 Записывает в ReachabilityBits[GUObjectArray.ObjectToIndex(Object)] значение true
```

<a id="sym-1248471"></a>

## IsReferenced

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5749 · function

```
bool IsReferenced(UObject * & Obj,EObjectFlags KeepFlags,EInternalObjectFlags InternalKeepFlags,bool bCheckSubObjects,FReferencerInformationList * FoundReferences)
```

AST · строки 5749–5823

```
5751 Вызывает check(!Obj->IsUnreachable())
5753 Объявляет — FScopedObjectFlagMarker ObjectFlagMarker;
5754 Объявляет — bool bTempReferenceList = false;
5757 Цикл — for( FThreadSafeObjectIterator It; It; ++It )
5759   Объявляет — UObject* Object = *It;
5760   Вызывает Object->ClearFlags( RF_TagGarbageTemp )
5763 Вызывает Obj->SetFlags( RF_TagGarbageTemp )
5765 Если (FoundReferences)
5768   Вызывает FoundReferences->ExternalReferences.Empty()
5769   Вызывает FoundReferences->InternalReferences.Empty()
5772 Если (bCheckSubObjects)
5774   Если (!FoundReferences)
5777     Записывает в FoundReferences значение new FReferencerInformationList
5778     Записывает в bTempReferenceList значение true
5780   Вызывает Obj->TagSubobjects( RF_TagGarbageTemp )
5783 Объявляет — FCollectorTagUsedNonRecursive ObjectReferenceTagger;
5785 Вызывает ObjectReferenceTagger.PerformReachabilityAnalysis(KeepFlags, InternalKeepFlags, RF_TagGarbageTemp, FoundReferences)
5787 Объявляет — bool bIsReferenced = false;
5788 Если (FoundReferences)
5790   Объявляет — bool bReferencedByOuters = false;
5792   Цикл — for (int32 i = 0; i < FoundReferences->ExternalReferences.Num(); i++)
5794     Объявляет — FReferencerInformation *OldRef = &FoundReferences->ExternalReferences[i];
5795     Если (OldRef->Referencer == Obj)
5797       Вызывает FoundReferences->ExternalReferences.RemoveAt(i)
5798       Операция — i--
5800     Иначе
5800       Если (OldRef->Referencer->IsIn(Obj))
5802         Записывает в bReferencedByOuters значение true
5803         Объявляет — FReferencerInformation& NewRef = FoundReferences->InternalReferences.Emplace_GetRef(OldRef->Referencer, OldRef->TotalReferences, OldRef->ReferencingProperties);
5804         Вызывает FoundReferences->ExternalReferences.RemoveAt(i)
5805         Операция — i--
5808   Записывает в bIsReferenced значение FoundReferences->ExternalReferences.Num() > 0 || bReferencedByOuters || !ObjectReferenceTagger.IsUnreachable(Obj)
5810 Иначе
5813   Записывает в bIsReferenced значение !ObjectReferenceTagger.IsUnreachable(Obj)
5816 Если (bTempReferenceList)
5819   Операция — delete FoundReferences
5822 Возвращает bIsReferenced
```

<a id="sym-1248472"></a>

## FScriptInterface::Serialize

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5826 · function

```
FArchive & FScriptInterface::Serialize(FArchive & Ar,UClass * InterfaceType)
```

Границы Ctags · строки 5826–5836

```
5828 Объявляет — UObject* ObjectValue = GetObject();
5829 Операция — Ar << ObjectValue
5830 Вызывает SetObject(ObjectValue)
5831 Если (Ar.IsLoading())
5833   Вызывает SetInterface(ObjectValue != NULL ? ObjectValue->GetInterfaceAddress(InterfaceType) : NULL)
5835 Возвращает Ar
```

<a id="sym-1248473"></a>

## GetFallbackStruct

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5839 · function

```
UScriptStruct * GetFallbackStruct()
```

AST · строки 5839–5842

```
5841 Возвращает TBaseStructure<FFallbackStruct>::Get()
```

<a id="sym-1248474"></a>

## FObjectInitializer::CreateDefaultSubobject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5844 · function

```
UObject * FObjectInitializer::CreateDefaultSubobject(UObject * Outer,FName SubobjectFName,const UClass * ReturnType,const UClass * ClassToCreateByDefault,bool bIsRequired,bool bIsTransient) const
```

AST · строки 5844–5931

```
5846 Вызывает UE_CLOGF(!FUObjectThreadContext::Get().IsInConstructor, LogUObjectGlobals, Fatal, "Subobjects cannot be created outside of UObject constructors. UObject constructing subobjects cannot be created using new or placement new operator.")
5847 Если (SubobjectFName == NAME_None)
5849   Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "Illegal default subobject name: %ls", *SubobjectFName.ToString())
5852 Объявляет — UObject* Result = nullptr;
5853 Объявляет — FOverrides::FOverrideDetails ComponentOverride = SubobjectOverrides.Get(SubobjectFName, ReturnType, ClassToCreateByDefault, !bIsRequired);
5854 Объявляет — const UClass* OverrideClass = ComponentOverride.Class;
5855 Если (OverrideClass)
5857   Вызывает check(OverrideClass->IsChildOf(ReturnType))
5859   Если (OverrideClass->HasAnyClassFlags(CLASS_Abstract))
5862     Если (!bIsRequired && !Outer->GetClass()->HasAnyClassFlags(CLASS_Abstract))
5864       Вызывает UE_LOGF(LogUObjectGlobals, Warning, "Required default subobject %ls not created as requested class %ls is abstract. Returning null.", *SubobjectFName.ToString(), *OverrideClass->GetName())
5867   Иначе
5869     Объявляет — UObject* Template = OverrideClass->GetDefaultObject();
5870     Объявляет — EObjectFlags SubobjectFlags = Outer->GetMaskedFlags(RF_PropagateToSubObjects) | RF_DefaultSubObject;
5872     Объявляет — const bool bOwnerTemplateIsNotCDO = ObjectArchetype != nullptr && ObjectArchetype != Outer->GetClass()->GetDefaultObject(false) && !Outer->HasAnyFlags(RF_ClassDefaultObject);
5873     Ветка препроцессора — #if !UE_BUILD_SHIPPING
5876       Если (ConstructedSubobjects.Find(SubobjectFName) != INDEX_NONE)
5878         Вызывает UE_LOGF(LogUObjectGlobals, Fatal, "Default subobject %ls %ls already exists for %ls.", *OverrideClass->GetName(), *SubobjectFName.ToString(), *Outer->GetFullName())
5880       Иначе
5882         Вызывает ConstructedSubobjects.Add(SubobjectFName)
5885     Объявляет — FStaticConstructObjectParameters Params(OverrideClass);
5886     Записывает в Params.Outer значение Outer
5887     Записывает в Params.Name значение SubobjectFName
5888     Записывает в Params.SetFlags значение SubobjectFlags
5889     Записывает в Params.SubobjectOverrides значение ComponentOverride.SubOverrides
5893     Если (!bIsTransient && bOwnerTemplateIsNotCDO)
5895       Объявляет — UObject* MaybeTemplate = ObjectArchetype->GetDefaultSubobjectByName(SubobjectFName);
5896       Если (MaybeTemplate && Template != MaybeTemplate && MaybeTemplate->IsA(ReturnType))
5898         Записывает в Params.Template значение MaybeTemplate
5902     Записывает в Result значение StaticConstructObject_Internal(Params)
5904     Если (Params.Template)
5906       Вызывает ComponentInits.Add(Result, Params.Template)
5908     Иначе
5908       Если (!bIsTransient && Outer->GetArchetype()->IsInBlueprint())
5910         Объявляет — UObject* MaybeTemplate = Result->GetArchetype();
5911         Если (MaybeTemplate && Template != MaybeTemplate && MaybeTemplate->IsA(ReturnType))
5913           Вызывает ComponentInits.Add(Result, MaybeTemplate)
5916     Если (Outer->HasAnyFlags(RF_ClassDefaultObject) && Outer->GetClass()->GetSuperClass())
5918       Ветка препроцессора — #if WITH_EDITOR
5921         Вызывает Result->SetFlags(RF_Transactional)
5923       Вызывает Outer->GetClass()->AddDefaultSubobject(Result, ReturnType)
5927     Вызывает Result->ClearGarbage()
5930 Возвращает Result
```

<a id="sym-1248475"></a>

## FObjectInitializer::CreateEditorOnlyDefaultSubobject

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5932 · function

```
UObject * FObjectInitializer::CreateEditorOnlyDefaultSubobject(UObject * Outer,FName SubobjectName,const UClass * ReturnType,bool bTransient) const
```

AST · строки 5932–5946

```
5934 Ветка препроцессора — #if WITH_EDITOR
5935   Если (GIsEditor)
5937     Объявляет — UObject* EditorSubobject = CreateDefaultSubobject(Outer, SubobjectName, ReturnType, ReturnType, /*bIsRequired =*/ false, bTransient);
5938     Если (EditorSubobject)
5940       Вызывает EditorSubobject->MarkAsEditorOnlySubobject()
5942     Возвращает EditorSubobject
5945 Возвращает nullptr
```

<a id="sym-1248476"></a>

## FindDelegateSignature

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5948 · function

```
UFunction * FindDelegateSignature(FName DelegateSignatureName)
```

AST · строки 5948–5958

```
5950 Объявляет — FString StringName = DelegateSignatureName.ToString();
5952 Если (StringName.EndsWith(HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX))
5954   Возвращает FindFirstObject<UFunction>(*StringName, EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous)
5957 Возвращает nullptr
```

<a id="sym-1248477"></a>

## UE::FAssetLog::SerializeForLog

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 5960 · function

```
void UE::FAssetLog::SerializeForLog(FCbWriter & Writer) const
```

Границы Ctags · строки 5960–6045

```
5962 Объявляет — const FAssetLog& AssetLog = *this;
5964 Объявляет — FString ObjectPath;
5965 Объявляет — FString LocalPath;
5967 Если (AssetLog.Path)
5969   Записывает в ObjectPath значение AssetLog.Path
5970   Объявляет — FString PackageName, ObjectName, SubObjectName, Extension;
5971   Если (FPackageName::TryConvertToMountedPath(ObjectPath, &LocalPath, &PackageName, &ObjectName, &SubObjectName, &Extension))
5973     Записывает в ObjectPath значение PackageName
5974     Если (!ObjectName.IsEmpty())
5976       Обновляет ObjectPath операцией += с TEXT('.')
5977       Обновляет ObjectPath операцией += с ObjectName
5979     Если (!SubObjectName.IsEmpty())
5981       Обновляет ObjectPath операцией += с SUBOBJECT_DELIMITER
5982       Обновляет ObjectPath операцией += с SubObjectName
5985     Если (!Extension.IsEmpty())
5987       Обновляет LocalPath операцией += с Extension
5989     Иначе
5989       Если (!FPackageName::DoesPackageExist(PackageName, &LocalPath))
5991         Вызывает LocalPath.Empty()
5995 Иначе
5995   Если (AssetLog.PackagePath)
5997     Записывает в ObjectPath значение AssetLog.PackagePath->GetPackageName()
5998     Записывает в LocalPath значение AssetLog.PackagePath->GetLocalFullPath()
6000   Иначе
6000     Если (AssetLog.Object)
6002       Записывает в ObjectPath значение AssetLog.Object->GetPathName()
6003       Если (const UPackage* Package = AssetLog.Object->GetPackage())
6005         Записывает в LocalPath значение Package->GetLoadedPath().GetLocalFullPath()
6009 Объявляет — const auto GetConfigBool = [](const TCHAR* Section, const TCHAR* Key, bool bDefault) -> bool { GConfig->GetBool(Section, Key, bDefault, GEngineIni); return bDefault; };
6015 Объявляет — FString AbsLocalPath;
6016 Если (!LocalPath.IsEmpty())
6018   Записывает в AbsLocalPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*LocalPath)
6019   Вызывает FPaths::MakePlatformFilename(AbsLocalPath)
6021   Объявляет — static bool bShowDiskPath = GetConfigBool(TEXT("Core.System"), TEXT("AssetLogShowsDiskPath"), true);
6022   Если (bShowDiskPath)
6024     Объявляет — static bool bShowAbsolutePath = GetConfigBool(TEXT("Core.System"), TEXT("AssetLogShowsAbsolutePath"), false);
6025     Если (bShowAbsolutePath)
6027       Записывает в ObjectPath значение AbsLocalPath
6029     Иначе
6031       Записывает в ObjectPath значение LocalPath
6032       Вызывает FPaths::MakePlatformFilename(ObjectPath)
6037 Вызывает Writer.BeginObject()
6038 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("Asset"))
6039 Вызывает Writer.AddString(ANSITEXTVIEW("$text"), ObjectPath)
6040 Если (!AbsLocalPath.IsEmpty())
6042   Вызывает Writer.AddString(ANSITEXTVIEW("file"), AbsLocalPath)
6044 Вызывает Writer.EndObject()
```

<a id="sym-1248478"></a>

## UE::FAssetLog::SerializeForLog::__anon2974fa421902

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6010 · function

```
bool UE::FAssetLog::SerializeForLog::__anon2974fa421902(const TCHAR* Section, const TCHAR* Key, bool bDefault)
```

Лямбда AST · строки 6010–6013

```
6009 Захват лямбды — []
6011 Вызывает GConfig->GetBool(Section, Key, bDefault, GEngineIni)
6012 Возвращает bDefault
```

<a id="sym-1248479"></a>

## UE::Core::Private::RecordAssetLog

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6047 · function

```
void UE::Core::Private::RecordAssetLog(const FName & CategoryName,const ELogVerbosity::Type Verbosity,const FAssetLog & AssetLog,const FString & Message,const ANSICHAR * File,const int32 Line)
```

Границы Ctags · строки 6047–6080

```
6055 Объявляет — FCbWriter Writer;
6056 Вызывает Writer.BeginObject()
6057 Вызывает Writer.SetName(ANSITEXTVIEW("Asset"))
6058 Вызывает SerializeForLog(Writer, AssetLog)
6059 Вызывает Writer.AddString(ANSITEXTVIEW("Message"), Message)
6060 Вызывает Writer.EndObject()
6062 Объявляет — FLogRecord Record;
6063 Вызывает Record.SetUtf8Format(UTF8TEXT("[AssetLog] {Asset}: {Message}"))
6064 Вызывает Record.SetFields(Writer.Save().AsObject())
6065 Вызывает Record.SetFile(File)
6066 Вызывает Record.SetLine(Line)
6067 Вызывает Record.SetCategory(CategoryName)
6068 Вызывает Record.SetVerbosity(Verbosity)
6069 Вызывает Record.SetTime(FLogTime::Now())
6071 Выбор ветви — switch (Verbosity)
6073   Ветка ELogVerbosity::Error
6074   Ветка ELogVerbosity::Warning
6075   Ветка ELogVerbosity::Display
6076     Возвращает GWarn->SerializeRecord(Record)
6077   Ветка default
6078     Возвращает GLog->SerializeRecord(Record)
```

<a id="sym-1248480"></a>

## FAssetMsg::FormatPathForAssetLog

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6085 · function

```
FString FAssetMsg::FormatPathForAssetLog(const TCHAR * InPath)
```

AST · строки 6085–6141

```
6087 Объявляет — static bool ShowDiskPathOnce = false;
6088 Объявляет — static bool ShowDiskPath = true;
6090 Если (!ShowDiskPathOnce)
6092   Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("AssetLogShowsDiskPath"), ShowDiskPath, GEngineIni)
6093   Записывает в ShowDiskPathOnce значение true
6096 Если (FPlatformProperties::RequiresCookedData() || !ShowDiskPath)
6098   Возвращает FString(InPath)
6101 Объявляет — FString AssetPath = InPath;
6102 Объявляет — FString FilePath;
6105 Если (FPackageName::IsValidObjectPath(AssetPath))
6107   Записывает в AssetPath значение FPackageName::ObjectPathToPackageName(AssetPath)
6111 Если (FPackageName::DoesPackageExist(AssetPath, &FilePath) == false)
6114   Записывает в FilePath значение AssetPath
6118 Если (IFileManager::Get().FileExists(*FilePath) == false)
6120   Возвращает FString::Printf(TEXT("%s (no disk path found)"), InPath)
6123 Объявляет — static bool DiskPathAbsolueOnce = false;
6124 Объявляет — static bool DiskPathAbsolue = true;
6126 Если (!DiskPathAbsolueOnce)
6128   Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("AssetLogShowsAbsolutePath"), DiskPathAbsolue, GEngineIni)
6129   Записывает в DiskPathAbsolueOnce значение true
6132 Если (DiskPathAbsolue)
6135   Записывает в FilePath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FilePath)
6139 Вызывает FPaths::MakePlatformFilename(FilePath)
6140 Возвращает FilePath
```

<a id="sym-1248481"></a>

## FAssetMsg::FormatPathForAssetLog

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6143 · function

```
FString FAssetMsg::FormatPathForAssetLog(const FPackagePath & InPath)
```

AST · строки 6143–6146

```
6145 Возвращает FormatPathForAssetLog(*InPath.GetDebugName())
```

<a id="sym-1248482"></a>

## FAssetMsg::FormatPathForAssetLog

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6151 · function

```
FString FAssetMsg::FormatPathForAssetLog(const UObject * Object)
```

AST · строки 6151–6154

```
6153 Возвращает ensure(Object) ? FormatPathForAssetLog(*Object->GetPathName()) : FString()
```

<a id="sym-1248483"></a>

## FAssetMsg::GetAssetLogString

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6156 · function

```
FString FAssetMsg::GetAssetLogString(const TCHAR * Path,const FString & Message)
```

AST · строки 6156–6159

```
6158 Возвращает FString::Printf(TEXT(ASSET_LOG_FORMAT_STRING_ANSI "%s"), *FAssetMsg::FormatPathForAssetLog(Path), *Message)
```

<a id="sym-1248484"></a>

## FAssetMsg::GetAssetLogString

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6161 · function

```
FString FAssetMsg::GetAssetLogString(const FPackagePath & Path,const FString & Message)
```

AST с фрагментами · строки 6161–6164

```
6163 Возвращает FString::Printf(ASSET_LOG_FORMAT_STRING TEXT("%s"), *FAssetMsg::FormatPathForAssetLog(Path), *Message)
```

<a id="sym-1248485"></a>

## FAssetMsg::GetAssetLogString

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6166 · function

```
FString FAssetMsg::GetAssetLogString(const UObject * Object,const FString & Message)
```

AST · строки 6166–6169

```
6168 Возвращает ensure(Object) ? GetAssetLogString(*Object->GetOutermost()->GetName(), Message) : FString()
```

<a id="sym-1248486"></a>

## UECodeGen_Private::NewFProperty

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6175 · function

```
PropertyType * UECodeGen_Private::NewFProperty(FFieldVariant Outer,const FPropertyParamsBase & PropBase)
```

AST · строки 6175–6199

```
6177 Объявляет — const PropertyParamsType& Prop = (const PropertyParamsType&)PropBase;
6178 Объявляет — PropertyType* NewProp = nullptr;
6180 Если (Prop.SetterFunc || Prop.GetterFunc)
6182   Записывает в NewProp значение new TPropertyWithSetterAndGetter<PropertyType>(Outer, Prop)
6184 Иначе
6186   Записывает в NewProp значение new PropertyType(Outer, Prop)
6189 Ветка препроцессора — #if WITH_METADATA
6190   Если (Prop.NumMetaData)
6192     Цикл — for (const FMetaDataPairParam* MetaDataData = Prop.MetaDataArray, *MetaDataEnd = MetaDataData + Prop.NumMetaData; MetaDataData != MetaDataEnd; ++MetaDataData)
6194       Вызывает NewProp->SetMetaData(UTF8_TO_TCHAR(MetaDataData->NameUTF8), UTF8_TO_TCHAR(MetaDataData->ValueUTF8))
6198 Возвращает NewProp
```

<a id="sym-1248487"></a>

## UECodeGen_Private::ConstructFProperty

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6201 · function

```
FProperty * UECodeGen_Private::ConstructFProperty(FFieldVariant Outer,const FPropertyParamsBase * const * & PropertyArray,int32 & NumProperties)
```

AST · строки 6201–6497

```
6203 Объявляет — const FPropertyParamsBase* PropBase = *--PropertyArray;
6205 Объявляет — uint32 ReadMore = 0;
6207 Объявляет — FProperty* NewProp = nullptr;
6208 Выбор ветви — switch (PropBase->Flags & PropertyTypeMask)
6210   Ветка default
6213     Вызывает check(false)
6216   Ветка EPropertyGenFlags::Byte
6218     Записывает в NewProp значение NewFProperty<FByteProperty, FBytePropertyParams>(Outer, *PropBase)
6220     Выходит из ближайшего цикла или switch — break;
6222   Ветка EPropertyGenFlags::Int8
6224     Записывает в NewProp значение NewFProperty<FInt8Property, FInt8PropertyParams>(Outer, *PropBase)
6226     Выходит из ближайшего цикла или switch — break;
6228   Ветка EPropertyGenFlags::Int16
6230     Записывает в NewProp значение NewFProperty<FInt16Property, FInt16PropertyParams>(Outer, *PropBase)
6232     Выходит из ближайшего цикла или switch — break;
6234   Ветка EPropertyGenFlags::Int
6236     Записывает в NewProp значение NewFProperty<FIntProperty, FIntPropertyParams>(Outer, *PropBase)
6238     Выходит из ближайшего цикла или switch — break;
6240   Ветка EPropertyGenFlags::Int64
6242     Записывает в NewProp значение NewFProperty<FInt64Property, FInt64PropertyParams>(Outer, *PropBase)
6244     Выходит из ближайшего цикла или switch — break;
6246   Ветка EPropertyGenFlags::UInt16
6248     Записывает в NewProp значение NewFProperty<FUInt16Property, FUInt16PropertyParams>(Outer, *PropBase)
6250     Выходит из ближайшего цикла или switch — break;
6252   Ветка EPropertyGenFlags::UInt32
6254     Записывает в NewProp значение NewFProperty<FUInt32Property, FUInt32PropertyParams>(Outer, *PropBase)
6256     Выходит из ближайшего цикла или switch — break;
6258   Ветка EPropertyGenFlags::UInt64
6260     Записывает в NewProp значение NewFProperty<FUInt64Property, FUInt64PropertyParams>(Outer, *PropBase)
6262     Выходит из ближайшего цикла или switch — break;
6264   Ветка EPropertyGenFlags::Float
6266     Записывает в NewProp значение NewFProperty<FFloatProperty, FFloatPropertyParams>(Outer, *PropBase)
6268     Выходит из ближайшего цикла или switch — break;
6270   Ветка EPropertyGenFlags::LargeWorldCoordinatesReal
6271   Ветка EPropertyGenFlags::Double
6273     Записывает в NewProp значение NewFProperty<FDoubleProperty, FDoublePropertyParams>(Outer, *PropBase)
6275     Выходит из ближайшего цикла или switch — break;
6277   Ветка EPropertyGenFlags::Bool
6279     Записывает в NewProp значение NewFProperty<FBoolProperty, FBoolPropertyParams>(Outer, *PropBase)
6281     Выходит из ближайшего цикла или switch — break;
6283   Ветка EPropertyGenFlags::Object
6285     Записывает в NewProp значение NewFProperty<FObjectProperty, FObjectPropertyParams>(Outer, *PropBase)
6286     Если (EnumHasAllFlags(PropBase->Flags, EPropertyGenFlags::ObjectPtr))
6288       Вызывает NewProp->SetPropertyFlags(CPF_TObjectPtrWrapper)
6291     Выходит из ближайшего цикла или switch — break;
6293   Ветка EPropertyGenFlags::WeakObject
6295     Записывает в NewProp значение NewFProperty<FWeakObjectProperty, FWeakObjectPropertyParams>(Outer, *PropBase)
6297     Выходит из ближайшего цикла или switch — break;
6299   Ветка EPropertyGenFlags::LazyObject
6301     Записывает в NewProp значение NewFProperty<FLazyObjectProperty, FLazyObjectPropertyParams>(Outer, *PropBase)
6303     Выходит из ближайшего цикла или switch — break;
6305   Ветка EPropertyGenFlags::SoftObject
6307     Записывает в NewProp значение NewFProperty<FSoftObjectProperty, FSoftObjectPropertyParams>(Outer, *PropBase)
6309     Выходит из ближайшего цикла или switch — break;
6311   Ветка EPropertyGenFlags::Class
6313     Записывает в NewProp значение NewFProperty<FClassProperty, FClassPropertyParams>(Outer, *PropBase)
6314     Если (EnumHasAllFlags(PropBase->Flags, EPropertyGenFlags::ObjectPtr))
6316       Вызывает NewProp->SetPropertyFlags(CPF_TObjectPtrWrapper)
6319     Выходит из ближайшего цикла или switch — break;
6321   Ветка EPropertyGenFlags::SoftClass
6323     Записывает в NewProp значение NewFProperty<FSoftClassProperty, FSoftClassPropertyParams>(Outer, *PropBase)
6325     Выходит из ближайшего цикла или switch — break;
6327   Ветка EPropertyGenFlags::Interface
6329     Записывает в NewProp значение NewFProperty<FInterfaceProperty, FInterfacePropertyParams>(Outer, *PropBase)
6331     Выходит из ближайшего цикла или switch — break;
6333   Ветка EPropertyGenFlags::Name
6335     Записывает в NewProp значение NewFProperty<FNameProperty, FNamePropertyParams>(Outer, *PropBase)
6337     Выходит из ближайшего цикла или switch — break;
6339   Ветка EPropertyGenFlags::Str
6341     Записывает в NewProp значение NewFProperty<FStrProperty, FStrPropertyParams>(Outer, *PropBase)
6343     Выходит из ближайшего цикла или switch — break;
6345   Ветка EPropertyGenFlags::Array
6347     Записывает в NewProp значение NewFProperty<FArrayProperty, FArrayPropertyParams>(Outer, *PropBase)
6350     Записывает в ReadMore значение 1
6352     Выходит из ближайшего цикла или switch — break;
6354   Ветка EPropertyGenFlags::Map
6356     Записывает в NewProp значение NewFProperty<FMapProperty, FMapPropertyParams>(Outer, *PropBase)
6359     Записывает в ReadMore значение 2
6361     Выходит из ближайшего цикла или switch — break;
6363   Ветка EPropertyGenFlags::Set
6365     Записывает в NewProp значение NewFProperty<FSetProperty, FSetPropertyParams>(Outer, *PropBase)
6368     Записывает в ReadMore значение 1
6370     Выходит из ближайшего цикла или switch — break;
6372   Ветка EPropertyGenFlags::Struct
6374     Записывает в NewProp значение NewFProperty<FStructProperty, FStructPropertyParams>(Outer, *PropBase)
6376     Выходит из ближайшего цикла или switch — break;
6378   Ветка EPropertyGenFlags::Delegate
6380     Записывает в NewProp значение NewFProperty<FDelegateProperty, FDelegatePropertyParams>(Outer, *PropBase)
6382     Выходит из ближайшего цикла или switch — break;
6384   Ветка EPropertyGenFlags::InlineMulticastDelegate
6386     Записывает в NewProp значение NewFProperty<FMulticastInlineDelegateProperty, FMulticastDelegatePropertyParams>(Outer, *PropBase)
6388     Выходит из ближайшего цикла или switch — break;
6390   Ветка EPropertyGenFlags::SparseMulticastDelegate
6392     Записывает в NewProp значение NewFProperty<FMulticastSparseDelegateProperty, FMulticastDelegatePropertyParams>(Outer, *PropBase)
6394     Выходит из ближайшего цикла или switch — break;
6396   Ветка EPropertyGenFlags::Text
6398     Записывает в NewProp значение NewFProperty<FTextProperty, FTextPropertyParams>(Outer, *PropBase)
6400     Выходит из ближайшего цикла или switch — break;
6402   Ветка EPropertyGenFlags::Enum
6404     Записывает в NewProp значение NewFProperty<FEnumProperty, FEnumPropertyParams>(Outer, *PropBase)
6407     Записывает в ReadMore значение 1
6409     Выходит из ближайшего цикла или switch — break;
6411   Ветка EPropertyGenFlags::FieldPath
6413     Записывает в NewProp значение NewFProperty<FFieldPathProperty, FFieldPathPropertyParams>(Outer, *PropBase)
6415     Выходит из ближайшего цикла или switch — break;
6417   Ветка EPropertyGenFlags::Optional
6419     Записывает в NewProp значение NewFProperty<FOptionalProperty, FGenericPropertyParams>(Outer, *PropBase)
6422     Записывает в ReadMore значение 1
6424     Выходит из ближайшего цикла или switch — break;
6426   Ветка EPropertyGenFlags::VerseType
6428     Записывает в NewProp значение NewFProperty<FVerseClassProperty, FVerseClassPropertyParams>(Outer, *PropBase)
6430     Выходит из ближайшего цикла или switch — break;
6432   Ветка EPropertyGenFlags::VerseValue
6434     Ветка препроцессора — #if WITH_VERSE_BPVM
6435       Операция — static_assert(std::is_same_v<FVerseDynamicProperty, FVerseValueProperty>);
6438       Записывает в NewProp значение NewFProperty<FVerseDynamicProperty, FVerseValuePropertyParams>(Outer, *PropBase)
6439       Ветка препроцессора — #else
6440         Операция — static_assert(std::is_same_v<FVRestValueProperty, FVerseValueProperty>);
6441         Записывает в NewProp значение NewFProperty<FVRestValueProperty, FVerseValuePropertyParams>(Outer, *PropBase)
6444     Выходит из ближайшего цикла или switch — break;
6446   Ветка препроцессора — #if !WITH_VERSE_BPVM
6447     Ветка EPropertyGenFlags::VerseCell
6449       Записывает в NewProp значение NewFProperty<FVCellProperty, FVerseCellValuePropertyParams>(Outer, *PropBase)
6451       Выходит из ближайшего цикла или switch — break;
6454   Ветка EPropertyGenFlags::Utf8Str
6456     Записывает в NewProp значение NewFProperty<FUtf8StrProperty, FUtf8StrPropertyParams>(Outer, *PropBase)
6458     Выходит из ближайшего цикла или switch — break;
6460   Ветка EPropertyGenFlags::AnsiStr
6462     Записывает в NewProp значение NewFProperty<FAnsiStrProperty, FAnsiStrPropertyParams>(Outer, *PropBase)
6464     Выходит из ближайшего цикла или switch — break;
6466   Ветка EPropertyGenFlags::VerseString
6468     Записывает в NewProp значение NewFProperty<FVerseStringProperty, FVerseStringPropertyParams>(Outer, *PropBase)
6469     Записывает в ReadMore значение 1
6471     Выходит из ближайшего цикла или switch — break;
6473   Ветка препроцессора — #if !WITH_VERSE_BPVM
6474     Ветка EPropertyGenFlags::VerseLegacyValue
6476       Записывает в NewProp значение NewFProperty<FVRestValueProperty, FVerseValuePropertyParams>(Outer, *PropBase)
6477       Записывает в ReadMore значение 1
6479       Выходит из ближайшего цикла или switch — break;
6484 Записывает в NewProp->ArrayDim значение PropBase->ArrayDim
6485 Если (PropBase->RepNotifyFuncUTF8)
6487   Записывает в NewProp->RepNotifyFunc значение FName(UTF8_TO_TCHAR(PropBase->RepNotifyFuncUTF8))
6490 Операция — --NumProperties
6492 Цикл — for (; ReadMore; --ReadMore)
6494   Вызывает ConstructFProperty(NewProp, PropertyArray, NumProperties)
6496 Возвращает NewProp
```

<a id="sym-1248488"></a>

## UECodeGen_Private::ConstructFProperties

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6499 · function

```
void UECodeGen_Private::ConstructFProperties(UObject * Outer,const FPropertyParamsBase * const * PropertyArray,int32 NumProperties)
```

AST · строки 6499–6507

```
6502 Обновляет PropertyArray операцией += с NumProperties
6503 Цикл с условием — while (NumProperties)
6505   Вызывает ConstructFProperty(Outer, PropertyArray, NumProperties)
```

<a id="sym-1248489"></a>

## UECodeGen_Private::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6510 · function

```
void UECodeGen_Private::AddMetaData(UObject * Object,const FMetaDataPairParam * MetaDataArray,int32 NumMetaData)
```

AST · строки 6510–6520

```
6512 Если (NumMetaData)
6514   Объявляет — FMetaData& MetaData = Object->GetPackage()->GetMetaData();
6515   Цикл — for (const FMetaDataPairParam* MetaDataParam = MetaDataArray, *MetaDataParamEnd = MetaDataParam + NumMetaData; MetaDataParam != MetaDataParamEnd; ++MetaDataParam)
6517     Вызывает MetaData.SetValue(Object, UTF8_TO_TCHAR(MetaDataParam->NameUTF8), UTF8_TO_TCHAR(MetaDataParam->ValueUTF8))
```

<a id="sym-1248490"></a>

## UECodeGen_Private::ConstructUFunction

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6523 · function

```
void UECodeGen_Private::ConstructUFunction(UFunction ** SingletonPtr,const FFunctionParams & Params)
```

AST · строки 6523–6535

```
6525 Вызывает ConstructUFunctionHelper<UFunction>(*SingletonPtr, Params, SingletonPtr, [](UObject* Outer, UFunction* Super, FName FuncName, const FFunctionParams& Params) -> UFunction* { return new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) UFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize ); })
```

<a id="sym-1248491"></a>

## UECodeGen_Private::ConstructUFunction::__anon2974fa421a02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6527 · function

```
UFunction * UECodeGen_Private::ConstructUFunction::__anon2974fa421a02(UObject* Outer, UFunction* Super, FName FuncName, const FFunctionParams& Params)
```

Лямбда AST · строки 6527–6534

```
6526 Захват лямбды — []
6528 Возвращает new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) UFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize )
```

<a id="sym-1248492"></a>

## UECodeGen_Private::ConstructUDelegateFunction

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6537 · function

```
void UECodeGen_Private::ConstructUDelegateFunction(UFunction ** SingletonPtr,const FDelegateFunctionParams & Params)
```

AST · строки 6537–6549

```
6539 Вызывает ConstructUFunctionHelper<UFunction>(*SingletonPtr, Params, SingletonPtr, [](UObject* Outer, UFunction* Super, FName FuncName, const FDelegateFunctionParams& Params) -> UFunction* { return new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) UDelegateFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize ); })
```

<a id="sym-1248493"></a>

## UECodeGen_Private::ConstructUDelegateFunction::__anon2974fa421b02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6541 · function

```
UFunction * UECodeGen_Private::ConstructUDelegateFunction::__anon2974fa421b02(UObject* Outer, UFunction* Super, FName FuncName, const FDelegateFunctionParams& Params)
```

Лямбда AST · строки 6541–6548

```
6540 Захват лямбды — []
6542 Возвращает new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) UDelegateFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize )
```

<a id="sym-1248494"></a>

## UECodeGen_Private::ConstructUSparseDelegateFunction

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6551 · function

```
void UECodeGen_Private::ConstructUSparseDelegateFunction(UFunction ** SingletonPtr,const FSparseDelegateFunctionParams & Params)
```

AST · строки 6551–6566

```
6553 Вызывает ConstructUFunctionHelper<UFunction>(*SingletonPtr, Params, SingletonPtr, [](UObject* Outer, UFunction* Super, FName FuncName, const FSparseDelegateFunctionParams& Params) -> UFunction* { USparseDelegateFunction* NewFunction = new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) USparseDelegateFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize ); NewFunction->OwningClassName = FName(Params.OwningClassName); NewFunction->DelegateName = FName(Params.DelegateName); return NewFunction; })
```

<a id="sym-1248495"></a>

## UECodeGen_Private::ConstructUSparseDelegateFunction::__anon2974fa421c02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6555 · function

```
UFunction * UECodeGen_Private::ConstructUSparseDelegateFunction::__anon2974fa421c02(UObject* Outer, UFunction* Super, FName FuncName, const FSparseDelegateFunctionParams& Params)
```

Лямбда AST · строки 6555–6565

```
6554 Захват лямбды — []
6556 Объявляет — USparseDelegateFunction* NewFunction = new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) USparseDelegateFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize );
6562 Записывает в NewFunction->OwningClassName значение FName(Params.OwningClassName)
6563 Записывает в NewFunction->DelegateName значение FName(Params.DelegateName)
6564 Возвращает NewFunction
```

<a id="sym-1248496"></a>

## UECodeGen_Private::ConstructUEnum

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6569 · function

```
void UECodeGen_Private::ConstructUEnum(UEnum * & OutEnum,const FEnumParams & Params)
```

AST · строки 6569–6572

```
6571 Вызывает ConstructUEnumHelper<UEnum>(OutEnum, Params, [](UEnum*, const FEnumParams&) {})
```

<a id="sym-1248497"></a>

## UECodeGen_Private::ConstructUEnum::__anon2974fa421d02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6571 · function

```
UECodeGen_Private::ConstructUEnum::__anon2974fa421d02(UEnum*, const FEnumParams&)
```

Лямбда AST · строки 6571–6571

```
6571 Захват лямбды — []
6571 Пустое тело функции.
```

<a id="sym-1248498"></a>

## UECodeGen_Private::ConstructUScriptStruct

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6574 · function

```
void UECodeGen_Private::ConstructUScriptStruct(UScriptStruct * & OutStruct,const FStructParams & Params)
```

AST · строки 6574–6577

```
6576 Вызывает ConstructUScriptStructHelper<UScriptStruct>(OutStruct, Params, [](UScriptStruct*, const FStructParams&) {})
```

<a id="sym-1248499"></a>

## UECodeGen_Private::ConstructUScriptStruct::__anon2974fa421e02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6576 · function

```
UECodeGen_Private::ConstructUScriptStruct::__anon2974fa421e02(UScriptStruct*, const FStructParams&)
```

Лямбда AST · строки 6576–6576

```
6576 Захват лямбды — []
6576 Пустое тело функции.
```

<a id="sym-1248500"></a>

## UECodeGen_Private::ConstructUClass

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6579 · function

```
void UECodeGen_Private::ConstructUClass(UClass * & OutClass,const FClassParams & Params)
```

AST · строки 6579–6582

```
6581 Вызывает ConstructUClassHelper<UClass>(OutClass, Params, [](UClass*, const FClassParams&) {})
```

<a id="sym-1248501"></a>

## UECodeGen_Private::ConstructUClass::__anon2974fa421f02

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6581 · function

```
UECodeGen_Private::ConstructUClass::__anon2974fa421f02(UClass*, const FClassParams&)
```

Лямбда AST · строки 6581–6581

```
6581 Захват лямбды — []
6581 Пустое тело функции.
```

<a id="sym-1248502"></a>

## UECodeGen_Private::ConstructUPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6587 · function

```
UE_DISABLE_UBSAN void UECodeGen_Private::ConstructUPackage(UPackage * & OutPackage,const FPackageParams & Params)
```

AST · строки 6587–6649

```
6589 Если (OutPackage)
6591   Завершает вызов без значения
6594 Объявляет — UObject* FoundPackage = StaticFindObjectFast(UPackage::StaticClass(), nullptr, FName(UTF8_TO_TCHAR(Params.NameUTF8)), EFindObjectFlags::None);
6596 Ветка препроцессора — #if USE_PER_MODULE_UOBJECT_BOOTSTRAP
6597   Если (!FoundPackage)
6599     Вызывает UE_LOGF(LogUObjectGlobals, Log, "Creating package on the fly %ls", UTF8_TO_TCHAR(Params.NameUTF8))
6600     Вызывает ProcessNewlyLoadedUObjects(FName(UTF8_TO_TCHAR(Params.NameUTF8)), false)
6601     Записывает в FoundPackage значение CreatePackage(UTF8_TO_TCHAR(Params.NameUTF8))
6605 Вызывает checkf(FoundPackage, TEXT("Code not found for generated code (package %s)."), UTF8_TO_TCHAR(Params.NameUTF8))
6607 Объявляет — UPackage* NewPackage = CastChecked<UPackage>(FoundPackage);
6608 Записывает в OutPackage значение NewPackage
6610 Ветка препроцессора — #if WITH_METADATA
6611   Вызывает AddMetaData(NewPackage, Params.MetaDataArray, Params.NumMetaData)
6614 Вызывает NewPackage->SetPackageFlags(Params.PackageFlags)
6615 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6617   Объявляет — FGuid DeterministicGuid(Params.BodyCRC, Params.DeclarationsCRC, 0u, 0u);
6618   Вызывает NewPackage->SetPersistentGuid(DeterministicGuid)
6620   Объявляет — FIoHash SavedHash;
6621   Объявляет — constexpr size_t SavedHashSize = sizeof(SavedHash.GetBytes());
6622   Вызывает FMemory::Memcpy(&SavedHash.GetBytes(), &DeterministicGuid, FMath::Min(SavedHashSize, sizeof(DeterministicGuid)))
6624   Вызывает NewPackage->SetSavedHash(SavedHash)
6627 Ветка препроцессора — #if WITH_RELOAD
6628   Объявляет — TArray<UFunction*> Delegates;
6629   Вызывает Delegates.Reserve(Params.NumSingletons)
6631 Цикл — for (FTypeConstructFunc*const* SingletonFunc = Params.SingletonFuncArray, *const* SingletonFuncEnd = SingletonFunc + Params.NumSingletons; SingletonFunc != SingletonFuncEnd; ++SingletonFunc)
6633   Объявляет — UObject* Object = (*SingletonFunc)(ETypeConstructPhase::Outer);
6634   Ветка препроцессора — #if WITH_RELOAD
6635     Если (UFunction* Function = Cast<UFunction>(Object))
6637       Вызывает Delegates.Add(Function)
6640   Если (Object->GetOuter() == NewPackage)
6643     Вызывает NotifyRegistrationEvent(NewPackage->GetFName(), Object->GetFName(), ENotifyRegistrationType::NRT_NoExportObject, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Object)
6646 Ветка препроцессора — #if WITH_RELOAD
6647   Вызывает NewPackage->SetReloadDelegates(MoveTemp(Delegates))
```

<a id="sym-1248503"></a>

## FReferenceCollector::AddStableReferenceSetFwd

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6653 · function

```
void FReferenceCollector::AddStableReferenceSetFwd(TSet<FObjectPtr> * Objects)
```

AST · строки 6653–6656

```
6655 Вызывает AddStableReferenceSet(reinterpret_cast<TSet<TObjectPtr<UObject>>*>(Objects))
```

<a id="sym-1248504"></a>

## FReferenceCollector::AddStableReferenceArrayFwd

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6658 · function

```
void FReferenceCollector::AddStableReferenceArrayFwd(TArray<FObjectPtr> * Objects)
```

AST · строки 6658–6661

```
6660 Вызывает AddStableReferenceArray(reinterpret_cast<TArray<TObjectPtr<UObject>>*>(Objects))
```

<a id="sym-1248505"></a>

## FReferenceCollector::AddStableReferenceFwd

Source/Runtime/CoreUObject/Private/UObject/UObjectGlobals.cpp, строка 6663 · function

```
void FReferenceCollector::AddStableReferenceFwd(FObjectPtr * Object)
```

AST · строки 6663–6666

```
6665 Вызывает AddStableReference(reinterpret_cast<TObjectPtr<UObject>*>(Object))
```

<a id="sym-1248506"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUObjectHash,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1248507"></a>

## DEFINE_STAT

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 50 · prototype

```
DEFINE_STAT(STAT_Hash_NumObjects)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1248508"></a>

## GetMandatoryInternalExclusionFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 58 · function

```
EInternalObjectFlags GetMandatoryInternalExclusionFlags()
```

AST · строки 58–65

```
61 Объявляет — static constexpr EInternalObjectFlags MandatoryInternalExclusionFlags = EInternalObjectFlags::Unreachable | EInternalObjectFlags::AutoRTFMConstructionAborted;
64 Возвращает MandatoryInternalExclusionFlags | UE::GetAsyncLoadingInternalFlagsExclusion()
```

<a id="sym-1248509"></a>

## OnHashFailure

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 67 · function

```
FORCENOINLINE void OnHashFailure(UObjectBaseUtility * Object,const TCHAR * HashName,const TCHAR * FailureKind)
```

AST · строки 67–78

```
69 Вызывает UE_LOGF(LogUObjectHash, Error, "UObject %ls consistency failure (%ls). Checking for memory corruption", HashName, FailureKind)
70 Вызывает UE_CLOGF(!Object->IsValidLowLevelFast(false), LogUObjectHash, Fatal, "IsValidLowLevelFast failure")
71 Вызывает UE_CLOGF(!Object->IsValidLowLevel(), LogUObjectHash, Fatal, "IsValid failure")
72 Объявляет — UObjectBaseUtility* Outer = Object->GetOuter();
73 Вызывает UE_CLOGF(Outer && !Outer->IsValidLowLevelFast(false), LogUObjectHash, Fatal, "Outer IsValidLowLevelFast failure")
74 Объявляет — UObjectBaseUtility* Class = Object->GetClass();
75 Вызывает UE_CLOGF(Class && !Class->IsValidLowLevelFast(false), LogUObjectHash, Fatal, "Class IsvalidLowLevelFast failure")
77 Вызывает UE_LOGF(LogUObjectHash, Fatal, "Unidentified failure for object %ls, hash itself may be corrupted or buggy.", *Object->GetFullName())
```

<a id="sym-1248510"></a>

## FSetHashBucket::GetItems

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 108 · function

```
TCompactSet<UObjectBase * > * FSetHashBucket::GetItems()
```

Границы Ctags · строки 108–115

```
110 Если (Elements[1] && !Elements[0])
112   Возвращает (TCompactSet<UObjectBase*>*)Elements[1]
114 Возвращает nullptr
```

<a id="sym-1248511"></a>

## FSetHashBucket::GetItems

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 117 · function

```
const TCompactSet<UObjectBase * > * FSetHashBucket::GetItems() const
```

AST · строки 117–124

```
119 Если (Elements[1] && !Elements[0])
121   Возвращает (TCompactSet<UObjectBase*>*)Elements[1]
123 Возвращает nullptr
```

<a id="sym-1248512"></a>

## FSetHashBucket::FSetHashBucket

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 127 · function

```
FSetHashBucket::FSetHashBucket()
```

AST · строки 127–131

```
129 Записывает в Elements[0] значение nullptr
130 Записывает в Elements[1] значение nullptr
```

<a id="sym-1248513"></a>

## FSetHashBucket::~FSetHashBucket

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 133 · function

```
FSetHashBucket::~FSetHashBucket()
```

AST · строки 133–136

```
135 Операция — delete GetItems()
```

<a id="sym-1248514"></a>

## FSetHashBucket::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 139 · function

```
void FSetHashBucket::Add(UObjectBase * Object)
```

AST · строки 139–164

```
141 Объявляет — TCompactSet<UObjectBase*>* Items = GetItems();
142 Если (Items)
144   Вызывает Items->Add(Object)
146 Иначе
146   Если (Elements[0] && Elements[1])
148     Записывает в Items значение new TCompactSet<UObjectBase*>()
149     Вызывает Items->Add((UObjectBase*)Elements[0])
150     Вызывает Items->Add((UObjectBase*)Elements[1])
151     Вызывает Items->Add(Object)
152     Записывает в Elements[0] значение nullptr
153     Записывает в Elements[1] значение Items
155   Иначе
155     Если (Elements[0])
157       Записывает в Elements[1] значение Object
159     Иначе
161       Записывает в Elements[0] значение Object
162       Вызывает checkSlow(!Elements[1])
```

<a id="sym-1248515"></a>

## FSetHashBucket::Remove

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 167 · function

```
int32 FSetHashBucket::Remove(UObjectBase * Object)
```

AST · строки 167–196

```
169 Объявляет — int32 Result = 0;
170 Объявляет — TCompactSet<UObjectBase*>* Items = GetItems();
171 Если (Items)
173   Записывает в Result значение Items->Remove(Object)
174   Если (Items->Num() <= 2)
176     Объявляет — auto It = TCompactSet<UObjectBase*>::TIterator(*Items);
177     Записывает в Elements[0] значение *It
178     Вызывает checkSlow((bool)It)
179     Операция — ++It
180     Записывает в Elements[1] значение *It
181     Операция — delete Items
184 Иначе
184   Если (Object == Elements[1])
186     Записывает в Result значение 1
187     Записывает в Elements[1] значение nullptr
189   Иначе
189     Если (Object == Elements[0])
191       Записывает в Result значение 1
192       Записывает в Elements[0] значение Elements[1]
193       Записывает в Elements[1] значение nullptr
195 Возвращает Result
```

<a id="sym-1248516"></a>

## FSetHashBucket::Contains

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 199 · function

```
bool FSetHashBucket::Contains(UObjectBase * Object) const
```

AST · строки 199–207

```
201 Объявляет — const TCompactSet<UObjectBase*>* Items = GetItems();
202 Если (Items)
204   Возвращает Items->Contains(Object)
206 Возвращает Object == Elements[0] || Object == Elements[1]
```

<a id="sym-1248517"></a>

## FSetHashBucket::Num

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 210 · function

```
int32 FSetHashBucket::Num() const
```

AST · строки 210–218

```
212 Объявляет — const TCompactSet<UObjectBase*>* Items = GetItems();
213 Если (Items)
215   Возвращает Items->Num()
217 Возвращает !!Elements[0] + !!Elements[1]
```

<a id="sym-1248518"></a>

## FSetHashBucket::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 221 · function

```
SIZE_T FSetHashBucket::GetAllocatedSize() const
```

AST · строки 221–229

```
223 Объявляет — const TCompactSet<UObjectBase*>* Items = GetItems();
224 Если (Items)
226   Возвращает sizeof(*Items) + Items->GetAllocatedSize()
228 Возвращает 0
```

<a id="sym-1248519"></a>

## FSetHashBucket::Shrink

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 231 · function

```
void FSetHashBucket::Shrink()
```

AST · строки 231–238

```
233 Объявляет — TCompactSet<UObjectBase*>* Items = GetItems();
234 Если (Items)
236   Вызывает Items->Compact()
```

<a id="sym-1248520"></a>

## FSetHashBucket::CreateIterator

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 240 · prototype

```
struct:THashBucketIterator FSetHashBucket::CreateIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1248521"></a>

## FSetHashBucket::GetIterator

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 243 · function

```
TCompactSet<UObjectBase * >::TIterator FSetHashBucket::GetIterator()
```

Границы Ctags · строки 243–247

```
245 Объявляет — TCompactSet<UObjectBase*>* Items = GetItems();
246 Возвращает Items ? Items->CreateIterator() : EmptyBucket.CreateIterator()
```

<a id="sym-1248522"></a>

## FArrayHashBucket::FObjectsArray::Remove

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 261 · function

```
bool FArrayHashBucket::FObjectsArray::Remove(UObjectBase * Object)
```

AST · строки 261–272

```
263 Объявляет — const uint32 Index = TArray<UObjectBase*>::Find(Object);
264 Если (Index != INDEX_NONE)
266   Вызывает RemoveAt(Index, 1)
268   Возвращает true
271 Возвращает false
```

<a id="sym-1248523"></a>

## FArrayHashBucket::FObjectsArray::FObjectsArray

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 274 · function

```
FArrayHashBucket::FObjectsArray::FObjectsArray()
```

AST · строки 274–277

```
276 Операция — static_assert(offsetof(FObjectsArray, ArrayNum) == sizeof(UObjectBase*));
```

<a id="sym-1248524"></a>

## FArrayHashBucket::GetItems

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 302 · function

```
FObjectsArray * FArrayHashBucket::GetItems()
```

Границы Ctags · строки 302–309

```
304 Если (ObjectsList.Num())
306   Возвращает &ObjectsList
308 Возвращает nullptr
```

<a id="sym-1248525"></a>

## FArrayHashBucket::GetItems

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 311 · function

```
const FObjectsArray * FArrayHashBucket::GetItems() const
```

AST · строки 311–318

```
313 Если (ObjectsList.Num())
315   Возвращает &ObjectsList
317 Возвращает nullptr
```

<a id="sym-1248526"></a>

## FArrayHashBucket::FArrayHashBucket

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 320 · function

```
FArrayHashBucket::FArrayHashBucket()
```

Границы Ctags · строки 320–323

```
322 Пустое тело функции.
```

<a id="sym-1248527"></a>

## FArrayHashBucket::FArrayHashBucket

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 325 · function

```
FArrayHashBucket::FArrayHashBucket(const FArrayHashBucket & Other)
```

Границы Ctags · строки 325–328

```
327 Пустое тело функции.
```

<a id="sym-1248528"></a>

## FArrayHashBucket::~FArrayHashBucket

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 330 · function

```
FArrayHashBucket::~FArrayHashBucket()
```

AST · строки 330–337

```
332 Объявляет — FObjectsArray* List = GetItems();
333 Если (List)
335   Вызывает DestroyList(List)
```

<a id="sym-1248529"></a>

## FArrayHashBucket::DestroyList

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 339 · function

```
void FArrayHashBucket::DestroyList(FObjectsArray * List)
```

AST · строки 339–342

```
341 Вызывает List->~FObjectsArray()
```

<a id="sym-1248530"></a>

## FArrayHashBucket::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 345 · function

```
int32 FArrayHashBucket::Add(UObjectBase * Object)
```

AST · строки 345–365

```
347 Объявляет — FObjectsArray* Items = GetItems();
348 Если (Items)
350   Возвращает Items->Add(Object)
352 Иначе
352   Если (Elements[0])
354     Объявляет — UObjectBase* Tmp = Elements[0];
355     Операция — new (&ObjectsList) FObjectsArray()
356     Вызывает ObjectsList.Add(Tmp)
357     Возвращает ObjectsList.Add(Object)
359   Иначе
361     Записывает в Elements[0] значение Object
362     Вызывает checkSlow(!Elements[1])
363     Возвращает 0
```

<a id="sym-1248531"></a>

## FArrayHashBucket::Remove

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 368 · function

```
int32 FArrayHashBucket::Remove(UObjectBase * Object)
```

AST · строки 368–392

```
370 Объявляет — FObjectsArray* Items = GetItems();
371 Если (Items)
373   Если (Items->Remove(Object))
375     Если (Items->Num() == 1)
377       Объявляет — UObjectBase* Tmp = (*Items)[0];
378       Вызывает DestroyList(Items)
379       Записывает в Elements[0] значение Tmp
380       Записывает в Elements[1] значение nullptr
383     Возвращает 1
386 Иначе
386   Если (Object == Elements[0])
388     Записывает в Elements[0] значение nullptr
389     Возвращает 1
391 Возвращает 0
```

<a id="sym-1248532"></a>

## FArrayHashBucket::Contains

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 395 · function

```
bool FArrayHashBucket::Contains(UObjectBase * Object) const
```

AST · строки 395–403

```
397 Объявляет — const FObjectsArray* Items = GetItems();
398 Если (Items)
400   Возвращает Items->Contains(Object)
402 Возвращает Object == Elements[0]
```

<a id="sym-1248533"></a>

## FArrayHashBucket::Num

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 406 · function

```
int32 FArrayHashBucket::Num() const
```

AST · строки 406–414

```
408 Объявляет — const FObjectsArray* Items = GetItems();
409 Если (Items)
411   Возвращает Items->Num()
413 Возвращает !!Elements[0]
```

<a id="sym-1248534"></a>

## FArrayHashBucket::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 417 · function

```
SIZE_T FArrayHashBucket::GetAllocatedSize() const
```

AST · строки 417–425

```
419 Объявляет — const FObjectsArray* Items = GetItems();
420 Если (Items)
422   Возвращает Items->GetAllocatedSize()
424 Возвращает 0
```

<a id="sym-1248535"></a>

## FArrayHashBucket::Shrink

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 427 · function

```
void FArrayHashBucket::Shrink()
```

AST · строки 427–434

```
429 Объявляет — FObjectsArray* Items = GetItems();
430 Если (Items)
432   Вызывает Items->Shrink()
```

<a id="sym-1248536"></a>

## FArrayHashBucket::CreateIterator

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 436 · prototype

```
struct:THashBucketIterator FArrayHashBucket::CreateIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1248537"></a>

## FArrayHashBucket::Last

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 440 · function

```
UObjectBase * & FArrayHashBucket::Last()
```

Границы Ctags · строки 440–449

```
442 Объявляет — FObjectsArray* Items = GetItems();
443 Если (Items)
445   Возвращает Items->Last()
448 Возвращает Elements[0]
```

<a id="sym-1248538"></a>

## FArrayHashBucket::Pop

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 451 · function

```
void FArrayHashBucket::Pop()
```

AST · строки 451–469

```
453 Объявляет — FObjectsArray* Items = GetItems();
454 Если (Items)
456   Вызывает Items->Pop()
458   Если (Items->Num() == 0)
460     Вызывает DestroyList(Items)
461     Записывает в Elements[0] значение nullptr
462     Записывает в Elements[1] значение nullptr
465 Иначе
467   Записывает в Elements[0] значение nullptr
```

<a id="sym-1248539"></a>

## FArrayHashBucket::operator []

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 471 · function

```
UObjectBase * & FArrayHashBucket::operator [](int32 Index)
```

Границы Ctags · строки 471–481

```
473 Объявляет — FObjectsArray* Items = GetItems();
474 Если (Items)
476   Возвращает (*Items)[Index]
479 Вызывает checkSlow(Index == 0)
480 Возвращает Elements[0]
```

<a id="sym-1248540"></a>

## FArrayHashBucket::GetIterator

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 486 · function

```
TIterator FArrayHashBucket::GetIterator()
```

AST · строки 486–490

```
488 Объявляет — FObjectsArray* Items = GetItems();
489 Возвращает Items ? Items->CreateIterator() : EmptyBucket.CreateIterator()
```

<a id="sym-1248541"></a>

## THashBucketIterator::THashBucketIterator

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 506 · function

```
THashBucketIterator::THashBucketIterator(T & InBucket)
```

Границы Ctags · строки 506–513

```
512 Пустое тело функции.
```

<a id="sym-1248542"></a>

## THashBucketIterator::operator ++

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 516 · function

```
THashBucketIterator & THashBucketIterator::operator ++()
```

Границы Ctags · строки 516–528

```
518 Если (bItems)
520   Операция — ++Iterator
522 Иначе
524   Записывает в bReachedEndNoItems значение bSecondItem || !Bucket.Elements[1]
525   Записывает в bSecondItem значение true
527 Возвращает *this
```

<a id="sym-1248543"></a>

## THashBucketIterator::operator bool

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 531 · function

```
THashBucketIterator::operator bool() const
```

Границы Ctags · строки 531–541

```
533 Если (bItems)
535   Возвращает (bool)Iterator
537 Иначе
539   Возвращает !bReachedEndNoItems
```

<a id="sym-1248544"></a>

## THashBucketIterator::operator !

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 544 · function

```
bool THashBucketIterator::operator !() const
```

AST · строки 544–547

```
546 Возвращает !(bool)*this
```

<a id="sym-1248545"></a>

## THashBucketIterator::operator *

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 549 · function

```
UObjectBase * & THashBucketIterator::operator *()
```

Границы Ctags · строки 549–559

```
551 Если (bItems)
553   Возвращает *Iterator
555 Иначе
557   Возвращает (UObjectBase*&)Bucket.Elements[!!bSecondItem]
```

<a id="sym-1248546"></a>

## FArrayHashBucket::CreateIterator

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 562 · function

```
THashBucketIterator<FArrayHashBucket> FArrayHashBucket::CreateIterator()
```

Возвращает результат THashBucketIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 562–565

```
564 Возвращает THashBucketIterator(*this)
```

<a id="sym-1248547"></a>

## FSetHashBucket::CreateIterator

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 567 · function

```
THashBucketIterator<FSetHashBucket> FSetHashBucket::CreateIterator()
```

Возвращает результат THashBucketIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 567–570

```
569 Возвращает THashBucketIterator(*this)
```

<a id="sym-1248548"></a>

## TBucketMap::LockReadOnly

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 601 · function

```
void TBucketMap::LockReadOnly()
```

AST · строки 601–606

```
603 Ветка препроцессора — #if !UE_BUILD_SHIPPING
604   Операция — ReadOnlyLock++
```

<a id="sym-1248549"></a>

## TBucketMap::UnlockReadOnly

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 607 · function

```
void TBucketMap::UnlockReadOnly()
```

AST · строки 607–613

```
609 Ветка препроцессора — #if !UE_BUILD_SHIPPING
610   Операция — ReadOnlyLock--
611   Вызывает check(ReadOnlyLock >= 0)
```

<a id="sym-1248550"></a>

## TBucketMap::Compact

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 615 · function

```
void TBucketMap::Compact()
```

AST · строки 615–621

```
617 Ветка препроцессора — #if !UE_BUILD_SHIPPING
618   Вызывает UE_CLOGF(ReadOnlyLock != 0, LogObj, Fatal, "Trying to modify UObject map (Compact) that is currently being iterated. Please make sure you're not creating new UObjects or Garbage Collecting while iterating UObject hash tables.")
620 Вызывает Super::Compact()
```

<a id="sym-1248551"></a>

## TBucketMap::Add

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 623 · function

```
void TBucketMap::Add(const T & Key)
```

AST · строки 623–629

```
625 Ветка препроцессора — #if !UE_BUILD_SHIPPING
626   Вызывает UE_CLOGF(ReadOnlyLock != 0, LogObj, Fatal, "Trying to modify UObject map (Add) that is currently being iterated. Please make sure you're not creating new UObjects or Garbage Collecting while iterating UObject hash tables.")
628 Вызывает Super::Add(Key)
```

<a id="sym-1248552"></a>

## TBucketMap::Remove

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 631 · function

```
void TBucketMap::Remove(const T & Key)
```

AST · строки 631–637

```
633 Ветка препроцессора — #if !UE_BUILD_SHIPPING
634   Вызывает UE_CLOGF(ReadOnlyLock != 0, LogObj, Fatal, "Trying to modify UObject map (Remove) that is currently being iterated. Please make sure you're not creating new UObjects or Garbage Collecting while iterating UObject hash tables.")
636 Вызывает Super::Remove(Key)
```

<a id="sym-1248553"></a>

## TBucketMap::FindOrAdd

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 639 · function

```
K & TBucketMap::FindOrAdd(const T & Key)
```

Границы Ctags · строки 639–645

```
641 Ветка препроцессора — #if !UE_BUILD_SHIPPING
642   Вызывает UE_CLOGF(ReadOnlyLock != 0, LogObj, Fatal, "Trying to modify UObject map (FindOrAdd) that is currently being iterated. Please make sure you're not creating new UObjects or Garbage Collecting while iterating UObject hash tables.")
644 Возвращает Super::FindOrAdd(Key)
```

<a id="sym-1248554"></a>

## TBucketMap::FindOrAdd

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 647 · function

```
K & TBucketMap::FindOrAdd(T && Key)
```

Границы Ctags · строки 647–653

```
649 Ветка препроцессора — #if !UE_BUILD_SHIPPING
650   Вызывает UE_CLOGF(ReadOnlyLock != 0, LogObj, Fatal, "Trying to modify UObject map (FindOrAdd) that is currently being iterated. Please make sure you're not creating new UObjects or Garbage Collecting while iterating UObject hash tables.")
652 Возвращает Super::FindOrAdd(Key)
```

<a id="sym-1248555"></a>

## TBucketMapLock::TBucketMapLock

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 663 · function

```
TBucketMapLock::TBucketMapLock(T & InMap)
```

AST · строки 663–667

```
664 Инициализирует — : Map(InMap)
666 Вызывает Map.LockReadOnly()
```

<a id="sym-1248556"></a>

## TBucketMapLock::~TBucketMapLock

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 668 · function

```
TBucketMapLock::~TBucketMapLock()
```

Передаёт управление Map.UnlockReadOnly без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 668–671

```
670 Вызывает Map.UnlockReadOnly()
```

<a id="sym-1248557"></a>

## FUObjectHashTables::FUObjectHashTables

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 705 · function

```
FUObjectHashTables::FUObjectHashTables()
```

AST · строки 705–709

```
706 Инициализирует — : AllClassesVersion(0) , NativeClassesVersion(0)
708 Пустое тело функции.
```

<a id="sym-1248558"></a>

## FUObjectHashTables::ShrinkMaps

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 712 · function

```
UE_AUTORTFM_NOAUTORTFM void FUObjectHashTables::ShrinkMaps()
```

AST · строки 712–771

```
714 Объявляет — const EParallelForFlags BaseFlags = FTaskGraphInterface::IsRunning() ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread;
715 Объявляет — double StartTime = FPlatformTime::Seconds();
716 Объявляет — constexpr int32 NumHashTables = UE_WITH_REMOTE_OBJECT_HANDLE ? 8 : 7;
717 Вызывает ParallelFor(NumHashTables, [this](int32 Index) { switch (Index) { case 0: Hash.Compact(); for (auto& Pair : Hash) { Pair.Value.Shrink(); } break; case 1: HashOuter.Compact(); break; case 2: ObjectOuterMap.Compact(); for (auto& Pair : ObjectOuterMap) { Pair.Value.Shrink(); } break; case 3: ClassToObjectListMap.Compact(); for (auto& Pair : ClassToObjectListMap) { Pair.Value.Shrink(); } break; case 4: ClassToChildListMap.Compact(); for (auto& Pair : ClassToChildListMap) { Pair.Value.Shrink(); } break; case 5: PackageToObjectListMap.Compact(); for (auto& Pair : PackageToObjectListMap) { Pair.Value.Shrink(); } break; case 6: ObjectToPackageMap.Compact(); break; #if UE_WITH_REMOTE_OBJECT_HANDLE case 7: HashId.Compact(); break; #endif } }, BaseFlags | EParallelForFlags::Unbalanced)
770 Вызывает UE_LOGF(LogUObjectHash, Log, "Compacting FUObjectHashTables data took %6.2fms", 1000.0f * float(FPlatformTime::Seconds() - StartTime))
```

<a id="sym-1248559"></a>

## FUObjectHashTables::ShrinkMaps::__anon39ca27020302

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 719 · function

```
FUObjectHashTables::ShrinkMaps::__anon39ca27020302(int32 Index)
```

Лямбда AST · строки 719–769

```
718 Захват лямбды — [this]
720 Выбор ветви — switch (Index)
722   Ветка 0
723     Вызывает Hash.Compact()
724     Перебор — for (auto& Pair : Hash)
726       Вызывает Pair.Value.Shrink()
728     Выходит из ближайшего цикла или switch — break;
729   Ветка 1
730     Вызывает HashOuter.Compact()
731     Выходит из ближайшего цикла или switch — break;
732   Ветка 2
733     Вызывает ObjectOuterMap.Compact()
734     Перебор — for (auto& Pair : ObjectOuterMap)
736       Вызывает Pair.Value.Shrink()
738     Выходит из ближайшего цикла или switch — break;
739   Ветка 3
740     Вызывает ClassToObjectListMap.Compact()
741     Перебор — for (auto& Pair : ClassToObjectListMap)
743       Вызывает Pair.Value.Shrink()
745     Выходит из ближайшего цикла или switch — break;
746   Ветка 4
747     Вызывает ClassToChildListMap.Compact()
748     Перебор — for (auto& Pair : ClassToChildListMap)
750       Вызывает Pair.Value.Shrink()
752     Выходит из ближайшего цикла или switch — break;
753   Ветка 5
754     Вызывает PackageToObjectListMap.Compact()
755     Перебор — for (auto& Pair : PackageToObjectListMap)
757       Вызывает Pair.Value.Shrink()
759     Выходит из ближайшего цикла или switch — break;
760   Ветка 6
761     Вызывает ObjectToPackageMap.Compact()
762     Выходит из ближайшего цикла или switch — break;
763   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
764     Ветка 7
765       Вызывает HashId.Compact()
766       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1248560"></a>

## FUObjectHashTables::PairExistsInHash

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 774 · function

```
bool FUObjectHashTables::PairExistsInHash(int32 InHash,UObjectBase * Object)
```

AST · строки 774–783

```
776 Объявляет — bool bResult = false;
777 Объявляет — FHashBucket* Bucket = Hash.Find(InHash);
778 Если (Bucket)
780   Записывает в bResult значение Bucket->Contains(Object)
782 Возвращает bResult
```

<a id="sym-1248561"></a>

## FUObjectHashTables::AddToHash

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 785 · function

```
void FUObjectHashTables::AddToHash(int32 InHash,UObjectBase * Object)
```

AST · строки 785–789

```
787 Объявляет — FHashBucket& Bucket = Hash.FindOrAdd(InHash);
788 Вызывает Bucket.Add(Object)
```

<a id="sym-1248562"></a>

## FUObjectHashTables::RemoveFromHash

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 791 · function

```
int32 FUObjectHashTables::RemoveFromHash(int32 InHash,UObjectBase * Object)
```

AST · строки 791–804

```
793 Объявляет — int32 NumRemoved = 0;
794 Объявляет — FHashBucket* Bucket = Hash.Find(InHash);
795 Если (Bucket)
797   Записывает в NumRemoved значение Bucket->Remove(Object)
798   Если (Bucket->Num() == 0)
800     Вызывает Hash.Remove(InHash)
803 Возвращает NumRemoved
```

<a id="sym-1248563"></a>

## FUObjectHashTables::Lock

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 806 · function

```
void FUObjectHashTables::Lock()
```

Передаёт управление CriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 806–809

```
808 Вызывает CriticalSection.Lock()
```

<a id="sym-1248564"></a>

## FUObjectHashTables::Unlock

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 811 · function

```
void FUObjectHashTables::Unlock()
```

Передаёт управление CriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 811–814

```
813 Вызывает CriticalSection.Unlock()
```

<a id="sym-1248565"></a>

## FUObjectHashTables::Get

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 816 · function

```
FUObjectHashTables & FUObjectHashTables::Get()
```

Границы Ctags · строки 816–820

```
818 Объявляет — static FUObjectHashTables Singleton;
819 Возвращает Singleton
```

<a id="sym-1248566"></a>

## FHashTableLock::FHashTableLock

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 829 · function

```
FHashTableLock::FHashTableLock(FUObjectHashTables & InTables)
```

AST · строки 829–844

```
831 Ветка препроцессора — #if THREADSAFE_UOBJECTS
832   Если (!(IsGarbageCollectingAndLockingUObjectHashTables() && IsInGameThread()))
834     Записывает в Tables значение &InTables
835     Вызывает InTables.Lock()
837   Иначе
839     Записывает в Tables значение nullptr
841   Ветка препроцессора — #else
842     Вызывает check(IsInGameThread())
```

<a id="sym-1248567"></a>

## FHashTableLock::~FHashTableLock

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 845 · function

```
FHashTableLock::~FHashTableLock()
```

AST · строки 845–853

```
847 Ветка препроцессора — #if THREADSAFE_UOBJECTS
848   Если (Tables)
850     Вызывает Tables->Unlock()
```

<a id="sym-1248568"></a>

## GetObjectHash

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 861 · function

```
int32 GetObjectHash(FName ObjName)
```

Возвращает результат GetTypeHash с аргументами ObjName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–864

```
863 Возвращает GetTypeHash(ObjName)
```

<a id="sym-1248569"></a>

## GetObjectOuterHash

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 875 · function

```
int32 GetObjectOuterHash(FName ObjName,PTRINT Outer)
```

AST · строки 875–878

```
877 Возвращает GetTypeHash(ObjName) + static_cast<int32>(Outer >> 6)
```

<a id="sym-1248570"></a>

## StaticFindObjectFastExplicitThreadSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 880 · function

```
UObject * StaticFindObjectFastExplicitThreadSafe(FUObjectHashTables & ThreadHash,const UClass * ObjectClass,FName ObjectName,const FString & ObjectPathName,EFindObjectFlags Flags,EObjectFlags ExcludeFlags)
```

AST · строки 880–919

```
882 Объявляет — const EInternalObjectFlags ExclusiveInternalFlags = GetMandatoryInternalExclusionFlags();
885 Объявляет — int32 Hash = GetObjectHash(ObjectName);
886 Объявляет — FHashTableLock HashLock(ThreadHash);
887 Объявляет — FHashBucket* Bucket = ThreadHash.Hash.Find(Hash);
888 Если (Bucket)
890   Объявляет — bool bExactClass = !!(Flags & EFindObjectFlags::ExactClass);
891   Цикл — for (FHashBucketIterator It(*Bucket); It; ++It)
893     Объявляет — UObject* Object = (UObject*)*It;
894     Если ((Object->GetFName() == ObjectName) /* Don't return objects that have any of the exclusive flags set */ && !Object->HasAnyFlags(ExcludeFlags) && !Object->HasAnyInternalFlags(ExclusiveInternalFlags) /** If a class was specified, check that the object is of the correct class */ && (ObjectClass == nullptr || (bExactClass ? Object->GetClass() == ObjectClass : Object->IsA(ObjectClass))) )
907       Объявляет — FString ObjectPath = Object->GetPathName();
909       Если (ObjectPath == ObjectPathName)
911         Вызывает checkf(!Object->IsUnreachable(), TEXT("%s"), *Object->GetFullName())
912         Возвращает Object
918 Возвращает nullptr
```

<a id="sym-1248571"></a>

## StaticFindObjectFastExplicit

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 931 · function

```
UObject * StaticFindObjectFastExplicit(const UClass * ObjectClass,FName ObjectName,const FString & ObjectPathName,EFindObjectFlags Flags,EObjectFlags ExcludeFlags)
```

AST · строки 931–941

```
933 Вызывает checkSlow(FPackageName::IsShortPackageName(ObjectName))
936 Объявляет — const int32 Hash = GetObjectHash( ObjectName );
937 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
938 Объявляет — UObject* Result = StaticFindObjectFastExplicitThreadSafe( ThreadHash, ObjectClass, ObjectName, ObjectPathName, Flags, ExcludeFlags );
940 Возвращает Result
```

<a id="sym-1248572"></a>

## NameEndsWith

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 943 · function

```
bool NameEndsWith(FName Name,FName Suffix)
```

AST · строки 943–961

```
945 Если (Name == Suffix)
947   Возвращает true
950 Если (Name.GetNumber() != Suffix.GetNumber())
952   Возвращает false
955 Объявляет — TCHAR PlainName[NAME_SIZE];
956 Объявляет — TCHAR PlainSuffix[NAME_SIZE];
957 Объявляет — uint32 NameLen = Name.GetPlainNameString(PlainName);
958 Объявляет — uint32 SuffixLen = Suffix.GetPlainNameString(PlainSuffix);
960 Возвращает NameLen >= SuffixLen && FCString::Strnicmp(PlainName + NameLen - SuffixLen, PlainSuffix, SuffixLen) == 0
```

<a id="sym-1248573"></a>

## FObjectSearchPath::FObjectSearchPath

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 971 · function

```
FObjectSearchPath::FObjectSearchPath(FName InPath)
```

AST · строки 971–988

```
973 Объявляет — TCHAR Buffer[NAME_SIZE];
974 Вызывает InPath.GetPlainNameString(Buffer)
976 Объявляет — constexpr FAsciiSet DotColon(".:");
977 Объявляет — const TCHAR* Begin = Buffer;
978 Объявляет — const TCHAR* End = FAsciiSet::FindFirstOrEnd(Begin, DotColon);
979 Цикл с условием — while (*End != '\0')
981   Вызывает Outers.Add(FName(UE_PTRDIFF_TO_INT32(End - Begin), Begin))
983   Записывает в Begin значение End + 1
984   Записывает в End значение FAsciiSet::FindFirstOrEnd(Begin, DotColon)
987 Записывает в Inner значение Outers.Num() == 0 ? InPath : FName(FStringView(Begin, UE_PTRDIFF_TO_INT32(End - Begin)), InPath.GetNumber())
```

<a id="sym-1248574"></a>

## FObjectSearchPath::MatchOuterNames

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 990 · function

```
bool FObjectSearchPath::MatchOuterNames(UObject * Outer) const
```

AST · строки 990–1008

```
992 Если (Outers.Num() == 0)
994   Возвращает true
997 Цикл — for (int32 Idx = Outers.Num() - 1; Idx > 0; --Idx)
999   Если (!Outer || Outer->GetFName() != Outers[Idx])
1001     Возвращает false
1004   Записывает в Outer значение Outer->GetOuter()
1007 Возвращает Outer && NameEndsWith(Outer->GetFName(), Outers[0])
```

<a id="sym-1248575"></a>

## StaticFindObjectInPackageInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1011 · function

```
UObject * StaticFindObjectInPackageInternal(FUObjectHashTables & ThreadHash,const UClass * ObjectClass,const UPackage * ObjectPackage,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExcludeFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 1011–1044

```
1013 Обновляет ExclusiveInternalFlags операцией |= с GetMandatoryInternalExclusionFlags()
1014 Объявляет — UObject* Result = nullptr;
1015 Если (FHashBucket* Inners = ThreadHash.PackageToObjectListMap.Find(ObjectPackage))
1017   Объявляет — bool bExactClass = !!(Flags & EFindObjectFlags::ExactClass);
1018   Цикл — for (FHashBucketIterator It(*Inners); It; ++It)
1020     Объявляет — UObject* Object = static_cast<UObject*>(*It);
1021     Если ((Object->GetFName() == ObjectName) /* Don't return objects that have any of the exclusive flags set */ && !Object->HasAnyFlags(ExcludeFlags) /** Do not return ourselves (Packages currently have themselves as their package. )*/ && Object != ObjectPackage /** If a class was specified, check that the object is of the correct class */ && (ObjectClass == nullptr || (bExactClass ? Object->GetClass() == ObjectClass : Object->IsA(ObjectClass))) /** Include (or not) pending kill objects */ && !Object->HasAnyInternalFlags(ExclusiveInternalFlags))
1037       Вызывает checkf(!Object->IsUnreachable(), TEXT("%s"), *Object->GetFullName())
1038       Записывает в Result значение Object
1039       Выходит из ближайшего цикла или switch — break;
1043 Возвращает Result
```

<a id="sym-1248576"></a>

## StaticFindObjectFastInternalThreadSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1046 · function

```
UObject * StaticFindObjectFastInternalThreadSafe(FUObjectHashTables & ThreadHash,const UClass * ObjectClass,const UObject * ObjectOuter,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExcludeFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 1046–1160

```
1048 Обновляет ExclusiveInternalFlags операцией |= с GetMandatoryInternalExclusionFlags()
1051 Объявляет — UObject* Result = nullptr;
1052 Если (ObjectOuter != nullptr)
1054   Объявляет — int32 Hash = GetObjectOuterHash(ObjectName, (PTRINT)ObjectOuter);
1055   Объявляет — FHashTableLock HashLock(ThreadHash);
1056   Объявляет — bool bExactClass = !!(Flags & EFindObjectFlags::ExactClass);
1057   Цикл — for (TMultiMap<int32, uint32>::TConstKeyIterator HashIt(ThreadHash.HashOuter, Hash); HashIt; ++HashIt)
1059     Объявляет — FUObjectItem* ObjectEntry = GUObjectArray.IndexToObject(HashIt.Value());
1060     Объявляет — UObject* Object = static_cast<UObject*>(ObjectEntry->GetObject());
1061     Если ((Object->GetFName() == ObjectName) /* Don't return objects that have any of the exclusive flags set */ && !Object->HasAnyFlags(ExcludeFlags) /* check that the object has the correct Outer */ && Object->GetOuter() == ObjectOuter /** If a class was specified, check that the object is of the correct class */ && (ObjectClass == nullptr || (bExactClass ? Object->GetClass() == ObjectClass : Object->IsA(ObjectClass))) /** Include (or not) pending kill objects */ && !ObjectEntry->HasAnyFlags(ExclusiveInternalFlags))
1077       Вызывает checkf(!ObjectEntry->IsUnreachable(), TEXT("%s"), *Object->GetFullName())
1078       Если (Result)
1080         Вызывает UE_LOGF(LogUObjectHash, Warning, "Ambiguous search, could be %ls or %ls", *GetFullNameSafe(Result), *GetFullNameSafe(Object))
1082       Иначе
1084         Записывает в Result значение Object
1086       Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
1087         Выходит из ближайшего цикла или switch — break;
1092   Ветка препроцессора — #if WITH_EDITOR
1094     Если (Result == nullptr)
1096       Если (const UPackage* ObjectPackage = Cast<UPackage>(ObjectOuter))
1098         Записывает в Result значение StaticFindObjectInPackageInternal(ThreadHash, ObjectClass, ObjectPackage, ObjectName, Flags, ExcludeFlags, ExclusiveInternalFlags)
1103 Иначе
1105   Объявляет — FObjectSearchPath SearchPath(ObjectName);
1107   Объявляет — const int32 Hash = GetObjectHash(SearchPath.Inner);
1108   Объявляет — FHashTableLock HashLock(ThreadHash);
1110   Объявляет — FHashBucket* Bucket = ThreadHash.Hash.Find(Hash);
1111   Если (Bucket)
1113     Объявляет — bool bExactClass = !!(Flags & EFindObjectFlags::ExactClass);
1114     Цикл — for (FHashBucketIterator It(*Bucket); It; ++It)
1116       Объявляет — UObject* Object = (UObject*)*It;
1118       Если ((Object->GetFName() == SearchPath.Inner) /* Don't return objects that have any of the exclusive flags set */
					&& !Object->HasAnyFlags(ExcludeFlags)

					/*If there is no package (no InObjectPackage specified, and InName's package is "") and the caller specified any_package, then accept it, regardless of its package. Or, if the object is a top-level package then accept it immediately.*/ && (!Object->GetOuter()) /** If a class was specified, check that the object is of the correct class */ && (ObjectClass == nullptr || (bExactClass ? Object->GetClass() == ObjectClass : Object->IsA(ObjectClass))) /** Include (or not) pending kill objects */ && !Object->HasAnyInternalFlags(ExclusiveInternalFlags) /** Ensure that the partial path provided matches the object found */ && SearchPath.MatchOuterNames(Object->GetOuter()))
1138         Вызывает checkf(!Object->IsUnreachable(), TEXT("%s"), *Object->GetFullName())
1139         Если (Result)
1141           Вызывает UE_LOGF(LogUObjectHash, Warning, "Ambiguous path search, could be %ls or %ls", *GetFullNameSafe(Result), *GetFullNameSafe(Object))
1143         Иначе
1145           Записывает в Result значение Object
1147         Ветка препроцессора — #if (UE_BUILD_SHIPPING || UE_BUILD_TEST)
1148           Выходит из ближайшего цикла или switch — break;
1155 Если (Result && UE::GC::GIsIncrementalReachabilityPending)
1157   Вызывает UE::GC::MarkAsReachable(Result)
1159 Возвращает Result
```

<a id="sym-1248577"></a>

## StaticFindObjectFastInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1162 · function

```
UObject * StaticFindObjectFastInternal(const UClass * ObjectClass,const UObject * ObjectPackage,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExcludeFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST с фрагментами · строки 1162–1177

```
1164 Объявляет — UObject* Result = nullptr;
1167 Операция — UE_AUTORTFM_OPEN { INC_DWORD_STAT(STAT_FindObjectFast)
1172 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1173 Записывает в Result значение StaticFindObjectFastInternalThreadSafe(ThreadHash, ObjectClass, ObjectPackage, ObjectName, Flags, ExcludeFlags, ExclusiveInternalFlags)
```

<a id="sym-1248578"></a>

## DoesObjectPossiblyExist

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1180 · function

```
bool DoesObjectPossiblyExist(const UObject * InOuter,FName ObjectName)
```

AST · строки 1180–1188

```
1182 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1183 Вызывает check(InOuter != nullptr)
1184 Объявляет — int32 Hash = GetObjectOuterHash(ObjectName, (PTRINT)InOuter);
1185 Объявляет — FHashTableLock HashLock(ThreadHash);
1187 Возвращает ThreadHash.HashOuter.Contains(Hash)
```

<a id="sym-1248579"></a>

## StaticFindAllObjectsFastInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1190 · function

```
bool StaticFindAllObjectsFastInternal(TArray<UObject * > & OutFoundObjects,const UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExcludeFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 1190–1233

```
1192 Вызывает INC_DWORD_STAT(STAT_FindObjectFast)
1194 Обновляет ExclusiveInternalFlags операцией |= с GetMandatoryInternalExclusionFlags()
1196 Объявляет — FObjectSearchPath SearchPath(ObjectName);
1197 Объявляет — const int32 Hash = GetObjectHash(SearchPath.Inner);
1198 Объявляет — uint32 NumFoundObjects = 0;
1200 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1201 Объявляет — FHashTableLock HashLock(ThreadHash);
1203 Объявляет — FHashBucket* Bucket = ThreadHash.Hash.Find(Hash);
1204 Если (Bucket)
1206   Объявляет — bool bExactClass = !!(Flags & EFindObjectFlags::ExactClass);
1207   Цикл — for (FHashBucketIterator It(*Bucket); It; ++It)
1209     Объявляет — UObject* Object = (UObject*)*It;
1211     Если ((Object->GetFName() == SearchPath.Inner) /* Don't return objects that have any of the exclusive flags set */ && !Object->HasAnyFlags(ExcludeFlags) /** If a class was specified, check that the object is of the correct class */ && (ObjectClass == nullptr || (bExactClass ? Object->GetClass() == ObjectClass : Object->IsA(ObjectClass))) /** Include (or not) pending kill objects */ && !Object->HasAnyInternalFlags(ExclusiveInternalFlags) /** Ensure that the partial path provided matches the object found */ && SearchPath.MatchOuterNames(Object->GetOuter()))
1226       Вызывает checkf(!Object->IsUnreachable(), TEXT("%s"), *Object->GetFullName())
1227       Вызывает OutFoundObjects.Add(Object)
1228       Операция — NumFoundObjects++
1232 Возвращает !!NumFoundObjects
```

<a id="sym-1248580"></a>

## StaticFindFirstObjectFastInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1235 · function

```
UObject * StaticFindFirstObjectFastInternal(const UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags,EObjectFlags ExcludeFlags,EInternalObjectFlags ExclusiveInternalFlags)
```

AST · строки 1235–1279

```
1237 Вызывает INC_DWORD_STAT(STAT_FindObjectFast)
1239 Обновляет ExclusiveInternalFlags операцией |= с GetMandatoryInternalExclusionFlags()
1241 Объявляет — UObject* Result = nullptr;
1242 Объявляет — FObjectSearchPath SearchPath(ObjectName);
1243 Объявляет — const int32 Hash = GetObjectHash(SearchPath.Inner);
1244 Объявляет — uint32 NumFoundObjects = 0;
1246 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1247 Объявляет — FHashTableLock HashLock(ThreadHash);
1249 Объявляет — FHashBucket* Bucket = ThreadHash.Hash.Find(Hash);
1250 Если (Bucket)
1252   Объявляет — bool bExactClass = !!(Flags & EFindObjectFlags::ExactClass);
1253   Цикл — for (FHashBucketIterator It(*Bucket); It; ++It)
1255     Объявляет — UObject* Object = (UObject*)*It;
1257     Если ((Object->GetFName() == SearchPath.Inner) /* Don't return objects that have any of the exclusive flags set */ && !Object->HasAnyFlags(ExcludeFlags) /** If a class was specified, check that the object is of the correct class */ && (ObjectClass == nullptr || (bExactClass ? Object->GetClass() == ObjectClass : Object->IsA(ObjectClass))) /** Include (or not) pending kill objects */ && !Object->HasAnyInternalFlags(ExclusiveInternalFlags) /** Ensure that the partial path provided matches the object found */ && SearchPath.MatchOuterNames(Object->GetOuter()))
1272       Вызывает checkf(!Object->IsUnreachable(), TEXT("%s"), *Object->GetFullName())
1273       Записывает в Result значение Object
1274       Выходит из ближайшего цикла или switch — break;
1278 Возвращает Result
```

<a id="sym-1248581"></a>

## StaticFindObjectFastInternalThreadSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1281 · function

```
UObject * StaticFindObjectFastInternalThreadSafe(FUObjectHashTables & ThreadHash,FRemoteObjectId RemoteId,EObjectFlags InExclusiveFlags,EInternalObjectFlags InExlusiveInternalFlags)
```

AST · строки 1281–1315

```
1283 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1284   Объявляет — const EInternalObjectFlags ExclusiveInternalFlags = GetMandatoryInternalExclusionFlags() | InExlusiveInternalFlags;
1285   Записывает в RemoteId значение UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized(RemoteId)
1286   Объявляет — uint32 Hash = GetTypeHash(RemoteId);
1288   Объявляет — FHashTableLock HashLock(ThreadHash);
1289   Объявляет — FHashBucket* Bucket = ThreadHash.HashId.Find(Hash);
1290   Если (Bucket)
1292     Цикл — for (FHashBucketIterator It(*Bucket); It; ++It)
1294       Объявляет — UObject* Object = (UObject*)*It;
1295       Если ((FRemoteObjectId(Object) == RemoteId) /* Don't return objects that have any of the exclusive flags set */ && !Object->HasAnyFlags(InExclusiveFlags) && !Object->HasAnyInternalFlags(ExclusiveInternalFlags) )
1301         Вызывает checkf(!Object->IsUnreachable(), TEXT("%s"), *Object->GetFullName())
1302         Если (UE::GC::GIsIncrementalReachabilityPending)
1304           Вызывает UE::GC::MarkAsReachable(Object)
1306         Возвращает Object
1310   Ветка препроцессора — #else
1311     Вызывает UE_LOGF(LogUObjectHash, Fatal, "StaticFindObjectFastInternal override that takes FRemoteObjectId can only be used with remote object handles enabled")
1314 Возвращает nullptr
```

<a id="sym-1248582"></a>

## StaticFindObjectFastInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1317 · function

```
UObject * StaticFindObjectFastInternal(FRemoteObjectId RemoteId,EObjectFlags InExclusiveFlags,EInternalObjectFlags InExlusiveInternalFlags)
```

AST с фрагментами · строки 1317–1331

```
1319 Объявляет — UObject* Result = nullptr;
1322 Операция — UE_AUTORTFM_OPEN { INC_DWORD_STAT(STAT_FindObjectFast)
1326 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1327 Записывает в Result значение StaticFindObjectFastInternalThreadSafe(ThreadHash, RemoteId, InExclusiveFlags, InExlusiveInternalFlags)
```

<a id="sym-1248583"></a>

## AddToOuterMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1335 · function

```
void AddToOuterMap(FUObjectHashTables & ThreadHash,UObjectBase * Object)
```

AST · строки 1335–1341

```
1337 Вызывает ensureMsgf(!AutoRTFM::IsClosed(), TEXT("ObjectOuterMap must not be modified from a closed transaction"))
1338 Объявляет — FHashBucket& Bucket = ThreadHash.ObjectOuterMap.FindOrAdd(Object->GetOuter());
1339 Вызывает checkSlow(!Bucket.Contains(Object))
1340 Вызывает Bucket.Add(Object)
```

<a id="sym-1248584"></a>

## AddToClassMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1344 · function

```
void AddToClassMap(FUObjectHashTables & ThreadHash,UObjectBase * Object)
```

AST с фрагментами · строки 1344–1372

```
1347 Вызывает check(Object->GetClass())
1348 Ветка препроцессора — #if UE_STORE_OBJECT_LIST_INTERNAL_INDEX
1349   Обновляет Object->GetObjectHashInternalIndex() операцией = #endif с ThreadHash.ClassToObjectListMap.FindOrAdd(Object->GetClass()).Add(Object)
1354 Объявляет — UObjectBaseUtility* ObjectWithUtility = static_cast<UObjectBaseUtility*>(Object);
1355 Если ( ObjectWithUtility->IsA(UClass::StaticClass()) )
1357   Объявляет — UClass* Class = static_cast<UClass*>(ObjectWithUtility);
1358   Объявляет — UClass* SuperClass = Class->GetSuperClass();
1359   Если ( SuperClass )
1361     Объявляет — TSet<UClass*>& ChildList = ThreadHash.ClassToChildListMap.FindOrAdd(SuperClass);
1362     Объявляет — bool bIsAlreadyInSetPtr = false;
1363     Вызывает ChildList.Add(Class, &bIsAlreadyInSetPtr)
1364     Вызывает check(!bIsAlreadyInSetPtr)
1366   Операция — ThreadHash.AllClassesVersion++
1367   Если (Class->IsNative())
1369     Операция — ThreadHash.NativeClassesVersion++
```

<a id="sym-1248585"></a>

## AddToPackageMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1375 · function

```
void AddToPackageMap(FUObjectHashTables & ThreadHash,UObjectBase * Object,UPackage * Package)
```

AST · строки 1375–1381

```
1377 Вызывает check(Package != nullptr)
1378 Объявляет — FHashBucket& Bucket = ThreadHash.PackageToObjectListMap.FindOrAdd(Package);
1379 Вызывает checkSlow(!Bucket.Contains(Object))
1380 Вызывает Bucket.Add(Object)
```

<a id="sym-1248586"></a>

## AssignExternalPackageToObject

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1384 · function

```
UPackage * AssignExternalPackageToObject(FUObjectHashTables & ThreadHash,UObjectBase * Object,UPackage * Package)
```

AST · строки 1384–1390

```
1386 Объявляет — UPackage*& ExternalPackageRef = ThreadHash.ObjectToPackageMap.FindOrAdd(Object);
1387 Объявляет — UPackage* OldPackage = ExternalPackageRef;
1388 Записывает в ExternalPackageRef значение Package
1389 Возвращает OldPackage
```

<a id="sym-1248587"></a>

## AddToRemoteIdMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1394 · function

```
void AddToRemoteIdMap(FUObjectHashTables & ThreadHash,UObjectBase * Object)
```

AST · строки 1394–1408

```
1396 Объявляет — FRemoteObjectId RemoteId(Object);
1397 Объявляет — FHashBucket& Bucket = ThreadHash.HashId.FindOrAdd(GetTypeHash(RemoteId));
1398 Ветка препроцессора — #if DO_CHECK
1399   Цикл — for (FHashBucketIterator It(Bucket); It; ++It)
1401     Объявляет — UObject* ExistingObject = (UObject*)*It;
1402     Вызывает checkf(ExistingObject != Object, TEXT("%s (%s) is being added to the remote id map for the second time"), *GetPathNameSafe(ExistingObject), *RemoteId.ToString())
1403     Объявляет — FRemoteObjectId ExistingId(ExistingObject);
1404     Вызывает checkf(ExistingId != RemoteId || ExistingObject->IsUnreachable(), TEXT("Trying to add %s to the remote id map but it has the same remote id (%s) as %s"), *GetPathNameSafe((UObject*)Object), *RemoteId.ToString(), *GetPathNameSafe(ExistingObject))
1407 Вызывает Bucket.Add(Object)
```

<a id="sym-1248588"></a>

## RemoveFromOuterMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1412 · function

```
void RemoveFromOuterMap(FUObjectHashTables & ThreadHash,UObjectBase * Object)
```

AST · строки 1412–1428

```
1414 Вызывает ensureMsgf(!AutoRTFM::IsClosed(), TEXT("ObjectOuterMap must not be modified from a closed transaction"))
1415 Объявляет — UObject* Outer = UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object);
1416 Объявляет — FHashBucket& Bucket = ThreadHash.ObjectOuterMap.FindOrAdd(Outer);
1417 Объявляет — int32 NumRemoved = Bucket.Remove(Object);
1419 Если (!LIKELY(NumRemoved == 1))
1421   Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("OuterMap"), TEXT("remove miscount"))
1424 Если (!Bucket.Num())
1426   Вызывает ThreadHash.ObjectOuterMap.Remove(Outer)
```

<a id="sym-1248589"></a>

## RemoveFromClassMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1431 · function

```
void RemoveFromClassMap(FUObjectHashTables & ThreadHash,UObjectBase * Object)
```

AST · строки 1431–1484

```
1433 Объявляет — UObjectBaseUtility* ObjectWithUtility = static_cast<UObjectBaseUtility*>(Object);
1436 Объявляет — auto& ObjectList = ThreadHash.ClassToObjectListMap.FindOrAdd(Object->GetClass());
1437 Ветка препроцессора — #if UE_STORE_OBJECT_LIST_INTERNAL_INDEX
1438   Вызывает ensureMsgf(ObjectList[Object->GetObjectHashInternalIndex()] == Object, TEXT("Object doesn't match the one stored in the ObjectList"))
1440   Записывает в ObjectList.Last()->GetObjectHashInternalIndex() значение Object->GetObjectHashInternalIndex()
1441   Записывает в ObjectList[Object->GetObjectHashInternalIndex()] значение ObjectList.Last()
1442   Вызывает ObjectList.Pop()
1443   Ветка препроцессора — #else
1444     Объявляет — int32 NumRemoved = ObjectList.Remove(Object);
1446     Если (!LIKELY(NumRemoved == 1))
1448       Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("ClassMap"), TEXT("remove miscount"))
1452 Если (!ObjectList.Num())
1454   Вызывает ThreadHash.ClassToObjectListMap.Remove(Object->GetClass())
1458 Если ( ObjectWithUtility->IsA(UClass::StaticClass()) )
1460   Объявляет — UClass* Class = static_cast<UClass*>(ObjectWithUtility);
1461   Объявляет — UClass* SuperClass = Class->GetSuperClass();
1462   Если ( SuperClass )
1465     Объявляет — TSet<UClass*>& ChildList = ThreadHash.ClassToChildListMap.FindOrAdd(SuperClass);
1466     Объявляет — int32 NumRemoved = ChildList.Remove(Class);
1468     Если (!LIKELY(NumRemoved == 1))
1470       Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("ClassToChildListMap"), TEXT("remove miscount"))
1473     Если (!ChildList.Num())
1475       Вызывает ThreadHash.ClassToChildListMap.Remove(SuperClass)
1478   Операция — ThreadHash.AllClassesVersion++
1479   Если (Class->IsNative())
1481     Операция — ThreadHash.NativeClassesVersion++
```

<a id="sym-1248590"></a>

## RemoveFromPackageMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1487 · function

```
void RemoveFromPackageMap(FUObjectHashTables & ThreadHash,UObjectBase * Object,UPackage * Package)
```

AST · строки 1487–1502

```
1489 Вызывает check(Package != nullptr)
1490 Объявляет — FHashBucket& Bucket = ThreadHash.PackageToObjectListMap.FindOrAdd(Package);
1491 Объявляет — int32 NumRemoved = Bucket.Remove(Object);
1493 Если (!LIKELY(NumRemoved == 1))
1495   Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("PackageMap"), TEXT("remove miscount"))
1498 Если (!Bucket.Num())
1500   Вызывает ThreadHash.PackageToObjectListMap.Remove(Package)
```

<a id="sym-1248591"></a>

## UnassignExternalPackageFromObject

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1505 · function

```
UPackage * UnassignExternalPackageFromObject(FUObjectHashTables & ThreadHash,UObjectBase * Object)
```

AST · строки 1505–1510

```
1507 Объявляет — UPackage* OldPackage = nullptr;
1508 Вызывает ThreadHash.ObjectToPackageMap.RemoveAndCopyValue(Object, OldPackage)
1509 Возвращает OldPackage
```

<a id="sym-1248592"></a>

## RemoveFromRemoteIdMap

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1514 · function

```
void RemoveFromRemoteIdMap(FUObjectHashTables & ThreadHash,UObjectBase * Object)
```

AST · строки 1514–1529

```
1516 Объявляет — const uint32 Hash = GetTypeHash(FRemoteObjectId(Object));
1517 Объявляет — FHashBucket& Bucket = ThreadHash.HashId.FindOrAdd(Hash);
1518 Объявляет — int32 NumRemoved = Bucket.Remove(Object);
1520 Если (!LIKELY(NumRemoved == 1))
1522   Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("HashId"), TEXT("remove miscount"))
1525 Если (!Bucket.Num())
1527   Вызывает ThreadHash.HashId.Remove(Hash)
```

<a id="sym-1248593"></a>

## ShrinkUObjectHashTables

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1532 · function

```
void ShrinkUObjectHashTables()
```

AST · строки 1532–1542

```
1534 Вызывает LLM_SCOPE_BYTAG(UObjectHash)
1535 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
1536 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
1537 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
1538 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShrinkUObjectHashTables)
1539 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1540 Объявляет — FHashTableLock HashLock(ThreadHash);
1541 Вызывает ThreadHash.ShrinkMaps()
```

<a id="sym-1248594"></a>

## GetRegisteredClassesVersionNumber

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1544 · function

```
uint64 GetRegisteredClassesVersionNumber()
```

AST · строки 1544–1548

```
1546 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1547 Возвращает ThreadHash.AllClassesVersion
```

<a id="sym-1248595"></a>

## GetRegisteredNativeClassesVersionNumber

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1550 · function

```
uint64 GetRegisteredNativeClassesVersionNumber()
```

AST · строки 1550–1554

```
1552 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1553 Возвращает ThreadHash.NativeClassesVersion
```

<a id="sym-1248596"></a>

## ShrinkUObjectHashTablesDel

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1556 · function

```
void ShrinkUObjectHashTablesDel(const TArray<FString> & Args)
```

Передаёт управление ShrinkUObjectHashTables без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1556–1559

```
1558 Вызывает ShrinkUObjectHashTables()
```

<a id="sym-1248597"></a>

## AddMandatoryInternalExclusionFlags

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1569 · function

```
void AddMandatoryInternalExclusionFlags(EInternalObjectFlags & InOutExclusionFlags)
```

AST · строки 1569–1572

```
1571 Обновляет InOutExclusionFlags операцией |= с GetMandatoryInternalExclusionFlags()
```

<a id="sym-1248598"></a>

## ConditionallyRemoveUnreachableFlag

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1573 · function

```
void ConditionallyRemoveUnreachableFlag(EInternalObjectFlags & InOutExclusionFlags,EGetObjectsFlags Flags)
```

AST · строки 1573–1582

```
1575 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1576   Если (EnumHasAnyFlags(Flags, EGetObjectsFlags::EvenIfUnreachable))
1578     Вызывает checkf(GAllowGetObjectsReturnUnreachableObjects, TEXT("EGetObjectsFlags::EvenIfUnreachable specified but it's not allowed in the current context"))
1579     Обновляет InOutExclusionFlags операцией &= с ~(EInternalObjectFlags::Unreachable)
```

<a id="sym-1248599"></a>

## GetObjectsWithOuter

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1584 · function

```
void GetObjectsWithOuter(const class UObjectBase * Outer,TArray<UObject * > & Results,EGetObjectsFlags Flags,EObjectFlags ExclusionFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1584–1650

```
1586 Вызывает checkf(Outer != nullptr, TEXT("Getting objects with a null outer is no longer supported. If you want to get all packages you might consider using GetObjectsOfClass instead."))
1588 Ветка препроцессора — #if WITH_EDITOR
1589   Если (const UPackage* OuterPackage = Cast<UPackage>(Outer))
1594     Вызывает GetObjectsWithPackage(OuterPackage, Results, Flags, ExclusionFlags, ExclusionInternalFlags)
1595     Завершает вызов без значения
1600 Вызывает AddMandatoryInternalExclusionFlags(ExclusionInternalFlags)
1601 Вызывает ConditionallyRemoveUnreachableFlag(ExclusionInternalFlags, Flags)
1602 Объявляет — const bool bIncludeNestedObjects = EnumHasAnyFlags(Flags, EGetObjectsFlags::IncludeNestedObjects);
1604 Объявляет — int32 StartNum = Results.Num();
1605 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1606 Объявляет — FHashTableLock HashLock(ThreadHash);
1607 Объявляет — FHashBucket* Inners = ThreadHash.ObjectOuterMap.Find(Outer);
1608 Если (Inners)
1610   Цикл — for (FHashBucketIterator It(*Inners); It; ++It)
1612     Объявляет — UObject *Object = static_cast<UObject *>(*It);
1613     Если (!Object->HasAnyFlags(ExclusionFlags) && !Object->HasAnyInternalFlags(ExclusionInternalFlags))
1615       Если (UE::GC::GIsIncrementalReachabilityPending)
1617         Вызывает UE::GC::MarkAsReachable(Object)
1619       Вызывает Results.Add(Object)
1622   Объявляет — int32 MaxResults = GUObjectArray.GetObjectArrayNum();
1623   Цикл с условием — while (StartNum != Results.Num() && bIncludeNestedObjects)
1625     Объявляет — int32 RangeStart = StartNum;
1626     Объявляет — int32 RangeEnd = Results.Num();
1627     Записывает в StartNum значение RangeEnd
1628     Цикл — for (int32 Index = RangeStart; Index < RangeEnd; Index++)
1630       Объявляет — FHashBucket* InnerInners = ThreadHash.ObjectOuterMap.Find(Results[Index]);
1631       Если (InnerInners)
1633         Цикл — for (FHashBucketIterator It(*InnerInners); It; ++It)
1635           Объявляет — UObject *Object = static_cast<UObject *>(*It);
1636           Если (!Object->HasAnyFlags(ExclusionFlags) && !Object->HasAnyInternalFlags(ExclusionInternalFlags))
1638             Если (UE::GC::GIsIncrementalReachabilityPending)
1640               Вызывает UE::GC::MarkAsReachable(Object)
1642             Вызывает Results.Add(Object)
1647     Вызывает check(Results.Num() <= MaxResults)
```

<a id="sym-1248600"></a>

## ForEachObjectWithOuterBreakable

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1652 · function

```
void ForEachObjectWithOuterBreakable(const class UObjectBase * Outer,TFunctionRef<bool (UObject *)> Operation,EGetObjectsFlags Flags,EObjectFlags ExclusionFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1652–1708

```
1654 Вызывает checkf(Outer != nullptr, TEXT("Getting objects with a null outer is no longer supported. If you want to get all packages you might consider using GetObjectsOfClass instead."))
1656 Ветка препроцессора — #if WITH_EDITOR
1657   Если (const UPackage* OuterPackage = Cast<UPackage>(Outer))
1662     Вызывает ForEachObjectWithPackage(OuterPackage, [Operation](UObject* InObject) { Operation(InObject); return true; }, Flags, ExclusionFlags, ExclusionInternalFlags)
1663     Завершает вызов без значения
1668 Вызывает AddMandatoryInternalExclusionFlags(ExclusionInternalFlags)
1669 Вызывает ConditionallyRemoveUnreachableFlag(ExclusionInternalFlags, Flags)
1670 Объявляет — const bool bIncludeNestedObjects = EnumHasAnyFlags(Flags, EGetObjectsFlags::IncludeNestedObjects);
1672 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1673 Объявляет — FHashTableLock HashLock(ThreadHash);
1674 Объявляет — TArray<FHashBucket*, TInlineAllocator<1> > AllInners;
1676 Объявляет — TBucketMapLock MapLock(ThreadHash.ObjectOuterMap);
1677 Если (FHashBucket* Inners = ThreadHash.ObjectOuterMap.Find(Outer))
1679   Вызывает AllInners.Add(Inners)
1681 Цикл с условием — while (AllInners.Num())
1683   Объявляет — FHashBucket* Inners = AllInners.Pop();
1684   Цикл — for (FHashBucketIterator It(*Inners); It; ++It)
1686     Объявляет — UObject *Object = static_cast<UObject*>(*It);
1687     Если (!Object->HasAnyFlags(ExclusionFlags) && !Object->HasAnyInternalFlags(ExclusionInternalFlags))
1689       Если (UE::GC::GIsIncrementalReachabilityPending)
1691         Вызывает UE::GC::MarkAsReachable(Object)
1693       Если (!Operation(Object))
1695         Вызывает AllInners.Empty()
1696         Выходит из ближайшего цикла или switch — break;
1699     Если (bIncludeNestedObjects)
1701       Если (FHashBucket* ObjectInners = ThreadHash.ObjectOuterMap.Find(Object))
1703         Вызывает AllInners.Add(ObjectInners)
```

<a id="sym-1248601"></a>

## ForEachObjectWithOuterBreakable::__anon39ca27020402

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1662 · function

```
ForEachObjectWithOuterBreakable::__anon39ca27020402(UObject* InObject)
```

Лямбда AST · строки 1662–1662

```
1662 Захват лямбды — [Operation]
1662 Вызывает Operation(InObject)
1662 Возвращает true
```

<a id="sym-1248602"></a>

## FindObjectWithOuter

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1710 · function

```
UObjectBase * FindObjectWithOuter(const class UObjectBase * Outer,const class UClass * ClassToLookFor,FName NameToLookFor)
```

AST · строки 1710–1751

```
1712 Объявляет — UObject* Result = nullptr;
1713 Вызывает check( Outer )
1715 Если (!NameToLookFor.IsNone())
1718   Записывает в Result значение StaticFindObjectFastInternal(ClassToLookFor, static_cast<const UObject*>(Outer), NameToLookFor)
1720 Иначе
1723   Объявляет — EInternalObjectFlags ExclusionInternalFlags = GetMandatoryInternalExclusionFlags();
1725   Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1726   Объявляет — FHashTableLock HashLock(ThreadHash);
1727   Объявляет — FHashBucket* Inners = ThreadHash.ObjectOuterMap.Find(Outer);
1728   Если (Inners)
1730     Цикл — for (FHashBucketIterator It(*Inners); It; ++It)
1732       Объявляет — UObject *Object = static_cast<UObject *>(*It);
1733       Если (Object->HasAnyInternalFlags(ExclusionInternalFlags))
1735         Переходит к следующей итерации — continue;
1737       Если (ClassToLookFor && !Object->IsA(ClassToLookFor))
1739         Переходит к следующей итерации — continue;
1741       Записывает в Result значение Object
1742       Выходит из ближайшего цикла или switch — break;
1744     Если (Result && UE::GC::GIsIncrementalReachabilityPending)
1746       Вызывает UE::GC::MarkAsReachable(Result)
1750 Возвращает Result
```

<a id="sym-1248603"></a>

## GetObjectsWithPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1753 · function

```
void GetObjectsWithPackage(const class UPackage * Package,TArray<UObject * > & Results,EGetObjectsFlags Flags,EObjectFlags ExclusionFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1753–1760

```
1755 Вызывает ForEachObjectWithPackage(Package, [&Results](UObject* Object) { Results.Add(Object); return true; }, Flags, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1248604"></a>

## GetObjectsWithPackage::__anon39ca27020502

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1756 · function

```
GetObjectsWithPackage::__anon39ca27020502(UObject* Object)
```

Лямбда AST · строки 1756–1759

```
1755 Захват лямбды — [&Results]
1757 Вызывает Results.Add(Object)
1758 Возвращает true
```

<a id="sym-1248605"></a>

## ForEachObjectWithPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1762 · function

```
void ForEachObjectWithPackage(const class UPackage * Package,TFunctionRef<bool (UObject *)> Operation,EGetObjectsFlags Flags,EObjectFlags ExclusionFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1762–1821

```
1764 Вызывает check(Package != nullptr)
1767 Вызывает AddMandatoryInternalExclusionFlags(ExclusionInternalFlags)
1768 Вызывает ConditionallyRemoveUnreachableFlag(ExclusionInternalFlags, Flags)
1769 Объявляет — const bool bIncludeNestedObjects = EnumHasAnyFlags(Flags, EGetObjectsFlags::IncludeNestedObjects);
1771 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1772 Объявляет — FHashTableLock HashLock(ThreadHash);
1773 Объявляет — TArray<FHashBucket*, TInlineAllocator<1> > AllInners;
1775 Объявляет — TBucketMapLock PackageToObjectListMapLock(ThreadHash.PackageToObjectListMap);
1776 Объявляет — TBucketMapLock ObjectOuterMapLock(ThreadHash.ObjectOuterMap);
1779 Если (FHashBucket* Inners = ThreadHash.PackageToObjectListMap.Find(Package))
1781   Вызывает AllInners.Add(Inners)
1784 Если (FHashBucket* ObjectInners = ThreadHash.ObjectOuterMap.Find(Package))
1786   Вызывает AllInners.Add(ObjectInners)
1788 Цикл с условием — while (AllInners.Num())
1790   Объявляет — FHashBucket* Inners = AllInners.Pop();
1791   Цикл — for (FHashBucketIterator It(*Inners); It; ++It)
1793     Объявляет — UObject *Object = static_cast<UObject*>(*It);
1795     Объявляет — UPackage* ObjectPackage = Object->GetExternalPackageInternal();
1796     Объявляет — bool bIsInPackage = ObjectPackage == Package || ObjectPackage == nullptr;
1798     Если (!Object->HasAnyFlags(ExclusionFlags) && !Object->HasAnyInternalFlags(ExclusionInternalFlags) && bIsInPackage)
1802       Если (UE::GC::GIsIncrementalReachabilityPending)
1804         Вызывает UE::GC::MarkAsReachable(Object)
1806       Если (!Operation(Object))
1808         Вызывает AllInners.Empty(AllInners.Max())
1809         Выходит из ближайшего цикла или switch — break;
1812     Если (bIncludeNestedObjects && bIsInPackage)
1814       Если (FHashBucket* ObjectInners = ThreadHash.ObjectOuterMap.Find(Object))
1816         Вызывает AllInners.Add(ObjectInners)
```

<a id="sym-1248606"></a>

## RecursivelyPopulateDerivedClasses

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1825 · function

```
void RecursivelyPopulateDerivedClasses(FUObjectHashTables & ThreadHash,const UClass * ParentClass,TArray<ClassType,ArrayAllocator> & OutAllDerivedClass,const EInternalObjectFlags ExclusionFlags)
```

AST · строки 1825–1858

```
1828 Объявляет — int32 SearchIndex = OutAllDerivedClass.Num() - 1;
1829 Объявляет — const UClass* SearchClass = ParentClass;
1831 Цикл с условием — while (1)
1833   Объявляет — TSet<UClass*>* ChildSet = ThreadHash.ClassToChildListMap.Find(SearchClass);
1834   Если (ChildSet)
1836     Вызывает OutAllDerivedClass.Reserve(OutAllDerivedClass.Num() + ChildSet->Num())
1837     Перебор — for (UClass* ChildClass : *ChildSet)
1839       Если (ExclusionFlags == EInternalObjectFlags::None || !ChildClass->HasAnyInternalFlags(ExclusionFlags))
1841         Вызывает OutAllDerivedClass.Add(ChildClass)
1847   Операция — SearchIndex++
1849   Если (SearchIndex < OutAllDerivedClass.Num())
1851     Записывает в SearchClass значение OutAllDerivedClass[SearchIndex]
1853   Иначе
1855     Завершает вызов без значения
```

<a id="sym-1248607"></a>

## GetObjectsOfClass

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1860 · function

```
void GetObjectsOfClass(const UClass * ClassToLookFor,TArray<UObject * > & Results,bool bIncludeDerivedClasses,EObjectFlags ExclusionFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1860–1872

```
1862 Вызывает SCOPE_CYCLE_COUNTER(STAT_Hash_GetObjectsOfClass)
1864 Вызывает ForEachObjectOfClass(ClassToLookFor, [&Results](UObject* Object) { Results.Add(Object); } , bIncludeDerivedClasses, ExclusionFlags, ExclusionInternalFlags)
1871 Вызывает check(Results.Num() <= GUObjectArray.GetObjectArrayNum())
```

<a id="sym-1248608"></a>

## GetObjectsOfClass::__anon39ca27020602

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1866 · function

```
GetObjectsOfClass::__anon39ca27020602(UObject* Object)
```

Лямбда AST · строки 1866–1868

```
1865 Захват лямбды — [&Results]
1867 Вызывает Results.Add(Object)
```

<a id="sym-1248609"></a>

## ForEachObjectOfClasses_Implementation

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1874 · function

```
void ForEachObjectOfClasses_Implementation(FUObjectHashTables & ThreadHash,TArrayView<const UClass * const> ClassesToLookFor,TFunctionRef<void (UObject *)> Operation,EObjectFlags ExcludeFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1874–1902

```
1876 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ForEachObjectOfClasses_Implementation)
1879 Обновляет ExclusionInternalFlags операцией |= с GetMandatoryInternalExclusionFlags()
1881 Объявляет — TBucketMapLock ClassToObjectListMapLock(ThreadHash.ClassToObjectListMap);
1883 Перебор — for (const UClass* SearchClass : ClassesToLookFor)
1885   Объявляет — auto List = ThreadHash.ClassToObjectListMap.Find(SearchClass);
1886   Если (List)
1888     Цикл — for (auto ObjectIt = List->CreateIterator(); ObjectIt; ++ObjectIt)
1890       Объявляет — UObject* Object = static_cast<UObject*>(*ObjectIt);
1891       Если (!Object->HasAnyFlags(ExcludeFlags) && !Object->HasAnyInternalFlags(ExclusionInternalFlags))
1893         Если (UE::GC::GIsIncrementalReachabilityPending)
1895           Вызывает UE::GC::MarkAsReachable(Object)
1897         Вызывает Operation(Object)
```

<a id="sym-1248610"></a>

## ForEachObjectOfClass

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1904 · function

```
void ForEachObjectOfClass(const UClass * ClassToLookFor,TFunctionRef<void (UObject *)> Operation,bool bIncludeDerivedClasses,EObjectFlags ExclusionFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1904–1922

```
1906 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ForEachObjectOfClass)
1909 Объявляет — TArray<const UClass*, TInlineAllocator<16>> ClassesToSearch;
1910 Вызывает ClassesToSearch.Add(ClassToLookFor)
1912 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1913 Объявляет — FHashTableLock HashLock(ThreadHash);
1915 Если (bIncludeDerivedClasses)
1918   Вызывает RecursivelyPopulateDerivedClasses(ThreadHash, ClassToLookFor, ClassesToSearch, ExclusionInternalFlags | GetMandatoryInternalExclusionFlags())
1921 Вызывает ForEachObjectOfClasses_Implementation(ThreadHash, ClassesToSearch, Operation, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1248611"></a>

## ForEachObjectOfClasses

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1924 · function

```
void ForEachObjectOfClasses(TArrayView<const UClass * const> ClassesToLookFor,TFunctionRef<void (UObject *)> Operation,EObjectFlags ExcludeFlags,EInternalObjectFlags ExclusionInternalFlags)
```

AST · строки 1924–1930

```
1926 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1927 Объявляет — FHashTableLock HashLock(ThreadHash);
1929 Вызывает ForEachObjectOfClasses_Implementation(ThreadHash, ClassesToLookFor, Operation, ExcludeFlags, ExclusionInternalFlags)
```

<a id="sym-1248612"></a>

## GetDerivedClasses

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1932 · function

```
void GetDerivedClasses(const UClass * ClassToLookFor,TArray<UClass * > & Results,bool bRecursive)
```

AST · строки 1932–1957

```
1934 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1935 Объявляет — FHashTableLock HashLock(ThreadHash);
1937 Объявляет — const EInternalObjectFlags ExclusionFlags = GetMandatoryInternalExclusionFlags();
1938 Если (bRecursive)
1940   Вызывает RecursivelyPopulateDerivedClasses(ThreadHash, ClassToLookFor, Results, ExclusionFlags)
1942 Иначе
1944   Объявляет — TSet<UClass*>* DerivedClasses = ThreadHash.ClassToChildListMap.Find(ClassToLookFor);
1945   Если (DerivedClasses)
1947     Вызывает Results.Reserve(Results.Num() + DerivedClasses->Num())
1948     Перебор — for (UClass* DerivedClass : *DerivedClasses)
1950       Если (!DerivedClass->HasAnyInternalFlags(ExclusionFlags))
1952         Вызывает Results.Add(DerivedClass)
```

<a id="sym-1248613"></a>

## GetAllDerivedClasses

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 1959 · function

```
TMap<UClass *,TSet<UClass * >> GetAllDerivedClasses()
```

AST · строки 1959–1999

```
1961 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetAllDerivedClasses)
1963 Объявляет — TMap<UClass*, TSet<UClass*>> Classes;
1964 Объявляет — bool bIsAsyncLoading = false;
1966 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
1967 Объявляет — FHashTableLock HashLock(ThreadHash);
1968 Записывает в Classes значение ThreadHash.ClassToChildListMap
1969 Записывает в bIsAsyncLoading значение IsAsyncLoading()
1973 Если (bIsAsyncLoading)
1975   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetAllDerivedClasses_AsyncLoadingFilter)
1977   Объявляет — const EInternalObjectFlags ExclusionFlags = GetMandatoryInternalExclusionFlags();
1978   Цикл — for (auto It = Classes.CreateIterator(); It; ++It)
1980     Если (It->Key->HasAnyInternalFlags(ExclusionFlags))
1982       Вызывает It.RemoveCurrent()
1984     Иначе
1986       Цикл — for (auto InnerIt = It->Value.CreateIterator(); InnerIt; ++InnerIt)
1988         Объявляет — UClass* Class = *InnerIt;
1989         Если (Class->HasAnyInternalFlags(ExclusionFlags))
1991           Вызывает InnerIt.RemoveCurrent()
1998 Возвращает Classes
```

<a id="sym-1248614"></a>

## ClassHasInstancesAsyncLoading

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2001 · function

```
bool ClassHasInstancesAsyncLoading(const UClass * ClassToLookFor)
```

AST · строки 2001–2035

```
2003 Объявляет — TArray<const UClass*> ClassesToSearch;
2004 Вызывает ClassesToSearch.Add(ClassToLookFor)
2006 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
2007 Объявляет — FHashTableLock HashLock(ThreadHash);
2010 Вызывает RecursivelyPopulateDerivedClasses(ThreadHash, ClassToLookFor, ClassesToSearch, EInternalObjectFlags::None)
2012 Перебор — for (const UClass* SearchClass : ClassesToSearch)
2014   Объявляет — auto List = ThreadHash.ClassToObjectListMap.Find(SearchClass);
2015   Если (List)
2017     Цикл — for (auto ObjectIt = List->CreateIterator(); ObjectIt; ++ObjectIt)
2019       Объявляет — UObject *Object = static_cast<UObject*>(*ObjectIt);
2022       Если (Object->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading) // garbage objects won't require that the class be kept alive:
					&& !Object->HasAnyInternalFlags(EInternalObjectFlags::Garbage) 
					// CDO is required and owned by the class - also doesn't need to keep the class alive: && !Object->HasAnyFlags(RF_ClassDefaultObject))
2028         Возвращает true
2034 Возвращает false
```

<a id="sym-1248615"></a>

## HashObject

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2038 · function

```
UE_AUTORTFM_NOAUTORTFM void HashObject(UObjectBase * Object)
```

AST · строки 2038–2085

```
2040 Объявляет — FName Name = Object->GetFName();
2041 Если (!Name.IsNone())
2043   Вызывает LLM_SCOPE_BYTAG(UObjectHash)
2044   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
2045   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
2046   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
2047   Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
2048     Вызывает SCOPE_CYCLE_COUNTER(STAT_Hash_HashObject)
2050   Объявляет — int32 Hash = 0;
2052   Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
2053   Объявляет — FHashTableLock HashLock(ThreadHash);
2055   Записывает в Hash значение GetObjectHash(Name)
2056   Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
2057     Если (ThreadHash.PairExistsInHash(Hash, Object))
2059       Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("Hash"), TEXT("double add"))
2062   Вызывает ThreadHash.AddToHash(Hash, Object)
2064   Если (PTRINT Outer = (PTRINT)Object->GetOuter())
2066     Записывает в Hash значение GetObjectOuterHash(Name, Outer)
2067     Вызывает checkSlow(!ThreadHash.HashOuter.FindPair(Hash, Object->GetUniqueID()))
2068     Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
2069       Если (ThreadHash.HashOuter.FindPair(Hash, Object->GetUniqueID()))
2071         Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("HashOuter"), TEXT("double add"))
2074     Вызывает ThreadHash.HashOuter.Add(Hash, Object->GetUniqueID())
2076     Вызывает AddToOuterMap(ThreadHash, Object)
2079   Вызывает AddToClassMap( ThreadHash, Object )
2081   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
2082     Вызывает AddToRemoteIdMap(ThreadHash, Object)
```

<a id="sym-1248616"></a>

## UnhashObject

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2093 · function

```
UE_AUTORTFM_NOAUTORTFM void UnhashObject(UObjectBase * Object)
```

AST · строки 2093–2138

```
2095 Объявляет — FName Name = Object->GetFName();
2096 Если (!Name.IsNone())
2098   Вызывает LLM_SCOPE_BYTAG(UObjectHash)
2099   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
2100   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
2101   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
2102   Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
2103     Вызывает SCOPE_CYCLE_COUNTER(STAT_Hash_UnhashObject)
2105   Объявляет — int32 Hash = 0;
2106   Объявляет — int32 NumRemoved = 0;
2108   Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
2109   Объявляет — FHashTableLock LockHash(ThreadHash);
2111   Записывает в Hash значение GetObjectHash(Name)
2112   Записывает в NumRemoved значение ThreadHash.RemoveFromHash(Hash, Object)
2114   Если (!LIKELY(NumRemoved == 1))
2116     Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("Hash"), TEXT("remove miscount"))
2119   Если (PTRINT Outer = (PTRINT)UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object))
2121     Записывает в Hash значение GetObjectOuterHash(Name, Outer)
2122     Записывает в NumRemoved значение ThreadHash.HashOuter.RemoveSingle(Hash, Object->GetUniqueID())
2124     Если (!LIKELY(NumRemoved == 1))
2126       Вызывает OnHashFailure((UObjectBaseUtility*)Object, TEXT("HashOuter"), TEXT("remove miscount"))
2129     Вызывает RemoveFromOuterMap(ThreadHash, Object)
2132   Вызывает RemoveFromClassMap( ThreadHash, Object )
2134   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
2135     Вызывает RemoveFromRemoteIdMap(ThreadHash, Object)
```

<a id="sym-1248617"></a>

## HashObjectExternalPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2140 · function

```
void HashObjectExternalPackage(UObjectBase * Object,UPackage * Package)
```

AST · строки 2140–2165

```
2142 Вызывает LLM_SCOPE_BYTAG(UObjectHash)
2143 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
2144 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
2145 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
2146 Если (Package)
2148   Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
2149   Объявляет — FHashTableLock LockHash(ThreadHash);
2150   Объявляет — UPackage* OldPackage = AssignExternalPackageToObject(ThreadHash, Object, Package);
2151   Если (OldPackage != Package)
2153     Если (OldPackage)
2155       Вызывает RemoveFromPackageMap(ThreadHash, Object, OldPackage)
2157     Вызывает AddToPackageMap(ThreadHash, Object, Package)
2159   Вызывает Object->AtomicallySetFlags(RF_HasExternalPackage)
2161 Иначе
2163   Вызывает UnhashObjectExternalPackage(Object)
```

<a id="sym-1248618"></a>

## UnhashObjectExternalPackage

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2167 · function

```
void UnhashObjectExternalPackage(class UObjectBase * Object)
```

AST · строки 2167–2180

```
2169 Вызывает LLM_SCOPE_BYTAG(UObjectHash)
2170 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
2171 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
2172 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
2173 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
2174 Объявляет — FHashTableLock LockHash(ThreadHash);
2175 Вызывает Object->AtomicallyClearFlags(RF_HasExternalPackage)
2176 Если (UPackage* Package = UnassignExternalPackageFromObject(ThreadHash, Object))
2178   Вызывает RemoveFromPackageMap(ThreadHash, Object, Package)
```

<a id="sym-1248619"></a>

## GetObjectExternalPackageThreadSafe

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2182 · function

```
UPackage * GetObjectExternalPackageThreadSafe(const UObjectBase * Object)
```

AST · строки 2182–2189

```
2184 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
2185 Объявляет — FHashTableLock LockHash(ThreadHash);
2186 Объявляет — UPackage* ExternalPackage = ThreadHash.ObjectToPackageMap.FindRef(Object);
2187 Вызывает UE_CLOGF(!ExternalPackage && ((Object->GetFlags() & RF_HasExternalPackage) != 0), LogUObjectHash, Warning, "Object %ls ExternalPackage is invalid: RF_HasExternalPackage is set, but ExternalPackage is nullptr.", *static_cast<const UObjectBaseUtility*>(Object)->GetPathName())
2188 Возвращает ExternalPackage
```

<a id="sym-1248620"></a>

## GetObjectExternalPackageInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2191 · function

```
UPackage * GetObjectExternalPackageInternal(const UObjectBase * Object)
```

AST · строки 2191–2195

```
2193 Объявляет — FUObjectHashTables& ThreadHash = FUObjectHashTables::Get();
2194 Возвращает ThreadHash.ObjectToPackageMap.FindRef(Object)
```

<a id="sym-1248621"></a>

## LockUObjectHashTables

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2200 · function

```
void LockUObjectHashTables()
```

AST · строки 2200–2207

```
2202 Ветка препроцессора — #if THREADSAFE_UOBJECTS
2203   Вызывает FUObjectHashTables::Get().Lock()
2204   Ветка препроцессора — #else
2205     Вызывает check(IsInGameThread())
```

<a id="sym-1248622"></a>

## UnlockUObjectHashTables

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2212 · function

```
void UnlockUObjectHashTables()
```

AST · строки 2212–2219

```
2214 Ветка препроцессора — #if THREADSAFE_UOBJECTS
2215   Вызывает FUObjectHashTables::Get().Unlock()
2216   Ветка препроцессора — #else
2217     Вызывает check(IsInGameThread())
```

<a id="sym-1248623"></a>

## LogHashStatisticsInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2221 · function

```
void LogHashStatisticsInternal(TMultiMap<int32,uint32> & Hash,FOutputDevice & Ar,const bool bShowHashBucketCollisionInfo)
```

AST с фрагментами · строки 2221–2283

```
2223 Объявляет — TArray<int32> HashBuckets;
2225 Объявляет — int32 SlotsInUse = Hash.GetKeys(HashBuckets);
2227 Объявляет — int32 TotalCollisions = 0;
2228 Объявляет — int32 MinCollisions = MAX_int32;
2229 Объявляет — int32 MaxCollisions = 0;
2230 Объявляет — int32 MaxBin = 0;
2233 Вызывает Ar.Logf(TEXT("Slots in use %d"), SlotsInUse)
2236 Перебор — for (auto HashBucket : HashBuckets)
2238   Объявляет — int32 Collisions = 0;
2240   Цикл — for (TMultiMap<int32, uint32>::TConstKeyIterator HashIt(Hash, HashBucket); HashIt; ++HashIt)
2243     Операция — Collisions++
2247   Обновляет TotalCollisions операцией += с Collisions
2248   Если (Collisions > MaxCollisions)
2250     Записывает в MaxBin значение HashBucket
2252   Записывает в MaxCollisions значение FMath::Max<int32>(Collisions, MaxCollisions)
2253   Записывает в MinCollisions значение FMath::Min<int32>(Collisions, MinCollisions)
2255   Если (bShowHashBucketCollisionInfo)
2258     Вызывает Ar.Logf(TEXT("\tSlot %d has %d collisions"), HashBucket, Collisions)
2261 Вызывает Ar.Logf(TEXT(""))
2264 Вызывает Ar.Logf(TEXT("Worst hash bucket contains:"))
2265 Объявляет — int32 Count = 0;
2266 Цикл — for (TMultiMap<int32, uint32>::TConstKeyIterator HashIt(Hash, MaxBin); HashIt && Count < 30; ++HashIt)
2268   Объявляет — UObject* Object = static_cast<UObject*>(GUObjectArray.IndexToObject(HashIt.Value())->GetObject());
2269   Вызывает Ar.Logf(TEXT("\tObject is %s (%s)"), *Object->GetName(), *Object->GetFullName())
2270   Операция — Count++
2272 Вызывает Ar.Logf(TEXT(""))
2275 Вызывает Ar.Logf(TEXT("Collision Stats: Best Case (%d), Average Case (%d), Worst Case (%d)"), MinCollisions, FMath::FloorToInt(((float)TotalCollisions / (float)SlotsInUse)), MaxCollisions)
2281 Объявляет — const SIZE_T HashtableAllocatedSize = Hash.GetAllocatedSize();
2282 Вызывает Ar.Logf(TEXT("Total memory allocated for Object Outer Hash: %" SIZE_T_FMT " bytes."), HashtableAllocatedSize)
```

<a id="sym-1248624"></a>

## LogHashStatisticsInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2285 · function

```
void LogHashStatisticsInternal(TBucketMap<int32> & Hash,FOutputDevice & Ar,const bool bShowHashBucketCollisionInfo)
```

AST с фрагментами · строки 2285–2355

```
2287 Объявляет — TArray<int32> HashBuckets;
2289 Объявляет — int32 SlotsInUse = Hash.Num();
2291 Объявляет — int32 TotalCollisions = 0;
2292 Объявляет — int32 MinCollisions = MAX_int32;
2293 Объявляет — int32 MaxCollisions = 0;
2294 Объявляет — int32 MaxBin = 0;
2295 Объявляет — int32 NumBucketsWithMoreThanOneItem = 0;
2298 Вызывает Ar.Logf(TEXT("Slots in use %d"), SlotsInUse)
2301 Перебор — for (auto& HashPair : Hash)
2303   Объявляет — int32 Collisions = HashPair.Value.Num();
2304   Вызывает check(Collisions >= 0)
2305   Если (Collisions > 1)
2307     Операция — NumBucketsWithMoreThanOneItem++
2311   Обновляет TotalCollisions операцией += с Collisions
2312   Если (Collisions > MaxCollisions)
2314     Записывает в MaxBin значение HashPair.Key
2316   Записывает в MaxCollisions значение FMath::Max<int32>(Collisions, MaxCollisions)
2317   Записывает в MinCollisions значение FMath::Min<int32>(Collisions, MinCollisions)
2319   Если (bShowHashBucketCollisionInfo)
2322     Вызывает Ar.Logf(TEXT("\tSlot %d has %d collisions"), HashPair.Key, Collisions)
2325 Вызывает Ar.Logf(TEXT(""))
2328 Вызывает Ar.Logf(TEXT("Worst hash bucket contains:"))
2329 Объявляет — int32 Count = 0;
2330 Объявляет — FHashBucket& WorstBucket = Hash.FindChecked(MaxBin);
2331 Цикл — for (FHashBucketIterator It(WorstBucket); It; ++It)
2333   Объявляет — UObject* Object = (UObject*)*It;
2334   Вызывает Ar.Logf(TEXT("\tObject is %s (%s)"), *Object->GetName(), *Object->GetFullName())
2335   Операция — Count++
2337 Вызывает Ar.Logf(TEXT(""))
2340 Вызывает Ar.Logf(TEXT("Collision Stats: Best Case (%d), Average Case (%d), Worst Case (%d), Number of buckets with more than one item (%d/%d)"), MinCollisions, FMath::FloorToInt(((float)TotalCollisions / (float)SlotsInUse)), MaxCollisions, NumBucketsWithMoreThanOneItem, SlotsInUse)
2348 Объявляет — SIZE_T HashtableAllocatedSize = Hash.GetAllocatedSize();
2350 Перебор — for (auto& Pair : Hash)
2352   Обновляет HashtableAllocatedSize операцией += с Pair.Value.GetAllocatedSize()
2354 Вызывает Ar.Logf(TEXT("Total memory allocated for and by Object Hash: %" SIZE_T_FMT " bytes."), HashtableAllocatedSize)
```

<a id="sym-1248625"></a>

## LogHashStatistics

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2357 · function

```
void LogHashStatistics(FOutputDevice & Ar,const bool bShowHashBucketCollisionInfo)
```

AST · строки 2357–2365

```
2359 Вызывает Ar.Logf(TEXT("Hash efficiency statistics for the Object Hash"))
2360 Вызывает Ar.Logf(TEXT("-------------------------------------------------"))
2361 Вызывает Ar.Logf(TEXT(""))
2362 Объявляет — FHashTableLock HashLock(FUObjectHashTables::Get());
2363 Вызывает LogHashStatisticsInternal(FUObjectHashTables::Get().Hash, Ar, bShowHashBucketCollisionInfo)
2364 Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-1248626"></a>

## LogHashOuterStatistics

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2367 · function

```
void LogHashOuterStatistics(FOutputDevice & Ar,const bool bShowHashBucketCollisionInfo)
```

AST с фрагментами · строки 2367–2383

```
2369 Вызывает Ar.Logf(TEXT("Hash efficiency statistics for the Outer Object Hash"))
2370 Вызывает Ar.Logf(TEXT("-------------------------------------------------"))
2371 Вызывает Ar.Logf(TEXT(""))
2372 Объявляет — FHashTableLock HashLock(FUObjectHashTables::Get());
2373 Вызывает LogHashStatisticsInternal(FUObjectHashTables::Get().HashOuter, Ar, bShowHashBucketCollisionInfo)
2374 Вызывает Ar.Logf(TEXT(""))
2376 Объявляет — SIZE_T HashOuterMapSize = 0;
2377 Перебор — for (TPair<UObjectBase*, FHashBucket>& OuterMapEntry : FUObjectHashTables::Get().ObjectOuterMap)
2379   Обновляет HashOuterMapSize операцией += с OuterMapEntry.Value.GetAllocatedSize()
2381 Вызывает Ar.Logf(TEXT("Total memory allocated for Object Outer Map: %" SIZE_T_FMT " bytes."), HashOuterMapSize)
2382 Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-1248627"></a>

## LogHashMemoryOverheadStatistics

Source/Runtime/CoreUObject/Private/UObject/UObjectHash.cpp, строка 2385 · function

```
void LogHashMemoryOverheadStatistics(FOutputDevice & Ar,const EObjectMemoryOverheadOptions InOptions)
```

AST с фрагментами · строки 2385–2542

```
2387 Вызывает Ar.Logf(TEXT("UObject Hash Tables and Maps memory overhead"))
2388 Вызывает Ar.Logf(TEXT("-------------------------------------------------"))
2390 Объявляет — FUObjectHashTables& HashTables = FUObjectHashTables::Get();
2391 Объявляет — FHashTableLock HashLock(HashTables);
2393 Объявляет — const bool bShowIndividualStats = !!(InOptions & EObjectMemoryOverheadOptions::ShowIndividualStats);
2394 Объявляет — SIZE_T TotalSize = 0;
2397 Объявляет — SIZE_T Size = HashTables.Hash.GetAllocatedSize();
2398 Перебор — for (const TPair<int32, FHashBucket>& Pair : HashTables.Hash)
2400   Обновляет Size операцией += с Pair.Value.GetAllocatedSize()
2402 Если (bShowIndividualStats)
2404   Вызывает Ar.Logf(TEXT("Memory used by UObject Hash: %" SIZE_T_FMT " bytes."), Size)
2406 Обновляет TotalSize операцией += с Size
2410 Объявляет — const SIZE_T Size = HashTables.HashOuter.GetAllocatedSize();
2411 Если (bShowIndividualStats)
2413   Вызывает Ar.Logf(TEXT("Memory used by UObject Outer Hash: %" SIZE_T_FMT " bytes."), Size)
2415 Обновляет TotalSize операцией += с Size
2419 Объявляет — int64 Size = HashTables.ObjectOuterMap.GetAllocatedSize();
2420 Перебор — for (const TPair<UObjectBase*, FHashBucket>& Pair : HashTables.ObjectOuterMap)
2422   Обновляет Size операцией += с Pair.Value.GetAllocatedSize()
2424 Если (bShowIndividualStats)
2426   Вызывает Ar.Logf(TEXT("Memory used by UObject Outer Map: %lld bytes."), Size)
2428 Обновляет TotalSize операцией += с Size
2432 Объявляет — SIZE_T Size = HashTables.ClassToObjectListMap.GetAllocatedSize();
2433 Перебор — for (const auto& Pair : HashTables.ClassToObjectListMap)
2435   Обновляет Size операцией += с Pair.Value.GetAllocatedSize()
2437 Если (bShowIndividualStats)
2439   Вызывает Ar.Logf(TEXT("Memory used by UClass To UObject List Map: %" SIZE_T_FMT " bytes."), Size)
2441 Обновляет TotalSize операцией += с Size
2445 Объявляет — SIZE_T Size = HashTables.ClassToChildListMap.GetAllocatedSize();
2446 Перебор — for (const TPair<UClass*, TSet<UClass*> >& Pair : HashTables.ClassToChildListMap)
2448   Обновляет Size операцией += с Pair.Value.GetAllocatedSize()
2450 Если (bShowIndividualStats)
2452   Вызывает Ar.Logf(TEXT("Memory used by UClass To Child UClass List Map: %" SIZE_T_FMT " bytes."), Size)
2454 Обновляет TotalSize операцией += с Size
2458 Объявляет — SIZE_T Size = HashTables.PackageToObjectListMap.GetAllocatedSize();
2459 Перебор — for (const TPair<UPackage*, FHashBucket>& Pair : HashTables.PackageToObjectListMap)
2461   Обновляет Size операцией += с Pair.Value.GetAllocatedSize()
2463 Если (bShowIndividualStats)
2465   Вызывает Ar.Logf(TEXT("Memory used by UPackage To UObject List Map: %" SIZE_T_FMT " bytes."), Size)
2467 Обновляет TotalSize операцией += с Size
2471 Объявляет — const SIZE_T Size = HashTables.ObjectToPackageMap.GetAllocatedSize();
2472 Если (bShowIndividualStats)
2474   Вызывает Ar.Logf(TEXT("Memory used by UObject To External Package Map: %" SIZE_T_FMT " bytes."), Size)
2476 Обновляет TotalSize операцией += с Size
2480 Объявляет — int32 NumListeners = 0;
2481 Объявляет — const SIZE_T Size = GUObjectArray.GetDeleteListenersAllocatedSize(&NumListeners);
2482 Если (bShowIndividualStats)
2484   Вызывает Ar.Logf(TEXT("Memory used by UObject Delete Listeners (including annotations): %" SIZE_T_FMT " bytes. (%d listeners) "), Size, NumListeners)
2486 Обновляет TotalSize операцией += с Size
2490 Объявляет — const SIZE_T Size = GUObjectArray.GetAllocatedSize();
2491 Если (bShowIndividualStats)
2493   Вызывает Ar.Logf(TEXT("Memory used by UObjectArray: %" SIZE_T_FMT " bytes. (%d UObjects, %d slots) "), Size, GUObjectArray.GetObjectArrayNumMinusAvailable(), GUObjectArray.GetObjectArrayCapacity())
2495 Обновляет TotalSize операцией += с Size
2498 Вызывает Ar.Logf(TEXT("Total memory allocated by Object hash tables and maps: %" SIZE_T_FMT " bytes(% .2f MB)."), TotalSize, (double)TotalSize / 1024.0 / 1024.0)
2500 Если (!!(InOptions & EObjectMemoryOverheadOptions::IncludeReflectionData))
2502   Объявляет — SIZE_T PropertiesSize = 0;
2503   Объявляет — int32 NumProperties = 0;
2504   Объявляет — SIZE_T UFieldsSize = 0;
2505   Объявляет — int32 NumUFields = 0;
2506   Объявляет — TArray<FField*> InnerFields;
2507   Цикл — for (TObjectIterator<UField> It; It; ++It)
2509     Если (UStruct* Struct = Cast<UStruct>(*It))
2511       Цикл — for (FField* Property = Struct->ChildProperties; Property; Property = Property->Next)
2513         Операция — NumProperties++
2514         Обновляет PropertiesSize операцией += с Property->GetFieldSize()
2515         Вызывает InnerFields.Reset()
2516         Вызывает Property->GetInnerFields(InnerFields)
2517         Перебор — for (FField* InnerProperty : InnerFields)
2519           Операция — NumProperties++
2520           Обновляет PropertiesSize операцией += с InnerProperty->GetFieldSize()
2523       Обновляет UFieldsSize операцией += с Struct->Script.GetAllocatedSize()
2524       Обновляет UFieldsSize операцией += с Struct->ScriptAndPropertyObjectReferences.GetAllocatedSize()
2526     Операция — NumUFields++
2527     Обновляет UFieldsSize операцией += с It->GetClass()->GetPropertiesSize()
2529   Если (bShowIndividualStats)
2531     Вызывает Ar.Logf(TEXT("Memory used by FProperties: %" SIZE_T_FMT " bytes. (%d FProperties) "), PropertiesSize, NumProperties)
2532     Вызывает Ar.Logf(TEXT("Memory used by UFields: %" SIZE_T_FMT " bytes. (%d UFields) "), UFieldsSize, NumUFields)
2534   Объявляет — SIZE_T ReflectionDataSize = PropertiesSize + UFieldsSize;
2535   Обновляет TotalSize операцией += с ReflectionDataSize
2537   Вызывает Ar.Logf(TEXT("Total memory allocated by Object reflection data: %" SIZE_T_FMT " bytes(% .2f MB)."), ReflectionDataSize, (double)ReflectionDataSize / 1024.0 / 1024.0)
2538   Вызывает Ar.Logf(TEXT("Total memory overhead: %" SIZE_T_FMT " bytes(% .2f MB)."), TotalSize, (double)TotalSize / 1024.0 / 1024.0)
2541 Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-1248628"></a>

## DoesObjectPossiblyExist

Source/Runtime/CoreUObject/Private/UObject/UObjectHashPrivate.h, строка 19 · prototype

```
bool DoesObjectPossiblyExist(const UObject * InOuter,FName ObjectName)
```

Комментарий исходника

```
Approximate version of StaticFindObjectFastInternal that may return a false positive - i.e. the object does not exist but the function returns true.
Will not return a false negative - i.e. if the object does exist, this function must return true

@param	InOuter			The direct outer to search within. Must be non-null.
@param	ObjectName		The object name to search for.
@return	Returns a true if the object may possibly exist, false if it definitely does not exist.
```

<a id="sym-1248629"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUObjectLinker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1248630"></a>

## FLinkerIndexPair::FLinkerIndexPair

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 24 · function

```
FLinkerIndexPair::FLinkerIndexPair()
```

AST · строки 24–29

```
24 Инициализирует — : Linker(NULL), LinkerIndex(INDEX_NONE)
28 Вызывает CheckInvariants()
```

<a id="sym-1248631"></a>

## FLinkerIndexPair::IsDefault

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 34 · function

```
bool FLinkerIndexPair::IsDefault()
```

AST · строки 34–38

```
36 Вызывает CheckInvariants()
37 Возвращает Linker == nullptr
```

<a id="sym-1248632"></a>

## FLinkerIndexPair::FLinkerIndexPair

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 45 · function

```
FLinkerIndexPair::FLinkerIndexPair(FLinkerLoad * InLinker,int32 InLinkerIndex)
```

AST · строки 45–50

```
45 Инициализирует — : Linker(InLinker), LinkerIndex(InLinkerIndex)
49 Вызывает CheckInvariants()
```

<a id="sym-1248633"></a>

## FLinkerIndexPair::CheckInvariants

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 55 · function

```
void FLinkerIndexPair::CheckInvariants()
```

AST · строки 55–58

```
57 Вызывает check(!((Linker == nullptr) ^ (LinkerIndex == INDEX_NONE)))
```

<a id="sym-1248634"></a>

## CleanupLinkerAnnotations

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 97 · function

```
void CleanupLinkerAnnotations()
```

Передаёт управление LinkerAnnotation.RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–101

```
100 Вызывает LinkerAnnotation.RemoveAllAnnotations()
```

<a id="sym-1248635"></a>

## UObject::SetLinker

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 104 · function

```
void UObject::SetLinker(FLinkerLoad * LinkerLoad,int32 LinkerIndex,bool bShouldDetachExisting,bool bSilenceLogs)
```

AST · строки 104–172

```
106 Объявляет — FLinkerIndexPair Existing = LinkerAnnotation.GetAnnotation(this);
107 Вызывает Existing.CheckInvariants()
109 Если (Existing.Linker == LinkerLoad && Existing.LinkerIndex == LinkerIndex)
112   Завершает вызов без значения
116 Если ( Existing.Linker && bShouldDetachExisting )
118   Если (HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad))
120     Вызывает UE_CLOGF(!bSilenceLogs, LogUObjectLinker, Error, "Detaching from existing linker %ls while object %ls needs loading (%ls). Setting linker to %ls. See log for more information.", *Existing.Linker->GetArchiveName(), *GetFullName(), *LexToString(GetFlags()), LinkerLoad ? *LinkerLoad->GetDebugName() : TEXT("nullptr"))
126     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
129   Объявляет — FObjectExport& ExportObject = Existing.Linker->ExportMap[Existing.LinkerIndex];
130   Вызывает checkf(ExportObject.Object != nullptr, TEXT("Expected ExportMap[%d].Object to not be null for this ('%s')"), Existing.LinkerIndex, *GetFName().ToString())
131   Вызывает checkf(ExportObject.Object == this, TEXT("Expected ExportMap[%d].Object ('%s') to equal this ('%s')"), Existing.LinkerIndex, *ExportObject.Object->GetFName().ToString(), *GetFName().ToString())
135   Объявляет — bool bIsInvalid = ExportObject.bExportLoadFailed;
136   Вызывает ExportObject.ResetObject()
137   Записывает в ExportObject.bExportLoadFailed значение bIsInvalid
139 Иначе
141   Записывает в bShouldDetachExisting значение false
144 Если (Existing.Linker == LinkerLoad)
146   Записывает в bShouldDetachExisting значение false
149 Иначе
149   Если (!Existing.IsDefault() && LinkerLoad != nullptr)
151     Вызывает LinkerAnnotation.RemoveAnnotation(this)
153 Если (Existing.Linker != LinkerLoad || Existing.LinkerIndex != LinkerIndex)
155   Вызывает LLM_SCOPE_BYTAG(UObject_Linker)
156   Вызывает LinkerAnnotation.AddAnnotation(this, FLinkerIndexPair(LinkerLoad, LinkerIndex))
158 Если (bShouldDetachExisting)
160   Ветка препроцессора — #if WITH_EDITOR
161     Вызывает PostLinkerChange()
162     Ветка препроцессора — #else
163       Вызывает UE_CLOGF(Existing.Linker && LinkerLoad, LogUObjectLinker, Fatal, "It is only legal to change linkers in the editor. Trying to change linker on %ls from %ls (Existing->LinkerRoot=%ls) to %ls (LinkerLoad->LinkerRoot=%ls)", *GetFullName(), *Existing.Linker->GetDebugName(), *GetNameSafe(Existing.Linker->LinkerRoot), *LinkerLoad->GetDebugName(), *GetNameSafe(LinkerLoad->LinkerRoot))
```

<a id="sym-1248636"></a>

## UObjectBaseUtility::GetLinker

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 179 · function

```
FLinkerLoad * UObjectBaseUtility::GetLinker() const
```

AST · строки 179–184

```
181 Объявляет — FLinkerIndexPair Existing = LinkerAnnotation.GetAnnotation(this);
182 Вызывает Existing.CheckInvariants()
183 Возвращает Existing.Linker
```

<a id="sym-1248637"></a>

## UObjectBaseUtility::GetLinkerIndex

Source/Runtime/CoreUObject/Private/UObject/UObjectLinker.cpp, строка 191 · function

```
int32 UObjectBaseUtility::GetLinkerIndex() const
```

AST · строки 191–196

```
193 Объявляет — FLinkerIndexPair Existing = LinkerAnnotation.GetAnnotation(this);
194 Вызывает Existing.CheckInvariants()
195 Возвращает Existing.LinkerIndex
```

<a id="sym-1248638"></a>

## FObjectMark::FObjectMark

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 15 · prototype

```
FObjectMark::FObjectMark()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1248639"></a>

## FObjectMark::FObjectMark

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 17 · function

```
FObjectMark::FObjectMark(EObjectMark InMarks)
```

AST · строки 17–20

```
17 Инициализирует — : Marks(InMarks)
19 Пустое тело функции.
```

<a id="sym-1248640"></a>

## FObjectMark::IsDefault

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 22 · function

```
bool FObjectMark::IsDefault()
```

Результат определяет оператор == для левого операнда Marks и правого операнда OBJECTMARK_NOMARKS.

AST · строки 22–25

```
24 Возвращает Marks == OBJECTMARK_NOMARKS
```

<a id="sym-1248641"></a>

## FObjectMark::ClearMarks

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 27 · function

```
bool FObjectMark::ClearMarks(FObjectMark InMarksToClear)
```

AST · строки 27–31

```
29 Записывает в Marks значение static_cast<EObjectMark>(Marks & ~InMarksToClear.Marks)
30 Возвращает IsDefault()
```

<a id="sym-1248642"></a>

## FUObjectAnnotationSparseNoSync::NotifyUObjectDeleted

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 43 · function

```
void FUObjectAnnotationSparseNoSync::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

Передаёт управление RemoveAnnotation с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RemoveAnnotation(Object)
```

<a id="sym-1248643"></a>

## FUObjectAnnotationSparseNoSync::OnUObjectArrayShutdown

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 48 · function

```
void FUObjectAnnotationSparseNoSync::OnUObjectArrayShutdown()
```

AST · строки 48–52

```
50 Вызывает RemoveAllAnnotations()
51 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1248644"></a>

## FUObjectAnnotationSparseNoSync::FUObjectAnnotationSparseNoSync

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 54 · function

```
FUObjectAnnotationSparseNoSync::FUObjectAnnotationSparseNoSync()
```

AST · строки 54–57

```
54 Инициализирует — : AnnotationCacheKey(NULL)
56 Пустое тело функции.
```

<a id="sym-1248645"></a>

## FUObjectAnnotationSparseNoSync::~FUObjectAnnotationSparseNoSync

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 59 · function

```
FUObjectAnnotationSparseNoSync::~FUObjectAnnotationSparseNoSync()
```

Передаёт управление RemoveAllAnnotations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает RemoveAllAnnotations()
```

<a id="sym-1248646"></a>

## FUObjectAnnotationSparseNoSync::AddAnnotationInternal

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 66 · function

```
void FUObjectAnnotationSparseNoSync::AddAnnotationInternal(const UObjectBase * Object,T && Annotation)
```

AST · строки 66–84

```
68 Вызывает check(Object)
69 Записывает в AnnotationCacheKey значение Object
70 Записывает в AnnotationCacheValue значение Forward<T>(Annotation)
71 Если (Annotation.IsDefault())
73   Вызывает RemoveAnnotation(Object)
75 Иначе
77   Если (AnnotationMap.Num() == 0)
80     Вызывает GUObjectArray.AddUObjectDeleteListener(this)
82   Вызывает AnnotationMap.Add(AnnotationCacheKey, AnnotationCacheValue)
```

<a id="sym-1248647"></a>

## FUObjectAnnotationSparseNoSync::AddAnnotation

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 87 · function

```
void FUObjectAnnotationSparseNoSync::AddAnnotation(const UObjectBase * Object,TAnnotation && Annotation)
```

AST · строки 87–90

```
89 Вызывает AddAnnotationInternal(Object, MoveTemp(Annotation))
```

<a id="sym-1248648"></a>

## FUObjectAnnotationSparseNoSync::AddAnnotation

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 92 · function

```
void FUObjectAnnotationSparseNoSync::AddAnnotation(const UObjectBase * Object,const TAnnotation & Annotation)
```

Передаёт управление AddAnnotationInternal с аргументами Object, Annotation. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает AddAnnotationInternal(Object, Annotation)
```

<a id="sym-1248649"></a>

## FUObjectAnnotationSparseNoSync::RemoveAnnotation

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 97 · function

```
void FUObjectAnnotationSparseNoSync::RemoveAnnotation(const UObjectBase * Object)
```

AST · строки 97–109

```
99 Вызывает check(Object)
100 Записывает в AnnotationCacheKey значение Object
101 Записывает в AnnotationCacheValue значение TAnnotation()
102 Объявляет — const bool bHadElements = (AnnotationMap.Num() > 0);
103 Вызывает AnnotationMap.Remove(AnnotationCacheKey)
104 Если (bHadElements && AnnotationMap.Num() == 0)
107   Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1248650"></a>

## FUObjectAnnotationSparseNoSync::RemoveAllAnnotations

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 111 · function

```
void FUObjectAnnotationSparseNoSync::RemoveAllAnnotations()
```

AST · строки 111–121

```
113 Записывает в AnnotationCacheKey значение NULL
114 Записывает в AnnotationCacheValue значение TAnnotation()
115 Объявляет — const bool bHadElements = (AnnotationMap.Num() > 0);
116 Вызывает AnnotationMap.Empty()
117 Если (bHadElements)
119   Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1248651"></a>

## FUObjectAnnotationSparseNoSync::RemoveFromAnnotations

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 123 · function

```
void FUObjectAnnotationSparseNoSync::RemoveFromAnnotations(const TAnnotation & Annotation)
```

AST · строки 123–141

```
125 Если (!AnnotationMap.IsEmpty())
127   Записывает в AnnotationCacheKey значение nullptr
128   Записывает в AnnotationCacheValue значение TAnnotation()
129   Цикл — for (typename TMap<const UObjectBase*, TAnnotation>::TIterator It(AnnotationMap); It; ++It)
131     Если (It.Value().ClearMarks(Annotation))
133       Вызывает It.RemoveCurrent()
136   Если (AnnotationMap.IsEmpty())
138     Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1248652"></a>

## FUObjectAnnotationSparseNoSync::GetAnnotation

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 143 · function

```
TAnnotation FUObjectAnnotationSparseNoSync::GetAnnotation(const UObjectBase * Object)
```

AST · строки 143–158

```
145 Вызывает check(Object)
146 Если (Object == AnnotationCacheKey)
147   Возвращает AnnotationCacheValue
149 Записывает в AnnotationCacheKey значение Object
150 Если (TAnnotation* Entry = AnnotationMap.Find(AnnotationCacheKey))
152   Возвращает AnnotationCacheValue = *Entry
154 Иначе
156   Возвращает AnnotationCacheValue = TAnnotation()
```

<a id="sym-1248653"></a>

## FUObjectAnnotationSparseNoSync::GetAnnotationMap

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 160 · function

```
const TMap<const UObjectBase *,TAnnotation> & FUObjectAnnotationSparseNoSync::GetAnnotationMap() const
```

Границы Ctags · строки 160–163

```
162 Возвращает AnnotationMap
```

<a id="sym-1248654"></a>

## FUObjectAnnotationSparseNoSync::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 165 · function

```
SIZE_T FUObjectAnnotationSparseNoSync::GetAllocatedSize() const
```

Возвращает результат AnnotationMap.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает AnnotationMap.GetAllocatedSize()
```

<a id="sym-1248655"></a>

## FThreadMarkAnnotation::FThreadMarkAnnotation

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 180 · function

```
FThreadMarkAnnotation::FThreadMarkAnnotation()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-1248656"></a>

## MarkObject

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 186 · function

```
void MarkObject(const class UObjectBase * Object,EObjectMark Marks)
```

AST · строки 186–190

```
188 Объявляет — FUObjectAnnotationSparseNoSync<FObjectMark>& ThreadMarkAnnotation = FThreadMarkAnnotation::Get().MarkAnnotation;
189 Вызывает ThreadMarkAnnotation.AddAnnotation(Object,FObjectMark(EObjectMark(ThreadMarkAnnotation.GetAnnotation(Object).Marks | Marks)))
```

<a id="sym-1248657"></a>

## UnMarkObject

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 192 · function

```
void UnMarkObject(const class UObjectBase * Object,EObjectMark Marks)
```

AST · строки 192–200

```
194 Объявляет — FUObjectAnnotationSparseNoSync<FObjectMark>& ThreadMarkAnnotation = FThreadMarkAnnotation::Get().MarkAnnotation;
195 Объявляет — FObjectMark Annotation = ThreadMarkAnnotation.GetAnnotation(Object);
196 Если (Annotation.Marks & Marks)
198   Вызывает ThreadMarkAnnotation.AddAnnotation(Object,FObjectMark(EObjectMark(Annotation.Marks & ~Marks)))
```

<a id="sym-1248658"></a>

## MarkAllObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 202 · function

```
void MarkAllObjects(EObjectMark Marks)
```

AST · строки 202–208

```
204 Цикл — for (FThreadSafeObjectIterator It; It; ++It)
206   Вызывает MarkObject(*It, Marks)
```

<a id="sym-1248659"></a>

## UnMarkAllObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 210 · function

```
void UnMarkAllObjects(EObjectMark Marks)
```

AST · строки 210–221

```
212 Объявляет — FUObjectAnnotationSparseNoSync<FObjectMark>& ThreadMarkAnnotation = FThreadMarkAnnotation::Get().MarkAnnotation;
213 Если (Marks == OBJECTMARK_ALLMARKS)
215   Вызывает ThreadMarkAnnotation.RemoveAllAnnotations()
217 Иначе
219   Вызывает ThreadMarkAnnotation.RemoveFromAnnotations(Marks)
```

<a id="sym-1248660"></a>

## ObjectHasAnyMarks

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 223 · function

```
bool ObjectHasAnyMarks(const class UObjectBase * Object,EObjectMark Marks)
```

AST · строки 223–226

```
225 Возвращает !!(FThreadMarkAnnotation::Get().MarkAnnotation.GetAnnotation(Object).Marks & Marks)
```

<a id="sym-1248661"></a>

## ObjectHasAllMarks

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 228 · function

```
bool ObjectHasAllMarks(const class UObjectBase * Object,EObjectMark Marks)
```

AST · строки 228–231

```
230 Возвращает (FThreadMarkAnnotation::Get().MarkAnnotation.GetAnnotation(Object).Marks & Marks) == Marks
```

<a id="sym-1248662"></a>

## ObjectGetAllMarks

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 233 · function

```
EObjectMark ObjectGetAllMarks(const class UObjectBase * Object)
```

AST · строки 233–236

```
235 Возвращает FThreadMarkAnnotation::Get().MarkAnnotation.GetAnnotation(Object).Marks
```

<a id="sym-1248663"></a>

## GetObjectsWithAllMarks

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 238 · function

```
void GetObjectsWithAllMarks(TArray<UObject * > & Results,EObjectMark Marks)
```

AST · строки 238–256

```
241 Объявляет — EInternalObjectFlags ExclusionFlags = EInternalObjectFlags::Unreachable | UE::GetAsyncLoadingInternalFlagsExclusion();
243 Объявляет — const TMap<const UObjectBase *, FObjectMark>& Map = FThreadMarkAnnotation::Get().MarkAnnotation.GetAnnotationMap();
244 Вызывает Results.Empty(Map.Num())
245 Цикл — for (TMap<const UObjectBase *, FObjectMark>::TConstIterator It(Map); It; ++It)
247   Если ((It.Value().Marks & Marks) == Marks)
249     Объявляет — UObject* Item = (UObject*)It.Key();
250     Если (!Item->HasAnyInternalFlags(ExclusionFlags))
252       Вызывает Results.Add(Item)
```

<a id="sym-1248664"></a>

## GetObjectsWithAnyMarks

Source/Runtime/CoreUObject/Private/UObject/UObjectMarks.cpp, строка 258 · function

```
void GetObjectsWithAnyMarks(TArray<UObject * > & Results,EObjectMark Marks)
```

AST · строки 258–276

```
261 Объявляет — EInternalObjectFlags ExclusionFlags = EInternalObjectFlags::Unreachable | UE::GetAsyncLoadingInternalFlagsExclusion();
263 Объявляет — const TMap<const UObjectBase *, FObjectMark>& Map = FThreadMarkAnnotation::Get().MarkAnnotation.GetAnnotationMap();
264 Вызывает Results.Empty(Map.Num())
265 Цикл — for (TMap<const UObjectBase *, FObjectMark>::TConstIterator It(Map); It; ++It)
267   Если (It.Value().Marks & Marks)
269     Объявляет — UObject* Item = (UObject*)It.Key();
270     Если (!Item->HasAnyInternalFlags(ExclusionFlags))
272       Вызывает Results.Add(Item)
```

<a id="sym-1248665"></a>

## FUObjectMigrationContext::IsValid

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 9 · function

```
bool FUObjectMigrationContext::IsValid() const
```

AST · строки 9–12

```
11 Возвращает ObjectId.IsValid() && RemoteServerId.IsValid() && OwnerServerId.IsValid()
```

<a id="sym-1248666"></a>

## FUObjectMigrationContext::GetObjectMigrationRecvType

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 14 · function

```
EObjectMigrationRecvType FUObjectMigrationContext::GetObjectMigrationRecvType(const UObjectBase * Object) const
```

Возвращает результат GetObjectMigrationRecvType с аргументами FRemoteObjectId { Object }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает GetObjectMigrationRecvType(FRemoteObjectId { Object })
```

<a id="sym-1248667"></a>

## FUObjectMigrationContext::CacheObjectStatus

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 19 · function

```
const FUObjectMigrationContext::FMigratedObjectStatus & FUObjectMigrationContext::CacheObjectStatus(FRemoteObjectId InObjectId) const
```

Границы Ctags · строки 19–33

```
21 Если (const FMigratedObjectStatus* CachedStatus = CachedObjectStatus.Find(InObjectId))
23   Вызывает checkf(CachedStatus->OwningServerId == UE::RemoteObject::Handle::GetOwnerServerId(InObjectId), TEXT("Ownership changed after it was first cached (cached owner: %s, current owner: %s"), *CachedStatus->OwningServerId.ToString(), *UE::RemoteObject::Handle::GetOwnerServerId(InObjectId).ToString())
26   Вызывает checkf(CachedStatus->Residence == UE::RemoteObject::Handle::GetResidence(InObjectId), TEXT("Residence changed after it was first cached (was: %s, now: %s)"), EnumToString(CachedStatus->Residence), EnumToString(UE::RemoteObject::Handle::GetResidence(InObjectId)))
29   Возвращает *CachedStatus
32 Возвращает CachedObjectStatus.Add(InObjectId, { UE::RemoteObject::Handle::GetOwnerServerId(InObjectId), UE::RemoteObject::Handle::GetResidence(InObjectId)})
```

<a id="sym-1248668"></a>

## FUObjectMigrationContext::CacheObjectStatus

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 35 · function

```
void FUObjectMigrationContext::CacheObjectStatus(const FRemoteObjectData & ObjectData)
```

AST · строки 35–41

```
37 Перебор — for (FRemoteObjectId SerializedId : ObjectData)
39   Вызывает CacheObjectStatus(SerializedId)
```

<a id="sym-1248669"></a>

## FUObjectMigrationContext::GetObjectMigrationRecvType

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 43 · function

```
EObjectMigrationRecvType FUObjectMigrationContext::GetObjectMigrationRecvType(FRemoteObjectId InObjectId) const
```

AST · строки 43–74

```
45 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
46   Если (!ensureMsgf(IsValid(), TEXT("%hs called on an invalid MigrationContext"), __func__))
48     Возвращает EObjectMigrationRecvType::Invalid
51   Объявляет — const FRemoteServerId LocalServerId = FRemoteServerId::GetLocalServerId();
52   Объявляет — const bool bAlreadyOwns = IsOwned(InObjectId);
54   Объявляет — const bool bAssignOwnership = !bAlreadyOwns && (OwnerServerId == LocalServerId);
55   Объявляет — const bool bReturnLoan = bAlreadyOwns && ensureMsgf(OwnerServerId == LocalServerId, TEXT("We are receiving object %s that we own, so the data we received should affirm we are the owner. (OwnerServerId: %s)"), *InObjectId.ToString(), *OwnerServerId.ToString());
57   Если (bAssignOwnership)
60     Возвращает EObjectMigrationRecvType::AssignedOwnership
63   Если (bReturnLoan)
66     Возвращает EObjectMigrationRecvType::ReturnedLoan
70   Возвращает EObjectMigrationRecvType::Borrowed
71   Ветка препроцессора — #else
72     Возвращает EObjectMigrationRecvType::Invalid
```

<a id="sym-1248670"></a>

## FUObjectMigrationContext::GetObjectMigrationSendType

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 76 · function

```
EObjectMigrationSendType FUObjectMigrationContext::GetObjectMigrationSendType(const UObjectBase * Object) const
```

Возвращает результат GetObjectMigrationSendType с аргументами FRemoteObjectId { Object }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetObjectMigrationSendType(FRemoteObjectId { Object })
```

<a id="sym-1248671"></a>

## FUObjectMigrationContext::GetObjectMigrationSendType

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 81 · function

```
EObjectMigrationSendType FUObjectMigrationContext::GetObjectMigrationSendType(FRemoteObjectId InObjectId) const
```

AST · строки 81–117

```
83 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
84   Если (!ensureMsgf(IsValid(), TEXT("%hs passed an invalid MigrationContext"), __func__))
86     Возвращает EObjectMigrationSendType::Invalid
89   Объявляет — const FRemoteServerId LocalServerId = FRemoteServerId::GetLocalServerId();
90   Объявляет — const bool bCurrentlyOwns = CacheObjectStatus(InObjectId).OwningServerId.IsLocal();
91   Объявляет — const bool bOwnershipTransfer = (OwnerServerId == RemoteServerId) && bCurrentlyOwns;
92   Объявляет — const bool bReturnBorrowed = (OwnerServerId == RemoteServerId) && !bCurrentlyOwns;
94   Если (bOwnershipTransfer)
97     Возвращает EObjectMigrationSendType::ReassignOwnership
100   Если (bReturnBorrowed)
103     Возвращает EObjectMigrationSendType::ReturnBorrowed
106   Если (bCurrentlyOwns)
109     Возвращает EObjectMigrationSendType::Loan
113   Возвращает EObjectMigrationSendType::ReassignBorrowed
114   Ветка препроцессора — #else
115     Возвращает EObjectMigrationSendType::Invalid
```

<a id="sym-1248672"></a>

## ToString

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 119 · function

```
const TCHAR * ToString(EObjectMigrationRecvType Value)
```

AST · строки 119–135

```
121 Выбор ветви — switch (Value)
123   Ветка EObjectMigrationRecvType::Borrowed
124     Возвращает TEXT("Borrowed")
126   Ветка EObjectMigrationRecvType::ReturnedLoan
127     Возвращает TEXT("ReturnedLoan")
129   Ветка EObjectMigrationRecvType::AssignedOwnership
130     Возвращает TEXT("AssignedOwnership")
132   Ветка default
133     Возвращает TEXT("Invalid")
```

<a id="sym-1248673"></a>

## ToString

Source/Runtime/CoreUObject/Private/UObject/UObjectMigrationContext.cpp, строка 137 · function

```
const TCHAR * ToString(EObjectMigrationSendType Value)
```

AST · строки 137–156

```
139 Выбор ветви — switch (Value)
141   Ветка EObjectMigrationSendType::Loan
142     Возвращает TEXT("Loan")
144   Ветка EObjectMigrationSendType::ReturnBorrowed
145     Возвращает TEXT("ReturnBorrowed")
147   Ветка EObjectMigrationSendType::ReassignBorrowed
148     Возвращает TEXT("ReassignBorrowed")
150   Ветка EObjectMigrationSendType::ReassignOwnership
151     Возвращает TEXT("ReassignOwnership")
153   Ветка default
154     Возвращает TEXT("Invalid")
```

<a id="sym-1248674"></a>

## UECodeGen_Private::ConstructFProperty

Source/Runtime/CoreUObject/Private/UObject/UObjectPartials.cpp, строка 11 · prototype

```
FProperty * UECodeGen_Private::ConstructFProperty(FFieldVariant Outer,const FPropertyParamsBase * const * & PropertyArray,int32 & NumProperties)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248487)

<a id="sym-1248675"></a>

## UE::CoreUObject::Private::ConstructUClassPartials

Source/Runtime/CoreUObject/Private/UObject/UObjectPartials.cpp, строка 16 · function

```
void UE::CoreUObject::Private::ConstructUClassPartials(UClass & Class)
```

AST · строки 16–141

```
18 Если (!Class.HasAnyClassFlags(CLASS_Partial) || Class.PropertiesStartOffset < 0)
20   Завершает вызов без значения
23 Объявляет — UClass* SuperClass = Class.GetSuperClass();
24 Вызывает check(SuperClass)
25 Вызывает ConstructUClassPartials(*SuperClass)
27 Объявляет — FPartialClass* FirstPartial = Class.Partials;
28 Если (!FirstPartial)
30   Если (SuperClass->PropertiesStartOffset < 0)
32     Записывает в Class.MinAlignment значение FMath::Max(Class.MinAlignment, SuperClass->MinAlignment)
33     Записывает в Class.PropertiesStartOffset значение SuperClass->PropertiesStartOffset
34     Вызывает Class.SetPropertiesSize(Class.GetPropertiesSize() - SuperClass->PropertiesStartOffset)
36   Завершает вызов без значения
39 Вызывает check(Class.HasAnyClassFlags(CLASS_Partial))
41 Объявляет — int32 PropertiesStartOffset = SuperClass->PropertiesStartOffset;
42 Объявляет — int16 MemoryMinAlignment = FMath::Max(Class.MinAlignment, SuperClass->MinAlignment);
45 Объявляет — int32 NeededSize = 0;
46 Цикл — for (FPartialClass* It = FirstPartial; It ; It = It->NextPartial)
48   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
49     Если (It->FirstProperty)
51       Записывает в NeededSize значение Align(NeededSize, It->Alignment)
52       Обновляет NeededSize операцией += с It->Size
54     Ветка препроцессора — #else
55       Если (It->NumProperties)
57         Записывает в NeededSize значение Align(NeededSize, It->Alignment)
58         Обновляет NeededSize операцией += с It->Size
63 Записывает в PropertiesStartOffset значение -Align(-PropertiesStartOffset + NeededSize, MemoryMinAlignment)
69 Объявляет — int32 PartialOffset = PropertiesStartOffset;
71 Цикл — for (FPartialClass* It = FirstPartial; It ; It = It->NextPartial)
73   Записывает в PartialOffset значение Align(PartialOffset, It->Alignment)
74   Записывает в It->PartialOffset значение PartialOffset
75   Записывает в *It->PartialOffsetPtr значение PartialOffset
77   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
78     Если (It->FirstProperty)
80       Объявляет — FProperty* LastProperty = nullptr;
81       Цикл — for (FProperty* P = It->FirstProperty; P; P = (FProperty*)(P->Next))
83         Вызывает UEProperty_Private::FProperty_DoNotUse::Unsafe_AlterOffset(*P, PartialOffset + P->GetOffset_ForInternal())
84         Записывает в LastProperty значение P
86       Записывает в LastProperty->Next значение Class.ChildProperties
87       Записывает в Class.ChildProperties значение It->FirstProperty
88       Обновляет PartialOffset операцией += с It->Size
90     Ветка препроцессора — #else
91       Если (int32 NumProperties = It->NumProperties)
93         Объявляет — const UECodeGen_Private::FPropertyParamsBase* const* PropertyArray = It->Properties + NumProperties;
94         Цикл с условием — while (PropertyArray > It->Properties)
96           Объявляет — FProperty* Property = UECodeGen_Private::ConstructFProperty(&Class, PropertyArray, NumProperties);
97           Вызывает UEProperty_Private::FProperty_DoNotUse::Unsafe_AlterOffset(*Property, PartialOffset + Property->GetOffset_ForInternal())
99         Обновляет PartialOffset операцией += с It->Size
103   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
104     Если (It->FirstChild)
106       Объявляет — UField* LastChild = nullptr;
107       Цикл — for (UField* Child = It->FirstChild; Child; Child = Child->Next)
109         Записывает в LastChild значение Child
111       Записывает в It->EndChild значение Class.Children
112       Записывает в LastChild->Next значение Class.Children
113       Записывает в Class.Children значение It->FirstChild
115     Ветка препроцессора — #else
116       Если (It->NumFunctions > 0)
118         Объявляет — const UE::CodeGen::FClassNativeFunction* NativeFuncs = static_cast<const UE::CodeGen::FClassNativeFunction*>(It->NativeFunctions);
119         Вызывает FNativeFunctionRegistrar::RegisterFunctions(&Class, MakeConstArrayView(NativeFuncs, It->NumFunctions))
122         Цикл — for (int32 FuncIdx = 0; FuncIdx < It->NumFunctions; ++FuncIdx)
124           Операция — UFunction* (*FuncConstructor)(ETypeConstructPhase) = It->FunctionConstructors[FuncIdx]
125           Вызывает check(FuncConstructor)
126           Объявляет — UFunction* Func = FuncConstructor(ETypeConstructPhase::Outer);
127           Вызывает check(Func)
128           Записывает в Func->Next значение Class.Children
129           Записывает в Class.Children значение Func
130           Вызывает Class.AddFunctionToFunctionMap(Func, Func->GetFName())
136 Вызывает check(((-PropertiesStartOffset) % Class.MinAlignment) == 0)
138 Вызывает Class.SetPropertiesSize(Class.GetPropertiesSize() - PropertiesStartOffset)
139 Записывает в Class.PropertiesStartOffset значение PropertiesStartOffset
140 Записывает в Class.MinAlignment значение MemoryMinAlignment
```

<a id="sym-1248676"></a>

## UE::CoreUObject::Private::FPartialClass::LinkToClass

Source/Runtime/CoreUObject/Private/UObject/UObjectPartials.cpp, строка 145 · function

```
void UE::CoreUObject::Private::FPartialClass::LinkToClass(UClass & PartialClass)
```

AST · строки 145–167

```
148 Объявляет — FPartialClass* PrevPartial = nullptr;
149 Цикл — for (FPartialClass* It = PartialClass.Partials; It; It = It->NextPartial)
151   Если (Alignment < It->Alignment || (Alignment == It->Alignment && FCString::Strcmp(Name, It->Name) < 0))
153     Выходит из ближайшего цикла или switch — break;
155   Записывает в PrevPartial значение It
157 Если (!PrevPartial)
159   Записывает в NextPartial значение PartialClass.Partials
160   Записывает в PartialClass.Partials значение this
162 Иначе
164   Записывает в NextPartial значение PrevPartial->NextPartial
165   Записывает в PrevPartial->NextPartial значение this
```

<a id="sym-1248677"></a>

## UE::CoreUObject::Private::ConstructPartials

Source/Runtime/CoreUObject/Private/UObject/UObjectPartials.cpp, строка 171 · function

```
void UE::CoreUObject::Private::ConstructPartials(const UClass & Class,UObject * Obj)
```

AST · строки 171–182

```
173 Если (Class.HasAnyClassFlags(CLASS_Partial))
175   Вызывает ConstructPartials(*Class.GetSuperClass(), Obj)
176   Цикл — for (FPartialClass* It = Class.Partials; It; It = It->NextPartial)
178     Вызывает check(It->PartialOffset != MAX_int32)
179     Вызывает It->Constructor((uint8*)Obj + It->PartialOffset)
```

<a id="sym-1248678"></a>

## UE::CoreUObject::Private::BeginDestroyPartials

Source/Runtime/CoreUObject/Private/UObject/UObjectPartials.cpp, строка 184 · function

```
void UE::CoreUObject::Private::BeginDestroyPartials(const UClass & Class,UObject * Obj)
```

AST · строки 184–197

```
186 Если (Class.HasAnyClassFlags(CLASS_Partial))
188   Цикл — for (FPartialClass* It = Class.Partials; It; It = It->NextPartial)
190     Если (It->BeginDestroy)
192       Вызывает It->BeginDestroy((uint8*)Obj + It->PartialOffset)
195   Вызывает BeginDestroyPartials(*Class.GetSuperClass(), Obj)
```

<a id="sym-1248679"></a>

## UE::CoreUObject::Private::DestructPartials

Source/Runtime/CoreUObject/Private/UObject/UObjectPartials.cpp, строка 199 · function

```
void UE::CoreUObject::Private::DestructPartials(const UClass & Class,UObject * Obj)
```

AST · строки 199–209

```
201 Если (Class.HasAnyClassFlags(CLASS_Partial))
203   Цикл — for (FPartialClass* It = Class.Partials; It; It = It->NextPartial)
205     Вызывает It->Destructor((uint8*)Obj + It->PartialOffset)
207   Вызывает DestructPartials(*Class.GetSuperClass(), Obj)
```

<a id="sym-1248680"></a>

## UE::CoreUObject::Private::CallPartialsGetLifetimeReplicatedProps

Source/Runtime/CoreUObject/Private/UObject/UObjectPartials.cpp, строка 211 · function

```
void UE::CoreUObject::Private::CallPartialsGetLifetimeReplicatedProps(const UClass & Class,UObject * Obj,TArray<FLifetimeProperty> & OutLifetimeProps)
```

AST · строки 211–224

```
213 Если (Class.HasAnyClassFlags(CLASS_Partial))
215   Вызывает CallPartialsGetLifetimeReplicatedProps(*Class.GetSuperClass(), Obj, OutLifetimeProps)
216   Цикл — for (FPartialClass* It = Class.Partials; It; It = It->NextPartial)
218     Если (It->BeginDestroy)
220       Вызывает It->GetLifetimeReplicatedProps((uint8*)Obj + It->PartialOffset, OutLifetimeProps)
```

<a id="sym-1248681"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Private/UObject/UObjectPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUObjectBootstrap,Display,Display)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1248682"></a>

## UObjectProcessRegistrants

Source/Runtime/CoreUObject/Private/UObject/UObjectPrivate.h, строка 11 · prototype

```
void UObjectProcessRegistrants()
```

Комментарий исходника

```
Processes the first stage of compiled in UObjects i.e. creating them and adding them to the global array and hash
Does not do further initialization i.e. linking classes/structs/properties
```

<a id="sym-1248683"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogUObjectThreadContext)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1248684"></a>

## FUObjectThreadContext::FUObjectThreadContext

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 18 · function

```
FUObjectThreadContext, FUObjectThreadContext::FUObjectThreadContext()
```

AST · строки 18–28

```
19 Инициализирует — : IsRoutingPostLoad(false) , IsDeletingLinkers(false) , SyncLoadUsingAsyncLoaderCount(0) , IsInConstructor(0) , ConstructedObject(nullptr) , CurrentlyPostLoadedObjectByALT(nullptr) , AsyncPackage(nullptr) , AsyncPackageLoader(nullptr) , SerializeContext(new FUObjectSerializeContext())
28 Пустое тело функции.
```

<a id="sym-1248685"></a>

## FUObjectThreadContext::~FUObjectThreadContext

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 30 · function

```
FUObjectThreadContext::~FUObjectThreadContext()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1248686"></a>

## FUObjectThreadContext::ReportNull

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 34 · function

```
FObjectInitializer & FUObjectThreadContext::ReportNull()
```

Границы Ctags · строки 34–39

```
36 Объявляет — FObjectInitializer* ObjectInitializerPtr = TopInitializer();
37 Вызывает UE_CLOGF(!ObjectInitializerPtr, LogUObjectThreadContext, Fatal, "Tried to get the current ObjectInitializer, but none is set. Please use NewObject to construct new UObject-derived classes.")
38 Возвращает *ObjectInitializerPtr
```

<a id="sym-1248687"></a>

## FUObjectSerializeContext::FUObjectSerializeContext

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 41 · function

```
FUObjectSerializeContext::FUObjectSerializeContext()
```

AST · строки 41–63

```
42 Инициализирует — : RefCount(0) , ImportCount(0) , ForcedExportCount(0) , ObjBeginLoadCount(0) , SerializedObject(nullptr) , SerializedPackageLinker(nullptr) , SerializedImportIndex(0) , SerializedImportLinker(nullptr) , SerializedExportIndex(0) , SerializedExportLinker(nullptr) #if WITH_EDITORONLY_DATA , bTrackSerializedPropertyPath(false) , bTrackInitializedProperties(false) , bTrackSerializedProperties(false) , bTrackUnknownProperties(false) , bTrackUnknownEnumNames(false) , bImpersonateProperties(false) , bIsLoadingToPropertyBagObject(false) , bIsLoadingToUnknownPropertyTree(false)
62 Пустое тело функции.
```

<a id="sym-1248688"></a>

## FUObjectSerializeContext::~FUObjectSerializeContext

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 65 · function

```
FUObjectSerializeContext::~FUObjectSerializeContext()
```

AST · строки 65–68

```
67 Вызывает checkf(!HasLoadedObjects(), TEXT("FUObjectSerializeContext is being destroyed but it still has pending loaded objects in its ObjectsLoaded list."))
```

<a id="sym-1248689"></a>

## FUObjectSerializeContext::IncrementBeginLoadCount

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 70 · function

```
int32 FUObjectSerializeContext::IncrementBeginLoadCount()
```

AST · строки 70–73

```
72 Возвращает ++ObjBeginLoadCount
```

<a id="sym-1248690"></a>

## FUObjectSerializeContext::DecrementBeginLoadCount

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 74 · function

```
int32 FUObjectSerializeContext::DecrementBeginLoadCount()
```

AST · строки 74–78

```
76 Вызывает check(HasStartedLoading())
77 Возвращает --ObjBeginLoadCount
```

<a id="sym-1248691"></a>

## FUObjectSerializeContext::AddUniqueLoadedObjects

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 80 · function

```
void FUObjectSerializeContext::AddUniqueLoadedObjects(const TArray<UObject * > & InObjects)
```

AST · строки 80–87

```
82 Перебор — for (UObject* NewLoadedObject : InObjects)
84   Вызывает ObjectsLoaded.AddUnique(NewLoadedObject)
```

<a id="sym-1248692"></a>

## FUObjectSerializeContext::AddLoadedObject

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 89 · function

```
void FUObjectSerializeContext::AddLoadedObject(UObject * InObject)
```

Передаёт управление ObjectsLoaded.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает ObjectsLoaded.Add(InObject)
```

<a id="sym-1248693"></a>

## FUObjectSerializeContext::PRIVATE_PatchNewObjectIntoExport

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 94 · function

```
bool FUObjectSerializeContext::PRIVATE_PatchNewObjectIntoExport(UObject * OldObject,UObject * NewObject)
```

AST · строки 94–106

```
96 Объявляет — const int32 ObjLoadedIdx = ObjectsLoaded.Find(OldObject);
97 Если (ObjLoadedIdx != INDEX_NONE)
99   Записывает в ObjectsLoaded[ObjLoadedIdx] значение NewObject
100   Возвращает true
102 Иначе
104   Возвращает false
```

<a id="sym-1248694"></a>

## UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 111 · function

```
UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext(UObject * InObject,FArchive & InArchive)
```

Границы Ctags · строки 111–161

```
117 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
120 Записывает в SavedSerializedObject значение SerializeContext->SerializedObject
121 Ветка препроцессора — #if WITH_EDITORONLY_DATA
122   Записывает в SavedSerializedObjectScriptStartOffset значение SerializeContext->SerializedObjectScriptStartOffset
123   Записывает в SavedSerializedObjectScriptEndOffset значение SerializeContext->SerializedObjectScriptEndOffset
124   Записывает в bSavedTrackSerializedPropertyPath значение SerializeContext->bTrackSerializedPropertyPath
125   Записывает в bSavedTrackInitializedProperties значение SerializeContext->bTrackInitializedProperties
126   Записывает в bSavedTrackSerializedProperties значение SerializeContext->bTrackSerializedProperties
127   Записывает в bSavedTrackUnknownProperties значение SerializeContext->bTrackUnknownProperties
128   Записывает в bSavedTrackUnknownEnumNames значение SerializeContext->bTrackUnknownEnumNames
129   Записывает в bSavedImpersonateProperties значение SerializeContext->bImpersonateProperties
130   Записывает в SavedSerializedPropertyPath значение SerializeContext->SerializedPropertyPath
132   Записывает в SerializeContext->SerializedObjectScriptStartOffset значение -1
133   Записывает в SerializeContext->SerializedObjectScriptEndOffset значение -1
135   Записывает в SerializeContext->SerializedObject значение Object
137   Объявляет — const bool bIsLoading = Archive.IsLoading();
138   Объявляет — const bool bIsIDO = IsInstanceDataObject(Object);
141   Объявляет — const bool bSupportsIDO = !Archive.IsCooking() && IsInstanceDataObjectSupportEnabled(Object);
144   Объявляет — const bool bImpersonateOnSave = bSupportsIDO && UE::IsInstanceDataObjectImpersonationEnabledOnSave(InObject);
147   Записывает в bCreateInstanceDataObject значение bIsLoading && !bIsIDO && bSupportsIDO && !Object->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists)
150   Записывает в SerializeContext->bTrackSerializedPropertyPath значение bCreateInstanceDataObject
151   Записывает в SerializeContext->bTrackUnknownProperties значение bCreateInstanceDataObject
152   Записывает в SerializeContext->bTrackUnknownEnumNames значение bCreateInstanceDataObject
155   Записывает в SerializeContext->bTrackInitializedProperties значение bIsLoading && FInitializedPropertyValueState(Object).IsTracking()
156   Записывает в SerializeContext->bTrackSerializedProperties значение bIsLoading && FSerializedPropertyValueState(Object).IsTracking()
159   Записывает в SerializeContext->bImpersonateProperties значение bIsLoading ? bIsIDO : bImpersonateOnSave
```

<a id="sym-1248695"></a>

## UE::FScopedObjectSerializeContext::~FScopedObjectSerializeContext

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 163 · function

```
UE::FScopedObjectSerializeContext::~FScopedObjectSerializeContext()
```

AST · строки 163–187

```
165 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
167 Ветка препроцессора — #if WITH_EDITORONLY_DATA
168   Если (bCreateInstanceDataObject)
170     Вызывает CreateInstanceDataObject(Object, Archive, SerializeContext->SerializedObjectScriptStartOffset, SerializeContext->SerializedObjectScriptEndOffset)
175 Записывает в SerializeContext->SerializedObject значение SavedSerializedObject
176 Ветка препроцессора — #if WITH_EDITORONLY_DATA
177   Записывает в SerializeContext->SerializedObjectScriptStartOffset значение SavedSerializedObjectScriptStartOffset
178   Записывает в SerializeContext->SerializedObjectScriptEndOffset значение SavedSerializedObjectScriptEndOffset
179   Записывает в SerializeContext->bTrackSerializedPropertyPath значение bSavedTrackSerializedPropertyPath
180   Записывает в SerializeContext->bTrackInitializedProperties значение bSavedTrackInitializedProperties
181   Записывает в SerializeContext->bTrackSerializedProperties значение bSavedTrackSerializedProperties
182   Записывает в SerializeContext->bTrackUnknownProperties значение bSavedTrackUnknownProperties
183   Записывает в SerializeContext->bTrackUnknownEnumNames значение bSavedTrackUnknownEnumNames
184   Записывает в SerializeContext->bImpersonateProperties значение bSavedImpersonateProperties
185   Записывает в SerializeContext->SerializedPropertyPath значение SavedSerializedPropertyPath
```

<a id="sym-1248696"></a>

## UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext

Source/Runtime/CoreUObject/Private/UObject/UObjectThreadContext.cpp, строка 189 · function

```
UE::FScopedObjectSerializeContext::FScopedObjectSerializeContext(UObject * const InObject,FArchive & InArchive,const FPropertyPathName & PathBeingSerialized)
```

AST · строки 189–200

```
190 Инициализирует — : FScopedObjectSerializeContext(InObject, InArchive)
192 Ветка препроцессора — #if WITH_EDITORONLY_DATA
193   Объявляет — const bool bIsLoading = Archive.IsLoading();
194   Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
195   Записывает в SerializeContext->bTrackSerializedPropertyPath значение bIsLoading
196   Записывает в SerializeContext->bTrackUnknownProperties значение bIsLoading
197   Записывает в SerializeContext->bTrackUnknownEnumNames значение bIsLoading
198   Записывает в SerializeContext->SerializedPropertyPath значение PathBeingSerialized
```

<a id="sym-1248697"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogType)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1248698"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 10 · function

```
ENUM_CLASS_FLAGS(FPropertyValueIterator::EPropertyValueFlags)
```

Границы Ctags · строки 10–34

```
26 Объявляет — FPropertyValueStackEntry Entry(InStructValue);
27 Вызывает FillStructProperties(InStruct, Entry)
28 Если (Entry.ValueArray.Num() > 0)
30   Вызывает PropertyIteratorStack.Emplace(MoveTemp(Entry))
32   Цикл с условием — while (NextValue(InRecursionFlags))
32     Операция — ;
```

<a id="sym-1248699"></a>

## FPropertyValueIterator::GetPropertyValueFlags

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 36 · function

```
FPropertyValueIterator::EPropertyValueFlags FPropertyValueIterator::GetPropertyValueFlags(const FProperty * Property) const
```

AST · строки 36–53

```
38 Объявляет — EPropertyValueFlags Flags = EPropertyValueFlags::None;
39 Если (RecursionFlags == EPropertyValueIteratorFlags::FullRecursion)
41   Объявляет — uint64 CastFlags = Property->GetClass()->GetCastFlags();
42   Записывает в Flags значение EPropertyValueFlags( !!(CastFlags & CASTCLASS_FArrayProperty) * uint32(EPropertyValueFlags::IsArray) | !!(CastFlags & CASTCLASS_FMapProperty) * uint32(EPropertyValueFlags::IsMap) | !!(CastFlags & CASTCLASS_FSetProperty) * uint32(EPropertyValueFlags::IsSet) | !!(CastFlags & CASTCLASS_FStructProperty) * uint32(EPropertyValueFlags::IsStruct) | !!(CastFlags & CASTCLASS_FOptionalProperty) * uint32(EPropertyValueFlags::IsOptional))
48 Если (bMatchAll || Property->IsA(PropertyClass))
50   Обновляет Flags операцией |= с EPropertyValueFlags::IsMatch
52 Возвращает Flags
```

<a id="sym-1248700"></a>

## FPropertyValueIterator::FillStructProperties

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 55 · function

```
void FPropertyValueIterator::FillStructProperties(const UStruct * Struct,FPropertyValueStackEntry & Entry)
```

AST · строки 55–107

```
57 Если (Struct == TBaseStructure<FInstancedStruct>::Get())
59   Объявляет — const FInstancedStruct* InstancedStruct = reinterpret_cast<const FInstancedStruct*>(Entry.Owner);
60   Если (InstancedStruct->GetScriptStruct() && InstancedStruct->GetMemory())
62     Записывает в Entry.Owner значение InstancedStruct->GetMemory()
63     Записывает в Struct значение InstancedStruct->GetScriptStruct()
67 Объявляет — const void* Owner = Entry.Owner;
68 Объявляет — FPropertyValueStackEntry::FValueArrayType& ValueArray = Entry.ValueArray;
70 Объявляет — auto AddPropertyToValueArray = [this, Owner, &ValueArray](const FProperty* Property) { EPropertyValueFlags PropertyValueFlags = GetPropertyValueFlags(Property); if (PropertyValueFlags != EPropertyValueFlags::None) { int32 Num = Property->ArrayDim; ValueArray.Reserve(ValueArray.Num() + Num); for (int32 StaticIndex = 0; StaticIndex < Num; ++StaticIndex) { const void* PropertyValue = Property->ContainerPtrToValuePtr<void>(Owner, StaticIndex); ValueArray.Emplace(BasePairType(Property, PropertyValue), PropertyValueFlags); } } };
85 Если (PropertyClass->IsChildOf(FObjectPropertyBase::StaticClass()))
87   Объявляет — const bool bIncludeDeprecated = EnumHasAnyFlags((EFieldIterationFlags)DeprecatedPropertyFlags, EFieldIterationFlags::IncludeDeprecated);
90   Цикл — for (FProperty* RefProp = Struct->RefLink; RefProp; RefProp = RefProp->NextRef)
92     Если (!bIncludeDeprecated && RefProp->HasAnyPropertyFlags(CPF_Deprecated))
94       Переходит к следующей итерации — continue;
97     Вызывает AddPropertyToValueArray(RefProp)
100 Иначе
102   Цикл — for (TFieldIterator<FProperty> It(Struct, EFieldIteratorFlags::IncludeSuper, DeprecatedPropertyFlags, EFieldIteratorFlags::ExcludeInterfaces); It; ++It)
104     Вызывает AddPropertyToValueArray(*It)
```

<a id="sym-1248701"></a>

## FPropertyValueIterator::FillStructProperties::__anon49a0e79b0102

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 71 · function

```
FPropertyValueIterator::FillStructProperties::__anon49a0e79b0102(const FProperty* Property)
```

Лямбда AST · строки 71–83

```
70 Захват лямбды — [this, Owner, &ValueArray]
72 Объявляет — EPropertyValueFlags PropertyValueFlags = GetPropertyValueFlags(Property);
73 Если (PropertyValueFlags != EPropertyValueFlags::None)
75   Объявляет — int32 Num = Property->ArrayDim;
76   Вызывает ValueArray.Reserve(ValueArray.Num() + Num)
77   Цикл — for (int32 StaticIndex = 0; StaticIndex < Num; ++StaticIndex)
79     Объявляет — const void* PropertyValue = Property->ContainerPtrToValuePtr<void>(Owner, StaticIndex);
80     Вызывает ValueArray.Emplace(BasePairType(Property, PropertyValue), PropertyValueFlags)
```

<a id="sym-1248702"></a>

## FPropertyValueIterator::NextValue

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 109 · function

```
bool FPropertyValueIterator::NextValue(EPropertyValueIteratorFlags InRecursionFlags)
```

AST с фрагментами · строки 109–230

```
111 Вызывает check(PropertyIteratorStack.Num() > 0)
112 Объявляет — FPropertyValueStackEntry& Entry = PropertyIteratorStack.Last();
115 Если (Entry.NextValueIndex < Entry.ValueArray.Num())
117   Объявляет — const bool bIsPropertyMatchProcessed = Entry.ValueIndex == Entry.NextValueIndex;
118   Записывает в Entry.ValueIndex значение Entry.NextValueIndex
119   Записывает в Entry.NextValueIndex значение Entry.ValueIndex + 1
121   Объявляет — const FProperty* Property = Entry.ValueArray[Entry.ValueIndex].Key.Key;
122   Объявляет — const void* PropertyValue = Entry.ValueArray[Entry.ValueIndex].Key.Value;
123   Объявляет — const EPropertyValueFlags PropertyValueFlags = Entry.ValueArray[Entry.ValueIndex].Value;
124   Вызывает check(PropertyValueFlags != EPropertyValueFlags::None)
127   Если (!bIsPropertyMatchProcessed && EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags::IsMatch))
129     Если (EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags_ContainerMask))
132       Записывает в Entry.NextValueIndex значение Entry.ValueIndex
134     Возвращает false
138   Вызывает check(EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags_ContainerMask))
139   Если (InRecursionFlags == EPropertyValueIteratorFlags::FullRecursion)
141     Объявляет — FPropertyValueStackEntry NewEntry(PropertyValue);
143     Если (EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags::IsOptional))
145       Объявляет — const FOptionalProperty* OptionalProperty = CastFieldChecked<FOptionalProperty>(Property);
146       Объявляет — const FProperty* InnerProperty = OptionalProperty->GetValueProperty();
147       Объявляет — EPropertyValueFlags InnerFlags = GetPropertyValueFlags(InnerProperty);
148       Если (InnerFlags != EPropertyValueFlags::None)
150         Если (const void* InnerValue = OptionalProperty->GetValuePointerForReadIfSet(PropertyValue))
152           Вызывает NewEntry.ValueArray.Emplace(BasePairType(InnerProperty, InnerValue), InnerFlags)
156     Иначе
156       Если (EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags::IsArray))
158         Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Property);
159         Объявляет — const FProperty* InnerProperty = ArrayProperty->Inner;
160         Объявляет — EPropertyValueFlags InnerFlags = GetPropertyValueFlags(InnerProperty);
161         Если (InnerFlags != EPropertyValueFlags::None)
163           Объявляет — FScriptArrayHelper Helper(ArrayProperty, PropertyValue);
164           Объявляет — const int32 Num = Helper.Num();
165           Вызывает NewEntry.ValueArray.Reserve(Num)
166           Цикл — for (int32 DynamicIndex = 0; DynamicIndex < Num; ++DynamicIndex)
168             Вызывает NewEntry.ValueArray.Emplace( BasePairType(InnerProperty, Helper.GetRawPtr(DynamicIndex)), InnerFlags)
173       Иначе
173         Если (EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags::IsMap))
175           Объявляет — const FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(Property);
176           Объявляет — const FProperty* KeyProperty = MapProperty->KeyProp;
177           Объявляет — const FProperty* ValueProperty = MapProperty->ValueProp;
178           Объявляет — EPropertyValueFlags KeyFlags = GetPropertyValueFlags(KeyProperty);
179           Объявляет — EPropertyValueFlags ValueFlags = GetPropertyValueFlags(ValueProperty);
180           Если ((KeyFlags | ValueFlags) != EPropertyValueFlags::None)
182             Объявляет — FScriptMapHelper Helper(MapProperty, PropertyValue);
183             Цикл — for (FScriptMapHelper::FIterator It(Helper); It; ++It)
185               Если (KeyFlags != EPropertyValueFlags::None)
187                 Вызывает NewEntry.ValueArray.Emplace(BasePairType(KeyProperty, Helper.GetKeyPtr(It)), KeyFlags)
189               Если (ValueFlags != EPropertyValueFlags::None)
191                 Вызывает NewEntry.ValueArray.Emplace(BasePairType(ValueProperty, Helper.GetValuePtr(It)), ValueFlags)
196         Иначе
196           Если (EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags::IsSet))
198             Объявляет — const FSetProperty* SetProperty = CastFieldChecked<FSetProperty>(Property);
199             Объявляет — const FProperty* InnerProperty = SetProperty->ElementProp;
200             Объявляет — EPropertyValueFlags InnerFlags = GetPropertyValueFlags(InnerProperty);
201             Если (InnerFlags != EPropertyValueFlags::None)
203               Объявляет — FScriptSetHelper Helper(SetProperty, PropertyValue);
204               Цикл — for (FScriptSetHelper::FIterator It(Helper); It; ++It)
206                 Вызывает NewEntry.ValueArray.Emplace(BasePairType(InnerProperty, Helper.GetElementPtr(It)), InnerFlags)
210           Иначе
210             Если (EnumHasAnyFlags(PropertyValueFlags, EPropertyValueFlags::IsStruct))
212               Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
213               Вызывает FillStructProperties(StructProperty->Struct, NewEntry)
215     Если (NewEntry.ValueArray.Num() > 0)
217       Вызывает PropertyIteratorStack.Emplace(MoveTemp(NewEntry))
218       Возвращает true
223 Если (Entry.NextValueIndex == Entry.ValueArray.Num())
225   Вызывает PropertyIteratorStack.Pop()
229 Возвращает PropertyIteratorStack.Num() > 0
```

<a id="sym-1248703"></a>

## FPropertyValueIterator::IterateToNext

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 232 · function

```
void FPropertyValueIterator::IterateToNext()
```

AST · строки 232–246

```
234 Если (bSkipRecursionOnce)
236   Записывает в bSkipRecursionOnce значение false
238   Если (!NextValue(EPropertyValueIteratorFlags::NoRecursion))
240     Завершает вызов без значения
244 Объявляет — EPropertyValueIteratorFlags LocalRecursionFlags = RecursionFlags;
245 Цикл с условием — while (NextValue(LocalRecursionFlags))
245   Операция — ;
```

<a id="sym-1248704"></a>

## FPropertyValueIterator::GetPropertyChain

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 248 · function

```
void FPropertyValueIterator::GetPropertyChain(TArray<const FProperty * > & PropertyChain) const
```

AST · строки 248–260

```
250 Вызывает PropertyChain.Reserve(PropertyIteratorStack.Num())
252 Цикл — for (int32 StackIndex = PropertyIteratorStack.Num() - 1; StackIndex >= 0; StackIndex--)
254   Объявляет — const FPropertyValueStackEntry& Entry = PropertyIteratorStack[StackIndex];
257   Объявляет — const FProperty* Property = Entry.ValueArray[Entry.ValueIndex].Key.Key;
258   Вызывает PropertyChain.Add(Property)
```

<a id="sym-1248705"></a>

## FPropertyValueIterator::GetPropertyPathDebugString

Source/Runtime/CoreUObject/Private/UObject/UnrealType.cpp, строка 262 · function

```
FString FPropertyValueIterator::GetPropertyPathDebugString() const
```

AST · строки 262–324

```
264 Объявляет — TStringBuilder<FName::StringBufferSize> PropertyPath;
265 Цикл — for (int32 StackIndex = 0; StackIndex < PropertyIteratorStack.Num(); StackIndex++)
267   Объявляет — const FPropertyValueStackEntry& Entry = PropertyIteratorStack[StackIndex];
270   Объявляет — const BasePairType& PropertyAndValue = Entry.ValueArray[Entry.ValueIndex].Key;
271   Объявляет — const FProperty* Property = PropertyAndValue.Key;
272   Объявляет — const void* ValuePtr = PropertyAndValue.Value;
274   Вызывает PropertyPath.Append(Property->GetAuthoredName())
276   Объявляет — int32 NextStackIndex = StackIndex + 1;
278   Если (NextStackIndex < PropertyIteratorStack.Num())
280     Если (CastField<FOptionalProperty>(Property))
282       Вызывает PropertyPath.Append(TEXT("?"))
283       Операция — StackIndex++
285     Иначе
285       Если (CastField<FArrayProperty>(Property))
287         Объявляет — const FPropertyValueStackEntry& NextEntry = PropertyIteratorStack[StackIndex+1];
289         Вызывает PropertyPath.Append(TEXT("["))
290         Вызывает PropertyPath.Appendf(TEXT("%d"), NextEntry.ValueIndex)
291         Вызывает PropertyPath.Append(TEXT("]"))
293         Операция — StackIndex++
295       Иначе
295         Если (CastField<FSetProperty>(Property))
299         Иначе
299           Если (CastField<FMapProperty>(Property))
301             Объявляет — const FPropertyValueStackEntry& NextEntry = PropertyIteratorStack[StackIndex+1];
303             Объявляет — const FProperty* NextProperty = NextEntry.GetPropertyValue().Key;
304             Объявляет — const void* NextValuePtr = NextEntry.GetPropertyValue().Value;
306             Объявляет — FString KeyStr;
307             Вызывает NextProperty->ExportText_Direct(KeyStr, NextValuePtr, nullptr, nullptr, PPF_None)
309             Вызывает PropertyPath.Append(TEXT("["))
310             Вызывает PropertyPath.Append(KeyStr)
311             Вызывает PropertyPath.Append(TEXT("]"))
314     Записывает в NextStackIndex значение StackIndex + 1
316     Если (NextStackIndex < PropertyIteratorStack.Num())
318       Вызывает PropertyPath.Append(TEXT("."))
323 Возвращает PropertyPath.ToString()
```

<a id="sym-1248706"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 16 · function

```
IMPLEMENT_FIELD(FVerseClassProperty)
```

Границы Ctags · строки 16–21

```
20 Пустое тело функции.
```

<a id="sym-1248707"></a>

## FVerseClassProperty::FVerseClassProperty

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 23 · function

```
FVerseClassProperty::FVerseClassProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseClassPropertyParams & Prop)
```

AST · строки 23–28

```
24 Инициализирует — : Super{InOwner, (const UECodeGen_Private::FClassPropertyParams&)Prop} , bRequiresConcrete{Prop.bRequiresConcrete} , bRequiresCastable{Prop.bRequiresCastable}
27 Пустое тело функции.
```

<a id="sym-1248708"></a>

## FVerseClassProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 30 · function

```
void FVerseClassProperty::Serialize(FArchive & Ar)
```

AST · строки 30–35

```
32 Вызывает Super::Serialize(Ar)
33 Операция — Ar << bRequiresConcrete
34 Операция — Ar << bRequiresCastable
```

<a id="sym-1248709"></a>

## FVerseClassProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 37 · function

```
const TCHAR * FVerseClassProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 37–66

```
39 Объявляет — const TCHAR* Result = Super::ImportText_Internal(Buffer, ContainerOrPropertyPtr, PropertyPointerType, Parent, PortFlags, ErrorText);
41 Если (Result)
43   Объявляет — void* Data = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
44   Объявляет — UObject* AssignedVersePropertyObject = GetObjectPropertyValue(Data);
45   Объявляет — UClass* AssignedVersePropertyClass = Cast<UClass>(AssignedVersePropertyObject);
47   Если ((bRequiresConcrete && !StaticIsClassConcrete(AssignedVersePropertyClass)) || (bRequiresCastable && !StaticIsClassCastable(AssignedVersePropertyClass)))
50     Вызывает ErrorText->Logf(TEXT("Invalid object '%s' specified for property '%s'"), *GetNameSafe(AssignedVersePropertyObject), *GetName())
51     Объявляет — UObject* NullObj = nullptr;
53     Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
55       Вызывает SetValue_InContainer(ContainerOrPropertyPtr, NullObj)
57     Иначе
59       Вызывает SetObjectPropertyValue(PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), NullObj)
61     Записывает в Result значение nullptr
65 Возвращает Result
```

<a id="sym-1248710"></a>

## FVerseClassProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 68 · function

```
FString FVerseClassProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 68–77

```
70 Если (PropertyFlags & CPF_TObjectPtr)
72   Записывает в ExtendedTypeText значение FString::Printf(TEXT("TObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
73   Возвращает TEXT("OBJECTPTR")
75 Записывает в ExtendedTypeText значение TEXT("UVerseClass")
76 Возвращает TEXT("OBJECT")
```

<a id="sym-1248711"></a>

## FVerseClassProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 79 · function

```
void FVerseClassProperty::PostDuplicate(const FField & InField)
```

AST · строки 79–86

```
81 Объявляет — const FVerseClassProperty* Other = static_cast<const FVerseClassProperty*>(&InField);
82 Записывает в bRequiresCastable значение Other->bRequiresCastable
83 Записывает в bRequiresConcrete значение Other->bRequiresConcrete
85 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1248712"></a>

## FVerseClassProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 88 · function

```
bool FVerseClassProperty::SameType(const FProperty * Other) const
```

AST · строки 88–93

```
90 Возвращает Super::SameType(Other) && (bRequiresConcrete == static_cast<const FVerseClassProperty*>(Other)->bRequiresConcrete) && (bRequiresCastable == static_cast<const FVerseClassProperty*>(Other)->bRequiresCastable)
```

<a id="sym-1248713"></a>

## FVerseClassProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 96 · function

```
void FVerseClassProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 96–104

```
98 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
100 Объявляет — uint8_t RequiresConcrete = bRequiresConcrete;
101 Вызывает Builder.Update(&RequiresConcrete, 1)
102 Объявляет — uint8_t RequiresCastable = bRequiresCastable;
103 Вызывает Builder.Update(&RequiresCastable, 1)
```

<a id="sym-1248714"></a>

## FVerseClassProperty::GetVerseClass

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 107 · function

```
const UVerseClass * FVerseClassProperty::GetVerseClass(const UClass * Class)
```

AST · строки 107–121

```
109 Если (Class)
111   Перебор — for (const UStruct* TestStruct : Class->GetSuperStructIterator())
113     Если (const UVerseClass* VerseClass = Cast<UVerseClass>(TestStruct))
115       Возвращает VerseClass
120 Возвращает nullptr
```

<a id="sym-1248715"></a>

## FVerseClassProperty::StaticIsClassConcrete

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 123 · function

```
bool FVerseClassProperty::StaticIsClassConcrete(const UClass * Class)
```

AST · строки 123–130

```
125 Если (const UVerseClass* VerseClass = GetVerseClass(Class))
127   Возвращает VerseClass->IsConcrete()
129 Возвращает false
```

<a id="sym-1248716"></a>

## FVerseClassProperty::StaticIsClassCastable

Source/Runtime/CoreUObject/Private/UObject/VerseClassProperty.cpp, строка 132 · function

```
bool FVerseClassProperty::StaticIsClassCastable(const UClass * Class)
```

AST · строки 132–139

```
134 Если (const UVerseClass* VerseClass = GetVerseClass(Class))
136   Возвращает VerseClass->IsExplicitlyCastable()
138 Возвращает false
```

<a id="sym-1248717"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 7 · function

```
IMPLEMENT_FIELD(FVerseStringProperty)
```

Границы Ctags · строки 7–13

```
11 Операция — delete Inner
12 Записывает в Inner значение nullptr
```

<a id="sym-1248718"></a>

## FVerseStringProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 15 · function

```
uint32 FVerseStringProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 15–18

```
17 Возвращает GetTypeHash(*(const Verse::FNativeString*)Src)
```

<a id="sym-1248719"></a>

## FVerseStringProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 20 · function

```
FField * FVerseStringProperty::GetInnerFieldByName(const FName & InName)
```

AST · строки 20–27

```
22 Если (Inner && Inner->GetFName() == InName)
24   Возвращает Inner
26 Возвращает nullptr
```

<a id="sym-1248720"></a>

## FVerseStringProperty::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 29 · function

```
void FVerseStringProperty::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 29–36

```
31 Если (Inner)
33   Вызывает OutFields.Add(Inner)
34   Вызывает Inner->GetInnerFields(OutFields)
```

<a id="sym-1248721"></a>

## FVerseStringProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 38 · function

```
void FVerseStringProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 38–64

```
40 Объявляет — Verse::FNativeString VerseString;
41 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
43   Вызывает GetValue_InContainer(PropertyValueOrContainer, &VerseString)
45 Иначе
47   Записывает в VerseString значение *(Verse::FNativeString*)PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType)
50 Объявляет — FString StringValue = FString(VerseString);
52 Если (!(PortFlags & PPF_Delimited))
54   Обновляет ValueStr операцией += с StringValue
56 Иначе
56   Если (StringValue.Len() > 0)
58     Обновляет ValueStr операцией += с FString::Printf(TEXT("\"%s\""), *(StringValue.ReplaceCharWithEscapedChar()))
60   Иначе
62     Обновляет ValueStr операцией += с TEXT("\"\"")
```

<a id="sym-1248722"></a>

## FVerseStringProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 66 · function

```
const TCHAR * FVerseStringProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 66–107

```
68 Объявляет — FString ImportedText;
69 Если (!(PortFlags & PPF_Delimited))
71   Записывает в ImportedText значение Buffer
74   Обновляет Buffer операцией += с FCString::Strlen(Buffer)
76 Иначе
79   Если (*Buffer != TCHAR('"'))
81     Вызывает ErrorText->Logf(TEXT("Missing opening '\"' in string property value: %s"), Buffer)
82     Возвращает NULL
84   Объявляет — const TCHAR* Start = Buffer;
85   Объявляет — FString Temp;
86   Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, Temp)
87   Если (Buffer == NULL)
89     Возвращает NULL
91   Если (Buffer > Start && Buffer[-1] != TCHAR('"'))
93     Вызывает ErrorText->Logf(TEXT("Missing terminating '\"' in string property value: %s"), Start)
94     Возвращает NULL
96   Записывает в ImportedText значение MoveTemp(Temp)
98 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
100   Вызывает SetValue_InContainer(ContainerOrPropertyPtr, Verse::FNativeString(ImportedText))
102 Иначе
104   Записывает в *(Verse::FNativeString*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType) значение Verse::FNativeString(MoveTemp(ImportedText))
106 Возвращает Buffer
```

<a id="sym-1248723"></a>

## FVerseStringProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 109 · function

```
void FVerseStringProperty::Serialize(FArchive & Ar)
```

AST · строки 109–115

```
111 Вызывает Super::Serialize(Ar)
113 Вызывает SerializeSingleField(Ar, Inner, this)
114 Вызывает checkSlow(Inner)
```

<a id="sym-1248724"></a>

## FVerseStringProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 117 · function

```
void FVerseStringProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 117–124

```
119 Вызывает Super::AddReferencedObjects(Collector)
120 Если (Inner)
122   Вызывает Inner->AddReferencedObjects(Collector)
```

<a id="sym-1248725"></a>

## FVerseStringProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 126 · function

```
void FVerseStringProperty::PostDuplicate(const FField & InField)
```

AST · строки 126–131

```
128 Объявляет — const FVerseStringProperty* Source = CastFieldChecked<FVerseStringProperty>(&InField);
129 Записывает в Inner значение CastFieldChecked<FProperty>(FField::Duplicate(Source->Inner, this))
130 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1248726"></a>

## FVerseStringProperty::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 133 · function

```
void FVerseStringProperty::AddCppProperty(FProperty * Property)
```

AST · строки 133–138

```
135 Вызывает check(Property)
136 Вызывает check(!Inner)
137 Записывает в Inner значение Property
```

<a id="sym-1248727"></a>

## FVerseStringProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 140 · function

```
bool FVerseStringProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 140–149

```
142 Если (!Super::LoadTypeName(Type, Tag))
144   Возвращает false
147 Записывает в Inner значение new FByteProperty(this, GetFName())
148 Возвращает true
```

<a id="sym-1248728"></a>

## FVerseStringProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/VerseStringProperty.cpp, строка 151 · function

```
void FVerseStringProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST · строки 151–155

```
153 Вызывает Super::SaveTypeName(Type)
154 Вызывает check(!Inner || Inner->IsA<FByteProperty>())
```

<a id="sym-1248729"></a>

## FVCellProperty::FVCellProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 33 · function

```
FVCellProperty::FVCellProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 33–36

```
34 Инициализирует — : Super(InOwner, InName)
35 Пустое тело функции.
```

<a id="sym-1248730"></a>

## FVCellProperty::FVCellProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 38 · function

```
FVCellProperty::FVCellProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseCellValuePropertyParams & Prop)
```

AST · строки 38–41

```
39 Инициализирует — : Super(InOwner, reinterpret_cast<const UECodeGen_Private::FPropertyParamsBaseWithOffset&>(Prop))
40 Пустое тело функции.
```

<a id="sym-1248731"></a>

## FVValueProperty::FVValueProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 43 · function

```
FVValueProperty::FVValueProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 43–46

```
44 Инициализирует — : Super(InOwner, InName)
45 Пустое тело функции.
```

<a id="sym-1248732"></a>

## FVValueProperty::FVValueProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 48 · function

```
FVValueProperty::FVValueProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseValuePropertyParams & Prop)
```

AST · строки 48–51

```
49 Инициализирует — : Super(InOwner, reinterpret_cast<const UECodeGen_Private::FPropertyParamsBaseWithOffset&>(Prop))
50 Пустое тело функции.
```

<a id="sym-1248733"></a>

## FVRestValueProperty::FVRestValueProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 53 · function

```
FVRestValueProperty::FVRestValueProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 53–56

```
54 Инициализирует — : Super(InOwner, InName)
55 Пустое тело функции.
```

<a id="sym-1248734"></a>

## FVRestValueProperty::FVRestValueProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 58 · function

```
FVRestValueProperty::FVRestValueProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseValuePropertyParams & Prop)
```

AST · строки 58–61

```
59 Инициализирует — : Super(InOwner, reinterpret_cast<const UECodeGen_Private::FPropertyParamsBaseWithOffset&>(Prop))
60 Пустое тело функции.
```

<a id="sym-1248735"></a>

## FVRestValueProperty::~FVRestValueProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 63 · function

```
FVRestValueProperty::~FVRestValueProperty()
```

AST · строки 63–70

```
65 Если (LegacyProperty)
67   Операция — delete LegacyProperty
68   Записывает в LegacyProperty значение nullptr
```

<a id="sym-1248736"></a>

## FVRestValueProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 72 · function

```
void FVRestValueProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedVerseValue с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Collector.AddReferencedVerseValue(Type)
```

<a id="sym-1248737"></a>

## FVRestValueProperty::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 77 · function

```
void FVRestValueProperty::AddCppProperty(FProperty * Property)
```

AST · строки 77–85

```
79 Вызывает check(Property)
80 Вызывает check(!LegacyProperty)
81 Записывает в LegacyProperty значение Property
82 Ветка препроцессора — #if WITH_EDITORONLY_DATA
83   Записывает в bNativeRepresentation значение false
```

<a id="sym-1248738"></a>

## FVRestValueProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 87 · function

```
FField * FVRestValueProperty::GetInnerFieldByName(const FName & InName)
```

AST · строки 87–94

```
89 Если (LegacyProperty && LegacyProperty->GetFName() == InName)
91   Возвращает LegacyProperty
93 Возвращает nullptr
```

<a id="sym-1248739"></a>

## FVRestValueProperty::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 96 · function

```
void FVRestValueProperty::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 96–103

```
98 Если (LegacyProperty)
100   Вызывает OutFields.Add(LegacyProperty)
101   Вызывает LegacyProperty->GetInnerFields(OutFields)
```

<a id="sym-1248740"></a>

## FVRestValueProperty::GetOrCreateLegacyProperty

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 105 · function

```
FProperty * FVRestValueProperty::GetOrCreateLegacyProperty(Verse::FAllocationContext Context)
```

AST с фрагментами · строки 105–119

```
107 Если (LegacyProperty == nullptr)
109   Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { Verse::IEngineEnvironment* Environment = Verse::VerseVM::GetEngineEnvironment(); LegacyProperty = Environment->CreateLegacyProperty(Context, this); FArchive Ar; LegacyProperty->Link(Ar); })
118 Возвращает LegacyProperty
```

<a id="sym-1248741"></a>

## FVRestValueProperty::AllocateAndInitializeLegacyValue

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 130 · function

```
void * FVRestValueProperty::AllocateAndInitializeLegacyValue(Verse::FAllocationContext Context)
```

AST · строки 130–151

```
132 Вызывает GetOrCreateLegacyProperty(Context)
133 Вызывает V_DIE_UNLESS(LegacyProperty)
135 Объявляет — void* Data = LegacyProperty->AllocateAndInitializeValue();
136 Если (FStructProperty* StructProperty = CastField<FStructProperty>(LegacyProperty))
138   Цикл — for (TFieldIterator<FVRestValueProperty> It(StructProperty->Struct); It; ++It)
140     Объявляет — void* InnerData = It->AllocateAndInitializeLegacyValue(Context);
141     Объявляет — Verse::VValue Value = Verse::VNativeRef::Peek(Context, InnerData, It->LegacyProperty);
142     Вызывает It->LegacyProperty->DestroyAndFreeValue(InnerData)
147     Вызывает It->GetPropertyValuePtr_InContainer(Data)->Set(Context, Value)
150 Возвращает Data
```

<a id="sym-1248742"></a>

## FVRestValueProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 153 · function

```
void FVRestValueProperty::PostDuplicate(const FField & InField)
```

AST · строки 153–166

```
155 Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
156 Объявляет — const FVRestValueProperty& Source = static_cast<const FVRestValueProperty&>(InField);
157 Вызывает Type.Set(Context, Source.Type.Get())
158 Если (Source.LegacyProperty)
160   Записывает в LegacyProperty значение CastFieldChecked<FProperty>(FField::Duplicate(Source.LegacyProperty, this))
162 Ветка препроцессора — #if WITH_EDITORONLY_DATA
163   Записывает в bNativeRepresentation значение Source.bNativeRepresentation
165 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1248743"></a>

## __anon776967190111::VisitValue

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 170 · function

```
AUTORTFM_DISABLE EPropertyVisitorControlFlow __anon776967190111::VisitValue(Verse::FAllocationContext Context,bool bTransactional,const FPropertyVisitorContext & VisitorContext,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc,Verse::VValue Value)
```

AST с фрагментами · строки 170–272

```
172 Объявляет — EPropertyVisitorControlFlow RetVal = EPropertyVisitorControlFlow::StepInto;
174 Если (UObject* Object = Value.ExtractUObject())
176   Объявляет — auto VisitObject = [&] AUTORTFM_ENABLE { FPropertyVisitorContext SubContext = VisitorContext.VisitPropertyData(Object); RetVal = Object->GetClass()->Visit(SubContext, InFunc); };
180   Если (bTransactional)
182     Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close(VisitObject);
183     Если (Status != AutoRTFM::ETransactionStatus::Executing)
185       Возвращает EPropertyVisitorControlFlow::Stop
188   Иначе
190     Вызывает VisitObject()
193 Иначе
193   Если (Verse::VNativeStruct* NativeStruct = Value.DynamicCast<Verse::VNativeStruct>())
195     Объявляет — UScriptStruct* ScriptStruct = Verse::VNativeStruct::GetUScriptStruct(*NativeStruct->GetEmergentType());
196     Объявляет — void* PropertyData = NativeStruct->GetStruct();
197     Объявляет — auto VisitStruct = [&] AUTORTFM_ENABLE { FPropertyVisitorContext SubContext = VisitorContext.VisitPropertyData(PropertyData); RetVal = ScriptStruct->Visit(SubContext, InFunc); };
201     Если (bTransactional)
203       Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close(VisitStruct);
204       Если (Status != AutoRTFM::ETransactionStatus::Executing)
206         Возвращает EPropertyVisitorControlFlow::Stop
209     Иначе
211       Вызывает VisitStruct()
214   Иначе
214     Если (Verse::VValueObject* Struct = Value.DynamicCast<Verse::VValueObject>(); Struct && Struct->IsStruct())
216       Объявляет — Verse::VEmergentType& EmergentType = *Struct->GetEmergentType();
217       Цикл — for (auto It = EmergentType.Shape->CreateFieldsIterator(); It; ++It)
219         Объявляет — Verse::FOpResult LoadResult = Struct->LoadField(Context, *It->Key);
220         Вызывает V_DIE_UNLESS(LoadResult.IsReturn())
221         Записывает в RetVal значение VisitValue(Context, bTransactional, VisitorContext, InFunc, LoadResult.Value)
222         Если (RetVal == EPropertyVisitorControlFlow::Stop)
224           Возвращает EPropertyVisitorControlFlow::Stop
228     Иначе
228       Если (Verse::VArrayBase* Array = Value.DynamicCast<Verse::VArrayBase>())
231         Если (Array->GetArrayType() != Verse::EArrayType::VValue)
233           Возвращает RetVal
236         Объявляет — uint32 ArrayNum = Array->Num();
237         Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
239           Записывает в RetVal значение VisitValue(Context, bTransactional, VisitorContext, InFunc, Array->GetValue(Index))
240           Если (RetVal == EPropertyVisitorControlFlow::Stop)
242             Возвращает EPropertyVisitorControlFlow::Stop
246       Иначе
246         Если (Verse::VMapBase* Map = Value.DynamicCast<Verse::VMapBase>())
248           Перебор — for (TPair<Verse::VValue, Verse::VValue> Pair : *Map)
250             Записывает в RetVal значение VisitValue(Context, bTransactional, VisitorContext, InFunc, Pair.Key)
251             Если (RetVal == EPropertyVisitorControlFlow::Stop)
253               Возвращает EPropertyVisitorControlFlow::Stop
256             Записывает в RetVal значение VisitValue(Context, bTransactional, VisitorContext, InFunc, Pair.Value)
257             Если (RetVal == EPropertyVisitorControlFlow::Stop)
259               Возвращает EPropertyVisitorControlFlow::Stop
263         Иначе
263           Если (Verse::VOption* Option = Value.DynamicCast<Verse::VOption>())
265             Записывает в RetVal значение VisitValue(Context, bTransactional, VisitorContext, InFunc, Option->GetValue())
267           Иначе
267             Если (Verse::VFunction* Function = Value.DynamicCast<Verse::VFunction>())
269               Записывает в RetVal значение VisitValue(Context, bTransactional, VisitorContext, InFunc, Function->Self.Get())
271 Возвращает RetVal
```

<a id="sym-1248744"></a>

## FVRestValueProperty::VisitProperties

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 275 · function

```
void FVRestValueProperty::VisitProperties(const FPropertyVisitorContext & VisitorContext,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST с фрагментами · строки 275–290

```
277 Объявляет — const bool bTransactional = AutoRTFM::IsClosed();
278 Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { Verse::FAllocationContext Context = Verse::FAllocationContextPromise{}; Verse::VRestValue& Slot = TTypeFundamentals::GetPropertyValuePtr(VisitorContext.Data.PropertyData)[0]; Verse::VValue Value = Slot.Get(Context); if (Verse::VRef* Ref = Value.DynamicCast<Verse::VRef>()) { Value = Ref->Get(Context); } VisitValue(Context, bTransactional, VisitorContext, InFunc, Value); })
```

<a id="sym-1248745"></a>

## FVRestValueProperty::ConvertToVValueLegacy

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 294 · function

```
Verse::VValue FVRestValueProperty::ConvertToVValueLegacy(Verse::FAllocationContext Context,const void * Container,FProperty * Property)
```

AST · строки 294–316

```
296 Если (FVerseDynamicProperty* DynamicProperty = CastField<FVerseDynamicProperty>(Property))
298   Объявляет — const UE::FDynamicallyTypedValue* LegacyValue = DynamicProperty->ContainerPtrToValuePtr<UE::FDynamicallyTypedValue>(Container);
299   Возвращает LegacyValue->ToVValue(Context)
306 Если (FObjectProperty* TypeProperty = CastField<FObjectProperty>(Property))
308   Если (UObject* Object = TypeProperty->GetObjectPtrPropertyValue_InContainer(Container))
310     Объявляет — Verse::FNativeType NativeType(CastChecked<UStruct>(Object));
311     Возвращает *NativeType.Type
315 Возвращает Verse::VValue()
```

<a id="sym-1248746"></a>

## FVRestValueProperty::ConvertFromVValueLegacy

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 318 · function

```
bool FVRestValueProperty::ConvertFromVValueLegacy(Verse::FAllocationContext Context,void * Container,FProperty * Property,Verse::VValue Value)
```

AST · строки 318–337

```
320 Если (FVerseDynamicProperty* DynamicProperty = CastField<FVerseDynamicProperty>(Property))
323   Возвращает true
326 Если (FObjectProperty* TypeProperty = CastField<FObjectProperty>(Property))
329   Если (Verse::VClass* Class = Value.DynamicCast<Verse::VClass>())
331     Вызывает TypeProperty->SetObjectPropertyValue_InContainer(Container, Class->GetUETypeChecked<UObject>())
333   Возвращает true
336 Возвращает false
```

<a id="sym-1248747"></a>

## SerializeWithConversion

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 339 · function

```
EConvertFromTypeResult SerializeWithConversion(FProperty * Property,const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * DefaultsData)
```

AST · строки 339–369

```
341 Объявляет — EConvertFromTypeResult Result = Property->ConvertFromType(Tag, Slot, Data, DefaultsStruct, (uint8*)DefaultsData);
342 Выбор ветви — switch (Result)
344   Ветка EConvertFromTypeResult::UseSerializeItem
345     Если (FName PropID = Property->GetID(); Tag.Type != PropID)
347       Вызывает UE_LOGF(LogClass, Warning, "Type mismatch in %ls of %ls - Previous (%ls) Current(%ls) in package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<32>(Property->GetOwnerClass()->GetFName()), *WriteToString<32>(Tag.Type), *WriteToString<32>(PropID), *Slot.GetUnderlyingArchive().GetArchiveName())
351       Возвращает EConvertFromTypeResult::CannotConvert
353     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
355       Вызывает BoolProperty->SetPropertyValue(Data, Tag.BoolVal != 0)
357     Иначе
359       Вызывает Property->SerializeItem(Slot, Data, DefaultsData)
361     Возвращает EConvertFromTypeResult::Serialized
363   Ветка EConvertFromTypeResult::Serialized
364   Ветка EConvertFromTypeResult::CannotConvert
365   Ветка EConvertFromTypeResult::Converted
366     Возвращает Result
368 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1248748"></a>

## FVRestValueProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 371 · function

```
EConvertFromTypeResult FVRestValueProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 371–462

```
373 Если (Tag.Type == GetID())
375   Возвращает EConvertFromTypeResult::UseSerializeItem
378 Вызывает AutoRTFM::UnreachableIfTransactional()
380 Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
383 Если (!GetOrCreateLegacyProperty(Context))
385   Возвращает EConvertFromTypeResult::CannotConvert
388 Объявляет — void* DeserializedData = AllocateAndInitializeLegacyValue(Context);
393 Объявляет — Verse::VRestValue& RestValue = *GetPropertyValuePtr_InContainer(Data, Tag.ArrayIndex);
394 Если (!RestValue.IsUninitialized())
396   Объявляет — Verse::VValue Value = RestValue.Get(Context);
397   Если (Verse::VRef* Ref = Value.DynamicCast<Verse::VRef>())
399     Записывает в Value значение Ref->Get(Context)
402   Объявляет — Verse::FOpResult Result = Verse::VNativeRef::Set<Verse::EWriteMode::NonTransactional>(Context, nullptr, DeserializedData, LegacyProperty, Value);
403   Вызывает V_DIE_UNLESS(Result.IsReturn())
407 Объявляет — EConvertFromTypeResult SerializeResult;
408 Если (Defaults)
410   Объявляет — void* DefaultsData = AllocateAndInitializeLegacyValue(Context);
412   Объявляет — Verse::VRestValue& DefaultRestValue = *GetPropertyValuePtr_InContainer(const_cast<uint8*>(Defaults), Tag.ArrayIndex);
413   Если (!DefaultRestValue.IsUninitialized())
415     Объявляет — Verse::VValue Value = DefaultRestValue.Get(Context);
416     Если (Verse::VRef* Ref = Value.DynamicCast<Verse::VRef>())
418       Записывает в Value значение Ref->Get(Context)
421     Объявляет — Verse::FOpResult Result = Verse::VNativeRef::Set<Verse::EWriteMode::NonTransactional>(Context, nullptr, DefaultsData, LegacyProperty, Value);
422     Вызывает V_DIE_UNLESS(Result.IsReturn())
425   Объявляет — FSerializedPropertyScope SerializedProperty(Slot.GetUnderlyingArchive(), this);
426   Записывает в SerializeResult значение SerializeWithConversion(LegacyProperty, Tag, Slot, (uint8*)DeserializedData, DefaultsStruct, (uint8*)DefaultsData)
428   Вызывает LegacyProperty->DestroyAndFreeValue(DefaultsData)
430 Иначе
432   Объявляет — FSerializedPropertyScope SerializedProperty(Slot.GetUnderlyingArchive(), this);
433   Записывает в SerializeResult значение SerializeWithConversion(LegacyProperty, Tag, Slot, (uint8*)DeserializedData, DefaultsStruct, nullptr)
437 Объявляет — Verse::VValue Result = Verse::VNativeRef::Peek(Context, DeserializedData, LegacyProperty);
440 Вызывает LegacyProperty->DestroyAndFreeValue(DeserializedData)
442 Если (!Result)
444   Вызывает UE_LOGF(LogProperty, Warning, "Invalid value for %ls", *GetFullName())
445   Возвращает EConvertFromTypeResult::CannotConvert
449 Если (!bNativeRepresentation && Type.Follow().IsCellOfType<Verse::VPointerType>())
451   Объявляет — Verse::VValue MeltedValue = Verse::VValue::Melt(Context, Result);
452   Объявляет — Verse::VRef& NewRef = Verse::VRef::New(Context, {});
453   Вызывает NewRef.SetNonTransactionally(Context, MeltedValue)
454   Вызывает RestValue.Set(Context, NewRef)
456 Иначе
458   Вызывает RestValue.Set(Context, Result)
461 Возвращает SerializeResult
```

<a id="sym-1248749"></a>

## FVRestValueProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 466 · function

```
void FVRestValueProperty::CopyValuesInternal(void * Dest,const void * Src,int32 Count) const
```

AST с фрагментами · строки 466–489

```
468 Объявляет — const bool bTransactional = AutoRTFM::IsClosed();
469 Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { Verse::FRunningContext Context = Verse::FRunningContextPromise{}; for (int32 Index = 0; Index < Count; Index++) { Verse::VRestValue& DestSlot = TTypeFundamentals::GetPropertyValuePtr(Dest)[Index]; Verse::VRestValue& SrcSlot = TTypeFundamentals::GetPropertyValuePtr(const_cast<void*>(Src))[Index]; V_DIE_IF(DestSlot.CanDefQuickly() || SrcSlot.CanDefQuickly()); Verse::VValue SrcValue = SrcSlot.Get(Context); V_DIE_IF(SrcValue.IsPlaceholder()); if (bTransactional) { DestSlot.SetTransactionally(Context, SrcValue); } else { DestSlot.Set(Context, SrcValue); } } })
```

<a id="sym-1248750"></a>

## __anon776967190211::InstancePropertyValueTransactionally

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 493 · function

```
AUTORTFM_DISABLE Verse::FOpResult __anon776967190211::InstancePropertyValueTransactionally(Verse::FAllocationContext Context,FObjectInstancingGraph * InstanceGraph,UObject * SourceComponent,TNotNull<UObject * > CurrentValue,TNotNull<UObject * > Owner)
```

Границы Ctags · строки 493–498

```
495 Возвращает Context.Close([&] { V_RETURN(InstanceGraph->InstancePropertyValue(SourceComponent, CurrentValue, Owner)); })
```

<a id="sym-1248751"></a>

## __anon776967190211::InstancePropertyValueTransactionally::__anon776967190302

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 495 · function

```
__anon776967190211::InstancePropertyValueTransactionally::__anon776967190302
```

Лямбда AST · строки 495–497

```
495 Захват лямбды — [&]
496 Вызывает V_RETURN(InstanceGraph->InstancePropertyValue(SourceComponent, CurrentValue, Owner))
```

<a id="sym-1248752"></a>

## __anon776967190211::InstanceSubobjectTemplatesTransactionally

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 500 · function

```
AUTORTFM_DISABLE Verse::FOpResult __anon776967190211::InstanceSubobjectTemplatesTransactionally(Verse::FAllocationContext Context,UStruct * Struct,TNotNull<void * > Data,const void * DefaultData,const UStruct * DefaultStruct,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph)
```

Границы Ctags · строки 500–505

```
502 Возвращает Context.Close([&] { Struct->InstanceSubobjectTemplates(Data, DefaultData, DefaultStruct, Owner, InstanceGraph); })
```

<a id="sym-1248753"></a>

## __anon776967190211::InstanceSubobjectTemplatesTransactionally::__anon776967190402

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 502 · function

```
__anon776967190211::InstanceSubobjectTemplatesTransactionally::__anon776967190402
```

Лямбда AST · строки 502–504

```
502 Захват лямбды — [&]
503 Вызывает Struct->InstanceSubobjectTemplates(Data, DefaultData, DefaultStruct, Owner, InstanceGraph)
```

<a id="sym-1248754"></a>

## __anon776967190211::InstanceValue

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 507 · function

```
AUTORTFM_DISABLE Verse::FOpResult __anon776967190211::InstanceValue(Verse::FAllocationContext Context,bool bTransactional,bool bMutable,Verse::VValue Value,Verse::VValue DefaultValue,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph)
```

Границы Ctags · строки 507–730

```
509 Если (Value.IsUObject())
511   Объявляет — UObject* SourceObject = DefaultValue.ExtractUObject();
515   Объявляет — UObject* NativeObject = Value.ExtractUObject();
516   Если (NativeObject == nullptr)
518     Записывает в NativeObject значение SourceObject
521   Если (bTransactional)
523     Возвращает InstancePropertyValueTransactionally(Context, InstanceGraph, SourceObject, NativeObject, Owner)
525   Иначе
527     Вызывает V_RETURN(InstanceGraph->InstancePropertyValue(SourceObject, NativeObject, Owner))
530 Иначе
530   Если (Verse::VNativeStruct* NativeStruct = Value.DynamicCast<Verse::VNativeStruct>())
532     Объявляет — Verse::VNativeStruct* DefaultStruct = DefaultValue.DynamicCast<Verse::VNativeStruct>();
534     Если (!bMutable)
536       Записывает в NativeStruct значение &NativeStruct->Duplicate(Context)
539     Объявляет — UScriptStruct* ScriptStruct = Verse::VNativeStruct::GetUScriptStruct(*NativeStruct->GetEmergentType());
540     Если (bTransactional)
542       Объявляет — Verse::FOpResult Result = InstanceSubobjectTemplatesTransactionally(Context, ScriptStruct, NativeStruct->GetStruct(), DefaultStruct ? DefaultStruct->GetStruct() : nullptr, ScriptStruct, Owner, InstanceGraph);
543       Если (!Result.IsReturn())
545         Возвращает Result
548     Иначе
550       Вызывает ScriptStruct->InstanceSubobjectTemplates(NativeStruct->GetStruct(), DefaultStruct ? DefaultStruct->GetStruct() : nullptr, ScriptStruct, Owner, InstanceGraph)
552     Вызывает V_RETURN(*NativeStruct)
554   Иначе
554     Если (Verse::VValueObject* Struct = Value.DynamicCast<Verse::VValueObject>(); Struct && Struct->IsStruct())
556       Объявляет — Verse::VValueObject* DefaultStruct = DefaultValue.DynamicCast<Verse::VValueObject>();
558       Объявляет — Verse::VEmergentType& EmergentType = *Struct->GetEmergentType();
559       Объявляет — Verse::VValueObject* DestStruct = Struct;
560       Если (!bMutable)
562         Объявляет — Verse::VEmergentType& NewEmergentType = EmergentType.GetOrCreateMeltTransition(Context);
563         Записывает в DestStruct значение &Verse::VValueObject::NewUninitialized(Context, NewEmergentType)
564         Вызывает DestStruct->SetIsStruct()
567       Цикл — for (auto It = EmergentType.Shape->CreateFieldsIterator(); It; ++It)
569         Объявляет — Verse::FOpResult LoadResult = Struct->LoadField(Context, *It->Key);
570         Вызывает V_DIE_UNLESS(LoadResult.IsReturn())
572         Объявляет — Verse::VValue DefaultField;
573         Если (DefaultStruct)
575           Объявляет — Verse::FOpResult DefaultResult = DefaultStruct->LoadField(Context, *It->Key);
576           Вызывает V_DIE_UNLESS(DefaultResult.IsReturn())
577           Записывает в DefaultField значение DefaultResult.Value
580         Объявляет — Verse::FOpResult Result = InstanceValue(Context, bTransactional, bMutable, LoadResult.Value, DefaultField, Owner, InstanceGraph);
581         Если (!Result.IsReturn())
583           Возвращает Result
586         Объявляет — Verse::FOpResult StoreResult = DestStruct->SetField(Context, *It->Key, Result.Value);
587         Вызывает V_DIE_UNLESS(StoreResult.IsReturn())
589       Вызывает V_RETURN(*DestStruct)
591     Иначе
591       Если (Verse::VArrayBase* Array = Value.DynamicCast<Verse::VArrayBase>())
593         Объявляет — Verse::VArrayBase* DefaultArray = DefaultValue.DynamicCast<Verse::VArrayBase>();
596         Если (Array->GetArrayType() != Verse::EArrayType::VValue)
598           Вызывает V_RETURN(*Array)
601         Объявляет — uint32 ArrayNum = Array->Num();
602         Объявляет — Verse::VArrayBase* DestArray = Array;
603         Если (!bMutable)
605           Записывает в DestArray значение &Verse::VArray::New(Context, ArrayNum, Verse::EArrayType::VValue)
608         Объявляет — bool bUnchanged = true;
609         Объявляет — uint32 DefaultArrayNum = DefaultArray ? DefaultArray->Num() : 0;
610         Цикл — for (int32 Index = 0; Index < ArrayNum; ++Index)
612           Объявляет — Verse::VValue DefaultElement = Index < DefaultArrayNum ? DefaultArray->GetValue(Index) : Verse::VValue();
613           Объявляет — Verse::FOpResult Result = InstanceValue(Context, bTransactional, bMutable, Array->GetValue(Index), DefaultElement, Owner, InstanceGraph);
614           Если (!Result.IsReturn())
616             Возвращает Result
618           Вызывает DestArray->SetValue(Context, Index, Result.Value)
620           Обновляет bUnchanged операцией &= с Result.Value == Array->GetValue(Index)
622         Если (bUnchanged)
624           Вызывает V_RETURN(*Array)
626         Вызывает V_RETURN(*DestArray)
628       Иначе
628         Если (Verse::VMapBase* Map = Value.DynamicCast<Verse::VMapBase>())
630           Объявляет — Verse::VMapBase* DefaultMap = DefaultValue.DynamicCast<Verse::VMapBase>();
632           Объявляет — Verse::VMapBase* DestMap = nullptr;
633           Если (bMutable)
636             Записывает в DestMap значение &Verse::VMapBase::New<Verse::VMutableMap>(Context, Map->Capacity)
638           Иначе
640             Записывает в DestMap значение &Verse::VMapBase::New<Verse::VMap>(Context, Map->Capacity)
643           Объявляет — bool bUnchanged = true;
644           Перебор — for (TPair<Verse::VValue, Verse::VValue> Pair : *Map)
646             Объявляет — Verse::VMapBase::PairType* DefaultPair = nullptr;
647             Если (DefaultMap)
649               Объявляет — Verse::VMapBase::SequenceType Slot;
650               Если (DefaultMap->FindWithSlot(Context, Pair.Key, &Slot))
652                 Записывает в DefaultPair значение &DefaultMap->GetPairTable()[Slot]
656             Объявляет — Verse::FOpResult KeyResult = InstanceValue(Context, bTransactional, bMutable, Pair.Key, DefaultPair ? DefaultPair->Key.Follow() : Verse::VValue(), Owner, InstanceGraph);
657             Если (!KeyResult.IsReturn())
659               Возвращает KeyResult
661             Объявляет — Verse::FOpResult ValueResult = InstanceValue(Context, bTransactional, bMutable, Pair.Value, DefaultPair ? DefaultPair->Value.Follow() : Verse::VValue(), Owner, InstanceGraph);
662             Если (!ValueResult.IsReturn())
664               Возвращает ValueResult
666             Вызывает DestMap->Add(Context, KeyResult.Value, ValueResult.Value)
668             Обновляет bUnchanged операцией &= с KeyResult.Value == Pair.Key
669             Обновляет bUnchanged операцией &= с ValueResult.Value == Pair.Value
671           Если (bUnchanged)
673             Вызывает V_RETURN(*Map)
675           Вызывает V_RETURN(*DestMap)
677         Иначе
677           Если (Verse::VOption* Option = Value.DynamicCast<Verse::VOption>())
679             Объявляет — Verse::VOption* DefaultOption = DefaultValue.DynamicCast<Verse::VOption>();
683             Если (Option == &Verse::GlobalTrue())
685               Вызывает V_RETURN(*Option)
688             Объявляет — Verse::VOption* DestOption = Option;
689             Если (!bMutable)
691               Записывает в DestOption значение &Verse::VOption::New(Context, Verse::VValue())
694             Объявляет — Verse::FOpResult Result = InstanceValue(Context, bTransactional, bMutable, Option->GetValue(), DefaultOption ? DefaultOption->GetValue() : Verse::VValue(), Owner, InstanceGraph);
695             Если (!Result.IsReturn())
697               Возвращает Result
699             Вызывает DestOption->SetValue(Context, Result.Value)
700             Если (Result.Value == Option->GetValue())
702               Вызывает V_RETURN(*Option)
704             Вызывает V_RETURN(*DestOption)
706           Иначе
706             Если (Verse::VFunction* Function = Value.DynamicCast<Verse::VFunction>())
708               Объявляет — Verse::VFunction* DefaultFunction = DefaultValue.DynamicCast<Verse::VFunction>();
710               Объявляет — Verse::FOpResult Result = InstanceValue(Context, bTransactional, bMutable, Function->Self.Get(), DefaultFunction ? DefaultFunction->Self.Get() : Verse::VValue(), Owner, InstanceGraph);
711               Если (!Result.IsReturn())
713                 Возвращает Result
715               Объявляет — Verse::VValue Self = Result.Value;
716               Если (Self == Function->Self.Get())
718                 Вызывает V_RETURN(*Function)
720               Вызывает V_RETURN(Verse::VFunction::New(Context, Function->Procedure.Get(), Self, Function->ParentScope.Get()))
722             Иначе
722               Если (Value.IsPlaceholder())
724                 Возвращает {Verse::FOpResult::Block, Value}
726               Иначе
728                 Вызывает V_RETURN(Value)
```

<a id="sym-1248755"></a>

## FVRestValueProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 733 · function

```
void FVRestValueProperty::InstanceSubobjects(void * Data,const void * DefaultData,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph)
```

AST с фрагментами · строки 733–794

```
735 Объявляет — const bool bTransactional = AutoRTFM::IsClosed();
736 Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { Verse::FRunningContext Context = Verse::FRunningContextPromise{}; for (int32 Index = 0; Index < ArrayDim; Index++) { Verse::VRestValue& Slot = TTypeFundamentals::GetPropertyValuePtr(Data)[Index]; Verse::VRestValue* DefaultSlot = DefaultData ? &TTypeFundamentals::GetPropertyValuePtr(const_cast<void*>(DefaultData))[Index] : nullptr; if (Slot.IsUninitialized()) { continue; } Verse::VValue Value = Slot.Get(Context); Verse::VValue DefaultValue = DefaultSlot ? DefaultSlot->Get(Context) : Verse::VValue(); if (Verse::VRef* Ref = Value.DynamicCast<Verse::VRef>()) { Verse::VRef* DefaultRef = DefaultValue.DynamicCast<Verse::VRef>(); V_DIE_IF(Ref->GetDomain()); Verse::VRef& DestRef = Verse::VRef::New(Context, {}); Verse::VValue MeltedValue = Verse::VValue::Melt(Context, Ref->Get(Context)); V_DIE_IF(MeltedValue.IsPlaceholder()); Verse::FOpResult Result = InstanceValue(Context, bTransactional, /*bMutable*/ true, MeltedValue, DefaultRef ? DefaultRef->Get(Context) : Verse::VValue(), Owner, InstanceGraph); if (!Result.IsReturn()) { V_DIE_UNLESS(Result.IsError()); return; } DestRef.SetNonTransactionally(Context, Result.Value); Value = DestRef; } else { Verse::FOpResult Result = InstanceValue(Context, bTransactional, /*bMutable*/ false, Value, DefaultValue, Owner, InstanceGraph); if (!Result.IsReturn()) { V_DIE_UNLESS(Result.IsError()); return; } Value = Result.Value; } if (Value.IsCell() && GUObjectArray.IsDisregardForGC(Owner)) { Value.AsCell().AddRef(Context); } if (bTransactional) { Slot.SetTransactionally(Context, Value); } else { Slot.Set(Context, Value); } } })
```

<a id="sym-1248756"></a>

## TFVersePropertyBase::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 797 · function

```
FString TFVersePropertyBase::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 797–801

```
799 Записывает в ExtendedTypeText значение FString()
800 Возвращает FString()
```

<a id="sym-1248757"></a>

## TFVersePropertyBase::Identical

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 804 · function

```
bool TFVersePropertyBase::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 804–814

```
806 Если (nullptr == B)
808   Возвращает false
811 Объявляет — const TCppType* Lhs = reinterpret_cast<const TCppType*>(NotNullGet(A));
812 Объявляет — const TCppType* Rhs = reinterpret_cast<const TCppType*>(B);
813 Возвращает *Lhs == *Rhs
```

<a id="sym-1248758"></a>

## TFVersePropertyBase::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 817 · function

```
void TFVersePropertyBase::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 817–822

```
819 Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
820 Объявляет — Verse::FStructuredArchiveVisitor Visitor(Context, Slot);
821 Вызывает Visitor.Visit(*static_cast<TCppType*>(NotNullGet(Value)), TEXT(""))
```

<a id="sym-1248759"></a>

## TFVersePropertyBase::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 825 · function

```
void TFVersePropertyBase::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 825–829

```
827 Вызывает check(false)
828 Завершает вызов без значения
```

<a id="sym-1248760"></a>

## TFVersePropertyBase::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 832 · function

```
const TCHAR * TFVersePropertyBase::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 832–836

```
834 Вызывает check(false)
835 Возвращает TEXT("")
```

<a id="sym-1248761"></a>

## TFVersePropertyBase::ContainsObjectReference

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 839 · function

```
bool TFVersePropertyBase::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 839–842

```
841 Возвращает true
```

<a id="sym-1248762"></a>

## TFVersePropertyBase::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 845 · function

```
void TFVersePropertyBase::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 845–851

```
847 Цикл — for (int32 Idx = 0, Num = FProperty::ArrayDim; Idx < Num; ++Idx)
849   Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, BaseOffset + FProperty::GetOffset_ForGC() + Idx * sizeof(TCppType), UE::GC::EMemberType::VerseValue))
```

<a id="sym-1248763"></a>

## VersePropertyToJSON

Source/Runtime/CoreUObject/Private/UObject/VerseValueProperty.cpp, строка 853 · function

```
TSharedPtr<FJsonValue> VersePropertyToJSON(Verse::FRunningContext Context,const FProperty * Property,const void * InValue,TMap<const void *,Verse::EVisitState> & VisitedObjects,Verse::FToJsonCallback Callback,const uint32 RecursionDepth)
```

AST · строки 853–871

```
855 Если (const FVRestValueProperty* VRestValueProp = CastField<FVRestValueProperty>(Property))
857   Объявляет — const Verse::VRestValue* RestValue = static_cast<const Verse::VRestValue*>(InValue);
858   Возвращает RestValue->ToJSON(Context, Verse::EValueJSONFormat::Analytics, VisitedObjects, Callback, RecursionDepth + 1)
860 Если (const FVValueProperty* VValueProp = CastField<FVValueProperty>(Property))
862   Объявляет — const Verse::TWriteBarrier<Verse::VValue>* Value = static_cast<const Verse::TWriteBarrier<Verse::VValue>*>(InValue);
863   Возвращает Value->Get().ToJSON(Context, Verse::EValueJSONFormat::Analytics, VisitedObjects, Callback, RecursionDepth + 1)
865 Если (const FVCellProperty* VCellProp = CastField<FVCellProperty>(Property))
867   Объявляет — const Verse::TWriteBarrier<Verse::VCell>* Cell = static_cast<const Verse::TWriteBarrier<Verse::VCell>*>(InValue);
868   Возвращает Cell->Get()->ToJSON(Context, Verse::EValueJSONFormat::Analytics, VisitedObjects, Callback, RecursionDepth + 1)
870 Вызывает V_DIE("Could not convert Verse property to JSON - Unknown property type!")
```

<a id="sym-1248764"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWeakObjectPtr,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1248765"></a>

## FWeakObjectPtr::operator =

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 29 · function

```
void FWeakObjectPtr::operator =(FObjectPtr ObjectPtr)
```

AST с фрагментами · строки 29–51

```
31 Если (ObjectPtr // && UObjectInitialized() we might need this at some point, but it is a speed hit we would prefer to avoid )
34   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
35     Записывает в ObjectRemoteId значение ObjectPtr.GetRemoteId()
38     Если (ObjectPtr.GetResidence() == EResidence::Local)
38       Операция — 
41   Объявляет — const UObject* Object = ObjectPtr.Get();
42   Записывает в ObjectIndex значение GUObjectArray.ObjectToIndex((UObjectBase*)Object)
43   Записывает в ObjectSerialNumber значение GUObjectArray.AllocateSerialNumber(ObjectIndex)
44   Вызывает checkSlow(SerialNumbersMatch())
47 Иначе
49   Вызывает Reset()
```

<a id="sym-1248766"></a>

## FWeakObjectPtr::IsValid

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 53 · function

```
bool FWeakObjectPtr::IsValid(bool bEvenIfGarbage,bool bThreadsafeTest) const
```

Возвращает результат Internal_IsValid с аргументами bEvenIfGarbage, bThreadsafeTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–57

```
56 Возвращает Internal_IsValid(bEvenIfGarbage, bThreadsafeTest)
```

<a id="sym-1248767"></a>

## FWeakObjectPtr::IsValid

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 59 · function

```
bool FWeakObjectPtr::IsValid() const
```

Возвращает результат Internal_IsValid с аргументами false, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–63

```
62 Возвращает Internal_IsValid(false, false)
```

<a id="sym-1248768"></a>

## FWeakObjectPtr::IsStale

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 65 · function

```
bool FWeakObjectPtr::IsStale(bool bIncludingGarbage,bool bThreadsafeTest) const
```

AST · строки 65–114

```
67 Объявляет — using namespace UE::Core::Private;
69 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
70   Если (IsExplicitlyNull())
72     Возвращает false
74   Ветка препроцессора — #else
75     Если (ObjectSerialNumber == 0)
77       Ветка препроцессора — #if UE_WEAKOBJECTPTR_ZEROINIT_FIX
78         Вызывает checkSlow(ObjectIndex == InvalidWeakObjectIndex)
79         Ветка препроцессора — #else
80           Вызывает checkSlow(ObjectIndex == 0 || ObjectIndex == -1)
82       Возвращает false
86 Если (ObjectIndex < 0)
88   Возвращает true
90 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
91 Если (!ObjectItem)
93   Возвращает true
95 Если (!SerialNumbersMatch(ObjectItem))
97   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
98     Если (bThreadsafeTest)
100       Возвращает true
102     Если (UE::RemoteObject::Private::FindRemoteObjectStub(ObjectRemoteId))
104       Возвращает false
107   Возвращает true
109 Если (bThreadsafeTest)
111   Возвращает false
113 Возвращает GUObjectArray.IsStale(ObjectItem, bIncludingGarbage)
```

<a id="sym-1248769"></a>

## FWeakObjectPtr::Get

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 116 · function

```
UObject * FWeakObjectPtr::Get() const
```

Возвращает результат Internal_Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–120

```
119 Возвращает Internal_Get(false)
```

<a id="sym-1248770"></a>

## FWeakObjectPtr::Get

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 122 · function

```
UObject * FWeakObjectPtr::Get(bool bEvenIfGarbage) const
```

Возвращает результат Internal_Get с аргументами bEvenIfGarbage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Internal_Get(bEvenIfGarbage)
```

<a id="sym-1248771"></a>

## FWeakObjectPtr::GetEvenIfUnreachable

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 127 · function

```
UObject * FWeakObjectPtr::GetEvenIfUnreachable() const
```

AST · строки 127–136

```
129 Объявляет — UObject* Result = nullptr;
130 Если (Internal_IsValid(true, true))
132   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(GetObjectIndex_Private(), true);
133   Записывает в Result значение static_cast<UObject*>(ObjectItem->GetObject())
135 Возвращает Result
```

<a id="sym-1248772"></a>

## FWeakObjectPtr::Pin

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 138 · function

```
TStrongObjectPtr<UObject> FWeakObjectPtr::Pin() const
```

Возвращает результат Internal_Pin с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–142

```
141 Возвращает Internal_Pin(false)
```

<a id="sym-1248773"></a>

## FWeakObjectPtr::Pin

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 144 · function

```
TStrongObjectPtr<UObject> FWeakObjectPtr::Pin(bool bEvenIfGarbage) const
```

Возвращает результат Internal_Pin с аргументами bEvenIfGarbage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Internal_Pin(bEvenIfGarbage)
```

<a id="sym-1248774"></a>

## FWeakObjectPtr::PinEvenIfUnreachable

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 149 · function

```
TStrongObjectPtr<UObject> FWeakObjectPtr::PinEvenIfUnreachable() const
```

AST · строки 149–159

```
151 Объявляет — FGCScopeGuard GCScopeGuard;
152 Объявляет — UObject* Result = nullptr;
153 Если (Internal_IsValid(true, true))
155   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(GetObjectIndex_Private(), true);
156   Записывает в Result значение static_cast<UObject*>(ObjectItem->GetObject())
158 Возвращает TStrongObjectPtr<UObject>(Result)
```

<a id="sym-1248775"></a>

## FWeakObjectPtr::Internal_Pin

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 161 · function

```
TStrongObjectPtr<UObject> FWeakObjectPtr::Internal_Pin(bool bEvenIfGarbage) const
```

AST · строки 161–166

```
163 Объявляет — FGCScopeGuard GCScopeGuard;
164 Объявляет — FUObjectItem* const ObjectItem = Internal_GetObjectItem();
165 Возвращает TStrongObjectPtr<UObject>(((ObjectItem != nullptr) && GUObjectArray.IsValid(ObjectItem, bEvenIfGarbage)) ? (UObject*)ObjectItem->GetObject() : nullptr)
```

<a id="sym-1248776"></a>

## FWeakObjectPtr::TryPin

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 168 · function

```
class:TStrongObjectPtr FWeakObjectPtr::TryPin(bool & bOutPinValid,bool bEvenIfGarbage) const
```

Возвращает результат Internal_TryPin с аргументами bOutPinValid, bEvenIfGarbage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает Internal_TryPin(bOutPinValid, bEvenIfGarbage)
```

<a id="sym-1248777"></a>

## FWeakObjectPtr::TryPin

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 173 · function

```
class:TStrongObjectPtr FWeakObjectPtr::TryPin(bool & bOutPinValid) const
```

Возвращает результат Internal_TryPin с аргументами bOutPinValid, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает Internal_TryPin(bOutPinValid, false)
```

<a id="sym-1248778"></a>

## FWeakObjectPtr::TryPinEvenIfUnreachable

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 178 · function

```
bool FWeakObjectPtr::TryPinEvenIfUnreachable(class TStrongObjectPtr<UObject> & OutResult) const
```

AST · строки 178–194

```
180 Объявляет — FGCScopeTryGuard GCScopeGuard;
181 Если (!GCScopeGuard.LockSucceeded())
183   Возвращает false
186 Объявляет — UObject* Result = nullptr;
187 Если (Internal_IsValid(true, true))
189   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(GetObjectIndex_Private(), true);
190   Записывает в Result значение static_cast<UObject*>(ObjectItem->GetObject())
192 Записывает в OutResult значение TStrongObjectPtr<UObject>(Result)
193 Возвращает true
```

<a id="sym-1248779"></a>

## FWeakObjectPtr::Internal_TryPin

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 196 · function

```
TStrongObjectPtr<UObject> FWeakObjectPtr::Internal_TryPin(bool & bOutPinValid,bool bEvenIfGarbage) const
```

AST · строки 196–209

```
198 Объявляет — TStrongObjectPtr<UObject> Result;
200 Объявляет — FGCScopeTryGuard GCScopeGuard;
201 Записывает в bOutPinValid значение GCScopeGuard.LockSucceeded()
202 Если (bOutPinValid)
204   Объявляет — FUObjectItem* const ObjectItem = Internal_GetObjectItem();
205   Записывает в Result значение TStrongObjectPtr<UObject>(((ObjectItem != nullptr) && GUObjectArray.IsValid(ObjectItem, bEvenIfGarbage)) ? (UObject*)ObjectItem->GetObject() : nullptr)
208 Возвращает Result
```

<a id="sym-1248780"></a>

## FWeakObjectPtr::Serialize

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 211 · function

```
void FWeakObjectPtr::Serialize(FArchive & Ar)
```

Передаёт управление FArchiveUObject::SerializeWeakObjectPtr с аргументами Ar, *this. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает FArchiveUObject::SerializeWeakObjectPtr(Ar, *this)
```

<a id="sym-1248781"></a>

## FWeakObjectPtr::HasSameObject

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 217 · function

```
bool FWeakObjectPtr::HasSameObject(const UObject * Other) const
```

AST · строки 217–228

```
219 Если (Other)
225   Возвращает GUObjectArray.ObjectToIndex(Other) >= 0 && ObjectRemoteId == FRemoteObjectId(Other)
227 Возвращает IsExplicitlyNull()
```

<a id="sym-1248782"></a>

## FWeakObjectPtr::TryResolveRemoteObject

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 230 · function

```
FUObjectItem * FWeakObjectPtr::TryResolveRemoteObject() const
```

AST · строки 230–298

```
232 Объявляет — using namespace UE::RemoteObject::Handle;
233 Объявляет — using namespace UE::RemoteObject::Private;
235 Объявляет — FRemoteObjectId RemoteId = ObjectRemoteId;
237 Объявляет — UObject* ResolvedObject = StaticFindObjectFastInternal(RemoteId);
239 Если (ResolvedObject)
241   Если (UE::RemoteObject::Handle::GetResidence(ResolvedObject) != EResidence::Local)
244     Записывает в ResolvedObject значение ResolveObject(ResolvedObject, ERemoteReferenceType::Weak)
246   Иначе
248     Вызывает TouchResidentObject(ResolvedObject)
251 Иначе
251   Если (FRemoteServerId::IsGlobalServerIdInitialized())
253     Если (FRemoteObjectStub* Stub = FindRemoteObjectStub(RemoteId))
255       Записывает в ResolvedObject значение ResolveObject(Stub, ERemoteReferenceType::Weak)
259 Если (ResolvedObject)
261   Если (IsForceReturnObjectHandles())
264     Объявляет — FObjectHandle ResolvedHandle = *reinterpret_cast<FObjectHandle*>(&ResolvedObject);
265     Вызывает checkf(IsInGameThread(), TEXT("Trying to dereference %s but when ForceReturnObjectHandles is active, weak object pointers can only be resolved on the game thread"), *ResolvedHandle.GetRemoteId().ToString())
266     Объявляет — static FUObjectItem TempObjectItem;
267     Вызывает FMemory::Memzero(&TempObjectItem, sizeof(FUObjectItem))
268     Вызывает TempObjectItem.SetRemoteId(ResolvedHandle.GetRemoteId())
269     Вызывает TempObjectItem.SetObject(ResolvedObject)
270     Возвращает &TempObjectItem
273   Объявляет — int32 NewIndex = GUObjectArray.ObjectToIndex(ResolvedObject);
274   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(NewIndex);
275   Вызывает checkf(ObjectItem->GetRemoteId() == RemoteId, TEXT("Remote object %s has a different id (%s) than the weak object pointer that resolved it (%s)"), *ResolvedObject->GetPathName(), *ObjectItem->GetRemoteId().ToString(), *RemoteId.ToString())
277   Если (ObjectIndex != NewIndex)
284     Вызывает FPlatformAtomics::AtomicStore(&const_cast<FWeakObjectPtr*>(this)->ObjectIndex, NewIndex)
286   Если (ObjectSerialNumber != ObjectItem->GetSerialNumber())
292     Вызывает FPlatformAtomics::AtomicStore(&const_cast<FWeakObjectPtr*>(this)->ObjectSerialNumber, ObjectItem->GetSerialNumber())
294   Возвращает ObjectItem
297 Возвращает nullptr
```

<a id="sym-1248783"></a>

## FWeakObjectPtr::CanBeResolved

Source/Runtime/CoreUObject/Private/UObject/WeakObjectPtr.cpp, строка 300 · function

```
bool FWeakObjectPtr::CanBeResolved(UE::RemoteObject::Handle::ECanResolveObjectBehavior CanResolveObjectBehavior) const
```

Возвращает результат UE::RemoteObject::Handle::CanResolveObject с аргументами ObjectRemoteId, CanResolveObjectBehavior. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает UE::RemoteObject::Handle::CanResolveObject(ObjectRemoteId, CanResolveObjectBehavior)
```

<a id="sym-1248784"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 7 · function

```
IMPLEMENT_FIELD(FVerseDynamicProperty)
```

Границы Ctags · строки 7–12

```
11 Пустое тело функции.
```

<a id="sym-1248785"></a>

## FVerseDynamicProperty::FVerseDynamicProperty

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 14 · function

```
FVerseDynamicProperty::FVerseDynamicProperty(FFieldVariant InOwner,const UECodeGen_Private::FVerseValuePropertyParams & Prop)
```

AST · строки 14–17

```
15 Инициализирует — : TProperty(InOwner, reinterpret_cast<const UECodeGen_Private::FPropertyParamsBaseWithOffset&>(Prop))
16 Пустое тело функции.
```

<a id="sym-1248786"></a>

## FVerseDynamicProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 19 · function

```
FString FVerseDynamicProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

Возвращает результат TEXT с аргументами "FDYNAMICALLYTYPEDVALUE". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("FDYNAMICALLYTYPEDVALUE")
```

<a id="sym-1248787"></a>

## FVerseDynamicProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 24 · function

```
void FVerseDynamicProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 24–27

```
26 Вызывает UE::Verse::FRuntimeTypeDynamic::Get().InstanceSubobjects(Data, DefaultData, InOwner, InstanceGraph)
```

<a id="sym-1248788"></a>

## FVerseDynamicProperty::Identical

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 29 · function

```
bool FVerseDynamicProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 29–32

```
31 Возвращает B && UE::Verse::FRuntimeTypeDynamic::Get().AreIdentical(A, B)
```

<a id="sym-1248789"></a>

## FVerseDynamicProperty::SerializeItem

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 34 · function

```
void FVerseDynamicProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > InValue,void const * Defaults) const
```

AST · строки 34–42

```
36 Если (Slot.GetUnderlyingArchive().IsLoading())
39   Вызывает UE::Verse::FRuntimeTypeDynamic::Get().DestroyValue(InValue)
41 Вызывает UE::Verse::FRuntimeTypeDynamic::Get().SerializeValue(Slot, InValue, Defaults)
```

<a id="sym-1248790"></a>

## FVerseDynamicProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 44 · function

```
void FVerseDynamicProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 44–48

```
46 Объявляет — const void* Value = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
47 Вызывает UE::Verse::FRuntimeTypeDynamic::Get().ExportValueToText(ValueStr, Value, DefaultValue, Parent, ExportRootScope)
```

<a id="sym-1248791"></a>

## FVerseDynamicProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 50 · function

```
const TCHAR * FVerseDynamicProperty::ImportText_Internal(const TCHAR * InputString,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 50–62

```
52 Объявляет — void* Value = PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
53 Объявляет — const TCHAR* InputCursor = InputString;
54 Если (UE::Verse::FRuntimeTypeDynamic::Get().ImportValueFromText(InputCursor, Value, OwnerObject, ErrorText))
56   Возвращает InputCursor
58 Иначе
60   Возвращает InputString
```

<a id="sym-1248792"></a>

## FVerseDynamicProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 64 · function

```
bool FVerseDynamicProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-1248793"></a>

## FVerseDynamicProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 69 · function

```
void FVerseDynamicProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

AST · строки 69–72

```
71 Вызывает Schema.Add(UE::GC::DeclareMember(DebugPath, BaseOffset + GetOffset_ForGC(), UE::GC::EMemberType::DynamicallyTypedValue))
```

<a id="sym-1248794"></a>

## FVerseDynamicProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMDynamicProperty.cpp, строка 74 · function

```
uint32 FVerseDynamicProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 74–77

```
76 Возвращает UE::Verse::FRuntimeTypeDynamic::Get().GetValueHash(Src)
```

<a id="sym-1248795"></a>

## UE::Verse::AreEquivalent

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 10 · function

```
bool UE::Verse::AreEquivalent(const FRuntimeType & TypeA,const void * DataA,const FDynamicallyTypedValue & ValueB)
```

AST · строки 10–14

```
12 Объявляет — const FRuntimeType& ValueTypeB = static_cast<const FRuntimeType&>(ValueB.GetType());
13 Возвращает TypeA.AreEquivalent(DataA, ValueTypeB, ValueB.GetDataPointer())
```

<a id="sym-1248796"></a>

## UE::Verse::VERSE_IMPLEMENT_GLOBAL_RUNTIME_TYPE

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 20 · function

```
UE::Verse::VERSE_IMPLEMENT_GLOBAL_RUNTIME_TYPE(FRuntimeTypeDynamic)
```

Границы Ctags · строки 20–32

```
24 Объявляет — const UE::FDynamicallyTypedValue& Value = *static_cast<const UE::FDynamicallyTypedValue*>(Data);
25 Если (&Value.GetType() == &UE::FDynamicallyTypedValue::NullType())
27   Вызывает Builder.Append("Uninitialized")
28   Завершает вызов без значения
30 Объявляет — UE::Verse::FRuntimeType& Type = static_cast<UE::Verse::FRuntimeType&>(Value.GetType());
31 Вызывает Type.AppendDiagnosticString(Builder, Value.GetDataPointer(), RecursionDepth)
```

<a id="sym-1248797"></a>

## UE::Verse::FRuntimeTypeDynamic::MarkValueReachable

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 34 · function

```
void UE::Verse::FRuntimeTypeDynamic::MarkValueReachable(void * Data,FReferenceCollector & Collector) const
```

AST · строки 34–40

```
36 Объявляет — FDynamicallyTypedValue& Value = *static_cast<FDynamicallyTypedValue*>(Data);
38 Вызывает Value.GetType().MarkReachable(Collector)
39 Вызывает Value.GetType().MarkValueReachable(Value.GetDataPointer(), Collector)
```

<a id="sym-1248798"></a>

## UE::Verse::FRuntimeTypeDynamic::DestroyValue

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 42 · function

```
void UE::Verse::FRuntimeTypeDynamic::DestroyValue(void * Data) const
```

AST · строки 42–45

```
44 Вызывает static_cast<FDynamicallyTypedValue*>(Data)->~FDynamicallyTypedValue()
```

<a id="sym-1248799"></a>

## UE::Verse::FRuntimeTypeDynamic::InitializeValue

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 47 · function

```
void UE::Verse::FRuntimeTypeDynamic::InitializeValue(void * Data) const
```

AST · строки 47–50

```
49 Операция — new (Data) FDynamicallyTypedValue()
```

<a id="sym-1248800"></a>

## UE::Verse::FRuntimeTypeDynamic::InitializeValueFrom

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 52 · function

```
void UE::Verse::FRuntimeTypeDynamic::InitializeValueFrom(void * DestData,const void * SourceData,const FRuntimeType & SourceType) const
```

AST · строки 52–56

```
54 Объявляет — const FDynamicallyTypedValue* SourceValue = static_cast<const FDynamicallyTypedValue*>(SourceData);
55 Операция — new (DestData) FDynamicallyTypedValue(*SourceValue)
```

<a id="sym-1248801"></a>

## UE::Verse::FRuntimeTypeDynamic::ToVValue

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 59 · function

```
::Verse::VValue UE::Verse::FRuntimeTypeDynamic::ToVValue(::Verse::FAllocationContext Context,const void * Data) const
```

AST · строки 59–63

```
61 Объявляет — const FDynamicallyTypedValue& Value = *static_cast<const FDynamicallyTypedValue*>(Data);
62 Возвращает Value.ToVValue(Context)
```

<a id="sym-1248802"></a>

## UE::Verse::FRuntimeTypeDynamic::SerializeValue

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 66 · function

```
void UE::Verse::FRuntimeTypeDynamic::SerializeValue(FStructuredArchive::FSlot Slot,void * Data,const void * DefaultData) const
```

AST · строки 66–106

```
68 Объявляет — FDynamicallyTypedValue& Value = Slot.GetUnderlyingArchive().IsLoading() ? *new (Data) FDynamicallyTypedValue() : *static_cast<FDynamicallyTypedValue*>(Data);
71 Объявляет — const FDynamicallyTypedValue* DefaultValue = static_cast<const FDynamicallyTypedValue*>(DefaultData);
72 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
74 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
77 Объявляет — FDynamicallyTypedValueType* Type = &Value.GetType();
78 Объявляет — TOptional<FStructuredArchive::FSlot> MaybeTypeSlot = Record.TryEnterField( TEXT("Type"), Type != &FDynamicallyTypedValue::NullType());
81 Если (MaybeTypeSlot.IsSet())
83   Объявляет — ::Verse::IEngineEnvironment* Engine = ::Verse::VerseVM::GetEngineEnvironment();
84   Вызывает check(Engine)
85   Вызывает Engine->ArchiveType(*MaybeTypeSlot, *reinterpret_cast<UE::Verse::FRuntimeType**>(&Type))
86   Если (Ar.IsLoading())
88     Вызывает Value.InitializeAsType(*Type)
91 Иначе
93   Вызывает Value.SetToNull()
97 Если (Type != &FDynamicallyTypedValue::NullType())
99   Вызывает Type->SerializeValue( Record.EnterField(TEXT("Value")), Value.GetDataPointer(), DefaultValue && &DefaultValue->GetType() == Type ? DefaultValue->GetDataPointer() : nullptr)
```

<a id="sym-1248803"></a>

## UE::Verse::FRuntimeTypeDynamic::ExportValueToText

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 108 · function

```
void UE::Verse::FRuntimeTypeDynamic::ExportValueToText(FString & OutputString,const void * Data,const void * DefaultData,UObject * Parent,UObject * ExportRootScope) const
```

AST · строки 108–127

```
110 Объявляет — const FDynamicallyTypedValue& Value = *static_cast<const FDynamicallyTypedValue*>(Data);
111 Объявляет — const FDynamicallyTypedValue* DefaultValue = static_cast<const FDynamicallyTypedValue*>(DefaultData);
113 Объявляет — ::Verse::IEngineEnvironment* Engine = ::Verse::VerseVM::GetEngineEnvironment();
114 Вызывает check(Engine)
115 Объявляет — const bool bValueIsUninitialized = &Value.GetType() == &FDynamicallyTypedValue::NullType();
116 Если (!bValueIsUninitialized)
118   Вызывает Engine->ExportRuntimeTypeToText(OutputString, static_cast<FRuntimeType&>(Value.GetType()))
119   Обновляет OutputString операцией += с TEXT('(')
120   Объявляет — const void* const InnerDefaultValue = (DefaultValue && &DefaultValue->GetType() == &Value.GetType()) ? DefaultValue->GetDataPointer() : nullptr;
124   Вызывает static_cast<FRuntimeType&>(Value.GetType()).ExportValueToText(OutputString, Value.GetDataPointer(), InnerDefaultValue, Parent, ExportRootScope)
125   Обновляет OutputString операцией += с TEXT(')')
```

<a id="sym-1248804"></a>

## UE::Verse::FRuntimeTypeDynamic::ImportValueFromText

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 129 · function

```
bool UE::Verse::FRuntimeTypeDynamic::ImportValueFromText(const TCHAR * & InputCursor,void * Data,UObject * Parent,FOutputDevice * ErrorText) const
```

AST · строки 129–161

```
131 Объявляет — FDynamicallyTypedValue& Value = *static_cast<FDynamicallyTypedValue*>(Data);
134 Объявляет — ::Verse::IEngineEnvironment* Engine = ::Verse::VerseVM::GetEngineEnvironment();
135 Вызывает check(Engine)
136 Объявляет — FRuntimeType* RuntimeType = Engine->ImportRuntimeTypeFromText(InputCursor, ErrorText);
137 Если (!RuntimeType)
139   Возвращает false
142 Если (*InputCursor != TEXT('('))
144   Возвращает false
146 Операция — ++InputCursor
148 Вызывает Value.InitializeAsType(*RuntimeType)
149 Если (!RuntimeType->ImportValueFromText(InputCursor, Value.GetDataPointer(), Parent, ErrorText))
151   Возвращает false
154 Если (*InputCursor != TEXT(')'))
156   Возвращает false
158 Операция — ++InputCursor
160 Возвращает true
```

<a id="sym-1248805"></a>

## UE::Verse::FRuntimeTypeDynamic::GetValueHash

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 163 · function

```
uint32 UE::Verse::FRuntimeTypeDynamic::GetValueHash(const void * Data) const
```

AST · строки 163–167

```
165 Объявляет — const FDynamicallyTypedValue& Value = *static_cast<const FDynamicallyTypedValue*>(Data);
166 Возвращает Value.GetType().GetValueHash(Value.GetDataPointer())
```

<a id="sym-1248806"></a>

## UE::Verse::FRuntimeTypeDynamic::AreIdentical

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 169 · function

```
bool UE::Verse::FRuntimeTypeDynamic::AreIdentical(const void * DataA,const void * DataB) const
```

AST · строки 169–188

```
171 Объявляет — const FDynamicallyTypedValue& ValueA = *static_cast<const FDynamicallyTypedValue*>(DataA);
172 Объявляет — const FDynamicallyTypedValue& ValueB = *static_cast<const FDynamicallyTypedValue*>(DataB);
175 Объявляет — const bool bValueAIsUninitialized = &ValueA.GetType() == &FDynamicallyTypedValue::NullType();
176 Объявляет — const bool bValueBIsUninitialized = &ValueB.GetType() == &FDynamicallyTypedValue::NullType();
177 Если (bValueAIsUninitialized || bValueBIsUninitialized)
179   Возвращает bValueAIsUninitialized && bValueBIsUninitialized
182 Объявляет — const FRuntimeType& TypeA = static_cast<const FRuntimeType&>(ValueA.GetType());
183 Объявляет — const FRuntimeType& TypeB = static_cast<const FRuntimeType&>(ValueB.GetType());
184 Возвращает TypeA.AreEquivalent( ValueA.GetDataPointer(), TypeB, ValueB.GetDataPointer())
```

<a id="sym-1248807"></a>

## UE::Verse::FRuntimeTypeDynamic::AreEquivalent

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 190 · function

```
bool UE::Verse::FRuntimeTypeDynamic::AreEquivalent(const void * DataA,const FRuntimeType & TypeB,const void * DataB) const
```

AST · строки 190–199

```
192 Объявляет — const FDynamicallyTypedValue& ValueA = *static_cast<const FDynamicallyTypedValue*>(DataA);
193 Объявляет — const FRuntimeType& ValueTypeA = static_cast<const FRuntimeType&>(ValueA.GetType());
194 Если (TypeB.Kind == EKind::Dynamic)
196   Возвращает UE::Verse::AreEquivalent(ValueTypeA, ValueA.GetDataPointer(), *static_cast<const FDynamicallyTypedValue*>(DataB))
198 Возвращает ValueTypeA.AreEquivalent(ValueA.GetDataPointer(), TypeB, DataB)
```

<a id="sym-1248808"></a>

## UE::Verse::FRuntimeTypeDynamic::InstanceSubobjects

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 201 · function

```
void UE::Verse::FRuntimeTypeDynamic::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph) const
```

AST · строки 201–213

```
203 Объявляет — FDynamicallyTypedValue& Value = *static_cast<FDynamicallyTypedValue*>(Data);
204 Объявляет — FDynamicallyTypedValue const* DefaultValue = static_cast<FDynamicallyTypedValue const*>(DefaultData);
205 Если (DefaultValue && &DefaultValue->GetType() != &Value.GetType())
207   Записывает в DefaultValue значение nullptr
209 Если (Value.GetType().GetContainsReferences() != EContainsReferences::DoesNot)
211   Вызывает static_cast<FRuntimeType&>(Value.GetType()).InstanceSubobjects(Value.GetDataPointer(), DefaultValue ? DefaultValue->GetDataPointer() : nullptr, Owner, InstanceGraph)
```

<a id="sym-1248809"></a>

## UE::Verse::FRuntimeTypeDynamic::IsValid

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 215 · function

```
bool UE::Verse::FRuntimeTypeDynamic::IsValid(const void * Data) const
```

AST · строки 215–220

```
217 Объявляет — const FDynamicallyTypedValue& Value = *static_cast<const FDynamicallyTypedValue*>(Data);
218 Возвращает &Value.GetType() != &FDynamicallyTypedValue::NullType() && static_cast<UE::Verse::FRuntimeType&>(Value.GetType()).IsValid(Value.GetDataPointer())
```

<a id="sym-1248810"></a>

## UE::Verse::FRuntimeTypeDynamic::ForEachSubobject

Source/Runtime/CoreUObject/Private/VerseVM/VBPVMRuntimeType.cpp, строка 222 · function

```
void UE::Verse::FRuntimeTypeDynamic::ForEachSubobject(const void * Data,TFunctionRef<void (const UObject *)> ObjectFunc) const
```

AST · строки 222–226

```
224 Объявляет — const FDynamicallyTypedValue& Value = *static_cast<const FDynamicallyTypedValue*>(Data);
225 Вызывает Value.ForEachSubobject(ObjectFunc)
```

<a id="sym-1248811"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMAbstractVisitor.cpp, строка 12 · function

```
void Verse::FAbstractVisitor::Visit(VCell * InCell,const TCHAR * ElementName)
```

AST · строки 12–18

```
14 Если (InCell != nullptr)
16   Вызывает VisitNonNull(InCell, ElementName)
```

<a id="sym-1248812"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMAbstractVisitor.cpp, строка 20 · function

```
void Verse::FAbstractVisitor::Visit(UObject * InObject,const TCHAR * ElementName)
```

AST · строки 20–26

```
22 Если (InObject != nullptr)
24   Вызывает VisitNonNull(InObject, ElementName)
```

<a id="sym-1248813"></a>

## Verse::FAbstractVisitor::VisitAux

Source/Runtime/CoreUObject/Private/VerseVM/VVMAbstractVisitor.cpp, строка 28 · function

```
void Verse::FAbstractVisitor::VisitAux(void * InAux,const TCHAR * ElementName)
```

AST · строки 28–34

```
30 Если (InAux != nullptr)
32   Вызывает VisitAuxNonNull(InAux, ElementName)
```

<a id="sym-1248814"></a>

## Verse::FAbstractVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMAbstractVisitor.cpp, строка 36 · function

```
void Verse::FAbstractVisitor::Visit(VValue Value,const TCHAR * ElementName)
```

AST · строки 36–46

```
38 Если (VCell* Cell = Value.ExtractCell())
40   Вызывает Visit(Cell, ElementName)
42 Иначе
42   Если (UObject* Object = Value.ExtractUObject())
44     Вызывает Visit(Object, ElementName)
```

<a id="sym-1248815"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 12 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VAccessor)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248816"></a>

## Verse::VAccessor::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 16 · function

```
void Verse::VAccessor::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 16–20

```
18 Вызывает Visitor.Visit(GetGettersBegin(), GetGettersEnd(), TEXT("Getters"))
19 Вызывает Visitor.Visit(GetSettersBegin(), GetSettersEnd(), TEXT("Setters"))
```

<a id="sym-1248817"></a>

## Verse::VAccessor::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 22 · function

```
void Verse::VAccessor::SerializeLayout(FAllocationContext Context,VAccessor * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 22–34

```
24 Объявляет — uint32 NumAccessors = 0;
25 Если (!Visitor.IsLoading())
27   Записывает в NumAccessors значение This->NumAccessors
29 Вызывает Visitor.Visit(NumAccessors, TEXT("NumAccessors"))
30 Если (Visitor.IsLoading())
32   Записывает в This значение &VAccessor::NewUninitialized(Context, NumAccessors)
```

<a id="sym-1248818"></a>

## Verse::VAccessor::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 36 · function

```
void Verse::VAccessor::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 36–40

```
38 Вызывает Visitor.Visit(GetGettersBegin(), GetGettersEnd(), TEXT("Getters"))
39 Вызывает Visitor.Visit(GetSettersBegin(), GetSettersEnd(), TEXT("Setters"))
```

<a id="sym-1248819"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 42 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VAccessorRef)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248820"></a>

## Verse::VAccessorRef::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 48 · function

```
void Verse::VAccessorRef::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 48–52

```
50 Вызывает Visitor.Visit(Base, TEXT("Base"))
51 Вызывает Visitor.Visit(Member, TEXT("Member"))
```

<a id="sym-1248821"></a>

## Verse::VAccessorRef::Flatten

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 54 · function

```
VAccessorRef & Verse::VAccessorRef::Flatten(FAllocationContext Context,TArray<TWriteBarrier<VValue>> & OutArguments,int32 Depth)
```

Границы Ctags · строки 54–68

```
56 Если (VAccessorRef* Ref = Base.Get().DynamicCast<VAccessorRef>())
58   Объявляет — VAccessorRef& Field = Ref->Flatten(Context, OutArguments, Depth + 1);
59   Вызывает OutArguments.Emplace(Context, Member.Get())
60   Возвращает Field
62 Иначе
64   Вызывает OutArguments.Reserve(Depth + 1)
65   Вызывает OutArguments.Emplace(Context, *AccessorEnum)
66   Возвращает *this
```

<a id="sym-1248822"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 70 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VAccessorSuspension)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248823"></a>

## Verse::VAccessorSuspension::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMAccessor.cpp, строка 74 · function

```
void Verse::VAccessorSuspension::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 74–80

```
76 Вызывает Visitor.Visit(Next, TEXT("Next"))
77 Вызывает Visitor.Visit(Prev, TEXT("Prev"))
78 Вызывает Visitor.Visit(Ref, TEXT("Ref"))
79 Вызывает Visitor.Visit(Value, TEXT("Value"))
```

<a id="sym-1248824"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMArray.cpp, строка 13 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VArray)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248825"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMArray.cpp, строка 14 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VArray)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1248826"></a>

## Verse::VArray::Concat

Source/Runtime/CoreUObject/Private/VerseVM/VVMArray.cpp, строка 17 · function

```
VArray & Verse::VArray::Concat(FRunningContext Context,VArrayBase & Lhs,VArrayBase & Rhs)
```

Границы Ctags · строки 17–55

```
19 Объявляет — EArrayType NewArrayType = DetermineCombinedType(Lhs.GetArrayType(), Rhs.GetArrayType());
20 Объявляет — VArray& NewArray = VArray::New(Context, Lhs.Num() + Rhs.Num(), NewArrayType);
21 Если (NewArrayType != EArrayType::VValue)
23   Если (Lhs.Num())
25     Вызывает FMemory::Memcpy(NewArray.GetData(), Lhs.GetData(), Lhs.ByteLength())
27   Если (Rhs.Num())
29     Выбор ветви — switch (NewArrayType)
31       Ветка EArrayType::Int32
32         Вызывает FMemory::Memcpy(NewArray.GetData<int32>() + Lhs.Num(), Rhs.GetData(), Rhs.ByteLength())
33         Выходит из ближайшего цикла или switch — break;
34       Ветка EArrayType::Char8
35         Вызывает FMemory::Memcpy(NewArray.GetData<UTF8CHAR>() + Lhs.Num(), Rhs.GetData(), Rhs.ByteLength())
36         Выходит из ближайшего цикла или switch — break;
37       Ветка EArrayType::Char32
38         Вызывает FMemory::Memcpy(NewArray.GetData<UTF32CHAR>() + Lhs.Num(), Rhs.GetData(), Rhs.ByteLength())
39         Выходит из ближайшего цикла или switch — break;
42   Возвращает NewArray
45 Объявляет — uint32 Index = 0;
46 Цикл — for (int I = 0; I < Lhs.Num(); ++I)
48   Вызывает NewArray.SetVValue(Context, Index++, Lhs.GetValue(I))
50 Цикл — for (int J = 0; J < Rhs.Num(); ++J)
52   Вызывает NewArray.SetVValue(Context, Index++, Rhs.GetValue(J))
54 Возвращает NewArray
```

<a id="sym-1248827"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 21 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VArrayBase)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248828"></a>

## Verse::VArrayBase::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 24 · function

```
void Verse::VArrayBase::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 24–46

```
26 Объявляет — VBuffer ThisBuffer = Buffer.Get();
27 Вызывает Visitor.VisitAux(ThisBuffer.GetPtr(), TEXT("Buffer"))
29 Если (ThisBuffer.GetArrayType() == EArrayType::VValue)
44   Вызывает Visitor.Visit(ThisBuffer.GetData<TWriteBarrier<VValue>>(), ThisBuffer.Num(), TEXT("Elements"))
```

<a id="sym-1248829"></a>

## Verse::VArrayBase::EqualImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 48 · function

```
ECompares Verse::VArrayBase::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

AST · строки 48–79

```
50 Если (!Other->IsA<VArrayBase>())
52   Возвращает ECompares::Neq
55 Объявляет — VArrayBase& OtherArray = Other->StaticCast<VArrayBase>();
56 Если (Num() != OtherArray.Num())
58   Возвращает ECompares::Neq
61 Если (DetermineCombinedType(GetArrayType(), OtherArray.GetArrayType()) != EArrayType::VValue)
63   Если (Num() && FMemory::Memcmp(GetData(), OtherArray.GetData(), ByteLength()) != 0)
65     Возвращает ECompares::Neq
68 Иначе
70   Цикл — for (uint32 Index = 0, End = Num(); Index < End; ++Index)
72     Если (ECompares Cmp = VValue::Equal(Context, GetValue(Index), OtherArray.GetValue(Index), HandlePlaceholder); Cmp != ECompares::Eq)
74       Возвращает Cmp
78 Возвращает ECompares::Eq
```

<a id="sym-1248830"></a>

## Verse::VArrayBase::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 81 · function

```
uint32 Verse::VArrayBase::GetTypeHashImpl()
```

AST · строки 81–98

```
83 Выбор ветви — switch (GetArrayType())
85   Ветка EArrayType::None
86     Возвращает 0
87   Ветка EArrayType::VValue
88     Возвращает ::GetArrayHash(GetData<TWriteBarrier<VValue>>(), Num())
89   Ветка EArrayType::Int32
90     Возвращает ::GetArrayHash(GetData<int32>(), Num())
91   Ветка EArrayType::Char8
92     Возвращает ::GetArrayHash(GetData<UTF8CHAR>(), Num())
93   Ветка EArrayType::Char32
94     Возвращает ::GetArrayHash(GetData<UTF32CHAR>(), Num())
95   Ветка default
96     Вызывает V_DIE("Unhandled EArrayType encountered!")
```

<a id="sym-1248831"></a>

## Verse::VArrayBase::MeltImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 100 · function

```
VValue Verse::VArrayBase::MeltImpl(FAllocationContext Context)
```

AST · строки 100–124

```
102 Объявляет — EArrayType ArrayType = GetArrayType();
103 Если (ArrayType != EArrayType::VValue)
105   Объявляет — VMutableArray& MeltedArray = VMutableArray::New(Context, Num(), Num(), ArrayType);
106   Если (Num())
108     Вызывает FMemory::Memcpy(MeltedArray.GetData(), GetData(), ByteLength())
110   Возвращает MeltedArray
113 Объявляет — VMutableArray& MeltedArray = VMutableArray::New(Context, 0, Num(), EArrayType::VValue);
114 Цикл — for (uint32 I = 0; I < Num(); ++I)
116   Объявляет — VValue Result = VValue::Melt(Context, GetValue(I));
117   Если (Result.IsPlaceholder())
119     Возвращает Result
121   Вызывает MeltedArray.AddValue(Context, Result)
123 Возвращает MeltedArray
```

<a id="sym-1248832"></a>

## Verse::VArrayBase::VisitMembersImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 126 · function

```
void Verse::VArrayBase::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

AST · строки 126–134

```
128 Вызывает Visitor.VisitArray([this, &Visitor] { for (VValue Element : *this) { Visitor.Visit(Element, ""); } })
```

<a id="sym-1248833"></a>

## Verse::VArrayBase::VisitMembersImpl::__anon8eb404a10102

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 128 · function

```
Verse::VArrayBase::VisitMembersImpl::__anon8eb404a10102
```

Лямбда AST · строки 128–133

```
128 Захват лямбды — [this, &Visitor]
129 Перебор — for (VValue Element : *this)
131   Вызывает Visitor.Visit(Element, "")
```

<a id="sym-1248834"></a>

## Verse::VArrayBase::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 136 · function

```
void Verse::VArrayBase::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 136–173

```
139 Если (IsNullTerminatedString(GetArrayType()))
141   Если (TOptional<FUtf8String> Utf8String = AsOptionalUtf8String())
143     Вызывает AppendVerseToString(Builder, *Utf8String)
144     Завершает вызов без значения
148 Объявляет — FUtf8StringView Terminator = UTF8TEXT("");
149 Если (!IsCellFormat(Format))
151   Если (Num() == 1)
153     Операция — Builder << UTF8TEXT("array{")
154     Записывает в Terminator значение UTF8TEXT("}")
156   Иначе
158     Операция — Builder << UTF8TEXT('(')
159     Записывает в Terminator значение UTF8TEXT(")")
163 Объявляет — FUtf8StringView Separator = UTF8TEXT("");
164 Перебор — for (VValue Element : *this)
166   Операция — Builder << Separator
167   Записывает в Separator значение UTF8TEXT(", ")
169   Вызывает Element.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
172 Операция — Builder << Terminator
```

<a id="sym-1248835"></a>

## Verse::VArrayBase::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 175 · function

```
TSharedPtr<FJsonValue> Verse::VArrayBase::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 175–239

```
177 Если (Num() == 0)
179   Возвращает MakeShared<FJsonValueArray>(TArray<TSharedPtr<FJsonValue>>{})
181 Объявляет — EArrayType ArrayType = GetArrayType();
182 Если (ArrayType == EArrayType::Char8)
184   Возвращает MakeShared<FJsonValueString>(FString{AsStringView()})
186 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonArray;
187 Вызывает JsonArray.Reserve(Num())
188 Выбор ветви — switch (ArrayType)
190   Ветка EArrayType::None
191     Выходит из ближайшего цикла или switch — break;
192   Ветка EArrayType::VValue
194     Объявляет — bool bAllChar = Num() != 0;
195     Объявляет — TUtf8StringBuilder<256> Builder;
196     Цикл — for (auto I = GetData<VValue>(), Last = I + Num(); I != Last; ++I)
198       Если (I->IsChar())
200         Если (bAllChar)
202           Вызывает Builder.AppendChar(I->AsChar())
205       Иначе
207         Записывает в bAllChar значение false
209       Объявляет — TSharedPtr<FJsonValue> JsonValue = I->ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
210       Если (!JsonValue)
212         Возвращает nullptr
214       Вызывает JsonArray.Emplace(::MoveTemp(JsonValue))
216     Если (bAllChar)
218       Возвращает MakeShared<FJsonValueString>(FString(Builder))
220     Выходит из ближайшего цикла или switch — break;
222   Ветка EArrayType::Int32
223     Цикл — for (auto I = GetData<int32>(), Last = I + Num(); I != Last; ++I)
225       Вызывает JsonArray.Emplace(MakeShared<FJsonValueNumber>(*I))
227     Выходит из ближайшего цикла или switch — break;
228   Ветка EArrayType::Char32
229     Цикл — for (auto I = GetData<UTF32CHAR>(), Last = I + Num(); I != Last; ++I)
231       Вызывает JsonArray.Emplace(MakeShared<FJsonValueNumber>(*I))
233     Выходит из ближайшего цикла или switch — break;
234   Ветка EArrayType::Char8
235   Ветка default
236     Вызывает VERSE_UNREACHABLE()
238 Возвращает MakeShared<FJsonValueArray>(::MoveTemp(JsonArray))
```

<a id="sym-1248836"></a>

## Verse::VArrayBase::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 241 · function

```
void Verse::VArrayBase::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 241–274

```
243 Объявляет — uint32 NumValues = Num();
244 Вызывает Visitor.Visit(NumValues, TEXT("NumValues"))
246 Объявляет — std::underlying_type_t<EArrayType> ArrayType = static_cast<std::underlying_type_t<EArrayType>>(GetArrayType());
247 Если (NumValues == 0)
249   Записывает в ArrayType значение static_cast<std::underlying_type_t<EArrayType>>(EArrayType::None)
251 Вызывает Visitor.Visit(ArrayType, TEXT("ArrayType"))
253 Объявляет — auto VisitElements = [](VBuffer Buffer, FStructuredArchiveVisitor& Visitor) { if (Buffer.GetArrayType() != EArrayType::VValue) { Visitor.VisitBulkData(Buffer.GetData(), Buffer.ByteLength(), TEXT("Elements")); } else { Visitor.Visit(Buffer.GetData<TWriteBarrier<VValue>>(), Buffer.Num(), TEXT("Elements")); } };
264 Если (Visitor.IsLoading() && NumValues)
266   Объявляет — VBuffer NewBuffer = VBuffer(Context, NumValues, EArrayType{ArrayType});
267   Вызывает VisitElements(NewBuffer, Visitor)
268   Вызывает SetBufferWithStoreBarrier(Context, NewBuffer)
270 Иначе
272   Вызывает VisitElements(Buffer.Get(), Visitor)
```

<a id="sym-1248837"></a>

## Verse::VArrayBase::SerializeImpl::__anon8eb404a10202

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 253 · function

```
Verse::VArrayBase::SerializeImpl::__anon8eb404a10202(VBuffer Buffer, FStructuredArchiveVisitor& Visitor)
```

Лямбда AST · строки 253–262

```
253 Захват лямбды — []
254 Если (Buffer.GetArrayType() != EArrayType::VValue)
256   Вызывает Visitor.VisitBulkData(Buffer.GetData(), Buffer.ByteLength(), TEXT("Elements"))
258 Иначе
260   Вызывает Visitor.Visit(Buffer.GetData<TWriteBarrier<VValue>>(), Buffer.Num(), TEXT("Elements"))
```

<a id="sym-1248838"></a>

## Verse::VArrayBase::begin

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 276 · function

```
VArrayBase::FConstIterator Verse::VArrayBase::begin() const
```

AST · строки 276–293

```
278 Выбор ветви — switch (GetArrayType())
280   Ветка EArrayType::None
281     Возвращает GetData()
282   Ветка EArrayType::VValue
283     Возвращает GetData<TWriteBarrier<VValue>>()
284   Ветка EArrayType::Int32
285     Возвращает GetData<int32>()
286   Ветка EArrayType::Char8
287     Возвращает GetData<UTF8CHAR>()
288   Ветка EArrayType::Char32
289     Возвращает GetData<UTF32CHAR>()
290   Ветка default
291     Вызывает V_DIE("Unhandled EArrayType encountered!")
```

<a id="sym-1248839"></a>

## Verse::VArrayBase::end

Source/Runtime/CoreUObject/Private/VerseVM/VVMArrayBase.cpp, строка 295 · function

```
VArrayBase::FConstIterator Verse::VArrayBase::end() const
```

AST · строки 295–312

```
297 Выбор ветви — switch (GetArrayType())
299   Ветка EArrayType::None
300     Возвращает GetData()
301   Ветка EArrayType::VValue
302     Возвращает GetData<TWriteBarrier<VValue>>() + Num()
303   Ветка EArrayType::Int32
304     Возвращает GetData<int32>() + Num()
305   Ветка EArrayType::Char8
306     Возвращает GetData<UTF8CHAR>() + Num()
307   Ветка EArrayType::Char32
308     Возвращает GetData<UTF32CHAR>() + Num()
309   Ветка default
310     Вызывает V_DIE("Unhandled EArrayType encountered!")
```

<a id="sym-1248840"></a>

## Verse::__anon865d40db0111::AttributeFromVValue

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.cpp, строка 24 · function

```
AUTORTFM_DISABLE TSharedPtr<CAttributeValue> Verse::__anon865d40db0111::AttributeFromVValue(FAllocationContext Context,VValue AttributeValue)
```

AST · строки 24–107

```
26 Если (AttributeValue.IsLogic())
28   Возвращает MakeShared<CAttributeLogicValue>(AttributeValue.AsBool())
30 Иначе
30   Если (AttributeValue.IsInt())
32     Возвращает MakeShared<CAttributeIntValue>(AttributeValue.AsInt32())
34   Иначе
34     Если (AttributeValue.IsFloat())
36       Возвращает MakeShared<CAttributeFloatValue>(AttributeValue.AsFloat().AsDouble())
38     Иначе
38       Если (VClass* AttributeType = AttributeValue.DynamicCast<VClass>())
40         Объявляет — TSharedPtr<CAttributeTypeValue> TypePayload = MakeShared<CAttributeTypeValue>();
41         Записывает в TypePayload->TypeName значение FString(AttributeType->GetBaseName().AsStringView())
42         Записывает в TypePayload->FullTypeName значение TypePayload->TypeName
43         Возвращает TypePayload
45       Иначе
45         Если (VValueObject* AttributeClass = AttributeValue.DynamicCast<VValueObject>())
47           Объявляет — VEmergentType* EmergentType = AttributeClass->GetEmergentType();
49           Объявляет — TSharedPtr<CAttributeClassValue> ClassPayload = MakeShared<CAttributeClassValue>();
50           Записывает в ClassPayload->ClassType значение StaticCastSharedPtr<CAttributeTypeValue>(AttributeFromVValue(Context, *EmergentType->Type))
51           Цикл — for (VShape::FieldsMap::TIterator I = EmergentType->Shape->CreateFieldsIterator(); I; ++I)
53             Если (I->Value.Type == EFieldType::Offset)
55               Объявляет — VUniqueString& Name = *I->Key;
56               Объявляет — FOpResult Result = AttributeClass->LoadField(Context, Name);
57               Вызывает V_DIE_UNLESS(Result.IsReturn())
58               Вызывает ClassPayload->Value.Emplace(FName(Verse::Names::RemoveQualifier(Name.AsStringView())), AttributeFromVValue(Context, Result.Value))
61           Возвращает ClassPayload
63         Иначе
63           Если (AttributeValue.IsUObject())
65             Объявляет — UObject* AttributeUObject = AttributeValue.AsUObject();
66             Объявляет — VClass* Class = UVerseClass::GetVerseClass(Context, AttributeUObject->GetClass());
67             Объявляет — VShape* Shape = UVerseClass::GetShape(Context, AttributeUObject->GetClass());
69             Объявляет — TSharedPtr<CAttributeClassValue> ClassPayload = MakeShared<CAttributeClassValue>();
70             Записывает в ClassPayload->ClassType значение StaticCastSharedPtr<CAttributeTypeValue>(AttributeFromVValue(Context, *Class))
71             Цикл — for (VShape::FieldsMap::TIterator I = Shape->CreateFieldsIterator(); I; ++I)
73               Объявляет — VUniqueString& Name = *I->Key;
74               Объявляет — FOpResult Result = UVerseClass::LoadField(Context, AttributeUObject, &I->Value);
75               Если (!Result.IsReturn())
77                 Переходит к следующей итерации — continue;
79               Вызывает ClassPayload->Value.Emplace(FName(Verse::Names::RemoveQualifier(Name.AsStringView())), AttributeFromVValue(Context, Result.Value))
81             Возвращает ClassPayload
83           Иначе
83             Если (VArray* AttributeArray = AttributeValue.DynamicCast<VArray>())
85               Если (TOptional<FUtf8String> MaybeString = AttributeArray->AsOptionalUtf8String())
87                 Возвращает MakeShared<CAttributeStringValue>(FString(*MaybeString))
89               Иначе
91                 Объявляет — TSharedPtr<CAttributeArrayValue> ArrayPayload = MakeShared<CAttributeArrayValue>();
92                 Цикл — for (int32 I = 0; I < AttributeArray->Num(); I++)
94                   Вызывает ArrayPayload->Value.Add(AttributeFromVValue(Context, AttributeArray->GetValue(I)))
96                 Возвращает ArrayPayload
99             Иначе
99               Если (VOption* AttributeOption = AttributeValue.DynamicCast<VOption>())
101                 Возвращает AttributeFromVValue(Context, AttributeOption->GetValue())
103               Иначе
105                 Возвращает nullptr
```

<a id="sym-1248841"></a>

## Verse::__anon865d40db0111::InvokeAttributeHandler

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.cpp, строка 110 · function

```
void Verse::__anon865d40db0111::InvokeAttributeHandler(FAllocationContext Context,VValue AttributeValue,TArray<FString> & OutErrors,VerseDefinitionType && VerseDefinition)
```

AST · строки 110–137

```
112 Объявляет — TSharedPtr<CAttributeValue> Payload = AttributeFromVValue(Context, AttributeValue);
113 Если (!Payload)
115   Вызывает OutErrors.Add(FString::Printf(TEXT("Unexpected value for attribute: %s"), *FString(AttributeValue.ToString(Context, EValueStringFormat::Cells))))
116   Завершает вызов без значения
119 Объявляет — FName AttributeName;
120 Если (Payload->Type == EAttributeValueType::Type)
122   Записывает в AttributeName значение FName(static_cast<CAttributeTypeValue*>(Payload.Get())->TypeName)
124 Иначе
124   Если (Payload->Type == EAttributeValueType::Class)
126     Записывает в AttributeName значение FName(static_cast<CAttributeClassValue*>(Payload.Get())->ClassType->TypeName)
129 Объявляет — ICustomAttributeHandler* Handler = ICustomAttributeHandler::FindHandlerForAttribute(AttributeName);
130 Если (!Handler)
132   Вызывает OutErrors.Add(FString::Printf(TEXT("No custom handler for attribute: %s"), *AttributeName.ToString()))
133   Завершает вызов без значения
136 Вызывает Handler->ProcessAttribute(*Payload, VerseDefinition, OutErrors)
```

<a id="sym-1248842"></a>

## Verse::FClassAttribute::ApplyClassAttribute

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.cpp, строка 141 · function

```
void Verse::FClassAttribute::ApplyClassAttribute(FAllocationContext Context,VValue AttributeValue,VClass & Class,UStruct * Struct,TArray<FString> & OutErrors)
```

AST · строки 141–144

```
143 Вызывает InvokeAttributeHandler(Context, AttributeValue, OutErrors, FClassDefinition(Struct))
```

<a id="sym-1248843"></a>

## Verse::FClassEntryAttributeElement::FClassEntryAttributeElement

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.cpp, строка 146 · function

```
Verse::FClassEntryAttributeElement::FClassEntryAttributeElement(FProperty * InUeDefinition)
```

AST · строки 146–149

```
147 Инициализирует — : UeDefinition(InUeDefinition)
148 Пустое тело функции.
```

<a id="sym-1248844"></a>

## Verse::FClassEntryAttributeElement::Apply

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.cpp, строка 151 · function

```
void Verse::FClassEntryAttributeElement::Apply(FAllocationContext Context,VValue AttributeValue,VArchetype::VEntry & Entry,TArray<FString> & OutErrors) const
```

AST · строки 151–169

```
153 Объявляет — FDataDefinition::EKind DataDefinitionKind = EnumHasAnyFlags(Entry.Flags, EArchetypeEntryFlags::Var) ? FDataDefinition::EKind::Variable : FDataDefinition::EKind::Constant;
155 Объявляет — FProperty* UeProperty = UeDefinition;
159 Если (FVRestValueProperty* VerseProperty = CastField<FVRestValueProperty>(UeProperty))
161   Записывает в UeProperty значение VerseProperty->GetOrCreateLegacyProperty(Context)
164 Объявляет — const bool bIsAccessibleFromEngineGameplay = EnumHasAnyFlags(Entry.Flags, EArchetypeEntryFlags::AccessibleFromEngineGameplay);
165 Объявляет — const bool bHasNativeRepresentation = EnumHasAnyFlags(Entry.Flags, EArchetypeEntryFlags::NativeRepresentation);
167 Объявляет — FDataDefinition VerseDefinition(UeProperty, DataDefinitionKind, bIsAccessibleFromEngineGameplay, bHasNativeRepresentation);
168 Вызывает InvokeAttributeHandler(Context, AttributeValue, OutErrors, VerseDefinition)
```

<a id="sym-1248845"></a>

## Verse::FClassAttribute::ApplyClassAttribute

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.h, строка 25 · prototype

```
void Verse::FClassAttribute::ApplyClassAttribute(FAllocationContext Context,VValue AttributeValue,VClass & Class,UStruct * Struct,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248842)

<a id="sym-1248846"></a>

## Verse::FClassEntryAttributeElement::FClassEntryAttributeElement

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.h, строка 30 · prototype

```
Verse::FClassEntryAttributeElement::FClassEntryAttributeElement(FProperty * InUeDefinition)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248843)

<a id="sym-1248847"></a>

## Verse::FClassEntryAttributeElement::Apply

Source/Runtime/CoreUObject/Private/VerseVM/VVMAttribute.h, строка 32 · prototype

```
void Verse::FClassEntryAttributeElement::Apply(FAllocationContext Context,VValue AttributeValue,VArchetype::VEntry & Entry,TArray<FString> & OutErrors) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248844)

<a id="sym-1248848"></a>

## Verse::ToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecode.cpp, строка 21 · function

```
const char * Verse::ToString(Verse::EOpcode Opcode)
```

AST · строки 21–24

```
23 Возвращает Ops[static_cast<size_t>(Opcode)].Name
```

<a id="sym-1248849"></a>

## Verse::GetLocation

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecode.cpp, строка 26 · function

```
const Verse::FLocation * Verse::GetLocation(FOpLocation * First,FOpLocation * Last,uint32 OpOffset)
```

AST · строки 26–46

```
28 Если (First == Last)
30   Возвращает nullptr
32 Цикл — for (auto I = First + (Last - First) / 2; I != First; I = First + (Last - First) / 2)
36   Если (I->Begin > OpOffset)
38     Записывает в Last значение I
40   Иначе
42     Записывает в First значение I
45 Возвращает &First->Location
```

<a id="sym-1248850"></a>

## Verse::BytecodeAnalysis::ComputeJumpTargets

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 21 · function

```
TSet<uint32> Verse::BytecodeAnalysis::ComputeJumpTargets(VProcedure & Procedure)
```

AST · строки 21–130

```
23 Объявляет — TSet<uint32> Targets;
25 Вызывает DispatchOps(Procedure, [&](FOp& CurrentOp) { bool bHandled = true; EOpcode Opcode = CurrentOp.Opcode; auto AddOffset = [&](FLabelOffset& LabelOffset, const TCHAR* Name) { // Make sure this analysis and IsBranch stay in sync. V_DIE_UNLESS( IsBranch(Opcode) || Opcode == EOpcode::BeginFailureContext || Opcode == EOpcode::EndFailureContext || Opcode == EOpcode::BeginTask); Targets.Add(Procedure.BytecodeOffset(LabelOffset.GetLabeledPC())); }; switch (Opcode) { case EOpcode::Jump: static_cast<FOpJump&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::JumpIfInitialized: static_cast<FOpJumpIfInitialized&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::Switch: static_cast<FOpSwitch&>(CurrentOp).ForEachJump([&](TOperandRange<FLabelOffset> LabelOffsets, const TCHAR* Name) { for (uint32 I = 0; I < LabelOffsets.Num; ++I) { AddOffset(Procedure.GetLabelsBegin()[LabelOffsets.Index + I], Name); } }); break; case EOpcode::LtFastFail: static_cast<FOpLtFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::LteFastFail: static_cast<FOpLteFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::GtFastFail: static_cast<FOpGtFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::GteFastFail: static_cast<FOpGteFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::EqFastFail: static_cast<FOpEqFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::NeqFastFail: static_cast<FOpNeqFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::ArrayIndexFastFail: static_cast<FOpArrayIndexFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::TypeCastFastFail: static_cast<FOpTypeCastFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::QueryFastFail: static_cast<FOpQueryFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::CanFastAppendToArrayFastFail: static_cast<FOpCanFastAppendToArrayFastFail&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::CreateField: static_cast<FOpCreateField&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::CreateFieldICValueObjectConstant: case EOpcode::CreateFieldICValueObjectField: case EOpcode::CreateFieldICNativeStruct: case EOpcode::CreateFieldICUObject: static_cast<FOpCreateField&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::BeginFailureContext: // We treat the failure PC as a jump target. static_cast<FOpBeginFailureContext&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::EndFastFailureContext: case EOpcode::EndFailureContext: // The label for this opcode is just to branch around the then/else during leniency. // We don't model this.
				break;
			case EOpcode::BeginTask:
				// The yield PC is jumped to by something, even though we don't know what will jump there. static_cast<FOpBeginTask&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::Yield: static_cast<FOpYield&>(CurrentOp).ForEachJump(AddOffset); break; case EOpcode::JumpIfDefaultSubObject: static_cast<FOpJumpIfDefaultSubObject&>(CurrentOp).ForEachJump(AddOffset); break; default: bHandled = false; break; } if (!bHandled) { CurrentOp.ForEachJump(Procedure, [Opcode](auto&, const TCHAR*) { V_DIE("Jumps for opcode %hs should be handled above. Don't forget to also handle them below in `MakeBytecodeCFG`.", ToString(Opcode)); }); } })
124 Цикл — for (auto I = Procedure.GetUnwindEdgesBegin(), Last = Procedure.GetUnwindEdgesEnd(); I != Last; ++I)
126   Вызывает Targets.Add(Procedure.BytecodeOffset(I->OnUnwind.GetLabeledPC()))
129 Возвращает Targets
```

<a id="sym-1248851"></a>

## Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 25 · function

```
Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102(FOp& CurrentOp)
```

Лямбда AST · строки 25–122

```
25 Захват лямбды — [&]
26 Объявляет — bool bHandled = true;
28 Объявляет — EOpcode Opcode = CurrentOp.Opcode;
30 Объявляет — auto AddOffset = [&](FLabelOffset& LabelOffset, const TCHAR* Name) { // Make sure this analysis and IsBranch stay in sync. V_DIE_UNLESS( IsBranch(Opcode) || Opcode == EOpcode::BeginFailureContext || Opcode == EOpcode::EndFailureContext || Opcode == EOpcode::BeginTask); Targets.Add(Procedure.BytecodeOffset(LabelOffset.GetLabeledPC())); };
37 Выбор ветви — switch (Opcode)
39   Ветка EOpcode::Jump
40     Вызывает static_cast<FOpJump&>(CurrentOp).ForEachJump(AddOffset)
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EOpcode::JumpIfInitialized
43     Вызывает static_cast<FOpJumpIfInitialized&>(CurrentOp).ForEachJump(AddOffset)
44     Выходит из ближайшего цикла или switch — break;
45   Ветка EOpcode::Switch
46     Вызывает static_cast<FOpSwitch&>(CurrentOp).ForEachJump([&](TOperandRange<FLabelOffset> LabelOffsets, const TCHAR* Name) { for (uint32 I = 0; I < LabelOffsets.Num; ++I) { AddOffset(Procedure.GetLabelsBegin()[LabelOffsets.Index + I], Name); } })
52     Выходит из ближайшего цикла или switch — break;
53   Ветка EOpcode::LtFastFail
54     Вызывает static_cast<FOpLtFastFail&>(CurrentOp).ForEachJump(AddOffset)
55     Выходит из ближайшего цикла или switch — break;
56   Ветка EOpcode::LteFastFail
57     Вызывает static_cast<FOpLteFastFail&>(CurrentOp).ForEachJump(AddOffset)
58     Выходит из ближайшего цикла или switch — break;
59   Ветка EOpcode::GtFastFail
60     Вызывает static_cast<FOpGtFastFail&>(CurrentOp).ForEachJump(AddOffset)
61     Выходит из ближайшего цикла или switch — break;
62   Ветка EOpcode::GteFastFail
63     Вызывает static_cast<FOpGteFastFail&>(CurrentOp).ForEachJump(AddOffset)
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EOpcode::EqFastFail
66     Вызывает static_cast<FOpEqFastFail&>(CurrentOp).ForEachJump(AddOffset)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка EOpcode::NeqFastFail
69     Вызывает static_cast<FOpNeqFastFail&>(CurrentOp).ForEachJump(AddOffset)
70     Выходит из ближайшего цикла или switch — break;
71   Ветка EOpcode::ArrayIndexFastFail
72     Вызывает static_cast<FOpArrayIndexFastFail&>(CurrentOp).ForEachJump(AddOffset)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EOpcode::TypeCastFastFail
75     Вызывает static_cast<FOpTypeCastFastFail&>(CurrentOp).ForEachJump(AddOffset)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EOpcode::QueryFastFail
78     Вызывает static_cast<FOpQueryFastFail&>(CurrentOp).ForEachJump(AddOffset)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EOpcode::CanFastAppendToArrayFastFail
81     Вызывает static_cast<FOpCanFastAppendToArrayFastFail&>(CurrentOp).ForEachJump(AddOffset)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка EOpcode::CreateField
84     Вызывает static_cast<FOpCreateField&>(CurrentOp).ForEachJump(AddOffset)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EOpcode::CreateFieldICValueObjectConstant
87   Ветка EOpcode::CreateFieldICValueObjectField
88   Ветка EOpcode::CreateFieldICNativeStruct
89   Ветка EOpcode::CreateFieldICUObject
90     Вызывает static_cast<FOpCreateField&>(CurrentOp).ForEachJump(AddOffset)
91     Выходит из ближайшего цикла или switch — break;
92   Ветка EOpcode::BeginFailureContext
94     Вызывает static_cast<FOpBeginFailureContext&>(CurrentOp).ForEachJump(AddOffset)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка EOpcode::EndFastFailureContext
97   Ветка EOpcode::EndFailureContext
100     Выходит из ближайшего цикла или switch — break;
101   Ветка EOpcode::BeginTask
103     Вызывает static_cast<FOpBeginTask&>(CurrentOp).ForEachJump(AddOffset)
104     Выходит из ближайшего цикла или switch — break;
105   Ветка EOpcode::Yield
106     Вызывает static_cast<FOpYield&>(CurrentOp).ForEachJump(AddOffset)
107     Выходит из ближайшего цикла или switch — break;
108   Ветка EOpcode::JumpIfDefaultSubObject
109     Вызывает static_cast<FOpJumpIfDefaultSubObject&>(CurrentOp).ForEachJump(AddOffset)
110     Выходит из ближайшего цикла или switch — break;
111   Ветка default
112     Записывает в bHandled значение false
113     Выходит из ближайшего цикла или switch — break;
116 Если (!bHandled)
118   Вызывает CurrentOp.ForEachJump(Procedure, [Opcode](auto&, const TCHAR*) { V_DIE("Jumps for opcode %hs should be handled above. Don't forget to also handle them below in `MakeBytecodeCFG`.", ToString(Opcode)); })
```

<a id="sym-1248852"></a>

## Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102::__anon5efe05ba0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 30 · function

```
Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102::__anon5efe05ba0202(FLabelOffset& LabelOffset, const TCHAR* Name)
```

Лямбда AST · строки 30–35

```
30 Захват лямбды — [&]
32 Вызывает V_DIE_UNLESS( IsBranch(Opcode) || Opcode == EOpcode::BeginFailureContext || Opcode == EOpcode::EndFailureContext || Opcode == EOpcode::BeginTask)
34 Вызывает Targets.Add(Procedure.BytecodeOffset(LabelOffset.GetLabeledPC()))
```

<a id="sym-1248853"></a>

## Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102::__anon5efe05ba0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 46 · function

```
Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102::__anon5efe05ba0302(TOperandRange<FLabelOffset> LabelOffsets, const TCHAR* Name)
```

Лямбда AST · строки 46–51

```
46 Захват лямбды — [&]
47 Цикл — for (uint32 I = 0; I < LabelOffsets.Num; ++I)
49   Вызывает AddOffset(Procedure.GetLabelsBegin()[LabelOffsets.Index + I], Name)
```

<a id="sym-1248854"></a>

## Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102::__anon5efe05ba0402

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 118 · function

```
Verse::BytecodeAnalysis::ComputeJumpTargets::__anon5efe05ba0102::__anon5efe05ba0402(auto&, const TCHAR*)
```

Лямбда AST · строки 118–120

```
118 Захват лямбды — [Opcode]
119 Вызывает V_DIE("Jumps for opcode %hs should be handled above. Don't forget to also handle them below in `MakeBytecodeCFG`.", ToString(Opcode))
```

<a id="sym-1248855"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 132 · function

```
TUniquePtr<FCFG> Verse::BytecodeAnalysis::MakeBytecodeCFG(VProcedure & Procedure)
```

AST · строки 132–417

```
134 Объявляет — TSet<uint32> JumpTargets = ComputeJumpTargets(Procedure);
135 Объявляет — TUniquePtr<FCFG> CFG(new FCFG{});
136 Объявляет — TUniquePtr<FBasicBlock> CurrentBlock;
137 Объявляет — bool bNextInstructionStartsNewBlock = true;
138 Вызывает DispatchOps(Procedure, [&](FOp& Op) { uint32 Offset = Procedure.BytecodeOffset(Op); if (bNextInstructionStartsNewBlock || JumpTargets.Contains(Offset)) { if (CurrentBlock) { CFG->Blocks.Push(::MoveTemp(CurrentBlock)); } CurrentBlock = MakeUnique<FBasicBlock>(); bNextInstructionStartsNewBlock = false; } CurrentBlock->Bytecodes.Push(Offset); if (IsBranch(Op.Opcode) || IsTerminal(Op.Opcode)) { bNextInstructionStartsNewBlock = true; } })
158 Вызывает CFG->Blocks.Push(::MoveTemp(CurrentBlock))
160 Цикл — for (FBlockIndex I = 0; I < CFG->NumBlocks(); ++I)
162   Объявляет — FBasicBlock* Block = CFG->Blocks[I].Get();
163   Записывает в Block->Index значение I
166 Объявляет — auto FindBlock = [&](FOp* Op) -> FBasicBlock& { return CFG->GetJumpTarget(Procedure.BytecodeOffset(Op)); };
171 Цикл — for (FBlockIndex I = 0; I < CFG->NumBlocks(); ++I)
173   Объявляет — FBasicBlock* Block = CFG->Blocks[I].Get();
175   Объявляет — auto AppendSuccessor = [&](FBasicBlock& Successor) { if (!Block->Successors.Contains(&Successor)) { Block->Successors.Push(&Successor); } if (!Successor.Predecessors.Contains(Block)) { Successor.Predecessors.Push(Block); } };
187   Объявляет — FOp* LastOp = Procedure.GetPCForOffset(Block->Last());
188   Выбор ветви — switch (LastOp->Opcode)
190     Ветка EOpcode::Jump
191       Вызывает AppendSuccessor(FindBlock(static_cast<FOpJump*>(LastOp)->JumpOffset.GetLabeledPC()))
192       Выходит из ближайшего цикла или switch — break;
193     Ветка EOpcode::JumpIfInitialized
194       Вызывает AppendSuccessor(FindBlock(static_cast<FOpJumpIfInitialized*>(LastOp)->JumpOffset.GetLabeledPC()))
195       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
196       Выходит из ближайшего цикла или switch — break;
197     Ветка EOpcode::LtFastFail
198       Вызывает AppendSuccessor(FindBlock(static_cast<FOpLtFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
199       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
200       Выходит из ближайшего цикла или switch — break;
201     Ветка EOpcode::LteFastFail
202       Вызывает AppendSuccessor(FindBlock(static_cast<FOpLteFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
203       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
204       Выходит из ближайшего цикла или switch — break;
205     Ветка EOpcode::GtFastFail
206       Вызывает AppendSuccessor(FindBlock(static_cast<FOpGtFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
207       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
208       Выходит из ближайшего цикла или switch — break;
209     Ветка EOpcode::GteFastFail
210       Вызывает AppendSuccessor(FindBlock(static_cast<FOpGteFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
211       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
212       Выходит из ближайшего цикла или switch — break;
213     Ветка EOpcode::EqFastFail
214       Вызывает AppendSuccessor(FindBlock(static_cast<FOpEqFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
215       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
216       Выходит из ближайшего цикла или switch — break;
217     Ветка EOpcode::NeqFastFail
218       Вызывает AppendSuccessor(FindBlock(static_cast<FOpNeqFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
219       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
220       Выходит из ближайшего цикла или switch — break;
221     Ветка EOpcode::ArrayIndexFastFail
222       Вызывает AppendSuccessor(FindBlock(static_cast<FOpArrayIndexFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
223       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
224       Выходит из ближайшего цикла или switch — break;
225     Ветка EOpcode::TypeCastFastFail
226       Вызывает AppendSuccessor(FindBlock(static_cast<FOpTypeCastFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
227       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
228       Выходит из ближайшего цикла или switch — break;
229     Ветка EOpcode::QueryFastFail
230       Вызывает AppendSuccessor(FindBlock(static_cast<FOpQueryFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
231       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
232       Выходит из ближайшего цикла или switch — break;
233     Ветка EOpcode::CanFastAppendToArrayFastFail
234       Вызывает AppendSuccessor(FindBlock(static_cast<FOpCanFastAppendToArrayFastFail*>(LastOp)->OnFailure.GetLabeledPC()))
235       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
236       Выходит из ближайшего цикла или switch — break;
237     Ветка EOpcode::CreateField
238     Ветка EOpcode::CreateFieldICValueObjectConstant
239     Ветка EOpcode::CreateFieldICValueObjectField
240     Ветка EOpcode::CreateFieldICNativeStruct
241     Ветка EOpcode::CreateFieldICUObject
242       Вызывает AppendSuccessor(FindBlock(static_cast<FOpCreateField*>(LastOp)->OnFailure.GetLabeledPC()))
243       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
244       Выходит из ближайшего цикла или switch — break;
245     Ветка EOpcode::Switch
247       Объявляет — TOperandRange<FLabelOffset> LabelOffsets = static_cast<FOpSwitch*>(LastOp)->JumpOffsets;
248       Цикл — for (uint32 J = 0; J < LabelOffsets.Num; ++J)
250         Вызывает AppendSuccessor(FindBlock(Procedure.GetLabelsBegin()[LabelOffsets.Index + J].GetLabeledPC()))
252       Выходит из ближайшего цикла или switch — break;
254     Ветка EOpcode::EndTask
255       Выходит из ближайшего цикла или switch — break;
256     Ветка EOpcode::Yield
259       Вызывает AppendSuccessor(FindBlock(static_cast<FOpYield*>(LastOp)->ResumeOffset.GetLabeledPC()))
260       Выходит из ближайшего цикла или switch — break;
261     Ветка EOpcode::JumpIfDefaultSubObject
262       Вызывает AppendSuccessor(FindBlock(static_cast<FOpJumpIfDefaultSubObject*>(LastOp)->OnDefaultSubObject.GetLabeledPC()))
263       Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
264       Выходит из ближайшего цикла или switch — break;
265     Ветка default
266       Если (MightFallThrough(LastOp->Opcode))
268         Вызывает AppendSuccessor(*CFG->Blocks[I + 1])
270       Выходит из ближайшего цикла или switch — break;
278 Объявляет — FBitArray VisitedBlocks;
279 Вызывает VisitedBlocks.Init(false, CFG->NumBlocks())
281 Объявляет — TArray<TOptional<TArray<FFailureContext*>>> FailureContextsAtHead;
282 Вызывает FailureContextsAtHead.SetNum(CFG->NumBlocks())
283 Записывает в FailureContextsAtHead[0] значение TArray<FFailureContext*>()
285 Объявляет — TArray<FBasicBlock*> Worklist;
286 Вызывает Worklist.Push(CFG->Blocks[0].Get())
288 Объявляет — auto GetOrCreateFailureContext = [&](FFailureContextId Id, FOp* FailurePC, FFailureContext* Parent) { if (Id.Id >= CFG->FailureContexts.Num()) { CFG->FailureContexts.SetNum(Id.Id + 1); } TUniquePtr<FFailureContext>& FailureContext = CFG->FailureContexts[Id.Id]; if (FailureContext) { V_DIE_UNLESS(FailureContext->Parent == Parent); V_DIE_UNLESS(FailureContext->FailurePC == FailurePC); return FailureContext.Get(); } FailureContext = MakeUnique<FFailureContext>(Id, FailurePC, Parent); return FailureContext.Get(); };
304 Объявляет — auto MergeInto = [&](const TArray<FFailureContext*>& FailureContexts, FBasicBlock* Block) { Worklist.Push(Block); TOptional<TArray<FFailureContext*>>& IncomingFailureContexts = FailureContextsAtHead[Block->Index]; if (!IncomingFailureContexts) { IncomingFailureContexts = FailureContexts; } else { V_DIE_UNLESS(IncomingFailureContexts.GetValue() == FailureContexts); } };
317 Цикл с условием — while (Worklist.Num())
319   Объявляет — FBasicBlock* Block = Worklist.Pop();
320   Если (VisitedBlocks[Block->Index])
322     Переходит к следующей итерации — continue;
324   Записывает в VisitedBlocks[Block->Index] значение true
326   Объявляет — TOptional<TArray<FFailureContext*>>& OptionalFailureContexts = FailureContextsAtHead[Block->Index];
327   Вызывает V_DIE_UNLESS(OptionalFailureContexts)
329   Объявляет — TArray<FFailureContext*> FailureContexts = OptionalFailureContexts.GetValue();
331   Перебор — for (uint32 InstOffset : Block->Bytecodes)
333     Объявляет — FOp* Op = Procedure.GetPCForOffset(InstOffset);
335     Объявляет — auto AddInstToFailureContextMap = [&] { if (FailureContexts.Num()) { CFG->BytecodeOffsetToFailureContext.Add(InstOffset, FailureContexts.Last()); } };
346     Выбор ветви — switch (Op->Opcode)
348       Ветка EOpcode::BeginFailureContext
350         Вызывает AddInstToFailureContextMap()
351         Объявляет — FOpBeginFailureContext* BeginOp = static_cast<FOpBeginFailureContext*>(Op);
355         Вызывает MergeInto(FailureContexts, &CFG->GetJumpTarget(Procedure.BytecodeOffset(BeginOp->OnFailure.GetLabeledPC())))
357         Объявляет — FFailureContext* Parent = FailureContexts.Num() ? FailureContexts.Last() : nullptr;
358         Вызывает FailureContexts.Push(GetOrCreateFailureContext(BeginOp->Id, BeginOp->OnFailure.GetLabeledPC(), Parent))
359         Выходит из ближайшего цикла или switch — break;
361       Ветка EOpcode::EndFailureContext
363         Объявляет — FOpEndFailureContext* EndOp = static_cast<FOpEndFailureContext*>(Op);
364         Вызывает V_DIE_UNLESS(FailureContexts.Last()->Id == EndOp->Id)
365         Вызывает FailureContexts.Pop()
367         Вызывает AddInstToFailureContextMap()
368         Выходит из ближайшего цикла или switch — break;
370       Ветка EOpcode::BeginTask
372         Вызывает AddInstToFailureContextMap()
373         Объявляет — FOpBeginTask* BeginOp = static_cast<FOpBeginTask*>(Op);
374         Вызывает MergeInto(FailureContexts, &CFG->GetJumpTarget(Procedure.BytecodeOffset(BeginOp->OnYield.GetLabeledPC())))
375         Выходит из ближайшего цикла или switch — break;
377       Ветка default
378         Вызывает AddInstToFailureContextMap()
379         Выходит из ближайшего цикла или switch — break;
383   Перебор — for (FBasicBlock* Successor : Block->Successors)
385     Вызывает MergeInto(FailureContexts, Successor)
393 Объявляет — TArray<FTask> Tasks;
394 Вызывает DispatchOps(Procedure, [&](FOp& Op) { if (Tasks.Num()) { CFG->BytecodeOffsetToTask.Add(Procedure.BytecodeOffset(Op), Tasks.Last()); } if (Op.Opcode == EOpcode::BeginTask) { FOpBeginTask& BeginOp = static_cast<FOpBeginTask&>(Op); Tasks.Push(FTask{BeginOp.OnYield.GetLabeledPC()}); } if (Op.Opcode == EOpcode::EndTask) { // Tasks may be empty if the task is created via CallTask by the caller. // The EndTask for such a call is the last op of the function. if (!Tasks.IsEmpty()) { Tasks.Pop(); } } })
416 Возвращает CFG
```

<a id="sym-1248856"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0502

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 138 · function

```
Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0502(FOp& Op)
```

Лямбда AST · строки 138–156

```
138 Захват лямбды — [&]
139 Объявляет — uint32 Offset = Procedure.BytecodeOffset(Op);
140 Если (bNextInstructionStartsNewBlock || JumpTargets.Contains(Offset))
142   Если (CurrentBlock)
144     Вызывает CFG->Blocks.Push(::MoveTemp(CurrentBlock))
146   Записывает в CurrentBlock значение MakeUnique<FBasicBlock>()
147   Записывает в bNextInstructionStartsNewBlock значение false
150 Вызывает CurrentBlock->Bytecodes.Push(Offset)
152 Если (IsBranch(Op.Opcode) || IsTerminal(Op.Opcode))
154   Записывает в bNextInstructionStartsNewBlock значение true
```

<a id="sym-1248857"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0602

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 166 · function

```
FBasicBlock & Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0602(FOp* Op)
```

Лямбда AST · строки 166–168

```
166 Захват лямбды — [&]
167 Возвращает CFG->GetJumpTarget(Procedure.BytecodeOffset(Op))
```

<a id="sym-1248858"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0702

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 175 · function

```
Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0702(FBasicBlock& Successor)
```

Лямбда AST · строки 175–185

```
175 Захват лямбды — [&]
176 Если (!Block->Successors.Contains(&Successor))
178   Вызывает Block->Successors.Push(&Successor)
181 Если (!Successor.Predecessors.Contains(Block))
183   Вызывает Successor.Predecessors.Push(Block)
```

<a id="sym-1248859"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0802

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 288 · function

```
Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0802(FFailureContextId Id, FOp* FailurePC, FFailureContext* Parent)
```

Лямбда AST · строки 288–302

```
288 Захват лямбды — [&]
289 Если (Id.Id >= CFG->FailureContexts.Num())
291   Вызывает CFG->FailureContexts.SetNum(Id.Id + 1)
293 Объявляет — TUniquePtr<FFailureContext>& FailureContext = CFG->FailureContexts[Id.Id];
294 Если (FailureContext)
296   Вызывает V_DIE_UNLESS(FailureContext->Parent == Parent)
297   Вызывает V_DIE_UNLESS(FailureContext->FailurePC == FailurePC)
298   Возвращает FailureContext.Get()
300 Записывает в FailureContext значение MakeUnique<FFailureContext>(Id, FailurePC, Parent)
301 Возвращает FailureContext.Get()
```

<a id="sym-1248860"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0902

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 304 · function

```
Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0902(const TArray<FFailureContext*>& FailureContexts, FBasicBlock* Block)
```

Лямбда AST · строки 304–315

```
304 Захват лямбды — [&]
305 Вызывает Worklist.Push(Block)
306 Объявляет — TOptional<TArray<FFailureContext*>>& IncomingFailureContexts = FailureContextsAtHead[Block->Index];
307 Если (!IncomingFailureContexts)
309   Записывает в IncomingFailureContexts значение FailureContexts
311 Иначе
313   Вызывает V_DIE_UNLESS(IncomingFailureContexts.GetValue() == FailureContexts)
```

<a id="sym-1248861"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 335 · function

```
Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0a02
```

Лямбда AST · строки 335–340

```
335 Захват лямбды — [&]
336 Если (FailureContexts.Num())
338   Вызывает CFG->BytecodeOffsetToFailureContext.Add(InstOffset, FailureContexts.Last())
```

<a id="sym-1248862"></a>

## Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 394 · function

```
Verse::BytecodeAnalysis::MakeBytecodeCFG::__anon5efe05ba0b02(FOp& Op)
```

Лямбда AST · строки 394–413

```
394 Захват лямбды — [&]
395 Если (Tasks.Num())
397   Вызывает CFG->BytecodeOffsetToTask.Add(Procedure.BytecodeOffset(Op), Tasks.Last())
399 Если (Op.Opcode == EOpcode::BeginTask)
401   Объявляет — FOpBeginTask& BeginOp = static_cast<FOpBeginTask&>(Op);
402   Вызывает Tasks.Push(FTask{BeginOp.OnYield.GetLabeledPC()})
404 Если (Op.Opcode == EOpcode::EndTask)
408   Если (!Tasks.IsEmpty())
410     Вызывает Tasks.Pop()
```

<a id="sym-1248863"></a>

## Verse::BytecodeAnalysis::FCFG::GetJumpTarget

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 419 · function

```
FBasicBlock & Verse::BytecodeAnalysis::FCFG::GetJumpTarget(uint32 BytecodeOffset)
```

Границы Ctags · строки 419–427

```
421 Объявляет — uint32 Index = Algo::LowerBound(Blocks, BytecodeOffset, [&](const TUniquePtr<FBasicBlock>& Block, uint32 Offset) { return Block->Last() < Offset; });
424 Объявляет — FBasicBlock* Result = Blocks[Index].Get();
425 Вызывает V_DIE_UNLESS(Result->First() == BytecodeOffset)
426 Возвращает *Result
```

<a id="sym-1248864"></a>

## Verse::BytecodeAnalysis::FCFG::GetJumpTarget::__anon5efe05ba0c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 421 · function

```
Verse::BytecodeAnalysis::FCFG::GetJumpTarget::__anon5efe05ba0c02(const TUniquePtr<FBasicBlock>& Block, uint32 Offset)
```

Лямбда AST · строки 421–423

```
421 Захват лямбды — [&]
422 Возвращает Block->Last() < Offset
```

<a id="sym-1248865"></a>

## Verse::BytecodeAnalysis::FCFG::FindCurrentFailureContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 429 · function

```
FFailureContext * Verse::BytecodeAnalysis::FCFG::FindCurrentFailureContext(uint32 BytecodeOffset)
```

AST · строки 429–436

```
431 Если (FFailureContext** Result = BytecodeOffsetToFailureContext.Find(BytecodeOffset))
433   Возвращает *Result
435 Возвращает nullptr
```

<a id="sym-1248866"></a>

## Verse::BytecodeAnalysis::FCFG::FindCurrentTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 438 · function

```
FTask * Verse::BytecodeAnalysis::FCFG::FindCurrentTask(uint32 BytecodeOffset)
```

Возвращает результат BytecodeOffsetToTask.Find с аргументами BytecodeOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает BytecodeOffsetToTask.Find(BytecodeOffset)
```

<a id="sym-1248867"></a>

## Verse::BytecodeAnalysis::ForEachDef

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 444 · function

```
void Verse::BytecodeAnalysis::ForEachDef(VProcedure & Procedure,FOp * Op,FunctionType && Function)
```

AST · строки 444–452

```
446 Вызывает Op->ForEachReg(Procedure, [&](EOperandRole Role, FRegisterIndex Register) { if (IsAnyDef(Role)) { Function(Register); } })
```

<a id="sym-1248868"></a>

## Verse::BytecodeAnalysis::ForEachDef::__anon5efe05ba0d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 446 · function

```
Verse::BytecodeAnalysis::ForEachDef::__anon5efe05ba0d02(EOperandRole Role, FRegisterIndex Register)
```

Лямбда AST · строки 446–451

```
446 Захват лямбды — [&]
447 Если (IsAnyDef(Role))
449   Вызывает Function(Register)
```

<a id="sym-1248869"></a>

## Verse::BytecodeAnalysis::ForEachUse

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 455 · function

```
void Verse::BytecodeAnalysis::ForEachUse(VProcedure & Procedure,FOp * Op,FunctionType && Function)
```

AST · строки 455–463

```
457 Вызывает Op->ForEachReg(Procedure, [&](EOperandRole Role, FRegisterIndex Register) { if (IsAnyUse(Role)) { Function(Register); } })
```

<a id="sym-1248870"></a>

## Verse::BytecodeAnalysis::ForEachUse::__anon5efe05ba0e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 457 · function

```
Verse::BytecodeAnalysis::ForEachUse::__anon5efe05ba0e02(EOperandRole Role, FRegisterIndex Register)
```

Лямбда AST · строки 457–462

```
457 Захват лямбды — [&]
458 Если (IsAnyUse(Role))
460   Вызывает Function(Register)
```

<a id="sym-1248871"></a>

## Verse::BytecodeAnalysis::MayYield

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 468 · function

```
bool Verse::BytecodeAnalysis::MayYield(FOp & Op)
```

AST · строки 468–477

```
470 Объявляет — auto HandleOp = []<typename TOp>(TOp&) { return TOp::bYields; };
473 Объявляет — auto HandleOpCall = []<COpCall TOpCall>(TOpCall& Op) { return Op.bCalleeYields; };
476 Возвращает DispatchOp(Op, FOverloaded{HandleOp, HandleOpCall})
```

<a id="sym-1248872"></a>

## Verse::BytecodeAnalysis::FindUnwindPC

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 479 · function

```
FOp * Verse::BytecodeAnalysis::FindUnwindPC(VProcedure & Procedure,FOp & Op)
```

AST · строки 479–510

```
482 Объявляет — auto HandleOp = []<typename TOp>(TOp& Op) -> FOp* { return &Op + 1; };
485 Объявляет — auto HandleOpEndTask = [](FOpEndTask& Op) -> FOp* { return &Op; };
488 Объявляет — auto HandleOpYield = [](FOpYield& Op) { return Op.ResumeOffset.GetLabeledPC(); };
491 Объявляет — FOp* NextPC = DispatchOp(Op, FOverloaded{HandleOp, HandleOpEndTask, HandleOpYield});
492 Объявляет — uint32 BytecodeOffset = Procedure.BytecodeOffset(*NextPC);
494 Объявляет — auto UnwindEdges = TArrayView{Procedure.GetUnwindEdgesBegin(), static_cast<int32>(Procedure.NumUnwindEdges)};
495 Объявляет — auto IsBytecodeOffsetLessThanUnwindEdge = [](uint32 BytecodeOffset, const FUnwindEdge& Edge) { return BytecodeOffset <= Edge.Begin; // `FUnwindEdge` is exclusive on `Begin`. };
498 Объявляет — auto IsUnwindEdgeLessThanBytecodeOffset = [](const FUnwindEdge& Edge, uint32 BytecodeOffset) { return Edge.End < BytecodeOffset; // `FUnwindEdge` is inclusive on `End`. };
501 Объявляет — auto I = Algo::BinarySearch( UnwindEdges, BytecodeOffset, FOverloaded{IsBytecodeOffsetLessThanUnwindEdge, IsUnwindEdgeLessThanBytecodeOffset});
505 Если (I == INDEX_NONE)
507   Возвращает nullptr
509 Возвращает UnwindEdges[I].OnUnwind.GetLabeledPC()
```

<a id="sym-1248873"></a>

## Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba0f02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 485 · function

```
FOp * Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba0f02(FOpEndTask& Op)
```

Лямбда AST · строки 485–487

```
485 Захват лямбды — []
486 Возвращает &Op
```

<a id="sym-1248874"></a>

## Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba1002

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 488 · function

```
Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba1002(FOpYield& Op)
```

Лямбда AST · строки 488–490

```
488 Захват лямбды — []
489 Возвращает Op.ResumeOffset.GetLabeledPC()
```

<a id="sym-1248875"></a>

## Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba1102

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 495 · function

```
Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba1102(uint32 BytecodeOffset, const FUnwindEdge& Edge)
```

Лямбда AST · строки 495–497

```
495 Захват лямбды — []
496 Возвращает BytecodeOffset <= Edge.Begin
```

<a id="sym-1248876"></a>

## Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba1202

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 498 · function

```
Verse::BytecodeAnalysis::FindUnwindPC::__anon5efe05ba1202(const FUnwindEdge& Edge, uint32 BytecodeOffset)
```

Лямбда AST · строки 498–500

```
498 Захват лямбды — []
499 Возвращает Edge.End < BytecodeOffset
```

<a id="sym-1248877"></a>

## Verse::BytecodeAnalysis::ForEachImplicitSuccessor

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 519 · function

```
void Verse::BytecodeAnalysis::ForEachImplicitSuccessor(VProcedure & Procedure,FCFG & CFG,FOp & Op,FunctionType F)
```

AST · строки 519–543

```
521 Объявляет — uint32 BytecodeOffset = Procedure.BytecodeOffset(Op);
522 Если (FFailureContext* FailureContext = CFG.FindCurrentFailureContext(BytecodeOffset))
524   Объявляет — uint32 FailureOffset = Procedure.BytecodeOffset(FailureContext->FailurePC);
525   Объявляет — FBasicBlock& FailureBlock = CFG.GetJumpTarget(FailureOffset);
526   Вызывает Invoke(F, FailureBlock)
528 Если (MayYield(Op))
530   Если (FTask* Task = CFG.FindCurrentTask(BytecodeOffset))
532     Объявляет — uint32 YieldOffset = Procedure.BytecodeOffset(Task->YieldPC);
533     Объявляет — FBasicBlock& YieldBlock = CFG.GetJumpTarget(YieldOffset);
534     Вызывает Invoke(F, YieldBlock)
536   Если (FOp* UnwindPC = FindUnwindPC(Procedure, Op))
538     Объявляет — uint32 UnwindOffset = Procedure.BytecodeOffset(UnwindPC);
539     Объявляет — FBasicBlock& UnwindBlock = CFG.GetJumpTarget(UnwindOffset);
540     Вызывает Invoke(F, UnwindBlock)
```

<a id="sym-1248878"></a>

## Verse::BytecodeAnalysis::FLiveness::FLocalCalc::FLocalCalc

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 545 · function

```
Verse::BytecodeAnalysis::FLiveness::FLocalCalc::FLocalCalc(FLiveness * Liveness,FBasicBlock * Block,VProcedure & Procedure)
```

Границы Ctags · строки 545–550

```
549 Пустое тело функции.
```

<a id="sym-1248879"></a>

## Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 552 · function

```
void Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step(FOp * Op)
```

Границы Ctags · строки 552–566

```
554 Вызывает ForEachDef(Procedure, Op, [&](FRegisterIndex Register) { Live[Register] = false; })
557 Вызывает ForEachUse(Procedure, Op, [&](FRegisterIndex Register) { Live[Register] = true; })
563 Вызывает ForEachImplicitSuccessor(Procedure, *Liveness->CFG, *Op, [&](FBasicBlock& Successor) { Live.Union(Liveness->LiveIn[Successor.Index]); })
```

<a id="sym-1248880"></a>

## Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step::__anon5efe05ba1302

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 554 · function

```
Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step::__anon5efe05ba1302(FRegisterIndex Register)
```

Лямбда AST · строки 554–556

```
554 Захват лямбды — [&]
555 Записывает в Live[Register] значение false
```

<a id="sym-1248881"></a>

## Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step::__anon5efe05ba1402

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 557 · function

```
Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step::__anon5efe05ba1402(FRegisterIndex Register)
```

Лямбда AST · строки 557–559

```
557 Захват лямбды — [&]
558 Записывает в Live[Register] значение true
```

<a id="sym-1248882"></a>

## Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step::__anon5efe05ba1502

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 563 · function

```
Verse::BytecodeAnalysis::FLiveness::FLocalCalc::Step::__anon5efe05ba1502(FBasicBlock& Successor)
```

Лямбда AST · строки 563–565

```
563 Захват лямбды — [&]
564 Вызывает Live.Union(Liveness->LiveIn[Successor.Index])
```

<a id="sym-1248883"></a>

## Verse::BytecodeAnalysis::ComputeBytecodeLiveness

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 568 · function

```
TUniquePtr<FLiveness> Verse::BytecodeAnalysis::ComputeBytecodeLiveness(FCFG & CFG,VProcedure & Procedure)
```

AST · строки 568–604

```
570 Объявляет — TUniquePtr<FLiveness> Result = MakeUnique<FLiveness>(&CFG);
572 Вызывает Result->LiveOut.Init(FLiveSet(Procedure.NumRegisters), CFG.NumBlocks())
573 Вызывает Result->LiveIn.Init(FLiveSet(Procedure.NumRegisters), CFG.NumBlocks())
575 Объявляет — bool bChanged;
576 Тело цикла — do
578   Записывает в bChanged значение false
579   Цикл — for (FBlockIndex BlockIndex = CFG.NumBlocks(); BlockIndex--;)
581     Объявляет — FBasicBlock* Block = CFG.Blocks[BlockIndex].Get();
582     Объявляет — FLiveness::FLocalCalc LocalCalc(Result.Get(), Block, Procedure);
583     Перебор — for (uint32 InstOffset : ReverseIterate(Block->Bytecodes))
585       Объявляет — FOp* Op = Procedure.GetPCForOffset(InstOffset);
586       Вызывает LocalCalc.Step(Op)
589     Если (LocalCalc.Live != Result->LiveIn[BlockIndex])
591       Записывает в bChanged значение true
592       Записывает в Result->LiveIn[BlockIndex] значение LocalCalc.Live
595     Перебор — for (FBasicBlock* Predecessor : Block->Predecessors)
597       Обновляет bChanged операцией |= с Result->LiveOut[Predecessor->Index].Union(LocalCalc.Live)
576 Условие продолжения — (bChanged)
603 Возвращает Result
```

<a id="sym-1248884"></a>

## Verse::BytecodeAnalysis::FInterferenceGraph::FInterferenceGraph

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 610 · function

```
Verse::BytecodeAnalysis::FInterferenceGraph::FInterferenceGraph(VProcedure & Procedure)
```

Передаёт управление InterferenceEdges.SetNum с аргументами Procedure.NumRegisters. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает InterferenceEdges.SetNum(Procedure.NumRegisters)
```

<a id="sym-1248885"></a>

## Verse::BytecodeAnalysis::FInterferenceGraph::AddEdge

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 615 · function

```
void Verse::BytecodeAnalysis::FInterferenceGraph::AddEdge(FRegisterIndex A,FRegisterIndex B)
```

AST · строки 615–622

```
617 Если (A != B)
619   Вызывает InterferenceEdges[A.Index].Add(B)
620   Вызывает InterferenceEdges[B.Index].Add(A)
```

<a id="sym-1248886"></a>

## Verse::BytecodeAnalysis::ComputeLiveRanges

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 625 · function

```
TArray<FLiveRange> Verse::BytecodeAnalysis::ComputeLiveRanges(VProcedure & Procedure,FLiveness & Liveness)
```

AST · строки 625–647

```
627 Объявляет — FCFG* CFG = Liveness.CFG;
629 Объявляет — TArray<FLiveRange> Result;
630 Вызывает Result.SetNum(Procedure.NumRegisters)
632 Цикл — for (FBlockIndex BlockIndex = 0; BlockIndex < CFG->NumBlocks(); ++BlockIndex)
634   Объявляет — FBasicBlock* Block = CFG->Blocks[BlockIndex].Get();
635   Объявляет — FLiveness::FLocalCalc LocalCalc(&Liveness, Block, Procedure);
636   Перебор — for (uint32 InstOffset : ReverseIterate(Block->Bytecodes))
638     Объявляет — FOp* Op = Procedure.GetPCForOffset(InstOffset);
639     Вызывает LocalCalc.Step(Op)
640     Вызывает LocalCalc.Live.ForEach([&](FRegisterIndex LiveRegister) { Result[LiveRegister.Index].Join(InstOffset); })
646 Возвращает Result
```

<a id="sym-1248887"></a>

## Verse::BytecodeAnalysis::ComputeLiveRanges::__anon5efe05ba1602

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 640 · function

```
Verse::BytecodeAnalysis::ComputeLiveRanges::__anon5efe05ba1602(FRegisterIndex LiveRegister)
```

Лямбда AST · строки 640–642

```
640 Захват лямбды — [&]
641 Вызывает Result[LiveRegister.Index].Join(InstOffset)
```

<a id="sym-1248888"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::FRegisterAllocator

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 657 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::FRegisterAllocator(VProcedure & Procedure,FCFG & CFG)
```

AST · строки 657–663

```
658 Инициализирует — : Procedure(Procedure) , CFG(&CFG) , Liveness(ComputeBytecodeLiveness(CFG, Procedure)) , InterferenceGraph(Procedure)
662 Пустое тело функции.
```

<a id="sym-1248889"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 672 · function

```
void Verse::BytecodeAnalysis::FRegisterAllocator::Allocate()
```

AST · строки 672–833

```
676 Объявляет — bool bUsesTasks = false;
677 Цикл — for (FBlockIndex BlockIndex = 0; BlockIndex < CFG->NumBlocks(); ++BlockIndex)
679   Объявляет — FBasicBlock* Block = CFG->Blocks[BlockIndex].Get();
680   Объявляет — FLiveness::FLocalCalc LocalCalc(Liveness.Get(), Block, Procedure);
681   Перебор — for (uint32 InstOffset : ReverseIterate(Block->Bytecodes))
683     Объявляет — FOp* Op = Procedure.GetPCForOffset(InstOffset);
685     Если (Op->Opcode == EOpcode::BeginTask)
687       Записывает в bUsesTasks значение true
690     Вызывает ForEachDef(Procedure, Op, [&](FRegisterIndex Register) { LocalCalc.Live.ForEach([&](FRegisterIndex LiveRegister) { InterferenceGraph.AddEdge(Register, LiveRegister); }); })
696     Вызывает LocalCalc.Step(Op)
700 Вызывает RegisterAssignments.SetNum(Procedure.NumRegisters)
701 Объявляет — FRegisterIndex PinnedEnd = FRegisterIndex{FRegisterIndex::PARAMETER_START + Procedure.NumPositionalParameters + Procedure.NumNamedParameters};
702 Цикл — for (FRegisterIndex I = FRegisterIndex{0}; I < PinnedEnd; ++I)
704   Записывает в RegisterAssignments[I.Index] значение I
707 Ветка препроцессора — #if DO_GUARD_SLOW
708   Цикл — for (FRegisterIndex I = PinnedEnd; I < FRegisterIndex{Procedure.NumRegisters}; ++I)
710     Вызывает V_DIE_IF(RegisterAssignments[I.Index])
714 Если (bUsesTasks)
716   Объявляет — TSet<FRegisterIndex> RegistersUsedInTasks;
717   Объявляет — uint32 TaskCount = 0;
718   Вызывает DispatchOps(Procedure, [&](FOp& Op) { if (Op.Opcode == EOpcode::BeginTask) { ++TaskCount; } if (TaskCount) { Op.ForEachReg(Procedure, [&](EOperandRole, FRegisterIndex Register) { if (Register >= PinnedEnd) { RegistersUsedInTasks.Add(Register); } }); } if (Op.Opcode == EOpcode::EndTask) { // TaskCount may be 0 if the task is created via CallTask by the caller. // The EndTask for such a call is the last op of the function. if (TaskCount) { --TaskCount; } } })
742   Вызывает V_DIE_UNLESS(TaskCount == 0)
744   Объявляет — FRegisterIndex NextToAssign = PinnedEnd;
745   Перебор — for (FRegisterIndex UsedInTask : RegistersUsedInTasks)
747     Цикл — for (FRegisterIndex I = FRegisterIndex{0}; I < FRegisterIndex{Procedure.NumRegisters}; ++I)
749       Вызывает InterferenceGraph.AddEdge(UsedInTask, I)
751     Записывает в RegisterAssignments[UsedInTask.Index] значение NextToAssign
752     Операция — ++NextToAssign
756 Цикл — for (FRegisterIndex ToAssign = PinnedEnd; ToAssign < FRegisterIndex{Procedure.NumRegisters}; ++ToAssign)
758   Если (RegisterAssignments[ToAssign.Index])
760     Переходит к следующей итерации — continue;
762   Объявляет — TSet<FRegisterIndex> Disallowed;
763   Перебор — for (FRegisterIndex Interference : InterferenceGraph.InterferenceEdges[ToAssign.Index])
765     Если (RegisterAssignments[Interference.Index])
767       Вызывает Disallowed.Add(RegisterAssignments[Interference.Index])
771   Цикл — for (FRegisterIndex J = PinnedEnd; true; ++J)
773     Если (!Disallowed.Contains(J))
775       Записывает в RegisterAssignments[ToAssign.Index] значение J
776       Выходит из ближайшего цикла или switch — break;
781 Объявляет — uint32 MaxRegister = 0;
782 Цикл — for (uint32 I = 0; I < Procedure.NumRegisters; ++I)
784   Записывает в MaxRegister значение std::max(RegisterAssignments[I].Index, MaxRegister)
787 Если (false)
789   Вызывает UE_LOGF(LogVerseVM, Display, "OldSize: %u NewSize: %u", Procedure.NumRegisters, MaxRegister + 1)
790   Если (true)
792     Вызывает UE_LOGF(LogVerseVM, Display, "Allocation:")
793     Цикл — for (uint32 I = 0; I < Procedure.NumRegisters; ++I)
795       Вызывает UE_LOGF(LogVerseVM, Display, "\tr%u->r%u", I, RegisterAssignments[I].Index)
801 Объявляет — TArray<FLiveRange> LiveRanges = BytecodeAnalysis::ComputeLiveRanges(Procedure, *Liveness);
803 Записывает в Procedure.NumRegisters значение MaxRegister + 1
805 Цикл — for (FRegisterName* RegisterName = Procedure.GetRegisterNamesBegin(); RegisterName != Procedure.GetRegisterNamesEnd(); ++RegisterName)
807   Записывает в RegisterName->LiveRange значение RegisterName->Index < PinnedEnd ? FLiveRange::Top() : LiveRanges[RegisterName->Index.Index]
808   Записывает в RegisterName->Index значение RegisterAssignments[RegisterName->Index.Index]
811 Объявляет — TArray<FLiveRange> AllocatedRegisterLiveRanges;
812 Вызывает AllocatedRegisterLiveRanges.SetNum(MaxRegister + 1)
813 Цикл — for (auto Start = RegisterAssignments.GetData(), Last = Start + RegisterAssignments.Num(), I = Start; I != Last; ++I)
815   Вызывает AllocatedRegisterLiveRanges[I->Index].Join(LiveRanges[static_cast<int32>(I - Start)])
818 Объявляет — auto HandleOp = [&](FOp& Op) { Op.ForEachReg(Procedure, [&](EOperandRole, FRegisterIndex& Register) { Register = RegisterAssignments[Register.Index]; }); };
823 Объявляет — auto HandleOpReset = [&](FOpReset& Op) { HandleOp(Op); // Update the live range after the register index has been updated. // `Reset` rewrite requires live ranges accurate for the // actual register mutated, as opposed to the live range of the // register before register allocation. See // `LoopingSuspendInsideTransaction` in await.versetest for why. Op.LiveRange = AllocatedRegisterLiveRanges[Op.Dest.Index]; };
832 Вызывает DispatchOps(Procedure, FOverloaded{HandleOp, HandleOpReset})
```

<a id="sym-1248890"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1702

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 690 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1702(FRegisterIndex Register)
```

Лямбда AST · строки 690–694

```
690 Захват лямбды — [&]
691 Вызывает LocalCalc.Live.ForEach([&](FRegisterIndex LiveRegister) { InterferenceGraph.AddEdge(Register, LiveRegister); })
```

<a id="sym-1248891"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1702::__anon5efe05ba1802

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 691 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1702::__anon5efe05ba1802(FRegisterIndex LiveRegister)
```

Лямбда AST · строки 691–693

```
691 Захват лямбды — [&]
692 Вызывает InterferenceGraph.AddEdge(Register, LiveRegister)
```

<a id="sym-1248892"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1902

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 718 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1902(FOp& Op)
```

Лямбда AST · строки 718–741

```
718 Захват лямбды — [&]
719 Если (Op.Opcode == EOpcode::BeginTask)
721   Операция — ++TaskCount
723 Если (TaskCount)
725   Вызывает Op.ForEachReg(Procedure, [&](EOperandRole, FRegisterIndex Register) { if (Register >= PinnedEnd) { RegistersUsedInTasks.Add(Register); } })
732 Если (Op.Opcode == EOpcode::EndTask)
736   Если (TaskCount)
738     Операция — --TaskCount
```

<a id="sym-1248893"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1902::__anon5efe05ba1a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 725 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1902::__anon5efe05ba1a02(EOperandRole, FRegisterIndex Register)
```

Лямбда AST · строки 725–730

```
725 Захват лямбды — [&]
726 Если (Register >= PinnedEnd)
728   Вызывает RegistersUsedInTasks.Add(Register)
```

<a id="sym-1248894"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 818 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1b02(FOp& Op)
```

Лямбда AST · строки 818–822

```
818 Захват лямбды — [&]
819 Вызывает Op.ForEachReg(Procedure, [&](EOperandRole, FRegisterIndex& Register) { Register = RegisterAssignments[Register.Index]; })
```

<a id="sym-1248895"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1b02::__anon5efe05ba1c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 819 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1b02::__anon5efe05ba1c02(EOperandRole, FRegisterIndex& Register)
```

Лямбда AST · строки 819–821

```
819 Захват лямбды — [&]
820 Записывает в Register значение RegisterAssignments[Register.Index]
```

<a id="sym-1248896"></a>

## Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 823 · function

```
Verse::BytecodeAnalysis::FRegisterAllocator::Allocate::__anon5efe05ba1d02(FOpReset& Op)
```

Лямбда AST · строки 823–831

```
823 Захват лямбды — [&]
824 Вызывает HandleOp(Op)
830 Записывает в Op.LiveRange значение AllocatedRegisterLiveRanges[Op.Dest.Index]
```

<a id="sym-1248897"></a>

## Verse::BytecodeAnalysis::AllocateRegisters

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 836 · function

```
void Verse::BytecodeAnalysis::AllocateRegisters(VProcedure & Procedure,FCFG & CFG)
```

AST · строки 836–840

```
838 Объявляет — FRegisterAllocator Allocator{Procedure, CFG};
839 Вызывает Allocator.Allocate()
```

<a id="sym-1248898"></a>

## Verse::BytecodeAnalysis::Pop

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 843 · function

```
decltype(auto) Verse::BytecodeAnalysis::Pop(TArray<T> & Buffer,FBitArray & Set)
```

AST · строки 843–848

```
845 Объявляет — auto Value = Buffer.Pop();
846 Записывает в Set[Value] значение false
847 Возвращает Value
```

<a id="sym-1248899"></a>

## Verse::BytecodeAnalysis::Push

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 851 · function

```
decltype(auto) Verse::BytecodeAnalysis::Push(TArray<T> & Buffer,FBitArray & Set,U && Value)
```

AST · строки 851–859

```
853 Если (Set[Value])
855   Завершает вызов без значения
857 Вызывает Buffer.Emplace(::Forward<U>(Value))
858 Записывает в Set[Value] значение true
```

<a id="sym-1248900"></a>

## Verse::BytecodeAnalysis::Join

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 863 · prototype

```
static_cast<bool> () Verse::BytecodeAnalysis::Join(Left,Right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1248901"></a>

## Verse::BytecodeAnalysis::Analyze

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 868 · prototype

```
Verse::BytecodeAnalysis::Analyze(Procedure,CFG,Op,Fact)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 932](symbols-1249.md#sym-1248903)

<a id="sym-1248902"></a>

## Verse::BytecodeAnalysis::Transform

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 873 · prototype

```
static_cast<bool> () Verse::BytecodeAnalysis::Transform(Procedure,CFG,Op,Fact)
```

Реализация для этой записи пока не установлена.

<a id="sym-1248903"></a>

## Verse::BytecodeAnalysis::ForwardAnalyzeAndTransform

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 877 · function

```
void Verse::BytecodeAnalysis::ForwardAnalyzeAndTransform(VProcedure & Procedure,FCFG & CFG,TAnalyze Analyze,TTransform Transform)
```

AST · строки 877–942

```
883 Объявляет — auto NumBlocks = CFG.NumBlocks();
884 Объявляет — TArray<TFact> Facts;
885 Вызывает Facts.SetNum(NumBlocks)
886 Операция — struct FTransformedOp { uint32 BytecodeOffset; TArray<std::byte> PrevOp; }
891 Объявляет — TArray<TArray<FTransformedOp>> TransformedOps;
892 Вызывает TransformedOps.SetNum(NumBlocks)
893 Объявляет — TArray<decltype(NumBlocks)> Buffer;
894 Вызывает Buffer.Reserve(NumBlocks)
895 Объявляет — FBitArray Set{false, static_cast<int32>(NumBlocks)};
896 Цикл — for (decltype(NumBlocks) I = NumBlocks, Last = 0; I != Last; --I)
898   Вызывает Push(Buffer, Set, I - 1)
900 Цикл с условием — while (!Buffer.IsEmpty())
902   Объявляет — uint32 I = Pop(Buffer, Set);
903   Объявляет — FBasicBlock& Block = *CFG.Blocks[I];
904   Объявляет — TFact BlockFact = Facts[I];
905   Объявляет — TArray<FTransformedOp>& BlockTransformedOps = TransformedOps[I];
907   Перебор — for (auto [BytecodeOffset, PrevOp] : BlockTransformedOps)
909     Вызывает std::memcpy(Procedure.GetPCForOffset(BytecodeOffset), PrevOp.GetData(), PrevOp.Num())
911   Вызывает BlockTransformedOps.Empty()
912   Перебор — for (uint32 BytecodeOffset : Block.Bytecodes)
914     Объявляет — FOp* Op = Procedure.GetPCForOffset(BytecodeOffset);
915     Вызывает ForEachImplicitSuccessor(Procedure, CFG, *Op, [&](FBasicBlock& Successor) { if (Join(Facts[Successor.Index], static_cast<const TFact&>(BlockFact))) { Push(Buffer, Set, Successor.Index); } })
921     Вызывает DispatchOp(*Op, [&](auto&& Op) { auto PrevOp = Op; if (Transform(Procedure, CFG, Op, static_cast<const TFact&>(BlockFact))) { // Store the untransformed `FOp` in the event the incoming // fact is moved up the lattice and the transform needs to // be reverted and reapplied using the now-higher fact. BlockTransformedOps.Emplace(BytecodeOffset, TArray{BitCast<std::byte*>(&PrevOp), sizeof PrevOp}); } })
932     Вызывает Analyze(Procedure, CFG, *Op, BlockFact)
934   Перебор — for (FBasicBlock* Successor : Block.Successors)
936     Если (Join(Facts[Successor->Index], static_cast<const TFact&>(BlockFact)))
938       Вызывает Push(Buffer, Set, Successor->Index)
```

<a id="sym-1248904"></a>

## Verse::BytecodeAnalysis::ForwardAnalyzeAndTransform::__anon5efe05ba1e02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 915 · function

```
Verse::BytecodeAnalysis::ForwardAnalyzeAndTransform::__anon5efe05ba1e02(FBasicBlock& Successor)
```

Лямбда AST · строки 915–920

```
915 Захват лямбды — [&]
916 Если (Join(Facts[Successor.Index], static_cast<const TFact&>(BlockFact)))
918   Вызывает Push(Buffer, Set, Successor.Index)
```

<a id="sym-1248905"></a>

## Verse::BytecodeAnalysis::ForwardAnalyzeAndTransform::__anon5efe05ba1f02

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 921 · function

```
Verse::BytecodeAnalysis::ForwardAnalyzeAndTransform::__anon5efe05ba1f02(auto&& Op)
```

Лямбда AST · строки 921–930

```
921 Захват лямбды — [&]
922 Объявляет — auto PrevOp = Op;
923 Если (Transform(Procedure, CFG, Op, static_cast<const TFact&>(BlockFact)))
928   Вызывает BlockTransformedOps.Emplace(BytecodeOffset, TArray{BitCast<std::byte*>(&PrevOp), sizeof PrevOp})
```

<a id="sym-1248906"></a>

## Verse::BytecodeAnalysis::ReachingResumptions::Union

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 954 · function

```
bool Verse::BytecodeAnalysis::ReachingResumptions::Union(TSet<T> & Left,const TSet<T> & Right)
```

AST · строки 954–959

```
956 Объявляет — auto Num = Left.Num();
957 Вызывает Left.Append(Right)
958 Возвращает Num != Left.Num()
```

<a id="sym-1248907"></a>

## Verse::BytecodeAnalysis::ReachingResumptions::Join

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 961 · function

```
bool Verse::BytecodeAnalysis::ReachingResumptions::Join(FFact & Left,const FFact & Right)
```

Возвращает результат Union с аргументами Left.BytecodeOffsets, Right.BytecodeOffsets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–964

```
963 Возвращает Union(Left.BytecodeOffsets, Right.BytecodeOffsets)
```

<a id="sym-1248908"></a>

## Verse::BytecodeAnalysis::ReachingResumptions::Analyze

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 966 · function

```
bool Verse::BytecodeAnalysis::ReachingResumptions::Analyze(VProcedure & Procedure,FCFG &,FOp & Op,FFact & Fact)
```

AST · строки 966–994

```
968 Объявляет — auto HandleOp = [&]<typename TOp>(TOp& Op) { if constexpr (!TOp::bYields) { return false; } Fact.BytecodeOffsets.Add(Procedure.BytecodeOffset(&Op + 1)); return true; };
976 Объявляет — auto HandleOpEndTask = [&](FOpEndTask& Op) { Fact.BytecodeOffsets.Add(Procedure.BytecodeOffset(&Op)); return true; };
980 Объявляет — auto HandleOpYield = [&](FOpYield& Op) { Fact.BytecodeOffsets.Empty(); Fact.BytecodeOffsets.Add(Procedure.BytecodeOffset(Op.ResumeOffset.GetLabeledPC())); return true; };
985 Объявляет — auto HandleOpCall = [&]<COpCall TOpCall>(TOpCall& Op) { if (!Op.bCalleeYields) { return false; } Fact.BytecodeOffsets.Add(Procedure.BytecodeOffset(&Op + 1)); return true; };
993 Возвращает DispatchOp(Op, FOverloaded{HandleOp, HandleOpEndTask, HandleOpYield, HandleOpCall})
```

<a id="sym-1248909"></a>

## Verse::BytecodeAnalysis::ReachingResumptions::Analyze::__anon5efe05ba2002

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 976 · function

```
Verse::BytecodeAnalysis::ReachingResumptions::Analyze::__anon5efe05ba2002(FOpEndTask& Op)
```

Лямбда AST · строки 976–979

```
976 Захват лямбды — [&]
977 Вызывает Fact.BytecodeOffsets.Add(Procedure.BytecodeOffset(&Op))
978 Возвращает true
```

<a id="sym-1248910"></a>

## Verse::BytecodeAnalysis::ReachingResumptions::Analyze::__anon5efe05ba2102

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 980 · function

```
Verse::BytecodeAnalysis::ReachingResumptions::Analyze::__anon5efe05ba2102(FOpYield& Op)
```

Лямбда AST · строки 980–984

```
980 Захват лямбды — [&]
981 Вызывает Fact.BytecodeOffsets.Empty()
982 Вызывает Fact.BytecodeOffsets.Add(Procedure.BytecodeOffset(Op.ResumeOffset.GetLabeledPC()))
983 Возвращает true
```

<a id="sym-1248911"></a>

## Verse::BytecodeAnalysis::DominatingResets::FFact::GetRegisters

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1010 · function

```
TArray<FBitArray> & Verse::BytecodeAnalysis::DominatingResets::FFact::GetRegisters(int32 Num)
```

Границы Ctags · строки 1010–1017

```
1012 Если (Num > Registers.Num())
1014   Вызывает Registers.SetNum(Num)
1016 Возвращает Registers
```

<a id="sym-1248912"></a>

## Verse::BytecodeAnalysis::DominatingResets::FFact::GetRegistersIndex

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1019 · function

```
int32 Verse::BytecodeAnalysis::DominatingResets::FFact::GetRegistersIndex(FFailureContextId Id) const
```

AST · строки 1019–1027

```
1021 Объявляет — auto Index = Id.Id + 1;
1022 Если (Index >= Registers.Num())
1024   Вызывает Registers.SetNum(Index + 1)
1026 Возвращает Index
```

<a id="sym-1248913"></a>

## Verse::BytecodeAnalysis::DominatingResets::FFact::GetRegistersIndex

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1029 · function

```
int32 Verse::BytecodeAnalysis::DominatingResets::FFact::GetRegistersIndex(const FFailureContext * FailureContext) const
```

AST · строки 1029–1045

```
1031 Объявляет — uint32 Index;
1032 Если (FailureContext)
1034   Записывает в Index значение FailureContext->Id.Id + 1
1036 Иначе
1038   Записывает в Index значение 0
1040 Если (Index >= Registers.Num())
1042   Вызывает Registers.SetNum(Index + 1)
1044 Возвращает Index
```

<a id="sym-1248914"></a>

## Verse::BytecodeAnalysis::DominatingResets::Intersection

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1048 · function

```
bool Verse::BytecodeAnalysis::DominatingResets::Intersection(FBitArray & Left,const FBitArray & Right)
```

AST · строки 1048–1062

```
1050 Объявляет — bool bChanged = false;
1053 Вызывает UE::Core::Private::BitwiseOperatorImpl(Right, Left, EBitwiseOperatorFlags::MaxSize, [&](uint32 Left, uint32 Right) { auto Result = Left & Right; if (Result != Left) { bChanged = true; } return Result; })
1061 Возвращает bChanged
```

<a id="sym-1248915"></a>

## Verse::BytecodeAnalysis::DominatingResets::Intersection::__anon5efe05ba2202

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1053 · function

```
Verse::BytecodeAnalysis::DominatingResets::Intersection::__anon5efe05ba2202(uint32 Left, uint32 Right)
```

Лямбда AST · строки 1053–1060

```
1053 Захват лямбды — [&]
1054 Объявляет — auto Result = Left & Right;
1055 Если (Result != Left)
1057   Записывает в bChanged значение true
1059 Возвращает Result
```

<a id="sym-1248916"></a>

## Verse::BytecodeAnalysis::DominatingResets::Add

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1064 · function

```
void Verse::BytecodeAnalysis::DominatingResets::Add(FBitArray & This,int32 Index)
```

AST · строки 1064–1071

```
1066 Если (Index >= This.Num())
1068   Вызывает This.SetNum(Index + 1, false)
1070 Записывает в This[Index] значение true
```

<a id="sym-1248917"></a>

## Verse::BytecodeAnalysis::DominatingResets::Contains

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1073 · function

```
bool Verse::BytecodeAnalysis::DominatingResets::Contains(const FBitArray & This,int32 Index)
```

AST · строки 1073–1076

```
1075 Возвращает Index < This.Num() && This[Index]
```

<a id="sym-1248918"></a>

## Verse::BytecodeAnalysis::DominatingResets::Join

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1078 · function

```
bool Verse::BytecodeAnalysis::DominatingResets::Join(FFact & Left,const FFact & Right)
```

AST · строки 1078–1090

```
1080 Объявляет — bool bChanged = false;
1081 Обновляет bChanged операцией |= с Join(Left.ReachingResumptions, Right.ReachingResumptions)
1082 Объявляет — const auto& RightRegisters = Right.Registers;
1083 Объявляет — auto Last = RightRegisters.Num();
1084 Объявляет — auto& LeftRegisters = Left.GetRegisters(Last);
1085 Цикл — for (decltype(Last) I = 0; I != Last; ++I)
1087   Обновляет bChanged операцией |= с Intersection(LeftRegisters[I], RightRegisters[I])
1089 Возвращает bChanged
```

<a id="sym-1248919"></a>

## Verse::BytecodeAnalysis::DominatingResets::Analyze

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1092 · function

```
void Verse::BytecodeAnalysis::DominatingResets::Analyze(VProcedure & Procedure,FCFG & CFG,FOp & Op,FFact & Fact)
```

AST · строки 1092–1113

```
1094 Объявляет — int32 FailureContextIndex = Fact.GetRegistersIndex(CFG.FindCurrentFailureContext(Procedure.BytecodeOffset(Op)));
1095 Если (Analyze(Procedure, CFG, Op, Fact.ReachingResumptions))
1098   Вызывает Fact.Registers[FailureContextIndex].Empty()
1100 Объявляет — auto HandleOp = [](FOp&) { };
1103 Объявляет — auto HandleOpReset = [&](FOpReset& Op) { Add(Fact.Registers[FailureContextIndex], Op.Dest.Index); };
1108 Объявляет — auto HandleOpEndFailureContext = [&](FOpEndFailureContext& Op) { int32 EndingFailureContextIndex = Fact.GetRegistersIndex(Op.Id); Fact.Registers[FailureContextIndex] = Fact.Registers[EndingFailureContextIndex]; };
1112 Вызывает DispatchOp(Op, FOverloaded{HandleOp, HandleOpReset, HandleOpEndFailureContext})
```

<a id="sym-1248920"></a>

## Verse::BytecodeAnalysis::DominatingResets::Analyze::__anon5efe05ba2302

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1100 · function

```
Verse::BytecodeAnalysis::DominatingResets::Analyze::__anon5efe05ba2302(FOp&)
```

Лямбда AST · строки 1100–1101

```
1100 Захват лямбды — []
1100 Пустое тело функции.
```

<a id="sym-1248921"></a>

## Verse::BytecodeAnalysis::DominatingResets::Analyze::__anon5efe05ba2402

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1103 · function

```
Verse::BytecodeAnalysis::DominatingResets::Analyze::__anon5efe05ba2402(FOpReset& Op)
```

Лямбда AST · строки 1103–1105

```
1103 Захват лямбды — [&]
1104 Вызывает Add(Fact.Registers[FailureContextIndex], Op.Dest.Index)
```

<a id="sym-1248922"></a>

## Verse::BytecodeAnalysis::DominatingResets::Analyze::__anon5efe05ba2502

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1108 · function

```
Verse::BytecodeAnalysis::DominatingResets::Analyze::__anon5efe05ba2502(FOpEndFailureContext& Op)
```

Лямбда AST · строки 1108–1111

```
1108 Захват лямбды — [&]
1109 Объявляет — int32 EndingFailureContextIndex = Fact.GetRegistersIndex(Op.Id);
1110 Записывает в Fact.Registers[FailureContextIndex] значение Fact.Registers[EndingFailureContextIndex]
```

<a id="sym-1248923"></a>

## Verse::BytecodeAnalysis::DominatingResets::Transform

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1127 · function

```
bool Verse::BytecodeAnalysis::DominatingResets::Transform(VProcedure & Procedure,FCFG & CFG,FOp & Op,const FFact & Fact)
```

AST · строки 1127–1149

```
1129 Объявляет — auto HandleOp = [](FOp& Op) { return false; };
1132 Объявляет — auto HandleOpReset = [&](FOpReset& Op) { FFailureContext* FailureContext = CFG.FindCurrentFailureContext(Procedure.BytecodeOffset(Op)); int32 FailureContextIndex = Fact.GetRegistersIndex(FailureContext); if (!Contains(Fact.Registers[FailureContextIndex], Op.Dest.Index)) { for (uint32 BytecodeOffset : Fact.ReachingResumptions.BytecodeOffsets) { if (Op.LiveRange.Contains(BytecodeOffset)) { return false; } } } Op.Opcode = EOpcode::ResetNonTrailed; return true; };
1148 Возвращает DispatchOp(Op, FOverloaded{HandleOp, HandleOpReset})
```

<a id="sym-1248924"></a>

## Verse::BytecodeAnalysis::DominatingResets::Transform::__anon5efe05ba2602

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1129 · function

```
Verse::BytecodeAnalysis::DominatingResets::Transform::__anon5efe05ba2602(FOp& Op)
```

Лямбда AST · строки 1129–1131

```
1129 Захват лямбды — []
1130 Возвращает false
```

<a id="sym-1248925"></a>

## Verse::BytecodeAnalysis::DominatingResets::Transform::__anon5efe05ba2702

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1132 · function

```
Verse::BytecodeAnalysis::DominatingResets::Transform::__anon5efe05ba2702(FOpReset& Op)
```

Лямбда AST · строки 1132–1147

```
1132 Захват лямбды — [&]
1133 Объявляет — FFailureContext* FailureContext = CFG.FindCurrentFailureContext(Procedure.BytecodeOffset(Op));
1134 Объявляет — int32 FailureContextIndex = Fact.GetRegistersIndex(FailureContext);
1135 Если (!Contains(Fact.Registers[FailureContextIndex], Op.Dest.Index))
1137   Перебор — for (uint32 BytecodeOffset : Fact.ReachingResumptions.BytecodeOffsets)
1139     Если (Op.LiveRange.Contains(BytecodeOffset))
1141       Возвращает false
1145 Записывает в Op.Opcode значение EOpcode::ResetNonTrailed
1146 Возвращает true
```

<a id="sym-1248926"></a>

## Verse::BytecodeAnalysis::AnalyzeAndTransformResets

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeAnalysis.cpp, строка 1152 · function

```
void Verse::BytecodeAnalysis::AnalyzeAndTransformResets(VProcedure & Procedure,FCFG & CFG)
```

AST · строки 1152–1159

```
1154 Вызывает ForwardAnalyzeAndTransform<DominatingResets::FFact>( Procedure, CFG, DominatingResets::Analyze, DominatingResets::Transform)
```

<a id="sym-1248927"></a>

## Verse::FOpEmitter::MakeProcedure

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeEmitter.cpp, строка 15 · function

```
Verse::VProcedure & Verse::FOpEmitter::MakeProcedure(FAllocationContext Context)
```

Границы Ctags · строки 15–159

```
17 Объявляет — VProcedure& Procedure = VProcedure::NewUninitialized( Context, NumNamedParameters, Constants.Num(), OpBytes.Num(), Operands.Num(), Labels.Num(), UnwindEdges.Num(), OpLocations.Num(), RegisterNames.Num());
28 Вызывает Procedure.FilePath.Set(Context, *FilePath)
29 Вызывает Procedure.Name.Set(Context, *ProcedureName)
31 Записывает в Procedure.NumRegisters значение NumRegisters
32 Записывает в Procedure.NumPositionalParameters значение NumPositionalParameters
34 Объявляет — FNamedParam* ProcNamedParams = Procedure.GetNamedParamsBegin();
35 Цикл — for (int32 I = 0; I < NamedParameters.Num(); ++I)
37   Записывает в ProcNamedParams[I] значение NamedParameters[I]
40 Цикл — for (int32 I = 0; I < Constants.Num(); ++I)
42   Вызывает Procedure.SetConstant(Context, FConstantIndex{uint32(I)}, Constants[I])
45 Вызывает check(OpBytes.Num())
46 Вызывает std::memcpy(Procedure.GetOpsBegin(), OpBytes.GetData(), OpBytes.Num())
48 Объявляет — FValueOperand* ProcOperands = Procedure.GetOperandsBegin();
49 Цикл — for (int32 I = 0; I < Operands.Num(); ++I)
51   Записывает в ProcOperands[I] значение Operands[I]
54 Объявляет — FLabelOffset* ProcLabels = Procedure.GetLabelsBegin();
55 Цикл — for (int32 I = 0; I < Labels.Num(); ++I)
57   Записывает в ProcLabels[I] значение CoerceOperand(Labels[I])
60 Объявляет — FUnwindEdge* ProcUnwindEdges = Procedure.GetUnwindEdgesBegin();
61 Цикл — for (int32 I = 0; I < UnwindEdges.Num(); ++I)
63   Записывает в ProcUnwindEdges[I] значение UnwindEdges[I]
66 Цикл — for (auto I = Procedure.GetOpLocationsBegin(), J = OpLocations.GetData(), Last = J + OpLocations.Num(); J != Last; ++I, ++J)
68   Операция — new (I) FOpLocation(*J)
71 Если (FDebugger* Debugger = GetDebugger())
73   Цикл — for (auto I = Procedure.GetOpLocationsBegin(), Last = Procedure.GetOpLocationsEnd(); I != Last; ++I)
75     Вызывает Debugger->AddLocation(Context, *FilePath, I->Location)
79 Цикл — for (auto I = Procedure.GetRegisterNamesBegin(), J = RegisterNames.GetData(), Last = J + RegisterNames.Num(); J != Last; ++I, ++J)
81   Операция — new (I) FRegisterName(*J)
85 Объявляет — auto FixupLabel = [&](FLabelOffset& LabelOffset, uint32 LabelOffsetOffset) { const int32 LabelIndex = LabelOffset.Offset; check(LabelIndex >= 0 && LabelIndex < LabelOffsets.Num()); const uint32 TargetLabelOffset = LabelOffsets[LabelIndex]; checkf(TargetLabelOffset != UINT32_MAX, TEXT("Label was emitted but not bound")); const int64 RelativeOffset = static_cast<int64>(TargetLabelOffset) - LabelOffsetOffset; check(RelativeOffset >= INT32_MIN && RelativeOffset <= INT32_MAX); LabelOffset.Offset = static_cast<int32>(RelativeOffset); };
96 Перебор — for (uint32 LabelOffsetOffset : LabelOffsetOffsets)
98   Вызывает check(static_cast<size_t>(LabelOffsetOffset) < static_cast<size_t>(OpBytes.Num()))
99   Объявляет — FLabelOffset& LabelOffset = *BitCast<FLabelOffset*>(BitCast<uint8*>(Procedure.GetOpsBegin()) + LabelOffsetOffset);
100   Вызывает FixupLabel(LabelOffset, LabelOffsetOffset)
102 Цикл — for (FLabelOffset* LabelOffset = Procedure.GetLabelsBegin(); LabelOffset != Procedure.GetLabelsEnd(); ++LabelOffset)
104   Объявляет — uint32 LabelOffsetOffset = BitCast<uint8*>(LabelOffset) - BitCast<uint8*>(Procedure.GetOpsBegin());
105   Вызывает FixupLabel(*LabelOffset, LabelOffsetOffset)
107 Цикл — for (FUnwindEdge* UnwindEdge = Procedure.GetUnwindEdgesBegin(); UnwindEdge != Procedure.GetUnwindEdgesEnd(); ++UnwindEdge)
109   Объявляет — uint32 LabelOffsetOffset = BitCast<uint8*>(&UnwindEdge->OnUnwind) - BitCast<uint8*>(Procedure.GetOpsBegin());
110   Вызывает FixupLabel(UnwindEdge->OnUnwind, LabelOffsetOffset)
113 Объявляет — TUniquePtr<BytecodeAnalysis::FCFG> CFG = BytecodeAnalysis::MakeBytecodeCFG(Procedure);
115 Если (bEnableRegisterAllocation && CVarBytecodeRegisterAllocation.GetValueOnAnyThread() == BytecodeRegisterAllocation::AllocateRegisters)
117   Вызывает BytecodeAnalysis::AllocateRegisters(Procedure, *CFG)
119 Иначе
121   Объявляет — using BytecodeAnalysis::FLiveRange;
122   Если (CVarBytecodeRegisterAllocation.GetValueOnAnyThread() == BytecodeRegisterAllocation::SetLiveRanges)
124     Объявляет — TUniquePtr<BytecodeAnalysis::FLiveness> Liveness = BytecodeAnalysis::ComputeBytecodeLiveness(*CFG, Procedure);
125     Объявляет — TArray<FLiveRange> LiveRanges = BytecodeAnalysis::ComputeLiveRanges(Procedure, *Liveness);
126     Объявляет — FRegisterIndex PinnedEnd = FRegisterIndex{FRegisterIndex::PARAMETER_START + Procedure.NumPositionalParameters + Procedure.NumNamedParameters};
127     Цикл — for (FRegisterName* RegisterName = Procedure.GetRegisterNamesBegin(); RegisterName != Procedure.GetRegisterNamesEnd(); ++RegisterName)
129       Записывает в RegisterName->LiveRange значение RegisterName->Index < PinnedEnd ? FLiveRange::Top() : LiveRanges[RegisterName->Index.Index]
131     Перебор — for (uint32 ResetOffset : ResetOffsets)
133       Объявляет — FOpReset* ResetOp = BitCast<FOpReset*>(Procedure.GetPCForOffset(ResetOffset));
134       Записывает в ResetOp->LiveRange значение LiveRanges[ResetOp->Dest.Index]
137   Иначе
139     Цикл — for (FRegisterName* RegisterName = Procedure.GetRegisterNamesBegin(); RegisterName != Procedure.GetRegisterNamesEnd(); ++RegisterName)
141       Записывает в RegisterName->LiveRange значение FLiveRange::Top()
143     Перебор — for (uint32 ResetOffset : ResetOffsets)
145       Записывает в BitCast<FOpReset*>(Procedure.GetPCForOffset(ResetOffset))->LiveRange значение FLiveRange::Top()
150 Вызывает BytecodeAnalysis::AnalyzeAndTransformResets(Procedure, *CFG)
152 Если (CVarDumpBytecode.GetValueOnAnyThread())
154   Объявляет — FString PrintedProcedure = PrintProcedure(Context, Procedure);
155   Вызывает UE_LOGF(LogVerseVM, Display, "Disassembly:\n%ls", *PrintedProcedure)
158 Возвращает Procedure
```

<a id="sym-1248928"></a>

## Verse::FOpEmitter::MakeProcedure::__anon2b9a77f00102

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodeEmitter.cpp, строка 85 · function

```
Verse::FOpEmitter::MakeProcedure::__anon2b9a77f00102(FLabelOffset& LabelOffset, uint32 LabelOffsetOffset)
```

Лямбда AST · строки 85–95

```
85 Захват лямбды — [&]
86 Объявляет — const int32 LabelIndex = LabelOffset.Offset;
87 Вызывает check(LabelIndex >= 0 && LabelIndex < LabelOffsets.Num())
89 Объявляет — const uint32 TargetLabelOffset = LabelOffsets[LabelIndex];
90 Вызывает checkf(TargetLabelOffset != UINT32_MAX, TEXT("Label was emitted but not bound"))
92 Объявляет — const int64 RelativeOffset = static_cast<int64>(TargetLabelOffset) - LabelOffsetOffset;
93 Вызывает check(RelativeOffset >= INT32_MIN && RelativeOffset <= INT32_MAX)
94 Записывает в LabelOffset.Offset значение static_cast<int32>(RelativeOffset)
```

<a id="sym-1248929"></a>

## Verse::__anonc7c1dba10111::FJumpTargetHandler::operator ()

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 28 · function

```
void Verse::__anonc7c1dba10111::FJumpTargetHandler::operator ()(OpType & Op)
```

Передаёт управление Op.ForEachJump с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Op.ForEachJump(*this)
```

<a id="sym-1248930"></a>

## Verse::__anonc7c1dba10111::FJumpTargetHandler::operator ()

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 33 · function

```
void Verse::__anonc7c1dba10111::FJumpTargetHandler::operator ()(FLabelOffset & LabelOffset,const TCHAR * Name)
```

AST · строки 33–40

```
35 Объявляет — const FOp* TargetOp = LabelOffset.GetLabeledPC();
36 Если (!JumpTargetToLabelIndexMap.Contains(TargetOp))
38   Вызывает JumpTargetToLabelIndexMap.Add(TargetOp, FString::Printf(TEXT("L%u"), JumpTargetToLabelIndexMap.Num()))
```

<a id="sym-1248931"></a>

## Verse::__anonc7c1dba10111::FJumpTargetHandler::operator ()

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 42 · function

```
void Verse::__anonc7c1dba10111::FJumpTargetHandler::operator ()(TOperandRange<FLabelOffset> LabelOffsets,const TCHAR * Name)
```

AST · строки 42–48

```
44 Цикл — for (int32 Index = 0; Index < LabelOffsets.Num; ++Index)
46   Вызывает (*this)(Procedure.GetLabelsBegin()[LabelOffsets.Index + Index], Name)
```

<a id="sym-1248932"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::FBytecodePrinter

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 53 · function

```
Verse::__anonc7c1dba10111::FBytecodePrinter::FBytecodePrinter(FAllocationContext Context,VProcedure & Procedure)
```

AST · строки 53–59

```
54 Инициализирует — : Context(Context) , Procedure(Procedure) , JumpTargetHandler{Procedure}
58 Вызывает JumpTargetHandler.JumpTargetToLabelIndexMap.Add(Procedure.GetOpsBegin(), TEXT("Entry"))
```

<a id="sym-1248933"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::Print

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 61 · function

```
FString Verse::__anonc7c1dba10111::FBytecodePrinter::Print()
```

AST · строки 61–181

```
64 Вызывает DispatchOps(Procedure, JumpTargetHandler)
67 Обновляет String операцией += с FString::Printf( TEXT("%s = procedure(%p):\n"), *Procedure.Name->AsString(), &Procedure)
73 Цикл — for (uint32 ConstantIndex = 0; ConstantIndex < Procedure.NumConstants; ++ConstantIndex)
75   Обновляет String операцией += с FString::Printf(TEXT("    c%u = %s\n"), ConstantIndex, *WriteToString<64>(Procedure.GetConstant(FConstantIndex{ConstantIndex}).ToString(Context, EValueStringFormat::CellsWithAddresses)))
81 Если (Procedure.NumRegisters)
83   Обновляет String операцией += с FString::Printf(TEXT("    # Frame contains %u registers: r0..r%u\n"), Procedure.NumRegisters, Procedure.NumRegisters - 1)
88 Обновляет String операцией += с FString::Printf(TEXT("    # Frame contains %u positional parameters\n"), Procedure.NumPositionalParameters)
89 Обновляет String операцией += с FString::Printf(TEXT("    # Frame contains %u named parameters\n"), Procedure.NumNamedParameters)
91 Если (Procedure.NumRegisterNames)
93   Объявляет — FRegisterName* RegisterNames = Procedure.GetRegisterNamesBegin();
94   Обновляет String операцией += с FString::Printf(TEXT("    # Frame contains %u named registers:\n"), Procedure.NumRegisterNames)
95   Цикл — for (uint32 i = 0; i < Procedure.NumRegisterNames; ++i)
97     Обновляет String операцией += с FString::Printf(TEXT("    #   r%u => %s\n"), RegisterNames[i].Index.Index, *RegisterNames[i].Name->AsString())
104 Объявляет — TUniquePtr<BytecodeAnalysis::FCFG> CFG = BytecodeAnalysis::MakeBytecodeCFG(Procedure);
105 Объявляет — TUniquePtr<BytecodeAnalysis::FLiveness> Liveness = BytecodeAnalysis::ComputeBytecodeLiveness(*CFG, Procedure);
106 Объявляет — TArray<BytecodeAnalysis::FLiveRange> LiveRanges = BytecodeAnalysis::ComputeLiveRanges(Procedure, *Liveness);
107 Обновляет String операцией += с TEXT("    LiveRanges:\n")
108 Цикл — for (uint32 I = 0; I < LiveRanges.Num(); ++I)
110   Если (LiveRanges[I].IsDead())
112     Обновляет String операцией += с FString::Printf(TEXT("      r%u: [dead]\n"), I)
114   Иначе
116     Обновляет String операцией += с FString::Printf(TEXT("      r%u: [%u, %u]\n"), I, LiveRanges[I].Begin, LiveRanges[I].End)
122 Если (CVarDumpBytecodeAsCFG.GetValueOnAnyThread())
124   Объявляет — TUniquePtr<BytecodeAnalysis::FCFG> CFG = BytecodeAnalysis::MakeBytecodeCFG(Procedure);
125   Объявляет — TUniquePtr<BytecodeAnalysis::FLiveness> Liveness = BytecodeAnalysis::ComputeBytecodeLiveness(*CFG, Procedure);
126   Цикл — for (uint32 BlockIndex = 0; BlockIndex < CFG->Blocks.Num(); ++BlockIndex)
128     Объявляет — BytecodeAnalysis::FBasicBlock* Block = CFG->Blocks[BlockIndex].Get();
129     Обновляет String операцией += с FString::Printf(TEXT("bb#%u:\n"), BlockIndex)
131     Объявляет — auto GetLiveness = [](const BytecodeAnalysis::FLiveSet& Live) -> FString { bool bDidPrint = false; FString Result = "["; Live.ForEach([&](FRegisterIndex Register) { if (bDidPrint) { Result += TEXT(", "); } Result += FString::Printf(TEXT("r%u"), Register.Index); bDidPrint = true; }); Result += TEXT("]"); return Result; };
146     Объявляет — auto GetBlocks = [](const TArray<BytecodeAnalysis::FBasicBlock*>& Blocks) -> FString { FString Result = "["; bool bDidPrint = false; for (BytecodeAnalysis::FBasicBlock* Block : Blocks) { if (bDidPrint) { Result += TEXT(", "); } Result += FString::Printf(TEXT("bb#%u"), Block->Index); bDidPrint = true; } Result += TEXT("]"); return Result; };
162     Обновляет String операцией += с FString::Printf(TEXT("  live in: %s\n"), *GetLiveness(Liveness->LiveIn[BlockIndex]))
163     Обновляет String операцией += с FString::Printf(TEXT("  Predecessors: %s\n"), *GetBlocks(Block->Predecessors))
165     Цикл — for (FOp *Op = Procedure.GetPCForOffset(Block->First()), *Last = Procedure.GetPCForOffset(Block->Last()); Op <= Last;)
167       Записывает в Op значение DispatchOp(*Op, *this)
170     Обновляет String операцией += с FString::Printf(TEXT("  live out: %s\n"), *GetLiveness(Liveness->LiveOut[BlockIndex]))
171     Обновляет String операцией += с FString::Printf(TEXT("  Successors: %s\n\n"), *GetBlocks(Block->Successors))
174 Иначе
176   Вызывает DispatchOps(Procedure, *this)
178 Вызывает PrintLabelIfNeeded(Procedure.GetOpsEnd())
180 Возвращает MoveTemp(String)
```

<a id="sym-1248934"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::Print::__anonc7c1dba10202

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 131 · function

```
FString Verse::__anonc7c1dba10111::FBytecodePrinter::Print::__anonc7c1dba10202(const BytecodeAnalysis::FLiveSet& Live)
```

Лямбда AST · строки 131–144

```
131 Захват лямбды — []
132 Объявляет — bool bDidPrint = false;
133 Объявляет — FString Result = "[";
134 Вызывает Live.ForEach([&](FRegisterIndex Register) { if (bDidPrint) { Result += TEXT(", "); } Result += FString::Printf(TEXT("r%u"), Register.Index); bDidPrint = true; })
142 Обновляет Result операцией += с TEXT("]")
143 Возвращает Result
```

<a id="sym-1248935"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::Print::__anonc7c1dba10202::__anonc7c1dba10302

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 134 · function

```
Verse::__anonc7c1dba10111::FBytecodePrinter::Print::__anonc7c1dba10202::__anonc7c1dba10302(FRegisterIndex Register)
```

Лямбда AST · строки 134–141

```
134 Захват лямбды — [&]
135 Если (bDidPrint)
137   Обновляет Result операцией += с TEXT(", ")
139 Обновляет Result операцией += с FString::Printf(TEXT("r%u"), Register.Index)
140 Записывает в bDidPrint значение true
```

<a id="sym-1248936"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::Print::__anonc7c1dba10402

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 146 · function

```
FString Verse::__anonc7c1dba10111::FBytecodePrinter::Print::__anonc7c1dba10402(const TArray<BytecodeAnalysis::FBasicBlock*>& Blocks)
```

Лямбда AST · строки 146–160

```
146 Захват лямбды — []
147 Объявляет — FString Result = "[";
148 Объявляет — bool bDidPrint = false;
149 Перебор — for (BytecodeAnalysis::FBasicBlock* Block : Blocks)
151   Если (bDidPrint)
153     Обновляет Result операцией += с TEXT(", ")
155   Обновляет Result операцией += с FString::Printf(TEXT("bb#%u"), Block->Index)
156   Записывает в bDidPrint значение true
158 Обновляет Result операцией += с TEXT("]")
159 Возвращает Result
```

<a id="sym-1248937"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintLabelIfNeeded

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 183 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintLabelIfNeeded(const FOp * Op)
```

AST · строки 183–192

```
186 Если (FString* Label = JumpTargetHandler.JumpTargetToLabelIndexMap.Find(Op))
188   Обновляет String операцией += с TEXT("   ")
189   Обновляет String операцией += с *Label
190   Обновляет String операцией += с TEXT(":\n")
```

<a id="sym-1248938"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::operator ()

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 195 · function

```
FOp * Verse::__anonc7c1dba10111::FBytecodePrinter::operator ()(OpType & Op)
```

AST · строки 195–206

```
197 Вызывает PrintLabelIfNeeded(&Op)
199 Обновляет String операцией += с FString::Printf(TEXT("    %5u | "), Procedure.BytecodeOffset(Op))
201 Вызывает PrintOpWithOperands(Op)
203 Обновляет String операцией += с TEXT('\n')
205 Возвращает &Op + 1
```

<a id="sym-1248939"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintRegister

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 215 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintRegister(FRegisterIndex Register)
```

AST · строки 215–225

```
217 Если (Register.Index == FRegisterIndex::UNINITIALIZED)
219   Обновляет String операцией += с FString::Printf(TEXT("r(UNINITIALIZED)"))
221 Иначе
223   Обновляет String операцией += с FString::Printf(TEXT("r%u"), Register.Index)
```

<a id="sym-1248940"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 227 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand(FRegisterIndex Operand)
```

Передаёт управление PrintRegister с аргументами Operand. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает PrintRegister(Operand)
```

<a id="sym-1248941"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 232 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand(FValueOperand ValueOperand)
```

AST · строки 232–248

```
234 Если (ValueOperand.IsRegister())
236   Вызывает PrintRegister(ValueOperand.AsRegister())
238 Иначе
238   Если (ValueOperand.IsConstant())
240     Объявляет — FConstantIndex ConstantIndex = ValueOperand.AsConstant();
241     Обновляет String операцией += с FString::Printf(TEXT("c%u="), ConstantIndex.Index)
242     Обновляет String операцией += с Procedure.GetConstant(ConstantIndex).ToString(Context, EValueStringFormat::CellsWithAddresses)
244   Иначе
246     Обновляет String операцией += с "Empty"
```

<a id="sym-1248942"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 251 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand(TWriteBarrier<CellType> & ValueOperand)
```

AST · строки 251–267

```
253 Если (!ValueOperand)
255   Обновляет String операцией += с TEXT("Uninitialized")
256   Завершает вызов без значения
259 Если (TWriteBarrier<CellType>::bIsVValue)
261   Обновляет String операцией += с ValueOperand.Get().ToString(Context, EValueStringFormat::CellsWithAddresses)
263 Иначе
265   Обновляет String операцией += с ValueOperand->ToString(Context, EValueStringFormat::CellsWithAddresses)
```

<a id="sym-1248943"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 269 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand(TOperandRange<FValueOperand> ValueOperands)
```

AST · строки 269–280

```
271 Обновляет String операцией += с TEXT("(")
272 Объявляет — const TCHAR* Separator = TEXT("");
273 Цикл — for (int32 Index = 0; Index < ValueOperands.Num; ++Index)
275   Обновляет String операцией += с Separator
276   Записывает в Separator значение TEXT(", ")
277   Вызывает PrintValueOperand(Procedure.GetOperandsBegin()[ValueOperands.Index + Index])
279 Обновляет String операцией += с TEXT(")")
```

<a id="sym-1248944"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 283 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintValueOperand(TOperandRange<TWriteBarrier<CellType>> ValueOperands)
```

AST · строки 283–295

```
285 Объявляет — TWriteBarrier<CellType>* Constants = BitCast<TWriteBarrier<CellType>*>(Procedure.GetConstantsBegin());
286 Обновляет String операцией += с TEXT("(")
287 Объявляет — const TCHAR* Separator = TEXT("");
288 Цикл — for (int32 Index = 0; Index < ValueOperands.Num; ++Index)
290   Обновляет String операцией += с Separator
291   Записывает в Separator значение TEXT(", ")
292   Вызывает PrintValueOperand(Constants[ValueOperands.Index + Index])
294 Обновляет String операцией += с TEXT(")")
```

<a id="sym-1248945"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintJumpOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 297 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintJumpOperand(FLabelOffset & Label)
```

AST · строки 297–302

```
299 Объявляет — FString* TargetLabel = JumpTargetHandler.JumpTargetToLabelIndexMap.Find(Label.GetLabeledPC());
300 Вызывает check(TargetLabel)
301 Обновляет String операцией += с *TargetLabel
```

<a id="sym-1248946"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintJumpOperand

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 304 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintJumpOperand(TOperandRange<FLabelOffset> Labels)
```

AST · строки 304–315

```
306 Обновляет String операцией += с TEXT("(")
307 Объявляет — const TCHAR* Separator = TEXT("");
308 Цикл — for (int32 Index = 0; Index < Labels.Num; ++Index)
310   Обновляет String операцией += с Separator
311   Записывает в Separator значение TEXT(", ")
312   Вызывает PrintJumpOperand(Procedure.GetLabelsBegin()[Labels.Index + Index])
314 Обновляет String операцией += с TEXT(")")
```

<a id="sym-1248947"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 318 · function

```
void Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands(OpType & Op)
```

AST · строки 318–370

```
320 Объявляет — const TCHAR* Separator = TEXT("");
321 Объявляет — auto PrintSeparator = [&] { String += Separator; Separator = TEXT(", "); };
326 Объявляет — bool bPrintedOp = false;
327 Объявляет — auto PrintOp = [&] { if (!bPrintedOp) { String += ToString(Op.Opcode); String += TEXT("("); bPrintedOp = true; } };
338 Вызывает Op.ForEachOperand([&](EOperandRole Role, auto& Operand, const TCHAR* Name) { switch (Role) { case EOperandRole::ClobberDef: PrintValueOperand(Operand); String += TEXT(" <- "); break; case EOperandRole::UnifyDef: PrintValueOperand(Operand); String += TEXT(" = "); break; case EOperandRole::Use: case EOperandRole::Immediate: PrintOp(); PrintSeparator(); String.Append(Name).Append(TEXT(": ")); PrintValueOperand(Operand); break; default: VERSE_UNREACHABLE(); } })
361 Вызывает PrintOp()
363 Вызывает Op.ForEachJump([&](auto& Label, const TCHAR* Name) { PrintSeparator(); String.Append(Name).Append(": "); PrintJumpOperand(Label); })
369 Обновляет String операцией += с TEXT(")")
```

<a id="sym-1248948"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10502

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 321 · function

```
Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10502
```

Лямбда AST · строки 321–324

```
321 Захват лямбды — [&]
322 Обновляет String операцией += с Separator
323 Записывает в Separator значение TEXT(", ")
```

<a id="sym-1248949"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10602

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 327 · function

```
Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10602
```

Лямбда AST · строки 327–334

```
327 Захват лямбды — [&]
328 Если (!bPrintedOp)
330   Обновляет String операцией += с ToString(Op.Opcode)
331   Обновляет String операцией += с TEXT("(")
332   Записывает в bPrintedOp значение true
```

<a id="sym-1248950"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10702

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 338 · function

```
Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10702(EOperandRole Role, auto& Operand, const TCHAR* Name)
```

Лямбда AST · строки 338–359

```
338 Захват лямбды — [&]
339 Выбор ветви — switch (Role)
341   Ветка EOperandRole::ClobberDef
342     Вызывает PrintValueOperand(Operand)
343     Обновляет String операцией += с TEXT(" <- ")
344     Выходит из ближайшего цикла или switch — break;
345   Ветка EOperandRole::UnifyDef
346     Вызывает PrintValueOperand(Operand)
347     Обновляет String операцией += с TEXT(" = ")
348     Выходит из ближайшего цикла или switch — break;
349   Ветка EOperandRole::Use
350   Ветка EOperandRole::Immediate
351     Вызывает PrintOp()
352     Вызывает PrintSeparator()
353     Вызывает String.Append(Name).Append(TEXT(": "))
354     Вызывает PrintValueOperand(Operand)
355     Выходит из ближайшего цикла или switch — break;
356   Ветка default
357     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1248951"></a>

## Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10802

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 363 · function

```
Verse::__anonc7c1dba10111::FBytecodePrinter::PrintOpWithOperands::__anonc7c1dba10802(auto& Label, const TCHAR* Name)
```

Лямбда AST · строки 363–367

```
363 Захват лямбды — [&]
364 Вызывает PrintSeparator()
365 Вызывает String.Append(Name).Append(": ")
366 Вызывает PrintJumpOperand(Label)
```

<a id="sym-1248952"></a>

## Verse::PrintProcedure

Source/Runtime/CoreUObject/Private/VerseVM/VVMBytecodePrinting.cpp, строка 375 · function

```
FString Verse::PrintProcedure(FAllocationContext Context,VProcedure & Procedure)
```

AST · строки 375–379

```
377 Объявляет — FBytecodePrinter Printer{Context, Procedure};
378 Возвращает Printer.Print()
```

<a id="sym-1248953"></a>

## Verse::GetTraceFuncList

Source/Runtime/CoreUObject/Private/VerseVM/VVMCVars.cpp, строка 11 · function

```
const TArray<FString> & Verse::GetTraceFuncList()
```

Границы Ctags · строки 11–14

```
13 Возвращает TraceFuncList
```

<a id="sym-1248954"></a>

## Verse::__anon1b24c0060102

Source/Runtime/CoreUObject/Private/VerseVM/VVMCVars.cpp, строка 18 · function

```
Verse::__anon1b24c0060102(IConsoleVariable* Variable)
```

Лямбда AST · строки 18–21

```
18 Захват лямбды — []
19 Объявляет — const FString FuncList = Variable->GetString().TrimQuotes();
20 Вызывает FuncList.ParseIntoArray(TraceFuncList, TEXT(","))
```

<a id="sym-1248955"></a>

## Verse::DEFINE_BASE_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 19 · prototype

```
Verse::DEFINE_BASE_VCPPCLASSINFO(VCell)
```

[Одноимённые определения макроса](macros.md#macro-392)

<a id="sym-1248956"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 20 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VHeapValue)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248957"></a>

## Verse::VCell::VCell

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 26 · function

```
Verse::VCell::VCell(FAllocationContext Context,const VEmergentType * EmergentType)
```

AST · строки 26–36

```
27 Инициализирует — : EmergentTypeOffset(FHeap::EmergentTypePtrToOffset(EmergentType))
29 Вызывает checkSlow(FHeap::OwnsAddress(this))
31 Вызывает Context.RunWriteBarrierNonNull(EmergentType)
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Вызывает Context.RecordCell(this)
```

<a id="sym-1248958"></a>

## Verse::VCell::SetEmergentType

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 38 · function

```
void Verse::VCell::SetEmergentType(FAccessContext Context,VEmergentType * EmergentType)
```

AST · строки 38–42

```
40 Вызывает Context.RunWriteBarrierNonNull(EmergentType)
41 Записывает в EmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(EmergentType)
```

<a id="sym-1248959"></a>

## Verse::VCell::SetEmergentType

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 44 · function

```
void Verse::VCell::SetEmergentType(FAccessContext Context,uint32 Offset)
```

AST · строки 44–48

```
46 Вызывает Context.RunWriteBarrierNonNull(FHeap::EmergentTypeOffsetToPtr(Offset))
47 Записывает в EmergentTypeOffset значение Offset
```

<a id="sym-1248960"></a>

## Verse::VCell::DebugName

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 50 · function

```
FString Verse::VCell::DebugName() const
```

AST · строки 50–53

```
52 Возвращает GetEmergentType()->CppClassInfo->DebugName()
```

<a id="sym-1248961"></a>

## Verse::VCell::ConductCensus

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 55 · function

```
void Verse::VCell::ConductCensus()
```

AST · строки 55–58

```
57 Вызывает GetEmergentType()->CppClassInfo->ConductCensus(this)
```

<a id="sym-1248962"></a>

## Verse::VCell::RunDestructor

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 60 · function

```
void Verse::VCell::RunDestructor()
```

AST · строки 60–65

```
62 Объявляет — VCppClassInfo* CppClassInfo = GetEmergentType()->CppClassInfo;
63 Вызывает checkSlow(CppClassInfo->RunDestructor)
64 Вызывает CppClassInfo->RunDestructor(this)
```

<a id="sym-1248963"></a>

## Verse::VCell::Equal

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 67 · function

```
ECompares Verse::VCell::Equal(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

AST · строки 67–70

```
69 Возвращает GetEmergentType()->CppClassInfo->Equal(Context, this, Other, HandlePlaceholder)
```

<a id="sym-1248964"></a>

## Verse::VCell::Melt

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 72 · function

```
VValue Verse::VCell::Melt(FAllocationContext Context)
```

AST · строки 72–75

```
74 Возвращает GetEmergentType()->CppClassInfo->Melt(Context, this)
```

<a id="sym-1248965"></a>

## Verse::VCell::Freeze

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 77 · function

```
FOpResult Verse::VCell::Freeze(FAllocationContext Context,VTask * Task)
```

AST · строки 77–80

```
79 Возвращает GetEmergentType()->CppClassInfo->Freeze(Context, this, Task)
```

<a id="sym-1248966"></a>

## Verse::VCell::Subsumes

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 82 · function

```
bool Verse::VCell::Subsumes(FAllocationContext Context,VValue Value)
```

AST · строки 82–85

```
84 Возвращает GetEmergentType()->CppClassInfo->Subsumes(Context, this, Value)
```

<a id="sym-1248967"></a>

## Verse::VCell::VisitMembers

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 87 · function

```
void Verse::VCell::VisitMembers(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

AST · строки 87–90

```
89 Вызывает GetEmergentType()->CppClassInfo->VisitMembers(Context, this, Visitor)
```

<a id="sym-1248968"></a>

## Verse::VCell::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 92 · function

```
void Verse::VCell::SerializeLayout(FAllocationContext Context,const VCppClassInfo * CppClassInfo,VCell * & This,FArchive & Ar)
```

AST · строки 92–97

```
94 Объявляет — FStructuredArchiveFromArchive StructuredArchive(Ar);
95 Объявляет — FStructuredArchiveVisitor Visitor(Context, StructuredArchive.GetSlot().EnterRecord());
96 Вызывает CppClassInfo->SerializeLayout(Context, This, Visitor)
```

<a id="sym-1248969"></a>

## Verse::VCell::Serialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 99 · function

```
void Verse::VCell::Serialize(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 99–102

```
101 Вызывает GetEmergentType()->CppClassInfo->Serialize(Context, this, Visitor)
```

<a id="sym-1248970"></a>

## Verse::VCell::Serialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 104 · function

```
void Verse::VCell::Serialize(FAllocationContext Context,FArchive & Ar)
```

AST · строки 104–109

```
106 Объявляет — FStructuredArchiveFromArchive StructuredArchive(Ar);
107 Объявляет — FStructuredArchiveVisitor Visitor(Context, StructuredArchive.GetSlot().EnterRecord());
108 Вызывает Serialize(Context, Visitor)
```

<a id="sym-1248971"></a>

## Verse::VCell::InitializeGlobals

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 111 · function

```
void Verse::VCell::InitializeGlobals(FAllocationContext Context)
```

AST · строки 111–114

```
113 Вызывает GlobalStrongCellRegistry.Get().Emplace()
```

<a id="sym-1248972"></a>

## Verse::VCell::ConductCensusImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 116 · function

```
void Verse::VCell::ConductCensusImpl()
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-1248973"></a>

## Verse::VCell::EqualImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 120 · function

```
ECompares Verse::VCell::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

AST · строки 120–123

```
122 Возвращает ECompares::Undecidable
```

<a id="sym-1248974"></a>

## Verse::VCell::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 125 · function

```
uint32 Verse::VCell::GetTypeHashImpl()
```

Передаёт управление V_DIE с аргументами "VCell subtype without `GetTypeHashImpl` override called! Either this type should have an override " "if hashable OR a non-hashable type is being hashed which is an error.". Сам вызов записан как отдельная инструкция.

AST · строки 125–129

```
127 Вызывает V_DIE("VCell subtype without `GetTypeHashImpl` override called! Either this type should have an override " "if hashable OR a non-hashable type is being hashed which is an error.")
```

<a id="sym-1248975"></a>

## Verse::VCell::MeltImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 131 · function

```
VValue Verse::VCell::MeltImpl(FAllocationContext Context)
```

Передаёт управление V_DIE с аргументами "VCell subtype without `MeltImpl` override called! Either this type should have an override " "or an invalid subtype is being melted.". Сам вызов записан как отдельная инструкция.

AST · строки 131–135

```
133 Вызывает V_DIE("VCell subtype without `MeltImpl` override called! Either this type should have an override " "or an invalid subtype is being melted.")
```

<a id="sym-1248976"></a>

## Verse::VCell::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 137 · function

```
FOpResult Verse::VCell::FreezeImpl(FAllocationContext Context,VTask * Task)
```

AST · строки 137–142

```
139 Вызывает V_DIE("VCell subtype '%s' without `FreezeImpl` override called! Either this type should have an override " "or an invalid subtype is being frozen.", GetCppClassInfo()->Name)
```

<a id="sym-1248977"></a>

## Verse::VCell::SubsumesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 144 · function

```
bool Verse::VCell::SubsumesImpl(FAllocationContext,VValue)
```

Передаёт управление V_DIE с аргументами "VCell subtype without `SubsumesImpl` override called!". Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает V_DIE("VCell subtype without `SubsumesImpl` override called!")
```

<a id="sym-1248978"></a>

## Verse::VCell::VisitMembersImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 149 · function

```
void Verse::VCell::VisitMembersImpl(FAllocationContext,FDebuggerVisitor &)
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-1248979"></a>

## Verse::VCell::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 153 · function

```
void Verse::VCell::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor &)
```

AST · строки 153–156

```
155 Вызывает V_DIE("VCell subtype '%s' without `SerializeImpl` override called!", GetCppClassInfo()->Name)
```

<a id="sym-1248980"></a>

## Verse::VCell::AddWeakMapping

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 158 · function

```
void Verse::VCell::AddWeakMapping(VCell * Map,VCell * Value)
```

AST · строки 158–164

```
160 Объявляет — FWeakKeyMapGuard Guard(FHeapPageHeader::Get(this));
161 Объявляет — FWeakKeyMap* KeyMap = Guard.Get();
162 Вызывает KeyMap->Add(this, Map, Value)
163 Обновляет GCData операцией |= с GCDataIsWeakKeyBit
```

<a id="sym-1248981"></a>

## Verse::VCell::RemoveWeakMapping

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 166 · function

```
void Verse::VCell::RemoveWeakMapping(VCell * Map)
```

AST · строки 166–173

```
168 Объявляет — FWeakKeyMapGuard Guard(FHeapPageHeader::Get(this));
169 Если (FWeakKeyMap* KeyMap = Guard.TryGet())
171   Вызывает KeyMap->Remove(this, Map)
```

<a id="sym-1248982"></a>

## Verse::VCell::HasWeakMappings

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 175 · function

```
bool Verse::VCell::HasWeakMappings()
```

AST · строки 175–188

```
179 Объявляет — FWeakKeyMapGuard Guard(FHeapPageHeader::Get(this));
180 Если (FWeakKeyMap* KeyMap = Guard.TryGet())
182   Возвращает KeyMap->HasEntriesForKey(this)
184 Иначе
186   Возвращает false
```

<a id="sym-1248983"></a>

## Verse::VCell::VisitReferences

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 190 · function

```
void Verse::VCell::VisitReferences(FMarkStackVisitor & Visitor)
```

AST · строки 190–193

```
192 Вызывает GetEmergentType()->CppClassInfo->VisitReferences(this, Visitor)
```

<a id="sym-1248984"></a>

## Verse::VCell::VisitReferences

Source/Runtime/CoreUObject/Private/VerseVM/VVMCell.cpp, строка 195 · function

```
void Verse::VCell::VisitReferences(FAbstractVisitor & Visitor)
```

AST · строки 195–198

```
197 Вызывает GetEmergentType()->CppClassInfo->VisitReferences(this, Visitor)
```

<a id="sym-1248985"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 57 · function

```
void Verse::Visit(TVisitor & Visitor,VArchetype::VEntry & Entry)
```

AST · строки 57–63

```
59 Вызывает Visitor.Visit(Entry.Name, TEXT("Name"))
60 Вызывает Visitor.Visit(Entry.Type, TEXT("Type"))
61 Вызывает Visitor.Visit(Entry.Value, TEXT("Value"))
62 Вызывает Visitor.Visit(reinterpret_cast<std::underlying_type_t<EArchetypeEntryFlags>&>(Entry.Flags), TEXT("Flags"))
```

<a id="sym-1248986"></a>

## Verse::VArchetype::VEntry::IsMethod

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 65 · function

```
bool Verse::VArchetype::VEntry::IsMethod() const
```

Границы Ctags · строки 65–73

```
67 Объявляет — VValue EntryValue = Value.Get();
68 Если (VFunction* EntryFunction = EntryValue.DynamicCast<VFunction>())
70   Возвращает !EntryFunction->HasSelf()
72 Возвращает false
```

<a id="sym-1248987"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 75 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VArchetype)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248988"></a>

## Verse::VArchetype::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 79 · function

```
void Verse::VArchetype::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 79–84

```
81 Вызывает Visitor.Visit(Class, TEXT("Class"))
82 Вызывает Visitor.Visit(NextArchetype, TEXT("NextArchetype"))
83 Вызывает Visitor.Visit(Entries, NumEntries, TEXT("Entries"))
```

<a id="sym-1248989"></a>

## Verse::VArchetype::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 86 · function

```
void Verse::VArchetype::SerializeLayout(FAllocationContext Context,VArchetype * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 86–99

```
88 Объявляет — uint32 NumEntries = 0;
89 Если (!Visitor.IsLoading())
91   Записывает в NumEntries значение This->NumEntries
94 Вызывает Visitor.Visit(NumEntries, TEXT("NumEntries"))
95 Если (Visitor.IsLoading())
97   Записывает в This значение &VArchetype::NewUninitialized(Context, NumEntries)
```

<a id="sym-1248990"></a>

## Verse::VArchetype::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 101 · function

```
void Verse::VArchetype::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 101–106

```
103 Вызывает Visitor.Visit(Class, TEXT("Class"))
104 Вызывает Visitor.Visit(NextArchetype, TEXT("NextArchetype"))
105 Вызывает Visitor.Visit(Entries, NumEntries, TEXT("Entries"))
```

<a id="sym-1248991"></a>

## Verse::VArchetype::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 108 · function

```
void Verse::VArchetype::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 108–129

```
110 Если (IsCellFormat(Format))
112   Вызывает Builder.Append(UTF8TEXT("\n"))
113   Цикл — for (uint32 Index = 0; Index < NumEntries; ++Index)
115     Объявляет — const VEntry& Entry = Entries[Index];
116     Операция — Builder << UTF8TEXT("\t")
117     Вызывает Builder.Appendf(UTF8TEXT("UniqueString(\"%s\")"), Verse::Names::RemoveQualifier(Entry.Name->AsStringView()).GetData())
118     Операция — Builder << UTF8TEXT(" : Entry(Value: ")
119     Вызывает Entry.Value.Get().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
120     Операция — Builder << UTF8TEXT(", IsConstant: ")
121     Операция — Builder << (Entry.IsConstant() ? UTF8TEXT("true") : UTF8TEXT("false"))
122     Операция — Builder << UTF8TEXT(", HasDefaultValueExpression: ")
123     Операция — Builder << (Entry.HasDefaultValueExpression() ? UTF8TEXT("true") : UTF8TEXT("false"))
124     Операция — Builder << UTF8TEXT(", IsNative: ")
125     Операция — Builder << (Entry.IsNativeRepresentation() ? UTF8TEXT("true") : UTF8TEXT("false"))
126     Операция — Builder << UTF8TEXT("))\n")
```

<a id="sym-1248992"></a>

## Verse::VArchetype::LoadFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 131 · function

```
VValue Verse::VArchetype::LoadFunction(FAllocationContext Context,VUniqueString & FieldName,VValue SelfObject)
```

AST · строки 131–150

```
135 Цикл — for (uint32 Index = 0; Index < NumEntries; ++Index)
137   Объявляет — VEntry& CurrentEntry = Entries[Index];
138   Если (*CurrentEntry.Name.Get() != FieldName)
140     Переходит к следующей итерации — continue;
143   Если (VFunction* Function = Entries[Index].Value.Get().DynamicCast<VFunction>(); Function && !Function->HasSelf())
145     Объявляет — VFunction& NewFunction = Function->Bind(Context, SelfObject);
146     Возвращает NewFunction
149 Возвращает VValue()
```

<a id="sym-1248993"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 152 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VClass)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1248994"></a>

## Verse::VClass::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 156 · function

```
void Verse::VClass::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 156–166

```
158 Вызывает Visitor.Visit(Archetype, TEXT("Archetype"))
159 Вызывает Visitor.Visit(Constructor, TEXT("Constructor"))
160 Вызывает Visitor.Visit(Blocks, TEXT("Blocks"))
161 Вызывает Visitor.Visit(NativeConstructorEmergentType, TEXT("NativeConstructorEmergentType"))
162 Вызывает Visitor.Visit(Inherited, NumInherited, TEXT("Inherited"))
164 Объявляет — FCellUniqueLock Lock(Mutex);
165 Вызывает Visitor.Visit(EmergentTypesCache, TEXT("EmergentTypesCache"))
```

<a id="sym-1248995"></a>

## Verse::VClass::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 168 · function

```
void Verse::VClass::SerializeLayout(FAllocationContext Context,VClass * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 168–182

```
170 Объявляет — int32 NumInherited = 0;
171 Если (!Visitor.IsLoading())
173   Записывает в NumInherited значение This->NumInherited
176 Вызывает Visitor.Visit(NumInherited, TEXT("NumInherited"))
177 Если (Visitor.IsLoading())
179   Объявляет — size_t NumBytes = offsetof(VClass, Inherited) + NumInherited * sizeof(Inherited[0]);
180   Записывает в This значение new (Context.Allocate(FHeap::DestructorSpace, NumBytes)) VClass(Context, NumInherited)
```

<a id="sym-1248996"></a>

## Verse::VClass::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 184 · function

```
void Verse::VClass::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 184–193

```
186 Вызывает VNamedType::SerializeImpl(Context, Visitor)
187 Вызывает Visitor.Visit(reinterpret_cast<std::underlying_type_t<EKind>&>(Kind), TEXT("Kind"))
188 Вызывает Visitor.Visit(reinterpret_cast<std::underlying_type_t<EFlags>&>(Flags), TEXT("Flags"))
189 Вызывает Visitor.Visit(Archetype, TEXT("Archetype"))
190 Вызывает Visitor.Visit(Constructor, TEXT("Constructor"))
191 Вызывает Visitor.Visit(Blocks, TEXT("Blocks"))
192 Вызывает Visitor.Visit(Inherited, NumInherited, TEXT("Inherited"))
```

<a id="sym-1248997"></a>

## Verse::VClass::VClass

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 195 · function

```
Verse::VClass::VClass(FAllocationContext Context,VPackage * InPackageScope,VArray * InPath,VArray * InClassName,VArray * InAttributeIndices,VArray * InAttributes,VValue InImportStruct,bool bInNativeBound,EKind InKind,EFlags InFlags,const TArray<VClass * > & InInherited,VArchetype & InArchetype,VProcedure & InConstructor,VProcedure * InBlocks)
```

AST · строки 195–272

```
210 Инициализирует — : VNamedType( Context, &GlobalTrivialEmergentType.Get(Context), InPackageScope, InPath, InClassName, InAttributeIndices, InAttributes, InImportStruct, bInNativeBound) , Kind(InKind) , Flags(InFlags) , NumInherited(InInherited.Num())
224 Вызывает checkSlow(!IsNativeBound() || IsNativeRepresentation())
226 Цикл — for (int32 Index = 0; Index < NumInherited; ++Index)
228   Операция — new (&Inherited[Index]) TWriteBarrier<VClass>(Context, InInherited[Index])
234 Вызывает Archetype.Set(Context, VArchetype::NewUninitialized(Context, InArchetype.NumEntries))
236 Вызывает Archetype->Class.Set(Context, *this)
238 Объявляет — VClass* SuperClass = nullptr;
239 Объявляет — VValue NextArchetype = VValue();
240 Если (NumInherited > 0 && Inherited[0]->GetKind() == VClass::EKind::Class)
242   Записывает в SuperClass значение Inherited[0].Get()
243   Записывает в NextArchetype значение *SuperClass->Archetype
246 Вызывает Archetype->NextArchetype.Set(Context, NextArchetype)
251 Объявляет — VScope& ClassScope = VScope::New(Context, *Archetype);
252 Вызывает Constructor.Set(Context, VFunction::NewUnbound(Context, InConstructor, ClassScope))
253 Если (!CVarUObjectLeniency.GetValueOnAnyThread())
255   Если (Kind == EKind::Class)
257     Вызывает Blocks.Set(Context, VFunction::NewUnbound(Context, *InBlocks, ClassScope))
260 Цикл — for (uint32 Index = 0; Index < InArchetype.NumEntries; ++Index)
262   Объявляет — VArchetype::VEntry& CurrentEntry = *new (&Archetype->Entries[Index]) VArchetype::VEntry(InArchetype.Entries[Index]);
263   Если (VProcedure* CurrentProcedure = CurrentEntry.Value.Get().DynamicCast<VProcedure>())
265     Вызывает CurrentEntry.Value.Set(Context, VFunction::NewUnbound(Context, CurrentEntry.Value.Get(), ClassScope))
267   Иначе
267     Если (VNativeProcedure* CurrentNativeProcedure = CurrentEntry.Value.Get().DynamicCast<VNativeProcedure>())
269       Вызывает CurrentEntry.Value.Set(Context, VFunction::NewUnbound(Context, CurrentEntry.Value.Get(), ClassScope))
```

<a id="sym-1248998"></a>

## Verse::VClass::VClass

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 274 · function

```
Verse::VClass::VClass(FAllocationContext Context,int32 InNumInherited)
```

AST · строки 274–282

```
275 Инициализирует — : VNamedType(Context, &GlobalTrivialEmergentType.Get(Context), nullptr, nullptr, nullptr, nullptr, nullptr, VValue(), false) , NumInherited(InNumInherited)
278 Цикл — for (int32 Index = 0; Index < NumInherited; ++Index)
280   Операция — new (&Inherited[Index]) TWriteBarrier<VClass>{}
```

<a id="sym-1248999"></a>

## Verse::VClass::NewVObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 284 · function

```
VValueObject & Verse::VClass::NewVObject(FAllocationContext Context,VArchetype & InArchetype)
```

Границы Ctags · строки 284–290

```
286 Вызывает V_DIE_IF(IsNativeRepresentation())
288 Объявляет — VEmergentType& NewEmergentType = GetOrCreateEmergentTypeForVObject(Context, &VValueObject::StaticCppClassInfo, InArchetype);
289 Возвращает NewVObjectOfEmergentType(Context, NewEmergentType)
```

<a id="sym-1249000"></a>

## Verse::VClass::NewVObjectOfEmergentType

Source/Runtime/CoreUObject/Private/VerseVM/VVMClass.cpp, строка 292 · function

```
VValueObject & Verse::VClass::NewVObjectOfEmergentType(FAllocationContext Context,VEmergentType & EmergentType)
```

Границы Ctags · строки 292–302

```
294 Объявляет — VValueObject& NewObject = VValueObject::NewUninitialized(Context, EmergentType);
296 Если (Kind == EKind::Struct)
298   Вызывает NewObject.SetIsStruct()
301 Возвращает NewObject
```

