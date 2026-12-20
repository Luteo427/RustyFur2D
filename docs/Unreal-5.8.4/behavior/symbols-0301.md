# Записи 300001–301000

[По модулям](README.md) · [Предыдущий том](symbols-0300.md) · [Следующий том](symbols-0302.md)

<a id="sym-300001"></a>

## google::protobuf::TextFormat::BaseTextGenerator::PrintLiteral

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 117 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::PrintLiteral(const char (& text)[n])
```

Передаёт управление Print с аргументами text, n - 1. Сам вызов записан как отдельная инструкция.

AST · строки 117–119

```
118 Вызывает Print(text, n - 1)
```

<a id="sym-300002"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::FastFieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 128 · prototype

```
google::protobuf::TextFormat::FastFieldValuePrinter::FastFieldValuePrinter()
```

Вхождение вызова · строки 128–128

```
128 В теле другой функции вызывается FastFieldValuePrinter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300003"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::~FastFieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 129 · prototype

```
google::protobuf::TextFormat::FastFieldValuePrinter::~FastFieldValuePrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-300004"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 130 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintBool(bool val,BaseTextGenerator * generator) const
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-300005"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 131 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt32(int32_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300006"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 132 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt32(uint32_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300007"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 133 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt64(int64_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300008"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 134 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt64(uint64_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300009"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 135 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintFloat(float val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300010"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 136 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintDouble(double val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300011"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 137 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintString(const std::string & val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300012"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 139 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintBytes(const std::string & val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300013"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 141 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintEnum(int32_t val,const std::string & name,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300014"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 143 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName(const Message & message,int field_index,int field_count,const Reflection * reflection,const FieldDescriptor * field,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300015"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 147 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName(const Message & message,const Reflection * reflection,const FieldDescriptor * field,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300016"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageStart

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 151 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageStart(const Message & message,int field_index,int field_count,bool single_line_mode,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300017"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageContent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 159 · prototype

```
bool google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageContent(const Message & message,int field_index,int field_count,bool single_line_mode,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Allows to override the logic on how to print the content of a message.
Return false to use the default printing logic. Note that it is legal for
this function to print something and then return false to use the default
content printing (although at that point it would behave similarly to
PrintMessageStart).
```

<a id="sym-300018"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 162 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageEnd(const Message & message,int field_index,int field_count,bool single_line_mode,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300019"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 167 · prototype

```
google::protobuf::TextFormat::FastFieldValuePrinter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FastFieldValuePrinter)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300020"></a>

## google::protobuf::TextFormat::FieldValuePrinter::FieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 173 · prototype

```
google::protobuf::TextFormat::FieldValuePrinter::FieldValuePrinter()
```

Вхождение вызова · строки 173–173

