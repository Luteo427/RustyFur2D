# Записи 296001–297000

[По модулям](README.md) · [Предыдущий том](symbols-0296.md) · [Следующий том](symbols-0298.md)

<a id="sym-296001"></a>

## FieldOptions::jstype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13029 · function

```
::PROTOBUF_NAMESPACE_ID::FieldOptions_JSType FieldOptions::jstype() const
```

Возвращает результат _internal_jstype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13029–13032

```
13031 Возвращает _internal_jstype()
```

<a id="sym-296002"></a>

## FieldOptions::_internal_set_jstype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13033 · function

```
void FieldOptions::_internal_set_jstype(::PROTOBUF_NAMESPACE_ID::FieldOptions_JSType value)
```

AST · строки 13033–13037

```
13034 Вызывает assert(::PROTOBUF_NAMESPACE_ID::FieldOptions_JSType_IsValid(value))
13035 Обновляет _has_bits_[0] операцией |= с 0x00000002u
13036 Записывает в jstype_ значение value
```

<a id="sym-296003"></a>

## FieldOptions::set_jstype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13038 · function

```
void FieldOptions::set_jstype(::PROTOBUF_NAMESPACE_ID::FieldOptions_JSType value)
```

Передаёт управление _internal_set_jstype с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13038–13041

```
13039 Вызывает _internal_set_jstype(value)
```

<a id="sym-296004"></a>

## FieldOptions::_internal_has_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13044 · function

```
bool FieldOptions::_internal_has_lazy() const
```

AST · строки 13044–13047

```
13045 Объявляет — bool value = (_has_bits_[0] & 0x00000008u) != 0;
13046 Возвращает value
```

<a id="sym-296005"></a>

## FieldOptions::has_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13048 · function

```
bool FieldOptions::has_lazy() const
```

Возвращает результат _internal_has_lazy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13048–13050

```
13049 Возвращает _internal_has_lazy()
```

<a id="sym-296006"></a>

## FieldOptions::clear_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13051 · function

```
void FieldOptions::clear_lazy()
```

AST · строки 13051–13054

```
13052 Записывает в lazy_ значение false
13053 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-296007"></a>

## FieldOptions::_internal_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13055 · function

```
bool FieldOptions::_internal_lazy() const
```

AST · строки 13055–13057

```
13056 Возвращает lazy_
```

<a id="sym-296008"></a>

## FieldOptions::lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13058 · function

```
bool FieldOptions::lazy() const
```

Возвращает результат _internal_lazy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13058–13061

```
13060 Возвращает _internal_lazy()
```

<a id="sym-296009"></a>

## FieldOptions::_internal_set_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13062 · function

```
void FieldOptions::_internal_set_lazy(bool value)
```

AST · строки 13062–13065

```
13063 Обновляет _has_bits_[0] операцией |= с 0x00000008u
13064 Записывает в lazy_ значение value
```

<a id="sym-296010"></a>

## FieldOptions::set_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13066 · function

```
void FieldOptions::set_lazy(bool value)
```

Передаёт управление _internal_set_lazy с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13066–13069

```
13067 Вызывает _internal_set_lazy(value)
```

<a id="sym-296011"></a>

## FieldOptions::_internal_has_unverified_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13072 · function

```
bool FieldOptions::_internal_has_unverified_lazy() const
```

AST · строки 13072–13075

```
13073 Объявляет — bool value = (_has_bits_[0] & 0x00000010u) != 0;
13074 Возвращает value
```

<a id="sym-296012"></a>

## FieldOptions::has_unverified_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13076 · function

```
bool FieldOptions::has_unverified_lazy() const
```

Возвращает результат _internal_has_unverified_lazy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13076–13078

```
13077 Возвращает _internal_has_unverified_lazy()
```

<a id="sym-296013"></a>

## FieldOptions::clear_unverified_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13079 · function

```
void FieldOptions::clear_unverified_lazy()
```

AST · строки 13079–13082

```
13080 Записывает в unverified_lazy_ значение false
13081 Обновляет _has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-296014"></a>

## FieldOptions::_internal_unverified_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13083 · function

```
bool FieldOptions::_internal_unverified_lazy() const
```

AST · строки 13083–13085

```
13084 Возвращает unverified_lazy_
```

<a id="sym-296015"></a>

## FieldOptions::unverified_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13086 · function

```
bool FieldOptions::unverified_lazy() const
```

Возвращает результат _internal_unverified_lazy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13086–13089

```
13088 Возвращает _internal_unverified_lazy()
```

<a id="sym-296016"></a>

## FieldOptions::_internal_set_unverified_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13090 · function

```
void FieldOptions::_internal_set_unverified_lazy(bool value)
```

AST · строки 13090–13093

```
13091 Обновляет _has_bits_[0] операцией |= с 0x00000010u
13092 Записывает в unverified_lazy_ значение value
```

<a id="sym-296017"></a>

## FieldOptions::set_unverified_lazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13094 · function

```
void FieldOptions::set_unverified_lazy(bool value)
```

Передаёт управление _internal_set_unverified_lazy с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13094–13097

```
13095 Вызывает _internal_set_unverified_lazy(value)
```

<a id="sym-296018"></a>

## FieldOptions::_internal_has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13100 · function

```
bool FieldOptions::_internal_has_deprecated() const
```

AST · строки 13100–13103

```
13101 Объявляет — bool value = (_has_bits_[0] & 0x00000020u) != 0;
13102 Возвращает value
```

<a id="sym-296019"></a>

## FieldOptions::has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13104 · function

```
bool FieldOptions::has_deprecated() const
```

Возвращает результат _internal_has_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13104–13106

```
13105 Возвращает _internal_has_deprecated()
```

<a id="sym-296020"></a>

## FieldOptions::clear_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13107 · function

```
void FieldOptions::clear_deprecated()
```

AST · строки 13107–13110

```
13108 Записывает в deprecated_ значение false
13109 Обновляет _has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-296021"></a>

## FieldOptions::_internal_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13111 · function

```
bool FieldOptions::_internal_deprecated() const
```

AST · строки 13111–13113

```
13112 Возвращает deprecated_
```

<a id="sym-296022"></a>

## FieldOptions::deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13114 · function

```
bool FieldOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13114–13117

```
13116 Возвращает _internal_deprecated()
```

<a id="sym-296023"></a>

## FieldOptions::_internal_set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13118 · function

```
void FieldOptions::_internal_set_deprecated(bool value)
```

AST · строки 13118–13121

```
13119 Обновляет _has_bits_[0] операцией |= с 0x00000020u
13120 Записывает в deprecated_ значение value
```

<a id="sym-296024"></a>

## FieldOptions::set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13122 · function

```
void FieldOptions::set_deprecated(bool value)
```

Передаёт управление _internal_set_deprecated с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13122–13125

```
13123 Вызывает _internal_set_deprecated(value)
```

<a id="sym-296025"></a>

## FieldOptions::_internal_has_weak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13128 · function

```
bool FieldOptions::_internal_has_weak() const
```

AST · строки 13128–13131

```
13129 Объявляет — bool value = (_has_bits_[0] & 0x00000040u) != 0;
13130 Возвращает value
```

<a id="sym-296026"></a>

## FieldOptions::has_weak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13132 · function

```
bool FieldOptions::has_weak() const
```

Возвращает результат _internal_has_weak без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13132–13134

```
13133 Возвращает _internal_has_weak()
```

<a id="sym-296027"></a>

## FieldOptions::clear_weak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13135 · function

```
void FieldOptions::clear_weak()
```

AST · строки 13135–13138

```
13136 Записывает в weak_ значение false
13137 Обновляет _has_bits_[0] операцией &= с ~0x00000040u
```

<a id="sym-296028"></a>

## FieldOptions::_internal_weak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13139 · function

```
bool FieldOptions::_internal_weak() const
```

AST · строки 13139–13141

```
13140 Возвращает weak_
```

<a id="sym-296029"></a>

## FieldOptions::weak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13142 · function

```
bool FieldOptions::weak() const
```

Возвращает результат _internal_weak без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13142–13145

```
13144 Возвращает _internal_weak()
```

<a id="sym-296030"></a>

## FieldOptions::_internal_set_weak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13146 · function

```
void FieldOptions::_internal_set_weak(bool value)
```

AST · строки 13146–13149

```
13147 Обновляет _has_bits_[0] операцией |= с 0x00000040u
13148 Записывает в weak_ значение value
```

<a id="sym-296031"></a>

## FieldOptions::set_weak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13150 · function

```
void FieldOptions::set_weak(bool value)
```

Передаёт управление _internal_set_weak с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13150–13153

```
13151 Вызывает _internal_set_weak(value)
```

<a id="sym-296032"></a>

## FieldOptions::_internal_uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13156 · function

```
int FieldOptions::_internal_uninterpreted_option_size() const
```

Возвращает результат uninterpreted_option_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13156–13158

```
13157 Возвращает uninterpreted_option_.size()
```

<a id="sym-296033"></a>

## FieldOptions::uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13159 · function

```
int FieldOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13159–13161

```
13160 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-296034"></a>

## FieldOptions::clear_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13162 · function

```
void FieldOptions::clear_uninterpreted_option()
```

Передаёт управление uninterpreted_option_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13162–13164

```
13163 Вызывает uninterpreted_option_.Clear()
```

<a id="sym-296035"></a>

## FieldOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13165 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * FieldOptions::mutable_uninterpreted_option(int index)
```

Возвращает результат uninterpreted_option_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13165–13168

```
13167 Возвращает uninterpreted_option_.Mutable(index)
```

<a id="sym-296036"></a>

## FieldOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13170 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> * FieldOptions::mutable_uninterpreted_option()
```

Применяет унарный оператор & к uninterpreted_option_ и возвращает результат.

AST · строки 13170–13173

```
13172 Возвращает &uninterpreted_option_
```

<a id="sym-296037"></a>

## FieldOptions::_internal_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13174 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & FieldOptions::_internal_uninterpreted_option(int index) const
```

Возвращает результат uninterpreted_option_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13174–13176

```
13175 Возвращает uninterpreted_option_.Get(index)
```

<a id="sym-296038"></a>

## FieldOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13177 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & FieldOptions::uninterpreted_option(int index) const
```

Возвращает результат _internal_uninterpreted_option с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13177–13180

```
13179 Возвращает _internal_uninterpreted_option(index)
```

<a id="sym-296039"></a>

## FieldOptions::_internal_add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13181 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * FieldOptions::_internal_add_uninterpreted_option()
```

Возвращает результат uninterpreted_option_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13181–13183

```
13182 Возвращает uninterpreted_option_.Add()
```

<a id="sym-296040"></a>

## FieldOptions::add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13184 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * FieldOptions::add_uninterpreted_option()
```

AST · строки 13184–13188

```
13185 Объявляет — ::PROTOBUF_NAMESPACE_ID::UninterpretedOption* _add = _internal_add_uninterpreted_option();
13187 Возвращает _add
```

<a id="sym-296041"></a>

## FieldOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13190 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> & FieldOptions::uninterpreted_option() const
```

AST · строки 13190–13193

```
13192 Возвращает uninterpreted_option_
```

<a id="sym-296042"></a>

## OneofOptions::_internal_uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13200 · function

```
int OneofOptions::_internal_uninterpreted_option_size() const
```

Возвращает результат uninterpreted_option_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13200–13202

```
13201 Возвращает uninterpreted_option_.size()
```

<a id="sym-296043"></a>

## OneofOptions::uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13203 · function

```
int OneofOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13203–13205

```
13204 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-296044"></a>

## OneofOptions::clear_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13206 · function

```
void OneofOptions::clear_uninterpreted_option()
```

Передаёт управление uninterpreted_option_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13206–13208

```
13207 Вызывает uninterpreted_option_.Clear()
```

<a id="sym-296045"></a>

## OneofOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13209 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * OneofOptions::mutable_uninterpreted_option(int index)
```

Возвращает результат uninterpreted_option_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13209–13212

```
13211 Возвращает uninterpreted_option_.Mutable(index)
```

<a id="sym-296046"></a>

## OneofOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13214 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> * OneofOptions::mutable_uninterpreted_option()
```

Применяет унарный оператор & к uninterpreted_option_ и возвращает результат.

AST · строки 13214–13217

```
13216 Возвращает &uninterpreted_option_
```

<a id="sym-296047"></a>

## OneofOptions::_internal_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13218 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & OneofOptions::_internal_uninterpreted_option(int index) const
```

Возвращает результат uninterpreted_option_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13218–13220

```
13219 Возвращает uninterpreted_option_.Get(index)
```

<a id="sym-296048"></a>

## OneofOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13221 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & OneofOptions::uninterpreted_option(int index) const
```

Возвращает результат _internal_uninterpreted_option с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13221–13224

```
13223 Возвращает _internal_uninterpreted_option(index)
```

<a id="sym-296049"></a>

## OneofOptions::_internal_add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13225 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * OneofOptions::_internal_add_uninterpreted_option()
```

Возвращает результат uninterpreted_option_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13225–13227

```
13226 Возвращает uninterpreted_option_.Add()
```

<a id="sym-296050"></a>

## OneofOptions::add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13228 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * OneofOptions::add_uninterpreted_option()
```

AST · строки 13228–13232

```
13229 Объявляет — ::PROTOBUF_NAMESPACE_ID::UninterpretedOption* _add = _internal_add_uninterpreted_option();
13231 Возвращает _add
```

<a id="sym-296051"></a>

## OneofOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13234 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> & OneofOptions::uninterpreted_option() const
```

AST · строки 13234–13237

```
13236 Возвращает uninterpreted_option_
```

<a id="sym-296052"></a>

## EnumOptions::_internal_has_allow_alias

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13244 · function

```
bool EnumOptions::_internal_has_allow_alias() const
```

AST · строки 13244–13247

```
13245 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
13246 Возвращает value
```

<a id="sym-296053"></a>

## EnumOptions::has_allow_alias

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13248 · function

```
bool EnumOptions::has_allow_alias() const
```

Возвращает результат _internal_has_allow_alias без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13248–13250

```
13249 Возвращает _internal_has_allow_alias()
```

<a id="sym-296054"></a>

## EnumOptions::clear_allow_alias

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13251 · function

```
void EnumOptions::clear_allow_alias()
```

AST · строки 13251–13254

```
13252 Записывает в allow_alias_ значение false
13253 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296055"></a>

## EnumOptions::_internal_allow_alias

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13255 · function

```
bool EnumOptions::_internal_allow_alias() const
```

AST · строки 13255–13257

```
13256 Возвращает allow_alias_
```

<a id="sym-296056"></a>

## EnumOptions::allow_alias

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13258 · function

```
bool EnumOptions::allow_alias() const
```

Возвращает результат _internal_allow_alias без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13258–13261

```
13260 Возвращает _internal_allow_alias()
```

<a id="sym-296057"></a>

## EnumOptions::_internal_set_allow_alias

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13262 · function

```
void EnumOptions::_internal_set_allow_alias(bool value)
```

AST · строки 13262–13265

```
13263 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13264 Записывает в allow_alias_ значение value
```

<a id="sym-296058"></a>

## EnumOptions::set_allow_alias

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13266 · function

```
void EnumOptions::set_allow_alias(bool value)
```

Передаёт управление _internal_set_allow_alias с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13266–13269

```
13267 Вызывает _internal_set_allow_alias(value)
```

<a id="sym-296059"></a>

## EnumOptions::_internal_has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13272 · function

```
bool EnumOptions::_internal_has_deprecated() const
```

AST · строки 13272–13275

```
13273 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
13274 Возвращает value
```

<a id="sym-296060"></a>

## EnumOptions::has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13276 · function

```
bool EnumOptions::has_deprecated() const
```

Возвращает результат _internal_has_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13276–13278

```
13277 Возвращает _internal_has_deprecated()
```

<a id="sym-296061"></a>

## EnumOptions::clear_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13279 · function

```
void EnumOptions::clear_deprecated()
```

AST · строки 13279–13282

```
13280 Записывает в deprecated_ значение false
13281 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-296062"></a>

## EnumOptions::_internal_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13283 · function

```
bool EnumOptions::_internal_deprecated() const
```

AST · строки 13283–13285

```
13284 Возвращает deprecated_
```

<a id="sym-296063"></a>

## EnumOptions::deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13286 · function

```
bool EnumOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13286–13289

```
13288 Возвращает _internal_deprecated()
```

<a id="sym-296064"></a>

## EnumOptions::_internal_set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13290 · function

```
void EnumOptions::_internal_set_deprecated(bool value)
```

AST · строки 13290–13293

```
13291 Обновляет _has_bits_[0] операцией |= с 0x00000002u
13292 Записывает в deprecated_ значение value
```

<a id="sym-296065"></a>

## EnumOptions::set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13294 · function

```
void EnumOptions::set_deprecated(bool value)
```

Передаёт управление _internal_set_deprecated с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13294–13297

```
13295 Вызывает _internal_set_deprecated(value)
```

<a id="sym-296066"></a>

## EnumOptions::_internal_uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13300 · function

```
int EnumOptions::_internal_uninterpreted_option_size() const
```

Возвращает результат uninterpreted_option_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13300–13302

```
13301 Возвращает uninterpreted_option_.size()
```

<a id="sym-296067"></a>

## EnumOptions::uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13303 · function

```
int EnumOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13303–13305

```
13304 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-296068"></a>

## EnumOptions::clear_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13306 · function

```
void EnumOptions::clear_uninterpreted_option()
```

Передаёт управление uninterpreted_option_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13306–13308

```
13307 Вызывает uninterpreted_option_.Clear()
```

<a id="sym-296069"></a>

## EnumOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13309 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * EnumOptions::mutable_uninterpreted_option(int index)
```

Возвращает результат uninterpreted_option_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13309–13312

```
13311 Возвращает uninterpreted_option_.Mutable(index)
```

<a id="sym-296070"></a>

## EnumOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13314 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> * EnumOptions::mutable_uninterpreted_option()
```

Применяет унарный оператор & к uninterpreted_option_ и возвращает результат.

AST · строки 13314–13317

```
13316 Возвращает &uninterpreted_option_
```

<a id="sym-296071"></a>

## EnumOptions::_internal_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13318 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & EnumOptions::_internal_uninterpreted_option(int index) const
```

Возвращает результат uninterpreted_option_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13318–13320

```
13319 Возвращает uninterpreted_option_.Get(index)
```

<a id="sym-296072"></a>

## EnumOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13321 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & EnumOptions::uninterpreted_option(int index) const
```

Возвращает результат _internal_uninterpreted_option с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13321–13324

```
13323 Возвращает _internal_uninterpreted_option(index)
```

<a id="sym-296073"></a>

## EnumOptions::_internal_add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13325 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * EnumOptions::_internal_add_uninterpreted_option()
```

Возвращает результат uninterpreted_option_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13325–13327

```
13326 Возвращает uninterpreted_option_.Add()
```

<a id="sym-296074"></a>

## EnumOptions::add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13328 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * EnumOptions::add_uninterpreted_option()
```

AST · строки 13328–13332

```
13329 Объявляет — ::PROTOBUF_NAMESPACE_ID::UninterpretedOption* _add = _internal_add_uninterpreted_option();
13331 Возвращает _add
```

<a id="sym-296075"></a>

## EnumOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13334 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> & EnumOptions::uninterpreted_option() const
```

AST · строки 13334–13337

```
13336 Возвращает uninterpreted_option_
```

<a id="sym-296076"></a>

## EnumValueOptions::_internal_has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13344 · function

```
bool EnumValueOptions::_internal_has_deprecated() const
```

AST · строки 13344–13347

```
13345 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
13346 Возвращает value
```

<a id="sym-296077"></a>

## EnumValueOptions::has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13348 · function

```
bool EnumValueOptions::has_deprecated() const
```

Возвращает результат _internal_has_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13348–13350

```
13349 Возвращает _internal_has_deprecated()
```

<a id="sym-296078"></a>

## EnumValueOptions::clear_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13351 · function

```
void EnumValueOptions::clear_deprecated()
```

AST · строки 13351–13354

```
13352 Записывает в deprecated_ значение false
13353 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296079"></a>

## EnumValueOptions::_internal_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13355 · function

```
bool EnumValueOptions::_internal_deprecated() const
```

AST · строки 13355–13357

```
13356 Возвращает deprecated_
```

<a id="sym-296080"></a>

## EnumValueOptions::deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13358 · function

```
bool EnumValueOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13358–13361

```
13360 Возвращает _internal_deprecated()
```

<a id="sym-296081"></a>

## EnumValueOptions::_internal_set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13362 · function

```
void EnumValueOptions::_internal_set_deprecated(bool value)
```

AST · строки 13362–13365

```
13363 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13364 Записывает в deprecated_ значение value
```

<a id="sym-296082"></a>

## EnumValueOptions::set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13366 · function

```
void EnumValueOptions::set_deprecated(bool value)
```

Передаёт управление _internal_set_deprecated с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13366–13369

```
13367 Вызывает _internal_set_deprecated(value)
```

<a id="sym-296083"></a>

## EnumValueOptions::_internal_uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13372 · function

```
int EnumValueOptions::_internal_uninterpreted_option_size() const
```

Возвращает результат uninterpreted_option_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13372–13374

```
13373 Возвращает uninterpreted_option_.size()
```

<a id="sym-296084"></a>

## EnumValueOptions::uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13375 · function

```
int EnumValueOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13375–13377

```
13376 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-296085"></a>

## EnumValueOptions::clear_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13378 · function

```
void EnumValueOptions::clear_uninterpreted_option()
```

Передаёт управление uninterpreted_option_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13378–13380

```
13379 Вызывает uninterpreted_option_.Clear()
```

<a id="sym-296086"></a>

## EnumValueOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13381 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * EnumValueOptions::mutable_uninterpreted_option(int index)
```

Возвращает результат uninterpreted_option_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13381–13384

```
13383 Возвращает uninterpreted_option_.Mutable(index)
```

<a id="sym-296087"></a>

## EnumValueOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13386 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> * EnumValueOptions::mutable_uninterpreted_option()
```

Применяет унарный оператор & к uninterpreted_option_ и возвращает результат.

AST · строки 13386–13389

```
13388 Возвращает &uninterpreted_option_
```

<a id="sym-296088"></a>

## EnumValueOptions::_internal_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13390 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & EnumValueOptions::_internal_uninterpreted_option(int index) const
```

Возвращает результат uninterpreted_option_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13390–13392

```
13391 Возвращает uninterpreted_option_.Get(index)
```

<a id="sym-296089"></a>

## EnumValueOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13393 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & EnumValueOptions::uninterpreted_option(int index) const
```

Возвращает результат _internal_uninterpreted_option с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13393–13396

```
13395 Возвращает _internal_uninterpreted_option(index)
```

<a id="sym-296090"></a>

## EnumValueOptions::_internal_add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13397 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * EnumValueOptions::_internal_add_uninterpreted_option()
```

Возвращает результат uninterpreted_option_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13397–13399

```
13398 Возвращает uninterpreted_option_.Add()
```

<a id="sym-296091"></a>

## EnumValueOptions::add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13400 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * EnumValueOptions::add_uninterpreted_option()
```

AST · строки 13400–13404

```
13401 Объявляет — ::PROTOBUF_NAMESPACE_ID::UninterpretedOption* _add = _internal_add_uninterpreted_option();
13403 Возвращает _add
```

<a id="sym-296092"></a>

## EnumValueOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13406 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> & EnumValueOptions::uninterpreted_option() const
```

AST · строки 13406–13409

```
13408 Возвращает uninterpreted_option_
```

<a id="sym-296093"></a>

## ServiceOptions::_internal_has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13416 · function

```
bool ServiceOptions::_internal_has_deprecated() const
```

AST · строки 13416–13419

```
13417 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
13418 Возвращает value
```

<a id="sym-296094"></a>

## ServiceOptions::has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13420 · function

```
bool ServiceOptions::has_deprecated() const
```

Возвращает результат _internal_has_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13420–13422

```
13421 Возвращает _internal_has_deprecated()
```

<a id="sym-296095"></a>

## ServiceOptions::clear_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13423 · function

```
void ServiceOptions::clear_deprecated()
```

AST · строки 13423–13426

```
13424 Записывает в deprecated_ значение false
13425 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296096"></a>

## ServiceOptions::_internal_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13427 · function

```
bool ServiceOptions::_internal_deprecated() const
```

AST · строки 13427–13429

```
13428 Возвращает deprecated_
```

<a id="sym-296097"></a>

## ServiceOptions::deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13430 · function

```
bool ServiceOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13430–13433

```
13432 Возвращает _internal_deprecated()
```

<a id="sym-296098"></a>

## ServiceOptions::_internal_set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13434 · function

```
void ServiceOptions::_internal_set_deprecated(bool value)
```

AST · строки 13434–13437

```
13435 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13436 Записывает в deprecated_ значение value
```

<a id="sym-296099"></a>

## ServiceOptions::set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13438 · function

```
void ServiceOptions::set_deprecated(bool value)
```

Передаёт управление _internal_set_deprecated с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13438–13441

```
13439 Вызывает _internal_set_deprecated(value)
```

<a id="sym-296100"></a>

## ServiceOptions::_internal_uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13444 · function

```
int ServiceOptions::_internal_uninterpreted_option_size() const
```

Возвращает результат uninterpreted_option_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13444–13446

```
13445 Возвращает uninterpreted_option_.size()
```

<a id="sym-296101"></a>

## ServiceOptions::uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13447 · function

```
int ServiceOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13447–13449

```
13448 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-296102"></a>

## ServiceOptions::clear_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13450 · function

```
void ServiceOptions::clear_uninterpreted_option()
```

Передаёт управление uninterpreted_option_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13450–13452

```
13451 Вызывает uninterpreted_option_.Clear()
```

<a id="sym-296103"></a>

## ServiceOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13453 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * ServiceOptions::mutable_uninterpreted_option(int index)
```

Возвращает результат uninterpreted_option_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13453–13456

```
13455 Возвращает uninterpreted_option_.Mutable(index)
```

<a id="sym-296104"></a>

## ServiceOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13458 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> * ServiceOptions::mutable_uninterpreted_option()
```

Применяет унарный оператор & к uninterpreted_option_ и возвращает результат.

AST · строки 13458–13461

```
13460 Возвращает &uninterpreted_option_
```

<a id="sym-296105"></a>

## ServiceOptions::_internal_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13462 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & ServiceOptions::_internal_uninterpreted_option(int index) const
```

Возвращает результат uninterpreted_option_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13462–13464

```
13463 Возвращает uninterpreted_option_.Get(index)
```

<a id="sym-296106"></a>

## ServiceOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13465 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & ServiceOptions::uninterpreted_option(int index) const
```

Возвращает результат _internal_uninterpreted_option с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13465–13468

```
13467 Возвращает _internal_uninterpreted_option(index)
```

<a id="sym-296107"></a>

## ServiceOptions::_internal_add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13469 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * ServiceOptions::_internal_add_uninterpreted_option()
```

Возвращает результат uninterpreted_option_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13469–13471

```
13470 Возвращает uninterpreted_option_.Add()
```

<a id="sym-296108"></a>

## ServiceOptions::add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13472 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * ServiceOptions::add_uninterpreted_option()
```

AST · строки 13472–13476

```
13473 Объявляет — ::PROTOBUF_NAMESPACE_ID::UninterpretedOption* _add = _internal_add_uninterpreted_option();
13475 Возвращает _add
```

<a id="sym-296109"></a>

## ServiceOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13478 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> & ServiceOptions::uninterpreted_option() const
```

AST · строки 13478–13481

```
13480 Возвращает uninterpreted_option_
```

<a id="sym-296110"></a>

## MethodOptions::_internal_has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13488 · function

```
bool MethodOptions::_internal_has_deprecated() const
```

AST · строки 13488–13491

```
13489 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
13490 Возвращает value
```

<a id="sym-296111"></a>

## MethodOptions::has_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13492 · function

```
bool MethodOptions::has_deprecated() const
```

Возвращает результат _internal_has_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13492–13494

```
13493 Возвращает _internal_has_deprecated()
```

<a id="sym-296112"></a>

## MethodOptions::clear_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13495 · function

```
void MethodOptions::clear_deprecated()
```

AST · строки 13495–13498

```
13496 Записывает в deprecated_ значение false
13497 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296113"></a>

## MethodOptions::_internal_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13499 · function

```
bool MethodOptions::_internal_deprecated() const
```

AST · строки 13499–13501

```
13500 Возвращает deprecated_
```

<a id="sym-296114"></a>

## MethodOptions::deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13502 · function

```
bool MethodOptions::deprecated() const
```

Возвращает результат _internal_deprecated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13502–13505

```
13504 Возвращает _internal_deprecated()
```

<a id="sym-296115"></a>

## MethodOptions::_internal_set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13506 · function

```
void MethodOptions::_internal_set_deprecated(bool value)
```

AST · строки 13506–13509

```
13507 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13508 Записывает в deprecated_ значение value
```

<a id="sym-296116"></a>

## MethodOptions::set_deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13510 · function

```
void MethodOptions::set_deprecated(bool value)
```

Передаёт управление _internal_set_deprecated с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13510–13513

```
13511 Вызывает _internal_set_deprecated(value)
```

<a id="sym-296117"></a>

## MethodOptions::_internal_has_idempotency_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13516 · function

```
bool MethodOptions::_internal_has_idempotency_level() const
```

AST · строки 13516–13519

```
13517 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
13518 Возвращает value
```

<a id="sym-296118"></a>

## MethodOptions::has_idempotency_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13520 · function

```
bool MethodOptions::has_idempotency_level() const
```

Возвращает результат _internal_has_idempotency_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13520–13522

```
13521 Возвращает _internal_has_idempotency_level()
```

<a id="sym-296119"></a>

## MethodOptions::clear_idempotency_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13523 · function

```
void MethodOptions::clear_idempotency_level()
```

AST · строки 13523–13526

```
13524 Записывает в idempotency_level_ значение 0
13525 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-296120"></a>

## MethodOptions::_internal_idempotency_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13527 · function

```
::PROTOBUF_NAMESPACE_ID::MethodOptions_IdempotencyLevel MethodOptions::_internal_idempotency_level() const
```

AST · строки 13527–13529

```
13528 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::MethodOptions_IdempotencyLevel >(idempotency_level_)
```

<a id="sym-296121"></a>

## MethodOptions::idempotency_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13530 · function

```
::PROTOBUF_NAMESPACE_ID::MethodOptions_IdempotencyLevel MethodOptions::idempotency_level() const
```

Возвращает результат _internal_idempotency_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13530–13533

```
13532 Возвращает _internal_idempotency_level()
```

<a id="sym-296122"></a>

## MethodOptions::_internal_set_idempotency_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13534 · function

```
void MethodOptions::_internal_set_idempotency_level(::PROTOBUF_NAMESPACE_ID::MethodOptions_IdempotencyLevel value)
```

AST · строки 13534–13538

```
13535 Вызывает assert(::PROTOBUF_NAMESPACE_ID::MethodOptions_IdempotencyLevel_IsValid(value))
13536 Обновляет _has_bits_[0] операцией |= с 0x00000002u
13537 Записывает в idempotency_level_ значение value
```

<a id="sym-296123"></a>

## MethodOptions::set_idempotency_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13539 · function

```
void MethodOptions::set_idempotency_level(::PROTOBUF_NAMESPACE_ID::MethodOptions_IdempotencyLevel value)
```

Передаёт управление _internal_set_idempotency_level с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13539–13542

```
13540 Вызывает _internal_set_idempotency_level(value)
```

<a id="sym-296124"></a>

## MethodOptions::_internal_uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13545 · function

```
int MethodOptions::_internal_uninterpreted_option_size() const
```

Возвращает результат uninterpreted_option_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13545–13547

```
13546 Возвращает uninterpreted_option_.size()
```

<a id="sym-296125"></a>

## MethodOptions::uninterpreted_option_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13548 · function

```
int MethodOptions::uninterpreted_option_size() const
```

Возвращает результат _internal_uninterpreted_option_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13548–13550

```
13549 Возвращает _internal_uninterpreted_option_size()
```

<a id="sym-296126"></a>

## MethodOptions::clear_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13551 · function

```
void MethodOptions::clear_uninterpreted_option()
```

Передаёт управление uninterpreted_option_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13551–13553

