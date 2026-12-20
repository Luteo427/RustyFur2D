# Записи 1882001–1883000

[По модулям](README.md) · [Предыдущий том](symbols-1882.md) · [Следующий том](symbols-1884.md)

<a id="sym-1882001"></a>

## google::protobuf::Descriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 671 · function

```
const FeatureSet & google::protobuf::Descriptor::features() const
```

Границы Ctags · строки 671–671

```
671 Возвращает *merged_features_
```

<a id="sym-1882002"></a>

## google::protobuf::Descriptor::CopyJsonNameTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 675 · prototype

```
void google::protobuf::Descriptor::CopyJsonNameTo(DescriptorProto * proto) const
```

Комментарий исходника

```
Fill the json_name field of FieldDescriptorProto.
```

<a id="sym-1882003"></a>

## google::protobuf::Descriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 681 · prototype

```
void google::protobuf::Descriptor::DebugString(int depth,std::string * contents,const DebugStringOptions & options,bool include_opening_clause) const
```

Комментарий исходника

```
Internal version of DebugString; controls the level of indenting for
correct depth. Takes |options| to control debug-string options, and
|include_opening_clause| to indicate whether the "message ... " part of the
clause has already been generated (this varies depending on context).
```

<a id="sym-1882004"></a>

## google::protobuf::Descriptor::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 687 · prototype

```
void google::protobuf::Descriptor::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1882005"></a>

## google::protobuf::Descriptor::Descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 739 · prototype

```
google::protobuf::Descriptor::Descriptor()
```

Комментарий исходника

```
Must be constructed using DescriptorPool.
```

<a id="sym-1882006"></a>

## google::protobuf::FieldDescriptor::FieldDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 768 · prototype

```
google::protobuf::FieldDescriptor::FieldDescriptor(const FieldDescriptor &)
```

Явное объявление · строки 768–768

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882007"></a>

## google::protobuf::FieldDescriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 769 · prototype

```
FieldDescriptor & google::protobuf::FieldDescriptor::operator =(const FieldDescriptor &)
```

Явное объявление · строки 769–769

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882008"></a>

## google::protobuf::FieldDescriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 847 · prototype

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::name() const
```

Комментарий исходника

```
Name of this field within the message.
```

<a id="sym-1882009"></a>

## google::protobuf::FieldDescriptor::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 849 · prototype

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::full_name() const
```

Комментарий исходника

```
Fully-qualified name of the field.
```

<a id="sym-1882010"></a>

## google::protobuf::FieldDescriptor::json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 851 · prototype

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::json_name() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882307)

Комментарий исходника

```
JSON name of this field.
```

<a id="sym-1882011"></a>

## google::protobuf::FieldDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 853 · prototype

```
const FileDescriptor * google::protobuf::FieldDescriptor::file() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882012"></a>

## google::protobuf::FieldDescriptor::is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 854 · prototype

```
bool google::protobuf::FieldDescriptor::is_extension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882013"></a>

## google::protobuf::FieldDescriptor::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 855 · prototype

```
int google::protobuf::FieldDescriptor::number() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882014"></a>

## google::protobuf::FieldDescriptor::lowercase_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 863 · prototype

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::lowercase_name() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882305)

Комментарий исходника

```
Same as name() except converted to lower-case.  This (and especially the
FindFieldByLowercaseName() method) can be useful when parsing formats
which prefer to use lowercase naming style.  (Although, technically
field names should be lowercased anyway according to the protobuf style
guide, so this only makes a difference when dealing with old .proto files
which do not follow the guide.)
```

<a id="sym-1882015"></a>

## google::protobuf::FieldDescriptor::camelcase_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 874 · prototype

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::camelcase_name() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882306)

Комментарий исходника

```
Same as name() except converted to camel-case.  In this conversion, any
time an underscore appears in the name, it is removed and the next
letter is capitalized.  Furthermore, the first letter of the name is
lower-cased.  Examples:
FooBar -> fooBar
foo_bar -> fooBar
fooBar -> fooBar
This (and especially the FindFieldByCamelcaseName() method) can be useful
when parsing formats which prefer to use camel-case naming style.
```

<a id="sym-1882016"></a>

## google::protobuf::FieldDescriptor::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 876 · prototype

```
Type google::protobuf::FieldDescriptor::type() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882312)

<a id="sym-1882017"></a>

## google::protobuf::FieldDescriptor::type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 878 · prototype

```
absl::string_view google::protobuf::FieldDescriptor::type_name() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882330)

Комментарий исходника

```
Name of the declared type.
```

<a id="sym-1882018"></a>

## google::protobuf::FieldDescriptor::cpp_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 879 · prototype

```
CppType google::protobuf::FieldDescriptor::cpp_type() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882331)

<a id="sym-1882019"></a>

## google::protobuf::FieldDescriptor::cpp_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 881 · prototype

```
absl::string_view google::protobuf::FieldDescriptor::cpp_type_name() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882332)

Комментарий исходника

```
Name of the C++ type.
```

<a id="sym-1882020"></a>

## google::protobuf::FieldDescriptor::label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 882 · prototype

```
Label google::protobuf::FieldDescriptor::label() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882311)

<a id="sym-1882021"></a>

## google::protobuf::FieldDescriptor::cpp_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 885 · prototype

```
CppStringType google::protobuf::FieldDescriptor::cpp_string_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882022"></a>

## google::protobuf::FieldDescriptor::is_required

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 888 · prototype

```
bool google::protobuf::FieldDescriptor::is_required() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882023"></a>

## google::protobuf::FieldDescriptor::is_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 889 · prototype

```
bool google::protobuf::FieldDescriptor::is_optional() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882313)

<a id="sym-1882024"></a>

## google::protobuf::FieldDescriptor::is_repeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 890 · prototype

```
bool google::protobuf::FieldDescriptor::is_repeated() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882314)

<a id="sym-1882025"></a>

## google::protobuf::FieldDescriptor::is_packable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 891 · prototype

```
bool google::protobuf::FieldDescriptor::is_packable() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882315)

<a id="sym-1882026"></a>

## google::protobuf::FieldDescriptor::is_map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 893 · prototype

```
bool google::protobuf::FieldDescriptor::is_map() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882316)

Комментарий исходника

```
IsTypePackable(type())
```

<a id="sym-1882027"></a>

## google::protobuf::FieldDescriptor::is_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 899 · prototype

```
bool google::protobuf::FieldDescriptor::is_packed() const
```

Комментарий исходника

```
Whether or not this field is packable and packed.  In proto2, packable
fields must have `packed = true` specified.  In proto3, all packable fields
are packed by default unless `packed = false` is specified.
```

<a id="sym-1882028"></a>

## google::protobuf::FieldDescriptor::has_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 908 · prototype

```
bool google::protobuf::FieldDescriptor::has_presence() const
```

Комментарий исходника

```
Returns true if this field tracks presence, ie. does the field
distinguish between "unset" and "present with default value."
This includes required, optional, and oneof fields. It excludes maps,
repeated fields, and singular proto3 fields without "optional".

For fields where has_presence() == true, the return value of
Reflection::HasField() is semantically meaningful.
```

<a id="sym-1882029"></a>

## google::protobuf::FieldDescriptor::requires_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 912 · prototype

```
bool google::protobuf::FieldDescriptor::requires_utf8_validation() const
```

Комментарий исходника

```
Returns true if this TYPE_STRING-typed field requires UTF-8 validation on
parse.
```

<a id="sym-1882030"></a>

## google::protobuf::FieldDescriptor::legacy_enum_field_treated_as_closed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 931 · prototype

```
bool google::protobuf::FieldDescriptor::legacy_enum_field_treated_as_closed() const
```

Комментарий исходника

```
Determines if the given enum field is treated as closed based on legacy
non-conformant behavior.

Conformant behavior determines closedness based on the enum and
can be queried using EnumDescriptor::is_closed().

Some runtimes currently have a quirk where non-closed enums are
treated as closed when used as the type of fields defined in a
`syntax = proto2;` file. This quirk is not present in all runtimes; as of
writing, we know that:

- C++, Java, and C++-based Python share this quirk.
- UPB and UPB-based Python do not.
- PHP and Ruby treat all enums as open regardless of declaration.

Care should be taken when using this function to respect the target
runtime's enum handling quirks.
```

<a id="sym-1882031"></a>

## google::protobuf::FieldDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 935 · prototype

```
int google::protobuf::FieldDescriptor::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882318)

Комментарий исходника

```
Index of this field within the message's field array, or the file or
extension scope's extensions array.
```

<a id="sym-1882032"></a>

## google::protobuf::FieldDescriptor::has_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 938 · prototype

```
bool google::protobuf::FieldDescriptor::has_default_value() const
```

Комментарий исходника

```
Does this field have an explicitly-declared default value?
```

<a id="sym-1882033"></a>

## google::protobuf::FieldDescriptor::has_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 942 · prototype

```
bool google::protobuf::FieldDescriptor::has_json_name() const
```

Комментарий исходника

```
Whether the user has specified the json_name field option in the .proto
file.
```

<a id="sym-1882034"></a>

## google::protobuf::FieldDescriptor::default_value_int32_t

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 946 · prototype

```
int32_t google::protobuf::FieldDescriptor::default_value_int32_t() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_INT32.  If no
explicit default was defined, the default is 0.
```

<a id="sym-1882035"></a>

## google::protobuf::FieldDescriptor::default_value_int32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 947 · function

```
int32_t google::protobuf::FieldDescriptor::default_value_int32() const
```

Возвращает результат default_value_int32_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–947

```
947 Возвращает default_value_int32_t()
```

<a id="sym-1882036"></a>

## google::protobuf::FieldDescriptor::default_value_int64_t

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 950 · prototype

```
int64_t google::protobuf::FieldDescriptor::default_value_int64_t() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_INT64.  If no
explicit default was defined, the default is 0.
```

<a id="sym-1882037"></a>

## google::protobuf::FieldDescriptor::default_value_int64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 951 · function

```
int64_t google::protobuf::FieldDescriptor::default_value_int64() const
```

Возвращает результат default_value_int64_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–951

```
951 Возвращает default_value_int64_t()
```

<a id="sym-1882038"></a>

## google::protobuf::FieldDescriptor::default_value_uint32_t

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 954 · prototype

```
uint32_t google::protobuf::FieldDescriptor::default_value_uint32_t() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_UINT32.  If no
explicit default was defined, the default is 0.
```

<a id="sym-1882039"></a>

## google::protobuf::FieldDescriptor::default_value_uint32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 955 · function

```
uint32_t google::protobuf::FieldDescriptor::default_value_uint32() const
```

Возвращает результат default_value_uint32_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–955

```
955 Возвращает default_value_uint32_t()
```

<a id="sym-1882040"></a>

## google::protobuf::FieldDescriptor::default_value_uint64_t

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 958 · prototype

```
uint64_t google::protobuf::FieldDescriptor::default_value_uint64_t() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_UINT64.  If no
explicit default was defined, the default is 0.
```

<a id="sym-1882041"></a>

## google::protobuf::FieldDescriptor::default_value_uint64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 959 · function

```
uint64_t google::protobuf::FieldDescriptor::default_value_uint64() const
```

Возвращает результат default_value_uint64_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 959–959

```
959 Возвращает default_value_uint64_t()
```

<a id="sym-1882042"></a>

## google::protobuf::FieldDescriptor::default_value_float

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 962 · prototype

```
float google::protobuf::FieldDescriptor::default_value_float() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_FLOAT.  If no
explicit default was defined, the default is 0.0.
```

<a id="sym-1882043"></a>

## google::protobuf::FieldDescriptor::default_value_double

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 965 · prototype

```
double google::protobuf::FieldDescriptor::default_value_double() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_DOUBLE.  If no
explicit default was defined, the default is 0.0.
```

<a id="sym-1882044"></a>

## google::protobuf::FieldDescriptor::default_value_bool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 968 · prototype

```
bool google::protobuf::FieldDescriptor::default_value_bool() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_BOOL.  If no
explicit default was defined, the default is false.
```

<a id="sym-1882045"></a>

## google::protobuf::FieldDescriptor::default_value_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 973 · prototype

```
const EnumValueDescriptor * google::protobuf::FieldDescriptor::default_value_enum() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_ENUM.  If no
explicit default was defined, the default is the first value defined
in the enum type (all enum types are required to have at least one value).
This never returns nullptr.
```

<a id="sym-1882046"></a>

## google::protobuf::FieldDescriptor::default_value_string

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 976 · prototype

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::default_value_string() const
```

Комментарий исходника

```
Get the field default value if cpp_type() == CPPTYPE_STRING.  If no
explicit default was defined, the default is the empty string.
```

<a id="sym-1882047"></a>

## google::protobuf::FieldDescriptor::containing_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 980 · prototype

```
const Descriptor * google::protobuf::FieldDescriptor::containing_type() const
```

Комментарий исходника

```
The Descriptor for the message of which this is a field.  For extensions,
this is the extended type.  Never nullptr.
```

<a id="sym-1882048"></a>

## google::protobuf::FieldDescriptor::containing_oneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 984 · prototype

```
const OneofDescriptor * google::protobuf::FieldDescriptor::containing_oneof() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882308)

Комментарий исходника

```
If the field is a member of a oneof, this is the one, otherwise this is
nullptr.
```

<a id="sym-1882049"></a>

## google::protobuf::FieldDescriptor::real_containing_oneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 988 · prototype

```
const OneofDescriptor * google::protobuf::FieldDescriptor::real_containing_oneof() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882317)

Комментарий исходника

```
If the field is a member of a non-synthetic oneof, returns the descriptor
for the oneof, otherwise returns nullptr.
```

<a id="sym-1882050"></a>

## google::protobuf::FieldDescriptor::index_in_oneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 991 · prototype

```
int google::protobuf::FieldDescriptor::index_in_oneof() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882309)

Комментарий исходника

```
If the field is a member of a oneof, returns the index in that oneof.
```

<a id="sym-1882051"></a>

## google::protobuf::FieldDescriptor::extension_scope

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 998 · prototype