```
173 В теле другой функции вызывается FieldValuePrinter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300021"></a>

## google::protobuf::TextFormat::FieldValuePrinter::~FieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 174 · prototype

```
google::protobuf::TextFormat::FieldValuePrinter::~FieldValuePrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-300022"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 175 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintBool(bool val) const
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-300023"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 176 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintInt32(int32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300024"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 177 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintUInt32(uint32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300025"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 178 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintInt64(int64_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300026"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 179 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintUInt64(uint64_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300027"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 180 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintFloat(float val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300028"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 181 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintDouble(double val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300029"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 182 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintString(const std::string & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300030"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 183 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintBytes(const std::string & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300031"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 184 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintEnum(int32_t val,const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300032"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 185 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintFieldName(const Message & message,const Reflection * reflection,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300033"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintMessageStart

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 188 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintMessageStart(const Message & message,int field_index,int field_count,bool single_line_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300034"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintMessageEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 191 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintMessageEnd(const Message & message,int field_index,int field_count,bool single_line_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300035"></a>

## google::protobuf::TextFormat::FieldValuePrinter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 197 · prototype

```
google::protobuf::TextFormat::FieldValuePrinter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FieldValuePrinter)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300036"></a>

## google::protobuf::TextFormat::MessagePrinter::MessagePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 202 · function

```
google::protobuf::TextFormat::MessagePrinter::MessagePrinter()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-300037"></a>

## google::protobuf::TextFormat::MessagePrinter::~MessagePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 203 · function

```
google::protobuf::TextFormat::MessagePrinter::~MessagePrinter()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-300038"></a>

## google::protobuf::TextFormat::MessagePrinter::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 204 · prototype

```
void google::protobuf::TextFormat::MessagePrinter::Print(const Message & message,bool single_line_mode,BaseTextGenerator * generator) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-300039"></a>

## google::protobuf::TextFormat::MessagePrinter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 208 · prototype

```
google::protobuf::TextFormat::MessagePrinter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MessagePrinter)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300040"></a>

## google::protobuf::TextFormat::Finder::~Finder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 215 · prototype

```
google::protobuf::TextFormat::Finder::~Finder()
```

Реализация для этой записи пока не установлена.

<a id="sym-300041"></a>

## google::protobuf::TextFormat::Finder::FindExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 220 · prototype

```
const FieldDescriptor * google::protobuf::TextFormat::Finder::FindExtension(Message * message,const std::string & name) const
```

Комментарий исходника

```
Try to find an extension of *message by fully-qualified field
name.  Returns nullptr if no extension is known for this name or number.
The base implementation uses the extensions already known by the message.
```

<a id="sym-300042"></a>

## google::protobuf::TextFormat::Finder::FindExtensionByNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 225 · prototype

```
const FieldDescriptor * google::protobuf::TextFormat::Finder::FindExtensionByNumber(const Descriptor * descriptor,int number) const
```

Комментарий исходника

```
Similar to FindExtension, but uses a Descriptor and the extension number
instead of using a Message and the name when doing the look up.
```

<a id="sym-300043"></a>

## google::protobuf::TextFormat::Finder::FindAnyType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 233 · prototype

```
const Descriptor * google::protobuf::TextFormat::Finder::FindAnyType(const Message & message,const std::string & prefix,const std::string & name) const
```

Комментарий исходника

```
Find the message type for an Any proto.
Returns nullptr if no message is known for this name.
The base implementation only accepts prefixes of type.googleprod.com/ or
type.googleapis.com/, and searches the DescriptorPool of the parent
message.
```

<a id="sym-300044"></a>

## google::protobuf::TextFormat::Finder::FindExtensionFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 240 · prototype

```
MessageFactory * google::protobuf::TextFormat::Finder::FindExtensionFactory(const FieldDescriptor * field) const
```

Комментарий исходника

```
Find the message factory for the given extension field. This can be used
to generalize the Parser to add extension fields to a message in the same
way as the "input" message for the Parser.
```

<a id="sym-300045"></a>

## google::protobuf::TextFormat::Printer::Printer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 248 · prototype

```
google::protobuf::TextFormat::Printer::Printer()
```

Вхождение вызова · строки 248–248

```
248 В теле другой функции вызывается Printer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300046"></a>

## google::protobuf::TextFormat::Printer::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 251 · prototype

```
bool google::protobuf::TextFormat::Printer::Print(const Message & message,io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Like TextFormat::Print
```

<a id="sym-300047"></a>

## google::protobuf::TextFormat::Printer::PrintUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 253 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintUnknownFields(const UnknownFieldSet & unknown_fields,io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Like TextFormat::PrintUnknownFields
```

<a id="sym-300048"></a>

## google::protobuf::TextFormat::Printer::PrintToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 256 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintToString(const Message & message,std::string * output) const
```

Комментарий исходника

```
Like TextFormat::PrintToString
```

<a id="sym-300049"></a>

## google::protobuf::TextFormat::Printer::PrintUnknownFieldsToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 258 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintUnknownFieldsToString(const UnknownFieldSet & unknown_fields,std::string * output) const
```

Комментарий исходника

```
Like TextFormat::PrintUnknownFieldsToString
```

<a id="sym-300050"></a>

## google::protobuf::TextFormat::Printer::PrintFieldValueToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 261 · prototype

```
void google::protobuf::TextFormat::Printer::PrintFieldValueToString(const Message & message,const FieldDescriptor * field,int index,std::string * output) const
```

Комментарий исходника

```
Like TextFormat::PrintFieldValueToString
```

<a id="sym-300051"></a>

## google::protobuf::TextFormat::Printer::SetInitialIndentLevel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 267 · function

```
void google::protobuf::TextFormat::Printer::SetInitialIndentLevel(int indent_level)
```

Выполняет присваивание initial_indent_level_ из indent_level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–269

```
268 Записывает в initial_indent_level_ значение indent_level
```

<a id="sym-300052"></a>

## google::protobuf::TextFormat::Printer::SetSingleLineMode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 273 · function

```
void google::protobuf::TextFormat::Printer::SetSingleLineMode(bool single_line_mode)
```

Выполняет присваивание single_line_mode_ из single_line_mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 273–275

```
274 Записывает в single_line_mode_ значение single_line_mode
```

<a id="sym-300053"></a>

## google::protobuf::TextFormat::Printer::IsInSingleLineMode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 277 · function

```
bool google::protobuf::TextFormat::Printer::IsInSingleLineMode() const
```

AST · строки 277–277

```
277 Возвращает single_line_mode_
```

<a id="sym-300054"></a>

## google::protobuf::TextFormat::Printer::SetUseFieldNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 280 · function

```
void google::protobuf::TextFormat::Printer::SetUseFieldNumber(bool use_field_number)
```

Выполняет присваивание use_field_number_ из use_field_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–282

```
281 Записывает в use_field_number_ значение use_field_number
```

<a id="sym-300055"></a>

## google::protobuf::TextFormat::Printer::SetUseShortRepeatedPrimitives

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 289 · function

```
void google::protobuf::TextFormat::Printer::SetUseShortRepeatedPrimitives(bool use_short_repeated_primitives)
```

Выполняет присваивание use_short_repeated_primitives_ из use_short_repeated_primitives. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–291

```
290 Записывает в use_short_repeated_primitives_ значение use_short_repeated_primitives
```

<a id="sym-300056"></a>

## google::protobuf::TextFormat::Printer::SetUseUtf8StringEscaping

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 297 · prototype

```
void google::protobuf::TextFormat::Printer::SetUseUtf8StringEscaping(bool as_utf8)
```

Комментарий исходника

```
Set true to output UTF-8 instead of ASCII.  The only difference
is that bytes >= 0x80 in string fields will not be escaped,
because they are assumed to be part of UTF-8 multi-byte
sequences. This will change the default FastFieldValuePrinter.
```

<a id="sym-300057"></a>

## google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 302 · prototype

```
void google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter(const FastFieldValuePrinter * printer)
```

Комментарий исходника

```
Set the default FastFieldValuePrinter that is used for all fields that
don't have a field-specific printer registered.
Takes ownership of the printer.
```

<a id="sym-300058"></a>

## google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 305 · prototype

```
PROTOBUF_DEPRECATED_MSG ("Please use FastFieldValuePrinter")void google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter(const FieldValuePrinter * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-300059"></a>

## google::protobuf::TextFormat::Printer::SetHideUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 313 · function

```
void google::protobuf::TextFormat::Printer::SetHideUnknownFields(bool hide)
```

Выполняет присваивание hide_unknown_fields_ из hide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–313

```
313 Записывает в hide_unknown_fields_ значение hide
```

<a id="sym-300060"></a>

## google::protobuf::TextFormat::Printer::SetPrintMessageFieldsInIndexOrder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 320 · function

```
void google::protobuf::TextFormat::Printer::SetPrintMessageFieldsInIndexOrder(bool print_message_fields_in_index_order)
```

Выполняет присваивание print_message_fields_in_index_order_ из print_message_fields_in_index_order. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–324

```
322 Записывает в print_message_fields_in_index_order_ значение print_message_fields_in_index_order
```

<a id="sym-300061"></a>

## google::protobuf::TextFormat::Printer::SetExpandAny

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 333 · function

```
void google::protobuf::TextFormat::Printer::SetExpandAny(bool expand)
```

Выполняет присваивание expand_any_ из expand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–333

```
333 Записывает в expand_any_ значение expand
```

<a id="sym-300062"></a>

## google::protobuf::TextFormat::Printer::SetFinder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 336 · function

```
void google::protobuf::TextFormat::Printer::SetFinder(const Finder * finder)
```

Выполняет присваивание finder_ из finder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–336

```
336 Записывает в finder_ значение finder
```

<a id="sym-300063"></a>

## google::protobuf::TextFormat::Printer::SetTruncateStringFieldLongerThan

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 345 · function

```
void google::protobuf::TextFormat::Printer::SetTruncateStringFieldLongerThan(const int64_t truncate_string_field_longer_than)
```

Выполняет присваивание truncate_string_field_longer_than_ из truncate_string_field_longer_than. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 345–348

```
347 Записывает в truncate_string_field_longer_than_ значение truncate_string_field_longer_than
```

<a id="sym-300064"></a>

## google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 355 · prototype

```
bool google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter(const FieldDescriptor * field,const FastFieldValuePrinter * printer)
```

Комментарий исходника

```
Register a custom field-specific FastFieldValuePrinter for fields
with a particular FieldDescriptor.
Returns "true" if the registration succeeded, or "false", if there is
already a printer for that FieldDescriptor.
Takes ownership of the printer on successful registration.
```

<a id="sym-300065"></a>

## google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 359 · prototype

```
PROTOBUF_DEPRECATED_MSG ("Please use FastFieldValuePrinter")bool google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter(const FieldDescriptor * field,const FieldValuePrinter * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-300066"></a>

## google::protobuf::TextFormat::Printer::RegisterMessagePrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 366 · prototype

```
bool google::protobuf::TextFormat::Printer::RegisterMessagePrinter(const Descriptor * descriptor,const MessagePrinter * printer)
```

Комментарий исходника

```
Register a custom message-specific MessagePrinter for messages with a
particular Descriptor.
Returns "true" if the registration succeeded, or "false" if there is
already a printer for that Descriptor.
```

<a id="sym-300067"></a>

## google::protobuf::TextFormat::Printer::SetInsertSilentMarker

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 375 · function

```
void google::protobuf::TextFormat::Printer::SetInsertSilentMarker(bool v)
```

Выполняет присваивание insert_silent_marker_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–375

```
375 Записывает в insert_silent_marker_ значение v
```

<a id="sym-300068"></a>

## google::protobuf::TextFormat::Printer::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 393 · prototype

```
void google::protobuf::TextFormat::Printer::Print(const Message & message,TextGenerator * generator) const
```

Комментарий исходника

```
Internal Print method, used for writing to the OutputStream via
the TextGenerator class.
```

<a id="sym-300069"></a>

## google::protobuf::TextFormat::Printer::PrintField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 396 · prototype

```
void google::protobuf::TextFormat::Printer::PrintField(const Message & message,const Reflection * reflection,const FieldDescriptor * field,TextGenerator * generator) const
```

Комментарий исходника

```
Print a single field.
```

<a id="sym-300070"></a>

## google::protobuf::TextFormat::Printer::PrintShortRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 401 · prototype

```
void google::protobuf::TextFormat::Printer::PrintShortRepeatedField(const Message & message,const Reflection * reflection,const FieldDescriptor * field,TextGenerator * generator) const
```

Комментарий исходника

```
Print a repeated primitive field in short form.
```

<a id="sym-300071"></a>

## google::protobuf::TextFormat::Printer::PrintFieldName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 408 · prototype

```
void google::protobuf::TextFormat::Printer::PrintFieldName(const Message & message,int field_index,int field_count,const Reflection * reflection,const FieldDescriptor * field,TextGenerator * generator) const
```

Комментарий исходника

```
Print the name of a field -- i.e. everything that comes before the
':' for a single name/value pair.
```

<a id="sym-300072"></a>

## google::protobuf::TextFormat::Printer::PrintFieldValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 415 · prototype

```
void google::protobuf::TextFormat::Printer::PrintFieldValue(const Message & message,const Reflection * reflection,const FieldDescriptor * field,int index,TextGenerator * generator) const
```

Комментарий исходника

```
Outputs a textual representation of the value of the field supplied on
the message supplied or the default value if not set.
```

<a id="sym-300073"></a>

## google::protobuf::TextFormat::Printer::PrintUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 422 · prototype

```
void google::protobuf::TextFormat::Printer::PrintUnknownFields(const UnknownFieldSet & unknown_fields,TextGenerator * generator,int recursion_budget) const
```

Комментарий исходника

```
Print the fields in an UnknownFieldSet.  They are printed by tag number
only.  Embedded messages are heuristically identified by attempting to
parse them (subject to the recursion budget).
```

<a id="sym-300074"></a>

## google::protobuf::TextFormat::Printer::PrintAny

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 426 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintAny(const Message & message,TextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300075"></a>

## google::protobuf::TextFormat::Printer::GetFieldPrinter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 428 · function

```
const FastFieldValuePrinter * google::protobuf::TextFormat::Printer::GetFieldPrinter(const FieldDescriptor * field) const
```

AST · строки 428–433

```
430 Объявляет — auto it = custom_printers_.find(field);
431 Возвращает it == custom_printers_.end() ? default_field_value_printer_.get() : it->second.get()
```

<a id="sym-300076"></a>

## google::protobuf::TextFormat::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 473 · prototype

```
bool google::protobuf::TextFormat::Parse(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Parses a text-format protocol message from the given input stream to
the given message object. This function parses the human-readable format
written by Print(). Returns true on success. The message is cleared first,
even if the function fails -- See Merge() to avoid this behavior.

Example input: "user {\n id: 123 extra { gender: MALE language: 'en' }\n}"

One use for this function is parsing handwritten strings in test code.
Another use is to parse the output from google::protobuf::Message::DebugString()
(or ShortDebugString()), because these functions output using
google::protobuf::TextFormat::Print().

If you would like to read a protocol buffer serialized in the
(non-human-readable) binary wire format, see
google::protobuf::MessageLite::ParseFromString().
```

<a id="sym-300077"></a>

## google::protobuf::TextFormat::ParseFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 475 · prototype

```
bool google::protobuf::TextFormat::ParseFromString(ConstStringParam input,Message * output)
```

Комментарий исходника

```
Like Parse(), but reads directly from a string.
```

<a id="sym-300078"></a>

## google::protobuf::TextFormat::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 479 · prototype

```
bool google::protobuf::TextFormat::Merge(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Like Parse(), but the data is merged into the given message, as if
using Message::MergeFrom().
```

<a id="sym-300079"></a>

## google::protobuf::TextFormat::MergeFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 481 · prototype

```
bool google::protobuf::TextFormat::MergeFromString(ConstStringParam input,Message * output)
```

Комментарий исходника

```
Like Merge(), but reads directly from a string.
```

<a id="sym-300080"></a>

## google::protobuf::TextFormat::ParseFieldValueFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 486 · prototype

```
bool google::protobuf::TextFormat::ParseFieldValueFromString(const std::string & input,const FieldDescriptor * field,Message * message)
```

Комментарий исходника

```
Parse the given text as a single field value and store it into the
given field of the given message. If the field is a repeated field,
the new value will be added to the end
```

<a id="sym-300081"></a>

## google::protobuf::TextFormat::ParseLocation::ParseLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 495 · function

```
google::protobuf::TextFormat::ParseLocation::ParseLocation()
```

AST · строки 495–495

```
495 Инициализирует — : line(-1), column(-1)
495 Пустое тело функции.
```

<a id="sym-300082"></a>

## google::protobuf::TextFormat::ParseLocation::ParseLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 496 · function

```
google::protobuf::TextFormat::ParseLocation::ParseLocation(int line_param,int column_param)
```

AST · строки 496–497

```
497 Инициализирует — : line(line_param), column(column_param)
497 Пустое тело функции.
```

<a id="sym-300083"></a>

## google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 505 · function

```
google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange()
```

AST · строки 505–505

```
505 Инициализирует — : start(), end()
505 Пустое тело функции.
```

<a id="sym-300084"></a>

## google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 506 · function

```
google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange(ParseLocation start_param,ParseLocation end_param)
```

AST · строки 506–507

```
507 Инициализирует — : start(start_param), end(end_param)
507 Пустое тело функции.
```

<a id="sym-300085"></a>

## google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 514 · prototype

```
google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree()
```

Явное объявление · строки 514–514

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-300086"></a>

## google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 515 · prototype

```
google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree(const ParseInfoTree &)
```

Явное объявление · строки 515–515

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-300087"></a>

## google::protobuf::TextFormat::ParseInfoTree::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 516 · prototype

```
ParseInfoTree & google::protobuf::TextFormat::ParseInfoTree::operator =(const ParseInfoTree &)
```

Явное объявление · строки 516–516

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-300088"></a>

## google::protobuf::TextFormat::ParseInfoTree::GetLocationRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 521 · prototype

```
ParseLocationRange google::protobuf::TextFormat::ParseInfoTree::GetLocationRange(const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
Returns the parse location range for index-th value of the field in
the parsed text. If none exists, returns a location with start and end
line -1. Index should be -1 for not-repeated fields.
```

<a id="sym-300089"></a>

## google::protobuf::TextFormat::ParseInfoTree::GetLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 527 · function

```
ParseLocation google::protobuf::TextFormat::ParseInfoTree::GetLocation(const FieldDescriptor * field,int index) const
```

AST · строки 527–529

```
528 Возвращает GetLocationRange(field, index).start
```

<a id="sym-300090"></a>

## google::protobuf::TextFormat::ParseInfoTree::GetTreeForNested

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 534 · prototype

```
ParseInfoTree * google::protobuf::TextFormat::ParseInfoTree::GetTreeForNested(const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
Returns the parse info tree for the given field, which must be a message
type. The nested information tree is owned by the root tree and will be
deleted when it is deleted.
```

<a id="sym-300091"></a>

## google::protobuf::TextFormat::ParseInfoTree::RecordLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 542 · prototype

```
void google::protobuf::TextFormat::ParseInfoTree::RecordLocation(const FieldDescriptor * field,ParseLocationRange range)
```

Комментарий исходника

```
Records the starting and ending locations of a single value for a field.
```

<a id="sym-300092"></a>

## google::protobuf::TextFormat::ParseInfoTree::CreateNested

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 545 · prototype

```
ParseInfoTree * google::protobuf::TextFormat::ParseInfoTree::CreateNested(const FieldDescriptor * field)
```

Комментарий исходника

```
Create and records a nested tree for a nested message field.
```

<a id="sym-300093"></a>

## google::protobuf::TextFormat::Parser::Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 564 · prototype

```
google::protobuf::TextFormat::Parser::Parser()
```

Вхождение вызова · строки 564–564

```
564 В теле другой функции вызывается Parser(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300094"></a>

## google::protobuf::TextFormat::Parser::~Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 565 · prototype

```
google::protobuf::TextFormat::Parser::~Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-300095"></a>

## google::protobuf::TextFormat::Parser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 568 · prototype

```
bool google::protobuf::TextFormat::Parser::Parse(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Like TextFormat::Parse().
```

<a id="sym-300096"></a>

## google::protobuf::TextFormat::Parser::ParseFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 570 · prototype

```
bool google::protobuf::TextFormat::Parser::ParseFromString(ConstStringParam input,Message * output)
```

Комментарий исходника

```
Like TextFormat::ParseFromString().
```

<a id="sym-300097"></a>

## google::protobuf::TextFormat::Parser::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 572 · prototype

```
bool google::protobuf::TextFormat::Parser::Merge(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Like TextFormat::Merge().
```

<a id="sym-300098"></a>

## google::protobuf::TextFormat::Parser::MergeFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 574 · prototype

```
bool google::protobuf::TextFormat::Parser::MergeFromString(ConstStringParam input,Message * output)
```

Комментарий исходника

```
Like TextFormat::MergeFromString().
```

<a id="sym-300099"></a>

## google::protobuf::TextFormat::Parser::RecordErrorsTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 578 · function

```
void google::protobuf::TextFormat::Parser::RecordErrorsTo(io::ErrorCollector * error_collector)
```

Выполняет присваивание error_collector_ из error_collector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–580

```
579 Записывает в error_collector_ значение error_collector
```

<a id="sym-300100"></a>

## google::protobuf::TextFormat::Parser::SetFinder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 585 · function

```
void google::protobuf::TextFormat::Parser::SetFinder(const Finder * finder)
```

Выполняет присваивание finder_ из finder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 585–585

```
585 Записывает в finder_ значение finder
```

<a id="sym-300101"></a>

## google::protobuf::TextFormat::Parser::WriteLocationsTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 590 · function

```
void google::protobuf::TextFormat::Parser::WriteLocationsTo(ParseInfoTree * tree)
```

Выполняет присваивание parse_info_tree_ из tree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 590–590

```
590 Записывает в parse_info_tree_ значение tree
```

<a id="sym-300102"></a>

## google::protobuf::TextFormat::Parser::AllowPartialMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 594 · function

```
void google::protobuf::TextFormat::Parser::AllowPartialMessage(bool allow)
```

Выполняет присваивание allow_partial_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 594–594

```
594 Записывает в allow_partial_ значение allow
```

<a id="sym-300103"></a>

## google::protobuf::TextFormat::Parser::AllowCaseInsensitiveField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 600 · function

```
void google::protobuf::TextFormat::Parser::AllowCaseInsensitiveField(bool allow)
```

Выполняет присваивание allow_case_insensitive_field_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 600–602

```
601 Записывает в allow_case_insensitive_field_ значение allow
```

<a id="sym-300104"></a>

## google::protobuf::TextFormat::Parser::ParseFieldValueFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 605 · prototype

```
bool google::protobuf::TextFormat::Parser::ParseFieldValueFromString(const std::string & input,const FieldDescriptor * field,Message * output)
```

Комментарий исходника

```
Like TextFormat::ParseFieldValueFromString
```

<a id="sym-300105"></a>

## google::protobuf::TextFormat::Parser::AllowUnknownExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 616 · function

```
void google::protobuf::TextFormat::Parser::AllowUnknownExtension(bool allow)
```

Выполняет присваивание allow_unknown_extension_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 616–616

```
616 Записывает в allow_unknown_extension_ значение allow
```

<a id="sym-300106"></a>

## google::protobuf::TextFormat::Parser::AllowUnknownField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 625 · function

```
void google::protobuf::TextFormat::Parser::AllowUnknownField(bool allow)
```

Выполняет присваивание allow_unknown_field_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 625–625

```
625 Записывает в allow_unknown_field_ значение allow
```

<a id="sym-300107"></a>

## google::protobuf::TextFormat::Parser::AllowFieldNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 628 · function

```
void google::protobuf::TextFormat::Parser::AllowFieldNumber(bool allow)
```

Выполняет присваивание allow_field_number_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 628–628

```
628 Записывает в allow_field_number_ значение allow
```

<a id="sym-300108"></a>

## google::protobuf::TextFormat::Parser::SetRecursionLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 632 · function

```
void google::protobuf::TextFormat::Parser::SetRecursionLimit(int limit)
```

Выполняет присваивание recursion_limit_ из limit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 632–632

```
632 Записывает в recursion_limit_ значение limit
```

<a id="sym-300109"></a>

## google::protobuf::TextFormat::Parser::MergeUsingImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 641 · prototype

```
bool google::protobuf::TextFormat::Parser::MergeUsingImpl(io::ZeroCopyInputStream * input,Message * output,ParserImpl * parser_impl)
```

Комментарий исходника

```
Like TextFormat::Merge().  The provided implementation is used
to do the parsing.
```

<a id="sym-300110"></a>

## google::protobuf::TextFormat::RecordLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 664 · prototype

```
void google::protobuf::TextFormat::RecordLocation(ParseInfoTree * info_tree,const FieldDescriptor * field,ParseLocationRange location)
```

[Разбор связанной реализации](symbols-0301.md#sym-300113)

Комментарий исходника

```
Hack: ParseInfoTree declares TextFormat as a friend which should extend
the friendship to TextFormat::Parser::ParserImpl, but unfortunately some
old compilers (e.g. GCC 3.4.6) don't implement this correctly. We provide
helpers for ParserImpl to call methods of ParseInfoTree.
```

<a id="sym-300111"></a>

## google::protobuf::TextFormat::CreateNested

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 667 · prototype

```
ParseInfoTree * google::protobuf::TextFormat::CreateNested(ParseInfoTree * info_tree,const FieldDescriptor * field)
```

[Разбор связанной реализации](symbols-0301.md#sym-300114)

<a id="sym-300112"></a>

## google::protobuf::TextFormat::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 670 · prototype

```
google::protobuf::TextFormat::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(TextFormat)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300113"></a>

## google::protobuf::TextFormat::RecordLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 673 · function

```
void google::protobuf::TextFormat::RecordLocation(ParseInfoTree * info_tree,const FieldDescriptor * field,ParseLocationRange location)
```

Передаёт управление info_tree->RecordLocation с аргументами field, location. Сам вызов записан как отдельная инструкция.

AST · строки 673–677

```
676 Вызывает info_tree->RecordLocation(field, location)
```

<a id="sym-300114"></a>

## google::protobuf::TextFormat::CreateNested

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 679 · function

```
TextFormat::ParseInfoTree * google::protobuf::TextFormat::CreateNested(ParseInfoTree * info_tree,const FieldDescriptor * field)
```

Возвращает результат info_tree->CreateNested с аргументами field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает info_tree->CreateNested(field)
```

<a id="sym-300115"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 53 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Timestamp * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-300116"></a>

## Timestamp::Timestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 62 · function

```
Timestamp::Timestamp()
```

AST · строки 62–62

```
62 Инициализирует — : Timestamp(nullptr)
62 Пустое тело функции.
```

<a id="sym-300117"></a>

## Timestamp::Timestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 64 · prototype

```
PROTOBUF_CONSTEXPR Timestamp::Timestamp(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-300118"></a>

## Timestamp::Timestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 66 · prototype

```
Timestamp::Timestamp(const Timestamp & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300119"></a>

## Timestamp::Timestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 67 · function

```
Timestamp::Timestamp(Timestamp && from)
```

AST · строки 67–70

```
68 Инициализирует — : Timestamp()
69 Записывает в *this значение ::std::move(from)
```

<a id="sym-300120"></a>

## Timestamp::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 72 · function

```
Timestamp & Timestamp::operator =(const Timestamp & from)
```

Границы Ctags · строки 72–75

```
73 Вызывает CopyFrom(from)
74 Возвращает *this
```

<a id="sym-300121"></a>

## Timestamp::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 76 · function

```
Timestamp & Timestamp::operator =(Timestamp && from)
```

Границы Ctags с фрагментами · строки 76–88

```
77 Если (this == &from)
77   Возвращает *this
78 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
83   Вызывает InternalSwap(&from)
84 Иначе
85   Вызывает CopyFrom(from)
87 Возвращает *this
```

<a id="sym-300122"></a>

## Timestamp::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 90 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Timestamp::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает GetDescriptor()
```

<a id="sym-300123"></a>

## Timestamp::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 93 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Timestamp::GetDescriptor()
```

AST · строки 93–95

```
94 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-300124"></a>

## Timestamp::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 96 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Timestamp::GetReflection()
```

AST · строки 96–98

```
97 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-300125"></a>

## Timestamp::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 99 · function

```
const Timestamp & Timestamp::default_instance()
```

Границы Ctags · строки 99–101

```
100 Возвращает *internal_default_instance()
```

<a id="sym-300126"></a>

## Timestamp::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 102 · function

```
const Timestamp * Timestamp::internal_default_instance()
```

AST · строки 102–105

```
103 Возвращает reinterpret_cast<const Timestamp*>( &_Timestamp_default_instance_)
```

<a id="sym-300127"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 109 · function

```
void swap(Timestamp & a,Timestamp & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает a.Swap(&b)
```

<a id="sym-300128"></a>

## Timestamp::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 112 · function

```
void Timestamp::Swap(Timestamp * other)
```

Текст тела в диапазоне Ctags · строки 112–124

```
113 Условие в исходнике — if (other == this) return;
114 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
115 Условие в исходнике — if (GetOwningArena() != nullptr &&
116 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
117 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
118 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
119 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
120 Строка реализации — InternalSwap(other);
121 Строка реализации — } else {
122 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-300129"></a>

## Timestamp::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 125 · function

```
void Timestamp::UnsafeArenaSwap(Timestamp * other)
```

AST · строки 125–129

```
126 Если (other == this)
126   Завершает вызов без значения
127 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
128 Вызывает InternalSwap(other)
```

<a id="sym-300130"></a>

## Timestamp::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 133 · function

```
Timestamp * Timestamp::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 133–135

```
134 Возвращает CreateMaybeMessage<Timestamp>(arena)
```

<a id="sym-300131"></a>

## Timestamp::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 137 · prototype

```
void Timestamp::CopyFrom(const Timestamp & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 73](symbols-0301.md#sym-300120) · [строка 85](symbols-0301.md#sym-300121)

<a id="sym-300132"></a>

## Timestamp::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 139 · prototype

```
void Timestamp::MergeFrom(const Timestamp & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300133"></a>

## Timestamp::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 141 · prototype

```
void Timestamp::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300134"></a>

## Timestamp::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 143 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Timestamp::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-300135"></a>

## Timestamp::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 144 · prototype

```
bool Timestamp::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300136"></a>

## Timestamp::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 146 · prototype

```
size_t Timestamp::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300137"></a>

## Timestamp::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 147 · prototype

```
const char * Timestamp::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300138"></a>

## Timestamp::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 148 · prototype

```
uint8_t * Timestamp::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300139"></a>

## Timestamp::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 150 · function

```
int Timestamp::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает _cached_size_.Get()
```

<a id="sym-300140"></a>

## Timestamp::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 153 · prototype

```
void Timestamp::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300141"></a>

## Timestamp::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 154 · prototype

```
void Timestamp::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300142"></a>

## Timestamp::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 155 · prototype

```
void Timestamp::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300143"></a>

## Timestamp::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 156 · prototype

```
void Timestamp::InternalSwap(Timestamp * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-0301.md#sym-300121) · [строка 128](symbols-0301.md#sym-300129)

<a id="sym-300144"></a>

## Timestamp::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 160 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Timestamp::FullMessageName()
```

AST · строки 160–162

```
161 Возвращает "google.protobuf.Timestamp"
```

<a id="sym-300145"></a>

## Timestamp::Timestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 164 · prototype

```
Timestamp::Timestamp(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-300146"></a>

## Timestamp::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 169 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Timestamp::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300147"></a>

## Timestamp::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 171 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Timestamp::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300148"></a>

## Timestamp::clear_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 182 · prototype

```
void Timestamp::clear_seconds()
```

[Разбор связанной реализации](symbols-0301.md#sym-300158)

Комментарий исходника

```
int64 seconds = 1;
```

<a id="sym-300149"></a>

## Timestamp::seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 183 · prototype

```
int64_t Timestamp::seconds() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300160)

<a id="sym-300150"></a>

## Timestamp::set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 184 · prototype

```
void Timestamp::set_seconds(int64_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300162)

<a id="sym-300151"></a>

## Timestamp::_internal_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 186 · prototype

```
int64_t Timestamp::_internal_seconds() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300159)

<a id="sym-300152"></a>

## Timestamp::_internal_set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 187 · prototype

```
void Timestamp::_internal_set_seconds(int64_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300161)

<a id="sym-300153"></a>

## Timestamp::clear_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 191 · prototype

```
void Timestamp::clear_nanos()
```

[Разбор связанной реализации](symbols-0301.md#sym-300163)

Комментарий исходника

```
int32 nanos = 2;
```

<a id="sym-300154"></a>

## Timestamp::nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 192 · prototype

```
int32_t Timestamp::nanos() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300165)

<a id="sym-300155"></a>

## Timestamp::set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 193 · prototype

```
void Timestamp::set_nanos(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300167)

<a id="sym-300156"></a>

## Timestamp::_internal_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 195 · prototype

```
int32_t Timestamp::_internal_nanos() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300164)

<a id="sym-300157"></a>

## Timestamp::_internal_set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 196 · prototype

```
void Timestamp::_internal_set_nanos(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300166)

<a id="sym-300158"></a>

## Timestamp::clear_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 223 · function

```
void Timestamp::clear_seconds()
```

AST · строки 223–225

```
224 Записывает в seconds_ значение int64_t{0}
```

<a id="sym-300159"></a>

## Timestamp::_internal_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 226 · function

```
int64_t Timestamp::_internal_seconds() const
```

AST · строки 226–228

```
227 Возвращает seconds_
```

<a id="sym-300160"></a>

## Timestamp::seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 229 · function

```
int64_t Timestamp::seconds() const
```

Возвращает результат _internal_seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает _internal_seconds()
```

<a id="sym-300161"></a>

## Timestamp::_internal_set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 233 · function

```
void Timestamp::_internal_set_seconds(int64_t value)
```

Выполняет присваивание seconds_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в seconds_ значение value
```

<a id="sym-300162"></a>

## Timestamp::set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 237 · function

```
void Timestamp::set_seconds(int64_t value)
```

Передаёт управление _internal_set_seconds с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
238 Вызывает _internal_set_seconds(value)
```

<a id="sym-300163"></a>

## Timestamp::clear_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 243 · function

```
void Timestamp::clear_nanos()
```

Выполняет присваивание nanos_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–245

```
244 Записывает в nanos_ значение 0
```

<a id="sym-300164"></a>

## Timestamp::_internal_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 246 · function

```
int32_t Timestamp::_internal_nanos() const
```

AST · строки 246–248

```
247 Возвращает nanos_
```

<a id="sym-300165"></a>

## Timestamp::nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 249 · function

```
int32_t Timestamp::nanos() const
```

Возвращает результат _internal_nanos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает _internal_nanos()
```

<a id="sym-300166"></a>

## Timestamp::_internal_set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 253 · function

```
void Timestamp::_internal_set_nanos(int32_t value)
```

Выполняет присваивание nanos_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в nanos_ значение value
```

<a id="sym-300167"></a>

## Timestamp::set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/timestamp.pb.h, строка 257 · function

```
void Timestamp::set_nanos(int32_t value)
```

Передаёт управление _internal_set_nanos с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
258 Вызывает _internal_set_nanos(value)
```

<a id="sym-300168"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 68 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Enum * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-300169"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 69 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::EnumValue * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-300170"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 70 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Field * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-300171"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 71 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Option * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-300172"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 72 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Type * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-300173"></a>

## Field_Kind_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 99 · prototype

```
PROTOBUF_EXPORT bool Field_Kind_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300174"></a>

## Field_Kind_descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 104 · prototype

```
PROTOBUF_EXPORT const::PROTOBUF_NAMESPACE_ID::EnumDescriptor * Field_Kind_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300175"></a>

## Field_Kind_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 106 · function

```
const std::string & Field_Kind_Name(T enum_t_value)
```

Границы Ctags · строки 106–112

```
107 Операция — static_assert(::std::is_same<T, Field_Kind>::value || ::std::is_integral<T>::value, "Incorrect type passed to function Field_Kind_Name.");
110 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::NameOfEnum( Field_Kind_descriptor(), enum_t_value)
```

<a id="sym-300176"></a>

## Field_Kind_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 113 · function

```
bool Field_Kind_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,Field_Kind * value)
```

AST · строки 113–117

```
115 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::ParseNamedEnum<Field_Kind>( Field_Kind_descriptor(), name, value)
```

<a id="sym-300177"></a>

## Field_Cardinality_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 126 · prototype

```
PROTOBUF_EXPORT bool Field_Cardinality_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300178"></a>

## Field_Cardinality_descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 131 · prototype

```
PROTOBUF_EXPORT const::PROTOBUF_NAMESPACE_ID::EnumDescriptor * Field_Cardinality_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300179"></a>

## Field_Cardinality_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 133 · function

```
const std::string & Field_Cardinality_Name(T enum_t_value)
```

Границы Ctags · строки 133–139

```
134 Операция — static_assert(::std::is_same<T, Field_Cardinality>::value || ::std::is_integral<T>::value, "Incorrect type passed to function Field_Cardinality_Name.");
137 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::NameOfEnum( Field_Cardinality_descriptor(), enum_t_value)
```

<a id="sym-300180"></a>

## Field_Cardinality_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 140 · function

```
bool Field_Cardinality_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,Field_Cardinality * value)
```

AST · строки 140–144

```
142 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::ParseNamedEnum<Field_Cardinality>( Field_Cardinality_descriptor(), name, value)
```

<a id="sym-300181"></a>

## Syntax_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 151 · prototype

```
PROTOBUF_EXPORT bool Syntax_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300182"></a>

## Syntax_descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 156 · prototype

```
PROTOBUF_EXPORT const::PROTOBUF_NAMESPACE_ID::EnumDescriptor * Syntax_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300183"></a>

## Syntax_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 158 · function

```
const std::string & Syntax_Name(T enum_t_value)
```

Границы Ctags · строки 158–164

```
159 Операция — static_assert(::std::is_same<T, Syntax>::value || ::std::is_integral<T>::value, "Incorrect type passed to function Syntax_Name.");
162 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::NameOfEnum( Syntax_descriptor(), enum_t_value)
```

<a id="sym-300184"></a>

## Syntax_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 165 · function

```
bool Syntax_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,Syntax * value)
```

AST · строки 165–169

```
167 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::ParseNamedEnum<Syntax>( Syntax_descriptor(), name, value)
```

<a id="sym-300185"></a>

## Type::Type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 175 · function

```
Type::Type()
```

AST · строки 175–175

```
175 Инициализирует — : Type(nullptr)
175 Пустое тело функции.
```

<a id="sym-300186"></a>

## Type::Type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 177 · prototype

```
PROTOBUF_CONSTEXPR Type::Type(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-300187"></a>

## Type::Type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 179 · prototype

```
Type::Type(const Type & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300188"></a>

## Type::Type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 180 · function

```
Type::Type(Type && from)
```

AST · строки 180–183

```
181 Инициализирует — : Type()
182 Записывает в *this значение ::std::move(from)
```

<a id="sym-300189"></a>

## Type::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 185 · function

```
Type & Type::operator =(const Type & from)
```

Границы Ctags · строки 185–188

```
186 Вызывает CopyFrom(from)
187 Возвращает *this
```

<a id="sym-300190"></a>

## Type::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 189 · function

```
Type & Type::operator =(Type && from)
```

Границы Ctags с фрагментами · строки 189–201

```
190 Если (this == &from)
190   Возвращает *this
191 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
196   Вызывает InternalSwap(&from)
197 Иначе
198   Вызывает CopyFrom(from)
200 Возвращает *this
```

<a id="sym-300191"></a>

## Type::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 203 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Type::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–205

```
204 Возвращает GetDescriptor()
```

<a id="sym-300192"></a>

## Type::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 206 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Type::GetDescriptor()
```

AST · строки 206–208

```
207 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-300193"></a>

## Type::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 209 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Type::GetReflection()
```

AST · строки 209–211

```
210 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-300194"></a>

## Type::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 212 · function

```
const Type & Type::default_instance()
```

Границы Ctags · строки 212–214

```
213 Возвращает *internal_default_instance()
```

<a id="sym-300195"></a>

## Type::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 215 · function

```
const Type * Type::internal_default_instance()
```

AST · строки 215–218

```
216 Возвращает reinterpret_cast<const Type*>( &_Type_default_instance_)
```

<a id="sym-300196"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 222 · function

```
void swap(Type & a,Type & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 222–224

```
223 Вызывает a.Swap(&b)
```

<a id="sym-300197"></a>

## Type::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 225 · function

```
void Type::Swap(Type * other)
```

Текст тела в диапазоне Ctags · строки 225–237

```
226 Условие в исходнике — if (other == this) return;
227 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
228 Условие в исходнике — if (GetOwningArena() != nullptr &&
229 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
230 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
231 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
232 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
233 Строка реализации — InternalSwap(other);
234 Строка реализации — } else {
235 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-300198"></a>

## Type::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 238 · function

```
void Type::UnsafeArenaSwap(Type * other)
```

AST · строки 238–242

```
239 Если (other == this)
239   Завершает вызов без значения
240 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
241 Вызывает InternalSwap(other)
```

<a id="sym-300199"></a>

## Type::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 246 · function

```
Type * Type::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 246–248

```
247 Возвращает CreateMaybeMessage<Type>(arena)
```

<a id="sym-300200"></a>

## Type::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 250 · prototype

```
void Type::CopyFrom(const Type & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-0301.md#sym-300189) · [строка 198](symbols-0301.md#sym-300190)

<a id="sym-300201"></a>

## Type::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 252 · prototype

```
void Type::MergeFrom(const Type & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300202"></a>

## Type::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 254 · prototype

```
void Type::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300203"></a>

## Type::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 256 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Type::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-300204"></a>

## Type::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 257 · prototype

```
bool Type::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300205"></a>

## Type::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 259 · prototype

```
size_t Type::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300206"></a>

## Type::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 260 · prototype

```
const char * Type::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300207"></a>

## Type::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 261 · prototype

```
uint8_t * Type::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300208"></a>

## Type::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 263 · function

```
int Type::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает _cached_size_.Get()
```

<a id="sym-300209"></a>

## Type::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 266 · prototype

```
void Type::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300210"></a>

## Type::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 267 · prototype

```
void Type::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300211"></a>

## Type::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 268 · prototype

```
void Type::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300212"></a>

## Type::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 269 · prototype

```
void Type::InternalSwap(Type * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-0301.md#sym-300190) · [строка 241](symbols-0301.md#sym-300198)

<a id="sym-300213"></a>

## Type::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 273 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Type::FullMessageName()
```

AST · строки 273–275

```
274 Возвращает "google.protobuf.Type"
```

<a id="sym-300214"></a>

## Type::Type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 277 · prototype

```
Type::Type(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-300215"></a>

## Type::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 282 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Type::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300216"></a>

## Type::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 284 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Type::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300217"></a>

## Type::fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 299 · prototype

```
int Type::fields_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300586)

Комментарий исходника

```
repeated .google.protobuf.Field fields = 2;
```

<a id="sym-300218"></a>

## Type::_internal_fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 301 · prototype

```
int Type::_internal_fields_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300585)

<a id="sym-300219"></a>

## Type::clear_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 303 · prototype

```
void Type::clear_fields()
```

[Разбор связанной реализации](symbols-0301.md#sym-300587)

<a id="sym-300220"></a>

## Type::mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 304 · prototype

```
::PROTOBUF_NAMESPACE_ID::Field * Type::mutable_fields(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300588)

<a id="sym-300221"></a>

## Type::mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 306 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Field> * Type::mutable_fields()
```

[Разбор связанной реализации](symbols-0301.md#sym-300589)

<a id="sym-300222"></a>

## Type::_internal_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 308 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Field & Type::_internal_fields(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300590)

<a id="sym-300223"></a>

## Type::_internal_add_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 309 · prototype

```
::PROTOBUF_NAMESPACE_ID::Field * Type::_internal_add_fields()
```

[Разбор связанной реализации](symbols-0301.md#sym-300592)

<a id="sym-300224"></a>

## Type::fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 311 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Field & Type::fields(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300591)

<a id="sym-300225"></a>

## Type::add_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 312 · prototype

```
::PROTOBUF_NAMESPACE_ID::Field * Type::add_fields()
```

[Разбор связанной реализации](symbols-0301.md#sym-300593)

<a id="sym-300226"></a>

## Type::fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 314 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Field> & Type::fields() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300594)

<a id="sym-300227"></a>

## Type::oneofs_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 317 · prototype

```
int Type::oneofs_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300596)

Комментарий исходника

```
repeated string oneofs = 3;
```

<a id="sym-300228"></a>

## Type::_internal_oneofs_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 319 · prototype

```
int Type::_internal_oneofs_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300595)

<a id="sym-300229"></a>

## Type::clear_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 321 · prototype

```
void Type::clear_oneofs()
```

[Разбор связанной реализации](symbols-0301.md#sym-300597)

<a id="sym-300230"></a>

## Type::oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 322 · prototype

```
const std::string & Type::oneofs(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300600)

<a id="sym-300231"></a>

## Type::mutable_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 323 · prototype

```
std::string * Type::mutable_oneofs(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300601)

<a id="sym-300232"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 324 · prototype

```
void Type::set_oneofs(int index,const std::string & value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300602)

<a id="sym-300233"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 325 · prototype

```
void Type::set_oneofs(int index,std::string && value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300603)

<a id="sym-300234"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 326 · prototype

```
void Type::set_oneofs(int index,const char * value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300604)

<a id="sym-300235"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 327 · prototype

```
void Type::set_oneofs(int index,const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0301.md#sym-300605)

<a id="sym-300236"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 328 · prototype

```
std::string * Type::add_oneofs()
```

[Разбор связанной реализации](symbols-0301.md#sym-300598)

<a id="sym-300237"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 329 · prototype

```
void Type::add_oneofs(const std::string & value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300607)

<a id="sym-300238"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 330 · prototype

```
void Type::add_oneofs(std::string && value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300608)

<a id="sym-300239"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 331 · prototype

```
void Type::add_oneofs(const char * value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300609)

<a id="sym-300240"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 332 · prototype

```
void Type::add_oneofs(const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0301.md#sym-300610)

<a id="sym-300241"></a>

## Type::oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 333 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & Type::oneofs() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300611)

<a id="sym-300242"></a>

## Type::mutable_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 334 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * Type::mutable_oneofs()
```

[Разбор связанной реализации](symbols-0301.md#sym-300612)

<a id="sym-300243"></a>

## Type::_internal_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 336 · prototype

```
const std::string & Type::_internal_oneofs(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300599)

<a id="sym-300244"></a>

## Type::_internal_add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 337 · prototype

```
std::string * Type::_internal_add_oneofs()
```

[Разбор связанной реализации](symbols-0301.md#sym-300606)

<a id="sym-300245"></a>

## Type::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 341 · prototype

```
int Type::options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300614)

Комментарий исходника

```
repeated .google.protobuf.Option options = 4;
```

<a id="sym-300246"></a>

## Type::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 343 · prototype

```
int Type::_internal_options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300613)

<a id="sym-300247"></a>

## Type::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 345 · prototype

```
void Type::clear_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300615)

<a id="sym-300248"></a>

## Type::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 346 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Type::mutable_options(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300616)

<a id="sym-300249"></a>

## Type::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 348 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * Type::mutable_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300617)

<a id="sym-300250"></a>

## Type::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 350 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & Type::_internal_options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300618)

<a id="sym-300251"></a>

## Type::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 351 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Type::_internal_add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300620)

<a id="sym-300252"></a>

## Type::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 353 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & Type::options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300619)

<a id="sym-300253"></a>

## Type::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 354 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Type::add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300621)

<a id="sym-300254"></a>

## Type::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 356 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & Type::options() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300622)

<a id="sym-300255"></a>

## Type::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 359 · prototype

```
void Type::clear_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300576)

Комментарий исходника

```
string name = 1;
```

<a id="sym-300256"></a>

## Type::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 360 · prototype

```
const std::string & Type::name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300577)

<a id="sym-300257"></a>

## Type::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 362 · prototype

```
void Type::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300258"></a>

## Type::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 363 · prototype

```
std::string * Type::mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300579)

<a id="sym-300259"></a>

## Type::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 364 · prototype

```
PROTOBUF_NODISCARD std::string * Type::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-300260"></a>

## Type::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 365 · prototype

```
void Type::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0301.md#sym-300584)

<a id="sym-300261"></a>

## Type::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 367 · prototype

```
const std::string & Type::_internal_name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300580)

<a id="sym-300262"></a>

## Type::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 368 · prototype

```
PROTOBUF_ALWAYS_INLINE void Type::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300263"></a>

## Type::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 369 · prototype

```
std::string * Type::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300582)

<a id="sym-300264"></a>

## Type::has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 373 · prototype

```
bool Type::has_source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300624)

Комментарий исходника

```
.google.protobuf.SourceContext source_context = 5;
```

<a id="sym-300265"></a>

## Type::_internal_has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 375 · prototype

```
bool Type::_internal_has_source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300623)

<a id="sym-300266"></a>

## Type::clear_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 377 · prototype

```
void Type::clear_source_context()
```

Реализация для этой записи пока не установлена.

<a id="sym-300267"></a>

## Type::source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 378 · prototype

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Type::source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300626)

<a id="sym-300268"></a>

## Type::release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 379 · prototype

```
PROTOBUF_NODISCARD::PROTOBUF_NAMESPACE_ID::SourceContext * Type::release_source_context()
```

Реализация для этой записи пока не установлена.

<a id="sym-300269"></a>

## Type::mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 380 · prototype

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Type::mutable_source_context()
```

[Разбор связанной реализации](symbols-0301.md#sym-300631)

<a id="sym-300270"></a>

## Type::set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 381 · prototype

```
void Type::set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

[Разбор связанной реализации](symbols-0301.md#sym-300632)

<a id="sym-300271"></a>

## Type::_internal_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 383 · prototype

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Type::_internal_source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300625)

<a id="sym-300272"></a>

## Type::_internal_mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 384 · prototype

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Type::_internal_mutable_source_context()
```

[Разбор связанной реализации](symbols-0301.md#sym-300630)

<a id="sym-300273"></a>

## Type::unsafe_arena_set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 386 · prototype

```
void Type::unsafe_arena_set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

[Разбор связанной реализации](symbols-0301.md#sym-300627)

<a id="sym-300274"></a>

## Type::unsafe_arena_release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 388 · prototype

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Type::unsafe_arena_release_source_context()
```

[Разбор связанной реализации](symbols-0301.md#sym-300629)

<a id="sym-300275"></a>

## Type::clear_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 391 · prototype

```
void Type::clear_syntax()
```

[Разбор связанной реализации](symbols-0301.md#sym-300633)

Комментарий исходника

```
.google.protobuf.Syntax syntax = 6;
```

<a id="sym-300276"></a>

## Type::syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 392 · prototype

```
::PROTOBUF_NAMESPACE_ID::Syntax Type::syntax() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300635)

<a id="sym-300277"></a>

## Type::set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 393 · prototype

```
void Type::set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300637)

<a id="sym-300278"></a>

## Type::_internal_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 395 · prototype

```
::PROTOBUF_NAMESPACE_ID::Syntax Type::_internal_syntax() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300634)

<a id="sym-300279"></a>

## Type::_internal_set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 396 · prototype

```
void Type::_internal_set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300636)

<a id="sym-300280"></a>

## Field::Field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 420 · function

```
Field::Field()
```

AST · строки 420–420

```
420 Инициализирует — : Field(nullptr)
420 Пустое тело функции.
```

<a id="sym-300281"></a>

## Field::Field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 422 · prototype

```
PROTOBUF_CONSTEXPR Field::Field(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-300282"></a>

## Field::Field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 424 · prototype

```
Field::Field(const Field & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300283"></a>

## Field::Field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 425 · function

```
Field::Field(Field && from)
```

AST · строки 425–428

```
426 Инициализирует — : Field()
427 Записывает в *this значение ::std::move(from)
```

<a id="sym-300284"></a>

## Field::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 430 · function

```
Field & Field::operator =(const Field & from)
```

Границы Ctags · строки 430–433

```
431 Вызывает CopyFrom(from)
432 Возвращает *this
```

<a id="sym-300285"></a>

## Field::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 434 · function

```
Field & Field::operator =(Field && from)
```

Границы Ctags с фрагментами · строки 434–446

```
435 Если (this == &from)
435   Возвращает *this
436 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
441   Вызывает InternalSwap(&from)
442 Иначе
443   Вызывает CopyFrom(from)
445 Возвращает *this
```

<a id="sym-300286"></a>

## Field::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 448 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Field::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–450

```
449 Возвращает GetDescriptor()
```

<a id="sym-300287"></a>

## Field::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 451 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Field::GetDescriptor()
```

AST · строки 451–453

```
452 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-300288"></a>

## Field::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 454 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Field::GetReflection()
```

AST · строки 454–456

```
455 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-300289"></a>

## Field::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 457 · function

```
const Field & Field::default_instance()
```

Границы Ctags · строки 457–459

```
458 Возвращает *internal_default_instance()
```

<a id="sym-300290"></a>

## Field::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 460 · function

```
const Field * Field::internal_default_instance()
```

AST · строки 460–463

```
461 Возвращает reinterpret_cast<const Field*>( &_Field_default_instance_)
```

<a id="sym-300291"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 467 · function

```
void swap(Field & a,Field & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 467–469

```
468 Вызывает a.Swap(&b)
```

<a id="sym-300292"></a>

## Field::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 470 · function

```
void Field::Swap(Field * other)
```

Текст тела в диапазоне Ctags · строки 470–482

```
471 Условие в исходнике — if (other == this) return;
472 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
473 Условие в исходнике — if (GetOwningArena() != nullptr &&
474 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
475 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
476 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
477 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
478 Строка реализации — InternalSwap(other);
479 Строка реализации — } else {
480 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-300293"></a>

## Field::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 483 · function

```
void Field::UnsafeArenaSwap(Field * other)
```

AST · строки 483–487

```
484 Если (other == this)
484   Завершает вызов без значения
485 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
486 Вызывает InternalSwap(other)
```

<a id="sym-300294"></a>

## Field::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 491 · function

```
Field * Field::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 491–493

```
492 Возвращает CreateMaybeMessage<Field>(arena)
```

<a id="sym-300295"></a>

## Field::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 495 · prototype

```
void Field::CopyFrom(const Field & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 431](symbols-0301.md#sym-300284) · [строка 443](symbols-0301.md#sym-300285)

<a id="sym-300296"></a>

## Field::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 497 · prototype

```
void Field::MergeFrom(const Field & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300297"></a>

## Field::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 499 · prototype

```
void Field::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300298"></a>

## Field::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 501 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Field::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-300299"></a>

## Field::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 502 · prototype

```
bool Field::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300300"></a>

## Field::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 504 · prototype

```
size_t Field::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300301"></a>

## Field::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 505 · prototype

```
const char * Field::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300302"></a>

## Field::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 506 · prototype

```
uint8_t * Field::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300303"></a>

## Field::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 508 · function

```
int Field::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–508

```
508 Возвращает _cached_size_.Get()
```

<a id="sym-300304"></a>

## Field::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 511 · prototype

```
void Field::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300305"></a>

## Field::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 512 · prototype

```
void Field::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300306"></a>

## Field::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 513 · prototype

```
void Field::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300307"></a>

## Field::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 514 · prototype

```
void Field::InternalSwap(Field * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 441](symbols-0301.md#sym-300285) · [строка 486](symbols-0301.md#sym-300293)

<a id="sym-300308"></a>

## Field::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 518 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Field::FullMessageName()
```

AST · строки 518–520

```
519 Возвращает "google.protobuf.Field"
```

<a id="sym-300309"></a>

## Field::Field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 522 · prototype

```
Field::Field(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-300310"></a>

## Field::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 527 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Field::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300311"></a>

## Field::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 529 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Field::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300312"></a>

## Field::Kind_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 572 · function

```
bool Field::Kind_IsValid(int value)
```

Возвращает результат Field_Kind_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–574

```
573 Возвращает Field_Kind_IsValid(value)
```

<a id="sym-300313"></a>

## Field::Kind_descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 582 · function

```
const::PROTOBUF_NAMESPACE_ID::EnumDescriptor * Field::Kind_descriptor()
```

Возвращает результат Field_Kind_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–584

```
583 Возвращает Field_Kind_descriptor()
```

<a id="sym-300314"></a>

## Field::Kind_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 586 · function

```
const std::string & Field::Kind_Name(T enum_t_value)
```

Границы Ctags · строки 586–591

```
587 Операция — static_assert(::std::is_same<T, Kind>::value || ::std::is_integral<T>::value, "Incorrect type passed to function Kind_Name.");
590 Возвращает Field_Kind_Name(enum_t_value)
```

<a id="sym-300315"></a>

## Field::Kind_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 592 · function

```
bool Field::Kind_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,Kind * value)
```

Возвращает результат Field_Kind_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает Field_Kind_Parse(name, value)
```

<a id="sym-300316"></a>

## Field::Cardinality_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 606 · function

```
bool Field::Cardinality_IsValid(int value)
```

Возвращает результат Field_Cardinality_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–608

```
607 Возвращает Field_Cardinality_IsValid(value)
```

<a id="sym-300317"></a>

## Field::Cardinality_descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 616 · function

```
const::PROTOBUF_NAMESPACE_ID::EnumDescriptor * Field::Cardinality_descriptor()
```

Возвращает результат Field_Cardinality_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–618

```
617 Возвращает Field_Cardinality_descriptor()
```

<a id="sym-300318"></a>

## Field::Cardinality_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 620 · function

```
const std::string & Field::Cardinality_Name(T enum_t_value)
```

Границы Ctags · строки 620–625

```
621 Операция — static_assert(::std::is_same<T, Cardinality>::value || ::std::is_integral<T>::value, "Incorrect type passed to function Cardinality_Name.");
624 Возвращает Field_Cardinality_Name(enum_t_value)
```

<a id="sym-300319"></a>

## Field::Cardinality_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 626 · function

```
bool Field::Cardinality_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,Cardinality * value)
```

Возвращает результат Field_Cardinality_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает Field_Cardinality_Parse(name, value)
```

<a id="sym-300320"></a>

## Field::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 646 · prototype

```
int Field::options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300682)

Комментарий исходника

```
repeated .google.protobuf.Option options = 9;
```

<a id="sym-300321"></a>

## Field::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 648 · prototype

```
int Field::_internal_options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300681)

<a id="sym-300322"></a>

## Field::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 650 · prototype

```
void Field::clear_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300683)

<a id="sym-300323"></a>

## Field::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 651 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Field::mutable_options(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300684)

<a id="sym-300324"></a>

## Field::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 653 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * Field::mutable_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300685)

<a id="sym-300325"></a>

## Field::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 655 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & Field::_internal_options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300686)

<a id="sym-300326"></a>

## Field::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 656 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Field::_internal_add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300688)

<a id="sym-300327"></a>

## Field::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 658 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & Field::options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300687)

<a id="sym-300328"></a>

## Field::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 659 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Field::add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300689)

<a id="sym-300329"></a>

## Field::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 661 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & Field::options() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300690)

<a id="sym-300330"></a>

## Field::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 664 · prototype

```
void Field::clear_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300653)

Комментарий исходника

```
string name = 4;
```

<a id="sym-300331"></a>

## Field::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 665 · prototype

```
const std::string & Field::name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300654)

<a id="sym-300332"></a>

## Field::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 667 · prototype

```
void Field::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300333"></a>

## Field::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 668 · prototype

```
std::string * Field::mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300656)

<a id="sym-300334"></a>

## Field::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 669 · prototype

```
PROTOBUF_NODISCARD std::string * Field::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-300335"></a>

## Field::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 670 · prototype

```
void Field::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0301.md#sym-300661)

<a id="sym-300336"></a>

## Field::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 672 · prototype

```
const std::string & Field::_internal_name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300657)

<a id="sym-300337"></a>

## Field::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 673 · prototype

```
PROTOBUF_ALWAYS_INLINE void Field::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300338"></a>

## Field::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 674 · prototype

```
std::string * Field::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300659)

<a id="sym-300339"></a>

## Field::clear_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 678 · prototype

```
void Field::clear_type_url()
```

[Разбор связанной реализации](symbols-0301.md#sym-300662)

Комментарий исходника

```
string type_url = 6;
```

<a id="sym-300340"></a>

## Field::type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 679 · prototype

```
const std::string & Field::type_url() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300663)

<a id="sym-300341"></a>

## Field::set_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 681 · prototype

```
void Field::set_type_url(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300342"></a>

## Field::mutable_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 682 · prototype

```
std::string * Field::mutable_type_url()
```

[Разбор связанной реализации](symbols-0301.md#sym-300665)

<a id="sym-300343"></a>

## Field::release_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 683 · prototype

```
PROTOBUF_NODISCARD std::string * Field::release_type_url()
```

Реализация для этой записи пока не установлена.

<a id="sym-300344"></a>

## Field::set_allocated_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 684 · prototype

```
void Field::set_allocated_type_url(std::string * type_url)
```

[Разбор связанной реализации](symbols-0301.md#sym-300670)

<a id="sym-300345"></a>

## Field::_internal_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 686 · prototype

```
const std::string & Field::_internal_type_url() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300666)

<a id="sym-300346"></a>

## Field::_internal_set_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 687 · prototype

```
PROTOBUF_ALWAYS_INLINE void Field::_internal_set_type_url(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300347"></a>

## Field::_internal_mutable_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 688 · prototype

```
std::string * Field::_internal_mutable_type_url()
```

[Разбор связанной реализации](symbols-0301.md#sym-300668)

<a id="sym-300348"></a>

## Field::clear_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 692 · prototype

```
void Field::clear_json_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300691)

Комментарий исходника

```
string json_name = 10;
```

<a id="sym-300349"></a>

## Field::json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 693 · prototype

```
const std::string & Field::json_name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300692)

<a id="sym-300350"></a>

## Field::set_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 695 · prototype

```
void Field::set_json_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300351"></a>

## Field::mutable_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 696 · prototype

```
std::string * Field::mutable_json_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300694)

<a id="sym-300352"></a>

## Field::release_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 697 · prototype

```
PROTOBUF_NODISCARD std::string * Field::release_json_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-300353"></a>

## Field::set_allocated_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 698 · prototype

```
void Field::set_allocated_json_name(std::string * json_name)
```

[Разбор связанной реализации](symbols-0301.md#sym-300699)

<a id="sym-300354"></a>

## Field::_internal_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 700 · prototype

```
const std::string & Field::_internal_json_name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300695)

<a id="sym-300355"></a>

## Field::_internal_set_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 701 · prototype

```
PROTOBUF_ALWAYS_INLINE void Field::_internal_set_json_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300356"></a>

## Field::_internal_mutable_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 702 · prototype

```
std::string * Field::_internal_mutable_json_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300697)

<a id="sym-300357"></a>

## Field::clear_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 706 · prototype

```
void Field::clear_default_value()
```

[Разбор связанной реализации](symbols-0301.md#sym-300700)

Комментарий исходника

```
string default_value = 11;
```

<a id="sym-300358"></a>

## Field::default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 707 · prototype

```
const std::string & Field::default_value() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300701)

<a id="sym-300359"></a>

## Field::set_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 709 · prototype

```
void Field::set_default_value(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300360"></a>

## Field::mutable_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 710 · prototype

```
std::string * Field::mutable_default_value()
```

[Разбор связанной реализации](symbols-0301.md#sym-300703)

<a id="sym-300361"></a>

## Field::release_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 711 · prototype

```
PROTOBUF_NODISCARD std::string * Field::release_default_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-300362"></a>

## Field::set_allocated_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 712 · prototype

```
void Field::set_allocated_default_value(std::string * default_value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300708)

<a id="sym-300363"></a>

## Field::_internal_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 714 · prototype

```
const std::string & Field::_internal_default_value() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300704)

<a id="sym-300364"></a>

## Field::_internal_set_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 715 · prototype

```
PROTOBUF_ALWAYS_INLINE void Field::_internal_set_default_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300365"></a>

## Field::_internal_mutable_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 716 · prototype

```
std::string * Field::_internal_mutable_default_value()
```

[Разбор связанной реализации](symbols-0301.md#sym-300706)

<a id="sym-300366"></a>

## Field::clear_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 720 · prototype

```
void Field::clear_kind()
```

[Разбор связанной реализации](symbols-0301.md#sym-300638)

Комментарий исходника

```
.google.protobuf.Field.Kind kind = 1;
```

<a id="sym-300367"></a>

## Field::kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 721 · prototype

```
::PROTOBUF_NAMESPACE_ID::Field_Kind Field::kind() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300640)

<a id="sym-300368"></a>

## Field::set_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 722 · prototype

```
void Field::set_kind(::PROTOBUF_NAMESPACE_ID::Field_Kind value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300642)

<a id="sym-300369"></a>

## Field::_internal_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 724 · prototype

```
::PROTOBUF_NAMESPACE_ID::Field_Kind Field::_internal_kind() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300639)

