# Записи 289001–290000

[По модулям](README.md) · [Предыдущий том](symbols-0289.md) · [Следующий том](symbols-0291.md)

<a id="sym-289001"></a>

## onnx::TypeProto::_internal_has_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10571 · function

```
bool onnx::TypeProto::_internal_has_tensor_type() const
```

AST · строки 10571–10573

```
10572 Возвращает value_case() == kTensorType
```

<a id="sym-289002"></a>

## onnx::TypeProto::has_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10574 · function

```
bool onnx::TypeProto::has_tensor_type() const
```

Возвращает результат _internal_has_tensor_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10574–10576

```
10575 Возвращает _internal_has_tensor_type()
```

<a id="sym-289003"></a>

## onnx::TypeProto::set_has_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10577 · function

```
void onnx::TypeProto::set_has_tensor_type()
```

AST · строки 10577–10579

```
10578 Записывает в _oneof_case_[0] значение kTensorType
```

<a id="sym-289004"></a>

## onnx::TypeProto::clear_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10580 · function

```
void onnx::TypeProto::clear_tensor_type()
```

AST · строки 10580–10587

```
10581 Если (_internal_has_tensor_type())
10582   Если (GetArenaForAllocation() == nullptr)
10583     Операция — delete value_.tensor_type_
10585   Вызывает clear_has_value()
```

<a id="sym-289005"></a>

## onnx::TypeProto::release_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10588 · function

```
::onnx::TypeProto_Tensor * onnx::TypeProto::release_tensor_type()
```

AST · строки 10588–10601

```
10590 Если (_internal_has_tensor_type())
10591   Вызывает clear_has_value()
10592   Объявляет — ::onnx::TypeProto_Tensor* temp = value_.tensor_type_;
10593   Если (GetArenaForAllocation() != nullptr)
10594     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
10596   Записывает в value_.tensor_type_ значение nullptr
10597   Возвращает temp
10598 Иначе
10599   Возвращает nullptr
```

<a id="sym-289006"></a>

## onnx::TypeProto::_internal_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10602 · function

```
const::onnx::TypeProto_Tensor & onnx::TypeProto::_internal_tensor_type() const
```

Границы Ctags · строки 10602–10606

```
10603 Возвращает _internal_has_tensor_type() ? *value_.tensor_type_ : reinterpret_cast< ::onnx::TypeProto_Tensor&>(::onnx::_TypeProto_Tensor_default_instance_)
```

<a id="sym-289007"></a>

## onnx::TypeProto::tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10607 · function

```
const::onnx::TypeProto_Tensor & onnx::TypeProto::tensor_type() const
```

Возвращает результат _internal_tensor_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10607–10610

```
10609 Возвращает _internal_tensor_type()
```

<a id="sym-289008"></a>

## onnx::TypeProto::unsafe_arena_release_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10611 · function

```
::onnx::TypeProto_Tensor * onnx::TypeProto::unsafe_arena_release_tensor_type()
```

AST · строки 10611–10621

```
10613 Если (_internal_has_tensor_type())
10614   Вызывает clear_has_value()
10615   Объявляет — ::onnx::TypeProto_Tensor* temp = value_.tensor_type_;
10616   Записывает в value_.tensor_type_ значение nullptr
10617   Возвращает temp
10618 Иначе
10619   Возвращает nullptr
```

<a id="sym-289009"></a>

## onnx::TypeProto::unsafe_arena_set_allocated_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10622 · function

```
void onnx::TypeProto::unsafe_arena_set_allocated_tensor_type(::onnx::TypeProto_Tensor * tensor_type)
```

AST · строки 10622–10629

```
10623 Вызывает clear_value()
10624 Если (tensor_type)
10625   Вызывает set_has_tensor_type()
10626   Записывает в value_.tensor_type_ значение tensor_type
```

<a id="sym-289010"></a>

## onnx::TypeProto::_internal_mutable_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10630 · function

```
::onnx::TypeProto_Tensor * onnx::TypeProto::_internal_mutable_tensor_type()
```

AST · строки 10630–10637

```
10631 Если (!_internal_has_tensor_type())
10632   Вызывает clear_value()
10633   Вызывает set_has_tensor_type()
10634   Записывает в value_.tensor_type_ значение CreateMaybeMessage< ::onnx::TypeProto_Tensor >(GetArenaForAllocation())
10636 Возвращает value_.tensor_type_
```

<a id="sym-289011"></a>

## onnx::TypeProto::mutable_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10638 · function

```
::onnx::TypeProto_Tensor * onnx::TypeProto::mutable_tensor_type()
```

AST · строки 10638–10642

```
10639 Объявляет — ::onnx::TypeProto_Tensor* _msg = _internal_mutable_tensor_type();
10641 Возвращает _msg
```

<a id="sym-289012"></a>

## onnx::TypeProto::_internal_has_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10645 · function

```
bool onnx::TypeProto::_internal_has_sequence_type() const
```

AST · строки 10645–10647

```
10646 Возвращает value_case() == kSequenceType
```

<a id="sym-289013"></a>

## onnx::TypeProto::has_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10648 · function

```
bool onnx::TypeProto::has_sequence_type() const
```

Возвращает результат _internal_has_sequence_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10648–10650

```
10649 Возвращает _internal_has_sequence_type()
```

<a id="sym-289014"></a>

## onnx::TypeProto::set_has_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10651 · function

```
void onnx::TypeProto::set_has_sequence_type()
```

AST · строки 10651–10653

```
10652 Записывает в _oneof_case_[0] значение kSequenceType
```

<a id="sym-289015"></a>

## onnx::TypeProto::clear_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10654 · function

```
void onnx::TypeProto::clear_sequence_type()
```

AST · строки 10654–10661

```
10655 Если (_internal_has_sequence_type())
10656   Если (GetArenaForAllocation() == nullptr)
10657     Операция — delete value_.sequence_type_
10659   Вызывает clear_has_value()
```

<a id="sym-289016"></a>

## onnx::TypeProto::release_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10662 · function

```
::onnx::TypeProto_Sequence * onnx::TypeProto::release_sequence_type()
```

AST · строки 10662–10675

```
10664 Если (_internal_has_sequence_type())
10665   Вызывает clear_has_value()
10666   Объявляет — ::onnx::TypeProto_Sequence* temp = value_.sequence_type_;
10667   Если (GetArenaForAllocation() != nullptr)
10668     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
10670   Записывает в value_.sequence_type_ значение nullptr
10671   Возвращает temp
10672 Иначе
10673   Возвращает nullptr
```

<a id="sym-289017"></a>

## onnx::TypeProto::_internal_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10676 · function

```
const::onnx::TypeProto_Sequence & onnx::TypeProto::_internal_sequence_type() const
```

Границы Ctags · строки 10676–10680

```
10677 Возвращает _internal_has_sequence_type() ? *value_.sequence_type_ : reinterpret_cast< ::onnx::TypeProto_Sequence&>(::onnx::_TypeProto_Sequence_default_instance_)
```

<a id="sym-289018"></a>

## onnx::TypeProto::sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10681 · function

```
const::onnx::TypeProto_Sequence & onnx::TypeProto::sequence_type() const
```

Возвращает результат _internal_sequence_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10681–10684

```
10683 Возвращает _internal_sequence_type()
```

<a id="sym-289019"></a>

## onnx::TypeProto::unsafe_arena_release_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10685 · function

```
::onnx::TypeProto_Sequence * onnx::TypeProto::unsafe_arena_release_sequence_type()
```

AST · строки 10685–10695

```
10687 Если (_internal_has_sequence_type())
10688   Вызывает clear_has_value()
10689   Объявляет — ::onnx::TypeProto_Sequence* temp = value_.sequence_type_;
10690   Записывает в value_.sequence_type_ значение nullptr
10691   Возвращает temp
10692 Иначе
10693   Возвращает nullptr
```

<a id="sym-289020"></a>

## onnx::TypeProto::unsafe_arena_set_allocated_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10696 · function

```
void onnx::TypeProto::unsafe_arena_set_allocated_sequence_type(::onnx::TypeProto_Sequence * sequence_type)
```

AST · строки 10696–10703

```
10697 Вызывает clear_value()
10698 Если (sequence_type)
10699   Вызывает set_has_sequence_type()
10700   Записывает в value_.sequence_type_ значение sequence_type
```

<a id="sym-289021"></a>

## onnx::TypeProto::_internal_mutable_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10704 · function

```
::onnx::TypeProto_Sequence * onnx::TypeProto::_internal_mutable_sequence_type()
```

AST · строки 10704–10711

```
10705 Если (!_internal_has_sequence_type())
10706   Вызывает clear_value()
10707   Вызывает set_has_sequence_type()
10708   Записывает в value_.sequence_type_ значение CreateMaybeMessage< ::onnx::TypeProto_Sequence >(GetArenaForAllocation())
10710 Возвращает value_.sequence_type_
```

<a id="sym-289022"></a>

## onnx::TypeProto::mutable_sequence_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10712 · function

```
::onnx::TypeProto_Sequence * onnx::TypeProto::mutable_sequence_type()
```

AST · строки 10712–10716

```
10713 Объявляет — ::onnx::TypeProto_Sequence* _msg = _internal_mutable_sequence_type();
10715 Возвращает _msg
```

<a id="sym-289023"></a>

## onnx::TypeProto::_internal_has_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10719 · function

```
bool onnx::TypeProto::_internal_has_map_type() const
```

AST · строки 10719–10721

```
10720 Возвращает value_case() == kMapType
```

<a id="sym-289024"></a>

## onnx::TypeProto::has_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10722 · function

```
bool onnx::TypeProto::has_map_type() const
```

Возвращает результат _internal_has_map_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10722–10724

```
10723 Возвращает _internal_has_map_type()
```

<a id="sym-289025"></a>

## onnx::TypeProto::set_has_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10725 · function

```
void onnx::TypeProto::set_has_map_type()
```

AST · строки 10725–10727

```
10726 Записывает в _oneof_case_[0] значение kMapType
```

<a id="sym-289026"></a>

## onnx::TypeProto::clear_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10728 · function

```
void onnx::TypeProto::clear_map_type()
```

AST · строки 10728–10735

```
10729 Если (_internal_has_map_type())
10730   Если (GetArenaForAllocation() == nullptr)
10731     Операция — delete value_.map_type_
10733   Вызывает clear_has_value()
```

<a id="sym-289027"></a>

## onnx::TypeProto::release_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10736 · function

```
::onnx::TypeProto_Map * onnx::TypeProto::release_map_type()
```

AST · строки 10736–10749

```
10738 Если (_internal_has_map_type())
10739   Вызывает clear_has_value()
10740   Объявляет — ::onnx::TypeProto_Map* temp = value_.map_type_;
10741   Если (GetArenaForAllocation() != nullptr)
10742     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
10744   Записывает в value_.map_type_ значение nullptr
10745   Возвращает temp
10746 Иначе
10747   Возвращает nullptr
```

<a id="sym-289028"></a>

## onnx::TypeProto::_internal_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10750 · function

```
const::onnx::TypeProto_Map & onnx::TypeProto::_internal_map_type() const
```

Границы Ctags · строки 10750–10754

```
10751 Возвращает _internal_has_map_type() ? *value_.map_type_ : reinterpret_cast< ::onnx::TypeProto_Map&>(::onnx::_TypeProto_Map_default_instance_)
```

<a id="sym-289029"></a>

## onnx::TypeProto::map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10755 · function

```
const::onnx::TypeProto_Map & onnx::TypeProto::map_type() const
```

Возвращает результат _internal_map_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10755–10758

```
10757 Возвращает _internal_map_type()
```

<a id="sym-289030"></a>

## onnx::TypeProto::unsafe_arena_release_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10759 · function

```
::onnx::TypeProto_Map * onnx::TypeProto::unsafe_arena_release_map_type()
```

AST · строки 10759–10769

```
10761 Если (_internal_has_map_type())
10762   Вызывает clear_has_value()
10763   Объявляет — ::onnx::TypeProto_Map* temp = value_.map_type_;
10764   Записывает в value_.map_type_ значение nullptr
10765   Возвращает temp
10766 Иначе
10767   Возвращает nullptr
```

<a id="sym-289031"></a>

## onnx::TypeProto::unsafe_arena_set_allocated_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10770 · function

```
void onnx::TypeProto::unsafe_arena_set_allocated_map_type(::onnx::TypeProto_Map * map_type)
```

AST · строки 10770–10777

```
10771 Вызывает clear_value()
10772 Если (map_type)
10773   Вызывает set_has_map_type()
10774   Записывает в value_.map_type_ значение map_type
```

<a id="sym-289032"></a>

## onnx::TypeProto::_internal_mutable_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10778 · function

```
::onnx::TypeProto_Map * onnx::TypeProto::_internal_mutable_map_type()
```

AST · строки 10778–10785

```
10779 Если (!_internal_has_map_type())
10780   Вызывает clear_value()
10781   Вызывает set_has_map_type()
10782   Записывает в value_.map_type_ значение CreateMaybeMessage< ::onnx::TypeProto_Map >(GetArenaForAllocation())
10784 Возвращает value_.map_type_
```

<a id="sym-289033"></a>

## onnx::TypeProto::mutable_map_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10786 · function

```
::onnx::TypeProto_Map * onnx::TypeProto::mutable_map_type()
```

AST · строки 10786–10790

```
10787 Объявляет — ::onnx::TypeProto_Map* _msg = _internal_mutable_map_type();
10789 Возвращает _msg
```

<a id="sym-289034"></a>

## onnx::TypeProto::_internal_has_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10793 · function

```
bool onnx::TypeProto::_internal_has_optional_type() const
```

AST · строки 10793–10795

```
10794 Возвращает value_case() == kOptionalType
```

<a id="sym-289035"></a>

## onnx::TypeProto::has_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10796 · function

```
bool onnx::TypeProto::has_optional_type() const
```

Возвращает результат _internal_has_optional_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10796–10798

```
10797 Возвращает _internal_has_optional_type()
```

<a id="sym-289036"></a>

## onnx::TypeProto::set_has_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10799 · function

```
void onnx::TypeProto::set_has_optional_type()
```

AST · строки 10799–10801

```
10800 Записывает в _oneof_case_[0] значение kOptionalType
```

<a id="sym-289037"></a>

## onnx::TypeProto::clear_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10802 · function

```
void onnx::TypeProto::clear_optional_type()
```

AST · строки 10802–10809

```
10803 Если (_internal_has_optional_type())
10804   Если (GetArenaForAllocation() == nullptr)
10805     Операция — delete value_.optional_type_
10807   Вызывает clear_has_value()
```

<a id="sym-289038"></a>

## onnx::TypeProto::release_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10810 · function

```
::onnx::TypeProto_Optional * onnx::TypeProto::release_optional_type()
```

AST · строки 10810–10823

```
10812 Если (_internal_has_optional_type())
10813   Вызывает clear_has_value()
10814   Объявляет — ::onnx::TypeProto_Optional* temp = value_.optional_type_;
10815   Если (GetArenaForAllocation() != nullptr)
10816     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
10818   Записывает в value_.optional_type_ значение nullptr
10819   Возвращает temp
10820 Иначе
10821   Возвращает nullptr
```

<a id="sym-289039"></a>

## onnx::TypeProto::_internal_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10824 · function

```
const::onnx::TypeProto_Optional & onnx::TypeProto::_internal_optional_type() const
```

Границы Ctags · строки 10824–10828

```
10825 Возвращает _internal_has_optional_type() ? *value_.optional_type_ : reinterpret_cast< ::onnx::TypeProto_Optional&>(::onnx::_TypeProto_Optional_default_instance_)
```

<a id="sym-289040"></a>

## onnx::TypeProto::optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10829 · function

```
const::onnx::TypeProto_Optional & onnx::TypeProto::optional_type() const
```

Возвращает результат _internal_optional_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10829–10832

```
10831 Возвращает _internal_optional_type()
```

<a id="sym-289041"></a>

## onnx::TypeProto::unsafe_arena_release_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10833 · function

```
::onnx::TypeProto_Optional * onnx::TypeProto::unsafe_arena_release_optional_type()
```

AST · строки 10833–10843

```
10835 Если (_internal_has_optional_type())
10836   Вызывает clear_has_value()
10837   Объявляет — ::onnx::TypeProto_Optional* temp = value_.optional_type_;
10838   Записывает в value_.optional_type_ значение nullptr
10839   Возвращает temp
10840 Иначе
10841   Возвращает nullptr
```

<a id="sym-289042"></a>

## onnx::TypeProto::unsafe_arena_set_allocated_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10844 · function

```
void onnx::TypeProto::unsafe_arena_set_allocated_optional_type(::onnx::TypeProto_Optional * optional_type)
```

AST · строки 10844–10851

```
10845 Вызывает clear_value()
10846 Если (optional_type)
10847   Вызывает set_has_optional_type()
10848   Записывает в value_.optional_type_ значение optional_type
```

<a id="sym-289043"></a>

## onnx::TypeProto::_internal_mutable_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10852 · function

```
::onnx::TypeProto_Optional * onnx::TypeProto::_internal_mutable_optional_type()
```

AST · строки 10852–10859

```
10853 Если (!_internal_has_optional_type())
10854   Вызывает clear_value()
10855   Вызывает set_has_optional_type()
10856   Записывает в value_.optional_type_ значение CreateMaybeMessage< ::onnx::TypeProto_Optional >(GetArenaForAllocation())
10858 Возвращает value_.optional_type_
```

<a id="sym-289044"></a>

## onnx::TypeProto::mutable_optional_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10860 · function

```
::onnx::TypeProto_Optional * onnx::TypeProto::mutable_optional_type()
```

AST · строки 10860–10864

```
10861 Объявляет — ::onnx::TypeProto_Optional* _msg = _internal_mutable_optional_type();
10863 Возвращает _msg
```

<a id="sym-289045"></a>

## onnx::TypeProto::_internal_has_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10867 · function

```
bool onnx::TypeProto::_internal_has_sparse_tensor_type() const
```

AST · строки 10867–10869

```
10868 Возвращает value_case() == kSparseTensorType
```

<a id="sym-289046"></a>

## onnx::TypeProto::has_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10870 · function

```
bool onnx::TypeProto::has_sparse_tensor_type() const
```

Возвращает результат _internal_has_sparse_tensor_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10870–10872

```
10871 Возвращает _internal_has_sparse_tensor_type()
```

<a id="sym-289047"></a>

## onnx::TypeProto::set_has_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10873 · function

```
void onnx::TypeProto::set_has_sparse_tensor_type()
```

AST · строки 10873–10875

```
10874 Записывает в _oneof_case_[0] значение kSparseTensorType
```

<a id="sym-289048"></a>

## onnx::TypeProto::clear_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10876 · function

```
void onnx::TypeProto::clear_sparse_tensor_type()
```

AST · строки 10876–10883

```
10877 Если (_internal_has_sparse_tensor_type())
10878   Если (GetArenaForAllocation() == nullptr)
10879     Операция — delete value_.sparse_tensor_type_
10881   Вызывает clear_has_value()
```

<a id="sym-289049"></a>

## onnx::TypeProto::release_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10884 · function

```
::onnx::TypeProto_SparseTensor * onnx::TypeProto::release_sparse_tensor_type()
```

AST · строки 10884–10897

```
10886 Если (_internal_has_sparse_tensor_type())
10887   Вызывает clear_has_value()
10888   Объявляет — ::onnx::TypeProto_SparseTensor* temp = value_.sparse_tensor_type_;
10889   Если (GetArenaForAllocation() != nullptr)
10890     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
10892   Записывает в value_.sparse_tensor_type_ значение nullptr
10893   Возвращает temp
10894 Иначе
10895   Возвращает nullptr
```

<a id="sym-289050"></a>

## onnx::TypeProto::_internal_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10898 · function

```
const::onnx::TypeProto_SparseTensor & onnx::TypeProto::_internal_sparse_tensor_type() const
```

Границы Ctags · строки 10898–10902

```
10899 Возвращает _internal_has_sparse_tensor_type() ? *value_.sparse_tensor_type_ : reinterpret_cast< ::onnx::TypeProto_SparseTensor&>(::onnx::_TypeProto_SparseTensor_default_instance_)
```

<a id="sym-289051"></a>

## onnx::TypeProto::sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10903 · function

```
const::onnx::TypeProto_SparseTensor & onnx::TypeProto::sparse_tensor_type() const
```

Возвращает результат _internal_sparse_tensor_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10903–10906

```
10905 Возвращает _internal_sparse_tensor_type()
```

<a id="sym-289052"></a>

## onnx::TypeProto::unsafe_arena_release_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10907 · function

```
::onnx::TypeProto_SparseTensor * onnx::TypeProto::unsafe_arena_release_sparse_tensor_type()
```

AST · строки 10907–10917

```
10909 Если (_internal_has_sparse_tensor_type())
10910   Вызывает clear_has_value()
10911   Объявляет — ::onnx::TypeProto_SparseTensor* temp = value_.sparse_tensor_type_;
10912   Записывает в value_.sparse_tensor_type_ значение nullptr
10913   Возвращает temp
10914 Иначе
10915   Возвращает nullptr
```

<a id="sym-289053"></a>

## onnx::TypeProto::unsafe_arena_set_allocated_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10918 · function

```
void onnx::TypeProto::unsafe_arena_set_allocated_sparse_tensor_type(::onnx::TypeProto_SparseTensor * sparse_tensor_type)
```

AST · строки 10918–10925

```
10919 Вызывает clear_value()
10920 Если (sparse_tensor_type)
10921   Вызывает set_has_sparse_tensor_type()
10922   Записывает в value_.sparse_tensor_type_ значение sparse_tensor_type
```

<a id="sym-289054"></a>

## onnx::TypeProto::_internal_mutable_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10926 · function

```
::onnx::TypeProto_SparseTensor * onnx::TypeProto::_internal_mutable_sparse_tensor_type()
```

AST · строки 10926–10933

```
10927 Если (!_internal_has_sparse_tensor_type())
10928   Вызывает clear_value()
10929   Вызывает set_has_sparse_tensor_type()
10930   Записывает в value_.sparse_tensor_type_ значение CreateMaybeMessage< ::onnx::TypeProto_SparseTensor >(GetArenaForAllocation())
10932 Возвращает value_.sparse_tensor_type_
```

<a id="sym-289055"></a>

## onnx::TypeProto::mutable_sparse_tensor_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10934 · function

```
::onnx::TypeProto_SparseTensor * onnx::TypeProto::mutable_sparse_tensor_type()
```

AST · строки 10934–10938

```
10935 Объявляет — ::onnx::TypeProto_SparseTensor* _msg = _internal_mutable_sparse_tensor_type();
10937 Возвращает _msg
```

<a id="sym-289056"></a>

## onnx::TypeProto::_internal_has_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10941 · function

```
bool onnx::TypeProto::_internal_has_opaque_type() const
```

AST · строки 10941–10943

```
10942 Возвращает value_case() == kOpaqueType
```

<a id="sym-289057"></a>

## onnx::TypeProto::has_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10944 · function

```
bool onnx::TypeProto::has_opaque_type() const
```

Возвращает результат _internal_has_opaque_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10944–10946

```
10945 Возвращает _internal_has_opaque_type()
```

<a id="sym-289058"></a>

## onnx::TypeProto::set_has_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10947 · function

```
void onnx::TypeProto::set_has_opaque_type()
```

AST · строки 10947–10949

```
10948 Записывает в _oneof_case_[0] значение kOpaqueType
```

<a id="sym-289059"></a>

## onnx::TypeProto::clear_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10950 · function

```
void onnx::TypeProto::clear_opaque_type()
```

AST · строки 10950–10957

```
10951 Если (_internal_has_opaque_type())
10952   Если (GetArenaForAllocation() == nullptr)
10953     Операция — delete value_.opaque_type_
10955   Вызывает clear_has_value()
```

<a id="sym-289060"></a>

## onnx::TypeProto::release_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10958 · function

```
::onnx::TypeProto_Opaque * onnx::TypeProto::release_opaque_type()
```

AST · строки 10958–10971

```
10960 Если (_internal_has_opaque_type())
10961   Вызывает clear_has_value()
10962   Объявляет — ::onnx::TypeProto_Opaque* temp = value_.opaque_type_;
10963   Если (GetArenaForAllocation() != nullptr)
10964     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
10966   Записывает в value_.opaque_type_ значение nullptr
10967   Возвращает temp
10968 Иначе
10969   Возвращает nullptr
```

<a id="sym-289061"></a>

## onnx::TypeProto::_internal_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10972 · function

```
const::onnx::TypeProto_Opaque & onnx::TypeProto::_internal_opaque_type() const
```

Границы Ctags · строки 10972–10976

```
10973 Возвращает _internal_has_opaque_type() ? *value_.opaque_type_ : reinterpret_cast< ::onnx::TypeProto_Opaque&>(::onnx::_TypeProto_Opaque_default_instance_)
```

<a id="sym-289062"></a>

## onnx::TypeProto::opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10977 · function

```
const::onnx::TypeProto_Opaque & onnx::TypeProto::opaque_type() const
```

Возвращает результат _internal_opaque_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10977–10980

```
10979 Возвращает _internal_opaque_type()
```

<a id="sym-289063"></a>

## onnx::TypeProto::unsafe_arena_release_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10981 · function

```
::onnx::TypeProto_Opaque * onnx::TypeProto::unsafe_arena_release_opaque_type()
```

AST · строки 10981–10991

```
10983 Если (_internal_has_opaque_type())
10984   Вызывает clear_has_value()
10985   Объявляет — ::onnx::TypeProto_Opaque* temp = value_.opaque_type_;
10986   Записывает в value_.opaque_type_ значение nullptr
10987   Возвращает temp
10988 Иначе
10989   Возвращает nullptr
```

<a id="sym-289064"></a>

## onnx::TypeProto::unsafe_arena_set_allocated_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 10992 · function

```
void onnx::TypeProto::unsafe_arena_set_allocated_opaque_type(::onnx::TypeProto_Opaque * opaque_type)
```

AST · строки 10992–10999

```
10993 Вызывает clear_value()
10994 Если (opaque_type)
10995   Вызывает set_has_opaque_type()
10996   Записывает в value_.opaque_type_ значение opaque_type
```

<a id="sym-289065"></a>

## onnx::TypeProto::_internal_mutable_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11000 · function

```
::onnx::TypeProto_Opaque * onnx::TypeProto::_internal_mutable_opaque_type()
```

AST · строки 11000–11007

```
11001 Если (!_internal_has_opaque_type())
11002   Вызывает clear_value()
11003   Вызывает set_has_opaque_type()
11004   Записывает в value_.opaque_type_ значение CreateMaybeMessage< ::onnx::TypeProto_Opaque >(GetArenaForAllocation())
11006 Возвращает value_.opaque_type_
```

<a id="sym-289066"></a>

## onnx::TypeProto::mutable_opaque_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11008 · function

```
::onnx::TypeProto_Opaque * onnx::TypeProto::mutable_opaque_type()
```

AST · строки 11008–11012

```
11009 Объявляет — ::onnx::TypeProto_Opaque* _msg = _internal_mutable_opaque_type();
11011 Возвращает _msg
```

<a id="sym-289067"></a>

## onnx::TypeProto::_internal_has_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11015 · function

```
bool onnx::TypeProto::_internal_has_denotation() const
```

AST · строки 11015–11018

```
11016 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
11017 Возвращает value
```

<a id="sym-289068"></a>

## onnx::TypeProto::has_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11019 · function

```
bool onnx::TypeProto::has_denotation() const
```

Возвращает результат _internal_has_denotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11019–11021

```
11020 Возвращает _internal_has_denotation()
```

<a id="sym-289069"></a>

## onnx::TypeProto::clear_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11022 · function

```
void onnx::TypeProto::clear_denotation()
```

AST · строки 11022–11025

```
11023 Вызывает denotation_.ClearToEmpty()
11024 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-289070"></a>

## onnx::TypeProto::denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11026 · function

```
const std::string & onnx::TypeProto::denotation() const
```

Возвращает результат _internal_denotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11026–11029

```
11028 Возвращает _internal_denotation()
```

<a id="sym-289071"></a>

## onnx::TypeProto::set_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11032 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::TypeProto::set_denotation(ArgT0 && arg0,ArgT...args)
```

AST · строки 11032–11036

```
11033 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11034 Вызывает denotation_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289072"></a>

## onnx::TypeProto::mutable_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11037 · function

```
std::string * onnx::TypeProto::mutable_denotation()
```

AST · строки 11037–11041

```
11038 Объявляет — std::string* _s = _internal_mutable_denotation();
11040 Возвращает _s
```

<a id="sym-289073"></a>

## onnx::TypeProto::_internal_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11042 · function

```
const std::string & onnx::TypeProto::_internal_denotation() const
```

Возвращает результат denotation_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11042–11044

```
11043 Возвращает denotation_.Get()
```

<a id="sym-289074"></a>

## onnx::TypeProto::_internal_set_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11045 · function

```
void onnx::TypeProto::_internal_set_denotation(const std::string & value)
```

AST · строки 11045–11048

```
11046 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11047 Вызывает denotation_.Set(value, GetArenaForAllocation())
```

<a id="sym-289075"></a>

## onnx::TypeProto::_internal_mutable_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11049 · function

```
std::string * onnx::TypeProto::_internal_mutable_denotation()
```

AST · строки 11049–11052

```
11050 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11051 Возвращает denotation_.Mutable(GetArenaForAllocation())
```

<a id="sym-289076"></a>

## onnx::TypeProto::release_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11053 · function

```
std::string * onnx::TypeProto::release_denotation()
```

AST · строки 11053–11066

```
11055 Если (!_internal_has_denotation())
11056   Возвращает nullptr
11058 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
11059 Объявляет — auto* p = denotation_.Release();
11060 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11061   Если (denotation_.IsDefault())
11062     Вызывает denotation_.Set("", GetArenaForAllocation())
11065 Возвращает p
```

<a id="sym-289077"></a>

## onnx::TypeProto::set_allocated_denotation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11067 · function

```
void onnx::TypeProto::set_allocated_denotation(std::string * denotation)
```

AST · строки 11067–11080

```
11068 Если (denotation != nullptr)
11069   Обновляет _has_bits_[0] операцией |= с 0x00000001u
11070 Иначе
11071   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
11073 Вызывает denotation_.SetAllocated(denotation, GetArenaForAllocation())
11074 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11075   Если (denotation_.IsDefault())
11076     Вызывает denotation_.Set("", GetArenaForAllocation())
```

<a id="sym-289078"></a>

## onnx::TypeProto::has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11082 · function

```
bool onnx::TypeProto::has_value() const
```

AST · строки 11082–11084

```
11083 Возвращает value_case() != VALUE_NOT_SET
```

<a id="sym-289079"></a>

## onnx::TypeProto::clear_has_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11085 · function

```
void onnx::TypeProto::clear_has_value()
```

AST · строки 11085–11087

```
11086 Записывает в _oneof_case_[0] значение VALUE_NOT_SET
```

<a id="sym-289080"></a>

## onnx::TypeProto::value_case

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11088 · function

```
TypeProto::ValueCase onnx::TypeProto::value_case() const
```

Возвращает результат TypeProto::ValueCase с аргументами _oneof_case_[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11088–11090

```
11089 Возвращает TypeProto::ValueCase(_oneof_case_[0])
```

<a id="sym-289081"></a>

## onnx::OperatorSetIdProto::_internal_has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11096 · function

```
bool onnx::OperatorSetIdProto::_internal_has_domain() const
```

AST · строки 11096–11099

```
11097 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
11098 Возвращает value
```

<a id="sym-289082"></a>

## onnx::OperatorSetIdProto::has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11100 · function

```
bool onnx::OperatorSetIdProto::has_domain() const
```

Возвращает результат _internal_has_domain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11100–11102

```
11101 Возвращает _internal_has_domain()
```

<a id="sym-289083"></a>

## onnx::OperatorSetIdProto::clear_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11103 · function

```
void onnx::OperatorSetIdProto::clear_domain()
```

AST · строки 11103–11106

```
11104 Вызывает domain_.ClearToEmpty()
11105 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-289084"></a>

## onnx::OperatorSetIdProto::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11107 · function

```
const std::string & onnx::OperatorSetIdProto::domain() const
```

Возвращает результат _internal_domain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11107–11110

```
11109 Возвращает _internal_domain()
```

<a id="sym-289085"></a>

## onnx::OperatorSetIdProto::set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11113 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetIdProto::set_domain(ArgT0 && arg0,ArgT...args)
```

AST · строки 11113–11117

```
11114 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11115 Вызывает domain_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289086"></a>

## onnx::OperatorSetIdProto::mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11118 · function

```
std::string * onnx::OperatorSetIdProto::mutable_domain()
```

AST · строки 11118–11122

```
11119 Объявляет — std::string* _s = _internal_mutable_domain();
11121 Возвращает _s
```

<a id="sym-289087"></a>

## onnx::OperatorSetIdProto::_internal_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11123 · function

```
const std::string & onnx::OperatorSetIdProto::_internal_domain() const
```

Возвращает результат domain_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11123–11125

```
11124 Возвращает domain_.Get()
```

<a id="sym-289088"></a>

## onnx::OperatorSetIdProto::_internal_set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11126 · function

```
void onnx::OperatorSetIdProto::_internal_set_domain(const std::string & value)
```

AST · строки 11126–11129

```
11127 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11128 Вызывает domain_.Set(value, GetArenaForAllocation())
```

<a id="sym-289089"></a>

## onnx::OperatorSetIdProto::_internal_mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11130 · function

```
std::string * onnx::OperatorSetIdProto::_internal_mutable_domain()
```

AST · строки 11130–11133

```
11131 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11132 Возвращает domain_.Mutable(GetArenaForAllocation())
```

<a id="sym-289090"></a>

## onnx::OperatorSetIdProto::release_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11134 · function

```
std::string * onnx::OperatorSetIdProto::release_domain()
```

AST · строки 11134–11147

```
11136 Если (!_internal_has_domain())
11137   Возвращает nullptr
11139 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
11140 Объявляет — auto* p = domain_.Release();
11141 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11142   Если (domain_.IsDefault())
11143     Вызывает domain_.Set("", GetArenaForAllocation())
11146 Возвращает p
```

<a id="sym-289091"></a>

## onnx::OperatorSetIdProto::set_allocated_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11148 · function

```
void onnx::OperatorSetIdProto::set_allocated_domain(std::string * domain)
```

AST · строки 11148–11161

```
11149 Если (domain != nullptr)
11150   Обновляет _has_bits_[0] операцией |= с 0x00000001u
11151 Иначе
11152   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
11154 Вызывает domain_.SetAllocated(domain, GetArenaForAllocation())
11155 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11156   Если (domain_.IsDefault())
11157     Вызывает domain_.Set("", GetArenaForAllocation())
```

<a id="sym-289092"></a>

## onnx::OperatorSetIdProto::_internal_has_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11164 · function

```
bool onnx::OperatorSetIdProto::_internal_has_version() const
```

AST · строки 11164–11167

```
11165 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
11166 Возвращает value
```

<a id="sym-289093"></a>

## onnx::OperatorSetIdProto::has_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11168 · function

```
bool onnx::OperatorSetIdProto::has_version() const
```

Возвращает результат _internal_has_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11168–11170

```
11169 Возвращает _internal_has_version()
```

<a id="sym-289094"></a>

## onnx::OperatorSetIdProto::clear_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11171 · function

```
void onnx::OperatorSetIdProto::clear_version()
```

AST · строки 11171–11174

```
11172 Записывает в version_ значение int64_t{0}
11173 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-289095"></a>

## onnx::OperatorSetIdProto::_internal_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11175 · function

```
int64_t onnx::OperatorSetIdProto::_internal_version() const
```

AST · строки 11175–11177

```
11176 Возвращает version_
```

<a id="sym-289096"></a>

## onnx::OperatorSetIdProto::version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11178 · function

```
int64_t onnx::OperatorSetIdProto::version() const
```

Возвращает результат _internal_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11178–11181

```
11180 Возвращает _internal_version()
```

<a id="sym-289097"></a>

## onnx::OperatorSetIdProto::_internal_set_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11182 · function

```
void onnx::OperatorSetIdProto::_internal_set_version(int64_t value)
```

AST · строки 11182–11185

```
11183 Обновляет _has_bits_[0] операцией |= с 0x00000002u
11184 Записывает в version_ значение value
```

<a id="sym-289098"></a>

## onnx::OperatorSetIdProto::set_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11186 · function

```
void onnx::OperatorSetIdProto::set_version(int64_t value)
```

Передаёт управление _internal_set_version с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 11186–11189

```
11187 Вызывает _internal_set_version(value)
```

<a id="sym-289099"></a>

## onnx::FunctionProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11196 · function

```
bool onnx::FunctionProto::_internal_has_name() const
```

AST · строки 11196–11199

```
11197 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
11198 Возвращает value
```

<a id="sym-289100"></a>

## onnx::FunctionProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11200 · function

```
bool onnx::FunctionProto::has_name() const
```

Возвращает результат _internal_has_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11200–11202

```
11201 Возвращает _internal_has_name()
```

<a id="sym-289101"></a>

## onnx::FunctionProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11203 · function

```
void onnx::FunctionProto::clear_name()
```

AST · строки 11203–11206

```
11204 Вызывает name_.ClearToEmpty()
11205 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-289102"></a>

## onnx::FunctionProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11207 · function

```
const std::string & onnx::FunctionProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11207–11210

```
11209 Возвращает _internal_name()
```

<a id="sym-289103"></a>

## onnx::FunctionProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11213 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::FunctionProto::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 11213–11217

```
11214 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11215 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289104"></a>

## onnx::FunctionProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11218 · function

```
std::string * onnx::FunctionProto::mutable_name()
```

AST · строки 11218–11222

```
11219 Объявляет — std::string* _s = _internal_mutable_name();
11221 Возвращает _s
```

<a id="sym-289105"></a>

## onnx::FunctionProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11223 · function

```
const std::string & onnx::FunctionProto::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11223–11225

```
11224 Возвращает name_.Get()
```

<a id="sym-289106"></a>

## onnx::FunctionProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11226 · function

```
void onnx::FunctionProto::_internal_set_name(const std::string & value)
```

AST · строки 11226–11229

```
11227 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11228 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-289107"></a>

## onnx::FunctionProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11230 · function

```
std::string * onnx::FunctionProto::_internal_mutable_name()
```

AST · строки 11230–11233

```
11231 Обновляет _has_bits_[0] операцией |= с 0x00000001u
11232 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-289108"></a>

## onnx::FunctionProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11234 · function

```
std::string * onnx::FunctionProto::release_name()
```

AST · строки 11234–11247

```
11236 Если (!_internal_has_name())
11237   Возвращает nullptr
11239 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
11240 Объявляет — auto* p = name_.Release();
11241 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11242   Если (name_.IsDefault())
11243     Вызывает name_.Set("", GetArenaForAllocation())
11246 Возвращает p
```

<a id="sym-289109"></a>

## onnx::FunctionProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11248 · function

```
void onnx::FunctionProto::set_allocated_name(std::string * name)
```

AST · строки 11248–11261

```
11249 Если (name != nullptr)
11250   Обновляет _has_bits_[0] операцией |= с 0x00000001u
11251 Иначе
11252   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
11254 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
11255 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11256   Если (name_.IsDefault())
11257     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-289110"></a>

## onnx::FunctionProto::_internal_input_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11264 · function

```
int onnx::FunctionProto::_internal_input_size() const
```

Возвращает результат input_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11264–11266

```
11265 Возвращает input_.size()
```

<a id="sym-289111"></a>

## onnx::FunctionProto::input_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11267 · function

```
int onnx::FunctionProto::input_size() const
```

Возвращает результат _internal_input_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11267–11269

```
11268 Возвращает _internal_input_size()
```

<a id="sym-289112"></a>

## onnx::FunctionProto::clear_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11270 · function

```
void onnx::FunctionProto::clear_input()
```

Передаёт управление input_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11270–11272

```
11271 Вызывает input_.Clear()
```

<a id="sym-289113"></a>

## onnx::FunctionProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11273 · function

```
std::string * onnx::FunctionProto::add_input()
```

AST · строки 11273–11277

```
11274 Объявляет — std::string* _s = _internal_add_input();
11276 Возвращает _s
```

<a id="sym-289114"></a>

## onnx::FunctionProto::_internal_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11278 · function

```
const std::string & onnx::FunctionProto::_internal_input(int index) const
```

Возвращает результат input_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11278–11280

```
11279 Возвращает input_.Get(index)
```

<a id="sym-289115"></a>

## onnx::FunctionProto::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11281 · function

```
const std::string & onnx::FunctionProto::input(int index) const
```

Возвращает результат _internal_input с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11281–11284

```
11283 Возвращает _internal_input(index)
```

<a id="sym-289116"></a>

## onnx::FunctionProto::mutable_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11285 · function

```
std::string * onnx::FunctionProto::mutable_input(int index)
```

Возвращает результат input_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11285–11288

```
11287 Возвращает input_.Mutable(index)
```

<a id="sym-289117"></a>

## onnx::FunctionProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11289 · function

```
void onnx::FunctionProto::set_input(int index,const std::string & value)
```

AST · строки 11289–11292

```
11290 Вызывает input_.Mutable(index)->assign(value)
```

<a id="sym-289118"></a>

## onnx::FunctionProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11293 · function

```
void onnx::FunctionProto::set_input(int index,std::string && value)
```

AST · строки 11293–11296

```
11294 Вызывает input_.Mutable(index)->assign(std::move(value))
```

<a id="sym-289119"></a>

## onnx::FunctionProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11297 · function

```
void onnx::FunctionProto::set_input(int index,const char * value)
```

AST · строки 11297–11301

```
11298 Вызывает GOOGLE_DCHECK(value != nullptr)
11299 Вызывает input_.Mutable(index)->assign(value)
```

<a id="sym-289120"></a>

## onnx::FunctionProto::set_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11302 · function

```
void onnx::FunctionProto::set_input(int index,const char * value,size_t size)
```

AST · строки 11302–11306

```
11303 Вызывает input_.Mutable(index)->assign( reinterpret_cast<const char*>(value), size)
```

<a id="sym-289121"></a>

## onnx::FunctionProto::_internal_add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11307 · function

```
std::string * onnx::FunctionProto::_internal_add_input()
```

Возвращает результат input_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11307–11309

```
11308 Возвращает input_.Add()
```

<a id="sym-289122"></a>

## onnx::FunctionProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11310 · function

```
void onnx::FunctionProto::add_input(const std::string & value)
```

AST · строки 11310–11313

```
11311 Вызывает input_.Add()->assign(value)
```

<a id="sym-289123"></a>

## onnx::FunctionProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11314 · function

```
void onnx::FunctionProto::add_input(std::string && value)
```

AST · строки 11314–11317

```
11315 Вызывает input_.Add(std::move(value))
```

<a id="sym-289124"></a>

## onnx::FunctionProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11318 · function

```
void onnx::FunctionProto::add_input(const char * value)
```

AST · строки 11318–11322

```
11319 Вызывает GOOGLE_DCHECK(value != nullptr)
11320 Вызывает input_.Add()->assign(value)
```

<a id="sym-289125"></a>

## onnx::FunctionProto::add_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11323 · function

```
void onnx::FunctionProto::add_input(const char * value,size_t size)
```

AST · строки 11323–11326

```
11324 Вызывает input_.Add()->assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-289126"></a>

## onnx::FunctionProto::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11328 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::FunctionProto::input() const
```

AST · строки 11328–11331

```
11330 Возвращает input_
```

<a id="sym-289127"></a>

## onnx::FunctionProto::mutable_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11333 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::FunctionProto::mutable_input()
```

Применяет унарный оператор & к input_ и возвращает результат.

AST · строки 11333–11336

```
11335 Возвращает &input_
```

<a id="sym-289128"></a>

## onnx::FunctionProto::_internal_output_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11339 · function

```
int onnx::FunctionProto::_internal_output_size() const
```

Возвращает результат output_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11339–11341

```
11340 Возвращает output_.size()
```

<a id="sym-289129"></a>

## onnx::FunctionProto::output_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11342 · function

```
int onnx::FunctionProto::output_size() const
```

Возвращает результат _internal_output_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11342–11344

```
11343 Возвращает _internal_output_size()
```

<a id="sym-289130"></a>

## onnx::FunctionProto::clear_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11345 · function

```
void onnx::FunctionProto::clear_output()
```

Передаёт управление output_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11345–11347

```
11346 Вызывает output_.Clear()
```

<a id="sym-289131"></a>

## onnx::FunctionProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11348 · function

```
std::string * onnx::FunctionProto::add_output()
```

AST · строки 11348–11352

```
11349 Объявляет — std::string* _s = _internal_add_output();
11351 Возвращает _s
```

<a id="sym-289132"></a>

## onnx::FunctionProto::_internal_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11353 · function

```
const std::string & onnx::FunctionProto::_internal_output(int index) const
```

Возвращает результат output_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11353–11355

```
11354 Возвращает output_.Get(index)
```

<a id="sym-289133"></a>

## onnx::FunctionProto::output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11356 · function

```
const std::string & onnx::FunctionProto::output(int index) const
```

Возвращает результат _internal_output с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11356–11359

```
11358 Возвращает _internal_output(index)
```

<a id="sym-289134"></a>

## onnx::FunctionProto::mutable_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11360 · function

```
std::string * onnx::FunctionProto::mutable_output(int index)
```

Возвращает результат output_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11360–11363

```
11362 Возвращает output_.Mutable(index)
```

<a id="sym-289135"></a>

## onnx::FunctionProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11364 · function

```
void onnx::FunctionProto::set_output(int index,const std::string & value)
```

AST · строки 11364–11367

```
11365 Вызывает output_.Mutable(index)->assign(value)
```

<a id="sym-289136"></a>

## onnx::FunctionProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11368 · function

```
void onnx::FunctionProto::set_output(int index,std::string && value)
```

AST · строки 11368–11371

```
11369 Вызывает output_.Mutable(index)->assign(std::move(value))
```

<a id="sym-289137"></a>

## onnx::FunctionProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11372 · function

```
void onnx::FunctionProto::set_output(int index,const char * value)
```

AST · строки 11372–11376

```
11373 Вызывает GOOGLE_DCHECK(value != nullptr)
11374 Вызывает output_.Mutable(index)->assign(value)
```

<a id="sym-289138"></a>

## onnx::FunctionProto::set_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11377 · function

```
void onnx::FunctionProto::set_output(int index,const char * value,size_t size)
```

AST · строки 11377–11381

```
11378 Вызывает output_.Mutable(index)->assign( reinterpret_cast<const char*>(value), size)
```

<a id="sym-289139"></a>

## onnx::FunctionProto::_internal_add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11382 · function

```
std::string * onnx::FunctionProto::_internal_add_output()
```

Возвращает результат output_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11382–11384

```
11383 Возвращает output_.Add()
```

<a id="sym-289140"></a>

## onnx::FunctionProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11385 · function

```
void onnx::FunctionProto::add_output(const std::string & value)
```

AST · строки 11385–11388

```
11386 Вызывает output_.Add()->assign(value)
```

<a id="sym-289141"></a>

## onnx::FunctionProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11389 · function

```
void onnx::FunctionProto::add_output(std::string && value)
```

AST · строки 11389–11392

```
11390 Вызывает output_.Add(std::move(value))
```

<a id="sym-289142"></a>

## onnx::FunctionProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11393 · function

```
void onnx::FunctionProto::add_output(const char * value)
```

AST · строки 11393–11397

```
11394 Вызывает GOOGLE_DCHECK(value != nullptr)
11395 Вызывает output_.Add()->assign(value)
```

<a id="sym-289143"></a>

## onnx::FunctionProto::add_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11398 · function

```
void onnx::FunctionProto::add_output(const char * value,size_t size)
```

AST · строки 11398–11401

```
11399 Вызывает output_.Add()->assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-289144"></a>

## onnx::FunctionProto::output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11403 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::FunctionProto::output() const
```

AST · строки 11403–11406

```
11405 Возвращает output_
```

<a id="sym-289145"></a>

## onnx::FunctionProto::mutable_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11408 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::FunctionProto::mutable_output()
```

Применяет унарный оператор & к output_ и возвращает результат.

AST · строки 11408–11411

```
11410 Возвращает &output_
```

<a id="sym-289146"></a>

## onnx::FunctionProto::_internal_attribute_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11414 · function

```
int onnx::FunctionProto::_internal_attribute_size() const
```

Возвращает результат attribute_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11414–11416

```
11415 Возвращает attribute_.size()
```

<a id="sym-289147"></a>

## onnx::FunctionProto::attribute_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11417 · function

```
int onnx::FunctionProto::attribute_size() const
```

Возвращает результат _internal_attribute_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11417–11419

```
11418 Возвращает _internal_attribute_size()
```

<a id="sym-289148"></a>

## onnx::FunctionProto::clear_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11420 · function

```
void onnx::FunctionProto::clear_attribute()
```

Передаёт управление attribute_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11420–11422

```
11421 Вызывает attribute_.Clear()
```

<a id="sym-289149"></a>

## onnx::FunctionProto::add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11423 · function

```
std::string * onnx::FunctionProto::add_attribute()
```

AST · строки 11423–11427

```
11424 Объявляет — std::string* _s = _internal_add_attribute();
11426 Возвращает _s
```

<a id="sym-289150"></a>

## onnx::FunctionProto::_internal_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11428 · function

```
const std::string & onnx::FunctionProto::_internal_attribute(int index) const
```

Возвращает результат attribute_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11428–11430

```
11429 Возвращает attribute_.Get(index)
```

<a id="sym-289151"></a>

## onnx::FunctionProto::attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11431 · function

```
const std::string & onnx::FunctionProto::attribute(int index) const
```

Возвращает результат _internal_attribute с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11431–11434

```
11433 Возвращает _internal_attribute(index)
```

<a id="sym-289152"></a>

## onnx::FunctionProto::mutable_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11435 · function

```
std::string * onnx::FunctionProto::mutable_attribute(int index)
```

Возвращает результат attribute_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11435–11438

```
11437 Возвращает attribute_.Mutable(index)
```

<a id="sym-289153"></a>

## onnx::FunctionProto::set_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11439 · function

```
void onnx::FunctionProto::set_attribute(int index,const std::string & value)
```

AST · строки 11439–11442

```
11440 Вызывает attribute_.Mutable(index)->assign(value)
```

<a id="sym-289154"></a>

## onnx::FunctionProto::set_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11443 · function

```
void onnx::FunctionProto::set_attribute(int index,std::string && value)
```

AST · строки 11443–11446

```
11444 Вызывает attribute_.Mutable(index)->assign(std::move(value))
```

<a id="sym-289155"></a>

## onnx::FunctionProto::set_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11447 · function

```
void onnx::FunctionProto::set_attribute(int index,const char * value)
```

AST · строки 11447–11451

```
11448 Вызывает GOOGLE_DCHECK(value != nullptr)
11449 Вызывает attribute_.Mutable(index)->assign(value)
```

<a id="sym-289156"></a>

## onnx::FunctionProto::set_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11452 · function

```
void onnx::FunctionProto::set_attribute(int index,const char * value,size_t size)
```

AST · строки 11452–11456

```
11453 Вызывает attribute_.Mutable(index)->assign( reinterpret_cast<const char*>(value), size)
```

<a id="sym-289157"></a>

## onnx::FunctionProto::_internal_add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11457 · function

```
std::string * onnx::FunctionProto::_internal_add_attribute()
```

Возвращает результат attribute_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11457–11459

```
11458 Возвращает attribute_.Add()
```

<a id="sym-289158"></a>

## onnx::FunctionProto::add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11460 · function

```
void onnx::FunctionProto::add_attribute(const std::string & value)
```

AST · строки 11460–11463

```
11461 Вызывает attribute_.Add()->assign(value)
```

<a id="sym-289159"></a>

## onnx::FunctionProto::add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11464 · function

```
void onnx::FunctionProto::add_attribute(std::string && value)
```

AST · строки 11464–11467

```
11465 Вызывает attribute_.Add(std::move(value))
```

<a id="sym-289160"></a>

## onnx::FunctionProto::add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11468 · function

```
void onnx::FunctionProto::add_attribute(const char * value)
```

AST · строки 11468–11472

```
11469 Вызывает GOOGLE_DCHECK(value != nullptr)
11470 Вызывает attribute_.Add()->assign(value)
```

<a id="sym-289161"></a>

## onnx::FunctionProto::add_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11473 · function

```
void onnx::FunctionProto::add_attribute(const char * value,size_t size)
```

AST · строки 11473–11476

```
11474 Вызывает attribute_.Add()->assign(reinterpret_cast<const char*>(value), size)
```

<a id="sym-289162"></a>

## onnx::FunctionProto::attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11478 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::FunctionProto::attribute() const
```

AST · строки 11478–11481

```
11480 Возвращает attribute_
```

<a id="sym-289163"></a>

## onnx::FunctionProto::mutable_attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11483 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::FunctionProto::mutable_attribute()
```

Применяет унарный оператор & к attribute_ и возвращает результат.

AST · строки 11483–11486

```
11485 Возвращает &attribute_
```

<a id="sym-289164"></a>

## onnx::FunctionProto::_internal_node_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11489 · function

```
int onnx::FunctionProto::_internal_node_size() const
```

Возвращает результат node_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11489–11491

```
11490 Возвращает node_.size()
```

<a id="sym-289165"></a>

## onnx::FunctionProto::node_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11492 · function

```
int onnx::FunctionProto::node_size() const
```

Возвращает результат _internal_node_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11492–11494

```
11493 Возвращает _internal_node_size()
```

<a id="sym-289166"></a>

## onnx::FunctionProto::clear_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11495 · function

```
void onnx::FunctionProto::clear_node()
```

Передаёт управление node_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11495–11497

```
11496 Вызывает node_.Clear()
```

<a id="sym-289167"></a>

## onnx::FunctionProto::mutable_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11498 · function

```
::onnx::NodeProto * onnx::FunctionProto::mutable_node(int index)
```

Возвращает результат node_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11498–11501

```
11500 Возвращает node_.Mutable(index)
```

<a id="sym-289168"></a>

## onnx::FunctionProto::mutable_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11503 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::NodeProto> * onnx::FunctionProto::mutable_node()
```

Применяет унарный оператор & к node_ и возвращает результат.

AST · строки 11503–11506

```
11505 Возвращает &node_
```

<a id="sym-289169"></a>

## onnx::FunctionProto::_internal_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11507 · function

```
const::onnx::NodeProto & onnx::FunctionProto::_internal_node(int index) const
```

Возвращает результат node_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11507–11509

```
11508 Возвращает node_.Get(index)
```

<a id="sym-289170"></a>

## onnx::FunctionProto::node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11510 · function

```
const::onnx::NodeProto & onnx::FunctionProto::node(int index) const
```

Возвращает результат _internal_node с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11510–11513

```
11512 Возвращает _internal_node(index)
```

<a id="sym-289171"></a>

## onnx::FunctionProto::_internal_add_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11514 · function

```
::onnx::NodeProto * onnx::FunctionProto::_internal_add_node()
```

Возвращает результат node_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11514–11516

```
11515 Возвращает node_.Add()
```

<a id="sym-289172"></a>

## onnx::FunctionProto::add_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11517 · function

```
::onnx::NodeProto * onnx::FunctionProto::add_node()
```

AST · строки 11517–11521

```
11518 Объявляет — ::onnx::NodeProto* _add = _internal_add_node();
11520 Возвращает _add
```

<a id="sym-289173"></a>

## onnx::FunctionProto::node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11523 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::NodeProto> & onnx::FunctionProto::node() const
```

AST · строки 11523–11526

```
11525 Возвращает node_
```

<a id="sym-289174"></a>

## onnx::FunctionProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11529 · function

```
bool onnx::FunctionProto::_internal_has_doc_string() const
```

AST · строки 11529–11532

```
11530 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
11531 Возвращает value
```

<a id="sym-289175"></a>

## onnx::FunctionProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11533 · function

```
bool onnx::FunctionProto::has_doc_string() const
```

Возвращает результат _internal_has_doc_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11533–11535

```
11534 Возвращает _internal_has_doc_string()
```

<a id="sym-289176"></a>

## onnx::FunctionProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11536 · function

```
void onnx::FunctionProto::clear_doc_string()
```

AST · строки 11536–11539

```
11537 Вызывает doc_string_.ClearToEmpty()
11538 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-289177"></a>

## onnx::FunctionProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11540 · function

```
const std::string & onnx::FunctionProto::doc_string() const
```

Возвращает результат _internal_doc_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11540–11543

```
11542 Возвращает _internal_doc_string()
```

<a id="sym-289178"></a>

## onnx::FunctionProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11546 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::FunctionProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

AST · строки 11546–11550

```
11547 Обновляет _has_bits_[0] операцией |= с 0x00000002u
11548 Вызывает doc_string_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289179"></a>

## onnx::FunctionProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11551 · function

```
std::string * onnx::FunctionProto::mutable_doc_string()
```

AST · строки 11551–11555

```
11552 Объявляет — std::string* _s = _internal_mutable_doc_string();
11554 Возвращает _s
```

<a id="sym-289180"></a>

## onnx::FunctionProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11556 · function

```
const std::string & onnx::FunctionProto::_internal_doc_string() const
```

Возвращает результат doc_string_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11556–11558

```
11557 Возвращает doc_string_.Get()
```

<a id="sym-289181"></a>

## onnx::FunctionProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11559 · function

```
void onnx::FunctionProto::_internal_set_doc_string(const std::string & value)
```

AST · строки 11559–11562

```
11560 Обновляет _has_bits_[0] операцией |= с 0x00000002u
11561 Вызывает doc_string_.Set(value, GetArenaForAllocation())
```

<a id="sym-289182"></a>

## onnx::FunctionProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11563 · function

```
std::string * onnx::FunctionProto::_internal_mutable_doc_string()
```

AST · строки 11563–11566

```
11564 Обновляет _has_bits_[0] операцией |= с 0x00000002u
11565 Возвращает doc_string_.Mutable(GetArenaForAllocation())
```

<a id="sym-289183"></a>

## onnx::FunctionProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11567 · function

```
std::string * onnx::FunctionProto::release_doc_string()
```

AST · строки 11567–11580

```
11569 Если (!_internal_has_doc_string())
11570   Возвращает nullptr
11572 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
11573 Объявляет — auto* p = doc_string_.Release();
11574 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11575   Если (doc_string_.IsDefault())
11576     Вызывает doc_string_.Set("", GetArenaForAllocation())
11579 Возвращает p
```

<a id="sym-289184"></a>

## onnx::FunctionProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11581 · function

```
void onnx::FunctionProto::set_allocated_doc_string(std::string * doc_string)
```

AST · строки 11581–11594

```
11582 Если (doc_string != nullptr)
11583   Обновляет _has_bits_[0] операцией |= с 0x00000002u
11584 Иначе
11585   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
11587 Вызывает doc_string_.SetAllocated(doc_string, GetArenaForAllocation())
11588 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11589   Если (doc_string_.IsDefault())
11590     Вызывает doc_string_.Set("", GetArenaForAllocation())
```

<a id="sym-289185"></a>

## onnx::FunctionProto::_internal_opset_import_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11597 · function

```
int onnx::FunctionProto::_internal_opset_import_size() const
```

Возвращает результат opset_import_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11597–11599

```
11598 Возвращает opset_import_.size()
```

<a id="sym-289186"></a>

## onnx::FunctionProto::opset_import_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11600 · function

```
int onnx::FunctionProto::opset_import_size() const
```

Возвращает результат _internal_opset_import_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11600–11602

```
11601 Возвращает _internal_opset_import_size()
```

<a id="sym-289187"></a>

## onnx::FunctionProto::clear_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11603 · function

```
void onnx::FunctionProto::clear_opset_import()
```

Передаёт управление opset_import_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11603–11605

```
11604 Вызывает opset_import_.Clear()
```

<a id="sym-289188"></a>

## onnx::FunctionProto::mutable_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11606 · function

```
::onnx::OperatorSetIdProto * onnx::FunctionProto::mutable_opset_import(int index)
```

Возвращает результат opset_import_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11606–11609

```
11608 Возвращает opset_import_.Mutable(index)
```

<a id="sym-289189"></a>

## onnx::FunctionProto::mutable_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11611 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorSetIdProto> * onnx::FunctionProto::mutable_opset_import()
```

Применяет унарный оператор & к opset_import_ и возвращает результат.

AST · строки 11611–11614

```
11613 Возвращает &opset_import_
```

<a id="sym-289190"></a>

## onnx::FunctionProto::_internal_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11615 · function

```
const::onnx::OperatorSetIdProto & onnx::FunctionProto::_internal_opset_import(int index) const
```

Возвращает результат opset_import_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11615–11617

```
11616 Возвращает opset_import_.Get(index)
```

<a id="sym-289191"></a>

## onnx::FunctionProto::opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11618 · function

```
const::onnx::OperatorSetIdProto & onnx::FunctionProto::opset_import(int index) const
```

Возвращает результат _internal_opset_import с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11618–11621

```
11620 Возвращает _internal_opset_import(index)
```

<a id="sym-289192"></a>

## onnx::FunctionProto::_internal_add_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11622 · function

```
::onnx::OperatorSetIdProto * onnx::FunctionProto::_internal_add_opset_import()
```

Возвращает результат opset_import_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11622–11624

```
11623 Возвращает opset_import_.Add()
```

<a id="sym-289193"></a>

## onnx::FunctionProto::add_opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11625 · function

```
::onnx::OperatorSetIdProto * onnx::FunctionProto::add_opset_import()
```

AST · строки 11625–11629

```
11626 Объявляет — ::onnx::OperatorSetIdProto* _add = _internal_add_opset_import();
11628 Возвращает _add
```

<a id="sym-289194"></a>

## onnx::FunctionProto::opset_import

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11631 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorSetIdProto> & onnx::FunctionProto::opset_import() const
```

AST · строки 11631–11634

```
11633 Возвращает opset_import_
```

<a id="sym-289195"></a>

## onnx::FunctionProto::_internal_has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11637 · function

```
bool onnx::FunctionProto::_internal_has_domain() const
```

AST · строки 11637–11640

```
11638 Объявляет — bool value = (_has_bits_[0] & 0x00000004u) != 0;
11639 Возвращает value
```

<a id="sym-289196"></a>

## onnx::FunctionProto::has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11641 · function

```
bool onnx::FunctionProto::has_domain() const
```

Возвращает результат _internal_has_domain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11641–11643

```
11642 Возвращает _internal_has_domain()
```

<a id="sym-289197"></a>

## onnx::FunctionProto::clear_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11644 · function

```
void onnx::FunctionProto::clear_domain()
```

AST · строки 11644–11647

```
11645 Вызывает domain_.ClearToEmpty()
11646 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-289198"></a>

## onnx::FunctionProto::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11648 · function

```
const std::string & onnx::FunctionProto::domain() const
```

Возвращает результат _internal_domain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11648–11651

```
11650 Возвращает _internal_domain()
```

<a id="sym-289199"></a>

## onnx::FunctionProto::set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11654 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::FunctionProto::set_domain(ArgT0 && arg0,ArgT...args)
```

AST · строки 11654–11658

```
11655 Обновляет _has_bits_[0] операцией |= с 0x00000004u
11656 Вызывает domain_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289200"></a>

## onnx::FunctionProto::mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11659 · function

```
std::string * onnx::FunctionProto::mutable_domain()
```

AST · строки 11659–11663

```
11660 Объявляет — std::string* _s = _internal_mutable_domain();
11662 Возвращает _s
```

<a id="sym-289201"></a>

## onnx::FunctionProto::_internal_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11664 · function

```
const std::string & onnx::FunctionProto::_internal_domain() const
```

Возвращает результат domain_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11664–11666

```
11665 Возвращает domain_.Get()
```

<a id="sym-289202"></a>

## onnx::FunctionProto::_internal_set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11667 · function

```
void onnx::FunctionProto::_internal_set_domain(const std::string & value)
```

AST · строки 11667–11670

```
11668 Обновляет _has_bits_[0] операцией |= с 0x00000004u
11669 Вызывает domain_.Set(value, GetArenaForAllocation())
```

<a id="sym-289203"></a>

## onnx::FunctionProto::_internal_mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11671 · function

```
std::string * onnx::FunctionProto::_internal_mutable_domain()
```

AST · строки 11671–11674

```
11672 Обновляет _has_bits_[0] операцией |= с 0x00000004u
11673 Возвращает domain_.Mutable(GetArenaForAllocation())
```

<a id="sym-289204"></a>

## onnx::FunctionProto::release_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11675 · function

```
std::string * onnx::FunctionProto::release_domain()
```

AST · строки 11675–11688

```
11677 Если (!_internal_has_domain())
11678   Возвращает nullptr
11680 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
11681 Объявляет — auto* p = domain_.Release();
11682 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11683   Если (domain_.IsDefault())
11684     Вызывает domain_.Set("", GetArenaForAllocation())
11687 Возвращает p
```

<a id="sym-289205"></a>

## onnx::FunctionProto::set_allocated_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-ml.pb.h, строка 11689 · function

```
void onnx::FunctionProto::set_allocated_domain(std::string * domain)
```

AST · строки 11689–11702

```
11690 Если (domain != nullptr)
11691   Обновляет _has_bits_[0] операцией |= с 0x00000004u
11692 Иначе
11693   Обновляет _has_bits_[0] операцией &= с ~0x00000004u
11695 Вызывает domain_.SetAllocated(domain, GetArenaForAllocation())
11696 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
11697   Если (domain_.IsDefault())
11698     Вызывает domain_.Set("", GetArenaForAllocation())
```

<a id="sym-289206"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 54 · prototype

```
PROTOBUF_NAMESPACE_OPEN ONNX_API::onnx::OperatorProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-289207"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 55 · prototype

```
ONNX_API::onnx::OperatorSetProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-289208"></a>

## onnx::OperatorProto::OperatorProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 64 · function

```
onnx::OperatorProto::OperatorProto()
```

AST · строки 64–64

```
64 Инициализирует — : OperatorProto(nullptr)
64 Пустое тело функции.
```

<a id="sym-289209"></a>

## onnx::OperatorProto::OperatorProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 66 · prototype

```
PROTOBUF_CONSTEXPR onnx::OperatorProto::OperatorProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-289210"></a>

## onnx::OperatorProto::OperatorProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 68 · prototype

```
onnx::OperatorProto::OperatorProto(const OperatorProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-289211"></a>

## onnx::OperatorProto::OperatorProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 69 · function

```
onnx::OperatorProto::OperatorProto(OperatorProto && from)
```

AST · строки 69–72

```
70 Инициализирует — : OperatorProto()
71 Записывает в *this значение ::std::move(from)
```

<a id="sym-289212"></a>

## onnx::OperatorProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 74 · function

```
OperatorProto & onnx::OperatorProto::operator =(const OperatorProto & from)
```

Границы Ctags · строки 74–77

```
75 Вызывает CopyFrom(from)
76 Возвращает *this
```

<a id="sym-289213"></a>

## onnx::OperatorProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 78 · function

```
OperatorProto & onnx::OperatorProto::operator =(OperatorProto && from)
```

Границы Ctags с фрагментами · строки 78–90

```
79 Если (this == &from)
79   Возвращает *this
80 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
85   Вызывает InternalSwap(&from)
86 Иначе
87   Вызывает CopyFrom(from)
89 Возвращает *this
```

<a id="sym-289214"></a>

## onnx::OperatorProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 92 · function

```
const std::string & onnx::OperatorProto::unknown_fields() const
```

Границы Ctags · строки 92–94

```
93 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-289215"></a>

## onnx::OperatorProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 95 · function

```
std::string * onnx::OperatorProto::mutable_unknown_fields()
```

AST · строки 95–97

```
96 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-289216"></a>

## onnx::OperatorProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 99 · function

```
const OperatorProto & onnx::OperatorProto::default_instance()
```

Границы Ctags · строки 99–101

```
100 Возвращает *internal_default_instance()
```

<a id="sym-289217"></a>

## onnx::OperatorProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 102 · function

```
const OperatorProto * onnx::OperatorProto::internal_default_instance()
```

AST · строки 102–105

```
103 Возвращает reinterpret_cast<const OperatorProto*>( &_OperatorProto_default_instance_)
```

<a id="sym-289218"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 109 · function

```
void onnx::swap(OperatorProto & a,OperatorProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает a.Swap(&b)
```

<a id="sym-289219"></a>

## onnx::OperatorProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 112 · function

```
void onnx::OperatorProto::Swap(OperatorProto * other)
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

<a id="sym-289220"></a>

## onnx::OperatorProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 125 · function

```
void onnx::OperatorProto::UnsafeArenaSwap(OperatorProto * other)
```

AST · строки 125–129

```
126 Если (other == this)
126   Завершает вызов без значения
127 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
128 Вызывает InternalSwap(other)
```

<a id="sym-289221"></a>

## onnx::OperatorProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 133 · function

```
OperatorProto * onnx::OperatorProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 133–135

```
134 Возвращает CreateMaybeMessage<OperatorProto>(arena)
```

<a id="sym-289222"></a>

## onnx::OperatorProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 136 · prototype

```
void onnx::OperatorProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-289223"></a>

## onnx::OperatorProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 137 · prototype

```
void onnx::OperatorProto::CopyFrom(const OperatorProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-0290.md#sym-289212) · [строка 87](symbols-0290.md#sym-289213)

<a id="sym-289224"></a>

## onnx::OperatorProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 138 · prototype

```
void onnx::OperatorProto::MergeFrom(const OperatorProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-289225"></a>

## onnx::OperatorProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 139 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::OperatorProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-289226"></a>

## onnx::OperatorProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 140 · prototype

```
bool onnx::OperatorProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-289227"></a>

## onnx::OperatorProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 142 · prototype

```
size_t onnx::OperatorProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-289228"></a>

## onnx::OperatorProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 143 · prototype

```
const char * onnx::OperatorProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-289229"></a>

## onnx::OperatorProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 144 · prototype

```
uint8_t * onnx::OperatorProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-289230"></a>

## onnx::OperatorProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 146 · function

```
int onnx::OperatorProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает _cached_size_.Get()
```

<a id="sym-289231"></a>

## onnx::OperatorProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 149 · prototype

```
void onnx::OperatorProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-289232"></a>

## onnx::OperatorProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 150 · prototype

```
void onnx::OperatorProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-289233"></a>

## onnx::OperatorProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 151 · prototype

```
void onnx::OperatorProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-289234"></a>

## onnx::OperatorProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 152 · prototype

```
void onnx::OperatorProto::InternalSwap(OperatorProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 85](symbols-0290.md#sym-289213) · [строка 128](symbols-0290.md#sym-289220)

<a id="sym-289235"></a>

## onnx::OperatorProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 156 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::OperatorProto::FullMessageName()
```

AST · строки 156–158

```
157 Возвращает "onnx.OperatorProto"
```

<a id="sym-289236"></a>

## onnx::OperatorProto::OperatorProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 160 · prototype

```
onnx::OperatorProto::OperatorProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-289237"></a>

## onnx::OperatorProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 164 · prototype

```
std::string onnx::OperatorProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-289238"></a>

## onnx::OperatorProto::has_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 177 · prototype

```
bool onnx::OperatorProto::has_op_type() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289394)

Комментарий исходника

```
optional string op_type = 1;
```

<a id="sym-289239"></a>

## onnx::OperatorProto::_internal_has_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 179 · prototype

```
bool onnx::OperatorProto::_internal_has_op_type() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289393)

<a id="sym-289240"></a>

## onnx::OperatorProto::clear_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 181 · prototype

```
void onnx::OperatorProto::clear_op_type()
```

[Разбор связанной реализации](symbols-0290.md#sym-289395)

<a id="sym-289241"></a>

## onnx::OperatorProto::op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 182 · prototype

```
const std::string & onnx::OperatorProto::op_type() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289396)

<a id="sym-289242"></a>

## onnx::OperatorProto::set_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 184 · prototype

```
void onnx::OperatorProto::set_op_type(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-289243"></a>

## onnx::OperatorProto::mutable_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 185 · prototype

```
std::string * onnx::OperatorProto::mutable_op_type()
```

[Разбор связанной реализации](symbols-0290.md#sym-289398)

<a id="sym-289244"></a>

## onnx::OperatorProto::release_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 186 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OperatorProto::release_op_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-289245"></a>

## onnx::OperatorProto::set_allocated_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 187 · prototype

```
void onnx::OperatorProto::set_allocated_op_type(std::string * op_type)
```

[Разбор связанной реализации](symbols-0290.md#sym-289403)

<a id="sym-289246"></a>

## onnx::OperatorProto::_internal_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 189 · prototype

```
const std::string & onnx::OperatorProto::_internal_op_type() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289399)

<a id="sym-289247"></a>

## onnx::OperatorProto::_internal_set_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 190 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorProto::_internal_set_op_type(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-289248"></a>

## onnx::OperatorProto::_internal_mutable_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 191 · prototype

```
std::string * onnx::OperatorProto::_internal_mutable_op_type()
```

[Разбор связанной реализации](symbols-0290.md#sym-289401)

<a id="sym-289249"></a>

## onnx::OperatorProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 195 · prototype

```
bool onnx::OperatorProto::has_doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289419)

Комментарий исходника

```
optional string doc_string = 10;
```

<a id="sym-289250"></a>

## onnx::OperatorProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 197 · prototype

```
bool onnx::OperatorProto::_internal_has_doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289418)

<a id="sym-289251"></a>

## onnx::OperatorProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 199 · prototype

```
void onnx::OperatorProto::clear_doc_string()
```

[Разбор связанной реализации](symbols-0290.md#sym-289420)

<a id="sym-289252"></a>

## onnx::OperatorProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 200 · prototype

```
const std::string & onnx::OperatorProto::doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289421)

<a id="sym-289253"></a>

## onnx::OperatorProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 202 · prototype

```
void onnx::OperatorProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-289254"></a>

## onnx::OperatorProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 203 · prototype

```
std::string * onnx::OperatorProto::mutable_doc_string()
```

[Разбор связанной реализации](symbols-0290.md#sym-289423)

<a id="sym-289255"></a>

## onnx::OperatorProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 204 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OperatorProto::release_doc_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-289256"></a>

## onnx::OperatorProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 205 · prototype

```
void onnx::OperatorProto::set_allocated_doc_string(std::string * doc_string)
```

[Разбор связанной реализации](symbols-0290.md#sym-289428)

<a id="sym-289257"></a>

## onnx::OperatorProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 207 · prototype

```
const std::string & onnx::OperatorProto::_internal_doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289424)

<a id="sym-289258"></a>

## onnx::OperatorProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 208 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorProto::_internal_set_doc_string(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-289259"></a>

## onnx::OperatorProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 209 · prototype

```
std::string * onnx::OperatorProto::_internal_mutable_doc_string()
```

[Разбор связанной реализации](symbols-0290.md#sym-289426)

<a id="sym-289260"></a>

## onnx::OperatorProto::has_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 213 · prototype

```
bool onnx::OperatorProto::has_since_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289405)

Комментарий исходника

```
optional int64 since_version = 2;
```

<a id="sym-289261"></a>

## onnx::OperatorProto::_internal_has_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 215 · prototype

```
bool onnx::OperatorProto::_internal_has_since_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289404)

<a id="sym-289262"></a>

## onnx::OperatorProto::clear_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 217 · prototype

```
void onnx::OperatorProto::clear_since_version()
```

[Разбор связанной реализации](symbols-0290.md#sym-289406)

<a id="sym-289263"></a>

## onnx::OperatorProto::since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 218 · prototype

```
int64_t onnx::OperatorProto::since_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289408)

<a id="sym-289264"></a>

## onnx::OperatorProto::set_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 219 · prototype

```
void onnx::OperatorProto::set_since_version(int64_t value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289410)

<a id="sym-289265"></a>

## onnx::OperatorProto::_internal_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 221 · prototype

```
int64_t onnx::OperatorProto::_internal_since_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289407)

<a id="sym-289266"></a>

## onnx::OperatorProto::_internal_set_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 222 · prototype

```
void onnx::OperatorProto::_internal_set_since_version(int64_t value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289409)

<a id="sym-289267"></a>

## onnx::OperatorProto::has_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 226 · prototype

```
bool onnx::OperatorProto::has_status() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289412)

Комментарий исходника

```
optional .onnx.OperatorStatus status = 3;
```

<a id="sym-289268"></a>

## onnx::OperatorProto::_internal_has_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 228 · prototype

```
bool onnx::OperatorProto::_internal_has_status() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289411)

<a id="sym-289269"></a>

## onnx::OperatorProto::clear_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 230 · prototype

```
void onnx::OperatorProto::clear_status()
```

[Разбор связанной реализации](symbols-0290.md#sym-289413)

<a id="sym-289270"></a>

## onnx::OperatorProto::status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 231 · prototype

```
::onnx::OperatorStatus onnx::OperatorProto::status() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289415)

<a id="sym-289271"></a>

## onnx::OperatorProto::set_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 232 · prototype

```
void onnx::OperatorProto::set_status(::onnx::OperatorStatus value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289417)

<a id="sym-289272"></a>

## onnx::OperatorProto::_internal_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 234 · prototype

```
::onnx::OperatorStatus onnx::OperatorProto::_internal_status() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289414)

<a id="sym-289273"></a>

## onnx::OperatorProto::_internal_set_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 235 · prototype

```
void onnx::OperatorProto::_internal_set_status(::onnx::OperatorStatus value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289416)

<a id="sym-289274"></a>

## onnx::OperatorSetProto::OperatorSetProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 258 · function

```
onnx::OperatorSetProto::OperatorSetProto()
```

AST · строки 258–258

```
258 Инициализирует — : OperatorSetProto(nullptr)
258 Пустое тело функции.
```

<a id="sym-289275"></a>

## onnx::OperatorSetProto::OperatorSetProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 260 · prototype

```
PROTOBUF_CONSTEXPR onnx::OperatorSetProto::OperatorSetProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-289276"></a>

## onnx::OperatorSetProto::OperatorSetProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 262 · prototype

```
onnx::OperatorSetProto::OperatorSetProto(const OperatorSetProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-289277"></a>

## onnx::OperatorSetProto::OperatorSetProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 263 · function

```
onnx::OperatorSetProto::OperatorSetProto(OperatorSetProto && from)
```

AST · строки 263–266

```
264 Инициализирует — : OperatorSetProto()
265 Записывает в *this значение ::std::move(from)
```

<a id="sym-289278"></a>

## onnx::OperatorSetProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 268 · function

```
OperatorSetProto & onnx::OperatorSetProto::operator =(const OperatorSetProto & from)
```

Границы Ctags · строки 268–271

```
269 Вызывает CopyFrom(from)
270 Возвращает *this
```

<a id="sym-289279"></a>

## onnx::OperatorSetProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 272 · function

```
OperatorSetProto & onnx::OperatorSetProto::operator =(OperatorSetProto && from)
```

Границы Ctags с фрагментами · строки 272–284

```
273 Если (this == &from)
273   Возвращает *this
274 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
279   Вызывает InternalSwap(&from)
280 Иначе
281   Вызывает CopyFrom(from)
283 Возвращает *this
```

<a id="sym-289280"></a>

## onnx::OperatorSetProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 286 · function

```
const std::string & onnx::OperatorSetProto::unknown_fields() const
```

Границы Ctags · строки 286–288

```
287 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-289281"></a>

## onnx::OperatorSetProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 289 · function

```
std::string * onnx::OperatorSetProto::mutable_unknown_fields()
```

AST · строки 289–291

```
290 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-289282"></a>

## onnx::OperatorSetProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 293 · function

```
const OperatorSetProto & onnx::OperatorSetProto::default_instance()
```

Границы Ctags · строки 293–295

```
294 Возвращает *internal_default_instance()
```

<a id="sym-289283"></a>

## onnx::OperatorSetProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 296 · function

```
const OperatorSetProto * onnx::OperatorSetProto::internal_default_instance()
```

AST · строки 296–299

```
297 Возвращает reinterpret_cast<const OperatorSetProto*>( &_OperatorSetProto_default_instance_)
```

<a id="sym-289284"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 303 · function

```
void onnx::swap(OperatorSetProto & a,OperatorSetProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 303–305

```
304 Вызывает a.Swap(&b)
```

<a id="sym-289285"></a>

## onnx::OperatorSetProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 306 · function

```
void onnx::OperatorSetProto::Swap(OperatorSetProto * other)
```

AST файла с фрагментами · строки 306–1236

```
307 Если (other == this)
307   Завершает вызов без значения
308 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
309   Если (GetOwningArena() != nullptr && GetOwningArena() == other->GetOwningArena())
311     Операция — #else // PROTOBUF_FORCE_COPY_IN_SWAP
312     Если (GetOwningArena() == other->GetOwningArena())
313       Операция — #endif // !PROTOBUF_FORCE_COPY_IN_SWAP
314       Вызывает InternalSwap(other)
315     Иначе
316       Вызывает ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other)
319   Вложенное определение — void UnsafeArenaSwap(OperatorSetProto* other) {
327   Вложенное определение — OperatorSetProto* New(::PROTOBUF_NAMESPACE_ID::Arena* arena = nullptr) const final {
330   Объявляет — void CheckTypeAndMergeFrom(const ::PROTOBUF_NAMESPACE_ID::MessageLite& from) final;
331   Объявляет — void CopyFrom(const OperatorSetProto& from);
332   Объявляет — void MergeFrom(const OperatorSetProto& from);
333   Объявляет — PROTOBUF_ATTRIBUTE_REINITIALIZES void Clear() final;
334   Объявляет — bool IsInitialized() const final;
336   Объявляет — size_t ByteSizeLong() const final;
337   Объявляет — const char* _InternalParse(const char* ptr, ::PROTOBUF_NAMESPACE_ID::internal::ParseContext* ctx) final;
338   Объявляет — uint8_t* _InternalSerialize( uint8_t* target, ::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream* stream) const final;
340   Вложенное определение — int GetCachedSize() const final { return _cached_size_.Get(); }
342   Операция — private: void SharedCtor();
344   Объявляет — void SharedDtor();
345   Объявляет — void SetCachedSize(int size) const;
346   Объявляет — void InternalSwap(OperatorSetProto* other);
348   Операция — private: friend class ::PROTOBUF_NAMESPACE_ID::internal::AnyMetadata;
350   Вложенное определение — static ::PROTOBUF_NAMESPACE_ID::StringPiece FullMessageName() {
353   Операция — protected: explicit OperatorSetProto(::PROTOBUF_NAMESPACE_ID::Arena* arena, bool is_message_owned = false);
356   Операция — public: std::string GetTypeName() const final;
364   Операция — enum : int { kOperatorFieldNumber = 8, kFunctionsFieldNumber = 9, kMagicFieldNumber = 1, kIrVersionPrereleaseFieldNumber = 3, kDomainFieldNumber = 4, kDocStringFieldNumber = 6, kIrBuildMetadataFieldNumber = 7, kIrVersionFieldNumber = 2, kOpsetVersionFieldNumber = 5, }
376   Объявляет — int operator__size() const;
377   Операция — private: int _internal_operator__size() const;
379   Операция — public: void clear_operator_();
381   Объявляет — ::onnx::OperatorProto* mutable_operator_(int index);
382   Объявляет — ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::OperatorProto >* mutable_operator_();
384   Операция — private: const ::onnx::OperatorProto& _internal_operator_(int index) const;
386   Объявляет — ::onnx::OperatorProto* _internal_add_operator_();
387   Операция — public: const ::onnx::OperatorProto& operator_(int index) const;
389   Объявляет — ::onnx::OperatorProto* add_operator_();
390   Объявляет — const ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::OperatorProto >& operator_() const;
394   Объявляет — int functions_size() const;
395   Операция — private: int _internal_functions_size() const;
397   Операция — public: void clear_functions();
399   Объявляет — ::onnx::FunctionProto* mutable_functions(int index);
400   Объявляет — ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::FunctionProto >* mutable_functions();
402   Операция — private: const ::onnx::FunctionProto& _internal_functions(int index) const;
404   Объявляет — ::onnx::FunctionProto* _internal_add_functions();
405   Операция — public: const ::onnx::FunctionProto& functions(int index) const;
407   Объявляет — ::onnx::FunctionProto* add_functions();
408   Объявляет — const ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::FunctionProto >& functions() const;
412   Объявляет — bool has_magic() const;
413   Операция — private: bool _internal_has_magic() const;
415   Операция — public: void clear_magic();
417   Объявляет — const std::string& magic() const;
418   Операция — template <typename ArgT0 = const std::string&, typename... ArgT> void set_magic(ArgT0&& arg0, ArgT... args);
420   Объявляет — std::string* mutable_magic();
421   Объявляет — PROTOBUF_NODISCARD std::string* release_magic();
422   Объявляет — void set_allocated_magic(std::string* magic);
423   Операция — private: const std::string& _internal_magic() const;
425   Объявляет — inline PROTOBUF_ALWAYS_INLINE void _internal_set_magic(const std::string& value);
426   Объявляет — std::string* _internal_mutable_magic();
427   Операция — public: // optional string ir_version_prerelease = 3; bool has_ir_version_prerelease() const;
431   Операция — private: bool _internal_has_ir_version_prerelease() const;
433   Операция — public: void clear_ir_version_prerelease();
435   Объявляет — const std::string& ir_version_prerelease() const;
436   Операция — template <typename ArgT0 = const std::string&, typename... ArgT> void set_ir_version_prerelease(ArgT0&& arg0, ArgT... args);
438   Объявляет — std::string* mutable_ir_version_prerelease();
439   Объявляет — PROTOBUF_NODISCARD std::string* release_ir_version_prerelease();
440   Объявляет — void set_allocated_ir_version_prerelease(std::string* ir_version_prerelease);
441   Операция — private: const std::string& _internal_ir_version_prerelease() const;
443   Объявляет — inline PROTOBUF_ALWAYS_INLINE void _internal_set_ir_version_prerelease(const std::string& value);
444   Объявляет — std::string* _internal_mutable_ir_version_prerelease();
445   Операция — public: // optional string domain = 4; bool has_domain() const;
449   Операция — private: bool _internal_has_domain() const;
451   Операция — public: void clear_domain();
453   Объявляет — const std::string& domain() const;
454   Операция — template <typename ArgT0 = const std::string&, typename... ArgT> void set_domain(ArgT0&& arg0, ArgT... args);
456   Объявляет — std::string* mutable_domain();
457   Объявляет — PROTOBUF_NODISCARD std::string* release_domain();
458   Объявляет — void set_allocated_domain(std::string* domain);
459   Операция — private: const std::string& _internal_domain() const;
461   Объявляет — inline PROTOBUF_ALWAYS_INLINE void _internal_set_domain(const std::string& value);
462   Объявляет — std::string* _internal_mutable_domain();
463   Операция — public: // optional string doc_string = 6; bool has_doc_string() const;
467   Операция — private: bool _internal_has_doc_string() const;
469   Операция — public: void clear_doc_string();
471   Объявляет — const std::string& doc_string() const;
472   Операция — template <typename ArgT0 = const std::string&, typename... ArgT> void set_doc_string(ArgT0&& arg0, ArgT... args);
474   Объявляет — std::string* mutable_doc_string();
475   Объявляет — PROTOBUF_NODISCARD std::string* release_doc_string();
476   Объявляет — void set_allocated_doc_string(std::string* doc_string);
477   Операция — private: const std::string& _internal_doc_string() const;
479   Объявляет — inline PROTOBUF_ALWAYS_INLINE void _internal_set_doc_string(const std::string& value);
480   Объявляет — std::string* _internal_mutable_doc_string();
481   Операция — public: // optional string ir_build_metadata = 7; bool has_ir_build_metadata() const;
485   Операция — private: bool _internal_has_ir_build_metadata() const;
487   Операция — public: void clear_ir_build_metadata();
489   Объявляет — const std::string& ir_build_metadata() const;
490   Операция — template <typename ArgT0 = const std::string&, typename... ArgT> void set_ir_build_metadata(ArgT0&& arg0, ArgT... args);
492   Объявляет — std::string* mutable_ir_build_metadata();
493   Объявляет — PROTOBUF_NODISCARD std::string* release_ir_build_metadata();
494   Объявляет — void set_allocated_ir_build_metadata(std::string* ir_build_metadata);
495   Операция — private: const std::string& _internal_ir_build_metadata() const;
497   Объявляет — inline PROTOBUF_ALWAYS_INLINE void _internal_set_ir_build_metadata(const std::string& value);
498   Объявляет — std::string* _internal_mutable_ir_build_metadata();
499   Операция — public: // optional int64 ir_version = 2; bool has_ir_version() const;
503   Операция — private: bool _internal_has_ir_version() const;
505   Операция — public: void clear_ir_version();
507   Объявляет — int64_t ir_version() const;
508   Объявляет — void set_ir_version(int64_t value);
509   Операция — private: int64_t _internal_ir_version() const;
511   Объявляет — void _internal_set_ir_version(int64_t value);
512   Операция — public: // optional int64 opset_version = 5; bool has_opset_version() const;
516   Операция — private: bool _internal_has_opset_version() const;
518   Операция — public: void clear_opset_version();
520   Объявляет — int64_t opset_version() const;
521   Объявляет — void set_opset_version(int64_t value);
522   Операция — private: int64_t _internal_opset_version() const;
524   Объявляет — void _internal_set_opset_version(int64_t value);
525   Операция — public: // @@protoc_insertion_point(class_scope:onnx.OperatorSetProto) private: class _Internal;
531   Операция — template <typename T> friend class ::PROTOBUF_NAMESPACE_ID::Arena::InternalHelper;
532   Операция — typedef void InternalArenaConstructable_;
533   Операция — typedef void DestructorSkippable_;
534   Объявляет — ::PROTOBUF_NAMESPACE_ID::internal::HasBits<1> _has_bits_;
535   Объявляет — mutable ::PROTOBUF_NAMESPACE_ID::internal::CachedSize _cached_size_;
536   Объявляет — ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::OperatorProto > operator__;
537   Объявляет — ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::FunctionProto > functions_;
538   Объявляет — ::PROTOBUF_NAMESPACE_ID::internal::ArenaStringPtr magic_;
539   Объявляет — ::PROTOBUF_NAMESPACE_ID::internal::ArenaStringPtr ir_version_prerelease_;
540   Объявляет — ::PROTOBUF_NAMESPACE_ID::internal::ArenaStringPtr domain_;
541   Объявляет — ::PROTOBUF_NAMESPACE_ID::internal::ArenaStringPtr doc_string_;
542   Объявляет — ::PROTOBUF_NAMESPACE_ID::internal::ArenaStringPtr ir_build_metadata_;
543   Объявляет — int64_t ir_version_;
544   Объявляет — int64_t opset_version_;
545   Объявляет — friend struct ::TableStruct_onnx_2fonnx_2doperators_2dml_2eproto;
546   Фрагмент с неоднозначным синтаксисом — }
546   Операция — ;
552   Ветка препроцессора — #ifdef __GNUC__
553     Операция — #pragma GCC diagnostic push
554     Операция — #pragma GCC diagnostic ignored "-Wstrict-aliasing"
559   Вложенное определение — inline bool OperatorProto::_internal_has_op_type() const {
563   Вложенное определение — inline bool OperatorProto::has_op_type() const {
566   Вложенное определение — inline void OperatorProto::clear_op_type() {
570   Вложенное определение — inline const std::string& OperatorProto::op_type() const {
574   Операция — template <typename ArgT0, typename... ArgT> inline PROTOBUF_ALWAYS_INLINE void OperatorProto::set_op_type(ArgT0&& arg0, ArgT... args) { _has_bits_[0] |= 0x00000001u; op_type_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation()); // @@protoc_insertion_point(field_set:onnx.OperatorProto.op_type) }
581   Вложенное определение — inline std::string* OperatorProto::mutable_op_type() {
586   Вложенное определение — inline const std::string& OperatorProto::_internal_op_type() const {
589   Вложенное определение — inline void OperatorProto::_internal_set_op_type(const std::string& value) {
593   Вложенное определение — inline std::string* OperatorProto::_internal_mutable_op_type() {
597   Вложенное определение — inline std::string* OperatorProto::release_op_type() {
611   Вложенное определение — inline void OperatorProto::set_allocated_op_type(std::string* op_type) {
627   Вложенное определение — inline bool OperatorProto::_internal_has_since_version() const {
631   Вложенное определение — inline bool OperatorProto::has_since_version() const {
634   Вложенное определение — inline void OperatorProto::clear_since_version() {
638   Вложенное определение — inline int64_t OperatorProto::_internal_since_version() const {
641   Вложенное определение — inline int64_t OperatorProto::since_version() const {
645   Вложенное определение — inline void OperatorProto::_internal_set_since_version(int64_t value) {
649   Вложенное определение — inline void OperatorProto::set_since_version(int64_t value) {
655   Вложенное определение — inline bool OperatorProto::_internal_has_status() const {
659   Вложенное определение — inline bool OperatorProto::has_status() const {
662   Вложенное определение — inline void OperatorProto::clear_status() {
666   Вложенное определение — inline ::onnx::OperatorStatus OperatorProto::_internal_status() const {
669   Вложенное определение — inline ::onnx::OperatorStatus OperatorProto::status() const {
673   Вложенное определение — inline void OperatorProto::_internal_set_status(::onnx::OperatorStatus value) {
678   Вложенное определение — inline void OperatorProto::set_status(::onnx::OperatorStatus value) {
684   Вложенное определение — inline bool OperatorProto::_internal_has_doc_string() const {
688   Вложенное определение — inline bool OperatorProto::has_doc_string() const {
691   Вложенное определение — inline void OperatorProto::clear_doc_string() {
695   Вложенное определение — inline const std::string& OperatorProto::doc_string() const {
699   Операция — template <typename ArgT0, typename... ArgT> inline PROTOBUF_ALWAYS_INLINE void OperatorProto::set_doc_string(ArgT0&& arg0, ArgT... args) { _has_bits_[0] |= 0x00000002u; doc_string_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation()); // @@protoc_insertion_point(field_set:onnx.OperatorProto.doc_string) }
706   Вложенное определение — inline std::string* OperatorProto::mutable_doc_string() {
711   Вложенное определение — inline const std::string& OperatorProto::_internal_doc_string() const {
714   Вложенное определение — inline void OperatorProto::_internal_set_doc_string(const std::string& value) {
718   Вложенное определение — inline std::string* OperatorProto::_internal_mutable_doc_string() {
722   Вложенное определение — inline std::string* OperatorProto::release_doc_string() {
736   Вложенное определение — inline void OperatorProto::set_allocated_doc_string(std::string* doc_string) {
756   Вложенное определение — inline bool OperatorSetProto::_internal_has_magic() const {
760   Вложенное определение — inline bool OperatorSetProto::has_magic() const {
763   Вложенное определение — inline void OperatorSetProto::clear_magic() {
767   Вложенное определение — inline const std::string& OperatorSetProto::magic() const {
771   Операция — template <typename ArgT0, typename... ArgT> inline PROTOBUF_ALWAYS_INLINE void OperatorSetProto::set_magic(ArgT0&& arg0, ArgT... args) { _has_bits_[0] |= 0x00000001u; magic_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation()); // @@protoc_insertion_point(field_set:onnx.OperatorSetProto.magic) }
778   Вложенное определение — inline std::string* OperatorSetProto::mutable_magic() {
783   Вложенное определение — inline const std::string& OperatorSetProto::_internal_magic() const {
786   Вложенное определение — inline void OperatorSetProto::_internal_set_magic(const std::string& value) {
790   Вложенное определение — inline std::string* OperatorSetProto::_internal_mutable_magic() {
794   Вложенное определение — inline std::string* OperatorSetProto::release_magic() {
808   Вложенное определение — inline void OperatorSetProto::set_allocated_magic(std::string* magic) {
824   Вложенное определение — inline bool OperatorSetProto::_internal_has_ir_version() const {
828   Вложенное определение — inline bool OperatorSetProto::has_ir_version() const {
831   Вложенное определение — inline void OperatorSetProto::clear_ir_version() {
835   Вложенное определение — inline int64_t OperatorSetProto::_internal_ir_version() const {
838   Вложенное определение — inline int64_t OperatorSetProto::ir_version() const {
842   Вложенное определение — inline void OperatorSetProto::_internal_set_ir_version(int64_t value) {
846   Вложенное определение — inline void OperatorSetProto::set_ir_version(int64_t value) {
852   Вложенное определение — inline bool OperatorSetProto::_internal_has_ir_version_prerelease() const {
856   Вложенное определение — inline bool OperatorSetProto::has_ir_version_prerelease() const {
859   Вложенное определение — inline void OperatorSetProto::clear_ir_version_prerelease() {
863   Вложенное определение — inline const std::string& OperatorSetProto::ir_version_prerelease() const {
867   Операция — template <typename ArgT0, typename... ArgT> inline PROTOBUF_ALWAYS_INLINE void OperatorSetProto::set_ir_version_prerelease(ArgT0&& arg0, ArgT... args) { _has_bits_[0] |= 0x00000002u; ir_version_prerelease_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation()); // @@protoc_insertion_point(field_set:onnx.OperatorSetProto.ir_version_prerelease) }
874   Вложенное определение — inline std::string* OperatorSetProto::mutable_ir_version_prerelease() {
879   Вложенное определение — inline const std::string& OperatorSetProto::_internal_ir_version_prerelease() const {
882   Вложенное определение — inline void OperatorSetProto::_internal_set_ir_version_prerelease(const std::string& value) {
886   Вложенное определение — inline std::string* OperatorSetProto::_internal_mutable_ir_version_prerelease() {
890   Вложенное определение — inline std::string* OperatorSetProto::release_ir_version_prerelease() {
904   Вложенное определение — inline void OperatorSetProto::set_allocated_ir_version_prerelease(std::string* ir_version_prerelease) {
920   Вложенное определение — inline bool OperatorSetProto::_internal_has_ir_build_metadata() const {
924   Вложенное определение — inline bool OperatorSetProto::has_ir_build_metadata() const {
927   Вложенное определение — inline void OperatorSetProto::clear_ir_build_metadata() {
931   Вложенное определение — inline const std::string& OperatorSetProto::ir_build_metadata() const {
935   Операция — template <typename ArgT0, typename... ArgT> inline PROTOBUF_ALWAYS_INLINE void OperatorSetProto::set_ir_build_metadata(ArgT0&& arg0, ArgT... args) { _has_bits_[0] |= 0x00000010u; ir_build_metadata_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation()); // @@protoc_insertion_point(field_set:onnx.OperatorSetProto.ir_build_metadata) }
942   Вложенное определение — inline std::string* OperatorSetProto::mutable_ir_build_metadata() {
947   Вложенное определение — inline const std::string& OperatorSetProto::_internal_ir_build_metadata() const {
950   Вложенное определение — inline void OperatorSetProto::_internal_set_ir_build_metadata(const std::string& value) {
954   Вложенное определение — inline std::string* OperatorSetProto::_internal_mutable_ir_build_metadata() {
958   Вложенное определение — inline std::string* OperatorSetProto::release_ir_build_metadata() {
972   Вложенное определение — inline void OperatorSetProto::set_allocated_ir_build_metadata(std::string* ir_build_metadata) {
988   Вложенное определение — inline bool OperatorSetProto::_internal_has_domain() const {
992   Вложенное определение — inline bool OperatorSetProto::has_domain() const {
995   Вложенное определение — inline void OperatorSetProto::clear_domain() {
999   Вложенное определение — inline const std::string& OperatorSetProto::domain() const {
1003   Операция — template <typename ArgT0, typename... ArgT> inline PROTOBUF_ALWAYS_INLINE void OperatorSetProto::set_domain(ArgT0&& arg0, ArgT... args) { _has_bits_[0] |= 0x00000004u; domain_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation()); // @@protoc_insertion_point(field_set:onnx.OperatorSetProto.domain) }
1010   Вложенное определение — inline std::string* OperatorSetProto::mutable_domain() {
1015   Вложенное определение — inline const std::string& OperatorSetProto::_internal_domain() const {
1018   Вложенное определение — inline void OperatorSetProto::_internal_set_domain(const std::string& value) {
1022   Вложенное определение — inline std::string* OperatorSetProto::_internal_mutable_domain() {
1026   Вложенное определение — inline std::string* OperatorSetProto::release_domain() {
1040   Вложенное определение — inline void OperatorSetProto::set_allocated_domain(std::string* domain) {
1056   Вложенное определение — inline bool OperatorSetProto::_internal_has_opset_version() const {
1060   Вложенное определение — inline bool OperatorSetProto::has_opset_version() const {
1063   Вложенное определение — inline void OperatorSetProto::clear_opset_version() {
1067   Вложенное определение — inline int64_t OperatorSetProto::_internal_opset_version() const {
1070   Вложенное определение — inline int64_t OperatorSetProto::opset_version() const {
1074   Вложенное определение — inline void OperatorSetProto::_internal_set_opset_version(int64_t value) {
1078   Вложенное определение — inline void OperatorSetProto::set_opset_version(int64_t value) {
1084   Вложенное определение — inline bool OperatorSetProto::_internal_has_doc_string() const {
1088   Вложенное определение — inline bool OperatorSetProto::has_doc_string() const {
1091   Вложенное определение — inline void OperatorSetProto::clear_doc_string() {
1095   Вложенное определение — inline const std::string& OperatorSetProto::doc_string() const {
1099   Операция — template <typename ArgT0, typename... ArgT> inline PROTOBUF_ALWAYS_INLINE void OperatorSetProto::set_doc_string(ArgT0&& arg0, ArgT... args) { _has_bits_[0] |= 0x00000008u; doc_string_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation()); // @@protoc_insertion_point(field_set:onnx.OperatorSetProto.doc_string) }
1106   Вложенное определение — inline std::string* OperatorSetProto::mutable_doc_string() {
1111   Вложенное определение — inline const std::string& OperatorSetProto::_internal_doc_string() const {
1114   Вложенное определение — inline void OperatorSetProto::_internal_set_doc_string(const std::string& value) {
1118   Вложенное определение — inline std::string* OperatorSetProto::_internal_mutable_doc_string() {
1122   Вложенное определение — inline std::string* OperatorSetProto::release_doc_string() {
1136   Вложенное определение — inline void OperatorSetProto::set_allocated_doc_string(std::string* doc_string) {
1152   Вложенное определение — inline int OperatorSetProto::_internal_operator__size() const {
1155   Вложенное определение — inline int OperatorSetProto::operator__size() const {
1158   Вложенное определение — inline void OperatorSetProto::clear_operator_() {
1161   Вложенное определение — inline ::onnx::OperatorProto* OperatorSetProto::mutable_operator_(int index) {
1165   Вложенное определение — inline ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::OperatorProto >*
1170   Вложенное определение — inline const ::onnx::OperatorProto& OperatorSetProto::_internal_operator_(int index) const {
1173   Вложенное определение — inline const ::onnx::OperatorProto& OperatorSetProto::operator_(int index) const {
1177   Вложенное определение — inline ::onnx::OperatorProto* OperatorSetProto::_internal_add_operator_() {
1180   Вложенное определение — inline ::onnx::OperatorProto* OperatorSetProto::add_operator_() {
1185   Вложенное определение — inline const ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::OperatorProto >&
1192   Вложенное определение — inline int OperatorSetProto::_internal_functions_size() const {
1195   Вложенное определение — inline int OperatorSetProto::functions_size() const {
1198   Вложенное определение — inline ::onnx::FunctionProto* OperatorSetProto::mutable_functions(int index) {
1202   Вложенное определение — inline ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::FunctionProto >*
1207   Вложенное определение — inline const ::onnx::FunctionProto& OperatorSetProto::_internal_functions(int index) const {
1210   Вложенное определение — inline const ::onnx::FunctionProto& OperatorSetProto::functions(int index) const {
1214   Вложенное определение — inline ::onnx::FunctionProto* OperatorSetProto::_internal_add_functions() {
1217   Вложенное определение — inline ::onnx::FunctionProto* OperatorSetProto::add_functions() {
1222   Вложенное определение — inline const ::PROTOBUF_NAMESPACE_ID::RepeatedPtrField< ::onnx::FunctionProto >&
1228   Ветка препроцессора — #ifdef __GNUC__
1229     Операция — #pragma GCC diagnostic pop
```

<a id="sym-289286"></a>

## onnx::OperatorSetProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 319 · function

```
void onnx::OperatorSetProto::UnsafeArenaSwap(OperatorSetProto * other)
```

AST · строки 319–323

```
320 Если (other == this)
320   Завершает вызов без значения
321 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
322 Вызывает InternalSwap(other)
```

<a id="sym-289287"></a>

## onnx::OperatorSetProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 327 · function

```
OperatorSetProto * onnx::OperatorSetProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 327–329

```
328 Возвращает CreateMaybeMessage<OperatorSetProto>(arena)
```

<a id="sym-289288"></a>

## onnx::OperatorSetProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 330 · prototype

```
void onnx::OperatorSetProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-289289"></a>

## onnx::OperatorSetProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 331 · prototype

```
void onnx::OperatorSetProto::CopyFrom(const OperatorSetProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 269](symbols-0290.md#sym-289278) · [строка 281](symbols-0290.md#sym-289279)

<a id="sym-289290"></a>

## onnx::OperatorSetProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 332 · prototype

```
void onnx::OperatorSetProto::MergeFrom(const OperatorSetProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-289291"></a>

## onnx::OperatorSetProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 333 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::OperatorSetProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-289292"></a>

## onnx::OperatorSetProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 334 · prototype

```
bool onnx::OperatorSetProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-289293"></a>

## onnx::OperatorSetProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 336 · prototype

```
size_t onnx::OperatorSetProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-289294"></a>

## onnx::OperatorSetProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 337 · prototype

```
const char * onnx::OperatorSetProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-289295"></a>

## onnx::OperatorSetProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 338 · prototype

```
uint8_t * onnx::OperatorSetProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-289296"></a>

## onnx::OperatorSetProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 340 · function

```
int onnx::OperatorSetProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает _cached_size_.Get()
```

<a id="sym-289297"></a>

## onnx::OperatorSetProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 343 · prototype

```
void onnx::OperatorSetProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-289298"></a>

## onnx::OperatorSetProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 344 · prototype

```
void onnx::OperatorSetProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-289299"></a>

## onnx::OperatorSetProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 345 · prototype

```
void onnx::OperatorSetProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-289300"></a>

## onnx::OperatorSetProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 346 · prototype

```
void onnx::OperatorSetProto::InternalSwap(OperatorSetProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 279](symbols-0290.md#sym-289279) · [строка 314](symbols-0290.md#sym-289285) · [строка 322](symbols-0290.md#sym-289286)

<a id="sym-289301"></a>

## onnx::OperatorSetProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 350 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::OperatorSetProto::FullMessageName()
```

AST · строки 350–352

```
351 Возвращает "onnx.OperatorSetProto"
```

<a id="sym-289302"></a>

## onnx::OperatorSetProto::OperatorSetProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 354 · prototype

```
onnx::OperatorSetProto::OperatorSetProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-289303"></a>

## onnx::OperatorSetProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 358 · prototype

```
std::string onnx::OperatorSetProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-289304"></a>

## onnx::OperatorSetProto::operator__size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 376 · prototype

```
int onnx::OperatorSetProto::operator__size() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289499)

Комментарий исходника

```
repeated .onnx.OperatorProto operator = 8;
```

<a id="sym-289305"></a>

## onnx::OperatorSetProto::_internal_operator__size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 378 · prototype

```
int onnx::OperatorSetProto::_internal_operator__size() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289498)

<a id="sym-289306"></a>

## onnx::OperatorSetProto::clear_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 380 · prototype

```
void onnx::OperatorSetProto::clear_operator_()
```

[Разбор связанной реализации](symbols-0290.md#sym-289500)

<a id="sym-289307"></a>

## onnx::OperatorSetProto::mutable_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 381 · prototype

```
::onnx::OperatorProto * onnx::OperatorSetProto::mutable_operator_(int index)
```

[Разбор связанной реализации](symbols-0290.md#sym-289501)

<a id="sym-289308"></a>

## onnx::OperatorSetProto::mutable_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 383 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorProto> * onnx::OperatorSetProto::mutable_operator_()
```

[Разбор связанной реализации](symbols-0290.md#sym-289502)

<a id="sym-289309"></a>

## onnx::OperatorSetProto::_internal_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 385 · prototype

```
const::onnx::OperatorProto & onnx::OperatorSetProto::_internal_operator_(int index) const
```

[Разбор связанной реализации](symbols-0290.md#sym-289503)

<a id="sym-289310"></a>

## onnx::OperatorSetProto::_internal_add_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 386 · prototype

```
::onnx::OperatorProto * onnx::OperatorSetProto::_internal_add_operator_()
```

[Разбор связанной реализации](symbols-0290.md#sym-289505)

<a id="sym-289311"></a>

## onnx::OperatorSetProto::operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 388 · prototype

```
const::onnx::OperatorProto & onnx::OperatorSetProto::operator_(int index) const
```

[Разбор связанной реализации](symbols-0290.md#sym-289504)

<a id="sym-289312"></a>

## onnx::OperatorSetProto::add_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 389 · prototype

```
::onnx::OperatorProto * onnx::OperatorSetProto::add_operator_()
```

[Разбор связанной реализации](symbols-0290.md#sym-289506)

<a id="sym-289313"></a>

## onnx::OperatorSetProto::operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 391 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorProto> & onnx::OperatorSetProto::operator_() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289507)

<a id="sym-289314"></a>

## onnx::OperatorSetProto::functions_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 394 · prototype

```
int onnx::OperatorSetProto::functions_size() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289509)

Комментарий исходника

```
repeated .onnx.FunctionProto functions = 9;
```

<a id="sym-289315"></a>

## onnx::OperatorSetProto::_internal_functions_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 396 · prototype

```
int onnx::OperatorSetProto::_internal_functions_size() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289508)

<a id="sym-289316"></a>

## onnx::OperatorSetProto::clear_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 398 · prototype

```
void onnx::OperatorSetProto::clear_functions()
```

Реализация для этой записи пока не установлена.

<a id="sym-289317"></a>

## onnx::OperatorSetProto::mutable_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 399 · prototype

```
::onnx::FunctionProto * onnx::OperatorSetProto::mutable_functions(int index)
```

[Разбор связанной реализации](symbols-0290.md#sym-289510)

<a id="sym-289318"></a>

## onnx::OperatorSetProto::mutable_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 401 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::FunctionProto> * onnx::OperatorSetProto::mutable_functions()
```

[Разбор связанной реализации](symbols-0290.md#sym-289511)

<a id="sym-289319"></a>

## onnx::OperatorSetProto::_internal_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 403 · prototype

```
const::onnx::FunctionProto & onnx::OperatorSetProto::_internal_functions(int index) const
```

[Разбор связанной реализации](symbols-0290.md#sym-289512)

<a id="sym-289320"></a>

## onnx::OperatorSetProto::_internal_add_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 404 · prototype

```
::onnx::FunctionProto * onnx::OperatorSetProto::_internal_add_functions()
```

[Разбор связанной реализации](symbols-0290.md#sym-289514)

<a id="sym-289321"></a>

## onnx::OperatorSetProto::functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 406 · prototype

```
const::onnx::FunctionProto & onnx::OperatorSetProto::functions(int index) const
```

[Разбор связанной реализации](symbols-0290.md#sym-289513)

<a id="sym-289322"></a>

## onnx::OperatorSetProto::add_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 407 · prototype

```
::onnx::FunctionProto * onnx::OperatorSetProto::add_functions()
```

[Разбор связанной реализации](symbols-0290.md#sym-289515)

<a id="sym-289323"></a>

## onnx::OperatorSetProto::functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 409 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::FunctionProto> & onnx::OperatorSetProto::functions() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289516)

<a id="sym-289324"></a>

## onnx::OperatorSetProto::has_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 412 · prototype

```
bool onnx::OperatorSetProto::has_magic() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289430)

Комментарий исходника

```
optional string magic = 1;
```

<a id="sym-289325"></a>

## onnx::OperatorSetProto::_internal_has_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 414 · prototype

```
bool onnx::OperatorSetProto::_internal_has_magic() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289429)

<a id="sym-289326"></a>

## onnx::OperatorSetProto::clear_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 416 · prototype

```
void onnx::OperatorSetProto::clear_magic()
```

[Разбор связанной реализации](symbols-0290.md#sym-289431)

<a id="sym-289327"></a>

## onnx::OperatorSetProto::magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 417 · prototype

```
const std::string & onnx::OperatorSetProto::magic() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289432)

<a id="sym-289328"></a>

## onnx::OperatorSetProto::set_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 419 · prototype

```
void onnx::OperatorSetProto::set_magic(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-289329"></a>

## onnx::OperatorSetProto::mutable_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 420 · prototype

```
std::string * onnx::OperatorSetProto::mutable_magic()
```

[Разбор связанной реализации](symbols-0290.md#sym-289434)

<a id="sym-289330"></a>

## onnx::OperatorSetProto::release_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 421 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OperatorSetProto::release_magic()
```

Реализация для этой записи пока не установлена.

<a id="sym-289331"></a>

## onnx::OperatorSetProto::set_allocated_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 422 · prototype

```
void onnx::OperatorSetProto::set_allocated_magic(std::string * magic)
```

[Разбор связанной реализации](symbols-0290.md#sym-289439)

<a id="sym-289332"></a>

## onnx::OperatorSetProto::_internal_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 424 · prototype

```
const std::string & onnx::OperatorSetProto::_internal_magic() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289435)

<a id="sym-289333"></a>

## onnx::OperatorSetProto::_internal_set_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 425 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::_internal_set_magic(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-289334"></a>

## onnx::OperatorSetProto::_internal_mutable_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 426 · prototype

```
std::string * onnx::OperatorSetProto::_internal_mutable_magic()
```

[Разбор связанной реализации](symbols-0290.md#sym-289437)

<a id="sym-289335"></a>

## onnx::OperatorSetProto::has_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 430 · prototype

```
bool onnx::OperatorSetProto::has_ir_version_prerelease() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289448)

Комментарий исходника

```
optional string ir_version_prerelease = 3;
```

<a id="sym-289336"></a>

## onnx::OperatorSetProto::_internal_has_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 432 · prototype

```
bool onnx::OperatorSetProto::_internal_has_ir_version_prerelease() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289447)

<a id="sym-289337"></a>

## onnx::OperatorSetProto::clear_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 434 · prototype

```
void onnx::OperatorSetProto::clear_ir_version_prerelease()
```

[Разбор связанной реализации](symbols-0290.md#sym-289449)

<a id="sym-289338"></a>

## onnx::OperatorSetProto::ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 435 · prototype

```
const std::string & onnx::OperatorSetProto::ir_version_prerelease() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289450)

<a id="sym-289339"></a>

## onnx::OperatorSetProto::set_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 437 · prototype

```
void onnx::OperatorSetProto::set_ir_version_prerelease(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-289340"></a>

## onnx::OperatorSetProto::mutable_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 438 · prototype

```
std::string * onnx::OperatorSetProto::mutable_ir_version_prerelease()
```

[Разбор связанной реализации](symbols-0290.md#sym-289452)

<a id="sym-289341"></a>

## onnx::OperatorSetProto::release_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 439 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OperatorSetProto::release_ir_version_prerelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-289342"></a>

## onnx::OperatorSetProto::set_allocated_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 440 · prototype

```
void onnx::OperatorSetProto::set_allocated_ir_version_prerelease(std::string * ir_version_prerelease)
```

[Разбор связанной реализации](symbols-0290.md#sym-289457)

<a id="sym-289343"></a>

## onnx::OperatorSetProto::_internal_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 442 · prototype

```
const std::string & onnx::OperatorSetProto::_internal_ir_version_prerelease() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289453)

<a id="sym-289344"></a>

## onnx::OperatorSetProto::_internal_set_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 443 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::_internal_set_ir_version_prerelease(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-289345"></a>

## onnx::OperatorSetProto::_internal_mutable_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 444 · prototype

```
std::string * onnx::OperatorSetProto::_internal_mutable_ir_version_prerelease()
```

[Разбор связанной реализации](symbols-0290.md#sym-289455)

<a id="sym-289346"></a>

## onnx::OperatorSetProto::has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 448 · prototype

```
bool onnx::OperatorSetProto::has_domain() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289470)

Комментарий исходника

```
optional string domain = 4;
```

<a id="sym-289347"></a>

## onnx::OperatorSetProto::_internal_has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 450 · prototype

```
bool onnx::OperatorSetProto::_internal_has_domain() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289469)

<a id="sym-289348"></a>

## onnx::OperatorSetProto::clear_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 452 · prototype

```
void onnx::OperatorSetProto::clear_domain()
```

[Разбор связанной реализации](symbols-0290.md#sym-289471)

<a id="sym-289349"></a>

## onnx::OperatorSetProto::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 453 · prototype

```
const std::string & onnx::OperatorSetProto::domain() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289472)

<a id="sym-289350"></a>

## onnx::OperatorSetProto::set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 455 · prototype

```
void onnx::OperatorSetProto::set_domain(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-289351"></a>

## onnx::OperatorSetProto::mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 456 · prototype

```
std::string * onnx::OperatorSetProto::mutable_domain()
```

[Разбор связанной реализации](symbols-0290.md#sym-289474)

<a id="sym-289352"></a>

## onnx::OperatorSetProto::release_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 457 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OperatorSetProto::release_domain()
```

Реализация для этой записи пока не установлена.

<a id="sym-289353"></a>

## onnx::OperatorSetProto::set_allocated_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 458 · prototype

```
void onnx::OperatorSetProto::set_allocated_domain(std::string * domain)
```

[Разбор связанной реализации](symbols-0290.md#sym-289479)

<a id="sym-289354"></a>

## onnx::OperatorSetProto::_internal_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 460 · prototype

```
const std::string & onnx::OperatorSetProto::_internal_domain() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289475)

<a id="sym-289355"></a>

## onnx::OperatorSetProto::_internal_set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 461 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::_internal_set_domain(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-289356"></a>

## onnx::OperatorSetProto::_internal_mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 462 · prototype

```
std::string * onnx::OperatorSetProto::_internal_mutable_domain()
```

[Разбор связанной реализации](symbols-0290.md#sym-289477)

<a id="sym-289357"></a>

## onnx::OperatorSetProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 466 · prototype

```
bool onnx::OperatorSetProto::has_doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289488)

Комментарий исходника

```
optional string doc_string = 6;
```

<a id="sym-289358"></a>

## onnx::OperatorSetProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 468 · prototype

```
bool onnx::OperatorSetProto::_internal_has_doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289487)

<a id="sym-289359"></a>

## onnx::OperatorSetProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 470 · prototype

```
void onnx::OperatorSetProto::clear_doc_string()
```

[Разбор связанной реализации](symbols-0290.md#sym-289489)

<a id="sym-289360"></a>

## onnx::OperatorSetProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 471 · prototype

```
const std::string & onnx::OperatorSetProto::doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289490)

<a id="sym-289361"></a>

## onnx::OperatorSetProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 473 · prototype

```
void onnx::OperatorSetProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-289362"></a>

## onnx::OperatorSetProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 474 · prototype

```
std::string * onnx::OperatorSetProto::mutable_doc_string()
```

[Разбор связанной реализации](symbols-0290.md#sym-289492)

<a id="sym-289363"></a>

## onnx::OperatorSetProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 475 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OperatorSetProto::release_doc_string()
```

Реализация для этой записи пока не установлена.

<a id="sym-289364"></a>

## onnx::OperatorSetProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 476 · prototype

```
void onnx::OperatorSetProto::set_allocated_doc_string(std::string * doc_string)
```

[Разбор связанной реализации](symbols-0290.md#sym-289497)

<a id="sym-289365"></a>

## onnx::OperatorSetProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 478 · prototype

```
const std::string & onnx::OperatorSetProto::_internal_doc_string() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289493)

<a id="sym-289366"></a>

## onnx::OperatorSetProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 479 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::_internal_set_doc_string(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-289367"></a>

## onnx::OperatorSetProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 480 · prototype

```
std::string * onnx::OperatorSetProto::_internal_mutable_doc_string()
```

[Разбор связанной реализации](symbols-0290.md#sym-289495)

<a id="sym-289368"></a>

## onnx::OperatorSetProto::has_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 484 · prototype

```
bool onnx::OperatorSetProto::has_ir_build_metadata() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289459)

Комментарий исходника

```
optional string ir_build_metadata = 7;
```

<a id="sym-289369"></a>

## onnx::OperatorSetProto::_internal_has_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 486 · prototype

```
bool onnx::OperatorSetProto::_internal_has_ir_build_metadata() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289458)

<a id="sym-289370"></a>

## onnx::OperatorSetProto::clear_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 488 · prototype

```
void onnx::OperatorSetProto::clear_ir_build_metadata()
```

[Разбор связанной реализации](symbols-0290.md#sym-289460)

<a id="sym-289371"></a>

## onnx::OperatorSetProto::ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 489 · prototype

```
const std::string & onnx::OperatorSetProto::ir_build_metadata() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289461)

<a id="sym-289372"></a>

## onnx::OperatorSetProto::set_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 491 · prototype

```
void onnx::OperatorSetProto::set_ir_build_metadata(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-289373"></a>

## onnx::OperatorSetProto::mutable_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 492 · prototype

```
std::string * onnx::OperatorSetProto::mutable_ir_build_metadata()
```

[Разбор связанной реализации](symbols-0290.md#sym-289463)

<a id="sym-289374"></a>

## onnx::OperatorSetProto::release_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 493 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OperatorSetProto::release_ir_build_metadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-289375"></a>

## onnx::OperatorSetProto::set_allocated_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 494 · prototype

```
void onnx::OperatorSetProto::set_allocated_ir_build_metadata(std::string * ir_build_metadata)
```

[Разбор связанной реализации](symbols-0290.md#sym-289468)

<a id="sym-289376"></a>

## onnx::OperatorSetProto::_internal_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 496 · prototype

```
const std::string & onnx::OperatorSetProto::_internal_ir_build_metadata() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289464)

<a id="sym-289377"></a>

## onnx::OperatorSetProto::_internal_set_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 497 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::_internal_set_ir_build_metadata(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-289378"></a>

## onnx::OperatorSetProto::_internal_mutable_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 498 · prototype

```
std::string * onnx::OperatorSetProto::_internal_mutable_ir_build_metadata()
```

[Разбор связанной реализации](symbols-0290.md#sym-289466)

<a id="sym-289379"></a>

## onnx::OperatorSetProto::has_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 502 · prototype

```
bool onnx::OperatorSetProto::has_ir_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289441)

Комментарий исходника

```
optional int64 ir_version = 2;
```

<a id="sym-289380"></a>

## onnx::OperatorSetProto::_internal_has_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 504 · prototype

```
bool onnx::OperatorSetProto::_internal_has_ir_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289440)

<a id="sym-289381"></a>

## onnx::OperatorSetProto::clear_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 506 · prototype

```
void onnx::OperatorSetProto::clear_ir_version()
```

[Разбор связанной реализации](symbols-0290.md#sym-289442)

<a id="sym-289382"></a>

## onnx::OperatorSetProto::ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 507 · prototype

```
int64_t onnx::OperatorSetProto::ir_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289444)

<a id="sym-289383"></a>

## onnx::OperatorSetProto::set_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 508 · prototype

```
void onnx::OperatorSetProto::set_ir_version(int64_t value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289446)

<a id="sym-289384"></a>

## onnx::OperatorSetProto::_internal_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 510 · prototype

```
int64_t onnx::OperatorSetProto::_internal_ir_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289443)

<a id="sym-289385"></a>

## onnx::OperatorSetProto::_internal_set_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 511 · prototype

```
void onnx::OperatorSetProto::_internal_set_ir_version(int64_t value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289445)

<a id="sym-289386"></a>

## onnx::OperatorSetProto::has_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 515 · prototype

```
bool onnx::OperatorSetProto::has_opset_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289481)

Комментарий исходника

```
optional int64 opset_version = 5;
```

<a id="sym-289387"></a>

## onnx::OperatorSetProto::_internal_has_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 517 · prototype

```
bool onnx::OperatorSetProto::_internal_has_opset_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289480)

<a id="sym-289388"></a>

## onnx::OperatorSetProto::clear_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 519 · prototype

```
void onnx::OperatorSetProto::clear_opset_version()
```

[Разбор связанной реализации](symbols-0290.md#sym-289482)

<a id="sym-289389"></a>

## onnx::OperatorSetProto::opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 520 · prototype

```
int64_t onnx::OperatorSetProto::opset_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289484)

<a id="sym-289390"></a>

## onnx::OperatorSetProto::set_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 521 · prototype

```
void onnx::OperatorSetProto::set_opset_version(int64_t value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289486)

<a id="sym-289391"></a>

## onnx::OperatorSetProto::_internal_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 523 · prototype

```
int64_t onnx::OperatorSetProto::_internal_opset_version() const
```

[Разбор связанной реализации](symbols-0290.md#sym-289483)

<a id="sym-289392"></a>

## onnx::OperatorSetProto::_internal_set_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 524 · prototype

```
void onnx::OperatorSetProto::_internal_set_opset_version(int64_t value)
```

[Разбор связанной реализации](symbols-0290.md#sym-289485)

<a id="sym-289393"></a>

## onnx::OperatorProto::_internal_has_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 559 · function

```
bool onnx::OperatorProto::_internal_has_op_type() const
```

AST · строки 559–562

```
560 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
561 Возвращает value
```

<a id="sym-289394"></a>

## onnx::OperatorProto::has_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 563 · function

```
bool onnx::OperatorProto::has_op_type() const
```

Возвращает результат _internal_has_op_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–565

```
564 Возвращает _internal_has_op_type()
```

<a id="sym-289395"></a>

## onnx::OperatorProto::clear_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 566 · function

```
void onnx::OperatorProto::clear_op_type()
```

AST · строки 566–569

```
567 Вызывает op_type_.ClearToEmpty()
568 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-289396"></a>

## onnx::OperatorProto::op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 570 · function

```
const std::string & onnx::OperatorProto::op_type() const
```

Возвращает результат _internal_op_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 570–573

```
572 Возвращает _internal_op_type()
```

<a id="sym-289397"></a>

## onnx::OperatorProto::set_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 576 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorProto::set_op_type(ArgT0 && arg0,ArgT...args)
```

AST · строки 576–580

```
577 Обновляет _has_bits_[0] операцией |= с 0x00000001u
578 Вызывает op_type_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289398"></a>

## onnx::OperatorProto::mutable_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 581 · function

```
std::string * onnx::OperatorProto::mutable_op_type()
```

AST · строки 581–585

```
582 Объявляет — std::string* _s = _internal_mutable_op_type();
584 Возвращает _s
```

<a id="sym-289399"></a>

## onnx::OperatorProto::_internal_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 586 · function

```
const std::string & onnx::OperatorProto::_internal_op_type() const
```

Возвращает результат op_type_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 586–588

```
587 Возвращает op_type_.Get()
```

<a id="sym-289400"></a>

## onnx::OperatorProto::_internal_set_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 589 · function

```
void onnx::OperatorProto::_internal_set_op_type(const std::string & value)
```

AST · строки 589–592

```
590 Обновляет _has_bits_[0] операцией |= с 0x00000001u
591 Вызывает op_type_.Set(value, GetArenaForAllocation())
```

<a id="sym-289401"></a>

## onnx::OperatorProto::_internal_mutable_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 593 · function

```
std::string * onnx::OperatorProto::_internal_mutable_op_type()
```

AST · строки 593–596

```
594 Обновляет _has_bits_[0] операцией |= с 0x00000001u
595 Возвращает op_type_.Mutable(GetArenaForAllocation())
```

<a id="sym-289402"></a>

## onnx::OperatorProto::release_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 597 · function

```
std::string * onnx::OperatorProto::release_op_type()
```

AST · строки 597–610

```
599 Если (!_internal_has_op_type())
600   Возвращает nullptr
602 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
603 Объявляет — auto* p = op_type_.Release();
604 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
605   Если (op_type_.IsDefault())
606     Вызывает op_type_.Set("", GetArenaForAllocation())
609 Возвращает p
```

<a id="sym-289403"></a>

## onnx::OperatorProto::set_allocated_op_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 611 · function

```
void onnx::OperatorProto::set_allocated_op_type(std::string * op_type)
```

AST · строки 611–624

```
612 Если (op_type != nullptr)
613   Обновляет _has_bits_[0] операцией |= с 0x00000001u
614 Иначе
615   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
617 Вызывает op_type_.SetAllocated(op_type, GetArenaForAllocation())
618 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
619   Если (op_type_.IsDefault())
620     Вызывает op_type_.Set("", GetArenaForAllocation())
```

<a id="sym-289404"></a>

## onnx::OperatorProto::_internal_has_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 627 · function

```
bool onnx::OperatorProto::_internal_has_since_version() const
```

AST · строки 627–630

```
628 Объявляет — bool value = (_has_bits_[0] & 0x00000004u) != 0;
629 Возвращает value
```

<a id="sym-289405"></a>

## onnx::OperatorProto::has_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 631 · function

```
bool onnx::OperatorProto::has_since_version() const
```

Возвращает результат _internal_has_since_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–633

```
632 Возвращает _internal_has_since_version()
```

<a id="sym-289406"></a>

## onnx::OperatorProto::clear_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 634 · function

```
void onnx::OperatorProto::clear_since_version()
```

AST · строки 634–637

```
635 Записывает в since_version_ значение int64_t{0}
636 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-289407"></a>

## onnx::OperatorProto::_internal_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 638 · function

```
int64_t onnx::OperatorProto::_internal_since_version() const
```

AST · строки 638–640

```
639 Возвращает since_version_
```

<a id="sym-289408"></a>

## onnx::OperatorProto::since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 641 · function

```
int64_t onnx::OperatorProto::since_version() const
```

Возвращает результат _internal_since_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает _internal_since_version()
```

<a id="sym-289409"></a>

## onnx::OperatorProto::_internal_set_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 645 · function

```
void onnx::OperatorProto::_internal_set_since_version(int64_t value)
```

AST · строки 645–648

```
646 Обновляет _has_bits_[0] операцией |= с 0x00000004u
647 Записывает в since_version_ значение value
```

<a id="sym-289410"></a>

## onnx::OperatorProto::set_since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 649 · function

```
void onnx::OperatorProto::set_since_version(int64_t value)
```

Передаёт управление _internal_set_since_version с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
650 Вызывает _internal_set_since_version(value)
```

<a id="sym-289411"></a>

## onnx::OperatorProto::_internal_has_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 655 · function

```
bool onnx::OperatorProto::_internal_has_status() const
```

AST · строки 655–658

```
656 Объявляет — bool value = (_has_bits_[0] & 0x00000008u) != 0;
657 Возвращает value
```

<a id="sym-289412"></a>

## onnx::OperatorProto::has_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 659 · function

```
bool onnx::OperatorProto::has_status() const
```

Возвращает результат _internal_has_status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–661

```
660 Возвращает _internal_has_status()
```

<a id="sym-289413"></a>

## onnx::OperatorProto::clear_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 662 · function

```
void onnx::OperatorProto::clear_status()
```

AST · строки 662–665

```
663 Записывает в status_ значение 0
664 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-289414"></a>

## onnx::OperatorProto::_internal_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 666 · function

```
::onnx::OperatorStatus onnx::OperatorProto::_internal_status() const
```

AST · строки 666–668

```
667 Возвращает static_cast< ::onnx::OperatorStatus >(status_)
```

<a id="sym-289415"></a>

## onnx::OperatorProto::status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 669 · function

```
::onnx::OperatorStatus onnx::OperatorProto::status() const
```

Возвращает результат _internal_status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает _internal_status()
```

<a id="sym-289416"></a>

## onnx::OperatorProto::_internal_set_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 673 · function

```
void onnx::OperatorProto::_internal_set_status(::onnx::OperatorStatus value)
```

AST · строки 673–677

```
674 Вызывает assert(::onnx::OperatorStatus_IsValid(value))
675 Обновляет _has_bits_[0] операцией |= с 0x00000008u
676 Записывает в status_ значение value
```

<a id="sym-289417"></a>

## onnx::OperatorProto::set_status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 678 · function

```
void onnx::OperatorProto::set_status(::onnx::OperatorStatus value)
```

Передаёт управление _internal_set_status с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 678–681

```
679 Вызывает _internal_set_status(value)
```

<a id="sym-289418"></a>

## onnx::OperatorProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 684 · function

```
bool onnx::OperatorProto::_internal_has_doc_string() const
```

AST · строки 684–687

```
685 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
686 Возвращает value
```

<a id="sym-289419"></a>

## onnx::OperatorProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 688 · function

```
bool onnx::OperatorProto::has_doc_string() const
```

Возвращает результат _internal_has_doc_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–690

```
689 Возвращает _internal_has_doc_string()
```

<a id="sym-289420"></a>

## onnx::OperatorProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 691 · function

```
void onnx::OperatorProto::clear_doc_string()
```

AST · строки 691–694

```
692 Вызывает doc_string_.ClearToEmpty()
693 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-289421"></a>

## onnx::OperatorProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 695 · function

```
const std::string & onnx::OperatorProto::doc_string() const
```

Возвращает результат _internal_doc_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 695–698

```
697 Возвращает _internal_doc_string()
```

<a id="sym-289422"></a>

## onnx::OperatorProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 701 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

AST · строки 701–705

```
702 Обновляет _has_bits_[0] операцией |= с 0x00000002u
703 Вызывает doc_string_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289423"></a>

## onnx::OperatorProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 706 · function

```
std::string * onnx::OperatorProto::mutable_doc_string()
```

AST · строки 706–710

```
707 Объявляет — std::string* _s = _internal_mutable_doc_string();
709 Возвращает _s
```

<a id="sym-289424"></a>

## onnx::OperatorProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 711 · function

```
const std::string & onnx::OperatorProto::_internal_doc_string() const
```

Возвращает результат doc_string_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 711–713

```
712 Возвращает doc_string_.Get()
```

<a id="sym-289425"></a>

## onnx::OperatorProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 714 · function

```
void onnx::OperatorProto::_internal_set_doc_string(const std::string & value)
```

AST · строки 714–717

```
715 Обновляет _has_bits_[0] операцией |= с 0x00000002u
716 Вызывает doc_string_.Set(value, GetArenaForAllocation())
```

<a id="sym-289426"></a>

## onnx::OperatorProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 718 · function

```
std::string * onnx::OperatorProto::_internal_mutable_doc_string()
```

AST · строки 718–721

```
719 Обновляет _has_bits_[0] операцией |= с 0x00000002u
720 Возвращает doc_string_.Mutable(GetArenaForAllocation())
```

<a id="sym-289427"></a>

## onnx::OperatorProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 722 · function

```
std::string * onnx::OperatorProto::release_doc_string()
```

AST · строки 722–735

```
724 Если (!_internal_has_doc_string())
725   Возвращает nullptr
727 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
728 Объявляет — auto* p = doc_string_.Release();
729 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
730   Если (doc_string_.IsDefault())
731     Вызывает doc_string_.Set("", GetArenaForAllocation())
734 Возвращает p
```

<a id="sym-289428"></a>

## onnx::OperatorProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 736 · function

```
void onnx::OperatorProto::set_allocated_doc_string(std::string * doc_string)
```

AST · строки 736–749

```
737 Если (doc_string != nullptr)
738   Обновляет _has_bits_[0] операцией |= с 0x00000002u
739 Иначе
740   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
742 Вызывает doc_string_.SetAllocated(doc_string, GetArenaForAllocation())
743 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
744   Если (doc_string_.IsDefault())
745     Вызывает doc_string_.Set("", GetArenaForAllocation())
```

<a id="sym-289429"></a>

## onnx::OperatorSetProto::_internal_has_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 756 · function

```
bool onnx::OperatorSetProto::_internal_has_magic() const
```

AST · строки 756–759

```
757 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
758 Возвращает value
```

<a id="sym-289430"></a>

## onnx::OperatorSetProto::has_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 760 · function

```
bool onnx::OperatorSetProto::has_magic() const
```

Возвращает результат _internal_has_magic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–762

```
761 Возвращает _internal_has_magic()
```

<a id="sym-289431"></a>

## onnx::OperatorSetProto::clear_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 763 · function

```
void onnx::OperatorSetProto::clear_magic()
```

AST · строки 763–766

```
764 Вызывает magic_.ClearToEmpty()
765 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-289432"></a>

## onnx::OperatorSetProto::magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 767 · function

```
const std::string & onnx::OperatorSetProto::magic() const
```

Возвращает результат _internal_magic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 767–770

```
769 Возвращает _internal_magic()
```

<a id="sym-289433"></a>

## onnx::OperatorSetProto::set_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 773 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::set_magic(ArgT0 && arg0,ArgT...args)
```

AST · строки 773–777

```
774 Обновляет _has_bits_[0] операцией |= с 0x00000001u
775 Вызывает magic_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289434"></a>

## onnx::OperatorSetProto::mutable_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 778 · function

```
std::string * onnx::OperatorSetProto::mutable_magic()
```

AST · строки 778–782

```
779 Объявляет — std::string* _s = _internal_mutable_magic();
781 Возвращает _s
```

<a id="sym-289435"></a>

## onnx::OperatorSetProto::_internal_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 783 · function

```
const std::string & onnx::OperatorSetProto::_internal_magic() const
```

Возвращает результат magic_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 783–785

```
784 Возвращает magic_.Get()
```

<a id="sym-289436"></a>

## onnx::OperatorSetProto::_internal_set_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 786 · function

```
void onnx::OperatorSetProto::_internal_set_magic(const std::string & value)
```

AST · строки 786–789

```
787 Обновляет _has_bits_[0] операцией |= с 0x00000001u
788 Вызывает magic_.Set(value, GetArenaForAllocation())
```

<a id="sym-289437"></a>

## onnx::OperatorSetProto::_internal_mutable_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 790 · function

```
std::string * onnx::OperatorSetProto::_internal_mutable_magic()
```

AST · строки 790–793

```
791 Обновляет _has_bits_[0] операцией |= с 0x00000001u
792 Возвращает magic_.Mutable(GetArenaForAllocation())
```

<a id="sym-289438"></a>

## onnx::OperatorSetProto::release_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 794 · function

```
std::string * onnx::OperatorSetProto::release_magic()
```

AST · строки 794–807

```
796 Если (!_internal_has_magic())
797   Возвращает nullptr
799 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
800 Объявляет — auto* p = magic_.Release();
801 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
802   Если (magic_.IsDefault())
803     Вызывает magic_.Set("", GetArenaForAllocation())
806 Возвращает p
```

<a id="sym-289439"></a>

## onnx::OperatorSetProto::set_allocated_magic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 808 · function

```
void onnx::OperatorSetProto::set_allocated_magic(std::string * magic)
```

AST · строки 808–821

```
809 Если (magic != nullptr)
810   Обновляет _has_bits_[0] операцией |= с 0x00000001u
811 Иначе
812   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
814 Вызывает magic_.SetAllocated(magic, GetArenaForAllocation())
815 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
816   Если (magic_.IsDefault())
817     Вызывает magic_.Set("", GetArenaForAllocation())
```

<a id="sym-289440"></a>

## onnx::OperatorSetProto::_internal_has_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 824 · function

```
bool onnx::OperatorSetProto::_internal_has_ir_version() const
```

AST · строки 824–827

```
825 Объявляет — bool value = (_has_bits_[0] & 0x00000020u) != 0;
826 Возвращает value
```

<a id="sym-289441"></a>

## onnx::OperatorSetProto::has_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 828 · function

```
bool onnx::OperatorSetProto::has_ir_version() const
```

Возвращает результат _internal_has_ir_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–830

```
829 Возвращает _internal_has_ir_version()
```

<a id="sym-289442"></a>

## onnx::OperatorSetProto::clear_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 831 · function

```
void onnx::OperatorSetProto::clear_ir_version()
```

AST · строки 831–834

```
832 Записывает в ir_version_ значение int64_t{0}
833 Обновляет _has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-289443"></a>

## onnx::OperatorSetProto::_internal_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 835 · function

```
int64_t onnx::OperatorSetProto::_internal_ir_version() const
```

AST · строки 835–837

```
836 Возвращает ir_version_
```

<a id="sym-289444"></a>

## onnx::OperatorSetProto::ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 838 · function

```
int64_t onnx::OperatorSetProto::ir_version() const
```

Возвращает результат _internal_ir_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–841

```
840 Возвращает _internal_ir_version()
```

<a id="sym-289445"></a>

## onnx::OperatorSetProto::_internal_set_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 842 · function

```
void onnx::OperatorSetProto::_internal_set_ir_version(int64_t value)
```

AST · строки 842–845

```
843 Обновляет _has_bits_[0] операцией |= с 0x00000020u
844 Записывает в ir_version_ значение value
```

<a id="sym-289446"></a>

## onnx::OperatorSetProto::set_ir_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 846 · function

```
void onnx::OperatorSetProto::set_ir_version(int64_t value)
```

Передаёт управление _internal_set_ir_version с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 846–849

```
847 Вызывает _internal_set_ir_version(value)
```

<a id="sym-289447"></a>

## onnx::OperatorSetProto::_internal_has_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 852 · function

```
bool onnx::OperatorSetProto::_internal_has_ir_version_prerelease() const
```

AST · строки 852–855

```
853 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
854 Возвращает value
```

<a id="sym-289448"></a>

## onnx::OperatorSetProto::has_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 856 · function

```
bool onnx::OperatorSetProto::has_ir_version_prerelease() const
```

Возвращает результат _internal_has_ir_version_prerelease без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–858

```
857 Возвращает _internal_has_ir_version_prerelease()
```

<a id="sym-289449"></a>

## onnx::OperatorSetProto::clear_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 859 · function

```
void onnx::OperatorSetProto::clear_ir_version_prerelease()
```

AST · строки 859–862

```
860 Вызывает ir_version_prerelease_.ClearToEmpty()
861 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-289450"></a>

## onnx::OperatorSetProto::ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 863 · function

```
const std::string & onnx::OperatorSetProto::ir_version_prerelease() const
```

Возвращает результат _internal_ir_version_prerelease без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 863–866

```
865 Возвращает _internal_ir_version_prerelease()
```

<a id="sym-289451"></a>

## onnx::OperatorSetProto::set_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 869 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::set_ir_version_prerelease(ArgT0 && arg0,ArgT...args)
```

AST · строки 869–873

```
870 Обновляет _has_bits_[0] операцией |= с 0x00000002u
871 Вызывает ir_version_prerelease_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289452"></a>

## onnx::OperatorSetProto::mutable_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 874 · function

```
std::string * onnx::OperatorSetProto::mutable_ir_version_prerelease()
```

AST · строки 874–878

```
875 Объявляет — std::string* _s = _internal_mutable_ir_version_prerelease();
877 Возвращает _s
```

<a id="sym-289453"></a>

## onnx::OperatorSetProto::_internal_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 879 · function

```
const std::string & onnx::OperatorSetProto::_internal_ir_version_prerelease() const
```

Возвращает результат ir_version_prerelease_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 879–881

```
880 Возвращает ir_version_prerelease_.Get()
```

<a id="sym-289454"></a>

## onnx::OperatorSetProto::_internal_set_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 882 · function

```
void onnx::OperatorSetProto::_internal_set_ir_version_prerelease(const std::string & value)
```

AST · строки 882–885

```
883 Обновляет _has_bits_[0] операцией |= с 0x00000002u
884 Вызывает ir_version_prerelease_.Set(value, GetArenaForAllocation())
```

<a id="sym-289455"></a>

## onnx::OperatorSetProto::_internal_mutable_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 886 · function

```
std::string * onnx::OperatorSetProto::_internal_mutable_ir_version_prerelease()
```

AST · строки 886–889

```
887 Обновляет _has_bits_[0] операцией |= с 0x00000002u
888 Возвращает ir_version_prerelease_.Mutable(GetArenaForAllocation())
```

<a id="sym-289456"></a>

## onnx::OperatorSetProto::release_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 890 · function

```
std::string * onnx::OperatorSetProto::release_ir_version_prerelease()
```

AST · строки 890–903

```
892 Если (!_internal_has_ir_version_prerelease())
893   Возвращает nullptr
895 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
896 Объявляет — auto* p = ir_version_prerelease_.Release();
897 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
898   Если (ir_version_prerelease_.IsDefault())
899     Вызывает ir_version_prerelease_.Set("", GetArenaForAllocation())
902 Возвращает p
```

<a id="sym-289457"></a>

## onnx::OperatorSetProto::set_allocated_ir_version_prerelease

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 904 · function

```
void onnx::OperatorSetProto::set_allocated_ir_version_prerelease(std::string * ir_version_prerelease)
```

AST · строки 904–917

```
905 Если (ir_version_prerelease != nullptr)
906   Обновляет _has_bits_[0] операцией |= с 0x00000002u
907 Иначе
908   Обновляет _has_bits_[0] операцией &= с ~0x00000002u
910 Вызывает ir_version_prerelease_.SetAllocated(ir_version_prerelease, GetArenaForAllocation())
911 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
912   Если (ir_version_prerelease_.IsDefault())
913     Вызывает ir_version_prerelease_.Set("", GetArenaForAllocation())
```

<a id="sym-289458"></a>

## onnx::OperatorSetProto::_internal_has_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 920 · function

```
bool onnx::OperatorSetProto::_internal_has_ir_build_metadata() const
```

AST · строки 920–923

```
921 Объявляет — bool value = (_has_bits_[0] & 0x00000010u) != 0;
922 Возвращает value
```

<a id="sym-289459"></a>

## onnx::OperatorSetProto::has_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 924 · function

```
bool onnx::OperatorSetProto::has_ir_build_metadata() const
```

Возвращает результат _internal_has_ir_build_metadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–926

```
925 Возвращает _internal_has_ir_build_metadata()
```

<a id="sym-289460"></a>

## onnx::OperatorSetProto::clear_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 927 · function

```
void onnx::OperatorSetProto::clear_ir_build_metadata()
```

AST · строки 927–930

```
928 Вызывает ir_build_metadata_.ClearToEmpty()
929 Обновляет _has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-289461"></a>

## onnx::OperatorSetProto::ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 931 · function

```
const std::string & onnx::OperatorSetProto::ir_build_metadata() const
```

Возвращает результат _internal_ir_build_metadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 931–934

```
933 Возвращает _internal_ir_build_metadata()
```

<a id="sym-289462"></a>

## onnx::OperatorSetProto::set_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 937 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::set_ir_build_metadata(ArgT0 && arg0,ArgT...args)
```

AST · строки 937–941

```
938 Обновляет _has_bits_[0] операцией |= с 0x00000010u
939 Вызывает ir_build_metadata_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289463"></a>

## onnx::OperatorSetProto::mutable_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 942 · function

```
std::string * onnx::OperatorSetProto::mutable_ir_build_metadata()
```

AST · строки 942–946

```
943 Объявляет — std::string* _s = _internal_mutable_ir_build_metadata();
945 Возвращает _s
```

<a id="sym-289464"></a>

## onnx::OperatorSetProto::_internal_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 947 · function

```
const std::string & onnx::OperatorSetProto::_internal_ir_build_metadata() const
```

Возвращает результат ir_build_metadata_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 947–949

```
948 Возвращает ir_build_metadata_.Get()
```

<a id="sym-289465"></a>

## onnx::OperatorSetProto::_internal_set_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 950 · function

```
void onnx::OperatorSetProto::_internal_set_ir_build_metadata(const std::string & value)
```

AST · строки 950–953

```
951 Обновляет _has_bits_[0] операцией |= с 0x00000010u
952 Вызывает ir_build_metadata_.Set(value, GetArenaForAllocation())
```

<a id="sym-289466"></a>

## onnx::OperatorSetProto::_internal_mutable_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 954 · function

```
std::string * onnx::OperatorSetProto::_internal_mutable_ir_build_metadata()
```

AST · строки 954–957

```
955 Обновляет _has_bits_[0] операцией |= с 0x00000010u
956 Возвращает ir_build_metadata_.Mutable(GetArenaForAllocation())
```

<a id="sym-289467"></a>

## onnx::OperatorSetProto::release_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 958 · function

```
std::string * onnx::OperatorSetProto::release_ir_build_metadata()
```

AST · строки 958–971

```
960 Если (!_internal_has_ir_build_metadata())
961   Возвращает nullptr
963 Обновляет _has_bits_[0] операцией &= с ~0x00000010u
964 Объявляет — auto* p = ir_build_metadata_.Release();
965 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
966   Если (ir_build_metadata_.IsDefault())
967     Вызывает ir_build_metadata_.Set("", GetArenaForAllocation())
970 Возвращает p
```

<a id="sym-289468"></a>

## onnx::OperatorSetProto::set_allocated_ir_build_metadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 972 · function

```
void onnx::OperatorSetProto::set_allocated_ir_build_metadata(std::string * ir_build_metadata)
```

AST · строки 972–985

```
973 Если (ir_build_metadata != nullptr)
974   Обновляет _has_bits_[0] операцией |= с 0x00000010u
975 Иначе
976   Обновляет _has_bits_[0] операцией &= с ~0x00000010u
978 Вызывает ir_build_metadata_.SetAllocated(ir_build_metadata, GetArenaForAllocation())
979 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
980   Если (ir_build_metadata_.IsDefault())
981     Вызывает ir_build_metadata_.Set("", GetArenaForAllocation())
```

<a id="sym-289469"></a>

## onnx::OperatorSetProto::_internal_has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 988 · function

```
bool onnx::OperatorSetProto::_internal_has_domain() const
```

AST · строки 988–991

```
989 Объявляет — bool value = (_has_bits_[0] & 0x00000004u) != 0;
990 Возвращает value
```

<a id="sym-289470"></a>

## onnx::OperatorSetProto::has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 992 · function

```
bool onnx::OperatorSetProto::has_domain() const
```

Возвращает результат _internal_has_domain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–994

```
993 Возвращает _internal_has_domain()
```

<a id="sym-289471"></a>

## onnx::OperatorSetProto::clear_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 995 · function

```
void onnx::OperatorSetProto::clear_domain()
```

AST · строки 995–998

```
996 Вызывает domain_.ClearToEmpty()
997 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-289472"></a>

## onnx::OperatorSetProto::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 999 · function

```
const std::string & onnx::OperatorSetProto::domain() const
```

Возвращает результат _internal_domain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 999–1002

```
1001 Возвращает _internal_domain()
```

<a id="sym-289473"></a>

## onnx::OperatorSetProto::set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1005 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::set_domain(ArgT0 && arg0,ArgT...args)
```

AST · строки 1005–1009

```
1006 Обновляет _has_bits_[0] операцией |= с 0x00000004u
1007 Вызывает domain_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289474"></a>

## onnx::OperatorSetProto::mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1010 · function

```
std::string * onnx::OperatorSetProto::mutable_domain()
```

AST · строки 1010–1014

```
1011 Объявляет — std::string* _s = _internal_mutable_domain();
1013 Возвращает _s
```

<a id="sym-289475"></a>

## onnx::OperatorSetProto::_internal_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1015 · function

```
const std::string & onnx::OperatorSetProto::_internal_domain() const
```

Возвращает результат domain_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1015–1017

```
1016 Возвращает domain_.Get()
```

<a id="sym-289476"></a>

## onnx::OperatorSetProto::_internal_set_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1018 · function

```
void onnx::OperatorSetProto::_internal_set_domain(const std::string & value)
```

AST · строки 1018–1021

```
1019 Обновляет _has_bits_[0] операцией |= с 0x00000004u
1020 Вызывает domain_.Set(value, GetArenaForAllocation())
```

<a id="sym-289477"></a>

## onnx::OperatorSetProto::_internal_mutable_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1022 · function

```
std::string * onnx::OperatorSetProto::_internal_mutable_domain()
```

AST · строки 1022–1025

```
1023 Обновляет _has_bits_[0] операцией |= с 0x00000004u
1024 Возвращает domain_.Mutable(GetArenaForAllocation())
```

<a id="sym-289478"></a>

## onnx::OperatorSetProto::release_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1026 · function

```
std::string * onnx::OperatorSetProto::release_domain()
```

AST · строки 1026–1039

```
1028 Если (!_internal_has_domain())
1029   Возвращает nullptr
1031 Обновляет _has_bits_[0] операцией &= с ~0x00000004u
1032 Объявляет — auto* p = domain_.Release();
1033 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1034   Если (domain_.IsDefault())
1035     Вызывает domain_.Set("", GetArenaForAllocation())
1038 Возвращает p
```

<a id="sym-289479"></a>

## onnx::OperatorSetProto::set_allocated_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1040 · function

```
void onnx::OperatorSetProto::set_allocated_domain(std::string * domain)
```

AST · строки 1040–1053

```
1041 Если (domain != nullptr)
1042   Обновляет _has_bits_[0] операцией |= с 0x00000004u
1043 Иначе
1044   Обновляет _has_bits_[0] операцией &= с ~0x00000004u
1046 Вызывает domain_.SetAllocated(domain, GetArenaForAllocation())
1047 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1048   Если (domain_.IsDefault())
1049     Вызывает domain_.Set("", GetArenaForAllocation())
```

<a id="sym-289480"></a>

## onnx::OperatorSetProto::_internal_has_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1056 · function

```
bool onnx::OperatorSetProto::_internal_has_opset_version() const
```

AST · строки 1056–1059

```
1057 Объявляет — bool value = (_has_bits_[0] & 0x00000040u) != 0;
1058 Возвращает value
```

<a id="sym-289481"></a>

## onnx::OperatorSetProto::has_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1060 · function

```
bool onnx::OperatorSetProto::has_opset_version() const
```

Возвращает результат _internal_has_opset_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1062

```
1061 Возвращает _internal_has_opset_version()
```

<a id="sym-289482"></a>

## onnx::OperatorSetProto::clear_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1063 · function

```
void onnx::OperatorSetProto::clear_opset_version()
```

AST · строки 1063–1066

```
1064 Записывает в opset_version_ значение int64_t{0}
1065 Обновляет _has_bits_[0] операцией &= с ~0x00000040u
```

<a id="sym-289483"></a>

## onnx::OperatorSetProto::_internal_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1067 · function

```
int64_t onnx::OperatorSetProto::_internal_opset_version() const
```

AST · строки 1067–1069

```
1068 Возвращает opset_version_
```

<a id="sym-289484"></a>

## onnx::OperatorSetProto::opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1070 · function

```
int64_t onnx::OperatorSetProto::opset_version() const
```

Возвращает результат _internal_opset_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает _internal_opset_version()
```

<a id="sym-289485"></a>

## onnx::OperatorSetProto::_internal_set_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1074 · function

```
void onnx::OperatorSetProto::_internal_set_opset_version(int64_t value)
```

AST · строки 1074–1077

```
1075 Обновляет _has_bits_[0] операцией |= с 0x00000040u
1076 Записывает в opset_version_ значение value
```

<a id="sym-289486"></a>

## onnx::OperatorSetProto::set_opset_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1078 · function

```
void onnx::OperatorSetProto::set_opset_version(int64_t value)
```

Передаёт управление _internal_set_opset_version с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1078–1081

```
1079 Вызывает _internal_set_opset_version(value)
```

<a id="sym-289487"></a>

## onnx::OperatorSetProto::_internal_has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1084 · function

```
bool onnx::OperatorSetProto::_internal_has_doc_string() const
```

AST · строки 1084–1087

```
1085 Объявляет — bool value = (_has_bits_[0] & 0x00000008u) != 0;
1086 Возвращает value
```

<a id="sym-289488"></a>

## onnx::OperatorSetProto::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1088 · function

```
bool onnx::OperatorSetProto::has_doc_string() const
```

Возвращает результат _internal_has_doc_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1090

```
1089 Возвращает _internal_has_doc_string()
```

<a id="sym-289489"></a>

## onnx::OperatorSetProto::clear_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1091 · function

```
void onnx::OperatorSetProto::clear_doc_string()
```

AST · строки 1091–1094

```
1092 Вызывает doc_string_.ClearToEmpty()
1093 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-289490"></a>

## onnx::OperatorSetProto::doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1095 · function

```
const std::string & onnx::OperatorSetProto::doc_string() const
```

Возвращает результат _internal_doc_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1095–1098

```
1097 Возвращает _internal_doc_string()
```

<a id="sym-289491"></a>

## onnx::OperatorSetProto::set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1101 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::OperatorSetProto::set_doc_string(ArgT0 && arg0,ArgT...args)
```

AST · строки 1101–1105

```
1102 Обновляет _has_bits_[0] операцией |= с 0x00000008u
1103 Вызывает doc_string_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-289492"></a>

## onnx::OperatorSetProto::mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1106 · function

```
std::string * onnx::OperatorSetProto::mutable_doc_string()
```

AST · строки 1106–1110

```
1107 Объявляет — std::string* _s = _internal_mutable_doc_string();
1109 Возвращает _s
```

<a id="sym-289493"></a>

## onnx::OperatorSetProto::_internal_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1111 · function

```
const std::string & onnx::OperatorSetProto::_internal_doc_string() const
```

Возвращает результат doc_string_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1111–1113

```
1112 Возвращает doc_string_.Get()
```

<a id="sym-289494"></a>

## onnx::OperatorSetProto::_internal_set_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1114 · function

```
void onnx::OperatorSetProto::_internal_set_doc_string(const std::string & value)
```

AST · строки 1114–1117

```
1115 Обновляет _has_bits_[0] операцией |= с 0x00000008u
1116 Вызывает doc_string_.Set(value, GetArenaForAllocation())
```

<a id="sym-289495"></a>

## onnx::OperatorSetProto::_internal_mutable_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1118 · function

```
std::string * onnx::OperatorSetProto::_internal_mutable_doc_string()
```

AST · строки 1118–1121

```
1119 Обновляет _has_bits_[0] операцией |= с 0x00000008u
1120 Возвращает doc_string_.Mutable(GetArenaForAllocation())
```

<a id="sym-289496"></a>

## onnx::OperatorSetProto::release_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1122 · function

```
std::string * onnx::OperatorSetProto::release_doc_string()
```

AST · строки 1122–1135

```
1124 Если (!_internal_has_doc_string())
1125   Возвращает nullptr
1127 Обновляет _has_bits_[0] операцией &= с ~0x00000008u
1128 Объявляет — auto* p = doc_string_.Release();
1129 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1130   Если (doc_string_.IsDefault())
1131     Вызывает doc_string_.Set("", GetArenaForAllocation())
1134 Возвращает p
```

<a id="sym-289497"></a>

## onnx::OperatorSetProto::set_allocated_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1136 · function

```
void onnx::OperatorSetProto::set_allocated_doc_string(std::string * doc_string)
```

AST · строки 1136–1149

```
1137 Если (doc_string != nullptr)
1138   Обновляет _has_bits_[0] операцией |= с 0x00000008u
1139 Иначе
1140   Обновляет _has_bits_[0] операцией &= с ~0x00000008u
1142 Вызывает doc_string_.SetAllocated(doc_string, GetArenaForAllocation())
1143 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1144   Если (doc_string_.IsDefault())
1145     Вызывает doc_string_.Set("", GetArenaForAllocation())
```

<a id="sym-289498"></a>

## onnx::OperatorSetProto::_internal_operator__size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1152 · function

```
int onnx::OperatorSetProto::_internal_operator__size() const
```

Возвращает результат operator__.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1154

```
1153 Возвращает operator__.size()
```

<a id="sym-289499"></a>

## onnx::OperatorSetProto::operator__size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1155 · function

```
int onnx::OperatorSetProto::operator__size() const
```

Возвращает результат _internal_operator__size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1157

```
1156 Возвращает _internal_operator__size()
```

<a id="sym-289500"></a>

## onnx::OperatorSetProto::clear_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1158 · function

```
void onnx::OperatorSetProto::clear_operator_()
```

Передаёт управление operator__.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1158–1160

```
1159 Вызывает operator__.Clear()
```

<a id="sym-289501"></a>

## onnx::OperatorSetProto::mutable_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1161 · function

```
::onnx::OperatorProto * onnx::OperatorSetProto::mutable_operator_(int index)
```

Возвращает результат operator__.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1164

```
1163 Возвращает operator__.Mutable(index)
```

<a id="sym-289502"></a>

## onnx::OperatorSetProto::mutable_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1166 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorProto> * onnx::OperatorSetProto::mutable_operator_()
```

Применяет унарный оператор & к operator__ и возвращает результат.

AST · строки 1166–1169

```
1168 Возвращает &operator__
```

<a id="sym-289503"></a>

## onnx::OperatorSetProto::_internal_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1170 · function

```
const::onnx::OperatorProto & onnx::OperatorSetProto::_internal_operator_(int index) const
```

Возвращает результат operator__.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1170–1172

```
1171 Возвращает operator__.Get(index)
```

<a id="sym-289504"></a>

## onnx::OperatorSetProto::operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1173 · function

```
const::onnx::OperatorProto & onnx::OperatorSetProto::operator_(int index) const
```

Возвращает результат _internal_operator_ с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1173–1176

```
1175 Возвращает _internal_operator_(index)
```

<a id="sym-289505"></a>

## onnx::OperatorSetProto::_internal_add_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1177 · function

```
::onnx::OperatorProto * onnx::OperatorSetProto::_internal_add_operator_()
```

Возвращает результат operator__.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1179

```
1178 Возвращает operator__.Add()
```

<a id="sym-289506"></a>

## onnx::OperatorSetProto::add_operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1180 · function

```
::onnx::OperatorProto * onnx::OperatorSetProto::add_operator_()
```

AST · строки 1180–1184

```
1181 Объявляет — ::onnx::OperatorProto* _add = _internal_add_operator_();
1183 Возвращает _add
```

<a id="sym-289507"></a>

## onnx::OperatorSetProto::operator_

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1186 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OperatorProto> & onnx::OperatorSetProto::operator_() const
```

AST · строки 1186–1189

```
1188 Возвращает operator__
```

<a id="sym-289508"></a>

## onnx::OperatorSetProto::_internal_functions_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1192 · function

```
int onnx::OperatorSetProto::_internal_functions_size() const
```

Возвращает результат functions_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1192–1194

```
1193 Возвращает functions_.size()
```

<a id="sym-289509"></a>

## onnx::OperatorSetProto::functions_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1195 · function

```
int onnx::OperatorSetProto::functions_size() const
```

Возвращает результат _internal_functions_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1195–1197

```
1196 Возвращает _internal_functions_size()
```

<a id="sym-289510"></a>

## onnx::OperatorSetProto::mutable_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1198 · function

```
::onnx::FunctionProto * onnx::OperatorSetProto::mutable_functions(int index)
```

Возвращает результат functions_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1201

```
1200 Возвращает functions_.Mutable(index)
```

<a id="sym-289511"></a>

## onnx::OperatorSetProto::mutable_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1203 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::FunctionProto> * onnx::OperatorSetProto::mutable_functions()
```

Применяет унарный оператор & к functions_ и возвращает результат.

AST · строки 1203–1206

```
1205 Возвращает &functions_
```

<a id="sym-289512"></a>

## onnx::OperatorSetProto::_internal_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1207 · function

```
const::onnx::FunctionProto & onnx::OperatorSetProto::_internal_functions(int index) const
```

Возвращает результат functions_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1207–1209

```
1208 Возвращает functions_.Get(index)
```

<a id="sym-289513"></a>

## onnx::OperatorSetProto::functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1210 · function

```
const::onnx::FunctionProto & onnx::OperatorSetProto::functions(int index) const
```

Возвращает результат _internal_functions с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1210–1213

```
1212 Возвращает _internal_functions(index)
```

<a id="sym-289514"></a>

## onnx::OperatorSetProto::_internal_add_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1214 · function

```
::onnx::FunctionProto * onnx::OperatorSetProto::_internal_add_functions()
```

Возвращает результат functions_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1214–1216

```
1215 Возвращает functions_.Add()
```

<a id="sym-289515"></a>

## onnx::OperatorSetProto::add_functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1217 · function

```
::onnx::FunctionProto * onnx::OperatorSetProto::add_functions()
```

AST · строки 1217–1221

```
1218 Объявляет — ::onnx::FunctionProto* _add = _internal_add_functions();
1220 Возвращает _add
```

<a id="sym-289516"></a>

## onnx::OperatorSetProto::functions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-operators-ml.pb.h, строка 1223 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::FunctionProto> & onnx::OperatorSetProto::functions() const
```

AST · строки 1223–1226

```
1225 Возвращает functions_
```

<a id="sym-289517"></a>

## ONNX_NAMESPACE::ProtoDebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/proto_utils.h, строка 22 · function

```
std::string ONNX_NAMESPACE::ProtoDebugString(const MessageLite & proto)
```

Возвращает результат proto.ShortDebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–27

```
26 Возвращает proto.ShortDebugString()
```

<a id="sym-289518"></a>

## ONNX_NAMESPACE::ParseProtoFromBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/proto_utils.h, строка 36 · function

```
bool ONNX_NAMESPACE::ParseProtoFromBytes(Proto * proto,const char * buffer,size_t length)
```

AST · строки 36–49

```
37 Объявляет — ::google::protobuf::io::ArrayInputStream input_stream(buffer, static_cast<int>(length));
38 Объявляет — ::google::protobuf::io::CodedInputStream coded_stream(&input_stream);
39 Объявляет — int total_bytes_limit = (2048LL << 20) - 1;
40 Ветка препроцессора — #if GOOGLE_PROTOBUF_VERSION >= 3011000
42   Вызывает coded_stream.SetTotalBytesLimit(total_bytes_limit)
43   Ветка препроцессора — #else
45     Вызывает coded_stream.SetTotalBytesLimit(total_bytes_limit, 512LL << 20)
48 Возвращает proto->ParseFromCodedStream(&coded_stream)
```

<a id="sym-289519"></a>

## ONNX_NAMESPACE::RetrieveValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/proto_utils.h, строка 52 · prototype

```
std::vector<T> ONNX_NAMESPACE::RetrieveValues(const AttributeProto & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-289520"></a>

## ONNX_NAMESPACE::RetrieveValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/proto_utils.h, строка 54 · function

```
std::vector<int64_t> ONNX_NAMESPACE::RetrieveValues(const AttributeProto & attr)
```

AST · строки 54–56

```
55 Возвращает {attr.ints().begin(), attr.ints().end()}
```

<a id="sym-289521"></a>

## ONNX_NAMESPACE::RetrieveValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/proto_utils.h, строка 59 · function

```
std::vector<std::string> ONNX_NAMESPACE::RetrieveValues(const AttributeProto & attr)
```

AST · строки 59–61

```
60 Возвращает {attr.strings().begin(), attr.strings().end()}
```

<a id="sym-289522"></a>

## ONNX_NAMESPACE::RetrieveValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/proto_utils.h, строка 64 · function

```
std::vector<float> ONNX_NAMESPACE::RetrieveValues(const AttributeProto & attr)
```

AST · строки 64–66

```
65 Возвращает {attr.floats().begin(), attr.floats().end()}
```

<a id="sym-289523"></a>

## ONNX_NAMESPACE::ParseProtoFromPyBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/py_utils.h, строка 14 · function

```
bool ONNX_NAMESPACE::ParseProtoFromPyBytes(Proto * proto,const py::bytes & bytes)
```

AST · строки 14–21

```
16 Объявляет — char* buffer = nullptr;
17 Объявляет — Py_ssize_t length;
18 Вызывает PyBytes_AsStringAndSize(bytes.ptr(), &buffer, &length)
20 Возвращает ParseProtoFromBytes(proto, buffer, length)
```

<a id="sym-289524"></a>

## ONNX_NAMESPACE::shape_inference::SymbolTableImpl::SymbolTableImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 19 · function

```
ONNX_NAMESPACE::shape_inference::SymbolTableImpl::SymbolTableImpl()
```

AST · строки 19–19

```
19 Инициализирует — : index_(0)
19 Пустое тело функции.
```

<a id="sym-289525"></a>

## ONNX_NAMESPACE::shape_inference::SymbolTableImpl::addFromGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 21 · function

```
void ONNX_NAMESPACE::shape_inference::SymbolTableImpl::addFromGraph(const GraphProto & g)
```

AST · строки 21–25

```
22 Вызывает AddExistingSymbolicDims(g.input())
23 Вызывает AddExistingSymbolicDims(g.output())
24 Вызывает AddExistingSymbolicDims(g.value_info())
```

<a id="sym-289526"></a>

## ONNX_NAMESPACE::shape_inference::SymbolTableImpl::createNew

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 28 · function

```
std::string ONNX_NAMESPACE::shape_inference::SymbolTableImpl::createNew(const std::string & symbol_prefix="unk__")
```

AST · строки 28–35

```
29 Объявляет — std::string newSymbol;
30 Тело цикла — do
31   Записывает в newSymbol значение symbol_prefix + std::to_string(index_++)
30 Условие продолжения — (existing_symbols.count(newSymbol) > 0)
33 Вызывает existing_symbols.insert(newSymbol)
34 Возвращает newSymbol
```

<a id="sym-289527"></a>

## ONNX_NAMESPACE::shape_inference::SymbolTableImpl::AddExistingSymbolicDims

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 43 · function

```
void ONNX_NAMESPACE::shape_inference::SymbolTableImpl::AddExistingSymbolicDims(const TensorTypeProto & tensorType)
```

AST · строки 43–51

```
44 Если (tensorType.has_shape())
45   Цикл — for (int i = 0; i < tensorType.shape().dim_size(); ++i)
46     Если (tensorType.shape().dim(i).has_dim_param())
47       Вызывает existing_symbols.insert(tensorType.shape().dim(i).dim_param())
```

<a id="sym-289528"></a>

## ONNX_NAMESPACE::shape_inference::SymbolTableImpl::AddExistingSymbolicDims

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 53 · function

```
void ONNX_NAMESPACE::shape_inference::SymbolTableImpl::AddExistingSymbolicDims(const TypeProto & typeProto)
```

AST · строки 53–74

```
54 Объявляет — const auto val_case = typeProto.value_case();
55 Выбор ветви — switch (val_case)
56   Ветка TypeProto::kTensorType
57     Вызывает AddExistingSymbolicDims(typeProto.tensor_type())
58     Выходит из ближайшего цикла или switch — break;
59   Ветка TypeProto::kSparseTensorType
60     Вызывает AddExistingSymbolicDims(typeProto.sparse_tensor_type())
61     Выходит из ближайшего цикла или switch — break;
62   Ветка TypeProto::kSequenceType
63     Вызывает AddExistingSymbolicDims(typeProto.sequence_type().elem_type())
64     Выходит из ближайшего цикла или switch — break;
65   Ветка TypeProto::kOptionalType
66     Вызывает AddExistingSymbolicDims(typeProto.optional_type().elem_type())
67     Выходит из ближайшего цикла или switch — break;
68   Ветка TypeProto::kMapType
69     Вызывает AddExistingSymbolicDims(typeProto.map_type().value_type())
70     Выходит из ближайшего цикла или switch — break;
71   Ветка default
72     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-289529"></a>

## ONNX_NAMESPACE::shape_inference::SymbolTableImpl::AddExistingSymbolicDims

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 76 · function

```
void ONNX_NAMESPACE::shape_inference::SymbolTableImpl::AddExistingSymbolicDims(const google::protobuf::RepeatedPtrField<ValueInfoProto> & protos)
```

AST · строки 76–80

```
77 Перебор — for (const auto& proto : protos)
78   Вызывает AddExistingSymbolicDims(proto.type())
```

<a id="sym-289530"></a>

## ONNX_NAMESPACE::shape_inference::GraphInferenceContext::GraphInferenceContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 84 · function

```
ONNX_NAMESPACE::shape_inference::GraphInferenceContext::GraphInferenceContext(const std::unordered_map<std::string,TypeProto * > & outer_scope_value_types_by_name_in,const std::unordered_map<std::string,int> opset_imports_in,SymbolTable * symbol_table_in=nullptr,const ModelLocalFunctionsMap & model_local_functions_in={},const ISchemaRegistry * schema_registry_in=OpSchemaRegistry::Instance (),std::unordered_map<std::string,TensorShapeProto> * generated_shape_data_by_name_in=nullptr,const int ir_version_in=IR_VERSION)
```

AST · строки 84–98

```
92 Инициализирует — : outer_scope_value_types_by_name{&outer_scope_value_types_by_name_in}, opset_imports{opset_imports_in}, symbol_table{symbol_table_in}, model_local_functions{model_local_functions_in}, schema_registry{schema_registry_in}, generated_shape_data_by_name{generated_shape_data_by_name_in}, ir_version{ir_version_in}
98 Пустое тело функции.
```

<a id="sym-289531"></a>

## ONNX_NAMESPACE::shape_inference::GraphInferencerImpl::GraphInferencerImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 111 · function

```
ONNX_NAMESPACE::shape_inference::GraphInferencerImpl::GraphInferencerImpl(GraphProto & g,GraphInferenceContext & context)
```

AST · строки 111–111

```
111 Инициализирует — : g_{&g}, context_{&context}
111 Пустое тело функции.
```

<a id="sym-289532"></a>

## ONNX_NAMESPACE::shape_inference::GraphInferencerImpl::doInferencing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 113 · prototype

```
std::vector<const TypeProto * > ONNX_NAMESPACE::shape_inference::GraphInferencerImpl::doInferencing(const std::vector<const TypeProto * > & inputTypes,const std::vector<const TensorProto * > & inputData)
```

Реализация для этой записи пока не установлена.

<a id="sym-289533"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::InferenceContextImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 123 · function

```
ONNX_NAMESPACE::shape_inference::InferenceContextImpl::InferenceContextImpl(NodeProto & n,const std::unordered_map<std::string,TypeProto * > & valueTypesByName,const std::unordered_map<std::string,const TensorProto * > & inputDataByName,const std::unordered_map<std::string,const SparseTensorProto * > & inputSparseDataByName,std::unordered_map<std::string,TensorShapeProto> * generatedShapeData=nullptr,GraphInferenceContext * graphInferenceContext=nullptr)
```

AST · строки 123–179

```
130 Инициализирует — : graphInferenceContext_{graphInferenceContext}
131 Перебор — for (auto& attr : *n.mutable_attribute())
132   Записывает в attributesByName_[attr.name()] значение &attr
133   Если (attr.has_g())
135     Записывает в graphProtoAttributesByName_[attr.name()] значение attr.mutable_g()
139 Перебор — for (const auto& input : n.input())
140   Объявляет — auto valueTypesIter = valueTypesByName.find(input);
141   Если (valueTypesIter != valueTypesByName.end())
142     Вызывает allInputTypes_.push_back(valueTypesIter->second)
143   Иначе
144     Вызывает allInputTypes_.push_back(nullptr)
151   Объявляет — const auto inputDataIter = inputDataByName.find(input);
152   Если (inputDataIter != inputDataByName.cend())
153     Вызывает allInputData_.push_back(inputDataIter->second)
154     Вызывает allInputSparseData_.push_back(nullptr)
155     Вызывает allShapeInputData_.push_back(nullptr)
156   Иначе
157     Вызывает allInputData_.push_back(nullptr)
158     Объявляет — const auto inputSparseDataIter = inputSparseDataByName.find(input);
159     Если (inputSparseDataIter != inputSparseDataByName.cend())
160       Вызывает allInputSparseData_.push_back(inputSparseDataIter->second)
161       Вызывает allShapeInputData_.push_back(nullptr)
162     Иначе
163       Вызывает allInputSparseData_.push_back(nullptr)
164       Если (generatedShapeData != nullptr)
165         Объявляет — const auto inputShapeDataIter = generatedShapeData->find(input);
166         Если (inputShapeDataIter != generatedShapeData->cend())
167           Вызывает allShapeInputData_.push_back(&inputShapeDataIter->second)
168         Иначе
169           Вызывает allShapeInputData_.push_back(nullptr)
171       Иначе
172         Вызывает allShapeInputData_.push_back(nullptr)
178 Вызывает allOutputTypes_.resize(n.output_size())
```

<a id="sym-289534"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 181 · function

```
const AttributeProto * ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getAttribute(const std::string & name) const
```

AST · строки 181–188

```
182 Объявляет — auto iter = attributesByName_.find(name);
183 Если (iter == attributesByName_.end())
184   Возвращает nullptr
185 Иначе
186   Возвращает iter->second
```

<a id="sym-289535"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getNumInputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 190 · function

```
size_t ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getNumInputs() const
```

Возвращает результат allInputTypes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–192

```
191 Возвращает allInputTypes_.size()
```

<a id="sym-289536"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getInputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 194 · function

```
const TypeProto * ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getInputType(size_t index) const
```

AST · строки 194–199

```
195 Если (index >= allInputTypes_.size())
196   Вызывает ONNX_THROW("Input " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
198 Возвращает allInputTypes_[index]
```

<a id="sym-289537"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getInputData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 201 · function

```
const TensorProto * ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getInputData(size_t index) const
```

AST · строки 201–206

```
202 Если (index >= allInputData_.size())
203   Вызывает ONNX_THROW("Input " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
205 Возвращает allInputData_[index]
```

<a id="sym-289538"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getSymbolicInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 208 · function

```
const TensorShapeProto * ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getSymbolicInput(size_t index) const
```

AST · строки 208–214

```
209 Если (index >= allShapeInputData_.size())
210   Вызывает ONNX_THROW("Input " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
213 Возвращает allShapeInputData_[index]
```

<a id="sym-289539"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getInputSparseData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 216 · function

```
const SparseTensorProto * ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getInputSparseData(size_t index) const
```

AST · строки 216–221

```
217 Если (index >= allInputSparseData_.size())
218   Вызывает ONNX_THROW("Input " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
220 Возвращает allInputSparseData_[index]
```

<a id="sym-289540"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getNumOutputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 223 · function

```
size_t ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getNumOutputs() const
```

Возвращает результат allOutputTypes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает allOutputTypes_.size()
```

<a id="sym-289541"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getOutputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 227 · function

```
TypeProto * ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getOutputType(size_t index)
```

AST · строки 227–232

```
228 Если (index >= allOutputTypes_.size())
229   Вызывает ONNX_THROW("Output " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
231 Возвращает &allOutputTypes_[index]
```

<a id="sym-289542"></a>

## ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getGraphAttributeInferencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 234 · function

```
GraphInferencer * ONNX_NAMESPACE::shape_inference::InferenceContextImpl::getGraphAttributeInferencer(const std::string & attr_name)
```

AST · строки 234–259

```
235 Если (!graphInferenceContext_)
236   Вызывает fail_type_inference("GraphProto attribute inferencing is not enabled in this InferenceContextImpl instance.")
239 Объявляет — GraphInferencer* inferencer = nullptr;
241 Объявляет — auto entry = graphAttributeInferencers_.find(attr_name);
242 Если (entry == graphAttributeInferencers_.cend())
244   Объявляет — auto attrNameToGraphProto = graphProtoAttributesByName_.find(attr_name);
245   Если (attrNameToGraphProto == graphProtoAttributesByName_.cend())
246     Вызывает fail_type_inference("Attribute ", attr_name, " does not contain a graph.")
249   Объявляет — std::unique_ptr<GraphInferencer> new_inferencer{ new GraphInferencerImpl(*attrNameToGraphProto->second, *graphInferenceContext_)};
252   Записывает в inferencer значение new_inferencer.get()
253   Вызывает graphAttributeInferencers_.emplace(attr_name, std::move(new_inferencer))
254 Иначе
255   Записывает в inferencer значение entry->second.get()
258 Возвращает inferencer
```

<a id="sym-289543"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::DataPropagationContextImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 275 · function

```
ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::DataPropagationContextImpl(NodeProto & n,const std::unordered_map<std::string,TypeProto * > & valueTypesByName,const std::unordered_map<std::string,const TensorProto * > & inputDataByName,std::unordered_map<std::string,TensorShapeProto> & generatedShapeData)
```

AST · строки 275–311

```
280 Инициализирует — : generatedShapeData_(generatedShapeData)
281 Объявляет — size_t input_idx = 0;
283 Перебор — for (auto& attr : *n.mutable_attribute())
284   Записывает в attributesByName_[attr.name()] значение &attr
287 Перебор — for (const auto& input : n.input())
288   Вызывает inputIndexToNameMap_.insert({input_idx++, input})
290   Объявляет — auto valueTypesIter = valueTypesByName.find(input);
291   Если (valueTypesIter != valueTypesByName.end())
292     Вызывает allInputTypes_.push_back(valueTypesIter->second)
293   Иначе
294     Вызывает allInputTypes_.push_back(nullptr)
297   Объявляет — const auto inputDataIter = inputDataByName.find(input);
298   Если (inputDataIter != inputDataByName.cend())
299     Вызывает allInputData_.push_back(inputDataIter->second)
300   Иначе
301     Вызывает allInputData_.push_back(nullptr)
305 Объявляет — size_t output_idx = 0;
306 Перебор — for (const auto& output : n.output())
307   Вызывает outputIndexToNameMap_.insert({output_idx++, output})
310 Вызывает allOutputTypes_.resize(n.output_size())
```

<a id="sym-289544"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 313 · function

```
const AttributeProto * ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getAttribute(const std::string & name) const
```

AST · строки 313–320

```
314 Объявляет — auto iter = attributesByName_.find(name);
315 Если (iter == attributesByName_.end())
316   Возвращает nullptr
317 Иначе
318   Возвращает iter->second
```

<a id="sym-289545"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getNumInputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 322 · function

```
size_t ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getNumInputs() const
```

Возвращает результат allInputTypes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–324

```
323 Возвращает allInputTypes_.size()
```

<a id="sym-289546"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getInputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 326 · function

```
const TypeProto * ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getInputType(size_t index) const
```

AST · строки 326–331

```
327 Если (index >= allInputTypes_.size())
328   Вызывает ONNX_THROW("Input " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
330 Возвращает allInputTypes_[index]
```

<a id="sym-289547"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getNumOutputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 333 · function

```
size_t ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getNumOutputs() const
```

Возвращает результат allOutputTypes_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–335

```
334 Возвращает allOutputTypes_.size()
```

<a id="sym-289548"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getOutputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 337 · function

```
const TypeProto * ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getOutputType(size_t index) const
```

AST · строки 337–342

```
338 Если (index >= allOutputTypes_.size())
339   Вызывает ONNX_THROW("Output " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
341 Возвращает &allOutputTypes_[index]
```

<a id="sym-289549"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::vectorToTensorShapeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 346 · function

```
void ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::vectorToTensorShapeProto(const std::vector<INTEGER> & input_vals,TensorShapeProto & converted_tsp) const
```

AST · строки 346–350

```
347 Цикл — for (unsigned int i = 0; i < input_vals.size(); ++i)
348   Вызывает converted_tsp.mutable_dim()->Add()->set_dim_value(input_vals[i])
```

<a id="sym-289550"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getInputData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 352 · function

```
const TensorShapeProto * ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::getInputData(size_t index)
```

AST · строки 352–386

```
353 Если (index >= allInputData_.size())
354   Вызывает ONNX_THROW("Input " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
356 Объявляет — const std::string input_name = inputIndexToNameMap_.at(index);
358 Объявляет — auto iter = generatedShapeData_.find(input_name);
359 Если (iter != generatedShapeData_.end())
360   Возвращает &iter->second
363 Объявляет — const auto* input_data = allInputData_[index];
366 Если (input_data != nullptr && (input_data->dims_size() == 0 || input_data->dims_size() == 1))
367   Объявляет — TensorShapeProto tsp;
369   Если (input_data->data_type() == TensorProto_DataType_INT64)
370     Вызывает vectorToTensorShapeProto(ParseData<int64_t>(input_data), tsp)
371   Иначе
371     Если (input_data->data_type() == TensorProto_DataType_INT32)
372       Вызывает vectorToTensorShapeProto(ParseData<int32_t>(input_data), tsp)
373     Иначе
375       Возвращает nullptr
380   Объявляет — auto result = generatedShapeData_.insert({input_name, std::move(tsp)});
381   Если (result.second)
382     Возвращает &(result.first->second)
385 Возвращает nullptr
```

<a id="sym-289551"></a>

## ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::addOutputData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 388 · function

```
void ONNX_NAMESPACE::shape_inference::DataPropagationContextImpl::addOutputData(size_t index,TensorShapeProto && tsp)
```

AST · строки 388–396

```
389 Если (index >= outputIndexToNameMap_.size())
390   Вызывает ONNX_THROW("Input " + ONNX_NAMESPACE::to_string(index) + " is out of bounds.")
392 Объявляет — auto result = generatedShapeData_.insert({outputIndexToNameMap_.at(index), std::move(tsp)});
393 Если (!result.second)
394   Вызывает fail_shape_inference("Data for input  " + ONNX_NAMESPACE::to_string(index) + " already exists.")
```

<a id="sym-289552"></a>

## ONNX_NAMESPACE::shape_inference::checkShapesAndTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 407 · prototype

```
void ONNX_NAMESPACE::shape_inference::checkShapesAndTypes(const TypeProto_Sequence & inferredType,const TypeProto_Sequence & existingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-289553"></a>

## ONNX_NAMESPACE::shape_inference::checkShapesAndTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 409 · prototype

```
void ONNX_NAMESPACE::shape_inference::checkShapesAndTypes(const TypeProto & inferredType,const TypeProto & existingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-289554"></a>

## ONNX_NAMESPACE::shape_inference::GenerateSymbolicShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 412 · prototype

```
void ONNX_NAMESPACE::shape_inference::GenerateSymbolicShape(TensorTypeProto * inferredType,SymbolTable & symbolTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-289555"></a>

## ONNX_NAMESPACE::shape_inference::MaterializeSymbolicShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 414 · prototype

```
void ONNX_NAMESPACE::shape_inference::MaterializeSymbolicShape(TypeProto * inferredType,SymbolTable & symbolTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-289556"></a>

## ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 416 · prototype

```
void ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes(const TypeProto_Tensor & inferredType,TypeProto_Tensor * existingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-289557"></a>

## ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 418 · prototype

```
void ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes(const TypeProto_SparseTensor & inferredType,TypeProto_SparseTensor * existingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-289558"></a>

## ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 420 · prototype

```
void ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes(const TypeProto_Sequence & inferredType,TypeProto_Tensor * existingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-289559"></a>

## ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 422 · prototype

```
void ONNX_NAMESPACE::shape_inference::mergeShapesAndTypes(const TypeProto & inferredType,TypeProto * existingType)
```

Реализация для этой записи пока не установлена.

<a id="sym-289560"></a>

## ONNX_NAMESPACE::shape_inference::InferShapes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 428 · prototype

```
void ONNX_NAMESPACE::shape_inference::InferShapes(GraphProto * g,const std::unordered_map<std::string,int> & opset_imports,const ISchemaRegistry * schema_registry=OpSchemaRegistry::Instance (),const ShapeInferenceOptions & options={},const ModelLocalFunctionsMap & in_model_functions={})
```

Комментарий исходника

```

ModelLocalFunctionsMap is a map of function id -> model local function proto
All the ONNX helper utilities expect the function id == <function_proto.domain>:<function_proto.name>
```

<a id="sym-289561"></a>

## ONNX_NAMESPACE::shape_inference::InferShapes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 435 · prototype

```
void ONNX_NAMESPACE::shape_inference::InferShapes(ModelProto & m,const ISchemaRegistry * schema_registry=OpSchemaRegistry::Instance (),const ShapeInferenceOptions & options={},std::unordered_map<std::string,TensorShapeProto> * generated_shape_data_by_name=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-289562"></a>

## ONNX_NAMESPACE::shape_inference::InferShapes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 441 · prototype

```
void ONNX_NAMESPACE::shape_inference::InferShapes(const std::string & model_path,const std::string & save_path="",const ISchemaRegistry * schema_registry=OpSchemaRegistry::Instance (),const ShapeInferenceOptions & options={},std::unordered_map<std::string,TensorShapeProto> * generated_shape_data_by_name=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-289563"></a>

## ONNX_NAMESPACE::shape_inference::InferShapeForFunctionNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 452 · prototype

```
void ONNX_NAMESPACE::shape_inference::InferShapeForFunctionNode(const FunctionProto & func,const ISchemaRegistry * schema_registry,InferenceContext & ctx,const ShapeInferenceOptions & options={},const ModelLocalFunctionsMap & model_local_functions_map={},SymbolTable * symbolTable=nullptr,std::unordered_map<std::string,TensorShapeProto> * generated_shape_data_by_name=nullptr)
```

Комментарий исходника

```

ModelLocalFunctionsMap is a map of function id -> model local function proto
All the ONNX helper utilities expect the function id == <function_proto.domain>:<function_proto.name>
```

<a id="sym-289564"></a>

## ONNX_NAMESPACE::shape_inference::InferShapeForFunctionNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 465 · prototype

```
void ONNX_NAMESPACE::shape_inference::InferShapeForFunctionNode(const FunctionProto & func_proto,const std::unordered_map<std::string,int> & func_opset_imports,const ISchemaRegistry * schema_registry,InferenceContext & ctx,const ShapeInferenceOptions & options={},const ModelLocalFunctionsMap & model_local_functions_map={},SymbolTable * symbolTable=nullptr,std::unordered_map<std::string,TensorShapeProto> * generated_shape_data_by_name=nullptr)
```

Комментарий исходника

```

ModelLocalFunctionsMap is a map of function id -> model local function proto
All the ONNX helper utilities expect the function id == <function_proto.domain>:<function_proto.name>
```

<a id="sym-289565"></a>

## ONNX_NAMESPACE::shape_inference::GetErrorWithNodeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 475 · prototype

```
std::string ONNX_NAMESPACE::shape_inference::GetErrorWithNodeInfo(const NodeProto & n,std::runtime_error err)
```

Реализация для этой записи пока не установлена.

<a id="sym-289566"></a>

## ONNX_NAMESPACE::shape_inference::TraverseGraphsToAddExistingSymbols

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/shape_inference/implementation.h, строка 477 · prototype

```
void ONNX_NAMESPACE::shape_inference::TraverseGraphsToAddExistingSymbols(const GraphProto & g,SymbolTable & symbolTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-289567"></a>

## ONNX_NAMESPACE::to_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 14 · function

```
std::string ONNX_NAMESPACE::to_string(T value)
```

AST · строки 14–18

```
15 Объявляет — std::ostringstream os;
16 Операция — os << value
17 Возвращает os.str()
```

<a id="sym-289568"></a>

## ONNX_NAMESPACE::stoi

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 20 · function

```
int ONNX_NAMESPACE::stoi(const std::string & str)
```

AST · строки 20–26

```
21 Объявляет — std::stringstream ss;
22 Объявляет — int n = 0;
23 Операция — ss << str
24 Операция — ss >> n
25 Возвращает n
```

<a id="sym-289569"></a>

## ONNX_NAMESPACE::MakeStringInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 33 · function

```
void ONNX_NAMESPACE::MakeStringInternal(std::stringstream &)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-289570"></a>

## ONNX_NAMESPACE::MakeStringInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 36 · function

```
void ONNX_NAMESPACE::MakeStringInternal(std::stringstream & ss,const T & t)
```

AST · строки 36–38

```
37 Операция — ss << t
```

<a id="sym-289571"></a>

## ONNX_NAMESPACE::MakeStringInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 41 · function

```
void ONNX_NAMESPACE::MakeStringInternal(std::stringstream & ss,const T & t,const Args &...args)
```

AST · строки 41–44

```
42 Вызывает MakeStringInternal(ss, t)
43 Вызывает MakeStringInternal(ss, args...)
```

<a id="sym-289572"></a>

## ONNX_NAMESPACE::MakeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 47 · function

```
std::string ONNX_NAMESPACE::MakeString(const Args &...args)
```

AST · строки 47–51

```
48 Объявляет — std::stringstream ss;
49 Вызывает MakeStringInternal(ss, args...)
50 Возвращает std::string(ss.str())
```

<a id="sym-289573"></a>

## ONNX_NAMESPACE::MakeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 55 · function

```
std::string ONNX_NAMESPACE::MakeString(const std::string & str)
```

AST · строки 55–57

```
56 Возвращает str
```

<a id="sym-289574"></a>

## ONNX_NAMESPACE::MakeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/string_utils.h, строка 58 · function

```
std::string ONNX_NAMESPACE::MakeString(const char * c_str)
```

Возвращает результат std::string с аргументами c_str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает std::string(c_str)
```

<a id="sym-289575"></a>

## ONNX_NAMESPACE::version_conversion::BaseVersionConverter::BaseVersionConverter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/BaseConverter.h, строка 36 · prototype

```
ONNX_NAMESPACE::version_conversion::BaseVersionConverter::BaseVersionConverter()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-289576"></a>

## ONNX_NAMESPACE::version_conversion::BaseVersionConverter::~BaseVersionConverter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/BaseConverter.h, строка 38 · prototype

```
ONNX_NAMESPACE::version_conversion::BaseVersionConverter::~BaseVersionConverter()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-289577"></a>

## ONNX_NAMESPACE::version_conversion::BaseVersionConverter::adapter_lookup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/BaseConverter.h, строка 44 · function

```
const Adapter & ONNX_NAMESPACE::version_conversion::BaseVersionConverter::adapter_lookup(const Node * op,const OpSetID & initial_version,const OpSetID & target_version) const
```

Границы Ctags · строки 44–72

```
45 Объявляет — const std::string op_name = op->kind().toString();
46 Объявляет — const std::string initial = initial_version.toString();
47 Объявляет — const std::string target = target_version.toString();
51 Объявляет — const auto op_adapters = adapters.find(op_name);
52 Если (op_adapters != adapters.end())
56   Объявляет — const auto target_map = op_adapters->second.find(initial);
57   Если (target_map != op_adapters->second.end())
59     Объявляет — const auto adapter_ptr = target_map->second.find(target);
60     Если (adapter_ptr != target_map->second.end())
61       Возвращает *(adapter_ptr->second)
62     Иначе
63       Вызывает ONNX_ASSERTM(false, "No Adapter To Version %s for %s", target.c_str(), op_name.c_str())
65   Иначе
66     Вызывает ONNX_ASSERTM(false, "No Adapter From Version %s for %s", initial.c_str(), op_name.c_str())
68 Иначе
70   Вызывает ONNX_ASSERTM(false, "No Adapter For %s", op_name.c_str())
```

<a id="sym-289578"></a>

## ONNX_NAMESPACE::version_conversion::BaseVersionConverter::convert_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/BaseConverter.h, строка 75 · prototype

```
ModelProto ONNX_NAMESPACE::version_conversion::BaseVersionConverter::convert_version(const ModelProto & mp_in,const OpSetID & initial_version,const OpSetID & target_version) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-289579"></a>

## ONNX_NAMESPACE::version_conversion::BaseVersionConverter::registerAdapter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/BaseConverter.h, строка 77 · function

```
void ONNX_NAMESPACE::version_conversion::BaseVersionConverter::registerAdapter(std::unique_ptr<Adapter> a_ptr)
```

AST · строки 77–81

```
78 Объявляет — const OpSetID& iv = a_ptr->initial_version();
79 Объявляет — const OpSetID& tv = a_ptr->target_version();
80 Записывает в adapters[a_ptr->name()][iv.toString()][tv.toString()] значение std::move(a_ptr)
```

<a id="sym-289580"></a>

## ONNX_NAMESPACE::version_conversion::BaseVersionConverter::registerAdapter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/BaseConverter.h, строка 83 · function

```
void ONNX_NAMESPACE::version_conversion::BaseVersionConverter::registerAdapter(const char * op,int64_t from,int64_t to,NodeTransformerFunction transformer)
```

AST · строки 83–85

```
84 Вызывает registerAdapter(make_unique<GenericAdapter>(op, from, to, transformer))
```

<a id="sym-289581"></a>

## ONNX_NAMESPACE::version_conversion::Adapter::~Adapter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 24 · prototype

```
ONNX_NAMESPACE::version_conversion::Adapter::~Adapter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-289582"></a>

## ONNX_NAMESPACE::version_conversion::Adapter::Adapter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 26 · function

```
ONNX_NAMESPACE::version_conversion::Adapter::Adapter(const std::string & name,const OpSetID & initial_version,const OpSetID & target_version)
```

AST · строки 26–27

```
27 Инициализирует — : name_(name), initial_version_(initial_version), target_version_(target_version)
27 Пустое тело функции.
```

<a id="sym-289583"></a>

## ONNX_NAMESPACE::version_conversion::Adapter::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 33 · prototype

```
Node * ONNX_NAMESPACE::version_conversion::Adapter::adapt(std::shared_ptr<Graph>,Node * node) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-289584"></a>

## ONNX_NAMESPACE::version_conversion::Adapter::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 35 · function

```
const std::string & ONNX_NAMESPACE::version_conversion::Adapter::name() const
```

Границы Ctags · строки 35–37

```
36 Возвращает name_
```

<a id="sym-289585"></a>

## ONNX_NAMESPACE::version_conversion::Adapter::initial_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 39 · function

```
const OpSetID & ONNX_NAMESPACE::version_conversion::Adapter::initial_version() const
```

Границы Ctags · строки 39–41

```
40 Возвращает initial_version_
```

<a id="sym-289586"></a>

## ONNX_NAMESPACE::version_conversion::Adapter::target_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 43 · function

```
const OpSetID & ONNX_NAMESPACE::version_conversion::Adapter::target_version() const
```

Границы Ctags · строки 43–45

```
44 Возвращает target_version_
```

<a id="sym-289587"></a>

## ONNX_NAMESPACE::version_conversion::GenericAdapter::GenericAdapter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 52 · function

```
ONNX_NAMESPACE::version_conversion::GenericAdapter::GenericAdapter(const char * op,int64_t from,int64_t to,NodeTransformerFunction transformer)
```

AST · строки 52–53

```
53 Инициализирует — : Adapter(op, OpSetID(from), OpSetID(to)), transformer_(transformer)
53 Пустое тело функции.
```

<a id="sym-289588"></a>

## ONNX_NAMESPACE::version_conversion::GenericAdapter::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/adapter.h, строка 55 · function

```
Node * ONNX_NAMESPACE::version_conversion::GenericAdapter::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

Возвращает результат transformer_ с аргументами graph, node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает transformer_(graph, node)
```

<a id="sym-289589"></a>

## ONNX_NAMESPACE::version_conversion::AxesAttributeToInput::AxesAttributeToInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/axes_attribute_to_input.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::AxesAttributeToInput::AxesAttributeToInput(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 16–17

```
17 Инициализирует — : Adapter(op_name, initial, target)
17 Пустое тело функции.
```

<a id="sym-289590"></a>

## ONNX_NAMESPACE::version_conversion::AxesAttributeToInput::attrToInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/axes_attribute_to_input.h, строка 19 · function

```
void ONNX_NAMESPACE::version_conversion::AxesAttributeToInput::attrToInput(std::shared_ptr<Graph> graph,Node * node,std::vector<int64_t> axes) const
```

AST · строки 19–32

```
20 Объявляет — Tensor t;
21 Записывает в t.elem_type() значение TensorProto_DataType_INT64
22 Записывает в t.sizes() значение std::vector<int64_t>{static_cast<int64_t>(axes.size())}
23 Объявляет — auto& data = t.int64s();
24 Перебор — for (auto a : axes)
25   Вызывает data.emplace_back(a)
28 Объявляет — Node* constant = graph->create(kConstant);
29 Вызывает constant->insertBefore(node)
30 Вызывает constant->t_(kvalue, t)
31 Вызывает node->addInput(constant->output())
```

<a id="sym-289591"></a>

## ONNX_NAMESPACE::version_conversion::AxesAttributeToInput::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/axes_attribute_to_input.h, строка 34 · function

```
Node * ONNX_NAMESPACE::version_conversion::AxesAttributeToInput::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 34–40

```
35 Если (node->hasAttribute(kaxes))
36   Вызывает attrToInput(graph, node, node->is(kaxes))
37   Вызывает node->removeAttribute(kaxes)
39 Возвращает node
```

<a id="sym-289592"></a>

## ONNX_NAMESPACE::version_conversion::AxesInputToAttribute::AxesInputToAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/axes_input_to_attribute.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::AxesInputToAttribute::AxesInputToAttribute(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 16–17

```
17 Инициализирует — : Adapter(op_name, initial, target)
17 Пустое тело функции.
```

<a id="sym-289593"></a>

## ONNX_NAMESPACE::version_conversion::AxesInputToAttribute::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/axes_input_to_attribute.h, строка 19 · function

```
Node * ONNX_NAMESPACE::version_conversion::AxesInputToAttribute::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 19–60

```
21 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
24 Объявляет — Value* const_val = inputs[1];
25 Объявляет — Node* node_ptr = const_val->node();
26 Если (node_ptr->kind() == kConstant)
28   Объявляет — const std::vector<int64_t>& int64s = node_ptr->t(kvalue).int64s();
29   Если (int64s.empty())
31     Объявляет — std::string raw_data = node_ptr->t(kvalue).raw();
32     Вызывает ONNX_ASSERTM( raw_data.size() != 0 && raw_data.size() % 8 == 0, "Raw Data must be non-empty and size must be a multiple of 8")
35     Объявляет — int64_t* raw = (int64_t*)const_cast<char*>(raw_data.c_str());
36     Вызывает node->is_(kaxes, std::vector<int64_t>(raw, raw + node_ptr->t(kvalue).size_from_dim(0)))
37   Иначе
38     Вызывает node->is_(kaxes, std::forward<const std::vector<int64_t>>(int64s))
41   Вызывает node->removeInput(1)
42   Если (const_val->uses().size() < 1)
43     Вызывает node_ptr->destroy()
45 Иначе
47   Перебор — for (const auto& initializer : graph->initializers())
48     Если (initializer.name() == inputs[1]->uniqueName())
49       Вызывает node->is_(kaxes, std::forward<const std::vector<int64_t>>(initializer.int64s()))
50       Вызывает node->removeInput(1)
52       Если (const_val->uses().size() < 1)
53         Вызывает graph->eraseInitializerAndInput(const_val)
54       Выходит из ближайшего цикла или switch — break;
58 Вызывает ONNX_ASSERTM(node->hasAttribute(kaxes), "No initializer or constant input to node found")
59 Возвращает node
```

<a id="sym-289594"></a>

## ONNX_NAMESPACE::version_conversion::BatchNormalization_13_14::BatchNormalization_13_14

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/batch_normalization_13_14.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::BatchNormalization_13_14::BatchNormalization_13_14()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("BatchNormalization", OpSetID(13), OpSetID(14))
16 Пустое тело функции.
```

<a id="sym-289595"></a>

## ONNX_NAMESPACE::version_conversion::BatchNormalization_13_14::adapt_batch_normalization_13_14

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/batch_normalization_13_14.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::BatchNormalization_13_14::adapt_batch_normalization_13_14(Node * node) const
```

AST · строки 18–23

```
19 Вызывает ONNX_ASSERTM( node->outputs().size() < 4, "BatchNormalization outputs 4 and 5 are not " "supported in Opset 14.")
```

<a id="sym-289596"></a>

## ONNX_NAMESPACE::version_conversion::BatchNormalization_13_14::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/batch_normalization_13_14.h, строка 25 · function

```
Node * ONNX_NAMESPACE::version_conversion::BatchNormalization_13_14::adapt(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 25–28

```
26 Вызывает adapt_batch_normalization_13_14(node)
27 Возвращает node
```

<a id="sym-289597"></a>

## ONNX_NAMESPACE::version_conversion::BroadcastBackwardCompatibility::BroadcastBackwardCompatibility

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/broadcast_backward_compatibility.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::BroadcastBackwardCompatibility::BroadcastBackwardCompatibility(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 16–17

```
17 Инициализирует — : Adapter(op_name, initial, target)
17 Пустое тело функции.
```

<a id="sym-289598"></a>

## ONNX_NAMESPACE::version_conversion::BroadcastBackwardCompatibility::adapt_broadcast_backward_compatibility

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/broadcast_backward_compatibility.h, строка 19 · function

```
void ONNX_NAMESPACE::version_conversion::BroadcastBackwardCompatibility::adapt_broadcast_backward_compatibility(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 19–45

```
24 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
25 Вызывает assertInputsAvailable(inputs, name().c_str(), 2)
26 Объявляет — const std::vector<Dimension>& A_sizes = inputs[0]->sizes();
27 Объявляет — const std::vector<Dimension>& B_sizes = inputs[1]->sizes();
32 Объявляет — int req_broadcast = check_numpy_unibroadcastable_and_require_broadcast(A_sizes, B_sizes);
33 Вызывает ONNX_ASSERTM( req_broadcast != -1, "%s being converted from %d to %d does " "not have broadcastable inputs.", name().c_str(), initial_version().version(), target_version().version())
40 Если (req_broadcast == 1)
43   Вызывает node->i_(kbroadcast, 1)
```

<a id="sym-289599"></a>

## ONNX_NAMESPACE::version_conversion::BroadcastBackwardCompatibility::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/broadcast_backward_compatibility.h, строка 47 · function

```
Node * ONNX_NAMESPACE::version_conversion::BroadcastBackwardCompatibility::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 47–50

```
48 Вызывает adapt_broadcast_backward_compatibility(graph, node)
49 Возвращает node
```

<a id="sym-289600"></a>

## ONNX_NAMESPACE::version_conversion::BroadcastForwardCompatibility::BroadcastForwardCompatibility

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/broadcast_forward_compatibility.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::BroadcastForwardCompatibility::BroadcastForwardCompatibility(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 16–17

```
17 Инициализирует — : Adapter(op_name, initial, target)
17 Пустое тело функции.
```

<a id="sym-289601"></a>

## ONNX_NAMESPACE::version_conversion::BroadcastForwardCompatibility::adapt_broadcast_forward_compatibility

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/broadcast_forward_compatibility.h, строка 19 · function

```
void ONNX_NAMESPACE::version_conversion::BroadcastForwardCompatibility::adapt_broadcast_forward_compatibility(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 19–71

```
22 Если (node->hasAttribute(kbroadcast))
23   Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
24   Вызывает assertInputsAvailable(inputs, name().c_str(), 2)
25   Объявляет — const std::vector<Dimension>& A_sizes = inputs[0]->sizes();
26   Объявляет — const std::vector<Dimension>& B_sizes = inputs[1]->sizes();
28   Если (node->hasAttribute(kaxis))
29     Если (node->i(kaxis) != (int)(A_sizes.size() - B_sizes.size()))
31       Объявляет — Node* n = graph->create(kUnsqueeze);
32       Вызывает n->addInput(inputs[1])
33       Объявляет — std::vector<int64_t> axes;
34       Объявляет — std::vector<Dimension> new_sizes = B_sizes;
35       Объявляет — auto size = A_sizes.size() > B_sizes.size() ? A_sizes.size() - B_sizes.size() : 0;
36       Вызывает axes.reserve(size)
37       Вызывает new_sizes.reserve(new_sizes.size() + size)
38       Цикл — for (size_t i = 0; i < size; i++)
39         Вызывает axes.emplace_back(B_sizes.size() + i)
40         Вызывает new_sizes.emplace_back(Dimension(1))
42       Если (target_version().version() >= 13)
43         Объявляет — Tensor t;
44         Записывает в t.elem_type() значение TensorProto_DataType_INT64
45         Записывает в t.sizes() значение std::vector<int64_t>{static_cast<int64_t>(axes.size())}
46         Объявляет — auto& data = t.int64s();
47         Перебор — for (auto a : axes)
48           Вызывает data.emplace_back(a)
50         Объявляет — Node* constant = graph->create(kConstant);
51         Вызывает constant->insertBefore(node)
52         Вызывает constant->t_(kvalue, t)
53         Вызывает node->addInput(constant->output())
54       Иначе
55         Вызывает n->is_(kaxes, std::forward<const std::vector<int64_t>>(axes))
58       Вызывает n->insertBefore(node)
60       Вызывает n->output()->setSizes(new_sizes)
61       Вызывает node->replaceInput(1, n->output())
64   Вызывает node->removeAttribute(kbroadcast)
66 Если (node->hasAttribute(kaxis))
67   Вызывает node->removeAttribute(kaxis)
69 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
70 Вызывает assert_numpy_multibroadcastable(inputs[0]->sizes(), inputs[1]->sizes())
```

<a id="sym-289602"></a>

## ONNX_NAMESPACE::version_conversion::BroadcastForwardCompatibility::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/broadcast_forward_compatibility.h, строка 73 · function

```
Node * ONNX_NAMESPACE::version_conversion::BroadcastForwardCompatibility::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 73–76

```
74 Вызывает adapt_broadcast_forward_compatibility(graph, node)
75 Возвращает node
```

<a id="sym-289603"></a>

## ONNX_NAMESPACE::version_conversion::Cast_9_8::Cast_9_8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/cast_9_8.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Cast_9_8::Cast_9_8()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("Cast", OpSetID(9), OpSetID(8))
16 Пустое тело функции.
```

<a id="sym-289604"></a>

## ONNX_NAMESPACE::version_conversion::Cast_9_8::adapt_cast_9_8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/cast_9_8.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Cast_9_8::adapt_cast_9_8(std::shared_ptr<Graph>,Node * node) const
```

AST с фрагментами · строки 18–21

```
19 Если (node->inputs()[0]->elemType() == TensorProto_DataType_STRING || node->i(kto) == TensorProto_DataType_STRING)
20   Вызывает ONNX_ASSERT("Casting From/To STRING data type is not supported")
```

<a id="sym-289605"></a>

## ONNX_NAMESPACE::version_conversion::Cast_9_8::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/cast_9_8.h, строка 23 · function

```
Node * ONNX_NAMESPACE::version_conversion::Cast_9_8::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 23–26

```
24 Вызывает adapt_cast_9_8(graph, node)
25 Возвращает node
```

<a id="sym-289606"></a>

## ONNX_NAMESPACE::version_conversion::Clip_10_11::Clip_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/clip_10_11.h, строка 15 · function

```
ONNX_NAMESPACE::version_conversion::Clip_10_11::Clip_10_11()
```

AST · строки 15–15

```
15 Инициализирует — : Adapter("Clip", OpSetID(10), OpSetID(11))
15 Пустое тело функции.
```

<a id="sym-289607"></a>

## ONNX_NAMESPACE::version_conversion::Clip_10_11::adapt_clip_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/clip_10_11.h, строка 17 · function

```
void ONNX_NAMESPACE::version_conversion::Clip_10_11::adapt_clip_10_11(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 17–33

```
18 Объявляет — bool has_min = node->hasAttribute(kmin);
19 Объявляет — bool has_max = node->hasAttribute(kmax);
22 Если (has_min)
23   Вызывает attrToInput(graph, node, node->f(kmin))
24   Вызывает node->removeAttribute(kmin)
26 Если (has_max)
27   Если (!has_min)
28     Вызывает attrToInput(graph, node, std::numeric_limits<float>::lowest())
30   Вызывает attrToInput(graph, node, node->f(kmax))
31   Вызывает node->removeAttribute(kmax)
```

<a id="sym-289608"></a>

## ONNX_NAMESPACE::version_conversion::Clip_10_11::attrToInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/clip_10_11.h, строка 35 · function

```
void ONNX_NAMESPACE::version_conversion::Clip_10_11::attrToInput(std::shared_ptr<Graph> graph,Node * node,float val) const
```

AST · строки 35–44

```
36 Объявляет — Tensor t;
37 Записывает в t.elem_type() значение TensorProto_DataType_FLOAT
38 Объявляет — auto& data = t.floats();
39 Вызывает data.emplace_back(val)
40 Объявляет — Node* constant = graph->create(kConstant);
41 Вызывает constant->insertBefore(node)
42 Вызывает constant->t_(kvalue, t)
43 Вызывает node->addInput(constant->output())
```

<a id="sym-289609"></a>

## ONNX_NAMESPACE::version_conversion::Clip_10_11::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/clip_10_11.h, строка 46 · function

```
Node * ONNX_NAMESPACE::version_conversion::Clip_10_11::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 46–49

```
47 Вызывает adapt_clip_10_11(graph, node)
48 Возвращает node
```

<a id="sym-289610"></a>

## ONNX_NAMESPACE::version_conversion::CompatibleAdapter::CompatibleAdapter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/compatible.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::CompatibleAdapter::CompatibleAdapter(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 16–17

```
17 Инициализирует — : Adapter(op_name, initial, target)
17 Пустое тело функции.
```

<a id="sym-289611"></a>

## ONNX_NAMESPACE::version_conversion::CompatibleAdapter::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/compatible.h, строка 19 · function

```
Node * ONNX_NAMESPACE::version_conversion::CompatibleAdapter::adapt(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 19–21

```
20 Возвращает node
```

<a id="sym-289612"></a>

## ONNX_NAMESPACE::version_conversion::Dropout_11_12::Dropout_11_12

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/dropout_11_12.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::Dropout_11_12::Dropout_11_12()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("Dropout", OpSetID(11), OpSetID(12))
14 Пустое тело функции.
```

<a id="sym-289613"></a>

## ONNX_NAMESPACE::version_conversion::Dropout_11_12::adapt_dropout_11_12

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/dropout_11_12.h, строка 16 · function

```
void ONNX_NAMESPACE::version_conversion::Dropout_11_12::adapt_dropout_11_12(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 16–33

```
17 Объявляет — float ratio;
18 Если (node->hasAttribute(kratio))
19   Записывает в ratio значение node->f(kratio)
20   Вызывает node->removeAttribute(kratio)
21 Иначе
22   Записывает в ratio значение 0.5
25 Объявляет — Tensor t_ratio;
26 Записывает в t_ratio.elem_type() значение TensorProto_DataType_FLOAT
27 Объявляет — auto& data_ratio = t_ratio.floats();
28 Вызывает data_ratio.emplace_back(ratio)
29 Объявляет — Node* constant = graph->create(kConstant);
30 Вызывает constant->insertBefore(node)
31 Вызывает constant->t_(kvalue, t_ratio)
32 Вызывает node->addInput(constant->output())
```

<a id="sym-289614"></a>

## ONNX_NAMESPACE::version_conversion::Dropout_11_12::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/dropout_11_12.h, строка 35 · function

```
Node * ONNX_NAMESPACE::version_conversion::Dropout_11_12::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 35–38

```
36 Вызывает adapt_dropout_11_12(graph, node)
37 Возвращает node
```

<a id="sym-289615"></a>

## ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::ExtendSupportedTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/extend_supported_types.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::ExtendSupportedTypes(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 16–17

```
17 Инициализирует — : Adapter(op_name, initial, target)
17 Пустое тело функции.
```

<a id="sym-289616"></a>

## ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::create_cast_op

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/extend_supported_types.h, строка 19 · function

```
Node * ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::create_cast_op(std::shared_ptr<Graph> graph,ArrayRef<Value * > inputs,const int to_type,const std::vector<Dimension> & output_shape,const std::string & name) const
```

AST · строки 19–31

```
25 Объявляет — Node* node = graph->create(kCast, inputs);
26 Вызывает node->i_(kto, to_type)
27 Вызывает node->output()->setUniqueName(name)
28 Вызывает node->output()->setSizes(output_shape)
29 Вызывает node->output()->setElemType(to_type)
30 Возвращает node
```

<a id="sym-289617"></a>

## ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::adapt_type_extension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/extend_supported_types.h, строка 33 · function

```
void ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::adapt_type_extension(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 33–90

```
34 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
35 Объявляет — const ArrayRef<Value*>& outputs = node->outputs();
36 Объявляет — const std::string original_output_name = node->output()->uniqueName();
38 Объявляет — const int input_type = inputs.size() > 0 ? inputs[0]->elemType() : -1;
39 Объявляет — const int output_type = outputs[0]->elemType();
41 Объявляет — const std::unordered_set<int>& supported_version8_types = { TensorProto_DataType::TensorProto_DataType_FLOAT, TensorProto_DataType::TensorProto_DataType_FLOAT16, TensorProto_DataType::TensorProto_DataType_DOUBLE, };
47 Объявляет — const std::unordered_set<int>& unsupported_version9_types = { TensorProto_DataType::TensorProto_DataType_COMPLEX128, TensorProto_DataType::TensorProto_DataType_COMPLEX64, TensorProto_DataType::TensorProto_DataType_STRING, };
53 Вызывает ONNX_ASSERTM( unsupported_version9_types.find(input_type) == unsupported_version9_types.end(), "Unsupported Input Type")
55 Вызывает ONNX_ASSERTM( unsupported_version9_types.find(output_type) == unsupported_version9_types.end(), "Unsupported Output Type")
58 Объявляет — bool castInput = (node->kind() != kConstant);
59 Объявляет — bool castOutput = (node->kind() != kGreater && node->kind() != kLess);
60 Если (castInput && supported_version8_types.find(input_type) == supported_version8_types.end())
61   Цикл — for (size_t i = 0; i < inputs.size(); i++)
62     Объявляет — Node* pre_cast = create_cast_op( graph, inputs[i], TensorProto_DataType::TensorProto_DataType_FLOAT, inputs[i]->sizes(), "pre_cast_" + ONNX_NAMESPACE::to_string(i));
68     Вызывает pre_cast->insertBefore(node)
69     Вызывает node->replaceInput(i, pre_cast->output())
72 Если (castOutput && supported_version8_types.find(output_type) == supported_version8_types.end())
73   Объявляет — const use_list original_uses(node->output()->uses());
74   Вызывает node->output()->setElemType(TensorProto_DataType::TensorProto_DataType_FLOAT)
75   Вызывает node->output()->setUniqueName(original_output_name + "_intermediate_output")
76   Объявляет — Node* post_cast = create_cast_op(graph, outputs[0], output_type, outputs[0]->sizes(), original_output_name);
78   Вызывает post_cast->insertAfter(node)
80   Перебор — for (Use u : original_uses)
81     Вызывает u.user->replaceInputWith(node->output(), post_cast->output())
84   Цикл — for (size_t i = 0; i < graph->outputs().size(); i++)
85     Если (graph->outputs()[i]->uniqueName() == node->output()->uniqueName())
86       Вызывает graph->return_node()->replaceInput(i, post_cast->output())
```

<a id="sym-289618"></a>

## ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/extend_supported_types.h, строка 92 · function

```
Node * ONNX_NAMESPACE::version_conversion::ExtendSupportedTypes::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 92–95

```
93 Вызывает adapt_type_extension(graph, node)
94 Возвращает node
```

<a id="sym-289619"></a>

## ONNX_NAMESPACE::version_conversion::Gemm_6_7::Gemm_6_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/gemm_6_7.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Gemm_6_7::Gemm_6_7()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("Gemm", OpSetID(6), OpSetID(7))
16 Пустое тело функции.
```

<a id="sym-289620"></a>

## ONNX_NAMESPACE::version_conversion::Gemm_6_7::adapt_gemm_6_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/gemm_6_7.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Gemm_6_7::adapt_gemm_6_7(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 18–43

```
19 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
20 Вызывает assertInputsAvailable(inputs, name().c_str(), 3)
21 Объявляет — const auto& A_shape = inputs[0]->sizes();
22 Объявляет — const auto& B_shape = inputs[1]->sizes();
24 Объявляет — const auto& C_shape = inputs[2]->sizes();
26 Объявляет — std::vector<Dimension> MN;
27 Если (node->hasAttribute(ktransA) && node->i(ktransA) == 1)
28   Вызывает MN.emplace_back(A_shape[1])
29 Иначе
30   Вызывает MN.emplace_back(A_shape[0])
32 Если (node->hasAttribute(ktransB) && node->i(ktransB) == 1)
33   Вызывает MN.emplace_back(B_shape[0])
34 Иначе
35   Вызывает MN.emplace_back(B_shape[1])
37 Вызывает ONNX_ASSERTM( check_numpy_unibroadcastable_and_require_broadcast(MN, C_shape) != -1, "Gemm being converted from 6 to 7 does not have " "broadcastable inputs.")
41 Если (node->hasAttribute(kbroadcast))
42   Вызывает node->removeAttribute(kbroadcast)
```

<a id="sym-289621"></a>

## ONNX_NAMESPACE::version_conversion::Gemm_6_7::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/gemm_6_7.h, строка 45 · function

```
Node * ONNX_NAMESPACE::version_conversion::Gemm_6_7::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 45–48

```
46 Вызывает adapt_gemm_6_7(graph, node)
47 Возвращает node
```

<a id="sym-289622"></a>

## ONNX_NAMESPACE::version_conversion::Gemm_7_6::Gemm_7_6

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/gemm_7_6.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Gemm_7_6::Gemm_7_6()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("Gemm", OpSetID(7), OpSetID(6))
16 Пустое тело функции.
```

<a id="sym-289623"></a>

## ONNX_NAMESPACE::version_conversion::Gemm_7_6::adapt_gemm_7_6

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/gemm_7_6.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Gemm_7_6::adapt_gemm_7_6(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 18–49

```
19 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
20 Вызывает assertInputsAvailable(inputs, name().c_str(), 3)
21 Объявляет — const auto& A_shape = inputs[0]->sizes();
22 Объявляет — const auto& B_shape = inputs[1]->sizes();
24 Объявляет — const auto& C_shape = inputs[2]->sizes();
27 Объявляет — std::vector<Dimension> MN;
28 Если (node->hasAttribute(ktransA) && node->i(ktransA) == 1)
29   Вызывает MN.emplace_back(A_shape[1])
30 Иначе
31   Вызывает MN.emplace_back(A_shape[0])
33 Если (node->hasAttribute(ktransB) && node->i(ktransB) == 1)
34   Вызывает MN.emplace_back(B_shape[0])
35 Иначе
36   Вызывает MN.emplace_back(B_shape[1])
38 Объявляет — int req_broadcast = check_numpy_unibroadcastable_and_require_broadcast(MN, C_shape);
39 Вызывает ONNX_ASSERTM( req_broadcast != -1, "%s being converted from %d to %d does " "not have broadcastable inputs.", name().c_str(), initial_version().version(), target_version().version())
46 Если (req_broadcast == 1)
47   Вызывает node->i_(kbroadcast, 1)
```

<a id="sym-289624"></a>

## ONNX_NAMESPACE::version_conversion::Gemm_7_6::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/gemm_7_6.h, строка 51 · function

```
Node * ONNX_NAMESPACE::version_conversion::Gemm_7_6::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 51–54

```
52 Вызывает adapt_gemm_7_6(graph, node)
53 Возвращает node
```

<a id="sym-289625"></a>

## ONNX_NAMESPACE::version_conversion::MaxPool_8_7::MaxPool_8_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/maxpool_8_7.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::MaxPool_8_7::MaxPool_8_7()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("MaxPool", OpSetID(8), OpSetID(7))
16 Пустое тело функции.
```

<a id="sym-289626"></a>

## ONNX_NAMESPACE::version_conversion::MaxPool_8_7::adapt_maxpool_8_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/maxpool_8_7.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::MaxPool_8_7::adapt_maxpool_8_7(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 18–23

```
19 Объявляет — const ArrayRef<Value*>& outputs = node->outputs();
20 Вызывает ONNX_ASSERTM(outputs.size() != 2, "Opset version 7 of MaxPool cannot include Indices output")
21 Если (node->hasAttribute(kstorage_order))
22   Вызывает node->removeAttribute(kstorage_order)
```

<a id="sym-289627"></a>

## ONNX_NAMESPACE::version_conversion::MaxPool_8_7::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/maxpool_8_7.h, строка 25 · function

```
Node * ONNX_NAMESPACE::version_conversion::MaxPool_8_7::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 25–28

```
26 Вызывает adapt_maxpool_8_7(graph, node)
27 Возвращает node
```

<a id="sym-289628"></a>

## ONNX_NAMESPACE::version_conversion::NoPreviousVersionAdapter::NoPreviousVersionAdapter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/no_previous_version.h, строка 17 · function

```
ONNX_NAMESPACE::version_conversion::NoPreviousVersionAdapter::NoPreviousVersionAdapter(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 17–18

```
18 Инициализирует — : Adapter(op_name, initial, target)
18 Пустое тело функции.
```

<a id="sym-289629"></a>

## ONNX_NAMESPACE::version_conversion::NoPreviousVersionAdapter::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/no_previous_version.h, строка 20 · function

```
Node * ONNX_NAMESPACE::version_conversion::NoPreviousVersionAdapter::adapt(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 20–23

```
21 Вызывает ONNX_ASSERTM(false, "No Previous Version of %s exists", name().c_str())
22 Возвращает node
```

<a id="sym-289630"></a>

## ONNX_NAMESPACE::version_conversion::Pad_10_11::Pad_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/pad_10_11.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::Pad_10_11::Pad_10_11()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("Pad", OpSetID(10), OpSetID(11))
14 Пустое тело функции.
```

<a id="sym-289631"></a>

## ONNX_NAMESPACE::version_conversion::Pad_10_11::adapt_pad_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/pad_10_11.h, строка 16 · function

```
void ONNX_NAMESPACE::version_conversion::Pad_10_11::adapt_pad_10_11(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 16–40

```
18 Объявляет — Tensor t_pads;
19 Записывает в t_pads.elem_type() значение TensorProto_DataType_INT64
20 Объявляет — auto& data_pads = t_pads.int64s();
21 Перебор — for (int64_t shape : node->is(kpads))
22   Вызывает data_pads.emplace_back(shape)
24 Записывает в t_pads.sizes() значение std::vector<int64_t>{(int64_t)data_pads.size()}
25 Объявляет — Value* v_pads = graph->addInitializerAndCreateValue(t_pads);
26 Вызывает node->addInput(v_pads)
27 Вызывает node->removeAttribute(kpads)
29 Если (!node->hasAttribute(kmode) || node->s(kmode) == "constant")
30   Объявляет — Tensor t_value;
31   Записывает в t_value.elem_type() значение TensorProto_DataType_FLOAT
32   Объявляет — auto& data_value = t_value.floats();
33   Вызывает data_value.emplace_back(node->f(kvalue))
34   Объявляет — Node* constant = graph->create(kConstant);
35   Вызывает constant->insertBefore(node)
36   Вызывает constant->t_(kvalue, t_value)
37   Вызывает node->addInput(constant->output())
38   Вызывает node->removeAttribute(kvalue)
```

<a id="sym-289632"></a>

## ONNX_NAMESPACE::version_conversion::Pad_10_11::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/pad_10_11.h, строка 42 · function

```
Node * ONNX_NAMESPACE::version_conversion::Pad_10_11::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 42–45

```
43 Вызывает adapt_pad_10_11(graph, node)
44 Возвращает node
```

<a id="sym-289633"></a>

## ONNX_NAMESPACE::version_conversion::RemoveConsumedInputs::RemoveConsumedInputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/remove_consumed_inputs.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::RemoveConsumedInputs::RemoveConsumedInputs(const std::string & op_name,const OpSetID & initial,const OpSetID & target)
```

AST · строки 16–17

```
17 Инициализирует — : Adapter(op_name, initial, target)
17 Пустое тело функции.
```

<a id="sym-289634"></a>

## ONNX_NAMESPACE::version_conversion::RemoveConsumedInputs::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/remove_consumed_inputs.h, строка 19 · function

```
Node * ONNX_NAMESPACE::version_conversion::RemoveConsumedInputs::adapt(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 19–23

```
20 Если (node->hasAttribute(kconsumed_inputs))
21   Вызывает node->removeAttribute(kconsumed_inputs)
22 Возвращает node
```

<a id="sym-289635"></a>

## ONNX_NAMESPACE::version_conversion::Reshape_4_5::Reshape_4_5

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/reshape_4_5.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Reshape_4_5::Reshape_4_5()
```

AST · строки 16–16

```
16 Инициализирует — : RemoveConsumedInputs("Reshape", OpSetID(4), OpSetID(5))
16 Пустое тело функции.
```

<a id="sym-289636"></a>

## ONNX_NAMESPACE::version_conversion::Reshape_4_5::adapt_reshape_4_5

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/reshape_4_5.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Reshape_4_5::adapt_reshape_4_5(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 18–35

```
21 Объявляет — Tensor t;
22 Записывает в t.elem_type() значение TensorProto_DataType_INT64
23 Объявляет — auto& data = t.int64s();
25 Перебор — for (int64_t shape : node->is(kshape))
26   Вызывает data.emplace_back(shape)
29 Объявляет — Node* constant = graph->create(kConstant);
30 Вызывает constant->insertBefore(node)
31 Вызывает constant->t_(kvalue, t)
32 Вызывает node->addInput(constant->output())
34 Вызывает node->removeAttribute(kshape)
```

<a id="sym-289637"></a>

## ONNX_NAMESPACE::version_conversion::Reshape_4_5::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/reshape_4_5.h, строка 37 · function

```
Node * ONNX_NAMESPACE::version_conversion::Reshape_4_5::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 37–41

```
38 Вызывает RemoveConsumedInputs::adapt(graph, node)
39 Вызывает adapt_reshape_4_5(graph, node)
40 Возвращает node
```

<a id="sym-289638"></a>

## ONNX_NAMESPACE::version_conversion::Reshape_5_4::Reshape_5_4

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/reshape_5_4.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Reshape_5_4::Reshape_5_4()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("Reshape", OpSetID(5), OpSetID(4))
16 Пустое тело функции.
```

<a id="sym-289639"></a>

## ONNX_NAMESPACE::version_conversion::Reshape_5_4::adapt_reshape_5_4

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/reshape_5_4.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Reshape_5_4::adapt_reshape_5_4(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 18–58

```
20 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
23 Объявляет — Value* const_val = inputs[1];
24 Объявляет — Node* node_ptr = const_val->node();
25 Если (node_ptr->kind() == kConstant)
27   Объявляет — const std::vector<int64_t>& int64s = node_ptr->t(kvalue).int64s();
28   Если (int64s.empty())
30     Объявляет — std::string raw_data = node_ptr->t(kvalue).raw();
31     Вызывает ONNX_ASSERTM( raw_data.size() != 0 && raw_data.size() % 8 == 0, "Raw Data must be non-empty and size must be a multiple of 8")
34     Объявляет — int64_t* raw = (int64_t*)const_cast<char*>(raw_data.c_str());
35     Вызывает node->is_(kshape, std::vector<int64_t>(raw, raw + node_ptr->t(kvalue).size_from_dim(0)))
36   Иначе
37     Вызывает node->is_(kshape, std::forward<const std::vector<int64_t>>(int64s))
40   Вызывает node->removeInput(1)
41   Если (const_val->uses().size() < 1)
42     Вызывает node_ptr->destroy()
44 Иначе
46   Перебор — for (const auto& initializer : graph->initializers())
47     Если (initializer.name() == inputs[1]->uniqueName())
48       Вызывает node->is_(kshape, std::forward<const std::vector<int64_t>>(initializer.int64s()))
49       Вызывает node->removeInput(1)
51       Если (const_val->uses().size() < 1)
52         Вызывает graph->eraseInitializerAndInput(const_val)
53       Выходит из ближайшего цикла или switch — break;
57 Вызывает ONNX_ASSERTM(node->hasAttribute(kshape), "No initializer or constant input to Reshape node found")
```

<a id="sym-289640"></a>

## ONNX_NAMESPACE::version_conversion::Reshape_5_4::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/reshape_5_4.h, строка 60 · function

```
Node * ONNX_NAMESPACE::version_conversion::Reshape_5_4::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 60–63

```
61 Вызывает adapt_reshape_5_4(graph, node)
62 Возвращает node
```

<a id="sym-289641"></a>

## ONNX_NAMESPACE::version_conversion::Resize_10_11::Resize_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/resize_10_11.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::Resize_10_11::Resize_10_11()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("Resize", OpSetID(10), OpSetID(11))
14 Пустое тело функции.
```

<a id="sym-289642"></a>

## ONNX_NAMESPACE::version_conversion::Resize_10_11::adapt_resize_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/resize_10_11.h, строка 16 · function

```
void ONNX_NAMESPACE::version_conversion::Resize_10_11::adapt_resize_10_11(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 16–36

```
17 Объявляет — int input_rank = node->inputs()[0]->sizes().size();
19 Объявляет — Value* scales_input = node->inputs()[1];
20 Вызывает node->addInput(scales_input)
22 Объявляет — Tensor t;
23 Записывает в t.sizes() значение std::vector<int64_t>{2 * input_rank}
24 Записывает в t.elem_type() значение TensorProto_DataType_FLOAT
25 Объявляет — auto& data = t.floats();
27 Цикл — for (int i = 0; i < input_rank; i++)
28   Вызывает data.emplace_back(0)
29 Цикл — for (int i = 0; i < input_rank; i++)
30   Вызывает data.emplace_back(1)
32 Объявляет — Node* constant = graph->create(kConstant);
33 Вызывает constant->insertBefore(node)
34 Вызывает constant->t_(kvalue, t)
35 Вызывает node->replaceInput(1, constant->output())
```

<a id="sym-289643"></a>

## ONNX_NAMESPACE::version_conversion::Resize_10_11::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/resize_10_11.h, строка 38 · function

```
Node * ONNX_NAMESPACE::version_conversion::Resize_10_11::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 38–41

```
39 Вызывает adapt_resize_10_11(graph, node)
40 Возвращает node
```

<a id="sym-289644"></a>

## ONNX_NAMESPACE::version_conversion::Scan_8_9::Scan_8_9

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scan_8_9.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::Scan_8_9::Scan_8_9()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("Scan", OpSetID(8), OpSetID(9))
14 Пустое тело функции.
```

<a id="sym-289645"></a>

## ONNX_NAMESPACE::version_conversion::Scan_8_9::adapt_scan_8_9

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scan_8_9.h, строка 16 · function

```
void ONNX_NAMESPACE::version_conversion::Scan_8_9::adapt_scan_8_9(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 16–51

```
17 Объявляет — const std::vector<Value*> inputs(node->inputs().vec());
18 Объявляет — const std::vector<Value*> outputs(node->outputs().vec());
22 Объявляет — Symbol dirs = Symbol("directions");
23 Если (node->hasAttribute(dirs))
24   Объявляет — const std::vector<int64_t> directions(node->is(dirs));
25   Вызывает node->removeAttribute(dirs)
26   Вызывает node->is_(Symbol("scan_input_directions"), std::move(directions))
31 Вызывает node->removeAllInputs()
33 Если (inputs[0]->uniqueName() != "")
34   Вызывает ONNX_ASSERT("Unsupported conversion to opset 9")
37 Перебор — for (Value* input : inputs)
38   Если (!input->sizes().empty())
39     Объявляет — std::vector<Dimension> new_sizes(input->sizes().begin() + 1, input->sizes().end());
40     Вызывает input->setSizes(new_sizes)
41     Вызывает node->addInput(input)
45 Перебор — for (Value* output : outputs)
46   Если (!output->sizes().empty())
47     Объявляет — std::vector<Dimension> new_sizes(output->sizes().begin() + 1, output->sizes().end());
48     Вызывает output->setSizes(new_sizes)
```

<a id="sym-289646"></a>

## ONNX_NAMESPACE::version_conversion::Scan_8_9::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scan_8_9.h, строка 53 · function

```
Node * ONNX_NAMESPACE::version_conversion::Scan_8_9::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 53–56

```
54 Вызывает adapt_scan_8_9(graph, node)
55 Возвращает node
```

<a id="sym-289647"></a>

## ONNX_NAMESPACE::version_conversion::Scan_9_8::Scan_9_8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scan_9_8.h, строка 15 · function

```
ONNX_NAMESPACE::version_conversion::Scan_9_8::Scan_9_8()
```

AST · строки 15–15

```
15 Инициализирует — : Adapter("Scan", OpSetID(9), OpSetID(8))
15 Пустое тело функции.
```

<a id="sym-289648"></a>

## ONNX_NAMESPACE::version_conversion::Scan_9_8::adapt_scan_9_8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scan_9_8.h, строка 17 · function

```
void ONNX_NAMESPACE::version_conversion::Scan_9_8::adapt_scan_9_8(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 17–78

```
18 Объявляет — const std::vector<Value*> inputs(node->inputs().vec());
19 Объявляет — const std::vector<Value*> outputs(node->outputs().vec());
23 Объявляет — Symbol input_dirs = Symbol("scan_input_directions");
24 Если (node->hasAttribute(input_dirs))
25   Объявляет — const std::vector<int64_t> scan_input_directions(node->is(input_dirs));
26   Вызывает node->removeAttribute(input_dirs)
27   Вызывает node->is_(Symbol("directions"), std::move(scan_input_directions))
30 Объявляет — Symbol output_dirs = Symbol("scan_output_directions");
31 Если (node->hasAttribute(output_dirs))
32   Объявляет — const std::vector<int64_t> scan_output_directions(node->is(output_dirs));
33   Перебор — for (int64_t x : scan_output_directions)
34     Вызывает ONNX_ASSERTM(x == 0, "Unsupported output direction for Version 8")
36   Вызывает node->removeAttribute(output_dirs)
39 Объявляет — Symbol input_axes = Symbol("scan_input_axes");
40 Если (node->hasAttribute(input_axes))
41   Объявляет — const std::vector<int64_t> scan_input_axes(node->is(input_axes));
42   Перебор — for (int64_t x : scan_input_axes)
43     Вызывает ONNX_ASSERTM(x == 0, "Unsupported input axes for Version 8")
45   Вызывает node->removeAttribute(input_axes)
48 Объявляет — Symbol output_axes = Symbol("scan_output_axes");
49 Если (node->hasAttribute(output_axes))
50   Объявляет — const std::vector<int64_t> scan_output_axes(node->is(output_axes));
51   Перебор — for (int64_t x : scan_output_axes)
52     Вызывает ONNX_ASSERTM(x == 0, "Unsupported output axes for Version 8")
54   Вызывает node->removeAttribute(output_axes)
59 Вызывает node->removeAllInputs()
61 Объявляет — Value* v = new Value(node, 0);
62 Вызывает v->setUniqueName("")
63 Вызывает v->setElemType(TensorProto_DataType::TensorProto_DataType_INT32)
64 Вызывает node->addInput(v)
66 Перебор — for (Value* input : inputs)
67   Объявляет — std::vector<Dimension> new_sizes{Dimension(1)};
68   Вызывает new_sizes.insert(new_sizes.end(), input->sizes().begin(), input->sizes().end())
69   Вызывает input->setSizes(new_sizes)
70   Вызывает node->addInput(input)
73 Перебор — for (Value* output : outputs)
74   Объявляет — std::vector<Dimension> new_sizes{Dimension(1)};
75   Вызывает new_sizes.insert(new_sizes.end(), output->sizes().begin(), output->sizes().end())
76   Вызывает output->setSizes(new_sizes)
```

<a id="sym-289649"></a>

## ONNX_NAMESPACE::version_conversion::Scan_9_8::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scan_9_8.h, строка 80 · function

```
Node * ONNX_NAMESPACE::version_conversion::Scan_9_8::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 80–83

```
81 Вызывает adapt_scan_9_8(graph, node)
82 Возвращает node
```

<a id="sym-289650"></a>

## ONNX_NAMESPACE::version_conversion::Scatter_10_11::Scatter_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scatter_10_11.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::Scatter_10_11::Scatter_10_11()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("Scatter", OpSetID(10), OpSetID(11))
14 Пустое тело функции.
```

<a id="sym-289651"></a>

## ONNX_NAMESPACE::version_conversion::Scatter_10_11::adapt_scatter_10_11

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scatter_10_11.h, строка 16 · function

```
Node * ONNX_NAMESPACE::version_conversion::Scatter_10_11::adapt_scatter_10_11(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 16–31

```
17 Объявляет — int axis = node->hasAttribute(kaxis) ? node->i(kaxis) : 0;
20 Объявляет — Node* scatter_elements = graph->create(kScatterElements);
21 Вызывает scatter_elements->i_(kaxis, axis)
22 Вызывает scatter_elements->addInput(node->inputs()[0])
23 Вызывает scatter_elements->addInput(node->inputs()[1])
24 Вызывает scatter_elements->addInput(node->inputs()[2])
25 Вызывает node->replaceAllUsesWith(scatter_elements)
27 Вызывает scatter_elements->insertBefore(node)
28 Вызывает node->destroy()
30 Возвращает scatter_elements
```

<a id="sym-289652"></a>

## ONNX_NAMESPACE::version_conversion::Scatter_10_11::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/scatter_10_11.h, строка 33 · function

```
Node * ONNX_NAMESPACE::version_conversion::Scatter_10_11::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

Возвращает результат adapt_scatter_10_11 с аргументами graph, node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает adapt_scatter_10_11(graph, node)
```

<a id="sym-289653"></a>

## ONNX_NAMESPACE::version_conversion::Slice_9_10::Slice_9_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/slice_9_10.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::Slice_9_10::Slice_9_10()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("Slice", OpSetID(9), OpSetID(10))
14 Пустое тело функции.
```

<a id="sym-289654"></a>

## ONNX_NAMESPACE::version_conversion::Slice_9_10::attrToInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/slice_9_10.h, строка 16 · function

```
void ONNX_NAMESPACE::version_conversion::Slice_9_10::attrToInput(std::shared_ptr<Graph> graph,Node * node,const std::vector<int64_t> & attr) const
```

AST · строки 16–28

```
17 Объявляет — Tensor t;
18 Записывает в t.elem_type() значение TensorProto_DataType_INT64
19 Записывает в t.sizes() значение std::vector<int64_t>{static_cast<int64_t>(attr.size())}
20 Объявляет — auto& data = t.int64s();
21 Перебор — for (auto a : attr)
22   Вызывает data.emplace_back(a)
24 Объявляет — Node* constant = graph->create(kConstant);
25 Вызывает constant->insertBefore(node)
26 Вызывает constant->t_(kvalue, t)
27 Вызывает node->addInput(constant->output())
```

<a id="sym-289655"></a>

## ONNX_NAMESPACE::version_conversion::Slice_9_10::adapt_slice_9_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/slice_9_10.h, строка 30 · function

```
void ONNX_NAMESPACE::version_conversion::Slice_9_10::adapt_slice_9_10(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 30–40

```
31 Вызывает attrToInput(graph, node, node->is(kstarts))
32 Вызывает node->removeAttribute(kstarts)
33 Вызывает attrToInput(graph, node, node->is(kends))
34 Вызывает node->removeAttribute(kends)
36 Если (node->hasAttribute(kaxes))
37   Вызывает attrToInput(graph, node, node->is(kaxes))
38   Вызывает node->removeAttribute(kaxes)
```

<a id="sym-289656"></a>

## ONNX_NAMESPACE::version_conversion::Slice_9_10::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/slice_9_10.h, строка 42 · function

```
Node * ONNX_NAMESPACE::version_conversion::Slice_9_10::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 42–45

```
43 Вызывает adapt_slice_9_10(graph, node)
44 Возвращает node
```

<a id="sym-289657"></a>

## ONNX_NAMESPACE::version_conversion::Softmax_12_13::Softmax_12_13

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/softmax_12_13.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Softmax_12_13::Softmax_12_13(const std::string & op_name)
```

AST · строки 16–16

```
16 Инициализирует — : Adapter(op_name, OpSetID(12), OpSetID(13))
16 Пустое тело функции.
```

<a id="sym-289658"></a>

## ONNX_NAMESPACE::version_conversion::Softmax_12_13::adapt_softmax_12_13

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/softmax_12_13.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Softmax_12_13::adapt_softmax_12_13(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 18–83

```
19 Объявляет — int old_axis = node->hasAttribute(kaxis) ? node->i(kaxis) : 1;
20 Объявляет — int input_rank = node->inputs()[0]->sizes().size();
22 Если (old_axis < 0)
23   Записывает в old_axis значение input_rank + old_axis
25 Если (old_axis == input_rank - 1)
26   Вызывает node->i_(kaxis, -1)
27 Иначе
29   Объявляет — Node* flatten = graph->create(kFlatten);
30   Вызывает flatten->addInput(node->inputs()[0])
31   Вызывает flatten->insertBefore(node)
32   Вызывает flatten->i_(kaxis, old_axis)
33   Вызывает node->replaceInput(0, flatten->output())
35   Если (old_axis == 0)
36     Вызывает node->i_(kaxis, 1)
37   Иначе
38     Вызывает node->i_(kaxis, -1)
42   Объявляет — const std::string original_output_name = node->output()->uniqueName();
43   Объявляет — const use_list original_uses(node->output()->uses());
44   Вызывает node->output()->setUniqueName(original_output_name + "_intermediate")
45   Объявляет — Node* reshape = graph->create(kReshape);
46   Вызывает reshape->addInput(node->outputs()[0])
47   Вызывает reshape->output()->setUniqueName(original_output_name)
48   Вызывает reshape->insertAfter(node)
51   Объявляет — const std::vector<Dimension>& target_shape = flatten->inputs()[0]->sizes();
53   Вызывает ONNX_ASSERTM( target_shape.size() != 0, "Version conversion for Softmax failed because " "input shape is unknown.")
58   Объявляет — Tensor t;
59   Записывает в t.elem_type() значение TensorProto_DataType_INT64
60   Записывает в t.sizes() значение std::vector<int64_t>{static_cast<int64_t>(target_shape.size())}
61   Объявляет — auto& data = t.int64s();
62   Перебор — for (Dimension dim : target_shape)
63     Вызывает data.emplace_back(dim.dim)
65   Объявляет — Node* constant = graph->create(kConstant);
66   Вызывает constant->insertBefore(node)
67   Вызывает constant->t_(kvalue, t)
68   Вызывает reshape->addInput(constant->output())
71   Вызывает node->output()->wipeSizes()
72   Вызывает reshape->output()->setSizes(target_shape)
73   Вызывает reshape->output()->setElemType(node->output()->elemType())
74   Перебор — for (Use u : original_uses)
75     Вызывает u.user->replaceInputWith(node->output(), reshape->output())
77   Цикл — for (size_t i = 0; i < graph->outputs().size(); i++)
78     Если (graph->outputs()[i]->uniqueName() == node->output()->uniqueName())
79       Вызывает graph->return_node()->replaceInput(i, reshape->output())
```

<a id="sym-289659"></a>

## ONNX_NAMESPACE::version_conversion::Softmax_12_13::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/softmax_12_13.h, строка 85 · function

```
Node * ONNX_NAMESPACE::version_conversion::Softmax_12_13::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 85–88

```
86 Вызывает adapt_softmax_12_13(graph, node)
87 Возвращает node
```

<a id="sym-289660"></a>

## ONNX_NAMESPACE::version_conversion::Split_12_13::Split_12_13

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_12_13.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Split_12_13::Split_12_13()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("Split", OpSetID(12), OpSetID(13))
16 Пустое тело функции.
```

<a id="sym-289661"></a>

## ONNX_NAMESPACE::version_conversion::Split_12_13::attrToInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_12_13.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Split_12_13::attrToInput(std::shared_ptr<Graph> graph,Node * node,std::vector<int64_t> axes) const
```

AST · строки 18–30

```
19 Объявляет — Tensor t;
20 Записывает в t.elem_type() значение TensorProto_DataType_INT64
21 Записывает в t.sizes() значение std::vector<int64_t>{static_cast<int64_t>(axes.size())}
22 Объявляет — auto& data = t.int64s();
23 Перебор — for (auto a : axes)
24   Вызывает data.emplace_back(a)
26 Объявляет — Node* constant = graph->create(kConstant);
27 Вызывает constant->insertBefore(node)
28 Вызывает constant->t_(kvalue, t)
29 Вызывает node->addInput(constant->output())
```

<a id="sym-289662"></a>

## ONNX_NAMESPACE::version_conversion::Split_12_13::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_12_13.h, строка 32 · function

```
Node * ONNX_NAMESPACE::version_conversion::Split_12_13::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 32–38

```
33 Если (node->hasAttribute(ksplit))
34   Вызывает attrToInput(graph, node, node->is(ksplit))
35   Вызывает node->removeAttribute(ksplit)
37 Возвращает node
```

<a id="sym-289663"></a>

## ONNX_NAMESPACE::version_conversion::Split_13_12::Split_13_12

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_13_12.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Split_13_12::Split_13_12()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("Split", OpSetID(13), OpSetID(12))
16 Пустое тело функции.
```

<a id="sym-289664"></a>

## ONNX_NAMESPACE::version_conversion::Split_13_12::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_13_12.h, строка 18 · function

```
Node * ONNX_NAMESPACE::version_conversion::Split_13_12::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 18–59

```
20 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
23 Объявляет — Value* const_val = inputs[1];
24 Объявляет — Node* node_ptr = const_val->node();
25 Если (node_ptr->kind() == kConstant)
27   Объявляет — const std::vector<int64_t>& int64s = node_ptr->t(kvalue).int64s();
28   Если (int64s.empty())
30     Объявляет — std::string raw_data = node_ptr->t(kvalue).raw();
31     Вызывает ONNX_ASSERTM( raw_data.size() != 0 && raw_data.size() % 8 == 0, "Raw Data must be non-empty and size must be a multiple of 8")
34     Объявляет — int64_t* raw = (int64_t*)const_cast<char*>(raw_data.c_str());
35     Вызывает node->is_(ksplit, std::vector<int64_t>(raw, raw + node_ptr->t(kvalue).size_from_dim(0)))
36   Иначе
37     Вызывает node->is_(ksplit, std::forward<const std::vector<int64_t>>(int64s))
40   Вызывает node->removeInput(1)
41   Если (const_val->uses().size() < 1)
42     Вызывает node_ptr->destroy()
44 Иначе
46   Перебор — for (const auto& initializer : graph->initializers())
47     Если (initializer.name() == inputs[1]->uniqueName())
48       Вызывает node->is_(ksplit, std::forward<const std::vector<int64_t>>(initializer.int64s()))
49       Вызывает node->removeInput(1)
51       Если (const_val->uses().size() < 1)
52         Вызывает graph->eraseInitializerAndInput(const_val)
53       Выходит из ближайшего цикла или switch — break;
57 Вызывает ONNX_ASSERTM(node->hasAttribute(ksplit), "No initializer or constant input to node found")
58 Возвращает node
```

<a id="sym-289665"></a>

## ONNX_NAMESPACE::version_conversion::Split_17_18::Split_17_18

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_17_18.h, строка 17 · function

```
ONNX_NAMESPACE::version_conversion::Split_17_18::Split_17_18()
```

AST · строки 17–17

```
17 Инициализирует — : Adapter("Split", OpSetID(17), OpSetID(18))
17 Пустое тело функции.
```

<a id="sym-289666"></a>

## ONNX_NAMESPACE::version_conversion::Split_17_18::adapt_split_17_18

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_17_18.h, строка 19 · function

```
void ONNX_NAMESPACE::version_conversion::Split_17_18::adapt_split_17_18(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 19–22

```
20 Объявляет — const auto num_outputs = node->outputs().size();
21 Вызывает SetAttribute(knum_outputs, num_outputs)
```

<a id="sym-289667"></a>

## ONNX_NAMESPACE::version_conversion::Split_17_18::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/split_17_18.h, строка 24 · function

```
Node * ONNX_NAMESPACE::version_conversion::Split_17_18::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 24–30

```
26 Если (!node->hasAttribute(knum_outputs) && node->inputs().size() != 2)
27   Вызывает adapt_split_17_18(graph, node)
29 Возвращает node
```

<a id="sym-289668"></a>

## ONNX_NAMESPACE::version_conversion::Sum_8_7::Sum_8_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/sum_8_7.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::Sum_8_7::Sum_8_7()
```

AST · строки 16–16

```
16 Инициализирует — : Adapter("Sum", OpSetID(8), OpSetID(7))
16 Пустое тело функции.
```

<a id="sym-289669"></a>

## ONNX_NAMESPACE::version_conversion::Sum_8_7::adapt_sum_8_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/sum_8_7.h, строка 18 · function

```
void ONNX_NAMESPACE::version_conversion::Sum_8_7::adapt_sum_8_7(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 18–27

```
20 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
22 Цикл — for (int i = 1; i < (int)inputs.size(); i++)
23   Объявляет — std::vector<Dimension> A_sizes = inputs[i - 1]->sizes();
24   Объявляет — std::vector<Dimension> B_sizes = inputs[i]->sizes();
25   Вызывает assert_numpy_multibroadcastable(A_sizes, B_sizes)
```

<a id="sym-289670"></a>

## ONNX_NAMESPACE::version_conversion::Sum_8_7::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/sum_8_7.h, строка 29 · function

```
Node * ONNX_NAMESPACE::version_conversion::Sum_8_7::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 29–32

```
30 Вызывает adapt_sum_8_7(graph, node)
31 Возвращает node
```

<a id="sym-289671"></a>

## ONNX_NAMESPACE::version_conversion::TopK_9_10::TopK_9_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/topk_9_10.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::TopK_9_10::TopK_9_10()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("TopK", OpSetID(9), OpSetID(10))
14 Пустое тело функции.
```

<a id="sym-289672"></a>

## ONNX_NAMESPACE::version_conversion::TopK_9_10::adapt_topk_9_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/topk_9_10.h, строка 16 · function

```
void ONNX_NAMESPACE::version_conversion::TopK_9_10::adapt_topk_9_10(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 16–29

```
17 Объявляет — Tensor t;
18 Записывает в t.elem_type() значение TensorProto_DataType_INT64
19 Записывает в t.sizes() значение std::vector<int64_t>{1}
20 Объявляет — auto& data = t.int64s();
21 Вызывает data.emplace_back(node->i(kk))
23 Объявляет — Node* constant = graph->create(kConstant);
24 Вызывает constant->insertBefore(node)
25 Вызывает constant->t_(kvalue, t)
26 Вызывает node->addInput(constant->output())
28 Вызывает node->removeAttribute(kk)
```

<a id="sym-289673"></a>

## ONNX_NAMESPACE::version_conversion::TopK_9_10::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/topk_9_10.h, строка 31 · function

```
Node * ONNX_NAMESPACE::version_conversion::TopK_9_10::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 31–34

```
32 Вызывает adapt_topk_9_10(graph, node)
33 Возвращает node
```

<a id="sym-289674"></a>

## ONNX_NAMESPACE::version_conversion::RemoveAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/transformers.h, строка 18 · function

```
NodeTransformerFunction ONNX_NAMESPACE::version_conversion::RemoveAttribute(Symbol attr)
```

AST с фрагментами · строки 18–25

```
19 Возвращает NODE_TRANSFORMER(node)
20 Если (node->hasAttribute(attr))
21   Вызывает node->removeAttribute(attr)
23 Возвращает node
24 Операция — ;
```

<a id="sym-289675"></a>

## ONNX_NAMESPACE::version_conversion::RemoveAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/transformers.h, строка 27 · function

```
NodeTransformerFunction ONNX_NAMESPACE::version_conversion::RemoveAttribute(Symbol attr,int64_t value)
```

AST с фрагментами · строки 27–35

```
28 Возвращает NODE_TRANSFORMER(node)
29 Если (node->hasAttribute(attr))
30   Вызывает ONNX_ASSERTM(node->i(attr) == value, "Attribute %s must have value %" PRId64, attr.toString(), value)
31   Вызывает node->removeAttribute(attr)
33 Возвращает node
34 Операция — ;
```

<a id="sym-289676"></a>

## ONNX_NAMESPACE::version_conversion::RemoveAttributeNotEq

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/transformers.h, строка 37 · function

```
NodeTransformerFunction ONNX_NAMESPACE::version_conversion::RemoveAttributeNotEq(Symbol attr,int64_t value)
```

AST с фрагментами · строки 37–45

```
38 Возвращает NODE_TRANSFORMER(node)
39 Если (node->hasAttribute(attr))
40   Вызывает ONNX_ASSERTM(node->i(attr) != value, "Attribute %s must not have value %" PRId64, attr.toString(), value)
41   Вызывает node->removeAttribute(attr)
43 Возвращает node
44 Операция — ;
```

<a id="sym-289677"></a>

## ONNX_NAMESPACE::version_conversion::SetAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/transformers.h, строка 47 · function

```
NodeTransformerFunction ONNX_NAMESPACE::version_conversion::SetAttribute(Symbol attr,int64_t value)
```

AST с фрагментами · строки 47–52

```
48 Возвращает NODE_TRANSFORMER(node)
49 Вызывает node->i_(attr, value)
50 Возвращает node
51 Операция — ;
```

<a id="sym-289678"></a>

## ONNX_NAMESPACE::version_conversion::SetAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/transformers.h, строка 54 · function

```
NodeTransformerFunction ONNX_NAMESPACE::version_conversion::SetAttribute(Symbol attr,const std::string & value)
```

AST с фрагментами · строки 54–59

```
55 Возвращает NODE_TRANSFORMER(node)
56 Вызывает node->s_(attr, value)
57 Возвращает node
58 Операция — ;
```

<a id="sym-289679"></a>

## ONNX_NAMESPACE::version_conversion::SetAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/transformers.h, строка 61 · function

```
NodeTransformerFunction ONNX_NAMESPACE::version_conversion::SetAttribute(Symbol attr,std::vector<int64_t> value)
```

AST с фрагментами · строки 61–67

```
62 Возвращает NODE_TRANSFORMER(node)
63 Объявляет — std::vector<int64_t> local(value);
64 Вызывает node->is_(attr, std::move(local))
65 Возвращает node
66 Операция — ;
```

<a id="sym-289680"></a>

## ONNX_NAMESPACE::version_conversion::SetAttributeIfAbsent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/transformers.h, строка 69 · function

```
NodeTransformerFunction ONNX_NAMESPACE::version_conversion::SetAttributeIfAbsent(Symbol attr,int64_t value)
```

AST с фрагментами · строки 69–76

```
70 Возвращает NODE_TRANSFORMER(node)
71 Если (!node->hasAttribute(attr))
72   Вызывает node->i_(attr, value)
74 Возвращает node
75 Операция — ;
```

<a id="sym-289681"></a>

## ONNX_NAMESPACE::version_conversion::TypeRestriction::TypeRestriction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/type_restriction.h, строка 16 · function

```
ONNX_NAMESPACE::version_conversion::TypeRestriction::TypeRestriction(const std::string & op_name,const OpSetID & initial,const OpSetID & target,const std::vector<TensorProto_DataType> & unallowed_types)
```

AST · строки 16–21

```
21 Инициализирует — : Adapter(op_name, initial, target), unallowed_types_(unallowed_types)
21 Пустое тело функции.
```

<a id="sym-289682"></a>

## ONNX_NAMESPACE::version_conversion::TypeRestriction::adapt_type_restriction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/type_restriction.h, строка 23 · function

```
void ONNX_NAMESPACE::version_conversion::TypeRestriction::adapt_type_restriction(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 23–32

```
26 Перебор — for (Value* input : node->inputs())
27   Вызывает isUnallowed(input)
29 Перебор — for (Value* output : node->outputs())
30   Вызывает isUnallowed(output)
```

<a id="sym-289683"></a>

## ONNX_NAMESPACE::version_conversion::TypeRestriction::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/type_restriction.h, строка 34 · function

```
Node * ONNX_NAMESPACE::version_conversion::TypeRestriction::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 34–37

```
35 Вызывает adapt_type_restriction(graph, node)
36 Возвращает node
```

<a id="sym-289684"></a>

## ONNX_NAMESPACE::version_conversion::TypeRestriction::isUnallowed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/type_restriction.h, строка 42 · function

```
void ONNX_NAMESPACE::version_conversion::TypeRestriction::isUnallowed(Value * val) const
```

AST · строки 42–49

```
43 Вызывает ONNX_ASSERTM( std::find(std::begin(unallowed_types_), std::end(unallowed_types_), val->elemType()) == std::end(unallowed_types_), "DataType of Input or Output" " of Add is of an unallowed type for Opset Version %d.", target_version().version())
```

<a id="sym-289685"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_6_7::Upsample_6_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_6_7.h, строка 15 · function

```
ONNX_NAMESPACE::version_conversion::Upsample_6_7::Upsample_6_7()
```

AST · строки 15–15

```
15 Инициализирует — : Adapter("Upsample", OpSetID(6), OpSetID(7))
15 Пустое тело функции.
```

<a id="sym-289686"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_6_7::adapt_upsample_6_7

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_6_7.h, строка 17 · function

```
void ONNX_NAMESPACE::version_conversion::Upsample_6_7::adapt_upsample_6_7(std::shared_ptr<Graph>,Node * node) const
```

AST · строки 17–34

```
18 Объявляет — Symbol width_scale_symbol = Symbol("width_scale");
19 Объявляет — Symbol height_scale_symbol = Symbol("height_scale");
20 Вызывает ONNX_ASSERTM( node->hasAttribute(width_scale_symbol) && node->hasAttribute(height_scale_symbol), "Upsample in opset 1 needs to have width_scale and height_scale attributes")
24 Объявляет — auto width_scale = node->f(width_scale_symbol);
25 Объявляет — auto height_scale = node->f(height_scale_symbol);
27 Объявляет — auto input_shape = node->inputs()[0]->sizes();
28 Вызывает ONNX_ASSERTM(input_shape.size() == 4, "Upsample in opset 1 supports only 4D input tensor")
29 Объявляет — std::vector<double> scales = {1.0, 1.0, height_scale, width_scale};
31 Вызывает node->fs_(kscales, std::move(scales))
32 Вызывает node->removeAttribute(width_scale_symbol)
33 Вызывает node->removeAttribute(height_scale_symbol)
```

<a id="sym-289687"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_6_7::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_6_7.h, строка 36 · function

```
Node * ONNX_NAMESPACE::version_conversion::Upsample_6_7::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 36–39

```
37 Вызывает adapt_upsample_6_7(graph, node)
38 Возвращает node
```

<a id="sym-289688"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_8_9::Upsample_8_9

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_8_9.h, строка 15 · function

```
ONNX_NAMESPACE::version_conversion::Upsample_8_9::Upsample_8_9()
```

AST · строки 15–15

```
15 Инициализирует — : Adapter("Upsample", OpSetID(8), OpSetID(9))
15 Пустое тело функции.
```

<a id="sym-289689"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_8_9::adapt_upsample_8_9

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_8_9.h, строка 17 · function

```
void ONNX_NAMESPACE::version_conversion::Upsample_8_9::adapt_upsample_8_9(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 17–36

```
18 Объявляет — Symbol input_dirs = Symbol("scales");
19 Объявляет — int dim = (int)(node->fs(kscales).size());
20 Объявляет — Tensor t;
21 Записывает в t.elem_type() значение TensorProto_DataType_FLOAT
22 Записывает в t.sizes() значение std::vector<int64_t>{dim}
23 Объявляет — auto& data = t.floats();
25 Если (node->hasAttribute(input_dirs))
26   Перебор — for (double scale : node->fs(kscales))
27     Вызывает data.emplace_back((float)scale)
30   Объявляет — Node* constant = graph->create(kConstant);
31   Вызывает constant->insertBefore(node)
32   Вызывает constant->t_(kvalue, t)
33   Вызывает node->addInput(constant->output())
34   Вызывает node->removeAttribute(kscales)
```

<a id="sym-289690"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_8_9::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_8_9.h, строка 38 · function

```
Node * ONNX_NAMESPACE::version_conversion::Upsample_8_9::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 38–41

```
39 Вызывает adapt_upsample_8_9(graph, node)
40 Возвращает node
```

<a id="sym-289691"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_9_10::Upsample_9_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_9_10.h, строка 14 · function

```
ONNX_NAMESPACE::version_conversion::Upsample_9_10::Upsample_9_10()
```

AST · строки 14–14

```
14 Инициализирует — : Adapter("Upsample", OpSetID(9), OpSetID(10))
14 Пустое тело функции.
```

<a id="sym-289692"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_9_10::adapt_upsample_9_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_9_10.h, строка 16 · function

```
Node * ONNX_NAMESPACE::version_conversion::Upsample_9_10::adapt_upsample_9_10(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 16–30

```
17 Объявляет — std::string mode = node->hasAttribute(kmode) ? node->s(kmode) : "nearest";
20 Объявляет — Node* resize = graph->create(kResize);
21 Вызывает resize->s_(kmode, mode)
22 Вызывает resize->addInput(node->inputs()[0])
23 Вызывает resize->addInput(node->inputs()[1])
24 Вызывает node->replaceAllUsesWith(resize)
26 Вызывает resize->insertBefore(node)
27 Вызывает node->destroy()
29 Возвращает resize
```

<a id="sym-289693"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_9_10::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_9_10.h, строка 32 · function

```
Node * ONNX_NAMESPACE::version_conversion::Upsample_9_10::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

Возвращает результат adapt_upsample_9_10 с аргументами graph, node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–34

```
33 Возвращает adapt_upsample_9_10(graph, node)
```

<a id="sym-289694"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_9_8::Upsample_9_8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_9_8.h, строка 17 · function

```
ONNX_NAMESPACE::version_conversion::Upsample_9_8::Upsample_9_8()
```

AST · строки 17–17

```
17 Инициализирует — : Adapter("Upsample", OpSetID(9), OpSetID(8))
17 Пустое тело функции.
```

<a id="sym-289695"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_9_8::adapt_upsample_9_8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_9_8.h, строка 19 · function

```
void ONNX_NAMESPACE::version_conversion::Upsample_9_8::adapt_upsample_9_8(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 19–64

```
20 Объявляет — const ArrayRef<Value*>& inputs = node->inputs();
21 Объявляет — const std::vector<Tensor>& initializers = graph->initializers();
23 Вызывает ONNX_ASSERTM(inputs.size() == 2, "Upsample in opset 9 needs to have 2 inputs.")
24 Объявляет — std::string scale_input_name = node->inputs()[1]->uniqueName();
26 Цикл — for (size_t i = 0; i < initializers.size(); i++)
27   Если (initializers[i].name() == inputs[1]->uniqueName())
28     Объявляет — std::vector<float> value = ParseData<float>(&initializers[i]);
29     Объявляет — std::vector<double> d_values;
30     Вызывает d_values.reserve(value.size())
31     Цикл — for (size_t j = 0; j < value.size(); j++)
32       Вызывает d_values.push_back(static_cast<double>(value[j]))
34     Вызывает node->fs_(kscales, const_cast<std::vector<double>&&>(d_values))
36     Вызывает node->removeInput(1)
37     Вызывает graph->eraseInitializer(initializers[i].name())
38     Цикл — for (size_t j = 0; j < graph->inputs().size(); j++)
39       Если (graph->inputs()[j]->uniqueName() == scale_input_name)
40         Вызывает graph->eraseInput(j)
41         Выходит из ближайшего цикла или switch — break;
44     Завершает вызов без значения
48 Перебор — for (Node* op : graph->nodes())
49   Если (op->kind() == kConstant && op->outputs()[0]->uniqueName() == scale_input_name)
50     Объявляет — std::vector<float> value = ParseData<float>(&op->t(kvalue));
51     Объявляет — std::vector<double> d_values;
52     Вызывает d_values.reserve(value.size())
53     Цикл — for (size_t j = 0; j < value.size(); j++)
54       Вызывает d_values.push_back(static_cast<double>(value[j]))
56     Вызывает node->fs_(kscales, const_cast<std::vector<double>&&>(d_values))
57     Вызывает node->removeInput(1)
58     Вызывает op->destroy()
59     Завершает вызов без значения
63 Вызывает ONNX_ASSERTM(false, "Unsuppported conversion due to unavailable input: scale")
```

<a id="sym-289696"></a>

## ONNX_NAMESPACE::version_conversion::Upsample_9_8::adapt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/adapters/upsample_9_8.h, строка 66 · function

```
Node * ONNX_NAMESPACE::version_conversion::Upsample_9_8::adapt(std::shared_ptr<Graph> graph,Node * node) const
```

AST · строки 66–69

```
67 Вызывает adapt_upsample_9_8(graph, node)
68 Возвращает node
```

<a id="sym-289697"></a>

## ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::searchOpDomainMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 56 · function

```
bool ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::searchOpDomainMap(const std::unordered_map<std::string,std::map<int64_t,const OpSchema * >> & op_domain_map,int64_t curr_version,int64_t step) const
```

AST · строки 56–65

```
60 Объявляет — bool up = step == 1;
61 Объявляет — const auto version_it = op_domain_map.find("");
62 Возвращает version_it != op_domain_map.end() && ((version_it->second.find(curr_version) != version_it->second.end() && !up) || (version_it->second.find(curr_version + step) != version_it->second.end() && up))
```

<a id="sym-289698"></a>

## ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::debug

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 67 · function

```
void ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::debug(const std::string & str) const
```

AST · строки 67–70

```
68 Если (DEBUG)
69   Операция — std::cerr << str << std::endl
```

<a id="sym-289699"></a>

## ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::assertInVersionRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 72 · function

```
void ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::assertInVersionRange(int64_t version) const
```

AST · строки 72–78

```
73 Вызывает ONNX_ASSERTM( version >= version_range.first && version <= version_range.second, "Warning: invalid version (must be between %d and %d)", version_range.first, version_range.second)
```

<a id="sym-289700"></a>

## ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::assertDefaultDomain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 80 · function

```
void ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::assertDefaultDomain(const std::string & initial_domain,const std::string & target_domain) const
```

AST · строки 80–86

```
81 Вызывает ONNX_ASSERTM( (initial_domain == "" || initial_domain == "ai.onnx") && (target_domain == "" || target_domain == "ai.onnx"), "Warning: default onnx version converter can only convert " " between default domain opset versions ('' or 'ai.onnx')\n")
85 Вызывает ONNX_ASSERTM(initial_domain == target_domain, "initial_version and target_version must have the same domains")
```

<a id="sym-289701"></a>

## ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::convert_graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 88 · prototype

```
void ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::convert_graph(std::shared_ptr<Graph> g,const OpSetID & initial_version,const OpSetID & target_version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-289702"></a>

## ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::DefaultVersionConverter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 91 · function

```
ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::DefaultVersionConverter()
```

AST · строки 91–538

```
92 Объявляет — const std::unordered_map<std::string, std::pair<int, int>>& versions_map = OpSchemaRegistry::DomainToVersionRange::Instance().Map();
94 Записывает в version_range значение versions_map.at("")
96 Объявляет — const std::vector<OpSchema> all_opschemas = OpSchemaRegistry::get_all_schemas_with_history();
98 Перебор — for (const OpSchema& schema : all_opschemas)
99   Записывает в all_schemas[schema.Name()][schema.domain()][(int64_t)schema.since_version()] значение &schema
103 Перебор — for (auto& op_pair : all_schemas)
104   Объявляет — const auto default_versions = op_pair.second.find("");
105   Если (default_versions != op_pair.second.end())
106     Объявляет — int64_t min_version = version_range.second;
107     Перебор — for (auto& version_pair : default_versions->second)
108       Если (version_pair.first < min_version)
109         Записывает в min_version значение version_pair.first
112     Если (min_version > 1)
113       Вызывает registerAdapter( make_unique<NoPreviousVersionAdapter>(op_pair.first, OpSetID(min_version), OpSetID(min_version - 1)))
126 Вызывает registerAdapter("Concat", 3, 4, SetAttributeIfAbsent(kaxis, 1))
129 Объявляет — std::vector<TensorProto_DataType> concat_unallowed_types = { TensorProto_DataType_INT32, TensorProto_DataType_INT64, TensorProto_DataType_UINT32, TensorProto_DataType_UINT64, TensorProto_DataType_UINT8, TensorProto_DataType_UINT16, TensorProto_DataType_INT8, TensorProto_DataType_INT16, TensorProto_DataType_STRING, TensorProto_DataType_BOOL};
140 Вызывает registerAdapter(make_unique<TypeRestriction>("Concat", OpSetID(4), OpSetID(3), concat_unallowed_types))
143 Вызывает registerAdapter(make_unique<Reshape_4_5>())
146 Вызывает registerAdapter(make_unique<Reshape_5_4>())
150 Объявляет — auto removeConsumedInputs = RemoveAttribute(kconsumed_inputs);
151 Вызывает registerAdapter("Add", 5, 6, removeConsumedInputs)
152 Вызывает registerAdapter("Mul", 5, 6, removeConsumedInputs)
153 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Gemm", OpSetID(5), OpSetID(6)))
154 Вызывает registerAdapter("Relu", 5, 6, removeConsumedInputs)
155 Вызывает registerAdapter("BatchNormalization", 5, 6, removeConsumedInputs)
156 Вызывает registerAdapter("Sum", 5, 6, removeConsumedInputs)
157 Вызывает registerAdapter("Dropout", 5, 6, removeConsumedInputs)
158 Вызывает registerAdapter("Abs", 5, 6, removeConsumedInputs)
159 Вызывает registerAdapter("Ceil", 5, 6, removeConsumedInputs)
160 Вызывает registerAdapter("Clip", 5, 6, removeConsumedInputs)
161 Вызывает registerAdapter("Div", 5, 6, removeConsumedInputs)
162 Вызывает registerAdapter("Elu", 5, 6, removeConsumedInputs)
163 Вызывает registerAdapter("Exp", 5, 6, removeConsumedInputs)
164 Вызывает registerAdapter("Floor", 5, 6, removeConsumedInputs)
165 Вызывает registerAdapter("HardSigmoid", 5, 6, removeConsumedInputs)
166 Вызывает registerAdapter("InstanceNormalization", 5, 6, removeConsumedInputs)
167 Вызывает registerAdapter("LeakyRelu", 5, 6, removeConsumedInputs)
168 Вызывает registerAdapter("Log", 5, 6, removeConsumedInputs)
169 Вызывает registerAdapter("Max", 5, 6, removeConsumedInputs)
170 Вызывает registerAdapter("Mean", 5, 6, removeConsumedInputs)
171 Вызывает registerAdapter("Min", 5, 6, removeConsumedInputs)
172 Вызывает registerAdapter("Neg", 5, 6, removeConsumedInputs)
173 Вызывает registerAdapter("PRelu", 5, 6, removeConsumedInputs)
174 Вызывает registerAdapter("Reciprocal", 5, 6, removeConsumedInputs)
175 Вызывает registerAdapter("Selu", 5, 6, removeConsumedInputs)
176 Вызывает registerAdapter("Sigmoid", 5, 6, removeConsumedInputs)
177 Вызывает registerAdapter("Sqrt", 5, 6, removeConsumedInputs)
178 Вызывает registerAdapter("Sub", 5, 6, removeConsumedInputs)
179 Вызывает registerAdapter("Tanh", 5, 6, removeConsumedInputs)
182 Объявляет — std::vector<TensorProto_DataType> broadcast_unallowed_types = { TensorProto_DataType_INT32, TensorProto_DataType_INT64, TensorProto_DataType_UINT32, TensorProto_DataType_UINT64};
187 Объявляет — std::vector<TensorProto_DataType> int_unallowed_types = { TensorProto_DataType_UINT8, TensorProto_DataType_UINT16, TensorProto_DataType_UINT32, TensorProto_DataType_UINT64, TensorProto_DataType_INT8, TensorProto_DataType_INT16, TensorProto_DataType_INT32, TensorProto_DataType_INT64};
196 Объявляет — std::vector<TensorProto_DataType> neg_unallowed_types = { TensorProto_DataType_INT32, TensorProto_DataType_INT8, TensorProto_DataType_UINT16, TensorProto_DataType_INT64};
198 Вызывает registerAdapter(make_unique<TypeRestriction>("Add", OpSetID(6), OpSetID(5), broadcast_unallowed_types))
199 Вызывает registerAdapter(make_unique<TypeRestriction>("Mul", OpSetID(6), OpSetID(5), broadcast_unallowed_types))
200 Вызывает registerAdapter(make_unique<TypeRestriction>("Sub", OpSetID(6), OpSetID(5), broadcast_unallowed_types))
201 Вызывает registerAdapter(make_unique<TypeRestriction>("Div", OpSetID(6), OpSetID(5), broadcast_unallowed_types))
202 Вызывает registerAdapter(make_unique<TypeRestriction>("Abs", OpSetID(6), OpSetID(5), int_unallowed_types))
203 Вызывает registerAdapter(make_unique<TypeRestriction>("Neg", OpSetID(6), OpSetID(5), neg_unallowed_types))
204 Вызывает registerAdapter("BatchNormalization", 6, 5, SetAttribute(kconsumed_inputs, std::vector<int64_t>({0, 0})))
205 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Gemm", OpSetID(6), OpSetID(5)))
206 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Relu", OpSetID(6), OpSetID(5)))
207 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sum", OpSetID(6), OpSetID(5)))
208 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Dropout", OpSetID(6), OpSetID(5)))
212 Вызывает registerAdapter(make_unique<BroadcastForwardCompatibility>("Add", OpSetID(6), OpSetID(7)))
213 Вызывает registerAdapter(make_unique<CompatibleAdapter>("AveragePool", OpSetID(6), OpSetID(7)))
214 Вызывает registerAdapter(make_unique<BroadcastForwardCompatibility>("Div", OpSetID(6), OpSetID(7)))
215 Вызывает registerAdapter(make_unique<BroadcastForwardCompatibility>("Mul", OpSetID(6), OpSetID(7)))
216 Вызывает registerAdapter(make_unique<BroadcastForwardCompatibility>("Pow", OpSetID(6), OpSetID(7)))
217 Вызывает registerAdapter(make_unique<CompatibleAdapter>("PRelu", OpSetID(6), OpSetID(7)))
218 Вызывает registerAdapter(make_unique<BroadcastForwardCompatibility>("Sub", OpSetID(6), OpSetID(7)))
219 Вызывает registerAdapter(make_unique<Gemm_6_7>())
220 Вызывает registerAdapter("BatchNormalization", 6, 7, RemoveAttributeNotEq(kis_test, 0))
221 Вызывает registerAdapter("Dropout", 6, 7, RemoveAttributeNotEq(kis_test, 0))
222 Вызывает registerAdapter(make_unique<Upsample_6_7>())
225 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Add", OpSetID(7), OpSetID(6)))
226 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Div", OpSetID(7), OpSetID(6)))
227 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Mul", OpSetID(7), OpSetID(6)))
228 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Pow", OpSetID(7), OpSetID(6)))
229 Вызывает registerAdapter(make_unique<CompatibleAdapter>("PRelu", OpSetID(7), OpSetID(6)))
230 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Sub", OpSetID(7), OpSetID(6)))
231 Вызывает registerAdapter("BatchNormalization", 7, 6, SetAttribute(kis_test, 1))
232 Вызывает registerAdapter("Dropout", 7, 6, SetAttribute(kis_test, 1))
233 Вызывает registerAdapter(make_unique<Gemm_7_6>())
234 Вызывает registerAdapter("AveragePool", 7, 6, RemoveAttribute(kcount_include_pad, 0))
237 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Max", OpSetID(7), OpSetID(8)))
238 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Min", OpSetID(7), OpSetID(8)))
239 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Mean", OpSetID(7), OpSetID(8)))
240 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sum", OpSetID(7), OpSetID(8)))
241 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MaxPool", OpSetID(7), OpSetID(8)))
244 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Max", OpSetID(8), OpSetID(7)))
245 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Min", OpSetID(8), OpSetID(7)))
246 Вызывает registerAdapter(make_unique<BroadcastBackwardCompatibility>("Mean", OpSetID(8), OpSetID(7)))
247 Вызывает registerAdapter(make_unique<Sum_8_7>())
248 Вызывает registerAdapter(make_unique<MaxPool_8_7>())
251 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Flatten", OpSetID(8), OpSetID(9)))
252 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Constant", OpSetID(8), OpSetID(9)))
253 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MatMul", OpSetID(8), OpSetID(9)))
254 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Gemm", OpSetID(8), OpSetID(9)))
255 Вызывает registerAdapter(make_unique<CompatibleAdapter>("PRelu", OpSetID(8), OpSetID(9)))
256 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Greater", OpSetID(8), OpSetID(9)))
257 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Less", OpSetID(8), OpSetID(9)))
258 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Cast", OpSetID(8), OpSetID(9)))
259 Вызывает registerAdapter("BatchNormalization", 8, 9, RemoveAttribute(kspatial, 1))
260 Вызывает registerAdapter(make_unique<Scan_8_9>())
261 Вызывает registerAdapter(make_unique<Upsample_8_9>())
264 Вызывает registerAdapter(make_unique<CompatibleAdapter>("BatchNormalization", OpSetID(9), OpSetID(8)))
265 Вызывает registerAdapter(make_unique<ExtendSupportedTypes>("Flatten", OpSetID(9), OpSetID(8)))
266 Вызывает registerAdapter(make_unique<ExtendSupportedTypes>("Constant", OpSetID(9), OpSetID(8)))
267 Вызывает registerAdapter(make_unique<ExtendSupportedTypes>("MatMul", OpSetID(9), OpSetID(8)))
268 Вызывает registerAdapter(make_unique<ExtendSupportedTypes>("Gemm", OpSetID(9), OpSetID(8)))
269 Вызывает registerAdapter(make_unique<ExtendSupportedTypes>("PRelu", OpSetID(9), OpSetID(8)))
270 Вызывает registerAdapter(make_unique<ExtendSupportedTypes>("Greater", OpSetID(9), OpSetID(8)))
271 Вызывает registerAdapter(make_unique<ExtendSupportedTypes>("Less", OpSetID(9), OpSetID(8)))
272 Вызывает registerAdapter(make_unique<Cast_9_8>())
273 Вызывает registerAdapter(make_unique<Scan_9_8>())
274 Вызывает registerAdapter(make_unique<Upsample_9_8>())
277 Вызывает registerAdapter(make_unique<CompatibleAdapter>("AveragePool", OpSetID(9), OpSetID(10)))
278 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MaxPool", OpSetID(9), OpSetID(10)))
279 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Dropout", OpSetID(9), OpSetID(10)))
280 Вызывает registerAdapter(make_unique<Slice_9_10>())
281 Вызывает registerAdapter(make_unique<TopK_9_10>())
282 Вызывает registerAdapter(make_unique<Upsample_9_10>())
285 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Dropout", OpSetID(10), OpSetID(9)))
288 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMax", OpSetID(10), OpSetID(11)))
289 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMin", OpSetID(10), OpSetID(11)))
290 Вызывает registerAdapter(make_unique<CompatibleAdapter>("AveragePool", OpSetID(10), OpSetID(11)))
291 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Concat", OpSetID(10), OpSetID(11)))
292 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Constant", OpSetID(10), OpSetID(11)))
293 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Compress", OpSetID(10), OpSetID(11)))
294 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Conv", OpSetID(10), OpSetID(11)))
295 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ConvTranspose", OpSetID(10), OpSetID(11)))
296 Вызывает registerAdapter(make_unique<CompatibleAdapter>("DepthToSpace", OpSetID(10), OpSetID(11)))
297 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Equal", OpSetID(10), OpSetID(11)))
298 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Flatten", OpSetID(10), OpSetID(11)))
299 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Gather", OpSetID(10), OpSetID(11)))
300 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Gemm", OpSetID(10), OpSetID(11)))
301 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Hardmax", OpSetID(10), OpSetID(11)))
302 Вызывает registerAdapter(make_unique<CompatibleAdapter>("If", OpSetID(10), OpSetID(11)))
303 Вызывает registerAdapter(make_unique<CompatibleAdapter>("LogSoftmax", OpSetID(10), OpSetID(11)))
304 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Loop", OpSetID(10), OpSetID(11)))
305 Вызывает registerAdapter(make_unique<CompatibleAdapter>("LpPool", OpSetID(10), OpSetID(11)))
306 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MaxPool", OpSetID(10), OpSetID(11)))
307 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MaxUnpool", OpSetID(10), OpSetID(11)))
308 Вызывает registerAdapter(make_unique<CompatibleAdapter>("NonMaxSuppression", OpSetID(10), OpSetID(11)))
309 Вызывает registerAdapter(make_unique<CompatibleAdapter>("OneHot", OpSetID(10), OpSetID(11)))
310 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceL1", OpSetID(10), OpSetID(11)))
311 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceL2", OpSetID(10), OpSetID(11)))
312 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceLogSum", OpSetID(10), OpSetID(11)))
313 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceLogSumExp", OpSetID(10), OpSetID(11)))
314 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMax", OpSetID(10), OpSetID(11)))
315 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMean", OpSetID(10), OpSetID(11)))
316 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMin", OpSetID(10), OpSetID(11)))
317 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceProd", OpSetID(10), OpSetID(11)))
318 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceSum", OpSetID(10), OpSetID(11)))
319 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceSumSquare", OpSetID(10), OpSetID(11)))
320 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Scan", OpSetID(10), OpSetID(11)))
321 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Softmax", OpSetID(10), OpSetID(11)))
322 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Slice", OpSetID(10), OpSetID(11)))
323 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Split", OpSetID(10), OpSetID(11)))
324 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Squeeze", OpSetID(10), OpSetID(11)))
325 Вызывает registerAdapter(make_unique<CompatibleAdapter>("TopK", OpSetID(10), OpSetID(11)))
326 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Unsqueeze", OpSetID(10), OpSetID(11)))
327 Вызывает registerAdapter(make_unique<Clip_10_11>())
328 Вызывает registerAdapter(make_unique<Pad_10_11>())
329 Вызывает registerAdapter(make_unique<Resize_10_11>())
330 Вызывает registerAdapter(make_unique<Scatter_10_11>())
333 Объявляет — std::vector<TensorProto_DataType> equal_unallowed_types = { TensorProto_DataType_UINT8, TensorProto_DataType_UINT16, TensorProto_DataType_UINT32, TensorProto_DataType_UINT64, TensorProto_DataType_INT8, TensorProto_DataType_INT16, TensorProto_DataType_FLOAT16, TensorProto_DataType_FLOAT, TensorProto_DataType_DOUBLE};
343 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMax", OpSetID(11), OpSetID(10)))
344 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMin", OpSetID(11), OpSetID(10)))
345 Вызывает registerAdapter(make_unique<CompatibleAdapter>("AveragePool", OpSetID(11), OpSetID(10)))
346 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Concat", OpSetID(11), OpSetID(10)))
347 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Constant", OpSetID(11), OpSetID(10)))
348 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Conv", OpSetID(11), OpSetID(10)))
349 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ConvTranspose", OpSetID(11), OpSetID(10)))
350 Вызывает registerAdapter(make_unique<TypeRestriction>("Equal", OpSetID(11), OpSetID(10), equal_unallowed_types))
351 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Flatten", OpSetID(11), OpSetID(10)))
352 Вызывает registerAdapter(make_unique<CompatibleAdapter>("LogSoftmax", OpSetID(11), OpSetID(10)))
353 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MaxPool", OpSetID(11), OpSetID(10)))
354 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceL1", OpSetID(11), OpSetID(10)))
355 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceL2", OpSetID(11), OpSetID(10)))
356 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceLogSum", OpSetID(11), OpSetID(10)))
357 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceLogSumExp", OpSetID(11), OpSetID(10)))
358 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMax", OpSetID(11), OpSetID(10)))
359 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMean", OpSetID(11), OpSetID(10)))
360 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMin", OpSetID(11), OpSetID(10)))
361 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceProd", OpSetID(11), OpSetID(10)))
362 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceSum", OpSetID(11), OpSetID(10)))
363 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceSumSquare", OpSetID(11), OpSetID(10)))
364 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Softmax", OpSetID(11), OpSetID(10)))
365 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Unsqueeze", OpSetID(11), OpSetID(10)))
368 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMax", OpSetID(11), OpSetID(12)))
369 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMin", OpSetID(11), OpSetID(12)))
370 Вызывает registerAdapter(make_unique<CompatibleAdapter>("BatchNormalization", OpSetID(11), OpSetID(12)))
371 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Constant", OpSetID(11), OpSetID(12)))
372 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Clip", OpSetID(11), OpSetID(12)))
373 Вызывает registerAdapter(make_unique<CompatibleAdapter>("GatherND", OpSetID(11), OpSetID(12)))
374 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Min", OpSetID(11), OpSetID(12)))
375 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Max", OpSetID(11), OpSetID(12)))
376 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MaxPool", OpSetID(11), OpSetID(12)))
377 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Pow", OpSetID(11), OpSetID(12)))
378 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMax", OpSetID(11), OpSetID(12)))
379 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMin", OpSetID(11), OpSetID(12)))
380 Вызывает registerAdapter(make_unique<Dropout_11_12>())
383 Объявляет — std::vector<TensorProto_DataType> maxpool_unallowed_types = {TensorProto_DataType_UINT8, TensorProto_DataType_INT8};
384 Вызывает registerAdapter("ArgMax", 12, 11, RemoveAttribute(kselect_last_index, 0))
385 Вызывает registerAdapter("ArgMin", 12, 11, RemoveAttribute(kselect_last_index, 0))
386 Вызывает registerAdapter(make_unique<CompatibleAdapter>("BatchNormalization", OpSetID(12), OpSetID(11)))
387 Вызывает registerAdapter(make_unique<TypeRestriction>("Clip", OpSetID(12), OpSetID(11), int_unallowed_types))
388 Вызывает registerAdapter(make_unique<TypeRestriction>("Min", OpSetID(12), OpSetID(11), int_unallowed_types))
389 Вызывает registerAdapter(make_unique<TypeRestriction>("Max", OpSetID(12), OpSetID(11), int_unallowed_types))
390 Вызывает registerAdapter(make_unique<TypeRestriction>("MaxPool", OpSetID(12), OpSetID(11), maxpool_unallowed_types))
391 Вызывает registerAdapter(make_unique<TypeRestriction>("ReduceMax", OpSetID(12), OpSetID(11), maxpool_unallowed_types))
392 Вызывает registerAdapter(make_unique<TypeRestriction>("ReduceMin", OpSetID(12), OpSetID(11), maxpool_unallowed_types))
395 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Abs", OpSetID(12), OpSetID(13)))
396 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Add", OpSetID(12), OpSetID(13)))
397 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMin", OpSetID(12), OpSetID(13)))
398 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ArgMax", OpSetID(12), OpSetID(13)))
399 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Cast", OpSetID(12), OpSetID(13)))
400 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Ceil", OpSetID(12), OpSetID(13)))
401 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Clip", OpSetID(12), OpSetID(13)))
402 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Concat", OpSetID(12), OpSetID(13)))
403 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Constant", OpSetID(12), OpSetID(13)))
404 Вызывает registerAdapter(make_unique<CompatibleAdapter>("DepthToSpace", OpSetID(12), OpSetID(13)))
405 Вызывает registerAdapter(make_unique<CompatibleAdapter>("DequantizeLinear", OpSetID(12), OpSetID(13)))
406 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Div", OpSetID(12), OpSetID(13)))
407 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Dropout", OpSetID(12), OpSetID(13)))
408 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Equal", OpSetID(12), OpSetID(13)))
409 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Erf", OpSetID(12), OpSetID(13)))
410 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Exp", OpSetID(12), OpSetID(13)))
411 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Expand", OpSetID(12), OpSetID(13)))
412 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Flatten", OpSetID(12), OpSetID(13)))
413 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Floor", OpSetID(12), OpSetID(13)))
414 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Gather", OpSetID(12), OpSetID(13)))
415 Вызывает registerAdapter(make_unique<CompatibleAdapter>("GatherElements", OpSetID(12), OpSetID(13)))
416 Вызывает registerAdapter(make_unique<CompatibleAdapter>("GatherND", OpSetID(12), OpSetID(13)))
417 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Gemm", OpSetID(12), OpSetID(13)))
418 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Greater", OpSetID(12), OpSetID(13)))
419 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Hardmax", OpSetID(12), OpSetID(13)))
420 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Identity", OpSetID(12), OpSetID(13)))
421 Вызывает registerAdapter(make_unique<CompatibleAdapter>("If", OpSetID(12), OpSetID(13)))
422 Вызывает registerAdapter(make_unique<CompatibleAdapter>("IsNaN", OpSetID(12), OpSetID(13)))
423 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Less", OpSetID(12), OpSetID(13)))
424 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Log", OpSetID(12), OpSetID(13)))
425 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Loop", OpSetID(12), OpSetID(13)))
426 Вызывает registerAdapter(make_unique<CompatibleAdapter>("LRN", OpSetID(12), OpSetID(13)))
427 Вызывает registerAdapter(make_unique<CompatibleAdapter>("NegativeLogLikelihoodLoss", OpSetID(12), OpSetID(13)))
428 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MatMul", OpSetID(12), OpSetID(13)))
429 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Max", OpSetID(12), OpSetID(13)))
430 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Mean", OpSetID(12), OpSetID(13)))
431 Вызывает registerAdapter(make_unique<CompatibleAdapter>("MeanVarianceNormalization", OpSetID(12), OpSetID(13)))
432 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Min", OpSetID(12), OpSetID(13)))
433 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Mod", OpSetID(12), OpSetID(13)))
434 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Mul", OpSetID(12), OpSetID(13)))
435 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Neg", OpSetID(12), OpSetID(13)))
436 Вызывает registerAdapter(make_unique<CompatibleAdapter>("NonZero", OpSetID(12), OpSetID(13)))
437 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Pow", OpSetID(12), OpSetID(13)))
438 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Pad", OpSetID(12), OpSetID(13)))
439 Вызывает registerAdapter(make_unique<CompatibleAdapter>("QuantizeLinear", OpSetID(12), OpSetID(13)))
440 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Reciprocal", OpSetID(12), OpSetID(13)))
441 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceL1", OpSetID(12), OpSetID(13)))
442 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceL2", OpSetID(12), OpSetID(13)))
443 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceLogSum", OpSetID(12), OpSetID(13)))
444 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceLogSumExp", OpSetID(12), OpSetID(13)))
445 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMean", OpSetID(12), OpSetID(13)))
446 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMax", OpSetID(12), OpSetID(13)))
447 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceMin", OpSetID(12), OpSetID(13)))
448 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceProd", OpSetID(12), OpSetID(13)))
449 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ReduceSumSquare", OpSetID(12), OpSetID(13)))
450 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Relu", OpSetID(12), OpSetID(13)))
451 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Reshape", OpSetID(12), OpSetID(13)))
452 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Resize", OpSetID(12), OpSetID(13)))
453 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ScatterElements", OpSetID(12), OpSetID(13)))
454 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ScatterND", OpSetID(12), OpSetID(13)))
455 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Shape", OpSetID(12), OpSetID(13)))
456 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sigmoid", OpSetID(12), OpSetID(13)))
457 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sign", OpSetID(12), OpSetID(13)))
458 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Size", OpSetID(12), OpSetID(13)))
459 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Slice", OpSetID(12), OpSetID(13)))
460 Вызывает registerAdapter(make_unique<CompatibleAdapter>("SoftmaxCrossEntropyLoss", OpSetID(12), OpSetID(13)))
461 Вызывает registerAdapter(make_unique<CompatibleAdapter>("SpaceToDepth", OpSetID(12), OpSetID(13)))
462 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sqrt", OpSetID(12), OpSetID(13)))
463 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sub", OpSetID(12), OpSetID(13)))
464 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sum", OpSetID(12), OpSetID(13)))
465 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Tanh", OpSetID(12), OpSetID(13)))
466 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Tile", OpSetID(12), OpSetID(13)))
467 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Transpose", OpSetID(12), OpSetID(13)))
468 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceSum", OpSetID(12), OpSetID(13)))
469 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("Squeeze", OpSetID(12), OpSetID(13)))
470 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("Unsqueeze", OpSetID(12), OpSetID(13)))
471 Вызывает registerAdapter(make_unique<Split_12_13>())
472 Вызывает registerAdapter(make_unique<Softmax_12_13>("Softmax"))
473 Вызывает registerAdapter(make_unique<Softmax_12_13>("LogSoftmax"))
476 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Constant", OpSetID(13), OpSetID(12)))
477 Вызывает registerAdapter(make_unique<AxesInputToAttribute>("ReduceSum", OpSetID(13), OpSetID(12)))
478 Вызывает registerAdapter(make_unique<AxesInputToAttribute>("Squeeze", OpSetID(13), OpSetID(12)))
479 Вызывает registerAdapter(make_unique<AxesInputToAttribute>("Unsqueeze", OpSetID(13), OpSetID(12)))
480 Вызывает registerAdapter(make_unique<Split_13_12>())
483 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Add", OpSetID(13), OpSetID(14)))
484 Вызывает registerAdapter(make_unique<CompatibleAdapter>("CumSum", OpSetID(13), OpSetID(14)))
485 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Div", OpSetID(13), OpSetID(14)))
486 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Identity", OpSetID(13), OpSetID(14)))
487 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Mul", OpSetID(13), OpSetID(14)))
488 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Relu", OpSetID(13), OpSetID(14)))
489 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Reshape", OpSetID(13), OpSetID(14)))
490 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Sub", OpSetID(13), OpSetID(14)))
491 Вызывает registerAdapter("GRU", 13, 14, SetAttribute(klayout, 0))
492 Вызывает registerAdapter("LSTM", 13, 14, SetAttribute(klayout, 0))
493 Вызывает registerAdapter("RNN", 13, 14, SetAttribute(klayout, 0))
494 Вызывает registerAdapter(make_unique<BatchNormalization_13_14>())
497 Вызывает registerAdapter("GRU", 14, 13, RemoveAttribute(klayout, 0))
498 Вызывает registerAdapter("LSTM", 14, 13, RemoveAttribute(klayout, 0))
499 Вызывает registerAdapter("RNN", 14, 13, RemoveAttribute(klayout, 0))
502 Вызывает registerAdapter(make_unique<CompatibleAdapter>("BatchNormalization", OpSetID(14), OpSetID(15)))
503 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Pow", OpSetID(14), OpSetID(15)))
504 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Shape", OpSetID(14), OpSetID(15)))
507 Вызывает registerAdapter("RoiAlign", 15, 16, SetAttribute(kcoordinate_transformation_mode, "output_half_pixel"))
508 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ScatterElements", OpSetID(15), OpSetID(16)))
509 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ScatterND", OpSetID(15), OpSetID(16)))
510 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Identity", OpSetID(15), OpSetID(16)))
511 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Loop", OpSetID(15), OpSetID(16)))
512 Вызывает registerAdapter(make_unique<CompatibleAdapter>("If", OpSetID(15), OpSetID(16)))
513 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Where", OpSetID(15), OpSetID(16)))
514 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Scan", OpSetID(15), OpSetID(16)))
515 Вызывает registerAdapter(make_unique<CompatibleAdapter>("LessOrEqual", OpSetID(15), OpSetID(16)))
516 Вызывает registerAdapter(make_unique<CompatibleAdapter>("GreaterOrEqual", OpSetID(15), OpSetID(16)))
517 Вызывает registerAdapter(make_unique<CompatibleAdapter>("LeakyRelu", OpSetID(15), OpSetID(16)))
518 Вызывает registerAdapter(make_unique<CompatibleAdapter>("PRelu", OpSetID(15), OpSetID(16)))
521 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Pad", OpSetID(17), OpSetID(18)))
522 Вызывает registerAdapter(make_unique<CompatibleAdapter>("Resize", OpSetID(17), OpSetID(18)))
523 Вызывает registerAdapter(make_unique<CompatibleAdapter>("OptionalGetElement", OpSetID(17), OpSetID(18)))
524 Вызывает registerAdapter(make_unique<CompatibleAdapter>("OptionalHasElement", OpSetID(17), OpSetID(18)))
525 Вызывает registerAdapter(make_unique<Split_17_18>())
526 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ScatterND", OpSetID(17), OpSetID(18)))
527 Вызывает registerAdapter(make_unique<CompatibleAdapter>("ScatterElements", OpSetID(17), OpSetID(18)))
528 Вызывает registerAdapter("LpPool", 17, 18, SetAttribute(kceil_mode, 0))
529 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceL1", OpSetID(17), OpSetID(18)))
530 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceL2", OpSetID(17), OpSetID(18)))
531 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceLogSum", OpSetID(17), OpSetID(18)))
532 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceLogSumExp", OpSetID(17), OpSetID(18)))
533 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceMax", OpSetID(17), OpSetID(18)))
534 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceMean", OpSetID(17), OpSetID(18)))
535 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceMin", OpSetID(17), OpSetID(18)))
536 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceProd", OpSetID(17), OpSetID(18)))
537 Вызывает registerAdapter(make_unique<AxesAttributeToInput>("ReduceSumSquare", OpSetID(17), OpSetID(18)))
```

<a id="sym-289703"></a>

## ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::convert_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 540 · prototype

```
ModelProto ONNX_NAMESPACE::version_conversion::DefaultVersionConverter::convert_version(const ModelProto & mp_in,const OpSetID & initial_version,const OpSetID & target_version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-289704"></a>

## ONNX_NAMESPACE::version_conversion::ConvertVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/convert.h, строка 544 · prototype

```
ModelProto ONNX_NAMESPACE::version_conversion::ConvertVersion(const ModelProto & mp_in,int target_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-289705"></a>

## ONNX_NAMESPACE::version_conversion::check_numpy_unibroadcastable_and_require_broadcast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/helper.h, строка 13 · prototype

```
int ONNX_NAMESPACE::version_conversion::check_numpy_unibroadcastable_and_require_broadcast(const std::vector<Dimension> & input1_sizes,const std::vector<Dimension> & input2_sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-289706"></a>

## ONNX_NAMESPACE::version_conversion::assert_numpy_multibroadcastable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/helper.h, строка 17 · prototype

```
void ONNX_NAMESPACE::version_conversion::assert_numpy_multibroadcastable(const std::vector<Dimension> & input1_sizes,const std::vector<Dimension> & input2_sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-289707"></a>

## ONNX_NAMESPACE::version_conversion::assertNotParams

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/helper.h, строка 21 · prototype

```
void ONNX_NAMESPACE::version_conversion::assertNotParams(const std::vector<Dimension> & sizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-289708"></a>

## ONNX_NAMESPACE::version_conversion::assertInputsAvailable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/version_converter/helper.h, строка 23 · prototype

```
void ONNX_NAMESPACE::version_conversion::assertInputsAvailable(const ArrayRef<Value * > & inputs,const char * name,uint64_t num_inputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-289709"></a>

## UE::NNEOnnxruntime::LoadApiFunctions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/NNEOnnxruntimeEditor.h, строка 97 · function

```
TUniquePtr<OrtApiFunctions> UE::NNEOnnxruntime::LoadApiFunctions(void * DllHandle)
```

AST · строки 97–122

```
99 Объявляет — TUniquePtr<OrtApiFunctions> Result = MakeUnique<OrtApiFunctions>();
101 Объявляет — bool bHasLoadedFunctions = true;
102 Записывает в Result->OrtGetApiBase значение reinterpret_cast<OrtGetApiBaseFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtGetApiBase")))
103 Записывает в Result->OrtSessionOptionsAppendExecutionProvider_CPU значение reinterpret_cast<OrtSessionOptionsAppendExecutionProvider_CPUFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtSessionOptionsAppendExecutionProvider_CPU")))
104 Ветка препроцессора — #if PLATFORM_WINDOWS
105   Записывает в Result->OrtSessionOptionsAppendExecutionProvider_DML значение reinterpret_cast<OrtSessionOptionsAppendExecutionProvider_DMLFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtSessionOptionsAppendExecutionProvider_DML")))
106   Записывает в Result->OrtSessionOptionsAppendExecutionProviderEx_DML значение reinterpret_cast<OrtSessionOptionsAppendExecutionProviderEx_DMLFunction>(FPlatformProcess::GetDllExport(DllHandle, TEXT("OrtSessionOptionsAppendExecutionProviderEx_DML")))
109 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtGetApiBase
110 Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtSessionOptionsAppendExecutionProvider_CPU
111 Ветка препроцессора — #if PLATFORM_WINDOWS
112   Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtSessionOptionsAppendExecutionProvider_DML
113   Записывает в bHasLoadedFunctions значение bHasLoadedFunctions && Result->OrtSessionOptionsAppendExecutionProviderEx_DML
116 Если (!bHasLoadedFunctions)
118   Возвращает {}
121 Возвращает Result
```

<a id="sym-289710"></a>

## ORT_API_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/cpu_provider_factory.h, строка 14 · prototype

```
ORT_EXPORT ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_CPU,_In_ OrtSessionOptions * options,int use_arena)
```

[Одноимённые определения макроса](macros.md#macro-1613)

<a id="sym-289711"></a>

## ORT_API_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/dml_provider_factory.h, строка 43 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_DML,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
[[deprecated]]
This export is deprecated.
The OrtSessionOptionsAppendExecutionProvider_DML export on the OrtDmlApi should be used instead.

Creates a DirectML Execution Provider which executes on the hardware adapter with the given device_id, also known as
the adapter index. The device ID corresponds to the enumeration order of hardware adapters as given by 
IDXGIFactory::EnumAdapters. A device_id of 0 always corresponds to the default adapter, which is typically the 
primary display GPU installed on the system. A negative device_id is invalid.
```

<a id="sym-289712"></a>

## ORT_API_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/dml_provider_factory.h, строка 58 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProviderEx_DML,_In_ OrtSessionOptions * options,_In_ IDMLDevice * dml_device,_In_ ID3D12CommandQueue * cmd_queue)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
[[deprecated]]
This export is deprecated.
The OrtSessionOptionsAppendExecutionProvider_DML1 export on the OrtDmlApi should be used instead.

Creates a DirectML Execution Provider using the given DirectML device, and which executes work on the supplied D3D12
command queue. The DirectML device and D3D12 command queue must have the same parent ID3D12Device, or an error will
be returned. The D3D12 command queue must be of type DIRECT or COMPUTE (see D3D12_COMMAND_LIST_TYPE). If this 
function succeeds, the inference session maintains a strong reference on both the dml_device and the command_queue 
objects.
See also: DMLCreateDevice
See also: ID3D12Device::CreateCommandQueue
```

<a id="sym-289713"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/dml_provider_factory.h, строка 72 · prototype

```
OrtDmlApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_DML,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Creates a DirectML Execution Provider which executes on the hardware adapter with the given device_id, also known as
the adapter index. The device ID corresponds to the enumeration order of hardware adapters as given by 
IDXGIFactory::EnumAdapters. A device_id of 0 always corresponds to the default adapter, which is typically the 
primary display GPU installed on the system. A negative device_id is invalid.
```

<a id="sym-289714"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/dml_provider_factory.h, строка 83 · prototype

```
OrtDmlApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_DML1,_In_ OrtSessionOptions * options,_In_ IDMLDevice * dml_device,_In_ ID3D12CommandQueue * cmd_queue)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Creates a DirectML Execution Provider using the given DirectML device, and which executes work on the supplied D3D12
command queue. The DirectML device and D3D12 command queue must have the same parent ID3D12Device, or an error will
be returned. The D3D12 command queue must be of type DIRECT or COMPUTE (see D3D12_COMMAND_LIST_TYPE). If this 
function succeeds, the inference session maintains a strong reference on both the dml_device and the command_queue 
objects.
See also: DMLCreateDevice
See also: ID3D12Device::CreateCommandQueue
```

<a id="sym-289715"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/dml_provider_factory.h, строка 90 · prototype

```
OrtDmlApi::ORT_API2_STATUS(CreateGPUAllocationFromD3DResource,_In_ ID3D12Resource * d3d_resource,_Out_ void ** dml_resource)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
CreateGPUAllocationFromD3DResource
This API creates a DML EP resource based on a user-specified D3D12 resource.
```

<a id="sym-289716"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/dml_provider_factory.h, строка 96 · prototype

```
OrtDmlApi::ORT_API2_STATUS(FreeGPUAllocation,_In_ void * dml_resource)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
FreeGPUAllocation
This API frees the DML EP resource created by CreateGPUAllocationFromD3DResource.
```

<a id="sym-289717"></a>

## OrtDmlApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/dml_provider_factory.h, строка 102 · prototype

```
OrtDmlApi::ORT_API2_STATUS(GetD3D12ResourceFromAllocation,_In_ OrtAllocator * provider,_In_ void * dml_resource,_Out_ ID3D12Resource ** d3d_resource)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
GetD3D12ResourceFromAllocation
This API gets the D3D12 resource when an OrtValue has been allocated by the DML EP.
```

<a id="sym-289718"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 250 · prototype

```
ORT_RUNTIME_CLASS(Env)
```

[Одноимённые определения макроса](macros.md#macro-1618)

Комментарий исходника

```
The actual types defined have an Ort prefix
```

<a id="sym-289719"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 251 · prototype

```
ORT_RUNTIME_CLASS(Status)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289720"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 252 · prototype

```
ORT_RUNTIME_CLASS(MemoryInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289721"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 253 · prototype

```
ORT_RUNTIME_CLASS(IoBinding)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289722"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 254 · prototype

```
ORT_RUNTIME_CLASS(Session)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289723"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 255 · prototype

```
ORT_RUNTIME_CLASS(Value)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289724"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 256 · prototype

```
ORT_RUNTIME_CLASS(RunOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289725"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 257 · prototype

```
ORT_RUNTIME_CLASS(TypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289726"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 258 · prototype

```
ORT_RUNTIME_CLASS(TensorTypeAndShapeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289727"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 259 · prototype

```
ORT_RUNTIME_CLASS(SessionOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289728"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 260 · prototype

```
ORT_RUNTIME_CLASS(CustomOpDomain)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289729"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 261 · prototype

```
ORT_RUNTIME_CLASS(MapTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289730"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 262 · prototype

```
ORT_RUNTIME_CLASS(SequenceTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289731"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 263 · prototype

```
ORT_RUNTIME_CLASS(ModelMetadata)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289732"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 264 · prototype

```
ORT_RUNTIME_CLASS(ThreadPoolParams)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289733"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 265 · prototype

```
ORT_RUNTIME_CLASS(ThreadingOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289734"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 266 · prototype

```
ORT_RUNTIME_CLASS(ArenaCfg)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289735"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 267 · prototype

```
ORT_RUNTIME_CLASS(PrepackedWeightsContainer)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289736"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 268 · prototype

```
ORT_RUNTIME_CLASS(TensorRTProviderOptionsV2)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289737"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 269 · prototype

```
ORT_RUNTIME_CLASS(CUDAProviderOptionsV2)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289738"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 270 · prototype

```
ORT_RUNTIME_CLASS(CANNProviderOptions)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289739"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 271 · prototype

```
ORT_RUNTIME_CLASS(Op)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289740"></a>

## ORT_RUNTIME_CLASS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 272 · prototype

```
ORT_RUNTIME_CLASS(OpAttr)
```

[Одноимённые определения макроса](macros.md#macro-1618)

<a id="sym-289741"></a>

## OrtCUDAProviderOptions::OrtCUDAProviderOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 372 · function

```
OrtCUDAProviderOptions::OrtCUDAProviderOptions()
```

AST · строки 372–381

```
373 Инициализирует — : device_id{}, cudnn_conv_algo_search{OrtCudnnConvAlgoSearchExhaustive}, gpu_mem_limit{SIZE_MAX}, arena_extend_strategy{}, do_copy_in_default_stream{1}, has_user_compute_stream{}, user_compute_stream{}, default_memory_arena_cfg{}, tunable_op_enabled{false}
381 Пустое тело функции.
```

<a id="sym-289742"></a>

## OrtROCMProviderOptions::OrtROCMProviderOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 446 · function

```
OrtROCMProviderOptions::OrtROCMProviderOptions()
```

AST · строки 446–455

```
447 Инициализирует — : device_id{}, miopen_conv_exhaustive_search{0}, gpu_mem_limit{SIZE_MAX}, arena_extend_strategy{}, do_copy_in_default_stream{1}, has_user_compute_stream{}, user_compute_stream{}, default_memory_arena_cfg{}, tunable_op_enabled{false}
455 Пустое тело функции.
```

<a id="sym-289743"></a>

## OrtOpenVINOProviderOptions::OrtOpenVINOProviderOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 557 · function

```
OrtOpenVINOProviderOptions::OrtOpenVINOProviderOptions()
```

AST · строки 557–559

```
557 Инициализирует — : device_type{}, enable_vpu_fast_compile{}, device_id{}, num_of_threads{}, cache_dir{}, context{}, enable_opencl_throttling{}, enable_dynamic_shapes{}
559 Пустое тело функции.
```

<a id="sym-289744"></a>

## OrtGetApiBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 601 · prototype

```
ORT_EXPORT const OrtApiBase * ORT_API_CALL OrtGetApiBase(void)
```

Комментарий исходника

```
\brief The Onnxruntime library's entry point to access the C API

Call this to get the a pointer to an ::OrtApiBase
```

<a id="sym-289745"></a>

## OrtApi::OrtErrorCode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 655 · prototype

```
OrtApi::OrtErrorCode(ORT_API_CALL * GetErrorCode)
```

Комментарий исходника

```
\brief Get OrtErrorCode from OrtStatus

\param[in] status
\return OrtErrorCode that \p status was created with
```

<a id="sym-289746"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 676 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnv,OrtLoggingLevel log_severity_level,_In_ const char * logid,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEnv

\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[out] out Returned newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289747"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 689 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnvWithCustomLogger,OrtLoggingFunction logging_function,_In_opt_ void * logger_param,OrtLoggingLevel log_severity_level,_In_ const char * logid,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEnv

\param[in] logging_function A pointer to a logging function.
\param[in] logger_param A pointer to arbitrary data passed as the ::OrtLoggingFunction `param` parameter to
                        `logging_function`.
\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[out] out Returned newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289748"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 699 · prototype

```
OrtApi::ORT_API2_STATUS(EnableTelemetryEvents,_In_ const OrtEnv * env)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable Telemetry

\note Telemetry events are on by default since they are lightweight
\param[in] env

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289749"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 707 · prototype

```
OrtApi::ORT_API2_STATUS(DisableTelemetryEvents,_In_ const OrtEnv * env)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable Telemetry

\see OrtApi::EnableTelemetryEvents
\param[in] env

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289750"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 727 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSession,_In_ const OrtEnv * env,_In_ const ORTCHAR_T * model_path,_In_ const OrtSessionOptions * options,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
TODO: document the path separator convention? '/' vs '\'
TODO: should specify the access characteristics of model_path. Is this read only during the
execution of CreateSession, or does the OrtSession retain a handle to the file/directory
and continue to access throughout the OrtSession lifetime?
What sort of access is needed to model_path : read or read/write?
```

<a id="sym-289751"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 740 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionFromArray,_In_ const OrtEnv * env,_In_ const void * model_data,size_t model_data_length,_In_ const OrtSessionOptions * options,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtSession from memory

\param[in] env
\param[in] model_data
\param[in] model_data_length
\param[in] options
\param[out] out Returned newly created OrtSession. Must be freed with OrtApi::ReleaseSession

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289752"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 761 · prototype

```
OrtApi::ORT_API2_STATUS(Run,_Inout_ OrtSession * session,_In_opt_ const OrtRunOptions * run_options,_In_reads_ (input_len)const char * const * input_names,_In_reads_ (input_len)const OrtValue * const * inputs,size_t input_len,_In_reads_ (output_names_len)const char * const * output_names,size_t output_names_len,_Inout_updates_all_ (output_names_len)OrtValue ** outputs)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Run the model in an ::OrtSession

Will not return until the model run has completed. Multiple threads might be used to run the model based on
the options in the ::OrtSession and settings used when creating the ::OrtEnv

\param[in] session
\param[in] run_options If nullptr, will use a default ::OrtRunOptions
\param[in] input_names Array of null terminated UTF8 encoded strings of the input names
\param[in] inputs Array of ::OrtValue%s of the input values
\param[in] input_len Number of elements in the input_names and inputs arrays
\param[in] output_names Array of null terminated UTF8 encoded strings of the output names
\param[in] output_names_len Number of elements in the output_names and outputs array
\param[out] outputs Array of ::OrtValue%s that the outputs are stored in. This can also be
    an array of nullptr values, in this case ::OrtValue objects will be allocated and pointers
    to them will be set into the `outputs` array.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289753"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 786 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionOptions,_Outptr_ OrtSessionOptions ** options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtSessionOptions object

To use additional providers, you must build ORT with the extra providers enabled. Then call one of these
functions to enable them in the session:<br>
  OrtSessionOptionsAppendExecutionProvider_CPU<br>
  OrtSessionOptionsAppendExecutionProvider_CUDA<br>
  OrtSessionOptionsAppendExecutionProvider_(remaining providers...)<br>
The order they are called indicates the preference order as well. In other words call this method
on your most preferred execution provider first followed by the less preferred ones.
If none are called Ort will use its internal CPU execution provider.

\param[out] options The newly created OrtSessionOptions. Must be freed with OrtApi::ReleaseSessionOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289754"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 795 · prototype

```
OrtApi::ORT_API2_STATUS(SetOptimizedModelFilePath,_Inout_ OrtSessionOptions * options,_In_ const ORTCHAR_T * optimized_model_filepath)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set filepath to save optimized model after graph level transformations

\param[in] options
\param[in] optimized_model_filepath

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289755"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 805 · prototype

```
OrtApi::ORT_API2_STATUS(CloneSessionOptions,_In_ const OrtSessionOptions * in_options,_Outptr_ OrtSessionOptions ** out_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a copy of an existing ::OrtSessionOptions

\param[in] in_options OrtSessionOptions to copy
\param[out] out_options Returned newly created ::OrtSessionOptions. Must be freed with OrtApi::ReleaseSessionOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289756"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 819 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionExecutionMode,_Inout_ OrtSessionOptions * options,ExecutionMode execution_mode)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set execution mode

Controls whether you want to execute operators in your graph sequentially or in parallel. Usually when the model
 has many branches, setting this option to ExecutionMode.ORT_PARALLEL will give you better performance.
 See [docs/ONNX_Runtime_Perf_Tuning.md] for more details.

\param[in] options
\param[in] execution_mode

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289757"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 828 · prototype

```
OrtApi::ORT_API2_STATUS(EnableProfiling,_Inout_ OrtSessionOptions * options,_In_ const ORTCHAR_T * profile_file_prefix)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable profiling for a session

\param[in] options
\param[in] profile_file_prefix

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289758"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 836 · prototype

```
OrtApi::ORT_API2_STATUS(DisableProfiling,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable profiling for a session

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289759"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 851 · prototype

```
OrtApi::ORT_API2_STATUS(EnableMemPattern,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable the memory pattern optimization

The idea is if the input shapes are the same, we could trace the internal memory allocation
and generate a memory pattern for future request. So next time we could just do one allocation
with a big chunk for all the internal memory allocation.
\note Memory pattern optimization is only available when Sequential Execution mode is enabled (see OrtApi::SetSessionExecutionMode)

\see OrtApi::DisableMemPattern

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289760"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 861 · prototype

```
OrtApi::ORT_API2_STATUS(DisableMemPattern,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable the memory pattern optimization

\see OrtApi::EnableMemPattern

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289761"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 871 · prototype

```
OrtApi::ORT_API2_STATUS(EnableCpuMemArena,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable the memory arena on CPU

Arena may pre-allocate memory for future usage.

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289762"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 879 · prototype

```
OrtApi::ORT_API2_STATUS(DisableCpuMemArena,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Disable the memory arena on CPU

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289763"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 888 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionLogId,_Inout_ OrtSessionOptions * options,const char * logid)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set session log id

\param[in] options
\param[in] logid The log identifier.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289764"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 899 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionLogVerbosityLevel,_Inout_ OrtSessionOptions * options,int session_log_verbosity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set session log verbosity level

Applies to session load, initialization, etc

\param[in] options
\param[in] session_log_verbosity_level \snippet{doc} snippets.dox Log Verbosity Level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289765"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 908 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionLogSeverityLevel,_Inout_ OrtSessionOptions * options,int session_log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set session log severity level

\param[in] options
\param[in] session_log_severity_level The log severity level (refer to ::OrtLoggingLevel for possible values).

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289766"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 918 · prototype

```
OrtApi::ORT_API2_STATUS(SetSessionGraphOptimizationLevel,_Inout_ OrtSessionOptions * options,GraphOptimizationLevel graph_optimization_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set the optimization level to apply when loading a graph

Please see https://www.onnxruntime.ai/docs/resources/graph-optimizations.html for an in-depth explanation
\param[in,out] options The session options object
\param[in] graph_optimization_level The optimization level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289767"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 934 · prototype

```
OrtApi::ORT_API2_STATUS(SetIntraOpNumThreads,_Inout_ OrtSessionOptions * options,int intra_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the number of threads used to parallelize the execution within nodes

When running a single node operation, ex. add, this sets the maximum number of threads to use.

\note If built with OpenMP, this has no effect on the number of threads used. In this case
      use the OpenMP env variables to configure the number of intra op num threads.

\param[in] options
\param[in] intra_op_num_threads Number of threads to use<br>
  A value of 0 will use the default number of threads<br>

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289768"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 948 · prototype

```
OrtApi::ORT_API2_STATUS(SetInterOpNumThreads,_Inout_ OrtSessionOptions * options,int inter_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets the number of threads used to parallelize the execution of the graph

If nodes can be run in parallel, this sets the maximum number of threads to use to run them in parallel.

\note If sequential execution is enabled this value is ignored, it acts as if it was set to 1.

\param[in] options
\param[in] inter_op_num_threads Number of threads to use<br>
  A value of 0 will use the default number of threads<br>

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289769"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 961 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCustomOpDomain,_In_ const char * domain,_Outptr_ OrtCustomOpDomain ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a custom op domain

\param[in] domain
\param[out] out Newly created domain. Must be freed with OrtApi::ReleaseCustomOpDomain

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289770"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 972 · prototype

```
OrtApi::ORT_API2_STATUS(CustomOpDomain_Add,_Inout_ OrtCustomOpDomain * custom_op_domain,_In_ const OrtCustomOp * op)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Add a custom op to a custom op domain

\note The OrtCustomOp* pointer must remain valid until the ::OrtCustomOpDomain using it is released

\param[in] custom_op_domain
\param[in] op

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289771"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 987 · prototype

```
OrtApi::ORT_API2_STATUS(AddCustomOpDomain,_Inout_ OrtSessionOptions * options,_In_ OrtCustomOpDomain * custom_op_domain)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Add custom op domain to a session options

\note The OrtCustomOpDomain* must not be deleted until all sessions using it are released

\param[in] options
\param[in] custom_op_domain

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289772"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1005 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterCustomOpsLibrary,_Inout_ OrtSessionOptions * options,_In_ const char * library_path,_Outptr_ void ** library_handle)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\deprecated Use OrtApi::RegisterCustomOpsLibrary_V2.

Registers custom ops from a shared library.

Loads a shared library (dll on windows, so on linux, etc) named 'library_path' and looks for this entry point:
	OrtStatus* RegisterCustomOps(OrtSessionOptions * options, const OrtApiBase* api);
It then passes in the provided session options to this function along with the api base.
The handle to the loaded library is returned in library_handle. It can be freed by the caller after all sessions using the passed in
session options are destroyed, or if an error occurs and it is non null.

\param[in] options
\param[in] library_path
\param[out] library_handle OS specific handle to the loaded library (Use FreeLibrary on Windows, dlclose on Linux, etc.. to unload)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289773"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1022 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetInputCount,_In_ const OrtSession * session,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get input count for a session

This number must also match the number of inputs passed to OrtApi::Run

\see OrtApi::SessionGetInputTypeInfo, OrtApi::SessionGetInputName, OrtApi::Session

\param[in] session
\param[out] out Number of inputs

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289774"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1035 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOutputCount,_In_ const OrtSession * session,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get output count for a session

This number must also match the number of outputs returned by OrtApi::Run

\see OrtApi::SessionGetOutputTypeInfo, OrtApi::SessionGetOutputName, OrtApi::Session

\param[in] session
\param[out] out Number of outputs

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289775"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1046 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOverridableInitializerCount,_In_ const OrtSession * session,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get overridable initializer count

\see OrtApi::SessionGetOverridableInitializerTypeInfo, OrtApi::SessionGetOverridableInitializerName

\param[in] session
\param[in] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289776"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1056 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetInputTypeInfo,_In_ const OrtSession * session,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get input type information

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetInputCount returns (exclusive)
\param[out] type_info Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289777"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1066 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOutputTypeInfo,_In_ const OrtSession * session,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get output type information

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOutputCount returns (exclusive)
\param[out] type_info Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289778"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1076 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOverridableInitializerTypeInfo,_In_ const OrtSession * session,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get overridable initializer type information

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOverridableInitializerCount returns (exclusive)
\param[out] type_info Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289779"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1087 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetInputName,_In_ const OrtSession * session,size_t index,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get input name

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetInputCount returns (exclusive)
\param[in] allocator
\param[out] value Set to a null terminated UTF-8 encoded string allocated using `allocator`. Must be freed using `allocator`.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289780"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1098 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOutputName,_In_ const OrtSession * session,size_t index,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get output name

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOutputCount returns (exclusive)
\param[in] allocator
\param[out] value Set to a null terminated UTF-8 encoded string allocated using `allocator`. Must be freed using `allocator`.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289781"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1109 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetOverridableInitializerName,_In_ const OrtSession * session,size_t index,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get overridable initializer name

\param[in] session
\param[in] index Must be between 0 (inclusive) and what OrtApi::SessionGetOverridableInitializerCount returns (exclusive)
\param[in] allocator
\param[out] value Set to a null terminated UTF-8 encoded string allocated using `allocator`. Must be freed using `allocator`.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289782"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1122 · prototype

```
OrtApi::ORT_API2_STATUS(CreateRunOptions,_Outptr_ OrtRunOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtRunOptions

\param[out] out Returned newly created ::OrtRunOptions. Must be freed with OrtApi::ReleaseRunOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289783"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1133 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetRunLogVerbosityLevel,_Inout_ OrtRunOptions * options,int log_verbosity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set per-run log verbosity level

\see OrtApi::RunOptionsGetRunLogVerbosityLevel

\param[in] options
\param[in] log_verbosity_level \snippet{doc} snippets.dox Log Verbosity Level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289784"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1142 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetRunLogSeverityLevel,_Inout_ OrtRunOptions * options,int log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set per-run log severity level

\see OrtApi::RunOptionsGetRunLogSeverityLevel

\param[in] options
\param[in] log_severity_level The log severity level (refer to ::OrtLoggingLevel for possible values).
```

<a id="sym-289785"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1153 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetRunTag,_Inout_ OrtRunOptions * options,_In_ const char * run_tag)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set per-run tag

This is used in a per-run log identifier.

\see OrtApi::RunOptionsGetRunTag

\param[in] options
\param[in] run_tag The run tag.
```

<a id="sym-289786"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1164 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsGetRunLogVerbosityLevel,_In_ const OrtRunOptions * options,_Out_ int * log_verbosity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get per-run log verbosity level

\see OrtApi::RunOptionsSetRunLogVerbosityLevel

\param[in] options
\param[out] log_verbosity_level \snippet{doc} snippets.dox Log Verbosity Level

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289787"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1174 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsGetRunLogSeverityLevel,_In_ const OrtRunOptions * options,_Out_ int * log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get per-run log severity level

\see OrtApi::RunOptionsSetRunLogSeverityLevel

\param[in] options
\param[out] log_severity_level The log severity level (refer to ::OrtLoggingLevel for possible values).
```

<a id="sym-289788"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1187 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsGetRunTag,_In_ const OrtRunOptions * options,_Out_ const char ** run_tag)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get per-run tag

This is used in a per-run log identifier.

\see OrtApi::RunOptionsSetRunTag

\param[in] options
\param[out] run_tag The run tag.
                    Do not free this value, it is owned by `options`. It will be invalidated if the run tag
                    changes (i.e., with OrtApi::RunOptionsSetRunTag) or `options` is freed.
```

<a id="sym-289789"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1197 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsSetTerminate,_Inout_ OrtRunOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set terminate flag

If a currently executing session needs to be force terminated, this can be called from another thread to force it to fail with an error.

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289790"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1207 · prototype

```
OrtApi::ORT_API2_STATUS(RunOptionsUnsetTerminate,_Inout_ OrtRunOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Clears the terminate flag

Used so the OrtRunOptions instance can be used in a new OrtApi::Run call without it instantly terminating

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289791"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1225 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorAsOrtValue,_Inout_ OrtAllocator * allocator,_In_ const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a tensor

Create a tensor using a supplied ::OrtAllocator

\param[in] allocator
\param[in] shape Pointer to the tensor shape dimensions.
\param[in] shape_len The number of tensor shape dimensions.
\param[in] type
\param[out] out Returns newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289792"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1243 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorWithDataAsOrtValue,_In_ const OrtMemoryInfo * info,_Inout_ void * p_data,size_t p_data_len,_In_ const int64_t * shape,size_t shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a tensor backed by a user supplied buffer

Create a tensor with user's buffer. You can fill the buffer either before calling this function or after.
p_data is owned by caller. ReleaseValue won't release p_data.

\param[in] info Memory description of where the p_data buffer resides (CPU vs GPU etc).
\param[in] p_data Pointer to the data buffer.
\param[in] p_data_len The number of bytes in the data buffer.
\param[in] shape Pointer to the tensor shape dimensions.
\param[in] shape_len The number of tensor shape dimensions.
\param[in] type The data type.
\param[out] out Returns newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289793"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1254 · prototype

```
OrtApi::ORT_API2_STATUS(IsTensor,_In_ const OrtValue * value,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Return if an ::OrtValue is a tensor type

\param[in] value A tensor type (string tensors are not supported)
\param[out] out Set to 1 iff ::OrtValue is a tensor, 0 otherwise

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289794"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1266 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorMutableData,_In_ OrtValue * value,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a pointer to the raw data inside a tensor

Used to read/write/modify the internal tensor data directly.
\note The returned pointer is valid until the \p value is destroyed.

\param[in] value A tensor type (string tensors are not supported)
\param[out] out Filled in with a pointer to the internal storage

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289795"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1276 · prototype

```
OrtApi::ORT_API2_STATUS(FillStringTensor,_Inout_ OrtValue * value,_In_ const char * const * s,size_t s_len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set all strings at once in a string tensor

\param[in,out] value A tensor of type ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
\param[in] s An array of strings. Each string in this array must be null terminated.
\param[in] s_len Count of strings in s (Must match the size of \p value's tensor shape)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289796"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1287 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorDataLength,_In_ const OrtValue * value,_Out_ size_t * len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get total byte length for all strings in a string tensor

Typically used with OrtApi::GetStringTensorContent

\param[in] value A tensor of type ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
\param[out] len Total byte length of all strings (does not include trailing nulls)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289797"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1308 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorContent,_In_ const OrtValue * value,_Out_writes_bytes_all_ (s_len)void * s,size_t s_len,_Out_writes_all_ (offsets_len)size_t * offsets,size_t offsets_len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get all strings from a string tensor

An example of the results:<br>
Given \p value is a string tensor with the strings { "This" "is" "a" "test" }<br>
\p s must have a size of 11 bytes<br>
\p offsets must have 4 elements<br>
After the call, these values will be filled in:<br>
\p s will contain "Thisisatest"<br>
\p offsets will contain { 0, 4, 6, 7 }<br>
The length of the last string is just s_len - offsets[last]

\param[in] value A tensor of type ONNX_TENSOR_ELEMENT_DATA_TYPE_STRING
\param[in] s Buffer to sequentially write all tensor strings to. Each string is NOT null-terminated.
\param[in] s_len Number of bytes of buffer pointed to by \p s (Get it from OrtApi::GetStringTensorDataLength)
\param[out] offsets Array of start offsets into the strings written to \p s
\param[in] offsets_len Number of elements in offsets

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289798"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1322 · prototype

```
OrtApi::ORT_API2_STATUS(CastTypeInfoToTensorInfo,_In_ const OrtTypeInfo * type_info,_Outptr_result_maybenull_ const OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ::OrtTensorTypeAndShapeInfo from an ::OrtTypeInfo

\param[in] type_info
\param[out] out Do not free this value, it will be valid until type_info is freed.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289799"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1332 · prototype

```
OrtApi::ORT_API2_STATUS(GetOnnxTypeFromTypeInfo,_In_ const OrtTypeInfo * type_info,_Out_ enum ONNXType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ::ONNXType from ::OrtTypeInfo

\param[in] type_info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289800"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1344 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorTypeAndShapeInfo,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtTensorTypeAndShapeInfo object

\param[out] out Returns newly created ::OrtTensorTypeAndShapeInfo. Must be freed with OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289801"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1353 · prototype

```
OrtApi::ORT_API2_STATUS(SetTensorElementType,_Inout_ OrtTensorTypeAndShapeInfo * info,enum ONNXTensorElementDataType type)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set element type in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[in] type

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289802"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1363 · prototype

```
OrtApi::ORT_API2_STATUS(SetDimensions,OrtTensorTypeAndShapeInfo * info,_In_ const int64_t * dim_values,size_t dim_count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set shape information in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[in] dim_values Array with `dim_count` elements. Can contain negative values.
\param[in] dim_count Number of elements in `dim_values`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289803"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1374 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorElementType,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ enum ONNXTensorElementDataType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get element type in ::OrtTensorTypeAndShapeInfo

\see OrtApi::SetTensorElementType

\param[in] info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289804"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1386 · prototype

```
OrtApi::ORT_API2_STATUS(GetDimensionsCount,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get dimension count in ::OrtTensorTypeAndShapeInfo

\see OrtApi::GetDimensions

\param[in] info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289805"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1396 · prototype

```
OrtApi::ORT_API2_STATUS(GetDimensions,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ int64_t * dim_values,size_t dim_values_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get dimensions in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[out] dim_values Array with `dim_values_length` elements. On return, filled with the dimensions stored in the ::OrtTensorTypeAndShapeInfo
\param[in] dim_values_length Number of elements in `dim_values`. Use OrtApi::GetDimensionsCount to get this value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289806"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1407 · prototype

```
OrtApi::ORT_API2_STATUS(GetSymbolicDimensions,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_writes_all_ (dim_params_length)const char * dim_params[],size_t dim_params_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get symbolic dimension names in ::OrtTensorTypeAndShapeInfo

\param[in] info
\param[in] dim_params Array with `dim_params_length` elements. On return filled with pointers to null terminated strings of the dimension names
\param[in] dim_params_length Number of elements in `dim_params`. Use OrtApi::GetDimensionsCount to get this value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289807"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1426 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorShapeElementCount,_In_ const OrtTensorTypeAndShapeInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get total number of elements in a tensor shape from an ::OrtTensorTypeAndShapeInfo

Return the number of elements specified by the tensor shape (all dimensions multiplied by each other).
For 0 dimensions, 1 is returned. If any dimension is less than 0, the result is always -1.

Examples:<br>
[] = 1<br>
[1,3,4] = 12<br>
[2,0,4] = 0<br>
[-1,3,4] = -1<br>

\param[in] info
\param[out] out Number of elements

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289808"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1439 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorTypeAndShape,_In_ const OrtValue * value,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get type and shape information from a tensor ::OrtValue

\param[in] value Must be a tensor (not a map/sequence/etc) or will return failure
\param[out] out Newly created ::OrtTensorTypeAndShapeInfo. Must be freed with OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289809"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1448 · prototype

```
OrtApi::ORT_API2_STATUS(GetTypeInfo,_In_ const OrtValue * value,_Outptr_result_maybenull_ OrtTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get type information of an OrtValue

\param[in] value
\param[out] out Newly created ::OrtTypeInfo. Must be freed with OrtApi::ReleaseTypeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289810"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1457 · prototype

```
OrtApi::ORT_API2_STATUS(GetValueType,_In_ const OrtValue * value,_Out_ enum ONNXType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ONNXType of an ::OrtValue

\param[in] value
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289811"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1473 · prototype

```
OrtApi::ORT_API2_STATUS(CreateMemoryInfo,_In_ const char * name,enum OrtAllocatorType type,int id,enum OrtMemType mem_type,_Outptr_ OrtMemoryInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtMemoryInfo

\param[in] name
\param[in] type
\param[in] id
\param[in] mem_type
\param[out] out Newly created ::OrtMemoryInfo. Must be freed with OrtAPi::ReleaseMemoryInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289812"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1486 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCpuMemoryInfo,enum OrtAllocatorType type,enum OrtMemType mem_type,_Outptr_ OrtMemoryInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtMemoryInfo for CPU memory

Special case version of OrtApi::CreateMemoryInfo for CPU based memory. Same as using OrtApi::CreateMemoryInfo with name = "Cpu" and id = 0.

\param[in] type
\param[in] mem_type
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289813"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1499 · prototype

```
OrtApi::ORT_API2_STATUS(CompareMemoryInfo,_In_ const OrtMemoryInfo * info1,_In_ const OrtMemoryInfo * info2,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Compare ::OrtMemoryInfo objects for equality

Compares all settings of each ::OrtMemoryInfo for equality

\param[in] info1
\param[in] info2
\param[out] out Set to 0 if equal, -1 if not equal

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289814"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1508 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetName,_In_ const OrtMemoryInfo * ptr,_Out_ const char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get name from ::OrtMemoryInfo

\param[in] ptr
\param[out] out Writes null terminated string to this pointer. Do NOT free the returned pointer. It is valid for the lifetime of the ::OrtMemoryInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289815"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1512 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetId,_In_ const OrtMemoryInfo * ptr,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the id from ::OrtMemoryInfo
```

<a id="sym-289816"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1516 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetMemType,_In_ const OrtMemoryInfo * ptr,_Out_ OrtMemType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the ::OrtMemType from ::OrtMemoryInfo
```

<a id="sym-289817"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1520 · prototype

```
OrtApi::ORT_API2_STATUS(MemoryInfoGetType,_In_ const OrtMemoryInfo * ptr,_Out_ OrtAllocatorType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the ::OrtAllocatorType from ::OrtMemoryInfo
```

<a id="sym-289818"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1527 · prototype

```
OrtApi::ORT_API2_STATUS(AllocatorAlloc,_Inout_ OrtAllocator * ort_allocator,size_t size,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Calls OrtAllocator::Alloc function
```

<a id="sym-289819"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1529 · prototype

```
OrtApi::ORT_API2_STATUS(AllocatorFree,_Inout_ OrtAllocator * ort_allocator,void * p)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Calls OrtAllocator::Free function
```

<a id="sym-289820"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1531 · prototype

```
OrtApi::ORT_API2_STATUS(AllocatorGetInfo,_In_ const OrtAllocator * ort_allocator,_Outptr_ const struct OrtMemoryInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Calls OrtAllocator::Info function
```

<a id="sym-289821"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1541 · prototype

```
OrtApi::ORT_API2_STATUS(GetAllocatorWithDefaultOptions,_Outptr_ OrtAllocator ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the default allocator

The default allocator is a CPU based, non-arena. Always returns the same pointer to the same default allocator.

\param[out] out Returned value should NOT be freed

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289822"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1558 · prototype

```
OrtApi::ORT_API2_STATUS(AddFreeDimensionOverride,_Inout_ OrtSessionOptions * options,_In_ const char * dim_denotation,_In_ int64_t dim_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Override session symbolic dimensions

Override symbolic dimensions (by specific denotation strings) with actual values if known at session initialization time to enable
optimizations that can take advantage of fixed values (such as memory planning, etc)

\param[in] options
\param[in] dim_denotation
\param[in] dim_value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289823"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1605 · prototype

```
OrtApi::ORT_API2_STATUS(GetValue,_In_ const OrtValue * value,int index,_Inout_ OrtAllocator * allocator,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get non tensor data from an ::OrtValue

If `value` is of type ONNX_TYPE_MAP, you need to retrieve the keys and values
separately. Use index=0 to retrieve keys and index=1 to retrieve values.
If `value` is of type ONNX_TYPE_SEQUENCE, use index to retrieve the index'th element
of the sequence.

\param[in] value
\param[in] index See above for usage based on `value` type
\param[in] allocator Allocator used to allocate ::OrtValue
\param[out] out Created ::OrtValue that holds the element requested. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289824"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1618 · prototype

```
OrtApi::ORT_API2_STATUS(GetValueCount,_In_ const OrtValue * value,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get non tensor value count from an ::OrtValue

If `value` is of type ONNX_TYPE_MAP 2 will always be returned. For ONNX_TYPE_SEQUENCE
the number of elements in the sequence will be returned

\param[in] value
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289825"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1635 · prototype

```
OrtApi::ORT_API2_STATUS(CreateValue,_In_reads_ (num_values)const OrtValue * const * in,size_t num_values,enum ONNXType value_type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create a map or sequence ::OrtValue

To construct a map (ONNX_TYPE_MAP), use num_values = 2 and `in` should be an array of 2 ::OrtValue%s
representing keys and values.<br>

To construct a sequence (ONNX_TYPE_SEQUENCE), use num_values = N where N is the number of the elements in the
sequence. 'in' should be an array of N ::OrtValue%s.

\param[in] in See above for details
\param[in] num_values
\param[in] value_type Must be either ONNX_TYPE_MAP or ONNX_TYPE_SEQUENCE
\param[out] out Newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289826"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1660 · prototype

```
OrtApi::ORT_API2_STATUS(CreateOpaqueValue,_In_z_ const char * domain_name,_In_z_ const char * type_name,_In_ const void * data_container,size_t data_container_size,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an opaque (custom user defined type) ::OrtValue

Constructs an ::OrtValue that contains a value of non-standard type created for
experiments or while awaiting standardization. ::OrtValue in this case would contain
an internal representation of the Opaque type. Opaque types are distinguished from
each other by two strings 1) domain and 2) type name. The combination of the two
must be unique, so the type representation is properly identified internally. The combination
must be properly registered from within ORT at both compile/run time or by another API.

To construct the ::OrtValue pass domain and type names, also a pointer to a data container
the type of which must be known to both ORT and the client program. That data container may or may
not match the internal representation of the Opaque type. The sizeof(data_container) is passed for
verification purposes.

\param[in] domain_name Null terminated string of the domain name
\param[in] type_name Null terminated string of the type name
\param[in] data_container User pointer Data to populate ::OrtValue
\param[in] data_container_size Size in bytes of what `data_container` points to
\param[out] out Newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289827"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1677 · prototype

```
OrtApi::ORT_API2_STATUS(GetOpaqueValue,_In_ const char * domain_name,_In_ const char * type_name,_In_ const OrtValue * in,_Out_ void * data_container,size_t data_container_size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get internal data from an opaque (custom user defined type) ::OrtValue

Copies internal data from an opaque value into a user provided buffer

\see OrtApi::CreateOpaqueValue

\param[in] domain_name Null terminated string of the domain name
\param[in] type_name Null terminated string of the type name
\param[in] in The opaque ::OrtValue
\param[out] data_container Buffer to copy data into
\param[out] data_container_size Size in bytes of the buffer pointed to by data_container. Must match the size of the internal buffer.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289828"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1693 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_float,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ float * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a float stored as an attribute in the graph node

\param[in] info ::OrtKernelInfo instance
\param[in] name Null terminated string of the name of the attribute
\param[out] out Pointer to memory where the attribute will be stored

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289829"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1704 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_int64,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ int64_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch a 64-bit int stored as an attribute in the graph node

\param[in] info ::OrtKernelInfo instance
\param[in] name Null terminated string of the name of the attribute
\param[out] out Pointer to memory where the attribute will be stored

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289830"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1727 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_string,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch a string stored as an attribute in the graph node

If `out` is nullptr, the value of `size` is set to the true size of the string
attribute, and a success status is returned.

If the `size` parameter is greater than or equal to the actual string attribute's size,
the value of `size` is set to the true size of the string attribute, the provided memory
is filled with the attribute's contents, and a success status is returned.

If the `size` parameter is less than the actual string attribute's size and `out`
is not nullptr, the value of `size` is set to the true size of the string attribute
and a failure status is returned.)

\param[in] info ::OrtKernelInfo instance
\param[in] name Null terminated string of the name of the attribute
\param[out] out Pointer to memory where the attribute will be stored
\param[in,out] size See above comments for details

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289831"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1739 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetInputCount,_In_ const OrtKernelContext * context,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get the input count of a kernel

\see ::OrtCustomOp
```

<a id="sym-289832"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1745 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetOutputCount,_In_ const OrtKernelContext * context,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get the output count of a kernel

\see ::OrtCustomOp
```

<a id="sym-289833"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1751 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetInput,_In_ const OrtKernelContext * context,_In_ size_t index,_Out_ const OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get an input of a kernel

\see ::OrtCustomOp
```

<a id="sym-289834"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1758 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetOutput,_Inout_ OrtKernelContext * context,_In_ size_t index,_In_ const int64_t * dim_values,size_t dim_count,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, get an output of a kernel

\see ::OrtCustomOp
```

<a id="sym-289835"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1764 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Env)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtEnv
@{
```

<a id="sym-289836"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1768 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Status)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtStatus
@{
```

<a id="sym-289837"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1772 · prototype

```
OrtApi::ORT_CLASS_RELEASE(MemoryInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtMemoryInfo
@{
```

<a id="sym-289838"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1776 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Session)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtSession
@{
```

<a id="sym-289839"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1780 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Value)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtValue
@{
```

<a id="sym-289840"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1784 · prototype

```
OrtApi::ORT_CLASS_RELEASE(RunOptions)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtRunOptions
@{
```

<a id="sym-289841"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1788 · prototype

```
OrtApi::ORT_CLASS_RELEASE(TypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtTypeInfo
@{
```

<a id="sym-289842"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1792 · prototype

```
OrtApi::ORT_CLASS_RELEASE(TensorTypeAndShapeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtTensorTypeAndShapeInfo
@{
```

<a id="sym-289843"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1796 · prototype

```
OrtApi::ORT_CLASS_RELEASE(SessionOptions)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtSessionOptions
@{
```

<a id="sym-289844"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1800 · prototype

```
OrtApi::ORT_CLASS_RELEASE(CustomOpDomain)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtCustomOpDomain
@{
```

<a id="sym-289845"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1818 · prototype

```
OrtApi::ORT_API2_STATUS(GetDenotationFromTypeInfo,_In_ const OrtTypeInfo * type_info,_Out_ const char ** const denotation,_Out_ size_t * len)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get denotation from type information

Augments ::OrtTypeInfo to return denotations on the type.

This is used by WinML to determine if an input/output is intended to be an Image or a Tensor.

\param[in] type_info
\param[out] denotation Pointer to the null terminated denotation string is written to this pointer. This pointer is valid until the object is destroyed or the name is changed, do not free.
\param[out] len Length in bytes of the string returned in `denotation`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289846"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1833 · prototype

```
OrtApi::ORT_API2_STATUS(CastTypeInfoToMapTypeInfo,_In_ const OrtTypeInfo * type_info,_Outptr_result_maybenull_ const OrtMapTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get detailed map information from an ::OrtTypeInfo

This augments ::OrtTypeInfo to return an ::OrtMapTypeInfo when the type is a map.
The OrtMapTypeInfo has additional information about the map's key type and value type.

This is used by WinML to support model reflection APIs.

\param[out] type_info
\param[out] out A pointer to the ::OrtMapTypeInfo. Do not free this value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289847"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1848 · prototype

```
OrtApi::ORT_API2_STATUS(CastTypeInfoToSequenceTypeInfo,_In_ const OrtTypeInfo * type_info,_Outptr_result_maybenull_ const OrtSequenceTypeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Cast ::OrtTypeInfo to an ::OrtSequenceTypeInfo

This api augments ::OrtTypeInfo to return an ::OrtSequenceTypeInfo when the type is a sequence.
The ::OrtSequenceTypeInfo has additional information about the sequence's element type.

This is used by WinML to support model reflection APIs.

\param[in] type_info
\param[out] out A pointer to the OrtSequenceTypeInfo. Do not free this value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289848"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1866 · prototype

```
OrtApi::ORT_API2_STATUS(GetMapKeyType,_In_ const OrtMapTypeInfo * map_type_info,_Out_ enum ONNXTensorElementDataType * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get key type from an ::OrtMapTypeInfo

Key types are restricted to being scalar types.

This is used by WinML to support model reflection APIs.

\param[in] map_type_info
\param[out] out

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289849"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1875 · prototype

```
OrtApi::ORT_API2_STATUS(GetMapValueType,_In_ const OrtMapTypeInfo * map_type_info,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the value type from an ::OrtMapTypeInfo

\param[in] map_type_info
\param[out] type_info

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289850"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1890 · prototype

```
OrtApi::ORT_API2_STATUS(GetSequenceElementType,_In_ const OrtSequenceTypeInfo * sequence_type_info,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get element type from an ::OrtSequenceTypeInfo

This is used by WinML to support model reflection APIs.

\param[in] sequence_type_info
\param[out] type_info

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289851"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1896 · prototype

```
OrtApi::ORT_CLASS_RELEASE(MapTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtMapTypeInfo
@{
```

<a id="sym-289852"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1900 · prototype

```
OrtApi::ORT_CLASS_RELEASE(SequenceTypeInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
@}
\name OrtSequenceTypeInfo
@{
```

<a id="sym-289853"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1916 · prototype

```
OrtApi::ORT_API2_STATUS(SessionEndProfiling,_In_ OrtSession * session,_Inout_ OrtAllocator * allocator,_Outptr_ char ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief End profiling and return filename of the profile data

Profiling is turned on through OrtApi::EnableProfiling

\param[in] session
\param[in] allocator
\param[out] out Null terminated string of the filename, allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289854"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1925 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetModelMetadata,_In_ const OrtSession * session,_Outptr_ OrtModelMetadata ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get ::OrtModelMetadata from an ::OrtSession

\param[in] session
\param[out] out Newly created ::OrtModelMetadata. Must be freed using OrtApi::ReleaseModelMetadata

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289855"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1939 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetProducerName,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `producer name` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289856"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1950 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetGraphName,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `graph name` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289857"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1961 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetDomain,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `domain` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289858"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1972 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetDescription,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get `description` from an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289859"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1985 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataLookupCustomMetadataMap,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_In_ const char * key,_Outptr_result_maybenull_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Return data for a key in the custom metadata map in an ::OrtModelMetadata

\param[in] model_metadata
\param[in] allocator
\param[in] key Null terminated string
\param[out] value Set to a null terminated string allocated using `allocator`. Must be freed using `allocator`
`value` will be set to nullptr if the given key is not found in the custom metadata map.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289860"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1995 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetVersion,_In_ const OrtModelMetadata * model_metadata,_Out_ int64_t * value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get version number from an ::OrtModelMetadata

\param[in] model_metadata
\param[out] value Set to the version number

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289861"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 1997 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ModelMetadata)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-289862"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2016 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnvWithGlobalThreadPools,OrtLoggingLevel log_severity_level,_In_ const char * logid,_In_ const OrtThreadingOptions * tp_options,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtEnv

Create an environment with global threadpools that will be shared across sessions.
Use this in conjunction with OrtApi::DisablePerSessionThreads or else the session will use
its own thread pools.

\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[in] tp_options
\param[out] out Returned newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289863"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2032 · prototype

```
OrtApi::ORT_API2_STATUS(DisablePerSessionThreads,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Use global thread pool on a session

Disable using per session thread pool and use the shared global threadpool.
This should be used in conjunction with OrtApi::CreateEnvWithGlobalThreadPools.

\param[in] options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289864"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2043 · prototype

```
OrtApi::ORT_API2_STATUS(CreateThreadingOptions,_Outptr_ OrtThreadingOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtThreadingOptions

\param[out] out Newly created ::OrtThreadingOptions. Must be freed with OrtApi::ReleaseThreadingOptions
\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289865"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2045 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ThreadingOptions)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-289866"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2062 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetCustomMetadataMapKeys,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_result_buffer_maybenull_ (* num_keys)char *** keys,_Out_ int64_t * num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\param[in] model_metadata
\param[in] allocator
\param[out] keys Array of null terminated strings (array count = num_keys) allocated using `allocator`.
 The strings and the pointer array must be freed using `allocator`
 `keys` will be set to nullptr if the custom metadata map is empty.
\param[out] num_keys Set to the number of elements in the `keys` array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289867"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2076 · prototype

```
OrtApi::ORT_API2_STATUS(AddFreeDimensionOverrideByName,_Inout_ OrtSessionOptions * options,_In_ const char * dim_name,_In_ int64_t dim_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Override symbolic dimensions (by specific name strings) with actual values
if known at session initialization time to enable optimizations that can
take advantage of fixed values (such as memory planning, etc)
```

<a id="sym-289868"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2095 · prototype

```
OrtApi::ORT_API2_STATUS(GetAvailableProviders,_Outptr_ char *** out_ptr,_Out_ int * provider_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the names of all available providers

\note The providers in the list are not guaranteed to be usable. They may fail to load due to missing system dependencies.
   For example, if the CUDA/cuDNN libraries are not installed, the CUDA provider will report an error when it is added to the session options.

\param[out] out_ptr Set to a pointer to an array of null terminated strings of the available providers. The entries and the
   array itself must be freed using OrtApi::ReleaseAvailableProviders
\param[out] provider_length Set to the number of entries in the `out_ptr` array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289869"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2104 · prototype

```
OrtApi::ORT_API2_STATUS(ReleaseAvailableProviders,_In_ char ** ptr,_In_ int providers_length)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Release data from OrtApi::GetAvailableProviders

\param[in] ptr The `out_ptr` result from OrtApi::GetAvailableProviders.
\param[in] providers_length The `provider_length` result from OrtApi::GetAvailableProviders

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289870"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2119 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorElementLength,_In_ const OrtValue * value,size_t index,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the length of a single string in a string tensor

\param[in] value A string tensor
\param[in] index Index of the string in the tensor
\param[out] out Set to number of bytes of the string element

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289871"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2130 · prototype

```
OrtApi::ORT_API2_STATUS(GetStringTensorElement,_In_ const OrtValue * value,size_t s_len,size_t index,_Out_writes_bytes_all_ (s_len)void * s)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a single string from a string tensor

\param[in] value A string tensor
\param[in] s_len Number of bytes in the `s` buffer. Must match the value returned by OrtApi::GetStringTensorElementLength.
\param[in] index Index of the string in the tensor
\param[out] s The string element contents in UTF-8 encoding. The string is NOT null-terminated.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289872"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2140 · prototype

```
OrtApi::ORT_API2_STATUS(FillStringTensorElement,_Inout_ OrtValue * value,_In_ const char * s,size_t index)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set a single string in a string tensor

\param[in] value A string tensor
\param[in] s A null terminated UTF-8 encoded string
\param[in] index Index of the string in the tensor to set

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289873"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2158 · prototype

```
OrtApi::ORT_API2_STATUS(AddSessionConfigEntry,_Inout_ OrtSessionOptions * options,_In_z_ const char * config_key,_In_z_ const char * config_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set a session configuration entry as a pair of strings

If a configuration with same key exists, this will overwrite the configuration with the given config_value.

The config_key and the format of config_value are defined in onnxruntime_session_options_config_keys.h

\param[in] options
\param[in] config_key A null terminated string representation of the config key
\param[in] config_value A null terminated string representation of the config value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289874"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2173 · prototype

```
OrtApi::ORT_API2_STATUS(CreateAllocator,_In_ const OrtSession * session,_In_ const OrtMemoryInfo * mem_info,_Outptr_ OrtAllocator ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an allocator for an ::OrtSession following an ::OrtMemoryInfo

\param[in] session
\param[in] mem_info valid ::OrtMemoryInfo instance
\param[out] out Newly created ::OrtAllocator. Must be freed with OrtApi::ReleaseAllocator

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289875"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2178 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Allocator)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an ::OrtAllocator obtained from OrtApi::CreateAllocator
```

<a id="sym-289876"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2194 · prototype

```
OrtApi::ORT_API2_STATUS(RunWithBinding,_Inout_ OrtSession * session,_In_ const OrtRunOptions * run_options,_In_ const OrtIoBinding * binding_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Run a model using Io Bindings for the inputs & outputs

\see OrtApi::Run

\param[in] session
\param[in] run_options
\param[in] binding_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289877"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2207 · prototype

```
OrtApi::ORT_API2_STATUS(CreateIoBinding,_Inout_ OrtSession * session,_Outptr_ OrtIoBinding ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtIoBinding instance

An IoBinding object allows one to bind pre-allocated ::OrtValue%s to input names.
Thus if you want to use a raw on device buffer as input or output you can avoid
extra copy during runtime.

\param[in] session
\param[out] out Newly created ::OrtIoBinding. Must be freed with OrtApi::ReleaseIoBinding

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289878"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2215 · prototype

```
OrtApi::ORT_CLASS_RELEASE(IoBinding)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release an ::OrtIoBinding obtained from OrtApi::CreateIoBinding
```

<a id="sym-289879"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2227 · prototype

```
OrtApi::ORT_API2_STATUS(BindInput,_Inout_ OrtIoBinding * binding_ptr,_In_ const char * name,_In_ const OrtValue * val_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Bind an ::OrtValue to an ::OrtIoBinding input

When using OrtApi::RunWithBinding this value is used for the named input

\param[in] binding_ptr
\param[in] name Name for the model input
\param[in] val_ptr ::OrtValue of Tensor type.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289880"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2239 · prototype

```
OrtApi::ORT_API2_STATUS(BindOutput,_Inout_ OrtIoBinding * binding_ptr,_In_ const char * name,_In_ const OrtValue * val_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Bind an ::OrtValue to an ::OrtIoBinding output

When using OrtApi::RunWithBinding this value is used for the named output

\param[in] binding_ptr
\param[in] name Null terminated string of the model output name
\param[in] val_ptr ::OrtValue of Tensor type.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289881"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2256 · prototype

```
OrtApi::ORT_API2_STATUS(BindOutputToDevice,_Inout_ OrtIoBinding * binding_ptr,_In_ const char * name,_In_ const OrtMemoryInfo * mem_info_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Bind an ::OrtIoBinding output to a device

Binds the ::OrtValue to a device which is specified by ::OrtMemoryInfo.
You can either create an instance of ::OrtMemoryInfo with a device id or obtain one from the allocator that you have created/are using
This is useful when one or more outputs have dynamic shapes and, it is hard to pre-allocate and bind a chunk of
memory within ::OrtValue ahead of time.

\see OrtApi::RunWithBinding

\param[in] binding_ptr
\param[in] name Null terminated string of the device name
\param[in] mem_info_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289882"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2275 · prototype

```
OrtApi::ORT_API2_STATUS(GetBoundOutputNames,_In_ const OrtIoBinding * binding_ptr,_In_ OrtAllocator * allocator,_Out_ char ** buffer,_Out_writes_all_ (count)size_t ** lengths,_Out_ size_t * count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the names of an ::OrtIoBinding's outputs

Returns the names of the outputs in the order they were bound. This is useful after running the model
with bound outputs because the returned names are in order in which output ::OrtValue are returned. This is useful if
the order of outputs and their names is not known.

\param[in] binding_ptr
\param[in] allocator Allocator used to allocate continuous buffers for output strings and lengths.
\param[out] buffer Returns an array of non-null terminated UTF-8 strings. The number of strings stored is returned in the count parameter.
  This buffer is allocated using `allocator` and must be freed using it.
\param[out] lengths Returns an array of `count` lengths of the strings returned in `buffer`
  This buffer is allocated using `allocator` and must be freed using it.
\param[out] count Number of strings returned. If `binding_ptr` has no bound outputs, zero is returned,
             no memory allocation is performed and buffer and lengths are set to nullptr.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289883"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2295 · prototype

```
OrtApi::ORT_API2_STATUS(GetBoundOutputValues,_In_ const OrtIoBinding * binding_ptr,_In_ OrtAllocator * allocator,_Out_writes_all_ (output_count)OrtValue *** output,_Out_ size_t * output_count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the output ::OrtValue objects from an ::OrtIoBinding

Returns an array of pointers to individually allocated ::OrtValue%s that contain results of a model execution with OrtApi::RunWithBinding
The array contains the same number of ::OrtValue%s and they are in the same order as they were bound with OrtApi::BindOutput
or OrtApi::BindOutputToDevice.

The returned ::OrtValue%s must be released using OrtApi::ReleaseValue after they are no longer needed.
The array is allocated using the specified instance of the allocator and must be freed using the same allocator after
all the ::OrtValue%s contained therein are individually released.

\param[in] binding_ptr
\param[in] allocator Allocator used to allocate output array
\param[out] output Set to the allocated array of allocated ::OrtValue outputs. Set to nullptr if there are 0 outputs.
\param[out] output_count Set to number of ::OrtValue%s returned

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289884"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2324 · prototype

```
OrtApi::ORT_API2_STATUS(TensorAt,_Inout_ OrtValue * value,const int64_t * location_values,size_t location_values_count,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Direct memory access to a specified tensor element

For example, given a tensor with shape of [3,224,224], a pointer to the element at location [2,150,128] can be retrieved

This function only works for numeric type tensors (No strings, etc).
This is a no-copy method whose returned pointer is valid until the passed in ::OrtValue is free'd.

\param[in] value
\param[in] location_values Pointer to an array of index values that specify an element's location relative to its shape
\param[in] location_values_count Number of elements in location_values. Must match the number of elements in the tensor's shape.
\param[out] out Set to a pointer to the element specified

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289885"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2344 · prototype

```
OrtApi::ORT_API2_STATUS(CreateAndRegisterAllocator,_Inout_ OrtEnv * env,_In_ const OrtMemoryInfo * mem_info,_In_ const OrtArenaCfg * arena_cfg)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an allocator and register it with the ::OrtEnv

Enables sharing the allocator between multiple sessions that use the same env instance.
Lifetime of the created allocator will be valid for the duration of the environment.
Returns an error if an allocator with the same ::OrtMemoryInfo is already registered.

See https://onnxruntime.ai/docs/reference/api/c-api.html for details.

\param[in] env ::OrtEnv instance
\param[in] mem_info
\param[in] arena_cfg Pass nullptr for defaults

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289886"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2358 · prototype

```
OrtApi::ORT_API2_STATUS(SetLanguageProjection,_In_ const OrtEnv * ort_env,_In_ OrtLanguageProjection projection)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set language projection

Set the language projection for collecting telemetry data when Env is created.

The default is ORT_PROJECTION_C, which means it will classify the language not in the list to C also.

\param[in] ort_env
\param[in] projection

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289887"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2373 · prototype

```
OrtApi::ORT_API2_STATUS(SessionGetProfilingStartTimeNs,_In_ const OrtSession * session,_Outptr_ uint64_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Return the time that profiling was started

\note The timer precision varies per platform. On Windows and MacOS, the precision will be ~100ns

\param[in] session
\param[out] out nanoseconds of profiling's start time

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289888"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2390 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalIntraOpNumThreads,_Inout_ OrtThreadingOptions * tp_options,int intra_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set global intra-op thread count

This configures the global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools

\param[in] tp_options
\param[in] intra_op_num_threads Number of threads, special values:<br>
   0 = Use default thread count<br>
   1 = The invoking thread will be used; no threads will be created in the thread pool.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289889"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2403 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalInterOpNumThreads,_Inout_ OrtThreadingOptions * tp_options,int inter_op_num_threads)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set global inter-op thread count

This configures the global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools

\param[in] tp_options
\param[in] inter_op_num_threads Number of threads, special values:<br>
   0 = Use default thread count<br>
   1 = The invoking thread will be used; no threads will be created in the thread pool.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289890"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2418 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalSpinControl,_Inout_ OrtThreadingOptions * tp_options,int allow_spinning)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set global spin control options

This will configure the global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools.
Allow spinning of thread pools when their queues are empty. This will set the value for both
inter_op and intra_op threadpools.

\param[in] tp_options
\param[in] allow_spinning Valid values are 0 or 1.<br>
  0 = It won't spin (recommended if CPU usage is high)<br>
  1 = Threadpool will spin to wait for queue to become non-empty

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289891"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2438 · prototype

```
OrtApi::ORT_API2_STATUS(AddInitializer,_Inout_ OrtSessionOptions * options,_In_z_ const char * name,_In_ const OrtValue * val)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Add a pre-allocated initializer to a session

If a model contains an initializer with a name that is same as the name passed to this call,
ORT will use this initializer instance instead of deserializing one from the model file. This
is useful when you want to share the same initializer across sessions.

\param[in] options
\param[in] name Null terminated string of the initializer name
\param[in] val ::OrtValue containing the initializer. Its lifetime and the underlying initializer buffer must be
  managed by the user (created using the OrtApi::CreateTensorWithDataAsOrtValue) and it must outlive the session object
  to which it is added.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289892"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2460 · prototype

```
OrtApi::ORT_API2_STATUS(CreateEnvWithCustomLoggerAndGlobalThreadPools,OrtLoggingFunction logging_function,_In_opt_ void * logger_param,OrtLoggingLevel log_severity_level,_In_ const char * logid,_In_ const struct OrtThreadingOptions * tp_options,_Outptr_ OrtEnv ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Create a custom environment with global threadpools and logger that will be shared across sessions.
Use this in conjunction with OrtApi::DisablePerSessionThreads or else the session will use
its own thread pools.

\param[in] logging_function A pointer to a logging function.
\param[in] logger_param A pointer to arbitrary data passed as the ::OrtLoggingFunction `param` parameter to
                        `logging_function`.
\param[in] log_severity_level The log severity level.
\param[in] logid The log identifier.
\param[in] tp_options
\param[out] out Newly created OrtEnv. Must be freed with OrtApi::ReleaseEnv

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289893"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2476 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_CUDA,_In_ OrtSessionOptions * options,_In_ const OrtCUDAProviderOptions * cuda_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append CUDA provider to session options

If CUDA is not available (due to a non CUDA enabled build, or if CUDA is not installed on the system), this function will return failure.

\param[in] options
\param[in] cuda_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289894"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2488 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_ROCM,_In_ OrtSessionOptions * options,_In_ const OrtROCMProviderOptions * rocm_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append ROCM execution provider to the session options

If ROCM is not available (due to a non ROCM enabled build, or if ROCM is not installed on the system), this function will return failure.

\param[in] options
\param[in] rocm_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289895"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2500 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_OpenVINO,_In_ OrtSessionOptions * options,_In_ const OrtOpenVINOProviderOptions * provider_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append OpenVINO execution provider to the session options

If OpenVINO is not available (due to a non OpenVINO enabled build, or if OpenVINO is not installed on the system), this function will fail.

\param[in] options
\param[in] provider_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289896"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2517 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalDenormalAsZero,_Inout_ OrtThreadingOptions * tp_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set threading flush-to-zero and denormal-as-zero

Sets global thread pool options to be used in the call to OrtApi::CreateEnvWithGlobalThreadPools.
Flush-to-zero and denormal-as-zero are applied to threads in both intra and inter global thread pool.
\note This option is not needed if the models used have no denormals. Having no denormals is recommended as this option may hurt model accuracy.

\param[in] tp_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289897"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2535 · prototype

```
OrtApi::ORT_API2_STATUS(CreateArenaCfg,_In_ size_t max_mem,int arena_extend_strategy,int initial_chunk_size_bytes,int max_dead_bytes_per_chunk,_Outptr_ OrtArenaCfg ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\deprecated Use OrtApi::CreateArenaCfgV2

This will create the configuration of an arena that can eventually be used to define an arena based allocator's behavior

\param[in] max_mem Use 0 to allow ORT to choose the default
\param[in] arena_extend_strategy Use -1 to allow ORT to choose the default, 0 = kNextPowerOfTwo, 1 = kSameAsRequested
\param[in] initial_chunk_size_bytes Use -1 to allow ORT to choose the default
\param[in] max_dead_bytes_per_chunk Use -1 to allow ORT to choose the default
\param[in] out A pointer to an OrtArenaCfg instance

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289898"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2538 · prototype

```
OrtApi::ORT_CLASS_RELEASE(ArenaCfg)
```

[Одноимённые определения макроса](macros.md#macro-1615)

<a id="sym-289899"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2555 · prototype

```
OrtApi::ORT_API2_STATUS(ModelMetadataGetGraphDescription,_In_ const OrtModelMetadata * model_metadata,_Inout_ OrtAllocator * allocator,_Outptr_ char ** value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Use this to obtain the description of the graph present in the model
(doc_string field of the GraphProto message within the ModelProto message).
If it doesn't exist, an empty string will be returned.

\param[in] model_metadata An instance of ::OrtModelMetadata
\param[in] allocator Allocator used to allocate the string that will be returned back
\param[out] value Set to a null terminated string allocated using `allocator`.  The caller is responsible for freeing it using `allocator`

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289900"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2571 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_TensorRT,_In_ OrtSessionOptions * options,_In_ const OrtTensorRTProviderOptions * tensorrt_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append TensorRT provider to session options

If TensorRT is not available (due to a non TensorRT enabled build, or if TensorRT is not installed on the system), this function will return failure.

\param[in] options
\param[in] tensorrt_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289901"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2588 · prototype

```
OrtApi::ORT_API2_STATUS(SetCurrentGpuDeviceId,_In_ int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set current GPU device ID

Set the current device id of the GPU execution provider (CUDA/tensorrt/rocm). The device id should be less
than the total number of devices available. This is only useful when multiple-GPUs are installed and it is
required to restrict execution to a single GPU.

\param[in] device_id

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289902"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2600 · prototype

```
OrtApi::ORT_API2_STATUS(GetCurrentGpuDeviceId,_In_ int * device_id)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get current GPU device ID

Get the current device id of the GPU execution provider (CUDA/tensorrt/rocm).

\see OrtApi::SetCurrentGpuDeviceId

\param[out] device_id

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289903"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2629 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttributeArray_float,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ float * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch an array of int64_t values stored as an attribute in the graph node


If `out` is nullptr, the value of `size` is set to the true size of the attribute
array's size, and a success status is returned.

If the `size` parameter is greater than or equal to the actual attribute array's size,
the value of `size` is set to the true size of the attribute array's size,
the provided memory is filled with the attribute's contents,
and a success status is returned.

If the `size` parameter is less than the actual attribute array's size and `out`
is not nullptr, the value of `size` is set to the true size of the attribute array's size
and a failure status is returned.)

\param[in] info instance
\param[in] name name of the attribute to be parsed
\param[out] out pointer to memory where the attribute's contents are to be stored
\param[in, out] size actual size of attribute array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289904"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2653 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttributeArray_int64,_In_ const OrtKernelInfo * info,_In_ const char * name,_Out_ int64_t * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Fetch an array of int64_t values stored as an attribute in the graph node

If `out` is nullptr, the value of `size` is set to the true size of the attribute
array's size, and a success status is returned.

If the `size` parameter is greater than or equal to the actual attribute array's size,
the value of `size` is set to the true size of the attribute array's size,
the provided memory is filled with the attribute's contents,
and a success status is returned.

If the `size` parameter is less than the actual attribute array's size and `out`
is not nullptr, the value of `size` is set to the true size of the attribute array's size
and a failure status is returned.)

\param[in] info instance
\param[in] name name of the attribute to be parsed
\param[out] out pointer to memory where the attribute's contents are to be stored
\param[in, out] size actual size of attribute array

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289905"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2687 · prototype

```
OrtApi::ORT_API2_STATUS(CreateArenaCfgV2,_In_reads_ (num_keys)const char * const * arena_config_keys,_In_reads_ (num_keys)const size_t * arena_config_values,_In_ size_t num_keys,_Outptr_ OrtArenaCfg ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtArenaCfg

Create the configuration of an arena that can eventually be used to define an arena based allocator's behavior.

Supported keys are (See https://onnxruntime.ai/docs/reference/api/c-api.html for details on what the
following parameters mean and how to choose these values.):
"max_mem": Maximum memory that can be allocated by the arena based allocator.
 Use 0 for ORT to pick the best value. Default is 0.
"arena_extend_strategy": 0 = kNextPowerOfTwo, 1 = kSameAsRequested.
 Use -1 to allow ORT to choose the default.
"initial_chunk_size_bytes": (Possible) Size of the first allocation in the arena.
 Only relevant if arena strategy is `kNextPowerOfTwo`. Use -1 to allow ORT to choose the default.
 Ultimately, the first allocation size is determined by the allocation memory request.
"max_dead_bytes_per_chunk": Threshold of unused memory in an allocated chunk of arena memory after
 crossing which the current chunk is chunked into 2.
"initial_growth_chunk_size_bytes": (Possible) Size of the second allocation in the arena.
 Only relevant if arena strategy is `kNextPowerOfTwo`. Use -1 to allow ORT to choose the default.
 Ultimately, the allocation size is determined by the allocation memory request.
 Further allocation sizes are governed by the arena extend strategy.

\param[in] arena_config_keys Keys to configure the arena
\param[in] arena_config_values Values to configure the arena
\param[in] num_keys Number of keys in `arena_config_keys` and `arena_config_values`
\param[out] out Newly created ::OrtArenaCfg. Must be freed with OrtApi::ReleaseArenaCfg

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289906"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2707 · prototype

```
OrtApi::ORT_API2_STATUS(AddRunConfigEntry,_Inout_ OrtRunOptions * options,_In_z_ const char * config_key,_In_z_ const char * config_value)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set a single run configuration entry as a pair of strings

If a configuration with same key exists, this will overwrite the configuration with the given config_value

The config_key and the format of config_value are defined in onnxruntime_run_options_config_keys.h

\param[in] options
\param[in] config_key A null terminated string representation of the config key
\param[in] config_value  A null terminated string representation of the config value

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289907"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2726 · prototype

```
OrtApi::ORT_API2_STATUS(CreatePrepackedWeightsContainer,_Outptr_ OrtPrepackedWeightsContainer ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtPrepackedWeightsContainer

This container will hold pre-packed buffers of shared initializers for sharing between sessions
(i.e.) if there are shared initializers that can be shared between sessions, the pre-packed buffers
of these (if any) may possibly be shared to provide memory footprint savings. Pass this container
to sessions that you would like to share pre-packed buffers of shared initializers at session
creation time.

 \param[out] out Newly created ::OrtPrepackedWeightsContainer. Must be freed with OrtApi::ReleasePrepackedWeightsContainer

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289908"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2732 · prototype

```
OrtApi::ORT_CLASS_RELEASE(PrepackedWeightsContainer)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief Release OrtPrepackedWeightsContainer instance

\note instance must not be released until the sessions using it are released
```

<a id="sym-289909"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2755 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionWithPrepackedWeightsContainer,_In_ const OrtEnv * env,_In_ const ORTCHAR_T * model_path,_In_ const OrtSessionOptions * options,_Inout_ OrtPrepackedWeightsContainer * prepacked_weights_container,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create session with prepacked weights container

Same functionality offered by OrtApi::CreateSession except that a container that contains
pre-packed weights' buffers is written into/read from by the created session.
This is useful when used in conjunction with OrtApi::AddInitializer which injects
shared initializer info into sessions. Wherever possible, the pre-packed versions of these
shared initializers are cached in this container so that multiple sessions can just re-use
these instead of duplicating these in memory.

\param[in] env OrtEnv instance instance
\param[in] model_path Null terminated string of the path (wchar on Windows, char otherwise)
\param[in] options
\param[in] prepacked_weights_container
\param[out] out Newly created ::OrtSession. Must be freed with OrtApi::ReleaseSession

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289910"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2777 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSessionFromArrayWithPrepackedWeightsContainer,_In_ const OrtEnv * env,_In_ const void * model_data,size_t model_data_length,_In_ const OrtSessionOptions * options,_Inout_ OrtPrepackedWeightsContainer * prepacked_weights_container,_Outptr_ OrtSession ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create session from memory with prepacked weights container

Same functionality offered by OrtApi::CreateSessionFromArray except that a container that contains
pre-packed weights' buffers is written into/read from by the created session.
This is useful when used in conjunction with OrtApi::AddInitializer which injects
shared initializer info into sessions. Wherever possible, the pre-packed versions of these
shared initializers are cached in this container so that multiple sessions can just re-use
these instead of duplicating these in memory.

\param[in] env
\param[in] model_data Array of bytes holding the model
\param[in] model_data_length Number of bytes in `model_data_model`
\param[in] options
\param[in] prepacked_weights_container
\param[out] out Newly created ::OrtSession. Must be freed with OrtApi::ReleaseSession

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289911"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2803 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_TensorRT_V2,_In_ OrtSessionOptions * options,_In_ const OrtTensorRTProviderOptionsV2 * tensorrt_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append TensorRT execution provider to the session options

If TensorRT is not available (due to a non TensorRT enabled build), this function will return failure.

This is slightly different from OrtApi::SessionOptionsAppendExecutionProvider_TensorRT, it takes an
::OrtTensorRTProviderOptions which is publicly defined. This takes an opaque ::OrtTensorRTProviderOptionsV2
which must be created with OrtApi::CreateTensorRTProviderOptions.

For OrtApi::SessionOptionsAppendExecutionProvider_TensorRT, the user needs to instantiate ::OrtTensorRTProviderOptions
as well as allocate/release buffers for some members of ::OrtTensorRTProviderOptions.
Here, OrtApi::CreateTensorRTProviderOptions and Ortapi::ReleaseTensorRTProviderOptions will do the memory management for you.

\param[in] options
\param[in] tensorrt_options

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289912"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2816 · prototype

```
OrtApi::ORT_API2_STATUS(CreateTensorRTProviderOptions,_Outptr_ OrtTensorRTProviderOptionsV2 ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtTensorRTProviderOptionsV2

\param[out] out Newly created ::OrtTensorRTProviderOptionsV2. Must be released with OrtApi::ReleaseTensorRTProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289913"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2833 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateTensorRTProviderOptions,_Inout_ OrtTensorRTProviderOptionsV2 * tensorrt_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a TensorRT Execution Provider.

Please refer to https://www.onnxruntime.ai/docs/reference/execution-providers/TensorRT-ExecutionProvider.html#c-api-example
to know the available keys and values. Key should be in null terminated string format of the member of ::OrtTensorRTProviderOptionsV2
and value should be its related range.

For example, key="trt_max_workspace_size" and value="2147483648"

\param[in] tensorrt_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289914"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2849 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorRTProviderOptionsAsString,_In_ const OrtTensorRTProviderOptionsV2 * tensorrt_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get serialized TensorRT provider options string.

For example, "trt_max_workspace_size=2147483648;trt_max_partition_iterations=10;trt_int8_enable=1;......"

\param tensorrt_options - OrTensorRTProviderOptionsV2 instance
\param allocator - a ptr to an instance of OrtAllocator obtained with OrtApi::CreateAllocator or OrtApi::GetAllocatorWithDefaultOptions
                     the specified allocator will be used to allocate continuous buffers for output strings and lengths.
\param ptr - is a UTF-8 null terminated string allocated using 'allocator'. The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289915"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2867 · prototype

```
OrtApi::ORT_API2_STATUS(EnableOrtCustomOps,_Inout_ OrtSessionOptions * options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Enable custom operators

See onnxruntime-extensions: https://github.com/microsoft/onnxruntime-extensions.git

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289916"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2888 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterAllocator,_Inout_ OrtEnv * env,_In_ OrtAllocator * allocator)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register a custom allocator

Enables sharing between multiple sessions that use the same env instance.
Returns an error if an allocator with the same ::OrtMemoryInfo is already registered.

The behavior of this is exactly the same as OrtApi::CreateAndRegisterAllocator except
instead of ORT creating an allocator based on provided info, in this case
ORT uses the user-provided custom allocator.
See https://onnxruntime.ai/docs/reference/api/c-api.html for details.

\param[in] env
\param[in] allocator User provided allocator

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289917"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2900 · prototype

```
OrtApi::ORT_API2_STATUS(UnregisterAllocator,_Inout_ OrtEnv * env,_In_ const OrtMemoryInfo * mem_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Unregister a custom allocator

It is an error if you provide an ::OrtMemoryInfo not corresponding to any
registered allocators for sharing.

\param[in] env
\param[in] mem_info

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289918"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2915 · prototype

```
OrtApi::ORT_API2_STATUS(IsSparseTensor,_In_ const OrtValue * value,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets *out to 1 iff an ::OrtValue is a SparseTensor, and 0 otherwise

\param[in] value existing ::OrtValue
\param[out] out unless an error occurs, contains 1 iff the value contains an instance
 of sparse tensor or 0 otherwise.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289919"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2933 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSparseTensorAsOrtValue,_Inout_ OrtAllocator * allocator,_In_ const int64_t * dense_shape,size_t dense_shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an ::OrtValue with a sparse tensor that is empty.

Use FillSparseTensor<Format>() functions to populate sparse tensor with non-zero values and
format specific indices data.
Use ReleaseValue to destroy the sparse tensor, this will also release the buffer inside the output value
if any was allocated.
\param[in,out] allocator allocator to use when performing an allocation. Allocation will be performed
  by FillSparseTensor<Format>() APIs. The lifespan of the allocator instance must eclipse the lifespan
  this sparse tensor instance as the same allocator will be used to free memory.
\param[in] dense_shape shape of the original dense tensor
\param[in] dense_shape_len number of shape dimensions being passed
\param[in] type must be one of TENSOR_ELEMENT_DATA_TYPE_xxxx
\param[out] out Should be freed by calling ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289920"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2953 · prototype

```
OrtApi::ORT_API2_STATUS(FillSparseTensorCoo,_Inout_ OrtValue * ort_value,_In_ const OrtMemoryInfo * data_mem_info,_In_ const int64_t * values_shape,size_t values_shape_len,_In_ const void * values,_In_ const int64_t * indices_data,size_t indices_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This fills populates an empty tensor that was created using OrtApi::CreateSparseTensorAsOrtValue.
This will allocate required memory and copy the supplied NNZ values and COO indices into that memory allocation.
Memory allocation is performed using the allocator that was specified with OrtApi::CreateSparseTensorAsOrtValue.

\param[in,out] ort_value ::OrtValue to populate with data
\param[in] data_mem_info serves to identify the location of the data to be copied. If the allocator specified
 at the creation time has memory info that is not the same as mem_info argument to this function a X-device copy will be performed.
 String data is assumed to be on CPU and will only be copied into a CPU allocated buffer.
\param[in] values_shape pointer to values shape array
\param[in] values_shape_len length of the values_shape
\param[in] values pointer to an array of values. For strings, pass const char**.
\param[in] indices_data pointer to a location of COO indices
\param[in] indices_num number of COO indices

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289921"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2976 · prototype

```
OrtApi::ORT_API2_STATUS(FillSparseTensorCsr,_Inout_ OrtValue * ort_value,_In_ const OrtMemoryInfo * data_mem_info,_In_ const int64_t * values_shape,size_t values_shape_len,_In_ const void * values,_In_ const int64_t * inner_indices_data,size_t inner_indices_num,_In_ const int64_t * outer_indices_data,size_t outer_indices_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This fills populates an empty tensor that was created using OrtApi::CreateSparseTensorAsOrtValue.
This will allocate required memory and copy the supplied NNZ values and CSR indices into that memory allocation.
Memory allocation is performed using the allocator that was specified with OrtApi::CreateSparseTensorAsOrtValue.

\param[in,out] ort_value ::OrtValue to populate with data
\param[in] data_mem_info serves to identify the location of the data to be copied. If the allocator specified
 at the creation time has memory info that is not the same as mem_info argument to this function a X-device copy will be performed.
 String data is assumed to be on CPU and will only be copied into a CPU allocated buffer.
\param[in] values_shape pointer to values shape array
\param[in] values_shape_len length of the values_shape
\param[in] values - pointer to an array of values. For strings, pass const char**.
\param[in] inner_indices_data pointer to a location of CSR inner indices
\param[in] inner_indices_num number of CSR inner indices
\param[in] outer_indices_data pointer to a location of CSR outer indices
\param[in] outer_indices_num number of CSR outer indices

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289922"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 2999 · prototype

```
OrtApi::ORT_API2_STATUS(FillSparseTensorBlockSparse,_Inout_ OrtValue * ort_value,_In_ const OrtMemoryInfo * data_mem_info,_In_ const int64_t * values_shape,size_t values_shape_len,_In_ const void * values,_In_ const int64_t * indices_shape_data,size_t indices_shape_len,_In_ const int32_t * indices_data)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This fills populates an empty tensor that was created using OrtApi::CreateSparseTensorAsOrtValue.
This will allocate required memory and copy the supplied NNZ values and BlockSparse indices into that memory allocation.
Memory allocation is performed using the allocator that was specified with OrtApi::CreateSparseTensorAsOrtValue.

\param[in,out] ort_value ::OrtValue to populate with data
\param[in] data_mem_info serves to identify the location of the data to be copied. If the allocator specified
 at the creation time has memory info that is not the same as mem_info argument to this function a X-device copy will be performed.
 String data is assumed to be on CPU and will only be copied into a CPU allocated buffer.
\param[in] values_shape
\param[in] values_shape_len
\param[in] values structure with values information
\param[in] indices_shape_data pointer to a location of indices shape
\param[in] indices_shape_len length of the block sparse indices shape
\param[in] indices_data pointer to a location of indices data. Shape will determine the length of the indices data.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289923"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3028 · prototype

```
OrtApi::ORT_API2_STATUS(CreateSparseTensorWithValuesAsOrtValue,_In_ const OrtMemoryInfo * info,_Inout_ void * p_data,_In_ const int64_t * dense_shape,size_t dense_shape_len,_In_ const int64_t * values_shape,size_t values_shape_len,ONNXTensorElementDataType type,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Create an ::OrtValue with a sparse tensor. This is the first step.
Next, use Use<Format>Indices() functions to supply sparse tensor with
format specific indices data and set its sparse format to a specific enum value.
This will not perform memory allocations. It will
use supplied user buffer which should outlive the created sparse tensor.
Use OrtApi::ReleaseValue to destroy the sparse tensor. It would not release the supplied values buffer.
This function can not be used to map strings from the user allocated memory. Strings must always be copied
and have UTF-8 encoding. Therefore, use OrtApi::CreateSparseTensorAsOrtValue above and then fill it with data
using appropriate Make*() function.

\param[in] info memory info where sparse values reside.
\param[in,out] p_data pointer to a user allocated buffer with values. To create a full sparse tensor with no non-zero
  values, pass nullptr
\param[in] dense_shape shape of the original dense tensor
\param[in] dense_shape_len number of shape dimensions being passed
\param[in] values_shape shape of the values data. To create a fully sparse tensor with no non-zero values,
  pass {0} shape.
\param[in] values_shape_len number of values shape dimensions
\param[in] type must be one of TENSOR_ELEMENT_DATA_TYPE_xxxx
\param[out] out Should be freed by calling ReleaseValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289924"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3047 · prototype

```
OrtApi::ORT_API2_STATUS(UseCooIndices,_Inout_ OrtValue * ort_value,_Inout_ int64_t * indices_data,size_t indices_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
This assigns Coo format indices to the SparseTensor that was created by
OrtApi::CreateSparseTensorWithValuesAsOrtValue above. It also sets OrtSparseFormat to
ORT_SPARSE_COO. This will not allocate any additional memory for data. The life span of
indices_data buffer should eclipse the life span of this ::OrtValue.

\param[in,out] ort_value ::OrtValue instance constructed with OrtApi::CreateSparseTensorWithValuesAsOrtValue
\param[in,out] indices_data pointer to a user pre-allocated buffer or nullptr for fully sparse tensors.
\param[in] indices_num  number of COO indices. Should either be 0 for fully sparse tensors, be equal
 to the number of nnz values specified to OrtApi::CreateSparseTensorWithValuesAsOrtValue for 1-D {nnz} indices or
 be twice as number of nnz values for a  2-D indices {nnz, 2}

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289925"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3065 · prototype

```
OrtApi::ORT_API2_STATUS(UseCsrIndices,_Inout_ OrtValue * ort_value,_Inout_ int64_t * inner_data,size_t inner_num,_Inout_ int64_t * outer_data,size_t outer_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
The assigns CSR format indices to the SparseTensor that was created by
OrtApi::CreateSparseTensorWithValuesAsOrtValue above. It also sets OrtSparseFormat to
ORT_SPARSE_CSRC. This will not allocate any additional memory for data. The life spans of
inner_data and outer_data buffers should eclipse the life span of this ::OrtValue.

\param[in,out] ort_value ::OrtValue instance constructed with OrtApi::CreateSparseTensorWithValuesAsOrtValue
\param[in,out] inner_data pointer to a user pre-allocated buffer or nullptr for fully sparse tensors.
\param[in] inner_num  number of inner CSR indices. Should either be 0 for fully sparse tensors or be equal
to the number of nnz values specified to OrtApi::CreateSparseTensorWithValuesAsOrtValue.
\param[in,out] outer_data pointer to user pre-allocated buffer or nullptr for fully sparse tensors.
\param[in] outer_num number of CSR outer indices. Should either be 0 for fully sparse tensors or
equal to rows + 1 of the dense shape.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289926"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3081 · prototype

```
OrtApi::ORT_API2_STATUS(UseBlockSparseIndices,_Inout_ OrtValue * ort_value,const int64_t * indices_shape,size_t indices_shape_len,_Inout_ int32_t * indices_data)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
The assigns BlockSparse format indices to the SparseTensor that was created by
OrtApi::CreateSparseTensorWithValuesAsOrtValue above. It also sets OrtSparseFormat to
ORT_SPARSE_BLOCK_SPARSE. This will not allocate any additional memory for data. The life span of
indices_data buffer must eclipse the lifespan of this ::OrtValue.

\param[in,out] ort_value OrtValue instance constructed with OrtApi::CreateSparseTensorWithValuesAsOrtValue
\param[in] indices_shape pointer to indices shape. Use {0} for fully sparse tensors
\param[in] indices_shape_len length of the indices shape
\param[in,out] indices_data pointer to user pre-allocated buffer or nullptr for fully sparse tensors.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289927"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3090 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorFormat,_In_ const OrtValue * ort_value,_Out_ enum OrtSparseFormat * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns sparse tensor format enum iff a given ort value contains an instance of sparse tensor.

\param[in] ort_value ::OrtValue that contains an instance of sparse tensor
\param[out] out pointer to out parameter

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289928"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3099 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorValuesTypeAndShape,_In_ const OrtValue * ort_value,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns data type and shape of sparse tensor values (nnz) iff ::OrtValue contains a SparseTensor.

\param[in] ort_value An ::OrtValue that contains a fully constructed sparse tensor
\param[out] out Must be freed by OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289929"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3108 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorValues,_In_ const OrtValue * ort_value,_Outptr_ const void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns numeric data for sparse tensor values (nnz). For string values use GetStringTensor*().

\param[in] ort_value an instance of ::OrtValue containing sparse tensor
\param[out] out returns a pointer to values data.  Do not attempt to free this ptr.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289930"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3119 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorIndicesTypeShape,_In_ const OrtValue * ort_value,enum OrtSparseIndicesFormat indices_format,_Outptr_ OrtTensorTypeAndShapeInfo ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns data type, shape for the type of indices specified by indices_format.

\param[in] ort_value ::OrtValue containing sparse tensor.
\param[in] indices_format One of the indices formats. It is an error to request a format that the sparse
tensor does not contain.
\param[out] out an instance of ::OrtTensorTypeAndShapeInfo. Must be freed by OrtApi::ReleaseTensorTypeAndShapeInfo

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289931"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3130 · prototype

```
OrtApi::ORT_API2_STATUS(GetSparseTensorIndices,_In_ const OrtValue * ort_value,enum OrtSparseIndicesFormat indices_format,_Out_ size_t * num_indices,_Outptr_ const void ** indices)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns indices data for the type of the indices specified by indices_format

\param[in] ort_value ::OrtValue containing sparse tensor.
\param[in] indices_format One of the indices formats. It is an error to request a format that the sparse tensor does not contain.
\param[out] num_indices Pointer to where the number of indices entries is returned
\param[out] indices Returned pointer to the indices data. Do not free the returned pointer as it refers to internal data owned by the ::OrtValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289932"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3147 · prototype

```
OrtApi::ORT_API2_STATUS(HasValue,_In_ const OrtValue * value,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Sets out to 1 iff an optional type OrtValue has an element, 0 otherwise (OrtValue is None)
Use this API to find if the optional type OrtValue is None or not.
If the optional type OrtValue is not None, use the OrtValue just like any other OrtValue.
For example, if you get an OrtValue that corresponds to Optional(tensor) and
if HasValue() returns true, use it as tensor and so on.

\param[in] value Input OrtValue.
\param[out] out indicating if the input OrtValue contains data (1) or if it is a None (0)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289933"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3165 · prototype

```
OrtApi::ORT_API2_STATUS(KernelContext_GetGPUComputeStream,_In_ const OrtKernelContext * context,_Outptr_ void ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Used for custom operators, gets the GPU compute stream to use to launch the custom a GPU kernel
  \see ::OrtCustomOp
\param[in]  context OrtKernelContext instance
\param[out] out Returns pointer to a GPU compute stream that can be used to launch the custom GPU kernel.
            If retrieving the GPU compute stream is not relevant (GPU not enabled in the build, kernel partitioned to
            some other EP), then a nullptr is returned as the output param.
            Do not free or mutate the returned pointer as it refers to internal data owned by the underlying session.
            Only use it for custom kernel launching.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289934"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3176 · prototype

```
OrtApi::ORT_API2_STATUS(GetTensorMemoryInfo,_In_ const OrtValue * value,_Out_ const OrtMemoryInfo ** mem_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Returns a pointer to the ::OrtMemoryInfo of a Tensor
\param[in] value ::OrtValue containing tensor.
\param[out] mem_info ::OrtMemoryInfo of the tensor. Do NOT free the returned pointer. It is valid for the lifetime of the ::OrtValue

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289935"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3191 · prototype

```
OrtApi::ORT_API2_STATUS(GetExecutionProviderApi,_In_ const char * provider_name,_In_ uint32_t version,_Outptr_ const void ** provider_api)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a pointer to the requested version of the Execution Provider specific
API extensions to the OrtApi
\param[in] provider_name The name of the execution provider name. Currently only the following
values are supported: "DML".
\param[in] version Must be ::ORT_API_VERSION.
\param[out] provider_api A void pointer containing a reference to the execution provider versioned api structure.
For example, the provider_api pointer can be cast to the OrtDmlApi* when the provider_name is "DML".

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289936"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3204 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetCustomCreateThreadFn,_Inout_ OrtSessionOptions * options,_In_ OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread creation function

\param[in] options Session options
\param[in] ort_custom_create_thread_fn Custom thread creation function

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289937"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3213 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetCustomThreadCreationOptions,_Inout_ OrtSessionOptions * options,_In_ void * ort_custom_thread_creation_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set creation options for custom thread

\param[in] options Session options
\param[in] ort_custom_thread_creation_options Custom thread creation options (can be nullptr)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289938"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3222 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsSetCustomJoinThreadFn,_Inout_ OrtSessionOptions * options,_In_ OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread join function

\param[in] options Session options
\param[in] ort_custom_join_thread_fn Custom join thread function, must not be nullptr when ort_custom_create_thread_fn is set

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289939"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3234 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalCustomCreateThreadFn,_Inout_ OrtThreadingOptions * tp_options,_In_ OrtCustomCreateThreadFn ort_custom_create_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread creation function for global thread pools

\param[inout] tp_options
\param[in] ort_custom_create_thread_fn Custom thread creation function

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289940"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3243 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalCustomThreadCreationOptions,_Inout_ OrtThreadingOptions * tp_options,_In_ void * ort_custom_thread_creation_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread creation options for global thread pools

\param[inout] tp_options
\param[in] ort_custom_thread_creation_options Custom thread creation options (can be nullptr)

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289941"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3252 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalCustomJoinThreadFn,_Inout_ OrtThreadingOptions * tp_options,_In_ OrtCustomJoinThreadFn ort_custom_join_thread_fn)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set custom thread join function for global thread pools

\param[inout] tp_options
\param[in] ort_custom_join_thread_fn Custom thread join function, must not be nullptr when global ort_custom_create_thread_fn is set

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289942"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3263 · prototype

```
OrtApi::ORT_API2_STATUS(SynchronizeBoundInputs,_Inout_ OrtIoBinding * binding_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Synchronize bound inputs. The call may be necessary for some providers, such as cuda,
  in case the system that allocated bound memory operated on a different stream. However, the
  operation is provider specific and could be a no-op.

\param[inout] binding_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289943"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3273 · prototype

```
OrtApi::ORT_API2_STATUS(SynchronizeBoundOutputs,_Inout_ OrtIoBinding * binding_ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Synchronize bound outputs. The call may be necessary for some providers, such as cuda,
  in case the system that allocated bound memory operated on a different stream. However, the
  operation is provider specific and could be a no-op.

\param[inout] binding_ptr

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289944"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3297 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_CUDA_V2,_In_ OrtSessionOptions * options,_In_ const OrtCUDAProviderOptionsV2 * cuda_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append CUDA execution provider to the session options

If CUDA is not available (due to a non CUDA enabled build), this function will return failure.

This is slightly different from OrtApi::SessionOptionsAppendExecutionProvider_CUDA, it takes an
::OrtCUDAProviderOptions which is publicly defined. This takes an opaque ::OrtCUDAProviderOptionsV2
which must be created with OrtApi::CreateCUDAProviderOptions.

For OrtApi::SessionOptionsAppendExecutionProvider_CUDA, the user needs to instantiate ::OrtCUDAProviderOptions
as well as allocate/release buffers for some members of ::OrtCUDAProviderOptions.
Here, OrtApi::CreateCUDAProviderOptions and Ortapi::ReleaseCUDAProviderOptions will do the memory management for you.

\param[in] options
\param[in] cuda_options

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-289945"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3312 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCUDAProviderOptions,_Outptr_ OrtCUDAProviderOptionsV2 ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtCUDAProviderOptionsV2

\param[out] out Newly created ::OrtCUDAProviderOptionsV2. Must be released with OrtApi::ReleaseCudaProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-289946"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3331 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateCUDAProviderOptions,_Inout_ OrtCUDAProviderOptionsV2 * cuda_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a CUDA Execution Provider.

Please refer to https://onnxruntime.ai/docs/execution-providers/CUDA-ExecutionProvider.html#configuration-options
to know the available keys and values. Key should be in null terminated string format of the member of ::OrtCUDAProviderOptionsV2
and value should be its related range.

For example, key="device_id" and value="0"

\param[in] cuda_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-289947"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3350 · prototype

```
OrtApi::ORT_API2_STATUS(GetCUDAProviderOptionsAsString,_In_ const OrtCUDAProviderOptionsV2 * cuda_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
Get serialized CUDA provider options string.

For example, "device_id=0;arena_extend_strategy=0;......"

\param cuda_options - OrtCUDAProviderOptionsV2 instance
\param allocator - a ptr to an instance of OrtAllocator obtained with CreateAllocator() or GetAllocatorWithDefaultOptions()
                     the specified allocator will be used to allocate continuous buffers for output strings and lengths.
\param ptr - is a UTF-8 null terminated string allocated using 'allocator'. The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-289948"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3373 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_MIGraphX,_In_ OrtSessionOptions * options,_In_ const OrtMIGraphXProviderOptions * migraphx_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append MIGraphX provider to session options

If MIGraphX is not available (due to a non MIGraphX enabled build, or if MIGraphX is not installed on the system), this function will return failure.

\param[in] options
\param[in] migraphx_options

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.11.
```

<a id="sym-289949"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3397 · prototype

```
OrtApi::ORT_API2_STATUS(AddExternalInitializers,_In_ OrtSessionOptions * options,_In_reads_ (input_len)const char * const * initializer_names,_In_reads_ (input_len)const OrtValue * const * initializers,size_t initializers_num)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Replace initialized Tensors with external data with the data provided in initializers.

The function will find the initialized TensorProtos with external data in the graph with the provided names and
replace them with the provided tensors. The API verifies that the TensorProto being replaced
has an external data reference and has the same name, dimensions and data type as its replacement. The replacement
will occur before any of the optimizations take place. The data will be copied into the graph
since TensorProto can't refer to the user provided buffers.

Once the model has been loaded, the OrtValue(s) added to SessionOptions instance will be removed
from the internal SessionOptions copy to save memory, the user provided buffers can then be deallocated
and the SessionOptions instance that refers to them can be destroyed.

\param[in] options
\param[in] initializer_names Array of null terminated UTF-8 encoded strings of the initializers names.
\param[in] initializers Array of ::OrtValue type
\param[in] initializers_num Number of elements in the initializer_names and initializers

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.12.
```

<a id="sym-289950"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3411 · prototype

```
OrtApi::ORT_API2_STATUS(CreateOpAttr,_In_ const char * name,_In_ const void * data,_In_ int len,_In_ OrtOpAttrType type,_Outptr_ OrtOpAttr ** op_attr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Create attribute of onnxruntime operator

\param[in] name Name of the attribute
\param[in] data Data content of the attribute
\param[in] len Number of bytes stored in data
\param[in] type Data type
\param[out] op_attr Attribute that has been created, which must be released by OrtApi::ReleaseOpAttr

\since Version 1.12.
```

<a id="sym-289951"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3424 · prototype

```
OrtApi::ORT_CLASS_RELEASE(OpAttr)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief: Release op attribute

\param[in] opAttr Attribute created by OrtApi::CreateOpAttr

\since Version 1.12.
```

<a id="sym-289952"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3443 · prototype

```
OrtApi::ORT_API2_STATUS(CreateOp,_In_ const OrtKernelInfo * info,_In_ const char * op_name,_In_ const char * domain,_In_ int version,_In_opt_ const char ** type_constraint_names,_In_opt_ const ONNXTensorElementDataType * type_constraint_values,_In_opt_ int type_constraint_count,_In_opt_ const OrtOpAttr * const * attr_values,_In_opt_ int attr_count,_In_ int input_count,_In_ int output_count,_Outptr_ OrtOp ** ort_op)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Create onnxruntime native operator

\param[in] info Kernel info
\param[in] op_name Operator name
\param[in] domain Operator domain
\param[in] version Operator opset version
\param[in] type_constraint_names Name of the type contraints, such as "T" or "T1"
\param[in] type_constraint_values Type of each contraints
\param[in] type_constraint_count Number of contraints
\param[in] attr_values Attributes used to initialize the operator
\param[in] attr_count Number of the attributes
\param[in] input_count Number of inputs
\param[in] output_count Number of outputs
\param[out] ort_op Operator that has been created

\since Version 1.12.
```

<a id="sym-289953"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3469 · prototype

```
OrtApi::ORT_API2_STATUS(InvokeOp,_In_ const OrtKernelContext * context,_In_ const OrtOp * ort_op,_In_ const OrtValue * const * input_values,_In_ int input_count,_Inout_ OrtValue * const * output_values,_In_ int output_count)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Invoke the operator created by OrtApi::CreateOp
The inputs must follow the order as specified in onnx specification

\param[in] context Kernel context
\param[in] ort_op Operator that has been created
\param[in] input_values Array of inputs
\param[in] input_count Number of inputs
\param[in] output_values Array of outputs
\param[in] output_count Number of outputs

\since Version 1.12.
```

<a id="sym-289954"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3483 · prototype

```
OrtApi::ORT_CLASS_RELEASE(Op)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief: Release an onnxruntime operator

\param[in] Op Operator created by OrtApi::CreateOp

\since Version 1.12.
```

<a id="sym-289955"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3519 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider,_In_ OrtSessionOptions * options,_In_ const char * provider_name,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Append execution provider to the session options.
\param[in] options
\param[in] provider_name - provider to add.
\param[in] provider_options_keys - keys to configure the provider options
\param[in] provider_options_values - values to configure the provider options
\param[in] num_keys - number of keys passed in

Currently supported providers:
  SNPE
  XNNPACK

Note: If an execution provider has a dedicated SessionOptionsAppendExecutionProvider_<provider name> function
      that should be used to add it.

SNPE supported keys:
  "runtime": SNPE runtime engine, options: "CPU", "CPU_FLOAT32", "GPU", "GPU_FLOAT32_16_HYBRID", "GPU_FLOAT16",
  "DSP", "DSP_FIXED8_TF", "AIP_FIXED_TF", "AIP_FIXED8_TF".
  Mapping to SNPE Runtime_t definition: CPU, CPU_FLOAT32 => zdl::DlSystem::Runtime_t::CPU;
  GPU, GPU_FLOAT32_16_HYBRID => zdl::DlSystem::Runtime_t::GPU;
  GPU_FLOAT16 => zdl::DlSystem::Runtime_t::GPU_FLOAT16;
  DSP, DSP_FIXED8_TF => zdl::DlSystem::Runtime_t::DSP.
  AIP_FIXED_TF, AIP_FIXED8_TF => zdl::DlSystem::Runtime_t::AIP_FIXED_TF.
  "priority": execution priority, options: "low", "normal".
  "buffer_type": ITensor or user buffers, options: "ITENSOR", user buffer with different types - "TF8", "TF16", "UINT8", "FLOAT".
  "ITENSOR" -- default, ITensor which is float only.
  "TF8" -- quantized model required, "FLOAT" -- for both quantized or non-quantized model
  If SNPE is not available (due to a non Snpe enabled build or its dependencies not being installed), this function will fail.

XNNPACK supported keys:
  "intra_op_num_threads": number of thread-pool size to use for XNNPACK execution provider.
     default value is 0, which means to use the session thread-pool size.

\since Version 1.12.
```

<a id="sym-289956"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3532 · prototype

```
OrtApi::ORT_API2_STATUS(CopyKernelInfo,_In_ const OrtKernelInfo * info,_Outptr_ OrtKernelInfo ** info_copy)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief: Get a copy of kernel info

\param[in] info Kernel info
\param[out] info_copy Copy of kernel info

\since Version 1.12.
```

<a id="sym-289957"></a>

## OrtApi::ORT_CLASS_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3542 · prototype

```
OrtApi::ORT_CLASS_RELEASE(KernelInfo)
```

[Одноимённые определения макроса](macros.md#macro-1615)

Комментарий исходника

```
\brief: Release kernel info

\param[in] KernelInfo A copy of kernel info returned by CopyKernelInfo

\since Version 1.12.
```

<a id="sym-289958"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3561 · prototype

```
OrtApi::ORT_API2_STATUS(SessionOptionsAppendExecutionProvider_CANN,_In_ OrtSessionOptions * options,_In_ const OrtCANNProviderOptions * cann_options)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Append CANN provider to session options

If CANN is not available (due to a non CANN enabled build, or if CANN is not installed on the system), this function will return failure.

\param[in] options
\param[in] cann_options

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-289959"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3572 · prototype

```
OrtApi::ORT_API2_STATUS(CreateCANNProviderOptions,_Outptr_ OrtCANNProviderOptions ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Create an OrtCANNProviderOptions

\param[out] out created ::OrtCANNProviderOptions. Must be released with OrtApi::ReleaseCANNProviderOptions

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-289960"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3585 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateCANNProviderOptions,_Inout_ OrtCANNProviderOptions * cann_options,_In_reads_ (num_keys)const char * const * provider_options_keys,_In_reads_ (num_keys)const char * const * provider_options_values,_In_ size_t num_keys)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set options in a CANN Execution Provider.

\param[in] cann_options
\param[in] provider_options_keys Array of UTF-8 null-terminated string for provider options keys
\param[in] provider_options_values Array of UTF-8 null-terminated string for provider options values
\param[in] num_keys Number of elements in the `provider_option_keys` and `provider_options_values` arrays

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-289961"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3603 · prototype

```
OrtApi::ORT_API2_STATUS(GetCANNProviderOptionsAsString,_In_ const OrtCANNProviderOptions * cann_options,_Inout_ OrtAllocator * allocator,_Outptr_ char ** ptr)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get serialized CANN provider options string.

\param[in] cann_options OrtCANNProviderOptions instance
\param[in] allocator a ptr to an instance of OrtAllocator obtained with CreateAllocator()
                     or GetAllocatorWithDefaultOptions(), the specified allocator will be used to allocate
                     continuous buffers for output strings and lengths.
\param[out] ptr is a UTF-8 null terminated string allocated using 'allocator'.
                The caller is responsible for using the same allocator to free it.

\snippet{doc} snippets.dox OrtStatus Return Value

\since Version 1.13.
```

<a id="sym-289962"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3627 · prototype

```
OrtApi::ORT_API2_STATUS(UpdateEnvWithCustomLogLevel,_In_ OrtEnv * ort_env,OrtLoggingLevel log_severity_level)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Update the OrtEnv instance with custom log severity level

\param[in] ort_env The OrtEnv instance being used
\param[in] log_severity_level The log severity level.

\since Version 1.14.
```

<a id="sym-289963"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3648 · prototype

```
OrtApi::ORT_API2_STATUS(SetGlobalIntraOpThreadAffinity,_Inout_ OrtThreadingOptions * tp_options,const char * affinity_string)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Set affinities for intra op threads

Affinity string follows format:
logical_processor_id,logical_processor_id;logical_processor_id,logical_processor_id
Semicolon isolates configurations among threads, while comma split processors where ith thread expected to attach to.
e.g. 1,2,3;4,5
specifies affinities for two threads, with the 1st thread attach to the 1st, 2nd, and 3rd processor, and 2nd thread to the 4th and 5th.
To ease the configuration, an "interval" is also allowed:
e.g. 1-8;8-16;17-24
orders that the 1st thread runs on first eight processors, 2nd thread runs on next eight processors, and so forth.
Note:
1. Once set, the number of thread affinities must equal to intra_op_num_threads - 1,
   ort does not set affinity on the main thread which is started and managed by the calling app;
2. For windows, ort will infer the group id from a logical processor id, for example, assuming there are two groups with each has 64 logical processors,
   an id of 64 will be inferred as the last processor of the 1st group, while 65 will be interpreted as the 1st processor of the second group.
   Hence 64-65 is an invalid configuration, because a windows thread cannot be attached to processors across group boundary.

 \since Version 1.14
```

<a id="sym-289964"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3668 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterCustomOpsLibrary_V2,_Inout_ OrtSessionOptions * options,_In_ const ORTCHAR_T * library_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register custom ops from a shared library.

Loads a shared library (.dll on windows, .so on linux, etc) named 'library_name' and looks for this entry point:
	OrtStatus* RegisterCustomOps(OrtSessionOptions * options, const OrtApiBase* api);
It then passes in the provided session options to this function along with the api base.

The handle to the loaded library is automatically released by ORT when the last OrtSession that references the
library handle is released. If no OrtSession is created, then the library handle is released when the provided
OrtSessionOptions is released.

\param[in] options The session options.
\param[in] library_name The name of the shared library to load and register. Refer to OS-specific dynamic library
                        loading utilities (e.g., LoadLibraryEx on Windows or dlopen on Linux/MacOS) for information
                        on the format of library names and search paths.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289965"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3694 · prototype

```
OrtApi::ORT_API2_STATUS(RegisterCustomOpsUsingFunction,_Inout_ OrtSessionOptions * options,_In_ const char * registration_func_name)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Register custom ops by calling a RegisterCustomOpsFn function.

Searches for registration_func_name and if found calls it.

The library containing the function must either be linked against or previously loaded by the executable.

If you want ONNX Runtime to load the library and manage its lifetime, use RegisterCustomOpsLibrary_V2.

RegisterCustomOpsUsingFunction can be used in scenarios where it may not be possible for ONNX Runtime to load
the library from a path. e.g. mobile platforms where the library must be linked into the app.

The registration function must have the signature of RegisterCustomOpsFn:
   OrtStatus* (*fn)(OrtSessionOptions* options, const OrtApiBase* api);

See https://onnxruntime.ai/docs/reference/operators/add-custom-op.html for details on how the registration
function should be implemented.

\param[in] options OrtSessionOptions that is passed through as the first argument in the call to the
                   registration function.
\param[in] registration_func_name Name of registration function to use.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289966"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3713 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetInputCount,_In_ const OrtKernelInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the number of inputs from ::OrtKernelInfo.

Used in the CreateKernel callback of an OrtCustomOp to query the number of inputs
during kernel/session creation.

\param[in] info Instance of ::OrtKernelInfo.
\param[out] out Pointer to variable assigned with the result on success.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289967"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3726 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOutputCount,_In_ const OrtKernelInfo * info,_Out_ size_t * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the number of outputs from ::OrtKernelInfo.

Used in the CreateKernel callback of an OrtCustomOp to query the number of outputs
during kernel/session creation.

\param[in] info Instance of ::OrtKernelInfo.
\param[out] out Pointer to variable assigned with the result on success.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289968"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3752 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetInputName,_In_ const OrtKernelInfo * info,size_t index,_Out_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the name of a ::OrtKernelInfo's input.

Used in the CreateKernel callback of an OrtCustomOp to query an input's name
during kernel/session creation.

If `out` is nullptr, the value of `size` is set to the size of the name
string (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the name string's size,
the value of `size` is set to the true size of the string (including null-terminator),
the provided memory is filled with the string's contents, and a success status is returned.

If the `size` parameter is less than the actual string's size and `out`
is not nullptr, the value of `size` is set to the true size of the string
and a failure status is returned.

\param[in] info An instance of ::OrtKernelInfo.
\param[in] index The index of the input name to get. Returns a failure status if out-of-bounds.
\param[out] out Memory location into which to write the UTF-8 null-terminated string representing the input's name.
\param[in,out] size Pointer to the size of the `out` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289969"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3780 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOutputName,_In_ const OrtKernelInfo * info,size_t index,_Out_ char * out,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the name of a ::OrtKernelInfo's output.

Used in the CreateKernel callback of an OrtCustomOp to query an output's name
during kernel/session creation.

If `out` is nullptr, the value of `size` is set to the size of the name
string (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the name string's size,
the value of `size` is set to the true size of the string (including null-terminator),
the provided memory is filled with the string's contents, and a success status is returned.

If the `size` parameter is less than the actual string's size and `out`
is not nullptr, the value of `size` is set to the true size of the string
and a failure status is returned.

\param[in] info An instance of ::OrtKernelInfo.
\param[in] index The index of the output name to get. Returns a failure status if out-of-bounds.
\param[out] out Memory location into which to write the UTF-8 null-terminated string representing the output's
                name.
\param[in,out] size Pointer to the size of the `out` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289970"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3794 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetInputTypeInfo,_In_ const OrtKernelInfo * info,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the type information for a ::OrtKernelInfo's input.

Used in the CreateKernel callback of an OrtCustomOp to query the shape and type information
of an input during kernel/session creation.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] type_info Pointer set to the resulting ::OrtTypeInfo. Must be freed with OrtApi::ReleaseTypeInfo.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289971"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3808 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfo_GetOutputTypeInfo,_In_ const OrtKernelInfo * info,size_t index,_Outptr_ OrtTypeInfo ** type_info)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get the type information for a ::OrtKernelInfo's output.

Used in the CreateKernel callback of an OrtCustomOp to query the shape and type information
of an output during kernel/session creation.

\param[in] info An instance of ::OrtKernelInfo.
\param[out] type_info Pointer set to the resulting ::OrtTypeInfo. Must be freed with OrtApi::ReleaseTypeInfo.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289972"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3823 · prototype

```
OrtApi::ORT_API2_STATUS(KernelInfoGetAttribute_tensor,_In_ const OrtKernelInfo * info,_In_z_ const char * name,_Inout_ OrtAllocator * allocator,_Outptr_ OrtValue ** out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a ::OrtValue tensor stored as an attribute in the graph node.

Used in the CreateKernel callback of an OrtCustomOp to get a tensor attribute.

\param[in] info ::OrtKernelInfo instance.
\param[in] name UTF-8 null-terminated string representing the attribute's name.
\param[in] allocator Allocator used to allocate the internal tensor state.
\param[out] out Returns newly created ::OrtValue. Must be freed with OrtApi::ReleaseValue,
                which will also free internal tensor state allocated with the provided allocator.

\snippet{doc} snippets.dox OrtStatus Return Value
```

<a id="sym-289973"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3846 · prototype

```
OrtApi::ORT_API2_STATUS(HasSessionConfigEntry,_In_ const OrtSessionOptions * options,_In_z_ const char * config_key,_Out_ int * out)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Checks if the given session configuration entry exists.

The config_key formats are defined in onnxruntime_session_options_config_keys.h

Can be used in a custom operator library to check for session configuration entries
that target one or more custom operators in the library. Example: The config entry
custom_op.myop.some_key targets a custom op named "myop".

\param[in] options The ::OrtSessionOptions instance.
\param[in] config_key A null-terminated UTF-8 string representation of the configuration key.
\param[out] out Pointer set to 1 if the entry exists and 0 otherwise.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289974"></a>

## OrtApi::ORT_API2_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3877 · prototype

```
OrtApi::ORT_API2_STATUS(GetSessionConfigEntry,_In_ const OrtSessionOptions * options,_In_z_ const char * config_key,_Out_ char * config_value,_Inout_ size_t * size)
```

[Одноимённые определения макроса](macros.md#macro-1612)

Комментарий исходника

```
\brief Get a session configuration value.

Returns a failure status if the configuration key does not exist.
The config_key and the format of config_value are defined in onnxruntime_session_options_config_keys.h

If `config_value` is nullptr, the value of `size` is set to the true size of the string
value (including null-terminator), and a success status is returned.

If the `size` parameter is greater than or equal to the actual string value's size,
the value of `size` is set to the true size of the string value, the provided memory
is filled with the value's contents, and a success status is returned.

If the `size` parameter is less than the actual string value's size and `config_value`
is not nullptr, the value of `size` is set to the true size of the string value
and a failure status is returned.

Can be used in a custom operator library to get session configuration entries
that target one or more custom operators in the library. Example: The config entry
custom_op.myop.some_key targets a custom op named "myop".

\param[in] options The session options.
\param[in] config_key A null-terminated UTF-8 string representation of the config key.
\param[in] config_value Pointer to memory where the null-terminated UTF-8 string value will be stored.
\param[in,out] size Pointer to the size of the `config_value` buffer. See above comments for details.

\snippet{doc} snippets.dox OrtStatus Return Value
\since Version 1.14
```

<a id="sym-289975"></a>

## OrtApi::OrtApi

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3883 · prototype

```
OrtApi::OrtApi(const OrtApi &)
```

Явное объявление · строки 3883–3883

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-289976"></a>

## OrtCustomOp::ONNXTensorElementDataType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3926 · prototype

```
OrtCustomOp::ONNXTensorElementDataType(ORT_API_CALL * GetInputType)
```

Комментарий исходника

```
Returns the count and types of the input & output tensors
```

<a id="sym-289977"></a>

## OrtCustomOp::size_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3927 · prototype

```
OrtCustomOp::size_t(ORT_API_CALL * GetInputTypeCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-289978"></a>

## OrtCustomOp::ONNXTensorElementDataType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3928 · prototype

```
OrtCustomOp::ONNXTensorElementDataType(ORT_API_CALL * GetOutputType)
```

Реализация для этой записи пока не установлена.

<a id="sym-289979"></a>

## OrtCustomOp::size_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3929 · prototype

```
OrtCustomOp::size_t(ORT_API_CALL * GetOutputTypeCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-289980"></a>

## OrtCustomOp::OrtCustomOpInputOutputCharacteristic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3936 · prototype

```
OrtCustomOp::OrtCustomOpInputOutputCharacteristic(ORT_API_CALL * GetInputCharacteristic)
```

Комментарий исходника

```
Returns the characteristics of the input & output tensors
```

<a id="sym-289981"></a>

## OrtCustomOp::OrtCustomOpInputOutputCharacteristic

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3937 · prototype

```
OrtCustomOp::OrtCustomOpInputOutputCharacteristic(ORT_API_CALL * GetOutputCharacteristic)
```

Реализация для этой записи пока не установлена.

<a id="sym-289982"></a>

## OrtCustomOp::OrtMemType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3944 · prototype

```
OrtCustomOp::OrtMemType(ORT_API_CALL * GetInputMemoryType)
```

Комментарий исходника

```
Returns the memory type of the input tensors. This API allows the custom op
to place the inputs on specific devices. By default, it returns
OrtMemTypeDefault, which means the input is placed on the default device for
the execution provider. If the inputs need to be with different memory tyeps,
this function can be overridden to return the specific memory types.
```

<a id="sym-289983"></a>

## ORT_API_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3971 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_CUDA,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
This is the old way to add the CUDA provider to the session, please use SessionOptionsAppendExecutionProvider_CUDA above to access the latest functionality
This function always exists, but will only succeed if Onnxruntime was built with CUDA support and the CUDA provider shared library exists

\param device_id CUDA device id, starts from zero.
```

<a id="sym-289984"></a>

## ORT_API_STATUS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_c_api.h, строка 3981 · prototype

```
ORT_API_STATUS(OrtSessionOptionsAppendExecutionProvider_MIGraphX,_In_ OrtSessionOptions * options,int device_id)
```

[Одноимённые определения макроса](macros.md#macro-1613)

Комментарий исходника

```
This is the old way to add the MIGraphX provider to the session, please use
SessionOptionsAppendExecutionProvider_MIGraphX above to access the latest functionality
This function always exists, but will only succeed if Onnxruntime was built with
HIP support and the MIGraphX provider shared library exists

\param device_id HIP device id, starts from zero.
```

<a id="sym-289985"></a>

## Ort::Exception::Exception

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 52 · function

```
Ort::Exception::Exception(std::string && string,OrtErrorCode code)
```

AST · строки 52–52

```
52 Инициализирует — : message_{std::move(string)}, code_{code}
52 Пустое тело функции.
```

<a id="sym-289986"></a>

## Ort::Exception::GetOrtErrorCode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 54 · function

```
OrtErrorCode Ort::Exception::GetOrtErrorCode() const
```

AST · строки 54–54

```
54 Возвращает code_
```

<a id="sym-289987"></a>

## Ort::Exception::what

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 55 · function

```
const char * Ort::Exception::what() const
```

Возвращает результат message_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает message_.c_str()
```

<a id="sym-289988"></a>

## Ort::InitApi

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 91 · function

```
void Ort::InitApi()
```

AST · строки 91–91

```
91 Записывает в Global<void>::api_ значение OrtGetApiBase()->GetApi(ORT_API_VERSION)
```

<a id="sym-289989"></a>

## Ort::InitApi

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 107 · function

```
void Ort::InitApi(const OrtApi * api)
```

AST · строки 107–107

```
107 Записывает в Global<void>::api_ значение api
```

<a id="sym-289990"></a>

## Ort::GetApi

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 122 · function

```
const OrtApi & Ort::GetApi()
```

Границы Ctags · строки 122–122

```
122 Возвращает *Global<void>::api_
```

<a id="sym-289991"></a>

## Ort::GetAvailableProviders

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 129 · prototype

```
std::vector<std::string> Ort::GetAvailableProviders()
```

[Разбор связанной реализации](symbols-0291.md#sym-290614)

Комментарий исходника

```
<summary>
This is a C++ wrapper for OrtApi::GetAvailableProviders() and
returns a vector of strings representing the available execution providers.
</summary>
<returns>vector of strings</returns>
```

<a id="sym-289992"></a>

## Ort::Float16_t::Float16_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 172 · function

```
Ort::Float16_t::Float16_t()
```

AST · строки 172–172

```
172 Инициализирует — : value(0)
172 Пустое тело функции.
```

<a id="sym-289993"></a>

## Ort::Float16_t::Float16_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 173 · function

```
Ort::Float16_t::Float16_t(uint16_t v)
```

AST · строки 173–173

```
173 Инициализирует — : value(v)
173 Пустое тело функции.
```

<a id="sym-289994"></a>

## Ort::Float16_t::operator uint16_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 174 · function

```
Ort::Float16_t::operator uint16_t() const
```

Границы Ctags · строки 174–174

```
174 Возвращает value
```

<a id="sym-289995"></a>

## Ort::Float16_t::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 175 · function

```
bool Ort::Float16_t::operator ==(const Float16_t & rhs) const
```

Результат определяет оператор == для левого операнда value и правого операнда rhs.value.

AST · строки 175–175

```
175 Возвращает value == rhs.value
```

<a id="sym-289996"></a>

## Ort::Float16_t::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 176 · function

```
bool Ort::Float16_t::operator !=(const Float16_t & rhs) const
```

Результат определяет оператор != для левого операнда value и правого операнда rhs.value.

AST · строки 176–176

```
176 Возвращает value != rhs.value
```

<a id="sym-289997"></a>

## Ort::BFloat16_t::BFloat16_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 191 · function

```
Ort::BFloat16_t::BFloat16_t()
```

AST · строки 191–191

```
191 Инициализирует — : value(0)
191 Пустое тело функции.
```

<a id="sym-289998"></a>

## Ort::BFloat16_t::BFloat16_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 192 · function

```
Ort::BFloat16_t::BFloat16_t(uint16_t v)
```

AST · строки 192–192

```
192 Инициализирует — : value(v)
192 Пустое тело функции.
```

<a id="sym-289999"></a>

## Ort::BFloat16_t::operator uint16_t

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 193 · function

```
Ort::BFloat16_t::operator uint16_t() const
```

Границы Ctags · строки 193–193

```
193 Возвращает value
```

<a id="sym-290000"></a>

## Ort::BFloat16_t::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxruntimeEditor/Internal/onnxruntime_cxx_api.h, строка 194 · function

```
bool Ort::BFloat16_t::operator ==(const BFloat16_t & rhs) const
```

Результат определяет оператор == для левого операнда value и правого операнда rhs.value.

AST · строки 194–194

```
194 Возвращает value == rhs.value
```