```
const Descriptor * google::protobuf::FieldDescriptor::extension_scope() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882310)

Комментарий исходника

```
An extension may be declared within the scope of another message.  If this
field is an extension (is_extension() is true), then extension_scope()
returns that message, or nullptr if the extension was declared at global
scope.  If this is not an extension, extension_scope() is undefined (may
assert-fail).
```

<a id="sym-1882052"></a>

## google::protobuf::FieldDescriptor::message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1002 · prototype

```
const Descriptor * google::protobuf::FieldDescriptor::message_type() const
```

Комментарий исходника

```
If type is TYPE_MESSAGE or TYPE_GROUP, returns a descriptor for the
message or the group type.  Otherwise, returns null.
```

<a id="sym-1882053"></a>

## google::protobuf::FieldDescriptor::enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1005 · prototype

```
const EnumDescriptor * google::protobuf::FieldDescriptor::enum_type() const
```

Комментарий исходника

```
If type is TYPE_ENUM, returns a descriptor for the enum.  Otherwise,
returns null.
```

<a id="sym-1882054"></a>

## google::protobuf::FieldDescriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1012 · prototype

```
const FieldOptions & google::protobuf::FieldDescriptor::options() const
```

Комментарий исходника

```
Get the FieldOptions for this field.  This includes things listed in
square brackets after the field definition.  E.g., the field:
optional string text = 1 [ctype=CORD];
has the "ctype" option set.  Allowed options are defined by FieldOptions in
descriptor.proto, and any available extensions of that message.
```

<a id="sym-1882055"></a>

## google::protobuf::FieldDescriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1015 · prototype

```
void google::protobuf::FieldDescriptor::CopyTo(FieldDescriptorProto * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
```

<a id="sym-1882056"></a>

## google::protobuf::FieldDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1018 · prototype

```
std::string google::protobuf::FieldDescriptor::DebugString() const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882057"></a>

## google::protobuf::FieldDescriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1021 · prototype

```
std::string google::protobuf::FieldDescriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugStringWithOptions().
```

<a id="sym-1882058"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1025 · function

```
void google::protobuf::AbslStringify(Sink & sink,const FieldDescriptor & d)
```

AST · строки 1025–1027

```
1026 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1882059"></a>

## google::protobuf::FieldDescriptor::TypeToCppType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1030 · prototype

```
CppType google::protobuf::FieldDescriptor::TypeToCppType(Type type)
```

[Разбор связанной реализации](symbols-1883.md#sym-1882333)

Комментарий исходника

```
Helper method to get the CppType for a particular Type.
```

<a id="sym-1882060"></a>

## google::protobuf::FieldDescriptor::TypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1033 · prototype

```
absl::string_view google::protobuf::FieldDescriptor::TypeName(Type type)
```

[Разбор связанной реализации](symbols-1883.md#sym-1882334)

Комментарий исходника

```
Helper method to get the name of a Type.
```

<a id="sym-1882061"></a>

## google::protobuf::FieldDescriptor::CppTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1036 · prototype

```
absl::string_view google::protobuf::FieldDescriptor::CppTypeName(CppType cpp_type)
```

[Разбор связанной реализации](symbols-1883.md#sym-1882335)

Комментарий исходника

```
Helper method to get the name of a CppType.
```

<a id="sym-1882062"></a>

## google::protobuf::FieldDescriptor::IsTypePackable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1039 · prototype

```
bool google::protobuf::FieldDescriptor::IsTypePackable(Type field_type)
```

[Разбор связанной реализации](symbols-1883.md#sym-1882336)

Комментарий исходника

```
Return true iff [packed = true] is valid for fields of this type.
```

<a id="sym-1882063"></a>

## google::protobuf::FieldDescriptor::PrintableNameForExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1054 · prototype

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::PrintableNameForExtension() const
```

Комментарий исходника

```
Returns full_name() except if the field is a MessageSet extension,
in which case it returns the full_name() of the containing message type
for backwards compatibility with proto1.

A MessageSet extension is defined as an optional message extension
whose containing type has the message_set_wire_format option set.
This should be true of extensions of google.protobuf.bridge.MessageSet;
by convention, such extensions are named "message_set_extension".

The opposite operation (looking up an extension's FieldDescriptor given
its printable name) can be accomplished with
message->file()->pool()->FindExtensionByPrintableName(message, name)
where the extension extends "message".
```

<a id="sym-1882064"></a>

## google::protobuf::FieldDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1061 · prototype

```
bool google::protobuf::FieldDescriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of this field declaration.  Returns false and leaves
|*out_location| unchanged iff location information was not available.
```

<a id="sym-1882065"></a>

## google::protobuf::FieldDescriptor::legacy_proto_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1080 · function

```
int google::protobuf::FieldDescriptor::legacy_proto_ctype() const
```

AST · строки 1080–1080

```
1080 Возвращает legacy_proto_ctype_
```

<a id="sym-1882066"></a>

## google::protobuf::FieldDescriptor::has_legacy_proto_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1081 · prototype

```
bool google::protobuf::FieldDescriptor::has_legacy_proto_ctype() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882067"></a>

## google::protobuf::FieldDescriptor::has_optional_keyword

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1085 · prototype

```
bool google::protobuf::FieldDescriptor::has_optional_keyword() const
```

Комментарий исходника

```
Returns true if this field was syntactically written with "optional" in the
.proto file. Excludes singular proto3 fields that do not have a label.
```

<a id="sym-1882068"></a>

## google::protobuf::FieldDescriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1091 · function

```
const FeatureSet & google::protobuf::FieldDescriptor::features() const
```

Границы Ctags · строки 1091–1091

```
1091 Возвращает *merged_features_
```

<a id="sym-1882069"></a>

## google::protobuf::FieldDescriptor::CopyJsonNameTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1095 · prototype

```
void google::protobuf::FieldDescriptor::CopyJsonNameTo(FieldDescriptorProto * proto) const
```

Комментарий исходника

```
Fill the json_name field of FieldDescriptorProto.
```

<a id="sym-1882070"></a>

## google::protobuf::FieldDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1098 · prototype

```
void google::protobuf::FieldDescriptor::DebugString(int depth,std::string * contents,const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882071"></a>

## google::protobuf::FieldDescriptor::DefaultValueAsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1104 · prototype

```
std::string google::protobuf::FieldDescriptor::DefaultValueAsString(bool quote_string_type) const
```

Комментарий исходника

```
formats the default value appropriately and returns it as a string.
Must have a default value to call this. If quote_string_type is true, then
types of CPPTYPE_STRING will be surrounded by quotes and CEscaped.
```

<a id="sym-1882072"></a>

## google::protobuf::FieldDescriptor::FieldTypeNameDebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1107 · prototype

```
std::string google::protobuf::FieldDescriptor::FieldTypeNameDebugString() const
```

Комментарий исходника

```
Helper function that returns the field type name for DebugString.
```

<a id="sym-1882073"></a>

## google::protobuf::FieldDescriptor::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1111 · prototype

```
void google::protobuf::FieldDescriptor::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1882074"></a>

## google::protobuf::FieldDescriptor::is_map_message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1114 · prototype

```
bool google::protobuf::FieldDescriptor::is_map_message_type() const
```

Комментарий исходника

```
Returns true if this is a map message type.
```

<a id="sym-1882075"></a>

## google::protobuf::FieldDescriptor::TypeOnceInit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1159 · prototype

```
void google::protobuf::FieldDescriptor::TypeOnceInit(const FieldDescriptor * to_init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882076"></a>

## google::protobuf::FieldDescriptor::InternalTypeOnceInit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1160 · prototype

```
void google::protobuf::FieldDescriptor::InternalTypeOnceInit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882077"></a>

## google::protobuf::FieldDescriptor::FieldDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1200 · prototype

```
google::protobuf::FieldDescriptor::FieldDescriptor()
```

Комментарий исходника

```
Must be constructed using DescriptorPool.
```

<a id="sym-1882078"></a>

## google::protobuf::OneofDescriptor::OneofDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1215 · prototype

```
google::protobuf::OneofDescriptor::OneofDescriptor(const OneofDescriptor &)
```

Явное объявление · строки 1215–1215

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882079"></a>

## google::protobuf::OneofDescriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1216 · prototype

```
OneofDescriptor & google::protobuf::OneofDescriptor::operator =(const OneofDescriptor &)
```

Явное объявление · строки 1216–1216

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882080"></a>

## google::protobuf::OneofDescriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1220 · prototype

```
internal::DescriptorStringView google::protobuf::OneofDescriptor::name() const
```

Комментарий исходника

```
Name of this oneof.
```

<a id="sym-1882081"></a>

## google::protobuf::OneofDescriptor::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1222 · prototype

```
internal::DescriptorStringView google::protobuf::OneofDescriptor::full_name() const
```

Комментарий исходника

```
Fully-qualified name of the oneof.
```

<a id="sym-1882082"></a>

## google::protobuf::OneofDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1225 · prototype

```
int google::protobuf::OneofDescriptor::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882322)

Комментарий исходника

```
Index of this oneof within the message's oneof array.
```

<a id="sym-1882083"></a>

## google::protobuf::OneofDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1228 · prototype

```
const FileDescriptor * google::protobuf::OneofDescriptor::file() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882321)

Комментарий исходника

```
The .proto file in which this oneof was defined.  Never nullptr.
```

<a id="sym-1882084"></a>

## google::protobuf::OneofDescriptor::containing_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1230 · prototype

```
const Descriptor * google::protobuf::OneofDescriptor::containing_type() const
```

Комментарий исходника

```
The Descriptor for the message containing this oneof.
```

<a id="sym-1882085"></a>

## google::protobuf::OneofDescriptor::field_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1233 · prototype

```
int google::protobuf::OneofDescriptor::field_count() const
```

Комментарий исходника

```
The number of (non-extension) fields which are members of this oneof.
```

<a id="sym-1882086"></a>

## google::protobuf::OneofDescriptor::field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1236 · prototype

```
const FieldDescriptor * google::protobuf::OneofDescriptor::field(int index) const
```

Комментарий исходника

```
Get a member of this oneof, in the order in which they were declared in the
.proto file.  Does not include extensions.
```

<a id="sym-1882087"></a>

## google::protobuf::OneofDescriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1238 · prototype

```
const OneofOptions & google::protobuf::OneofDescriptor::options() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882088"></a>

## google::protobuf::OneofDescriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1241 · prototype

```
void google::protobuf::OneofDescriptor::CopyTo(OneofDescriptorProto * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
```

<a id="sym-1882089"></a>

## google::protobuf::OneofDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1244 · prototype

```
std::string google::protobuf::OneofDescriptor::DebugString() const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882090"></a>

## google::protobuf::OneofDescriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1247 · prototype

```
std::string google::protobuf::OneofDescriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugStringWithOptions().
```

<a id="sym-1882091"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1251 · function

```
void google::protobuf::AbslStringify(Sink & sink,const OneofDescriptor & d)
```

AST · строки 1251–1253

```
1252 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1882092"></a>

## google::protobuf::OneofDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1260 · prototype

```
bool google::protobuf::OneofDescriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of this oneof declaration.  Returns false and leaves
|*out_location| unchanged iff location information was not available.
```

<a id="sym-1882093"></a>

## google::protobuf::OneofDescriptor::is_synthetic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1273 · prototype

```
bool google::protobuf::OneofDescriptor::is_synthetic() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882323)

Комментарий исходника

```
Returns whether this oneof was inserted by the compiler to wrap a proto3
optional field. If this returns true, code generators should *not* emit it.
```

<a id="sym-1882094"></a>

## google::protobuf::OneofDescriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1279 · function

```
const FeatureSet & google::protobuf::OneofDescriptor::features() const
```

Границы Ctags · строки 1279–1279

```
1279 Возвращает *merged_features_
```

<a id="sym-1882095"></a>

## google::protobuf::OneofDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1283 · prototype

```
void google::protobuf::OneofDescriptor::DebugString(int depth,std::string * contents,const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882096"></a>

## google::protobuf::OneofDescriptor::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1288 · prototype

```
void google::protobuf::OneofDescriptor::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1882097"></a>

## google::protobuf::OneofDescriptor::OneofDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1305 · prototype

```
google::protobuf::OneofDescriptor::OneofDescriptor()
```

Комментарий исходника

```
Must be constructed using DescriptorPool.
```

<a id="sym-1882098"></a>

## google::protobuf::EnumDescriptor::EnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1322 · prototype

```
google::protobuf::EnumDescriptor::EnumDescriptor(const EnumDescriptor &)
```

Явное объявление · строки 1322–1322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882099"></a>

## google::protobuf::EnumDescriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1323 · prototype

```
EnumDescriptor & google::protobuf::EnumDescriptor::operator =(const EnumDescriptor &)
```

Явное объявление · строки 1323–1323

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882100"></a>

## google::protobuf::EnumDescriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1327 · prototype

```
internal::DescriptorStringView google::protobuf::EnumDescriptor::name() const
```

Комментарий исходника

```
The name of this enum type in the containing scope.
```

<a id="sym-1882101"></a>

## google::protobuf::EnumDescriptor::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1330 · prototype

```
internal::DescriptorStringView google::protobuf::EnumDescriptor::full_name() const
```

Комментарий исходника

```
The fully-qualified name of the enum type, scope delimited by periods.
```

<a id="sym-1882102"></a>

## google::protobuf::EnumDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1333 · prototype

```
int google::protobuf::EnumDescriptor::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882324)

Комментарий исходника

```
Index of this enum within the file or containing message's enum array.
```

<a id="sym-1882103"></a>

## google::protobuf::EnumDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1336 · prototype

```
const FileDescriptor * google::protobuf::EnumDescriptor::file() const
```

Комментарий исходника

```
The .proto file in which this enum type was defined.  Never nullptr.
```

<a id="sym-1882104"></a>

## google::protobuf::EnumDescriptor::value_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1340 · prototype

```
int google::protobuf::EnumDescriptor::value_count() const
```

Комментарий исходника

```
The number of values for this EnumDescriptor.  Guaranteed to be greater
than zero.
```

<a id="sym-1882105"></a>

## google::protobuf::EnumDescriptor::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1344 · prototype

```
const EnumValueDescriptor * google::protobuf::EnumDescriptor::value(int index) const
```

Комментарий исходника

```
Gets a value by index, where 0 <= index < value_count().
These are returned in the order they were defined in the .proto file, not
the enum value order. (Use `FindValueByNumber()` for enum -> value lookup).
```

<a id="sym-1882106"></a>

## google::protobuf::EnumDescriptor::FindValueByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1347 · prototype

```
const EnumValueDescriptor * google::protobuf::EnumDescriptor::FindValueByName(absl::string_view name) const
```

Комментарий исходника

```
Looks up a value by name.  Returns nullptr if no such value exists.
```

<a id="sym-1882107"></a>

## google::protobuf::EnumDescriptor::FindValueByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1350 · prototype

```
const EnumValueDescriptor * google::protobuf::EnumDescriptor::FindValueByNumber(int number) const
```

Комментарий исходника

```
Looks up a value by number.  Returns nullptr if no such value exists.  If
multiple values have this number, the first one defined is returned.
```

<a id="sym-1882108"></a>

## google::protobuf::EnumDescriptor::containing_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1354 · prototype

```
const Descriptor * google::protobuf::EnumDescriptor::containing_type() const
```

Комментарий исходника

```
If this enum type is nested in a message type, this is that message type.
Otherwise, nullptr.
```

<a id="sym-1882109"></a>

## google::protobuf::EnumDescriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1360 · prototype

```
const EnumOptions & google::protobuf::EnumDescriptor::options() const
```

Комментарий исходника

```
Get options for this enum type.  These are specified in the .proto file by
placing lines like "option foo = 1234;" in the enum definition.  Allowed
options are defined by EnumOptions in descriptor.proto, and any available
extensions of that message.
```

<a id="sym-1882110"></a>

## google::protobuf::EnumDescriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1363 · prototype

```
void google::protobuf::EnumDescriptor::CopyTo(EnumDescriptorProto * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
```

<a id="sym-1882111"></a>

## google::protobuf::EnumDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1366 · prototype

```
std::string google::protobuf::EnumDescriptor::DebugString() const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882112"></a>

## google::protobuf::EnumDescriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1369 · prototype

```
std::string google::protobuf::EnumDescriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugStringWithOptions().
```

<a id="sym-1882113"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1373 · function

```
void google::protobuf::AbslStringify(Sink & sink,const EnumDescriptor & d)
```

AST · строки 1373–1375

```
1374 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1882114"></a>

## google::protobuf::EnumDescriptor::is_placeholder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1380 · prototype

```
bool google::protobuf::EnumDescriptor::is_placeholder() const
```

Комментарий исходника

```
Returns true if this is a placeholder for an unknown enum. This will
only be the case if this descriptor comes from a DescriptorPool
with AllowUnknownDependencies() set.
```

<a id="sym-1882115"></a>

## google::protobuf::EnumDescriptor::is_closed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1399 · prototype

```
bool google::protobuf::EnumDescriptor::is_closed() const
```

Комментарий исходника

```
Returns true whether this is a "closed" enum, meaning that it:
- Has a fixed set of values, rather than being equivalent to an int32.
- Encountering values not in this set causes them to be treated as unknown
fields.
- The first value (i.e., the default) may be nonzero.

WARNING: Some runtimes currently have a quirk where non-closed enums are
treated as closed when used as the type of fields defined in a
`syntax = proto2;` file. This quirk is not present in all runtimes; as of
writing, we know that:

- C++, Java, and C++-based Python share this quirk.
- UPB and UPB-based Python do not.
- PHP and Ruby treat all enums as open regardless of declaration.

Care should be taken when using this function to respect the target
runtime's enum handling quirks.
```

<a id="sym-1882116"></a>

## google::protobuf::EnumDescriptor::reserved_range_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1410 · prototype

```
int google::protobuf::EnumDescriptor::reserved_range_count() const
```

Комментарий исходника

```
The number of reserved ranges in this message type.
```

<a id="sym-1882117"></a>

## google::protobuf::EnumDescriptor::reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1414 · prototype

```
const EnumDescriptor::ReservedRange * google::protobuf::EnumDescriptor::reserved_range(int index) const
```

Комментарий исходника

```
Gets an reserved range by index, where 0 <= index <
reserved_range_count(). These are returned in the order they were defined
in the .proto file.
```

<a id="sym-1882118"></a>

## google::protobuf::EnumDescriptor::IsReservedNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1417 · prototype

```
bool google::protobuf::EnumDescriptor::IsReservedNumber(int number) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882302)

Комментарий исходника

```
Returns true if the number is in one of the reserved ranges.
```

<a id="sym-1882119"></a>

## google::protobuf::EnumDescriptor::FindReservedRangeContainingNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1420 · prototype

```
const EnumDescriptor::ReservedRange * google::protobuf::EnumDescriptor::FindReservedRangeContainingNumber(int number) const
```

Комментарий исходника

```
Returns nullptr if no reserved range contains the given number.
```

<a id="sym-1882120"></a>

## google::protobuf::EnumDescriptor::reserved_name_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1424 · prototype

```
int google::protobuf::EnumDescriptor::reserved_name_count() const
```

Комментарий исходника

```
The number of reserved field names in this message type.
```

<a id="sym-1882121"></a>

## google::protobuf::EnumDescriptor::reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1427 · prototype

```
internal::DescriptorStringView google::protobuf::EnumDescriptor::reserved_name(int index) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882304)

Комментарий исходника

```
Gets a reserved name by index, where 0 <= index < reserved_name_count().
```

<a id="sym-1882122"></a>

## google::protobuf::EnumDescriptor::IsReservedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1430 · prototype

```
bool google::protobuf::EnumDescriptor::IsReservedName(absl::string_view name) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882303)

Комментарий исходника

```
Returns true if the field name is reserved.
```

<a id="sym-1882123"></a>

## google::protobuf::EnumDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1437 · prototype

```
bool google::protobuf::EnumDescriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of this enum declaration.  Returns false and leaves
|*out_location| unchanged iff location information was not available.
```

<a id="sym-1882124"></a>

## google::protobuf::EnumDescriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1455 · function

```
const FeatureSet & google::protobuf::EnumDescriptor::features() const
```

Границы Ctags · строки 1455–1455

```
1455 Возвращает *merged_features_
```

<a id="sym-1882125"></a>

## google::protobuf::EnumDescriptor::FindValueByNumberCreatingIfUnknown

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1466 · prototype

```
const EnumValueDescriptor * google::protobuf::EnumDescriptor::FindValueByNumberCreatingIfUnknown(int number) const
```

Комментарий исходника

```
Looks up a value by number.  If the value does not exist, dynamically
creates a new EnumValueDescriptor for that value, assuming that it was
unknown. If a new descriptor is created, this is done in a thread-safe way,
and future calls will return the same value descriptor pointer.

This is private but is used by Reflection (which is friended below) to
return a valid EnumValueDescriptor from GetEnum() when this feature is
enabled.
```

<a id="sym-1882126"></a>

## google::protobuf::EnumDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1470 · prototype

```
void google::protobuf::EnumDescriptor::DebugString(int depth,std::string * contents,const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882127"></a>

## google::protobuf::EnumDescriptor::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1475 · prototype

```
void google::protobuf::EnumDescriptor::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1882128"></a>

## google::protobuf::EnumDescriptor::EnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1512 · prototype

```
google::protobuf::EnumDescriptor::EnumDescriptor()
```

Комментарий исходника

```
Must be constructed using DescriptorPool.
```

<a id="sym-1882129"></a>

## google::protobuf::EnumValueDescriptor::EnumValueDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1536 · prototype

```
google::protobuf::EnumValueDescriptor::EnumValueDescriptor(const EnumValueDescriptor &)
```

Явное объявление · строки 1536–1536

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882130"></a>

## google::protobuf::EnumValueDescriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1537 · prototype

```
EnumValueDescriptor & google::protobuf::EnumValueDescriptor::operator =(const EnumValueDescriptor &)
```

Явное объявление · строки 1537–1537

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882131"></a>

## google::protobuf::EnumValueDescriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1540 · prototype

```
internal::DescriptorStringView google::protobuf::EnumValueDescriptor::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882132"></a>

## google::protobuf::EnumValueDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1541 · prototype

```
int google::protobuf::EnumValueDescriptor::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882326)

<a id="sym-1882133"></a>

## google::protobuf::EnumValueDescriptor::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1542 · prototype

```
int google::protobuf::EnumValueDescriptor::number() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882134"></a>

## google::protobuf::EnumValueDescriptor::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1549 · prototype

```
internal::DescriptorStringView google::protobuf::EnumValueDescriptor::full_name() const
```

Комментарий исходника

```
The full_name of an enum value is a sibling symbol of the enum type.
e.g. the full name of FieldDescriptorProto::TYPE_INT32 is actually
"google.protobuf.FieldDescriptorProto.TYPE_INT32", NOT
"google.protobuf.FieldDescriptorProto.Type.TYPE_INT32".  This is to conform
with C++ scoping rules for enums.
```

<a id="sym-1882135"></a>

## google::protobuf::EnumValueDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1552 · prototype

```
const FileDescriptor * google::protobuf::EnumValueDescriptor::file() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882325)

Комментарий исходника

```
The .proto file in which this value was defined.  Never nullptr.
```

<a id="sym-1882136"></a>

## google::protobuf::EnumValueDescriptor::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1554 · prototype

```
const EnumDescriptor * google::protobuf::EnumValueDescriptor::type() const
```

Комментарий исходника

```
The type of this value.  Never nullptr.
```

<a id="sym-1882137"></a>

## google::protobuf::EnumValueDescriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1560 · prototype

```
const EnumValueOptions & google::protobuf::EnumValueDescriptor::options() const
```

Комментарий исходника

```
Get options for this enum value.  These are specified in the .proto file by
adding text like "[foo = 1234]" after an enum value definition.  Allowed
options are defined by EnumValueOptions in descriptor.proto, and any
available extensions of that message.
```

<a id="sym-1882138"></a>

## google::protobuf::EnumValueDescriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1563 · prototype

```
void google::protobuf::EnumValueDescriptor::CopyTo(EnumValueDescriptorProto * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
```

<a id="sym-1882139"></a>

## google::protobuf::EnumValueDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1566 · prototype

```
std::string google::protobuf::EnumValueDescriptor::DebugString() const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882140"></a>

## google::protobuf::EnumValueDescriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1569 · prototype

```
std::string google::protobuf::EnumValueDescriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugStringWithOptions().
```

<a id="sym-1882141"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1573 · function

```
void google::protobuf::AbslStringify(Sink & sink,const EnumValueDescriptor & d)
```

AST · строки 1573–1575

```
1574 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1882142"></a>

## google::protobuf::EnumValueDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1582 · prototype

```
bool google::protobuf::EnumValueDescriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of this enum value declaration.  Returns false and leaves
|*out_location| unchanged iff location information was not available.
```

<a id="sym-1882143"></a>

## google::protobuf::EnumValueDescriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1598 · function

```
const FeatureSet & google::protobuf::EnumValueDescriptor::features() const
```

Границы Ctags · строки 1598–1598

```
1598 Возвращает *merged_features_
```

<a id="sym-1882144"></a>

## google::protobuf::EnumValueDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1602 · prototype

```
void google::protobuf::EnumValueDescriptor::DebugString(int depth,std::string * contents,const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882145"></a>

## google::protobuf::EnumValueDescriptor::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1607 · prototype

```
void google::protobuf::EnumValueDescriptor::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1882146"></a>

## google::protobuf::EnumValueDescriptor::EnumValueDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1621 · prototype

```
google::protobuf::EnumValueDescriptor::EnumValueDescriptor()
```

Комментарий исходника

```
Must be constructed using DescriptorPool.
```

<a id="sym-1882147"></a>

## google::protobuf::ServiceDescriptor::ServiceDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1638 · prototype

```
google::protobuf::ServiceDescriptor::ServiceDescriptor(const ServiceDescriptor &)
```

Явное объявление · строки 1638–1638

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882148"></a>

## google::protobuf::ServiceDescriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1639 · prototype

```
ServiceDescriptor & google::protobuf::ServiceDescriptor::operator =(const ServiceDescriptor &)
```

Явное объявление · строки 1639–1639

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882149"></a>

## google::protobuf::ServiceDescriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1643 · prototype

```
internal::DescriptorStringView google::protobuf::ServiceDescriptor::name() const
```

Комментарий исходника

```
The name of the service, not including its containing scope.
```

<a id="sym-1882150"></a>

## google::protobuf::ServiceDescriptor::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1645 · prototype

```
internal::DescriptorStringView google::protobuf::ServiceDescriptor::full_name() const
```

Комментарий исходника

```
The fully-qualified name of the service, scope delimited by periods.
```

<a id="sym-1882151"></a>

## google::protobuf::ServiceDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1647 · prototype

```
int google::protobuf::ServiceDescriptor::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882327)

Комментарий исходника

```
Index of this service within the file's services array.
```

<a id="sym-1882152"></a>

## google::protobuf::ServiceDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1650 · prototype

```
const FileDescriptor * google::protobuf::ServiceDescriptor::file() const
```

Комментарий исходника

```
The .proto file in which this service was defined.  Never nullptr.
```

<a id="sym-1882153"></a>

## google::protobuf::ServiceDescriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1656 · prototype

```
const ServiceOptions & google::protobuf::ServiceDescriptor::options() const
```

Комментарий исходника

```
Get options for this service type.  These are specified in the .proto file
by placing lines like "option foo = 1234;" in the service definition.
Allowed options are defined by ServiceOptions in descriptor.proto, and any
available extensions of that message.
```

<a id="sym-1882154"></a>

## google::protobuf::ServiceDescriptor::method_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1659 · prototype

```
int google::protobuf::ServiceDescriptor::method_count() const
```

Комментарий исходника

```
The number of methods this service defines.
```

<a id="sym-1882155"></a>

## google::protobuf::ServiceDescriptor::method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1662 · prototype

```
const MethodDescriptor * google::protobuf::ServiceDescriptor::method(int index) const
```

Комментарий исходника

```
Gets a MethodDescriptor by index, where 0 <= index < method_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882156"></a>

## google::protobuf::ServiceDescriptor::FindMethodByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1665 · prototype

```
const MethodDescriptor * google::protobuf::ServiceDescriptor::FindMethodByName(absl::string_view name) const
```

Комментарий исходника

```
Look up a MethodDescriptor by name.
```

<a id="sym-1882157"></a>

## google::protobuf::ServiceDescriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1668 · prototype

```
void google::protobuf::ServiceDescriptor::CopyTo(ServiceDescriptorProto * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
```

<a id="sym-1882158"></a>

## google::protobuf::ServiceDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1671 · prototype

```
std::string google::protobuf::ServiceDescriptor::DebugString() const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882159"></a>

## google::protobuf::ServiceDescriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1674 · prototype

```
std::string google::protobuf::ServiceDescriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugStringWithOptions().
```

<a id="sym-1882160"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1678 · function

```
void google::protobuf::AbslStringify(Sink & sink,const ServiceDescriptor & d)
```

AST · строки 1678–1680

```
1679 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1882161"></a>

## google::protobuf::ServiceDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1687 · prototype

```
bool google::protobuf::ServiceDescriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of this service declaration.  Returns false and leaves
|*out_location| unchanged iff location information was not available.
```

<a id="sym-1882162"></a>

## google::protobuf::ServiceDescriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1701 · function

```
const FeatureSet & google::protobuf::ServiceDescriptor::features() const
```

Границы Ctags · строки 1701–1701

```
1701 Возвращает *merged_features_
```

<a id="sym-1882163"></a>

## google::protobuf::ServiceDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1705 · prototype

```
void google::protobuf::ServiceDescriptor::DebugString(std::string * contents,const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882164"></a>

## google::protobuf::ServiceDescriptor::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1710 · prototype

```
void google::protobuf::ServiceDescriptor::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1882165"></a>

## google::protobuf::ServiceDescriptor::ServiceDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1725 · prototype

```
google::protobuf::ServiceDescriptor::ServiceDescriptor()
```

Комментарий исходника

```
Must be constructed using DescriptorPool.
```

<a id="sym-1882166"></a>

## google::protobuf::MethodDescriptor::MethodDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1742 · prototype

```
google::protobuf::MethodDescriptor::MethodDescriptor(const MethodDescriptor &)
```

Явное объявление · строки 1742–1742

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882167"></a>

## google::protobuf::MethodDescriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1743 · prototype

```
MethodDescriptor & google::protobuf::MethodDescriptor::operator =(const MethodDescriptor &)
```

Явное объявление · строки 1743–1743

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882168"></a>

## google::protobuf::MethodDescriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1747 · prototype

```
internal::DescriptorStringView google::protobuf::MethodDescriptor::name() const
```

Комментарий исходника

```
Name of this method, not including containing scope.
```

<a id="sym-1882169"></a>

## google::protobuf::MethodDescriptor::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1749 · prototype

```
internal::DescriptorStringView google::protobuf::MethodDescriptor::full_name() const
```

Комментарий исходника

```
The fully-qualified name of the method, scope delimited by periods.
```

<a id="sym-1882170"></a>

## google::protobuf::MethodDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1751 · prototype

```
int google::protobuf::MethodDescriptor::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882329)

Комментарий исходника

```
Index within the service's Descriptor.
```

<a id="sym-1882171"></a>

## google::protobuf::MethodDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1754 · prototype

```
const FileDescriptor * google::protobuf::MethodDescriptor::file() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882328)

Комментарий исходника

```
The .proto file in which this method was defined.  Never nullptr.
```

<a id="sym-1882172"></a>

## google::protobuf::MethodDescriptor::service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1756 · prototype

```
const ServiceDescriptor * google::protobuf::MethodDescriptor::service() const
```

Комментарий исходника

```
Gets the service to which this method belongs.  Never nullptr.
```

<a id="sym-1882173"></a>

## google::protobuf::MethodDescriptor::input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1759 · prototype

```
const Descriptor * google::protobuf::MethodDescriptor::input_type() const
```

Комментарий исходника

```
Gets the type of protocol message which this method accepts as input.
```

<a id="sym-1882174"></a>

## google::protobuf::MethodDescriptor::output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1761 · prototype

```
const Descriptor * google::protobuf::MethodDescriptor::output_type() const
```

Комментарий исходника

```
Gets the type of protocol message which this message produces as output.
```

<a id="sym-1882175"></a>

## google::protobuf::MethodDescriptor::client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1764 · prototype

```
bool google::protobuf::MethodDescriptor::client_streaming() const
```

Комментарий исходника

```
Gets whether the client streams multiple requests.
```

<a id="sym-1882176"></a>

## google::protobuf::MethodDescriptor::server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1766 · prototype

```
bool google::protobuf::MethodDescriptor::server_streaming() const
```

Комментарий исходника

```
Gets whether the server streams multiple responses.
```

<a id="sym-1882177"></a>

## google::protobuf::MethodDescriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1772 · prototype

```
const MethodOptions & google::protobuf::MethodDescriptor::options() const
```

Комментарий исходника

```
Get options for this method.  These are specified in the .proto file by
placing lines like "option foo = 1234;" in curly-braces after a method
declaration.  Allowed options are defined by MethodOptions in
descriptor.proto, and any available extensions of that message.
```

<a id="sym-1882178"></a>

## google::protobuf::MethodDescriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1775 · prototype

```
void google::protobuf::MethodDescriptor::CopyTo(MethodDescriptorProto * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
```

<a id="sym-1882179"></a>

## google::protobuf::MethodDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1778 · prototype

```
std::string google::protobuf::MethodDescriptor::DebugString() const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882180"></a>

## google::protobuf::MethodDescriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1781 · prototype

```
std::string google::protobuf::MethodDescriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugStringWithOptions().
```

<a id="sym-1882181"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1785 · function

```
void google::protobuf::AbslStringify(Sink & sink,const MethodDescriptor & d)
```

AST · строки 1785–1787

```
1786 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1882182"></a>

## google::protobuf::MethodDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1794 · prototype

```
bool google::protobuf::MethodDescriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of this method declaration.  Returns false and leaves
|*out_location| unchanged iff location information was not available.
```

<a id="sym-1882183"></a>

## google::protobuf::MethodDescriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1808 · function

```
const FeatureSet & google::protobuf::MethodDescriptor::features() const
```

Границы Ctags · строки 1808–1808

```
1808 Возвращает *merged_features_
```

<a id="sym-1882184"></a>

## google::protobuf::MethodDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1812 · prototype

```
void google::protobuf::MethodDescriptor::DebugString(int depth,std::string * contents,const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882185"></a>

## google::protobuf::MethodDescriptor::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1817 · prototype

```
void google::protobuf::MethodDescriptor::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1882186"></a>

## google::protobuf::MethodDescriptor::MethodDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1834 · prototype

```
google::protobuf::MethodDescriptor::MethodDescriptor()
```

Комментарий исходника

```
Must be constructed using DescriptorPool.
```

<a id="sym-1882187"></a>

## google::protobuf::FileDescriptor::FileDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1849 · prototype

```
google::protobuf::FileDescriptor::FileDescriptor(const FileDescriptor &)
```

Явное объявление · строки 1849–1849

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882188"></a>

## google::protobuf::FileDescriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1850 · prototype

```
FileDescriptor & google::protobuf::FileDescriptor::operator =(const FileDescriptor &)
```

Явное объявление · строки 1850–1850

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882189"></a>

## google::protobuf::FileDescriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1855 · prototype

```
internal::DescriptorStringView google::protobuf::FileDescriptor::name() const
```

Комментарий исходника

```
The filename, relative to the source tree.
e.g. "foo/bar/baz.proto"
```

<a id="sym-1882190"></a>

## google::protobuf::FileDescriptor::package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1858 · prototype

```
internal::DescriptorStringView google::protobuf::FileDescriptor::package() const
```

Комментарий исходника

```
The package, e.g. "google.protobuf.compiler".
```

<a id="sym-1882191"></a>

## google::protobuf::FileDescriptor::pool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1862 · prototype

```
const DescriptorPool * google::protobuf::FileDescriptor::pool() const
```

Комментарий исходника

```
The DescriptorPool in which this FileDescriptor and all its contents were
allocated.  Never nullptr.
```

<a id="sym-1882192"></a>

## google::protobuf::FileDescriptor::dependency_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1865 · prototype

```
int google::protobuf::FileDescriptor::dependency_count() const
```

Комментарий исходника

```
The number of files imported by this one.
```

<a id="sym-1882193"></a>

## google::protobuf::FileDescriptor::dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1868 · prototype

```
const FileDescriptor * google::protobuf::FileDescriptor::dependency(int index) const
```

Комментарий исходника

```
Gets an imported file by index, where 0 <= index < dependency_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882194"></a>

## google::protobuf::FileDescriptor::public_dependency_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1872 · prototype

```
int google::protobuf::FileDescriptor::public_dependency_count() const
```

Комментарий исходника

```
The number of files public imported by this one.
The public dependency list is a subset of the dependency list.
```

<a id="sym-1882195"></a>

## google::protobuf::FileDescriptor::public_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1876 · prototype

```
const FileDescriptor * google::protobuf::FileDescriptor::public_dependency(int index) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882337)

Комментарий исходника

```
Gets a public imported file by index, where 0 <= index <
public_dependency_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882196"></a>

## google::protobuf::FileDescriptor::weak_dependency_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1880 · prototype

```
int google::protobuf::FileDescriptor::weak_dependency_count() const
```

Комментарий исходника

```
The number of files that are imported for weak fields.
The weak dependency list is a subset of the dependency list.
```

<a id="sym-1882197"></a>

## google::protobuf::FileDescriptor::weak_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1884 · prototype

```
const FileDescriptor * google::protobuf::FileDescriptor::weak_dependency(int index) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882338)

Комментарий исходника

```
Gets a weak imported file by index, where 0 <= index <
weak_dependency_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882198"></a>

## google::protobuf::FileDescriptor::message_type_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1888 · prototype

```
int google::protobuf::FileDescriptor::message_type_count() const
```

Комментарий исходника

```
Number of top-level message types defined in this file.  (This does not
include nested types.)
```

<a id="sym-1882199"></a>

## google::protobuf::FileDescriptor::message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1891 · prototype

```
const Descriptor * google::protobuf::FileDescriptor::message_type(int index) const
```

Комментарий исходника

```
Gets a top-level message type, where 0 <= index < message_type_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882200"></a>

## google::protobuf::FileDescriptor::enum_type_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1895 · prototype

```
int google::protobuf::FileDescriptor::enum_type_count() const
```

Комментарий исходника

```
Number of top-level enum types defined in this file.  (This does not
include nested types.)
```

<a id="sym-1882201"></a>

## google::protobuf::FileDescriptor::enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1898 · prototype

```
const EnumDescriptor * google::protobuf::FileDescriptor::enum_type(int index) const
```

Комментарий исходника

```
Gets a top-level enum type, where 0 <= index < enum_type_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882202"></a>

## google::protobuf::FileDescriptor::service_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1901 · prototype

```
int google::protobuf::FileDescriptor::service_count() const
```

Комментарий исходника

```
Number of services defined in this file.
```

<a id="sym-1882203"></a>

## google::protobuf::FileDescriptor::service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1904 · prototype

```
const ServiceDescriptor * google::protobuf::FileDescriptor::service(int index) const
```

Комментарий исходника

```
Gets a service, where 0 <= index < service_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882204"></a>

## google::protobuf::FileDescriptor::extension_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1908 · prototype

```
int google::protobuf::FileDescriptor::extension_count() const
```

Комментарий исходника

```
Number of extensions defined at file scope.  (This does not include
extensions nested within message types.)
```

<a id="sym-1882205"></a>

## google::protobuf::FileDescriptor::extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1911 · prototype

```
const FieldDescriptor * google::protobuf::FileDescriptor::extension(int index) const
```

Комментарий исходника

```
Gets an extension's descriptor, where 0 <= index < extension_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1882206"></a>

## google::protobuf::FileDescriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1917 · prototype

```
const FileOptions & google::protobuf::FileDescriptor::options() const
```

Комментарий исходника

```
Get options for this file.  These are specified in the .proto file by
placing lines like "option foo = 1234;" at the top level, outside of any
other definitions.  Allowed options are defined by FileOptions in
descriptor.proto, and any available extensions of that message.
```

<a id="sym-1882207"></a>

## google::protobuf::FileDescriptor::FindMessageTypeByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1921 · prototype

```
const Descriptor * google::protobuf::FileDescriptor::FindMessageTypeByName(absl::string_view name) const
```

Комментарий исходника

```
Find a top-level message type by name (not full_name).  Returns nullptr if
not found.
```

<a id="sym-1882208"></a>

## google::protobuf::FileDescriptor::FindEnumTypeByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1923 · prototype

```
const EnumDescriptor * google::protobuf::FileDescriptor::FindEnumTypeByName(absl::string_view name) const
```

Комментарий исходника

```
Find a top-level enum type by name.  Returns nullptr if not found.
```

<a id="sym-1882209"></a>

## google::protobuf::FileDescriptor::FindEnumValueByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1926 · prototype

```
const EnumValueDescriptor * google::protobuf::FileDescriptor::FindEnumValueByName(absl::string_view name) const
```

Комментарий исходника

```
Find an enum value defined in any top-level enum by name.  Returns nullptr
if not found.
```

<a id="sym-1882210"></a>

## google::protobuf::FileDescriptor::FindServiceByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1928 · prototype

```
const ServiceDescriptor * google::protobuf::FileDescriptor::FindServiceByName(absl::string_view name) const
```

Комментарий исходника

```
Find a service definition by name.  Returns nullptr if not found.
```

<a id="sym-1882211"></a>

## google::protobuf::FileDescriptor::FindExtensionByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1931 · prototype

```
const FieldDescriptor * google::protobuf::FileDescriptor::FindExtensionByName(absl::string_view name) const
```

Комментарий исходника

```
Find a top-level extension definition by name.  Returns nullptr if not
found.
```

<a id="sym-1882212"></a>

## google::protobuf::FileDescriptor::FindExtensionByLowercaseName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1934 · prototype

```
const FieldDescriptor * google::protobuf::FileDescriptor::FindExtensionByLowercaseName(absl::string_view name) const
```

Комментарий исходника

```
Similar to FindExtensionByName(), but searches by lowercased-name.  See
Descriptor::FindFieldByLowercaseName().
```

<a id="sym-1882213"></a>

## google::protobuf::FileDescriptor::FindExtensionByCamelcaseName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1938 · prototype

```
const FieldDescriptor * google::protobuf::FileDescriptor::FindExtensionByCamelcaseName(absl::string_view name) const
```

Комментарий исходника

```
Similar to FindExtensionByName(), but searches by camelcased-name.  See
Descriptor::FindFieldByCamelcaseName().
```

<a id="sym-1882214"></a>

## google::protobuf::FileDescriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1945 · prototype

```
void google::protobuf::FileDescriptor::CopyTo(FileDescriptorProto * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
Notes:
- This method does NOT copy source code information since it is relatively
large and rarely needed.  See CopySourceCodeInfoTo() below.
```

<a id="sym-1882215"></a>

## google::protobuf::FileDescriptor::CopySourceCodeInfoTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1948 · prototype

```
void google::protobuf::FileDescriptor::CopySourceCodeInfoTo(FileDescriptorProto * proto) const
```

Комментарий исходника

```
Write the source code information of this FileDescriptor into the given
FileDescriptorProto.  See CopyTo() above.
```

<a id="sym-1882216"></a>

## google::protobuf::FileDescriptor::CopyJsonNameTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1951 · prototype

```
void google::protobuf::FileDescriptor::CopyJsonNameTo(FileDescriptorProto * proto) const
```

Комментарий исходника

```
Fill the json_name field of FieldDescriptorProto for all fields. Can only
be called after CopyTo().
```

<a id="sym-1882217"></a>

## google::protobuf::FileDescriptor::CopyHeadingTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1954 · prototype

```
void google::protobuf::FileDescriptor::CopyHeadingTo(FileDescriptorProto * proto) const
```

Комментарий исходника

```
Fills in the file-level settings of this file (e.g. edition, package,
file options) to `proto`.
```

<a id="sym-1882218"></a>

## google::protobuf::FileDescriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1957 · prototype

```
std::string google::protobuf::FileDescriptor::DebugString() const
```

Комментарий исходника

```
See Descriptor::DebugString().
```

<a id="sym-1882219"></a>

## google::protobuf::FileDescriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1960 · prototype

```
std::string google::protobuf::FileDescriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
See Descriptor::DebugStringWithOptions().
```

<a id="sym-1882220"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1964 · function

```
void google::protobuf::AbslStringify(Sink & sink,const FileDescriptor & d)
```

AST · строки 1964–1966

```
1965 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1882221"></a>

## google::protobuf::FileDescriptor::is_placeholder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1971 · prototype

```
bool google::protobuf::FileDescriptor::is_placeholder() const
```

Комментарий исходника

```
Returns true if this is a placeholder for an unknown file. This will
only be the case if this descriptor comes from a DescriptorPool
with AllowUnknownDependencies() set.
```

<a id="sym-1882222"></a>

## google::protobuf::FileDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1975 · prototype

```
bool google::protobuf::FileDescriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete extent of
this file declaration (namely, the empty path).
```

<a id="sym-1882223"></a>

## google::protobuf::FileDescriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 1982 · prototype

```
bool google::protobuf::FileDescriptor::GetSourceLocation(const std::vector<int> & path,SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of the declaration or declaration-part denoted by |path|.
Returns false and leaves |*out_location| unchanged iff location
information was not available.  (See SourceCodeInfo for
description of path encoding.)
```

<a id="sym-1882224"></a>

## google::protobuf::FileDescriptor::edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2005 · prototype

```
Edition google::protobuf::FileDescriptor::edition() const
```

Комментарий исходника

```
Returns edition of this file.  For legacy proto2/proto3 files, special
EDITION_PROTO2 and EDITION_PROTO3 values are used.
```

<a id="sym-1882225"></a>

## google::protobuf::FileDescriptor::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2011 · function

```
const FeatureSet & google::protobuf::FileDescriptor::features() const
```

Границы Ctags · строки 2011–2011

```
2011 Возвращает *merged_features_
```

<a id="sym-1882226"></a>

## google::protobuf::FileDescriptor::DependenciesOnceInit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2018 · prototype

```
void google::protobuf::FileDescriptor::DependenciesOnceInit(const FileDescriptor * to_init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882227"></a>

## google::protobuf::FileDescriptor::InternalDependenciesOnceInit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2019 · prototype

```
void google::protobuf::FileDescriptor::InternalDependenciesOnceInit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882228"></a>

## google::protobuf::FileDescriptor::FileDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2047 · prototype

```
google::protobuf::FileDescriptor::FileDescriptor()
```

Вхождение вызова · строки 2047–2047

```
2047 В теле другой функции вызывается FileDescriptor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1882229"></a>

## google::protobuf::DescriptorPool::DescriptorPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2103 · prototype

```
google::protobuf::DescriptorPool::DescriptorPool()
```

Комментарий исходника

```
Create a normal, empty DescriptorPool.
```

<a id="sym-1882230"></a>

## google::protobuf::DescriptorPool::DescriptorPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2129 · prototype

```
google::protobuf::DescriptorPool::DescriptorPool(DescriptorDatabase * fallback_database,ErrorCollector * error_collector=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882231"></a>

## google::protobuf::DescriptorPool::DescriptorPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2133 · prototype

```
google::protobuf::DescriptorPool::DescriptorPool(const DescriptorPool &)
```

Явное объявление · строки 2133–2133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882232"></a>

## google::protobuf::DescriptorPool::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2134 · prototype

```
DescriptorPool & google::protobuf::DescriptorPool::operator =(const DescriptorPool &)
```

Явное объявление · строки 2134–2134

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882233"></a>

## google::protobuf::DescriptorPool::~DescriptorPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2136 · prototype

```
google::protobuf::DescriptorPool::~DescriptorPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882234"></a>

## google::protobuf::DescriptorPool::generated_pool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2141 · prototype

```
const DescriptorPool * google::protobuf::DescriptorPool::generated_pool()
```

Комментарий исходника

```
Get a pointer to the generated pool.  Generated protocol message classes
which are compiled into the binary will allocate their descriptors in
this pool.  Do not add your own descriptors to this pool.
```

<a id="sym-1882235"></a>

## google::protobuf::DescriptorPool::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2146 · prototype

```
const FileDescriptor * google::protobuf::DescriptorPool::FindFileByName(absl::string_view name) const
```

Комментарий исходника

```
Find a FileDescriptor in the pool by file name.  Returns nullptr if not
found.
```

<a id="sym-1882236"></a>

## google::protobuf::DescriptorPool::FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2152 · prototype

```
const FileDescriptor * google::protobuf::DescriptorPool::FindFileContainingSymbol(absl::string_view symbol_name) const
```

Комментарий исходника

```
Find the FileDescriptor in the pool which defines the given symbol.
If any of the Find*ByName() methods below would succeed, then this is
equivalent to calling that method and calling the result's file() method.
Otherwise this returns nullptr.
```

<a id="sym-1882237"></a>

## google::protobuf::DescriptorPool::FindMessageTypeByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2160 · prototype

```
const Descriptor * google::protobuf::DescriptorPool::FindMessageTypeByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882238"></a>

## google::protobuf::DescriptorPool::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2161 · prototype

```
const FieldDescriptor * google::protobuf::DescriptorPool::FindFieldByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882239"></a>

## google::protobuf::DescriptorPool::FindExtensionByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2162 · prototype

```
const FieldDescriptor * google::protobuf::DescriptorPool::FindExtensionByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882240"></a>

## google::protobuf::DescriptorPool::FindOneofByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2163 · prototype

```
const OneofDescriptor * google::protobuf::DescriptorPool::FindOneofByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882241"></a>

## google::protobuf::DescriptorPool::FindEnumTypeByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2164 · prototype

```
const EnumDescriptor * google::protobuf::DescriptorPool::FindEnumTypeByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882242"></a>

## google::protobuf::DescriptorPool::FindEnumValueByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2165 · prototype

```
const EnumValueDescriptor * google::protobuf::DescriptorPool::FindEnumValueByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882243"></a>

## google::protobuf::DescriptorPool::FindServiceByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2166 · prototype

```
const ServiceDescriptor * google::protobuf::DescriptorPool::FindServiceByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882244"></a>

## google::protobuf::DescriptorPool::FindMethodByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2167 · prototype

```
const MethodDescriptor * google::protobuf::DescriptorPool::FindMethodByName(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882245"></a>

## google::protobuf::DescriptorPool::FindExtensionByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2171 · prototype

```
const FieldDescriptor * google::protobuf::DescriptorPool::FindExtensionByNumber(const Descriptor * extendee,int number) const
```

Комментарий исходника

```
Finds an extension of the given type by number.  The extendee must be
a member of this DescriptorPool or one of its underlays.
```

<a id="sym-1882246"></a>

## google::protobuf::DescriptorPool::FindExtensionByPrintableName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2179 · prototype

```
const FieldDescriptor * google::protobuf::DescriptorPool::FindExtensionByPrintableName(const Descriptor * extendee,absl::string_view printable_name) const
```

Комментарий исходника

```
Finds an extension of the given type by its printable name.
See comments above PrintableNameForExtension() for the definition of
"printable name".  The extendee must be a member of this DescriptorPool
or one of its underlays.  Returns nullptr if there is no known message
extension with the given printable name.
```

<a id="sym-1882247"></a>

## google::protobuf::DescriptorPool::FindAllExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2187 · prototype

```
void google::protobuf::DescriptorPool::FindAllExtensions(const Descriptor * extendee,std::vector<const FieldDescriptor * > * out) const
```

Комментарий исходника

```
Finds extensions of extendee. The extensions will be appended to
out in an undefined order. Only extensions defined directly in
this DescriptorPool or one of its underlays are guaranteed to be
found: extensions defined in the fallback database might not be found
depending on the database implementation.
```

<a id="sym-1882248"></a>

## google::protobuf::DescriptorPool::ErrorCollector::ErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2197 · function

```
google::protobuf::DescriptorPool::ErrorCollector::ErrorCollector()
```

AST · строки 2197–2197

```
2197 Пустое тело функции.
```

<a id="sym-1882249"></a>

## google::protobuf::DescriptorPool::ErrorCollector::ErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2199 · prototype

```
google::protobuf::DescriptorPool::ErrorCollector::ErrorCollector(const ErrorCollector &)
```

Явное объявление · строки 2199–2199

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1882250"></a>

## google::protobuf::DescriptorPool::ErrorCollector::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2200 · prototype

```
ErrorCollector & google::protobuf::DescriptorPool::ErrorCollector::operator =(const ErrorCollector &)
```

Явное объявление · строки 2200–2200

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1882251"></a>

## google::protobuf::DescriptorPool::ErrorCollector::~ErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2202 · prototype

```
google::protobuf::DescriptorPool::ErrorCollector::~ErrorCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882252"></a>

## google::protobuf::DescriptorPool::ErrorCollector::ErrorLocationName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2221 · prototype

```
absl::string_view google::protobuf::DescriptorPool::ErrorCollector::ErrorLocationName(ErrorLocation location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882253"></a>

## google::protobuf::DescriptorPool::ErrorCollector::RecordError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2231 · prototype

```
void google::protobuf::DescriptorPool::ErrorCollector::RecordError(absl::string_view filename,absl::string_view element_name,const Message * descriptor,ErrorLocation location,absl::string_view message)
```

Явное объявление · строки 2231–2231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1882254"></a>

## google::protobuf::DescriptorPool::ErrorCollector::RecordWarning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2245 · function

```
void google::protobuf::DescriptorPool::ErrorCollector::RecordWarning(absl::string_view filename,absl::string_view element_name,const Message * descriptor,ErrorLocation location,absl::string_view message)
```

AST · строки 2245–2250

```
2249 Пустое тело функции.
```

<a id="sym-1882255"></a>

## google::protobuf::DescriptorPool::BuildFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2259 · prototype

```
const FileDescriptor * google::protobuf::DescriptorPool::BuildFile(const FileDescriptorProto & proto)
```

Комментарий исходника

```
Convert the FileDescriptorProto to real descriptors and place them in
this DescriptorPool.  All dependencies of the file must already be in
the pool.  Returns the resulting FileDescriptor, or nullptr if there were
problems with the input (e.g. the message was invalid, or dependencies
were missing).  Details about the errors are written to ABSL_LOG(ERROR).
```

<a id="sym-1882256"></a>

## google::protobuf::DescriptorPool::BuildFileCollectingErrors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2262 · prototype

```
const FileDescriptor * google::protobuf::DescriptorPool::BuildFileCollectingErrors(const FileDescriptorProto & proto,ErrorCollector * error_collector)
```

Комментарий исходника

```
Same as BuildFile() except errors are sent to the given ErrorCollector.
```

<a id="sym-1882257"></a>

## google::protobuf::DescriptorPool::AllowUnknownDependencies

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2280 · function

```
void google::protobuf::DescriptorPool::AllowUnknownDependencies()
```

Выполняет присваивание allow_unknown_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2280–2280

```
2280 Записывает в allow_unknown_ значение true
```

<a id="sym-1882258"></a>

## google::protobuf::DescriptorPool::EnforceWeakDependencies

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2286 · function

```
void google::protobuf::DescriptorPool::EnforceWeakDependencies(bool enforce)
```

Выполняет присваивание enforce_weak_ из enforce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2286–2286

```
2286 Записывает в enforce_weak_ значение enforce
```

<a id="sym-1882259"></a>

## google::protobuf::DescriptorPool::SetFeatureSetDefaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2293 · prototype

```
absl::Status google::protobuf::DescriptorPool::SetFeatureSetDefaults(FeatureSetDefaults spec)
```

Комментарий исходника

```
Sets the default feature mappings used during the build. If this function
isn't called, the C++ feature set defaults are used.  If this function is
called, these defaults will be used instead.
FeatureSetDefaults includes a minimum/maximum supported edition, which will
be enforced while building proto files.
```

<a id="sym-1882260"></a>

## google::protobuf::DescriptorPool::ResolvesFeaturesFor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2298 · function

```
bool google::protobuf::DescriptorPool::ResolvesFeaturesFor(const google::protobuf::internal::ExtensionIdentifier<FeatureSet,TypeTraitsT,field_type,is_packed> & extension) const
```

AST · строки 2298–2302

```
2301 Возвращает ResolvesFeaturesForImpl(extension.number())
```

<a id="sym-1882261"></a>

## google::protobuf::DescriptorPool::EnforceExtensionDeclarations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2308 · function

```
void google::protobuf::DescriptorPool::EnforceExtensionDeclarations(google::protobuf::ExtDeclEnforcementLevel enforce)
```

Выполняет присваивание enforce_extension_declarations_ из enforce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2308–2310

```
2309 Записывает в enforce_extension_declarations_ значение enforce
```

<a id="sym-1882262"></a>

## google::protobuf::DescriptorPool::EnforceDescriptorExtensionDeclarations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2312 · function

```
bool google::protobuf::DescriptorPool::EnforceDescriptorExtensionDeclarations() const
```

Результат определяет оператор == для левого операнда enforce_extension_declarations_ и правого операнда ExtDeclEnforcementLevel::kAllExtensions.

AST · строки 2312–2315

```
2313 Возвращает enforce_extension_declarations_ == ExtDeclEnforcementLevel::kAllExtensions
```

<a id="sym-1882263"></a>

## google::protobuf::DescriptorPool::EnforceCustomExtensionDeclarations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2317 · function

```
bool google::protobuf::DescriptorPool::EnforceCustomExtensionDeclarations() const
```

AST · строки 2317–2322

```
2318 Возвращает enforce_extension_declarations_ == ExtDeclEnforcementLevel::kAllExtensions || enforce_extension_declarations_ == ExtDeclEnforcementLevel::kCustomExtensions
```

<a id="sym-1882264"></a>

## google::protobuf::DescriptorPool::SetRecursiveBuildDispatcher

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2329 · function

```
void google::protobuf::DescriptorPool::SetRecursiveBuildDispatcher(absl::AnyInvocable<void (absl::FunctionRef<void ()>)const> dispatcher)
```

AST · строки 2329–2338

```
2331 Если (dispatcher != nullptr)
2332   Записывает в dispatcher_ значение std::make_unique< absl::AnyInvocable<void(absl::FunctionRef<void()>) const>>( std::move(dispatcher))
2335 Иначе
2336   Вызывает dispatcher_.reset(nullptr)
```

<a id="sym-1882265"></a>

## google::protobuf::DescriptorPool::DescriptorPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2366 · prototype

```
google::protobuf::DescriptorPool::DescriptorPool(const DescriptorPool * underlay)
```

Комментарий исходника

```
Create a DescriptorPool which is overlaid on top of some other pool.
If you search for a descriptor in the overlay and it is not found, the
underlay will be searched as a backup.  If the underlay has its own
underlay, that will be searched next, and so on.  This also means that
files built in the overlay will be cross-linked with the underlay's
descriptors if necessary.  The underlay remains property of the caller;
it must remain valid for the lifetime of the newly-constructed pool.

Example:  Say you want to parse a .proto file at runtime in order to use
its type with a DynamicMessage.  Say this .proto file has dependencies,
but you know that all the dependencies will be things that are already
compiled into the binary.  For ease of use, you'd like to load the types
right out of generated_pool() rather than have to parse redundant copies
of all these .protos and runtime.  But, you don't want to add the parsed
types directly into generated_pool(): this is not allowed, and would be
bad design anyway.  So, instead, you could use generated_pool() as an
underlay for a new DescriptorPool in which you add only the new file.

WARNING:  Use of underlays can lead to many subtle gotchas.  Instead,
try to formulate what you want to do in terms of DescriptorDatabases.
```

<a id="sym-1882266"></a>

## google::protobuf::DescriptorPool::InternalAddGeneratedFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2371 · prototype

```
void google::protobuf::DescriptorPool::InternalAddGeneratedFile(const void * encoded_file_descriptor,int size)
```

Комментарий исходника

```
Called by generated classes at init time to add their descriptors to
generated_pool.  Do NOT call this in your own code!  filename must be a
permanent string (e.g. a string literal).
```

<a id="sym-1882267"></a>

## google::protobuf::DescriptorPool::DisallowEnforceUtf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2375 · function

```
void google::protobuf::DescriptorPool::DisallowEnforceUtf8()
```

Выполняет присваивание disallow_enforce_utf8_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2375–2375

```
2375 Записывает в disallow_enforce_utf8_ значение true
```

<a id="sym-1882268"></a>

## google::protobuf::DescriptorPool::UseDeprecatedLegacyJsonFieldConflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2379 · function

```
ABSL_DEPRECATED ("Deprecated treatment of field name conflicts is enabled.")void google::protobuf::DescriptorPool::UseDeprecatedLegacyJsonFieldConflicts()
```

Выполняет присваивание deprecated_legacy_json_field_conflicts_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2379–2381

```
2380 Записывает в deprecated_legacy_json_field_conflicts_ значение true
```

<a id="sym-1882269"></a>

## google::protobuf::DescriptorPool::internal_generated_pool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2388 · prototype

```
DescriptorPool * google::protobuf::DescriptorPool::internal_generated_pool()
```

Комментарий исходника

```
For internal use only:  Gets a non-const pointer to the generated pool.
This is called at static-initialization time only, so thread-safety is
not a concern.  If both an underlay and a fallback database are present,
the underlay takes precedence.
```

<a id="sym-1882270"></a>

## google::protobuf::DescriptorPool::internal_generated_database

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2393 · prototype

```
DescriptorDatabase * google::protobuf::DescriptorPool::internal_generated_database()
```

Комментарий исходника

```
For internal use only:  Gets a non-const pointer to the generated
descriptor database.
Only used for testing.
```

<a id="sym-1882271"></a>

## google::protobuf::DescriptorPool::InternalDontEnforceDependencies

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2398 · prototype

```
void google::protobuf::DescriptorPool::InternalDontEnforceDependencies()
```

Комментарий исходника

```
For internal use only:  Changes the behavior of BuildFile() such that it
allows the file to make reference to message types declared in other files
which it did not officially declare as dependencies.
```

<a id="sym-1882272"></a>

## google::protobuf::DescriptorPool::InternalSetLazilyBuildDependencies

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2408 · function

```
void google::protobuf::DescriptorPool::InternalSetLazilyBuildDependencies()
```

AST · строки 2408–2413

```
2409 Записывает в lazily_build_dependencies_ значение true
2412 Вызывает InternalDontEnforceDependencies()
```

<a id="sym-1882273"></a>

## google::protobuf::DescriptorPool::internal_set_underlay

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2416 · function

```
void google::protobuf::DescriptorPool::internal_set_underlay(const DescriptorPool * underlay)
```

Выполняет присваивание underlay_ из underlay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2416–2418

```
2417 Записывает в underlay_ значение underlay
```

<a id="sym-1882274"></a>

## google::protobuf::DescriptorPool::InternalIsFileLoaded

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2423 · prototype

```
bool google::protobuf::DescriptorPool::InternalIsFileLoaded(absl::string_view filename) const
```

Комментарий исходника

```
For internal (unit test) use only:  Returns true if a FileDescriptor has
been constructed for the given file, false otherwise.  Useful for testing
lazy descriptor initialization behavior.
```

<a id="sym-1882275"></a>

## google::protobuf::DescriptorPool::AddDirectInputFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2428 · prototype

```
void google::protobuf::DescriptorPool::AddDirectInputFile(absl::string_view file_name,bool unused_import_is_error=false)
```

Комментарий исходника

```
Add a file to to apply more strict checks to.
- unused imports will log either warnings or errors.
- deprecated features will log warnings.
```

<a id="sym-1882276"></a>

## google::protobuf::DescriptorPool::ClearDirectInputFiles

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2430 · prototype

```
void google::protobuf::DescriptorPool::ClearDirectInputFiles()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2439](symbols-1883.md#sym-1882278)

<a id="sym-1882277"></a>

## google::protobuf::DescriptorPool::AddUnusedImportTrackFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2434 · function

```
ABSL_DEPRECATED ("Use AddDirectInputFile")void google::protobuf::DescriptorPool::AddUnusedImportTrackFile(absl::string_view file_name,bool is_error=false)
```

Передаёт управление AddDirectInputFile с аргументами file_name, is_error. Сам вызов записан как отдельная инструкция.

AST · строки 2434–2437

```
2436 Вызывает AddDirectInputFile(file_name, is_error)
```

<a id="sym-1882278"></a>

## google::protobuf::DescriptorPool::ClearUnusedImportTrackFiles

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2439 · function

```
ABSL_DEPRECATED ("Use AddDirectInputFile")void google::protobuf::DescriptorPool::ClearUnusedImportTrackFiles()
```

Передаёт управление ClearDirectInputFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2439–2439

```
2439 Вызывает ClearDirectInputFiles()
```

<a id="sym-1882279"></a>

## google::protobuf::DescriptorPool::MemoBase::~MemoBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2459 · prototype

```
google::protobuf::DescriptorPool::MemoBase::~MemoBase()
```

Явное объявление · строки 2459–2459

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1882280"></a>

## google::protobuf::DescriptorPool::MemoizeProjection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2469 · function

```
const auto & google::protobuf::DescriptorPool::MemoizeProjection(const FieldDescriptor * field,Func func) const
```

Границы Ctags · строки 2469–2495

```
2470 Операция — using ResultT = std::decay_t<decltype(func(field))>;
2471 Вызывает ABSL_DCHECK(field->file()->pool() == this)
2472 Операция — static_assert(std::is_empty_v<Func>);
2474 Объявляет — static bool type_key;
2475 Объявляет — auto key = std::pair<const void*, const void*>(field, &type_key);
2477 Объявляет — absl::ReaderMutexLock lock(&field_memo_table_mutex_);
2478 Объявляет — auto it = field_memo_table_.find(key);
2479 Если (it != field_memo_table_.end())
2480   Возвращает internal::DownCast<const MemoData<ResultT>&>(*it->second).value
2483 Объявляет — auto result = std::make_unique<MemoData<ResultT>>();
2484 Записывает в result->value значение func(field)
2486 Объявляет — absl::MutexLock lock(&field_memo_table_mutex_);
2487 Объявляет — auto& res = field_memo_table_[key];
2490 Если (res == nullptr)
2491   Записывает в res значение std::move(result)
2493 Возвращает internal::DownCast<const MemoData<ResultT>&>(*res).value
```

<a id="sym-1882281"></a>

## google::protobuf::DescriptorPool::IsSubSymbolOfBuiltType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2499 · prototype

```
bool google::protobuf::DescriptorPool::IsSubSymbolOfBuiltType(absl::string_view name) const
```

Комментарий исходника

```
Return true if the given name is a sub-symbol of any non-package
descriptor that already exists in the descriptor pool.  (The full
definition of such types is already known.)
```

<a id="sym-1882282"></a>

## google::protobuf::DescriptorPool::TryFindFileInFallbackDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2509 · prototype

```
bool google::protobuf::DescriptorPool::TryFindFileInFallbackDatabase(absl::string_view name,DeferredValidation & deferred_validation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882283"></a>

## google::protobuf::DescriptorPool::TryFindSymbolInFallbackDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2511 · prototype

```
bool google::protobuf::DescriptorPool::TryFindSymbolInFallbackDatabase(absl::string_view name,DeferredValidation & deferred_validation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882284"></a>

## google::protobuf::DescriptorPool::TryFindExtensionInFallbackDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2513 · prototype

```
bool google::protobuf::DescriptorPool::TryFindExtensionInFallbackDatabase(const Descriptor * containing_type,int field_number,DeferredValidation & deferred_validation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882285"></a>

## google::protobuf::DescriptorPool::InternalFindExtensionByNumberNoLock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2520 · prototype

```
const FieldDescriptor * google::protobuf::DescriptorPool::InternalFindExtensionByNumberNoLock(const Descriptor * extendee,int number) const
```

Комментарий исходника

```
This internal find extension method only check with its table and underlay
descriptor_pool's table. It does not check with fallback DB and no
additional proto file will be build in this method.
```

<a id="sym-1882286"></a>

## google::protobuf::DescriptorPool::BuildFileFromDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2526 · prototype

```
const FileDescriptor * google::protobuf::DescriptorPool::BuildFileFromDatabase(const FileDescriptorProto & proto,DeferredValidation & deferred_validation) const
```

Комментарий исходника

```
Like BuildFile() but called internally when the file has been loaded from
fallback_database_.  Declared const because it is called by (semantically)
const methods.
```

<a id="sym-1882287"></a>

## google::protobuf::DescriptorPool::CrossLinkOnDemandHelper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2535 · prototype

```
Symbol google::protobuf::DescriptorPool::CrossLinkOnDemandHelper(absl::string_view name,bool expecting_enum) const
```

Комментарий исходника

```
Helper for when lazily_build_dependencies_ is set, can look up a symbol
after the file's descriptor is built, and can build the file where that
symbol is defined if necessary. Will create a placeholder if the type
doesn't exist in the fallback database, or the file doesn't build
successfully.
```

<a id="sym-1882288"></a>

## google::protobuf::DescriptorPool::NewPlaceholderFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2539 · prototype

```
FileDescriptor * google::protobuf::DescriptorPool::NewPlaceholderFile(absl::string_view name) const
```

Комментарий исходника

```
Create a placeholder FileDescriptor of the specified name
```

<a id="sym-1882289"></a>

## google::protobuf::DescriptorPool::NewPlaceholderFileWithMutexHeld

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2540 · prototype

```
FileDescriptor * google::protobuf::DescriptorPool::NewPlaceholderFileWithMutexHeld(absl::string_view name,internal::FlatAllocator & alloc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882290"></a>

## google::protobuf::DescriptorPool::NewPlaceholder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2549 · prototype

```
Symbol google::protobuf::DescriptorPool::NewPlaceholder(absl::string_view name,PlaceholderType placeholder_type) const
```

Комментарий исходника

```
Create a placeholder Descriptor of the specified name
```

<a id="sym-1882291"></a>

## google::protobuf::DescriptorPool::NewPlaceholderWithMutexHeld

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2551 · prototype

```
Symbol google::protobuf::DescriptorPool::NewPlaceholderWithMutexHeld(absl::string_view name,PlaceholderType placeholder_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882292"></a>

## google::protobuf::DescriptorPool::ABSL_GUARDED_BY

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2558 · prototype

```
absl::flat_hash_map<std::pair<const void *,const void * >,std::unique_ptr<MemoBase>> field_memo_table_ google::protobuf::DescriptorPool::ABSL_GUARDED_BY(field_memo_table_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-1882293"></a>

## google::protobuf::DescriptorPool::IsReadyForCheckingDescriptorExtDecl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2599 · prototype

```
bool google::protobuf::DescriptorPool::IsReadyForCheckingDescriptorExtDecl(absl::string_view message_name) const
```

Комментарий исходника

```
Returns true if the field extends an option message of descriptor.proto.
```

<a id="sym-1882294"></a>

## google::protobuf::DescriptorPool::ResolvesFeaturesForImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2603 · prototype

```
bool google::protobuf::DescriptorPool::ResolvesFeaturesForImpl(int extension_number) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2301](symbols-1883.md#sym-1882260)

<a id="sym-1882295"></a>

## google::protobuf::DescriptorPool::GetFeatureSetDefaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2605 · prototype

```
const FeatureSetDefaults & google::protobuf::DescriptorPool::GetFeatureSetDefaults() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882296"></a>

## google::protobuf::PROTOBUF_DEFINE_ACCESSOR

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2642 · function

```
Descriptor google::protobuf::PROTOBUF_DEFINE_ACCESSOR(Descriptor,file,const FileDescriptor *)
```

Границы Ctags · строки 2642–2658

```
2656 Вызывает ABSL_DCHECK(index < real_oneof_decl_count())
2657 Возвращает oneof_decl(index)
```

<a id="sym-1882297"></a>

## google::protobuf::PROTOBUF_DEFINE_ACCESSOR

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2660 · function

```
google::protobuf::PROTOBUF_DEFINE_ACCESSOR(Descriptor,extension_range_count,int)
```

Границы Ctags · строки 2660–2756

```
2755 Возвращает static_cast<Descriptor::WellKnownType>(well_known_type_)
```

<a id="sym-1882298"></a>

## google::protobuf::Descriptor::IsExtensionNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2758 · function

```
bool google::protobuf::Descriptor::IsExtensionNumber(int number) const
```

AST · строки 2758–2760

```
2759 Возвращает FindExtensionRangeContainingNumber(number) != nullptr
```

<a id="sym-1882299"></a>

## google::protobuf::Descriptor::IsReservedNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2762 · function

```
bool google::protobuf::Descriptor::IsReservedNumber(int number) const
```

AST · строки 2762–2764

```
2763 Возвращает FindReservedRangeContainingNumber(number) != nullptr
```

<a id="sym-1882300"></a>

## google::protobuf::Descriptor::IsReservedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2766 · function

```
bool google::protobuf::Descriptor::IsReservedName(absl::string_view name) const
```

AST · строки 2766–2773

```
2767 Цикл — for (int i = 0; i < reserved_name_count(); i++)
2768   Если (name == static_cast<absl::string_view>(reserved_name(i)))
2769     Возвращает true
2772 Возвращает false
```

<a id="sym-1882301"></a>

## google::protobuf::Descriptor::reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2777 · function

```
internal::DescriptorStringView google::protobuf::Descriptor::reserved_name(int index) const
```

AST · строки 2777–2780

```
2779 Возвращает *reserved_names_[index]
```

<a id="sym-1882302"></a>

## google::protobuf::EnumDescriptor::IsReservedNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2782 · function

```
bool google::protobuf::EnumDescriptor::IsReservedNumber(int number) const
```

AST · строки 2782–2784

```
2783 Возвращает FindReservedRangeContainingNumber(number) != nullptr
```

<a id="sym-1882303"></a>

## google::protobuf::EnumDescriptor::IsReservedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2786 · function

```
bool google::protobuf::EnumDescriptor::IsReservedName(absl::string_view name) const
```

AST · строки 2786–2793

```
2787 Цикл — for (int i = 0; i < reserved_name_count(); i++)
2788   Если (name == static_cast<absl::string_view>(reserved_name(i)))
2789     Возвращает true
2792 Возвращает false
```

<a id="sym-1882304"></a>

## google::protobuf::EnumDescriptor::reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2797 · function

```
internal::DescriptorStringView google::protobuf::EnumDescriptor::reserved_name(int index) const
```

AST · строки 2797–2800

```
2799 Возвращает *reserved_names_[index]
```

<a id="sym-1882305"></a>

## google::protobuf::FieldDescriptor::lowercase_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2802 · function

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::lowercase_name() const
```

Возвращает результат индексирования all_names_ значением lowercase_name_index_. Проверка допустимости индекса внутри оператора [] зависит от типа all_names_.

AST · строки 2802–2804

```
2803 Возвращает all_names_[lowercase_name_index_]
```

<a id="sym-1882306"></a>

## google::protobuf::FieldDescriptor::camelcase_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2806 · function

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::camelcase_name() const
```

Возвращает результат индексирования all_names_ значением camelcase_name_index_. Проверка допустимости индекса внутри оператора [] зависит от типа all_names_.

AST · строки 2806–2808

```
2807 Возвращает all_names_[camelcase_name_index_]
```

<a id="sym-1882307"></a>

## google::protobuf::FieldDescriptor::json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2810 · function

```
internal::DescriptorStringView google::protobuf::FieldDescriptor::json_name() const
```

Возвращает результат индексирования all_names_ значением json_name_index_. Проверка допустимости индекса внутри оператора [] зависит от типа all_names_.

AST · строки 2810–2812

```
2811 Возвращает all_names_[json_name_index_]
```

<a id="sym-1882308"></a>

## google::protobuf::FieldDescriptor::containing_oneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2814 · function

```
const OneofDescriptor * google::protobuf::FieldDescriptor::containing_oneof() const
```

AST · строки 2814–2821

```
2815 Если (is_oneof_)
2816   Объявляет — auto* res = scope_.containing_oneof;
2817   Вызывает PROTOBUF_ASSUME(res != nullptr)
2818   Возвращает res
2820 Возвращает nullptr
```

<a id="sym-1882309"></a>

## google::protobuf::FieldDescriptor::index_in_oneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2823 · function

```
int google::protobuf::FieldDescriptor::index_in_oneof() const
```

AST · строки 2823–2826

```
2824 Вызывает ABSL_DCHECK(is_oneof_)
2825 Возвращает static_cast<int>(this - scope_.containing_oneof->field(0))
```

<a id="sym-1882310"></a>

## google::protobuf::FieldDescriptor::extension_scope

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2828 · function

```
const Descriptor * google::protobuf::FieldDescriptor::extension_scope() const
```

AST · строки 2828–2831

```
2829 Вызывает ABSL_CHECK(is_extension_)
2830 Возвращает scope_.extension_scope
```

<a id="sym-1882311"></a>

## google::protobuf::FieldDescriptor::label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2833 · function

```
FieldDescriptor::Label google::protobuf::FieldDescriptor::label() const
```

AST · строки 2833–2835

```
2834 Возвращает static_cast<Label>(label_)
```

<a id="sym-1882312"></a>

## google::protobuf::FieldDescriptor::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2837 · function

```
FieldDescriptor::Type google::protobuf::FieldDescriptor::type() const
```

AST · строки 2837–2839

```
2838 Возвращает static_cast<Type>(type_)
```

<a id="sym-1882313"></a>

## google::protobuf::FieldDescriptor::is_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2841 · function

```
bool google::protobuf::FieldDescriptor::is_optional() const
```

AST · строки 2841–2843

```
2842 Возвращает label() == LABEL_OPTIONAL
```

<a id="sym-1882314"></a>

## google::protobuf::FieldDescriptor::is_repeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2845 · function

```
bool google::protobuf::FieldDescriptor::is_repeated() const
```

AST · строки 2845–2848

```
2846 Вызывает ABSL_DCHECK_EQ(is_repeated_, label() == LABEL_REPEATED)
2847 Возвращает is_repeated_
```

<a id="sym-1882315"></a>

## google::protobuf::FieldDescriptor::is_packable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2850 · function

```
bool google::protobuf::FieldDescriptor::is_packable() const
```

AST · строки 2850–2852

```
2851 Возвращает is_repeated() && IsTypePackable(type())
```

<a id="sym-1882316"></a>

## google::protobuf::FieldDescriptor::is_map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2854 · function

```
bool google::protobuf::FieldDescriptor::is_map() const
```

AST · строки 2854–2856

```
2855 Возвращает type() == TYPE_MESSAGE && is_map_message_type()
```

<a id="sym-1882317"></a>

## google::protobuf::FieldDescriptor::real_containing_oneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2858 · function

```
const OneofDescriptor * google::protobuf::FieldDescriptor::real_containing_oneof() const
```

AST · строки 2858–2866

```
2859 Если (in_real_oneof_)
2860   Объявляет — auto* res = containing_oneof();
2861   Вызывает PROTOBUF_ASSUME(res != nullptr)
2862   Вызывает ABSL_DCHECK(!res->is_synthetic())
2863   Возвращает res
2865 Возвращает nullptr
```

<a id="sym-1882318"></a>

## google::protobuf::FieldDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2870 · function

```
int google::protobuf::FieldDescriptor::index() const
```

AST · строки 2870–2878

```
2871 Если (!is_extension_)
2872   Возвращает static_cast<int>(this - containing_type()->fields_)
2873 Иначе
2873   Если (extension_scope() != nullptr)
2874     Возвращает static_cast<int>(this - extension_scope()->extensions_)
2875   Иначе
2876     Возвращает static_cast<int>(this - file_->extensions_)
```

<a id="sym-1882319"></a>

## google::protobuf::Descriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2880 · function

```
int google::protobuf::Descriptor::index() const
```

AST · строки 2880–2886

```
2881 Если (containing_type_ == nullptr)
2882   Возвращает static_cast<int>(this - file_->message_types_)
2883 Иначе
2884   Возвращает static_cast<int>(this - containing_type_->nested_types_)
```

<a id="sym-1882320"></a>

## google::protobuf::Descriptor::ExtensionRange::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2888 · function

```
int google::protobuf::Descriptor::ExtensionRange::index() const
```

Границы Ctags · строки 2888–2890

```
2889 Возвращает static_cast<int>(this - containing_type_->extension_ranges_)
```

<a id="sym-1882321"></a>

## google::protobuf::OneofDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2892 · function

```
const FileDescriptor * google::protobuf::OneofDescriptor::file() const
```

AST · строки 2892–2894

```
2893 Возвращает containing_type()->file()
```

<a id="sym-1882322"></a>

## google::protobuf::OneofDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2896 · function

```
int google::protobuf::OneofDescriptor::index() const
```

AST · строки 2896–2898

```
2897 Возвращает static_cast<int>(this - containing_type_->oneof_decls_)
```

<a id="sym-1882323"></a>

## google::protobuf::OneofDescriptor::is_synthetic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2900 · function

```
bool google::protobuf::OneofDescriptor::is_synthetic() const
```

AST · строки 2900–2902

```
2901 Возвращает field_count() == 1 && field(0)->proto3_optional_
```

<a id="sym-1882324"></a>

## google::protobuf::EnumDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2904 · function

```
int google::protobuf::EnumDescriptor::index() const
```

AST · строки 2904–2910

```
2905 Если (containing_type_ == nullptr)
2906   Возвращает static_cast<int>(this - file_->enum_types_)
2907 Иначе
2908   Возвращает static_cast<int>(this - containing_type_->enum_types_)
```

<a id="sym-1882325"></a>

## google::protobuf::EnumValueDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2912 · function

```
const FileDescriptor * google::protobuf::EnumValueDescriptor::file() const
```

AST · строки 2912–2914

```
2913 Возвращает type()->file()
```

<a id="sym-1882326"></a>

## google::protobuf::EnumValueDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2916 · function

```
int google::protobuf::EnumValueDescriptor::index() const
```

AST · строки 2916–2918

```
2917 Возвращает static_cast<int>(this - type_->values_)
```

<a id="sym-1882327"></a>

## google::protobuf::ServiceDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2920 · function

```
int google::protobuf::ServiceDescriptor::index() const
```

AST · строки 2920–2922

```
2921 Возвращает static_cast<int>(this - file_->services_)
```

<a id="sym-1882328"></a>

## google::protobuf::MethodDescriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2924 · function

```
const FileDescriptor * google::protobuf::MethodDescriptor::file() const
```

AST · строки 2924–2926

```
2925 Возвращает service()->file()
```

<a id="sym-1882329"></a>

## google::protobuf::MethodDescriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2928 · function

```
int google::protobuf::MethodDescriptor::index() const
```

AST · строки 2928–2930

```
2929 Возвращает static_cast<int>(this - service_->methods_)
```

<a id="sym-1882330"></a>

## google::protobuf::FieldDescriptor::type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2932 · function

```
absl::string_view google::protobuf::FieldDescriptor::type_name() const
```

AST · строки 2932–2934

```
2933 Возвращает kTypeToName[type()]
```

<a id="sym-1882331"></a>

## google::protobuf::FieldDescriptor::cpp_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2936 · function

```
FieldDescriptor::CppType google::protobuf::FieldDescriptor::cpp_type() const
```

AST · строки 2936–2938

```
2937 Возвращает kTypeToCppTypeMap[type()]
```

<a id="sym-1882332"></a>

## google::protobuf::FieldDescriptor::cpp_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2940 · function

```
absl::string_view google::protobuf::FieldDescriptor::cpp_type_name() const
```

AST · строки 2940–2942

```
2941 Возвращает kCppTypeToName[kTypeToCppTypeMap[type()]]
```

<a id="sym-1882333"></a>

## google::protobuf::FieldDescriptor::TypeToCppType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2944 · function

```
FieldDescriptor::CppType google::protobuf::FieldDescriptor::TypeToCppType(Type type)
```

Возвращает результат индексирования kTypeToCppTypeMap значением type. Проверка допустимости индекса внутри оператора [] зависит от типа kTypeToCppTypeMap.

AST · строки 2944–2946

```
2945 Возвращает kTypeToCppTypeMap[type]
```

<a id="sym-1882334"></a>

## google::protobuf::FieldDescriptor::TypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2948 · function

```
absl::string_view google::protobuf::FieldDescriptor::TypeName(Type type)
```

Возвращает результат индексирования kTypeToName значением type. Проверка допустимости индекса внутри оператора [] зависит от типа kTypeToName.

AST · строки 2948–2950

```
2949 Возвращает kTypeToName[type]
```

<a id="sym-1882335"></a>

## google::protobuf::FieldDescriptor::CppTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2952 · function

```
absl::string_view google::protobuf::FieldDescriptor::CppTypeName(CppType cpp_type)
```

Возвращает результат индексирования kCppTypeToName значением cpp_type. Проверка допустимости индекса внутри оператора [] зависит от типа kCppTypeToName.

AST · строки 2952–2954

```
2953 Возвращает kCppTypeToName[cpp_type]
```

<a id="sym-1882336"></a>

## google::protobuf::FieldDescriptor::IsTypePackable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2956 · function

```
bool google::protobuf::FieldDescriptor::IsTypePackable(Type field_type)
```

AST · строки 2956–2961

```
2957 Возвращает (field_type != FieldDescriptor::TYPE_STRING && field_type != FieldDescriptor::TYPE_GROUP && field_type != FieldDescriptor::TYPE_MESSAGE && field_type != FieldDescriptor::TYPE_BYTES)
```

<a id="sym-1882337"></a>

## google::protobuf::FileDescriptor::public_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2963 · function

```
const FileDescriptor * google::protobuf::FileDescriptor::public_dependency(int index) const
```

Возвращает результат dependency с аргументами public_dependencies_[index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2963–2966

```
2965 Возвращает dependency(public_dependencies_[index])
```

<a id="sym-1882338"></a>

## google::protobuf::FileDescriptor::weak_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2968 · function

```
const FileDescriptor * google::protobuf::FileDescriptor::weak_dependency(int index) const
```

Возвращает результат dependency с аргументами weak_dependencies_[index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2968–2970

```
2969 Возвращает dependency(weak_dependencies_[index])
```

<a id="sym-1882339"></a>

## google::protobuf::internal::DefaultValueStringAsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2974 · function

```
const std::string & google::protobuf::internal::DefaultValueStringAsString(const FieldDescriptor * field)
```

Границы Ctags · строки 2974–2977

```
2976 Возвращает *field->default_value_string_
```

<a id="sym-1882340"></a>

## google::protobuf::internal::NameOfEnumAsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2979 · function

```
const std::string & google::protobuf::internal::NameOfEnumAsString(const EnumValueDescriptor * descriptor)
```

Возвращает результат индексирования descriptor->all_names_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа descriptor->all_names_.

Границы Ctags · строки 2979–2982

```
2981 Возвращает descriptor->all_names_[0]
```

<a id="sym-1882341"></a>

## google::protobuf::internal::IsEnumFullySequential

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2984 · function

```
bool google::protobuf::internal::IsEnumFullySequential(const EnumDescriptor * enum_desc)
```

AST · строки 2984–2986

```
2985 Возвращает enum_desc->sequential_value_limit_ == enum_desc->value_count() - 1
```

<a id="sym-1882342"></a>

## google::protobuf::internal::FieldRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 2995 · function

```
FieldRangeImpl<T> google::protobuf::internal::FieldRange(const T * desc)
```

AST · строки 2995–2997

```
2996 Возвращает {desc}
```

<a id="sym-1882343"></a>

## google::protobuf::internal::FieldRangeImpl::Iterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3006 · function

```
value_type google::protobuf::internal::FieldRangeImpl::Iterator::operator *()
```

Возвращает результат descriptor->field с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3006–3006

```
3006 Возвращает descriptor->field(idx)
```

<a id="sym-1882344"></a>

## google::protobuf::internal::FieldRangeImpl::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3008 · function

```
bool google::protobuf::internal::FieldRangeImpl::operator ==(const Iterator & a,const Iterator & b)
```

AST · строки 3008–3011

```
3009 Вызывает ABSL_DCHECK(a.descriptor == b.descriptor)
3010 Возвращает a.idx == b.idx
```

<a id="sym-1882345"></a>

## google::protobuf::internal::FieldRangeImpl::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3012 · function

```
bool google::protobuf::internal::FieldRangeImpl::operator !=(const Iterator & a,const Iterator & b)
```

AST · строки 3012–3014

```
3013 Возвращает !(a == b)
```

<a id="sym-1882346"></a>

## google::protobuf::internal::FieldRangeImpl::Iterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3016 · function

```
Iterator & google::protobuf::internal::FieldRangeImpl::Iterator::operator ++()
```

Границы Ctags · строки 3016–3019

```
3017 Операция — idx++
3018 Возвращает *this
```

<a id="sym-1882347"></a>

## google::protobuf::internal::FieldRangeImpl::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3025 · function

```
Iterator google::protobuf::internal::FieldRangeImpl::begin() const
```

AST · строки 3025–3025

```
3025 Возвращает {0, descriptor}
```

<a id="sym-1882348"></a>

## google::protobuf::internal::FieldRangeImpl::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3026 · function

```
Iterator google::protobuf::internal::FieldRangeImpl::end() const
```

AST · строки 3026–3026

```
3026 Возвращает {descriptor->field_count(), descriptor}
```

<a id="sym-1882349"></a>

## google::protobuf::internal::ParseNoReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3036 · prototype

```
bool google::protobuf::internal::ParseNoReflection(absl::string_view from,google::protobuf::MessageLite & to)
```

Комментарий исходника

```
While building descriptors, we need to avoid using MergeFrom()/CopyFrom() to
be -fno-rtti friendly. Without RTTI, MergeFrom() and CopyFrom() will fallback
to the reflection based method, which requires the Descriptor. However, while
building the descriptors, this causes deadlock. We also must disable lazy
parsing because that uses reflection to verify consistency.
```

<a id="sym-1882350"></a>

## google::protobuf::internal::cpp::MaxMessageDeclarationNestingDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3045 · function

```
int google::protobuf::internal::cpp::MaxMessageDeclarationNestingDepth()
```

AST · строки 3045–3045

```
3045 Возвращает 32
```

<a id="sym-1882351"></a>

## google::protobuf::internal::cpp::HasPreservingUnknownEnumSemantics

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3049 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::cpp::HasPreservingUnknownEnumSemantics(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true if 'enum' semantics are such that unknown values are preserved
in the enum field itself, rather than going to the UnknownFieldSet.
```

<a id="sym-1882352"></a>

## google::protobuf::internal::cpp::GetFieldHasbitMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3073 · prototype

```
PROTOBUF_EXPORT HasbitMode google::protobuf::internal::cpp::GetFieldHasbitMode(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the "hasbit mode" of the field. Depending on the implementation, a
field can:
- have no hasbits in its internal object (kNoHasbit);
- have hasbits where hasbit == 1 indicates field presence and hasbit == 0
indicates an unset field (kTrueHasbit);
- have hasbits where hasbit == 1 indicates "field is possibly modified" and
hasbit == 0 indicates "field is definitely missing" (kHintHasbit).
```

<a id="sym-1882353"></a>

## google::protobuf::internal::cpp::HasHasbit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3078 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::cpp::HasHasbit(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true if there are hasbits for the field.
Note that this does not correlate with "hazzer"s, i.e., whether has_foo APIs
are emitted.
```

<a id="sym-1882354"></a>

## google::protobuf::internal::cpp::GetUtf8CheckMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3085 · prototype

```
PROTOBUF_EXPORT Utf8CheckMode google::protobuf::internal::cpp::GetUtf8CheckMode(const FieldDescriptor * field,bool is_lite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882355"></a>

## google::protobuf::internal::cpp::IsGroupLike

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3093 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::cpp::IsGroupLike(const FieldDescriptor & field)
```

Комментарий исходника

```
Returns true if the field is a "group-like field" consistent with a proto2
group:
- Message encoding is DELIMITED (synonymous with type TYPE_GROUP)
- Field name is exactly the message name lowercased
- Message is defined within the same scope as the field
```

<a id="sym-1882356"></a>

## google::protobuf::internal::cpp::IsLazilyInitializedFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3098 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::cpp::IsLazilyInitializedFile(absl::string_view filename)
```

Комментарий исходника

```
Returns whether or not this file is lazily initialized rather than
pre-main via static initialization.  This has to be done for our bootstrapped
protos to avoid linker bloat in lite runtimes.
```

<a id="sym-1882357"></a>

## google::protobuf::internal::cpp::IsTrackingEnabledVar

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3103 · function

```
PROTOBUF_EXPORT bool & google::protobuf::internal::cpp::IsTrackingEnabledVar()
```

Границы Ctags с фрагментами · строки 3103–3106

```
3104 Объявляет — static PROTOBUF_THREAD_LOCAL bool is_tracking_enabled = true;
3105 Возвращает is_tracking_enabled
```

<a id="sym-1882358"></a>

## google::protobuf::internal::cpp::IsTrackingEnabled

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3107 · function

```
PROTOBUF_EXPORT bool google::protobuf::internal::cpp::IsTrackingEnabled()
```

AST · строки 3107–3109

```
3108 Возвращает ABSL_PREDICT_TRUE(IsTrackingEnabledVar())
```

<a id="sym-1882359"></a>

## google::protobuf::internal::cpp::VisitDescriptorsInFileOrder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3112 · function

```
decltype(f (desc)) google::protobuf::internal::cpp::VisitDescriptorsInFileOrder(const Descriptor * desc,F & f)
```

AST · строки 3112–3121

```
3114 Цикл — for (int i = 0; i < desc->nested_type_count(); i++)
3115   Если (auto res = VisitDescriptorsInFileOrder(desc->nested_type(i), f))
3116     Возвращает res
3119 Если (auto res = f(desc))
3119   Возвращает res
3120 Возвращает {}
```

<a id="sym-1882360"></a>

## google::protobuf::internal::cpp::VisitDescriptorsInFileOrder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3129 · function

```
decltype(f (file->message_type (0))) google::protobuf::internal::cpp::VisitDescriptorsInFileOrder(const FileDescriptor * file,F f)
```

AST · строки 3129–3137

```
3131 Цикл — for (int i = 0; i < file->message_type_count(); i++)
3132   Если (auto res = VisitDescriptorsInFileOrder(file->message_type(i), f))
3133     Возвращает res
3136 Возвращает {}
```

<a id="sym-1882361"></a>

## google::protobuf::internal::cpp::IsStringFieldWithPrivatizedAccessors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 3145 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::cpp::IsStringFieldWithPrivatizedAccessors(const FieldDescriptor & field)
```

Комментарий исходника

```
Whether the given string field should have the accessors be privatized due
to it being an unsupported type. If this returns true, cpp_string_type()
returns kString for the storage, the C++ Generator will not generate
public accessors for the type, but the field will sill be accessible via
reflection.
```

<a id="sym-1882362"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 44 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1882363"></a>

## google::protobuf::internal::InitializeFileDescriptorDefaultInstancesSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 282 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InitializeFileDescriptorDefaultInstancesSlow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882364"></a>

## google::protobuf::ExtensionRangeOptions_VerificationState_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 300 · function

```
bool google::protobuf::ExtensionRangeOptions_VerificationState_IsValid(int value)
```

AST · строки 300–302

```
301 Возвращает 0 <= value && value <= 1
```

<a id="sym-1882365"></a>

## google::protobuf::ExtensionRangeOptions_VerificationState_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 304 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_VerificationState_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882366"></a>

## google::protobuf::ExtensionRangeOptions_VerificationState_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 306 · function

```
const std::string & google::protobuf::ExtensionRangeOptions_VerificationState_Name(T value)
```

Границы Ctags · строки 306–311

```
307 Операция — static_assert(std::is_same<T, ExtensionRangeOptions_VerificationState>::value || std::is_integral<T>::value, "Incorrect type passed to VerificationState_Name().");
310 Возвращает ExtensionRangeOptions_VerificationState_Name(static_cast<ExtensionRangeOptions_VerificationState>(value))
```

<a id="sym-1882367"></a>

## google::protobuf::ExtensionRangeOptions_VerificationState_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 313 · function

```
const std::string & google::protobuf::ExtensionRangeOptions_VerificationState_Name(ExtensionRangeOptions_VerificationState value)
```

Границы Ctags · строки 313–316

```
314 Возвращает ::google::protobuf::internal::NameOfDenseEnum<ExtensionRangeOptions_VerificationState_descriptor, 0, 1>( static_cast<int>(value))
```

<a id="sym-1882368"></a>

## google::protobuf::ExtensionRangeOptions_VerificationState_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 317 · function

```
bool google::protobuf::ExtensionRangeOptions_VerificationState_Parse(absl::string_view name,ExtensionRangeOptions_VerificationState * PROTOBUF_NONNULL value)
```

AST · строки 317–321

```
319 Возвращает ::google::protobuf::internal::ParseNamedEnum<ExtensionRangeOptions_VerificationState>(ExtensionRangeOptions_VerificationState_descriptor(), name, value)
```

<a id="sym-1882369"></a>

## google::protobuf::FieldDescriptorProto_Type_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 348 · function

```
bool google::protobuf::FieldDescriptorProto_Type_IsValid(int value)
```

AST · строки 348–350

```
349 Возвращает 1 <= value && value <= 18
```

<a id="sym-1882370"></a>

## google::protobuf::FieldDescriptorProto_Type_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 352 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto_Type_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882371"></a>

## google::protobuf::FieldDescriptorProto_Type_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 354 · function

```
const std::string & google::protobuf::FieldDescriptorProto_Type_Name(T value)
```

Границы Ctags · строки 354–359

```
355 Операция — static_assert(std::is_same<T, FieldDescriptorProto_Type>::value || std::is_integral<T>::value, "Incorrect type passed to Type_Name().");
358 Возвращает FieldDescriptorProto_Type_Name(static_cast<FieldDescriptorProto_Type>(value))
```

<a id="sym-1882372"></a>

## google::protobuf::FieldDescriptorProto_Type_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 361 · function

```
const std::string & google::protobuf::FieldDescriptorProto_Type_Name(FieldDescriptorProto_Type value)
```

Границы Ctags · строки 361–364

```
362 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FieldDescriptorProto_Type_descriptor, 1, 18>( static_cast<int>(value))
```

<a id="sym-1882373"></a>

## google::protobuf::FieldDescriptorProto_Type_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 365 · function

```
bool google::protobuf::FieldDescriptorProto_Type_Parse(absl::string_view name,FieldDescriptorProto_Type * PROTOBUF_NONNULL value)
```

AST · строки 365–369

```
367 Возвращает ::google::protobuf::internal::ParseNamedEnum<FieldDescriptorProto_Type>(FieldDescriptorProto_Type_descriptor(), name, value)
```

<a id="sym-1882374"></a>

## google::protobuf::FieldDescriptorProto_Label_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 381 · function

```
bool google::protobuf::FieldDescriptorProto_Label_IsValid(int value)
```

AST · строки 381–383

```
382 Возвращает 1 <= value && value <= 3
```

<a id="sym-1882375"></a>

## google::protobuf::FieldDescriptorProto_Label_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 385 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FieldDescriptorProto_Label_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882376"></a>

## google::protobuf::FieldDescriptorProto_Label_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 387 · function

```
const std::string & google::protobuf::FieldDescriptorProto_Label_Name(T value)
```

Границы Ctags · строки 387–392

```
388 Операция — static_assert(std::is_same<T, FieldDescriptorProto_Label>::value || std::is_integral<T>::value, "Incorrect type passed to Label_Name().");
391 Возвращает FieldDescriptorProto_Label_Name(static_cast<FieldDescriptorProto_Label>(value))
```

<a id="sym-1882377"></a>

## google::protobuf::FieldDescriptorProto_Label_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 394 · function

```
const std::string & google::protobuf::FieldDescriptorProto_Label_Name(FieldDescriptorProto_Label value)
```

Границы Ctags · строки 394–397

```
395 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FieldDescriptorProto_Label_descriptor, 1, 3>( static_cast<int>(value))
```

<a id="sym-1882378"></a>

## google::protobuf::FieldDescriptorProto_Label_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 398 · function

```
bool google::protobuf::FieldDescriptorProto_Label_Parse(absl::string_view name,FieldDescriptorProto_Label * PROTOBUF_NONNULL value)
```

AST · строки 398–402

```
400 Возвращает ::google::protobuf::internal::ParseNamedEnum<FieldDescriptorProto_Label>(FieldDescriptorProto_Label_descriptor(), name, value)
```

<a id="sym-1882379"></a>

## google::protobuf::FileOptions_OptimizeMode_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 414 · function

```
bool google::protobuf::FileOptions_OptimizeMode_IsValid(int value)
```

AST · строки 414–416

```
415 Возвращает 1 <= value && value <= 3
```

<a id="sym-1882380"></a>

## google::protobuf::FileOptions_OptimizeMode_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 418 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FileOptions_OptimizeMode_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882381"></a>

## google::protobuf::FileOptions_OptimizeMode_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 420 · function

```
const std::string & google::protobuf::FileOptions_OptimizeMode_Name(T value)
```

Границы Ctags · строки 420–425

```
421 Операция — static_assert(std::is_same<T, FileOptions_OptimizeMode>::value || std::is_integral<T>::value, "Incorrect type passed to OptimizeMode_Name().");
424 Возвращает FileOptions_OptimizeMode_Name(static_cast<FileOptions_OptimizeMode>(value))
```

<a id="sym-1882382"></a>

## google::protobuf::FileOptions_OptimizeMode_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 427 · function

```
const std::string & google::protobuf::FileOptions_OptimizeMode_Name(FileOptions_OptimizeMode value)
```

Границы Ctags · строки 427–430

```
428 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FileOptions_OptimizeMode_descriptor, 1, 3>( static_cast<int>(value))
```

<a id="sym-1882383"></a>

## google::protobuf::FileOptions_OptimizeMode_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 431 · function

```
bool google::protobuf::FileOptions_OptimizeMode_Parse(absl::string_view name,FileOptions_OptimizeMode * PROTOBUF_NONNULL value)
```

AST · строки 431–435

```
433 Возвращает ::google::protobuf::internal::ParseNamedEnum<FileOptions_OptimizeMode>(FileOptions_OptimizeMode_descriptor(), name, value)
```

<a id="sym-1882384"></a>

## google::protobuf::FieldOptions_CType_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 447 · function

```
bool google::protobuf::FieldOptions_CType_IsValid(int value)
```

AST · строки 447–449

```
448 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882385"></a>

## google::protobuf::FieldOptions_CType_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 451 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_CType_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882386"></a>

## google::protobuf::FieldOptions_CType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 453 · function

```
const std::string & google::protobuf::FieldOptions_CType_Name(T value)
```

Границы Ctags · строки 453–458

```
454 Операция — static_assert(std::is_same<T, FieldOptions_CType>::value || std::is_integral<T>::value, "Incorrect type passed to CType_Name().");
457 Возвращает FieldOptions_CType_Name(static_cast<FieldOptions_CType>(value))
```

<a id="sym-1882387"></a>

## google::protobuf::FieldOptions_CType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 460 · function

```
const std::string & google::protobuf::FieldOptions_CType_Name(FieldOptions_CType value)
```

Границы Ctags · строки 460–463

```
461 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FieldOptions_CType_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882388"></a>

## google::protobuf::FieldOptions_CType_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 464 · function

```
bool google::protobuf::FieldOptions_CType_Parse(absl::string_view name,FieldOptions_CType * PROTOBUF_NONNULL value)
```

AST · строки 464–468

```
466 Возвращает ::google::protobuf::internal::ParseNamedEnum<FieldOptions_CType>(FieldOptions_CType_descriptor(), name, value)
```

<a id="sym-1882389"></a>

## google::protobuf::FieldOptions_JSType_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 480 · function

```
bool google::protobuf::FieldOptions_JSType_IsValid(int value)
```

AST · строки 480–482

```
481 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882390"></a>

## google::protobuf::FieldOptions_JSType_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 484 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_JSType_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882391"></a>

## google::protobuf::FieldOptions_JSType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 486 · function

```
const std::string & google::protobuf::FieldOptions_JSType_Name(T value)
```

Границы Ctags · строки 486–491

```
487 Операция — static_assert(std::is_same<T, FieldOptions_JSType>::value || std::is_integral<T>::value, "Incorrect type passed to JSType_Name().");
490 Возвращает FieldOptions_JSType_Name(static_cast<FieldOptions_JSType>(value))
```

<a id="sym-1882392"></a>

## google::protobuf::FieldOptions_JSType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 493 · function

```
const std::string & google::protobuf::FieldOptions_JSType_Name(FieldOptions_JSType value)
```

Границы Ctags · строки 493–496

```
494 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FieldOptions_JSType_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882393"></a>

## google::protobuf::FieldOptions_JSType_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 497 · function

```
bool google::protobuf::FieldOptions_JSType_Parse(absl::string_view name,FieldOptions_JSType * PROTOBUF_NONNULL value)
```

AST · строки 497–501

```
499 Возвращает ::google::protobuf::internal::ParseNamedEnum<FieldOptions_JSType>(FieldOptions_JSType_descriptor(), name, value)
```

<a id="sym-1882394"></a>

## google::protobuf::FieldOptions_OptionRetention_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 513 · function

```
bool google::protobuf::FieldOptions_OptionRetention_IsValid(int value)
```

AST · строки 513–515

```
514 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882395"></a>

## google::protobuf::FieldOptions_OptionRetention_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 517 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_OptionRetention_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882396"></a>

## google::protobuf::FieldOptions_OptionRetention_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 519 · function

```
const std::string & google::protobuf::FieldOptions_OptionRetention_Name(T value)
```

Границы Ctags · строки 519–524

```
520 Операция — static_assert(std::is_same<T, FieldOptions_OptionRetention>::value || std::is_integral<T>::value, "Incorrect type passed to OptionRetention_Name().");
523 Возвращает FieldOptions_OptionRetention_Name(static_cast<FieldOptions_OptionRetention>(value))
```

<a id="sym-1882397"></a>

## google::protobuf::FieldOptions_OptionRetention_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 526 · function

```
const std::string & google::protobuf::FieldOptions_OptionRetention_Name(FieldOptions_OptionRetention value)
```

Границы Ctags · строки 526–529

```
527 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FieldOptions_OptionRetention_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882398"></a>

## google::protobuf::FieldOptions_OptionRetention_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 530 · function

```
bool google::protobuf::FieldOptions_OptionRetention_Parse(absl::string_view name,FieldOptions_OptionRetention * PROTOBUF_NONNULL value)
```

AST · строки 530–534

```
532 Возвращает ::google::protobuf::internal::ParseNamedEnum<FieldOptions_OptionRetention>(FieldOptions_OptionRetention_descriptor(), name, value)
```

<a id="sym-1882399"></a>

## google::protobuf::FieldOptions_OptionTargetType_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 553 · function

```
bool google::protobuf::FieldOptions_OptionTargetType_IsValid(int value)
```

AST · строки 553–555

```
554 Возвращает 0 <= value && value <= 9
```

<a id="sym-1882400"></a>

## google::protobuf::FieldOptions_OptionTargetType_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 557 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_OptionTargetType_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882401"></a>

## google::protobuf::FieldOptions_OptionTargetType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 559 · function

```
const std::string & google::protobuf::FieldOptions_OptionTargetType_Name(T value)
```

Границы Ctags · строки 559–564

```
560 Операция — static_assert(std::is_same<T, FieldOptions_OptionTargetType>::value || std::is_integral<T>::value, "Incorrect type passed to OptionTargetType_Name().");
563 Возвращает FieldOptions_OptionTargetType_Name(static_cast<FieldOptions_OptionTargetType>(value))
```

<a id="sym-1882402"></a>

## google::protobuf::FieldOptions_OptionTargetType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 566 · function

```
const std::string & google::protobuf::FieldOptions_OptionTargetType_Name(FieldOptions_OptionTargetType value)
```

Границы Ctags · строки 566–569

```
567 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FieldOptions_OptionTargetType_descriptor, 0, 9>( static_cast<int>(value))
```

<a id="sym-1882403"></a>

## google::protobuf::FieldOptions_OptionTargetType_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 570 · function

```
bool google::protobuf::FieldOptions_OptionTargetType_Parse(absl::string_view name,FieldOptions_OptionTargetType * PROTOBUF_NONNULL value)
```

AST · строки 570–574

```
572 Возвращает ::google::protobuf::internal::ParseNamedEnum<FieldOptions_OptionTargetType>(FieldOptions_OptionTargetType_descriptor(), name, value)
```

<a id="sym-1882404"></a>

## google::protobuf::MethodOptions_IdempotencyLevel_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 586 · function

```
bool google::protobuf::MethodOptions_IdempotencyLevel_IsValid(int value)
```

AST · строки 586–588

```
587 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882405"></a>

## google::protobuf::MethodOptions_IdempotencyLevel_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 590 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::MethodOptions_IdempotencyLevel_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882406"></a>

## google::protobuf::MethodOptions_IdempotencyLevel_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 592 · function

```
const std::string & google::protobuf::MethodOptions_IdempotencyLevel_Name(T value)
```

Границы Ctags · строки 592–597

```
593 Операция — static_assert(std::is_same<T, MethodOptions_IdempotencyLevel>::value || std::is_integral<T>::value, "Incorrect type passed to IdempotencyLevel_Name().");
596 Возвращает MethodOptions_IdempotencyLevel_Name(static_cast<MethodOptions_IdempotencyLevel>(value))
```

<a id="sym-1882407"></a>

## google::protobuf::MethodOptions_IdempotencyLevel_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 599 · function

```
const std::string & google::protobuf::MethodOptions_IdempotencyLevel_Name(MethodOptions_IdempotencyLevel value)
```

Границы Ctags · строки 599–602

```
600 Возвращает ::google::protobuf::internal::NameOfDenseEnum<MethodOptions_IdempotencyLevel_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882408"></a>

## google::protobuf::MethodOptions_IdempotencyLevel_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 603 · function

```
bool google::protobuf::MethodOptions_IdempotencyLevel_Parse(absl::string_view name,MethodOptions_IdempotencyLevel * PROTOBUF_NONNULL value)
```

AST · строки 603–607

```
605 Возвращает ::google::protobuf::internal::ParseNamedEnum<MethodOptions_IdempotencyLevel>(MethodOptions_IdempotencyLevel_descriptor(), name, value)
```

<a id="sym-1882409"></a>

## google::protobuf::FeatureSet_FieldPresence_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 620 · function

```
bool google::protobuf::FeatureSet_FieldPresence_IsValid(int value)
```

AST · строки 620–622

```
621 Возвращает 0 <= value && value <= 3
```

<a id="sym-1882410"></a>

## google::protobuf::FeatureSet_FieldPresence_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 624 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet_FieldPresence_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882411"></a>

## google::protobuf::FeatureSet_FieldPresence_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 626 · function

```
const std::string & google::protobuf::FeatureSet_FieldPresence_Name(T value)
```

Границы Ctags · строки 626–631

```
627 Операция — static_assert(std::is_same<T, FeatureSet_FieldPresence>::value || std::is_integral<T>::value, "Incorrect type passed to FieldPresence_Name().");
630 Возвращает FeatureSet_FieldPresence_Name(static_cast<FeatureSet_FieldPresence>(value))
```

<a id="sym-1882412"></a>

## google::protobuf::FeatureSet_FieldPresence_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 633 · function

```
const std::string & google::protobuf::FeatureSet_FieldPresence_Name(FeatureSet_FieldPresence value)
```

Границы Ctags · строки 633–636

```
634 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FeatureSet_FieldPresence_descriptor, 0, 3>( static_cast<int>(value))
```

<a id="sym-1882413"></a>

## google::protobuf::FeatureSet_FieldPresence_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 637 · function

```
bool google::protobuf::FeatureSet_FieldPresence_Parse(absl::string_view name,FeatureSet_FieldPresence * PROTOBUF_NONNULL value)
```

AST · строки 637–641

```
639 Возвращает ::google::protobuf::internal::ParseNamedEnum<FeatureSet_FieldPresence>(FeatureSet_FieldPresence_descriptor(), name, value)
```

<a id="sym-1882414"></a>

## google::protobuf::FeatureSet_EnumType_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 653 · function

```
bool google::protobuf::FeatureSet_EnumType_IsValid(int value)
```

AST · строки 653–655

```
654 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882415"></a>

## google::protobuf::FeatureSet_EnumType_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 657 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet_EnumType_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882416"></a>

## google::protobuf::FeatureSet_EnumType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 659 · function

```
const std::string & google::protobuf::FeatureSet_EnumType_Name(T value)
```

Границы Ctags · строки 659–664

```
660 Операция — static_assert(std::is_same<T, FeatureSet_EnumType>::value || std::is_integral<T>::value, "Incorrect type passed to EnumType_Name().");
663 Возвращает FeatureSet_EnumType_Name(static_cast<FeatureSet_EnumType>(value))
```

<a id="sym-1882417"></a>

## google::protobuf::FeatureSet_EnumType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 666 · function

```
const std::string & google::protobuf::FeatureSet_EnumType_Name(FeatureSet_EnumType value)
```

Границы Ctags · строки 666–669

```
667 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FeatureSet_EnumType_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882418"></a>

## google::protobuf::FeatureSet_EnumType_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 670 · function

```
bool google::protobuf::FeatureSet_EnumType_Parse(absl::string_view name,FeatureSet_EnumType * PROTOBUF_NONNULL value)
```

AST · строки 670–674

```
672 Возвращает ::google::protobuf::internal::ParseNamedEnum<FeatureSet_EnumType>(FeatureSet_EnumType_descriptor(), name, value)
```

<a id="sym-1882419"></a>

## google::protobuf::FeatureSet_RepeatedFieldEncoding_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 686 · function

```
bool google::protobuf::FeatureSet_RepeatedFieldEncoding_IsValid(int value)
```

AST · строки 686–688

```
687 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882420"></a>

## google::protobuf::FeatureSet_RepeatedFieldEncoding_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 690 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet_RepeatedFieldEncoding_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882421"></a>

## google::protobuf::FeatureSet_RepeatedFieldEncoding_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 692 · function

```
const std::string & google::protobuf::FeatureSet_RepeatedFieldEncoding_Name(T value)
```

Границы Ctags · строки 692–697

```
693 Операция — static_assert(std::is_same<T, FeatureSet_RepeatedFieldEncoding>::value || std::is_integral<T>::value, "Incorrect type passed to RepeatedFieldEncoding_Name().");
696 Возвращает FeatureSet_RepeatedFieldEncoding_Name(static_cast<FeatureSet_RepeatedFieldEncoding>(value))
```

<a id="sym-1882422"></a>

## google::protobuf::FeatureSet_RepeatedFieldEncoding_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 699 · function

```
const std::string & google::protobuf::FeatureSet_RepeatedFieldEncoding_Name(FeatureSet_RepeatedFieldEncoding value)
```

Границы Ctags · строки 699–702

```
700 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FeatureSet_RepeatedFieldEncoding_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882423"></a>

## google::protobuf::FeatureSet_RepeatedFieldEncoding_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 703 · function

```
bool google::protobuf::FeatureSet_RepeatedFieldEncoding_Parse(absl::string_view name,FeatureSet_RepeatedFieldEncoding * PROTOBUF_NONNULL value)
```

AST · строки 703–707

```
705 Возвращает ::google::protobuf::internal::ParseNamedEnum<FeatureSet_RepeatedFieldEncoding>(FeatureSet_RepeatedFieldEncoding_descriptor(), name, value)
```

<a id="sym-1882424"></a>

## google::protobuf::FeatureSet_Utf8Validation_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 719 · function

```
bool google::protobuf::FeatureSet_Utf8Validation_IsValid(int value)
```

AST · строки 719–721

```
720 Возвращает 0 <= value && value <= 3 && ((13u >> value) & 1) != 0
```

<a id="sym-1882425"></a>

## google::protobuf::FeatureSet_Utf8Validation_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 723 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet_Utf8Validation_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882426"></a>

## google::protobuf::FeatureSet_Utf8Validation_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 725 · function

```
const std::string & google::protobuf::FeatureSet_Utf8Validation_Name(T value)
```

Границы Ctags · строки 725–730

```
726 Операция — static_assert(std::is_same<T, FeatureSet_Utf8Validation>::value || std::is_integral<T>::value, "Incorrect type passed to Utf8Validation_Name().");
729 Возвращает FeatureSet_Utf8Validation_Name(static_cast<FeatureSet_Utf8Validation>(value))
```

<a id="sym-1882427"></a>

## google::protobuf::FeatureSet_Utf8Validation_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 732 · function

```
const std::string & google::protobuf::FeatureSet_Utf8Validation_Name(FeatureSet_Utf8Validation value)
```

Границы Ctags · строки 732–735

```
733 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FeatureSet_Utf8Validation_descriptor, 0, 3>( static_cast<int>(value))
```

<a id="sym-1882428"></a>

## google::protobuf::FeatureSet_Utf8Validation_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 736 · function

```
bool google::protobuf::FeatureSet_Utf8Validation_Parse(absl::string_view name,FeatureSet_Utf8Validation * PROTOBUF_NONNULL value)
```

AST · строки 736–740

```
738 Возвращает ::google::protobuf::internal::ParseNamedEnum<FeatureSet_Utf8Validation>(FeatureSet_Utf8Validation_descriptor(), name, value)
```

<a id="sym-1882429"></a>

## google::protobuf::FeatureSet_MessageEncoding_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 752 · function

```
bool google::protobuf::FeatureSet_MessageEncoding_IsValid(int value)
```

AST · строки 752–754

```
753 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882430"></a>

## google::protobuf::FeatureSet_MessageEncoding_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 756 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet_MessageEncoding_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882431"></a>

## google::protobuf::FeatureSet_MessageEncoding_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 758 · function

```
const std::string & google::protobuf::FeatureSet_MessageEncoding_Name(T value)
```

Границы Ctags · строки 758–763

```
759 Операция — static_assert(std::is_same<T, FeatureSet_MessageEncoding>::value || std::is_integral<T>::value, "Incorrect type passed to MessageEncoding_Name().");
762 Возвращает FeatureSet_MessageEncoding_Name(static_cast<FeatureSet_MessageEncoding>(value))
```

<a id="sym-1882432"></a>

## google::protobuf::FeatureSet_MessageEncoding_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 765 · function

```
const std::string & google::protobuf::FeatureSet_MessageEncoding_Name(FeatureSet_MessageEncoding value)
```

Границы Ctags · строки 765–768

```
766 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FeatureSet_MessageEncoding_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882433"></a>

## google::protobuf::FeatureSet_MessageEncoding_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 769 · function

```
bool google::protobuf::FeatureSet_MessageEncoding_Parse(absl::string_view name,FeatureSet_MessageEncoding * PROTOBUF_NONNULL value)
```

AST · строки 769–773

```
771 Возвращает ::google::protobuf::internal::ParseNamedEnum<FeatureSet_MessageEncoding>(FeatureSet_MessageEncoding_descriptor(), name, value)
```

<a id="sym-1882434"></a>

## google::protobuf::FeatureSet_JsonFormat_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 785 · function

```
bool google::protobuf::FeatureSet_JsonFormat_IsValid(int value)
```

AST · строки 785–787

```
786 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882435"></a>

## google::protobuf::FeatureSet_JsonFormat_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 789 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet_JsonFormat_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882436"></a>

## google::protobuf::FeatureSet_JsonFormat_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 791 · function

```
const std::string & google::protobuf::FeatureSet_JsonFormat_Name(T value)
```

Границы Ctags · строки 791–796

```
792 Операция — static_assert(std::is_same<T, FeatureSet_JsonFormat>::value || std::is_integral<T>::value, "Incorrect type passed to JsonFormat_Name().");
795 Возвращает FeatureSet_JsonFormat_Name(static_cast<FeatureSet_JsonFormat>(value))
```

<a id="sym-1882437"></a>

## google::protobuf::FeatureSet_JsonFormat_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 798 · function

```
const std::string & google::protobuf::FeatureSet_JsonFormat_Name(FeatureSet_JsonFormat value)
```

Границы Ctags · строки 798–801

```
799 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FeatureSet_JsonFormat_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882438"></a>

## google::protobuf::FeatureSet_JsonFormat_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 802 · function

```
bool google::protobuf::FeatureSet_JsonFormat_Parse(absl::string_view name,FeatureSet_JsonFormat * PROTOBUF_NONNULL value)
```

AST · строки 802–806

```
804 Возвращает ::google::protobuf::internal::ParseNamedEnum<FeatureSet_JsonFormat>(FeatureSet_JsonFormat_descriptor(), name, value)
```

<a id="sym-1882439"></a>

## google::protobuf::FeatureSet_EnforceNamingStyle_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 818 · function

```
bool google::protobuf::FeatureSet_EnforceNamingStyle_IsValid(int value)
```

AST · строки 818–820

```
819 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882440"></a>

## google::protobuf::FeatureSet_EnforceNamingStyle_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 822 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet_EnforceNamingStyle_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882441"></a>

## google::protobuf::FeatureSet_EnforceNamingStyle_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 824 · function

```
const std::string & google::protobuf::FeatureSet_EnforceNamingStyle_Name(T value)
```

Границы Ctags · строки 824–829

```
825 Операция — static_assert(std::is_same<T, FeatureSet_EnforceNamingStyle>::value || std::is_integral<T>::value, "Incorrect type passed to EnforceNamingStyle_Name().");
828 Возвращает FeatureSet_EnforceNamingStyle_Name(static_cast<FeatureSet_EnforceNamingStyle>(value))
```

<a id="sym-1882442"></a>

## google::protobuf::FeatureSet_EnforceNamingStyle_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 831 · function

```
const std::string & google::protobuf::FeatureSet_EnforceNamingStyle_Name(FeatureSet_EnforceNamingStyle value)
```

Границы Ctags · строки 831–834

```
832 Возвращает ::google::protobuf::internal::NameOfDenseEnum<FeatureSet_EnforceNamingStyle_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882443"></a>

## google::protobuf::FeatureSet_EnforceNamingStyle_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 835 · function

```
bool google::protobuf::FeatureSet_EnforceNamingStyle_Parse(absl::string_view name,FeatureSet_EnforceNamingStyle * PROTOBUF_NONNULL value)
```

AST · строки 835–839

```
837 Возвращает ::google::protobuf::internal::ParseNamedEnum<FeatureSet_EnforceNamingStyle>(FeatureSet_EnforceNamingStyle_descriptor(), name, value)
```

<a id="sym-1882444"></a>

## google::protobuf::GeneratedCodeInfo_Annotation_Semantic_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 851 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation_Semantic_IsValid(int value)
```

AST · строки 851–853

```
852 Возвращает 0 <= value && value <= 2
```

<a id="sym-1882445"></a>

## google::protobuf::GeneratedCodeInfo_Annotation_Semantic_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 855 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation_Semantic_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882446"></a>

## google::protobuf::GeneratedCodeInfo_Annotation_Semantic_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 857 · function

```
const std::string & google::protobuf::GeneratedCodeInfo_Annotation_Semantic_Name(T value)
```

Границы Ctags · строки 857–862

```
858 Операция — static_assert(std::is_same<T, GeneratedCodeInfo_Annotation_Semantic>::value || std::is_integral<T>::value, "Incorrect type passed to Semantic_Name().");
861 Возвращает GeneratedCodeInfo_Annotation_Semantic_Name(static_cast<GeneratedCodeInfo_Annotation_Semantic>(value))
```

<a id="sym-1882447"></a>

## google::protobuf::GeneratedCodeInfo_Annotation_Semantic_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 864 · function

```
const std::string & google::protobuf::GeneratedCodeInfo_Annotation_Semantic_Name(GeneratedCodeInfo_Annotation_Semantic value)
```

Границы Ctags · строки 864–867

```
865 Возвращает ::google::protobuf::internal::NameOfDenseEnum<GeneratedCodeInfo_Annotation_Semantic_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1882448"></a>

## google::protobuf::GeneratedCodeInfo_Annotation_Semantic_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 868 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation_Semantic_Parse(absl::string_view name,GeneratedCodeInfo_Annotation_Semantic * PROTOBUF_NONNULL value)
```

AST · строки 868–872

```
870 Возвращает ::google::protobuf::internal::ParseNamedEnum<GeneratedCodeInfo_Annotation_Semantic>(GeneratedCodeInfo_Annotation_Semantic_descriptor(), name, value)
```

<a id="sym-1882449"></a>

## google::protobuf::Edition_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 893 · function

```
bool google::protobuf::Edition_IsValid(int value)
```

AST · строки 893–895

```
894 Возвращает ::google::protobuf::internal::ValidateEnum(value, Edition_internal_data_)
```

<a id="sym-1882450"></a>

## google::protobuf::Edition_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 896 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::Edition_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882451"></a>

## google::protobuf::Edition_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 898 · function

```
const std::string & google::protobuf::Edition_Name(T value)
```

Границы Ctags · строки 898–903

```
899 Операция — static_assert(std::is_same<T, Edition>::value || std::is_integral<T>::value, "Incorrect type passed to Edition_Name().");
902 Возвращает ::google::protobuf::internal::NameOfEnum(Edition_descriptor(), value)
```

<a id="sym-1882452"></a>

## google::protobuf::Edition_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 904 · function

```
bool google::protobuf::Edition_Parse(absl::string_view name,Edition * PROTOBUF_NONNULL value)
```

AST · строки 904–908

```
906 Возвращает ::google::protobuf::internal::ParseNamedEnum<Edition>(Edition_descriptor(), name, value)
```

<a id="sym-1882453"></a>

## google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 918 · function

```
google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart()
```

AST · строки 918–918

```
918 Инициализирует — : UninterpretedOption_NamePart(nullptr)
918 Пустое тело функции.
```

<a id="sym-1882454"></a>

## google::protobuf::UninterpretedOption_NamePart::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 922 · function

```
void google::protobuf::UninterpretedOption_NamePart::operator delete(UninterpretedOption_NamePart * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 922–925

```
923 Вызывает SharedDtor(*msg)
924 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(UninterpretedOption_NamePart))
```

<a id="sym-1882455"></a>

## google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 929 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882456"></a>

## google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 931 · function

```
google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart(const UninterpretedOption_NamePart & from)
```

AST · строки 931–931

```
931 Инициализирует — : UninterpretedOption_NamePart(nullptr, from)
931 Пустое тело функции.
```

<a id="sym-1882457"></a>

## google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 932 · function

```
google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart(UninterpretedOption_NamePart && from)
```

AST · строки 932–933

```
933 Инициализирует — : UninterpretedOption_NamePart(nullptr, std::move(from))
933 Пустое тело функции.
```

<a id="sym-1882458"></a>

## google::protobuf::UninterpretedOption_NamePart::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 934 · function

```
UninterpretedOption_NamePart & google::protobuf::UninterpretedOption_NamePart::operator =(const UninterpretedOption_NamePart & from)
```

Границы Ctags · строки 934–937

```
935 Вызывает CopyFrom(from)
936 Возвращает *this
```

<a id="sym-1882459"></a>

## google::protobuf::UninterpretedOption_NamePart::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 938 · function

```
UninterpretedOption_NamePart & google::protobuf::UninterpretedOption_NamePart::operator =(UninterpretedOption_NamePart && from)
```

Границы Ctags · строки 938–946

```
939 Если (this == &from)
939   Возвращает *this
940 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
941   Вызывает InternalSwap(&from)
942 Иначе
943   Вызывает CopyFrom(from)
945 Возвращает *this
```

<a id="sym-1882460"></a>

## google::protobuf::UninterpretedOption_NamePart::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 948 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::UninterpretedOption_NamePart::unknown_fields() const
```

Границы Ctags · строки 948–951

```
950 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1882461"></a>

## google::protobuf::UninterpretedOption_NamePart::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 952 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::mutable_unknown_fields()
```

AST · строки 952–955

```
954 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1882462"></a>

## google::protobuf::UninterpretedOption_NamePart::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 957 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–959

```
958 Возвращает GetDescriptor()
```

<a id="sym-1882463"></a>

## google::protobuf::UninterpretedOption_NamePart::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 960 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::GetDescriptor()
```

AST · строки 960–962

```
961 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1882464"></a>

## google::protobuf::UninterpretedOption_NamePart::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 963 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::GetReflection()
```

AST · строки 963–965

```
964 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1882465"></a>

## google::protobuf::UninterpretedOption_NamePart::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 966 · function

```
const UninterpretedOption_NamePart & google::protobuf::UninterpretedOption_NamePart::default_instance()
```

Границы Ctags · строки 966–969

```
967 Возвращает *reinterpret_cast<const UninterpretedOption_NamePart*>( &_UninterpretedOption_NamePart_default_instance_)
```

<a id="sym-1882466"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 971 · function

```
void google::protobuf::swap(UninterpretedOption_NamePart & a,UninterpretedOption_NamePart & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 971–971

```
971 Вызывает a.Swap(&b)
```

<a id="sym-1882467"></a>

## google::protobuf::UninterpretedOption_NamePart::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 972 · function

```
void google::protobuf::UninterpretedOption_NamePart::Swap(UninterpretedOption_NamePart * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 972–979

```
973 Если (other == this)
973   Завершает вызов без значения
974 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
975   Вызывает InternalSwap(other)
976 Иначе
977   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1882468"></a>

## google::protobuf::UninterpretedOption_NamePart::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 980 · function

```
void google::protobuf::UninterpretedOption_NamePart::UnsafeArenaSwap(UninterpretedOption_NamePart * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 980–984

```
981 Если (other == this)
981   Завершает вызов без значения
982 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
983 Вызывает InternalSwap(other)
```

<a id="sym-1882469"></a>

## google::protobuf::UninterpretedOption_NamePart::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 988 · function

```
UninterpretedOption_NamePart * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 988–990

```
989 Возвращает ::google::protobuf::Message::DefaultConstruct<UninterpretedOption_NamePart>(arena)
```

<a id="sym-1882470"></a>

## google::protobuf::UninterpretedOption_NamePart::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 992 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::CopyFrom(const UninterpretedOption_NamePart & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 935](symbols-1883.md#sym-1882458) · [строка 943](symbols-1883.md#sym-1882459)

<a id="sym-1882471"></a>

## google::protobuf::UninterpretedOption_NamePart::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 994 · function

```
void google::protobuf::UninterpretedOption_NamePart::MergeFrom(const UninterpretedOption_NamePart & from)
```

Передаёт управление UninterpretedOption_NamePart::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 994–994

```
994 Вызывает UninterpretedOption_NamePart::MergeImpl(*this, from)
```

<a id="sym-1882472"></a>

## google::protobuf::UninterpretedOption_NamePart::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 997 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882473"></a>

## google::protobuf::UninterpretedOption_NamePart::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1001 · function

```
bool google::protobuf::UninterpretedOption_NamePart::IsInitialized() const
```

Возвращает результат IsInitializedImpl с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1001–1003

```
1002 Возвращает IsInitializedImpl(*this)
```

<a id="sym-1882474"></a>

## google::protobuf::UninterpretedOption_NamePart::IsInitializedImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1006 · prototype

```
bool google::protobuf::UninterpretedOption_NamePart::IsInitializedImpl(const MessageLite & msg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1002](symbols-1883.md#sym-1882473)

<a id="sym-1882475"></a>

## google::protobuf::UninterpretedOption_NamePart::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1009 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::UninterpretedOption_NamePart::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882476"></a>

## google::protobuf::UninterpretedOption_NamePart::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1012 · prototype

```
::size_t google::protobuf::UninterpretedOption_NamePart::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882477"></a>

## google::protobuf::UninterpretedOption_NamePart::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1013 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882478"></a>

## google::protobuf::UninterpretedOption_NamePart::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1018 · function

```
::size_t google::protobuf::UninterpretedOption_NamePart::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1018

```
1018 Возвращает ByteSizeLong(*this)
```

<a id="sym-1882479"></a>

## google::protobuf::UninterpretedOption_NamePart::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1019 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1023

```
1022 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1882480"></a>

## google::protobuf::UninterpretedOption_NamePart::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1025 · prototype

```
::size_t google::protobuf::UninterpretedOption_NamePart::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882478)

<a id="sym-1882481"></a>

## google::protobuf::UninterpretedOption_NamePart::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1026 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882479)

<a id="sym-1882482"></a>

## google::protobuf::UninterpretedOption_NamePart::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1030 · function

```
int google::protobuf::UninterpretedOption_NamePart::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1030

```
1030 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1882483"></a>

## google::protobuf::UninterpretedOption_NamePart::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1033 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882484"></a>

## google::protobuf::UninterpretedOption_NamePart::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1034 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 923](symbols-1883.md#sym-1882454)

<a id="sym-1882485"></a>

## google::protobuf::UninterpretedOption_NamePart::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1035 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::InternalSwap(UninterpretedOption_NamePart * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 941](symbols-1883.md#sym-1882459) · [строка 975](symbols-1883.md#sym-1882467) · [строка 983](symbols-1883.md#sym-1882468)

<a id="sym-1882486"></a>

## google::protobuf::UninterpretedOption_NamePart::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1039 · function

```
::absl::string_view google::protobuf::UninterpretedOption_NamePart::FullMessageName()
```

AST · строки 1039–1039

```
1039 Возвращает "google.protobuf.UninterpretedOption.NamePart"
```

<a id="sym-1882487"></a>

## google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1042 · prototype

```
google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882488"></a>

## google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1043 · prototype

```
google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const UninterpretedOption_NamePart & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882489"></a>

## google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1044 · function

```
google::protobuf::UninterpretedOption_NamePart::UninterpretedOption_NamePart(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,UninterpretedOption_NamePart && from)
```

Границы Ctags · строки 1044–1048

```
1047 Записывает в *this значение ::std::move(from)
```

<a id="sym-1882490"></a>

## google::protobuf::UninterpretedOption_NamePart::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1049 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882491"></a>

## google::protobuf::UninterpretedOption_NamePart::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1050 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882492"></a>

## google::protobuf::UninterpretedOption_NamePart::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1053 · prototype

```
auto google::protobuf::UninterpretedOption_NamePart::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882493"></a>

## google::protobuf::UninterpretedOption_NamePart::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1056 · prototype

```
auto google::protobuf::UninterpretedOption_NamePart::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882494"></a>

## google::protobuf::UninterpretedOption_NamePart::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1058 · prototype

```
::google::protobuf::Metadata google::protobuf::UninterpretedOption_NamePart::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882495"></a>

## google::protobuf::UninterpretedOption_NamePart::has_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1067 · prototype

```
bool google::protobuf::UninterpretedOption_NamePart::has_name_part() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886820)

Комментарий исходника

```
required string name_part = 1;
```

<a id="sym-1882496"></a>

## google::protobuf::UninterpretedOption_NamePart::clear_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1068 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::clear_name_part()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886821)

<a id="sym-1882497"></a>

## google::protobuf::UninterpretedOption_NamePart::name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1069 · prototype

```
const std::string & google::protobuf::UninterpretedOption_NamePart::name_part() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886822)

<a id="sym-1882498"></a>

## google::protobuf::UninterpretedOption_NamePart::set_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1071 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::set_name_part(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882499"></a>

## google::protobuf::UninterpretedOption_NamePart::mutable_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1072 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::mutable_name_part()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886824)

<a id="sym-1882500"></a>

## google::protobuf::UninterpretedOption_NamePart::release_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1073 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::UninterpretedOption_NamePart::release_name_part()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886828)

<a id="sym-1882501"></a>

## google::protobuf::UninterpretedOption_NamePart::set_allocated_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1074 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::set_allocated_name_part(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886829)

<a id="sym-1882502"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1077 · prototype

```
const std::string & google::protobuf::UninterpretedOption_NamePart::_internal_name_part() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886825)

<a id="sym-1882503"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_set_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1078 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::UninterpretedOption_NamePart::_internal_set_name_part(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882504"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_mutable_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1079 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::UninterpretedOption_NamePart::_internal_mutable_name_part()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886827)

<a id="sym-1882505"></a>

## google::protobuf::UninterpretedOption_NamePart::has_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1083 · prototype

```
bool google::protobuf::UninterpretedOption_NamePart::has_is_extension() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886830)

Комментарий исходника

```
required bool is_extension = 2;
```

<a id="sym-1882506"></a>

## google::protobuf::UninterpretedOption_NamePart::clear_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1084 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::clear_is_extension()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886831)

<a id="sym-1882507"></a>

## google::protobuf::UninterpretedOption_NamePart::is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1085 · prototype

```
bool google::protobuf::UninterpretedOption_NamePart::is_extension() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886832)

<a id="sym-1882508"></a>

## google::protobuf::UninterpretedOption_NamePart::set_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1086 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::set_is_extension(bool value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886833)

<a id="sym-1882509"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1089 · prototype

```
bool google::protobuf::UninterpretedOption_NamePart::_internal_is_extension() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886834)

<a id="sym-1882510"></a>

## google::protobuf::UninterpretedOption_NamePart::_internal_set_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1090 · prototype

```
void google::protobuf::UninterpretedOption_NamePart::_internal_set_is_extension(bool value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886835)

<a id="sym-1882511"></a>

## google::protobuf::UninterpretedOption_NamePart::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1109 · prototype

```
google::protobuf::UninterpretedOption_NamePart::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882512"></a>

## google::protobuf::UninterpretedOption_NamePart::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1110 · prototype

```
google::protobuf::UninterpretedOption_NamePart::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882513"></a>

## google::protobuf::UninterpretedOption_NamePart::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1113 · prototype

```
google::protobuf::UninterpretedOption_NamePart::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const UninterpretedOption_NamePart & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882514"></a>

## google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1133 · function

```
google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location()
```

AST · строки 1133–1133

```
1133 Инициализирует — : SourceCodeInfo_Location(nullptr)
1133 Пустое тело функции.
```

<a id="sym-1882515"></a>

## google::protobuf::SourceCodeInfo_Location::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1137 · function

```
void google::protobuf::SourceCodeInfo_Location::operator delete(SourceCodeInfo_Location * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1137–1140

```
1138 Вызывает SharedDtor(*msg)
1139 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(SourceCodeInfo_Location))
```

<a id="sym-1882516"></a>

## google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1144 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882517"></a>

## google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1146 · function

```
google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location(const SourceCodeInfo_Location & from)
```

AST · строки 1146–1146

```
1146 Инициализирует — : SourceCodeInfo_Location(nullptr, from)
1146 Пустое тело функции.
```

<a id="sym-1882518"></a>

## google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1147 · function

```
google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location(SourceCodeInfo_Location && from)
```

AST · строки 1147–1148

```
1148 Инициализирует — : SourceCodeInfo_Location(nullptr, std::move(from))
1148 Пустое тело функции.
```

<a id="sym-1882519"></a>

## google::protobuf::SourceCodeInfo_Location::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1149 · function

```
SourceCodeInfo_Location & google::protobuf::SourceCodeInfo_Location::operator =(const SourceCodeInfo_Location & from)
```

Границы Ctags · строки 1149–1152

```
1150 Вызывает CopyFrom(from)
1151 Возвращает *this
```

<a id="sym-1882520"></a>

## google::protobuf::SourceCodeInfo_Location::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1153 · function

```
SourceCodeInfo_Location & google::protobuf::SourceCodeInfo_Location::operator =(SourceCodeInfo_Location && from)
```

Границы Ctags · строки 1153–1161

```
1154 Если (this == &from)
1154   Возвращает *this
1155 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1156   Вызывает InternalSwap(&from)
1157 Иначе
1158   Вызывает CopyFrom(from)
1160 Возвращает *this
```

<a id="sym-1882521"></a>

## google::protobuf::SourceCodeInfo_Location::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1163 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::SourceCodeInfo_Location::unknown_fields() const
```

Границы Ctags · строки 1163–1166

```
1165 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1882522"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1167 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_unknown_fields()
```

AST · строки 1167–1170

```
1169 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1882523"></a>

## google::protobuf::SourceCodeInfo_Location::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1172 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1172–1174

```
1173 Возвращает GetDescriptor()
```

<a id="sym-1882524"></a>

## google::protobuf::SourceCodeInfo_Location::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1175 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::GetDescriptor()
```

AST · строки 1175–1177

```
1176 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1882525"></a>

## google::protobuf::SourceCodeInfo_Location::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1178 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::GetReflection()
```

AST · строки 1178–1180

```
1179 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1882526"></a>

## google::protobuf::SourceCodeInfo_Location::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1181 · function

```
const SourceCodeInfo_Location & google::protobuf::SourceCodeInfo_Location::default_instance()
```

Границы Ctags · строки 1181–1184

```
1182 Возвращает *reinterpret_cast<const SourceCodeInfo_Location*>( &_SourceCodeInfo_Location_default_instance_)
```

<a id="sym-1882527"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1186 · function

```
void google::protobuf::swap(SourceCodeInfo_Location & a,SourceCodeInfo_Location & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1186–1186

```
1186 Вызывает a.Swap(&b)
```

<a id="sym-1882528"></a>

## google::protobuf::SourceCodeInfo_Location::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1187 · function

```
void google::protobuf::SourceCodeInfo_Location::Swap(SourceCodeInfo_Location * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1187–1194

```
1188 Если (other == this)
1188   Завершает вызов без значения
1189 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1190   Вызывает InternalSwap(other)
1191 Иначе
1192   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1882529"></a>

## google::protobuf::SourceCodeInfo_Location::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1195 · function

```
void google::protobuf::SourceCodeInfo_Location::UnsafeArenaSwap(SourceCodeInfo_Location * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1195–1199

```
1196 Если (other == this)
1196   Завершает вызов без значения
1197 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1198 Вызывает InternalSwap(other)
```

<a id="sym-1882530"></a>

## google::protobuf::SourceCodeInfo_Location::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1203 · function

```
SourceCodeInfo_Location * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1203–1205

```
1204 Возвращает ::google::protobuf::Message::DefaultConstruct<SourceCodeInfo_Location>(arena)
```

<a id="sym-1882531"></a>

## google::protobuf::SourceCodeInfo_Location::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1207 · prototype

```
void google::protobuf::SourceCodeInfo_Location::CopyFrom(const SourceCodeInfo_Location & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1150](symbols-1883.md#sym-1882519) · [строка 1158](symbols-1883.md#sym-1882520)

<a id="sym-1882532"></a>

## google::protobuf::SourceCodeInfo_Location::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1209 · function

```
void google::protobuf::SourceCodeInfo_Location::MergeFrom(const SourceCodeInfo_Location & from)
```

Передаёт управление SourceCodeInfo_Location::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 1209–1209

```
1209 Вызывает SourceCodeInfo_Location::MergeImpl(*this, from)
```

<a id="sym-1882533"></a>

## google::protobuf::SourceCodeInfo_Location::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1212 · prototype

```
void google::protobuf::SourceCodeInfo_Location::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882534"></a>

## google::protobuf::SourceCodeInfo_Location::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1216 · function

```
bool google::protobuf::SourceCodeInfo_Location::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1216–1218

```
1217 Возвращает true
```

<a id="sym-1882535"></a>

## google::protobuf::SourceCodeInfo_Location::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1219 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::SourceCodeInfo_Location::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882536"></a>

## google::protobuf::SourceCodeInfo_Location::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1222 · prototype

```
::size_t google::protobuf::SourceCodeInfo_Location::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882537"></a>

## google::protobuf::SourceCodeInfo_Location::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1223 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882538"></a>

## google::protobuf::SourceCodeInfo_Location::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1228 · function

```
::size_t google::protobuf::SourceCodeInfo_Location::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1228

```
1228 Возвращает ByteSizeLong(*this)
```

<a id="sym-1882539"></a>

## google::protobuf::SourceCodeInfo_Location::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1229 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1233

```
1232 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1882540"></a>

## google::protobuf::SourceCodeInfo_Location::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1235 · prototype

```
::size_t google::protobuf::SourceCodeInfo_Location::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882538)

<a id="sym-1882541"></a>

## google::protobuf::SourceCodeInfo_Location::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1236 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882539)

<a id="sym-1882542"></a>

## google::protobuf::SourceCodeInfo_Location::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1240 · function

```
int google::protobuf::SourceCodeInfo_Location::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1240

```
1240 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1882543"></a>

## google::protobuf::SourceCodeInfo_Location::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1243 · prototype

```
void google::protobuf::SourceCodeInfo_Location::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882544"></a>

## google::protobuf::SourceCodeInfo_Location::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1244 · prototype

```
void google::protobuf::SourceCodeInfo_Location::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1138](symbols-1883.md#sym-1882515)

<a id="sym-1882545"></a>

## google::protobuf::SourceCodeInfo_Location::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1245 · prototype

```
void google::protobuf::SourceCodeInfo_Location::InternalSwap(SourceCodeInfo_Location * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1156](symbols-1883.md#sym-1882520) · [строка 1190](symbols-1883.md#sym-1882528) · [строка 1198](symbols-1883.md#sym-1882529)

<a id="sym-1882546"></a>

## google::protobuf::SourceCodeInfo_Location::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1249 · function

```
::absl::string_view google::protobuf::SourceCodeInfo_Location::FullMessageName()
```

AST · строки 1249–1249

```
1249 Возвращает "google.protobuf.SourceCodeInfo.Location"
```

<a id="sym-1882547"></a>

## google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1252 · prototype

```
google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882548"></a>

## google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1253 · prototype

```
google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const SourceCodeInfo_Location & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882549"></a>

## google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1254 · function

```
google::protobuf::SourceCodeInfo_Location::SourceCodeInfo_Location(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,SourceCodeInfo_Location && from)
```

Границы Ctags · строки 1254–1258

```
1257 Записывает в *this значение ::std::move(from)
```

<a id="sym-1882550"></a>

## google::protobuf::SourceCodeInfo_Location::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1259 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882551"></a>

## google::protobuf::SourceCodeInfo_Location::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1260 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882552"></a>

## google::protobuf::SourceCodeInfo_Location::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1263 · prototype

```
auto google::protobuf::SourceCodeInfo_Location::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882553"></a>

## google::protobuf::SourceCodeInfo_Location::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1266 · prototype

```
auto google::protobuf::SourceCodeInfo_Location::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882554"></a>

## google::protobuf::SourceCodeInfo_Location::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1268 · prototype

```
::google::protobuf::Metadata google::protobuf::SourceCodeInfo_Location::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882555"></a>

## google::protobuf::SourceCodeInfo_Location::path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1280 · prototype

```
int google::protobuf::SourceCodeInfo_Location::path_size() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886985)

Комментарий исходника

```
repeated int32 path = 1 [packed = true];
```

<a id="sym-1882556"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1282 · prototype

```
int google::protobuf::SourceCodeInfo_Location::_internal_path_size() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886984)

<a id="sym-1882557"></a>

## google::protobuf::SourceCodeInfo_Location::clear_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1285 · prototype

```
void google::protobuf::SourceCodeInfo_Location::clear_path()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886986)

<a id="sym-1882558"></a>

## google::protobuf::SourceCodeInfo_Location::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1286 · prototype

```
::int32_t google::protobuf::SourceCodeInfo_Location::path(int index) const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886987)

<a id="sym-1882559"></a>

## google::protobuf::SourceCodeInfo_Location::set_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1287 · prototype

```
void google::protobuf::SourceCodeInfo_Location::set_path(int index,::int32_t value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886988)

<a id="sym-1882560"></a>

## google::protobuf::SourceCodeInfo_Location::add_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1288 · prototype

```
void google::protobuf::SourceCodeInfo_Location::add_path(::int32_t value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886989)

<a id="sym-1882561"></a>

## google::protobuf::SourceCodeInfo_Location::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1289 · prototype

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::path() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886990)

<a id="sym-1882562"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1290 · prototype

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_path()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886991)

<a id="sym-1882563"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1293 · prototype

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::_internal_path() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886992)

<a id="sym-1882564"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1294 · prototype

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_path()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886993)

<a id="sym-1882565"></a>

## google::protobuf::SourceCodeInfo_Location::span_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1298 · prototype

```
int google::protobuf::SourceCodeInfo_Location::span_size() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886995)

Комментарий исходника

```
repeated int32 span = 2 [packed = true];
```

<a id="sym-1882566"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_span_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1300 · prototype

```
int google::protobuf::SourceCodeInfo_Location::_internal_span_size() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886994)

<a id="sym-1882567"></a>

## google::protobuf::SourceCodeInfo_Location::clear_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1303 · prototype

```
void google::protobuf::SourceCodeInfo_Location::clear_span()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886996)

<a id="sym-1882568"></a>

## google::protobuf::SourceCodeInfo_Location::span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1304 · prototype

```
::int32_t google::protobuf::SourceCodeInfo_Location::span(int index) const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886997)

<a id="sym-1882569"></a>

## google::protobuf::SourceCodeInfo_Location::set_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1305 · prototype

```
void google::protobuf::SourceCodeInfo_Location::set_span(int index,::int32_t value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886998)

<a id="sym-1882570"></a>

## google::protobuf::SourceCodeInfo_Location::add_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1306 · prototype

```
void google::protobuf::SourceCodeInfo_Location::add_span(::int32_t value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886999)

<a id="sym-1882571"></a>

## google::protobuf::SourceCodeInfo_Location::span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1307 · prototype

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::span() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1887000)

<a id="sym-1882572"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1308 · prototype

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_span()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887001)

<a id="sym-1882573"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1311 · prototype

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::_internal_span() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887002)

<a id="sym-1882574"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1312 · prototype

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_span()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887003)

<a id="sym-1882575"></a>

## google::protobuf::SourceCodeInfo_Location::leading_detached_comments_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1316 · prototype

```
int google::protobuf::SourceCodeInfo_Location::leading_detached_comments_size() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887025)

Комментарий исходника

```
repeated string leading_detached_comments = 6;
```

<a id="sym-1882576"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1318 · prototype

```
int google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments_size() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887024)

<a id="sym-1882577"></a>

## google::protobuf::SourceCodeInfo_Location::clear_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1321 · prototype

```
void google::protobuf::SourceCodeInfo_Location::clear_leading_detached_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887026)

<a id="sym-1882578"></a>

## google::protobuf::SourceCodeInfo_Location::leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1322 · prototype

```
const std::string & google::protobuf::SourceCodeInfo_Location::leading_detached_comments(int index) const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887028)

<a id="sym-1882579"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1323 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments(int index)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887029)

<a id="sym-1882580"></a>

## google::protobuf::SourceCodeInfo_Location::set_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1325 · prototype

```
void google::protobuf::SourceCodeInfo_Location::set_leading_detached_comments(int index,Arg_ && value,Args_...args)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887030)

<a id="sym-1882581"></a>

## google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1326 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887027)

<a id="sym-1882582"></a>

## google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1328 · prototype

```
void google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments(Arg_ && value,Args_...args)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887031)

<a id="sym-1882583"></a>

## google::protobuf::SourceCodeInfo_Location::leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1329 · prototype

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::SourceCodeInfo_Location::leading_detached_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887032)

<a id="sym-1882584"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1330 · prototype

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887033)

<a id="sym-1882585"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1333 · prototype

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887034)

<a id="sym-1882586"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1334 · prototype

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_detached_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887035)

<a id="sym-1882587"></a>

## google::protobuf::SourceCodeInfo_Location::has_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1338 · prototype

```
bool google::protobuf::SourceCodeInfo_Location::has_leading_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887004)

Комментарий исходника

```
optional string leading_comments = 3;
```

<a id="sym-1882588"></a>

## google::protobuf::SourceCodeInfo_Location::clear_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1339 · prototype

```
void google::protobuf::SourceCodeInfo_Location::clear_leading_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887005)

<a id="sym-1882589"></a>

## google::protobuf::SourceCodeInfo_Location::leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1340 · prototype

```
const std::string & google::protobuf::SourceCodeInfo_Location::leading_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887006)

<a id="sym-1882590"></a>

## google::protobuf::SourceCodeInfo_Location::set_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1342 · prototype

```
void google::protobuf::SourceCodeInfo_Location::set_leading_comments(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882591"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1343 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_leading_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887008)

<a id="sym-1882592"></a>

## google::protobuf::SourceCodeInfo_Location::release_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1344 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::SourceCodeInfo_Location::release_leading_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887012)

<a id="sym-1882593"></a>

## google::protobuf::SourceCodeInfo_Location::set_allocated_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1345 · prototype

```
void google::protobuf::SourceCodeInfo_Location::set_allocated_leading_comments(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887013)

<a id="sym-1882594"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1348 · prototype

```
const std::string & google::protobuf::SourceCodeInfo_Location::_internal_leading_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887009)

<a id="sym-1882595"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_set_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1349 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::SourceCodeInfo_Location::_internal_set_leading_comments(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882596"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1350 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887011)

<a id="sym-1882597"></a>

## google::protobuf::SourceCodeInfo_Location::has_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1354 · prototype

```
bool google::protobuf::SourceCodeInfo_Location::has_trailing_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887014)

Комментарий исходника

```
optional string trailing_comments = 4;
```

<a id="sym-1882598"></a>

## google::protobuf::SourceCodeInfo_Location::clear_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1355 · prototype

```
void google::protobuf::SourceCodeInfo_Location::clear_trailing_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887015)

<a id="sym-1882599"></a>

## google::protobuf::SourceCodeInfo_Location::trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1356 · prototype

```
const std::string & google::protobuf::SourceCodeInfo_Location::trailing_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887016)

<a id="sym-1882600"></a>

## google::protobuf::SourceCodeInfo_Location::set_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1358 · prototype

```
void google::protobuf::SourceCodeInfo_Location::set_trailing_comments(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882601"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1359 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_trailing_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887018)

<a id="sym-1882602"></a>

## google::protobuf::SourceCodeInfo_Location::release_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1360 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::SourceCodeInfo_Location::release_trailing_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887022)

<a id="sym-1882603"></a>

## google::protobuf::SourceCodeInfo_Location::set_allocated_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1361 · prototype

```
void google::protobuf::SourceCodeInfo_Location::set_allocated_trailing_comments(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887023)

<a id="sym-1882604"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1364 · prototype

```
const std::string & google::protobuf::SourceCodeInfo_Location::_internal_trailing_comments() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887019)

<a id="sym-1882605"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_set_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1365 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::SourceCodeInfo_Location::_internal_set_trailing_comments(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882606"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1366 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_trailing_comments()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887021)

<a id="sym-1882607"></a>

## google::protobuf::SourceCodeInfo_Location::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1385 · prototype

```
google::protobuf::SourceCodeInfo_Location::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882608"></a>

## google::protobuf::SourceCodeInfo_Location::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1386 · prototype

```
google::protobuf::SourceCodeInfo_Location::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882609"></a>

## google::protobuf::SourceCodeInfo_Location::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1389 · prototype

```
google::protobuf::SourceCodeInfo_Location::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const SourceCodeInfo_Location & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882610"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1414 · function

```
google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation()
```

AST · строки 1414–1414

```
1414 Инициализирует — : GeneratedCodeInfo_Annotation(nullptr)
1414 Пустое тело функции.
```

<a id="sym-1882611"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1418 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::operator delete(GeneratedCodeInfo_Annotation * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1418–1421

```
1419 Вызывает SharedDtor(*msg)
1420 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(GeneratedCodeInfo_Annotation))
```

<a id="sym-1882612"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1425 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882613"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1427 · function

```
google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation(const GeneratedCodeInfo_Annotation & from)
```

AST · строки 1427–1427

```
1427 Инициализирует — : GeneratedCodeInfo_Annotation(nullptr, from)
1427 Пустое тело функции.
```

<a id="sym-1882614"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1428 · function

```
google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation(GeneratedCodeInfo_Annotation && from)
```

AST · строки 1428–1429

```
1429 Инициализирует — : GeneratedCodeInfo_Annotation(nullptr, std::move(from))
1429 Пустое тело функции.
```

<a id="sym-1882615"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1430 · function

```
GeneratedCodeInfo_Annotation & google::protobuf::GeneratedCodeInfo_Annotation::operator =(const GeneratedCodeInfo_Annotation & from)
```

Границы Ctags · строки 1430–1433

```
1431 Вызывает CopyFrom(from)
1432 Возвращает *this
```

<a id="sym-1882616"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1434 · function

```
GeneratedCodeInfo_Annotation & google::protobuf::GeneratedCodeInfo_Annotation::operator =(GeneratedCodeInfo_Annotation && from)
```

Границы Ctags · строки 1434–1442

```
1435 Если (this == &from)
1435   Возвращает *this
1436 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1437   Вызывает InternalSwap(&from)
1438 Иначе
1439   Вызывает CopyFrom(from)
1441 Возвращает *this
```

<a id="sym-1882617"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1444 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::GeneratedCodeInfo_Annotation::unknown_fields() const
```

Границы Ctags · строки 1444–1447

```
1446 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1882618"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1448 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::mutable_unknown_fields()
```

AST · строки 1448–1451

```
1450 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1882619"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1453 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1453–1455

```
1454 Возвращает GetDescriptor()
```

<a id="sym-1882620"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1456 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::GetDescriptor()
```

AST · строки 1456–1458

```
1457 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1882621"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1459 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::GetReflection()
```

AST · строки 1459–1461

```
1460 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1882622"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1462 · function

```
const GeneratedCodeInfo_Annotation & google::protobuf::GeneratedCodeInfo_Annotation::default_instance()
```

Границы Ctags · строки 1462–1465

```
1463 Возвращает *reinterpret_cast<const GeneratedCodeInfo_Annotation*>( &_GeneratedCodeInfo_Annotation_default_instance_)
```

<a id="sym-1882623"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1467 · function

```
void google::protobuf::swap(GeneratedCodeInfo_Annotation & a,GeneratedCodeInfo_Annotation & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1467–1467

```
1467 Вызывает a.Swap(&b)
```

<a id="sym-1882624"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1468 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::Swap(GeneratedCodeInfo_Annotation * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1468–1475

```
1469 Если (other == this)
1469   Завершает вызов без значения
1470 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1471   Вызывает InternalSwap(other)
1472 Иначе
1473   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1882625"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1476 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::UnsafeArenaSwap(GeneratedCodeInfo_Annotation * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1476–1480

```
1477 Если (other == this)
1477   Завершает вызов без значения
1478 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1479 Вызывает InternalSwap(other)
```

<a id="sym-1882626"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1484 · function

```
GeneratedCodeInfo_Annotation * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1484–1486

```
1485 Возвращает ::google::protobuf::Message::DefaultConstruct<GeneratedCodeInfo_Annotation>(arena)
```

<a id="sym-1882627"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1488 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::CopyFrom(const GeneratedCodeInfo_Annotation & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1431](symbols-1883.md#sym-1882615) · [строка 1439](symbols-1883.md#sym-1882616)

<a id="sym-1882628"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1490 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::MergeFrom(const GeneratedCodeInfo_Annotation & from)
```

Передаёт управление GeneratedCodeInfo_Annotation::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 1490–1490

```
1490 Вызывает GeneratedCodeInfo_Annotation::MergeImpl(*this, from)
```

<a id="sym-1882629"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1493 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882630"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1497 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1497–1499

```
1498 Возвращает true
```

<a id="sym-1882631"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1500 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::GeneratedCodeInfo_Annotation::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882632"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1503 · prototype

```
::size_t google::protobuf::GeneratedCodeInfo_Annotation::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882633"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1504 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882634"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1509 · function

```
::size_t google::protobuf::GeneratedCodeInfo_Annotation::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1509–1509

```
1509 Возвращает ByteSizeLong(*this)
```

<a id="sym-1882635"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1510 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1510–1514

```
1513 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1882636"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1516 · prototype

```
::size_t google::protobuf::GeneratedCodeInfo_Annotation::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882634)

<a id="sym-1882637"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1517 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882635)