<a id="sym-300370"></a>

## Field::_internal_set_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 725 · prototype

```
void Field::_internal_set_kind(::PROTOBUF_NAMESPACE_ID::Field_Kind value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300641)

<a id="sym-300371"></a>

## Field::clear_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 729 · prototype

```
void Field::clear_cardinality()
```

[Разбор связанной реализации](symbols-0301.md#sym-300643)

Комментарий исходника

```
.google.protobuf.Field.Cardinality cardinality = 2;
```

<a id="sym-300372"></a>

## Field::cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 730 · prototype

```
::PROTOBUF_NAMESPACE_ID::Field_Cardinality Field::cardinality() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300645)

<a id="sym-300373"></a>

## Field::set_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 731 · prototype

```
void Field::set_cardinality(::PROTOBUF_NAMESPACE_ID::Field_Cardinality value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300647)

<a id="sym-300374"></a>

## Field::_internal_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 733 · prototype

```
::PROTOBUF_NAMESPACE_ID::Field_Cardinality Field::_internal_cardinality() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300644)

<a id="sym-300375"></a>

## Field::_internal_set_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 734 · prototype

```
void Field::_internal_set_cardinality(::PROTOBUF_NAMESPACE_ID::Field_Cardinality value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300646)

<a id="sym-300376"></a>

## Field::clear_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 738 · prototype

```
void Field::clear_number()
```

[Разбор связанной реализации](symbols-0301.md#sym-300648)

Комментарий исходника

```
int32 number = 3;
```

<a id="sym-300377"></a>

## Field::number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 739 · prototype

```
int32_t Field::number() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300650)

<a id="sym-300378"></a>

## Field::set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 740 · prototype

```
void Field::set_number(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300652)

<a id="sym-300379"></a>

## Field::_internal_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 742 · prototype

```
int32_t Field::_internal_number() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300649)

<a id="sym-300380"></a>

## Field::_internal_set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 743 · prototype

```
void Field::_internal_set_number(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300651)

<a id="sym-300381"></a>

## Field::clear_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 747 · prototype

```
void Field::clear_oneof_index()
```

[Разбор связанной реализации](symbols-0301.md#sym-300671)

Комментарий исходника

```
int32 oneof_index = 7;
```

<a id="sym-300382"></a>

## Field::oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 748 · prototype

```
int32_t Field::oneof_index() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300673)

<a id="sym-300383"></a>

## Field::set_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 749 · prototype

```
void Field::set_oneof_index(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300675)

<a id="sym-300384"></a>

## Field::_internal_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 751 · prototype

```
int32_t Field::_internal_oneof_index() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300672)

<a id="sym-300385"></a>

## Field::_internal_set_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 752 · prototype

```
void Field::_internal_set_oneof_index(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300674)

<a id="sym-300386"></a>

## Field::clear_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 756 · prototype

```
void Field::clear_packed()
```

[Разбор связанной реализации](symbols-0301.md#sym-300676)

Комментарий исходника

```
bool packed = 8;
```

<a id="sym-300387"></a>

## Field::packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 757 · prototype

```
bool Field::packed() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300678)

<a id="sym-300388"></a>

## Field::set_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 758 · prototype

```
void Field::set_packed(bool value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300680)

<a id="sym-300389"></a>

## Field::_internal_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 760 · prototype

```
bool Field::_internal_packed() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300677)

<a id="sym-300390"></a>

## Field::_internal_set_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 761 · prototype

```
void Field::_internal_set_packed(bool value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300679)

<a id="sym-300391"></a>

## Enum::Enum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 789 · function

```
Enum::Enum()
```

AST · строки 789–789

```
789 Инициализирует — : Enum(nullptr)
789 Пустое тело функции.
```

<a id="sym-300392"></a>

## Enum::Enum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 791 · prototype

```
PROTOBUF_CONSTEXPR Enum::Enum(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-300393"></a>

## Enum::Enum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 793 · prototype

```
Enum::Enum(const Enum & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300394"></a>

## Enum::Enum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 794 · function

```
Enum::Enum(Enum && from)
```

AST · строки 794–797

```
795 Инициализирует — : Enum()
796 Записывает в *this значение ::std::move(from)
```

<a id="sym-300395"></a>

## Enum::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 799 · function

```
Enum & Enum::operator =(const Enum & from)
```

Границы Ctags · строки 799–802

```
800 Вызывает CopyFrom(from)
801 Возвращает *this
```

<a id="sym-300396"></a>

## Enum::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 803 · function

```
Enum & Enum::operator =(Enum && from)
```

Границы Ctags с фрагментами · строки 803–815

```
804 Если (this == &from)
804   Возвращает *this
805 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
810   Вызывает InternalSwap(&from)
811 Иначе
812   Вызывает CopyFrom(from)
814 Возвращает *this
```

<a id="sym-300397"></a>

## Enum::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 817 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Enum::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–819

```
818 Возвращает GetDescriptor()
```

<a id="sym-300398"></a>

## Enum::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 820 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Enum::GetDescriptor()
```

AST · строки 820–822

```
821 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-300399"></a>

## Enum::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 823 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Enum::GetReflection()
```

AST · строки 823–825

```
824 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-300400"></a>

## Enum::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 826 · function

```
const Enum & Enum::default_instance()
```

Границы Ctags · строки 826–828

```
827 Возвращает *internal_default_instance()
```

<a id="sym-300401"></a>

## Enum::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 829 · function

```
const Enum * Enum::internal_default_instance()
```

AST · строки 829–832

```
830 Возвращает reinterpret_cast<const Enum*>( &_Enum_default_instance_)
```

<a id="sym-300402"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 836 · function

```
void swap(Enum & a,Enum & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 836–838

```
837 Вызывает a.Swap(&b)
```

<a id="sym-300403"></a>

## Enum::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 839 · function

```
void Enum::Swap(Enum * other)
```

Текст тела в диапазоне Ctags · строки 839–851

```
840 Условие в исходнике — if (other == this) return;
841 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
842 Условие в исходнике — if (GetOwningArena() != nullptr &&
843 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
844 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
845 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
846 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
847 Строка реализации — InternalSwap(other);
848 Строка реализации — } else {
849 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-300404"></a>

## Enum::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 852 · function

```
void Enum::UnsafeArenaSwap(Enum * other)
```

AST · строки 852–856

```
853 Если (other == this)
853   Завершает вызов без значения
854 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
855 Вызывает InternalSwap(other)
```

<a id="sym-300405"></a>

## Enum::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 860 · function

```
Enum * Enum::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 860–862

```
861 Возвращает CreateMaybeMessage<Enum>(arena)
```

<a id="sym-300406"></a>

## Enum::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 864 · prototype

```
void Enum::CopyFrom(const Enum & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 800](symbols-0301.md#sym-300395) · [строка 812](symbols-0301.md#sym-300396)

<a id="sym-300407"></a>

## Enum::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 866 · prototype

```
void Enum::MergeFrom(const Enum & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300408"></a>

## Enum::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 868 · prototype

```
void Enum::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300409"></a>

## Enum::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 870 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Enum::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-300410"></a>

## Enum::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 871 · prototype

```
bool Enum::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300411"></a>

## Enum::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 873 · prototype

```
size_t Enum::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300412"></a>

## Enum::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 874 · prototype

```
const char * Enum::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300413"></a>

## Enum::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 875 · prototype

```
uint8_t * Enum::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300414"></a>

## Enum::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 877 · function

```
int Enum::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–877

```
877 Возвращает _cached_size_.Get()
```

<a id="sym-300415"></a>

## Enum::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 880 · prototype

```
void Enum::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300416"></a>

## Enum::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 881 · prototype

```
void Enum::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300417"></a>

## Enum::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 882 · prototype

```
void Enum::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300418"></a>

## Enum::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 883 · prototype

```
void Enum::InternalSwap(Enum * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 810](symbols-0301.md#sym-300396) · [строка 855](symbols-0301.md#sym-300404)

<a id="sym-300419"></a>

## Enum::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 887 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Enum::FullMessageName()
```

AST · строки 887–889

```
888 Возвращает "google.protobuf.Enum"
```

<a id="sym-300420"></a>

## Enum::Enum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 891 · prototype

```
Enum::Enum(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-300421"></a>

## Enum::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 896 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Enum::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300422"></a>

## Enum::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 898 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Enum::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300423"></a>

## Enum::enumvalue_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 912 · prototype

```
int Enum::enumvalue_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300719)

Комментарий исходника

```
repeated .google.protobuf.EnumValue enumvalue = 2;
```

<a id="sym-300424"></a>

## Enum::_internal_enumvalue_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 914 · prototype

```
int Enum::_internal_enumvalue_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300718)

<a id="sym-300425"></a>

## Enum::clear_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 916 · prototype

```
void Enum::clear_enumvalue()
```

[Разбор связанной реализации](symbols-0301.md#sym-300720)

<a id="sym-300426"></a>

## Enum::mutable_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 917 · prototype

```
::PROTOBUF_NAMESPACE_ID::EnumValue * Enum::mutable_enumvalue(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300721)

<a id="sym-300427"></a>

## Enum::mutable_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 919 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::EnumValue> * Enum::mutable_enumvalue()
```

[Разбор связанной реализации](symbols-0301.md#sym-300722)

<a id="sym-300428"></a>

## Enum::_internal_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 921 · prototype

```
const::PROTOBUF_NAMESPACE_ID::EnumValue & Enum::_internal_enumvalue(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300723)

<a id="sym-300429"></a>

## Enum::_internal_add_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 922 · prototype

```
::PROTOBUF_NAMESPACE_ID::EnumValue * Enum::_internal_add_enumvalue()
```

[Разбор связанной реализации](symbols-0301.md#sym-300725)

<a id="sym-300430"></a>

## Enum::enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 924 · prototype

```
const::PROTOBUF_NAMESPACE_ID::EnumValue & Enum::enumvalue(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300724)

<a id="sym-300431"></a>

## Enum::add_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 925 · prototype

```
::PROTOBUF_NAMESPACE_ID::EnumValue * Enum::add_enumvalue()
```

[Разбор связанной реализации](symbols-0301.md#sym-300726)

<a id="sym-300432"></a>

## Enum::enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 927 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::EnumValue> & Enum::enumvalue() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300727)

<a id="sym-300433"></a>

## Enum::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 930 · prototype

```
int Enum::options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300729)

Комментарий исходника

```
repeated .google.protobuf.Option options = 3;
```

<a id="sym-300434"></a>

## Enum::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 932 · prototype

```
int Enum::_internal_options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300728)

<a id="sym-300435"></a>

## Enum::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 934 · prototype

```
void Enum::clear_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300730)

<a id="sym-300436"></a>

## Enum::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 935 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Enum::mutable_options(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300731)

<a id="sym-300437"></a>

## Enum::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 937 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * Enum::mutable_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300732)

<a id="sym-300438"></a>

## Enum::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 939 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & Enum::_internal_options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300733)

<a id="sym-300439"></a>

## Enum::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 940 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Enum::_internal_add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300735)

<a id="sym-300440"></a>

## Enum::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 942 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & Enum::options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300734)

<a id="sym-300441"></a>

## Enum::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 943 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * Enum::add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300736)

<a id="sym-300442"></a>

## Enum::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 945 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & Enum::options() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300737)

<a id="sym-300443"></a>

## Enum::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 948 · prototype

```
void Enum::clear_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300709)

Комментарий исходника

```
string name = 1;
```

<a id="sym-300444"></a>

## Enum::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 949 · prototype

```
const std::string & Enum::name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300710)

<a id="sym-300445"></a>

## Enum::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 951 · prototype

```
void Enum::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300446"></a>

## Enum::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 952 · prototype

```
std::string * Enum::mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300712)

<a id="sym-300447"></a>

## Enum::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 953 · prototype

```
PROTOBUF_NODISCARD std::string * Enum::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-300448"></a>

## Enum::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 954 · prototype

```
void Enum::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0301.md#sym-300717)

<a id="sym-300449"></a>

## Enum::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 956 · prototype

```
const std::string & Enum::_internal_name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300713)

<a id="sym-300450"></a>

## Enum::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 957 · prototype

```
PROTOBUF_ALWAYS_INLINE void Enum::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300451"></a>

## Enum::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 958 · prototype

```
std::string * Enum::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300715)

<a id="sym-300452"></a>

## Enum::has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 962 · prototype

```
bool Enum::has_source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300739)

Комментарий исходника

```
.google.protobuf.SourceContext source_context = 4;
```

<a id="sym-300453"></a>

## Enum::_internal_has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 964 · prototype

```
bool Enum::_internal_has_source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300738)

<a id="sym-300454"></a>

## Enum::clear_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 966 · prototype

```
void Enum::clear_source_context()
```

Реализация для этой записи пока не установлена.

<a id="sym-300455"></a>

## Enum::source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 967 · prototype

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Enum::source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300741)

<a id="sym-300456"></a>

## Enum::release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 968 · prototype

```
PROTOBUF_NODISCARD::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::release_source_context()
```

Реализация для этой записи пока не установлена.

<a id="sym-300457"></a>

## Enum::mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 969 · prototype

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::mutable_source_context()
```

[Разбор связанной реализации](symbols-0301.md#sym-300746)

<a id="sym-300458"></a>

## Enum::set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 970 · prototype

```
void Enum::set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

[Разбор связанной реализации](symbols-0301.md#sym-300747)

<a id="sym-300459"></a>

## Enum::_internal_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 972 · prototype

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Enum::_internal_source_context() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300740)

<a id="sym-300460"></a>

## Enum::_internal_mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 973 · prototype

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::_internal_mutable_source_context()
```

[Разбор связанной реализации](symbols-0301.md#sym-300745)

<a id="sym-300461"></a>

## Enum::unsafe_arena_set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 975 · prototype

```
void Enum::unsafe_arena_set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

[Разбор связанной реализации](symbols-0301.md#sym-300742)

<a id="sym-300462"></a>

## Enum::unsafe_arena_release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 977 · prototype

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::unsafe_arena_release_source_context()
```

[Разбор связанной реализации](symbols-0301.md#sym-300744)

<a id="sym-300463"></a>

## Enum::clear_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 980 · prototype

```
void Enum::clear_syntax()
```

[Разбор связанной реализации](symbols-0301.md#sym-300748)

Комментарий исходника

```
.google.protobuf.Syntax syntax = 5;
```

<a id="sym-300464"></a>

## Enum::syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 981 · prototype

```
::PROTOBUF_NAMESPACE_ID::Syntax Enum::syntax() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300750)

<a id="sym-300465"></a>

## Enum::set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 982 · prototype

```
void Enum::set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300752)

<a id="sym-300466"></a>

## Enum::_internal_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 984 · prototype

```
::PROTOBUF_NAMESPACE_ID::Syntax Enum::_internal_syntax() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300749)

<a id="sym-300467"></a>

## Enum::_internal_set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 985 · prototype