```
13552 Вызывает uninterpreted_option_.Clear()
```

<a id="sym-296127"></a>

## MethodOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13554 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * MethodOptions::mutable_uninterpreted_option(int index)
```

Возвращает результат uninterpreted_option_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13554–13557

```
13556 Возвращает uninterpreted_option_.Mutable(index)
```

<a id="sym-296128"></a>

## MethodOptions::mutable_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13559 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> * MethodOptions::mutable_uninterpreted_option()
```

Применяет унарный оператор & к uninterpreted_option_ и возвращает результат.

AST · строки 13559–13562

```
13561 Возвращает &uninterpreted_option_
```

<a id="sym-296129"></a>

## MethodOptions::_internal_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13563 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & MethodOptions::_internal_uninterpreted_option(int index) const
```

Возвращает результат uninterpreted_option_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13563–13565

```
13564 Возвращает uninterpreted_option_.Get(index)
```

<a id="sym-296130"></a>

## MethodOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13566 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption & MethodOptions::uninterpreted_option(int index) const
```

Возвращает результат _internal_uninterpreted_option с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13566–13569

```
13568 Возвращает _internal_uninterpreted_option(index)
```

<a id="sym-296131"></a>

## MethodOptions::_internal_add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13570 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * MethodOptions::_internal_add_uninterpreted_option()
```

Возвращает результат uninterpreted_option_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13570–13572

```
13571 Возвращает uninterpreted_option_.Add()
```

<a id="sym-296132"></a>

## MethodOptions::add_uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13573 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption * MethodOptions::add_uninterpreted_option()
```

AST · строки 13573–13577

```
13574 Объявляет — ::PROTOBUF_NAMESPACE_ID::UninterpretedOption* _add = _internal_add_uninterpreted_option();
13576 Возвращает _add
```

<a id="sym-296133"></a>

## MethodOptions::uninterpreted_option

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13579 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption> & MethodOptions::uninterpreted_option() const
```

AST · строки 13579–13582

```
13581 Возвращает uninterpreted_option_
```

<a id="sym-296134"></a>

## UninterpretedOption_NamePart::_internal_has_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13589 · function

```
bool UninterpretedOption_NamePart::_internal_has_name_part() const
```

AST · строки 13589–13592

```
13590 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
13591 Возвращает value
```

<a id="sym-296135"></a>

## UninterpretedOption_NamePart::has_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13593 · function

```
bool UninterpretedOption_NamePart::has_name_part() const
```

Возвращает результат _internal_has_name_part без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13593–13595

```
13594 Возвращает _internal_has_name_part()
```

<a id="sym-296136"></a>

## UninterpretedOption_NamePart::clear_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13596 · function

```
void UninterpretedOption_NamePart::clear_name_part()
```

AST · строки 13596–13599

```
13597 Вызывает name_part_.ClearToEmpty()
13598 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296137"></a>

## UninterpretedOption_NamePart::name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13600 · function

```
const std::string & UninterpretedOption_NamePart::name_part() const
```

Возвращает результат _internal_name_part без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13600–13603

```
13602 Возвращает _internal_name_part()
```

<a id="sym-296138"></a>

## UninterpretedOption_NamePart::set_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13606 · function

```
PROTOBUF_ALWAYS_INLINE void UninterpretedOption_NamePart::set_name_part(ArgT0 && arg0,ArgT...args)
```

AST · строки 13606–13610

```
13607 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13608 Вызывает name_part_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-296139"></a>

## UninterpretedOption_NamePart::mutable_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13611 · function

```
std::string * UninterpretedOption_NamePart::mutable_name_part()
```

AST · строки 13611–13615

```
13612 Объявляет — std::string* _s = _internal_mutable_name_part();
13614 Возвращает _s
```

<a id="sym-296140"></a>

## UninterpretedOption_NamePart::_internal_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13616 · function

```
const std::string & UninterpretedOption_NamePart::_internal_name_part() const
```

Возвращает результат name_part_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13616–13618

```
13617 Возвращает name_part_.Get()
```

<a id="sym-296141"></a>

## UninterpretedOption_NamePart::_internal_set_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13619 · function

```
void UninterpretedOption_NamePart::_internal_set_name_part(const std::string & value)
```

AST · строки 13619–13622

```
13620 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13621 Вызывает name_part_.Set(value, GetArenaForAllocation())
```

<a id="sym-296142"></a>

## UninterpretedOption_NamePart::_internal_mutable_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13623 · function

```
std::string * UninterpretedOption_NamePart::_internal_mutable_name_part()
```

AST · строки 13623–13626

```
13624 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13625 Возвращает name_part_.Mutable(GetArenaForAllocation())
```

<a id="sym-296143"></a>

## UninterpretedOption_NamePart::release_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13627 · function

```
std::string * UninterpretedOption_NamePart::release_name_part()
```

AST · строки 13627–13640

```
13629 Если (!_internal_has_name_part())
13630   Возвращает nullptr
13632 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
13633 Объявляет — auto* p = name_part_.Release();
13634 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
13635   Если (name_part_.IsDefault())
13636     Вызывает name_part_.Set("", GetArenaForAllocation())
13639 Возвращает p
```

<a id="sym-296144"></a>

## UninterpretedOption_NamePart::set_allocated_name_part

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13641 · function

```
void UninterpretedOption_NamePart::set_allocated_name_part(std::string * name_part)
```

AST · строки 13641–13654

```
13642 Если (name_part != nullptr)
13643   Обновляет _has_bits_[0] операцией |= с 0x00000001u
13644 Иначе
13645   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
13647 Вызывает name_part_.SetAllocated(name_part, GetArenaForAllocation())
13648 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
13649   Если (name_part_.IsDefault())
13650     Вызывает name_part_.Set("", GetArenaForAllocation())
```

<a id="sym-296145"></a>

## UninterpretedOption_NamePart::_internal_has_is_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13657 · function

```
bool UninterpretedOption_NamePart::_internal_has_is_extension() const
```

AST · строки 13657–13660

```
13658 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
13659 Возвращает value
```

<a id="sym-296146"></a>

## UninterpretedOption_NamePart::has_is_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13661 · function

```
bool UninterpretedOption_NamePart::has_is_extension() const
```

Возвращает результат _internal_has_is_extension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13661–13663

```
13662 Возвращает _internal_has_is_extension()
```

<a id="sym-296147"></a>

## UninterpretedOption_NamePart::clear_is_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13664 · function

```
void UninterpretedOption_NamePart::clear_is_extension()
```

AST · строки 13664–13667

```
13665 Записывает в is_extension_ значение false
13666 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-296148"></a>

## UninterpretedOption_NamePart::_internal_is_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13668 · function

```
bool UninterpretedOption_NamePart::_internal_is_extension() const
```

AST · строки 13668–13670

```
13669 Возвращает is_extension_
```

<a id="sym-296149"></a>

## UninterpretedOption_NamePart::is_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13671 · function

```
bool UninterpretedOption_NamePart::is_extension() const
```

Возвращает результат _internal_is_extension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13671–13674

```
13673 Возвращает _internal_is_extension()
```

<a id="sym-296150"></a>

## UninterpretedOption_NamePart::_internal_set_is_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13675 · function

```
void UninterpretedOption_NamePart::_internal_set_is_extension(bool value)
```

AST · строки 13675–13678

```
13676 Обновляет _has_bits_[0] операцией |= с 0x00000002u
13677 Записывает в is_extension_ значение value
```

<a id="sym-296151"></a>

## UninterpretedOption_NamePart::set_is_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13679 · function

```
void UninterpretedOption_NamePart::set_is_extension(bool value)
```

Передаёт управление _internal_set_is_extension с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13679–13682

```
13680 Вызывает _internal_set_is_extension(value)
```

<a id="sym-296152"></a>

## UninterpretedOption::_internal_name_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13689 · function

```
int UninterpretedOption::_internal_name_size() const
```

Возвращает результат name_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13689–13691

```
13690 Возвращает name_.size()
```

<a id="sym-296153"></a>

## UninterpretedOption::name_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13692 · function

```
int UninterpretedOption::name_size() const
```

Возвращает результат _internal_name_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13692–13694

```
13693 Возвращает _internal_name_size()
```

<a id="sym-296154"></a>

## UninterpretedOption::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13695 · function

```
void UninterpretedOption::clear_name()
```

Передаёт управление name_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13695–13697

```
13696 Вызывает name_.Clear()
```

<a id="sym-296155"></a>

## UninterpretedOption::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13698 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart * UninterpretedOption::mutable_name(int index)
```

Возвращает результат name_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13698–13701

```
13700 Возвращает name_.Mutable(index)
```

<a id="sym-296156"></a>

## UninterpretedOption::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13703 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart> * UninterpretedOption::mutable_name()
```

Применяет унарный оператор & к name_ и возвращает результат.

AST · строки 13703–13706

```
13705 Возвращает &name_
```

<a id="sym-296157"></a>

## UninterpretedOption::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13707 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart & UninterpretedOption::_internal_name(int index) const
```

Возвращает результат name_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13707–13709

```
13708 Возвращает name_.Get(index)
```

<a id="sym-296158"></a>

## UninterpretedOption::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13710 · function

```
const::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart & UninterpretedOption::name(int index) const
```

Возвращает результат _internal_name с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13710–13713

```
13712 Возвращает _internal_name(index)
```

<a id="sym-296159"></a>

## UninterpretedOption::_internal_add_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13714 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart * UninterpretedOption::_internal_add_name()
```

Возвращает результат name_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13714–13716

```
13715 Возвращает name_.Add()
```

<a id="sym-296160"></a>

## UninterpretedOption::add_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13717 · function

```
::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart * UninterpretedOption::add_name()
```

AST · строки 13717–13721

```
13718 Объявляет — ::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart* _add = _internal_add_name();
13720 Возвращает _add
```

<a id="sym-296161"></a>

## UninterpretedOption::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13723 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::UninterpretedOption_NamePart> & UninterpretedOption::name() const
```

AST · строки 13723–13726

```
13725 Возвращает name_
```

<a id="sym-296162"></a>

## UninterpretedOption::_internal_has_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13729 · function

```
bool UninterpretedOption::_internal_has_identifier_value() const
```

AST · строки 13729–13732

```
13730 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
13731 Возвращает value
```

<a id="sym-296163"></a>

## UninterpretedOption::has_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13733 · function

```
bool UninterpretedOption::has_identifier_value() const
```

Возвращает результат _internal_has_identifier_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13733–13735

```
13734 Возвращает _internal_has_identifier_value()
```

<a id="sym-296164"></a>

## UninterpretedOption::clear_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13736 · function

```
void UninterpretedOption::clear_identifier_value()
```

AST · строки 13736–13739

```
13737 Вызывает identifier_value_.ClearToEmpty()
13738 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296165"></a>

## UninterpretedOption::identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13740 · function

```
const std::string & UninterpretedOption::identifier_value() const
```

Возвращает результат _internal_identifier_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13740–13743

```
13742 Возвращает _internal_identifier_value()
```

<a id="sym-296166"></a>

## UninterpretedOption::set_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13746 · function

```
PROTOBUF_ALWAYS_INLINE void UninterpretedOption::set_identifier_value(ArgT0 && arg0,ArgT...args)
```

AST · строки 13746–13750

```
13747 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13748 Вызывает identifier_value_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-296167"></a>

## UninterpretedOption::mutable_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13751 · function

```
std::string * UninterpretedOption::mutable_identifier_value()
```

AST · строки 13751–13755

```
13752 Объявляет — std::string* _s = _internal_mutable_identifier_value();
13754 Возвращает _s
```

<a id="sym-296168"></a>

## UninterpretedOption::_internal_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13756 · function

```
const std::string & UninterpretedOption::_internal_identifier_value() const
```

Возвращает результат identifier_value_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13756–13758

```
13757 Возвращает identifier_value_.Get()
```

<a id="sym-296169"></a>

## UninterpretedOption::_internal_set_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13759 · function

```
void UninterpretedOption::_internal_set_identifier_value(const std::string & value)
```

AST · строки 13759–13762

```
13760 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13761 Вызывает identifier_value_.Set(value, GetArenaForAllocation())
```

<a id="sym-296170"></a>

## UninterpretedOption::_internal_mutable_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13763 · function

```
std::string * UninterpretedOption::_internal_mutable_identifier_value()
```

AST · строки 13763–13766

```
13764 Обновляет _has_bits_[0] операцией |= с 0x00000001u
13765 Возвращает identifier_value_.Mutable(GetArenaForAllocation())
```

<a id="sym-296171"></a>

## UninterpretedOption::release_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13767 · function

```
std::string * UninterpretedOption::release_identifier_value()
```

AST · строки 13767–13780

```
13769 Если (!_internal_has_identifier_value())
13770   Возвращает nullptr
13772 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
13773 Объявляет — auto* p = identifier_value_.Release();
13774 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
13775   Если (identifier_value_.IsDefault())
13776     Вызывает identifier_value_.Set("", GetArenaForAllocation())
13779 Возвращает p
```

<a id="sym-296172"></a>

## UninterpretedOption::set_allocated_identifier_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13781 · function

```
void UninterpretedOption::set_allocated_identifier_value(std::string * identifier_value)
```

AST · строки 13781–13794

```
13782 Если (identifier_value != nullptr)
13783   Обновляет _has_bits_[0] операцией |= с 0x00000001u
13784 Иначе
13785   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
13787 Вызывает identifier_value_.SetAllocated(identifier_value, GetArenaForAllocation())
13788 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
13789   Если (identifier_value_.IsDefault())
13790     Вызывает identifier_value_.Set("", GetArenaForAllocation())
```

<a id="sym-296173"></a>

## UninterpretedOption::_internal_has_positive_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13797 · function

```
bool UninterpretedOption::_internal_has_positive_int_value() const
```

AST · строки 13797–13800

```
13798 Объявляет — bool value = (_has_bits_[0] & 0x00000008u) != 0;
13799 Возвращает value
```

<a id="sym-296174"></a>

## UninterpretedOption::has_positive_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13801 · function

```
bool UninterpretedOption::has_positive_int_value() const
```

Возвращает результат _internal_has_positive_int_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13801–13803

```
13802 Возвращает _internal_has_positive_int_value()
```

<a id="sym-296175"></a>

## UninterpretedOption::clear_positive_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13804 · function

```
void UninterpretedOption::clear_positive_int_value()
```

AST · строки 13804–13807

```
13805 Записывает в positive_int_value_ значение uint64_t{0u}
13806 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-296176"></a>

## UninterpretedOption::_internal_positive_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13808 · function

```
uint64_t UninterpretedOption::_internal_positive_int_value() const
```

AST · строки 13808–13810

```
13809 Возвращает positive_int_value_
```

<a id="sym-296177"></a>

## UninterpretedOption::positive_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13811 · function

```
uint64_t UninterpretedOption::positive_int_value() const
```

Возвращает результат _internal_positive_int_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13811–13814

```
13813 Возвращает _internal_positive_int_value()
```

<a id="sym-296178"></a>

## UninterpretedOption::_internal_set_positive_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13815 · function

```
void UninterpretedOption::_internal_set_positive_int_value(uint64_t value)
```

AST · строки 13815–13818

```
13816 Обновляет _has_bits_[0] операцией |= с 0x00000008u
13817 Записывает в positive_int_value_ значение value
```

<a id="sym-296179"></a>

## UninterpretedOption::set_positive_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13819 · function

```
void UninterpretedOption::set_positive_int_value(uint64_t value)
```

Передаёт управление _internal_set_positive_int_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13819–13822

```
13820 Вызывает _internal_set_positive_int_value(value)
```

<a id="sym-296180"></a>

## UninterpretedOption::_internal_has_negative_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13825 · function

```
bool UninterpretedOption::_internal_has_negative_int_value() const
```

AST · строки 13825–13828

```
13826 Объявляет — bool value = (_has_bits_[0] & 0x00000010u) != 0;
13827 Возвращает value
```

<a id="sym-296181"></a>

## UninterpretedOption::has_negative_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13829 · function

```
bool UninterpretedOption::has_negative_int_value() const
```

Возвращает результат _internal_has_negative_int_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13829–13831

```
13830 Возвращает _internal_has_negative_int_value()
```

<a id="sym-296182"></a>

## UninterpretedOption::clear_negative_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13832 · function

```
void UninterpretedOption::clear_negative_int_value()
```

AST · строки 13832–13835

```
13833 Записывает в negative_int_value_ значение int64_t{0}
13834 Обновляет _has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-296183"></a>

## UninterpretedOption::_internal_negative_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13836 · function

```
int64_t UninterpretedOption::_internal_negative_int_value() const
```

AST · строки 13836–13838

```
13837 Возвращает negative_int_value_
```

<a id="sym-296184"></a>

## UninterpretedOption::negative_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13839 · function

```
int64_t UninterpretedOption::negative_int_value() const
```

Возвращает результат _internal_negative_int_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13839–13842

```
13841 Возвращает _internal_negative_int_value()
```

<a id="sym-296185"></a>

## UninterpretedOption::_internal_set_negative_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13843 · function

```
void UninterpretedOption::_internal_set_negative_int_value(int64_t value)
```

AST · строки 13843–13846

```
13844 Обновляет _has_bits_[0] операцией |= с 0x00000010u
13845 Записывает в negative_int_value_ значение value
```

<a id="sym-296186"></a>

## UninterpretedOption::set_negative_int_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13847 · function

```
void UninterpretedOption::set_negative_int_value(int64_t value)
```

Передаёт управление _internal_set_negative_int_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13847–13850

```
13848 Вызывает _internal_set_negative_int_value(value)
```

<a id="sym-296187"></a>

## UninterpretedOption::_internal_has_double_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13853 · function

```
bool UninterpretedOption::_internal_has_double_value() const
```

AST · строки 13853–13856

```
13854 Объявляет — bool value = (_has_bits_[0] & 0x00000020u) != 0;
13855 Возвращает value
```

<a id="sym-296188"></a>

## UninterpretedOption::has_double_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13857 · function

```
bool UninterpretedOption::has_double_value() const
```

Возвращает результат _internal_has_double_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13857–13859

```
13858 Возвращает _internal_has_double_value()
```

<a id="sym-296189"></a>

## UninterpretedOption::clear_double_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13860 · function

```
void UninterpretedOption::clear_double_value()
```

AST · строки 13860–13863

```
13861 Записывает в double_value_ значение 0
13862 Обновляет _has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-296190"></a>

## UninterpretedOption::_internal_double_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13864 · function

```
double UninterpretedOption::_internal_double_value() const
```

AST · строки 13864–13866

```
13865 Возвращает double_value_
```

<a id="sym-296191"></a>

## UninterpretedOption::double_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13867 · function

```
double UninterpretedOption::double_value() const
```

Возвращает результат _internal_double_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13867–13870

```
13869 Возвращает _internal_double_value()
```

<a id="sym-296192"></a>

## UninterpretedOption::_internal_set_double_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13871 · function

```
void UninterpretedOption::_internal_set_double_value(double value)
```

AST · строки 13871–13874

```
13872 Обновляет _has_bits_[0] операцией |= с 0x00000020u
13873 Записывает в double_value_ значение value
```

<a id="sym-296193"></a>

## UninterpretedOption::set_double_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13875 · function

```
void UninterpretedOption::set_double_value(double value)
```

Передаёт управление _internal_set_double_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 13875–13878

```
13876 Вызывает _internal_set_double_value(value)
```

<a id="sym-296194"></a>

## UninterpretedOption::_internal_has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13881 · function

```
bool UninterpretedOption::_internal_has_string_value() const
```

AST · строки 13881–13884

```
13882 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
13883 Возвращает value
```

<a id="sym-296195"></a>

## UninterpretedOption::has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13885 · function

```
bool UninterpretedOption::has_string_value() const
```

Возвращает результат _internal_has_string_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13885–13887

```
13886 Возвращает _internal_has_string_value()
```

<a id="sym-296196"></a>

## UninterpretedOption::clear_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13888 · function

```
void UninterpretedOption::clear_string_value()
```

AST · строки 13888–13891