<a id="sym-1882638"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1521 · function

```
int google::protobuf::GeneratedCodeInfo_Annotation::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1521–1521

```
1521 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1882639"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1524 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882640"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1525 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1419](symbols-1883.md#sym-1882611)

<a id="sym-1882641"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1526 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::InternalSwap(GeneratedCodeInfo_Annotation * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1437](symbols-1883.md#sym-1882616) · [строка 1471](symbols-1883.md#sym-1882624) · [строка 1479](symbols-1883.md#sym-1882625)

<a id="sym-1882642"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1530 · function

```
::absl::string_view google::protobuf::GeneratedCodeInfo_Annotation::FullMessageName()
```

AST · строки 1530–1530

```
1530 Возвращает "google.protobuf.GeneratedCodeInfo.Annotation"
```

<a id="sym-1882643"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1533 · prototype

```
google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882644"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1534 · prototype

```
google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const GeneratedCodeInfo_Annotation & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882645"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1535 · function

```
google::protobuf::GeneratedCodeInfo_Annotation::GeneratedCodeInfo_Annotation(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,GeneratedCodeInfo_Annotation && from)
```

Границы Ctags · строки 1535–1539

```
1538 Записывает в *this значение ::std::move(from)
```

<a id="sym-1882646"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1540 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882647"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1541 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882648"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1544 · prototype

```
auto google::protobuf::GeneratedCodeInfo_Annotation::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882649"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1547 · prototype

```
auto google::protobuf::GeneratedCodeInfo_Annotation::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882650"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1549 · prototype

```
::google::protobuf::Metadata google::protobuf::GeneratedCodeInfo_Annotation::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882651"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Semantic_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1555 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation::Semantic_IsValid(int value)
```

Возвращает результат GeneratedCodeInfo_Annotation_Semantic_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1555–1557

```
1556 Возвращает GeneratedCodeInfo_Annotation_Semantic_IsValid(value)
```

<a id="sym-1882652"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Semantic_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1561 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::Semantic_descriptor()
```

Возвращает результат GeneratedCodeInfo_Annotation_Semantic_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1561–1563

```
1562 Возвращает GeneratedCodeInfo_Annotation_Semantic_descriptor()
```

<a id="sym-1882653"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Semantic_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1565 · function

```
const std::string & google::protobuf::GeneratedCodeInfo_Annotation::Semantic_Name(T value)
```

Возвращает результат GeneratedCodeInfo_Annotation_Semantic_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1565–1567

```
1566 Возвращает GeneratedCodeInfo_Annotation_Semantic_Name(value)
```

<a id="sym-1882654"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Semantic_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1568 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation::Semantic_Parse(absl::string_view name,Semantic * PROTOBUF_NONNULL value)
```

Возвращает результат GeneratedCodeInfo_Annotation_Semantic_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1568–1571

```
1570 Возвращает GeneratedCodeInfo_Annotation_Semantic_Parse(name, value)
```

<a id="sym-1882655"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1582 · prototype

```
int google::protobuf::GeneratedCodeInfo_Annotation::path_size() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887047)

Комментарий исходника

```
repeated int32 path = 1 [packed = true];
```

<a id="sym-1882656"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1584 · prototype

```
int google::protobuf::GeneratedCodeInfo_Annotation::_internal_path_size() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887046)

<a id="sym-1882657"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1587 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_path()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887048)