```
void Enum::_internal_set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300751)

<a id="sym-300468"></a>

## EnumValue::EnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1008 · function

```
EnumValue::EnumValue()
```

AST · строки 1008–1008

```
1008 Инициализирует — : EnumValue(nullptr)
1008 Пустое тело функции.
```

<a id="sym-300469"></a>

## EnumValue::EnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1010 · prototype

```
PROTOBUF_CONSTEXPR EnumValue::EnumValue(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-300470"></a>

## EnumValue::EnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1012 · prototype

```
EnumValue::EnumValue(const EnumValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300471"></a>

## EnumValue::EnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1013 · function

```
EnumValue::EnumValue(EnumValue && from)
```

AST · строки 1013–1016

```
1014 Инициализирует — : EnumValue()
1015 Записывает в *this значение ::std::move(from)
```

<a id="sym-300472"></a>

## EnumValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1018 · function

```
EnumValue & EnumValue::operator =(const EnumValue & from)
```

Границы Ctags · строки 1018–1021

```
1019 Вызывает CopyFrom(from)
1020 Возвращает *this
```

<a id="sym-300473"></a>

## EnumValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1022 · function

```
EnumValue & EnumValue::operator =(EnumValue && from)
```

Границы Ctags с фрагментами · строки 1022–1034

```
1023 Если (this == &from)
1023   Возвращает *this
1024 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1029   Вызывает InternalSwap(&from)
1030 Иначе
1031   Вызывает CopyFrom(from)
1033 Возвращает *this
```

<a id="sym-300474"></a>

## EnumValue::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1036 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * EnumValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1038

```
1037 Возвращает GetDescriptor()
```

<a id="sym-300475"></a>

## EnumValue::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1039 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * EnumValue::GetDescriptor()
```

AST · строки 1039–1041

```
1040 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-300476"></a>

## EnumValue::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1042 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * EnumValue::GetReflection()
```

AST · строки 1042–1044

```
1043 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-300477"></a>

## EnumValue::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1045 · function

```
const EnumValue & EnumValue::default_instance()
```

Границы Ctags · строки 1045–1047

```
1046 Возвращает *internal_default_instance()
```

<a id="sym-300478"></a>

## EnumValue::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1048 · function

```
const EnumValue * EnumValue::internal_default_instance()
```

AST · строки 1048–1051

```
1049 Возвращает reinterpret_cast<const EnumValue*>( &_EnumValue_default_instance_)
```

<a id="sym-300479"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1055 · function

```
void swap(EnumValue & a,EnumValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1055–1057

```
1056 Вызывает a.Swap(&b)
```

<a id="sym-300480"></a>

## EnumValue::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1058 · function

```
void EnumValue::Swap(EnumValue * other)
```

Текст тела в диапазоне Ctags · строки 1058–1070

```
1059 Условие в исходнике — if (other == this) return;
1060 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1061 Условие в исходнике — if (GetOwningArena() != nullptr &&
1062 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1063 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1064 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1065 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1066 Строка реализации — InternalSwap(other);
1067 Строка реализации — } else {
1068 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-300481"></a>

## EnumValue::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1071 · function

```
void EnumValue::UnsafeArenaSwap(EnumValue * other)
```

AST · строки 1071–1075

```
1072 Если (other == this)
1072   Завершает вызов без значения
1073 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1074 Вызывает InternalSwap(other)
```

<a id="sym-300482"></a>

## EnumValue::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1079 · function

```
EnumValue * EnumValue::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1079–1081

```
1080 Возвращает CreateMaybeMessage<EnumValue>(arena)
```

<a id="sym-300483"></a>

## EnumValue::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1083 · prototype

```
void EnumValue::CopyFrom(const EnumValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1019](symbols-0301.md#sym-300472) · [строка 1031](symbols-0301.md#sym-300473)

<a id="sym-300484"></a>

## EnumValue::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1085 · prototype

```
void EnumValue::MergeFrom(const EnumValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300485"></a>

## EnumValue::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1087 · prototype

```
void EnumValue::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300486"></a>

## EnumValue::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1089 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void EnumValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-300487"></a>

## EnumValue::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1090 · prototype

```
bool EnumValue::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300488"></a>

## EnumValue::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1092 · prototype

```
size_t EnumValue::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300489"></a>

## EnumValue::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1093 · prototype

```
const char * EnumValue::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300490"></a>

## EnumValue::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1094 · prototype

```
uint8_t * EnumValue::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300491"></a>

## EnumValue::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1096 · function

```
int EnumValue::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1096

```
1096 Возвращает _cached_size_.Get()
```

<a id="sym-300492"></a>

## EnumValue::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1099 · prototype

```
void EnumValue::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300493"></a>

## EnumValue::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1100 · prototype

```
void EnumValue::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300494"></a>

## EnumValue::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1101 · prototype

```
void EnumValue::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300495"></a>

## EnumValue::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1102 · prototype

```
void EnumValue::InternalSwap(EnumValue * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1029](symbols-0301.md#sym-300473) · [строка 1074](symbols-0301.md#sym-300481)

<a id="sym-300496"></a>

## EnumValue::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1106 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece EnumValue::FullMessageName()
```

AST · строки 1106–1108

```
1107 Возвращает "google.protobuf.EnumValue"
```

<a id="sym-300497"></a>

## EnumValue::EnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1110 · prototype

```
EnumValue::EnumValue(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-300498"></a>

## EnumValue::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1115 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * EnumValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300499"></a>

## EnumValue::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1117 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata EnumValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300500"></a>

## EnumValue::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1129 · prototype

```
int EnumValue::options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300768)

Комментарий исходника

```
repeated .google.protobuf.Option options = 3;
```

<a id="sym-300501"></a>

## EnumValue::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1131 · prototype

```
int EnumValue::_internal_options_size() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300767)

<a id="sym-300502"></a>

## EnumValue::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1133 · prototype

```
void EnumValue::clear_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300769)

<a id="sym-300503"></a>

## EnumValue::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1134 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * EnumValue::mutable_options(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300770)

<a id="sym-300504"></a>

## EnumValue::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1136 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * EnumValue::mutable_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300771)

<a id="sym-300505"></a>

## EnumValue::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1138 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & EnumValue::_internal_options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300772)

<a id="sym-300506"></a>

## EnumValue::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1139 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * EnumValue::_internal_add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300774)

<a id="sym-300507"></a>

## EnumValue::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1141 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Option & EnumValue::options(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300773)

<a id="sym-300508"></a>

## EnumValue::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1142 · prototype

```
::PROTOBUF_NAMESPACE_ID::Option * EnumValue::add_options()
```

[Разбор связанной реализации](symbols-0301.md#sym-300775)

<a id="sym-300509"></a>

## EnumValue::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1144 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & EnumValue::options() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300776)

<a id="sym-300510"></a>

## EnumValue::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1147 · prototype

```
void EnumValue::clear_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300753)

Комментарий исходника

```
string name = 1;
```

<a id="sym-300511"></a>

## EnumValue::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1148 · prototype

```
const std::string & EnumValue::name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300754)

<a id="sym-300512"></a>

## EnumValue::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1150 · prototype

```
void EnumValue::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300513"></a>

## EnumValue::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1151 · prototype

```
std::string * EnumValue::mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300756)

<a id="sym-300514"></a>

## EnumValue::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1152 · prototype

```
PROTOBUF_NODISCARD std::string * EnumValue::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-300515"></a>

## EnumValue::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1153 · prototype

```
void EnumValue::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0301.md#sym-300761)

<a id="sym-300516"></a>

## EnumValue::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1155 · prototype

```
const std::string & EnumValue::_internal_name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300757)

<a id="sym-300517"></a>

## EnumValue::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1156 · prototype

```
PROTOBUF_ALWAYS_INLINE void EnumValue::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300518"></a>

## EnumValue::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1157 · prototype

```
std::string * EnumValue::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300759)

<a id="sym-300519"></a>

## EnumValue::clear_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1161 · prototype

```
void EnumValue::clear_number()
```

[Разбор связанной реализации](symbols-0301.md#sym-300762)

Комментарий исходника

```
int32 number = 2;
```

<a id="sym-300520"></a>

## EnumValue::number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1162 · prototype

```
int32_t EnumValue::number() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300764)

<a id="sym-300521"></a>

## EnumValue::set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1163 · prototype

```
void EnumValue::set_number(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300766)

<a id="sym-300522"></a>

## EnumValue::_internal_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1165 · prototype

```
int32_t EnumValue::_internal_number() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300763)

<a id="sym-300523"></a>

## EnumValue::_internal_set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1166 · prototype

```
void EnumValue::_internal_set_number(int32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300765)

<a id="sym-300524"></a>

## Option::Option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1187 · function

```
Option::Option()
```

AST · строки 1187–1187

```
1187 Инициализирует — : Option(nullptr)
1187 Пустое тело функции.
```

<a id="sym-300525"></a>

## Option::Option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1189 · prototype

```
PROTOBUF_CONSTEXPR Option::Option(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-300526"></a>

## Option::Option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1191 · prototype

```
Option::Option(const Option & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300527"></a>

## Option::Option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1192 · function

```
Option::Option(Option && from)
```

AST · строки 1192–1195

```
1193 Инициализирует — : Option()
1194 Записывает в *this значение ::std::move(from)
```

<a id="sym-300528"></a>

## Option::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1197 · function

```
Option & Option::operator =(const Option & from)
```

Границы Ctags · строки 1197–1200

```
1198 Вызывает CopyFrom(from)
1199 Возвращает *this
```

<a id="sym-300529"></a>

## Option::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1201 · function

```
Option & Option::operator =(Option && from)
```

Границы Ctags с фрагментами · строки 1201–1213

```
1202 Если (this == &from)
1202   Возвращает *this
1203 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1208   Вызывает InternalSwap(&from)
1209 Иначе
1210   Вызывает CopyFrom(from)
1212 Возвращает *this
```

<a id="sym-300530"></a>

## Option::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1215 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Option::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1217

```
1216 Возвращает GetDescriptor()
```

<a id="sym-300531"></a>

## Option::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1218 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Option::GetDescriptor()
```

AST · строки 1218–1220

```
1219 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-300532"></a>

## Option::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1221 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Option::GetReflection()
```

AST · строки 1221–1223

```
1222 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-300533"></a>

## Option::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1224 · function

```
const Option & Option::default_instance()
```

Границы Ctags · строки 1224–1226

```
1225 Возвращает *internal_default_instance()
```

<a id="sym-300534"></a>

## Option::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1227 · function

```
const Option * Option::internal_default_instance()
```

AST · строки 1227–1230

```
1228 Возвращает reinterpret_cast<const Option*>( &_Option_default_instance_)
```

<a id="sym-300535"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1234 · function

```
void swap(Option & a,Option & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1234–1236

```
1235 Вызывает a.Swap(&b)
```

<a id="sym-300536"></a>

## Option::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1237 · function

```
void Option::Swap(Option * other)
```

Текст тела в диапазоне Ctags · строки 1237–1249

```
1238 Условие в исходнике — if (other == this) return;
1239 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1240 Условие в исходнике — if (GetOwningArena() != nullptr &&
1241 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1242 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1243 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1244 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1245 Строка реализации — InternalSwap(other);
1246 Строка реализации — } else {
1247 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-300537"></a>

## Option::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1250 · function

```
void Option::UnsafeArenaSwap(Option * other)
```

AST · строки 1250–1254

```
1251 Если (other == this)
1251   Завершает вызов без значения
1252 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1253 Вызывает InternalSwap(other)
```

<a id="sym-300538"></a>

## Option::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1258 · function

```
Option * Option::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1258–1260

```
1259 Возвращает CreateMaybeMessage<Option>(arena)
```

<a id="sym-300539"></a>

## Option::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1262 · prototype

```
void Option::CopyFrom(const Option & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1198](symbols-0301.md#sym-300528) · [строка 1210](symbols-0301.md#sym-300529)

<a id="sym-300540"></a>

## Option::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1264 · prototype

```
void Option::MergeFrom(const Option & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300541"></a>

## Option::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1266 · prototype

```
void Option::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-300542"></a>

## Option::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1268 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Option::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-300543"></a>

## Option::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1269 · prototype

```
bool Option::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300544"></a>

## Option::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1271 · prototype

```
size_t Option::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300545"></a>

## Option::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1272 · prototype

```
const char * Option::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300546"></a>

## Option::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1273 · prototype

```
uint8_t * Option::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300547"></a>

## Option::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1275 · function

```
int Option::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1275–1275

```
1275 Возвращает _cached_size_.Get()
```

<a id="sym-300548"></a>

## Option::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1278 · prototype

```
void Option::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300549"></a>

## Option::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1279 · prototype

```
void Option::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-300550"></a>

## Option::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1280 · prototype

```
void Option::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300551"></a>

## Option::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1281 · prototype

```
void Option::InternalSwap(Option * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1208](symbols-0301.md#sym-300529) · [строка 1253](symbols-0301.md#sym-300537)

<a id="sym-300552"></a>

## Option::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1285 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Option::FullMessageName()
```

AST · строки 1285–1287

```
1286 Возвращает "google.protobuf.Option"
```

<a id="sym-300553"></a>

## Option::Option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1289 · prototype

```
Option::Option(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-300554"></a>

## Option::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1294 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Option::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300555"></a>

## Option::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1296 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Option::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-300556"></a>

## Option::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1307 · prototype

```
void Option::clear_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300777)

Комментарий исходника

```
string name = 1;
```

<a id="sym-300557"></a>

## Option::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1308 · prototype

```
const std::string & Option::name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300778)

<a id="sym-300558"></a>

## Option::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1310 · prototype

```
void Option::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-300559"></a>

## Option::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1311 · prototype

```
std::string * Option::mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300780)

<a id="sym-300560"></a>

## Option::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1312 · prototype

```
PROTOBUF_NODISCARD std::string * Option::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-300561"></a>

## Option::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1313 · prototype

```
void Option::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0301.md#sym-300785)

<a id="sym-300562"></a>

## Option::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1315 · prototype

```
const std::string & Option::_internal_name() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300781)

<a id="sym-300563"></a>

## Option::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1316 · prototype

```
PROTOBUF_ALWAYS_INLINE void Option::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300564"></a>

## Option::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1317 · prototype

```
std::string * Option::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0301.md#sym-300783)

<a id="sym-300565"></a>

## Option::has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1321 · prototype

```
bool Option::has_value() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300787)

Комментарий исходника

```
.google.protobuf.Any value = 2;
```

<a id="sym-300566"></a>

## Option::_internal_has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1323 · prototype

```
bool Option::_internal_has_value() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300786)

<a id="sym-300567"></a>

## Option::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1325 · prototype

```
void Option::clear_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-300568"></a>

## Option::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1326 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Any & Option::value() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300789)

<a id="sym-300569"></a>

## Option::release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1327 · prototype

```
PROTOBUF_NODISCARD::PROTOBUF_NAMESPACE_ID::Any * Option::release_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-300570"></a>

## Option::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1328 · prototype

```
::PROTOBUF_NAMESPACE_ID::Any * Option::mutable_value()
```

[Разбор связанной реализации](symbols-0301.md#sym-300794)

<a id="sym-300571"></a>

## Option::set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1329 · prototype

```
void Option::set_allocated_value(::PROTOBUF_NAMESPACE_ID::Any * value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300795)

<a id="sym-300572"></a>

## Option::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1331 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Any & Option::_internal_value() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300788)

<a id="sym-300573"></a>

## Option::_internal_mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1332 · prototype

```
::PROTOBUF_NAMESPACE_ID::Any * Option::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-0301.md#sym-300793)

<a id="sym-300574"></a>

## Option::unsafe_arena_set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1334 · prototype

```
void Option::unsafe_arena_set_allocated_value(::PROTOBUF_NAMESPACE_ID::Any * value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300790)

<a id="sym-300575"></a>

## Option::unsafe_arena_release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1336 · prototype

```
::PROTOBUF_NAMESPACE_ID::Any * Option::unsafe_arena_release_value()
```

[Разбор связанной реализации](symbols-0301.md#sym-300792)

<a id="sym-300576"></a>

## Type::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1362 · function

```
void Type::clear_name()
```

Передаёт управление name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1362–1364

```
1363 Вызывает name_.ClearToEmpty()
```

<a id="sym-300577"></a>

## Type::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1365 · function

```
const std::string & Type::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1365–1368

```
1367 Возвращает _internal_name()
```

<a id="sym-300578"></a>

## Type::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1371 · function

```
PROTOBUF_ALWAYS_INLINE void Type::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 1371–1375

```
1373 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300579"></a>

## Type::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1376 · function

```
std::string * Type::mutable_name()
```

AST · строки 1376–1380

```
1377 Объявляет — std::string* _s = _internal_mutable_name();
1379 Возвращает _s
```

<a id="sym-300580"></a>

## Type::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1381 · function

```
const std::string & Type::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1381–1383

```
1382 Возвращает name_.Get()
```

<a id="sym-300581"></a>

## Type::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1384 · function

```
void Type::_internal_set_name(const std::string & value)
```

AST · строки 1384–1387

```
1386 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-300582"></a>

## Type::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1388 · function

```
std::string * Type::_internal_mutable_name()
```

AST · строки 1388–1391

```
1390 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-300583"></a>

## Type::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1392 · function

```
std::string * Type::release_name()
```

Возвращает результат name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1395

```
1394 Возвращает name_.Release()
```

<a id="sym-300584"></a>

## Type::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1396 · function

```
void Type::set_allocated_name(std::string * name)
```

AST · строки 1396–1409

```
1397 Если (name != nullptr)
1399 Иначе
1402 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
1403 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1404   Если (name_.IsDefault())
1405     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-300585"></a>

## Type::_internal_fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1412 · function

```
int Type::_internal_fields_size() const
```

Возвращает результат fields_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1412–1414

```
1413 Возвращает fields_.size()
```

<a id="sym-300586"></a>

## Type::fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1415 · function

```
int Type::fields_size() const
```

Возвращает результат _internal_fields_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1415–1417

```
1416 Возвращает _internal_fields_size()
```

<a id="sym-300587"></a>

## Type::clear_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1418 · function

```
void Type::clear_fields()
```

Передаёт управление fields_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1418–1420

```
1419 Вызывает fields_.Clear()
```

<a id="sym-300588"></a>

## Type::mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1421 · function

```
::PROTOBUF_NAMESPACE_ID::Field * Type::mutable_fields(int index)
```

Возвращает результат fields_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает fields_.Mutable(index)
```

<a id="sym-300589"></a>

## Type::mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1426 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Field> * Type::mutable_fields()
```

Применяет унарный оператор & к fields_ и возвращает результат.

AST · строки 1426–1429

```
1428 Возвращает &fields_
```

<a id="sym-300590"></a>

## Type::_internal_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1430 · function

```
const::PROTOBUF_NAMESPACE_ID::Field & Type::_internal_fields(int index) const
```

Возвращает результат fields_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1430–1432

```
1431 Возвращает fields_.Get(index)
```

<a id="sym-300591"></a>

## Type::fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1433 · function

```
const::PROTOBUF_NAMESPACE_ID::Field & Type::fields(int index) const
```

Возвращает результат _internal_fields с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1433–1436

```
1435 Возвращает _internal_fields(index)
```

<a id="sym-300592"></a>

## Type::_internal_add_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1437 · function

```
::PROTOBUF_NAMESPACE_ID::Field * Type::_internal_add_fields()
```

Возвращает результат fields_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1437–1439

```
1438 Возвращает fields_.Add()
```

<a id="sym-300593"></a>

## Type::add_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1440 · function

```
::PROTOBUF_NAMESPACE_ID::Field * Type::add_fields()
```

AST · строки 1440–1444

```
1441 Объявляет — ::PROTOBUF_NAMESPACE_ID::Field* _add = _internal_add_fields();
1443 Возвращает _add
```

<a id="sym-300594"></a>

## Type::fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1446 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Field> & Type::fields() const
```

AST · строки 1446–1449

```
1448 Возвращает fields_
```

<a id="sym-300595"></a>

## Type::_internal_oneofs_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1452 · function

```
int Type::_internal_oneofs_size() const
```

Возвращает результат oneofs_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1452–1454

```
1453 Возвращает oneofs_.size()
```

<a id="sym-300596"></a>

## Type::oneofs_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1455 · function

```
int Type::oneofs_size() const
```

Возвращает результат _internal_oneofs_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1455–1457

```
1456 Возвращает _internal_oneofs_size()
```

<a id="sym-300597"></a>

## Type::clear_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1458 · function

```
void Type::clear_oneofs()
```

Передаёт управление oneofs_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1458–1460

```
1459 Вызывает oneofs_.Clear()
```

<a id="sym-300598"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1461 · function

```
std::string * Type::add_oneofs()
```

AST · строки 1461–1465

```
1462 Объявляет — std::string* _s = _internal_add_oneofs();
1464 Возвращает _s
```

<a id="sym-300599"></a>

## Type::_internal_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1466 · function

```
const std::string & Type::_internal_oneofs(int index) const
```

Возвращает результат oneofs_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1466–1468

```
1467 Возвращает oneofs_.Get(index)
```

<a id="sym-300600"></a>

## Type::oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1469 · function

```
const std::string & Type::oneofs(int index) const
```

Возвращает результат _internal_oneofs с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1469–1472

```
1471 Возвращает _internal_oneofs(index)
```

<a id="sym-300601"></a>

## Type::mutable_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1473 · function

```
std::string * Type::mutable_oneofs(int index)
```

Возвращает результат oneofs_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1476

```
1475 Возвращает oneofs_.Mutable(index)
```

<a id="sym-300602"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1477 · function

```
void Type::set_oneofs(int index,const std::string & value)
```

AST · строки 1477–1480

```
1478 Вызывает oneofs_.Mutable(index)->assign(value)
```

<a id="sym-300603"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1481 · function

```
void Type::set_oneofs(int index,std::string && value)
```

AST · строки 1481–1484

```
1482 Вызывает oneofs_.Mutable(index)->assign(std::move(value))
```

<a id="sym-300604"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1485 · function

```
void Type::set_oneofs(int index,const char * value)
```

AST · строки 1485–1489

```
1486 Вызывает GOOGLE_DCHECK(value != nullptr)
1487 Вызывает oneofs_.Mutable(index)->assign(value)
```

<a id="sym-300605"></a>

## Type::set_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1490 · function

```
void Type::set_oneofs(int index,const char * value,size_t size)
```

AST · строки 1490–1494

```
1491 Вызывает oneofs_.Mutable(index)->assign( reinterpret_cast<const char*>(value), size)
```

<a id="sym-300606"></a>

## Type::_internal_add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1495 · function

```
std::string * Type::_internal_add_oneofs()
```

Возвращает результат oneofs_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1495–1497

```
1496 Возвращает oneofs_.Add()
```

<a id="sym-300607"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1498 · function

```
void Type::add_oneofs(const std::string & value)
```

AST · строки 1498–1501

```
1499 Вызывает oneofs_.Add()->assign(value)
```

<a id="sym-300608"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1502 · function

```
void Type::add_oneofs(std::string && value)
```

AST · строки 1502–1505

```
1503 Вызывает oneofs_.Add(std::move(value))
```

<a id="sym-300609"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1506 · function

```
void Type::add_oneofs(const char * value)
```

AST · строки 1506–1510

```
1507 Вызывает GOOGLE_DCHECK(value != nullptr)
1508 Вызывает oneofs_.Add()->assign(value)
```

<a id="sym-300610"></a>

## Type::add_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1511 · function

```
void Type::add_oneofs(const char * value,size_t size)
```

AST · строки 1511–1514

```
1512 Вызывает oneofs_.Add()->assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-300611"></a>

## Type::oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1516 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & Type::oneofs() const
```

AST · строки 1516–1519

```
1518 Возвращает oneofs_
```

<a id="sym-300612"></a>

## Type::mutable_oneofs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1521 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * Type::mutable_oneofs()
```

Применяет унарный оператор & к oneofs_ и возвращает результат.

AST · строки 1521–1524

```
1523 Возвращает &oneofs_
```

<a id="sym-300613"></a>

## Type::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1527 · function

```
int Type::_internal_options_size() const
```

Возвращает результат options_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1527–1529

```
1528 Возвращает options_.size()
```

<a id="sym-300614"></a>

## Type::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1530 · function

```
int Type::options_size() const
```

Возвращает результат _internal_options_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1530–1532

```
1531 Возвращает _internal_options_size()
```

<a id="sym-300615"></a>

## Type::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1533 · function

```
void Type::clear_options()
```

Передаёт управление options_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1533–1535

```
1534 Вызывает options_.Clear()
```

<a id="sym-300616"></a>

## Type::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1536 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Type::mutable_options(int index)
```

Возвращает результат options_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1536–1539

```
1538 Возвращает options_.Mutable(index)
```

<a id="sym-300617"></a>

## Type::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1541 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * Type::mutable_options()
```

Применяет унарный оператор & к options_ и возвращает результат.

AST · строки 1541–1544

```
1543 Возвращает &options_
```

<a id="sym-300618"></a>

## Type::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1545 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Type::_internal_options(int index) const
```

Возвращает результат options_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1545–1547

```
1546 Возвращает options_.Get(index)
```

<a id="sym-300619"></a>

## Type::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1548 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Type::options(int index) const
```

Возвращает результат _internal_options с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1548–1551

```
1550 Возвращает _internal_options(index)
```

<a id="sym-300620"></a>

## Type::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1552 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Type::_internal_add_options()
```

Возвращает результат options_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1552–1554

```
1553 Возвращает options_.Add()
```

<a id="sym-300621"></a>

## Type::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1555 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Type::add_options()
```

AST · строки 1555–1559

```
1556 Объявляет — ::PROTOBUF_NAMESPACE_ID::Option* _add = _internal_add_options();
1558 Возвращает _add
```

<a id="sym-300622"></a>

## Type::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1561 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & Type::options() const
```

AST · строки 1561–1564

```
1563 Возвращает options_
```

<a id="sym-300623"></a>

## Type::_internal_has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1567 · function

```
bool Type::_internal_has_source_context() const
```

AST · строки 1567–1569

```
1568 Возвращает this != internal_default_instance() && source_context_ != nullptr
```

<a id="sym-300624"></a>

## Type::has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1570 · function

```
bool Type::has_source_context() const
```

Возвращает результат _internal_has_source_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1570–1572

```
1571 Возвращает _internal_has_source_context()
```

<a id="sym-300625"></a>

## Type::_internal_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1573 · function

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Type::_internal_source_context() const
```

Границы Ctags · строки 1573–1577

```
1574 Объявляет — const ::PROTOBUF_NAMESPACE_ID::SourceContext* p = source_context_;
1575 Возвращает p != nullptr ? *p : reinterpret_cast<const ::PROTOBUF_NAMESPACE_ID::SourceContext&>( ::PROTOBUF_NAMESPACE_ID::_SourceContext_default_instance_)
```

<a id="sym-300626"></a>

## Type::source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1578 · function

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Type::source_context() const
```

Возвращает результат _internal_source_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1578–1581

```
1580 Возвращает _internal_source_context()
```

<a id="sym-300627"></a>

## Type::unsafe_arena_set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1582 · function

```
void Type::unsafe_arena_set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

AST · строки 1582–1594

```
1584 Если (GetArenaForAllocation() == nullptr)
1585   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(source_context_)
1587 Записывает в source_context_ значение source_context
1588 Если (source_context)
1590 Иначе
```

<a id="sym-300628"></a>

## Type::release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1595 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Type::release_source_context()
```

AST · строки 1595–1609

```
1597 Объявляет — ::PROTOBUF_NAMESPACE_ID::SourceContext* temp = source_context_;
1598 Записывает в source_context_ значение nullptr
1599 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
1600   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
1601   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1602   Если (GetArenaForAllocation() == nullptr)
1602     Операция — delete old
1603   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
1604     Если (GetArenaForAllocation() != nullptr)
1605       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1608 Возвращает temp
```

<a id="sym-300629"></a>

## Type::unsafe_arena_release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1610 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Type::unsafe_arena_release_source_context()
```

AST · строки 1610–1616

```
1613 Объявляет — ::PROTOBUF_NAMESPACE_ID::SourceContext* temp = source_context_;
1614 Записывает в source_context_ значение nullptr
1615 Возвращает temp
```

<a id="sym-300630"></a>

## Type::_internal_mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1617 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Type::_internal_mutable_source_context()
```

AST · строки 1617–1624

```
1619 Если (source_context_ == nullptr)
1620   Объявляет — auto* p = CreateMaybeMessage<::PROTOBUF_NAMESPACE_ID::SourceContext>(GetArenaForAllocation());
1621   Записывает в source_context_ значение p
1623 Возвращает source_context_
```

<a id="sym-300631"></a>

## Type::mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1625 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Type::mutable_source_context()
```

AST · строки 1625–1629

```
1626 Объявляет — ::PROTOBUF_NAMESPACE_ID::SourceContext* _msg = _internal_mutable_source_context();
1628 Возвращает _msg
```

<a id="sym-300632"></a>

## Type::set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1630 · function

```
void Type::set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

AST · строки 1630–1649

```
1631 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
1632 Если (message_arena == nullptr)
1633   Операция — delete reinterpret_cast< ::PROTOBUF_NAMESPACE_ID::MessageLite*>(source_context_)
1635 Если (source_context)
1636   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena( reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(source_context));
1639   Если (message_arena != submessage_arena)
1640     Записывает в source_context значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, source_context, submessage_arena)
1644 Иначе
1647 Записывает в source_context_ значение source_context
```

<a id="sym-300633"></a>

## Type::clear_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1652 · function

```
void Type::clear_syntax()
```

Выполняет присваивание syntax_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1652–1654

```
1653 Записывает в syntax_ значение 0
```

<a id="sym-300634"></a>

## Type::_internal_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1655 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Type::_internal_syntax() const
```

AST · строки 1655–1657

```
1656 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::Syntax >(syntax_)
```

<a id="sym-300635"></a>

## Type::syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1658 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Type::syntax() const
```

Возвращает результат _internal_syntax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1658–1661

```
1660 Возвращает _internal_syntax()
```

<a id="sym-300636"></a>

## Type::_internal_set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1662 · function

```
void Type::_internal_set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Выполняет присваивание syntax_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1662–1665

```
1664 Записывает в syntax_ значение value
```

<a id="sym-300637"></a>

## Type::set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1666 · function

```
void Type::set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Передаёт управление _internal_set_syntax с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1666–1669

```
1667 Вызывает _internal_set_syntax(value)
```

<a id="sym-300638"></a>

## Field::clear_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1676 · function

```
void Field::clear_kind()
```

Выполняет присваивание kind_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1676–1678

```
1677 Записывает в kind_ значение 0
```

<a id="sym-300639"></a>

## Field::_internal_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1679 · function

```
::PROTOBUF_NAMESPACE_ID::Field_Kind Field::_internal_kind() const
```

AST · строки 1679–1681

```
1680 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::Field_Kind >(kind_)
```

<a id="sym-300640"></a>

## Field::kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1682 · function

```
::PROTOBUF_NAMESPACE_ID::Field_Kind Field::kind() const
```

Возвращает результат _internal_kind без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1682–1685

```
1684 Возвращает _internal_kind()
```

<a id="sym-300641"></a>

## Field::_internal_set_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1686 · function

```
void Field::_internal_set_kind(::PROTOBUF_NAMESPACE_ID::Field_Kind value)
```

Выполняет присваивание kind_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1686–1689

```
1688 Записывает в kind_ значение value
```

<a id="sym-300642"></a>

## Field::set_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1690 · function

```
void Field::set_kind(::PROTOBUF_NAMESPACE_ID::Field_Kind value)
```

Передаёт управление _internal_set_kind с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1690–1693

```
1691 Вызывает _internal_set_kind(value)
```

<a id="sym-300643"></a>

## Field::clear_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1696 · function

```
void Field::clear_cardinality()
```

Выполняет присваивание cardinality_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1696–1698

```
1697 Записывает в cardinality_ значение 0
```

<a id="sym-300644"></a>

## Field::_internal_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1699 · function

```
::PROTOBUF_NAMESPACE_ID::Field_Cardinality Field::_internal_cardinality() const
```

AST · строки 1699–1701

```
1700 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::Field_Cardinality >(cardinality_)
```

<a id="sym-300645"></a>

## Field::cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1702 · function

```
::PROTOBUF_NAMESPACE_ID::Field_Cardinality Field::cardinality() const
```

Возвращает результат _internal_cardinality без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1702–1705

```
1704 Возвращает _internal_cardinality()
```

<a id="sym-300646"></a>

## Field::_internal_set_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1706 · function

```
void Field::_internal_set_cardinality(::PROTOBUF_NAMESPACE_ID::Field_Cardinality value)
```

Выполняет присваивание cardinality_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1706–1709

```
1708 Записывает в cardinality_ значение value
```

<a id="sym-300647"></a>

## Field::set_cardinality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1710 · function

```
void Field::set_cardinality(::PROTOBUF_NAMESPACE_ID::Field_Cardinality value)
```

Передаёт управление _internal_set_cardinality с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1710–1713

```
1711 Вызывает _internal_set_cardinality(value)
```

<a id="sym-300648"></a>

## Field::clear_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1716 · function

```
void Field::clear_number()
```

Выполняет присваивание number_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1716–1718

```
1717 Записывает в number_ значение 0
```

<a id="sym-300649"></a>

## Field::_internal_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1719 · function

```
int32_t Field::_internal_number() const
```

AST · строки 1719–1721

```
1720 Возвращает number_
```

<a id="sym-300650"></a>

## Field::number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1722 · function

```
int32_t Field::number() const
```

Возвращает результат _internal_number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1722–1725

```
1724 Возвращает _internal_number()
```

<a id="sym-300651"></a>

## Field::_internal_set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1726 · function

```
void Field::_internal_set_number(int32_t value)
```

Выполняет присваивание number_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1726–1729

```
1728 Записывает в number_ значение value
```

<a id="sym-300652"></a>

## Field::set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1730 · function

```
void Field::set_number(int32_t value)
```

Передаёт управление _internal_set_number с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1730–1733

```
1731 Вызывает _internal_set_number(value)
```

<a id="sym-300653"></a>

## Field::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1736 · function

```
void Field::clear_name()
```

Передаёт управление name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1736–1738

```
1737 Вызывает name_.ClearToEmpty()
```

<a id="sym-300654"></a>

## Field::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1739 · function

```
const std::string & Field::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1739–1742

```
1741 Возвращает _internal_name()
```

<a id="sym-300655"></a>

## Field::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1745 · function

```
PROTOBUF_ALWAYS_INLINE void Field::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 1745–1749

```
1747 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300656"></a>

## Field::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1750 · function

```
std::string * Field::mutable_name()
```

AST · строки 1750–1754

```
1751 Объявляет — std::string* _s = _internal_mutable_name();
1753 Возвращает _s
```

<a id="sym-300657"></a>

## Field::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1755 · function

```
const std::string & Field::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1755–1757

```
1756 Возвращает name_.Get()
```

<a id="sym-300658"></a>

## Field::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1758 · function

```
void Field::_internal_set_name(const std::string & value)
```

AST · строки 1758–1761

```
1760 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-300659"></a>

## Field::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1762 · function

```
std::string * Field::_internal_mutable_name()
```

AST · строки 1762–1765

```
1764 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-300660"></a>

## Field::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1766 · function

```
std::string * Field::release_name()
```

Возвращает результат name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1766–1769

```
1768 Возвращает name_.Release()
```

<a id="sym-300661"></a>

## Field::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1770 · function

```
void Field::set_allocated_name(std::string * name)
```

AST · строки 1770–1783

```
1771 Если (name != nullptr)
1773 Иначе
1776 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
1777 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1778   Если (name_.IsDefault())
1779     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-300662"></a>

## Field::clear_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1786 · function

```
void Field::clear_type_url()
```

Передаёт управление type_url_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1786–1788

```
1787 Вызывает type_url_.ClearToEmpty()
```

<a id="sym-300663"></a>

## Field::type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1789 · function

```
const std::string & Field::type_url() const
```

Возвращает результат _internal_type_url без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1789–1792

```
1791 Возвращает _internal_type_url()
```

<a id="sym-300664"></a>

## Field::set_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1795 · function

```
PROTOBUF_ALWAYS_INLINE void Field::set_type_url(ArgT0 && arg0,ArgT...args)
```

AST · строки 1795–1799

```
1797 Вызывает type_url_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300665"></a>

## Field::mutable_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1800 · function

```
std::string * Field::mutable_type_url()
```

AST · строки 1800–1804

```
1801 Объявляет — std::string* _s = _internal_mutable_type_url();
1803 Возвращает _s
```

<a id="sym-300666"></a>

## Field::_internal_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1805 · function

```
const std::string & Field::_internal_type_url() const
```

Возвращает результат type_url_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1805–1807

```
1806 Возвращает type_url_.Get()
```

<a id="sym-300667"></a>

## Field::_internal_set_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1808 · function

```
void Field::_internal_set_type_url(const std::string & value)
```

AST · строки 1808–1811

```
1810 Вызывает type_url_.Set(value, GetArenaForAllocation())
```

<a id="sym-300668"></a>

## Field::_internal_mutable_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1812 · function

```
std::string * Field::_internal_mutable_type_url()
```

AST · строки 1812–1815

```
1814 Возвращает type_url_.Mutable(GetArenaForAllocation())
```

<a id="sym-300669"></a>

## Field::release_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1816 · function

```
std::string * Field::release_type_url()
```

Возвращает результат type_url_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1816–1819

```
1818 Возвращает type_url_.Release()
```

<a id="sym-300670"></a>

## Field::set_allocated_type_url

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1820 · function

```
void Field::set_allocated_type_url(std::string * type_url)
```

AST · строки 1820–1833

```
1821 Если (type_url != nullptr)
1823 Иначе
1826 Вызывает type_url_.SetAllocated(type_url, GetArenaForAllocation())
1827 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1828   Если (type_url_.IsDefault())
1829     Вызывает type_url_.Set("", GetArenaForAllocation())
```

<a id="sym-300671"></a>

## Field::clear_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1836 · function

```
void Field::clear_oneof_index()
```

Выполняет присваивание oneof_index_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1836–1838

```
1837 Записывает в oneof_index_ значение 0
```

<a id="sym-300672"></a>

## Field::_internal_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1839 · function

```
int32_t Field::_internal_oneof_index() const
```

AST · строки 1839–1841

```
1840 Возвращает oneof_index_
```

<a id="sym-300673"></a>

## Field::oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1842 · function

```
int32_t Field::oneof_index() const
```

Возвращает результат _internal_oneof_index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1842–1845

```
1844 Возвращает _internal_oneof_index()
```

<a id="sym-300674"></a>

## Field::_internal_set_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1846 · function

```
void Field::_internal_set_oneof_index(int32_t value)
```

Выполняет присваивание oneof_index_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1846–1849

```
1848 Записывает в oneof_index_ значение value
```

<a id="sym-300675"></a>

## Field::set_oneof_index

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1850 · function

```
void Field::set_oneof_index(int32_t value)
```

Передаёт управление _internal_set_oneof_index с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1850–1853

```
1851 Вызывает _internal_set_oneof_index(value)
```

<a id="sym-300676"></a>

## Field::clear_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1856 · function

```
void Field::clear_packed()
```

Выполняет присваивание packed_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1856–1858

```
1857 Записывает в packed_ значение false
```

<a id="sym-300677"></a>

## Field::_internal_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1859 · function

```
bool Field::_internal_packed() const
```

AST · строки 1859–1861

```
1860 Возвращает packed_
```

<a id="sym-300678"></a>

## Field::packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1862 · function

```
bool Field::packed() const
```

Возвращает результат _internal_packed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1862–1865

```
1864 Возвращает _internal_packed()
```

<a id="sym-300679"></a>

## Field::_internal_set_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1866 · function

```
void Field::_internal_set_packed(bool value)
```

Выполняет присваивание packed_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1866–1869

```
1868 Записывает в packed_ значение value
```

<a id="sym-300680"></a>

## Field::set_packed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1870 · function

```
void Field::set_packed(bool value)
```

Передаёт управление _internal_set_packed с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1870–1873

```
1871 Вызывает _internal_set_packed(value)
```

<a id="sym-300681"></a>

## Field::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1876 · function

```
int Field::_internal_options_size() const
```

Возвращает результат options_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1876–1878

```
1877 Возвращает options_.size()
```

<a id="sym-300682"></a>

## Field::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1879 · function

```
int Field::options_size() const
```

Возвращает результат _internal_options_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1879–1881

```
1880 Возвращает _internal_options_size()
```

<a id="sym-300683"></a>

## Field::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1882 · function

```
void Field::clear_options()
```

Передаёт управление options_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1882–1884

```
1883 Вызывает options_.Clear()
```

<a id="sym-300684"></a>

## Field::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1885 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Field::mutable_options(int index)
```

Возвращает результат options_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1885–1888

```
1887 Возвращает options_.Mutable(index)
```

<a id="sym-300685"></a>

## Field::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1890 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * Field::mutable_options()
```

Применяет унарный оператор & к options_ и возвращает результат.

AST · строки 1890–1893

```
1892 Возвращает &options_
```

<a id="sym-300686"></a>

## Field::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1894 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Field::_internal_options(int index) const
```

Возвращает результат options_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1894–1896

```
1895 Возвращает options_.Get(index)
```

<a id="sym-300687"></a>

## Field::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1897 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Field::options(int index) const
```

Возвращает результат _internal_options с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1897–1900

```
1899 Возвращает _internal_options(index)
```

<a id="sym-300688"></a>

## Field::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1901 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Field::_internal_add_options()
```

Возвращает результат options_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1901–1903

```
1902 Возвращает options_.Add()
```

<a id="sym-300689"></a>

## Field::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1904 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Field::add_options()
```

AST · строки 1904–1908

```
1905 Объявляет — ::PROTOBUF_NAMESPACE_ID::Option* _add = _internal_add_options();
1907 Возвращает _add
```

<a id="sym-300690"></a>

## Field::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1910 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & Field::options() const
```

AST · строки 1910–1913

```
1912 Возвращает options_
```

<a id="sym-300691"></a>

## Field::clear_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1916 · function

```
void Field::clear_json_name()
```

Передаёт управление json_name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1916–1918

```
1917 Вызывает json_name_.ClearToEmpty()
```

<a id="sym-300692"></a>

## Field::json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1919 · function

```
const std::string & Field::json_name() const
```

Возвращает результат _internal_json_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1919–1922

```
1921 Возвращает _internal_json_name()
```

<a id="sym-300693"></a>

## Field::set_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1925 · function

```
PROTOBUF_ALWAYS_INLINE void Field::set_json_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 1925–1929

```
1927 Вызывает json_name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300694"></a>

## Field::mutable_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1930 · function

```
std::string * Field::mutable_json_name()
```

AST · строки 1930–1934

```
1931 Объявляет — std::string* _s = _internal_mutable_json_name();
1933 Возвращает _s
```

<a id="sym-300695"></a>

## Field::_internal_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1935 · function

```
const std::string & Field::_internal_json_name() const
```

Возвращает результат json_name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1935–1937

```
1936 Возвращает json_name_.Get()
```

<a id="sym-300696"></a>

## Field::_internal_set_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1938 · function

```
void Field::_internal_set_json_name(const std::string & value)
```

AST · строки 1938–1941

```
1940 Вызывает json_name_.Set(value, GetArenaForAllocation())
```

<a id="sym-300697"></a>

## Field::_internal_mutable_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1942 · function

```
std::string * Field::_internal_mutable_json_name()
```

AST · строки 1942–1945

```
1944 Возвращает json_name_.Mutable(GetArenaForAllocation())
```

<a id="sym-300698"></a>

## Field::release_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1946 · function

```
std::string * Field::release_json_name()
```

Возвращает результат json_name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1946–1949

```
1948 Возвращает json_name_.Release()
```

<a id="sym-300699"></a>

## Field::set_allocated_json_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1950 · function

```
void Field::set_allocated_json_name(std::string * json_name)
```

AST · строки 1950–1963

```
1951 Если (json_name != nullptr)
1953 Иначе
1956 Вызывает json_name_.SetAllocated(json_name, GetArenaForAllocation())
1957 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1958   Если (json_name_.IsDefault())
1959     Вызывает json_name_.Set("", GetArenaForAllocation())
```

<a id="sym-300700"></a>

## Field::clear_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1966 · function

```
void Field::clear_default_value()
```

Передаёт управление default_value_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1966–1968

```
1967 Вызывает default_value_.ClearToEmpty()
```

<a id="sym-300701"></a>

## Field::default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1969 · function

```
const std::string & Field::default_value() const
```

Возвращает результат _internal_default_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1969–1972

```
1971 Возвращает _internal_default_value()
```

<a id="sym-300702"></a>

## Field::set_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1975 · function

```
PROTOBUF_ALWAYS_INLINE void Field::set_default_value(ArgT0 && arg0,ArgT...args)
```

AST · строки 1975–1979

```
1977 Вызывает default_value_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300703"></a>

## Field::mutable_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1980 · function

```
std::string * Field::mutable_default_value()
```

AST · строки 1980–1984

```
1981 Объявляет — std::string* _s = _internal_mutable_default_value();
1983 Возвращает _s
```

<a id="sym-300704"></a>

## Field::_internal_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1985 · function

```
const std::string & Field::_internal_default_value() const
```

Возвращает результат default_value_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1985–1987

```
1986 Возвращает default_value_.Get()
```

<a id="sym-300705"></a>

## Field::_internal_set_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1988 · function

```
void Field::_internal_set_default_value(const std::string & value)
```

AST · строки 1988–1991

```
1990 Вызывает default_value_.Set(value, GetArenaForAllocation())
```

<a id="sym-300706"></a>

## Field::_internal_mutable_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1992 · function

```
std::string * Field::_internal_mutable_default_value()
```

AST · строки 1992–1995

```
1994 Возвращает default_value_.Mutable(GetArenaForAllocation())
```

<a id="sym-300707"></a>

## Field::release_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 1996 · function

```
std::string * Field::release_default_value()
```

Возвращает результат default_value_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1996–1999

```
1998 Возвращает default_value_.Release()
```

<a id="sym-300708"></a>

## Field::set_allocated_default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2000 · function

```
void Field::set_allocated_default_value(std::string * default_value)
```

AST · строки 2000–2013

```
2001 Если (default_value != nullptr)
2003 Иначе
2006 Вызывает default_value_.SetAllocated(default_value, GetArenaForAllocation())
2007 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
2008   Если (default_value_.IsDefault())
2009     Вызывает default_value_.Set("", GetArenaForAllocation())
```

<a id="sym-300709"></a>

## Enum::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2020 · function

```
void Enum::clear_name()
```

Передаёт управление name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2020–2022

```
2021 Вызывает name_.ClearToEmpty()
```

<a id="sym-300710"></a>

## Enum::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2023 · function

```
const std::string & Enum::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2023–2026

```
2025 Возвращает _internal_name()
```

<a id="sym-300711"></a>

## Enum::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2029 · function

```
PROTOBUF_ALWAYS_INLINE void Enum::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 2029–2033

```
2031 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300712"></a>

## Enum::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2034 · function

```
std::string * Enum::mutable_name()
```

AST · строки 2034–2038

```
2035 Объявляет — std::string* _s = _internal_mutable_name();
2037 Возвращает _s
```

<a id="sym-300713"></a>

## Enum::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2039 · function

```
const std::string & Enum::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2039–2041

```
2040 Возвращает name_.Get()
```

<a id="sym-300714"></a>

## Enum::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2042 · function

```
void Enum::_internal_set_name(const std::string & value)
```

AST · строки 2042–2045

```
2044 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-300715"></a>

## Enum::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2046 · function

```
std::string * Enum::_internal_mutable_name()
```

AST · строки 2046–2049

```
2048 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-300716"></a>

## Enum::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2050 · function

```
std::string * Enum::release_name()
```

Возвращает результат name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2050–2053

```
2052 Возвращает name_.Release()
```

<a id="sym-300717"></a>

## Enum::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2054 · function

```
void Enum::set_allocated_name(std::string * name)
```

AST · строки 2054–2067

```
2055 Если (name != nullptr)
2057 Иначе
2060 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
2061 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
2062   Если (name_.IsDefault())
2063     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-300718"></a>

## Enum::_internal_enumvalue_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2070 · function

```
int Enum::_internal_enumvalue_size() const
```

Возвращает результат enumvalue_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2070–2072

```
2071 Возвращает enumvalue_.size()
```

<a id="sym-300719"></a>

## Enum::enumvalue_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2073 · function

```
int Enum::enumvalue_size() const
```

Возвращает результат _internal_enumvalue_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2073–2075

```
2074 Возвращает _internal_enumvalue_size()
```

<a id="sym-300720"></a>

## Enum::clear_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2076 · function

```
void Enum::clear_enumvalue()
```

Передаёт управление enumvalue_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2076–2078

```
2077 Вызывает enumvalue_.Clear()
```

<a id="sym-300721"></a>

## Enum::mutable_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2079 · function

```
::PROTOBUF_NAMESPACE_ID::EnumValue * Enum::mutable_enumvalue(int index)
```

Возвращает результат enumvalue_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2079–2082

```
2081 Возвращает enumvalue_.Mutable(index)
```

<a id="sym-300722"></a>

## Enum::mutable_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2084 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::EnumValue> * Enum::mutable_enumvalue()
```

Применяет унарный оператор & к enumvalue_ и возвращает результат.

AST · строки 2084–2087

```
2086 Возвращает &enumvalue_
```

<a id="sym-300723"></a>

## Enum::_internal_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2088 · function

```
const::PROTOBUF_NAMESPACE_ID::EnumValue & Enum::_internal_enumvalue(int index) const
```

Возвращает результат enumvalue_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2088–2090

```
2089 Возвращает enumvalue_.Get(index)
```

<a id="sym-300724"></a>

## Enum::enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2091 · function

```
const::PROTOBUF_NAMESPACE_ID::EnumValue & Enum::enumvalue(int index) const
```

Возвращает результат _internal_enumvalue с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2091–2094

```
2093 Возвращает _internal_enumvalue(index)
```

<a id="sym-300725"></a>

## Enum::_internal_add_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2095 · function

```
::PROTOBUF_NAMESPACE_ID::EnumValue * Enum::_internal_add_enumvalue()
```

Возвращает результат enumvalue_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2095–2097

```
2096 Возвращает enumvalue_.Add()
```

<a id="sym-300726"></a>

## Enum::add_enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2098 · function

```
::PROTOBUF_NAMESPACE_ID::EnumValue * Enum::add_enumvalue()
```

AST · строки 2098–2102

```
2099 Объявляет — ::PROTOBUF_NAMESPACE_ID::EnumValue* _add = _internal_add_enumvalue();
2101 Возвращает _add
```

<a id="sym-300727"></a>

## Enum::enumvalue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2104 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::EnumValue> & Enum::enumvalue() const
```

AST · строки 2104–2107

```
2106 Возвращает enumvalue_
```

<a id="sym-300728"></a>

## Enum::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2110 · function

```
int Enum::_internal_options_size() const
```

Возвращает результат options_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2110–2112

```
2111 Возвращает options_.size()
```

<a id="sym-300729"></a>

## Enum::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2113 · function

```
int Enum::options_size() const
```

Возвращает результат _internal_options_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2113–2115

```
2114 Возвращает _internal_options_size()
```

<a id="sym-300730"></a>

## Enum::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2116 · function

```
void Enum::clear_options()
```

Передаёт управление options_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2116–2118

```
2117 Вызывает options_.Clear()
```

<a id="sym-300731"></a>

## Enum::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2119 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Enum::mutable_options(int index)
```

Возвращает результат options_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2119–2122

```
2121 Возвращает options_.Mutable(index)
```

<a id="sym-300732"></a>

## Enum::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2124 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * Enum::mutable_options()
```

Применяет унарный оператор & к options_ и возвращает результат.

AST · строки 2124–2127

```
2126 Возвращает &options_
```

<a id="sym-300733"></a>

## Enum::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2128 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Enum::_internal_options(int index) const
```

Возвращает результат options_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2128–2130

```
2129 Возвращает options_.Get(index)
```

<a id="sym-300734"></a>

## Enum::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2131 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & Enum::options(int index) const
```

Возвращает результат _internal_options с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2131–2134

```
2133 Возвращает _internal_options(index)
```

<a id="sym-300735"></a>

## Enum::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2135 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Enum::_internal_add_options()
```

Возвращает результат options_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2135–2137

```
2136 Возвращает options_.Add()
```

<a id="sym-300736"></a>

## Enum::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2138 · function

```
::PROTOBUF_NAMESPACE_ID::Option * Enum::add_options()
```

AST · строки 2138–2142

```
2139 Объявляет — ::PROTOBUF_NAMESPACE_ID::Option* _add = _internal_add_options();
2141 Возвращает _add
```

<a id="sym-300737"></a>

## Enum::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2144 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & Enum::options() const
```

AST · строки 2144–2147

```
2146 Возвращает options_
```

<a id="sym-300738"></a>

## Enum::_internal_has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2150 · function

```
bool Enum::_internal_has_source_context() const
```

AST · строки 2150–2152

```
2151 Возвращает this != internal_default_instance() && source_context_ != nullptr
```

<a id="sym-300739"></a>

## Enum::has_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2153 · function

```
bool Enum::has_source_context() const
```

Возвращает результат _internal_has_source_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2153–2155

```
2154 Возвращает _internal_has_source_context()
```

<a id="sym-300740"></a>

## Enum::_internal_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2156 · function

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Enum::_internal_source_context() const
```

Границы Ctags · строки 2156–2160

```
2157 Объявляет — const ::PROTOBUF_NAMESPACE_ID::SourceContext* p = source_context_;
2158 Возвращает p != nullptr ? *p : reinterpret_cast<const ::PROTOBUF_NAMESPACE_ID::SourceContext&>( ::PROTOBUF_NAMESPACE_ID::_SourceContext_default_instance_)
```

<a id="sym-300741"></a>

## Enum::source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2161 · function

```
const::PROTOBUF_NAMESPACE_ID::SourceContext & Enum::source_context() const
```

Возвращает результат _internal_source_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2161–2164

```
2163 Возвращает _internal_source_context()
```

<a id="sym-300742"></a>

## Enum::unsafe_arena_set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2165 · function

```
void Enum::unsafe_arena_set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

AST · строки 2165–2177

```
2167 Если (GetArenaForAllocation() == nullptr)
2168   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(source_context_)
2170 Записывает в source_context_ значение source_context
2171 Если (source_context)
2173 Иначе
```

<a id="sym-300743"></a>

## Enum::release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2178 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::release_source_context()
```

AST · строки 2178–2192

```
2180 Объявляет — ::PROTOBUF_NAMESPACE_ID::SourceContext* temp = source_context_;
2181 Записывает в source_context_ значение nullptr
2182 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
2183   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
2184   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
2185   Если (GetArenaForAllocation() == nullptr)
2185     Операция — delete old
2186   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
2187     Если (GetArenaForAllocation() != nullptr)
2188       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
2191 Возвращает temp
```

<a id="sym-300744"></a>

## Enum::unsafe_arena_release_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2193 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::unsafe_arena_release_source_context()
```

AST · строки 2193–2199

```
2196 Объявляет — ::PROTOBUF_NAMESPACE_ID::SourceContext* temp = source_context_;
2197 Записывает в source_context_ значение nullptr
2198 Возвращает temp
```

<a id="sym-300745"></a>

## Enum::_internal_mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2200 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::_internal_mutable_source_context()
```

AST · строки 2200–2207

```
2202 Если (source_context_ == nullptr)
2203   Объявляет — auto* p = CreateMaybeMessage<::PROTOBUF_NAMESPACE_ID::SourceContext>(GetArenaForAllocation());
2204   Записывает в source_context_ значение p
2206 Возвращает source_context_
```

<a id="sym-300746"></a>

## Enum::mutable_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2208 · function

```
::PROTOBUF_NAMESPACE_ID::SourceContext * Enum::mutable_source_context()
```

AST · строки 2208–2212

```
2209 Объявляет — ::PROTOBUF_NAMESPACE_ID::SourceContext* _msg = _internal_mutable_source_context();
2211 Возвращает _msg
```

<a id="sym-300747"></a>

## Enum::set_allocated_source_context

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2213 · function

```
void Enum::set_allocated_source_context(::PROTOBUF_NAMESPACE_ID::SourceContext * source_context)
```

AST · строки 2213–2232

```
2214 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
2215 Если (message_arena == nullptr)
2216   Операция — delete reinterpret_cast< ::PROTOBUF_NAMESPACE_ID::MessageLite*>(source_context_)
2218 Если (source_context)
2219   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena( reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(source_context));
2222   Если (message_arena != submessage_arena)
2223     Записывает в source_context значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, source_context, submessage_arena)
2227 Иначе
2230 Записывает в source_context_ значение source_context
```

<a id="sym-300748"></a>

## Enum::clear_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2235 · function

```
void Enum::clear_syntax()
```

Выполняет присваивание syntax_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2235–2237

```
2236 Записывает в syntax_ значение 0
```

<a id="sym-300749"></a>

## Enum::_internal_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2238 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Enum::_internal_syntax() const
```

AST · строки 2238–2240

```
2239 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::Syntax >(syntax_)
```

<a id="sym-300750"></a>

## Enum::syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2241 · function

```
::PROTOBUF_NAMESPACE_ID::Syntax Enum::syntax() const
```

Возвращает результат _internal_syntax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2241–2244

```
2243 Возвращает _internal_syntax()
```

<a id="sym-300751"></a>

## Enum::_internal_set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2245 · function

```
void Enum::_internal_set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Выполняет присваивание syntax_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2245–2248

```
2247 Записывает в syntax_ значение value
```

<a id="sym-300752"></a>

## Enum::set_syntax

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2249 · function

```
void Enum::set_syntax(::PROTOBUF_NAMESPACE_ID::Syntax value)
```

Передаёт управление _internal_set_syntax с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 2249–2252

```
2250 Вызывает _internal_set_syntax(value)
```

<a id="sym-300753"></a>

## EnumValue::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2259 · function

```
void EnumValue::clear_name()
```

Передаёт управление name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2259–2261

```
2260 Вызывает name_.ClearToEmpty()
```

<a id="sym-300754"></a>

## EnumValue::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2262 · function

```
const std::string & EnumValue::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2262–2265

```
2264 Возвращает _internal_name()
```

<a id="sym-300755"></a>

## EnumValue::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2268 · function

```
PROTOBUF_ALWAYS_INLINE void EnumValue::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 2268–2272

```
2270 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300756"></a>

## EnumValue::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2273 · function

```
std::string * EnumValue::mutable_name()
```

AST · строки 2273–2277

```
2274 Объявляет — std::string* _s = _internal_mutable_name();
2276 Возвращает _s
```

<a id="sym-300757"></a>

## EnumValue::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2278 · function

```
const std::string & EnumValue::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2278–2280

```
2279 Возвращает name_.Get()
```

<a id="sym-300758"></a>

## EnumValue::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2281 · function

```
void EnumValue::_internal_set_name(const std::string & value)
```

AST · строки 2281–2284

```
2283 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-300759"></a>

## EnumValue::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2285 · function

```
std::string * EnumValue::_internal_mutable_name()
```

AST · строки 2285–2288

```
2287 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-300760"></a>

## EnumValue::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2289 · function

```
std::string * EnumValue::release_name()
```

Возвращает результат name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2289–2292

```
2291 Возвращает name_.Release()
```

<a id="sym-300761"></a>

## EnumValue::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2293 · function

```
void EnumValue::set_allocated_name(std::string * name)
```

AST · строки 2293–2306

```
2294 Если (name != nullptr)
2296 Иначе
2299 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
2300 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
2301   Если (name_.IsDefault())
2302     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-300762"></a>

## EnumValue::clear_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2309 · function

```
void EnumValue::clear_number()
```

Выполняет присваивание number_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2309–2311

```
2310 Записывает в number_ значение 0
```

<a id="sym-300763"></a>

## EnumValue::_internal_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2312 · function

```
int32_t EnumValue::_internal_number() const
```

AST · строки 2312–2314

```
2313 Возвращает number_
```

<a id="sym-300764"></a>

## EnumValue::number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2315 · function

```
int32_t EnumValue::number() const
```

Возвращает результат _internal_number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2315–2318

```
2317 Возвращает _internal_number()
```

<a id="sym-300765"></a>

## EnumValue::_internal_set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2319 · function

```
void EnumValue::_internal_set_number(int32_t value)
```

Выполняет присваивание number_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2319–2322

```
2321 Записывает в number_ значение value
```

<a id="sym-300766"></a>

## EnumValue::set_number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2323 · function

```
void EnumValue::set_number(int32_t value)
```

Передаёт управление _internal_set_number с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 2323–2326

```
2324 Вызывает _internal_set_number(value)
```

<a id="sym-300767"></a>

## EnumValue::_internal_options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2329 · function

```
int EnumValue::_internal_options_size() const
```

Возвращает результат options_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2329–2331

```
2330 Возвращает options_.size()
```

<a id="sym-300768"></a>

## EnumValue::options_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2332 · function

```
int EnumValue::options_size() const
```

Возвращает результат _internal_options_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2332–2334

```
2333 Возвращает _internal_options_size()
```

<a id="sym-300769"></a>

## EnumValue::clear_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2335 · function

```
void EnumValue::clear_options()
```

Передаёт управление options_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2335–2337

```
2336 Вызывает options_.Clear()
```

<a id="sym-300770"></a>

## EnumValue::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2338 · function

```
::PROTOBUF_NAMESPACE_ID::Option * EnumValue::mutable_options(int index)
```

Возвращает результат options_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2338–2341

```
2340 Возвращает options_.Mutable(index)
```

<a id="sym-300771"></a>

## EnumValue::mutable_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2343 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> * EnumValue::mutable_options()
```

Применяет унарный оператор & к options_ и возвращает результат.

AST · строки 2343–2346

```
2345 Возвращает &options_
```

<a id="sym-300772"></a>

## EnumValue::_internal_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2347 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & EnumValue::_internal_options(int index) const
```

Возвращает результат options_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2347–2349

```
2348 Возвращает options_.Get(index)
```

<a id="sym-300773"></a>

## EnumValue::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2350 · function

```
const::PROTOBUF_NAMESPACE_ID::Option & EnumValue::options(int index) const
```

Возвращает результат _internal_options с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2350–2353

```
2352 Возвращает _internal_options(index)
```

<a id="sym-300774"></a>

## EnumValue::_internal_add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2354 · function

```
::PROTOBUF_NAMESPACE_ID::Option * EnumValue::_internal_add_options()
```

Возвращает результат options_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2354–2356

```
2355 Возвращает options_.Add()
```

<a id="sym-300775"></a>

## EnumValue::add_options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2357 · function

```
::PROTOBUF_NAMESPACE_ID::Option * EnumValue::add_options()
```

AST · строки 2357–2361

```
2358 Объявляет — ::PROTOBUF_NAMESPACE_ID::Option* _add = _internal_add_options();
2360 Возвращает _add
```

<a id="sym-300776"></a>

## EnumValue::options

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2363 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Option> & EnumValue::options() const
```

AST · строки 2363–2366

```
2365 Возвращает options_
```

<a id="sym-300777"></a>

## Option::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2373 · function

```
void Option::clear_name()
```

Передаёт управление name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2373–2375

```
2374 Вызывает name_.ClearToEmpty()
```

<a id="sym-300778"></a>

## Option::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2376 · function

```
const std::string & Option::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2376–2379

```
2378 Возвращает _internal_name()
```

<a id="sym-300779"></a>

## Option::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2382 · function

```
PROTOBUF_ALWAYS_INLINE void Option::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 2382–2386

```
2384 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-300780"></a>

## Option::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2387 · function

```
std::string * Option::mutable_name()
```

AST · строки 2387–2391

```
2388 Объявляет — std::string* _s = _internal_mutable_name();
2390 Возвращает _s
```

<a id="sym-300781"></a>

## Option::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2392 · function

```
const std::string & Option::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2392–2394

```
2393 Возвращает name_.Get()
```

<a id="sym-300782"></a>

## Option::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2395 · function

```
void Option::_internal_set_name(const std::string & value)
```

AST · строки 2395–2398

```
2397 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-300783"></a>

## Option::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2399 · function

```
std::string * Option::_internal_mutable_name()
```

AST · строки 2399–2402

```
2401 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-300784"></a>

## Option::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2403 · function

```
std::string * Option::release_name()
```

Возвращает результат name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2403–2406

```
2405 Возвращает name_.Release()
```

<a id="sym-300785"></a>

## Option::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2407 · function

```
void Option::set_allocated_name(std::string * name)
```

AST · строки 2407–2420

```
2408 Если (name != nullptr)
2410 Иначе
2413 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
2414 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
2415   Если (name_.IsDefault())
2416     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-300786"></a>

## Option::_internal_has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2423 · function

```
bool Option::_internal_has_value() const
```

AST · строки 2423–2425

```
2424 Возвращает this != internal_default_instance() && value_ != nullptr
```

<a id="sym-300787"></a>

## Option::has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2426 · function

```
bool Option::has_value() const
```

Возвращает результат _internal_has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2426–2428

```
2427 Возвращает _internal_has_value()
```

<a id="sym-300788"></a>

## Option::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2429 · function

```
const::PROTOBUF_NAMESPACE_ID::Any & Option::_internal_value() const
```

Границы Ctags · строки 2429–2433

```
2430 Объявляет — const ::PROTOBUF_NAMESPACE_ID::Any* p = value_;
2431 Возвращает p != nullptr ? *p : reinterpret_cast<const ::PROTOBUF_NAMESPACE_ID::Any&>( ::PROTOBUF_NAMESPACE_ID::_Any_default_instance_)
```

<a id="sym-300789"></a>

## Option::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2434 · function

```
const::PROTOBUF_NAMESPACE_ID::Any & Option::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2434–2437

```
2436 Возвращает _internal_value()
```

<a id="sym-300790"></a>

## Option::unsafe_arena_set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2438 · function

```
void Option::unsafe_arena_set_allocated_value(::PROTOBUF_NAMESPACE_ID::Any * value)
```

AST · строки 2438–2450

```
2440 Если (GetArenaForAllocation() == nullptr)
2441   Операция — delete reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(value_)
2443 Записывает в value_ значение value
2444 Если (value)
2446 Иначе
```

<a id="sym-300791"></a>

## Option::release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2451 · function

```
::PROTOBUF_NAMESPACE_ID::Any * Option::release_value()
```

AST · строки 2451–2465

```
2453 Объявляет — ::PROTOBUF_NAMESPACE_ID::Any* temp = value_;
2454 Записывает в value_ значение nullptr
2455 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
2456   Объявляет — auto* old = reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(temp);
2457   Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
2458   Если (GetArenaForAllocation() == nullptr)
2458     Операция — delete old
2459   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
2460     Если (GetArenaForAllocation() != nullptr)
2461       Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
2464 Возвращает temp
```

<a id="sym-300792"></a>

## Option::unsafe_arena_release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2466 · function

```
::PROTOBUF_NAMESPACE_ID::Any * Option::unsafe_arena_release_value()
```

AST · строки 2466–2472

```
2469 Объявляет — ::PROTOBUF_NAMESPACE_ID::Any* temp = value_;
2470 Записывает в value_ значение nullptr
2471 Возвращает temp
```

<a id="sym-300793"></a>

## Option::_internal_mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2473 · function

```
::PROTOBUF_NAMESPACE_ID::Any * Option::_internal_mutable_value()
```

AST · строки 2473–2480

```
2475 Если (value_ == nullptr)
2476   Объявляет — auto* p = CreateMaybeMessage<::PROTOBUF_NAMESPACE_ID::Any>(GetArenaForAllocation());
2477   Записывает в value_ значение p
2479 Возвращает value_
```

<a id="sym-300794"></a>

## Option::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2481 · function

```
::PROTOBUF_NAMESPACE_ID::Any * Option::mutable_value()
```

AST · строки 2481–2485

```
2482 Объявляет — ::PROTOBUF_NAMESPACE_ID::Any* _msg = _internal_mutable_value();
2484 Возвращает _msg
```

<a id="sym-300795"></a>

## Option::set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2486 · function

```
void Option::set_allocated_value(::PROTOBUF_NAMESPACE_ID::Any * value)
```

AST · строки 2486–2505

```
2487 Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* message_arena = GetArenaForAllocation();
2488 Если (message_arena == nullptr)
2489   Операция — delete reinterpret_cast< ::PROTOBUF_NAMESPACE_ID::MessageLite*>(value_)
2491 Если (value)
2492   Объявляет — ::PROTOBUF_NAMESPACE_ID::Arena* submessage_arena = ::PROTOBUF_NAMESPACE_ID::Arena::InternalGetOwningArena( reinterpret_cast<::PROTOBUF_NAMESPACE_ID::MessageLite*>(value));
2495   Если (message_arena != submessage_arena)
2496     Записывает в value значение ::PROTOBUF_NAMESPACE_ID::internal::GetOwnedMessage( message_arena, value, submessage_arena)
2500 Иначе
2503 Записывает в value_ значение value
```

<a id="sym-300796"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2527 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 2527–2529

```
2528 Возвращает ::PROTOBUF_NAMESPACE_ID::Field_Kind_descriptor()
```

<a id="sym-300797"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2532 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 2532–2534

```
2533 Возвращает ::PROTOBUF_NAMESPACE_ID::Field_Cardinality_descriptor()
```

<a id="sym-300798"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/type.pb.h, строка 2537 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 2537–2539

```
2538 Возвращает ::PROTOBUF_NAMESPACE_ID::Syntax_descriptor()
```

<a id="sym-300799"></a>

## google::protobuf::UnknownFieldSet::UnknownFieldSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 88 · prototype

```
google::protobuf::UnknownFieldSet::UnknownFieldSet()
```

[Разбор связанной реализации](symbols-0301.md#sym-300860)

<a id="sym-300800"></a>

## google::protobuf::UnknownFieldSet::~UnknownFieldSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 89 · prototype

```
google::protobuf::UnknownFieldSet::~UnknownFieldSet()
```

[Разбор связанной реализации](symbols-0301.md#sym-300861)

<a id="sym-300801"></a>

## google::protobuf::UnknownFieldSet::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 92 · prototype

```
void google::protobuf::UnknownFieldSet::Clear()
```

[Разбор связанной реализации](symbols-0301.md#sym-300863)

Комментарий исходника

```
Remove all fields.
```

<a id="sym-300802"></a>

## google::protobuf::UnknownFieldSet::ClearAndFreeMemory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 95 · prototype

```
void google::protobuf::UnknownFieldSet::ClearAndFreeMemory()
```

[Разбор связанной реализации](symbols-0301.md#sym-300862)

Комментарий исходника

```
Remove all fields and deallocate internal data objects
```

<a id="sym-300803"></a>

## google::protobuf::UnknownFieldSet::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 98 · prototype

```
bool google::protobuf::UnknownFieldSet::empty() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300864)