```
13889 Вызывает string_value_.ClearToEmpty()
13890 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-296197"></a>

## UninterpretedOption::string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13892 · function

```
const std::string & UninterpretedOption::string_value() const
```

Возвращает результат _internal_string_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13892–13895

```
13894 Возвращает _internal_string_value()
```

<a id="sym-296198"></a>

## UninterpretedOption::set_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13898 · function

```
PROTOBUF_ALWAYS_INLINE void UninterpretedOption::set_string_value(ArgT0 && arg0,ArgT...args)
```

AST · строки 13898–13902

```
13899 Обновляет _has_bits_[0] операцией |= с 0x00000002u
13900 Вызывает string_value_.SetBytes(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-296199"></a>

## UninterpretedOption::mutable_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13903 · function

```
std::string * UninterpretedOption::mutable_string_value()
```

AST · строки 13903–13907

```
13904 Объявляет — std::string* _s = _internal_mutable_string_value();
13906 Возвращает _s
```

<a id="sym-296200"></a>

## UninterpretedOption::_internal_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13908 · function

```
const std::string & UninterpretedOption::_internal_string_value() const
```

Возвращает результат string_value_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13908–13910

```
13909 Возвращает string_value_.Get()
```

<a id="sym-296201"></a>

## UninterpretedOption::_internal_set_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13911 · function

```
void UninterpretedOption::_internal_set_string_value(const std::string & value)
```

AST · строки 13911–13914

```
13912 Обновляет _has_bits_[0] операцией |= с 0x00000002u
13913 Вызывает string_value_.Set(value, GetArenaForAllocation())
```

<a id="sym-296202"></a>

## UninterpretedOption::_internal_mutable_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13915 · function

```
std::string * UninterpretedOption::_internal_mutable_string_value()
```

AST · строки 13915–13918

```
13916 Обновляет _has_bits_[0] операцией |= с 0x00000002u
13917 Возвращает string_value_.Mutable(GetArenaForAllocation())
```

<a id="sym-296203"></a>

## UninterpretedOption::release_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13919 · function

```
std::string * UninterpretedOption::release_string_value()
```

AST · строки 13919–13932

```
13921 Если (!_internal_has_string_value())
13922   Возвращает nullptr
13924 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
13925 Объявляет — auto* p = string_value_.Release();
13926 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
13927   Если (string_value_.IsDefault())
13928     Вызывает string_value_.Set("", GetArenaForAllocation())
13931 Возвращает p
```

<a id="sym-296204"></a>

## UninterpretedOption::set_allocated_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13933 · function

```
void UninterpretedOption::set_allocated_string_value(std::string * string_value)
```

AST · строки 13933–13946

```
13934 Если (string_value != nullptr)
13935   Обновляет _has_bits_[0] операцией |= с 0x00000002u
13936 Иначе
13937   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
13939 Вызывает string_value_.SetAllocated(string_value, GetArenaForAllocation())
13940 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
13941   Если (string_value_.IsDefault())
13942     Вызывает string_value_.Set("", GetArenaForAllocation())
```

<a id="sym-296205"></a>

## UninterpretedOption::_internal_has_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13949 · function

```
bool UninterpretedOption::_internal_has_aggregate_value() const
```

AST · строки 13949–13952

```
13950 Объявляет — bool value = (_has_bits_[0] & 0x00000004u) != 0;
13951 Возвращает value
```

<a id="sym-296206"></a>

## UninterpretedOption::has_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13953 · function

```
bool UninterpretedOption::has_aggregate_value() const
```

Возвращает результат _internal_has_aggregate_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13953–13955

```
13954 Возвращает _internal_has_aggregate_value()
```

<a id="sym-296207"></a>

## UninterpretedOption::clear_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13956 · function

```
void UninterpretedOption::clear_aggregate_value()
```

AST · строки 13956–13959

```
13957 Вызывает aggregate_value_.ClearToEmpty()
13958 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-296208"></a>

## UninterpretedOption::aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13960 · function

```
const std::string & UninterpretedOption::aggregate_value() const
```

Возвращает результат _internal_aggregate_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13960–13963

```
13962 Возвращает _internal_aggregate_value()
```

<a id="sym-296209"></a>

## UninterpretedOption::set_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13966 · function

```
PROTOBUF_ALWAYS_INLINE void UninterpretedOption::set_aggregate_value(ArgT0 && arg0,ArgT...args)
```

AST · строки 13966–13970

```
13967 Обновляет _has_bits_[0] операцией |= с 0x00000004u
13968 Вызывает aggregate_value_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-296210"></a>

## UninterpretedOption::mutable_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13971 · function

```
std::string * UninterpretedOption::mutable_aggregate_value()
```

AST · строки 13971–13975

```
13972 Объявляет — std::string* _s = _internal_mutable_aggregate_value();
13974 Возвращает _s
```

<a id="sym-296211"></a>

## UninterpretedOption::_internal_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13976 · function

```
const std::string & UninterpretedOption::_internal_aggregate_value() const
```

Возвращает результат aggregate_value_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13976–13978

```
13977 Возвращает aggregate_value_.Get()
```

<a id="sym-296212"></a>

## UninterpretedOption::_internal_set_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13979 · function

```
void UninterpretedOption::_internal_set_aggregate_value(const std::string & value)
```

AST · строки 13979–13982

```
13980 Обновляет _has_bits_[0] операцией |= с 0x00000004u
13981 Вызывает aggregate_value_.Set(value, GetArenaForAllocation())
```

<a id="sym-296213"></a>

## UninterpretedOption::_internal_mutable_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13983 · function

```
std::string * UninterpretedOption::_internal_mutable_aggregate_value()
```

AST · строки 13983–13986

```
13984 Обновляет _has_bits_[0] операцией |= с 0x00000004u
13985 Возвращает aggregate_value_.Mutable(GetArenaForAllocation())
```

<a id="sym-296214"></a>

## UninterpretedOption::release_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 13987 · function

```
std::string * UninterpretedOption::release_aggregate_value()
```

AST · строки 13987–14000

```
13989 Если (!_internal_has_aggregate_value())
13990   Возвращает nullptr
13992 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
13993 Объявляет — auto* p = aggregate_value_.Release();
13994 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
13995   Если (aggregate_value_.IsDefault())
13996     Вызывает aggregate_value_.Set("", GetArenaForAllocation())
13999 Возвращает p
```

<a id="sym-296215"></a>

## UninterpretedOption::set_allocated_aggregate_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14001 · function

```
void UninterpretedOption::set_allocated_aggregate_value(std::string * aggregate_value)
```

AST · строки 14001–14014

```
14002 Если (aggregate_value != nullptr)
14003   Обновляет _has_bits_[0] операцией |= с 0x00000004u
14004 Иначе
14005   Обновляет _has_bits_[0] операцией &= с ~0x00000004u
14007 Вызывает aggregate_value_.SetAllocated(aggregate_value, GetArenaForAllocation())
14008 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
14009   Если (aggregate_value_.IsDefault())
14010     Вызывает aggregate_value_.Set("", GetArenaForAllocation())
```

<a id="sym-296216"></a>

## SourceCodeInfo_Location::_internal_path_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14021 · function

```
int SourceCodeInfo_Location::_internal_path_size() const
```

Возвращает результат path_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14021–14023

```
14022 Возвращает path_.size()
```

<a id="sym-296217"></a>

## SourceCodeInfo_Location::path_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14024 · function

```
int SourceCodeInfo_Location::path_size() const
```

Возвращает результат _internal_path_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14024–14026

```
14025 Возвращает _internal_path_size()
```

<a id="sym-296218"></a>

## SourceCodeInfo_Location::clear_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14027 · function

```
void SourceCodeInfo_Location::clear_path()
```

Передаёт управление path_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14027–14029

```
14028 Вызывает path_.Clear()
```

<a id="sym-296219"></a>

## SourceCodeInfo_Location::_internal_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14030 · function

```
int32_t SourceCodeInfo_Location::_internal_path(int index) const
```

Возвращает результат path_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14030–14032

```
14031 Возвращает path_.Get(index)
```

<a id="sym-296220"></a>

## SourceCodeInfo_Location::path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14033 · function

```
int32_t SourceCodeInfo_Location::path(int index) const
```

Возвращает результат _internal_path с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14033–14036

```
14035 Возвращает _internal_path(index)
```

<a id="sym-296221"></a>

## SourceCodeInfo_Location::set_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14037 · function

```
void SourceCodeInfo_Location::set_path(int index,int32_t value)
```

Передаёт управление path_.Set с аргументами index, value. Сам вызов записан как отдельная инструкция.

AST · строки 14037–14040

```
14038 Вызывает path_.Set(index, value)
```

<a id="sym-296222"></a>

## SourceCodeInfo_Location::_internal_add_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14041 · function

```
void SourceCodeInfo_Location::_internal_add_path(int32_t value)
```

Передаёт управление path_.Add с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14041–14043

```
14042 Вызывает path_.Add(value)
```

<a id="sym-296223"></a>

## SourceCodeInfo_Location::add_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14044 · function

```
void SourceCodeInfo_Location::add_path(int32_t value)
```

Передаёт управление _internal_add_path с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14044–14047

```
14045 Вызывает _internal_add_path(value)
```

<a id="sym-296224"></a>

## SourceCodeInfo_Location::_internal_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14049 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> & SourceCodeInfo_Location::_internal_path() const
```

AST · строки 14049–14051

```
14050 Возвращает path_
```

<a id="sym-296225"></a>

## SourceCodeInfo_Location::path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14053 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> & SourceCodeInfo_Location::path() const
```

Возвращает результат _internal_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14053–14056

```
14055 Возвращает _internal_path()
```

<a id="sym-296226"></a>

## SourceCodeInfo_Location::_internal_mutable_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14058 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> * SourceCodeInfo_Location::_internal_mutable_path()
```

Применяет унарный оператор & к path_ и возвращает результат.

AST · строки 14058–14060

```
14059 Возвращает &path_
```

<a id="sym-296227"></a>

## SourceCodeInfo_Location::mutable_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14062 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> * SourceCodeInfo_Location::mutable_path()
```

Возвращает результат _internal_mutable_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14062–14065

```
14064 Возвращает _internal_mutable_path()
```

<a id="sym-296228"></a>

## SourceCodeInfo_Location::_internal_span_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14068 · function

```
int SourceCodeInfo_Location::_internal_span_size() const
```

Возвращает результат span_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14068–14070

```
14069 Возвращает span_.size()
```

<a id="sym-296229"></a>

## SourceCodeInfo_Location::span_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14071 · function

```
int SourceCodeInfo_Location::span_size() const
```

Возвращает результат _internal_span_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14071–14073

```
14072 Возвращает _internal_span_size()
```

<a id="sym-296230"></a>

## SourceCodeInfo_Location::clear_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14074 · function

```
void SourceCodeInfo_Location::clear_span()
```

Передаёт управление span_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14074–14076

```
14075 Вызывает span_.Clear()
```

<a id="sym-296231"></a>

## SourceCodeInfo_Location::_internal_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14077 · function

```
int32_t SourceCodeInfo_Location::_internal_span(int index) const
```

Возвращает результат span_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14077–14079

```
14078 Возвращает span_.Get(index)
```

<a id="sym-296232"></a>

## SourceCodeInfo_Location::span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14080 · function

```
int32_t SourceCodeInfo_Location::span(int index) const
```

Возвращает результат _internal_span с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14080–14083

```
14082 Возвращает _internal_span(index)
```

<a id="sym-296233"></a>

## SourceCodeInfo_Location::set_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14084 · function

```
void SourceCodeInfo_Location::set_span(int index,int32_t value)
```

Передаёт управление span_.Set с аргументами index, value. Сам вызов записан как отдельная инструкция.

AST · строки 14084–14087

```
14085 Вызывает span_.Set(index, value)
```

<a id="sym-296234"></a>

## SourceCodeInfo_Location::_internal_add_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14088 · function

```
void SourceCodeInfo_Location::_internal_add_span(int32_t value)
```

Передаёт управление span_.Add с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14088–14090

```
14089 Вызывает span_.Add(value)
```

<a id="sym-296235"></a>

## SourceCodeInfo_Location::add_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14091 · function

```
void SourceCodeInfo_Location::add_span(int32_t value)
```

Передаёт управление _internal_add_span с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14091–14094

```
14092 Вызывает _internal_add_span(value)
```

<a id="sym-296236"></a>

## SourceCodeInfo_Location::_internal_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14096 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> & SourceCodeInfo_Location::_internal_span() const
```

AST · строки 14096–14098

```
14097 Возвращает span_
```

<a id="sym-296237"></a>

## SourceCodeInfo_Location::span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14100 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> & SourceCodeInfo_Location::span() const
```

Возвращает результат _internal_span без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14100–14103

```
14102 Возвращает _internal_span()
```

<a id="sym-296238"></a>

## SourceCodeInfo_Location::_internal_mutable_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14105 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> * SourceCodeInfo_Location::_internal_mutable_span()
```

Применяет унарный оператор & к span_ и возвращает результат.

AST · строки 14105–14107

```
14106 Возвращает &span_
```

<a id="sym-296239"></a>

## SourceCodeInfo_Location::mutable_span

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14109 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> * SourceCodeInfo_Location::mutable_span()
```

Возвращает результат _internal_mutable_span без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14109–14112

```
14111 Возвращает _internal_mutable_span()
```

<a id="sym-296240"></a>

## SourceCodeInfo_Location::_internal_has_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14115 · function

```
bool SourceCodeInfo_Location::_internal_has_leading_comments() const
```

AST · строки 14115–14118

```
14116 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
14117 Возвращает value
```

<a id="sym-296241"></a>

## SourceCodeInfo_Location::has_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14119 · function

```
bool SourceCodeInfo_Location::has_leading_comments() const
```

Возвращает результат _internal_has_leading_comments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14119–14121

```
14120 Возвращает _internal_has_leading_comments()
```

<a id="sym-296242"></a>

## SourceCodeInfo_Location::clear_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14122 · function

```
void SourceCodeInfo_Location::clear_leading_comments()
```

AST · строки 14122–14125

```
14123 Вызывает leading_comments_.ClearToEmpty()
14124 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296243"></a>

## SourceCodeInfo_Location::leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14126 · function

```
const std::string & SourceCodeInfo_Location::leading_comments() const
```

Возвращает результат _internal_leading_comments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14126–14129

```
14128 Возвращает _internal_leading_comments()
```

<a id="sym-296244"></a>

## SourceCodeInfo_Location::set_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14132 · function

```
PROTOBUF_ALWAYS_INLINE void SourceCodeInfo_Location::set_leading_comments(ArgT0 && arg0,ArgT...args)
```

AST · строки 14132–14136

```
14133 Обновляет _has_bits_[0] операцией |= с 0x00000001u
14134 Вызывает leading_comments_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-296245"></a>

## SourceCodeInfo_Location::mutable_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14137 · function

```
std::string * SourceCodeInfo_Location::mutable_leading_comments()
```

AST · строки 14137–14141

```
14138 Объявляет — std::string* _s = _internal_mutable_leading_comments();
14140 Возвращает _s
```

<a id="sym-296246"></a>

## SourceCodeInfo_Location::_internal_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14142 · function

```
const std::string & SourceCodeInfo_Location::_internal_leading_comments() const
```

Возвращает результат leading_comments_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14142–14144

```
14143 Возвращает leading_comments_.Get()
```

<a id="sym-296247"></a>

## SourceCodeInfo_Location::_internal_set_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14145 · function

```
void SourceCodeInfo_Location::_internal_set_leading_comments(const std::string & value)
```

AST · строки 14145–14148

```
14146 Обновляет _has_bits_[0] операцией |= с 0x00000001u
14147 Вызывает leading_comments_.Set(value, GetArenaForAllocation())
```

<a id="sym-296248"></a>

## SourceCodeInfo_Location::_internal_mutable_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14149 · function

```
std::string * SourceCodeInfo_Location::_internal_mutable_leading_comments()
```

AST · строки 14149–14152

```
14150 Обновляет _has_bits_[0] операцией |= с 0x00000001u
14151 Возвращает leading_comments_.Mutable(GetArenaForAllocation())
```

<a id="sym-296249"></a>

## SourceCodeInfo_Location::release_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14153 · function

```
std::string * SourceCodeInfo_Location::release_leading_comments()
```

AST · строки 14153–14166

```
14155 Если (!_internal_has_leading_comments())
14156   Возвращает nullptr
14158 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
14159 Объявляет — auto* p = leading_comments_.Release();
14160 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
14161   Если (leading_comments_.IsDefault())
14162     Вызывает leading_comments_.Set("", GetArenaForAllocation())
14165 Возвращает p
```

<a id="sym-296250"></a>

## SourceCodeInfo_Location::set_allocated_leading_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14167 · function

```
void SourceCodeInfo_Location::set_allocated_leading_comments(std::string * leading_comments)
```

AST · строки 14167–14180

```
14168 Если (leading_comments != nullptr)
14169   Обновляет _has_bits_[0] операцией |= с 0x00000001u
14170 Иначе
14171   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
14173 Вызывает leading_comments_.SetAllocated(leading_comments, GetArenaForAllocation())
14174 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
14175   Если (leading_comments_.IsDefault())
14176     Вызывает leading_comments_.Set("", GetArenaForAllocation())
```

<a id="sym-296251"></a>

## SourceCodeInfo_Location::_internal_has_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14183 · function

```
bool SourceCodeInfo_Location::_internal_has_trailing_comments() const
```

AST · строки 14183–14186

```
14184 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
14185 Возвращает value
```

<a id="sym-296252"></a>

## SourceCodeInfo_Location::has_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14187 · function

```
bool SourceCodeInfo_Location::has_trailing_comments() const
```

Возвращает результат _internal_has_trailing_comments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14187–14189

```
14188 Возвращает _internal_has_trailing_comments()
```

<a id="sym-296253"></a>

## SourceCodeInfo_Location::clear_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14190 · function

```
void SourceCodeInfo_Location::clear_trailing_comments()
```

AST · строки 14190–14193

```
14191 Вызывает trailing_comments_.ClearToEmpty()
14192 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-296254"></a>

## SourceCodeInfo_Location::trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14194 · function

```
const std::string & SourceCodeInfo_Location::trailing_comments() const
```

Возвращает результат _internal_trailing_comments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14194–14197

```
14196 Возвращает _internal_trailing_comments()
```

<a id="sym-296255"></a>

## SourceCodeInfo_Location::set_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14200 · function

```
PROTOBUF_ALWAYS_INLINE void SourceCodeInfo_Location::set_trailing_comments(ArgT0 && arg0,ArgT...args)
```

AST · строки 14200–14204

```
14201 Обновляет _has_bits_[0] операцией |= с 0x00000002u
14202 Вызывает trailing_comments_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-296256"></a>

## SourceCodeInfo_Location::mutable_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14205 · function

```
std::string * SourceCodeInfo_Location::mutable_trailing_comments()
```

AST · строки 14205–14209

```
14206 Объявляет — std::string* _s = _internal_mutable_trailing_comments();
14208 Возвращает _s
```

<a id="sym-296257"></a>

## SourceCodeInfo_Location::_internal_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14210 · function

```
const std::string & SourceCodeInfo_Location::_internal_trailing_comments() const
```

Возвращает результат trailing_comments_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14210–14212

```
14211 Возвращает trailing_comments_.Get()
```

<a id="sym-296258"></a>

## SourceCodeInfo_Location::_internal_set_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14213 · function

```
void SourceCodeInfo_Location::_internal_set_trailing_comments(const std::string & value)
```

AST · строки 14213–14216

```
14214 Обновляет _has_bits_[0] операцией |= с 0x00000002u
14215 Вызывает trailing_comments_.Set(value, GetArenaForAllocation())
```

<a id="sym-296259"></a>

## SourceCodeInfo_Location::_internal_mutable_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14217 · function

```
std::string * SourceCodeInfo_Location::_internal_mutable_trailing_comments()
```

AST · строки 14217–14220

```
14218 Обновляет _has_bits_[0] операцией |= с 0x00000002u
14219 Возвращает trailing_comments_.Mutable(GetArenaForAllocation())
```

<a id="sym-296260"></a>

## SourceCodeInfo_Location::release_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14221 · function

```
std::string * SourceCodeInfo_Location::release_trailing_comments()
```

AST · строки 14221–14234

```
14223 Если (!_internal_has_trailing_comments())
14224   Возвращает nullptr
14226 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
14227 Объявляет — auto* p = trailing_comments_.Release();
14228 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
14229   Если (trailing_comments_.IsDefault())
14230     Вызывает trailing_comments_.Set("", GetArenaForAllocation())
14233 Возвращает p
```

<a id="sym-296261"></a>

## SourceCodeInfo_Location::set_allocated_trailing_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14235 · function

```
void SourceCodeInfo_Location::set_allocated_trailing_comments(std::string * trailing_comments)
```

AST · строки 14235–14248

```
14236 Если (trailing_comments != nullptr)
14237   Обновляет _has_bits_[0] операцией |= с 0x00000002u
14238 Иначе
14239   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
14241 Вызывает trailing_comments_.SetAllocated(trailing_comments, GetArenaForAllocation())
14242 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
14243   Если (trailing_comments_.IsDefault())
14244     Вызывает trailing_comments_.Set("", GetArenaForAllocation())
```

<a id="sym-296262"></a>

## SourceCodeInfo_Location::_internal_leading_detached_comments_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14251 · function

```
int SourceCodeInfo_Location::_internal_leading_detached_comments_size() const
```

Возвращает результат leading_detached_comments_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14251–14253

```
14252 Возвращает leading_detached_comments_.size()
```

<a id="sym-296263"></a>

## SourceCodeInfo_Location::leading_detached_comments_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14254 · function

```
int SourceCodeInfo_Location::leading_detached_comments_size() const
```

Возвращает результат _internal_leading_detached_comments_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14254–14256

```
14255 Возвращает _internal_leading_detached_comments_size()
```

<a id="sym-296264"></a>

## SourceCodeInfo_Location::clear_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14257 · function

```
void SourceCodeInfo_Location::clear_leading_detached_comments()
```

Передаёт управление leading_detached_comments_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14257–14259

```
14258 Вызывает leading_detached_comments_.Clear()
```

<a id="sym-296265"></a>

## SourceCodeInfo_Location::add_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14260 · function

```
std::string * SourceCodeInfo_Location::add_leading_detached_comments()
```

AST · строки 14260–14264

```
14261 Объявляет — std::string* _s = _internal_add_leading_detached_comments();
14263 Возвращает _s
```

<a id="sym-296266"></a>

## SourceCodeInfo_Location::_internal_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14265 · function

```
const std::string & SourceCodeInfo_Location::_internal_leading_detached_comments(int index) const
```

Возвращает результат leading_detached_comments_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14265–14267

```
14266 Возвращает leading_detached_comments_.Get(index)
```

<a id="sym-296267"></a>

## SourceCodeInfo_Location::leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14268 · function

```
const std::string & SourceCodeInfo_Location::leading_detached_comments(int index) const
```

Возвращает результат _internal_leading_detached_comments с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14268–14271

```
14270 Возвращает _internal_leading_detached_comments(index)
```

<a id="sym-296268"></a>

## SourceCodeInfo_Location::mutable_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14272 · function

```
std::string * SourceCodeInfo_Location::mutable_leading_detached_comments(int index)
```

Возвращает результат leading_detached_comments_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14272–14275

```
14274 Возвращает leading_detached_comments_.Mutable(index)
```

<a id="sym-296269"></a>

## SourceCodeInfo_Location::set_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14276 · function

```
void SourceCodeInfo_Location::set_leading_detached_comments(int index,const std::string & value)
```

AST · строки 14276–14279

```
14277 Вызывает leading_detached_comments_.Mutable(index)->assign(value)
```

<a id="sym-296270"></a>

## SourceCodeInfo_Location::set_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14280 · function

```
void SourceCodeInfo_Location::set_leading_detached_comments(int index,std::string && value)
```

AST · строки 14280–14283

```
14281 Вызывает leading_detached_comments_.Mutable(index)->assign(std::move(value))
```

<a id="sym-296271"></a>

## SourceCodeInfo_Location::set_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14284 · function

```
void SourceCodeInfo_Location::set_leading_detached_comments(int index,const char * value)
```

AST · строки 14284–14288

```
14285 Вызывает GOOGLE_DCHECK(value != nullptr)
14286 Вызывает leading_detached_comments_.Mutable(index)->assign(value)
```

<a id="sym-296272"></a>

## SourceCodeInfo_Location::set_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14289 · function

```
void SourceCodeInfo_Location::set_leading_detached_comments(int index,const char * value,size_t size)
```

AST · строки 14289–14293

```
14290 Вызывает leading_detached_comments_.Mutable(index)->assign( reinterpret_cast<const char*>(value), size)
```

<a id="sym-296273"></a>

## SourceCodeInfo_Location::_internal_add_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14294 · function

```
std::string * SourceCodeInfo_Location::_internal_add_leading_detached_comments()
```

Возвращает результат leading_detached_comments_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14294–14296

```
14295 Возвращает leading_detached_comments_.Add()
```

<a id="sym-296274"></a>

## SourceCodeInfo_Location::add_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14297 · function

```
void SourceCodeInfo_Location::add_leading_detached_comments(const std::string & value)
```

AST · строки 14297–14300

```
14298 Вызывает leading_detached_comments_.Add()->assign(value)
```

<a id="sym-296275"></a>

## SourceCodeInfo_Location::add_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14301 · function

```
void SourceCodeInfo_Location::add_leading_detached_comments(std::string && value)
```

AST · строки 14301–14304

```
14302 Вызывает leading_detached_comments_.Add(std::move(value))
```

<a id="sym-296276"></a>

## SourceCodeInfo_Location::add_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14305 · function

```
void SourceCodeInfo_Location::add_leading_detached_comments(const char * value)
```

AST · строки 14305–14309

```
14306 Вызывает GOOGLE_DCHECK(value != nullptr)
14307 Вызывает leading_detached_comments_.Add()->assign(value)
```

<a id="sym-296277"></a>

## SourceCodeInfo_Location::add_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14310 · function

```
void SourceCodeInfo_Location::add_leading_detached_comments(const char * value,size_t size)
```

AST · строки 14310–14313

```
14311 Вызывает leading_detached_comments_.Add()->assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-296278"></a>

## SourceCodeInfo_Location::leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14315 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & SourceCodeInfo_Location::leading_detached_comments() const
```

AST · строки 14315–14318

```
14317 Возвращает leading_detached_comments_
```

<a id="sym-296279"></a>

## SourceCodeInfo_Location::mutable_leading_detached_comments

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14320 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * SourceCodeInfo_Location::mutable_leading_detached_comments()
```

Применяет унарный оператор & к leading_detached_comments_ и возвращает результат.

AST · строки 14320–14323

```
14322 Возвращает &leading_detached_comments_
```

<a id="sym-296280"></a>

## SourceCodeInfo::_internal_location_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14330 · function

```
int SourceCodeInfo::_internal_location_size() const
```

Возвращает результат location_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14330–14332

```
14331 Возвращает location_.size()
```

<a id="sym-296281"></a>

## SourceCodeInfo::location_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14333 · function

```
int SourceCodeInfo::location_size() const
```

Возвращает результат _internal_location_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14333–14335

```
14334 Возвращает _internal_location_size()
```

<a id="sym-296282"></a>

## SourceCodeInfo::clear_location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14336 · function

```
void SourceCodeInfo::clear_location()
```

Передаёт управление location_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14336–14338

```
14337 Вызывает location_.Clear()
```

<a id="sym-296283"></a>

## SourceCodeInfo::mutable_location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14339 · function

```
::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location * SourceCodeInfo::mutable_location(int index)
```

Возвращает результат location_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14339–14342

```
14341 Возвращает location_.Mutable(index)
```

<a id="sym-296284"></a>

## SourceCodeInfo::mutable_location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14344 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location> * SourceCodeInfo::mutable_location()
```

Применяет унарный оператор & к location_ и возвращает результат.

AST · строки 14344–14347

```
14346 Возвращает &location_
```

<a id="sym-296285"></a>

## SourceCodeInfo::_internal_location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14348 · function

```
const::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location & SourceCodeInfo::_internal_location(int index) const
```

Возвращает результат location_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14348–14350

```
14349 Возвращает location_.Get(index)
```

<a id="sym-296286"></a>

## SourceCodeInfo::location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14351 · function

```
const::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location & SourceCodeInfo::location(int index) const
```

Возвращает результат _internal_location с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14351–14354

```
14353 Возвращает _internal_location(index)
```

<a id="sym-296287"></a>

## SourceCodeInfo::_internal_add_location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14355 · function

```
::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location * SourceCodeInfo::_internal_add_location()
```

Возвращает результат location_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14355–14357

```
14356 Возвращает location_.Add()
```

<a id="sym-296288"></a>

## SourceCodeInfo::add_location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14358 · function

```
::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location * SourceCodeInfo::add_location()
```

AST · строки 14358–14362

```
14359 Объявляет — ::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location* _add = _internal_add_location();
14361 Возвращает _add
```

<a id="sym-296289"></a>

## SourceCodeInfo::location

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14364 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::SourceCodeInfo_Location> & SourceCodeInfo::location() const
```

AST · строки 14364–14367

```
14366 Возвращает location_
```

<a id="sym-296290"></a>

## GeneratedCodeInfo_Annotation::_internal_path_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14374 · function

```
int GeneratedCodeInfo_Annotation::_internal_path_size() const
```

Возвращает результат path_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14374–14376

```
14375 Возвращает path_.size()
```

<a id="sym-296291"></a>

## GeneratedCodeInfo_Annotation::path_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14377 · function

```
int GeneratedCodeInfo_Annotation::path_size() const
```

Возвращает результат _internal_path_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14377–14379

```
14378 Возвращает _internal_path_size()
```

<a id="sym-296292"></a>

## GeneratedCodeInfo_Annotation::clear_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14380 · function

```
void GeneratedCodeInfo_Annotation::clear_path()
```

Передаёт управление path_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14380–14382

```
14381 Вызывает path_.Clear()
```

<a id="sym-296293"></a>

## GeneratedCodeInfo_Annotation::_internal_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14383 · function

```
int32_t GeneratedCodeInfo_Annotation::_internal_path(int index) const
```

Возвращает результат path_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14383–14385

```
14384 Возвращает path_.Get(index)
```

<a id="sym-296294"></a>

## GeneratedCodeInfo_Annotation::path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14386 · function

```
int32_t GeneratedCodeInfo_Annotation::path(int index) const
```

Возвращает результат _internal_path с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14386–14389

```
14388 Возвращает _internal_path(index)
```

<a id="sym-296295"></a>

## GeneratedCodeInfo_Annotation::set_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14390 · function

```
void GeneratedCodeInfo_Annotation::set_path(int index,int32_t value)
```

Передаёт управление path_.Set с аргументами index, value. Сам вызов записан как отдельная инструкция.

AST · строки 14390–14393

```
14391 Вызывает path_.Set(index, value)
```

<a id="sym-296296"></a>

## GeneratedCodeInfo_Annotation::_internal_add_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14394 · function

```
void GeneratedCodeInfo_Annotation::_internal_add_path(int32_t value)
```

Передаёт управление path_.Add с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14394–14396

```
14395 Вызывает path_.Add(value)
```

<a id="sym-296297"></a>

## GeneratedCodeInfo_Annotation::add_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14397 · function

```
void GeneratedCodeInfo_Annotation::add_path(int32_t value)
```

Передаёт управление _internal_add_path с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14397–14400

```
14398 Вызывает _internal_add_path(value)
```

<a id="sym-296298"></a>

## GeneratedCodeInfo_Annotation::_internal_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14402 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> & GeneratedCodeInfo_Annotation::_internal_path() const
```

AST · строки 14402–14404

```
14403 Возвращает path_
```

<a id="sym-296299"></a>

## GeneratedCodeInfo_Annotation::path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14406 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> & GeneratedCodeInfo_Annotation::path() const
```

Возвращает результат _internal_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14406–14409

```
14408 Возвращает _internal_path()
```

<a id="sym-296300"></a>

## GeneratedCodeInfo_Annotation::_internal_mutable_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14411 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> * GeneratedCodeInfo_Annotation::_internal_mutable_path()
```

Применяет унарный оператор & к path_ и возвращает результат.

AST · строки 14411–14413

```
14412 Возвращает &path_
```

<a id="sym-296301"></a>

## GeneratedCodeInfo_Annotation::mutable_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14415 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int32_t> * GeneratedCodeInfo_Annotation::mutable_path()
```

Возвращает результат _internal_mutable_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14415–14418

```
14417 Возвращает _internal_mutable_path()
```

<a id="sym-296302"></a>

## GeneratedCodeInfo_Annotation::_internal_has_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14421 · function

```
bool GeneratedCodeInfo_Annotation::_internal_has_source_file() const
```

AST · строки 14421–14424

```
14422 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
14423 Возвращает value
```

<a id="sym-296303"></a>

## GeneratedCodeInfo_Annotation::has_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14425 · function

```
bool GeneratedCodeInfo_Annotation::has_source_file() const
```

Возвращает результат _internal_has_source_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14425–14427

```
14426 Возвращает _internal_has_source_file()
```

<a id="sym-296304"></a>

## GeneratedCodeInfo_Annotation::clear_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14428 · function

```
void GeneratedCodeInfo_Annotation::clear_source_file()
```

AST · строки 14428–14431

```
14429 Вызывает source_file_.ClearToEmpty()
14430 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-296305"></a>

## GeneratedCodeInfo_Annotation::source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14432 · function

```
const std::string & GeneratedCodeInfo_Annotation::source_file() const
```

Возвращает результат _internal_source_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14432–14435

```
14434 Возвращает _internal_source_file()
```

<a id="sym-296306"></a>

## GeneratedCodeInfo_Annotation::set_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14438 · function

```
PROTOBUF_ALWAYS_INLINE void GeneratedCodeInfo_Annotation::set_source_file(ArgT0 && arg0,ArgT...args)
```

AST · строки 14438–14442

```
14439 Обновляет _has_bits_[0] операцией |= с 0x00000001u
14440 Вызывает source_file_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-296307"></a>

## GeneratedCodeInfo_Annotation::mutable_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14443 · function

```
std::string * GeneratedCodeInfo_Annotation::mutable_source_file()
```

AST · строки 14443–14447

```
14444 Объявляет — std::string* _s = _internal_mutable_source_file();
14446 Возвращает _s
```

<a id="sym-296308"></a>

## GeneratedCodeInfo_Annotation::_internal_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14448 · function

```
const std::string & GeneratedCodeInfo_Annotation::_internal_source_file() const
```

Возвращает результат source_file_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14448–14450

```
14449 Возвращает source_file_.Get()
```

<a id="sym-296309"></a>

## GeneratedCodeInfo_Annotation::_internal_set_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14451 · function

```
void GeneratedCodeInfo_Annotation::_internal_set_source_file(const std::string & value)
```

AST · строки 14451–14454

```
14452 Обновляет _has_bits_[0] операцией |= с 0x00000001u
14453 Вызывает source_file_.Set(value, GetArenaForAllocation())
```

<a id="sym-296310"></a>

## GeneratedCodeInfo_Annotation::_internal_mutable_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14455 · function

```
std::string * GeneratedCodeInfo_Annotation::_internal_mutable_source_file()
```

AST · строки 14455–14458

```
14456 Обновляет _has_bits_[0] операцией |= с 0x00000001u
14457 Возвращает source_file_.Mutable(GetArenaForAllocation())
```

<a id="sym-296311"></a>

## GeneratedCodeInfo_Annotation::release_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14459 · function

```
std::string * GeneratedCodeInfo_Annotation::release_source_file()
```

AST · строки 14459–14472

```
14461 Если (!_internal_has_source_file())
14462   Возвращает nullptr
14464 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
14465 Объявляет — auto* p = source_file_.Release();
14466 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
14467   Если (source_file_.IsDefault())
14468     Вызывает source_file_.Set("", GetArenaForAllocation())
14471 Возвращает p
```

<a id="sym-296312"></a>

## GeneratedCodeInfo_Annotation::set_allocated_source_file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14473 · function

```
void GeneratedCodeInfo_Annotation::set_allocated_source_file(std::string * source_file)
```

AST · строки 14473–14486

```
14474 Если (source_file != nullptr)
14475   Обновляет _has_bits_[0] операцией |= с 0x00000001u
14476 Иначе
14477   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
14479 Вызывает source_file_.SetAllocated(source_file, GetArenaForAllocation())
14480 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
14481   Если (source_file_.IsDefault())
14482     Вызывает source_file_.Set("", GetArenaForAllocation())
```

<a id="sym-296313"></a>

## GeneratedCodeInfo_Annotation::_internal_has_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14489 · function

```
bool GeneratedCodeInfo_Annotation::_internal_has_begin() const
```

AST · строки 14489–14492

```
14490 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
14491 Возвращает value
```

<a id="sym-296314"></a>

## GeneratedCodeInfo_Annotation::has_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14493 · function

```
bool GeneratedCodeInfo_Annotation::has_begin() const
```

Возвращает результат _internal_has_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14493–14495

```
14494 Возвращает _internal_has_begin()
```

<a id="sym-296315"></a>

## GeneratedCodeInfo_Annotation::clear_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14496 · function

```
void GeneratedCodeInfo_Annotation::clear_begin()
```

AST · строки 14496–14499

```
14497 Записывает в begin_ значение 0
14498 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-296316"></a>

## GeneratedCodeInfo_Annotation::_internal_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14500 · function

```
int32_t GeneratedCodeInfo_Annotation::_internal_begin() const
```

AST · строки 14500–14502

```
14501 Возвращает begin_
```

<a id="sym-296317"></a>

## GeneratedCodeInfo_Annotation::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14503 · function

```
int32_t GeneratedCodeInfo_Annotation::begin() const
```

Возвращает результат _internal_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14503–14506

```
14505 Возвращает _internal_begin()
```

<a id="sym-296318"></a>

## GeneratedCodeInfo_Annotation::_internal_set_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14507 · function

```
void GeneratedCodeInfo_Annotation::_internal_set_begin(int32_t value)
```

AST · строки 14507–14510

```
14508 Обновляет _has_bits_[0] операцией |= с 0x00000002u
14509 Записывает в begin_ значение value
```

<a id="sym-296319"></a>

## GeneratedCodeInfo_Annotation::set_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14511 · function

```
void GeneratedCodeInfo_Annotation::set_begin(int32_t value)
```

Передаёт управление _internal_set_begin с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14511–14514

```
14512 Вызывает _internal_set_begin(value)
```

<a id="sym-296320"></a>

## GeneratedCodeInfo_Annotation::_internal_has_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14517 · function

```
bool GeneratedCodeInfo_Annotation::_internal_has_end() const
```

AST · строки 14517–14520

```
14518 Объявляет — bool value = (_has_bits_[0] & 0x00000004u) != 0;
14519 Возвращает value
```

<a id="sym-296321"></a>

## GeneratedCodeInfo_Annotation::has_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14521 · function

```
bool GeneratedCodeInfo_Annotation::has_end() const
```

Возвращает результат _internal_has_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14521–14523

```
14522 Возвращает _internal_has_end()
```

<a id="sym-296322"></a>

## GeneratedCodeInfo_Annotation::clear_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14524 · function

```
void GeneratedCodeInfo_Annotation::clear_end()
```

AST · строки 14524–14527

```
14525 Записывает в end_ значение 0
14526 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-296323"></a>

## GeneratedCodeInfo_Annotation::_internal_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14528 · function

```
int32_t GeneratedCodeInfo_Annotation::_internal_end() const
```

AST · строки 14528–14530

```
14529 Возвращает end_
```

<a id="sym-296324"></a>

## GeneratedCodeInfo_Annotation::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14531 · function

```
int32_t GeneratedCodeInfo_Annotation::end() const
```

Возвращает результат _internal_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14531–14534

```
14533 Возвращает _internal_end()
```

<a id="sym-296325"></a>

## GeneratedCodeInfo_Annotation::_internal_set_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14535 · function

```
void GeneratedCodeInfo_Annotation::_internal_set_end(int32_t value)
```

AST · строки 14535–14538

```
14536 Обновляет _has_bits_[0] операцией |= с 0x00000004u
14537 Записывает в end_ значение value
```

<a id="sym-296326"></a>

## GeneratedCodeInfo_Annotation::set_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14539 · function

```
void GeneratedCodeInfo_Annotation::set_end(int32_t value)
```

Передаёт управление _internal_set_end с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 14539–14542

```
14540 Вызывает _internal_set_end(value)
```

<a id="sym-296327"></a>

## GeneratedCodeInfo::_internal_annotation_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14549 · function

```
int GeneratedCodeInfo::_internal_annotation_size() const
```

Возвращает результат annotation_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14549–14551

```
14550 Возвращает annotation_.size()
```

<a id="sym-296328"></a>

## GeneratedCodeInfo::annotation_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14552 · function

```
int GeneratedCodeInfo::annotation_size() const
```

Возвращает результат _internal_annotation_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14552–14554

```
14553 Возвращает _internal_annotation_size()
```

<a id="sym-296329"></a>

## GeneratedCodeInfo::clear_annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14555 · function

```
void GeneratedCodeInfo::clear_annotation()
```

Передаёт управление annotation_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14555–14557

```
14556 Вызывает annotation_.Clear()
```

<a id="sym-296330"></a>

## GeneratedCodeInfo::mutable_annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14558 · function

```
::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation * GeneratedCodeInfo::mutable_annotation(int index)
```

Возвращает результат annotation_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14558–14561

```
14560 Возвращает annotation_.Mutable(index)
```

<a id="sym-296331"></a>

## GeneratedCodeInfo::mutable_annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14563 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation> * GeneratedCodeInfo::mutable_annotation()
```

Применяет унарный оператор & к annotation_ и возвращает результат.

AST · строки 14563–14566

```
14565 Возвращает &annotation_
```

<a id="sym-296332"></a>

## GeneratedCodeInfo::_internal_annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14567 · function

```
const::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation & GeneratedCodeInfo::_internal_annotation(int index) const
```

Возвращает результат annotation_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14567–14569

```
14568 Возвращает annotation_.Get(index)
```

<a id="sym-296333"></a>

## GeneratedCodeInfo::annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14570 · function

```
const::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation & GeneratedCodeInfo::annotation(int index) const
```

Возвращает результат _internal_annotation с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14570–14573

```
14572 Возвращает _internal_annotation(index)
```

<a id="sym-296334"></a>

## GeneratedCodeInfo::_internal_add_annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14574 · function

```
::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation * GeneratedCodeInfo::_internal_add_annotation()
```

Возвращает результат annotation_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14574–14576

```
14575 Возвращает annotation_.Add()
```

<a id="sym-296335"></a>

## GeneratedCodeInfo::add_annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14577 · function

```
::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation * GeneratedCodeInfo::add_annotation()
```

AST · строки 14577–14581

```
14578 Объявляет — ::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation* _add = _internal_add_annotation();
14580 Возвращает _add
```

<a id="sym-296336"></a>

## GeneratedCodeInfo::annotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14583 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::GeneratedCodeInfo_Annotation> & GeneratedCodeInfo::annotation() const
```

AST · строки 14583–14586

```
14585 Возвращает annotation_
```

<a id="sym-296337"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14652 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 14652–14654

```
14653 Возвращает ::PROTOBUF_NAMESPACE_ID::FieldDescriptorProto_Type_descriptor()
```

<a id="sym-296338"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14657 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 14657–14659

```
14658 Возвращает ::PROTOBUF_NAMESPACE_ID::FieldDescriptorProto_Label_descriptor()
```

<a id="sym-296339"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14662 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 14662–14664

```
14663 Возвращает ::PROTOBUF_NAMESPACE_ID::FileOptions_OptimizeMode_descriptor()
```

<a id="sym-296340"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14667 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 14667–14669

```
14668 Возвращает ::PROTOBUF_NAMESPACE_ID::FieldOptions_CType_descriptor()
```

<a id="sym-296341"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14672 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 14672–14674

```
14673 Возвращает ::PROTOBUF_NAMESPACE_ID::FieldOptions_JSType_descriptor()
```

<a id="sym-296342"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor.pb.h, строка 14677 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 14677–14679

```
14678 Возвращает ::PROTOBUF_NAMESPACE_ID::MethodOptions_IdempotencyLevel_descriptor()
```

<a id="sym-296343"></a>

## google::protobuf::DescriptorDatabase::DescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 76 · function

```
google::protobuf::DescriptorDatabase::DescriptorDatabase()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-296344"></a>

## google::protobuf::DescriptorDatabase::~DescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 77 · prototype

```
google::protobuf::DescriptorDatabase::~DescriptorDatabase()
```

Реализация для этой записи пока не установлена.

<a id="sym-296345"></a>

## google::protobuf::DescriptorDatabase::FindFileByName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 81 · prototype

```
bool google::protobuf::DescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296346"></a>

## google::protobuf::DescriptorDatabase::FindFileContainingSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 87 · prototype

```
bool google::protobuf::DescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296347"></a>

## google::protobuf::DescriptorDatabase::FindFileContainingExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 94 · prototype

```
bool google::protobuf::DescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296348"></a>

## google::protobuf::DescriptorDatabase::FindAllExtensionNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 108 · function

```
bool google::protobuf::DescriptorDatabase::FindAllExtensionNumbers(const std::string &,std::vector<int> *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–111

```
110 Возвращает false
```

<a id="sym-296349"></a>

## google::protobuf::DescriptorDatabase::FindAllFileNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 122 · function

```
bool google::protobuf::DescriptorDatabase::FindAllFileNames(std::vector<std::string> *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–124

```
123 Возвращает false
```

<a id="sym-296350"></a>

## google::protobuf::DescriptorDatabase::FindAllPackageNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 131 · prototype

```
bool google::protobuf::DescriptorDatabase::FindAllPackageNames(std::vector<std::string> * output)
```

Комментарий исходника

```
Finds the package names and appends them to the output in an
undefined order. This method is best-effort: it's not guaranteed that the
database will find all packages. Returns true if the database supports
searching all package names, otherwise returns false and leaves output
unchanged.
```

<a id="sym-296351"></a>

## google::protobuf::DescriptorDatabase::FindAllMessageNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 138 · prototype

```
bool google::protobuf::DescriptorDatabase::FindAllMessageNames(std::vector<std::string> * output)
```

Комментарий исходника

```
Finds the message names and appends them to the output in an
undefined order. This method is best-effort: it's not guaranteed that the
database will find all messages. Returns true if the database supports
searching all message names, otherwise returns false and leaves output
unchanged.
```

<a id="sym-296352"></a>

## google::protobuf::DescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 141 · prototype

```
google::protobuf::DescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(DescriptorDatabase)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296353"></a>

## google::protobuf::SimpleDescriptorDatabase::SimpleDescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 167 · prototype

```
google::protobuf::SimpleDescriptorDatabase::SimpleDescriptorDatabase()
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается SimpleDescriptorDatabase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-296354"></a>

## google::protobuf::SimpleDescriptorDatabase::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 174 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::Add(const FileDescriptorProto & file)
```

Комментарий исходника

```
Adds the FileDescriptorProto to the database, making a copy.  The object
can be deleted after Add() returns.  Returns false if the file conflicted
with a file already in the database, in which case an error will have
been written to GOOGLE_LOG(ERROR).
```

<a id="sym-296355"></a>

## google::protobuf::SimpleDescriptorDatabase::AddAndOwn

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 177 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::AddAndOwn(const FileDescriptorProto * file)
```

Комментарий исходника

```
Adds the FileDescriptorProto to the database and takes ownership of it.
```

<a id="sym-296356"></a>

## google::protobuf::SimpleDescriptorDatabase::FindFileByName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 180 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-296357"></a>

## google::protobuf::SimpleDescriptorDatabase::FindFileContainingSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 182 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296358"></a>

## google::protobuf::SimpleDescriptorDatabase::FindFileContainingExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 184 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296359"></a>

## google::protobuf::SimpleDescriptorDatabase::FindAllExtensionNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 187 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296360"></a>

## google::protobuf::SimpleDescriptorDatabase::FindAllFileNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 190 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::FindAllFileNames(std::vector<std::string> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296361"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 200 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddFile(const FileDescriptorProto & file,Value value)
```

Комментарий исходника

```
Helpers to recursively add particular descriptors and all their contents
to the index.
```

<a id="sym-296362"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 201 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddSymbol(const std::string & name,Value value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296363"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddNestedExtensions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 202 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddNestedExtensions(const std::string & filename,const DescriptorProto & message_type,Value value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296364"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 204 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::AddExtension(const std::string & filename,const FieldDescriptorProto & field,Value value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296365"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 207 · prototype

```
Value google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindFile(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-296366"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 208 · prototype

```
Value google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindSymbol(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-296367"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 209 · prototype

```
Value google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindExtension(const std::string & containing_type,int field_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-296368"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllExtensionNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 210 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllExtensionNumbers(const std::string & containing_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296369"></a>

## google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllFileNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 212 · prototype

```
void google::protobuf::SimpleDescriptorDatabase::DescriptorIndex::FindAllFileNames(std::vector<std::string> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296370"></a>

## google::protobuf::SimpleDescriptorDatabase::MaybeCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 276 · prototype

```
bool google::protobuf::SimpleDescriptorDatabase::MaybeCopy(const FileDescriptorProto * file,FileDescriptorProto * output)
```

Комментарий исходника

```
If file is non-nullptr, copy it into *output and return true, otherwise
return false.
```

<a id="sym-296371"></a>

## google::protobuf::SimpleDescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 278 · prototype

```
google::protobuf::SimpleDescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(SimpleDescriptorDatabase)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296372"></a>

## google::protobuf::EncodedDescriptorDatabase::EncodedDescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 288 · prototype

```
google::protobuf::EncodedDescriptorDatabase::EncodedDescriptorDatabase()
```

Вхождение вызова · строки 288–288

```
288 В теле другой функции вызывается EncodedDescriptorDatabase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-296373"></a>

## google::protobuf::EncodedDescriptorDatabase::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 297 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::Add(const void * encoded_file_descriptor,int size)
```

Комментарий исходника

```
Adds the FileDescriptorProto to the database.  The descriptor is provided
in encoded form.  The database does not make a copy of the bytes, nor
does it take ownership; it's up to the caller to make sure the bytes
remain valid for the life of the database.  Returns false and logs an error
if the bytes are not a valid FileDescriptorProto or if the file conflicted
with a file already in the database.
```

<a id="sym-296374"></a>

## google::protobuf::EncodedDescriptorDatabase::AddCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 301 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::AddCopy(const void * encoded_file_descriptor,int size)
```

Комментарий исходника

```
Like Add(), but makes a copy of the data, so that the caller does not
need to keep it around.
```

<a id="sym-296375"></a>

## google::protobuf::EncodedDescriptorDatabase::FindNameOfFileContainingSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 304 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindNameOfFileContainingSymbol(const std::string & symbol_name,std::string * output)
```

Комментарий исходника

```
Like FindFileContainingSymbol but returns only the name of the file.
```

<a id="sym-296376"></a>

## google::protobuf::EncodedDescriptorDatabase::FindFileByName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 308 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-296377"></a>

## google::protobuf::EncodedDescriptorDatabase::FindFileContainingSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 310 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296378"></a>

## google::protobuf::EncodedDescriptorDatabase::FindFileContainingExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 312 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296379"></a>

## google::protobuf::EncodedDescriptorDatabase::FindAllExtensionNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 315 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296380"></a>

## google::protobuf::EncodedDescriptorDatabase::FindAllFileNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 317 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::FindAllFileNames(std::vector<std::string> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296381"></a>

## google::protobuf::EncodedDescriptorDatabase::MaybeParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 328 · prototype

```
bool google::protobuf::EncodedDescriptorDatabase::MaybeParse(std::pair<const void *,int> encoded_file,FileDescriptorProto * output)
```

Комментарий исходника

```
If encoded_file.first is non-nullptr, parse the data into *output and
return true, otherwise return false.
```

<a id="sym-296382"></a>

## google::protobuf::EncodedDescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 331 · prototype

```
google::protobuf::EncodedDescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(EncodedDescriptorDatabase)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296383"></a>

## google::protobuf::DescriptorPoolDatabase::DescriptorPoolDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 337 · prototype

```
google::protobuf::DescriptorPoolDatabase::DescriptorPoolDatabase(const DescriptorPool & pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-296384"></a>

## google::protobuf::DescriptorPoolDatabase::FindFileByName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 341 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-296385"></a>

## google::protobuf::DescriptorPoolDatabase::FindFileContainingSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 343 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296386"></a>

## google::protobuf::DescriptorPoolDatabase::FindFileContainingExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 345 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296387"></a>

## google::protobuf::DescriptorPoolDatabase::FindAllExtensionNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 348 · prototype

```
bool google::protobuf::DescriptorPoolDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296388"></a>

## google::protobuf::DescriptorPoolDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 353 · prototype

```
google::protobuf::DescriptorPoolDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(DescriptorPoolDatabase)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296389"></a>

## google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 361 · prototype

```
google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase(DescriptorDatabase * source1,DescriptorDatabase * source2)
```

Комментарий исходника

```
Merge just two databases.  The sources remain property of the caller.
```

<a id="sym-296390"></a>

## google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 366 · prototype

```
google::protobuf::MergedDescriptorDatabase::MergedDescriptorDatabase(const std::vector<DescriptorDatabase * > & sources)
```

Комментарий исходника

```
Merge more than two databases.  The sources remain property of the caller.
The vector may be deleted after the constructor returns but the
DescriptorDatabases need to stick around.
```

<a id="sym-296391"></a>

## google::protobuf::MergedDescriptorDatabase::FindFileByName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 371 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-296392"></a>

## google::protobuf::MergedDescriptorDatabase::FindFileContainingSymbol

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 373 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296393"></a>

## google::protobuf::MergedDescriptorDatabase::FindFileContainingExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 375 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-296394"></a>

## google::protobuf::MergedDescriptorDatabase::FindAllExtensionNumbers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 380 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindAllExtensionNumbers(const std::string & extendee_type,std::vector<int> * output)
```

Комментарий исходника

```
Merges the results of calling all databases. Returns true iff any
of the databases returned true.
```

<a id="sym-296395"></a>

## google::protobuf::MergedDescriptorDatabase::FindAllFileNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 386 · prototype

```
bool google::protobuf::MergedDescriptorDatabase::FindAllFileNames(std::vector<std::string> * output)
```

Комментарий исходника

```
This function is best-effort. Returns true if at least one underlying
DescriptorDatabase returns true.
```

<a id="sym-296396"></a>

## google::protobuf::MergedDescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/descriptor_database.h, строка 390 · prototype

```
google::protobuf::MergedDescriptorDatabase::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MergedDescriptorDatabase)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296397"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 53 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Duration * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-296398"></a>

## Duration::Duration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 62 · function

```
Duration::Duration()
```

AST · строки 62–62

```
62 Инициализирует — : Duration(nullptr)
62 Пустое тело функции.
```

<a id="sym-296399"></a>

## Duration::Duration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 64 · prototype

```
PROTOBUF_CONSTEXPR Duration::Duration(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-296400"></a>

## Duration::Duration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 66 · prototype

```
Duration::Duration(const Duration & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296401"></a>

## Duration::Duration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 67 · function

```
Duration::Duration(Duration && from)
```

AST · строки 67–70

```
68 Инициализирует — : Duration()
69 Записывает в *this значение ::std::move(from)
```

<a id="sym-296402"></a>

## Duration::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 72 · function

```
Duration & Duration::operator =(const Duration & from)
```

Границы Ctags · строки 72–75

```
73 Вызывает CopyFrom(from)
74 Возвращает *this
```

<a id="sym-296403"></a>

## Duration::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 76 · function

```
Duration & Duration::operator =(Duration && from)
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

<a id="sym-296404"></a>

## Duration::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 90 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Duration::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает GetDescriptor()
```

<a id="sym-296405"></a>

## Duration::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 93 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Duration::GetDescriptor()
```

AST · строки 93–95

```
94 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-296406"></a>

## Duration::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 96 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Duration::GetReflection()
```

AST · строки 96–98

```
97 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-296407"></a>

## Duration::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 99 · function

```
const Duration & Duration::default_instance()
```

Границы Ctags · строки 99–101

```
100 Возвращает *internal_default_instance()
```

<a id="sym-296408"></a>

## Duration::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 102 · function

```
const Duration * Duration::internal_default_instance()
```

AST · строки 102–105

```
103 Возвращает reinterpret_cast<const Duration*>( &_Duration_default_instance_)
```

<a id="sym-296409"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 109 · function

```
void swap(Duration & a,Duration & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает a.Swap(&b)
```

<a id="sym-296410"></a>

## Duration::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 112 · function

```
void Duration::Swap(Duration * other)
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

<a id="sym-296411"></a>

## Duration::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 125 · function

```
void Duration::UnsafeArenaSwap(Duration * other)
```

AST · строки 125–129

```
126 Если (other == this)
126   Завершает вызов без значения
127 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
128 Вызывает InternalSwap(other)
```

<a id="sym-296412"></a>

## Duration::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 133 · function

```
Duration * Duration::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 133–135

```
134 Возвращает CreateMaybeMessage<Duration>(arena)
```

<a id="sym-296413"></a>

## Duration::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 137 · prototype

```
void Duration::CopyFrom(const Duration & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 73](symbols-0297.md#sym-296402) · [строка 85](symbols-0297.md#sym-296403)

<a id="sym-296414"></a>

## Duration::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 139 · prototype

```
void Duration::MergeFrom(const Duration & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296415"></a>

## Duration::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 141 · prototype

```
void Duration::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296416"></a>

## Duration::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 143 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Duration::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-296417"></a>

## Duration::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 144 · prototype

```
bool Duration::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296418"></a>

## Duration::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 146 · prototype

```
size_t Duration::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296419"></a>

## Duration::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 147 · prototype

```
const char * Duration::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-296420"></a>

## Duration::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 148 · prototype

```
uint8_t * Duration::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296421"></a>

## Duration::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 150 · function

```
int Duration::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает _cached_size_.Get()
```

<a id="sym-296422"></a>

## Duration::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 153 · prototype

```
void Duration::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-296423"></a>

## Duration::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 154 · prototype

```
void Duration::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-296424"></a>

## Duration::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 155 · prototype

```
void Duration::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296425"></a>

## Duration::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 156 · prototype

```
void Duration::InternalSwap(Duration * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-0297.md#sym-296403) · [строка 128](symbols-0297.md#sym-296411)

<a id="sym-296426"></a>

## Duration::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 160 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Duration::FullMessageName()
```

AST · строки 160–162

```
161 Возвращает "google.protobuf.Duration"
```

<a id="sym-296427"></a>

## Duration::Duration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 164 · prototype

```
Duration::Duration(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-296428"></a>

## Duration::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 169 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Duration::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296429"></a>

## Duration::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 171 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Duration::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296430"></a>

## Duration::clear_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 182 · prototype

```
void Duration::clear_seconds()
```

[Разбор связанной реализации](symbols-0297.md#sym-296440)

Комментарий исходника

```
int64 seconds = 1;
```

<a id="sym-296431"></a>

## Duration::seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 183 · prototype

```
int64_t Duration::seconds() const
```

[Разбор связанной реализации](symbols-0297.md#sym-296442)

<a id="sym-296432"></a>

## Duration::set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 184 · prototype

```
void Duration::set_seconds(int64_t value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296444)

<a id="sym-296433"></a>

## Duration::_internal_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 186 · prototype

```
int64_t Duration::_internal_seconds() const
```

[Разбор связанной реализации](symbols-0297.md#sym-296441)

<a id="sym-296434"></a>

## Duration::_internal_set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 187 · prototype

```
void Duration::_internal_set_seconds(int64_t value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296443)

<a id="sym-296435"></a>

## Duration::clear_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 191 · prototype

```
void Duration::clear_nanos()
```

[Разбор связанной реализации](symbols-0297.md#sym-296445)

Комментарий исходника

```
int32 nanos = 2;
```

<a id="sym-296436"></a>

## Duration::nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 192 · prototype

```
int32_t Duration::nanos() const
```

[Разбор связанной реализации](symbols-0297.md#sym-296447)

<a id="sym-296437"></a>

## Duration::set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 193 · prototype

```
void Duration::set_nanos(int32_t value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296449)

<a id="sym-296438"></a>

## Duration::_internal_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 195 · prototype

```
int32_t Duration::_internal_nanos() const
```

[Разбор связанной реализации](symbols-0297.md#sym-296446)

<a id="sym-296439"></a>

## Duration::_internal_set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 196 · prototype

```
void Duration::_internal_set_nanos(int32_t value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296448)

<a id="sym-296440"></a>

## Duration::clear_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 223 · function

```
void Duration::clear_seconds()
```

AST · строки 223–225

```
224 Записывает в seconds_ значение int64_t{0}
```

<a id="sym-296441"></a>

## Duration::_internal_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 226 · function

```
int64_t Duration::_internal_seconds() const
```

AST · строки 226–228

```
227 Возвращает seconds_
```

<a id="sym-296442"></a>

## Duration::seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 229 · function

```
int64_t Duration::seconds() const
```

Возвращает результат _internal_seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает _internal_seconds()
```

<a id="sym-296443"></a>

## Duration::_internal_set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 233 · function

```
void Duration::_internal_set_seconds(int64_t value)
```

Выполняет присваивание seconds_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в seconds_ значение value
```

<a id="sym-296444"></a>

## Duration::set_seconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 237 · function

```
void Duration::set_seconds(int64_t value)
```

Передаёт управление _internal_set_seconds с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
238 Вызывает _internal_set_seconds(value)
```

<a id="sym-296445"></a>

## Duration::clear_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 243 · function

```
void Duration::clear_nanos()
```

Выполняет присваивание nanos_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–245

```
244 Записывает в nanos_ значение 0
```

<a id="sym-296446"></a>

## Duration::_internal_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 246 · function

```
int32_t Duration::_internal_nanos() const
```

AST · строки 246–248

```
247 Возвращает nanos_
```

<a id="sym-296447"></a>

## Duration::nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 249 · function

```
int32_t Duration::nanos() const
```

Возвращает результат _internal_nanos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает _internal_nanos()
```

<a id="sym-296448"></a>

## Duration::_internal_set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 253 · function

```
void Duration::_internal_set_nanos(int32_t value)
```

Выполняет присваивание nanos_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в nanos_ значение value
```

<a id="sym-296449"></a>

## Duration::set_nanos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/duration.pb.h, строка 257 · function

```
void Duration::set_nanos(int32_t value)
```

Передаёт управление _internal_set_nanos с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
258 Вызывает _internal_set_nanos(value)
```

<a id="sym-296450"></a>

## google::protobuf::DynamicMessageFactory::DynamicMessageFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 88 · prototype

```
google::protobuf::DynamicMessageFactory::DynamicMessageFactory()
```

Комментарий исходника

```
Construct a DynamicMessageFactory that will search for extensions in
the DescriptorPool in which the extendee is defined.
```

<a id="sym-296451"></a>

## google::protobuf::DynamicMessageFactory::DynamicMessageFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 97 · prototype

```
google::protobuf::DynamicMessageFactory::DynamicMessageFactory(const DescriptorPool * pool)
```

Комментарий исходника

```
Construct a DynamicMessageFactory that will search for extensions in
the given DescriptorPool.

DEPRECATED:  Use CodedInputStream::SetExtensionRegistry() to tell the
parser to look for extensions in an alternate pool.  However, note that
this is almost never what you want to do.  Almost all users should use
the zero-arg constructor.
```

<a id="sym-296452"></a>

## google::protobuf::DynamicMessageFactory::SetDelegateToGeneratedFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 107 · function

```
void google::protobuf::DynamicMessageFactory::SetDelegateToGeneratedFactory(bool enable)
```

Выполняет присваивание delegate_to_generated_factory_ из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–109

```
108 Записывает в delegate_to_generated_factory_ значение enable
```

<a id="sym-296453"></a>

## google::protobuf::DynamicMessageFactory::GetPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 128 · prototype

```
const Message * google::protobuf::DynamicMessageFactory::GetPrototype(const Descriptor * type)
```

Комментарий исходника

```
Given a Descriptor, constructs the default (prototype) Message of that
type.  You can then call that message's New() method to construct a
mutable message of that type.

Calling this method twice with the same Descriptor returns the same
object.  The returned object remains property of the factory and will
be destroyed when the factory is destroyed.  Also, any objects created
by calling the prototype's New() method share some data with the
prototype, so these must be destroyed before the DynamicMessageFactory
is destroyed.

The given descriptor must outlive the returned message, and hence must
outlive the DynamicMessageFactory.

The method is thread-safe.
```

<a id="sym-296454"></a>

## google::protobuf::DynamicMessageFactory::GetPrototypeNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 139 · prototype

```
const Message * google::protobuf::DynamicMessageFactory::GetPrototypeNoLock(const Descriptor * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-296455"></a>

## google::protobuf::DynamicMessageFactory::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 141 · prototype

```
google::protobuf::DynamicMessageFactory::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(DynamicMessageFactory)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296456"></a>

## google::protobuf::DynamicMapSorter::Sort

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 147 · function

```
std::vector<const Message * > google::protobuf::DynamicMapSorter::Sort(const Message & message,int map_size,const Reflection * reflection,const FieldDescriptor * field)
```

AST · строки 147–170

```
150 Объявляет — std::vector<const Message*> result;
151 Вызывает result.reserve(map_size)
152 Объявляет — RepeatedFieldRef<Message> map_field = reflection->GetRepeatedFieldRef<Message>(message, field);
154 Цикл — for (auto it = map_field.begin(); it != map_field.end(); ++it)
155   Вызывает result.push_back(&*it)
157 Объявляет — MapEntryMessageComparator comparator(field->message_type());
158 Вызывает std::stable_sort(result.begin(), result.end(), comparator)
160 Ветка препроцессора — #ifndef NDEBUG
161   Цикл — for (size_t j = 1; j < static_cast<size_t>(map_size); j++)
162     Если (!comparator(result[j - 1], result[j]))
163       Операция — GOOGLE_LOG(ERROR) << (comparator(result[j], result[j - 1]) ? "internal error in map key sorting" : "map keys are not unique")
169 Возвращает result
```

<a id="sym-296457"></a>

## google::protobuf::DynamicMapSorter::MapEntryMessageComparator::MapEntryMessageComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 175 · function

```
google::protobuf::DynamicMapSorter::MapEntryMessageComparator::MapEntryMessageComparator(const Descriptor * descriptor)
```

AST · строки 175–176

```
176 Инициализирует — : field_(descriptor->field(0))
176 Пустое тело функции.
```

<a id="sym-296458"></a>

## google::protobuf::DynamicMapSorter::MapEntryMessageComparator::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/dynamic_message.h, строка 178 · function

```
bool google::protobuf::DynamicMapSorter::MapEntryMessageComparator::operator ()(const Message * a,const Message * b)
```

AST · строки 178–215

```
179 Объявляет — const Reflection* reflection = a->GetReflection();
180 Выбор ветви — switch (field_->cpp_type())
181   Ветка FieldDescriptor::CPPTYPE_BOOL
182     Объявляет — bool first = reflection->GetBool(*a, field_);
183     Объявляет — bool second = reflection->GetBool(*b, field_);
184     Возвращает first < second
186   Ветка FieldDescriptor::CPPTYPE_INT32
187     Объявляет — int32_t first = reflection->GetInt32(*a, field_);
188     Объявляет — int32_t second = reflection->GetInt32(*b, field_);
189     Возвращает first < second
191   Ветка FieldDescriptor::CPPTYPE_INT64
192     Объявляет — int64_t first = reflection->GetInt64(*a, field_);
193     Объявляет — int64_t second = reflection->GetInt64(*b, field_);
194     Возвращает first < second
196   Ветка FieldDescriptor::CPPTYPE_UINT32
197     Объявляет — uint32_t first = reflection->GetUInt32(*a, field_);
198     Объявляет — uint32_t second = reflection->GetUInt32(*b, field_);
199     Возвращает first < second
201   Ветка FieldDescriptor::CPPTYPE_UINT64
202     Объявляет — uint64_t first = reflection->GetUInt64(*a, field_);
203     Объявляет — uint64_t second = reflection->GetUInt64(*b, field_);
204     Возвращает first < second
206   Ветка FieldDescriptor::CPPTYPE_STRING
207     Объявляет — std::string first = reflection->GetString(*a, field_);
208     Объявляет — std::string second = reflection->GetString(*b, field_);
209     Возвращает first < second
211   Ветка default
212     Операция — GOOGLE_LOG(DFATAL) << "Invalid key for map field."
213     Возвращает true
```

<a id="sym-296459"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 54 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Empty * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-296460"></a>

## Empty::Empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 63 · function

```
Empty::Empty()
```

AST · строки 63–63

```
63 Инициализирует — : Empty(nullptr)
63 Пустое тело функции.
```

<a id="sym-296461"></a>

## Empty::Empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 64 · prototype

```
PROTOBUF_CONSTEXPR Empty::Empty(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-296462"></a>

## Empty::Empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 66 · prototype

```
Empty::Empty(const Empty & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296463"></a>

## Empty::Empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 67 · function

```
Empty::Empty(Empty && from)
```

AST · строки 67–70

```
68 Инициализирует — : Empty()
69 Записывает в *this значение ::std::move(from)
```

<a id="sym-296464"></a>

## Empty::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 72 · function

```
Empty & Empty::operator =(const Empty & from)
```

Границы Ctags · строки 72–75

```
73 Вызывает CopyFrom(from)
74 Возвращает *this
```

<a id="sym-296465"></a>

## Empty::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 76 · function

```
Empty & Empty::operator =(Empty && from)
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

<a id="sym-296466"></a>

## Empty::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 90 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Empty::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает GetDescriptor()
```

<a id="sym-296467"></a>

## Empty::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 93 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Empty::GetDescriptor()
```

AST · строки 93–95

```
94 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-296468"></a>

## Empty::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 96 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Empty::GetReflection()
```

AST · строки 96–98

```
97 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-296469"></a>

## Empty::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 99 · function

```
const Empty & Empty::default_instance()
```

Границы Ctags · строки 99–101

```
100 Возвращает *internal_default_instance()
```

<a id="sym-296470"></a>

## Empty::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 102 · function

```
const Empty * Empty::internal_default_instance()
```

AST · строки 102–105

```
103 Возвращает reinterpret_cast<const Empty*>( &_Empty_default_instance_)
```

<a id="sym-296471"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 109 · function

```
void swap(Empty & a,Empty & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает a.Swap(&b)
```

<a id="sym-296472"></a>

## Empty::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 112 · function

```
void Empty::Swap(Empty * other)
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

<a id="sym-296473"></a>

## Empty::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 125 · function

```
void Empty::UnsafeArenaSwap(Empty * other)
```

AST · строки 125–129

```
126 Если (other == this)
126   Завершает вызов без значения
127 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
128 Вызывает InternalSwap(other)
```

<a id="sym-296474"></a>

## Empty::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 133 · function

```
Empty * Empty::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 133–135

```
134 Возвращает CreateMaybeMessage<Empty>(arena)
```

<a id="sym-296475"></a>

## Empty::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 137 · function

```
void Empty::CopyFrom(const Empty & from)
```

AST · строки 137–139

```
138 Вызывает ::PROTOBUF_NAMESPACE_ID::internal::ZeroFieldsBase::CopyImpl(this, from)
```

<a id="sym-296476"></a>

## Empty::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 141 · function

```
void Empty::MergeFrom(const Empty & from)
```

AST · строки 141–143

```
142 Вызывает ::PROTOBUF_NAMESPACE_ID::internal::ZeroFieldsBase::MergeImpl(this, from)
```

<a id="sym-296477"></a>

## Empty::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 148 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Empty::FullMessageName()
```

AST · строки 148–150

```
149 Возвращает "google.protobuf.Empty"
```

<a id="sym-296478"></a>

## Empty::Empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 152 · prototype

```
Empty::Empty(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-296479"></a>

## Empty::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 157 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Empty::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296480"></a>

## Empty::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/empty.pb.h, строка 159 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Empty::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296481"></a>

## google::protobuf::internal::ExplicitlyConstructed::DefaultConstruct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/explicitly_constructed.h, строка 65 · function

```
void google::protobuf::internal::ExplicitlyConstructed::DefaultConstruct()
```

AST · строки 65–65

```
65 Операция — new (&union_) T()
```

<a id="sym-296482"></a>

## google::protobuf::internal::ExplicitlyConstructed::Construct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/explicitly_constructed.h, строка 68 · function

```
void google::protobuf::internal::ExplicitlyConstructed::Construct(Args &&...args)
```

AST · строки 68–70

```
69 Операция — new (&union_) T(std::forward<Args>(args)...)
```

<a id="sym-296483"></a>

## google::protobuf::internal::ExplicitlyConstructed::Destruct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/explicitly_constructed.h, строка 72 · function

```
void google::protobuf::internal::ExplicitlyConstructed::Destruct()
```

AST · строки 72–72

```
72 Вызывает get_mutable()->~T()
```

<a id="sym-296484"></a>

## google::protobuf::internal::ExplicitlyConstructed::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/explicitly_constructed.h, строка 74 · function

```
const T & google::protobuf::internal::ExplicitlyConstructed::get() const
```

Границы Ctags · строки 74–74

```
74 Возвращает reinterpret_cast<const T&>(union_)
```

<a id="sym-296485"></a>

## google::protobuf::internal::ExplicitlyConstructed::get_mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/explicitly_constructed.h, строка 75 · function

```
T * google::protobuf::internal::ExplicitlyConstructed::get_mutable()
```

AST · строки 75–75

```
75 Возвращает reinterpret_cast<T*>(&union_)
```

<a id="sym-296486"></a>

## google::protobuf::internal::ExtensionInfo::ExtensionInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 106 · function

```
google::protobuf::internal::ExtensionInfo::ExtensionInfo()
```

AST · строки 106–106

```
106 Инициализирует — : enum_validity_check()
106 Пустое тело функции.
```

<a id="sym-296487"></a>

## google::protobuf::internal::ExtensionInfo::ExtensionInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 107 · function

```
google::protobuf::internal::ExtensionInfo::ExtensionInfo(const MessageLite * extendee,int param_number,FieldType type_param,bool isrepeated,bool ispacked,LazyEagerVerifyFnType verify_func)
```

AST · строки 107–116

```
110 Инициализирует — : message(extendee), number(param_number), type(type_param), is_repeated(isrepeated), is_packed(ispacked), enum_validity_check(), lazy_eager_verify_func(verify_func)
116 Пустое тело функции.
```

<a id="sym-296488"></a>

## google::protobuf::internal::ExtensionFinder::~ExtensionFinder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 154 · prototype

```
google::protobuf::internal::ExtensionFinder::~ExtensionFinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-296489"></a>

## google::protobuf::internal::ExtensionFinder::Find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 157 · prototype

```
bool google::protobuf::internal::ExtensionFinder::Find(int number,ExtensionInfo * output)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296490"></a>

## google::protobuf::internal::GeneratedExtensionFinder::GeneratedExtensionFinder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 164 · function

```
google::protobuf::internal::GeneratedExtensionFinder::GeneratedExtensionFinder(const MessageLite * extendee)
```

AST · строки 164–165

```
165 Инициализирует — : extendee_(extendee)
165 Пустое тело функции.
```

<a id="sym-296491"></a>

## google::protobuf::internal::GeneratedExtensionFinder::~GeneratedExtensionFinder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 166 · function

```
google::protobuf::internal::GeneratedExtensionFinder::~GeneratedExtensionFinder()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-296492"></a>

## google::protobuf::internal::GeneratedExtensionFinder::Find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 169 · prototype

```
bool google::protobuf::internal::GeneratedExtensionFinder::Find(int number,ExtensionInfo * output)
```

Комментарий исходника

```
Returns true and fills in *output if found, otherwise returns false.
```

<a id="sym-296493"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 191 · prototype

```
google::protobuf::internal::ExtensionSet::ExtensionSet()
```

[Разбор связанной реализации](symbols-0297.md#sym-296682)

<a id="sym-296494"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 192 · prototype

```
google::protobuf::internal::ExtensionSet::ExtensionSet(Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-296495"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 193 · function

```
google::protobuf::internal::ExtensionSet::ExtensionSet(ArenaInitialized,Arena * arena)
```

AST · строки 193–193

```
193 Инициализирует — : ExtensionSet(arena)
193 Пустое тело функции.
```

<a id="sym-296496"></a>

## google::protobuf::internal::ExtensionSet::~ExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 194 · prototype

```
google::protobuf::internal::ExtensionSet::~ExtensionSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-296497"></a>

## google::protobuf::internal::ExtensionSet::RegisterExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 201 · prototype

```
void google::protobuf::internal::ExtensionSet::RegisterExtension(const MessageLite * extendee,int number,FieldType type,bool is_repeated,bool is_packed,LazyEagerVerifyFnType verify_func)
```

Комментарий исходника

```
These are called at startup by protocol-compiler-generated code to
register known extensions.  The registrations are used by ParseField()
to look up extensions for parsed field numbers.  Note that dynamic parsing
does not use ParseField(); only protocol-compiler-generated parsing
methods do.
```

<a id="sym-296498"></a>

## google::protobuf::internal::ExtensionSet::RegisterEnumExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 205 · prototype

```
void google::protobuf::internal::ExtensionSet::RegisterEnumExtension(const MessageLite * extendee,int number,FieldType type,bool is_repeated,bool is_packed,EnumValidityFunc * is_valid)
```

Реализация для этой записи пока не установлена.

<a id="sym-296499"></a>

## google::protobuf::internal::ExtensionSet::RegisterMessageExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 208 · prototype

```
void google::protobuf::internal::ExtensionSet::RegisterMessageExtension(const MessageLite * extendee,int number,FieldType type,bool is_repeated,bool is_packed,const MessageLite * prototype,LazyEagerVerifyFnType verify_func)
```

Реализация для этой записи пока не установлена.

<a id="sym-296500"></a>

## google::protobuf::internal::ExtensionSet::AppendToList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 218 · prototype

```
void google::protobuf::internal::ExtensionSet::AppendToList(const Descriptor * extendee,const DescriptorPool * pool,std::vector<const FieldDescriptor * > * output) const
```

Комментарий исходника

```
Add all fields which are currently present to the given vector.  This
is useful to implement Reflection::ListFields().
```

<a id="sym-296501"></a>

## google::protobuf::internal::ExtensionSet::Has

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 251 · prototype

```
bool google::protobuf::internal::ExtensionSet::Has(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296502"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 252 · prototype

```
int google::protobuf::internal::ExtensionSet::ExtensionSize(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296503"></a>

## google::protobuf::internal::ExtensionSet::NumExtensions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 253 · prototype

```
int google::protobuf::internal::ExtensionSet::NumExtensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296504"></a>

## google::protobuf::internal::ExtensionSet::ExtensionType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 254 · prototype

```
FieldType google::protobuf::internal::ExtensionSet::ExtensionType(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296505"></a>

## google::protobuf::internal::ExtensionSet::ClearExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 255 · prototype

```
void google::protobuf::internal::ExtensionSet::ClearExtension(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-296506"></a>

## google::protobuf::internal::ExtensionSet::GetInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 259 · prototype

```
int32_t google::protobuf::internal::ExtensionSet::GetInt32(int number,int32_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296507"></a>

## google::protobuf::internal::ExtensionSet::GetInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 260 · prototype

```
int64_t google::protobuf::internal::ExtensionSet::GetInt64(int number,int64_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296508"></a>

## google::protobuf::internal::ExtensionSet::GetUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 261 · prototype

```
uint32_t google::protobuf::internal::ExtensionSet::GetUInt32(int number,uint32_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296509"></a>

## google::protobuf::internal::ExtensionSet::GetUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 262 · prototype

```
uint64_t google::protobuf::internal::ExtensionSet::GetUInt64(int number,uint64_t default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296510"></a>

## google::protobuf::internal::ExtensionSet::GetFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 263 · prototype

```
float google::protobuf::internal::ExtensionSet::GetFloat(int number,float default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296511"></a>

## google::protobuf::internal::ExtensionSet::GetDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 264 · prototype

```
double google::protobuf::internal::ExtensionSet::GetDouble(int number,double default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296512"></a>

## google::protobuf::internal::ExtensionSet::GetBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 265 · prototype

```
bool google::protobuf::internal::ExtensionSet::GetBool(int number,bool default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296513"></a>

## google::protobuf::internal::ExtensionSet::GetEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 266 · prototype

```
int google::protobuf::internal::ExtensionSet::GetEnum(int number,int default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296514"></a>

## google::protobuf::internal::ExtensionSet::GetString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 267 · prototype

```
const std::string & google::protobuf::internal::ExtensionSet::GetString(int number,const std::string & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296515"></a>

## google::protobuf::internal::ExtensionSet::GetMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 269 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::GetMessage(int number,const MessageLite & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296516"></a>

## google::protobuf::internal::ExtensionSet::GetMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 271 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::GetMessage(int number,const Descriptor * message_type,MessageFactory * factory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296517"></a>

## google::protobuf::internal::ExtensionSet::SetInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 278 · prototype

```
void google::protobuf::internal::ExtensionSet::SetInt32(int number,FieldType type,int32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296518"></a>

## google::protobuf::internal::ExtensionSet::SetInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 279 · prototype

```
void google::protobuf::internal::ExtensionSet::SetInt64(int number,FieldType type,int64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296519"></a>

## google::protobuf::internal::ExtensionSet::SetUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 280 · prototype

```
void google::protobuf::internal::ExtensionSet::SetUInt32(int number,FieldType type,uint32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296520"></a>

## google::protobuf::internal::ExtensionSet::SetUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 281 · prototype

```
void google::protobuf::internal::ExtensionSet::SetUInt64(int number,FieldType type,uint64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296521"></a>

## google::protobuf::internal::ExtensionSet::SetFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 282 · prototype

```
void google::protobuf::internal::ExtensionSet::SetFloat(int number,FieldType type,float value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296522"></a>

## google::protobuf::internal::ExtensionSet::SetDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 283 · prototype

```
void google::protobuf::internal::ExtensionSet::SetDouble(int number,FieldType type,double value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296523"></a>

## google::protobuf::internal::ExtensionSet::SetBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 284 · prototype

```
void google::protobuf::internal::ExtensionSet::SetBool(int number,FieldType type,bool value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296524"></a>

## google::protobuf::internal::ExtensionSet::SetEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 285 · prototype

```
void google::protobuf::internal::ExtensionSet::SetEnum(int number,FieldType type,int value,desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 156](symbols-0297.md#sym-296757)

<a id="sym-296525"></a>

## google::protobuf::internal::ExtensionSet::SetString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 286 · prototype

```
void google::protobuf::internal::ExtensionSet::SetString(int number,FieldType type,std::string value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296526"></a>

## google::protobuf::internal::ExtensionSet::MutableString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 287 · prototype

```
std::string * google::protobuf::internal::ExtensionSet::MutableString(int number,FieldType type,desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 879](symbols-0297.md#sym-296683)

<a id="sym-296527"></a>

## google::protobuf::internal::ExtensionSet::MutableMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 288 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::MutableMessage(int number,FieldType type,const MessageLite & prototype,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296528"></a>

## google::protobuf::internal::ExtensionSet::MutableMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 290 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::MutableMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-296529"></a>

## google::protobuf::internal::ExtensionSet::SetAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 295 · prototype

```
void google::protobuf::internal::ExtensionSet::SetAllocatedMessage(int number,FieldType type,const FieldDescriptor * descriptor,MessageLite * message)
```

Комментарий исходника

```
Adds the given message to the ExtensionSet, taking ownership of the
message object. Existing message with the same number will be deleted.
If "message" is nullptr, this is equivalent to "ClearExtension(number)".
```

<a id="sym-296530"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaSetAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 298 · prototype

```
void google::protobuf::internal::ExtensionSet::UnsafeArenaSetAllocatedMessage(int number,FieldType type,const FieldDescriptor * descriptor,MessageLite * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-296531"></a>

## google::protobuf::internal::ExtensionSet::ReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 301 · prototype

```
PROTOBUF_NODISCARD MessageLite * google::protobuf::internal::ExtensionSet::ReleaseMessage(int number,const MessageLite & prototype)
```

Реализация для этой записи пока не установлена.

<a id="sym-296532"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 303 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage(int number,const MessageLite & prototype)
```

Реализация для этой записи пока не установлена.

<a id="sym-296533"></a>

## google::protobuf::internal::ExtensionSet::ReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 306 · prototype

```
PROTOBUF_NODISCARD MessageLite * google::protobuf::internal::ExtensionSet::ReleaseMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-296534"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 308 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-296535"></a>

## google::protobuf::internal::ExtensionSet::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 311 · function

```
Arena * google::protobuf::internal::ExtensionSet::GetArena() const
```

AST · строки 311–311

```
311 Возвращает arena_
```

<a id="sym-296536"></a>

## google::protobuf::internal::ExtensionSet::GetRawRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 318 · prototype

```
const void * google::protobuf::internal::ExtensionSet::GetRawRepeatedField(int number,const void * default_value) const
```

Комментарий исходника

```
Fetches a RepeatedField extension by number; returns |default_value|
if no such extension exists. User should not touch this directly; it is
used by the GetRepeatedExtension() method.
```

<a id="sym-296537"></a>

## google::protobuf::internal::ExtensionSet::MutableRawRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 322 · prototype

```
void * google::protobuf::internal::ExtensionSet::MutableRawRepeatedField(int number,FieldType field_type,bool packed,const FieldDescriptor * desc)
```

Комментарий исходника

```
Fetches a mutable version of a RepeatedField extension by number,
instantiating one if none exists. Similar to above, user should not use
this directly; it underlies MutableRepeatedExtension().
```

<a id="sym-296538"></a>

## google::protobuf::internal::ExtensionSet::MutableRawRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 329 · prototype

```
void * google::protobuf::internal::ExtensionSet::MutableRawRepeatedField(int number)
```

Комментарий исходника

```
This is an overload of MutableRawRepeatedField to maintain compatibility
with old code using a previous API. This version of
MutableRawRepeatedField() will GOOGLE_CHECK-fail on a missing extension.
(E.g.: borg/clients/internal/proto1/proto2_reflection.cc.)
```

<a id="sym-296539"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 331 · prototype

```
int32_t google::protobuf::internal::ExtensionSet::GetRepeatedInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296540"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 332 · prototype

```
int64_t google::protobuf::internal::ExtensionSet::GetRepeatedInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296541"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 333 · prototype

```
uint32_t google::protobuf::internal::ExtensionSet::GetRepeatedUInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296542"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 334 · prototype

```
uint64_t google::protobuf::internal::ExtensionSet::GetRepeatedUInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296543"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 335 · prototype

```
float google::protobuf::internal::ExtensionSet::GetRepeatedFloat(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296544"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 336 · prototype

```
double google::protobuf::internal::ExtensionSet::GetRepeatedDouble(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296545"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 337 · prototype

```
bool google::protobuf::internal::ExtensionSet::GetRepeatedBool(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296546"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 338 · prototype

```
int google::protobuf::internal::ExtensionSet::GetRepeatedEnum(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296547"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 339 · prototype

```
const std::string & google::protobuf::internal::ExtensionSet::GetRepeatedString(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296548"></a>

## google::protobuf::internal::ExtensionSet::GetRepeatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 340 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::GetRepeatedMessage(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296549"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 342 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedInt32(int number,int index,int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296550"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 343 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedInt64(int number,int index,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296551"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 344 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedUInt32(int number,int index,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296552"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 345 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedUInt64(int number,int index,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296553"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 346 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedFloat(int number,int index,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296554"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 347 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedDouble(int number,int index,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296555"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 348 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedBool(int number,int index,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296556"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 349 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedEnum(int number,int index,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296557"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 350 · prototype

```
void google::protobuf::internal::ExtensionSet::SetRepeatedString(int number,int index,std::string value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296684)

<a id="sym-296558"></a>

## google::protobuf::internal::ExtensionSet::MutableRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 351 · prototype

```
std::string * google::protobuf::internal::ExtensionSet::MutableRepeatedString(int number,int index)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 883](symbols-0297.md#sym-296684)

<a id="sym-296559"></a>

## google::protobuf::internal::ExtensionSet::MutableRepeatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 352 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::MutableRepeatedMessage(int number,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-296560"></a>

## google::protobuf::internal::ExtensionSet::AddInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 355 · prototype

```
void google::protobuf::internal::ExtensionSet::AddInt32(int number,FieldType type,bool packed,int32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296561"></a>

## google::protobuf::internal::ExtensionSet::AddInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 356 · prototype

```
void google::protobuf::internal::ExtensionSet::AddInt64(int number,FieldType type,bool packed,int64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296562"></a>

## google::protobuf::internal::ExtensionSet::AddUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 357 · prototype

```
void google::protobuf::internal::ExtensionSet::AddUInt32(int number,FieldType type,bool packed,uint32_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296563"></a>

## google::protobuf::internal::ExtensionSet::AddUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 358 · prototype

```
void google::protobuf::internal::ExtensionSet::AddUInt64(int number,FieldType type,bool packed,uint64_t value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296564"></a>

## google::protobuf::internal::ExtensionSet::AddFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 359 · prototype

```
void google::protobuf::internal::ExtensionSet::AddFloat(int number,FieldType type,bool packed,float value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296565"></a>

## google::protobuf::internal::ExtensionSet::AddDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 360 · prototype

```
void google::protobuf::internal::ExtensionSet::AddDouble(int number,FieldType type,bool packed,double value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296566"></a>

## google::protobuf::internal::ExtensionSet::AddBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 361 · prototype

```
void google::protobuf::internal::ExtensionSet::AddBool(int number,FieldType type,bool packed,bool value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296567"></a>

## google::protobuf::internal::ExtensionSet::AddEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 362 · prototype

```
void google::protobuf::internal::ExtensionSet::AddEnum(int number,FieldType type,bool packed,int value,desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 153](symbols-0297.md#sym-296757)

<a id="sym-296568"></a>

## google::protobuf::internal::ExtensionSet::AddString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 363 · prototype

```
void google::protobuf::internal::ExtensionSet::AddString(int number,FieldType type,std::string value,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296569"></a>

## google::protobuf::internal::ExtensionSet::AddString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 364 · prototype

```
std::string * google::protobuf::internal::ExtensionSet::AddString(int number,FieldType type,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296570"></a>

## google::protobuf::internal::ExtensionSet::AddMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 365 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::AddMessage(int number,FieldType type,const MessageLite & prototype,desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-296571"></a>

## google::protobuf::internal::ExtensionSet::AddMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 367 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::AddMessage(const FieldDescriptor * descriptor,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-296572"></a>

## google::protobuf::internal::ExtensionSet::AddAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 369 · prototype

```
void google::protobuf::internal::ExtensionSet::AddAllocatedMessage(const FieldDescriptor * descriptor,MessageLite * new_entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-296573"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaAddAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 371 · prototype

```
void google::protobuf::internal::ExtensionSet::UnsafeArenaAddAllocatedMessage(const FieldDescriptor * descriptor,MessageLite * new_entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-296574"></a>

## google::protobuf::internal::ExtensionSet::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 375 · prototype

```
void google::protobuf::internal::ExtensionSet::RemoveLast(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-296575"></a>

## google::protobuf::internal::ExtensionSet::ReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 376 · prototype

```
PROTOBUF_NODISCARD MessageLite * google::protobuf::internal::ExtensionSet::ReleaseLast(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-296576"></a>

## google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 377 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::UnsafeArenaReleaseLast(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-296577"></a>

## google::protobuf::internal::ExtensionSet::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 378 · prototype

```
void google::protobuf::internal::ExtensionSet::SwapElements(int number,int index1,int index2)
```

Реализация для этой записи пока не установлена.

<a id="sym-296578"></a>

## google::protobuf::internal::ExtensionSet::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 386 · prototype

```
void google::protobuf::internal::ExtensionSet::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-296579"></a>

## google::protobuf::internal::ExtensionSet::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 387 · prototype

```
void google::protobuf::internal::ExtensionSet::MergeFrom(const MessageLite * extendee,const ExtensionSet & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-296580"></a>

## google::protobuf::internal::ExtensionSet::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 388 · prototype

```
void google::protobuf::internal::ExtensionSet::Swap(const MessageLite * extendee,ExtensionSet * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-296581"></a>

## google::protobuf::internal::ExtensionSet::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 389 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalSwap(ExtensionSet * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-296582"></a>

## google::protobuf::internal::ExtensionSet::SwapExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 390 · prototype

```
void google::protobuf::internal::ExtensionSet::SwapExtension(const MessageLite * extendee,ExtensionSet * other,int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-296583"></a>

## google::protobuf::internal::ExtensionSet::UnsafeShallowSwapExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 392 · prototype

```
void google::protobuf::internal::ExtensionSet::UnsafeShallowSwapExtension(ExtensionSet * other,int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-296584"></a>

## google::protobuf::internal::ExtensionSet::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 393 · prototype

```
bool google::protobuf::internal::ExtensionSet::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296585"></a>

## google::protobuf::internal::ExtensionSet::ParseField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 396 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseField(uint64_t tag,const char * ptr,const MessageLite * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Комментарий исходника

```
Lite parser
```

<a id="sym-296586"></a>

## google::protobuf::internal::ExtensionSet::ParseField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 401 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseField(uint64_t tag,const char * ptr,const Message * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Комментарий исходника

```
Full parser
```

<a id="sym-296587"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 405 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSet(const char * ptr,const Msg * extendee,InternalMetadata * metadata,internal::ParseContext * ctx)
```

AST · строки 405–433

```
408 Объявляет — struct MessageSetItem { const char* _InternalParse(const char* ptr, ParseContext* ctx) { return me->ParseMessageSetItem(ptr, extendee, metadata, ctx); } ExtensionSet* me; const Msg* extendee; InternalMetadata* metadata; } item{this, extendee, metadata};
416 Цикл с условием — while (!ctx->Done(&ptr))
417   Объявляет — uint32_t tag;
418   Записывает в ptr значение ReadTag(ptr, &tag)
419   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
420   Если (tag == WireFormatLite::kMessageSetItemStartTag)
421     Записывает в ptr значение ctx->ParseGroup(&item, ptr, tag)
422     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
423   Иначе
424     Если (tag == 0 || (tag & 7) == 4)
425       Вызывает ctx->SetLastTag(tag)
426       Возвращает ptr
428     Записывает в ptr значение ParseField(tag, ptr, extendee, metadata, ctx)
429     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
432 Возвращает ptr
```

<a id="sym-296588"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSet::MessageSetItem::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 409 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSet::MessageSetItem::_InternalParse(const char * ptr,ParseContext * ctx)
```

Возвращает результат me->ParseMessageSetItem с аргументами ptr, extendee, metadata, ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–411

```
410 Возвращает me->ParseMessageSetItem(ptr, extendee, metadata, ctx)
```

<a id="sym-296589"></a>

## google::protobuf::internal::ExtensionSet::SerializeWithCachedSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 439 · function

```
void google::protobuf::internal::ExtensionSet::SerializeWithCachedSizes(const MessageLite * extendee,int start_field_number,int end_field_number,io::CodedOutputStream * output) const
```

AST · строки 439–445

```
442 Вызывает output->SetCur(_InternalSerialize(extendee, start_field_number, end_field_number, output->Cur(), output->EpsCopy()))
```

<a id="sym-296590"></a>

## google::protobuf::internal::ExtensionSet::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 453 · function

```
uint8_t * google::protobuf::internal::ExtensionSet::_InternalSerialize(const MessageLite * extendee,int start_field_number,int end_field_number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

AST · строки 453–463

```
457 Если (flat_size_ == 0)
458   Вызывает assert(!is_large())
459   Возвращает target
461 Возвращает _InternalSerializeImpl(extendee, start_field_number, end_field_number, target, stream)
```

<a id="sym-296591"></a>

## google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 466 · function

```
void google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizes(const MessageLite * extendee,io::CodedOutputStream * output) const
```

AST · строки 466–470

```
468 Вызывает output->SetCur(InternalSerializeMessageSetWithCachedSizesToArray( extendee, output->Cur(), output->EpsCopy()))
```

<a id="sym-296592"></a>

## google::protobuf::internal::ExtensionSet::InternalSerializeMessageSetWithCachedSizesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 471 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::InternalSerializeMessageSetWithCachedSizesToArray(const MessageLite * extendee,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296593"></a>

## google::protobuf::internal::ExtensionSet::SerializeWithCachedSizesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 478 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::SerializeWithCachedSizesToArray(int start_field_number,int end_field_number,uint8_t * target) const
```

Комментарий исходника

```
For backward-compatibility, versions of two of the above methods that
serialize deterministically iff SetDefaultSerializationDeterministic()
has been called.
```

<a id="sym-296594"></a>

## google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 481 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::SerializeMessageSetWithCachedSizesToArray(const MessageLite * extendee,uint8_t * target) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296595"></a>

## google::protobuf::internal::ExtensionSet::ByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 485 · prototype

```
size_t google::protobuf::internal::ExtensionSet::ByteSize() const
```

Комментарий исходника

```
Returns the total serialized size of all the extensions.
```

<a id="sym-296596"></a>

## google::protobuf::internal::ExtensionSet::MessageSetByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 488 · prototype

```
size_t google::protobuf::internal::ExtensionSet::MessageSetByteSize() const
```

Комментарий исходника

```
Like ByteSize() but uses MessageSet format.
```

<a id="sym-296597"></a>

## google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 497 · prototype

```
size_t google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelfLong() const
```

Комментарий исходника

```
Returns (an estimate of) the total number of bytes used for storing the
extensions in memory, excluding sizeof(*this).  If the ExtensionSet is
for a lite message (and thus possibly contains lite messages), the results
are undefined (might work, might crash, might corrupt data, might not even
be linked in).  It's up to the protocol compiler to avoid calling this on
such ExtensionSets (easy enough since lite messages don't implement
SpaceUsed()).
```

<a id="sym-296598"></a>

## google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelf

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 504 · prototype

```
int google::protobuf::internal::ExtensionSet::SpaceUsedExcludingSelf() const
```

Комментарий исходника

```
This method just calls SpaceUsedExcludingSelfLong() but it can not be
inlined because the definition of SpaceUsedExcludingSelfLong() is not
included in lite runtime and when an inline method refers to it MSVC
will complain about unresolved symbols when building the lite runtime
as .dll.
```

<a id="sym-296599"></a>

## google::protobuf::internal::ExtensionSet::GetRefInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 521 · prototype

```
const int32_t & google::protobuf::internal::ExtensionSet::GetRefInt32(int number,const int32_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296600"></a>

## google::protobuf::internal::ExtensionSet::GetRefInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 522 · prototype

```
const int64_t & google::protobuf::internal::ExtensionSet::GetRefInt64(int number,const int64_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296601"></a>

## google::protobuf::internal::ExtensionSet::GetRefUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 523 · prototype

```
const uint32_t & google::protobuf::internal::ExtensionSet::GetRefUInt32(int number,const uint32_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296602"></a>

## google::protobuf::internal::ExtensionSet::GetRefUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 524 · prototype

```
const uint64_t & google::protobuf::internal::ExtensionSet::GetRefUInt64(int number,const uint64_t & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296603"></a>

## google::protobuf::internal::ExtensionSet::GetRefFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 525 · prototype

```
const float & google::protobuf::internal::ExtensionSet::GetRefFloat(int number,const float & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296604"></a>

## google::protobuf::internal::ExtensionSet::GetRefDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 526 · prototype

```
const double & google::protobuf::internal::ExtensionSet::GetRefDouble(int number,const double & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296605"></a>

## google::protobuf::internal::ExtensionSet::GetRefBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 527 · prototype

```
const bool & google::protobuf::internal::ExtensionSet::GetRefBool(int number,const bool & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296606"></a>

## google::protobuf::internal::ExtensionSet::GetRefEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 528 · prototype

```
const int & google::protobuf::internal::ExtensionSet::GetRefEnum(int number,const int & default_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296607"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 529 · prototype

```
const int32_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296608"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 530 · prototype

```
const int64_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296609"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 531 · prototype

```
const uint32_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt32(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296610"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 532 · prototype

```
const uint64_t & google::protobuf::internal::ExtensionSet::GetRefRepeatedUInt64(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296611"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 533 · prototype

```
const float & google::protobuf::internal::ExtensionSet::GetRefRepeatedFloat(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296612"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 534 · prototype

```
const double & google::protobuf::internal::ExtensionSet::GetRefRepeatedDouble(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296613"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 535 · prototype

```
const bool & google::protobuf::internal::ExtensionSet::GetRefRepeatedBool(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296614"></a>

## google::protobuf::internal::ExtensionSet::GetRefRepeatedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 536 · prototype

```
const int & google::protobuf::internal::ExtensionSet::GetRefRepeatedEnum(int number,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296615"></a>

## google::protobuf::internal::ExtensionSet::_InternalSerializeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 539 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::_InternalSerializeImpl(const MessageLite * extendee,int start_field_number,int end_field_number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Комментарий исходника

```
Implementation of _InternalSerialize for non-empty map_.
```

<a id="sym-296616"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::LazyMessageExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 546 · function

```
google::protobuf::internal::ExtensionSet::LazyMessageExtension::LazyMessageExtension()
```

AST · строки 546–546

```
546 Пустое тело функции.
```

<a id="sym-296617"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::~LazyMessageExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 547 · function

```
google::protobuf::internal::ExtensionSet::LazyMessageExtension::~LazyMessageExtension()
```

AST · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-296618"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 549 · prototype

```
LazyMessageExtension * google::protobuf::internal::ExtensionSet::LazyMessageExtension::New(Arena * arena) const
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296619"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::GetMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 550 · prototype

```
const MessageLite & google::protobuf::internal::ExtensionSet::LazyMessageExtension::GetMessage(const MessageLite & prototype,Arena * arena) const
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296620"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::MutableMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 552 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::LazyMessageExtension::MutableMessage(const MessageLite & prototype,Arena * arena)
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296621"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::SetAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 554 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::SetAllocatedMessage(MessageLite * message,Arena * arena)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296622"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaSetAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 555 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaSetAllocatedMessage(MessageLite * message,Arena * arena)
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296623"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::ReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 557 · prototype

```
PROTOBUF_NODISCARD MessageLite * google::protobuf::internal::ExtensionSet::LazyMessageExtension::ReleaseMessage(const MessageLite & prototype,Arena * arena)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296624"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 559 · prototype

```
MessageLite * google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnsafeArenaReleaseMessage(const MessageLite & prototype,Arena * arena)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296625"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 562 · prototype

```
bool google::protobuf::internal::ExtensionSet::LazyMessageExtension::IsInitialized() const
```

Явное объявление · строки 562–562

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296626"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 565 · function

```
PROTOBUF_DEPRECATED_MSG ("Please use ByteSizeLong() instead")int google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSize() const
```

AST · строки 565–565

```
565 Возвращает internal::ToIntSize(ByteSizeLong())
```

<a id="sym-296627"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 566 · prototype

```
size_t google::protobuf::internal::ExtensionSet::LazyMessageExtension::ByteSizeLong() const
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296628"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::SpaceUsedLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 567 · prototype

```
size_t google::protobuf::internal::ExtensionSet::LazyMessageExtension::SpaceUsedLong() const
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296629"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 569 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFrom(const MessageLite * prototype,const LazyMessageExtension & other,Arena * arena)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296630"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFromMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 571 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::MergeFromMessage(const MessageLite & msg,Arena * arena)
```

Явное объявление · строки 571–571

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296631"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 572 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::Clear()
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296632"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 574 · prototype

```
const char * google::protobuf::internal::ExtensionSet::LazyMessageExtension::_InternalParse(const Message & prototype,Arena * arena,LazyVerifyOption option,const char * ptr,ParseContext * ctx)
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296633"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::WriteMessageToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 577 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::LazyMessageExtension::WriteMessageToArray(const MessageLite * prototype,int number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-296634"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnusedKeyMethod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 582 · prototype

```
void google::protobuf::internal::ExtensionSet::LazyMessageExtension::UnusedKeyMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-296635"></a>

## google::protobuf::internal::ExtensionSet::LazyMessageExtension::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 584 · prototype

```
google::protobuf::internal::ExtensionSet::LazyMessageExtension::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(LazyMessageExtension)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296636"></a>

## google::protobuf::internal::ExtensionSet::Extension::InternalSerializeFieldWithCachedSizesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 648 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::Extension::InternalSerializeFieldWithCachedSizesToArray(const MessageLite * extendee,const ExtensionSet * extension_set,int number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Комментарий исходника

```
Some helper methods for operations on a single Extension.
```

<a id="sym-296637"></a>

## google::protobuf::internal::ExtensionSet::Extension::InternalSerializeMessageSetItemWithCachedSizesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 651 · prototype

```
uint8_t * google::protobuf::internal::ExtensionSet::Extension::InternalSerializeMessageSetItemWithCachedSizesToArray(const MessageLite * extendee,const ExtensionSet * extension_set,int number,uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296638"></a>

## google::protobuf::internal::ExtensionSet::Extension::ByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 654 · prototype

```
size_t google::protobuf::internal::ExtensionSet::Extension::ByteSize(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296639"></a>

## google::protobuf::internal::ExtensionSet::Extension::MessageSetItemByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 655 · prototype

```
size_t google::protobuf::internal::ExtensionSet::Extension::MessageSetItemByteSize(int number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296640"></a>

## google::protobuf::internal::ExtensionSet::Extension::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 656 · prototype

```
void google::protobuf::internal::ExtensionSet::Extension::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-296641"></a>

## google::protobuf::internal::ExtensionSet::Extension::GetSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 657 · prototype

```
int google::protobuf::internal::ExtensionSet::Extension::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296642"></a>

## google::protobuf::internal::ExtensionSet::Extension::Free

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 658 · prototype

```
void google::protobuf::internal::ExtensionSet::Extension::Free()
```

Реализация для этой записи пока не установлена.

<a id="sym-296643"></a>

## google::protobuf::internal::ExtensionSet::Extension::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 659 · prototype

```
size_t google::protobuf::internal::ExtensionSet::Extension::SpaceUsedExcludingSelfLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296644"></a>

## google::protobuf::internal::ExtensionSet::Extension::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 660 · prototype

```
bool google::protobuf::internal::ExtensionSet::Extension::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296645"></a>

## google::protobuf::internal::ExtensionSet::KeyValue::FirstComparator::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 674 · function

```
bool google::protobuf::internal::ExtensionSet::KeyValue::FirstComparator::operator ()(const KeyValue & lhs,const KeyValue & rhs) const
```

Результат определяет оператор < для левого операнда lhs.first и правого операнда rhs.first.

AST · строки 674–676

```
675 Возвращает lhs.first < rhs.first
```

<a id="sym-296646"></a>

## google::protobuf::internal::ExtensionSet::KeyValue::FirstComparator::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 677 · function

```
bool google::protobuf::internal::ExtensionSet::KeyValue::FirstComparator::operator ()(const KeyValue & lhs,int key) const
```

Результат определяет оператор < для левого операнда lhs.first и правого операнда key.

AST · строки 677–679

```
678 Возвращает lhs.first < key
```

<a id="sym-296647"></a>

## google::protobuf::internal::ExtensionSet::KeyValue::FirstComparator::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 680 · function

```
bool google::protobuf::internal::ExtensionSet::KeyValue::FirstComparator::operator ()(int key,const KeyValue & rhs) const
```

Результат определяет оператор < для левого операнда key и правого операнда rhs.first.

AST · строки 680–682

```
681 Возвращает key < rhs.first
```

<a id="sym-296648"></a>

## google::protobuf::internal::ExtensionSet::FindOrNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 691 · prototype

```
const Extension * google::protobuf::internal::ExtensionSet::FindOrNull(int key) const
```

Комментарий исходника

```
Finds a key (if present) in the ExtensionSet.
```

<a id="sym-296649"></a>

## google::protobuf::internal::ExtensionSet::FindOrNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 692 · prototype

```
Extension * google::protobuf::internal::ExtensionSet::FindOrNull(int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-296650"></a>

## google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 695 · prototype

```
const Extension * google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap(int key) const
```

Комментарий исходника

```
Helper-functions that only inspect the LargeMap.
```

<a id="sym-296651"></a>

## google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 696 · prototype

```
Extension * google::protobuf::internal::ExtensionSet::FindOrNullInLargeMap(int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-296652"></a>

## google::protobuf::internal::ExtensionSet::Insert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 701 · prototype

```
std::pair<Extension *,bool> google::protobuf::internal::ExtensionSet::Insert(int key)
```

Комментарий исходника

```
Inserts a new (key, Extension) into the ExtensionSet (and returns true), or
finds the already-existing Extension for that key (returns false).
The Extension* will point to the new-or-found Extension.
```

<a id="sym-296653"></a>

## google::protobuf::internal::ExtensionSet::GrowCapacity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 705 · prototype

```
void google::protobuf::internal::ExtensionSet::GrowCapacity(size_t minimum_new_capacity)
```

Комментарий исходника

```
Grows the flat_capacity_.
If flat_capacity_ > kMaximumFlatCapacity, converts to LargeMap.
```

<a id="sym-296654"></a>

## google::protobuf::internal::ExtensionSet::is_large

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 707 · function

```
bool google::protobuf::internal::ExtensionSet::is_large() const
```

AST · строки 707–707

```
707 Возвращает static_cast<int16_t>(flat_size_) < 0
```

<a id="sym-296655"></a>

## google::protobuf::internal::ExtensionSet::Erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 710 · prototype

```
void google::protobuf::internal::ExtensionSet::Erase(int key)
```

Комментарий исходника

```
Removes a key from the ExtensionSet.
```

<a id="sym-296656"></a>

## google::protobuf::internal::ExtensionSet::Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 712 · function

```
size_t google::protobuf::internal::ExtensionSet::Size() const
```

AST · строки 712–714

```
713 Возвращает PROTOBUF_PREDICT_FALSE(is_large()) ? map_.large->size() : flat_size_
```

<a id="sym-296657"></a>

## google::protobuf::internal::ExtensionSet::ForEach

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 720 · function

```
KeyValueFunctor google::protobuf::internal::ExtensionSet::ForEach(Iterator begin,Iterator end,KeyValueFunctor func)
```

AST · строки 720–724

```
722 Цикл — for (Iterator it = begin; it != end; ++it)
722   Вызывает func(it->first, it->second)
723 Возвращает std::move(func)
```

<a id="sym-296658"></a>

## google::protobuf::internal::ExtensionSet::ForEach

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 728 · function

```
KeyValueFunctor google::protobuf::internal::ExtensionSet::ForEach(KeyValueFunctor func)
```

AST · строки 728–733

```
729 Если (PROTOBUF_PREDICT_FALSE(is_large()))
730   Возвращает ForEach(map_.large->begin(), map_.large->end(), std::move(func))
732 Возвращает ForEach(flat_begin(), flat_end(), std::move(func))
```

<a id="sym-296659"></a>

## google::protobuf::internal::ExtensionSet::ForEach

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 737 · function

```
KeyValueFunctor google::protobuf::internal::ExtensionSet::ForEach(KeyValueFunctor func) const
```

AST · строки 737–742

```
738 Если (PROTOBUF_PREDICT_FALSE(is_large()))
739   Возвращает ForEach(map_.large->begin(), map_.large->end(), std::move(func))
741 Возвращает ForEach(flat_begin(), flat_end(), std::move(func))
```

<a id="sym-296660"></a>

## google::protobuf::internal::ExtensionSet::InternalExtensionMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 745 · prototype

```
void google::protobuf::internal::ExtensionSet::InternalExtensionMergeFrom(const MessageLite * extendee,int number,const Extension & other_extension,Arena * other_arena)
```

Комментарий исходника

```
Merges existing Extension from other_extension
```

<a id="sym-296661"></a>

## google::protobuf::internal::ExtensionSet::FindExtensionInfoFromTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 753 · prototype

```
bool google::protobuf::internal::ExtensionSet::FindExtensionInfoFromTag(uint32_t tag,ExtensionFinder * extension_finder,int * field_number,ExtensionInfo * extension,bool * was_packed_on_wire)
```

Комментарий исходника

```
Returns true and fills field_number and extension if extension is found.
Note to support packed repeated field compatibility, it also fills whether
the tag on wire is packed, which can be different from
extension->is_packed (whether packed=true is specified).
```

<a id="sym-296662"></a>

## google::protobuf::internal::ExtensionSet::FindExtensionInfoFromFieldNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 761 · prototype

```
bool google::protobuf::internal::ExtensionSet::FindExtensionInfoFromFieldNumber(int wire_type,int field_number,ExtensionFinder * extension_finder,ExtensionInfo * extension,bool * was_packed_on_wire) const
```

Комментарий исходника

```
Returns true and fills extension if extension is found.
Note to support packed repeated field compatibility, it also fills whether
the tag on wire is packed, which can be different from
extension->is_packed (whether packed=true is specified).
```

<a id="sym-296663"></a>

## google::protobuf::internal::ExtensionSet::GetPrototypeForLazyMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 768 · prototype

```
const MessageLite * google::protobuf::internal::ExtensionSet::GetPrototypeForLazyMessage(const MessageLite * extendee,int number) const
```

Комментарий исходника

```
Find the prototype for a LazyMessage from the extension registry. Returns
null if the extension is not found.
```

<a id="sym-296664"></a>

## google::protobuf::internal::ExtensionSet::HasLazy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 772 · prototype

```
bool google::protobuf::internal::ExtensionSet::HasLazy(int number) const
```

Комментарий исходника

```
Returns true if extension is present and lazy.
```

<a id="sym-296665"></a>

## google::protobuf::internal::ExtensionSet::MaybeNewExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 776 · prototype

```
bool google::protobuf::internal::ExtensionSet::MaybeNewExtension(int number,const FieldDescriptor * descriptor,Extension ** result)
```

Комментарий исходника

```
Gets the extension with the given number, creating it if it does not
already exist.  Returns true if the extension did not already exist.
```

<a id="sym-296666"></a>

## google::protobuf::internal::ExtensionSet::MaybeNewRepeatedExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 781 · prototype

```
Extension * google::protobuf::internal::ExtensionSet::MaybeNewRepeatedExtension(const FieldDescriptor * descriptor)
```

Комментарий исходника

```
Gets the repeated extension for the given descriptor, creating it if
it does not exist.
```

<a id="sym-296667"></a>

## google::protobuf::internal::ExtensionSet::FindExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 783 · function

```
bool google::protobuf::internal::ExtensionSet::FindExtension(int wire_type,uint32_t field,const MessageLite * extendee,const internal::ParseContext *,ExtensionInfo * extension,bool * was_packed_on_wire)
```

AST · строки 783–789

```
786 Объявляет — GeneratedExtensionFinder finder(extendee);
787 Возвращает FindExtensionInfoFromFieldNumber(wire_type, field, &finder, extension, was_packed_on_wire)
```

<a id="sym-296668"></a>

## google::protobuf::internal::ExtensionSet::FindExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 790 · prototype

```
bool google::protobuf::internal::ExtensionSet::FindExtension(int wire_type,uint32_t field,const Message * extendee,const internal::ParseContext * ctx,ExtensionInfo * extension,bool * was_packed_on_wire)
```

Реализация для этой записи пока не установлена.

<a id="sym-296669"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 795 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily(uint64_t tag,const char * ptr,const MessageLite * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Возвращает результат ParseField с аргументами tag, ptr, extendee, metadata, ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–801

```
800 Возвращает ParseField(tag, ptr, extendee, metadata, ctx)
```

<a id="sym-296670"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 802 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldMaybeLazily(uint64_t tag,const char * ptr,const Message * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-296671"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItem

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 806 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItem(const char * ptr,const MessageLite * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-296672"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItem

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 809 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItem(const char * ptr,const Message * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-296673"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 815 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo(int number,bool was_packed_on_wire,const ExtensionInfo & info,internal::InternalMetadata * metadata,const char * ptr,internal::ParseContext * ctx)
```

Комментарий исходника

```
Implemented in extension_set_inl.h to keep code out of the header file.
```

<a id="sym-296674"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 821 · prototype

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl(const char * ptr,const Msg * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

[Разбор связанной реализации](symbols-0297.md#sym-296758)

<a id="sym-296675"></a>

## google::protobuf::internal::ExtensionSet::RepeatedMessage_SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 832 · prototype

```
size_t google::protobuf::internal::ExtensionSet::RepeatedMessage_SpaceUsedExcludingSelfLong(RepeatedPtrFieldBase * field)
```

Комментарий исходника

```
Defined in extension_set_heavy.cc.
```

<a id="sym-296676"></a>

## google::protobuf::internal::ExtensionSet::flat_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 835 · function

```
KeyValue * google::protobuf::internal::ExtensionSet::flat_begin()
```

AST · строки 835–838

```
836 Вызывает assert(!is_large())
837 Возвращает map_.flat
```

<a id="sym-296677"></a>

## google::protobuf::internal::ExtensionSet::flat_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 839 · function

```
const KeyValue * google::protobuf::internal::ExtensionSet::flat_begin() const
```

AST · строки 839–842

```
840 Вызывает assert(!is_large())
841 Возвращает map_.flat
```

<a id="sym-296678"></a>

## google::protobuf::internal::ExtensionSet::flat_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 843 · function

```
KeyValue * google::protobuf::internal::ExtensionSet::flat_end()
```

AST · строки 843–846

```
844 Вызывает assert(!is_large())
845 Возвращает map_.flat + flat_size_
```

<a id="sym-296679"></a>

## google::protobuf::internal::ExtensionSet::flat_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 847 · function

```
const KeyValue * google::protobuf::internal::ExtensionSet::flat_end() const
```

AST · строки 847–850

```
848 Вызывает assert(!is_large())
849 Возвращает map_.flat + flat_size_
```

<a id="sym-296680"></a>

## google::protobuf::internal::ExtensionSet::DeleteFlatMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 867 · prototype

```
void google::protobuf::internal::ExtensionSet::DeleteFlatMap(const KeyValue * flat,uint16_t flat_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-296681"></a>

## google::protobuf::internal::ExtensionSet::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 869 · prototype

```
google::protobuf::internal::ExtensionSet::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ExtensionSet)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-296682"></a>

## google::protobuf::internal::ExtensionSet::ExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 872 · function

```
google::protobuf::internal::ExtensionSet::ExtensionSet()
```

AST · строки 872–873

```
873 Инициализирует — : arena_(nullptr), flat_capacity_(0), flat_size_(0), map_{nullptr}
873 Пустое тело функции.
```

<a id="sym-296683"></a>

## google::protobuf::internal::ExtensionSet::SetString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 876 · function

```
void google::protobuf::internal::ExtensionSet::SetString(int number,FieldType type,std::string value,const FieldDescriptor * descriptor)
```

AST · строки 876–880

```
879 Вызывает MutableString(number, type, descriptor)->assign(std::move(value))
```

<a id="sym-296684"></a>

## google::protobuf::internal::ExtensionSet::SetRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 881 · function

```
void google::protobuf::internal::ExtensionSet::SetRepeatedString(int number,int index,std::string value)
```

AST · строки 881–884

```
883 Вызывает MutableRepeatedString(number, index)->assign(std::move(value))
```

<a id="sym-296685"></a>

## google::protobuf::internal::ExtensionSet::AddString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 885 · function

```
void google::protobuf::internal::ExtensionSet::AddString(int number,FieldType type,std::string value,const FieldDescriptor * descriptor)
```

AST · строки 885–889

```
888 Вызывает AddString(number, type, descriptor)->assign(std::move(value))
```

<a id="sym-296686"></a>

## google::protobuf::internal::PrimitiveTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 960 · prototype

```
ConstType google::protobuf::internal::PrimitiveTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296687"></a>

## google::protobuf::internal::PrimitiveTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 963 · prototype

```
const ConstType * google::protobuf::internal::PrimitiveTypeTraits::GetPtr(int number,const ExtensionSet & set,const ConstType & default_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-296688"></a>

## google::protobuf::internal::PrimitiveTypeTraits::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 965 · prototype

```
void google::protobuf::internal::PrimitiveTypeTraits::Set(int number,FieldType field_type,ConstType value,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-296689"></a>

## google::protobuf::internal::PrimitiveTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 968 · function

```
void google::protobuf::internal::PrimitiveTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType verify_func)
```

AST · строки 968–972

```
970 Вызывает ExtensionSet::RegisterExtension(&ExtendeeT::default_instance(), number, type, false, is_packed, verify_func)
```

<a id="sym-296690"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 984 · prototype

```
Type google::protobuf::internal::RepeatedPrimitiveTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-296691"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 985 · prototype

```
const Type * google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetPtr(int number,const ExtensionSet & set,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-296692"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeatedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 987 · prototype

```
const RepeatedField<ConstType> * google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeatedPtr(int number,const ExtensionSet & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-296693"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 989 · prototype

```
void google::protobuf::internal::RepeatedPrimitiveTypeTraits::Set(int number,int index,Type value,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-296694"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 990 · prototype

```
void google::protobuf::internal::RepeatedPrimitiveTypeTraits::Add(int number,FieldType field_type,bool is_packed,Type value,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-296695"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 993 · prototype

```
const RepeatedField<ConstType> & google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-296696"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::MutableRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 995 · prototype

```
RepeatedField<Type> * google::protobuf::internal::RepeatedPrimitiveTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-296697"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetDefaultRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1000 · prototype

```
const RepeatedFieldType * google::protobuf::internal::RepeatedPrimitiveTypeTraits::GetDefaultRepeatedField()
```

Реализация для этой записи пока не установлена.

<a id="sym-296698"></a>

## google::protobuf::internal::RepeatedPrimitiveTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1002 · function

```
void google::protobuf::internal::RepeatedPrimitiveTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType verify_func)
```

AST · строки 1002–1006

```
1004 Вызывает ExtensionSet::RegisterExtension(&ExtendeeT::default_instance(), number, type, true, is_packed, verify_func)
```

<a id="sym-296699"></a>

## google::protobuf::internal::RepeatedPrimitiveDefaults::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1013 · prototype

```
const RepeatedPrimitiveDefaults * google::protobuf::internal::RepeatedPrimitiveDefaults::default_instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-296700"></a>

## google::protobuf::internal::StringTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1108 · function

```
const std::string & google::protobuf::internal::StringTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

Возвращает результат set.GetString с аргументами number, default_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1108–1111

```
1110 Возвращает set.GetString(number, default_value)
```

<a id="sym-296701"></a>

## google::protobuf::internal::StringTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1112 · function

```
const std::string * google::protobuf::internal::StringTypeTraits::GetPtr(int number,const ExtensionSet & set,ConstType default_value)
```

AST · строки 1112–1115

```
1114 Возвращает &Get(number, set, default_value)
```

<a id="sym-296702"></a>

## google::protobuf::internal::StringTypeTraits::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1116 · function

```
void google::protobuf::internal::StringTypeTraits::Set(int number,FieldType field_type,const std::string & value,ExtensionSet * set)
```

Передаёт управление set->SetString с аргументами number, field_type, value, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1116–1119

```
1118 Вызывает set->SetString(number, field_type, value, nullptr)
```

<a id="sym-296703"></a>

## google::protobuf::internal::StringTypeTraits::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1120 · function

```
std::string * google::protobuf::internal::StringTypeTraits::Mutable(int number,FieldType field_type,ExtensionSet * set)
```

Возвращает результат set->MutableString с аргументами number, field_type, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1120–1123

```
1122 Возвращает set->MutableString(number, field_type, nullptr)
```

<a id="sym-296704"></a>

## google::protobuf::internal::StringTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1125 · function

```
void google::protobuf::internal::StringTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType verify_func)
```

AST · строки 1125–1129

```
1127 Вызывает ExtensionSet::RegisterExtension(&ExtendeeT::default_instance(), number, type, false, is_packed, verify_func)
```

<a id="sym-296705"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1140 · function

```
const std::string & google::protobuf::internal::RepeatedStringTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

Возвращает результат set.GetRepeatedString с аргументами number, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1140–1143

```
1142 Возвращает set.GetRepeatedString(number, index)
```

<a id="sym-296706"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1144 · function

```
const std::string * google::protobuf::internal::RepeatedStringTypeTraits::GetPtr(int number,const ExtensionSet & set,int index)
```

AST · строки 1144–1147

```
1146 Возвращает &Get(number, set, index)
```

<a id="sym-296707"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetRepeatedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1148 · function

```
const RepeatedPtrField<std::string> * google::protobuf::internal::RepeatedStringTypeTraits::GetRepeatedPtr(int number,const ExtensionSet & set)
```

AST · строки 1148–1151

```
1150 Возвращает &GetRepeated(number, set)
```

<a id="sym-296708"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1152 · function

```
void google::protobuf::internal::RepeatedStringTypeTraits::Set(int number,int index,const std::string & value,ExtensionSet * set)
```

Передаёт управление set->SetRepeatedString с аргументами number, index, value. Сам вызов записан как отдельная инструкция.

AST · строки 1152–1155

```
1154 Вызывает set->SetRepeatedString(number, index, value)
```

<a id="sym-296709"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1156 · function

```
std::string * google::protobuf::internal::RepeatedStringTypeTraits::Mutable(int number,int index,ExtensionSet * set)
```

Возвращает результат set->MutableRepeatedString с аргументами number, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1158

```
1157 Возвращает set->MutableRepeatedString(number, index)
```

<a id="sym-296710"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1159 · function

```
void google::protobuf::internal::RepeatedStringTypeTraits::Add(int number,FieldType field_type,bool,const std::string & value,ExtensionSet * set)
```

Передаёт управление set->AddString с аргументами number, field_type, value, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1159–1162

```
1161 Вызывает set->AddString(number, field_type, value, nullptr)
```

<a id="sym-296711"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1163 · function

```
std::string * google::protobuf::internal::RepeatedStringTypeTraits::Add(int number,FieldType field_type,ExtensionSet * set)
```

Возвращает результат set->AddString с аргументами number, field_type, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает set->AddString(number, field_type, nullptr)
```

<a id="sym-296712"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1167 · function

```
const RepeatedPtrField<std::string> & google::protobuf::internal::RepeatedStringTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Границы Ctags · строки 1167–1171

```
1169 Возвращает *reinterpret_cast<const RepeatedPtrField<std::string>*>( set.GetRawRepeatedField(number, GetDefaultRepeatedField()))
```

<a id="sym-296713"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::MutableRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1173 · function

```
RepeatedPtrField<std::string> * google::protobuf::internal::RepeatedStringTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

AST · строки 1173–1177

```
1175 Возвращает reinterpret_cast<RepeatedPtrField<std::string>*>( set->MutableRawRepeatedField(number, field_type, is_packed, nullptr))
```

<a id="sym-296714"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::GetDefaultRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1179 · prototype

```
const RepeatedFieldType * google::protobuf::internal::RepeatedStringTypeTraits::GetDefaultRepeatedField()
```

Реализация для этой записи пока не установлена.

<a id="sym-296715"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1182 · function

```
void google::protobuf::internal::RepeatedStringTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType fn)
```

AST · строки 1182–1186

```
1184 Вызывает ExtensionSet::RegisterExtension(&ExtendeeT::default_instance(), number, type, true, is_packed, fn)
```

<a id="sym-296716"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::InitializeDefaultRepeatedFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1189 · prototype

```
void google::protobuf::internal::RepeatedStringTypeTraits::InitializeDefaultRepeatedFields()
```

Реализация для этой записи пока не установлена.

<a id="sym-296717"></a>

## google::protobuf::internal::RepeatedStringTypeTraits::DestroyDefaultRepeatedFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1190 · prototype

```
void google::protobuf::internal::RepeatedStringTypeTraits::DestroyDefaultRepeatedFields()
```

Реализация для этой записи пока не установлена.

<a id="sym-296718"></a>

## google::protobuf::internal::EnumTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1205 · function

```
ConstType google::protobuf::internal::EnumTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

AST · строки 1205–1208

```
1207 Возвращает static_cast<Type>(set.GetEnum(number, default_value))
```

<a id="sym-296719"></a>

## google::protobuf::internal::EnumTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1209 · function

```
const ConstType * google::protobuf::internal::EnumTypeTraits::GetPtr(int number,const ExtensionSet & set,const ConstType & default_value)
```

AST · строки 1209–1213

```
1211 Возвращает reinterpret_cast<const Type*>( &set.GetRefEnum(number, default_value))
```

<a id="sym-296720"></a>

## google::protobuf::internal::EnumTypeTraits::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1214 · function

```
void google::protobuf::internal::EnumTypeTraits::Set(int number,FieldType field_type,ConstType value,ExtensionSet * set)
```

AST · строки 1214–1218

```
1216 Вызывает GOOGLE_DCHECK(IsValid(value))
1217 Вызывает set->SetEnum(number, field_type, value, nullptr)
```

<a id="sym-296721"></a>

## google::protobuf::internal::EnumTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1220 · function

```
void google::protobuf::internal::EnumTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType fn)
```

AST · строки 1220–1224

```
1222 Вызывает ExtensionSet::RegisterEnumExtension(&ExtendeeT::default_instance(), number, type, false, is_packed, IsValid)
```

<a id="sym-296722"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1236 · function

```
ConstType google::protobuf::internal::RepeatedEnumTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

AST · строки 1236–1238

```
1237 Возвращает static_cast<Type>(set.GetRepeatedEnum(number, index))
```

<a id="sym-296723"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1239 · function

```
const ConstType * google::protobuf::internal::RepeatedEnumTypeTraits::GetPtr(int number,const ExtensionSet & set,int index)
```

AST · строки 1239–1243

```
1241 Возвращает reinterpret_cast<const Type*>( &set.GetRefRepeatedEnum(number, index))
```

<a id="sym-296724"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1244 · function

```
void google::protobuf::internal::RepeatedEnumTypeTraits::Set(int number,int index,ConstType value,ExtensionSet * set)
```

AST · строки 1244–1248

```
1246 Вызывает GOOGLE_DCHECK(IsValid(value))
1247 Вызывает set->SetRepeatedEnum(number, index, value)
```

<a id="sym-296725"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1249 · function

```
void google::protobuf::internal::RepeatedEnumTypeTraits::Add(int number,FieldType field_type,bool is_packed,ConstType value,ExtensionSet * set)
```

AST · строки 1249–1253

```
1251 Вызывает GOOGLE_DCHECK(IsValid(value))
1252 Вызывает set->AddEnum(number, field_type, is_packed, value, nullptr)
```

<a id="sym-296726"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1254 · function

```
const RepeatedField<Type> & google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Границы Ctags · строки 1254–1262

```
1260 Возвращает *reinterpret_cast<const RepeatedField<Type>*>( set.GetRawRepeatedField(number, GetDefaultRepeatedField()))
```

<a id="sym-296727"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeatedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1263 · function

```
const RepeatedField<Type> * google::protobuf::internal::RepeatedEnumTypeTraits::GetRepeatedPtr(int number,const ExtensionSet & set)
```

AST · строки 1263–1266

```
1265 Возвращает &GetRepeated(number, set)
```

<a id="sym-296728"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::MutableRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1267 · function

```
RepeatedField<Type> * google::protobuf::internal::RepeatedEnumTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

AST · строки 1267–1273

```
1271 Возвращает reinterpret_cast<RepeatedField<Type>*>( set->MutableRawRepeatedField(number, field_type, is_packed, nullptr))
```

<a id="sym-296729"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::GetDefaultRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1275 · function

```
const RepeatedFieldType * google::protobuf::internal::RepeatedEnumTypeTraits::GetDefaultRepeatedField()
```

AST · строки 1275–1284

```
1282 Возвращает reinterpret_cast<const RepeatedField<Type>*>( RepeatedPrimitiveTypeTraits<int32_t>::GetDefaultRepeatedField())
```

<a id="sym-296730"></a>

## google::protobuf::internal::RepeatedEnumTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1286 · function

```
void google::protobuf::internal::RepeatedEnumTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType fn)
```

AST · строки 1286–1290

```
1288 Вызывает ExtensionSet::RegisterEnumExtension(&ExtendeeT::default_instance(), number, type, true, is_packed, IsValid)
```

<a id="sym-296731"></a>

## google::protobuf::internal::MessageTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1306 · function

```
ConstType google::protobuf::internal::MessageTypeTraits::Get(int number,const ExtensionSet & set,ConstType default_value)
```

AST · строки 1306–1309

```
1308 Возвращает static_cast<const Type&>(set.GetMessage(number, default_value))
```

<a id="sym-296732"></a>

## google::protobuf::internal::MessageTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1310 · function

```
std::nullptr_t google::protobuf::internal::MessageTypeTraits::GetPtr(int,const ExtensionSet &,ConstType)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1310–1315

```
1314 Возвращает nullptr
```

<a id="sym-296733"></a>

## google::protobuf::internal::MessageTypeTraits::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1316 · function

```
MutableType google::protobuf::internal::MessageTypeTraits::Mutable(int number,FieldType field_type,ExtensionSet * set)
```

AST · строки 1316–1320

```
1318 Возвращает static_cast<Type*>(set->MutableMessage( number, field_type, Type::default_instance(), nullptr))
```

<a id="sym-296734"></a>

## google::protobuf::internal::MessageTypeTraits::SetAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1321 · function

```
void google::protobuf::internal::MessageTypeTraits::SetAllocated(int number,FieldType field_type,MutableType message,ExtensionSet * set)
```

Передаёт управление set->SetAllocatedMessage с аргументами number, field_type, nullptr, message. Сам вызов записан как отдельная инструкция.

AST · строки 1321–1324

```
1323 Вызывает set->SetAllocatedMessage(number, field_type, nullptr, message)
```

<a id="sym-296735"></a>

## google::protobuf::internal::MessageTypeTraits::UnsafeArenaSetAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1325 · function

```
void google::protobuf::internal::MessageTypeTraits::UnsafeArenaSetAllocated(int number,FieldType field_type,MutableType message,ExtensionSet * set)
```

Передаёт управление set->UnsafeArenaSetAllocatedMessage с аргументами number, field_type, nullptr, message. Сам вызов записан как отдельная инструкция.

AST · строки 1325–1329

```
1328 Вызывает set->UnsafeArenaSetAllocatedMessage(number, field_type, nullptr, message)
```

<a id="sym-296736"></a>

## google::protobuf::internal::MessageTypeTraits::Release

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1330 · function

```
PROTOBUF_NODISCARD MutableType google::protobuf::internal::MessageTypeTraits::Release(int number,FieldType,ExtensionSet * set)
```

AST · строки 1330–1334

```
1332 Возвращает static_cast<Type*>( set->ReleaseMessage(number, Type::default_instance()))
```

<a id="sym-296737"></a>

## google::protobuf::internal::MessageTypeTraits::UnsafeArenaRelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1335 · function

```
MutableType google::protobuf::internal::MessageTypeTraits::UnsafeArenaRelease(int number,FieldType,ExtensionSet * set)
```

AST · строки 1335–1340

```
1338 Возвращает static_cast<Type*>( set->UnsafeArenaReleaseMessage(number, Type::default_instance()))
```

<a id="sym-296738"></a>

## google::protobuf::internal::MessageTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1342 · function

```
void google::protobuf::internal::MessageTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType fn)
```

AST · строки 1342–1347

```
1344 Вызывает ExtensionSet::RegisterMessageExtension(&ExtendeeT::default_instance(), number, type, false, is_packed, &Type::default_instance(), fn)
```

<a id="sym-296739"></a>

## google::protobuf::internal::FindExtensionLazyEagerVerifyFn

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1351 · prototype

```
LazyEagerVerifyFnType google::protobuf::internal::FindExtensionLazyEagerVerifyFn(const MessageLite * extendee,int number)
```

Комментарий исходника

```
Used by WireFormatVerify to extract the verify function from the registry.
```

<a id="sym-296740"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1366 · function

```
ConstType google::protobuf::internal::RepeatedMessageTypeTraits::Get(int number,const ExtensionSet & set,int index)
```

AST · строки 1366–1368

```
1367 Возвращает static_cast<const Type&>(set.GetRepeatedMessage(number, index))
```

<a id="sym-296741"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1369 · function

```
std::nullptr_t google::protobuf::internal::RepeatedMessageTypeTraits::GetPtr(int,const ExtensionSet &,int)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1369–1374

```
1373 Возвращает nullptr
```

<a id="sym-296742"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeatedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1375 · function

```
std::nullptr_t google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeatedPtr(int,const ExtensionSet &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1375–1379

```
1378 Возвращает nullptr
```

<a id="sym-296743"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1380 · function

```
MutableType google::protobuf::internal::RepeatedMessageTypeTraits::Mutable(int number,int index,ExtensionSet * set)
```

AST · строки 1380–1382

```
1381 Возвращает static_cast<Type*>(set->MutableRepeatedMessage(number, index))
```

<a id="sym-296744"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1383 · function

```
MutableType google::protobuf::internal::RepeatedMessageTypeTraits::Add(int number,FieldType field_type,ExtensionSet * set)
```

AST · строки 1383–1387

```
1385 Возвращает static_cast<Type*>( set->AddMessage(number, field_type, Type::default_instance(), nullptr))
```

<a id="sym-296745"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1388 · function

```
const RepeatedPtrField<Type> & google::protobuf::internal::RepeatedMessageTypeTraits::GetRepeated(int number,const ExtensionSet & set)
```

Границы Ctags · строки 1388–1397

```
1395 Возвращает *reinterpret_cast<const RepeatedPtrField<Type>*>( set.GetRawRepeatedField(number, GetDefaultRepeatedField()))
```

<a id="sym-296746"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::MutableRepeated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1398 · function

```
RepeatedPtrField<Type> * google::protobuf::internal::RepeatedMessageTypeTraits::MutableRepeated(int number,FieldType field_type,bool is_packed,ExtensionSet * set)
```

AST · строки 1398–1404

```
1402 Возвращает reinterpret_cast<RepeatedPtrField<Type>*>( set->MutableRawRepeatedField(number, field_type, is_packed, nullptr))
```

<a id="sym-296747"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1406 · prototype

```
const RepeatedFieldType * google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField()
```

Реализация для этой записи пока не установлена.

<a id="sym-296748"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1408 · function

```
void google::protobuf::internal::RepeatedMessageTypeTraits::Register(int number,FieldType type,bool is_packed,LazyEagerVerifyFnType fn)
```

AST · строки 1408–1413

```
1410 Вызывает ExtensionSet::RegisterMessageExtension(&ExtendeeT::default_instance(), number, type, true, is_packed, &Type::default_instance(), fn)
```

<a id="sym-296749"></a>

## google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1418 · function

```
const typename RepeatedMessageTypeTraits<Type>::RepeatedFieldType * google::protobuf::internal::RepeatedMessageTypeTraits::GetDefaultRepeatedField()
```

AST · строки 1418–1421

```
1419 Объявляет — static auto instance = OnShutdownDelete(new RepeatedFieldType);
1420 Возвращает instance
```

<a id="sym-296750"></a>

## google::protobuf::internal::ExtensionIdentifier::ExtensionIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1449 · function

```
google::protobuf::internal::ExtensionIdentifier::ExtensionIdentifier(int number,typename TypeTraits::ConstType default_value,LazyEagerVerifyFnType verify_func=nullptr)
```

AST · строки 1449–1453

```
1451 Инициализирует — : number_(number), default_value_(default_value)
1452 Вызывает Register(number, verify_func)
```

<a id="sym-296751"></a>

## google::protobuf::internal::ExtensionIdentifier::number

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1454 · function

```
int google::protobuf::internal::ExtensionIdentifier::number() const
```

AST · строки 1454–1454

```
1454 Возвращает number_
```

<a id="sym-296752"></a>

## google::protobuf::internal::ExtensionIdentifier::default_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1455 · function

```
TypeTraits::ConstType google::protobuf::internal::ExtensionIdentifier::default_value() const
```

AST · строки 1455–1457

```
1456 Возвращает default_value_
```

<a id="sym-296753"></a>

## google::protobuf::internal::ExtensionIdentifier::Register

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1459 · function

```
void google::protobuf::internal::ExtensionIdentifier::Register(int number,LazyEagerVerifyFnType verify_func)
```

AST · строки 1459–1462

```
1460 Вызывает TypeTraits::template Register<ExtendeeType>(number, field_type, is_packed, verify_func)
```

<a id="sym-296754"></a>

## google::protobuf::internal::ExtensionIdentifier::default_value_ref

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1464 · function

```
TypeTraits::ConstType const & google::protobuf::internal::ExtensionIdentifier::default_value_ref() const
```

Границы Ctags · строки 1464–1466

```
1465 Возвращает default_value_
```

<a id="sym-296755"></a>

## google::protobuf::internal::MaybeCreateLazyExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1479 · prototype

```
PROTOBUF_ATTRIBUTE_WEAK ExtensionSet::LazyMessageExtension * google::protobuf::internal::MaybeCreateLazyExtension(Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-296756"></a>

## google::protobuf::LinkExtensionReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set.h, строка 1507 · function

```
void google::protobuf::LinkExtensionReflection(const google::protobuf::internal::ExtensionIdentifier<ExtendeeType,TypeTraitsType,field_type,is_packed> & extension)
```

Передаёт управление internal::StrongReference с аргументами extension. Сам вызов записан как отдельная инструкция.

AST · строки 1507–1511

```
1510 Вызывает internal::StrongReference(extension)
```

<a id="sym-296757"></a>

## google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set_inl.h, строка 43 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseFieldWithExtensionInfo(int number,bool was_packed_on_wire,const ExtensionInfo & extension,InternalMetadata * metadata,const char * ptr,internal::ParseContext * ctx)
```

AST с фрагментами · строки 43–202

```
46 Если (was_packed_on_wire)
47   Выбор ветви — switch (extension.type)
48     Операция — #define HANDLE_TYPE(UPPERCASE, CPP_CAMELCASE) \ case WireFormatLite::TYPE_##UPPERCASE: \ return internal::Packed##CPP_CAMELCASE##Parser( \ MutableRawRepeatedField(number, extension.type, extension.is_packed, \ extension.descriptor), \ ptr, ctx);
54     Вызывает HANDLE_TYPE(INT32, Int32)
55     Вызывает HANDLE_TYPE(INT64, Int64)
56     Вызывает HANDLE_TYPE(UINT32, UInt32)
57     Вызывает HANDLE_TYPE(UINT64, UInt64)
58     Вызывает HANDLE_TYPE(SINT32, SInt32)
59     Вызывает HANDLE_TYPE(SINT64, SInt64)
60     Вызывает HANDLE_TYPE(FIXED32, Fixed32)
61     Вызывает HANDLE_TYPE(FIXED64, Fixed64)
62     Вызывает HANDLE_TYPE(SFIXED32, SFixed32)
63     Вызывает HANDLE_TYPE(SFIXED64, SFixed64)
64     Вызывает HANDLE_TYPE(FLOAT, Float)
65     Вызывает HANDLE_TYPE(DOUBLE, Double)
66     Вызывает HANDLE_TYPE(BOOL, Bool)
67     Операция — #undef HANDLE_TYPE
69     Ветка WireFormatLite::TYPE_ENUM
70       Возвращает internal::PackedEnumParserArg<T>( MutableRawRepeatedField(number, extension.type, extension.is_packed, extension.descriptor), ptr, ctx, extension.enum_validity_check.func, extension.enum_validity_check.arg, metadata, number)
75     Ветка WireFormatLite::TYPE_STRING
76     Ветка WireFormatLite::TYPE_BYTES
77     Ветка WireFormatLite::TYPE_GROUP
78     Ветка WireFormatLite::TYPE_MESSAGE
79       Операция — GOOGLE_LOG(FATAL) << "Non-primitive types can't be packed."
80       Выходит из ближайшего цикла или switch — break;
82 Иначе
83   Выбор ветви — switch (extension.type)
84     Операция — #define HANDLE_VARINT_TYPE(UPPERCASE, CPP_CAMELCASE) \ case WireFormatLite::TYPE_##UPPERCASE: { \ uint64_t value; \ ptr = VarintParse(ptr, &value); \ GOOGLE_PROTOBUF_PARSER_ASSERT(ptr); \ if (extension.is_repeated) { \ Add##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, \ extension.is_packed, value, extension.descriptor); \ } else { \ Set##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, value, \ extension.descriptor); \ } \ } break
98     Вызывает HANDLE_VARINT_TYPE(INT32, Int32)
99     Вызывает HANDLE_VARINT_TYPE(INT64, Int64)
100     Вызывает HANDLE_VARINT_TYPE(UINT32, UInt32)
101     Вызывает HANDLE_VARINT_TYPE(UINT64, UInt64)
102     Вызывает HANDLE_VARINT_TYPE(BOOL, Bool)
103     Операция — #undef HANDLE_VARINT_TYPE
104     Операция — #define HANDLE_SVARINT_TYPE(UPPERCASE, CPP_CAMELCASE, SIZE) \ case WireFormatLite::TYPE_##UPPERCASE: { \ uint64_t val; \ ptr = VarintParse(ptr, &val); \ GOOGLE_PROTOBUF_PARSER_ASSERT(ptr); \ auto value = WireFormatLite::ZigZagDecode##SIZE(val); \ if (extension.is_repeated) { \ Add##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, \ extension.is_packed, value, extension.descriptor); \ } else { \ Set##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, value, \ extension.descriptor); \ } \ } break
119     Вызывает HANDLE_SVARINT_TYPE(SINT32, Int32, 32)
120     Вызывает HANDLE_SVARINT_TYPE(SINT64, Int64, 64)
121     Операция — #undef HANDLE_SVARINT_TYPE
122     Операция — #define HANDLE_FIXED_TYPE(UPPERCASE, CPP_CAMELCASE, CPPTYPE) \ case WireFormatLite::TYPE_##UPPERCASE: { \ auto value = UnalignedLoad<CPPTYPE>(ptr); \ ptr += sizeof(CPPTYPE); \ if (extension.is_repeated) { \ Add##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, \ extension.is_packed, value, extension.descriptor); \ } else { \ Set##CPP_CAMELCASE(number, WireFormatLite::TYPE_##UPPERCASE, value, \ extension.descriptor); \ } \ } break
135     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(FIXED32, UInt32, uint32_t)
135     Операция — ;
136     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(FIXED64, UInt64, uint64_t)
136     Операция — ;
137     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(SFIXED32, Int32, int32_t)
137     Операция — ;
138     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(SFIXED64, Int64, int64_t)
138     Операция — ;
139     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(FLOAT, Float, float)
139     Операция — ;
140     Фрагмент с неоднозначным синтаксисом — HANDLE_FIXED_TYPE(DOUBLE, Double, double)
140     Операция — ;
141     Операция — #undef HANDLE_FIXED_TYPE
143     Ветка WireFormatLite::TYPE_ENUM
144       Объявляет — uint64_t val;
145       Записывает в ptr значение VarintParse(ptr, &val)
146       Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
147       Объявляет — int value = val;
149       Если (!extension.enum_validity_check.func( extension.enum_validity_check.arg, value))
151         Вызывает WriteVarint(number, val, metadata->mutable_unknown_fields<T>())
152       Иначе
152         Если (extension.is_repeated)
153           Вызывает AddEnum(number, WireFormatLite::TYPE_ENUM, extension.is_packed, value, extension.descriptor)
155         Иначе
156           Вызывает SetEnum(number, WireFormatLite::TYPE_ENUM, value, extension.descriptor)
159       Выходит из ближайшего цикла или switch — break;
162     Ветка WireFormatLite::TYPE_BYTES
163     Ветка WireFormatLite::TYPE_STRING
164       Объявляет — std::string* value = extension.is_repeated ? AddString(number, WireFormatLite::TYPE_STRING, extension.descriptor) : MutableString(number, WireFormatLite::TYPE_STRING, extension.descriptor);
170       Объявляет — int size = ReadSize(&ptr);
171       Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
172       Возвращает ctx->ReadString(ptr, size, value)
175     Ветка WireFormatLite::TYPE_GROUP
176       Объявляет — MessageLite* value = extension.is_repeated ? AddMessage(number, WireFormatLite::TYPE_GROUP, *extension.message_info.prototype, extension.descriptor) : MutableMessage(number, WireFormatLite::TYPE_GROUP, *extension.message_info.prototype, extension.descriptor);
184       Объявляет — uint32_t tag = (number << 3) + WireFormatLite::WIRETYPE_START_GROUP;
185       Возвращает ctx->ParseGroup(value, ptr, tag)
188     Ветка WireFormatLite::TYPE_MESSAGE
189       Объявляет — MessageLite* value = extension.is_repeated ? AddMessage(number, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor) : MutableMessage(number, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor);
197       Возвращает ctx->ParseMessage(value, ptr)
201 Возвращает ptr
```

<a id="sym-296758"></a>

## google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/extension_set_inl.h, строка 205 · function

```
const char * google::protobuf::internal::ExtensionSet::ParseMessageSetItemTmpl(const char * ptr,const Msg * extendee,internal::InternalMetadata * metadata,internal::ParseContext * ctx)
```

AST · строки 205–279

```
208 Объявляет — std::string payload;
209 Объявляет — uint32_t type_id;
210 Операция — enum class State { kNoTag, kHasType, kHasPayload, kDone }
211 Объявляет — State state = State::kNoTag;
213 Цикл с условием — while (!ctx->Done(&ptr))
214   Объявляет — uint32_t tag = static_cast<uint8_t>(*ptr++);
215   Если (tag == WireFormatLite::kMessageSetTypeIdTag)
216     Объявляет — uint64_t tmp;
217     Записывает в ptr значение ParseBigVarint(ptr, &tmp)
218     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
219     Если (state == State::kNoTag)
220       Записывает в type_id значение tmp
221       Записывает в state значение State::kHasType
222     Иначе
222       Если (state == State::kHasPayload)
223         Записывает в type_id значение tmp
224         Объявляет — ExtensionInfo extension;
225         Объявляет — bool was_packed_on_wire;
226         Если (!FindExtension(2, type_id, extendee, ctx, &extension, &was_packed_on_wire))
228           Вызывает WriteLengthDelimited(type_id, payload, metadata->mutable_unknown_fields<T>())
230         Иначе
231           Объявляет — MessageLite* value = extension.is_repeated ? AddMessage(type_id, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor) : MutableMessage(type_id, WireFormatLite::TYPE_MESSAGE, *extension.message_info.prototype, extension.descriptor);
240           Объявляет — const char* p;
243           Объявляет — ParseContext tmp_ctx(ctx->depth(), false, &p, payload);
244           Записывает в tmp_ctx.data().pool значение ctx->data().pool
245           Записывает в tmp_ctx.data().factory значение ctx->data().factory
246           Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(value->_InternalParse(p, &tmp_ctx) && tmp_ctx.EndedAtLimit())
249         Записывает в state значение State::kDone
251   Иначе
251     Если (tag == WireFormatLite::kMessageSetMessageTag)
252       Если (state == State::kHasType)
253         Записывает в ptr значение ParseFieldMaybeLazily(static_cast<uint64_t>(type_id) * 8 + 2, ptr, extendee, metadata, ctx)
255         Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr != nullptr)
256         Записывает в state значение State::kDone
257       Иначе
258         Объявляет — std::string tmp;
259         Объявляет — int32_t size = ReadSize(&ptr);
260         Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
261         Записывает в ptr значение ctx->ReadString(ptr, size, &tmp)
262         Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
263         Если (state == State::kNoTag)
264           Записывает в payload значение std::move(tmp)
265           Записывает в state значение State::kHasPayload
268     Иначе
269       Записывает в ptr значение ReadTag(ptr - 1, &tag)
270       Если (tag == 0 || (tag & 7) == 4)
271         Вызывает ctx->SetLastTag(tag)
272         Возвращает ptr
274       Записывает в ptr значение ParseField(tag, ptr, extendee, metadata, ctx)
275       Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
278 Возвращает ptr
```

<a id="sym-296759"></a>

## google::protobuf::NoOpAccessListener::NoOpAccessListener

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 60 · function

```
google::protobuf::NoOpAccessListener::NoOpAccessListener(StringPiece (* name_extractor)())
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-296760"></a>

## google::protobuf::NoOpAccessListener::OnSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 64 · function

```
void google::protobuf::NoOpAccessListener::OnSerialize(const MessageLite * msg)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-296761"></a>

## google::protobuf::NoOpAccessListener::OnDeserialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 65 · function

```
void google::protobuf::NoOpAccessListener::OnDeserialize(const MessageLite * msg)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-296762"></a>

## google::protobuf::NoOpAccessListener::OnByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 66 · function

```
void google::protobuf::NoOpAccessListener::OnByteSize(const MessageLite * msg)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-296763"></a>

## google::protobuf::NoOpAccessListener::OnMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 67 · function

```
void google::protobuf::NoOpAccessListener::OnMergeFrom(const MessageLite * to,const MessageLite * from)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-296764"></a>

## google::protobuf::NoOpAccessListener::OnGetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 71 · function

```
void google::protobuf::NoOpAccessListener::OnGetMetadata()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-296765"></a>

## google::protobuf::NoOpAccessListener::OnAdd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 89 · function

```
void google::protobuf::NoOpAccessListener::OnAdd(const MessageLite * msg,const void * field)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-296766"></a>

## google::protobuf::NoOpAccessListener::OnAddMutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 93 · function

```
void google::protobuf::NoOpAccessListener::OnAddMutable(const MessageLite * msg,const void * field)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-296767"></a>

## google::protobuf::NoOpAccessListener::OnGet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 97 · function

```
void google::protobuf::NoOpAccessListener::OnGet(const MessageLite * msg,const void * field)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-296768"></a>

## google::protobuf::NoOpAccessListener::OnClear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 101 · function

```
void google::protobuf::NoOpAccessListener::OnClear(const MessageLite * msg,const void * field)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-296769"></a>

## google::protobuf::NoOpAccessListener::OnHas

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 105 · function

```
void google::protobuf::NoOpAccessListener::OnHas(const MessageLite * msg,const void * field)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-296770"></a>

## google::protobuf::NoOpAccessListener::OnList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 109 · function

```
void google::protobuf::NoOpAccessListener::OnList(const MessageLite * msg,const void * field)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-296771"></a>

## google::protobuf::NoOpAccessListener::OnMutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 113 · function

```
void google::protobuf::NoOpAccessListener::OnMutable(const MessageLite * msg,const void * field)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-296772"></a>

## google::protobuf::NoOpAccessListener::OnMutableList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 117 · function

```
void google::protobuf::NoOpAccessListener::OnMutableList(const MessageLite * msg,const void * field)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-296773"></a>

## google::protobuf::NoOpAccessListener::OnRelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 121 · function

```
void google::protobuf::NoOpAccessListener::OnRelease(const MessageLite * msg,const void * field)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-296774"></a>

## google::protobuf::NoOpAccessListener::OnSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 125 · function

```
void google::protobuf::NoOpAccessListener::OnSet(const MessageLite * msg,const void * field)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-296775"></a>

## google::protobuf::NoOpAccessListener::OnSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 129 · function

```
void google::protobuf::NoOpAccessListener::OnSize(const MessageLite * msg,const void * field)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-296776"></a>

## google::protobuf::NoOpAccessListener::OnHasExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 131 · function

```
void google::protobuf::NoOpAccessListener::OnHasExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-296777"></a>

## google::protobuf::NoOpAccessListener::OnClearExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 134 · function

```
void google::protobuf::NoOpAccessListener::OnClearExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 134–135

```
135 Пустое тело функции.
```

<a id="sym-296778"></a>

## google::protobuf::NoOpAccessListener::OnExtensionSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 136 · function

```
void google::protobuf::NoOpAccessListener::OnExtensionSize(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 136–137

```
137 Пустое тело функции.
```

<a id="sym-296779"></a>

## google::protobuf::NoOpAccessListener::OnGetExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 138 · function

```
void google::protobuf::NoOpAccessListener::OnGetExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 138–139

```
139 Пустое тело функции.
```

<a id="sym-296780"></a>

## google::protobuf::NoOpAccessListener::OnMutableExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 140 · function

```
void google::protobuf::NoOpAccessListener::OnMutableExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-296781"></a>

## google::protobuf::NoOpAccessListener::OnSetExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 142 · function

```
void google::protobuf::NoOpAccessListener::OnSetExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 142–143

```
143 Пустое тело функции.
```

<a id="sym-296782"></a>

## google::protobuf::NoOpAccessListener::OnReleaseExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 144 · function

```
void google::protobuf::NoOpAccessListener::OnReleaseExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 144–145

```
145 Пустое тело функции.
```

<a id="sym-296783"></a>

## google::protobuf::NoOpAccessListener::OnAddExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 146 · function

```
void google::protobuf::NoOpAccessListener::OnAddExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 146–147

```
147 Пустое тело функции.
```

<a id="sym-296784"></a>

## google::protobuf::NoOpAccessListener::OnAddMutableExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 148 · function

```
void google::protobuf::NoOpAccessListener::OnAddMutableExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 148–149

```
149 Пустое тело функции.
```

<a id="sym-296785"></a>

## google::protobuf::NoOpAccessListener::OnListExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 150 · function

```
void google::protobuf::NoOpAccessListener::OnListExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 150–151

```
151 Пустое тело функции.
```

<a id="sym-296786"></a>

## google::protobuf::NoOpAccessListener::OnMutableListExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_access_listener.h, строка 152 · function

```
void google::protobuf::NoOpAccessListener::OnMutableListExtension(const MessageLite * msg,int extension_tag,const void * field)
```

AST · строки 152–153

```
153 Пустое тело функции.
```

<a id="sym-296787"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 53 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::FieldMask * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-296788"></a>

## FieldMask::FieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 62 · function

```
FieldMask::FieldMask()
```

AST · строки 62–62

```
62 Инициализирует — : FieldMask(nullptr)
62 Пустое тело функции.
```

<a id="sym-296789"></a>

## FieldMask::FieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 64 · prototype

```
PROTOBUF_CONSTEXPR FieldMask::FieldMask(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-296790"></a>

## FieldMask::FieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 66 · prototype

```
FieldMask::FieldMask(const FieldMask & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296791"></a>

## FieldMask::FieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 67 · function

```
FieldMask::FieldMask(FieldMask && from)
```

AST · строки 67–70

```
68 Инициализирует — : FieldMask()
69 Записывает в *this значение ::std::move(from)
```

<a id="sym-296792"></a>

## FieldMask::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 72 · function

```
FieldMask & FieldMask::operator =(const FieldMask & from)
```

Границы Ctags · строки 72–75

```
73 Вызывает CopyFrom(from)
74 Возвращает *this
```

<a id="sym-296793"></a>

## FieldMask::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 76 · function

```
FieldMask & FieldMask::operator =(FieldMask && from)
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

<a id="sym-296794"></a>

## FieldMask::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 90 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * FieldMask::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает GetDescriptor()
```

<a id="sym-296795"></a>

## FieldMask::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 93 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * FieldMask::GetDescriptor()
```

AST · строки 93–95

```
94 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-296796"></a>

## FieldMask::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 96 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * FieldMask::GetReflection()
```

AST · строки 96–98

```
97 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-296797"></a>

## FieldMask::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 99 · function

```
const FieldMask & FieldMask::default_instance()
```

Границы Ctags · строки 99–101

```
100 Возвращает *internal_default_instance()
```

<a id="sym-296798"></a>

## FieldMask::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 102 · function

```
const FieldMask * FieldMask::internal_default_instance()
```

AST · строки 102–105

```
103 Возвращает reinterpret_cast<const FieldMask*>( &_FieldMask_default_instance_)
```

<a id="sym-296799"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 109 · function

```
void swap(FieldMask & a,FieldMask & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает a.Swap(&b)
```

<a id="sym-296800"></a>

## FieldMask::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 112 · function

```
void FieldMask::Swap(FieldMask * other)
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

<a id="sym-296801"></a>

## FieldMask::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 125 · function

```
void FieldMask::UnsafeArenaSwap(FieldMask * other)
```

AST · строки 125–129

```
126 Если (other == this)
126   Завершает вызов без значения
127 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
128 Вызывает InternalSwap(other)
```

<a id="sym-296802"></a>

## FieldMask::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 133 · function

```
FieldMask * FieldMask::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 133–135

```
134 Возвращает CreateMaybeMessage<FieldMask>(arena)
```

<a id="sym-296803"></a>

## FieldMask::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 137 · prototype

```
void FieldMask::CopyFrom(const FieldMask & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 73](symbols-0297.md#sym-296792) · [строка 85](symbols-0297.md#sym-296793)

<a id="sym-296804"></a>

## FieldMask::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 139 · prototype

```
void FieldMask::MergeFrom(const FieldMask & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296805"></a>

## FieldMask::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 141 · prototype

```
void FieldMask::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296806"></a>

## FieldMask::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 143 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void FieldMask::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-296807"></a>

## FieldMask::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 144 · prototype

```
bool FieldMask::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296808"></a>

## FieldMask::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 146 · prototype

```
size_t FieldMask::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296809"></a>

## FieldMask::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 147 · prototype

```
const char * FieldMask::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-296810"></a>

## FieldMask::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 148 · prototype

```
uint8_t * FieldMask::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296811"></a>

## FieldMask::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 150 · function

```
int FieldMask::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает _cached_size_.Get()
```

<a id="sym-296812"></a>

## FieldMask::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 153 · prototype

```
void FieldMask::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-296813"></a>

## FieldMask::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 154 · prototype

```
void FieldMask::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-296814"></a>

## FieldMask::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 155 · prototype

```
void FieldMask::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296815"></a>

## FieldMask::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 156 · prototype

```
void FieldMask::InternalSwap(FieldMask * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-0297.md#sym-296793) · [строка 128](symbols-0297.md#sym-296801)

<a id="sym-296816"></a>

## FieldMask::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 160 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece FieldMask::FullMessageName()
```

AST · строки 160–162

```
161 Возвращает "google.protobuf.FieldMask"
```

<a id="sym-296817"></a>

## FieldMask::FieldMask

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 164 · prototype

```
FieldMask::FieldMask(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-296818"></a>

## FieldMask::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 169 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * FieldMask::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296819"></a>

## FieldMask::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 171 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata FieldMask::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296820"></a>

## FieldMask::paths_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 181 · prototype

```
int FieldMask::paths_size() const
```

[Разбор связанной реализации](symbols-0297.md#sym-296839)

Комментарий исходника

```
repeated string paths = 1;
```

<a id="sym-296821"></a>

## FieldMask::_internal_paths_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 183 · prototype

```
int FieldMask::_internal_paths_size() const
```

[Разбор связанной реализации](symbols-0297.md#sym-296838)

<a id="sym-296822"></a>

## FieldMask::clear_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 185 · prototype

```
void FieldMask::clear_paths()
```

[Разбор связанной реализации](symbols-0297.md#sym-296840)

<a id="sym-296823"></a>

## FieldMask::paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 186 · prototype

```
const std::string & FieldMask::paths(int index) const
```

[Разбор связанной реализации](symbols-0297.md#sym-296843)

<a id="sym-296824"></a>

## FieldMask::mutable_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 187 · prototype

```
std::string * FieldMask::mutable_paths(int index)
```

[Разбор связанной реализации](symbols-0297.md#sym-296844)

<a id="sym-296825"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 188 · prototype

```
void FieldMask::set_paths(int index,const std::string & value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296845)

<a id="sym-296826"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 189 · prototype

```
void FieldMask::set_paths(int index,std::string && value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296846)

<a id="sym-296827"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 190 · prototype

```
void FieldMask::set_paths(int index,const char * value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296847)

<a id="sym-296828"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 191 · prototype

```
void FieldMask::set_paths(int index,const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0297.md#sym-296848)

<a id="sym-296829"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 192 · prototype

```
std::string * FieldMask::add_paths()
```

[Разбор связанной реализации](symbols-0297.md#sym-296841)

<a id="sym-296830"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 193 · prototype

```
void FieldMask::add_paths(const std::string & value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296850)

<a id="sym-296831"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 194 · prototype

```
void FieldMask::add_paths(std::string && value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296851)

<a id="sym-296832"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 195 · prototype

```
void FieldMask::add_paths(const char * value)
```

[Разбор связанной реализации](symbols-0297.md#sym-296852)

<a id="sym-296833"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 196 · prototype

```
void FieldMask::add_paths(const char * value,size_t size)
```

[Разбор связанной реализации](symbols-0297.md#sym-296853)

<a id="sym-296834"></a>

## FieldMask::paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 197 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & FieldMask::paths() const
```

[Разбор связанной реализации](symbols-0297.md#sym-296854)

<a id="sym-296835"></a>

## FieldMask::mutable_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 198 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * FieldMask::mutable_paths()
```

[Разбор связанной реализации](symbols-0297.md#sym-296855)

<a id="sym-296836"></a>

## FieldMask::_internal_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 200 · prototype

```
const std::string & FieldMask::_internal_paths(int index) const
```

[Разбор связанной реализации](symbols-0297.md#sym-296842)

<a id="sym-296837"></a>

## FieldMask::_internal_add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 201 · prototype

```
std::string * FieldMask::_internal_add_paths()
```

[Разбор связанной реализации](symbols-0297.md#sym-296849)

<a id="sym-296838"></a>

## FieldMask::_internal_paths_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 227 · function

```
int FieldMask::_internal_paths_size() const
```

Возвращает результат paths_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
228 Возвращает paths_.size()
```

<a id="sym-296839"></a>

## FieldMask::paths_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 230 · function

```
int FieldMask::paths_size() const
```

Возвращает результат _internal_paths_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–232

```
231 Возвращает _internal_paths_size()
```

<a id="sym-296840"></a>

## FieldMask::clear_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 233 · function

```
void FieldMask::clear_paths()
```

Передаёт управление paths_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–235

```
234 Вызывает paths_.Clear()
```

<a id="sym-296841"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 236 · function

```
std::string * FieldMask::add_paths()
```

AST · строки 236–240

```
237 Объявляет — std::string* _s = _internal_add_paths();
239 Возвращает _s
```

<a id="sym-296842"></a>

## FieldMask::_internal_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 241 · function

```
const std::string & FieldMask::_internal_paths(int index) const
```

Возвращает результат paths_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–243

```
242 Возвращает paths_.Get(index)
```

<a id="sym-296843"></a>

## FieldMask::paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 244 · function

```
const std::string & FieldMask::paths(int index) const
```

Возвращает результат _internal_paths с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–247

```
246 Возвращает _internal_paths(index)
```

<a id="sym-296844"></a>

## FieldMask::mutable_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 248 · function

```
std::string * FieldMask::mutable_paths(int index)
```

Возвращает результат paths_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает paths_.Mutable(index)
```

<a id="sym-296845"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 252 · function

```
void FieldMask::set_paths(int index,const std::string & value)
```

AST · строки 252–255

```
253 Вызывает paths_.Mutable(index)->assign(value)
```

<a id="sym-296846"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 256 · function

```
void FieldMask::set_paths(int index,std::string && value)
```

AST · строки 256–259

```
257 Вызывает paths_.Mutable(index)->assign(std::move(value))
```

<a id="sym-296847"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 260 · function

```
void FieldMask::set_paths(int index,const char * value)
```

AST · строки 260–264

```
261 Вызывает GOOGLE_DCHECK(value != nullptr)
262 Вызывает paths_.Mutable(index)->assign(value)
```

<a id="sym-296848"></a>

## FieldMask::set_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 265 · function

```
void FieldMask::set_paths(int index,const char * value,size_t size)
```

AST · строки 265–269

```
266 Вызывает paths_.Mutable(index)->assign( reinterpret_cast<const char*>(value), size)
```

<a id="sym-296849"></a>

## FieldMask::_internal_add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 270 · function

```
std::string * FieldMask::_internal_add_paths()
```

Возвращает результат paths_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–272

```
271 Возвращает paths_.Add()
```

<a id="sym-296850"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 273 · function

```
void FieldMask::add_paths(const std::string & value)
```

AST · строки 273–276

```
274 Вызывает paths_.Add()->assign(value)
```

<a id="sym-296851"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 277 · function

```
void FieldMask::add_paths(std::string && value)
```

AST · строки 277–280

```
278 Вызывает paths_.Add(std::move(value))
```

<a id="sym-296852"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 281 · function

```
void FieldMask::add_paths(const char * value)
```

AST · строки 281–285

```
282 Вызывает GOOGLE_DCHECK(value != nullptr)
283 Вызывает paths_.Add()->assign(value)
```

<a id="sym-296853"></a>

## FieldMask::add_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 286 · function

```
void FieldMask::add_paths(const char * value,size_t size)
```

AST · строки 286–289

```
287 Вызывает paths_.Add()->assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-296854"></a>

## FieldMask::paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 291 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & FieldMask::paths() const
```

AST · строки 291–294

```
293 Возвращает paths_
```

<a id="sym-296855"></a>

## FieldMask::mutable_paths

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/field_mask.pb.h, строка 296 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * FieldMask::mutable_paths()
```

Применяет унарный оператор & к paths_ и возвращает результат.

AST · строки 296–299

```
298 Возвращает &paths_
```

<a id="sym-296856"></a>

## google::protobuf::GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_enum_reflection.h, строка 69 · prototype

```
const EnumDescriptor * google::protobuf::GetEnumDescriptor()
```

Комментарий исходника

```
Returns the EnumDescriptor for enum type E, which must be a
proto-declared enum type.  Code generated by the protocol compiler
will include specializations of this template for each enum type declared.
```

<a id="sym-296857"></a>

## google::protobuf::internal::ParseNamedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_enum_reflection.h, строка 76 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::ParseNamedEnum(const EnumDescriptor * descriptor,ConstStringParam name,int * value)
```

Комментарий исходника

```
Helper for EnumType_Parse functions: try to parse the string 'name' as
an enum name of the given type, returning true and filling in value on
success, or returning false and leaving value unchanged on failure.
```

<a id="sym-296858"></a>

## google::protobuf::internal::ParseNamedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_enum_reflection.h, строка 80 · function

```
bool google::protobuf::internal::ParseNamedEnum(const EnumDescriptor * descriptor,ConstStringParam name,EnumType * value)
```

AST · строки 80–86

```
82 Объявляет — int tmp;
83 Если (!ParseNamedEnum(descriptor, name, &tmp))
83   Возвращает false
84 Записывает в *value значение static_cast<EnumType>(tmp)
85 Возвращает true
```

<a id="sym-296859"></a>

## google::protobuf::internal::NameOfEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_enum_reflection.h, строка 91 · prototype

```
PROTOBUF_EXPORT const std::string & google::protobuf::internal::NameOfEnum(const EnumDescriptor * descriptor,int value)
```

Комментарий исходника

```
Just a wrapper around printing the name of a value. The main point of this
function is not to be inlined, so that you can do this without including
descriptor.h.
```

<a id="sym-296860"></a>

## google::protobuf::internal::LookUpEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_enum_util.h, строка 66 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::LookUpEnumValue(const EnumEntry * enums,size_t size,StringPiece name,int * value)
```

Комментарий исходника

```
Looks up a numeric enum value given the string name.
```

<a id="sym-296861"></a>

## google::protobuf::internal::LookUpEnumName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_enum_util.h, строка 70 · prototype

```
PROTOBUF_EXPORT int google::protobuf::internal::LookUpEnumName(const EnumEntry * enums,const int * sorted_indices,size_t size,int value)
```

Комментарий исходника

```
Looks up an enum name given the numeric value.
```

<a id="sym-296862"></a>

## google::protobuf::internal::InitializeEnumStrings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_enum_util.h, строка 75 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InitializeEnumStrings(const EnumEntry * enums,const int * sorted_indices,size_t size,internal::ExplicitlyConstructed<std::string> * enum_strings)
```

Комментарий исходника

```
Initializes the list of enum names in std::string form.
```

<a id="sym-296863"></a>

## google::protobuf::internal::ZeroFieldsBase::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 55 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void google::protobuf::internal::ZeroFieldsBase::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-296864"></a>

## google::protobuf::internal::ZeroFieldsBase::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 56 · function

```
bool google::protobuf::internal::ZeroFieldsBase::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-296865"></a>

## google::protobuf::internal::ZeroFieldsBase::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 57 · prototype

```
size_t google::protobuf::internal::ZeroFieldsBase::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-296866"></a>

## google::protobuf::internal::ZeroFieldsBase::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 58 · function

```
int google::protobuf::internal::ZeroFieldsBase::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает _cached_size_.Get()
```

<a id="sym-296867"></a>

## google::protobuf::internal::ZeroFieldsBase::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 59 · prototype

```
const char * google::protobuf::internal::ZeroFieldsBase::_InternalParse(const char * ptr,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-296868"></a>

## google::protobuf::internal::ZeroFieldsBase::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 61 · prototype

```
::uint8_t * google::protobuf::internal::ZeroFieldsBase::_InternalSerialize(::uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-296869"></a>

## google::protobuf::internal::ZeroFieldsBase::ZeroFieldsBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 65 · function

```
google::protobuf::internal::ZeroFieldsBase::ZeroFieldsBase()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-296870"></a>

## google::protobuf::internal::ZeroFieldsBase::ZeroFieldsBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 66 · function

```
google::protobuf::internal::ZeroFieldsBase::ZeroFieldsBase(Arena * arena,bool is_message_owned)
```

AST · строки 66–67

```
67 Инициализирует — : Message(arena, is_message_owned)
67 Пустое тело функции.
```

<a id="sym-296871"></a>

## google::protobuf::internal::ZeroFieldsBase::ZeroFieldsBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 68 · prototype

```
google::protobuf::internal::ZeroFieldsBase::ZeroFieldsBase(const ZeroFieldsBase &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-296872"></a>

## google::protobuf::internal::ZeroFieldsBase::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 69 · prototype

```
ZeroFieldsBase & google::protobuf::internal::ZeroFieldsBase::operator =(const ZeroFieldsBase &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-296873"></a>

## google::protobuf::internal::ZeroFieldsBase::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 72 · function

```
void google::protobuf::internal::ZeroFieldsBase::SetCachedSize(int size) const
```

Передаёт управление _cached_size_.Set с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает _cached_size_.Set(size)
```

<a id="sym-296874"></a>

## google::protobuf::internal::ZeroFieldsBase::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 74 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::MergeImpl(Message * to,const Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296875"></a>

## google::protobuf::internal::ZeroFieldsBase::CopyImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 75 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::CopyImpl(Message * to,const Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-296876"></a>

## google::protobuf::internal::ZeroFieldsBase::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_bases.h, строка 76 · prototype

```
void google::protobuf::internal::ZeroFieldsBase::InternalSwap(ZeroFieldsBase * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-296877"></a>

## google::protobuf::internal::ReflectionSchema::GetObjectSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 124 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetObjectSize() const
```

AST · строки 124–124

```
124 Возвращает static_cast<uint32_t>(object_size_)
```

<a id="sym-296878"></a>

## google::protobuf::internal::ReflectionSchema::InRealOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 126 · function

```
bool google::protobuf::internal::ReflectionSchema::InRealOneof(const FieldDescriptor * field) const
```

AST · строки 126–129

```
127 Возвращает field->containing_oneof() && !field->containing_oneof()->is_synthetic()
```

<a id="sym-296879"></a>

## google::protobuf::internal::ReflectionSchema::GetFieldOffsetNonOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 133 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetFieldOffsetNonOneof(const FieldDescriptor * field) const
```

AST · строки 133–136

```
134 Вызывает GOOGLE_DCHECK(!InRealOneof(field))
135 Возвращает OffsetValue(offsets_[field->index()], field->type())
```

<a id="sym-296880"></a>

## google::protobuf::internal::ReflectionSchema::GetFieldOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 139 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetFieldOffset(const FieldDescriptor * field) const
```

AST · строки 139–148

```
140 Если (InRealOneof(field))
141   Объявляет — size_t offset = static_cast<size_t>(field->containing_type()->field_count()) + field->containing_oneof()->index();
144   Возвращает OffsetValue(offsets_[offset], field->type())
145 Иначе
146   Возвращает GetFieldOffsetNonOneof(field)
```

<a id="sym-296881"></a>

## google::protobuf::internal::ReflectionSchema::IsFieldInlined

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 150 · function

```
bool google::protobuf::internal::ReflectionSchema::IsFieldInlined(const FieldDescriptor * field) const
```

AST · строки 150–152

```
151 Возвращает Inlined(offsets_[field->index()], field->type())
```

<a id="sym-296882"></a>

## google::protobuf::internal::ReflectionSchema::GetOneofCaseOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 154 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetOneofCaseOffset(const OneofDescriptor * oneof_descriptor) const
```

AST · строки 154–159

```
155 Возвращает static_cast<uint32_t>(oneof_case_offset_) + static_cast<uint32_t>( static_cast<size_t>(oneof_descriptor->index()) * sizeof(uint32_t))
```

<a id="sym-296883"></a>

## google::protobuf::internal::ReflectionSchema::HasHasbits

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 161 · function

```
bool google::protobuf::internal::ReflectionSchema::HasHasbits() const
```

Результат определяет оператор != для левого операнда has_bits_offset_ и правого операнда -1.

AST · строки 161–161

```
161 Возвращает has_bits_offset_ != -1
```

<a id="sym-296884"></a>

## google::protobuf::internal::ReflectionSchema::HasBitIndex

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 164 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::HasBitIndex(const FieldDescriptor * field) const
```

AST · строки 164–168

```
165 Если (has_bits_offset_ == -1)
165   Возвращает static_cast<uint32_t>(-1)
166 Вызывает GOOGLE_DCHECK(HasHasbits())
167 Возвращает has_bit_indices_[field->index()]
```

<a id="sym-296885"></a>

## google::protobuf::internal::ReflectionSchema::HasBitsOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 171 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::HasBitsOffset() const
```

AST · строки 171–174

```
172 Вызывает GOOGLE_DCHECK(HasHasbits())
173 Возвращает static_cast<uint32_t>(has_bits_offset_)
```

<a id="sym-296886"></a>

## google::protobuf::internal::ReflectionSchema::HasInlinedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 176 · function

```
bool google::protobuf::internal::ReflectionSchema::HasInlinedString() const
```

Результат определяет оператор != для левого операнда inlined_string_donated_offset_ и правого операнда -1.

AST · строки 176–176

```
176 Возвращает inlined_string_donated_offset_ != -1
```

<a id="sym-296887"></a>

## google::protobuf::internal::ReflectionSchema::InlinedStringIndex

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 180 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::InlinedStringIndex(const FieldDescriptor * field) const
```

AST · строки 180–183

```
181 Вызывает GOOGLE_DCHECK(HasInlinedString())
182 Возвращает inlined_string_indices_[field->index()]
```

<a id="sym-296888"></a>

## google::protobuf::internal::ReflectionSchema::InlinedStringDonatedOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 186 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::InlinedStringDonatedOffset() const
```

AST · строки 186–189

```
187 Вызывает GOOGLE_DCHECK(HasInlinedString())
188 Возвращает static_cast<uint32_t>(inlined_string_donated_offset_)
```

<a id="sym-296889"></a>

## google::protobuf::internal::ReflectionSchema::GetMetadataOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 195 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetMetadataOffset() const
```

AST · строки 195–197

```
196 Возвращает static_cast<uint32_t>(metadata_offset_)
```

<a id="sym-296890"></a>

## google::protobuf::internal::ReflectionSchema::HasExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 200 · function

```
bool google::protobuf::internal::ReflectionSchema::HasExtensionSet() const
```

Результат определяет оператор != для левого операнда extensions_offset_ и правого операнда -1.

AST · строки 200–200

```
200 Возвращает extensions_offset_ != -1
```

<a id="sym-296891"></a>

## google::protobuf::internal::ReflectionSchema::GetExtensionSetOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 203 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::GetExtensionSetOffset() const
```

AST · строки 203–206

```
204 Вызывает GOOGLE_DCHECK(HasExtensionSet())
205 Возвращает static_cast<uint32_t>(extensions_offset_)
```

<a id="sym-296892"></a>

## google::protobuf::internal::ReflectionSchema::GetWeakFieldMapOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 210 · function

```
int google::protobuf::internal::ReflectionSchema::GetWeakFieldMapOffset() const
```

AST · строки 210–210

```
210 Возвращает weak_field_map_offset_
```

<a id="sym-296893"></a>

## google::protobuf::internal::ReflectionSchema::IsDefaultInstance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 212 · function

```
bool google::protobuf::internal::ReflectionSchema::IsDefaultInstance(const Message & message) const
```

AST · строки 212–214

```
213 Возвращает &message == default_instance_
```

<a id="sym-296894"></a>

## google::protobuf::internal::ReflectionSchema::GetFieldDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 218 · function

```
const void * google::protobuf::internal::ReflectionSchema::GetFieldDefault(const FieldDescriptor * field) const
```

AST · строки 218–221

```
219 Возвращает reinterpret_cast<const uint8_t*>(default_instance_) + OffsetValue(offsets_[field->index()], field->type())
```

<a id="sym-296895"></a>

## google::protobuf::internal::ReflectionSchema::IsEagerlyVerifiedLazyField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 224 · function

```
bool google::protobuf::internal::ReflectionSchema::IsEagerlyVerifiedLazyField(const FieldDescriptor * field) const
```

AST · строки 224–228

```
225 Вызывает GOOGLE_DCHECK_EQ(field->type(), FieldDescriptor::TYPE_MESSAGE)
226 Операция — (void)field
227 Возвращает false
```

<a id="sym-296896"></a>

## google::protobuf::internal::ReflectionSchema::IsFieldStripped

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 230 · function

```
bool google::protobuf::internal::ReflectionSchema::IsFieldStripped(const FieldDescriptor * field) const
```

AST · строки 230–233

```
231 Операция — (void)field
232 Возвращает false
```

<a id="sym-296897"></a>

## google::protobuf::internal::ReflectionSchema::IsMessageStripped

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 235 · function

```
bool google::protobuf::internal::ReflectionSchema::IsMessageStripped(const Descriptor * descriptor) const
```

AST · строки 235–238

```
236 Операция — (void)descriptor
237 Возвращает false
```

<a id="sym-296898"></a>

## google::protobuf::internal::ReflectionSchema::HasWeakFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 241 · function

```
bool google::protobuf::internal::ReflectionSchema::HasWeakFields() const
```

Результат определяет оператор > для левого операнда weak_field_map_offset_ и правого операнда 0.

AST · строки 241–241

```
241 Возвращает weak_field_map_offset_ > 0
```

<a id="sym-296899"></a>

## google::protobuf::internal::ReflectionSchema::OffsetValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 263 · function

```
uint32_t google::protobuf::internal::ReflectionSchema::OffsetValue(uint32_t v,FieldDescriptor::Type type)
```

AST · строки 263–270

```
264 Если (type == FieldDescriptor::TYPE_MESSAGE || type == FieldDescriptor::TYPE_STRING || type == FieldDescriptor::TYPE_BYTES)
267   Возвращает v & 0xFFFFFFFEu
269 Возвращает v
```

<a id="sym-296900"></a>

## google::protobuf::internal::ReflectionSchema::Inlined

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 272 · function

```
bool google::protobuf::internal::ReflectionSchema::Inlined(uint32_t v,FieldDescriptor::Type type)
```

AST · строки 272–280

```
273 Если (type == FieldDescriptor::TYPE_STRING || type == FieldDescriptor::TYPE_BYTES)
275   Возвращает (v & 1u) != 0u
276 Иначе
278   Возвращает false
```

<a id="sym-296901"></a>

## google::protobuf::internal::AssignDescriptors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 330 · prototype

```
void PROTOBUF_EXPORT google::protobuf::internal::AssignDescriptors(const DescriptorTable * table,bool eager=false)
```

Комментарий исходника

```
AssignDescriptors() pulls the compiled FileDescriptor from the DescriptorPool
and uses it to populate all of the global variables which store pointers to
the descriptor objects.  It also constructs the reflection objects.  It is
called the first time anyone calls descriptor() or GetReflection() on one of
the types defined in the file.  AssignDescriptors() is thread-safe.
```

<a id="sym-296902"></a>

## google::protobuf::internal::AssignDescriptors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 337 · prototype

```
Metadata PROTOBUF_EXPORT google::protobuf::internal::AssignDescriptors(const DescriptorTable * (* table)(),internal::once_flag * once,const Metadata & metadata)
```

Комментарий исходника

```
Overload used to implement GetMetadataStatic in the generated code.
See comments in compiler/cpp/internal/file.cc as to why.
It takes a `Metadata` and returns it to allow for tail calls and reduce
binary size.
```

<a id="sym-296903"></a>

## google::protobuf::internal::UnknownFieldSetSerializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 342 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::UnknownFieldSetSerializer(const uint8_t * base,uint32_t offset,uint32_t tag,uint32_t has_offset,io::CodedOutputStream * output)
```

Комментарий исходника

```
These cannot be in lite so we put them in the reflection.
```

<a id="sym-296904"></a>

## google::protobuf::internal::AddDescriptorsRunner::AddDescriptorsRunner

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_reflection.h, строка 348 · prototype

```
google::protobuf::internal::AddDescriptorsRunner::AddDescriptorsRunner(const DescriptorTable * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-296905"></a>

## google::protobuf::internal::TcFieldData::TcFieldData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 55 · function

```
google::protobuf::internal::TcFieldData::TcFieldData()
```

AST · строки 55–55

```
55 Инициализирует — : data(0)
55 Пустое тело функции.
```

<a id="sym-296906"></a>

## google::protobuf::internal::TcFieldData::TcFieldData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 58 · function

```
google::protobuf::internal::TcFieldData::TcFieldData(uint16_t coded_tag,uint8_t hasbit_idx,uint8_t aux_idx,uint16_t offset)
```

AST · строки 58–63

```
60 Инициализирует — : data(uint64_t{offset} << 48 | // uint64_t{aux_idx} << 24 | // uint64_t{hasbit_idx} << 16 | // uint64_t{coded_tag})
63 Пустое тело функции.
```

<a id="sym-296907"></a>

## google::protobuf::internal::TcFieldData::coded_tag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 81 · function

```
TagType google::protobuf::internal::TcFieldData::coded_tag() const
```

AST · строки 81–83

```
82 Возвращает static_cast<TagType>(data)
```

<a id="sym-296908"></a>

## google::protobuf::internal::TcFieldData::hasbit_idx

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 84 · function

```
uint8_t google::protobuf::internal::TcFieldData::hasbit_idx() const
```

AST · строки 84–84

```
84 Возвращает static_cast<uint8_t>(data >> 16)
```

<a id="sym-296909"></a>

## google::protobuf::internal::TcFieldData::aux_idx

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 85 · function

```
uint8_t google::protobuf::internal::TcFieldData::aux_idx() const
```

AST · строки 85–85

```
85 Возвращает static_cast<uint8_t>(data >> 24)
```

<a id="sym-296910"></a>

## google::protobuf::internal::TcFieldData::offset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 86 · function

```
uint16_t google::protobuf::internal::TcFieldData::offset() const
```

AST · строки 86–86

```
86 Возвращает static_cast<uint16_t>(data >> 48)
```

<a id="sym-296911"></a>

## google::protobuf::internal::TcFieldData::tag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 100 · function

```
uint32_t google::protobuf::internal::TcFieldData::tag() const
```

AST · строки 100–100

```
100 Возвращает static_cast<uint32_t>(data)
```

<a id="sym-296912"></a>

## google::protobuf::internal::TcFieldData::entry_offset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 101 · function

```
uint32_t google::protobuf::internal::TcFieldData::entry_offset() const
```

AST · строки 101–101

```
101 Возвращает static_cast<uint32_t>(data >> 32)
```

<a id="sym-296913"></a>

## google::protobuf::internal::TcParseTableBase::TcParseTableBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 150 · function

```
google::protobuf::internal::TcParseTableBase::TcParseTableBase(uint16_t has_bits_offset,uint16_t extension_offset,uint32_t extension_range_low,uint32_t extension_range_high,uint32_t max_field_number,uint8_t fast_idx_mask,uint16_t lookup_table_offset,uint32_t skipmap32,uint32_t field_entries_offset,uint16_t num_field_entries,uint16_t num_aux_entries,uint32_t aux_offset,const MessageLite * default_instance,TailCallParseFunc fallback)
```

AST · строки 150–171

```
158 Инициализирует — : has_bits_offset(has_bits_offset), extension_offset(extension_offset), extension_range_low(extension_range_low), extension_range_high(extension_range_high), max_field_number(max_field_number), fast_idx_mask(fast_idx_mask), lookup_table_offset(lookup_table_offset), skipmap32(skipmap32), field_entries_offset(field_entries_offset), num_field_entries(num_field_entries), num_aux_entries(num_aux_entries), aux_offset(aux_offset), default_instance(default_instance), fallback(fallback)
171 Пустое тело функции.
```

<a id="sym-296914"></a>

## google::protobuf::internal::TcParseTableBase::fast_entry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 181 · function

```
const FastFieldEntry * google::protobuf::internal::TcParseTableBase::fast_entry(size_t idx) const
```

AST · строки 181–183

```
182 Возвращает reinterpret_cast<const FastFieldEntry*>(this + 1) + idx
```

<a id="sym-296915"></a>

## google::protobuf::internal::TcParseTableBase::field_lookup_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 186 · function

```
const uint16_t * google::protobuf::internal::TcParseTableBase::field_lookup_begin() const
```

AST · строки 186–189

```
187 Возвращает reinterpret_cast<const uint16_t*>(reinterpret_cast<uintptr_t>(this) + lookup_table_offset)
```

<a id="sym-296916"></a>

## google::protobuf::internal::TcParseTableBase::field_entries_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 200 · function

```
const FieldEntry * google::protobuf::internal::TcParseTableBase::field_entries_begin() const
```

AST · строки 200–203

```
201 Возвращает reinterpret_cast<const FieldEntry*>( reinterpret_cast<uintptr_t>(this) + field_entries_offset)
```

<a id="sym-296917"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 207 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux()
```

AST · строки 207–207

```
207 Инициализирует — : message_default(nullptr)
207 Пустое тело функции.
```

<a id="sym-296918"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 208 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(bool (* enum_validator)(int))
```

AST · строки 208–209

```
209 Инициализирует — : enum_validator(enum_validator)
209 Пустое тело функции.
```

<a id="sym-296919"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 210 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(field_layout::Offset off)
```

AST · строки 210–210

```
210 Инициализирует — : offset(off.off)
210 Пустое тело функции.
```

<a id="sym-296920"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 211 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(int16_t range_start,uint16_t range_length)
```

AST · строки 211–212

```
212 Инициализирует — : enum_range{range_start, range_length}
212 Пустое тело функции.
```

<a id="sym-296921"></a>

## google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 213 · function

```
google::protobuf::internal::TcParseTableBase::FieldAux::FieldAux(const MessageLite * msg)
```

AST · строки 213–213

```
213 Инициализирует — : message_default(msg)
213 Пустое тело функции.
```

<a id="sym-296922"></a>

## google::protobuf::internal::TcParseTableBase::field_aux

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 222 · function

```
const FieldAux * google::protobuf::internal::TcParseTableBase::field_aux(uint32_t idx) const
```

AST · строки 222–226

```
223 Возвращает reinterpret_cast<const FieldAux*>(reinterpret_cast<uintptr_t>(this) + aux_offset) + idx
```

<a id="sym-296923"></a>

## google::protobuf::internal::TcParseTableBase::field_aux

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 227 · function

```
const FieldAux * google::protobuf::internal::TcParseTableBase::field_aux(const FieldEntry * entry) const
```

Возвращает результат field_aux с аргументами entry->aux_idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–229

```
228 Возвращает field_aux(entry->aux_idx)
```

<a id="sym-296924"></a>

## google::protobuf::internal::TcParseTableBase::name_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 232 · function

```
const char * google::protobuf::internal::TcParseTableBase::name_data() const
```

AST · строки 232–236

```
233 Возвращает reinterpret_cast<const char*>(reinterpret_cast<uintptr_t>(this) + aux_offset + num_aux_entries * sizeof(FieldAux))
```

<a id="sym-296925"></a>

## google::protobuf::internal::offsetof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_decl.h, строка 302 · prototype

```
static_assert (==sizeof (TcParseTableBase),"Table entries must be laid out after TcParseTableBase.") google::protobuf::internal::offsetof(TcParseTable<1>,fast_entries)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-296926"></a>

## google::protobuf::internal::AlignFail

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 254 · function

```
void google::protobuf::internal::AlignFail(uintptr_t address)
```

AST · строки 254–256

```
255 Операция — GOOGLE_LOG(FATAL) << "Unaligned (" << align << ") access at " << address
```

<a id="sym-296927"></a>

## google::protobuf::internal::AlignFail

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 258 · prototype

```
void google::protobuf::internal::AlignFail(uintptr_t)
```

[Разбор связанной реализации](symbols-0297.md#sym-296926)

<a id="sym-296928"></a>

## google::protobuf::internal::AlignFail

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 259 · prototype

```
void google::protobuf::internal::AlignFail(uintptr_t)
```

[Разбор связанной реализации](symbols-0297.md#sym-296926)

<a id="sym-296929"></a>

## google::protobuf::internal::TcParser::GenericFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 265 · prototype

```
const char * google::protobuf::internal::TcParser::GenericFallback(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296930"></a>

## google::protobuf::internal::TcParser::GenericFallbackLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 266 · prototype

```
const char * google::protobuf::internal::TcParser::GenericFallbackLite(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296931"></a>

## google::protobuf::internal::TcParser::ParseLoop

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 268 · prototype

```
const char * google::protobuf::internal::TcParser::ParseLoop(MessageLite * msg,const char * ptr,ParseContext * ctx,const TcParseTableBase * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-296932"></a>

## google::protobuf::internal::TcParser::FastF32S1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 279 · prototype

```
const char * google::protobuf::internal::TcParser::FastF32S1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Fixed:
```

<a id="sym-296933"></a>

## google::protobuf::internal::TcParser::FastF32S2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 280 · prototype

```
const char * google::protobuf::internal::TcParser::FastF32S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296934"></a>

## google::protobuf::internal::TcParser::FastF32R1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 281 · prototype

```
const char * google::protobuf::internal::TcParser::FastF32R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296935"></a>

## google::protobuf::internal::TcParser::FastF32R2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 282 · prototype

```
const char * google::protobuf::internal::TcParser::FastF32R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296936"></a>

## google::protobuf::internal::TcParser::FastF32P1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 283 · prototype

```
const char * google::protobuf::internal::TcParser::FastF32P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296937"></a>

## google::protobuf::internal::TcParser::FastF32P2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 284 · prototype

```
const char * google::protobuf::internal::TcParser::FastF32P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296938"></a>

## google::protobuf::internal::TcParser::FastF64S1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 285 · prototype

```
const char * google::protobuf::internal::TcParser::FastF64S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296939"></a>

## google::protobuf::internal::TcParser::FastF64S2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 286 · prototype

```
const char * google::protobuf::internal::TcParser::FastF64S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296940"></a>

## google::protobuf::internal::TcParser::FastF64R1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 287 · prototype

```
const char * google::protobuf::internal::TcParser::FastF64R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296941"></a>

## google::protobuf::internal::TcParser::FastF64R2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 288 · prototype

```
const char * google::protobuf::internal::TcParser::FastF64R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296942"></a>

## google::protobuf::internal::TcParser::FastF64P1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 289 · prototype

```
const char * google::protobuf::internal::TcParser::FastF64P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296943"></a>

## google::protobuf::internal::TcParser::FastF64P2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 290 · prototype

```
const char * google::protobuf::internal::TcParser::FastF64P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296944"></a>

## google::protobuf::internal::TcParser::FastV8S1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 293 · prototype

```
const char * google::protobuf::internal::TcParser::FastV8S1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Varint:
```

<a id="sym-296945"></a>

## google::protobuf::internal::TcParser::FastV8S2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 294 · prototype

```
const char * google::protobuf::internal::TcParser::FastV8S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296946"></a>

## google::protobuf::internal::TcParser::FastV8R1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 295 · prototype

```
const char * google::protobuf::internal::TcParser::FastV8R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296947"></a>

## google::protobuf::internal::TcParser::FastV8R2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 296 · prototype

```
const char * google::protobuf::internal::TcParser::FastV8R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296948"></a>

## google::protobuf::internal::TcParser::FastV8P1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 297 · prototype

```
const char * google::protobuf::internal::TcParser::FastV8P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296949"></a>

## google::protobuf::internal::TcParser::FastV8P2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 298 · prototype

```
const char * google::protobuf::internal::TcParser::FastV8P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296950"></a>

## google::protobuf::internal::TcParser::FastV32S1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 299 · prototype

```
const char * google::protobuf::internal::TcParser::FastV32S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296951"></a>

## google::protobuf::internal::TcParser::FastV32S2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 300 · prototype

```
const char * google::protobuf::internal::TcParser::FastV32S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296952"></a>

## google::protobuf::internal::TcParser::FastV32R1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 301 · prototype

```
const char * google::protobuf::internal::TcParser::FastV32R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296953"></a>

## google::protobuf::internal::TcParser::FastV32R2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 302 · prototype

```
const char * google::protobuf::internal::TcParser::FastV32R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296954"></a>

## google::protobuf::internal::TcParser::FastV32P1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 303 · prototype

```
const char * google::protobuf::internal::TcParser::FastV32P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296955"></a>

## google::protobuf::internal::TcParser::FastV32P2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 304 · prototype

```
const char * google::protobuf::internal::TcParser::FastV32P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296956"></a>

## google::protobuf::internal::TcParser::FastV64S1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 305 · prototype

```
const char * google::protobuf::internal::TcParser::FastV64S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296957"></a>

## google::protobuf::internal::TcParser::FastV64S2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 306 · prototype

```
const char * google::protobuf::internal::TcParser::FastV64S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296958"></a>

## google::protobuf::internal::TcParser::FastV64R1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 307 · prototype

```
const char * google::protobuf::internal::TcParser::FastV64R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296959"></a>

## google::protobuf::internal::TcParser::FastV64R2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 308 · prototype

```
const char * google::protobuf::internal::TcParser::FastV64R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296960"></a>

## google::protobuf::internal::TcParser::FastV64P1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 309 · prototype

```
const char * google::protobuf::internal::TcParser::FastV64P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296961"></a>

## google::protobuf::internal::TcParser::FastV64P2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 310 · prototype

```
const char * google::protobuf::internal::TcParser::FastV64P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296962"></a>

## google::protobuf::internal::TcParser::FastZ32S1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 313 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ32S1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Varint (with zigzag):
```

<a id="sym-296963"></a>

## google::protobuf::internal::TcParser::FastZ32S2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 314 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ32S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296964"></a>

## google::protobuf::internal::TcParser::FastZ32R1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 315 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ32R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296965"></a>

## google::protobuf::internal::TcParser::FastZ32R2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 316 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ32R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296966"></a>

## google::protobuf::internal::TcParser::FastZ32P1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 317 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ32P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296967"></a>

## google::protobuf::internal::TcParser::FastZ32P2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 318 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ32P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296968"></a>

## google::protobuf::internal::TcParser::FastZ64S1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 319 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ64S1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296969"></a>

## google::protobuf::internal::TcParser::FastZ64S2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 320 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ64S2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296970"></a>

## google::protobuf::internal::TcParser::FastZ64R1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 321 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ64R1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296971"></a>

## google::protobuf::internal::TcParser::FastZ64R2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 322 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ64R2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296972"></a>

## google::protobuf::internal::TcParser::FastZ64P1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 323 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ64P1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296973"></a>

## google::protobuf::internal::TcParser::FastZ64P2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 324 · prototype

```
const char * google::protobuf::internal::TcParser::FastZ64P2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296974"></a>

## google::protobuf::internal::TcParser::FastErS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 331 · prototype

```
const char * google::protobuf::internal::TcParser::FastErS1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Functions referenced by generated fast tables (closed enum):
E: closed enum (N.B.: open enums use V32, above)
r: enum range  v: enum validator (_IsValid function)
S: singular   R: repeated
1/2: tag length (bytes)
```

<a id="sym-296975"></a>

## google::protobuf::internal::TcParser::FastErS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 332 · prototype

```
const char * google::protobuf::internal::TcParser::FastErS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296976"></a>

## google::protobuf::internal::TcParser::FastErR1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 333 · prototype

```
const char * google::protobuf::internal::TcParser::FastErR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296977"></a>

## google::protobuf::internal::TcParser::FastErR2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 334 · prototype

```
const char * google::protobuf::internal::TcParser::FastErR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296978"></a>

## google::protobuf::internal::TcParser::FastEvS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 335 · prototype

```
const char * google::protobuf::internal::TcParser::FastEvS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296979"></a>

## google::protobuf::internal::TcParser::FastEvS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 336 · prototype

```
const char * google::protobuf::internal::TcParser::FastEvS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296980"></a>

## google::protobuf::internal::TcParser::FastEvR1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 337 · prototype

```
const char * google::protobuf::internal::TcParser::FastEvR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296981"></a>

## google::protobuf::internal::TcParser::FastEvR2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 338 · prototype

```
const char * google::protobuf::internal::TcParser::FastEvR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296982"></a>

## google::protobuf::internal::TcParser::FastBS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 345 · prototype

```
const char * google::protobuf::internal::TcParser::FastBS1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Functions referenced by generated fast tables (string types):
B: bytes      S: string     U: UTF-8 string
(empty): ArenaStringPtr     i: InlinedString
S: singular   R: repeated
1/2: tag length (bytes)
```

<a id="sym-296983"></a>

## google::protobuf::internal::TcParser::FastBS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 346 · prototype

```
const char * google::protobuf::internal::TcParser::FastBS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296984"></a>

## google::protobuf::internal::TcParser::FastBR1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 347 · prototype

```
const char * google::protobuf::internal::TcParser::FastBR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296985"></a>

## google::protobuf::internal::TcParser::FastBR2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 348 · prototype

```
const char * google::protobuf::internal::TcParser::FastBR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296986"></a>

## google::protobuf::internal::TcParser::FastSS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 349 · prototype

```
const char * google::protobuf::internal::TcParser::FastSS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296987"></a>

## google::protobuf::internal::TcParser::FastSS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 350 · prototype

```
const char * google::protobuf::internal::TcParser::FastSS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296988"></a>

## google::protobuf::internal::TcParser::FastSR1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 351 · prototype

```
const char * google::protobuf::internal::TcParser::FastSR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296989"></a>

## google::protobuf::internal::TcParser::FastSR2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 352 · prototype

```
const char * google::protobuf::internal::TcParser::FastSR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296990"></a>

## google::protobuf::internal::TcParser::FastUS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 353 · prototype

```
const char * google::protobuf::internal::TcParser::FastUS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296991"></a>

## google::protobuf::internal::TcParser::FastUS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 354 · prototype

```
const char * google::protobuf::internal::TcParser::FastUS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296992"></a>

## google::protobuf::internal::TcParser::FastUR1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 355 · prototype

```
const char * google::protobuf::internal::TcParser::FastUR1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296993"></a>

## google::protobuf::internal::TcParser::FastUR2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 356 · prototype

```
const char * google::protobuf::internal::TcParser::FastUR2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296994"></a>

## google::protobuf::internal::TcParser::FastBiS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 358 · prototype

```
const char * google::protobuf::internal::TcParser::FastBiS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296995"></a>

## google::protobuf::internal::TcParser::FastBiS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 359 · prototype

```
const char * google::protobuf::internal::TcParser::FastBiS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296996"></a>

## google::protobuf::internal::TcParser::FastSiS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 360 · prototype

```
const char * google::protobuf::internal::TcParser::FastSiS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296997"></a>

## google::protobuf::internal::TcParser::FastSiS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 361 · prototype

```
const char * google::protobuf::internal::TcParser::FastSiS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296998"></a>

## google::protobuf::internal::TcParser::FastUiS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 362 · prototype

```
const char * google::protobuf::internal::TcParser::FastUiS1(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-296999"></a>

## google::protobuf::internal::TcParser::FastUiS2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 363 · prototype

```
const char * google::protobuf::internal::TcParser::FastUiS2(PROTOBUF_TC_PARAM_DECL)
```

Реализация для этой записи пока не установлена.

<a id="sym-297000"></a>

## google::protobuf::internal::TcParser::FastMS1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/generated_message_tctable_impl.h, строка 369 · prototype

```
const char * google::protobuf::internal::TcParser::FastMS1(PROTOBUF_TC_PARAM_DECL)
```

Комментарий исходника

```
Functions referenced by generated fast tables (message types):
M: message    G: group
S: singular   R: repeated
1/2: tag length (bytes)
```