<a id="sym-1882658"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1588 · prototype

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::path(int index) const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887049)

<a id="sym-1882659"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1589 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_path(int index,::int32_t value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887050)

<a id="sym-1882660"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::add_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1590 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::add_path(::int32_t value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887051)

<a id="sym-1882661"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1591 · prototype

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::GeneratedCodeInfo_Annotation::path() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887052)

<a id="sym-1882662"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1592 · prototype

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::mutable_path()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887053)

<a id="sym-1882663"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1595 · prototype

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::GeneratedCodeInfo_Annotation::_internal_path() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887054)

<a id="sym-1882664"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1596 · prototype

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_path()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887055)

<a id="sym-1882665"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1600 · prototype

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_source_file() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887056)

Комментарий исходника

```
optional string source_file = 2;
```

<a id="sym-1882666"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1601 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_source_file()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887057)

<a id="sym-1882667"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1602 · prototype

```
const std::string & google::protobuf::GeneratedCodeInfo_Annotation::source_file() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887058)

<a id="sym-1882668"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1604 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_source_file(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882669"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::mutable_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1605 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::mutable_source_file()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887060)

<a id="sym-1882670"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::release_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1606 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::GeneratedCodeInfo_Annotation::release_source_file()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887064)

<a id="sym-1882671"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_allocated_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1607 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_allocated_source_file(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887065)

<a id="sym-1882672"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1610 · prototype

```
const std::string & google::protobuf::GeneratedCodeInfo_Annotation::_internal_source_file() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887061)