Комментарий исходника

```
Is this set empty?
```

<a id="sym-300804"></a>

## google::protobuf::UnknownFieldSet::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 101 · prototype

```
void google::protobuf::UnknownFieldSet::MergeFrom(const UnknownFieldSet & other)
```

Комментарий исходника

```
Merge the contents of some other UnknownFieldSet with this one.
```

<a id="sym-300805"></a>

## google::protobuf::UnknownFieldSet::MergeFromAndDestroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 104 · prototype

```
void google::protobuf::UnknownFieldSet::MergeFromAndDestroy(UnknownFieldSet * other)
```

Комментарий исходника

```
Similar to above, but this function will destroy the contents of other.
```

<a id="sym-300806"></a>

## google::protobuf::UnknownFieldSet::MergeToInternalMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 109 · prototype

```
void google::protobuf::UnknownFieldSet::MergeToInternalMetadata(const UnknownFieldSet & other,internal::InternalMetadata * metadata)
```

Комментарий исходника

```
Merge the contents an UnknownFieldSet with the UnknownFieldSet in
*metadata, if there is one.  If *metadata doesn't have an UnknownFieldSet
then add one to it and make it be a copy of the first arg.
```

<a id="sym-300807"></a>

## google::protobuf::UnknownFieldSet::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 113 · prototype