<a id="sym-1882673"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1611 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_source_file(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882674"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1612 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_source_file()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887063)

<a id="sym-1882675"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1616 · prototype

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_begin() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887066)

Комментарий исходника

```
optional int32 begin = 3;
```

<a id="sym-1882676"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1617 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_begin()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887067)

<a id="sym-1882677"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1618 · prototype

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::begin() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887068)

<a id="sym-1882678"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1619 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_begin(::int32_t value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887069)

<a id="sym-1882679"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1622 · prototype

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::_internal_begin() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887070)

<a id="sym-1882680"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1623 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_begin(::int32_t value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887071)

<a id="sym-1882681"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1627 · prototype

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_end() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887072)

Комментарий исходника

```
optional int32 end = 4;
```

<a id="sym-1882682"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1628 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_end()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887073)

<a id="sym-1882683"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1629 · prototype

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::end() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887074)

<a id="sym-1882684"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1630 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_end(::int32_t value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887075)

<a id="sym-1882685"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1633 · prototype

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::_internal_end() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887076)

<a id="sym-1882686"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1634 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_end(::int32_t value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887077)

<a id="sym-1882687"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1638 · prototype

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_semantic() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887078)

Комментарий исходника

```
optional .google.protobuf.GeneratedCodeInfo.Annotation.Semantic semantic = 5;
```

<a id="sym-1882688"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1639 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_semantic()
```

[Разбор связанной реализации](symbols-1888.md#sym-1887079)

<a id="sym-1882689"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1640 · prototype

```
::google::protobuf::GeneratedCodeInfo_Annotation_Semantic google::protobuf::GeneratedCodeInfo_Annotation::semantic() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887080)

<a id="sym-1882690"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1641 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_semantic(::google::protobuf::GeneratedCodeInfo_Annotation_Semantic value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887081)

<a id="sym-1882691"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1644 · prototype

```
::google::protobuf::GeneratedCodeInfo_Annotation_Semantic google::protobuf::GeneratedCodeInfo_Annotation::_internal_semantic() const
```

[Разбор связанной реализации](symbols-1888.md#sym-1887082)

<a id="sym-1882692"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1645 · prototype

```
void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_semantic(::google::protobuf::GeneratedCodeInfo_Annotation_Semantic value)
```

[Разбор связанной реализации](symbols-1888.md#sym-1887083)

<a id="sym-1882693"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1664 · prototype

```
google::protobuf::GeneratedCodeInfo_Annotation::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882694"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1665 · prototype

```
google::protobuf::GeneratedCodeInfo_Annotation::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882695"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1668 · prototype

```
google::protobuf::GeneratedCodeInfo_Annotation::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const GeneratedCodeInfo_Annotation & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882696"></a>

## google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1692 · function

```
google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport()
```

AST · строки 1692–1692

```
1692 Инициализирует — : FieldOptions_FeatureSupport(nullptr)
1692 Пустое тело функции.
```

<a id="sym-1882697"></a>

## google::protobuf::FieldOptions_FeatureSupport::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1696 · function

```
void google::protobuf::FieldOptions_FeatureSupport::operator delete(FieldOptions_FeatureSupport * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1696–1699

```
1697 Вызывает SharedDtor(*msg)
1698 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(FieldOptions_FeatureSupport))
```

<a id="sym-1882698"></a>

## google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1703 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882699"></a>

## google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1705 · function

```
google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport(const FieldOptions_FeatureSupport & from)
```

AST · строки 1705–1705

```
1705 Инициализирует — : FieldOptions_FeatureSupport(nullptr, from)
1705 Пустое тело функции.
```

<a id="sym-1882700"></a>

## google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1706 · function

```
google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport(FieldOptions_FeatureSupport && from)
```

AST · строки 1706–1707

```
1707 Инициализирует — : FieldOptions_FeatureSupport(nullptr, std::move(from))
1707 Пустое тело функции.
```

<a id="sym-1882701"></a>

## google::protobuf::FieldOptions_FeatureSupport::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1708 · function

```
FieldOptions_FeatureSupport & google::protobuf::FieldOptions_FeatureSupport::operator =(const FieldOptions_FeatureSupport & from)
```

Границы Ctags · строки 1708–1711

```
1709 Вызывает CopyFrom(from)
1710 Возвращает *this
```

<a id="sym-1882702"></a>

## google::protobuf::FieldOptions_FeatureSupport::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1712 · function

```
FieldOptions_FeatureSupport & google::protobuf::FieldOptions_FeatureSupport::operator =(FieldOptions_FeatureSupport && from)
```

Границы Ctags · строки 1712–1720

```
1713 Если (this == &from)
1713   Возвращает *this
1714 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1715   Вызывает InternalSwap(&from)
1716 Иначе
1717   Вызывает CopyFrom(from)
1719 Возвращает *this
```

<a id="sym-1882703"></a>

## google::protobuf::FieldOptions_FeatureSupport::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1722 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::FieldOptions_FeatureSupport::unknown_fields() const
```

Границы Ctags · строки 1722–1725

```
1724 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1882704"></a>

## google::protobuf::FieldOptions_FeatureSupport::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1726 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::mutable_unknown_fields()
```

AST · строки 1726–1729

```
1728 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1882705"></a>

## google::protobuf::FieldOptions_FeatureSupport::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1731 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1731–1733

```
1732 Возвращает GetDescriptor()
```

<a id="sym-1882706"></a>

## google::protobuf::FieldOptions_FeatureSupport::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1734 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::GetDescriptor()
```

AST · строки 1734–1736

```
1735 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1882707"></a>

## google::protobuf::FieldOptions_FeatureSupport::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1737 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::GetReflection()
```

AST · строки 1737–1739

```
1738 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1882708"></a>

## google::protobuf::FieldOptions_FeatureSupport::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1740 · function

```
const FieldOptions_FeatureSupport & google::protobuf::FieldOptions_FeatureSupport::default_instance()
```

Границы Ctags · строки 1740–1743

```
1741 Возвращает *reinterpret_cast<const FieldOptions_FeatureSupport*>( &_FieldOptions_FeatureSupport_default_instance_)
```

<a id="sym-1882709"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1745 · function

```
void google::protobuf::swap(FieldOptions_FeatureSupport & a,FieldOptions_FeatureSupport & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1745–1745

```
1745 Вызывает a.Swap(&b)
```

<a id="sym-1882710"></a>

## google::protobuf::FieldOptions_FeatureSupport::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1746 · function

```
void google::protobuf::FieldOptions_FeatureSupport::Swap(FieldOptions_FeatureSupport * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1746–1753

```
1747 Если (other == this)
1747   Завершает вызов без значения
1748 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1749   Вызывает InternalSwap(other)
1750 Иначе
1751   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1882711"></a>

## google::protobuf::FieldOptions_FeatureSupport::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1754 · function

```
void google::protobuf::FieldOptions_FeatureSupport::UnsafeArenaSwap(FieldOptions_FeatureSupport * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1754–1758

```
1755 Если (other == this)
1755   Завершает вызов без значения
1756 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1757 Вызывает InternalSwap(other)
```

<a id="sym-1882712"></a>

## google::protobuf::FieldOptions_FeatureSupport::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1762 · function

```
FieldOptions_FeatureSupport * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1762–1764

```
1763 Возвращает ::google::protobuf::Message::DefaultConstruct<FieldOptions_FeatureSupport>(arena)
```

<a id="sym-1882713"></a>

## google::protobuf::FieldOptions_FeatureSupport::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1766 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::CopyFrom(const FieldOptions_FeatureSupport & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1709](symbols-1883.md#sym-1882701) · [строка 1717](symbols-1883.md#sym-1882702)

<a id="sym-1882714"></a>

## google::protobuf::FieldOptions_FeatureSupport::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1768 · function

```
void google::protobuf::FieldOptions_FeatureSupport::MergeFrom(const FieldOptions_FeatureSupport & from)
```

Передаёт управление FieldOptions_FeatureSupport::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 1768–1768

```
1768 Вызывает FieldOptions_FeatureSupport::MergeImpl(*this, from)
```

<a id="sym-1882715"></a>

## google::protobuf::FieldOptions_FeatureSupport::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1771 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882716"></a>

## google::protobuf::FieldOptions_FeatureSupport::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1775 · function

```
bool google::protobuf::FieldOptions_FeatureSupport::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1775–1777

```
1776 Возвращает true
```

<a id="sym-1882717"></a>

## google::protobuf::FieldOptions_FeatureSupport::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1778 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::FieldOptions_FeatureSupport::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882718"></a>

## google::protobuf::FieldOptions_FeatureSupport::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1781 · prototype

```
::size_t google::protobuf::FieldOptions_FeatureSupport::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882719"></a>

## google::protobuf::FieldOptions_FeatureSupport::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1782 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882720"></a>

## google::protobuf::FieldOptions_FeatureSupport::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1787 · function

```
::size_t google::protobuf::FieldOptions_FeatureSupport::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1787–1787

```
1787 Возвращает ByteSizeLong(*this)
```

<a id="sym-1882721"></a>

## google::protobuf::FieldOptions_FeatureSupport::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1788 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1788–1792

```
1791 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1882722"></a>

## google::protobuf::FieldOptions_FeatureSupport::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1794 · prototype

```
::size_t google::protobuf::FieldOptions_FeatureSupport::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882720)

<a id="sym-1882723"></a>

## google::protobuf::FieldOptions_FeatureSupport::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1795 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882721)

<a id="sym-1882724"></a>

## google::protobuf::FieldOptions_FeatureSupport::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1799 · function

```
int google::protobuf::FieldOptions_FeatureSupport::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1799–1799

```
1799 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1882725"></a>

## google::protobuf::FieldOptions_FeatureSupport::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1802 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882726"></a>

## google::protobuf::FieldOptions_FeatureSupport::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1803 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1697](symbols-1883.md#sym-1882697)

<a id="sym-1882727"></a>

## google::protobuf::FieldOptions_FeatureSupport::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1804 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::InternalSwap(FieldOptions_FeatureSupport * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1715](symbols-1883.md#sym-1882702) · [строка 1749](symbols-1883.md#sym-1882710) · [строка 1757](symbols-1883.md#sym-1882711)

<a id="sym-1882728"></a>

## google::protobuf::FieldOptions_FeatureSupport::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1808 · function

```
::absl::string_view google::protobuf::FieldOptions_FeatureSupport::FullMessageName()
```

AST · строки 1808–1808

```
1808 Возвращает "google.protobuf.FieldOptions.FeatureSupport"
```

<a id="sym-1882729"></a>

## google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1811 · prototype

```
google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882730"></a>

## google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1812 · prototype

```
google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const FieldOptions_FeatureSupport & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882731"></a>

## google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1813 · function

```
google::protobuf::FieldOptions_FeatureSupport::FieldOptions_FeatureSupport(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,FieldOptions_FeatureSupport && from)
```

Границы Ctags · строки 1813–1817

```
1816 Записывает в *this значение ::std::move(from)
```

<a id="sym-1882732"></a>

## google::protobuf::FieldOptions_FeatureSupport::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1818 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882733"></a>

## google::protobuf::FieldOptions_FeatureSupport::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1819 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882734"></a>

## google::protobuf::FieldOptions_FeatureSupport::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1822 · prototype

```
auto google::protobuf::FieldOptions_FeatureSupport::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882735"></a>

## google::protobuf::FieldOptions_FeatureSupport::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1825 · prototype

```
auto google::protobuf::FieldOptions_FeatureSupport::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882736"></a>

## google::protobuf::FieldOptions_FeatureSupport::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1827 · prototype

```
::google::protobuf::Metadata google::protobuf::FieldOptions_FeatureSupport::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882737"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1838 · prototype

```
bool google::protobuf::FieldOptions_FeatureSupport::has_deprecation_warning() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886542)

Комментарий исходника

```
optional string deprecation_warning = 3;
```

<a id="sym-1882738"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1839 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::clear_deprecation_warning()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886543)

<a id="sym-1882739"></a>

## google::protobuf::FieldOptions_FeatureSupport::deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1840 · prototype

```
const std::string & google::protobuf::FieldOptions_FeatureSupport::deprecation_warning() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886544)

<a id="sym-1882740"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1842 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::set_deprecation_warning(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882741"></a>

## google::protobuf::FieldOptions_FeatureSupport::mutable_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1843 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::mutable_deprecation_warning()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886546)

<a id="sym-1882742"></a>

## google::protobuf::FieldOptions_FeatureSupport::release_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1844 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldOptions_FeatureSupport::release_deprecation_warning()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886550)

<a id="sym-1882743"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_allocated_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1845 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::set_allocated_deprecation_warning(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886551)

<a id="sym-1882744"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1848 · prototype

```
const std::string & google::protobuf::FieldOptions_FeatureSupport::_internal_deprecation_warning() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886547)

<a id="sym-1882745"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1849 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldOptions_FeatureSupport::_internal_set_deprecation_warning(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882746"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_mutable_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1850 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_FeatureSupport::_internal_mutable_deprecation_warning()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886549)

<a id="sym-1882747"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1854 · prototype

```
bool google::protobuf::FieldOptions_FeatureSupport::has_edition_introduced() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886530)

Комментарий исходника

```
optional .google.protobuf.Edition edition_introduced = 1;
```

<a id="sym-1882748"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1855 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::clear_edition_introduced()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886531)

<a id="sym-1882749"></a>

## google::protobuf::FieldOptions_FeatureSupport::edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1856 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::edition_introduced() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886532)

<a id="sym-1882750"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1857 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::set_edition_introduced(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886533)

<a id="sym-1882751"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1860 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::_internal_edition_introduced() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886534)

<a id="sym-1882752"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1861 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_introduced(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886535)

<a id="sym-1882753"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1865 · prototype

```
bool google::protobuf::FieldOptions_FeatureSupport::has_edition_deprecated() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886536)

Комментарий исходника

```
optional .google.protobuf.Edition edition_deprecated = 2;
```

<a id="sym-1882754"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1866 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::clear_edition_deprecated()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886537)