```
void google::protobuf::UnknownFieldSet::Swap(UnknownFieldSet * x)
```

[Разбор связанной реализации](symbols-0301.md#sym-300865)

Комментарий исходника

```
Swaps the contents of some other UnknownFieldSet with this one.
```

<a id="sym-300808"></a>

## google::protobuf::UnknownFieldSet::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 118 · prototype

```
size_t google::protobuf::UnknownFieldSet::SpaceUsedExcludingSelfLong() const
```

Комментарий исходника

```
Computes (an estimate of) the total number of bytes currently used for
storing the unknown fields in memory. Does NOT include
sizeof(*this) in the calculation.
```

<a id="sym-300809"></a>

## google::protobuf::UnknownFieldSet::SpaceUsedExcludingSelf

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 120 · function

```
int google::protobuf::UnknownFieldSet::SpaceUsedExcludingSelf() const
```

AST · строки 120–122

```
121 Возвращает internal::ToIntSize(SpaceUsedExcludingSelfLong())
```

<a id="sym-300810"></a>

## google::protobuf::UnknownFieldSet::SpaceUsedLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 125 · prototype

```
size_t google::protobuf::UnknownFieldSet::SpaceUsedLong() const
```

Комментарий исходника

```
Version of SpaceUsed() including sizeof(*this).
```

<a id="sym-300811"></a>

## google::protobuf::UnknownFieldSet::SpaceUsed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 127 · function

```
int google::protobuf::UnknownFieldSet::SpaceUsed() const
```

AST · строки 127–127

```
127 Возвращает internal::ToIntSize(SpaceUsedLong())
```

<a id="sym-300812"></a>

## google::protobuf::UnknownFieldSet::field_count

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 130 · prototype

```
int google::protobuf::UnknownFieldSet::field_count() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300866)

Комментарий исходника

```
Returns the number of fields present in the UnknownFieldSet.
```

<a id="sym-300813"></a>

## google::protobuf::UnknownFieldSet::field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 133 · prototype

```
const UnknownField & google::protobuf::UnknownFieldSet::field(int index) const
```

[Разбор связанной реализации](symbols-0301.md#sym-300867)

Комментарий исходника

```
Get a field in the set, where 0 <= index < field_count().  The fields
appear in the order in which they were added.
```

<a id="sym-300814"></a>

## google::protobuf::UnknownFieldSet::mutable_field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 137 · prototype

```
UnknownField * google::protobuf::UnknownFieldSet::mutable_field(int index)
```

[Разбор связанной реализации](symbols-0301.md#sym-300868)

Комментарий исходника

```
Get a mutable pointer to a field in the set, where
0 <= index < field_count().  The fields appear in the order in which
they were added.
```

<a id="sym-300815"></a>

## google::protobuf::UnknownFieldSet::AddVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 141 · prototype

```
void google::protobuf::UnknownFieldSet::AddVarint(int number,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300816"></a>

## google::protobuf::UnknownFieldSet::AddFixed32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 142 · prototype

```
void google::protobuf::UnknownFieldSet::AddFixed32(int number,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300817"></a>

## google::protobuf::UnknownFieldSet::AddFixed64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 143 · prototype

```
void google::protobuf::UnknownFieldSet::AddFixed64(int number,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-300818"></a>

## google::protobuf::UnknownFieldSet::AddLengthDelimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 144 · prototype

```
void google::protobuf::UnknownFieldSet::AddLengthDelimited(int number,const std::string & value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300869)

<a id="sym-300819"></a>

## google::protobuf::UnknownFieldSet::AddLengthDelimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 145 · prototype

```
std::string * google::protobuf::UnknownFieldSet::AddLengthDelimited(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-300820"></a>

## google::protobuf::UnknownFieldSet::AddGroup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 146 · prototype

```
UnknownFieldSet * google::protobuf::UnknownFieldSet::AddGroup(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-300821"></a>

## google::protobuf::UnknownFieldSet::AddField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 149 · prototype

```
void google::protobuf::UnknownFieldSet::AddField(const UnknownField & field)
```

Комментарий исходника

```
Adds an unknown field from another set.
```

<a id="sym-300822"></a>

## google::protobuf::UnknownFieldSet::DeleteSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 153 · prototype

```
void google::protobuf::UnknownFieldSet::DeleteSubrange(int start,int num)
```

Комментарий исходника

```
Delete fields with indices in the range [start .. start+num-1].
Caution: implementation moves all fields with indices [start+num .. ].
```

<a id="sym-300823"></a>

## google::protobuf::UnknownFieldSet::DeleteByNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 158 · prototype

```
void google::protobuf::UnknownFieldSet::DeleteByNumber(int number)
```

Комментарий исходника

```
Delete all fields with a specific field number. The order of left fields
is preserved.
Caution: implementation moves all fields after the first deleted field.
```

<a id="sym-300824"></a>

## google::protobuf::UnknownFieldSet::MergeFromCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 163 · prototype

```
bool google::protobuf::UnknownFieldSet::MergeFromCodedStream(io::CodedInputStream * input)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 208](symbols-0301.md#sym-300836)

<a id="sym-300825"></a>

## google::protobuf::UnknownFieldSet::ParseFromCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 164 · prototype

```
bool google::protobuf::UnknownFieldSet::ParseFromCodedStream(io::CodedInputStream * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-300826"></a>

## google::protobuf::UnknownFieldSet::ParseFromZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 165 · prototype

```
bool google::protobuf::UnknownFieldSet::ParseFromZeroCopyStream(io::ZeroCopyInputStream * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-300827"></a>

## google::protobuf::UnknownFieldSet::ParseFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 166 · prototype

```
bool google::protobuf::UnknownFieldSet::ParseFromArray(const void * data,int size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 168](symbols-0301.md#sym-300828)

<a id="sym-300828"></a>

## google::protobuf::UnknownFieldSet::ParseFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 167 · function

```
bool google::protobuf::UnknownFieldSet::ParseFromString(const std::string & data)
```

AST · строки 167–169

```
168 Возвращает ParseFromArray(data.data(), static_cast<int>(data.size()))
```

<a id="sym-300829"></a>

## google::protobuf::UnknownFieldSet::MergeFromMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 175 · prototype

```
bool google::protobuf::UnknownFieldSet::MergeFromMessage(const MessageType & message)
```

[Разбор связанной реализации](symbols-0301.md#sym-300883)

Комментарий исходника

```
Merges this message's unknown field data (if any).  This works whether
the message is a lite or full proto (for legacy reasons, lite and full
return different types for MessageType::unknown_fields()).
```

<a id="sym-300830"></a>

## google::protobuf::UnknownFieldSet::SerializeToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 178 · prototype

```
bool google::protobuf::UnknownFieldSet::SerializeToString(std::string * output) const
```

Комментарий исходника

```
Serialization.
```

<a id="sym-300831"></a>

## google::protobuf::UnknownFieldSet::SerializeToCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 179 · prototype

```
bool google::protobuf::UnknownFieldSet::SerializeToCodedStream(io::CodedOutputStream * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300832"></a>

## google::protobuf::UnknownFieldSet::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 180 · prototype

```
const UnknownFieldSet & google::protobuf::UnknownFieldSet::default_instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-300833"></a>

## google::protobuf::UnknownFieldSet::InternalMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 187 · prototype

```
void google::protobuf::UnknownFieldSet::InternalMergeFrom(const UnknownFieldSet & other)
```

Комментарий исходника

```
Merges from other UnknownFieldSet. This method assumes, that this object
is newly created and has no fields.
```

<a id="sym-300834"></a>

## google::protobuf::UnknownFieldSet::ClearFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 188 · prototype

```
void google::protobuf::UnknownFieldSet::ClearFallback()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 308](symbols-0301.md#sym-300863)

<a id="sym-300835"></a>

## google::protobuf::UnknownFieldSet::InternalMergeFromMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 193 · function

```
bool google::protobuf::UnknownFieldSet::InternalMergeFromMessage(const MessageType & message)
```

AST · строки 193–196

```
194 Вызывает MergeFrom(message.GetReflection()->GetUnknownFields(message))
195 Возвращает true
```

<a id="sym-300836"></a>

## google::protobuf::UnknownFieldSet::InternalMergeFromMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 203 · function

```
bool google::protobuf::UnknownFieldSet::InternalMergeFromMessage(const MessageType & message)
```

AST · строки 203–209

```
204 Объявляет — const auto& unknown_fields = message.unknown_fields();
205 Объявляет — io::ArrayInputStream array_stream(unknown_fields.data(), unknown_fields.size());
207 Объявляет — io::CodedInputStream coded_stream(&array_stream);
208 Возвращает MergeFromCodedStream(&coded_stream)
```

<a id="sym-300837"></a>

## google::protobuf::UnknownFieldSet::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 212 · prototype

```
google::protobuf::UnknownFieldSet::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(UnknownFieldSet)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300838"></a>

## google::protobuf::internal::WriteVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 217 · function

```
void google::protobuf::internal::WriteVarint(uint32_t num,uint64_t val,UnknownFieldSet * unknown)
```

Передаёт управление unknown->AddVarint с аргументами num, val. Сам вызов записан как отдельная инструкция.

AST · строки 217–219

```
218 Вызывает unknown->AddVarint(num, val)
```

<a id="sym-300839"></a>

## google::protobuf::internal::WriteLengthDelimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 220 · function

```
void google::protobuf::internal::WriteLengthDelimited(uint32_t num,StringPiece val,UnknownFieldSet * unknown)
```

AST · строки 220–223

```
222 Вызывает unknown->AddLengthDelimited(num)->assign(val.data(), val.size())
```

<a id="sym-300840"></a>

## google::protobuf::internal::UnknownGroupParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 226 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::UnknownGroupParse(UnknownFieldSet * unknown,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300841"></a>

## google::protobuf::internal::UnknownFieldParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 229 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::UnknownFieldParse(uint64_t tag,UnknownFieldSet * unknown,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-300842"></a>

## google::protobuf::UnknownField::number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 246 · prototype

```
int google::protobuf::UnknownField::number() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300870)

Комментарий исходника

```
The field's field number, as seen on the wire.
```

<a id="sym-300843"></a>

## google::protobuf::UnknownField::type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 249 · prototype

```
Type google::protobuf::UnknownField::type() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300871)

Комментарий исходника

```
The field type.
```

<a id="sym-300844"></a>

## google::protobuf::UnknownField::varint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 254 · prototype

```
uint64_t google::protobuf::UnknownField::varint() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300872)

<a id="sym-300845"></a>

## google::protobuf::UnknownField::fixed32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 255 · prototype

```
uint32_t google::protobuf::UnknownField::fixed32() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300873)

<a id="sym-300846"></a>

## google::protobuf::UnknownField::fixed64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 256 · prototype

```
uint64_t google::protobuf::UnknownField::fixed64() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300874)

<a id="sym-300847"></a>

## google::protobuf::UnknownField::length_delimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 257 · prototype

```
const std::string & google::protobuf::UnknownField::length_delimited() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300875)

<a id="sym-300848"></a>

## google::protobuf::UnknownField::group

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 258 · prototype

```
const UnknownFieldSet & google::protobuf::UnknownField::group() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300876)

<a id="sym-300849"></a>

## google::protobuf::UnknownField::set_varint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 260 · prototype

```
void google::protobuf::UnknownField::set_varint(uint64_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300877)

<a id="sym-300850"></a>

## google::protobuf::UnknownField::set_fixed32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 261 · prototype

```
void google::protobuf::UnknownField::set_fixed32(uint32_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300878)

<a id="sym-300851"></a>

## google::protobuf::UnknownField::set_fixed64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 262 · prototype

```
void google::protobuf::UnknownField::set_fixed64(uint64_t value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300879)

<a id="sym-300852"></a>

## google::protobuf::UnknownField::set_length_delimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 263 · prototype

```
void google::protobuf::UnknownField::set_length_delimited(const std::string & value)
```

[Разбор связанной реализации](symbols-0301.md#sym-300880)

<a id="sym-300853"></a>

## google::protobuf::UnknownField::mutable_length_delimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 264 · prototype

```
std::string * google::protobuf::UnknownField::mutable_length_delimited()
```

[Разбор связанной реализации](symbols-0301.md#sym-300881)

<a id="sym-300854"></a>

## google::protobuf::UnknownField::mutable_group

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 265 · prototype

```
UnknownFieldSet * google::protobuf::UnknownField::mutable_group()
```

[Разбор связанной реализации](symbols-0301.md#sym-300882)

<a id="sym-300855"></a>

## google::protobuf::UnknownField::GetLengthDelimitedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 267 · prototype

```
size_t google::protobuf::UnknownField::GetLengthDelimitedSize() const
```

[Разбор связанной реализации](symbols-0301.md#sym-300884)

<a id="sym-300856"></a>

## google::protobuf::UnknownField::InternalSerializeLengthDelimitedNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 268 · prototype

```
uint8_t * google::protobuf::UnknownField::InternalSerializeLengthDelimitedNoTag(uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-300857"></a>

## google::protobuf::UnknownField::Delete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 273 · prototype

```
void google::protobuf::UnknownField::Delete()
```

Комментарий исходника

```
If this UnknownField contains a pointer, delete it.
```

<a id="sym-300858"></a>

## google::protobuf::UnknownField::DeepCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 276 · prototype

```
void google::protobuf::UnknownField::DeepCopy(const UnknownField & other)
```

Комментарий исходника

```
Make a deep copy of any pointers in this UnknownField.
```

<a id="sym-300859"></a>

## google::protobuf::UnknownField::SetType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 280 · prototype

```
void google::protobuf::UnknownField::SetType(Type type)
```

[Разбор связанной реализации](symbols-0301.md#sym-300885)

Комментарий исходника

```
Set the wire type of this UnknownField. Should only be used when this
UnknownField is being created.
```

<a id="sym-300860"></a>

## google::protobuf::UnknownFieldSet::UnknownFieldSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 300 · function

```
google::protobuf::UnknownFieldSet::UnknownFieldSet()
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-300861"></a>

## google::protobuf::UnknownFieldSet::~UnknownFieldSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 302 · function

```
google::protobuf::UnknownFieldSet::~UnknownFieldSet()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 302–302

```
302 Вызывает Clear()
```

<a id="sym-300862"></a>

## google::protobuf::UnknownFieldSet::ClearAndFreeMemory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 304 · function

```
void google::protobuf::UnknownFieldSet::ClearAndFreeMemory()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 304–304

```
304 Вызывает Clear()
```

<a id="sym-300863"></a>

## google::protobuf::UnknownFieldSet::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 306 · function

```
void google::protobuf::UnknownFieldSet::Clear()
```

AST · строки 306–310

```
307 Если (!fields_.empty())
308   Вызывает ClearFallback()
```

<a id="sym-300864"></a>

## google::protobuf::UnknownFieldSet::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 312 · function

```
bool google::protobuf::UnknownFieldSet::empty() const
```

Возвращает результат fields_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает fields_.empty()
```

<a id="sym-300865"></a>

## google::protobuf::UnknownFieldSet::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 314 · function

```
void google::protobuf::UnknownFieldSet::Swap(UnknownFieldSet * x)
```

Передаёт управление fields_.swap с аргументами x->fields_. Сам вызов записан как отдельная инструкция.

AST · строки 314–316

```
315 Вызывает fields_.swap(x->fields_)
```

<a id="sym-300866"></a>

## google::protobuf::UnknownFieldSet::field_count

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 318 · function

```
int google::protobuf::UnknownFieldSet::field_count() const
```

AST · строки 318–320

```
319 Возвращает static_cast<int>(fields_.size())
```

<a id="sym-300867"></a>

## google::protobuf::UnknownFieldSet::field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 321 · function

```
const UnknownField & google::protobuf::UnknownFieldSet::field(int index) const
```

Границы Ctags · строки 321–323

```
322 Возвращает (fields_)[static_cast<size_t>(index)]
```

<a id="sym-300868"></a>

## google::protobuf::UnknownFieldSet::mutable_field

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 324 · function

```
UnknownField * google::protobuf::UnknownFieldSet::mutable_field(int index)
```

AST · строки 324–326

```
325 Возвращает &(fields_)[static_cast<size_t>(index)]
```

<a id="sym-300869"></a>

## google::protobuf::UnknownFieldSet::AddLengthDelimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 328 · function

```
void google::protobuf::UnknownFieldSet::AddLengthDelimited(int number,const std::string & value)
```

AST · строки 328–331

```
330 Вызывает AddLengthDelimited(number)->assign(value)
```

<a id="sym-300870"></a>

## google::protobuf::UnknownField::number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 336 · function

```
int google::protobuf::UnknownField::number() const
```

AST · строки 336–336

```
336 Возвращает static_cast<int>(number_)
```

<a id="sym-300871"></a>

## google::protobuf::UnknownField::type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 337 · function

```
UnknownField::Type google::protobuf::UnknownField::type() const
```

AST · строки 337–339

```
338 Возвращает static_cast<Type>(type_)
```

<a id="sym-300872"></a>

## google::protobuf::UnknownField::varint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 341 · function

```
uint64_t google::protobuf::UnknownField::varint() const
```

AST · строки 341–344

```
342 Вызывает assert(type() == TYPE_VARINT)
343 Возвращает data_.varint_
```

<a id="sym-300873"></a>

## google::protobuf::UnknownField::fixed32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 345 · function

```
uint32_t google::protobuf::UnknownField::fixed32() const
```

AST · строки 345–348

```
346 Вызывает assert(type() == TYPE_FIXED32)
347 Возвращает data_.fixed32_
```

<a id="sym-300874"></a>

## google::protobuf::UnknownField::fixed64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 349 · function

```
uint64_t google::protobuf::UnknownField::fixed64() const
```

AST · строки 349–352

```
350 Вызывает assert(type() == TYPE_FIXED64)
351 Возвращает data_.fixed64_
```

<a id="sym-300875"></a>

## google::protobuf::UnknownField::length_delimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 353 · function

```
const std::string & google::protobuf::UnknownField::length_delimited() const
```

Границы Ctags · строки 353–356

```
354 Вызывает assert(type() == TYPE_LENGTH_DELIMITED)
355 Возвращает *data_.length_delimited_.string_value
```

<a id="sym-300876"></a>

## google::protobuf::UnknownField::group

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 357 · function

```
const UnknownFieldSet & google::protobuf::UnknownField::group() const
```

Границы Ctags · строки 357–360

```
358 Вызывает assert(type() == TYPE_GROUP)
359 Возвращает *data_.group_
```

<a id="sym-300877"></a>

## google::protobuf::UnknownField::set_varint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 362 · function

```
void google::protobuf::UnknownField::set_varint(uint64_t value)
```

AST · строки 362–365

```
363 Вызывает assert(type() == TYPE_VARINT)
364 Записывает в data_.varint_ значение value
```

<a id="sym-300878"></a>

## google::protobuf::UnknownField::set_fixed32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 366 · function

```
void google::protobuf::UnknownField::set_fixed32(uint32_t value)
```

AST · строки 366–369

```
367 Вызывает assert(type() == TYPE_FIXED32)
368 Записывает в data_.fixed32_ значение value
```

<a id="sym-300879"></a>

## google::protobuf::UnknownField::set_fixed64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 370 · function

```
void google::protobuf::UnknownField::set_fixed64(uint64_t value)
```

AST · строки 370–373

```
371 Вызывает assert(type() == TYPE_FIXED64)
372 Записывает в data_.fixed64_ значение value
```

<a id="sym-300880"></a>

## google::protobuf::UnknownField::set_length_delimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 374 · function

```
void google::protobuf::UnknownField::set_length_delimited(const std::string & value)
```

AST · строки 374–377

```
375 Вызывает assert(type() == TYPE_LENGTH_DELIMITED)
376 Вызывает data_.length_delimited_.string_value->assign(value)
```

<a id="sym-300881"></a>

## google::protobuf::UnknownField::mutable_length_delimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 378 · function

```
std::string * google::protobuf::UnknownField::mutable_length_delimited()
```

AST · строки 378–381

```
379 Вызывает assert(type() == TYPE_LENGTH_DELIMITED)
380 Возвращает data_.length_delimited_.string_value
```

<a id="sym-300882"></a>

## google::protobuf::UnknownField::mutable_group

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 382 · function

```
UnknownFieldSet * google::protobuf::UnknownField::mutable_group()
```

AST · строки 382–385

```
383 Вызывает assert(type() == TYPE_GROUP)
384 Возвращает data_.group_
```

<a id="sym-300883"></a>

## google::protobuf::UnknownFieldSet::MergeFromMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 387 · function

```
bool google::protobuf::UnknownFieldSet::MergeFromMessage(const MessageType & message)
```

Возвращает результат InternalMergeFromMessage с аргументами message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает InternalMergeFromMessage(message)
```

<a id="sym-300884"></a>

## google::protobuf::UnknownField::GetLengthDelimitedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 393 · function

```
size_t google::protobuf::UnknownField::GetLengthDelimitedSize() const
```

AST · строки 393–396

```
394 Вызывает GOOGLE_DCHECK_EQ(TYPE_LENGTH_DELIMITED, type())
395 Возвращает data_.length_delimited_.string_value->size()
```

<a id="sym-300885"></a>

## google::protobuf::UnknownField::SetType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/unknown_field_set.h, строка 398 · function

```
void google::protobuf::UnknownField::SetType(Type type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 398–400

```
399 Записывает в type_ значение type
```

<a id="sym-300886"></a>

## google::protobuf::util::SerializeDelimitedToFileDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/delimited_message_util.h, строка 67 · prototype

```
bool PROTOBUF_EXPORT google::protobuf::util::SerializeDelimitedToFileDescriptor(const MessageLite & message,int file_descriptor)
```

Комментарий исходника

```
Write a single size-delimited message from the given stream. Delimited
format allows a single file or stream to contain multiple messages,
whereas normally writing multiple non-delimited messages to the same
stream would cause them to be merged. A delimited message is a varint
encoding the message size followed by a message of exactly that size.

Note that if you want to *read* a delimited message from a file descriptor
or istream, you will need to construct an io::FileInputStream or
io::OstreamInputStream (implementations of io::ZeroCopyStream) and use the
utility function ParseDelimitedFromZeroCopyStream(). You must then
continue to use the same ZeroCopyInputStream to read all further data from
the stream until EOF. This is because these ZeroCopyInputStream
implementations are buffered: they read a big chunk of data at a time,
then parse it. As a result, they may read past the end of the delimited
message. There is no way for them to push the extra data back into the
underlying source, so instead you must keep using the same stream object.
```

<a id="sym-300887"></a>

## google::protobuf::util::SerializeDelimitedToOstream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/delimited_message_util.h, строка 70 · prototype

```
bool PROTOBUF_EXPORT google::protobuf::util::SerializeDelimitedToOstream(const MessageLite & message,std::ostream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-300888"></a>

## google::protobuf::util::ParseDelimitedFromZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/delimited_message_util.h, строка 85 · prototype

```
bool PROTOBUF_EXPORT google::protobuf::util::ParseDelimitedFromZeroCopyStream(MessageLite * message,io::ZeroCopyInputStream * input,bool * clean_eof)
```

Комментарий исходника

```
Read a single size-delimited message from the given stream. Delimited
format allows a single file or stream to contain multiple messages,
whereas normally parsing consumes the entire input. A delimited message
is a varint encoding the message size followed by a message of exactly
that size.

If |clean_eof| is not NULL, then it will be set to indicate whether the
stream ended cleanly. That is, if the stream ends without this method
having read any data at all from it, then *clean_eof will be set true,
otherwise it will be set false. Note that these methods return false
on EOF, but they also return false on other errors, so |clean_eof| is
needed to distinguish a clean end from errors.
```

<a id="sym-300889"></a>

## google::protobuf::util::ParseDelimitedFromCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/delimited_message_util.h, строка 88 · prototype

```
bool PROTOBUF_EXPORT google::protobuf::util::ParseDelimitedFromCodedStream(MessageLite * message,io::CodedInputStream * input,bool * clean_eof)
```

Реализация для этой записи пока не установлена.

<a id="sym-300890"></a>

## google::protobuf::util::SerializeDelimitedToZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/delimited_message_util.h, строка 97 · prototype

```
bool PROTOBUF_EXPORT google::protobuf::util::SerializeDelimitedToZeroCopyStream(const MessageLite & message,io::ZeroCopyOutputStream * output)
```

Комментарий исходника

```
Write a single size-delimited message from the given stream. Delimited
format allows a single file or stream to contain multiple messages,
whereas normally writing multiple non-delimited messages to the same
stream would cause them to be merged. A delimited message is a varint
encoding the message size followed by a message of exactly that size.
```

<a id="sym-300891"></a>

## google::protobuf::util::SerializeDelimitedToCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/delimited_message_util.h, строка 100 · prototype

```
bool PROTOBUF_EXPORT google::protobuf::util::SerializeDelimitedToCodedStream(const MessageLite & message,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-300892"></a>

## google::protobuf::util::FieldComparator::FieldComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 65 · prototype

```
google::protobuf::util::FieldComparator::FieldComparator()
```

Вхождение вызова · строки 65–65

```
65 В теле другой функции вызывается FieldComparator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300893"></a>

## google::protobuf::util::FieldComparator::~FieldComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 66 · prototype

```
google::protobuf::util::FieldComparator::~FieldComparator()
```

Реализация для этой записи пока не установлена.

<a id="sym-300894"></a>

## google::protobuf::util::FieldComparator::Compare

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 90 · prototype

```
ComparisonResult google::protobuf::util::FieldComparator::Compare(const Message & message_1,const Message & message_2,const FieldDescriptor * field,int index_1,int index_2,const util::FieldContext * field_context)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-300895"></a>

## google::protobuf::util::FieldComparator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 97 · prototype

```
google::protobuf::util::FieldComparator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FieldComparator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300896"></a>

## google::protobuf::util::SimpleFieldComparator::SimpleFieldComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 115 · prototype

```
google::protobuf::util::SimpleFieldComparator::SimpleFieldComparator()
```

Комментарий исходника

```
Creates new comparator with float comparison set to EXACT.
```

<a id="sym-300897"></a>

## google::protobuf::util::SimpleFieldComparator::set_float_comparison

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 119 · function

```
void google::protobuf::util::SimpleFieldComparator::set_float_comparison(FloatComparison float_comparison)
```

Выполняет присваивание float_comparison_ из float_comparison. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–121

```
120 Записывает в float_comparison_ значение float_comparison
```

<a id="sym-300898"></a>

## google::protobuf::util::SimpleFieldComparator::float_comparison

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 123 · function

```
FloatComparison google::protobuf::util::SimpleFieldComparator::float_comparison() const
```

AST · строки 123–123

```
123 Возвращает float_comparison_
```

<a id="sym-300899"></a>

## google::protobuf::util::SimpleFieldComparator::set_treat_nan_as_equal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 128 · function

```
void google::protobuf::util::SimpleFieldComparator::set_treat_nan_as_equal(bool treat_nan_as_equal)
```

Выполняет присваивание treat_nan_as_equal_ из treat_nan_as_equal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–130

```
129 Записывает в treat_nan_as_equal_ значение treat_nan_as_equal
```

<a id="sym-300900"></a>

## google::protobuf::util::SimpleFieldComparator::treat_nan_as_equal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 132 · function

```
bool google::protobuf::util::SimpleFieldComparator::treat_nan_as_equal() const
```

AST · строки 132–132

```
132 Возвращает treat_nan_as_equal_
```

<a id="sym-300901"></a>

## google::protobuf::util::SimpleFieldComparator::SetFractionAndMargin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 140 · prototype

```
void google::protobuf::util::SimpleFieldComparator::SetFractionAndMargin(const FieldDescriptor * field,double fraction,double margin)
```

Комментарий исходника

```
Sets the fraction and margin for the float comparison of a given field.
Uses MathUtil::WithinFractionOrMargin to compare the values.

REQUIRES: field->cpp_type == FieldDescriptor::CPPTYPE_DOUBLE or
field->cpp_type == FieldDescriptor::CPPTYPE_FLOAT
REQUIRES: float_comparison_ == APPROXIMATE
```

<a id="sym-300902"></a>

## google::protobuf::util::SimpleFieldComparator::SetDefaultFractionAndMargin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 149 · prototype

```
void google::protobuf::util::SimpleFieldComparator::SetDefaultFractionAndMargin(double fraction,double margin)
```

Комментарий исходника

```
Sets the fraction and margin for the float comparison of all float and
double fields, unless a field has been given a specific setting via
SetFractionAndMargin() above.
Uses MathUtil::WithinFractionOrMargin to compare the values.

REQUIRES: float_comparison_ == APPROXIMATE
```

<a id="sym-300903"></a>

## google::protobuf::util::SimpleFieldComparator::SimpleCompare

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 157 · prototype

```
ComparisonResult google::protobuf::util::SimpleFieldComparator::SimpleCompare(const Message & message_1,const Message & message_2,const FieldDescriptor * field,int index_1,int index_2,const util::FieldContext * field_context)
```

Комментарий исходника

```
Returns the comparison result for the given field in two messages.

This function is called directly by DefaultFieldComparator::Compare.
Subclasses can call this function to compare fields they do not need to
handle specially.
```

<a id="sym-300904"></a>

## google::protobuf::util::SimpleFieldComparator::CompareWithDifferencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 166 · prototype

```
bool google::protobuf::util::SimpleFieldComparator::CompareWithDifferencer(MessageDifferencer * differencer,const Message & message1,const Message & message2,const util::FieldContext * field_context)
```

Комментарий исходника

```
Compare using the provided message_differencer. For example, a subclass can
use this method to compare some field in a certain way using the same
message_differencer instance and the field context.
```

<a id="sym-300905"></a>

## google::protobuf::util::SimpleFieldComparator::ResultFromBoolean

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 172 · prototype

```
ComparisonResult google::protobuf::util::SimpleFieldComparator::ResultFromBoolean(bool boolean_result) const
```

Комментарий исходника

```
Returns FieldComparator::SAME if boolean_result is true and
FieldComparator::DIFFERENT otherwise.
```

<a id="sym-300906"></a>

## google::protobuf::util::SimpleFieldComparator::Tolerance::Tolerance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 179 · function

```
google::protobuf::util::SimpleFieldComparator::Tolerance::Tolerance()
```

AST · строки 179–179

```
179 Инициализирует — : fraction(0.0), margin(0.0)
179 Пустое тело функции.
```

<a id="sym-300907"></a>

## google::protobuf::util::SimpleFieldComparator::Tolerance::Tolerance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 180 · function

```
google::protobuf::util::SimpleFieldComparator::Tolerance::Tolerance(double f,double m)
```

AST · строки 180–180

```
180 Инициализирует — : fraction(f), margin(m)
180 Пустое тело функции.
```

<a id="sym-300908"></a>

## google::protobuf::util::SimpleFieldComparator::CompareBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 191 · function

```
bool google::protobuf::util::SimpleFieldComparator::CompareBool(const FieldDescriptor &,bool value_1,bool value_2)
```

Результат определяет оператор == для левого операнда value_1 и правого операнда value_2.

AST · строки 191–194

```
193 Возвращает value_1 == value_2
```

<a id="sym-300909"></a>

## google::protobuf::util::SimpleFieldComparator::CompareDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 198 · prototype

```
bool google::protobuf::util::SimpleFieldComparator::CompareDouble(const FieldDescriptor & field,double value_1,double value_2)
```

Комментарий исходника

```
Uses CompareDoubleOrFloat, a helper function used by both CompareDouble and
CompareFloat.
```

<a id="sym-300910"></a>

## google::protobuf::util::SimpleFieldComparator::CompareEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 201 · prototype

```
bool google::protobuf::util::SimpleFieldComparator::CompareEnum(const FieldDescriptor & field,const EnumValueDescriptor * value_1,const EnumValueDescriptor * value_2)
```

Реализация для этой записи пока не установлена.

<a id="sym-300911"></a>

## google::protobuf::util::SimpleFieldComparator::CompareFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 207 · prototype

```
bool google::protobuf::util::SimpleFieldComparator::CompareFloat(const FieldDescriptor & field,float value_1,float value_2)
```

Комментарий исходника

```
Uses CompareDoubleOrFloat, a helper function used by both CompareDouble and
CompareFloat.
```

<a id="sym-300912"></a>

## google::protobuf::util::SimpleFieldComparator::CompareInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 209 · function

```
bool google::protobuf::util::SimpleFieldComparator::CompareInt32(const FieldDescriptor &,int32_t value_1,int32_t value_2)
```

Результат определяет оператор == для левого операнда value_1 и правого операнда value_2.

AST · строки 209–212

```
211 Возвращает value_1 == value_2
```

<a id="sym-300913"></a>

## google::protobuf::util::SimpleFieldComparator::CompareInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 214 · function

```
bool google::protobuf::util::SimpleFieldComparator::CompareInt64(const FieldDescriptor &,int64_t value_1,int64_t value_2)
```

Результат определяет оператор == для левого операнда value_1 и правого операнда value_2.

AST · строки 214–217

```
216 Возвращает value_1 == value_2
```

<a id="sym-300914"></a>

## google::protobuf::util::SimpleFieldComparator::CompareString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 219 · function

```
bool google::protobuf::util::SimpleFieldComparator::CompareString(const FieldDescriptor &,const std::string & value_1,const std::string & value_2)
```

Результат определяет оператор == для левого операнда value_1 и правого операнда value_2.

AST · строки 219–222

```
221 Возвращает value_1 == value_2
```

<a id="sym-300915"></a>

## google::protobuf::util::SimpleFieldComparator::CompareUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 224 · function

```
bool google::protobuf::util::SimpleFieldComparator::CompareUInt32(const FieldDescriptor &,uint32_t value_1,uint32_t value_2)
```

Результат определяет оператор == для левого операнда value_1 и правого операнда value_2.

AST · строки 224–227

```
226 Возвращает value_1 == value_2
```

<a id="sym-300916"></a>

## google::protobuf::util::SimpleFieldComparator::CompareUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 229 · function

```
bool google::protobuf::util::SimpleFieldComparator::CompareUInt64(const FieldDescriptor &,uint64_t value_1,uint64_t value_2)
```

Результат определяет оператор == для левого операнда value_1 и правого операнда value_2.

AST · строки 229–232

```
231 Возвращает value_1 == value_2
```

<a id="sym-300917"></a>

## google::protobuf::util::SimpleFieldComparator::CompareDoubleOrFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 238 · prototype

```
bool google::protobuf::util::SimpleFieldComparator::CompareDoubleOrFloat(const FieldDescriptor & field,T value_1,T value_2)
```

Комментарий исходника

```
This function is used by CompareDouble and CompareFloat to avoid code
duplication. There are no checks done against types of the values passed,
but it's likely to fail if passed non-numeric arguments.
```

<a id="sym-300918"></a>

## google::protobuf::util::SimpleFieldComparator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 261 · prototype

```
google::protobuf::util::SimpleFieldComparator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(SimpleFieldComparator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300919"></a>

## google::protobuf::util::DefaultFieldComparator::Compare

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_comparator.h, строка 273 · function

```
ComparisonResult google::protobuf::util::DefaultFieldComparator::Compare(const Message & message_1,const Message & message_2,const FieldDescriptor * field,int index_1,int index_2,const util::FieldContext * field_context)
```

Возвращает результат SimpleCompare с аргументами message_1, message_2, field, index_1, index_2, field_context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–279

```
277 Возвращает SimpleCompare(message_1, message_2, field, index_1, index_2, field_context)
```

<a id="sym-300920"></a>

## google::protobuf::util::FieldMaskUtil::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 56 · prototype

```
std::string google::protobuf::util::FieldMaskUtil::ToString(const FieldMask & mask)
```

Комментарий исходника

```
Converts FieldMask to/from string, formatted by separating each path
with a comma (e.g., "foo_bar,baz.quz").
```

<a id="sym-300921"></a>

## google::protobuf::util::FieldMaskUtil::FromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 57 · prototype

```
void google::protobuf::util::FieldMaskUtil::FromString(StringPiece str,FieldMask * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-300922"></a>

## google::protobuf::util::FieldMaskUtil::FromFieldNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 62 · function

```
void google::protobuf::util::FieldMaskUtil::FromFieldNumbers(const std::vector<int64_t> & field_numbers,FieldMask * out)
```

AST · строки 62–72

```
64 Перебор — for (const auto field_number : field_numbers)
65   Объявляет — const FieldDescriptor* field_desc = T::descriptor()->FindFieldByNumber(field_number);
67   Операция — GOOGLE_CHECK(field_desc != nullptr) << "Invalid field number for " << T::descriptor()->full_name() << ": " << field_number
70   Вызывает AddPathToFieldMask<T>(field_desc->lowercase_name(), out)
```

<a id="sym-300923"></a>

## google::protobuf::util::FieldMaskUtil::ToJsonString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 78 · prototype

```
bool google::protobuf::util::FieldMaskUtil::ToJsonString(const FieldMask & mask,std::string * out)
```

Комментарий исходника

```
Converts FieldMask to/from string, formatted according to proto3 JSON
spec for FieldMask (e.g., "fooBar,baz.quz"). If the field name is not
style conforming (i.e., not snake_case when converted to string, or not
camelCase when converted from string), the conversion will fail.
```

<a id="sym-300924"></a>

## google::protobuf::util::FieldMaskUtil::FromJsonString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 79 · prototype

```
bool google::protobuf::util::FieldMaskUtil::FromJsonString(StringPiece str,FieldMask * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-300925"></a>

## google::protobuf::util::FieldMaskUtil::GetFieldDescriptors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 85 · prototype

```
bool google::protobuf::util::FieldMaskUtil::GetFieldDescriptors(const Descriptor * descriptor,StringPiece path,std::vector<const FieldDescriptor * > * field_descriptors)
```

Комментарий исходника

```
Get the descriptors of the fields which the given path from the message
descriptor traverses, if field_descriptors is not null.
Return false if the path is not valid, and the content of field_descriptors
is unspecified.
```

<a id="sym-300926"></a>

## google::protobuf::util::FieldMaskUtil::IsValidPath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 91 · function

```
bool google::protobuf::util::FieldMaskUtil::IsValidPath(StringPiece path)
```

AST · строки 91–93

```
92 Возвращает GetFieldDescriptors(T::descriptor(), path, nullptr)
```

<a id="sym-300927"></a>

## google::protobuf::util::FieldMaskUtil::IsValidFieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 97 · function

```
bool google::protobuf::util::FieldMaskUtil::IsValidFieldMask(const FieldMask & mask)
```

AST · строки 97–104

```
98 Цикл — for (int i = 0; i < mask.paths_size(); ++i)
99   Если (!GetFieldDescriptors(T::descriptor(), mask.paths(i), nullptr))
100     Возвращает false
103 Возвращает true
```

<a id="sym-300928"></a>

## google::protobuf::util::FieldMaskUtil::AddPathToFieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 109 · function

```
void google::protobuf::util::FieldMaskUtil::AddPathToFieldMask(StringPiece path,FieldMask * mask)
```

AST · строки 109–112

```
110 Операция — GOOGLE_CHECK(IsValidPath<T>(path)) << path
111 Вызывает mask->add_paths(std::string(path))
```

<a id="sym-300929"></a>

## google::protobuf::util::FieldMaskUtil::GetFieldMaskForAllFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 117 · function

```
FieldMask google::protobuf::util::FieldMaskUtil::GetFieldMaskForAllFields()
```

AST · строки 117–121

```
118 Объявляет — FieldMask out;
119 Вызывает GetFieldMaskForAllFields(T::descriptor(), &out)
120 Возвращает out
```

<a id="sym-300930"></a>

## google::protobuf::util::FieldMaskUtil::GetFieldMaskForAllFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 124 · function

```
PROTOBUF_DEPRECATED_MSG ("Use *out = GetFieldMaskForAllFields() instead")void google::protobuf::util::FieldMaskUtil::GetFieldMaskForAllFields(FieldMask * out)
```

AST · строки 124–126

```
125 Вызывает GetFieldMaskForAllFields(T::descriptor(), out)
```

<a id="sym-300931"></a>

## google::protobuf::util::FieldMaskUtil::GetFieldMaskForAllFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 129 · prototype

```
void google::protobuf::util::FieldMaskUtil::GetFieldMaskForAllFields(const Descriptor * descriptor,FieldMask * out)
```

Комментарий исходника

```
This flavor takes the protobuf type descriptor as an argument.
Useful when the type is not known at compile time.
```

<a id="sym-300932"></a>

## google::protobuf::util::FieldMaskUtil::ToCanonicalForm

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 137 · prototype

```
void google::protobuf::util::FieldMaskUtil::ToCanonicalForm(const FieldMask & mask,FieldMask * out)
```

Комментарий исходника

```
Converts a FieldMask to the canonical form. It will:
1. Remove paths that are covered by another path. For example,
"foo.bar" is covered by "foo" and will be removed if "foo"
is also in the FieldMask.
2. Sort all paths in alphabetical order.
```

<a id="sym-300933"></a>

## google::protobuf::util::FieldMaskUtil::Union

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 140 · prototype

```
void google::protobuf::util::FieldMaskUtil::Union(const FieldMask & mask1,const FieldMask & mask2,FieldMask * out)
```

Комментарий исходника

```
Creates an union of two FieldMasks.
```

<a id="sym-300934"></a>

## google::protobuf::util::FieldMaskUtil::Intersect

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 144 · prototype

```
void google::protobuf::util::FieldMaskUtil::Intersect(const FieldMask & mask1,const FieldMask & mask2,FieldMask * out)
```

Комментарий исходника

```
Creates an intersection of two FieldMasks.
```

<a id="sym-300935"></a>

## google::protobuf::util::FieldMaskUtil::Subtract

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 149 · function

```
void google::protobuf::util::FieldMaskUtil::Subtract(const FieldMask & mask1,const FieldMask & mask2,FieldMask * out)
```

AST · строки 149–152

```
151 Вызывает Subtract(T::descriptor(), mask1, mask2, out)
```

<a id="sym-300936"></a>

## google::protobuf::util::FieldMaskUtil::Subtract

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 155 · prototype

```
void google::protobuf::util::FieldMaskUtil::Subtract(const Descriptor * descriptor,const FieldMask & mask1,const FieldMask & mask2,FieldMask * out)
```

Комментарий исходника

```
This flavor takes the protobuf type descriptor as an argument.
Useful when the type is not known at compile time.
```

<a id="sym-300937"></a>

## google::protobuf::util::FieldMaskUtil::IsPathInFieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 162 · prototype

```
bool google::protobuf::util::FieldMaskUtil::IsPathInFieldMask(StringPiece path,const FieldMask & mask)
```

Комментарий исходника

```
Returns true if path is covered by the given FieldMask. Note that path
"foo.bar" covers all paths like "foo.bar.baz", "foo.bar.quz.x", etc.
Also note that parent paths are not covered by explicit child path, i.e.
"foo.bar" does NOT cover "foo", even if "bar" is the only child.
```

<a id="sym-300938"></a>

## google::protobuf::util::FieldMaskUtil::MergeMessageTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 166 · prototype

```
void google::protobuf::util::FieldMaskUtil::MergeMessageTo(const Message & source,const FieldMask & mask,const MergeOptions & options,Message * destination)
```

Комментарий исходника

```
Merges fields specified in a FieldMask into another message.
```

<a id="sym-300939"></a>

## google::protobuf::util::FieldMaskUtil::TrimMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 173 · prototype

```
bool google::protobuf::util::FieldMaskUtil::TrimMessage(const FieldMask & mask,Message * message)
```

Комментарий исходника

```
Removes from 'message' any field that is not represented in the given
FieldMask. If the FieldMask is empty, does nothing.
Returns true if the message is modified.
```

<a id="sym-300940"></a>

## google::protobuf::util::FieldMaskUtil::TrimMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 179 · prototype

```
bool google::protobuf::util::FieldMaskUtil::TrimMessage(const FieldMask & mask,Message * message,const TrimOptions & options)
```

Комментарий исходника

```
Removes from 'message' any field that is not represented in the given
FieldMask with customized TrimOptions.
If the FieldMask is empty, does nothing.
Returns true if the message is modified.
```

<a id="sym-300941"></a>

## google::protobuf::util::FieldMaskUtil::SnakeCaseToCamelCase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 197 · prototype

```
bool google::protobuf::util::FieldMaskUtil::SnakeCaseToCamelCase(StringPiece input,std::string * output)
```

Комментарий исходника

```
Converts a field name from snake_case to camelCase:
1. Every character after "_" will be converted to uppercase.
2. All "_"s are removed.
The conversion will fail if:
1. The field name contains uppercase letters.
2. Any character after a "_" is not a lowercase letter.
If the conversion succeeds, it's guaranteed that the resulted
camelCase name will yield the original snake_case name when
converted using CamelCaseToSnakeCase().

Note that the input can contain characters not allowed in C identifiers.
For example, "foo_bar,baz_quz" will be converted to "fooBar,bazQuz"
successfully.
```

<a id="sym-300942"></a>

## google::protobuf::util::FieldMaskUtil::CamelCaseToSnakeCase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 211 · prototype

```
bool google::protobuf::util::FieldMaskUtil::CamelCaseToSnakeCase(StringPiece input,std::string * output)
```

Комментарий исходника

```
Converts a field name from camelCase to snake_case:
1. Every uppercase letter is converted to lowercase with an additional
preceding "_".
The conversion will fail if:
1. The field name contains "_"s.
If the conversion succeeds, it's guaranteed that the resulted
snake_case name will yield the original camelCase name when
converted using SnakeCaseToCamelCase().

Note that the input can contain characters not allowed in C identifiers.
For example, "fooBar,bazQuz" will be converted to "foo_bar,baz_quz"
successfully.
```

<a id="sym-300943"></a>

## google::protobuf::util::FieldMaskUtil::MergeOptions::MergeOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 217 · function

```
google::protobuf::util::FieldMaskUtil::MergeOptions::MergeOptions()
```

AST · строки 217–218

```
218 Инициализирует — : replace_message_fields_(false), replace_repeated_fields_(false)
218 Пустое тело функции.
```

<a id="sym-300944"></a>

## google::protobuf::util::FieldMaskUtil::MergeOptions::set_replace_message_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 225 · function

```
void google::protobuf::util::FieldMaskUtil::MergeOptions::set_replace_message_fields(bool value)
```

Выполняет присваивание replace_message_fields_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–227

```
226 Записывает в replace_message_fields_ значение value
```

<a id="sym-300945"></a>

## google::protobuf::util::FieldMaskUtil::MergeOptions::replace_message_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 228 · function

```
bool google::protobuf::util::FieldMaskUtil::MergeOptions::replace_message_fields() const
```

AST · строки 228–228

```
228 Возвращает replace_message_fields_
```

<a id="sym-300946"></a>

## google::protobuf::util::FieldMaskUtil::MergeOptions::set_replace_repeated_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 233 · function

```
void google::protobuf::util::FieldMaskUtil::MergeOptions::set_replace_repeated_fields(bool value)
```

Выполняет присваивание replace_repeated_fields_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–235

```
234 Записывает в replace_repeated_fields_ значение value
```

<a id="sym-300947"></a>

## google::protobuf::util::FieldMaskUtil::MergeOptions::replace_repeated_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 236 · function

```
bool google::protobuf::util::FieldMaskUtil::MergeOptions::replace_repeated_fields() const
```

AST · строки 236–236

```
236 Возвращает replace_repeated_fields_
```

<a id="sym-300948"></a>

## google::protobuf::util::FieldMaskUtil::TrimOptions::TrimOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 245 · function

```
google::protobuf::util::FieldMaskUtil::TrimOptions::TrimOptions()
```

AST · строки 245–245

```
245 Инициализирует — : keep_required_fields_(false)
245 Пустое тело функции.
```

<a id="sym-300949"></a>

## google::protobuf::util::FieldMaskUtil::TrimOptions::set_keep_required_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 250 · function

```
void google::protobuf::util::FieldMaskUtil::TrimOptions::set_keep_required_fields(bool value)
```

Выполняет присваивание keep_required_fields_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–250

```
250 Записывает в keep_required_fields_ значение value
```

<a id="sym-300950"></a>

## google::protobuf::util::FieldMaskUtil::TrimOptions::keep_required_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/field_mask_util.h, строка 251 · function

```
bool google::protobuf::util::FieldMaskUtil::TrimOptions::keep_required_fields() const
```

AST · строки 251–251

```
251 Возвращает keep_required_fields_
```

<a id="sym-300951"></a>

## google::protobuf::util::JsonParseOptions::JsonParseOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 64 · function

```
google::protobuf::util::JsonParseOptions::JsonParseOptions()
```

AST · строки 64–66

```
65 Инициализирует — : ignore_unknown_fields(false), case_insensitive_enum_parsing(false)
66 Пустое тело функции.
```

<a id="sym-300952"></a>

## google::protobuf::util::JsonPrintOptions::JsonPrintOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 84 · function

```
google::protobuf::util::JsonPrintOptions::JsonPrintOptions()
```

AST · строки 84–88

```
85 Инициализирует — : add_whitespace(false), always_print_primitive_fields(false), always_print_enums_as_ints(false), preserve_proto_field_names(false)
88 Пустое тело функции.
```

<a id="sym-300953"></a>

## google::protobuf::util::MessageToJsonString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 97 · prototype

```
PROTOBUF_EXPORT util::Status google::protobuf::util::MessageToJsonString(const Message & message,std::string * output,const JsonOptions & options)
```

Комментарий исходника

```
Converts from protobuf message to JSON and appends it to |output|. This is a
simple wrapper of BinaryToJsonString(). It will use the DescriptorPool of the
passed-in message to resolve Any types.
```

<a id="sym-300954"></a>

## google::protobuf::util::MessageToJsonString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 101 · function

```
util::Status google::protobuf::util::MessageToJsonString(const Message & message,std::string * output)
```

AST · строки 101–104

```
103 Возвращает MessageToJsonString(message, output, JsonOptions())
```

<a id="sym-300955"></a>

## google::protobuf::util::JsonStringToMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 109 · prototype

```
PROTOBUF_EXPORT util::Status google::protobuf::util::JsonStringToMessage(StringPiece input,Message * message,const JsonParseOptions & options)
```

Комментарий исходника

```
Converts from JSON to protobuf message. This is a simple wrapper of
JsonStringToBinary(). It will use the DescriptorPool of the passed-in
message to resolve Any types.
```

<a id="sym-300956"></a>

## google::protobuf::util::JsonStringToMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 112 · function

```
util::Status google::protobuf::util::JsonStringToMessage(StringPiece input,Message * message)
```

AST · строки 112–115

```
114 Возвращает JsonStringToMessage(input, message, JsonParseOptions())
```

<a id="sym-300957"></a>

## google::protobuf::util::BinaryToJsonStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 123 · prototype

```
PROTOBUF_EXPORT util::Status google::protobuf::util::BinaryToJsonStream(TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * binary_input,io::ZeroCopyOutputStream * json_output,const JsonPrintOptions & options)
```

Комментарий исходника

```
Converts protobuf binary data to JSON.
The conversion will fail if:
1. TypeResolver fails to resolve a type.
2. input is not valid protobuf wire format, or conflicts with the type
information returned by TypeResolver.
Note that unknown fields will be discarded silently.
```

<a id="sym-300958"></a>

## google::protobuf::util::BinaryToJsonStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 128 · function

```
util::Status google::protobuf::util::BinaryToJsonStream(TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * binary_input,io::ZeroCopyOutputStream * json_output)
```

AST · строки 128–134

```
132 Возвращает BinaryToJsonStream(resolver, type_url, binary_input, json_output, JsonPrintOptions())
```

<a id="sym-300959"></a>

## google::protobuf::util::BinaryToJsonString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 136 · prototype

```
PROTOBUF_EXPORT util::Status google::protobuf::util::BinaryToJsonString(TypeResolver * resolver,const std::string & type_url,const std::string & binary_input,std::string * json_output,const JsonPrintOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-300960"></a>

## google::protobuf::util::BinaryToJsonString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 141 · function

```
util::Status google::protobuf::util::BinaryToJsonString(TypeResolver * resolver,const std::string & type_url,const std::string & binary_input,std::string * json_output)
```

AST · строки 141–147

```
145 Возвращает BinaryToJsonString(resolver, type_url, binary_input, json_output, JsonPrintOptions())
```

<a id="sym-300961"></a>

## google::protobuf::util::JsonToBinaryStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 154 · prototype

```
PROTOBUF_EXPORT util::Status google::protobuf::util::JsonToBinaryStream(TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * json_input,io::ZeroCopyOutputStream * binary_output,const JsonParseOptions & options)
```

Комментарий исходника

```
Converts JSON data to protobuf binary format.
The conversion will fail if:
1. TypeResolver fails to resolve a type.
2. input is not valid JSON format, or conflicts with the type
information returned by TypeResolver.
```

<a id="sym-300962"></a>

## google::protobuf::util::JsonToBinaryStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 159 · function

```
util::Status google::protobuf::util::JsonToBinaryStream(TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * json_input,io::ZeroCopyOutputStream * binary_output)
```

AST · строки 159–165

```
163 Возвращает JsonToBinaryStream(resolver, type_url, json_input, binary_output, JsonParseOptions())
```

<a id="sym-300963"></a>

## google::protobuf::util::JsonToBinaryString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 167 · prototype

```
PROTOBUF_EXPORT util::Status google::protobuf::util::JsonToBinaryString(TypeResolver * resolver,const std::string & type_url,StringPiece json_input,std::string * binary_output,const JsonParseOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-300964"></a>

## google::protobuf::util::JsonToBinaryString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 172 · function

```
util::Status google::protobuf::util::JsonToBinaryString(TypeResolver * resolver,const std::string & type_url,StringPiece json_input,std::string * binary_output)
```

AST · строки 172–178

```
176 Возвращает JsonToBinaryString(resolver, type_url, json_input, binary_output, JsonParseOptions())
```

<a id="sym-300965"></a>

## google::protobuf::util::internal::ZeroCopyStreamByteSink::ZeroCopyStreamByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 184 · function

```
google::protobuf::util::internal::ZeroCopyStreamByteSink::ZeroCopyStreamByteSink(io::ZeroCopyOutputStream * stream)
```

AST · строки 184–185

```
185 Инициализирует — : stream_(stream), buffer_(nullptr), buffer_size_(0)
185 Пустое тело функции.
```

<a id="sym-300966"></a>

## google::protobuf::util::internal::ZeroCopyStreamByteSink::Append

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 188 · prototype

```
void google::protobuf::util::internal::ZeroCopyStreamByteSink::Append(const char * bytes,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-300967"></a>

## google::protobuf::util::internal::ZeroCopyStreamByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/json_util.h, строка 195 · prototype

```
google::protobuf::util::internal::ZeroCopyStreamByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ZeroCopyStreamByteSink)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300968"></a>

## google::protobuf::util::MessageDifferencer::Equals

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 134 · prototype

```
bool google::protobuf::util::MessageDifferencer::Equals(const Message & message1,const Message & message2)
```

Комментарий исходника

```
Determines whether the supplied messages are equal. Equality is defined as
all fields within the two messages being set to the same value. Primitive
fields and strings are compared by value while embedded messages/groups
are compared as if via a recursive call. Use Compare() with IgnoreField()
if some fields should be ignored in the comparison. Use Compare() with
TreatAsSet() if there are repeated fields where ordering does not matter.

This method REQUIRES that the two messages have the same
Descriptor (message1.GetDescriptor() == message2.GetDescriptor()).
```

<a id="sym-300969"></a>

## google::protobuf::util::MessageDifferencer::Equivalent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 147 · prototype

```
bool google::protobuf::util::MessageDifferencer::Equivalent(const Message & message1,const Message & message2)
```

Комментарий исходника

```
Determines whether the supplied messages are equivalent. Equivalency is
defined as all fields within the two messages having the same value. This
differs from the Equals method above in that fields with default values
are considered set to said value automatically. For details on how default
values are defined for each field type, see:
https://developers.google.com/protocol-buffers/docs/proto?csw=1#optional.
Also, Equivalent() ignores unknown fields. Use IgnoreField() and Compare()
if some fields should be ignored in the comparison.

This method REQUIRES that the two messages have the same
Descriptor (message1.GetDescriptor() == message2.GetDescriptor()).
```

<a id="sym-300970"></a>

## google::protobuf::util::MessageDifferencer::ApproximatelyEquals

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 159 · prototype

```
bool google::protobuf::util::MessageDifferencer::ApproximatelyEquals(const Message & message1,const Message & message2)
```

Комментарий исходника

```
Determines whether the supplied messages are approximately equal.
Approximate equality is defined as all fields within the two messages
being approximately equal.  Primitive (non-float) fields and strings are
compared by value, floats are compared using MathUtil::AlmostEquals() and
embedded messages/groups are compared as if via a recursive call. Use
IgnoreField() and Compare() if some fields should be ignored in the
comparison.

This method REQUIRES that the two messages have the same
Descriptor (message1.GetDescriptor() == message2.GetDescriptor()).
```

<a id="sym-300971"></a>

## google::protobuf::util::MessageDifferencer::ApproximatelyEquivalent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 174 · prototype

```
bool google::protobuf::util::MessageDifferencer::ApproximatelyEquivalent(const Message & message1,const Message & message2)
```

Комментарий исходника

```
Determines whether the supplied messages are approximately equivalent.
Approximate equivalency is defined as all fields within the two messages
being approximately equivalent. As in
MessageDifferencer::ApproximatelyEquals, primitive (non-float) fields and
strings are compared by value, floats are compared using
MathUtil::AlmostEquals() and embedded messages/groups are compared as if
via a recursive call. However, fields with default values are considered
set to said value, as per MessageDiffencer::Equivalent. Use IgnoreField()
and Compare() if some fields should be ignored in the comparison.

This method REQUIRES that the two messages have the same
Descriptor (message1.GetDescriptor() == message2.GetDescriptor()).
```

<a id="sym-300972"></a>

## google::protobuf::util::MessageDifferencer::Reporter::Reporter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 240 · prototype

```
google::protobuf::util::MessageDifferencer::Reporter::Reporter()
```

Вхождение вызова · строки 240–240

```
240 В теле другой функции вызывается Reporter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300973"></a>

## google::protobuf::util::MessageDifferencer::Reporter::~Reporter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 241 · prototype

```
google::protobuf::util::MessageDifferencer::Reporter::~Reporter()
```

Реализация для этой записи пока не установлена.

<a id="sym-300974"></a>

## google::protobuf::util::MessageDifferencer::Reporter::ReportAdded

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 244 · prototype

```
void google::protobuf::util::MessageDifferencer::Reporter::ReportAdded(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-300975"></a>

## google::protobuf::util::MessageDifferencer::Reporter::ReportDeleted

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 248 · prototype

```
void google::protobuf::util::MessageDifferencer::Reporter::ReportDeleted(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-300976"></a>

## google::protobuf::util::MessageDifferencer::Reporter::ReportModified

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 253 · prototype

```
void google::protobuf::util::MessageDifferencer::Reporter::ReportModified(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-300977"></a>

## google::protobuf::util::MessageDifferencer::Reporter::ReportMoved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 262 · function

```
void google::protobuf::util::MessageDifferencer::Reporter::ReportMoved(const Message &,const Message &,const std::vector<SpecificField> &)
```

AST · строки 262–264

```
264 Пустое тело функции.
```

<a id="sym-300978"></a>

## google::protobuf::util::MessageDifferencer::Reporter::ReportMatched

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 270 · function

```
void google::protobuf::util::MessageDifferencer::Reporter::ReportMatched(const Message &,const Message &,const std::vector<SpecificField> &)
```

AST · строки 270–272

```
272 Пустое тело функции.
```

<a id="sym-300979"></a>

## google::protobuf::util::MessageDifferencer::Reporter::ReportIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 293 · function

```
void google::protobuf::util::MessageDifferencer::Reporter::ReportIgnored(const Message &,const Message &,const std::vector<SpecificField> &)
```

AST · строки 293–295

```
295 Пустое тело функции.
```

<a id="sym-300980"></a>

## google::protobuf::util::MessageDifferencer::Reporter::ReportUnknownFieldIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 300 · function

```
void google::protobuf::util::MessageDifferencer::Reporter::ReportUnknownFieldIgnored(const Message &,const Message &,const std::vector<SpecificField> &)
```

AST · строки 300–302

```
302 Пустое тело функции.
```

<a id="sym-300981"></a>

## google::protobuf::util::MessageDifferencer::Reporter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 305 · prototype

```
google::protobuf::util::MessageDifferencer::Reporter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Reporter)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300982"></a>

## google::protobuf::util::MessageDifferencer::MapKeyComparator::MapKeyComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 312 · prototype

```
google::protobuf::util::MessageDifferencer::MapKeyComparator::MapKeyComparator()
```

Вхождение вызова · строки 312–312

```
312 В теле другой функции вызывается MapKeyComparator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300983"></a>

## google::protobuf::util::MessageDifferencer::MapKeyComparator::~MapKeyComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 313 · prototype

```
google::protobuf::util::MessageDifferencer::MapKeyComparator::~MapKeyComparator()
```

Реализация для этой записи пока не установлена.

<a id="sym-300984"></a>

## google::protobuf::util::MessageDifferencer::MapKeyComparator::IsMatch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 315 · function

```
bool google::protobuf::util::MessageDifferencer::MapKeyComparator::IsMatch(const Message &,const Message &,const std::vector<SpecificField> &) const
```

AST · строки 315–320

```
318 Операция — GOOGLE_CHECK(false) << "IsMatch() is not implemented."
319 Возвращает false
```

<a id="sym-300985"></a>

## google::protobuf::util::MessageDifferencer::MapKeyComparator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 323 · prototype

```
google::protobuf::util::MessageDifferencer::MapKeyComparator::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MapKeyComparator)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-300986"></a>

## google::protobuf::util::MessageDifferencer::IgnoreCriteria::IgnoreCriteria

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 334 · prototype

```
google::protobuf::util::MessageDifferencer::IgnoreCriteria::IgnoreCriteria()
```

Вхождение вызова · строки 334–334

```
334 В теле другой функции вызывается IgnoreCriteria(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-300987"></a>

## google::protobuf::util::MessageDifferencer::IgnoreCriteria::~IgnoreCriteria

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 335 · prototype

```
google::protobuf::util::MessageDifferencer::IgnoreCriteria::~IgnoreCriteria()
```

Реализация для этой записи пока не установлена.

<a id="sym-300988"></a>

## google::protobuf::util::MessageDifferencer::IgnoreCriteria::IsIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 338 · prototype

```
bool google::protobuf::util::MessageDifferencer::IgnoreCriteria::IsIgnored(const Message &,const Message &,const FieldDescriptor *,const std::vector<SpecificField> &)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-300989"></a>

## google::protobuf::util::MessageDifferencer::IgnoreCriteria::IsUnknownFieldIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 346 · function

```
bool google::protobuf::util::MessageDifferencer::IgnoreCriteria::IsUnknownFieldIgnored(const Message &,const Message &,const SpecificField &,const std::vector<SpecificField> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 346–351

```
350 Возвращает false
```

<a id="sym-300990"></a>

## google::protobuf::util::MessageDifferencer::MessageDifferencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 356 · prototype

```
google::protobuf::util::MessageDifferencer::MessageDifferencer()
```

Комментарий исходника

```
To add a Reporter, construct default here, then use ReportDifferencesTo or
ReportDifferencesToString.
```

<a id="sym-300991"></a>

## google::protobuf::util::MessageDifferencer::~MessageDifferencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 358 · prototype

```
google::protobuf::util::MessageDifferencer::~MessageDifferencer()
```

Реализация для этой записи пока не установлена.

<a id="sym-300992"></a>

## google::protobuf::util::MessageDifferencer::TreatAsSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 426 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsSet(const FieldDescriptor * field)
```

Комментарий исходника

```
The elements of the given repeated field will be treated as a set for
diffing purposes, so different orderings of the same elements will be
considered equal.  Elements which are present on both sides of the
comparison but which have changed position will be reported with
ReportMoved().  Elements which only exist on one side or the other are
reported with ReportAdded() and ReportDeleted() regardless of their
positions.  ReportModified() is never used for this repeated field.  If
the only differences between the compared messages is that some fields
have been moved, then the comparison returns true.

Note that despite the name of this method, this is really
comparison as multisets: if one side of the comparison has a duplicate
in the repeated field but the other side doesn't, this will count as
a mismatch.

If the scope of comparison is set to PARTIAL, then in addition to what's
above, extra values added to repeated fields of the second message will
not cause the comparison to fail.

Note that set comparison is currently O(k * n^2) (where n is the total
number of elements, and k is the average size of each element). In theory
it could be made O(n * k) with a more complex hashing implementation. Feel
free to contribute one if the current implementation is too slow for you.
If partial matching is also enabled, the time complexity will be O(k * n^2
+ n^3) in which n^3 is the time complexity of the maximum matching
algorithm.

REQUIRES: field->is_repeated() and field not registered with TreatAsMap*
```

<a id="sym-300993"></a>

## google::protobuf::util::MessageDifferencer::TreatAsSmartSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 427 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsSmartSet(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-300994"></a>

## google::protobuf::util::MessageDifferencer::TreatAsList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 434 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsList(const FieldDescriptor * field)
```

Комментарий исходника

```
The elements of the given repeated field will be treated as a list for
diffing purposes, so different orderings of the same elements will NOT be
considered equal.

REQUIRES: field->is_repeated() and field not registered with TreatAsMap*
```

<a id="sym-300995"></a>

## google::protobuf::util::MessageDifferencer::TreatAsSmartList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 436 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsSmartList(const FieldDescriptor * field)
```

Комментарий исходника

```
Note that the complexity is similar to treating as SET.
```

<a id="sym-300996"></a>

## google::protobuf::util::MessageDifferencer::TreatAsMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 452 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsMap(const FieldDescriptor * field,const FieldDescriptor * key)
```

Комментарий исходника

```
The elements of the given repeated field will be treated as a map for
diffing purposes, with |key| being the map key.  Thus, elements with the
same key will be compared even if they do not appear at the same index.
Differences are reported similarly to TreatAsSet(), except that
ReportModified() is used to report elements with the same key but
different values.  Note that if an element is both moved and modified,
only ReportModified() will be called.  As with TreatAsSet, if the only
differences between the compared messages is that some fields have been
moved, then the comparison returns true. See TreatAsSet for notes on
performance.

REQUIRES:  field->is_repeated()
REQUIRES:  field->cpp_type() == FieldDescriptor::CPPTYPE_MESSAGE
REQUIRES:  key->containing_type() == field->message_type()
```

<a id="sym-300997"></a>

## google::protobuf::util::MessageDifferencer::TreatAsMapWithMultipleFieldsAsKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 469 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsMapWithMultipleFieldsAsKey(const FieldDescriptor * field,const std::vector<const FieldDescriptor * > & key_fields)
```

Комментарий исходника

```
Same as TreatAsMap except that this method will use multiple fields as
the key in comparison. All specified fields in 'key_fields' should be
present in the compared elements. Two elements will be treated as having
the same key iff they have the same value for every specified field. There
are two steps in the comparison process. The first one is key matching.
Every element from one message will be compared to every element from
the other message. Only fields in 'key_fields' are compared in this step
to decide if two elements have the same key. The second step is value
comparison. Those pairs of elements with the same key (with equal value
for every field in 'key_fields') will be compared in this step.
Time complexity of the first step is O(s * m * n ^ 2) where s is the
average size of the fields specified in 'key_fields', m is the number of
fields in 'key_fields' and n is the number of elements. If partial
matching is enabled, an extra O(n^3) will be incured by the maximum
matching algorithm. The second step is O(k * n) where k is the average
size of each element.
```

<a id="sym-300998"></a>

## google::protobuf::util::MessageDifferencer::TreatAsMapWithMultipleFieldPathsAsKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 485 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsMapWithMultipleFieldPathsAsKey(const FieldDescriptor * field,const std::vector<std::vector<const FieldDescriptor * >> & key_field_paths)
```

Комментарий исходника

```
Same as TreatAsMapWithMultipleFieldsAsKey, except that each of the field
do not necessarily need to be a direct subfield. Each element in
key_field_paths indicate a path from the message being compared, listing
successive subfield to reach the key field.

REQUIRES:
for key_field_path in key_field_paths:
key_field_path[0]->containing_type() == field->message_type()
for i in [0, key_field_path.size() - 1):
key_field_path[i+1]->containing_type() ==
key_field_path[i]->message_type()
key_field_path[i]->cpp_type() == FieldDescriptor::CPPTYPE_MESSAGE
!key_field_path[i]->is_repeated()
```

<a id="sym-300999"></a>

## google::protobuf::util::MessageDifferencer::TreatAsMapUsingKeyComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 496 · prototype

```
void google::protobuf::util::MessageDifferencer::TreatAsMapUsingKeyComparator(const FieldDescriptor * field,const MapKeyComparator * key_comparator)
```

Комментарий исходника

```
Uses a custom MapKeyComparator to determine if two elements have the same
key when comparing a repeated field as a map.
The caller is responsible to delete the key_comparator.
This method varies from TreatAsMapWithMultipleFieldsAsKey only in the
first key matching step. Rather than comparing some specified fields, it
will invoke the IsMatch method of the given 'key_comparator' to decide if
two elements have the same key.
```

<a id="sym-301000"></a>

## google::protobuf::util::MessageDifferencer::CreateMultipleFieldsMapKeyComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 500 · prototype

```
MapKeyComparator * google::protobuf::util::MessageDifferencer::CreateMultipleFieldsMapKeyComparator(const std::vector<std::vector<const FieldDescriptor * >> & key_field_paths)
```

Комментарий исходника

```
Initiates and returns a new instance of MultipleFieldsMapKeyComparator.
```