<a id="sym-1882755"></a>

## google::protobuf::FieldOptions_FeatureSupport::edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1867 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::edition_deprecated() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886538)

<a id="sym-1882756"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1868 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::set_edition_deprecated(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886539)

<a id="sym-1882757"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1871 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::_internal_edition_deprecated() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886540)

<a id="sym-1882758"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1872 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_deprecated(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886541)

<a id="sym-1882759"></a>

## google::protobuf::FieldOptions_FeatureSupport::has_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1876 · prototype

```
bool google::protobuf::FieldOptions_FeatureSupport::has_edition_removed() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886552)

Комментарий исходника

```
optional .google.protobuf.Edition edition_removed = 4;
```

<a id="sym-1882760"></a>

## google::protobuf::FieldOptions_FeatureSupport::clear_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1877 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::clear_edition_removed()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886553)

<a id="sym-1882761"></a>

## google::protobuf::FieldOptions_FeatureSupport::edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1878 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::edition_removed() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886554)

<a id="sym-1882762"></a>

## google::protobuf::FieldOptions_FeatureSupport::set_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1879 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::set_edition_removed(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886555)

<a id="sym-1882763"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1882 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_FeatureSupport::_internal_edition_removed() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886556)

<a id="sym-1882764"></a>

## google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1883 · prototype

```
void google::protobuf::FieldOptions_FeatureSupport::_internal_set_edition_removed(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886557)

<a id="sym-1882765"></a>

## google::protobuf::FieldOptions_FeatureSupport::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1902 · prototype

```
google::protobuf::FieldOptions_FeatureSupport::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882766"></a>

## google::protobuf::FieldOptions_FeatureSupport::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1903 · prototype

```
google::protobuf::FieldOptions_FeatureSupport::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882767"></a>

## google::protobuf::FieldOptions_FeatureSupport::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1906 · prototype

```
google::protobuf::FieldOptions_FeatureSupport::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const FieldOptions_FeatureSupport & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882768"></a>

## google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1928 · function

```
google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault()
```

AST · строки 1928–1928

```
1928 Инициализирует — : FieldOptions_EditionDefault(nullptr)
1928 Пустое тело функции.
```

<a id="sym-1882769"></a>

## google::protobuf::FieldOptions_EditionDefault::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1932 · function

```
void google::protobuf::FieldOptions_EditionDefault::operator delete(FieldOptions_EditionDefault * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1932–1935

```
1933 Вызывает SharedDtor(*msg)
1934 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(FieldOptions_EditionDefault))
```

<a id="sym-1882770"></a>

## google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1939 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882771"></a>

## google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1941 · function

```
google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault(const FieldOptions_EditionDefault & from)
```

AST · строки 1941–1941

```
1941 Инициализирует — : FieldOptions_EditionDefault(nullptr, from)
1941 Пустое тело функции.
```

<a id="sym-1882772"></a>

## google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1942 · function

```
google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault(FieldOptions_EditionDefault && from)
```

AST · строки 1942–1943

```
1943 Инициализирует — : FieldOptions_EditionDefault(nullptr, std::move(from))
1943 Пустое тело функции.
```

<a id="sym-1882773"></a>

## google::protobuf::FieldOptions_EditionDefault::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1944 · function

```
FieldOptions_EditionDefault & google::protobuf::FieldOptions_EditionDefault::operator =(const FieldOptions_EditionDefault & from)
```

Границы Ctags · строки 1944–1947

```
1945 Вызывает CopyFrom(from)
1946 Возвращает *this
```

<a id="sym-1882774"></a>

## google::protobuf::FieldOptions_EditionDefault::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1948 · function

```
FieldOptions_EditionDefault & google::protobuf::FieldOptions_EditionDefault::operator =(FieldOptions_EditionDefault && from)
```

Границы Ctags · строки 1948–1956

```
1949 Если (this == &from)
1949   Возвращает *this
1950 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1951   Вызывает InternalSwap(&from)
1952 Иначе
1953   Вызывает CopyFrom(from)
1955 Возвращает *this
```

<a id="sym-1882775"></a>

## google::protobuf::FieldOptions_EditionDefault::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1958 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::FieldOptions_EditionDefault::unknown_fields() const
```

Границы Ctags · строки 1958–1961

```
1960 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1882776"></a>

## google::protobuf::FieldOptions_EditionDefault::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1962 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::mutable_unknown_fields()
```

AST · строки 1962–1965

```
1964 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1882777"></a>

## google::protobuf::FieldOptions_EditionDefault::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1967 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1967–1969

```
1968 Возвращает GetDescriptor()
```

<a id="sym-1882778"></a>

## google::protobuf::FieldOptions_EditionDefault::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1970 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::GetDescriptor()
```

AST · строки 1970–1972

```
1971 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1882779"></a>

## google::protobuf::FieldOptions_EditionDefault::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1973 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::GetReflection()
```

AST · строки 1973–1975

```
1974 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1882780"></a>

## google::protobuf::FieldOptions_EditionDefault::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1976 · function

```
const FieldOptions_EditionDefault & google::protobuf::FieldOptions_EditionDefault::default_instance()
```

Границы Ctags · строки 1976–1979

```
1977 Возвращает *reinterpret_cast<const FieldOptions_EditionDefault*>( &_FieldOptions_EditionDefault_default_instance_)
```

<a id="sym-1882781"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1981 · function

```
void google::protobuf::swap(FieldOptions_EditionDefault & a,FieldOptions_EditionDefault & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1981–1981

```
1981 Вызывает a.Swap(&b)
```

<a id="sym-1882782"></a>

## google::protobuf::FieldOptions_EditionDefault::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1982 · function

```
void google::protobuf::FieldOptions_EditionDefault::Swap(FieldOptions_EditionDefault * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1982–1989

```
1983 Если (other == this)
1983   Завершает вызов без значения
1984 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1985   Вызывает InternalSwap(other)
1986 Иначе
1987   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1882783"></a>

## google::protobuf::FieldOptions_EditionDefault::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1990 · function

```
void google::protobuf::FieldOptions_EditionDefault::UnsafeArenaSwap(FieldOptions_EditionDefault * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1990–1994

```
1991 Если (other == this)
1991   Завершает вызов без значения
1992 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1993 Вызывает InternalSwap(other)
```

<a id="sym-1882784"></a>

## google::protobuf::FieldOptions_EditionDefault::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 1998 · function

```
FieldOptions_EditionDefault * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1998–2000

```
1999 Возвращает ::google::protobuf::Message::DefaultConstruct<FieldOptions_EditionDefault>(arena)
```

<a id="sym-1882785"></a>

## google::protobuf::FieldOptions_EditionDefault::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2002 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::CopyFrom(const FieldOptions_EditionDefault & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1945](symbols-1883.md#sym-1882773) · [строка 1953](symbols-1883.md#sym-1882774)

<a id="sym-1882786"></a>

## google::protobuf::FieldOptions_EditionDefault::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2004 · function

```
void google::protobuf::FieldOptions_EditionDefault::MergeFrom(const FieldOptions_EditionDefault & from)
```

Передаёт управление FieldOptions_EditionDefault::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 2004–2004

```
2004 Вызывает FieldOptions_EditionDefault::MergeImpl(*this, from)
```

<a id="sym-1882787"></a>

## google::protobuf::FieldOptions_EditionDefault::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2007 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882788"></a>

## google::protobuf::FieldOptions_EditionDefault::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2011 · function

```
bool google::protobuf::FieldOptions_EditionDefault::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2011–2013

```
2012 Возвращает true
```

<a id="sym-1882789"></a>

## google::protobuf::FieldOptions_EditionDefault::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2014 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::FieldOptions_EditionDefault::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882790"></a>

## google::protobuf::FieldOptions_EditionDefault::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2017 · prototype

```
::size_t google::protobuf::FieldOptions_EditionDefault::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882791"></a>

## google::protobuf::FieldOptions_EditionDefault::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2018 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882792"></a>

## google::protobuf::FieldOptions_EditionDefault::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2023 · function

```
::size_t google::protobuf::FieldOptions_EditionDefault::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2023–2023

```
2023 Возвращает ByteSizeLong(*this)
```

<a id="sym-1882793"></a>

## google::protobuf::FieldOptions_EditionDefault::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2024 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2024–2028

```
2027 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1882794"></a>

## google::protobuf::FieldOptions_EditionDefault::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2030 · prototype

```
::size_t google::protobuf::FieldOptions_EditionDefault::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882792)

<a id="sym-1882795"></a>

## google::protobuf::FieldOptions_EditionDefault::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2031 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882793)

<a id="sym-1882796"></a>

## google::protobuf::FieldOptions_EditionDefault::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2035 · function

```
int google::protobuf::FieldOptions_EditionDefault::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2035–2035

```
2035 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1882797"></a>

## google::protobuf::FieldOptions_EditionDefault::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2038 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882798"></a>

## google::protobuf::FieldOptions_EditionDefault::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2039 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1933](symbols-1883.md#sym-1882769)

<a id="sym-1882799"></a>

## google::protobuf::FieldOptions_EditionDefault::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2040 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::InternalSwap(FieldOptions_EditionDefault * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1951](symbols-1883.md#sym-1882774) · [строка 1985](symbols-1883.md#sym-1882782) · [строка 1993](symbols-1883.md#sym-1882783)

<a id="sym-1882800"></a>

## google::protobuf::FieldOptions_EditionDefault::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2044 · function

```
::absl::string_view google::protobuf::FieldOptions_EditionDefault::FullMessageName()
```

AST · строки 2044–2044

```
2044 Возвращает "google.protobuf.FieldOptions.EditionDefault"
```

<a id="sym-1882801"></a>

## google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2047 · prototype

```
google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882802"></a>

## google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2048 · prototype

```
google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const FieldOptions_EditionDefault & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882803"></a>

## google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2049 · function

```
google::protobuf::FieldOptions_EditionDefault::FieldOptions_EditionDefault(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,FieldOptions_EditionDefault && from)
```

Границы Ctags · строки 2049–2053

```
2052 Записывает в *this значение ::std::move(from)
```

<a id="sym-1882804"></a>

## google::protobuf::FieldOptions_EditionDefault::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2054 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882805"></a>

## google::protobuf::FieldOptions_EditionDefault::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2055 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882806"></a>

## google::protobuf::FieldOptions_EditionDefault::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2058 · prototype

```
auto google::protobuf::FieldOptions_EditionDefault::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882807"></a>

## google::protobuf::FieldOptions_EditionDefault::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2061 · prototype

```
auto google::protobuf::FieldOptions_EditionDefault::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882808"></a>

## google::protobuf::FieldOptions_EditionDefault::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2063 · prototype

```
::google::protobuf::Metadata google::protobuf::FieldOptions_EditionDefault::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882809"></a>

## google::protobuf::FieldOptions_EditionDefault::has_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2072 · prototype

```
bool google::protobuf::FieldOptions_EditionDefault::has_value() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886520)

Комментарий исходника

```
optional string value = 2;
```

<a id="sym-1882810"></a>

## google::protobuf::FieldOptions_EditionDefault::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2073 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::clear_value()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886521)

<a id="sym-1882811"></a>

## google::protobuf::FieldOptions_EditionDefault::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2074 · prototype

```
const std::string & google::protobuf::FieldOptions_EditionDefault::value() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886522)

<a id="sym-1882812"></a>

## google::protobuf::FieldOptions_EditionDefault::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2076 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::set_value(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882813"></a>

## google::protobuf::FieldOptions_EditionDefault::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2077 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::mutable_value()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886524)

<a id="sym-1882814"></a>

## google::protobuf::FieldOptions_EditionDefault::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2078 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::FieldOptions_EditionDefault::release_value()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886528)

<a id="sym-1882815"></a>

## google::protobuf::FieldOptions_EditionDefault::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2079 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886529)

<a id="sym-1882816"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2082 · prototype

```
const std::string & google::protobuf::FieldOptions_EditionDefault::_internal_value() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886525)

<a id="sym-1882817"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2083 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::FieldOptions_EditionDefault::_internal_set_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882818"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2084 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::FieldOptions_EditionDefault::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886527)

<a id="sym-1882819"></a>

## google::protobuf::FieldOptions_EditionDefault::has_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2088 · prototype

```
bool google::protobuf::FieldOptions_EditionDefault::has_edition() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886514)

Комментарий исходника

```
optional .google.protobuf.Edition edition = 3;
```

<a id="sym-1882820"></a>

## google::protobuf::FieldOptions_EditionDefault::clear_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2089 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::clear_edition()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886515)

<a id="sym-1882821"></a>

## google::protobuf::FieldOptions_EditionDefault::edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2090 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_EditionDefault::edition() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886516)

<a id="sym-1882822"></a>

## google::protobuf::FieldOptions_EditionDefault::set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2091 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::set_edition(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886517)

<a id="sym-1882823"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2094 · prototype

```
::google::protobuf::Edition google::protobuf::FieldOptions_EditionDefault::_internal_edition() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886518)

<a id="sym-1882824"></a>

## google::protobuf::FieldOptions_EditionDefault::_internal_set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2095 · prototype

```
void google::protobuf::FieldOptions_EditionDefault::_internal_set_edition(::google::protobuf::Edition value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886519)

<a id="sym-1882825"></a>

## google::protobuf::FieldOptions_EditionDefault::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2114 · prototype

```
google::protobuf::FieldOptions_EditionDefault::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882826"></a>

## google::protobuf::FieldOptions_EditionDefault::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2115 · prototype

```
google::protobuf::FieldOptions_EditionDefault::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882827"></a>

## google::protobuf::FieldOptions_EditionDefault::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2118 · prototype

```
google::protobuf::FieldOptions_EditionDefault::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const FieldOptions_EditionDefault & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882828"></a>

## google::protobuf::FeatureSet::FeatureSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2138 · function

```
google::protobuf::FeatureSet::FeatureSet()
```

AST · строки 2138–2138

```
2138 Инициализирует — : FeatureSet(nullptr)
2138 Пустое тело функции.
```

<a id="sym-1882829"></a>

## google::protobuf::FeatureSet::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2142 · function

```
void google::protobuf::FeatureSet::operator delete(FeatureSet * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 2142–2145

```
2143 Вызывает SharedDtor(*msg)
2144 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(FeatureSet))
```

<a id="sym-1882830"></a>

## google::protobuf::FeatureSet::FeatureSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2149 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::FeatureSet::FeatureSet(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882831"></a>

## google::protobuf::FeatureSet::FeatureSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2151 · function

```
google::protobuf::FeatureSet::FeatureSet(const FeatureSet & from)
```

AST · строки 2151–2151

```
2151 Инициализирует — : FeatureSet(nullptr, from)
2151 Пустое тело функции.
```

<a id="sym-1882832"></a>

## google::protobuf::FeatureSet::FeatureSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2152 · function

```
google::protobuf::FeatureSet::FeatureSet(FeatureSet && from)
```

AST · строки 2152–2153

```
2153 Инициализирует — : FeatureSet(nullptr, std::move(from))
2153 Пустое тело функции.
```

<a id="sym-1882833"></a>

## google::protobuf::FeatureSet::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2154 · function

```
FeatureSet & google::protobuf::FeatureSet::operator =(const FeatureSet & from)
```

Границы Ctags · строки 2154–2157

```
2155 Вызывает CopyFrom(from)
2156 Возвращает *this
```

<a id="sym-1882834"></a>

## google::protobuf::FeatureSet::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2158 · function

```
FeatureSet & google::protobuf::FeatureSet::operator =(FeatureSet && from)
```

Границы Ctags · строки 2158–2166

```
2159 Если (this == &from)
2159   Возвращает *this
2160 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
2161   Вызывает InternalSwap(&from)
2162 Иначе
2163   Вызывает CopyFrom(from)
2165 Возвращает *this
```

<a id="sym-1882835"></a>

## google::protobuf::FeatureSet::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2168 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::FeatureSet::unknown_fields() const
```

Границы Ctags · строки 2168–2171

```
2170 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1882836"></a>

## google::protobuf::FeatureSet::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2172 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::FeatureSet::mutable_unknown_fields()
```

AST · строки 2172–2175

```
2174 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1882837"></a>

## google::protobuf::FeatureSet::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2177 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2177–2179

```
2178 Возвращает GetDescriptor()
```

<a id="sym-1882838"></a>

## google::protobuf::FeatureSet::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2180 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::GetDescriptor()
```

AST · строки 2180–2182

```
2181 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1882839"></a>

## google::protobuf::FeatureSet::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2183 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::FeatureSet::GetReflection()
```

AST · строки 2183–2185

```
2184 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1882840"></a>

## google::protobuf::FeatureSet::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2186 · function

```
const FeatureSet & google::protobuf::FeatureSet::default_instance()
```

Границы Ctags · строки 2186–2189

```
2187 Возвращает *reinterpret_cast<const FeatureSet*>( &_FeatureSet_default_instance_)
```

<a id="sym-1882841"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2191 · function

```
void google::protobuf::swap(FeatureSet & a,FeatureSet & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 2191–2191

```
2191 Вызывает a.Swap(&b)
```

<a id="sym-1882842"></a>

## google::protobuf::FeatureSet::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2192 · function

```
void google::protobuf::FeatureSet::Swap(FeatureSet * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 2192–2199

```
2193 Если (other == this)
2193   Завершает вызов без значения
2194 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
2195   Вызывает InternalSwap(other)
2196 Иначе
2197   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1882843"></a>

## google::protobuf::FeatureSet::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2200 · function

```
void google::protobuf::FeatureSet::UnsafeArenaSwap(FeatureSet * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 2200–2204

```
2201 Если (other == this)
2201   Завершает вызов без значения
2202 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
2203 Вызывает InternalSwap(other)
```

<a id="sym-1882844"></a>

## google::protobuf::FeatureSet::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2208 · function

```
FeatureSet * PROTOBUF_NONNULL google::protobuf::FeatureSet::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 2208–2210

```
2209 Возвращает ::google::protobuf::Message::DefaultConstruct<FeatureSet>(arena)
```

<a id="sym-1882845"></a>

## google::protobuf::FeatureSet::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2212 · prototype

```
void google::protobuf::FeatureSet::CopyFrom(const FeatureSet & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2155](symbols-1883.md#sym-1882833) · [строка 2163](symbols-1883.md#sym-1882834)

<a id="sym-1882846"></a>

## google::protobuf::FeatureSet::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2214 · function

```
void google::protobuf::FeatureSet::MergeFrom(const FeatureSet & from)
```

Передаёт управление FeatureSet::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 2214–2214

```
2214 Вызывает FeatureSet::MergeImpl(*this, from)
```

<a id="sym-1882847"></a>

## google::protobuf::FeatureSet::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2217 · prototype

```
void google::protobuf::FeatureSet::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882848"></a>

## google::protobuf::FeatureSet::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2221 · function

```
bool google::protobuf::FeatureSet::IsInitialized() const
```

Возвращает результат IsInitializedImpl с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2221–2223

```
2222 Возвращает IsInitializedImpl(*this)
```

<a id="sym-1882849"></a>

## google::protobuf::FeatureSet::IsInitializedImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2226 · prototype

```
bool google::protobuf::FeatureSet::IsInitializedImpl(const MessageLite & msg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2222](symbols-1883.md#sym-1882848)

<a id="sym-1882850"></a>

## google::protobuf::FeatureSet::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2229 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::FeatureSet::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882851"></a>

## google::protobuf::FeatureSet::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2232 · prototype

```
::size_t google::protobuf::FeatureSet::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882852"></a>

## google::protobuf::FeatureSet::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2233 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FeatureSet::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882853"></a>

## google::protobuf::FeatureSet::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2238 · function

```
::size_t google::protobuf::FeatureSet::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2238–2238

```
2238 Возвращает ByteSizeLong(*this)
```

<a id="sym-1882854"></a>

## google::protobuf::FeatureSet::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2239 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FeatureSet::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2239–2243

```
2242 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1882855"></a>

## google::protobuf::FeatureSet::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2245 · prototype

```
::size_t google::protobuf::FeatureSet::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882853)

<a id="sym-1882856"></a>

## google::protobuf::FeatureSet::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2246 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FeatureSet::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882854)

<a id="sym-1882857"></a>

## google::protobuf::FeatureSet::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2250 · function

```
int google::protobuf::FeatureSet::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2250–2250

```
2250 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1882858"></a>

## google::protobuf::FeatureSet::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2253 · prototype

```
void google::protobuf::FeatureSet::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882859"></a>

## google::protobuf::FeatureSet::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2254 · prototype

```
void google::protobuf::FeatureSet::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2143](symbols-1883.md#sym-1882829)

<a id="sym-1882860"></a>

## google::protobuf::FeatureSet::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2255 · prototype

```
void google::protobuf::FeatureSet::InternalSwap(FeatureSet * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2161](symbols-1883.md#sym-1882834) · [строка 2195](symbols-1883.md#sym-1882842) · [строка 2203](symbols-1883.md#sym-1882843)

<a id="sym-1882861"></a>

## google::protobuf::FeatureSet::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2259 · function

```
::absl::string_view google::protobuf::FeatureSet::FullMessageName()
```

AST · строки 2259–2259

```
2259 Возвращает "google.protobuf.FeatureSet"
```

<a id="sym-1882862"></a>

## google::protobuf::FeatureSet::FeatureSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2262 · prototype

```
google::protobuf::FeatureSet::FeatureSet(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882863"></a>

## google::protobuf::FeatureSet::FeatureSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2263 · prototype

```
google::protobuf::FeatureSet::FeatureSet(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const FeatureSet & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882864"></a>

## google::protobuf::FeatureSet::FeatureSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2264 · function

```
google::protobuf::FeatureSet::FeatureSet(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,FeatureSet && from)
```

Границы Ctags · строки 2264–2268

```
2267 Записывает в *this значение ::std::move(from)
```

<a id="sym-1882865"></a>

## google::protobuf::FeatureSet::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2269 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::FeatureSet::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882866"></a>

## google::protobuf::FeatureSet::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2270 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::FeatureSet::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882867"></a>

## google::protobuf::FeatureSet::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2273 · prototype

```
auto google::protobuf::FeatureSet::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882868"></a>

## google::protobuf::FeatureSet::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2276 · prototype

```
auto google::protobuf::FeatureSet::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882869"></a>

## google::protobuf::FeatureSet::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2278 · prototype

```
::google::protobuf::Metadata google::protobuf::FeatureSet::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882870"></a>

## google::protobuf::FeatureSet::FieldPresence_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2285 · function

```
bool google::protobuf::FeatureSet::FieldPresence_IsValid(int value)
```

Возвращает результат FeatureSet_FieldPresence_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2285–2287

```
2286 Возвращает FeatureSet_FieldPresence_IsValid(value)
```

<a id="sym-1882871"></a>

## google::protobuf::FeatureSet::FieldPresence_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2291 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::FieldPresence_descriptor()
```

Возвращает результат FeatureSet_FieldPresence_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2291–2293

```
2292 Возвращает FeatureSet_FieldPresence_descriptor()
```

<a id="sym-1882872"></a>

## google::protobuf::FeatureSet::FieldPresence_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2295 · function

```
const std::string & google::protobuf::FeatureSet::FieldPresence_Name(T value)
```

Возвращает результат FeatureSet_FieldPresence_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2295–2297

```
2296 Возвращает FeatureSet_FieldPresence_Name(value)
```

<a id="sym-1882873"></a>

## google::protobuf::FeatureSet::FieldPresence_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2298 · function

```
bool google::protobuf::FeatureSet::FieldPresence_Parse(absl::string_view name,FieldPresence * PROTOBUF_NONNULL value)
```

Возвращает результат FeatureSet_FieldPresence_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2298–2301

```
2300 Возвращает FeatureSet_FieldPresence_Parse(name, value)
```

<a id="sym-1882874"></a>

## google::protobuf::FeatureSet::EnumType_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2306 · function

```
bool google::protobuf::FeatureSet::EnumType_IsValid(int value)
```

Возвращает результат FeatureSet_EnumType_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2306–2308

```
2307 Возвращает FeatureSet_EnumType_IsValid(value)
```

<a id="sym-1882875"></a>

## google::protobuf::FeatureSet::EnumType_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2312 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::EnumType_descriptor()
```

Возвращает результат FeatureSet_EnumType_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2312–2314

```
2313 Возвращает FeatureSet_EnumType_descriptor()
```

<a id="sym-1882876"></a>

## google::protobuf::FeatureSet::EnumType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2316 · function

```
const std::string & google::protobuf::FeatureSet::EnumType_Name(T value)
```

Возвращает результат FeatureSet_EnumType_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2316–2318

```
2317 Возвращает FeatureSet_EnumType_Name(value)
```

<a id="sym-1882877"></a>

## google::protobuf::FeatureSet::EnumType_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2319 · function

```
bool google::protobuf::FeatureSet::EnumType_Parse(absl::string_view name,EnumType * PROTOBUF_NONNULL value)
```

Возвращает результат FeatureSet_EnumType_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2319–2322

```
2321 Возвращает FeatureSet_EnumType_Parse(name, value)
```

<a id="sym-1882878"></a>

## google::protobuf::FeatureSet::RepeatedFieldEncoding_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2327 · function

```
bool google::protobuf::FeatureSet::RepeatedFieldEncoding_IsValid(int value)
```

Возвращает результат FeatureSet_RepeatedFieldEncoding_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2327–2329

```
2328 Возвращает FeatureSet_RepeatedFieldEncoding_IsValid(value)
```

<a id="sym-1882879"></a>

## google::protobuf::FeatureSet::RepeatedFieldEncoding_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2333 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::RepeatedFieldEncoding_descriptor()
```

Возвращает результат FeatureSet_RepeatedFieldEncoding_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2333–2335

```
2334 Возвращает FeatureSet_RepeatedFieldEncoding_descriptor()
```

<a id="sym-1882880"></a>

## google::protobuf::FeatureSet::RepeatedFieldEncoding_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2337 · function

```
const std::string & google::protobuf::FeatureSet::RepeatedFieldEncoding_Name(T value)
```

Возвращает результат FeatureSet_RepeatedFieldEncoding_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2337–2339

```
2338 Возвращает FeatureSet_RepeatedFieldEncoding_Name(value)
```

<a id="sym-1882881"></a>

## google::protobuf::FeatureSet::RepeatedFieldEncoding_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2340 · function

```
bool google::protobuf::FeatureSet::RepeatedFieldEncoding_Parse(absl::string_view name,RepeatedFieldEncoding * PROTOBUF_NONNULL value)
```

Возвращает результат FeatureSet_RepeatedFieldEncoding_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2340–2343

```
2342 Возвращает FeatureSet_RepeatedFieldEncoding_Parse(name, value)
```

<a id="sym-1882882"></a>

## google::protobuf::FeatureSet::Utf8Validation_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2348 · function

```
bool google::protobuf::FeatureSet::Utf8Validation_IsValid(int value)
```

Возвращает результат FeatureSet_Utf8Validation_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2348–2350

```
2349 Возвращает FeatureSet_Utf8Validation_IsValid(value)
```

<a id="sym-1882883"></a>

## google::protobuf::FeatureSet::Utf8Validation_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2354 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::Utf8Validation_descriptor()
```

Возвращает результат FeatureSet_Utf8Validation_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2354–2356

```
2355 Возвращает FeatureSet_Utf8Validation_descriptor()
```

<a id="sym-1882884"></a>

## google::protobuf::FeatureSet::Utf8Validation_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2358 · function

```
const std::string & google::protobuf::FeatureSet::Utf8Validation_Name(T value)
```

Возвращает результат FeatureSet_Utf8Validation_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2358–2360

```
2359 Возвращает FeatureSet_Utf8Validation_Name(value)
```

<a id="sym-1882885"></a>

## google::protobuf::FeatureSet::Utf8Validation_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2361 · function

```
bool google::protobuf::FeatureSet::Utf8Validation_Parse(absl::string_view name,Utf8Validation * PROTOBUF_NONNULL value)
```

Возвращает результат FeatureSet_Utf8Validation_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2361–2364

```
2363 Возвращает FeatureSet_Utf8Validation_Parse(name, value)
```

<a id="sym-1882886"></a>

## google::protobuf::FeatureSet::MessageEncoding_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2369 · function

```
bool google::protobuf::FeatureSet::MessageEncoding_IsValid(int value)
```

Возвращает результат FeatureSet_MessageEncoding_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2369–2371

```
2370 Возвращает FeatureSet_MessageEncoding_IsValid(value)
```

<a id="sym-1882887"></a>

## google::protobuf::FeatureSet::MessageEncoding_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2375 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::MessageEncoding_descriptor()
```

Возвращает результат FeatureSet_MessageEncoding_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2375–2377

```
2376 Возвращает FeatureSet_MessageEncoding_descriptor()
```

<a id="sym-1882888"></a>

## google::protobuf::FeatureSet::MessageEncoding_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2379 · function

```
const std::string & google::protobuf::FeatureSet::MessageEncoding_Name(T value)
```

Возвращает результат FeatureSet_MessageEncoding_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2379–2381

```
2380 Возвращает FeatureSet_MessageEncoding_Name(value)
```

<a id="sym-1882889"></a>

## google::protobuf::FeatureSet::MessageEncoding_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2382 · function

```
bool google::protobuf::FeatureSet::MessageEncoding_Parse(absl::string_view name,MessageEncoding * PROTOBUF_NONNULL value)
```

Возвращает результат FeatureSet_MessageEncoding_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2382–2385

```
2384 Возвращает FeatureSet_MessageEncoding_Parse(name, value)
```

<a id="sym-1882890"></a>

## google::protobuf::FeatureSet::JsonFormat_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2390 · function

```
bool google::protobuf::FeatureSet::JsonFormat_IsValid(int value)
```

Возвращает результат FeatureSet_JsonFormat_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2390–2392

```
2391 Возвращает FeatureSet_JsonFormat_IsValid(value)
```

<a id="sym-1882891"></a>

## google::protobuf::FeatureSet::JsonFormat_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2396 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::JsonFormat_descriptor()
```

Возвращает результат FeatureSet_JsonFormat_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2396–2398

```
2397 Возвращает FeatureSet_JsonFormat_descriptor()
```

<a id="sym-1882892"></a>

## google::protobuf::FeatureSet::JsonFormat_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2400 · function

```
const std::string & google::protobuf::FeatureSet::JsonFormat_Name(T value)
```

Возвращает результат FeatureSet_JsonFormat_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2400–2402

```
2401 Возвращает FeatureSet_JsonFormat_Name(value)
```

<a id="sym-1882893"></a>

## google::protobuf::FeatureSet::JsonFormat_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2403 · function

```
bool google::protobuf::FeatureSet::JsonFormat_Parse(absl::string_view name,JsonFormat * PROTOBUF_NONNULL value)
```

Возвращает результат FeatureSet_JsonFormat_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2403–2406

```
2405 Возвращает FeatureSet_JsonFormat_Parse(name, value)
```

<a id="sym-1882894"></a>

## google::protobuf::FeatureSet::EnforceNamingStyle_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2411 · function

```
bool google::protobuf::FeatureSet::EnforceNamingStyle_IsValid(int value)
```

Возвращает результат FeatureSet_EnforceNamingStyle_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2411–2413

```
2412 Возвращает FeatureSet_EnforceNamingStyle_IsValid(value)
```

<a id="sym-1882895"></a>

## google::protobuf::FeatureSet::EnforceNamingStyle_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2417 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::FeatureSet::EnforceNamingStyle_descriptor()
```

Возвращает результат FeatureSet_EnforceNamingStyle_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2417–2419

```
2418 Возвращает FeatureSet_EnforceNamingStyle_descriptor()
```

<a id="sym-1882896"></a>

## google::protobuf::FeatureSet::EnforceNamingStyle_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2421 · function

```
const std::string & google::protobuf::FeatureSet::EnforceNamingStyle_Name(T value)
```

Возвращает результат FeatureSet_EnforceNamingStyle_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2421–2423

```
2422 Возвращает FeatureSet_EnforceNamingStyle_Name(value)
```

<a id="sym-1882897"></a>

## google::protobuf::FeatureSet::EnforceNamingStyle_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2424 · function

```
bool google::protobuf::FeatureSet::EnforceNamingStyle_Parse(absl::string_view name,EnforceNamingStyle * PROTOBUF_NONNULL value)
```

Возвращает результат FeatureSet_EnforceNamingStyle_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2424–2427

```
2426 Возвращает FeatureSet_EnforceNamingStyle_Parse(name, value)
```

<a id="sym-1882898"></a>

## google::protobuf::FeatureSet::has_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2440 · prototype

```
bool google::protobuf::FeatureSet::has_field_presence() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886894)

Комментарий исходника

```
optional .google.protobuf.FeatureSet.FieldPresence field_presence = 1 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1882899"></a>

## google::protobuf::FeatureSet::clear_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2441 · prototype

```
void google::protobuf::FeatureSet::clear_field_presence()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886895)

<a id="sym-1882900"></a>

## google::protobuf::FeatureSet::field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2442 · prototype

```
::google::protobuf::FeatureSet_FieldPresence google::protobuf::FeatureSet::field_presence() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886896)

<a id="sym-1882901"></a>

## google::protobuf::FeatureSet::set_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2443 · prototype

```
void google::protobuf::FeatureSet::set_field_presence(::google::protobuf::FeatureSet_FieldPresence value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886897)

<a id="sym-1882902"></a>

## google::protobuf::FeatureSet::_internal_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2446 · prototype

```
::google::protobuf::FeatureSet_FieldPresence google::protobuf::FeatureSet::_internal_field_presence() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886898)

<a id="sym-1882903"></a>

## google::protobuf::FeatureSet::_internal_set_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2447 · prototype

```
void google::protobuf::FeatureSet::_internal_set_field_presence(::google::protobuf::FeatureSet_FieldPresence value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886899)

<a id="sym-1882904"></a>

## google::protobuf::FeatureSet::has_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2451 · prototype

```
bool google::protobuf::FeatureSet::has_enum_type() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886900)

Комментарий исходника

```
optional .google.protobuf.FeatureSet.EnumType enum_type = 2 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_ENUM, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1882905"></a>

## google::protobuf::FeatureSet::clear_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2452 · prototype

```
void google::protobuf::FeatureSet::clear_enum_type()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886901)

<a id="sym-1882906"></a>

## google::protobuf::FeatureSet::enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2453 · prototype

```
::google::protobuf::FeatureSet_EnumType google::protobuf::FeatureSet::enum_type() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886902)

<a id="sym-1882907"></a>

## google::protobuf::FeatureSet::set_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2454 · prototype

```
void google::protobuf::FeatureSet::set_enum_type(::google::protobuf::FeatureSet_EnumType value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886903)

<a id="sym-1882908"></a>

## google::protobuf::FeatureSet::_internal_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2457 · prototype

```
::google::protobuf::FeatureSet_EnumType google::protobuf::FeatureSet::_internal_enum_type() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886904)

<a id="sym-1882909"></a>

## google::protobuf::FeatureSet::_internal_set_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2458 · prototype

```
void google::protobuf::FeatureSet::_internal_set_enum_type(::google::protobuf::FeatureSet_EnumType value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886905)

<a id="sym-1882910"></a>

## google::protobuf::FeatureSet::has_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2462 · prototype

```
bool google::protobuf::FeatureSet::has_repeated_field_encoding() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886906)

Комментарий исходника

```
optional .google.protobuf.FeatureSet.RepeatedFieldEncoding repeated_field_encoding = 3 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1882911"></a>

## google::protobuf::FeatureSet::clear_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2463 · prototype

```
void google::protobuf::FeatureSet::clear_repeated_field_encoding()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886907)

<a id="sym-1882912"></a>

## google::protobuf::FeatureSet::repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2464 · prototype

```
::google::protobuf::FeatureSet_RepeatedFieldEncoding google::protobuf::FeatureSet::repeated_field_encoding() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886908)

<a id="sym-1882913"></a>

## google::protobuf::FeatureSet::set_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2465 · prototype

```
void google::protobuf::FeatureSet::set_repeated_field_encoding(::google::protobuf::FeatureSet_RepeatedFieldEncoding value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886909)

<a id="sym-1882914"></a>

## google::protobuf::FeatureSet::_internal_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2468 · prototype

```
::google::protobuf::FeatureSet_RepeatedFieldEncoding google::protobuf::FeatureSet::_internal_repeated_field_encoding() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886910)

<a id="sym-1882915"></a>

## google::protobuf::FeatureSet::_internal_set_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2469 · prototype

```
void google::protobuf::FeatureSet::_internal_set_repeated_field_encoding(::google::protobuf::FeatureSet_RepeatedFieldEncoding value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886911)

<a id="sym-1882916"></a>

## google::protobuf::FeatureSet::has_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2473 · prototype

```
bool google::protobuf::FeatureSet::has_utf8_validation() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886912)

Комментарий исходника

```
optional .google.protobuf.FeatureSet.Utf8Validation utf8_validation = 4 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1882917"></a>

## google::protobuf::FeatureSet::clear_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2474 · prototype

```
void google::protobuf::FeatureSet::clear_utf8_validation()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886913)

<a id="sym-1882918"></a>

## google::protobuf::FeatureSet::utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2475 · prototype

```
::google::protobuf::FeatureSet_Utf8Validation google::protobuf::FeatureSet::utf8_validation() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886914)

<a id="sym-1882919"></a>

## google::protobuf::FeatureSet::set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2476 · prototype

```
void google::protobuf::FeatureSet::set_utf8_validation(::google::protobuf::FeatureSet_Utf8Validation value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886915)

<a id="sym-1882920"></a>

## google::protobuf::FeatureSet::_internal_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2479 · prototype

```
::google::protobuf::FeatureSet_Utf8Validation google::protobuf::FeatureSet::_internal_utf8_validation() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886916)

<a id="sym-1882921"></a>

## google::protobuf::FeatureSet::_internal_set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2480 · prototype

```
void google::protobuf::FeatureSet::_internal_set_utf8_validation(::google::protobuf::FeatureSet_Utf8Validation value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886917)

<a id="sym-1882922"></a>

## google::protobuf::FeatureSet::has_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2484 · prototype

```
bool google::protobuf::FeatureSet::has_message_encoding() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886918)

Комментарий исходника

```
optional .google.protobuf.FeatureSet.MessageEncoding message_encoding = 5 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1882923"></a>

## google::protobuf::FeatureSet::clear_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2485 · prototype

```
void google::protobuf::FeatureSet::clear_message_encoding()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886919)

<a id="sym-1882924"></a>

## google::protobuf::FeatureSet::message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2486 · prototype

```
::google::protobuf::FeatureSet_MessageEncoding google::protobuf::FeatureSet::message_encoding() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886920)

<a id="sym-1882925"></a>

## google::protobuf::FeatureSet::set_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2487 · prototype

```
void google::protobuf::FeatureSet::set_message_encoding(::google::protobuf::FeatureSet_MessageEncoding value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886921)

<a id="sym-1882926"></a>

## google::protobuf::FeatureSet::_internal_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2490 · prototype

```
::google::protobuf::FeatureSet_MessageEncoding google::protobuf::FeatureSet::_internal_message_encoding() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886922)

<a id="sym-1882927"></a>

## google::protobuf::FeatureSet::_internal_set_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2491 · prototype

```
void google::protobuf::FeatureSet::_internal_set_message_encoding(::google::protobuf::FeatureSet_MessageEncoding value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886923)

<a id="sym-1882928"></a>

## google::protobuf::FeatureSet::has_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2495 · prototype

```
bool google::protobuf::FeatureSet::has_json_format() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886924)

Комментарий исходника

```
optional .google.protobuf.FeatureSet.JsonFormat json_format = 6 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_MESSAGE, targets = TARGET_TYPE_ENUM, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1882929"></a>

## google::protobuf::FeatureSet::clear_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2496 · prototype

```
void google::protobuf::FeatureSet::clear_json_format()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886925)

<a id="sym-1882930"></a>

## google::protobuf::FeatureSet::json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2497 · prototype

```
::google::protobuf::FeatureSet_JsonFormat google::protobuf::FeatureSet::json_format() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886926)

<a id="sym-1882931"></a>

## google::protobuf::FeatureSet::set_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2498 · prototype

```
void google::protobuf::FeatureSet::set_json_format(::google::protobuf::FeatureSet_JsonFormat value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886927)

<a id="sym-1882932"></a>

## google::protobuf::FeatureSet::_internal_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2501 · prototype

```
::google::protobuf::FeatureSet_JsonFormat google::protobuf::FeatureSet::_internal_json_format() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886928)

<a id="sym-1882933"></a>

## google::protobuf::FeatureSet::_internal_set_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2502 · prototype

```
void google::protobuf::FeatureSet::_internal_set_json_format(::google::protobuf::FeatureSet_JsonFormat value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886929)

<a id="sym-1882934"></a>

## google::protobuf::FeatureSet::has_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2506 · prototype

```
bool google::protobuf::FeatureSet::has_enforce_naming_style() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886930)

Комментарий исходника

```
optional .google.protobuf.FeatureSet.EnforceNamingStyle enforce_naming_style = 7 [retention = RETENTION_SOURCE, targets = TARGET_TYPE_FILE, targets = TARGET_TYPE_EXTENSION_RANGE, targets = TARGET_TYPE_MESSAGE, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_ONEOF, targets = TARGET_TYPE_ENUM, targets = TARGET_TYPE_ENUM_ENTRY, targets = TARGET_TYPE_SERVICE, targets = TARGET_TYPE_METHOD, edition_defaults = {
```

<a id="sym-1882935"></a>

## google::protobuf::FeatureSet::clear_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2507 · prototype

```
void google::protobuf::FeatureSet::clear_enforce_naming_style()
```

[Разбор связанной реализации](symbols-1887.md#sym-1886931)

<a id="sym-1882936"></a>

## google::protobuf::FeatureSet::enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2508 · prototype

```
::google::protobuf::FeatureSet_EnforceNamingStyle google::protobuf::FeatureSet::enforce_naming_style() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886932)

<a id="sym-1882937"></a>

## google::protobuf::FeatureSet::set_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2509 · prototype

```
void google::protobuf::FeatureSet::set_enforce_naming_style(::google::protobuf::FeatureSet_EnforceNamingStyle value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886933)

<a id="sym-1882938"></a>

## google::protobuf::FeatureSet::_internal_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2512 · prototype

```
::google::protobuf::FeatureSet_EnforceNamingStyle google::protobuf::FeatureSet::_internal_enforce_naming_style() const
```

[Разбор связанной реализации](symbols-1887.md#sym-1886934)

<a id="sym-1882939"></a>

## google::protobuf::FeatureSet::_internal_set_enforce_naming_style

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2513 · prototype

```
void google::protobuf::FeatureSet::_internal_set_enforce_naming_style(::google::protobuf::FeatureSet_EnforceNamingStyle value)
```

[Разбор связанной реализации](symbols-1887.md#sym-1886935)

<a id="sym-1882940"></a>

## google::protobuf::FeatureSet::HasExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2519 · function

```
bool google::protobuf::FeatureSet::HasExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id) const
```

AST · строки 2519–2523

```
2522 Возвращает _impl_._extensions_.Has(id.number())
```

<a id="sym-1882941"></a>

## google::protobuf::FeatureSet::ClearExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2527 · function

```
void google::protobuf::FeatureSet::ClearExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id)
```

AST · строки 2527–2531

```
2530 Вызывает _impl_._extensions_.ClearExtension(id.number())
```

<a id="sym-1882942"></a>

## google::protobuf::FeatureSet::ExtensionSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2536 · function

```
int google::protobuf::FeatureSet::ExtensionSize(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id) const
```

AST · строки 2536–2540

```
2539 Возвращает _impl_._extensions_.ExtensionSize(id.number())
```

<a id="sym-1882943"></a>

## google::protobuf::FeatureSet::GetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2545 · function

```
_proto_TypeTraits::Singular::ConstType google::protobuf::FeatureSet::GetExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id) const
```

AST · строки 2545–2549

```
2548 Возвращает _proto_TypeTraits::Get(id.number(), _impl_._extensions_, id.default_value())
```

<a id="sym-1882944"></a>

## google::protobuf::FeatureSet::GetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2554 · function

```
_proto_TypeTraits::Singular::ConstType google::protobuf::FeatureSet::GetExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id) const
```

AST · строки 2554–2559

```
2558 Возвращает _proto_TypeTraits::Get(id.number(), _impl_._extensions_, id.default_value())
```

<a id="sym-1882945"></a>

## google::protobuf::FeatureSet::MutableExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2563 · function

```
_proto_TypeTraits::Singular::MutableType google::protobuf::FeatureSet::MutableExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id)
```

AST · строки 2563–2568

```
2567 Возвращает _proto_TypeTraits::Mutable(id.number(), _field_type, &_impl_._extensions_)
```

<a id="sym-1882946"></a>

## google::protobuf::FeatureSet::SetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2572 · function

```
void google::protobuf::FeatureSet::SetExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,typename _proto_TypeTraits::Singular::ConstType value)
```

AST · строки 2572–2577

```
2576 Вызывает _proto_TypeTraits::Set(id.number(), _field_type, value, &_impl_._extensions_)
```

<a id="sym-1882947"></a>

## google::protobuf::FeatureSet::SetAllocatedExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2581 · function

```
void google::protobuf::FeatureSet::SetAllocatedExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,typename _proto_TypeTraits::Singular::MutableType value)
```

AST · строки 2581–2587

```
2585 Вызывает _proto_TypeTraits::SetAllocated(id.number(), _field_type, value, &_impl_._extensions_)
```

<a id="sym-1882948"></a>

## google::protobuf::FeatureSet::UnsafeArenaSetAllocatedExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2590 · function

```
void google::protobuf::FeatureSet::UnsafeArenaSetAllocatedExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,typename _proto_TypeTraits::Singular::MutableType value)
```

AST · строки 2590–2596

```
2594 Вызывает _proto_TypeTraits::UnsafeArenaSetAllocated(id.number(), _field_type, value, &_impl_._extensions_)
```

<a id="sym-1882949"></a>

## google::protobuf::FeatureSet::ReleaseExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2600 · function

```
_proto_TypeTraits::Singular::MutableType google::protobuf::FeatureSet::ReleaseExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id)
```

AST · строки 2600–2603

```
2602 Возвращает _proto_TypeTraits::Release(id.number(), _field_type, &_impl_._extensions_)
```

<a id="sym-1882950"></a>

## google::protobuf::FeatureSet::UnsafeArenaReleaseExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2607 · function

```
_proto_TypeTraits::Singular::MutableType google::protobuf::FeatureSet::UnsafeArenaReleaseExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id)
```

AST · строки 2607–2612

```
2610 Возвращает _proto_TypeTraits::UnsafeArenaRelease(id.number(), _field_type, &_impl_._extensions_)
```

<a id="sym-1882951"></a>

## google::protobuf::FeatureSet::GetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2617 · function

```
_proto_TypeTraits::Repeated::ConstType google::protobuf::FeatureSet::GetExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,int index) const
```

AST · строки 2617–2622

```
2621 Возвращает _proto_TypeTraits::Get(id.number(), _impl_._extensions_, index)
```

<a id="sym-1882952"></a>

## google::protobuf::FeatureSet::GetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2627 · function

```
_proto_TypeTraits::Repeated::ConstType google::protobuf::FeatureSet::GetExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,int index) const
```

AST · строки 2627–2632

```
2631 Возвращает _proto_TypeTraits::Get(id.number(), _impl_._extensions_, index)
```

<a id="sym-1882953"></a>

## google::protobuf::FeatureSet::MutableExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2636 · function

```
_proto_TypeTraits::Repeated::MutableType google::protobuf::FeatureSet::MutableExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,int index)
```

AST · строки 2636–2641

```
2640 Возвращает _proto_TypeTraits::Mutable(id.number(), index, &_impl_._extensions_)
```

<a id="sym-1882954"></a>

## google::protobuf::FeatureSet::SetExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2645 · function

```
void google::protobuf::FeatureSet::SetExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,int index,typename _proto_TypeTraits::Repeated::ConstType value)
```

AST · строки 2645–2650

```
2649 Вызывает _proto_TypeTraits::Set(id.number(), index, value, &_impl_._extensions_)
```

<a id="sym-1882955"></a>

## google::protobuf::FeatureSet::AddExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2654 · function

```
_proto_TypeTraits::Repeated::MutableType google::protobuf::FeatureSet::AddExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id)
```

AST · строки 2654–2661

```
2658 Объявляет — typename _proto_TypeTraits::Repeated::MutableType to_add = _proto_TypeTraits::Add(id.number(), _field_type, &_impl_._extensions_);
2660 Возвращает to_add
```

<a id="sym-1882956"></a>

## google::protobuf::FeatureSet::AddExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2665 · function

```
void google::protobuf::FeatureSet::AddExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id,typename _proto_TypeTraits::Repeated::ConstType value)
```

AST · строки 2665–2671

```
2669 Вызывает _proto_TypeTraits::Add(id.number(), _field_type, _is_packed, value, &_impl_._extensions_)
```

<a id="sym-1882957"></a>

## google::protobuf::FeatureSet::GetRepeatedExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2676 · function

```
const typename _proto_TypeTraits::Repeated::RepeatedFieldType & google::protobuf::FeatureSet::GetRepeatedExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id) const
```

AST · строки 2676–2681

```
2680 Возвращает _proto_TypeTraits::GetRepeated(id.number(), _impl_._extensions_)
```

<a id="sym-1882958"></a>

## google::protobuf::FeatureSet::MutableRepeatedExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2686 · function

```
_proto_TypeTraits::Repeated::RepeatedFieldType * PROTOBUF_NONNULL google::protobuf::FeatureSet::MutableRepeatedExtension(const::google::protobuf::internal::ExtensionIdentifier<FeatureSet,_proto_TypeTraits,_field_type,_is_packed> & id)
```

AST · строки 2686–2692

```
2690 Возвращает _proto_TypeTraits::MutableRepeated(id.number(), _field_type, _is_packed, &_impl_._extensions_)
```

<a id="sym-1882959"></a>

## google::protobuf::FeatureSet::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2709 · prototype

```
google::protobuf::FeatureSet::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882960"></a>

## google::protobuf::FeatureSet::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2710 · prototype

```
google::protobuf::FeatureSet::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882961"></a>

## google::protobuf::FeatureSet::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2713 · prototype

```
google::protobuf::FeatureSet::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const FeatureSet & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882962"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2739 · function

```
google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration()
```

AST · строки 2739–2739

```
2739 Инициализирует — : ExtensionRangeOptions_Declaration(nullptr)
2739 Пустое тело функции.
```

<a id="sym-1882963"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2743 · function

```
void google::protobuf::ExtensionRangeOptions_Declaration::operator delete(ExtensionRangeOptions_Declaration * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 2743–2746

```
2744 Вызывает SharedDtor(*msg)
2745 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(ExtensionRangeOptions_Declaration))
```

<a id="sym-1882964"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2750 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882965"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2752 · function

```
google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration(const ExtensionRangeOptions_Declaration & from)
```

AST · строки 2752–2752

```
2752 Инициализирует — : ExtensionRangeOptions_Declaration(nullptr, from)
2752 Пустое тело функции.
```

<a id="sym-1882966"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2753 · function

```
google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration(ExtensionRangeOptions_Declaration && from)
```

AST · строки 2753–2754

```
2754 Инициализирует — : ExtensionRangeOptions_Declaration(nullptr, std::move(from))
2754 Пустое тело функции.
```

<a id="sym-1882967"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2755 · function

```
ExtensionRangeOptions_Declaration & google::protobuf::ExtensionRangeOptions_Declaration::operator =(const ExtensionRangeOptions_Declaration & from)
```

Границы Ctags · строки 2755–2758

```
2756 Вызывает CopyFrom(from)
2757 Возвращает *this
```

<a id="sym-1882968"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2759 · function

```
ExtensionRangeOptions_Declaration & google::protobuf::ExtensionRangeOptions_Declaration::operator =(ExtensionRangeOptions_Declaration && from)
```

Границы Ctags · строки 2759–2767

```
2760 Если (this == &from)
2760   Возвращает *this
2761 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
2762   Вызывает InternalSwap(&from)
2763 Иначе
2764   Вызывает CopyFrom(from)
2766 Возвращает *this
```

<a id="sym-1882969"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2769 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::ExtensionRangeOptions_Declaration::unknown_fields() const
```

Границы Ctags · строки 2769–2772

```
2771 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1882970"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2773 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::mutable_unknown_fields()
```

AST · строки 2773–2776

```
2775 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1882971"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2778 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2778–2780

```
2779 Возвращает GetDescriptor()
```

<a id="sym-1882972"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2781 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::GetDescriptor()
```

AST · строки 2781–2783

```
2782 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1882973"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2784 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::GetReflection()
```

AST · строки 2784–2786

```
2785 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1882974"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2787 · function

```
const ExtensionRangeOptions_Declaration & google::protobuf::ExtensionRangeOptions_Declaration::default_instance()
```

Границы Ctags · строки 2787–2790

```
2788 Возвращает *reinterpret_cast<const ExtensionRangeOptions_Declaration*>( &_ExtensionRangeOptions_Declaration_default_instance_)
```

<a id="sym-1882975"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2792 · function

```
void google::protobuf::swap(ExtensionRangeOptions_Declaration & a,ExtensionRangeOptions_Declaration & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 2792–2792

```
2792 Вызывает a.Swap(&b)
```

<a id="sym-1882976"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2793 · function

```
void google::protobuf::ExtensionRangeOptions_Declaration::Swap(ExtensionRangeOptions_Declaration * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 2793–2800

```
2794 Если (other == this)
2794   Завершает вызов без значения
2795 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
2796   Вызывает InternalSwap(other)
2797 Иначе
2798   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1882977"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2801 · function

```
void google::protobuf::ExtensionRangeOptions_Declaration::UnsafeArenaSwap(ExtensionRangeOptions_Declaration * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 2801–2805

```
2802 Если (other == this)
2802   Завершает вызов без значения
2803 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
2804 Вызывает InternalSwap(other)
```

<a id="sym-1882978"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2809 · function

```
ExtensionRangeOptions_Declaration * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 2809–2811

```
2810 Возвращает ::google::protobuf::Message::DefaultConstruct<ExtensionRangeOptions_Declaration>(arena)
```

<a id="sym-1882979"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2813 · prototype

```
void google::protobuf::ExtensionRangeOptions_Declaration::CopyFrom(const ExtensionRangeOptions_Declaration & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2756](symbols-1883.md#sym-1882967) · [строка 2764](symbols-1883.md#sym-1882968)

<a id="sym-1882980"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2815 · function

```
void google::protobuf::ExtensionRangeOptions_Declaration::MergeFrom(const ExtensionRangeOptions_Declaration & from)
```

Передаёт управление ExtensionRangeOptions_Declaration::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 2815–2815

```
2815 Вызывает ExtensionRangeOptions_Declaration::MergeImpl(*this, from)
```

<a id="sym-1882981"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2818 · prototype

```
void google::protobuf::ExtensionRangeOptions_Declaration::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882982"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2822 · function

```
bool google::protobuf::ExtensionRangeOptions_Declaration::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2822–2824

```
2823 Возвращает true
```

<a id="sym-1882983"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2825 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::ExtensionRangeOptions_Declaration::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1882984"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2828 · prototype

```
::size_t google::protobuf::ExtensionRangeOptions_Declaration::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882985"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2829 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882986"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2834 · function

```
::size_t google::protobuf::ExtensionRangeOptions_Declaration::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2834–2834

```
2834 Возвращает ByteSizeLong(*this)
```

<a id="sym-1882987"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2835 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2835–2839

```
2838 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1882988"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2841 · prototype

```
::size_t google::protobuf::ExtensionRangeOptions_Declaration::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882986)

<a id="sym-1882989"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2842 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882987)

<a id="sym-1882990"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2846 · function

```
int google::protobuf::ExtensionRangeOptions_Declaration::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2846–2846

```
2846 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1882991"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2849 · prototype

```
void google::protobuf::ExtensionRangeOptions_Declaration::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882992"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2850 · prototype

```
void google::protobuf::ExtensionRangeOptions_Declaration::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2744](symbols-1883.md#sym-1882963)

<a id="sym-1882993"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2851 · prototype

```
void google::protobuf::ExtensionRangeOptions_Declaration::InternalSwap(ExtensionRangeOptions_Declaration * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2762](symbols-1883.md#sym-1882968) · [строка 2796](symbols-1883.md#sym-1882976) · [строка 2804](symbols-1883.md#sym-1882977)

<a id="sym-1882994"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2855 · function

```
::absl::string_view google::protobuf::ExtensionRangeOptions_Declaration::FullMessageName()
```

AST · строки 2855–2855

```
2855 Возвращает "google.protobuf.ExtensionRangeOptions.Declaration"
```

<a id="sym-1882995"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2858 · prototype

```
google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882996"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2859 · prototype

```
google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const ExtensionRangeOptions_Declaration & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1882997"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2860 · function

```
google::protobuf::ExtensionRangeOptions_Declaration::ExtensionRangeOptions_Declaration(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,ExtensionRangeOptions_Declaration && from)
```

Границы Ctags · строки 2860–2864

```
2863 Записывает в *this значение ::std::move(from)
```

<a id="sym-1882998"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2865 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1882999"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2866 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::ExtensionRangeOptions_Declaration::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1883000"></a>

## google::protobuf::ExtensionRangeOptions_Declaration::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 2869 · prototype

```
auto google::protobuf::ExtensionRangeOptions_Declaration::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

