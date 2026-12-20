# Записи 1887001–1888000

[По модулям](README.md) · [Предыдущий том](symbols-1887.md) · [Следующий том](symbols-1889.md)

<a id="sym-1887001"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20754 · function

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_span()
```

Границы Ctags · строки 20754–20759

```
20757 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20758 Возвращает _internal_mutable_span()
```

<a id="sym-1887002"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20761 · function

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::SourceCodeInfo_Location::_internal_span() const
```

AST · строки 20761–20764

```
20762 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20763 Возвращает _impl_.span_
```

<a id="sym-1887003"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_span

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20766 · function

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_span()
```

AST · строки 20766–20769

```
20767 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20768 Возвращает &_impl_.span_
```

<a id="sym-1887004"></a>

## google::protobuf::SourceCodeInfo_Location::has_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20772 · function

```
bool google::protobuf::SourceCodeInfo_Location::has_leading_comments() const
```

AST · строки 20772–20775

```
20773 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
20774 Возвращает value
```

<a id="sym-1887005"></a>

## google::protobuf::SourceCodeInfo_Location::clear_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20776 · function

```
void google::protobuf::SourceCodeInfo_Location::clear_leading_comments()
```

AST · строки 20776–20780

```
20777 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20778 Вызывает _impl_.leading_comments_.ClearToEmpty()
20779 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1887006"></a>

## google::protobuf::SourceCodeInfo_Location::leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20781 · function

```
const std::string & google::protobuf::SourceCodeInfo_Location::leading_comments() const
```

Возвращает результат _internal_leading_comments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20781–20785

```
20784 Возвращает _internal_leading_comments()
```

<a id="sym-1887007"></a>

## google::protobuf::SourceCodeInfo_Location::set_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20787 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::SourceCodeInfo_Location::set_leading_comments(Arg_ && arg,Args_...args)
```

AST · строки 20787–20792

```
20788 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20789 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
20790 Вызывает _impl_.leading_comments_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1887008"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20793 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_leading_comments()
```

Границы Ctags · строки 20793–20798

```
20795 Объявляет — std::string* _s = _internal_mutable_leading_comments();
20797 Возвращает _s
```

<a id="sym-1887009"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20799 · function

```
const std::string & google::protobuf::SourceCodeInfo_Location::_internal_leading_comments() const
```

Границы Ctags · строки 20799–20802

```
20800 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20801 Возвращает _impl_.leading_comments_.Get()
```

<a id="sym-1887010"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_set_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20803 · function

```
void google::protobuf::SourceCodeInfo_Location::_internal_set_leading_comments(const std::string & value)
```

AST · строки 20803–20807

```
20804 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20805 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
20806 Вызывает _impl_.leading_comments_.Set(value, GetArena())
```

<a id="sym-1887011"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20808 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_comments()
```

Границы Ctags · строки 20808–20812

```
20809 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20810 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
20811 Возвращает _impl_.leading_comments_.Mutable( GetArena())
```

<a id="sym-1887012"></a>

## google::protobuf::SourceCodeInfo_Location::release_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20813 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::SourceCodeInfo_Location::release_leading_comments()
```

Границы Ctags · строки 20813–20825

```
20814 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20816 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
20817   Возвращает nullptr
20819 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
20820 Объявляет — auto* released = _impl_.leading_comments_.Release();
20821 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
20822   Вызывает _impl_.leading_comments_.Set("", GetArena())
20824 Возвращает released
```

<a id="sym-1887013"></a>

## google::protobuf::SourceCodeInfo_Location::set_allocated_leading_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20826 · function

```
void google::protobuf::SourceCodeInfo_Location::set_allocated_leading_comments(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 20826–20838

```
20827 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20828 Если (value != nullptr)
20829   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
20830 Иначе
20831   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
20833 Вызывает _impl_.leading_comments_.SetAllocated(value, GetArena())
20834 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.leading_comments_.IsDefault())
20835   Вызывает _impl_.leading_comments_.Set("", GetArena())
```

<a id="sym-1887014"></a>

## google::protobuf::SourceCodeInfo_Location::has_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20841 · function

```
bool google::protobuf::SourceCodeInfo_Location::has_trailing_comments() const
```

AST · строки 20841–20844

```
20842 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
20843 Возвращает value
```

<a id="sym-1887015"></a>

## google::protobuf::SourceCodeInfo_Location::clear_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20845 · function

```
void google::protobuf::SourceCodeInfo_Location::clear_trailing_comments()
```

AST · строки 20845–20849

```
20846 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20847 Вызывает _impl_.trailing_comments_.ClearToEmpty()
20848 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1887016"></a>

## google::protobuf::SourceCodeInfo_Location::trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20850 · function

```
const std::string & google::protobuf::SourceCodeInfo_Location::trailing_comments() const
```

Возвращает результат _internal_trailing_comments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20850–20854

```
20853 Возвращает _internal_trailing_comments()
```

<a id="sym-1887017"></a>

## google::protobuf::SourceCodeInfo_Location::set_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20856 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::SourceCodeInfo_Location::set_trailing_comments(Arg_ && arg,Args_...args)
```

AST · строки 20856–20861

```
20857 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20858 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20859 Вызывает _impl_.trailing_comments_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1887018"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20862 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_trailing_comments()
```

Границы Ctags · строки 20862–20867

```
20864 Объявляет — std::string* _s = _internal_mutable_trailing_comments();
20866 Возвращает _s
```

<a id="sym-1887019"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20868 · function

```
const std::string & google::protobuf::SourceCodeInfo_Location::_internal_trailing_comments() const
```

Границы Ctags · строки 20868–20871

```
20869 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20870 Возвращает _impl_.trailing_comments_.Get()
```

<a id="sym-1887020"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_set_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20872 · function

```
void google::protobuf::SourceCodeInfo_Location::_internal_set_trailing_comments(const std::string & value)
```

AST · строки 20872–20876

```
20873 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20874 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20875 Вызывает _impl_.trailing_comments_.Set(value, GetArena())
```

<a id="sym-1887021"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20877 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_trailing_comments()
```

Границы Ctags · строки 20877–20881

```
20878 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20879 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20880 Возвращает _impl_.trailing_comments_.Mutable( GetArena())
```

<a id="sym-1887022"></a>

## google::protobuf::SourceCodeInfo_Location::release_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20882 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::SourceCodeInfo_Location::release_trailing_comments()
```

Границы Ctags · строки 20882–20894

```
20883 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20885 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
20886   Возвращает nullptr
20888 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
20889 Объявляет — auto* released = _impl_.trailing_comments_.Release();
20890 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
20891   Вызывает _impl_.trailing_comments_.Set("", GetArena())
20893 Возвращает released
```

<a id="sym-1887023"></a>

## google::protobuf::SourceCodeInfo_Location::set_allocated_trailing_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20895 · function

```
void google::protobuf::SourceCodeInfo_Location::set_allocated_trailing_comments(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 20895–20907

```
20896 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20897 Если (value != nullptr)
20898   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
20899 Иначе
20900   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
20902 Вызывает _impl_.trailing_comments_.SetAllocated(value, GetArena())
20903 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.trailing_comments_.IsDefault())
20904   Вызывает _impl_.trailing_comments_.Set("", GetArena())
```

<a id="sym-1887024"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20910 · function

```
int google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments_size() const
```

AST · строки 20910–20912

```
20911 Возвращает _internal_leading_detached_comments().size()
```

<a id="sym-1887025"></a>

## google::protobuf::SourceCodeInfo_Location::leading_detached_comments_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20913 · function

```
int google::protobuf::SourceCodeInfo_Location::leading_detached_comments_size() const
```

Возвращает результат _internal_leading_detached_comments_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20913–20915

```
20914 Возвращает _internal_leading_detached_comments_size()
```

<a id="sym-1887026"></a>

## google::protobuf::SourceCodeInfo_Location::clear_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20916 · function

```
void google::protobuf::SourceCodeInfo_Location::clear_leading_detached_comments()
```

AST · строки 20916–20919

```
20917 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20918 Вызывает _impl_.leading_detached_comments_.Clear()
```

<a id="sym-1887027"></a>

## google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20920 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments()
```

Границы Ctags · строки 20920–20926

```
20922 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20923 Объявляет — std::string* _s = _internal_mutable_leading_detached_comments()->Add();
20925 Возвращает _s
```

<a id="sym-1887028"></a>

## google::protobuf::SourceCodeInfo_Location::leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20927 · function

```
const std::string & google::protobuf::SourceCodeInfo_Location::leading_detached_comments(int index) const
```

Границы Ctags · строки 20927–20931

```
20930 Возвращает _internal_leading_detached_comments().Get(index)
```

<a id="sym-1887029"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20932 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments(int index)
```

Границы Ctags · строки 20932–20936

```
20935 Возвращает _internal_mutable_leading_detached_comments()->Mutable(index)
```

<a id="sym-1887030"></a>

## google::protobuf::SourceCodeInfo_Location::set_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20938 · function

```
void google::protobuf::SourceCodeInfo_Location::set_leading_detached_comments(int index,Arg_ && value,Args_...args)
```

AST · строки 20938–20942

```
20939 Вызывает ::google::protobuf::internal::AssignToString(*_internal_mutable_leading_detached_comments()->Mutable(index), std::forward<Arg_>(value), args... )
```

<a id="sym-1887031"></a>

## google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20944 · function

```
void google::protobuf::SourceCodeInfo_Location::add_leading_detached_comments(Arg_ && value,Args_...args)
```

AST · строки 20944–20950

```
20945 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20946 Вызывает ::google::protobuf::internal::AddToRepeatedPtrField(*_internal_mutable_leading_detached_comments(), std::forward<Arg_>(value), args... )
```

<a id="sym-1887032"></a>

## google::protobuf::SourceCodeInfo_Location::leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20951 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::SourceCodeInfo_Location::leading_detached_comments() const
```

Возвращает результат _internal_leading_detached_comments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20951–20955

```
20954 Возвращает _internal_leading_detached_comments()
```

<a id="sym-1887033"></a>

## google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20957 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::mutable_leading_detached_comments()
```

Границы Ctags · строки 20957–20961

```
20959 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20960 Возвращает _internal_mutable_leading_detached_comments()
```

<a id="sym-1887034"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20963 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::SourceCodeInfo_Location::_internal_leading_detached_comments() const
```

AST · строки 20963–20966

```
20964 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20965 Возвращает _impl_.leading_detached_comments_
```

<a id="sym-1887035"></a>

## google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_detached_comments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20968 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo_Location::_internal_mutable_leading_detached_comments()
```

AST · строки 20968–20971

```
20969 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
20970 Возвращает &_impl_.leading_detached_comments_
```

<a id="sym-1887036"></a>

## google::protobuf::SourceCodeInfo::_internal_location_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20978 · function

```
int google::protobuf::SourceCodeInfo::_internal_location_size() const
```

AST · строки 20978–20980

```
20979 Возвращает _internal_location().size()
```

<a id="sym-1887037"></a>

## google::protobuf::SourceCodeInfo::location_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20981 · function

```
int google::protobuf::SourceCodeInfo::location_size() const
```

Возвращает результат _internal_location_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20981–20983

```
20982 Возвращает _internal_location_size()
```

<a id="sym-1887038"></a>

## google::protobuf::SourceCodeInfo::clear_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20984 · function

```
void google::protobuf::SourceCodeInfo::clear_location()
```

AST · строки 20984–20987

```
20985 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20986 Вызывает _impl_.location_.Clear()
```

<a id="sym-1887039"></a>

## google::protobuf::SourceCodeInfo::mutable_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20988 · function

```
::google::protobuf::SourceCodeInfo_Location * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo::mutable_location(int index)
```

Границы Ctags · строки 20988–20992

```
20991 Возвращает _internal_mutable_location()->Mutable(index)
```

<a id="sym-1887040"></a>

## google::protobuf::SourceCodeInfo::mutable_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20993 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::SourceCodeInfo_Location> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo::mutable_location()
```

Границы Ctags · строки 20993–20998

```
20996 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
20997 Возвращает _internal_mutable_location()
```

<a id="sym-1887041"></a>

## google::protobuf::SourceCodeInfo::location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 20999 · function

```
const::google::protobuf::SourceCodeInfo_Location & google::protobuf::SourceCodeInfo::location(int index) const
```

Границы Ctags · строки 20999–21003

```
21002 Возвращает _internal_location().Get(index)
```

<a id="sym-1887042"></a>

## google::protobuf::SourceCodeInfo::add_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21004 · function

```
::google::protobuf::SourceCodeInfo_Location * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo::add_location()
```

Границы Ctags · строки 21004–21010

```
21006 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21007 Объявляет — ::google::protobuf::SourceCodeInfo_Location* _add = _internal_mutable_location()->Add();
21009 Возвращает _add
```

<a id="sym-1887043"></a>

## google::protobuf::SourceCodeInfo::location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21011 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::SourceCodeInfo_Location> & google::protobuf::SourceCodeInfo::location() const
```

Возвращает результат _internal_location без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21011–21015

```
21014 Возвращает _internal_location()
```

<a id="sym-1887044"></a>

## google::protobuf::SourceCodeInfo::_internal_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21017 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::SourceCodeInfo_Location> & google::protobuf::SourceCodeInfo::_internal_location() const
```

AST · строки 21017–21020

```
21018 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21019 Возвращает _impl_.location_
```

<a id="sym-1887045"></a>

## google::protobuf::SourceCodeInfo::_internal_mutable_location

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21022 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::SourceCodeInfo_Location> * PROTOBUF_NONNULL google::protobuf::SourceCodeInfo::_internal_mutable_location()
```

AST · строки 21022–21025

```
21023 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21024 Возвращает &_impl_.location_
```

<a id="sym-1887046"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21032 · function

```
int google::protobuf::GeneratedCodeInfo_Annotation::_internal_path_size() const
```

AST · строки 21032–21034

```
21033 Возвращает _internal_path().size()
```

<a id="sym-1887047"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::path_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21035 · function

```
int google::protobuf::GeneratedCodeInfo_Annotation::path_size() const
```

Возвращает результат _internal_path_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21035–21037

```
21036 Возвращает _internal_path_size()
```

<a id="sym-1887048"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21038 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_path()
```

AST · строки 21038–21041

```
21039 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21040 Вызывает _impl_.path_.Clear()
```

<a id="sym-1887049"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21042 · function

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::path(int index) const
```

AST · строки 21042–21045

```
21044 Возвращает _internal_path().Get(index)
```

<a id="sym-1887050"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21046 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_path(int index,::int32_t value)
```

AST · строки 21046–21049

```
21047 Вызывает _internal_mutable_path()->Set(index, value)
```

<a id="sym-1887051"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::add_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21050 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::add_path(::int32_t value)
```

AST · строки 21050–21054

```
21051 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21052 Вызывает _internal_mutable_path()->Add(value)
```

<a id="sym-1887052"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21055 · function

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::GeneratedCodeInfo_Annotation::path() const
```

Возвращает результат _internal_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21055–21059

```
21058 Возвращает _internal_path()
```

<a id="sym-1887053"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21060 · function

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::mutable_path()
```

Границы Ctags · строки 21060–21065

```
21063 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21064 Возвращает _internal_mutable_path()
```

<a id="sym-1887054"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21067 · function

```
const::google::protobuf::RepeatedField<::int32_t> & google::protobuf::GeneratedCodeInfo_Annotation::_internal_path() const
```

AST · строки 21067–21070

```
21068 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21069 Возвращает _impl_.path_
```

<a id="sym-1887055"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_path

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21072 · function

```
::google::protobuf::RepeatedField<::int32_t> * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_path()
```

AST · строки 21072–21075

```
21073 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21074 Возвращает &_impl_.path_
```

<a id="sym-1887056"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21078 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_source_file() const
```

AST · строки 21078–21081

```
21079 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
21080 Возвращает value
```

<a id="sym-1887057"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21082 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_source_file()
```

AST · строки 21082–21086

```
21083 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21084 Вызывает _impl_.source_file_.ClearToEmpty()
21085 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1887058"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21087 · function

```
const std::string & google::protobuf::GeneratedCodeInfo_Annotation::source_file() const
```

Возвращает результат _internal_source_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21087–21091

```
21090 Возвращает _internal_source_file()
```

<a id="sym-1887059"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21093 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::GeneratedCodeInfo_Annotation::set_source_file(Arg_ && arg,Args_...args)
```

AST · строки 21093–21098

```
21094 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21095 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
21096 Вызывает _impl_.source_file_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1887060"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::mutable_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21099 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::mutable_source_file()
```

Границы Ctags · строки 21099–21104

```
21101 Объявляет — std::string* _s = _internal_mutable_source_file();
21103 Возвращает _s
```

<a id="sym-1887061"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21105 · function

```
const std::string & google::protobuf::GeneratedCodeInfo_Annotation::_internal_source_file() const
```

Границы Ctags · строки 21105–21108

```
21106 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21107 Возвращает _impl_.source_file_.Get()
```

<a id="sym-1887062"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21109 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_source_file(const std::string & value)
```

AST · строки 21109–21113

```
21110 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21111 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
21112 Вызывает _impl_.source_file_.Set(value, GetArena())
```

<a id="sym-1887063"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21114 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo_Annotation::_internal_mutable_source_file()
```

Границы Ctags · строки 21114–21118

```
21115 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21116 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
21117 Возвращает _impl_.source_file_.Mutable( GetArena())
```

<a id="sym-1887064"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::release_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21119 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::GeneratedCodeInfo_Annotation::release_source_file()
```

Границы Ctags · строки 21119–21131

```
21120 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21122 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
21123   Возвращает nullptr
21125 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
21126 Объявляет — auto* released = _impl_.source_file_.Release();
21127 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
21128   Вызывает _impl_.source_file_.Set("", GetArena())
21130 Возвращает released
```

<a id="sym-1887065"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_allocated_source_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21132 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_allocated_source_file(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 21132–21144

```
21133 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21134 Если (value != nullptr)
21135   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
21136 Иначе
21137   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
21139 Вызывает _impl_.source_file_.SetAllocated(value, GetArena())
21140 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.source_file_.IsDefault())
21141   Вызывает _impl_.source_file_.Set("", GetArena())
```

<a id="sym-1887066"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21147 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_begin() const
```

AST · строки 21147–21150

```
21148 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
21149 Возвращает value
```

<a id="sym-1887067"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21151 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_begin()
```

AST · строки 21151–21155

```
21152 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21153 Записывает в _impl_.begin_ значение 0
21154 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1887068"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21156 · function

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::begin() const
```

Возвращает результат _internal_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21156–21159

```
21158 Возвращает _internal_begin()
```

<a id="sym-1887069"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21160 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_begin(::int32_t value)
```

AST · строки 21160–21164

```
21161 Вызывает _internal_set_begin(value)
21162 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1887070"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21165 · function

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::_internal_begin() const
```

AST · строки 21165–21168

```
21166 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21167 Возвращает _impl_.begin_
```

<a id="sym-1887071"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21169 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_begin(::int32_t value)
```

AST · строки 21169–21172

```
21170 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21171 Записывает в _impl_.begin_ значение value
```

<a id="sym-1887072"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21175 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_end() const
```

AST · строки 21175–21178

```
21176 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
21177 Возвращает value
```

<a id="sym-1887073"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21179 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_end()
```

AST · строки 21179–21183

```
21180 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21181 Записывает в _impl_.end_ значение 0
21182 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1887074"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21184 · function

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::end() const
```

Возвращает результат _internal_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21184–21187

```
21186 Возвращает _internal_end()
```

<a id="sym-1887075"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21188 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_end(::int32_t value)
```

AST · строки 21188–21192

```
21189 Вызывает _internal_set_end(value)
21190 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1887076"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21193 · function

```
::int32_t google::protobuf::GeneratedCodeInfo_Annotation::_internal_end() const
```

AST · строки 21193–21196

```
21194 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21195 Возвращает _impl_.end_
```

<a id="sym-1887077"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21197 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_end(::int32_t value)
```

AST · строки 21197–21200

```
21198 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21199 Записывает в _impl_.end_ значение value
```

<a id="sym-1887078"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::has_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21203 · function

```
bool google::protobuf::GeneratedCodeInfo_Annotation::has_semantic() const
```

AST · строки 21203–21206

```
21204 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
21205 Возвращает value
```

<a id="sym-1887079"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::clear_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21207 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::clear_semantic()
```

AST · строки 21207–21211

```
21208 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21209 Записывает в _impl_.semantic_ значение 0
21210 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1887080"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21212 · function

```
::google::protobuf::GeneratedCodeInfo_Annotation_Semantic google::protobuf::GeneratedCodeInfo_Annotation::semantic() const
```

Возвращает результат _internal_semantic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21212–21215

```
21214 Возвращает _internal_semantic()
```

<a id="sym-1887081"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::set_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21216 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::set_semantic(::google::protobuf::GeneratedCodeInfo_Annotation_Semantic value)
```

AST · строки 21216–21220

```
21217 Вызывает _internal_set_semantic(value)
21218 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1887082"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21221 · function

```
::google::protobuf::GeneratedCodeInfo_Annotation_Semantic google::protobuf::GeneratedCodeInfo_Annotation::_internal_semantic() const
```

AST · строки 21221–21224

```
21222 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21223 Возвращает static_cast<::google::protobuf::GeneratedCodeInfo_Annotation_Semantic>(_impl_.semantic_)
```

<a id="sym-1887083"></a>

## google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_semantic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21225 · function

```
void google::protobuf::GeneratedCodeInfo_Annotation::_internal_set_semantic(::google::protobuf::GeneratedCodeInfo_Annotation_Semantic value)
```

AST · строки 21225–21231

```
21226 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21228 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::google::protobuf::GeneratedCodeInfo_Annotation_Semantic_internal_data_))
21230 Записывает в _impl_.semantic_ значение value
```

<a id="sym-1887084"></a>

## google::protobuf::GeneratedCodeInfo::_internal_annotation_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21238 · function

```
int google::protobuf::GeneratedCodeInfo::_internal_annotation_size() const
```

AST · строки 21238–21240

```
21239 Возвращает _internal_annotation().size()
```

<a id="sym-1887085"></a>

## google::protobuf::GeneratedCodeInfo::annotation_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21241 · function

```
int google::protobuf::GeneratedCodeInfo::annotation_size() const
```

Возвращает результат _internal_annotation_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21241–21243

```
21242 Возвращает _internal_annotation_size()
```

<a id="sym-1887086"></a>

## google::protobuf::GeneratedCodeInfo::clear_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21244 · function

```
void google::protobuf::GeneratedCodeInfo::clear_annotation()
```

AST · строки 21244–21247

```
21245 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21246 Вызывает _impl_.annotation_.Clear()
```

<a id="sym-1887087"></a>

## google::protobuf::GeneratedCodeInfo::mutable_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21248 · function

```
::google::protobuf::GeneratedCodeInfo_Annotation * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo::mutable_annotation(int index)
```

Границы Ctags · строки 21248–21252

```
21251 Возвращает _internal_mutable_annotation()->Mutable(index)
```

<a id="sym-1887088"></a>

## google::protobuf::GeneratedCodeInfo::mutable_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21253 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::GeneratedCodeInfo_Annotation> * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo::mutable_annotation()
```

Границы Ctags · строки 21253–21258

```
21256 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21257 Возвращает _internal_mutable_annotation()
```

<a id="sym-1887089"></a>

## google::protobuf::GeneratedCodeInfo::annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21259 · function

```
const::google::protobuf::GeneratedCodeInfo_Annotation & google::protobuf::GeneratedCodeInfo::annotation(int index) const
```

Границы Ctags · строки 21259–21263

```
21262 Возвращает _internal_annotation().Get(index)
```

<a id="sym-1887090"></a>

## google::protobuf::GeneratedCodeInfo::add_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21264 · function

```
::google::protobuf::GeneratedCodeInfo_Annotation * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo::add_annotation()
```

Границы Ctags · строки 21264–21270

```
21266 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
21267 Объявляет — ::google::protobuf::GeneratedCodeInfo_Annotation* _add = _internal_mutable_annotation()->Add();
21269 Возвращает _add
```

<a id="sym-1887091"></a>

## google::protobuf::GeneratedCodeInfo::annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21271 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::GeneratedCodeInfo_Annotation> & google::protobuf::GeneratedCodeInfo::annotation() const
```

Возвращает результат _internal_annotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21271–21275

```
21274 Возвращает _internal_annotation()
```

<a id="sym-1887092"></a>

## google::protobuf::GeneratedCodeInfo::_internal_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21277 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::GeneratedCodeInfo_Annotation> & google::protobuf::GeneratedCodeInfo::_internal_annotation() const
```

AST · строки 21277–21280

```
21278 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21279 Возвращает _impl_.annotation_
```

<a id="sym-1887093"></a>

## google::protobuf::GeneratedCodeInfo::_internal_mutable_annotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21282 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::GeneratedCodeInfo_Annotation> * PROTOBUF_NONNULL google::protobuf::GeneratedCodeInfo::_internal_mutable_annotation()
```

AST · строки 21282–21285

```
21283 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
21284 Возвращает &_impl_.annotation_
```

<a id="sym-1887094"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21302 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21302–21304

```
21303 Возвращает ::google::protobuf::ExtensionRangeOptions_VerificationState_descriptor()
```

<a id="sym-1887095"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21308 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21308–21310

```
21309 Возвращает ::google::protobuf::FieldDescriptorProto_Type_descriptor()
```

<a id="sym-1887096"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21314 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21314–21316

```
21315 Возвращает ::google::protobuf::FieldDescriptorProto_Label_descriptor()
```

<a id="sym-1887097"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21320 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21320–21322

```
21321 Возвращает ::google::protobuf::FileOptions_OptimizeMode_descriptor()
```

<a id="sym-1887098"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21326 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21326–21328

```
21327 Возвращает ::google::protobuf::FieldOptions_CType_descriptor()
```

<a id="sym-1887099"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21332 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21332–21334

```
21333 Возвращает ::google::protobuf::FieldOptions_JSType_descriptor()
```

<a id="sym-1887100"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21338 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21338–21340

```
21339 Возвращает ::google::protobuf::FieldOptions_OptionRetention_descriptor()
```

<a id="sym-1887101"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21344 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21344–21346

```
21345 Возвращает ::google::protobuf::FieldOptions_OptionTargetType_descriptor()
```

<a id="sym-1887102"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21350 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21350–21352

```
21351 Возвращает ::google::protobuf::MethodOptions_IdempotencyLevel_descriptor()
```

<a id="sym-1887103"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21356 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21356–21358

```
21357 Возвращает ::google::protobuf::FeatureSet_FieldPresence_descriptor()
```

<a id="sym-1887104"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21362 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21362–21364

```
21363 Возвращает ::google::protobuf::FeatureSet_EnumType_descriptor()
```

<a id="sym-1887105"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21368 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21368–21370

```
21369 Возвращает ::google::protobuf::FeatureSet_RepeatedFieldEncoding_descriptor()
```

<a id="sym-1887106"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21374 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21374–21376

```
21375 Возвращает ::google::protobuf::FeatureSet_Utf8Validation_descriptor()
```

<a id="sym-1887107"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21380 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21380–21382

```
21381 Возвращает ::google::protobuf::FeatureSet_MessageEncoding_descriptor()
```

<a id="sym-1887108"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21386 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21386–21388

```
21387 Возвращает ::google::protobuf::FeatureSet_JsonFormat_descriptor()
```

<a id="sym-1887109"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21392 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21392–21394

```
21393 Возвращает ::google::protobuf::FeatureSet_EnforceNamingStyle_descriptor()
```

<a id="sym-1887110"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21398 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21398–21400

```
21399 Возвращает ::google::protobuf::GeneratedCodeInfo_Annotation_Semantic_descriptor()
```

<a id="sym-1887111"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.pb.h, строка 21404 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 21404–21406

```
21405 Возвращает ::google::protobuf::Edition_descriptor()
```

<a id="sym-1887112"></a>

## google_protobuf_FileDescriptorSet::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 24 · prototype

```
upb_Message google_protobuf_FileDescriptorSet::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887113"></a>

## google_protobuf_FileDescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 25 · prototype

```
upb_Message google_protobuf_FileDescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887114"></a>

## google_protobuf_DescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 26 · prototype

```
upb_Message google_protobuf_DescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887115"></a>

## google_protobuf_DescriptorProto_ExtensionRange::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 27 · prototype

```
upb_Message google_protobuf_DescriptorProto_ExtensionRange::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887116"></a>

## google_protobuf_DescriptorProto_ReservedRange::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 28 · prototype

```
upb_Message google_protobuf_DescriptorProto_ReservedRange::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887117"></a>

## google_protobuf_ExtensionRangeOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 29 · prototype

```
upb_Message google_protobuf_ExtensionRangeOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887118"></a>

## google_protobuf_ExtensionRangeOptions_Declaration::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 30 · prototype

```
upb_Message google_protobuf_ExtensionRangeOptions_Declaration::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887119"></a>

## google_protobuf_FieldDescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 31 · prototype

```
upb_Message google_protobuf_FieldDescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887120"></a>

## google_protobuf_OneofDescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 32 · prototype

```
upb_Message google_protobuf_OneofDescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887121"></a>

## google_protobuf_EnumDescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 33 · prototype

```
upb_Message google_protobuf_EnumDescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887122"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 34 · prototype

```
upb_Message google_protobuf_EnumDescriptorProto_EnumReservedRange::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887123"></a>

## google_protobuf_EnumValueDescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 35 · prototype

```
upb_Message google_protobuf_EnumValueDescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887124"></a>

## google_protobuf_ServiceDescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 36 · prototype

```
upb_Message google_protobuf_ServiceDescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887125"></a>

## google_protobuf_MethodDescriptorProto::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 37 · prototype

```
upb_Message google_protobuf_MethodDescriptorProto::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887126"></a>

## google_protobuf_FileOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 38 · prototype

```
upb_Message google_protobuf_FileOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887127"></a>

## google_protobuf_MessageOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 39 · prototype

```
upb_Message google_protobuf_MessageOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887128"></a>

## google_protobuf_FieldOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 40 · prototype

```
upb_Message google_protobuf_FieldOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887129"></a>

## google_protobuf_FieldOptions_EditionDefault::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 41 · prototype

```
upb_Message google_protobuf_FieldOptions_EditionDefault::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887130"></a>

## google_protobuf_FieldOptions_FeatureSupport::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 42 · prototype

```
upb_Message google_protobuf_FieldOptions_FeatureSupport::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887131"></a>

## google_protobuf_OneofOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 43 · prototype

```
upb_Message google_protobuf_OneofOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887132"></a>

## google_protobuf_EnumOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 44 · prototype

```
upb_Message google_protobuf_EnumOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887133"></a>

## google_protobuf_EnumValueOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 45 · prototype

```
upb_Message google_protobuf_EnumValueOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887134"></a>

## google_protobuf_ServiceOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 46 · prototype

```
upb_Message google_protobuf_ServiceOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887135"></a>

## google_protobuf_MethodOptions::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 47 · prototype

```
upb_Message google_protobuf_MethodOptions::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887136"></a>

## google_protobuf_UninterpretedOption::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 48 · prototype

```
upb_Message google_protobuf_UninterpretedOption::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887137"></a>

## google_protobuf_UninterpretedOption_NamePart::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 49 · prototype

```
upb_Message google_protobuf_UninterpretedOption_NamePart::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887138"></a>

## google_protobuf_FeatureSet::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 50 · prototype

```
upb_Message google_protobuf_FeatureSet::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887139"></a>

## google_protobuf_FeatureSetDefaults::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 51 · prototype

```
upb_Message google_protobuf_FeatureSetDefaults::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887140"></a>

## google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 52 · prototype

```
upb_Message google_protobuf_FeatureSetDefaults_FeatureSetEditionDefault::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887141"></a>

## google_protobuf_SourceCodeInfo::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 53 · prototype

```
upb_Message google_protobuf_SourceCodeInfo::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887142"></a>

## google_protobuf_SourceCodeInfo_Location::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 54 · prototype

```
upb_Message google_protobuf_SourceCodeInfo_Location::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887143"></a>

## google_protobuf_GeneratedCodeInfo::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 55 · prototype

```
upb_Message google_protobuf_GeneratedCodeInfo::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887144"></a>

## google_protobuf_GeneratedCodeInfo_Annotation::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 56 · prototype

```
upb_Message google_protobuf_GeneratedCodeInfo_Annotation::UPB_PRIVATE(base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1887145"></a>

## google_protobuf_FileDescriptorSet_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 201 · function

```
UPB_INLINE google_protobuf_FileDescriptorSet * google_protobuf_FileDescriptorSet_new(upb_Arena * arena)
```

Границы Ctags · строки 201–203

```
202 Возвращает (google_protobuf_FileDescriptorSet*)_upb_Message_New(&google__protobuf__FileDescriptorSet_msg_init, arena)
```

<a id="sym-1887146"></a>

## google_protobuf_FileDescriptorSet_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 204 · function

```
UPB_INLINE google_protobuf_FileDescriptorSet * google_protobuf_FileDescriptorSet_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 204–212

```
205 Объявляет — google_protobuf_FileDescriptorSet* ret = google_protobuf_FileDescriptorSet_new(arena);
206 Если (!ret)
206   Возвращает NULL
207 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FileDescriptorSet_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
209   Возвращает NULL
211 Возвращает ret
```

<a id="sym-1887147"></a>

## google_protobuf_FileDescriptorSet_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 213 · function

```
UPB_INLINE google_protobuf_FileDescriptorSet * google_protobuf_FileDescriptorSet_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 213–223

```
216 Объявляет — google_protobuf_FileDescriptorSet* ret = google_protobuf_FileDescriptorSet_new(arena);
217 Если (!ret)
217   Возвращает NULL
218 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FileDescriptorSet_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
220   Возвращает NULL
222 Возвращает ret
```

<a id="sym-1887148"></a>

## google_protobuf_FileDescriptorSet_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 224 · function

```
UPB_INLINE char * google_protobuf_FileDescriptorSet_serialize(const google_protobuf_FileDescriptorSet * msg,upb_Arena * arena,size_t * len)
```

AST · строки 224–228

```
225 Объявляет — char* ptr;
226 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FileDescriptorSet_msg_init, 0, arena, &ptr, len)
227 Возвращает ptr
```

<a id="sym-1887149"></a>

## google_protobuf_FileDescriptorSet_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 229 · function

```
UPB_INLINE char * google_protobuf_FileDescriptorSet_serialize_ex(const google_protobuf_FileDescriptorSet * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 229–234

```
231 Объявляет — char* ptr;
232 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FileDescriptorSet_msg_init, options, arena, &ptr, len)
233 Возвращает ptr
```

<a id="sym-1887150"></a>

## google_protobuf_FileDescriptorSet_clear_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 235 · function

```
UPB_INLINE void google_protobuf_FileDescriptorSet_clear_file(google_protobuf_FileDescriptorSet * msg)
```

AST · строки 235–238

```
236 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
237 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887151"></a>

## google_protobuf_FileDescriptorSet_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 239 · function

```
UPB_INLINE const google_protobuf_FileDescriptorProto * const * google_protobuf_FileDescriptorSet_file(const google_protobuf_FileDescriptorSet * msg,size_t * size)
```

Границы Ctags · строки 239–250

```
240 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
241 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FileDescriptorProto_msg_init)
242 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
243 Если (arr)
244   Если (size)
244     Записывает в *size значение arr->UPB_PRIVATE(size)
245   Возвращает (const google_protobuf_FileDescriptorProto* const*)upb_Array_DataPtr(arr)
246 Иначе
247   Если (size)
247     Записывает в *size значение 0
248   Возвращает NULL
```

<a id="sym-1887152"></a>

## _google_protobuf_FileDescriptorSet_file_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 251 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorSet_file_upb_array(const google_protobuf_FileDescriptorSet * msg,size_t * size)
```

AST · строки 251–259

```
252 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
253 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FileDescriptorProto_msg_init)
254 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
255 Если (size)
256   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
258 Возвращает arr
```

<a id="sym-1887153"></a>

## _google_protobuf_FileDescriptorSet_file_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 260 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorSet_file_mutable_upb_array(google_protobuf_FileDescriptorSet * msg,size_t * size,upb_Arena * arena)
```

AST · строки 260–269

```
261 Объявляет — const upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
262 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FileDescriptorProto_msg_init)
263 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
265 Если (size)
266   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
268 Возвращает arr
```

<a id="sym-1887154"></a>

## google_protobuf_FileDescriptorSet_mutable_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 271 · function

```
UPB_INLINE google_protobuf_FileDescriptorProto ** google_protobuf_FileDescriptorSet_mutable_file(google_protobuf_FileDescriptorSet * msg,size_t * size)
```

Границы Ctags · строки 271–282

```
272 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
273 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FileDescriptorProto_msg_init)
274 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
275 Если (arr)
276   Если (size)
276     Записывает в *size значение arr->UPB_PRIVATE(size)
277   Возвращает (google_protobuf_FileDescriptorProto**)upb_Array_MutableDataPtr(arr)
278 Иначе
279   Если (size)
279     Записывает в *size значение 0
280   Возвращает NULL
```

<a id="sym-1887155"></a>

## google_protobuf_FileDescriptorSet_resize_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 283 · function

```
UPB_INLINE google_protobuf_FileDescriptorProto ** google_protobuf_FileDescriptorSet_resize_file(google_protobuf_FileDescriptorSet * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 283–287

```
284 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
285 Возвращает (google_protobuf_FileDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887156"></a>

## google_protobuf_FileDescriptorSet_add_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 288 · function

```
UPB_INLINE struct google_protobuf_FileDescriptorProto * google_protobuf_FileDescriptorSet_add_file(google_protobuf_FileDescriptorSet * msg,upb_Arena * arena)
```

AST · строки 288–302

```
289 Объявляет — upb_MiniTableField field = {1, 8, 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
290 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FileDescriptorProto_msg_init)
291 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
293 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
295   Возвращает NULL
297 Объявляет — struct google_protobuf_FileDescriptorProto* sub = (struct google_protobuf_FileDescriptorProto*)_upb_Message_New(&google__protobuf__FileDescriptorProto_msg_init, arena);
298 Если (!arr || !sub)
298   Возвращает NULL
299 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
301 Возвращает sub
```

<a id="sym-1887157"></a>

## google_protobuf_FileDescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 306 · function

```
UPB_INLINE google_protobuf_FileDescriptorProto * google_protobuf_FileDescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 306–308

```
307 Возвращает (google_protobuf_FileDescriptorProto*)_upb_Message_New(&google__protobuf__FileDescriptorProto_msg_init, arena)
```

<a id="sym-1887158"></a>

## google_protobuf_FileDescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 309 · function

```
UPB_INLINE google_protobuf_FileDescriptorProto * google_protobuf_FileDescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 309–317

```
310 Объявляет — google_protobuf_FileDescriptorProto* ret = google_protobuf_FileDescriptorProto_new(arena);
311 Если (!ret)
311   Возвращает NULL
312 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FileDescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
314   Возвращает NULL
316 Возвращает ret
```

<a id="sym-1887159"></a>

## google_protobuf_FileDescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 318 · function

```
UPB_INLINE google_protobuf_FileDescriptorProto * google_protobuf_FileDescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 318–328

```
321 Объявляет — google_protobuf_FileDescriptorProto* ret = google_protobuf_FileDescriptorProto_new(arena);
322 Если (!ret)
322   Возвращает NULL
323 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FileDescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
325   Возвращает NULL
327 Возвращает ret
```

<a id="sym-1887160"></a>

## google_protobuf_FileDescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 329 · function

```
UPB_INLINE char * google_protobuf_FileDescriptorProto_serialize(const google_protobuf_FileDescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 329–333

```
330 Объявляет — char* ptr;
331 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FileDescriptorProto_msg_init, 0, arena, &ptr, len)
332 Возвращает ptr
```

<a id="sym-1887161"></a>

## google_protobuf_FileDescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 334 · function

```
UPB_INLINE char * google_protobuf_FileDescriptorProto_serialize_ex(const google_protobuf_FileDescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 334–339

```
336 Объявляет — char* ptr;
337 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FileDescriptorProto_msg_init, options, arena, &ptr, len)
338 Возвращает ptr
```

<a id="sym-1887162"></a>

## google_protobuf_FileDescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 340 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_name(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 340–343

```
341 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(52, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
342 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887163"></a>

## google_protobuf_FileDescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 344 · function

```
UPB_INLINE upb_StringView google_protobuf_FileDescriptorProto_name(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 344–351

```
345 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
346 Объявляет — upb_StringView ret;
347 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(52, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
348 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
350 Возвращает ret
```

<a id="sym-1887164"></a>

## google_protobuf_FileDescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 352 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_has_name(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 352–355

```
353 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(52, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
354 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887165"></a>

## google_protobuf_FileDescriptorProto_clear_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 356 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_package(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 356–359

```
357 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(60, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
358 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887166"></a>

## google_protobuf_FileDescriptorProto_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 360 · function

```
UPB_INLINE upb_StringView google_protobuf_FileDescriptorProto_package(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 360–367

```
361 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
362 Объявляет — upb_StringView ret;
363 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(60, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
364 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
366 Возвращает ret
```

<a id="sym-1887167"></a>

## google_protobuf_FileDescriptorProto_has_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 368 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_has_package(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 368–371

```
369 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(60, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
370 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887168"></a>

## google_protobuf_FileDescriptorProto_clear_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 372 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_dependency(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 372–375

```
373 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(12, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
374 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887169"></a>

## google_protobuf_FileDescriptorProto_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 376 · function

```
UPB_INLINE upb_StringView const * google_protobuf_FileDescriptorProto_dependency(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 376–386

```
377 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(12, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
378 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
379 Если (arr)
380   Если (size)
380     Записывает в *size значение arr->UPB_PRIVATE(size)
381   Возвращает (upb_StringView const*)upb_Array_DataPtr(arr)
382 Иначе
383   Если (size)
383     Записывает в *size значение 0
384   Возвращает NULL
```

<a id="sym-1887170"></a>

## _google_protobuf_FileDescriptorProto_dependency_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 387 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorProto_dependency_upb_array(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 387–394

```
388 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(12, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
389 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
390 Если (size)
391   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
393 Возвращает arr
```

<a id="sym-1887171"></a>

## _google_protobuf_FileDescriptorProto_dependency_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 395 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorProto_dependency_mutable_upb_array(google_protobuf_FileDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 395–403

```
396 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(12, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
397 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
399 Если (size)
400   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
402 Возвращает arr
```

<a id="sym-1887172"></a>

## google_protobuf_FileDescriptorProto_clear_message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 404 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_message_type(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 404–407

```
405 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 72), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
406 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887173"></a>

## google_protobuf_FileDescriptorProto_message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 408 · function

```
UPB_INLINE const google_protobuf_DescriptorProto * const * google_protobuf_FileDescriptorProto_message_type(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 408–419

```
409 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 72), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
410 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
411 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
412 Если (arr)
413   Если (size)
413     Записывает в *size значение arr->UPB_PRIVATE(size)
414   Возвращает (const google_protobuf_DescriptorProto* const*)upb_Array_DataPtr(arr)
415 Иначе
416   Если (size)
416     Записывает в *size значение 0
417   Возвращает NULL
```

<a id="sym-1887174"></a>

## _google_protobuf_FileDescriptorProto_message_type_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 420 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorProto_message_type_upb_array(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 420–428

```
421 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 72), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
422 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
423 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
424 Если (size)
425   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
427 Возвращает arr
```

<a id="sym-1887175"></a>

## _google_protobuf_FileDescriptorProto_message_type_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 429 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorProto_message_type_mutable_upb_array(google_protobuf_FileDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 429–438

```
430 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 72), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
431 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
432 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
434 Если (size)
435   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
437 Возвращает arr
```

<a id="sym-1887176"></a>

## google_protobuf_FileDescriptorProto_clear_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 439 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_enum_type(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 439–442

```
440 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 80), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
441 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887177"></a>

## google_protobuf_FileDescriptorProto_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 443 · function

```
UPB_INLINE const google_protobuf_EnumDescriptorProto * const * google_protobuf_FileDescriptorProto_enum_type(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 443–454

```
444 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 80), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
445 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
446 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
447 Если (arr)
448   Если (size)
448     Записывает в *size значение arr->UPB_PRIVATE(size)
449   Возвращает (const google_protobuf_EnumDescriptorProto* const*)upb_Array_DataPtr(arr)
450 Иначе
451   Если (size)
451     Записывает в *size значение 0
452   Возвращает NULL
```

<a id="sym-1887178"></a>

## _google_protobuf_FileDescriptorProto_enum_type_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 455 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorProto_enum_type_upb_array(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 455–463

```
456 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 80), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
457 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
458 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
459 Если (size)
460   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
462 Возвращает arr
```

<a id="sym-1887179"></a>

## _google_protobuf_FileDescriptorProto_enum_type_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 464 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorProto_enum_type_mutable_upb_array(google_protobuf_FileDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 464–473

```
465 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(20, 80), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
466 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
467 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
469 Если (size)
470   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
472 Возвращает arr
```

<a id="sym-1887180"></a>

## google_protobuf_FileDescriptorProto_clear_service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 474 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_service(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 474–477

```
475 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(24, 88), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
476 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887181"></a>

## google_protobuf_FileDescriptorProto_service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 478 · function

```
UPB_INLINE const google_protobuf_ServiceDescriptorProto * const * google_protobuf_FileDescriptorProto_service(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 478–489

```
479 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(24, 88), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
480 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ServiceDescriptorProto_msg_init)
481 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
482 Если (arr)
483   Если (size)
483     Записывает в *size значение arr->UPB_PRIVATE(size)
484   Возвращает (const google_protobuf_ServiceDescriptorProto* const*)upb_Array_DataPtr(arr)
485 Иначе
486   Если (size)
486     Записывает в *size значение 0
487   Возвращает NULL
```

<a id="sym-1887182"></a>

## _google_protobuf_FileDescriptorProto_service_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 490 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorProto_service_upb_array(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 490–498

```
491 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(24, 88), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
492 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ServiceDescriptorProto_msg_init)
493 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
494 Если (size)
495   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
497 Возвращает arr
```

<a id="sym-1887183"></a>

## _google_protobuf_FileDescriptorProto_service_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 499 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorProto_service_mutable_upb_array(google_protobuf_FileDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 499–508

```
500 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(24, 88), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
501 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ServiceDescriptorProto_msg_init)
502 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
504 Если (size)
505   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
507 Возвращает arr
```

<a id="sym-1887184"></a>

## google_protobuf_FileDescriptorProto_clear_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 509 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_extension(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 509–512

```
510 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(28, 96), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
511 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887185"></a>

## google_protobuf_FileDescriptorProto_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 513 · function

```
UPB_INLINE const google_protobuf_FieldDescriptorProto * const * google_protobuf_FileDescriptorProto_extension(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 513–524

```
514 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(28, 96), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
515 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
516 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
517 Если (arr)
518   Если (size)
518     Записывает в *size значение arr->UPB_PRIVATE(size)
519   Возвращает (const google_protobuf_FieldDescriptorProto* const*)upb_Array_DataPtr(arr)
520 Иначе
521   Если (size)
521     Записывает в *size значение 0
522   Возвращает NULL
```

<a id="sym-1887186"></a>

## _google_protobuf_FileDescriptorProto_extension_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 525 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorProto_extension_upb_array(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 525–533

```
526 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(28, 96), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
527 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
528 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
529 Если (size)
530   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
532 Возвращает arr
```

<a id="sym-1887187"></a>

## _google_protobuf_FileDescriptorProto_extension_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 534 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorProto_extension_mutable_upb_array(google_protobuf_FileDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 534–543

```
535 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(28, 96), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
536 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
537 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
539 Если (size)
540   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
542 Возвращает arr
```

<a id="sym-1887188"></a>

## google_protobuf_FileDescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 544 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_options(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 544–547

```
545 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 104), 66, 4, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
546 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887189"></a>

## google_protobuf_FileDescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 548 · function

```
UPB_INLINE const google_protobuf_FileOptions * google_protobuf_FileDescriptorProto_options(const google_protobuf_FileDescriptorProto * msg)
```

Границы Ctags · строки 548–556

```
549 Объявляет — const google_protobuf_FileOptions* default_val = NULL;
550 Объявляет — const google_protobuf_FileOptions* ret;
551 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 104), 66, 4, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
552 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FileOptions_msg_init)
553 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
555 Возвращает ret
```

<a id="sym-1887190"></a>

## google_protobuf_FileDescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 557 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_has_options(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 557–560

```
558 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 104), 66, 4, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
559 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887191"></a>

## google_protobuf_FileDescriptorProto_clear_source_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 561 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_source_code_info(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 561–564

```
562 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(36, 112), 67, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
563 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887192"></a>

## google_protobuf_FileDescriptorProto_source_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 565 · function

```
UPB_INLINE const google_protobuf_SourceCodeInfo * google_protobuf_FileDescriptorProto_source_code_info(const google_protobuf_FileDescriptorProto * msg)
```

Границы Ctags · строки 565–573

```
566 Объявляет — const google_protobuf_SourceCodeInfo* default_val = NULL;
567 Объявляет — const google_protobuf_SourceCodeInfo* ret;
568 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(36, 112), 67, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
569 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__SourceCodeInfo_msg_init)
570 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
572 Возвращает ret
```

<a id="sym-1887193"></a>

## google_protobuf_FileDescriptorProto_has_source_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 574 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_has_source_code_info(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 574–577

```
575 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(36, 112), 67, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
576 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887194"></a>

## google_protobuf_FileDescriptorProto_clear_public_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 578 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_public_dependency(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 578–581

```
579 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(40, 120), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
580 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887195"></a>

## google_protobuf_FileDescriptorProto_public_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 582 · function

```
UPB_INLINE int32_t const * google_protobuf_FileDescriptorProto_public_dependency(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 582–592

```
583 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(40, 120), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
584 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
585 Если (arr)
586   Если (size)
586     Записывает в *size значение arr->UPB_PRIVATE(size)
587   Возвращает (int32_t const*)upb_Array_DataPtr(arr)
588 Иначе
589   Если (size)
589     Записывает в *size значение 0
590   Возвращает NULL
```

<a id="sym-1887196"></a>

## _google_protobuf_FileDescriptorProto_public_dependency_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 593 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorProto_public_dependency_upb_array(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 593–600

```
594 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(40, 120), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
595 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
596 Если (size)
597   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
599 Возвращает arr
```

<a id="sym-1887197"></a>

## _google_protobuf_FileDescriptorProto_public_dependency_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 601 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorProto_public_dependency_mutable_upb_array(google_protobuf_FileDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 601–609

```
602 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(40, 120), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
603 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
605 Если (size)
606   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
608 Возвращает arr
```

<a id="sym-1887198"></a>

## google_protobuf_FileDescriptorProto_clear_weak_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 610 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_weak_dependency(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 610–613

```
611 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(44, 128), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
612 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887199"></a>

## google_protobuf_FileDescriptorProto_weak_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 614 · function

```
UPB_INLINE int32_t const * google_protobuf_FileDescriptorProto_weak_dependency(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 614–624

```
615 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(44, 128), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
616 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
617 Если (arr)
618   Если (size)
618     Записывает в *size значение arr->UPB_PRIVATE(size)
619   Возвращает (int32_t const*)upb_Array_DataPtr(arr)
620 Иначе
621   Если (size)
621     Записывает в *size значение 0
622   Возвращает NULL
```

<a id="sym-1887200"></a>

## _google_protobuf_FileDescriptorProto_weak_dependency_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 625 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileDescriptorProto_weak_dependency_upb_array(const google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 625–632

```
626 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(44, 128), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
627 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
628 Если (size)
629   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
631 Возвращает arr
```

<a id="sym-1887201"></a>

## _google_protobuf_FileDescriptorProto_weak_dependency_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 633 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileDescriptorProto_weak_dependency_mutable_upb_array(google_protobuf_FileDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 633–641

```
634 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(44, 128), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
635 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
637 Если (size)
638   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
640 Возвращает arr
```

<a id="sym-1887202"></a>

## google_protobuf_FileDescriptorProto_clear_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 642 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_syntax(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 642–645

```
643 Объявляет — const upb_MiniTableField field = {12, UPB_SIZE(68, 48), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
644 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887203"></a>

## google_protobuf_FileDescriptorProto_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 646 · function

```
UPB_INLINE upb_StringView google_protobuf_FileDescriptorProto_syntax(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 646–653

```
647 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
648 Объявляет — upb_StringView ret;
649 Объявляет — const upb_MiniTableField field = {12, UPB_SIZE(68, 48), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
650 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
652 Возвращает ret
```

<a id="sym-1887204"></a>

## google_protobuf_FileDescriptorProto_has_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 654 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_has_syntax(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 654–657

```
655 Объявляет — const upb_MiniTableField field = {12, UPB_SIZE(68, 48), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
656 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887205"></a>

## google_protobuf_FileDescriptorProto_clear_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 658 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_clear_edition(google_protobuf_FileDescriptorProto * msg)
```

AST · строки 658–661

```
659 Объявляет — const upb_MiniTableField field = {14, UPB_SIZE(48, 12), 69, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
660 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887206"></a>

## google_protobuf_FileDescriptorProto_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 662 · function

```
UPB_INLINE int32_t google_protobuf_FileDescriptorProto_edition(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 662–669

```
663 Объявляет — int32_t default_val = 0;
664 Объявляет — int32_t ret;
665 Объявляет — const upb_MiniTableField field = {14, UPB_SIZE(48, 12), 69, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
666 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
668 Возвращает ret
```

<a id="sym-1887207"></a>

## google_protobuf_FileDescriptorProto_has_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 670 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_has_edition(const google_protobuf_FileDescriptorProto * msg)
```

AST · строки 670–673

```
671 Объявляет — const upb_MiniTableField field = {14, UPB_SIZE(48, 12), 69, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
672 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887208"></a>

## google_protobuf_FileDescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 675 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_set_name(google_protobuf_FileDescriptorProto * msg,upb_StringView value)
```

AST · строки 675–678

```
676 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(52, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
677 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887209"></a>

## google_protobuf_FileDescriptorProto_set_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 679 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_set_package(google_protobuf_FileDescriptorProto * msg,upb_StringView value)
```

AST · строки 679–682

```
680 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(60, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
681 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887210"></a>

## google_protobuf_FileDescriptorProto_mutable_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 683 · function

```
UPB_INLINE upb_StringView * google_protobuf_FileDescriptorProto_mutable_dependency(google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 683–693

```
684 Объявляет — upb_MiniTableField field = {3, UPB_SIZE(12, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
685 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
686 Если (arr)
687   Если (size)
687     Записывает в *size значение arr->UPB_PRIVATE(size)
688   Возвращает (upb_StringView*)upb_Array_MutableDataPtr(arr)
689 Иначе
690   Если (size)
690     Записывает в *size значение 0
691   Возвращает NULL
```

<a id="sym-1887211"></a>

## google_protobuf_FileDescriptorProto_resize_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 694 · function

```
UPB_INLINE upb_StringView * google_protobuf_FileDescriptorProto_resize_dependency(google_protobuf_FileDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 694–698

```
695 Объявляет — upb_MiniTableField field = {3, UPB_SIZE(12, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
696 Возвращает (upb_StringView*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887212"></a>

## google_protobuf_FileDescriptorProto_add_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 699 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_add_dependency(google_protobuf_FileDescriptorProto * msg,upb_StringView val,upb_Arena * arena)
```

AST · строки 699–710

```
700 Объявляет — upb_MiniTableField field = {3, UPB_SIZE(12, 64), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
701 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
703 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
705   Возвращает false
707 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
709 Возвращает true
```

<a id="sym-1887213"></a>

## google_protobuf_FileDescriptorProto_mutable_message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 711 · function

```
UPB_INLINE google_protobuf_DescriptorProto ** google_protobuf_FileDescriptorProto_mutable_message_type(google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 711–722

```
712 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(16, 72), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
713 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
714 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
715 Если (arr)
716   Если (size)
716     Записывает в *size значение arr->UPB_PRIVATE(size)
717   Возвращает (google_protobuf_DescriptorProto**)upb_Array_MutableDataPtr(arr)
718 Иначе
719   Если (size)
719     Записывает в *size значение 0
720   Возвращает NULL
```

<a id="sym-1887214"></a>

## google_protobuf_FileDescriptorProto_resize_message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 723 · function

```
UPB_INLINE google_protobuf_DescriptorProto ** google_protobuf_FileDescriptorProto_resize_message_type(google_protobuf_FileDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 723–727

```
724 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(16, 72), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
725 Возвращает (google_protobuf_DescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887215"></a>

## google_protobuf_FileDescriptorProto_add_message_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 728 · function

```
UPB_INLINE struct google_protobuf_DescriptorProto * google_protobuf_FileDescriptorProto_add_message_type(google_protobuf_FileDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 728–742

```
729 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(16, 72), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
730 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
731 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
733 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
735   Возвращает NULL
737 Объявляет — struct google_protobuf_DescriptorProto* sub = (struct google_protobuf_DescriptorProto*)_upb_Message_New(&google__protobuf__DescriptorProto_msg_init, arena);
738 Если (!arr || !sub)
738   Возвращает NULL
739 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
741 Возвращает sub
```

<a id="sym-1887216"></a>

## google_protobuf_FileDescriptorProto_mutable_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 743 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto ** google_protobuf_FileDescriptorProto_mutable_enum_type(google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 743–754

```
744 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(20, 80), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
745 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
746 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
747 Если (arr)
748   Если (size)
748     Записывает в *size значение arr->UPB_PRIVATE(size)
749   Возвращает (google_protobuf_EnumDescriptorProto**)upb_Array_MutableDataPtr(arr)
750 Иначе
751   Если (size)
751     Записывает в *size значение 0
752   Возвращает NULL
```

<a id="sym-1887217"></a>

## google_protobuf_FileDescriptorProto_resize_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 755 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto ** google_protobuf_FileDescriptorProto_resize_enum_type(google_protobuf_FileDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 755–759

```
756 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(20, 80), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
757 Возвращает (google_protobuf_EnumDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887218"></a>

## google_protobuf_FileDescriptorProto_add_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 760 · function

```
UPB_INLINE struct google_protobuf_EnumDescriptorProto * google_protobuf_FileDescriptorProto_add_enum_type(google_protobuf_FileDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 760–774

```
761 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(20, 80), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
762 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
763 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
765 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
767   Возвращает NULL
769 Объявляет — struct google_protobuf_EnumDescriptorProto* sub = (struct google_protobuf_EnumDescriptorProto*)_upb_Message_New(&google__protobuf__EnumDescriptorProto_msg_init, arena);
770 Если (!arr || !sub)
770   Возвращает NULL
771 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
773 Возвращает sub
```

<a id="sym-1887219"></a>

## google_protobuf_FileDescriptorProto_mutable_service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 775 · function

```
UPB_INLINE google_protobuf_ServiceDescriptorProto ** google_protobuf_FileDescriptorProto_mutable_service(google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 775–786

```
776 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(24, 88), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
777 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ServiceDescriptorProto_msg_init)
778 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
779 Если (arr)
780   Если (size)
780     Записывает в *size значение arr->UPB_PRIVATE(size)
781   Возвращает (google_protobuf_ServiceDescriptorProto**)upb_Array_MutableDataPtr(arr)
782 Иначе
783   Если (size)
783     Записывает в *size значение 0
784   Возвращает NULL
```

<a id="sym-1887220"></a>

## google_protobuf_FileDescriptorProto_resize_service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 787 · function

```
UPB_INLINE google_protobuf_ServiceDescriptorProto ** google_protobuf_FileDescriptorProto_resize_service(google_protobuf_FileDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 787–791

```
788 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(24, 88), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
789 Возвращает (google_protobuf_ServiceDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887221"></a>

## google_protobuf_FileDescriptorProto_add_service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 792 · function

```
UPB_INLINE struct google_protobuf_ServiceDescriptorProto * google_protobuf_FileDescriptorProto_add_service(google_protobuf_FileDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 792–806

```
793 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(24, 88), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
794 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ServiceDescriptorProto_msg_init)
795 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
797 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
799   Возвращает NULL
801 Объявляет — struct google_protobuf_ServiceDescriptorProto* sub = (struct google_protobuf_ServiceDescriptorProto*)_upb_Message_New(&google__protobuf__ServiceDescriptorProto_msg_init, arena);
802 Если (!arr || !sub)
802   Возвращает NULL
803 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
805 Возвращает sub
```

<a id="sym-1887222"></a>

## google_protobuf_FileDescriptorProto_mutable_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 807 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto ** google_protobuf_FileDescriptorProto_mutable_extension(google_protobuf_FileDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 807–818

```
808 Объявляет — upb_MiniTableField field = {7, UPB_SIZE(28, 96), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
809 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
810 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
811 Если (arr)
812   Если (size)
812     Записывает в *size значение arr->UPB_PRIVATE(size)
813   Возвращает (google_protobuf_FieldDescriptorProto**)upb_Array_MutableDataPtr(arr)
814 Иначе
815   Если (size)
815     Записывает в *size значение 0
816   Возвращает NULL
```

<a id="sym-1887223"></a>

## google_protobuf_FileDescriptorProto_resize_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 819 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto ** google_protobuf_FileDescriptorProto_resize_extension(google_protobuf_FileDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 819–823

```
820 Объявляет — upb_MiniTableField field = {7, UPB_SIZE(28, 96), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
821 Возвращает (google_protobuf_FieldDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887224"></a>

## google_protobuf_FileDescriptorProto_add_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 824 · function

```
UPB_INLINE struct google_protobuf_FieldDescriptorProto * google_protobuf_FileDescriptorProto_add_extension(google_protobuf_FileDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 824–838

```
825 Объявляет — upb_MiniTableField field = {7, UPB_SIZE(28, 96), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
826 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
827 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
829 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
831   Возвращает NULL
833 Объявляет — struct google_protobuf_FieldDescriptorProto* sub = (struct google_protobuf_FieldDescriptorProto*)_upb_Message_New(&google__protobuf__FieldDescriptorProto_msg_init, arena);
834 Если (!arr || !sub)
834   Возвращает NULL
835 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
837 Возвращает sub
```

<a id="sym-1887225"></a>

## google_protobuf_FileDescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 839 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_set_options(google_protobuf_FileDescriptorProto * msg,google_protobuf_FileOptions * value)
```

AST · строки 839–843

```
840 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 104), 66, 4, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
841 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FileOptions_msg_init)
842 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887226"></a>

## google_protobuf_FileDescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 844 · function

```
UPB_INLINE struct google_protobuf_FileOptions * google_protobuf_FileDescriptorProto_mutable_options(google_protobuf_FileDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 844–851

```
845 Объявляет — struct google_protobuf_FileOptions* sub = (struct google_protobuf_FileOptions*)google_protobuf_FileDescriptorProto_options(msg);
846 Если (sub == NULL)
847   Записывает в sub значение (struct google_protobuf_FileOptions*)_upb_Message_New(&google__protobuf__FileOptions_msg_init, arena)
848   Если (sub)
848     Вызывает google_protobuf_FileDescriptorProto_set_options(msg, sub)
850 Возвращает sub
```

<a id="sym-1887227"></a>

## google_protobuf_FileDescriptorProto_set_source_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 852 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_set_source_code_info(google_protobuf_FileDescriptorProto * msg,google_protobuf_SourceCodeInfo * value)
```

AST · строки 852–856

```
853 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(36, 112), 67, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
854 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__SourceCodeInfo_msg_init)
855 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887228"></a>

## google_protobuf_FileDescriptorProto_mutable_source_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 857 · function

```
UPB_INLINE struct google_protobuf_SourceCodeInfo * google_protobuf_FileDescriptorProto_mutable_source_code_info(google_protobuf_FileDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 857–864

```
858 Объявляет — struct google_protobuf_SourceCodeInfo* sub = (struct google_protobuf_SourceCodeInfo*)google_protobuf_FileDescriptorProto_source_code_info(msg);
859 Если (sub == NULL)
860   Записывает в sub значение (struct google_protobuf_SourceCodeInfo*)_upb_Message_New(&google__protobuf__SourceCodeInfo_msg_init, arena)
861   Если (sub)
861     Вызывает google_protobuf_FileDescriptorProto_set_source_code_info(msg, sub)
863 Возвращает sub
```

<a id="sym-1887229"></a>

## google_protobuf_FileDescriptorProto_mutable_public_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 865 · function

```
UPB_INLINE int32_t * google_protobuf_FileDescriptorProto_mutable_public_dependency(google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 865–875

```
866 Объявляет — upb_MiniTableField field = {10, UPB_SIZE(40, 120), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
867 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
868 Если (arr)
869   Если (size)
869     Записывает в *size значение arr->UPB_PRIVATE(size)
870   Возвращает (int32_t*)upb_Array_MutableDataPtr(arr)
871 Иначе
872   Если (size)
872     Записывает в *size значение 0
873   Возвращает NULL
```

<a id="sym-1887230"></a>

## google_protobuf_FileDescriptorProto_resize_public_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 876 · function

```
UPB_INLINE int32_t * google_protobuf_FileDescriptorProto_resize_public_dependency(google_protobuf_FileDescriptorProto * msg,size_t size,upb_Arena * arena)
```

AST · строки 876–880

```
877 Объявляет — upb_MiniTableField field = {10, UPB_SIZE(40, 120), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
878 Возвращает (int32_t*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887231"></a>

## google_protobuf_FileDescriptorProto_add_public_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 881 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_add_public_dependency(google_protobuf_FileDescriptorProto * msg,int32_t val,upb_Arena * arena)
```

AST · строки 881–892

```
882 Объявляет — upb_MiniTableField field = {10, UPB_SIZE(40, 120), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
883 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
885 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
887   Возвращает false
889 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
891 Возвращает true
```

<a id="sym-1887232"></a>

## google_protobuf_FileDescriptorProto_mutable_weak_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 893 · function

```
UPB_INLINE int32_t * google_protobuf_FileDescriptorProto_mutable_weak_dependency(google_protobuf_FileDescriptorProto * msg,size_t * size)
```

AST · строки 893–903

```
894 Объявляет — upb_MiniTableField field = {11, UPB_SIZE(44, 128), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
895 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
896 Если (arr)
897   Если (size)
897     Записывает в *size значение arr->UPB_PRIVATE(size)
898   Возвращает (int32_t*)upb_Array_MutableDataPtr(arr)
899 Иначе
900   Если (size)
900     Записывает в *size значение 0
901   Возвращает NULL
```

<a id="sym-1887233"></a>

## google_protobuf_FileDescriptorProto_resize_weak_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 904 · function

```
UPB_INLINE int32_t * google_protobuf_FileDescriptorProto_resize_weak_dependency(google_protobuf_FileDescriptorProto * msg,size_t size,upb_Arena * arena)
```

AST · строки 904–908

```
905 Объявляет — upb_MiniTableField field = {11, UPB_SIZE(44, 128), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
906 Возвращает (int32_t*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887234"></a>

## google_protobuf_FileDescriptorProto_add_weak_dependency

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 909 · function

```
UPB_INLINE bool google_protobuf_FileDescriptorProto_add_weak_dependency(google_protobuf_FileDescriptorProto * msg,int32_t val,upb_Arena * arena)
```

AST · строки 909–920

```
910 Объявляет — upb_MiniTableField field = {11, UPB_SIZE(44, 128), 0, kUpb_NoSub, 5, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
911 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
913 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
915   Возвращает false
917 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
919 Возвращает true
```

<a id="sym-1887235"></a>

## google_protobuf_FileDescriptorProto_set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 921 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_set_syntax(google_protobuf_FileDescriptorProto * msg,upb_StringView value)
```

AST · строки 921–924

```
922 Объявляет — const upb_MiniTableField field = {12, UPB_SIZE(68, 48), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
923 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887236"></a>

## google_protobuf_FileDescriptorProto_set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 925 · function

```
UPB_INLINE void google_protobuf_FileDescriptorProto_set_edition(google_protobuf_FileDescriptorProto * msg,int32_t value)
```

AST · строки 925–928

```
926 Объявляет — const upb_MiniTableField field = {14, UPB_SIZE(48, 12), 69, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
927 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887237"></a>

## google_protobuf_DescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 932 · function

```
UPB_INLINE google_protobuf_DescriptorProto * google_protobuf_DescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 932–934

```
933 Возвращает (google_protobuf_DescriptorProto*)_upb_Message_New(&google__protobuf__DescriptorProto_msg_init, arena)
```

<a id="sym-1887238"></a>

## google_protobuf_DescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 935 · function

```
UPB_INLINE google_protobuf_DescriptorProto * google_protobuf_DescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 935–943

```
936 Объявляет — google_protobuf_DescriptorProto* ret = google_protobuf_DescriptorProto_new(arena);
937 Если (!ret)
937   Возвращает NULL
938 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__DescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
940   Возвращает NULL
942 Возвращает ret
```

<a id="sym-1887239"></a>

## google_protobuf_DescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 944 · function

```
UPB_INLINE google_protobuf_DescriptorProto * google_protobuf_DescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 944–954

```
947 Объявляет — google_protobuf_DescriptorProto* ret = google_protobuf_DescriptorProto_new(arena);
948 Если (!ret)
948   Возвращает NULL
949 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__DescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
951   Возвращает NULL
953 Возвращает ret
```

<a id="sym-1887240"></a>

## google_protobuf_DescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 955 · function

```
UPB_INLINE char * google_protobuf_DescriptorProto_serialize(const google_protobuf_DescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 955–959

```
956 Объявляет — char* ptr;
957 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__DescriptorProto_msg_init, 0, arena, &ptr, len)
958 Возвращает ptr
```

<a id="sym-1887241"></a>

## google_protobuf_DescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 960 · function

```
UPB_INLINE char * google_protobuf_DescriptorProto_serialize_ex(const google_protobuf_DescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 960–965

```
962 Объявляет — char* ptr;
963 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__DescriptorProto_msg_init, options, arena, &ptr, len)
964 Возвращает ptr
```

<a id="sym-1887242"></a>

## google_protobuf_DescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 966 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_name(google_protobuf_DescriptorProto * msg)
```

AST · строки 966–969

```
967 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(48, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
968 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887243"></a>

## google_protobuf_DescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 970 · function

```
UPB_INLINE upb_StringView google_protobuf_DescriptorProto_name(const google_protobuf_DescriptorProto * msg)
```

AST · строки 970–977

```
971 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
972 Объявляет — upb_StringView ret;
973 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(48, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
974 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
976 Возвращает ret
```

<a id="sym-1887244"></a>

## google_protobuf_DescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 978 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_has_name(const google_protobuf_DescriptorProto * msg)
```

AST · строки 978–981

```
979 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(48, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
980 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887245"></a>

## google_protobuf_DescriptorProto_clear_field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 982 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_field(google_protobuf_DescriptorProto * msg)
```

AST · строки 982–985

```
983 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
984 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887246"></a>

## google_protobuf_DescriptorProto_field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 986 · function

```
UPB_INLINE const google_protobuf_FieldDescriptorProto * const * google_protobuf_DescriptorProto_field(const google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 986–997

```
987 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
988 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
989 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
990 Если (arr)
991   Если (size)
991     Записывает в *size значение arr->UPB_PRIVATE(size)
992   Возвращает (const google_protobuf_FieldDescriptorProto* const*)upb_Array_DataPtr(arr)
993 Иначе
994   Если (size)
994     Записывает в *size значение 0
995   Возвращает NULL
```

<a id="sym-1887247"></a>

## _google_protobuf_DescriptorProto_field_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 998 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_field_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 998–1006

```
999 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1000 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1001 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1002 Если (size)
1003   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1005 Возвращает arr
```

<a id="sym-1887248"></a>

## _google_protobuf_DescriptorProto_field_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1007 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_field_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1007–1016

```
1008 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1009 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1010 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1012 Если (size)
1013   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1015 Возвращает arr
```

<a id="sym-1887249"></a>

## google_protobuf_DescriptorProto_clear_nested_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1017 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_nested_type(google_protobuf_DescriptorProto * msg)
```

AST · строки 1017–1020

```
1018 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1019 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887250"></a>

## google_protobuf_DescriptorProto_nested_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1021 · function

```
UPB_INLINE const google_protobuf_DescriptorProto * const * google_protobuf_DescriptorProto_nested_type(const google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1021–1032

```
1022 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1023 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
1024 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1025 Если (arr)
1026   Если (size)
1026     Записывает в *size значение arr->UPB_PRIVATE(size)
1027   Возвращает (const google_protobuf_DescriptorProto* const*)upb_Array_DataPtr(arr)
1028 Иначе
1029   Если (size)
1029     Записывает в *size значение 0
1030   Возвращает NULL
```

<a id="sym-1887251"></a>

## _google_protobuf_DescriptorProto_nested_type_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1033 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_nested_type_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1033–1041

```
1034 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1035 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
1036 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1037 Если (size)
1038   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1040 Возвращает arr
```

<a id="sym-1887252"></a>

## _google_protobuf_DescriptorProto_nested_type_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1042 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_nested_type_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1042–1051

```
1043 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1044 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
1045 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1047 Если (size)
1048   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1050 Возвращает arr
```

<a id="sym-1887253"></a>

## google_protobuf_DescriptorProto_clear_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1052 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_enum_type(google_protobuf_DescriptorProto * msg)
```

AST · строки 1052–1055

```
1053 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1054 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887254"></a>

## google_protobuf_DescriptorProto_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1056 · function

```
UPB_INLINE const google_protobuf_EnumDescriptorProto * const * google_protobuf_DescriptorProto_enum_type(const google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1056–1067

```
1057 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1058 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
1059 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1060 Если (arr)
1061   Если (size)
1061     Записывает в *size значение arr->UPB_PRIVATE(size)
1062   Возвращает (const google_protobuf_EnumDescriptorProto* const*)upb_Array_DataPtr(arr)
1063 Иначе
1064   Если (size)
1064     Записывает в *size значение 0
1065   Возвращает NULL
```

<a id="sym-1887255"></a>

## _google_protobuf_DescriptorProto_enum_type_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1068 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_enum_type_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1068–1076

```
1069 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1070 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
1071 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1072 Если (size)
1073   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1075 Возвращает arr
```

<a id="sym-1887256"></a>

## _google_protobuf_DescriptorProto_enum_type_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1077 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_enum_type_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1077–1086

```
1078 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1079 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
1080 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1082 Если (size)
1083   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1085 Возвращает arr
```

<a id="sym-1887257"></a>

## google_protobuf_DescriptorProto_clear_extension_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1087 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_extension_range(google_protobuf_DescriptorProto * msg)
```

AST · строки 1087–1090

```
1088 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1089 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887258"></a>

## google_protobuf_DescriptorProto_extension_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1091 · function

```
UPB_INLINE const google_protobuf_DescriptorProto_ExtensionRange * const * google_protobuf_DescriptorProto_extension_range(const google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1091–1102

```
1092 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1093 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ExtensionRange_msg_init)
1094 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1095 Если (arr)
1096   Если (size)
1096     Записывает в *size значение arr->UPB_PRIVATE(size)
1097   Возвращает (const google_protobuf_DescriptorProto_ExtensionRange* const*)upb_Array_DataPtr(arr)
1098 Иначе
1099   Если (size)
1099     Записывает в *size значение 0
1100   Возвращает NULL
```

<a id="sym-1887259"></a>

## _google_protobuf_DescriptorProto_extension_range_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1103 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_extension_range_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1103–1111

```
1104 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1105 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ExtensionRange_msg_init)
1106 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1107 Если (size)
1108   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1110 Возвращает arr
```

<a id="sym-1887260"></a>

## _google_protobuf_DescriptorProto_extension_range_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1112 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_extension_range_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1112–1121

```
1113 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1114 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ExtensionRange_msg_init)
1115 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1117 Если (size)
1118   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1120 Возвращает arr
```

<a id="sym-1887261"></a>

## google_protobuf_DescriptorProto_clear_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1122 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_extension(google_protobuf_DescriptorProto * msg)
```

AST · строки 1122–1125

```
1123 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(28, 64), 0, 4, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1124 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887262"></a>

## google_protobuf_DescriptorProto_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1126 · function

```
UPB_INLINE const google_protobuf_FieldDescriptorProto * const * google_protobuf_DescriptorProto_extension(const google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1126–1137

```
1127 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(28, 64), 0, 4, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1128 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1129 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1130 Если (arr)
1131   Если (size)
1131     Записывает в *size значение arr->UPB_PRIVATE(size)
1132   Возвращает (const google_protobuf_FieldDescriptorProto* const*)upb_Array_DataPtr(arr)
1133 Иначе
1134   Если (size)
1134     Записывает в *size значение 0
1135   Возвращает NULL
```

<a id="sym-1887263"></a>

## _google_protobuf_DescriptorProto_extension_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1138 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_extension_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1138–1146

```
1139 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(28, 64), 0, 4, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1140 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1141 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1142 Если (size)
1143   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1145 Возвращает arr
```

<a id="sym-1887264"></a>

## _google_protobuf_DescriptorProto_extension_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1147 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_extension_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1147–1156

```
1148 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(28, 64), 0, 4, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1149 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1150 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1152 Если (size)
1153   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1155 Возвращает arr
```

<a id="sym-1887265"></a>

## google_protobuf_DescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1157 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_options(google_protobuf_DescriptorProto * msg)
```

AST · строки 1157–1160

```
1158 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(32, 72), 65, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1159 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887266"></a>

## google_protobuf_DescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1161 · function

```
UPB_INLINE const google_protobuf_MessageOptions * google_protobuf_DescriptorProto_options(const google_protobuf_DescriptorProto * msg)
```

Границы Ctags · строки 1161–1169

```
1162 Объявляет — const google_protobuf_MessageOptions* default_val = NULL;
1163 Объявляет — const google_protobuf_MessageOptions* ret;
1164 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(32, 72), 65, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1165 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MessageOptions_msg_init)
1166 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1168 Возвращает ret
```

<a id="sym-1887267"></a>

## google_protobuf_DescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1170 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_has_options(const google_protobuf_DescriptorProto * msg)
```

AST · строки 1170–1173

```
1171 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(32, 72), 65, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1172 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887268"></a>

## google_protobuf_DescriptorProto_clear_oneof_decl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1174 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_oneof_decl(google_protobuf_DescriptorProto * msg)
```

AST · строки 1174–1177

```
1175 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(36, 80), 0, 6, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1176 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887269"></a>

## google_protobuf_DescriptorProto_oneof_decl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1178 · function

```
UPB_INLINE const google_protobuf_OneofDescriptorProto * const * google_protobuf_DescriptorProto_oneof_decl(const google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1178–1189

```
1179 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(36, 80), 0, 6, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1180 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__OneofDescriptorProto_msg_init)
1181 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1182 Если (arr)
1183   Если (size)
1183     Записывает в *size значение arr->UPB_PRIVATE(size)
1184   Возвращает (const google_protobuf_OneofDescriptorProto* const*)upb_Array_DataPtr(arr)
1185 Иначе
1186   Если (size)
1186     Записывает в *size значение 0
1187   Возвращает NULL
```

<a id="sym-1887270"></a>

## _google_protobuf_DescriptorProto_oneof_decl_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1190 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_oneof_decl_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1190–1198

```
1191 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(36, 80), 0, 6, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1192 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__OneofDescriptorProto_msg_init)
1193 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1194 Если (size)
1195   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1197 Возвращает arr
```

<a id="sym-1887271"></a>

## _google_protobuf_DescriptorProto_oneof_decl_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1199 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_oneof_decl_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1199–1208

```
1200 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(36, 80), 0, 6, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1201 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__OneofDescriptorProto_msg_init)
1202 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1204 Если (size)
1205   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1207 Возвращает arr
```

<a id="sym-1887272"></a>

## google_protobuf_DescriptorProto_clear_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1209 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_reserved_range(google_protobuf_DescriptorProto * msg)
```

AST · строки 1209–1212

```
1210 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(40, 88), 0, 7, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1211 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887273"></a>

## google_protobuf_DescriptorProto_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1213 · function

```
UPB_INLINE const google_protobuf_DescriptorProto_ReservedRange * const * google_protobuf_DescriptorProto_reserved_range(const google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1213–1224

```
1214 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(40, 88), 0, 7, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1215 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ReservedRange_msg_init)
1216 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1217 Если (arr)
1218   Если (size)
1218     Записывает в *size значение arr->UPB_PRIVATE(size)
1219   Возвращает (const google_protobuf_DescriptorProto_ReservedRange* const*)upb_Array_DataPtr(arr)
1220 Иначе
1221   Если (size)
1221     Записывает в *size значение 0
1222   Возвращает NULL
```

<a id="sym-1887274"></a>

## _google_protobuf_DescriptorProto_reserved_range_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1225 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_reserved_range_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1225–1233

```
1226 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(40, 88), 0, 7, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1227 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ReservedRange_msg_init)
1228 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1229 Если (size)
1230   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1232 Возвращает arr
```

<a id="sym-1887275"></a>

## _google_protobuf_DescriptorProto_reserved_range_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1234 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_reserved_range_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1234–1243

```
1235 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(40, 88), 0, 7, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1236 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ReservedRange_msg_init)
1237 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1239 Если (size)
1240   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1242 Возвращает arr
```

<a id="sym-1887276"></a>

## google_protobuf_DescriptorProto_clear_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1244 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_clear_reserved_name(google_protobuf_DescriptorProto * msg)
```

AST · строки 1244–1247

```
1245 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(44, 96), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1246 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887277"></a>

## google_protobuf_DescriptorProto_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1248 · function

```
UPB_INLINE upb_StringView const * google_protobuf_DescriptorProto_reserved_name(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1248–1258

```
1249 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(44, 96), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1250 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1251 Если (arr)
1252   Если (size)
1252     Записывает в *size значение arr->UPB_PRIVATE(size)
1253   Возвращает (upb_StringView const*)upb_Array_DataPtr(arr)
1254 Иначе
1255   Если (size)
1255     Записывает в *size значение 0
1256   Возвращает NULL
```

<a id="sym-1887278"></a>

## _google_protobuf_DescriptorProto_reserved_name_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1259 · function

```
UPB_INLINE const upb_Array * _google_protobuf_DescriptorProto_reserved_name_upb_array(const google_protobuf_DescriptorProto * msg,size_t * size)
```

AST · строки 1259–1266

```
1260 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(44, 96), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1261 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1262 Если (size)
1263   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1265 Возвращает arr
```

<a id="sym-1887279"></a>

## _google_protobuf_DescriptorProto_reserved_name_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1267 · function

```
UPB_INLINE upb_Array * _google_protobuf_DescriptorProto_reserved_name_mutable_upb_array(google_protobuf_DescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1267–1275

```
1268 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(44, 96), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1269 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1271 Если (size)
1272   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1274 Возвращает arr
```

<a id="sym-1887280"></a>

## google_protobuf_DescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1277 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_set_name(google_protobuf_DescriptorProto * msg,upb_StringView value)
```

AST · строки 1277–1280

```
1278 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(48, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
1279 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887281"></a>

## google_protobuf_DescriptorProto_mutable_field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1281 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto ** google_protobuf_DescriptorProto_mutable_field(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1281–1292

```
1282 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1283 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1284 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1285 Если (arr)
1286   Если (size)
1286     Записывает в *size значение arr->UPB_PRIVATE(size)
1287   Возвращает (google_protobuf_FieldDescriptorProto**)upb_Array_MutableDataPtr(arr)
1288 Иначе
1289   Если (size)
1289     Записывает в *size значение 0
1290   Возвращает NULL
```

<a id="sym-1887282"></a>

## google_protobuf_DescriptorProto_resize_field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1293 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto ** google_protobuf_DescriptorProto_resize_field(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1293–1297

```
1294 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1295 Возвращает (google_protobuf_FieldDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887283"></a>

## google_protobuf_DescriptorProto_add_field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1298 · function

```
UPB_INLINE struct google_protobuf_FieldDescriptorProto * google_protobuf_DescriptorProto_add_field(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1298–1312

```
1299 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1300 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1301 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1303 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1305   Возвращает NULL
1307 Объявляет — struct google_protobuf_FieldDescriptorProto* sub = (struct google_protobuf_FieldDescriptorProto*)_upb_Message_New(&google__protobuf__FieldDescriptorProto_msg_init, arena);
1308 Если (!arr || !sub)
1308   Возвращает NULL
1309 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1311 Возвращает sub
```

<a id="sym-1887284"></a>

## google_protobuf_DescriptorProto_mutable_nested_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1313 · function

```
UPB_INLINE google_protobuf_DescriptorProto ** google_protobuf_DescriptorProto_mutable_nested_type(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1313–1324

```
1314 Объявляет — upb_MiniTableField field = {3, UPB_SIZE(16, 40), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1315 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
1316 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1317 Если (arr)
1318   Если (size)
1318     Записывает в *size значение arr->UPB_PRIVATE(size)
1319   Возвращает (google_protobuf_DescriptorProto**)upb_Array_MutableDataPtr(arr)
1320 Иначе
1321   Если (size)
1321     Записывает в *size значение 0
1322   Возвращает NULL
```

<a id="sym-1887285"></a>

## google_protobuf_DescriptorProto_resize_nested_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1325 · function

```
UPB_INLINE google_protobuf_DescriptorProto ** google_protobuf_DescriptorProto_resize_nested_type(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1325–1329

```
1326 Объявляет — upb_MiniTableField field = {3, UPB_SIZE(16, 40), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1327 Возвращает (google_protobuf_DescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887286"></a>

## google_protobuf_DescriptorProto_add_nested_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1330 · function

```
UPB_INLINE struct google_protobuf_DescriptorProto * google_protobuf_DescriptorProto_add_nested_type(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1330–1344

```
1331 Объявляет — upb_MiniTableField field = {3, UPB_SIZE(16, 40), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1332 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto_msg_init)
1333 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1335 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1337   Возвращает NULL
1339 Объявляет — struct google_protobuf_DescriptorProto* sub = (struct google_protobuf_DescriptorProto*)_upb_Message_New(&google__protobuf__DescriptorProto_msg_init, arena);
1340 Если (!arr || !sub)
1340   Возвращает NULL
1341 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1343 Возвращает sub
```

<a id="sym-1887287"></a>

## google_protobuf_DescriptorProto_mutable_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1345 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto ** google_protobuf_DescriptorProto_mutable_enum_type(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1345–1356

```
1346 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1347 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
1348 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1349 Если (arr)
1350   Если (size)
1350     Записывает в *size значение arr->UPB_PRIVATE(size)
1351   Возвращает (google_protobuf_EnumDescriptorProto**)upb_Array_MutableDataPtr(arr)
1352 Иначе
1353   Если (size)
1353     Записывает в *size значение 0
1354   Возвращает NULL
```

<a id="sym-1887288"></a>

## google_protobuf_DescriptorProto_resize_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1357 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto ** google_protobuf_DescriptorProto_resize_enum_type(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1357–1361

```
1358 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1359 Возвращает (google_protobuf_EnumDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887289"></a>

## google_protobuf_DescriptorProto_add_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1362 · function

```
UPB_INLINE struct google_protobuf_EnumDescriptorProto * google_protobuf_DescriptorProto_add_enum_type(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1362–1376

```
1363 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1364 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto_msg_init)
1365 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1367 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1369   Возвращает NULL
1371 Объявляет — struct google_protobuf_EnumDescriptorProto* sub = (struct google_protobuf_EnumDescriptorProto*)_upb_Message_New(&google__protobuf__EnumDescriptorProto_msg_init, arena);
1372 Если (!arr || !sub)
1372   Возвращает NULL
1373 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1375 Возвращает sub
```

<a id="sym-1887290"></a>

## google_protobuf_DescriptorProto_mutable_extension_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1377 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ExtensionRange ** google_protobuf_DescriptorProto_mutable_extension_range(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1377–1388

```
1378 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1379 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ExtensionRange_msg_init)
1380 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1381 Если (arr)
1382   Если (size)
1382     Записывает в *size значение arr->UPB_PRIVATE(size)
1383   Возвращает (google_protobuf_DescriptorProto_ExtensionRange**)upb_Array_MutableDataPtr(arr)
1384 Иначе
1385   Если (size)
1385     Записывает в *size значение 0
1386   Возвращает NULL
```

<a id="sym-1887291"></a>

## google_protobuf_DescriptorProto_resize_extension_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1389 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ExtensionRange ** google_protobuf_DescriptorProto_resize_extension_range(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1389–1393

```
1390 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1391 Возвращает (google_protobuf_DescriptorProto_ExtensionRange**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887292"></a>

## google_protobuf_DescriptorProto_add_extension_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1394 · function

```
UPB_INLINE struct google_protobuf_DescriptorProto_ExtensionRange * google_protobuf_DescriptorProto_add_extension_range(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1394–1408

```
1395 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1396 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ExtensionRange_msg_init)
1397 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1399 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1401   Возвращает NULL
1403 Объявляет — struct google_protobuf_DescriptorProto_ExtensionRange* sub = (struct google_protobuf_DescriptorProto_ExtensionRange*)_upb_Message_New(&google__protobuf__DescriptorProto__ExtensionRange_msg_init, arena);
1404 Если (!arr || !sub)
1404   Возвращает NULL
1405 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1407 Возвращает sub
```

<a id="sym-1887293"></a>

## google_protobuf_DescriptorProto_mutable_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1409 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto ** google_protobuf_DescriptorProto_mutable_extension(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1409–1420

```
1410 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(28, 64), 0, 4, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1411 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1412 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1413 Если (arr)
1414   Если (size)
1414     Записывает в *size значение arr->UPB_PRIVATE(size)
1415   Возвращает (google_protobuf_FieldDescriptorProto**)upb_Array_MutableDataPtr(arr)
1416 Иначе
1417   Если (size)
1417     Записывает в *size значение 0
1418   Возвращает NULL
```

<a id="sym-1887294"></a>

## google_protobuf_DescriptorProto_resize_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1421 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto ** google_protobuf_DescriptorProto_resize_extension(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1421–1425

```
1422 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(28, 64), 0, 4, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1423 Возвращает (google_protobuf_FieldDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887295"></a>

## google_protobuf_DescriptorProto_add_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1426 · function

```
UPB_INLINE struct google_protobuf_FieldDescriptorProto * google_protobuf_DescriptorProto_add_extension(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1426–1440

```
1427 Объявляет — upb_MiniTableField field = {6, UPB_SIZE(28, 64), 0, 4, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1428 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldDescriptorProto_msg_init)
1429 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1431 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1433   Возвращает NULL
1435 Объявляет — struct google_protobuf_FieldDescriptorProto* sub = (struct google_protobuf_FieldDescriptorProto*)_upb_Message_New(&google__protobuf__FieldDescriptorProto_msg_init, arena);
1436 Если (!arr || !sub)
1436   Возвращает NULL
1437 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1439 Возвращает sub
```

<a id="sym-1887296"></a>

## google_protobuf_DescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1441 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_set_options(google_protobuf_DescriptorProto * msg,google_protobuf_MessageOptions * value)
```

AST · строки 1441–1445

```
1442 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(32, 72), 65, 5, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1443 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MessageOptions_msg_init)
1444 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887297"></a>

## google_protobuf_DescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1446 · function

```
UPB_INLINE struct google_protobuf_MessageOptions * google_protobuf_DescriptorProto_mutable_options(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1446–1453

```
1447 Объявляет — struct google_protobuf_MessageOptions* sub = (struct google_protobuf_MessageOptions*)google_protobuf_DescriptorProto_options(msg);
1448 Если (sub == NULL)
1449   Записывает в sub значение (struct google_protobuf_MessageOptions*)_upb_Message_New(&google__protobuf__MessageOptions_msg_init, arena)
1450   Если (sub)
1450     Вызывает google_protobuf_DescriptorProto_set_options(msg, sub)
1452 Возвращает sub
```

<a id="sym-1887298"></a>

## google_protobuf_DescriptorProto_mutable_oneof_decl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1454 · function

```
UPB_INLINE google_protobuf_OneofDescriptorProto ** google_protobuf_DescriptorProto_mutable_oneof_decl(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1454–1465

```
1455 Объявляет — upb_MiniTableField field = {8, UPB_SIZE(36, 80), 0, 6, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1456 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__OneofDescriptorProto_msg_init)
1457 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1458 Если (arr)
1459   Если (size)
1459     Записывает в *size значение arr->UPB_PRIVATE(size)
1460   Возвращает (google_protobuf_OneofDescriptorProto**)upb_Array_MutableDataPtr(arr)
1461 Иначе
1462   Если (size)
1462     Записывает в *size значение 0
1463   Возвращает NULL
```

<a id="sym-1887299"></a>

## google_protobuf_DescriptorProto_resize_oneof_decl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1466 · function

```
UPB_INLINE google_protobuf_OneofDescriptorProto ** google_protobuf_DescriptorProto_resize_oneof_decl(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1466–1470

```
1467 Объявляет — upb_MiniTableField field = {8, UPB_SIZE(36, 80), 0, 6, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1468 Возвращает (google_protobuf_OneofDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887300"></a>

## google_protobuf_DescriptorProto_add_oneof_decl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1471 · function

```
UPB_INLINE struct google_protobuf_OneofDescriptorProto * google_protobuf_DescriptorProto_add_oneof_decl(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1471–1485

```
1472 Объявляет — upb_MiniTableField field = {8, UPB_SIZE(36, 80), 0, 6, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1473 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__OneofDescriptorProto_msg_init)
1474 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1476 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1478   Возвращает NULL
1480 Объявляет — struct google_protobuf_OneofDescriptorProto* sub = (struct google_protobuf_OneofDescriptorProto*)_upb_Message_New(&google__protobuf__OneofDescriptorProto_msg_init, arena);
1481 Если (!arr || !sub)
1481   Возвращает NULL
1482 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1484 Возвращает sub
```

<a id="sym-1887301"></a>

## google_protobuf_DescriptorProto_mutable_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1486 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ReservedRange ** google_protobuf_DescriptorProto_mutable_reserved_range(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1486–1497

```
1487 Объявляет — upb_MiniTableField field = {9, UPB_SIZE(40, 88), 0, 7, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1488 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ReservedRange_msg_init)
1489 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1490 Если (arr)
1491   Если (size)
1491     Записывает в *size значение arr->UPB_PRIVATE(size)
1492   Возвращает (google_protobuf_DescriptorProto_ReservedRange**)upb_Array_MutableDataPtr(arr)
1493 Иначе
1494   Если (size)
1494     Записывает в *size значение 0
1495   Возвращает NULL
```

<a id="sym-1887302"></a>

## google_protobuf_DescriptorProto_resize_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1498 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ReservedRange ** google_protobuf_DescriptorProto_resize_reserved_range(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1498–1502

```
1499 Объявляет — upb_MiniTableField field = {9, UPB_SIZE(40, 88), 0, 7, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1500 Возвращает (google_protobuf_DescriptorProto_ReservedRange**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887303"></a>

## google_protobuf_DescriptorProto_add_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1503 · function

```
UPB_INLINE struct google_protobuf_DescriptorProto_ReservedRange * google_protobuf_DescriptorProto_add_reserved_range(google_protobuf_DescriptorProto * msg,upb_Arena * arena)
```

AST · строки 1503–1517

```
1504 Объявляет — upb_MiniTableField field = {9, UPB_SIZE(40, 88), 0, 7, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1505 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__DescriptorProto__ReservedRange_msg_init)
1506 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1508 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1510   Возвращает NULL
1512 Объявляет — struct google_protobuf_DescriptorProto_ReservedRange* sub = (struct google_protobuf_DescriptorProto_ReservedRange*)_upb_Message_New(&google__protobuf__DescriptorProto__ReservedRange_msg_init, arena);
1513 Если (!arr || !sub)
1513   Возвращает NULL
1514 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1516 Возвращает sub
```

<a id="sym-1887304"></a>

## google_protobuf_DescriptorProto_mutable_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1518 · function

```
UPB_INLINE upb_StringView * google_protobuf_DescriptorProto_mutable_reserved_name(google_protobuf_DescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 1518–1528

```
1519 Объявляет — upb_MiniTableField field = {10, UPB_SIZE(44, 96), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1520 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1521 Если (arr)
1522   Если (size)
1522     Записывает в *size значение arr->UPB_PRIVATE(size)
1523   Возвращает (upb_StringView*)upb_Array_MutableDataPtr(arr)
1524 Иначе
1525   Если (size)
1525     Записывает в *size значение 0
1526   Возвращает NULL
```

<a id="sym-1887305"></a>

## google_protobuf_DescriptorProto_resize_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1529 · function

```
UPB_INLINE upb_StringView * google_protobuf_DescriptorProto_resize_reserved_name(google_protobuf_DescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1529–1533

```
1530 Объявляет — upb_MiniTableField field = {10, UPB_SIZE(44, 96), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1531 Возвращает (upb_StringView*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887306"></a>

## google_protobuf_DescriptorProto_add_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1534 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_add_reserved_name(google_protobuf_DescriptorProto * msg,upb_StringView val,upb_Arena * arena)
```

AST · строки 1534–1545

```
1535 Объявляет — upb_MiniTableField field = {10, UPB_SIZE(44, 96), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1536 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1538 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1540   Возвращает false
1542 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
1544 Возвращает true
```

<a id="sym-1887307"></a>

## google_protobuf_DescriptorProto_ExtensionRange_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1549 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ExtensionRange * google_protobuf_DescriptorProto_ExtensionRange_new(upb_Arena * arena)
```

Границы Ctags · строки 1549–1551

```
1550 Возвращает (google_protobuf_DescriptorProto_ExtensionRange*)_upb_Message_New(&google__protobuf__DescriptorProto__ExtensionRange_msg_init, arena)
```

<a id="sym-1887308"></a>

## google_protobuf_DescriptorProto_ExtensionRange_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1552 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ExtensionRange * google_protobuf_DescriptorProto_ExtensionRange_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1552–1560

```
1553 Объявляет — google_protobuf_DescriptorProto_ExtensionRange* ret = google_protobuf_DescriptorProto_ExtensionRange_new(arena);
1554 Если (!ret)
1554   Возвращает NULL
1555 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__DescriptorProto__ExtensionRange_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
1557   Возвращает NULL
1559 Возвращает ret
```

<a id="sym-1887309"></a>

## google_protobuf_DescriptorProto_ExtensionRange_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1561 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ExtensionRange * google_protobuf_DescriptorProto_ExtensionRange_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 1561–1571

```
1564 Объявляет — google_protobuf_DescriptorProto_ExtensionRange* ret = google_protobuf_DescriptorProto_ExtensionRange_new(arena);
1565 Если (!ret)
1565   Возвращает NULL
1566 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__DescriptorProto__ExtensionRange_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
1568   Возвращает NULL
1570 Возвращает ret
```

<a id="sym-1887310"></a>

## google_protobuf_DescriptorProto_ExtensionRange_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1572 · function

```
UPB_INLINE char * google_protobuf_DescriptorProto_ExtensionRange_serialize(const google_protobuf_DescriptorProto_ExtensionRange * msg,upb_Arena * arena,size_t * len)
```

AST · строки 1572–1576

```
1573 Объявляет — char* ptr;
1574 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__DescriptorProto__ExtensionRange_msg_init, 0, arena, &ptr, len)
1575 Возвращает ptr
```

<a id="sym-1887311"></a>

## google_protobuf_DescriptorProto_ExtensionRange_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1577 · function

```
UPB_INLINE char * google_protobuf_DescriptorProto_ExtensionRange_serialize_ex(const google_protobuf_DescriptorProto_ExtensionRange * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 1577–1582

```
1579 Объявляет — char* ptr;
1580 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__DescriptorProto__ExtensionRange_msg_init, options, arena, &ptr, len)
1581 Возвращает ptr
```

<a id="sym-1887312"></a>

## google_protobuf_DescriptorProto_ExtensionRange_clear_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1583 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ExtensionRange_clear_start(google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1583–1586

```
1584 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1585 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887313"></a>

## google_protobuf_DescriptorProto_ExtensionRange_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1587 · function

```
UPB_INLINE int32_t google_protobuf_DescriptorProto_ExtensionRange_start(const google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1587–1594

```
1588 Объявляет — int32_t default_val = (int32_t)0;
1589 Объявляет — int32_t ret;
1590 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1591 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1593 Возвращает ret
```

<a id="sym-1887314"></a>

## google_protobuf_DescriptorProto_ExtensionRange_has_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1595 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_ExtensionRange_has_start(const google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1595–1598

```
1596 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1597 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887315"></a>

## google_protobuf_DescriptorProto_ExtensionRange_clear_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1599 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ExtensionRange_clear_end(google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1599–1602

```
1600 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1601 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887316"></a>

## google_protobuf_DescriptorProto_ExtensionRange_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1603 · function

```
UPB_INLINE int32_t google_protobuf_DescriptorProto_ExtensionRange_end(const google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1603–1610

```
1604 Объявляет — int32_t default_val = (int32_t)0;
1605 Объявляет — int32_t ret;
1606 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1607 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1609 Возвращает ret
```

<a id="sym-1887317"></a>

## google_protobuf_DescriptorProto_ExtensionRange_has_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1611 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_ExtensionRange_has_end(const google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1611–1614

```
1612 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1613 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887318"></a>

## google_protobuf_DescriptorProto_ExtensionRange_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1615 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ExtensionRange_clear_options(google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1615–1618

```
1616 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(20, 24), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1617 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887319"></a>

## google_protobuf_DescriptorProto_ExtensionRange_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1619 · function

```
UPB_INLINE const google_protobuf_ExtensionRangeOptions * google_protobuf_DescriptorProto_ExtensionRange_options(const google_protobuf_DescriptorProto_ExtensionRange * msg)
```

Границы Ctags · строки 1619–1627

```
1620 Объявляет — const google_protobuf_ExtensionRangeOptions* default_val = NULL;
1621 Объявляет — const google_protobuf_ExtensionRangeOptions* ret;
1622 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(20, 24), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1623 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ExtensionRangeOptions_msg_init)
1624 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1626 Возвращает ret
```

<a id="sym-1887320"></a>

## google_protobuf_DescriptorProto_ExtensionRange_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1628 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_ExtensionRange_has_options(const google_protobuf_DescriptorProto_ExtensionRange * msg)
```

AST · строки 1628–1631

```
1629 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(20, 24), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1630 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887321"></a>

## google_protobuf_DescriptorProto_ExtensionRange_set_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1633 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ExtensionRange_set_start(google_protobuf_DescriptorProto_ExtensionRange * msg,int32_t value)
```

AST · строки 1633–1636

```
1634 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1635 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887322"></a>

## google_protobuf_DescriptorProto_ExtensionRange_set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1637 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ExtensionRange_set_end(google_protobuf_DescriptorProto_ExtensionRange * msg,int32_t value)
```

AST · строки 1637–1640

```
1638 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1639 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887323"></a>

## google_protobuf_DescriptorProto_ExtensionRange_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1641 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ExtensionRange_set_options(google_protobuf_DescriptorProto_ExtensionRange * msg,google_protobuf_ExtensionRangeOptions * value)
```

AST · строки 1641–1645

```
1642 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(20, 24), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1643 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ExtensionRangeOptions_msg_init)
1644 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887324"></a>

## google_protobuf_DescriptorProto_ExtensionRange_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1646 · function

```
UPB_INLINE struct google_protobuf_ExtensionRangeOptions * google_protobuf_DescriptorProto_ExtensionRange_mutable_options(google_protobuf_DescriptorProto_ExtensionRange * msg,upb_Arena * arena)
```

AST · строки 1646–1653

```
1647 Объявляет — struct google_protobuf_ExtensionRangeOptions* sub = (struct google_protobuf_ExtensionRangeOptions*)google_protobuf_DescriptorProto_ExtensionRange_options(msg);
1648 Если (sub == NULL)
1649   Записывает в sub значение (struct google_protobuf_ExtensionRangeOptions*)_upb_Message_New(&google__protobuf__ExtensionRangeOptions_msg_init, arena)
1650   Если (sub)
1650     Вызывает google_protobuf_DescriptorProto_ExtensionRange_set_options(msg, sub)
1652 Возвращает sub
```

<a id="sym-1887325"></a>

## google_protobuf_DescriptorProto_ReservedRange_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1657 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ReservedRange * google_protobuf_DescriptorProto_ReservedRange_new(upb_Arena * arena)
```

Границы Ctags · строки 1657–1659

```
1658 Возвращает (google_protobuf_DescriptorProto_ReservedRange*)_upb_Message_New(&google__protobuf__DescriptorProto__ReservedRange_msg_init, arena)
```

<a id="sym-1887326"></a>

## google_protobuf_DescriptorProto_ReservedRange_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1660 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ReservedRange * google_protobuf_DescriptorProto_ReservedRange_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1660–1668

```
1661 Объявляет — google_protobuf_DescriptorProto_ReservedRange* ret = google_protobuf_DescriptorProto_ReservedRange_new(arena);
1662 Если (!ret)
1662   Возвращает NULL
1663 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__DescriptorProto__ReservedRange_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
1665   Возвращает NULL
1667 Возвращает ret
```

<a id="sym-1887327"></a>

## google_protobuf_DescriptorProto_ReservedRange_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1669 · function

```
UPB_INLINE google_protobuf_DescriptorProto_ReservedRange * google_protobuf_DescriptorProto_ReservedRange_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 1669–1679

```
1672 Объявляет — google_protobuf_DescriptorProto_ReservedRange* ret = google_protobuf_DescriptorProto_ReservedRange_new(arena);
1673 Если (!ret)
1673   Возвращает NULL
1674 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__DescriptorProto__ReservedRange_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
1676   Возвращает NULL
1678 Возвращает ret
```

<a id="sym-1887328"></a>

## google_protobuf_DescriptorProto_ReservedRange_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1680 · function

```
UPB_INLINE char * google_protobuf_DescriptorProto_ReservedRange_serialize(const google_protobuf_DescriptorProto_ReservedRange * msg,upb_Arena * arena,size_t * len)
```

AST · строки 1680–1684

```
1681 Объявляет — char* ptr;
1682 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__DescriptorProto__ReservedRange_msg_init, 0, arena, &ptr, len)
1683 Возвращает ptr
```

<a id="sym-1887329"></a>

## google_protobuf_DescriptorProto_ReservedRange_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1685 · function

```
UPB_INLINE char * google_protobuf_DescriptorProto_ReservedRange_serialize_ex(const google_protobuf_DescriptorProto_ReservedRange * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 1685–1690

```
1687 Объявляет — char* ptr;
1688 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__DescriptorProto__ReservedRange_msg_init, options, arena, &ptr, len)
1689 Возвращает ptr
```

<a id="sym-1887330"></a>

## google_protobuf_DescriptorProto_ReservedRange_clear_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1691 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ReservedRange_clear_start(google_protobuf_DescriptorProto_ReservedRange * msg)
```

AST · строки 1691–1694

```
1692 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1693 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887331"></a>

## google_protobuf_DescriptorProto_ReservedRange_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1695 · function

```
UPB_INLINE int32_t google_protobuf_DescriptorProto_ReservedRange_start(const google_protobuf_DescriptorProto_ReservedRange * msg)
```

AST · строки 1695–1702

```
1696 Объявляет — int32_t default_val = (int32_t)0;
1697 Объявляет — int32_t ret;
1698 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1699 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1701 Возвращает ret
```

<a id="sym-1887332"></a>

## google_protobuf_DescriptorProto_ReservedRange_has_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1703 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_ReservedRange_has_start(const google_protobuf_DescriptorProto_ReservedRange * msg)
```

AST · строки 1703–1706

```
1704 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1705 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887333"></a>

## google_protobuf_DescriptorProto_ReservedRange_clear_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1707 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ReservedRange_clear_end(google_protobuf_DescriptorProto_ReservedRange * msg)
```

AST · строки 1707–1710

```
1708 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1709 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887334"></a>

## google_protobuf_DescriptorProto_ReservedRange_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1711 · function

```
UPB_INLINE int32_t google_protobuf_DescriptorProto_ReservedRange_end(const google_protobuf_DescriptorProto_ReservedRange * msg)
```

AST · строки 1711–1718

```
1712 Объявляет — int32_t default_val = (int32_t)0;
1713 Объявляет — int32_t ret;
1714 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1715 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1717 Возвращает ret
```

<a id="sym-1887335"></a>

## google_protobuf_DescriptorProto_ReservedRange_has_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1719 · function

```
UPB_INLINE bool google_protobuf_DescriptorProto_ReservedRange_has_end(const google_protobuf_DescriptorProto_ReservedRange * msg)
```

AST · строки 1719–1722

```
1720 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1721 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887336"></a>

## google_protobuf_DescriptorProto_ReservedRange_set_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1724 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ReservedRange_set_start(google_protobuf_DescriptorProto_ReservedRange * msg,int32_t value)
```

AST · строки 1724–1727

```
1725 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1726 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887337"></a>

## google_protobuf_DescriptorProto_ReservedRange_set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1728 · function

```
UPB_INLINE void google_protobuf_DescriptorProto_ReservedRange_set_end(google_protobuf_DescriptorProto_ReservedRange * msg,int32_t value)
```

AST · строки 1728–1731

```
1729 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1730 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887338"></a>

## google_protobuf_ExtensionRangeOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1735 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions * google_protobuf_ExtensionRangeOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 1735–1737

```
1736 Возвращает (google_protobuf_ExtensionRangeOptions*)_upb_Message_New(&google__protobuf__ExtensionRangeOptions_msg_init, arena)
```

<a id="sym-1887339"></a>

## google_protobuf_ExtensionRangeOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1738 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions * google_protobuf_ExtensionRangeOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1738–1746

```
1739 Объявляет — google_protobuf_ExtensionRangeOptions* ret = google_protobuf_ExtensionRangeOptions_new(arena);
1740 Если (!ret)
1740   Возвращает NULL
1741 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ExtensionRangeOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
1743   Возвращает NULL
1745 Возвращает ret
```

<a id="sym-1887340"></a>

## google_protobuf_ExtensionRangeOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1747 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions * google_protobuf_ExtensionRangeOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 1747–1757

```
1750 Объявляет — google_protobuf_ExtensionRangeOptions* ret = google_protobuf_ExtensionRangeOptions_new(arena);
1751 Если (!ret)
1751   Возвращает NULL
1752 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ExtensionRangeOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
1754   Возвращает NULL
1756 Возвращает ret
```

<a id="sym-1887341"></a>

## google_protobuf_ExtensionRangeOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1758 · function

```
UPB_INLINE char * google_protobuf_ExtensionRangeOptions_serialize(const google_protobuf_ExtensionRangeOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 1758–1762

```
1759 Объявляет — char* ptr;
1760 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ExtensionRangeOptions_msg_init, 0, arena, &ptr, len)
1761 Возвращает ptr
```

<a id="sym-1887342"></a>

## google_protobuf_ExtensionRangeOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1763 · function

```
UPB_INLINE char * google_protobuf_ExtensionRangeOptions_serialize_ex(const google_protobuf_ExtensionRangeOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 1763–1768

```
1765 Объявляет — char* ptr;
1766 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ExtensionRangeOptions_msg_init, options, arena, &ptr, len)
1767 Возвращает ptr
```

<a id="sym-1887343"></a>

## google_protobuf_ExtensionRangeOptions_clear_declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1769 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_clear_declaration(google_protobuf_ExtensionRangeOptions * msg)
```

AST · строки 1769–1772

```
1770 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1771 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887344"></a>

## google_protobuf_ExtensionRangeOptions_declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1773 · function

```
UPB_INLINE const google_protobuf_ExtensionRangeOptions_Declaration * const * google_protobuf_ExtensionRangeOptions_declaration(const google_protobuf_ExtensionRangeOptions * msg,size_t * size)
```

Границы Ctags · строки 1773–1784

```
1774 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1775 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ExtensionRangeOptions__Declaration_msg_init)
1776 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1777 Если (arr)
1778   Если (size)
1778     Записывает в *size значение arr->UPB_PRIVATE(size)
1779   Возвращает (const google_protobuf_ExtensionRangeOptions_Declaration* const*)upb_Array_DataPtr(arr)
1780 Иначе
1781   Если (size)
1781     Записывает в *size значение 0
1782   Возвращает NULL
```

<a id="sym-1887345"></a>

## _google_protobuf_ExtensionRangeOptions_declaration_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1785 · function

```
UPB_INLINE const upb_Array * _google_protobuf_ExtensionRangeOptions_declaration_upb_array(const google_protobuf_ExtensionRangeOptions * msg,size_t * size)
```

AST · строки 1785–1793

```
1786 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1787 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ExtensionRangeOptions__Declaration_msg_init)
1788 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1789 Если (size)
1790   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1792 Возвращает arr
```

<a id="sym-1887346"></a>

## _google_protobuf_ExtensionRangeOptions_declaration_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1794 · function

```
UPB_INLINE upb_Array * _google_protobuf_ExtensionRangeOptions_declaration_mutable_upb_array(google_protobuf_ExtensionRangeOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1794–1803

```
1795 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1796 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ExtensionRangeOptions__Declaration_msg_init)
1797 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1799 Если (size)
1800   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1802 Возвращает arr
```

<a id="sym-1887347"></a>

## google_protobuf_ExtensionRangeOptions_clear_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1804 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_clear_verification(google_protobuf_ExtensionRangeOptions * msg)
```

AST · строки 1804–1807

```
1805 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 64, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1806 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887348"></a>

## google_protobuf_ExtensionRangeOptions_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1808 · function

```
UPB_INLINE int32_t google_protobuf_ExtensionRangeOptions_verification(const google_protobuf_ExtensionRangeOptions * msg)
```

AST · строки 1808–1815

```
1809 Объявляет — int32_t default_val = 1;
1810 Объявляет — int32_t ret;
1811 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 64, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1812 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1814 Возвращает ret
```

<a id="sym-1887349"></a>

## google_protobuf_ExtensionRangeOptions_has_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1816 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_has_verification(const google_protobuf_ExtensionRangeOptions * msg)
```

AST · строки 1816–1819

```
1817 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 64, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1818 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887350"></a>

## google_protobuf_ExtensionRangeOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1820 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_clear_features(google_protobuf_ExtensionRangeOptions * msg)
```

AST · строки 1820–1823

```
1821 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(20, 24), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1822 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887351"></a>

## google_protobuf_ExtensionRangeOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1824 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_ExtensionRangeOptions_features(const google_protobuf_ExtensionRangeOptions * msg)
```

Границы Ctags · строки 1824–1832

```
1825 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
1826 Объявляет — const google_protobuf_FeatureSet* ret;
1827 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(20, 24), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1828 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
1829 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
1831 Возвращает ret
```

<a id="sym-1887352"></a>

## google_protobuf_ExtensionRangeOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1833 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_has_features(const google_protobuf_ExtensionRangeOptions * msg)
```

AST · строки 1833–1836

```
1834 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(20, 24), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1835 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887353"></a>

## google_protobuf_ExtensionRangeOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1837 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_clear_uninterpreted_option(google_protobuf_ExtensionRangeOptions * msg)
```

AST · строки 1837–1840

```
1838 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(24, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1839 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887354"></a>

## google_protobuf_ExtensionRangeOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1841 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_ExtensionRangeOptions_uninterpreted_option(const google_protobuf_ExtensionRangeOptions * msg,size_t * size)
```

Границы Ctags · строки 1841–1852

```
1842 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(24, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1843 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
1844 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1845 Если (arr)
1846   Если (size)
1846     Записывает в *size значение arr->UPB_PRIVATE(size)
1847   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
1848 Иначе
1849   Если (size)
1849     Записывает в *size значение 0
1850   Возвращает NULL
```

<a id="sym-1887355"></a>

## _google_protobuf_ExtensionRangeOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1853 · function

```
UPB_INLINE const upb_Array * _google_protobuf_ExtensionRangeOptions_uninterpreted_option_upb_array(const google_protobuf_ExtensionRangeOptions * msg,size_t * size)
```

AST · строки 1853–1861

```
1854 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(24, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1855 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
1856 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
1857 Если (size)
1858   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1860 Возвращает arr
```

<a id="sym-1887356"></a>

## _google_protobuf_ExtensionRangeOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1862 · function

```
UPB_INLINE upb_Array * _google_protobuf_ExtensionRangeOptions_uninterpreted_option_mutable_upb_array(google_protobuf_ExtensionRangeOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 1862–1871

```
1863 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(24, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1864 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
1865 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
1867 Если (size)
1868   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
1870 Возвращает arr
```

<a id="sym-1887357"></a>

## google_protobuf_ExtensionRangeOptions_mutable_declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1873 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions_Declaration ** google_protobuf_ExtensionRangeOptions_mutable_declaration(google_protobuf_ExtensionRangeOptions * msg,size_t * size)
```

Границы Ctags · строки 1873–1884

```
1874 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 16), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1875 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ExtensionRangeOptions__Declaration_msg_init)
1876 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1877 Если (arr)
1878   Если (size)
1878     Записывает в *size значение arr->UPB_PRIVATE(size)
1879   Возвращает (google_protobuf_ExtensionRangeOptions_Declaration**)upb_Array_MutableDataPtr(arr)
1880 Иначе
1881   Если (size)
1881     Записывает в *size значение 0
1882   Возвращает NULL
```

<a id="sym-1887358"></a>

## google_protobuf_ExtensionRangeOptions_resize_declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1885 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions_Declaration ** google_protobuf_ExtensionRangeOptions_resize_declaration(google_protobuf_ExtensionRangeOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1885–1889

```
1886 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 16), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1887 Возвращает (google_protobuf_ExtensionRangeOptions_Declaration**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887359"></a>

## google_protobuf_ExtensionRangeOptions_add_declaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1890 · function

```
UPB_INLINE struct google_protobuf_ExtensionRangeOptions_Declaration * google_protobuf_ExtensionRangeOptions_add_declaration(google_protobuf_ExtensionRangeOptions * msg,upb_Arena * arena)
```

AST · строки 1890–1904

```
1891 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 16), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1892 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ExtensionRangeOptions__Declaration_msg_init)
1893 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1895 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1897   Возвращает NULL
1899 Объявляет — struct google_protobuf_ExtensionRangeOptions_Declaration* sub = (struct google_protobuf_ExtensionRangeOptions_Declaration*)_upb_Message_New(&google__protobuf__ExtensionRangeOptions__Declaration_msg_init, arena);
1900 Если (!arr || !sub)
1900   Возвращает NULL
1901 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1903 Возвращает sub
```

<a id="sym-1887360"></a>

## google_protobuf_ExtensionRangeOptions_set_verification

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1905 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_set_verification(google_protobuf_ExtensionRangeOptions * msg,int32_t value)
```

AST · строки 1905–1908

```
1906 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 12), 64, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1907 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887361"></a>

## google_protobuf_ExtensionRangeOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1909 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_set_features(google_protobuf_ExtensionRangeOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 1909–1913

```
1910 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(20, 24), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1911 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
1912 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887362"></a>

## google_protobuf_ExtensionRangeOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1914 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_ExtensionRangeOptions_mutable_features(google_protobuf_ExtensionRangeOptions * msg,upb_Arena * arena)
```

AST · строки 1914–1921

```
1915 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_ExtensionRangeOptions_features(msg);
1916 Если (sub == NULL)
1917   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
1918   Если (sub)
1918     Вызывает google_protobuf_ExtensionRangeOptions_set_features(msg, sub)
1920 Возвращает sub
```

<a id="sym-1887363"></a>

## google_protobuf_ExtensionRangeOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1922 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_ExtensionRangeOptions_mutable_uninterpreted_option(google_protobuf_ExtensionRangeOptions * msg,size_t * size)
```

Границы Ctags · строки 1922–1933

```
1923 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(24, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1924 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
1925 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
1926 Если (arr)
1927   Если (size)
1927     Записывает в *size значение arr->UPB_PRIVATE(size)
1928   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
1929 Иначе
1930   Если (size)
1930     Записывает в *size значение 0
1931   Возвращает NULL
```

<a id="sym-1887364"></a>

## google_protobuf_ExtensionRangeOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1934 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_ExtensionRangeOptions_resize_uninterpreted_option(google_protobuf_ExtensionRangeOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1934–1938

```
1935 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(24, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1936 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887365"></a>

## google_protobuf_ExtensionRangeOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1939 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_ExtensionRangeOptions_add_uninterpreted_option(google_protobuf_ExtensionRangeOptions * msg,upb_Arena * arena)
```

AST · строки 1939–1953

```
1940 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(24, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
1941 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
1942 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
1944 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
1946   Возвращает NULL
1948 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
1949 Если (!arr || !sub)
1949   Возвращает NULL
1950 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
1952 Возвращает sub
```

<a id="sym-1887366"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1957 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions_Declaration * google_protobuf_ExtensionRangeOptions_Declaration_new(upb_Arena * arena)
```

Границы Ctags · строки 1957–1959

```
1958 Возвращает (google_protobuf_ExtensionRangeOptions_Declaration*)_upb_Message_New(&google__protobuf__ExtensionRangeOptions__Declaration_msg_init, arena)
```

<a id="sym-1887367"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1960 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions_Declaration * google_protobuf_ExtensionRangeOptions_Declaration_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 1960–1968

```
1961 Объявляет — google_protobuf_ExtensionRangeOptions_Declaration* ret = google_protobuf_ExtensionRangeOptions_Declaration_new(arena);
1962 Если (!ret)
1962   Возвращает NULL
1963 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ExtensionRangeOptions__Declaration_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
1965   Возвращает NULL
1967 Возвращает ret
```

<a id="sym-1887368"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1969 · function

```
UPB_INLINE google_protobuf_ExtensionRangeOptions_Declaration * google_protobuf_ExtensionRangeOptions_Declaration_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 1969–1979

```
1972 Объявляет — google_protobuf_ExtensionRangeOptions_Declaration* ret = google_protobuf_ExtensionRangeOptions_Declaration_new(arena);
1973 Если (!ret)
1973   Возвращает NULL
1974 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ExtensionRangeOptions__Declaration_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
1976   Возвращает NULL
1978 Возвращает ret
```

<a id="sym-1887369"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1980 · function

```
UPB_INLINE char * google_protobuf_ExtensionRangeOptions_Declaration_serialize(const google_protobuf_ExtensionRangeOptions_Declaration * msg,upb_Arena * arena,size_t * len)
```

AST · строки 1980–1984

```
1981 Объявляет — char* ptr;
1982 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ExtensionRangeOptions__Declaration_msg_init, 0, arena, &ptr, len)
1983 Возвращает ptr
```

<a id="sym-1887370"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1985 · function

```
UPB_INLINE char * google_protobuf_ExtensionRangeOptions_Declaration_serialize_ex(const google_protobuf_ExtensionRangeOptions_Declaration * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 1985–1990

```
1987 Объявляет — char* ptr;
1988 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ExtensionRangeOptions__Declaration_msg_init, options, arena, &ptr, len)
1989 Возвращает ptr
```

<a id="sym-1887371"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_clear_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1991 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_clear_number(google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 1991–1994

```
1992 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1993 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887372"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 1995 · function

```
UPB_INLINE int32_t google_protobuf_ExtensionRangeOptions_Declaration_number(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 1995–2002

```
1996 Объявляет — int32_t default_val = (int32_t)0;
1997 Объявляет — int32_t ret;
1998 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
1999 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2001 Возвращает ret
```

<a id="sym-1887373"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_has_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2003 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_Declaration_has_number(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2003–2006

```
2004 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2005 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887374"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_clear_full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2007 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_clear_full_name(google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2007–2010

```
2008 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2009 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887375"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2011 · function

```
UPB_INLINE upb_StringView google_protobuf_ExtensionRangeOptions_Declaration_full_name(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2011–2018

```
2012 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2013 Объявляет — upb_StringView ret;
2014 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2015 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2017 Возвращает ret
```

<a id="sym-1887376"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_has_full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2019 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_Declaration_has_full_name(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2019–2022

```
2020 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2021 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887377"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_clear_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2023 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_clear_type(google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2023–2026

```
2024 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 32), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2025 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887378"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2027 · function

```
UPB_INLINE upb_StringView google_protobuf_ExtensionRangeOptions_Declaration_type(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2027–2034

```
2028 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2029 Объявляет — upb_StringView ret;
2030 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 32), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2031 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2033 Возвращает ret
```

<a id="sym-1887379"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_has_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2035 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_Declaration_has_type(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2035–2038

```
2036 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 32), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2037 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887380"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_clear_reserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2039 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_clear_reserved(google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2039–2042

```
2040 Объявляет — const upb_MiniTableField field = {5, 9, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2041 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887381"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_reserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2043 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_Declaration_reserved(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2043–2050

```
2044 Объявляет — bool default_val = false;
2045 Объявляет — bool ret;
2046 Объявляет — const upb_MiniTableField field = {5, 9, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2047 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2049 Возвращает ret
```

<a id="sym-1887382"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_has_reserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2051 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_Declaration_has_reserved(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2051–2054

```
2052 Объявляет — const upb_MiniTableField field = {5, 9, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2053 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887383"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_clear_repeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2055 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_clear_repeated(google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2055–2058

```
2056 Объявляет — const upb_MiniTableField field = {6, 10, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2057 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887384"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_repeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2059 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_Declaration_repeated(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2059–2066

```
2060 Объявляет — bool default_val = false;
2061 Объявляет — bool ret;
2062 Объявляет — const upb_MiniTableField field = {6, 10, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2063 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2065 Возвращает ret
```

<a id="sym-1887385"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_has_repeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2067 · function

```
UPB_INLINE bool google_protobuf_ExtensionRangeOptions_Declaration_has_repeated(const google_protobuf_ExtensionRangeOptions_Declaration * msg)
```

AST · строки 2067–2070

```
2068 Объявляет — const upb_MiniTableField field = {6, 10, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2069 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887386"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_set_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2072 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_set_number(google_protobuf_ExtensionRangeOptions_Declaration * msg,int32_t value)
```

AST · строки 2072–2075

```
2073 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2074 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887387"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_set_full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2076 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_set_full_name(google_protobuf_ExtensionRangeOptions_Declaration * msg,upb_StringView value)
```

AST · строки 2076–2079

```
2077 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2078 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887388"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_set_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2080 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_set_type(google_protobuf_ExtensionRangeOptions_Declaration * msg,upb_StringView value)
```

AST · строки 2080–2083

```
2081 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(24, 32), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2082 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887389"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_set_reserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2084 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_set_reserved(google_protobuf_ExtensionRangeOptions_Declaration * msg,bool value)
```

AST · строки 2084–2087

```
2085 Объявляет — const upb_MiniTableField field = {5, 9, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2086 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887390"></a>

## google_protobuf_ExtensionRangeOptions_Declaration_set_repeated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2088 · function

```
UPB_INLINE void google_protobuf_ExtensionRangeOptions_Declaration_set_repeated(google_protobuf_ExtensionRangeOptions_Declaration * msg,bool value)
```

AST · строки 2088–2091

```
2089 Объявляет — const upb_MiniTableField field = {6, 10, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2090 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887391"></a>

## google_protobuf_FieldDescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2095 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto * google_protobuf_FieldDescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 2095–2097

```
2096 Возвращает (google_protobuf_FieldDescriptorProto*)_upb_Message_New(&google__protobuf__FieldDescriptorProto_msg_init, arena)
```

<a id="sym-1887392"></a>

## google_protobuf_FieldDescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2098 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto * google_protobuf_FieldDescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2098–2106

```
2099 Объявляет — google_protobuf_FieldDescriptorProto* ret = google_protobuf_FieldDescriptorProto_new(arena);
2100 Если (!ret)
2100   Возвращает NULL
2101 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldDescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
2103   Возвращает NULL
2105 Возвращает ret
```

<a id="sym-1887393"></a>

## google_protobuf_FieldDescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2107 · function

```
UPB_INLINE google_protobuf_FieldDescriptorProto * google_protobuf_FieldDescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 2107–2117

```
2110 Объявляет — google_protobuf_FieldDescriptorProto* ret = google_protobuf_FieldDescriptorProto_new(arena);
2111 Если (!ret)
2111   Возвращает NULL
2112 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldDescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
2114   Возвращает NULL
2116 Возвращает ret
```

<a id="sym-1887394"></a>

## google_protobuf_FieldDescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2118 · function

```
UPB_INLINE char * google_protobuf_FieldDescriptorProto_serialize(const google_protobuf_FieldDescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 2118–2122

```
2119 Объявляет — char* ptr;
2120 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldDescriptorProto_msg_init, 0, arena, &ptr, len)
2121 Возвращает ptr
```

<a id="sym-1887395"></a>

## google_protobuf_FieldDescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2123 · function

```
UPB_INLINE char * google_protobuf_FieldDescriptorProto_serialize_ex(const google_protobuf_FieldDescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 2123–2128

```
2125 Объявляет — char* ptr;
2126 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldDescriptorProto_msg_init, options, arena, &ptr, len)
2127 Возвращает ptr
```

<a id="sym-1887396"></a>

## google_protobuf_FieldDescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2129 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_name(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2129–2132

```
2130 Объявляет — const upb_MiniTableField field = {1, 32, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2131 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887397"></a>

## google_protobuf_FieldDescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2133 · function

```
UPB_INLINE upb_StringView google_protobuf_FieldDescriptorProto_name(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2133–2140

```
2134 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2135 Объявляет — upb_StringView ret;
2136 Объявляет — const upb_MiniTableField field = {1, 32, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2137 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2139 Возвращает ret
```

<a id="sym-1887398"></a>

## google_protobuf_FieldDescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2141 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_name(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2141–2144

```
2142 Объявляет — const upb_MiniTableField field = {1, 32, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2143 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887399"></a>

## google_protobuf_FieldDescriptorProto_clear_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2145 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_extendee(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2145–2148

```
2146 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(40, 48), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2147 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887400"></a>

## google_protobuf_FieldDescriptorProto_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2149 · function

```
UPB_INLINE upb_StringView google_protobuf_FieldDescriptorProto_extendee(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2149–2156

```
2150 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2151 Объявляет — upb_StringView ret;
2152 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(40, 48), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2153 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2155 Возвращает ret
```

<a id="sym-1887401"></a>

## google_protobuf_FieldDescriptorProto_has_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2157 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_extendee(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2157–2160

```
2158 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(40, 48), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2159 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887402"></a>

## google_protobuf_FieldDescriptorProto_clear_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2161 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_number(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2161–2164

```
2162 Объявляет — const upb_MiniTableField field = {3, 12, 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2163 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887403"></a>

## google_protobuf_FieldDescriptorProto_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2165 · function

```
UPB_INLINE int32_t google_protobuf_FieldDescriptorProto_number(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2165–2172

```
2166 Объявляет — int32_t default_val = (int32_t)0;
2167 Объявляет — int32_t ret;
2168 Объявляет — const upb_MiniTableField field = {3, 12, 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2169 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2171 Возвращает ret
```

<a id="sym-1887404"></a>

## google_protobuf_FieldDescriptorProto_has_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2173 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_number(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2173–2176

```
2174 Объявляет — const upb_MiniTableField field = {3, 12, 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2175 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887405"></a>

## google_protobuf_FieldDescriptorProto_clear_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2177 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_label(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2177–2180

```
2178 Объявляет — const upb_MiniTableField field = {4, 16, 67, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2179 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887406"></a>

## google_protobuf_FieldDescriptorProto_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2181 · function

```
UPB_INLINE int32_t google_protobuf_FieldDescriptorProto_label(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2181–2188

```
2182 Объявляет — int32_t default_val = 1;
2183 Объявляет — int32_t ret;
2184 Объявляет — const upb_MiniTableField field = {4, 16, 67, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2185 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2187 Возвращает ret
```

<a id="sym-1887407"></a>

## google_protobuf_FieldDescriptorProto_has_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2189 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_label(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2189–2192

```
2190 Объявляет — const upb_MiniTableField field = {4, 16, 67, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2191 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887408"></a>

## google_protobuf_FieldDescriptorProto_clear_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2193 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_type(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2193–2196

```
2194 Объявляет — const upb_MiniTableField field = {5, 20, 68, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2195 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887409"></a>

## google_protobuf_FieldDescriptorProto_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2197 · function

```
UPB_INLINE int32_t google_protobuf_FieldDescriptorProto_type(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2197–2204

```
2198 Объявляет — int32_t default_val = 1;
2199 Объявляет — int32_t ret;
2200 Объявляет — const upb_MiniTableField field = {5, 20, 68, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2201 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2203 Возвращает ret
```

<a id="sym-1887410"></a>

## google_protobuf_FieldDescriptorProto_has_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2205 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_type(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2205–2208

```
2206 Объявляет — const upb_MiniTableField field = {5, 20, 68, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2207 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887411"></a>

## google_protobuf_FieldDescriptorProto_clear_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2209 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_type_name(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2209–2212

```
2210 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(48, 64), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2211 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887412"></a>

## google_protobuf_FieldDescriptorProto_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2213 · function

```
UPB_INLINE upb_StringView google_protobuf_FieldDescriptorProto_type_name(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2213–2220

```
2214 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2215 Объявляет — upb_StringView ret;
2216 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(48, 64), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2217 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2219 Возвращает ret
```

<a id="sym-1887413"></a>

## google_protobuf_FieldDescriptorProto_has_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2221 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_type_name(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2221–2224

```
2222 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(48, 64), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2223 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887414"></a>

## google_protobuf_FieldDescriptorProto_clear_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2225 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_default_value(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2225–2228

```
2226 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(56, 80), 70, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2227 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887415"></a>

## google_protobuf_FieldDescriptorProto_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2229 · function

```
UPB_INLINE upb_StringView google_protobuf_FieldDescriptorProto_default_value(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2229–2236

```
2230 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2231 Объявляет — upb_StringView ret;
2232 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(56, 80), 70, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2233 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2235 Возвращает ret
```

<a id="sym-1887416"></a>

## google_protobuf_FieldDescriptorProto_has_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2237 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_default_value(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2237–2240

```
2238 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(56, 80), 70, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2239 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887417"></a>

## google_protobuf_FieldDescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2241 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_options(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2241–2244

```
2242 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(24, 112), 71, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2243 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887418"></a>

## google_protobuf_FieldDescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2245 · function

```
UPB_INLINE const google_protobuf_FieldOptions * google_protobuf_FieldDescriptorProto_options(const google_protobuf_FieldDescriptorProto * msg)
```

Границы Ctags · строки 2245–2253

```
2246 Объявляет — const google_protobuf_FieldOptions* default_val = NULL;
2247 Объявляет — const google_protobuf_FieldOptions* ret;
2248 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(24, 112), 71, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2249 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions_msg_init)
2250 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2252 Возвращает ret
```

<a id="sym-1887419"></a>

## google_protobuf_FieldDescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2254 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_options(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2254–2257

```
2255 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(24, 112), 71, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2256 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887420"></a>

## google_protobuf_FieldDescriptorProto_clear_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2258 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_oneof_index(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2258–2261

```
2259 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(28, 24), 72, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2260 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887421"></a>

## google_protobuf_FieldDescriptorProto_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2262 · function

```
UPB_INLINE int32_t google_protobuf_FieldDescriptorProto_oneof_index(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2262–2269

```
2263 Объявляет — int32_t default_val = (int32_t)0;
2264 Объявляет — int32_t ret;
2265 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(28, 24), 72, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2266 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2268 Возвращает ret
```

<a id="sym-1887422"></a>

## google_protobuf_FieldDescriptorProto_has_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2270 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_oneof_index(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2270–2273

```
2271 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(28, 24), 72, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2272 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887423"></a>

## google_protobuf_FieldDescriptorProto_clear_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2274 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_json_name(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2274–2277

```
2275 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(64, 96), 73, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2276 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887424"></a>

## google_protobuf_FieldDescriptorProto_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2278 · function

```
UPB_INLINE upb_StringView google_protobuf_FieldDescriptorProto_json_name(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2278–2285

```
2279 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2280 Объявляет — upb_StringView ret;
2281 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(64, 96), 73, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2282 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2284 Возвращает ret
```

<a id="sym-1887425"></a>

## google_protobuf_FieldDescriptorProto_has_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2286 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_json_name(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2286–2289

```
2287 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(64, 96), 73, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2288 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887426"></a>

## google_protobuf_FieldDescriptorProto_clear_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2290 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_clear_proto3_optional(google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2290–2293

```
2291 Объявляет — const upb_MiniTableField field = {17, 10, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2292 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887427"></a>

## google_protobuf_FieldDescriptorProto_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2294 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_proto3_optional(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2294–2301

```
2295 Объявляет — bool default_val = false;
2296 Объявляет — bool ret;
2297 Объявляет — const upb_MiniTableField field = {17, 10, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2298 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2300 Возвращает ret
```

<a id="sym-1887428"></a>

## google_protobuf_FieldDescriptorProto_has_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2302 · function

```
UPB_INLINE bool google_protobuf_FieldDescriptorProto_has_proto3_optional(const google_protobuf_FieldDescriptorProto * msg)
```

AST · строки 2302–2305

```
2303 Объявляет — const upb_MiniTableField field = {17, 10, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2304 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887429"></a>

## google_protobuf_FieldDescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2307 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_name(google_protobuf_FieldDescriptorProto * msg,upb_StringView value)
```

AST · строки 2307–2310

```
2308 Объявляет — const upb_MiniTableField field = {1, 32, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2309 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887430"></a>

## google_protobuf_FieldDescriptorProto_set_extendee

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2311 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_extendee(google_protobuf_FieldDescriptorProto * msg,upb_StringView value)
```

AST · строки 2311–2314

```
2312 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(40, 48), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2313 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887431"></a>

## google_protobuf_FieldDescriptorProto_set_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2315 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_number(google_protobuf_FieldDescriptorProto * msg,int32_t value)
```

AST · строки 2315–2318

```
2316 Объявляет — const upb_MiniTableField field = {3, 12, 66, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2317 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887432"></a>

## google_protobuf_FieldDescriptorProto_set_label

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2319 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_label(google_protobuf_FieldDescriptorProto * msg,int32_t value)
```

AST · строки 2319–2322

```
2320 Объявляет — const upb_MiniTableField field = {4, 16, 67, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2321 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887433"></a>

## google_protobuf_FieldDescriptorProto_set_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2323 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_type(google_protobuf_FieldDescriptorProto * msg,int32_t value)
```

AST · строки 2323–2326

```
2324 Объявляет — const upb_MiniTableField field = {5, 20, 68, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2325 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887434"></a>

## google_protobuf_FieldDescriptorProto_set_type_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2327 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_type_name(google_protobuf_FieldDescriptorProto * msg,upb_StringView value)
```

AST · строки 2327–2330

```
2328 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(48, 64), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2329 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887435"></a>

## google_protobuf_FieldDescriptorProto_set_default_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2331 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_default_value(google_protobuf_FieldDescriptorProto * msg,upb_StringView value)
```

AST · строки 2331–2334

```
2332 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(56, 80), 70, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2333 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887436"></a>

## google_protobuf_FieldDescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2335 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_options(google_protobuf_FieldDescriptorProto * msg,google_protobuf_FieldOptions * value)
```

AST · строки 2335–2339

```
2336 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(24, 112), 71, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2337 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions_msg_init)
2338 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887437"></a>

## google_protobuf_FieldDescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2340 · function

```
UPB_INLINE struct google_protobuf_FieldOptions * google_protobuf_FieldDescriptorProto_mutable_options(google_protobuf_FieldDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 2340–2347

```
2341 Объявляет — struct google_protobuf_FieldOptions* sub = (struct google_protobuf_FieldOptions*)google_protobuf_FieldDescriptorProto_options(msg);
2342 Если (sub == NULL)
2343   Записывает в sub значение (struct google_protobuf_FieldOptions*)_upb_Message_New(&google__protobuf__FieldOptions_msg_init, arena)
2344   Если (sub)
2344     Вызывает google_protobuf_FieldDescriptorProto_set_options(msg, sub)
2346 Возвращает sub
```

<a id="sym-1887438"></a>

## google_protobuf_FieldDescriptorProto_set_oneof_index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2348 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_oneof_index(google_protobuf_FieldDescriptorProto * msg,int32_t value)
```

AST · строки 2348–2351

```
2349 Объявляет — const upb_MiniTableField field = {9, UPB_SIZE(28, 24), 72, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2350 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887439"></a>

## google_protobuf_FieldDescriptorProto_set_json_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2352 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_json_name(google_protobuf_FieldDescriptorProto * msg,upb_StringView value)
```

AST · строки 2352–2355

```
2353 Объявляет — const upb_MiniTableField field = {10, UPB_SIZE(64, 96), 73, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2354 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887440"></a>

## google_protobuf_FieldDescriptorProto_set_proto3_optional

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2356 · function

```
UPB_INLINE void google_protobuf_FieldDescriptorProto_set_proto3_optional(google_protobuf_FieldDescriptorProto * msg,bool value)
```

AST · строки 2356–2359

```
2357 Объявляет — const upb_MiniTableField field = {17, 10, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
2358 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887441"></a>

## google_protobuf_OneofDescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2363 · function

```
UPB_INLINE google_protobuf_OneofDescriptorProto * google_protobuf_OneofDescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 2363–2365

```
2364 Возвращает (google_protobuf_OneofDescriptorProto*)_upb_Message_New(&google__protobuf__OneofDescriptorProto_msg_init, arena)
```

<a id="sym-1887442"></a>

## google_protobuf_OneofDescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2366 · function

```
UPB_INLINE google_protobuf_OneofDescriptorProto * google_protobuf_OneofDescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2366–2374

```
2367 Объявляет — google_protobuf_OneofDescriptorProto* ret = google_protobuf_OneofDescriptorProto_new(arena);
2368 Если (!ret)
2368   Возвращает NULL
2369 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__OneofDescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
2371   Возвращает NULL
2373 Возвращает ret
```

<a id="sym-1887443"></a>

## google_protobuf_OneofDescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2375 · function

```
UPB_INLINE google_protobuf_OneofDescriptorProto * google_protobuf_OneofDescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 2375–2385

```
2378 Объявляет — google_protobuf_OneofDescriptorProto* ret = google_protobuf_OneofDescriptorProto_new(arena);
2379 Если (!ret)
2379   Возвращает NULL
2380 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__OneofDescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
2382   Возвращает NULL
2384 Возвращает ret
```

<a id="sym-1887444"></a>

## google_protobuf_OneofDescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2386 · function

```
UPB_INLINE char * google_protobuf_OneofDescriptorProto_serialize(const google_protobuf_OneofDescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 2386–2390

```
2387 Объявляет — char* ptr;
2388 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__OneofDescriptorProto_msg_init, 0, arena, &ptr, len)
2389 Возвращает ptr
```

<a id="sym-1887445"></a>

## google_protobuf_OneofDescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2391 · function

```
UPB_INLINE char * google_protobuf_OneofDescriptorProto_serialize_ex(const google_protobuf_OneofDescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 2391–2396

```
2393 Объявляет — char* ptr;
2394 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__OneofDescriptorProto_msg_init, options, arena, &ptr, len)
2395 Возвращает ptr
```

<a id="sym-1887446"></a>

## google_protobuf_OneofDescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2397 · function

```
UPB_INLINE void google_protobuf_OneofDescriptorProto_clear_name(google_protobuf_OneofDescriptorProto * msg)
```

AST · строки 2397–2400

```
2398 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2399 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887447"></a>

## google_protobuf_OneofDescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2401 · function

```
UPB_INLINE upb_StringView google_protobuf_OneofDescriptorProto_name(const google_protobuf_OneofDescriptorProto * msg)
```

AST · строки 2401–2408

```
2402 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2403 Объявляет — upb_StringView ret;
2404 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2405 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2407 Возвращает ret
```

<a id="sym-1887448"></a>

## google_protobuf_OneofDescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2409 · function

```
UPB_INLINE bool google_protobuf_OneofDescriptorProto_has_name(const google_protobuf_OneofDescriptorProto * msg)
```

AST · строки 2409–2412

```
2410 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2411 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887449"></a>

## google_protobuf_OneofDescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2413 · function

```
UPB_INLINE void google_protobuf_OneofDescriptorProto_clear_options(google_protobuf_OneofDescriptorProto * msg)
```

AST · строки 2413–2416

```
2414 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2415 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887450"></a>

## google_protobuf_OneofDescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2417 · function

```
UPB_INLINE const google_protobuf_OneofOptions * google_protobuf_OneofDescriptorProto_options(const google_protobuf_OneofDescriptorProto * msg)
```

Границы Ctags · строки 2417–2425

```
2418 Объявляет — const google_protobuf_OneofOptions* default_val = NULL;
2419 Объявляет — const google_protobuf_OneofOptions* ret;
2420 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2421 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__OneofOptions_msg_init)
2422 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2424 Возвращает ret
```

<a id="sym-1887451"></a>

## google_protobuf_OneofDescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2426 · function

```
UPB_INLINE bool google_protobuf_OneofDescriptorProto_has_options(const google_protobuf_OneofDescriptorProto * msg)
```

AST · строки 2426–2429

```
2427 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2428 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887452"></a>

## google_protobuf_OneofDescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2431 · function

```
UPB_INLINE void google_protobuf_OneofDescriptorProto_set_name(google_protobuf_OneofDescriptorProto * msg,upb_StringView value)
```

AST · строки 2431–2434

```
2432 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2433 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887453"></a>

## google_protobuf_OneofDescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2435 · function

```
UPB_INLINE void google_protobuf_OneofDescriptorProto_set_options(google_protobuf_OneofDescriptorProto * msg,google_protobuf_OneofOptions * value)
```

AST · строки 2435–2439

```
2436 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2437 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__OneofOptions_msg_init)
2438 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887454"></a>

## google_protobuf_OneofDescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2440 · function

```
UPB_INLINE struct google_protobuf_OneofOptions * google_protobuf_OneofDescriptorProto_mutable_options(google_protobuf_OneofDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 2440–2447

```
2441 Объявляет — struct google_protobuf_OneofOptions* sub = (struct google_protobuf_OneofOptions*)google_protobuf_OneofDescriptorProto_options(msg);
2442 Если (sub == NULL)
2443   Записывает в sub значение (struct google_protobuf_OneofOptions*)_upb_Message_New(&google__protobuf__OneofOptions_msg_init, arena)
2444   Если (sub)
2444     Вызывает google_protobuf_OneofDescriptorProto_set_options(msg, sub)
2446 Возвращает sub
```

<a id="sym-1887455"></a>

## google_protobuf_EnumDescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2451 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto * google_protobuf_EnumDescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 2451–2453

```
2452 Возвращает (google_protobuf_EnumDescriptorProto*)_upb_Message_New(&google__protobuf__EnumDescriptorProto_msg_init, arena)
```

<a id="sym-1887456"></a>

## google_protobuf_EnumDescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2454 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto * google_protobuf_EnumDescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2454–2462

```
2455 Объявляет — google_protobuf_EnumDescriptorProto* ret = google_protobuf_EnumDescriptorProto_new(arena);
2456 Если (!ret)
2456   Возвращает NULL
2457 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumDescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
2459   Возвращает NULL
2461 Возвращает ret
```

<a id="sym-1887457"></a>

## google_protobuf_EnumDescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2463 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto * google_protobuf_EnumDescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 2463–2473

```
2466 Объявляет — google_protobuf_EnumDescriptorProto* ret = google_protobuf_EnumDescriptorProto_new(arena);
2467 Если (!ret)
2467   Возвращает NULL
2468 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumDescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
2470   Возвращает NULL
2472 Возвращает ret
```

<a id="sym-1887458"></a>

## google_protobuf_EnumDescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2474 · function

```
UPB_INLINE char * google_protobuf_EnumDescriptorProto_serialize(const google_protobuf_EnumDescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 2474–2478

```
2475 Объявляет — char* ptr;
2476 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumDescriptorProto_msg_init, 0, arena, &ptr, len)
2477 Возвращает ptr
```

<a id="sym-1887459"></a>

## google_protobuf_EnumDescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2479 · function

```
UPB_INLINE char * google_protobuf_EnumDescriptorProto_serialize_ex(const google_protobuf_EnumDescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 2479–2484

```
2481 Объявляет — char* ptr;
2482 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumDescriptorProto_msg_init, options, arena, &ptr, len)
2483 Возвращает ptr
```

<a id="sym-1887460"></a>

## google_protobuf_EnumDescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2485 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_clear_name(google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2485–2488

```
2486 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(28, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2487 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887461"></a>

## google_protobuf_EnumDescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2489 · function

```
UPB_INLINE upb_StringView google_protobuf_EnumDescriptorProto_name(const google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2489–2496

```
2490 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2491 Объявляет — upb_StringView ret;
2492 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(28, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2493 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2495 Возвращает ret
```

<a id="sym-1887462"></a>

## google_protobuf_EnumDescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2497 · function

```
UPB_INLINE bool google_protobuf_EnumDescriptorProto_has_name(const google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2497–2500

```
2498 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(28, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2499 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887463"></a>

## google_protobuf_EnumDescriptorProto_clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2501 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_clear_value(google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2501–2504

```
2502 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2503 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887464"></a>

## google_protobuf_EnumDescriptorProto_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2505 · function

```
UPB_INLINE const google_protobuf_EnumValueDescriptorProto * const * google_protobuf_EnumDescriptorProto_value(const google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 2505–2516

```
2506 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2507 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumValueDescriptorProto_msg_init)
2508 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2509 Если (arr)
2510   Если (size)
2510     Записывает в *size значение arr->UPB_PRIVATE(size)
2511   Возвращает (const google_protobuf_EnumValueDescriptorProto* const*)upb_Array_DataPtr(arr)
2512 Иначе
2513   Если (size)
2513     Записывает в *size значение 0
2514   Возвращает NULL
```

<a id="sym-1887465"></a>

## _google_protobuf_EnumDescriptorProto_value_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2517 · function

```
UPB_INLINE const upb_Array * _google_protobuf_EnumDescriptorProto_value_upb_array(const google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

AST · строки 2517–2525

```
2518 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2519 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumValueDescriptorProto_msg_init)
2520 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2521 Если (size)
2522   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
2524 Возвращает arr
```

<a id="sym-1887466"></a>

## _google_protobuf_EnumDescriptorProto_value_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2526 · function

```
UPB_INLINE upb_Array * _google_protobuf_EnumDescriptorProto_value_mutable_upb_array(google_protobuf_EnumDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 2526–2535

```
2527 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2528 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumValueDescriptorProto_msg_init)
2529 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
2531 Если (size)
2532   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
2534 Возвращает arr
```

<a id="sym-1887467"></a>

## google_protobuf_EnumDescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2536 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_clear_options(google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2536–2539

```
2537 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2538 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887468"></a>

## google_protobuf_EnumDescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2540 · function

```
UPB_INLINE const google_protobuf_EnumOptions * google_protobuf_EnumDescriptorProto_options(const google_protobuf_EnumDescriptorProto * msg)
```

Границы Ctags · строки 2540–2548

```
2541 Объявляет — const google_protobuf_EnumOptions* default_val = NULL;
2542 Объявляет — const google_protobuf_EnumOptions* ret;
2543 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2544 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumOptions_msg_init)
2545 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2547 Возвращает ret
```

<a id="sym-1887469"></a>

## google_protobuf_EnumDescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2549 · function

```
UPB_INLINE bool google_protobuf_EnumDescriptorProto_has_options(const google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2549–2552

```
2550 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2551 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887470"></a>

## google_protobuf_EnumDescriptorProto_clear_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2553 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_clear_reserved_range(google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2553–2556

```
2554 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2555 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887471"></a>

## google_protobuf_EnumDescriptorProto_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2557 · function

```
UPB_INLINE const google_protobuf_EnumDescriptorProto_EnumReservedRange * const * google_protobuf_EnumDescriptorProto_reserved_range(const google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 2557–2568

```
2558 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2559 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init)
2560 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2561 Если (arr)
2562   Если (size)
2562     Записывает в *size значение arr->UPB_PRIVATE(size)
2563   Возвращает (const google_protobuf_EnumDescriptorProto_EnumReservedRange* const*)upb_Array_DataPtr(arr)
2564 Иначе
2565   Если (size)
2565     Записывает в *size значение 0
2566   Возвращает NULL
```

<a id="sym-1887472"></a>

## _google_protobuf_EnumDescriptorProto_reserved_range_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2569 · function

```
UPB_INLINE const upb_Array * _google_protobuf_EnumDescriptorProto_reserved_range_upb_array(const google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

AST · строки 2569–2577

```
2570 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2571 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init)
2572 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2573 Если (size)
2574   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
2576 Возвращает arr
```

<a id="sym-1887473"></a>

## _google_protobuf_EnumDescriptorProto_reserved_range_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2578 · function

```
UPB_INLINE upb_Array * _google_protobuf_EnumDescriptorProto_reserved_range_mutable_upb_array(google_protobuf_EnumDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 2578–2587

```
2579 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2580 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init)
2581 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
2583 Если (size)
2584   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
2586 Возвращает arr
```

<a id="sym-1887474"></a>

## google_protobuf_EnumDescriptorProto_clear_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2588 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_clear_reserved_name(google_protobuf_EnumDescriptorProto * msg)
```

AST · строки 2588–2591

```
2589 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2590 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887475"></a>

## google_protobuf_EnumDescriptorProto_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2592 · function

```
UPB_INLINE upb_StringView const * google_protobuf_EnumDescriptorProto_reserved_name(const google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

AST · строки 2592–2602

```
2593 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2594 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2595 Если (arr)
2596   Если (size)
2596     Записывает в *size значение arr->UPB_PRIVATE(size)
2597   Возвращает (upb_StringView const*)upb_Array_DataPtr(arr)
2598 Иначе
2599   Если (size)
2599     Записывает в *size значение 0
2600   Возвращает NULL
```

<a id="sym-1887476"></a>

## _google_protobuf_EnumDescriptorProto_reserved_name_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2603 · function

```
UPB_INLINE const upb_Array * _google_protobuf_EnumDescriptorProto_reserved_name_upb_array(const google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

AST · строки 2603–2610

```
2604 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2605 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2606 Если (size)
2607   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
2609 Возвращает arr
```

<a id="sym-1887477"></a>

## _google_protobuf_EnumDescriptorProto_reserved_name_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2611 · function

```
UPB_INLINE upb_Array * _google_protobuf_EnumDescriptorProto_reserved_name_mutable_upb_array(google_protobuf_EnumDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 2611–2619

```
2612 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2613 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
2615 Если (size)
2616   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
2618 Возвращает arr
```

<a id="sym-1887478"></a>

## google_protobuf_EnumDescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2621 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_set_name(google_protobuf_EnumDescriptorProto * msg,upb_StringView value)
```

AST · строки 2621–2624

```
2622 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(28, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2623 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887479"></a>

## google_protobuf_EnumDescriptorProto_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2625 · function

```
UPB_INLINE google_protobuf_EnumValueDescriptorProto ** google_protobuf_EnumDescriptorProto_mutable_value(google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 2625–2636

```
2626 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2627 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumValueDescriptorProto_msg_init)
2628 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
2629 Если (arr)
2630   Если (size)
2630     Записывает в *size значение arr->UPB_PRIVATE(size)
2631   Возвращает (google_protobuf_EnumValueDescriptorProto**)upb_Array_MutableDataPtr(arr)
2632 Иначе
2633   Если (size)
2633     Записывает в *size значение 0
2634   Возвращает NULL
```

<a id="sym-1887480"></a>

## google_protobuf_EnumDescriptorProto_resize_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2637 · function

```
UPB_INLINE google_protobuf_EnumValueDescriptorProto ** google_protobuf_EnumDescriptorProto_resize_value(google_protobuf_EnumDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2637–2641

```
2638 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2639 Возвращает (google_protobuf_EnumValueDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887481"></a>

## google_protobuf_EnumDescriptorProto_add_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2642 · function

```
UPB_INLINE struct google_protobuf_EnumValueDescriptorProto * google_protobuf_EnumDescriptorProto_add_value(google_protobuf_EnumDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 2642–2656

```
2643 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2644 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumValueDescriptorProto_msg_init)
2645 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
2647 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
2649   Возвращает NULL
2651 Объявляет — struct google_protobuf_EnumValueDescriptorProto* sub = (struct google_protobuf_EnumValueDescriptorProto*)_upb_Message_New(&google__protobuf__EnumValueDescriptorProto_msg_init, arena);
2652 Если (!arr || !sub)
2652   Возвращает NULL
2653 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
2655 Возвращает sub
```

<a id="sym-1887482"></a>

## google_protobuf_EnumDescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2657 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_set_options(google_protobuf_EnumDescriptorProto * msg,google_protobuf_EnumOptions * value)
```

AST · строки 2657–2661

```
2658 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2659 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumOptions_msg_init)
2660 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887483"></a>

## google_protobuf_EnumDescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2662 · function

```
UPB_INLINE struct google_protobuf_EnumOptions * google_protobuf_EnumDescriptorProto_mutable_options(google_protobuf_EnumDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 2662–2669

```
2663 Объявляет — struct google_protobuf_EnumOptions* sub = (struct google_protobuf_EnumOptions*)google_protobuf_EnumDescriptorProto_options(msg);
2664 Если (sub == NULL)
2665   Записывает в sub значение (struct google_protobuf_EnumOptions*)_upb_Message_New(&google__protobuf__EnumOptions_msg_init, arena)
2666   Если (sub)
2666     Вызывает google_protobuf_EnumDescriptorProto_set_options(msg, sub)
2668 Возвращает sub
```

<a id="sym-1887484"></a>

## google_protobuf_EnumDescriptorProto_mutable_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2670 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto_EnumReservedRange ** google_protobuf_EnumDescriptorProto_mutable_reserved_range(google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 2670–2681

```
2671 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2672 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init)
2673 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
2674 Если (arr)
2675   Если (size)
2675     Записывает в *size значение arr->UPB_PRIVATE(size)
2676   Возвращает (google_protobuf_EnumDescriptorProto_EnumReservedRange**)upb_Array_MutableDataPtr(arr)
2677 Иначе
2678   Если (size)
2678     Записывает в *size значение 0
2679   Возвращает NULL
```

<a id="sym-1887485"></a>

## google_protobuf_EnumDescriptorProto_resize_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2682 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto_EnumReservedRange ** google_protobuf_EnumDescriptorProto_resize_reserved_range(google_protobuf_EnumDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2682–2686

```
2683 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2684 Возвращает (google_protobuf_EnumDescriptorProto_EnumReservedRange**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887486"></a>

## google_protobuf_EnumDescriptorProto_add_reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2687 · function

```
UPB_INLINE struct google_protobuf_EnumDescriptorProto_EnumReservedRange * google_protobuf_EnumDescriptorProto_add_reserved_range(google_protobuf_EnumDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 2687–2701

```
2688 Объявляет — upb_MiniTableField field = {4, UPB_SIZE(20, 48), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2689 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init)
2690 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
2692 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
2694   Возвращает NULL
2696 Объявляет — struct google_protobuf_EnumDescriptorProto_EnumReservedRange* sub = (struct google_protobuf_EnumDescriptorProto_EnumReservedRange*)_upb_Message_New(&google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init, arena);
2697 Если (!arr || !sub)
2697   Возвращает NULL
2698 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
2700 Возвращает sub
```

<a id="sym-1887487"></a>

## google_protobuf_EnumDescriptorProto_mutable_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2702 · function

```
UPB_INLINE upb_StringView * google_protobuf_EnumDescriptorProto_mutable_reserved_name(google_protobuf_EnumDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 2702–2712

```
2703 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2704 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
2705 Если (arr)
2706   Если (size)
2706     Записывает в *size значение arr->UPB_PRIVATE(size)
2707   Возвращает (upb_StringView*)upb_Array_MutableDataPtr(arr)
2708 Иначе
2709   Если (size)
2709     Записывает в *size значение 0
2710   Возвращает NULL
```

<a id="sym-1887488"></a>

## google_protobuf_EnumDescriptorProto_resize_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2713 · function

```
UPB_INLINE upb_StringView * google_protobuf_EnumDescriptorProto_resize_reserved_name(google_protobuf_EnumDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2713–2717

```
2714 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2715 Возвращает (upb_StringView*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887489"></a>

## google_protobuf_EnumDescriptorProto_add_reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2718 · function

```
UPB_INLINE bool google_protobuf_EnumDescriptorProto_add_reserved_name(google_protobuf_EnumDescriptorProto * msg,upb_StringView val,upb_Arena * arena)
```

AST · строки 2718–2729

```
2719 Объявляет — upb_MiniTableField field = {5, UPB_SIZE(24, 56), 0, kUpb_NoSub, 12, (int)kUpb_FieldMode_Array | (int)kUpb_LabelFlags_IsAlternate | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2720 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
2722 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
2724   Возвращает false
2726 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
2728 Возвращает true
```

<a id="sym-1887490"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2733 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto_EnumReservedRange * google_protobuf_EnumDescriptorProto_EnumReservedRange_new(upb_Arena * arena)
```

Границы Ctags · строки 2733–2735

```
2734 Возвращает (google_protobuf_EnumDescriptorProto_EnumReservedRange*)_upb_Message_New(&google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init, arena)
```

<a id="sym-1887491"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2736 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto_EnumReservedRange * google_protobuf_EnumDescriptorProto_EnumReservedRange_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2736–2744

```
2737 Объявляет — google_protobuf_EnumDescriptorProto_EnumReservedRange* ret = google_protobuf_EnumDescriptorProto_EnumReservedRange_new(arena);
2738 Если (!ret)
2738   Возвращает NULL
2739 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
2741   Возвращает NULL
2743 Возвращает ret
```

<a id="sym-1887492"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2745 · function

```
UPB_INLINE google_protobuf_EnumDescriptorProto_EnumReservedRange * google_protobuf_EnumDescriptorProto_EnumReservedRange_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 2745–2755

```
2748 Объявляет — google_protobuf_EnumDescriptorProto_EnumReservedRange* ret = google_protobuf_EnumDescriptorProto_EnumReservedRange_new(arena);
2749 Если (!ret)
2749   Возвращает NULL
2750 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
2752   Возвращает NULL
2754 Возвращает ret
```

<a id="sym-1887493"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2756 · function

```
UPB_INLINE char * google_protobuf_EnumDescriptorProto_EnumReservedRange_serialize(const google_protobuf_EnumDescriptorProto_EnumReservedRange * msg,upb_Arena * arena,size_t * len)
```

AST · строки 2756–2760

```
2757 Объявляет — char* ptr;
2758 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init, 0, arena, &ptr, len)
2759 Возвращает ptr
```

<a id="sym-1887494"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2761 · function

```
UPB_INLINE char * google_protobuf_EnumDescriptorProto_EnumReservedRange_serialize_ex(const google_protobuf_EnumDescriptorProto_EnumReservedRange * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 2761–2766

```
2763 Объявляет — char* ptr;
2764 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumDescriptorProto__EnumReservedRange_msg_init, options, arena, &ptr, len)
2765 Возвращает ptr
```

<a id="sym-1887495"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_clear_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2767 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_EnumReservedRange_clear_start(google_protobuf_EnumDescriptorProto_EnumReservedRange * msg)
```

AST · строки 2767–2770

```
2768 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2769 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887496"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2771 · function

```
UPB_INLINE int32_t google_protobuf_EnumDescriptorProto_EnumReservedRange_start(const google_protobuf_EnumDescriptorProto_EnumReservedRange * msg)
```

AST · строки 2771–2778

```
2772 Объявляет — int32_t default_val = (int32_t)0;
2773 Объявляет — int32_t ret;
2774 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2775 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2777 Возвращает ret
```

<a id="sym-1887497"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_has_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2779 · function

```
UPB_INLINE bool google_protobuf_EnumDescriptorProto_EnumReservedRange_has_start(const google_protobuf_EnumDescriptorProto_EnumReservedRange * msg)
```

AST · строки 2779–2782

```
2780 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2781 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887498"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_clear_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2783 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_EnumReservedRange_clear_end(google_protobuf_EnumDescriptorProto_EnumReservedRange * msg)
```

AST · строки 2783–2786

```
2784 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2785 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887499"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2787 · function

```
UPB_INLINE int32_t google_protobuf_EnumDescriptorProto_EnumReservedRange_end(const google_protobuf_EnumDescriptorProto_EnumReservedRange * msg)
```

AST · строки 2787–2794

```
2788 Объявляет — int32_t default_val = (int32_t)0;
2789 Объявляет — int32_t ret;
2790 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2791 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2793 Возвращает ret
```

<a id="sym-1887500"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_has_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2795 · function

```
UPB_INLINE bool google_protobuf_EnumDescriptorProto_EnumReservedRange_has_end(const google_protobuf_EnumDescriptorProto_EnumReservedRange * msg)
```

AST · строки 2795–2798

```
2796 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2797 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887501"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_set_start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2800 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_EnumReservedRange_set_start(google_protobuf_EnumDescriptorProto_EnumReservedRange * msg,int32_t value)
```

AST · строки 2800–2803

```
2801 Объявляет — const upb_MiniTableField field = {1, 12, 64, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2802 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887502"></a>

## google_protobuf_EnumDescriptorProto_EnumReservedRange_set_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2804 · function

```
UPB_INLINE void google_protobuf_EnumDescriptorProto_EnumReservedRange_set_end(google_protobuf_EnumDescriptorProto_EnumReservedRange * msg,int32_t value)
```

AST · строки 2804–2807

```
2805 Объявляет — const upb_MiniTableField field = {2, 16, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2806 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887503"></a>

## google_protobuf_EnumValueDescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2811 · function

```
UPB_INLINE google_protobuf_EnumValueDescriptorProto * google_protobuf_EnumValueDescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 2811–2813

```
2812 Возвращает (google_protobuf_EnumValueDescriptorProto*)_upb_Message_New(&google__protobuf__EnumValueDescriptorProto_msg_init, arena)
```

<a id="sym-1887504"></a>

## google_protobuf_EnumValueDescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2814 · function

```
UPB_INLINE google_protobuf_EnumValueDescriptorProto * google_protobuf_EnumValueDescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2814–2822

```
2815 Объявляет — google_protobuf_EnumValueDescriptorProto* ret = google_protobuf_EnumValueDescriptorProto_new(arena);
2816 Если (!ret)
2816   Возвращает NULL
2817 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumValueDescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
2819   Возвращает NULL
2821 Возвращает ret
```

<a id="sym-1887505"></a>

## google_protobuf_EnumValueDescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2823 · function

```
UPB_INLINE google_protobuf_EnumValueDescriptorProto * google_protobuf_EnumValueDescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 2823–2833

```
2826 Объявляет — google_protobuf_EnumValueDescriptorProto* ret = google_protobuf_EnumValueDescriptorProto_new(arena);
2827 Если (!ret)
2827   Возвращает NULL
2828 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumValueDescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
2830   Возвращает NULL
2832 Возвращает ret
```

<a id="sym-1887506"></a>

## google_protobuf_EnumValueDescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2834 · function

```
UPB_INLINE char * google_protobuf_EnumValueDescriptorProto_serialize(const google_protobuf_EnumValueDescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 2834–2838

```
2835 Объявляет — char* ptr;
2836 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumValueDescriptorProto_msg_init, 0, arena, &ptr, len)
2837 Возвращает ptr
```

<a id="sym-1887507"></a>

## google_protobuf_EnumValueDescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2839 · function

```
UPB_INLINE char * google_protobuf_EnumValueDescriptorProto_serialize_ex(const google_protobuf_EnumValueDescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 2839–2844

```
2841 Объявляет — char* ptr;
2842 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumValueDescriptorProto_msg_init, options, arena, &ptr, len)
2843 Возвращает ptr
```

<a id="sym-1887508"></a>

## google_protobuf_EnumValueDescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2845 · function

```
UPB_INLINE void google_protobuf_EnumValueDescriptorProto_clear_name(google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2845–2848

```
2846 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2847 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887509"></a>

## google_protobuf_EnumValueDescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2849 · function

```
UPB_INLINE upb_StringView google_protobuf_EnumValueDescriptorProto_name(const google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2849–2856

```
2850 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2851 Объявляет — upb_StringView ret;
2852 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2853 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2855 Возвращает ret
```

<a id="sym-1887510"></a>

## google_protobuf_EnumValueDescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2857 · function

```
UPB_INLINE bool google_protobuf_EnumValueDescriptorProto_has_name(const google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2857–2860

```
2858 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2859 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887511"></a>

## google_protobuf_EnumValueDescriptorProto_clear_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2861 · function

```
UPB_INLINE void google_protobuf_EnumValueDescriptorProto_clear_number(google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2861–2864

```
2862 Объявляет — const upb_MiniTableField field = {2, 12, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2863 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887512"></a>

## google_protobuf_EnumValueDescriptorProto_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2865 · function

```
UPB_INLINE int32_t google_protobuf_EnumValueDescriptorProto_number(const google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2865–2872

```
2866 Объявляет — int32_t default_val = (int32_t)0;
2867 Объявляет — int32_t ret;
2868 Объявляет — const upb_MiniTableField field = {2, 12, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2869 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2871 Возвращает ret
```

<a id="sym-1887513"></a>

## google_protobuf_EnumValueDescriptorProto_has_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2873 · function

```
UPB_INLINE bool google_protobuf_EnumValueDescriptorProto_has_number(const google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2873–2876

```
2874 Объявляет — const upb_MiniTableField field = {2, 12, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2875 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887514"></a>

## google_protobuf_EnumValueDescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2877 · function

```
UPB_INLINE void google_protobuf_EnumValueDescriptorProto_clear_options(google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2877–2880

```
2878 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 32), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2879 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887515"></a>

## google_protobuf_EnumValueDescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2881 · function

```
UPB_INLINE const google_protobuf_EnumValueOptions * google_protobuf_EnumValueDescriptorProto_options(const google_protobuf_EnumValueDescriptorProto * msg)
```

Границы Ctags · строки 2881–2889

```
2882 Объявляет — const google_protobuf_EnumValueOptions* default_val = NULL;
2883 Объявляет — const google_protobuf_EnumValueOptions* ret;
2884 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 32), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2885 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumValueOptions_msg_init)
2886 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2888 Возвращает ret
```

<a id="sym-1887516"></a>

## google_protobuf_EnumValueDescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2890 · function

```
UPB_INLINE bool google_protobuf_EnumValueDescriptorProto_has_options(const google_protobuf_EnumValueDescriptorProto * msg)
```

AST · строки 2890–2893

```
2891 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 32), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2892 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887517"></a>

## google_protobuf_EnumValueDescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2895 · function

```
UPB_INLINE void google_protobuf_EnumValueDescriptorProto_set_name(google_protobuf_EnumValueDescriptorProto * msg,upb_StringView value)
```

AST · строки 2895–2898

```
2896 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2897 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887518"></a>

## google_protobuf_EnumValueDescriptorProto_set_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2899 · function

```
UPB_INLINE void google_protobuf_EnumValueDescriptorProto_set_number(google_protobuf_EnumValueDescriptorProto * msg,int32_t value)
```

AST · строки 2899–2902

```
2900 Объявляет — const upb_MiniTableField field = {2, 12, 65, kUpb_NoSub, 5, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
2901 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887519"></a>

## google_protobuf_EnumValueDescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2903 · function

```
UPB_INLINE void google_protobuf_EnumValueDescriptorProto_set_options(google_protobuf_EnumValueDescriptorProto * msg,google_protobuf_EnumValueOptions * value)
```

AST · строки 2903–2907

```
2904 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 32), 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2905 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__EnumValueOptions_msg_init)
2906 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887520"></a>

## google_protobuf_EnumValueDescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2908 · function

```
UPB_INLINE struct google_protobuf_EnumValueOptions * google_protobuf_EnumValueDescriptorProto_mutable_options(google_protobuf_EnumValueDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 2908–2915

```
2909 Объявляет — struct google_protobuf_EnumValueOptions* sub = (struct google_protobuf_EnumValueOptions*)google_protobuf_EnumValueDescriptorProto_options(msg);
2910 Если (sub == NULL)
2911   Записывает в sub значение (struct google_protobuf_EnumValueOptions*)_upb_Message_New(&google__protobuf__EnumValueOptions_msg_init, arena)
2912   Если (sub)
2912     Вызывает google_protobuf_EnumValueDescriptorProto_set_options(msg, sub)
2914 Возвращает sub
```

<a id="sym-1887521"></a>

## google_protobuf_ServiceDescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2919 · function

```
UPB_INLINE google_protobuf_ServiceDescriptorProto * google_protobuf_ServiceDescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 2919–2921

```
2920 Возвращает (google_protobuf_ServiceDescriptorProto*)_upb_Message_New(&google__protobuf__ServiceDescriptorProto_msg_init, arena)
```

<a id="sym-1887522"></a>

## google_protobuf_ServiceDescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2922 · function

```
UPB_INLINE google_protobuf_ServiceDescriptorProto * google_protobuf_ServiceDescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 2922–2930

```
2923 Объявляет — google_protobuf_ServiceDescriptorProto* ret = google_protobuf_ServiceDescriptorProto_new(arena);
2924 Если (!ret)
2924   Возвращает NULL
2925 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ServiceDescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
2927   Возвращает NULL
2929 Возвращает ret
```

<a id="sym-1887523"></a>

## google_protobuf_ServiceDescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2931 · function

```
UPB_INLINE google_protobuf_ServiceDescriptorProto * google_protobuf_ServiceDescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 2931–2941

```
2934 Объявляет — google_protobuf_ServiceDescriptorProto* ret = google_protobuf_ServiceDescriptorProto_new(arena);
2935 Если (!ret)
2935   Возвращает NULL
2936 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ServiceDescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
2938   Возвращает NULL
2940 Возвращает ret
```

<a id="sym-1887524"></a>

## google_protobuf_ServiceDescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2942 · function

```
UPB_INLINE char * google_protobuf_ServiceDescriptorProto_serialize(const google_protobuf_ServiceDescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 2942–2946

```
2943 Объявляет — char* ptr;
2944 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ServiceDescriptorProto_msg_init, 0, arena, &ptr, len)
2945 Возвращает ptr
```

<a id="sym-1887525"></a>

## google_protobuf_ServiceDescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2947 · function

```
UPB_INLINE char * google_protobuf_ServiceDescriptorProto_serialize_ex(const google_protobuf_ServiceDescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 2947–2952

```
2949 Объявляет — char* ptr;
2950 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ServiceDescriptorProto_msg_init, options, arena, &ptr, len)
2951 Возвращает ptr
```

<a id="sym-1887526"></a>

## google_protobuf_ServiceDescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2953 · function

```
UPB_INLINE void google_protobuf_ServiceDescriptorProto_clear_name(google_protobuf_ServiceDescriptorProto * msg)
```

AST · строки 2953–2956

```
2954 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2955 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887527"></a>

## google_protobuf_ServiceDescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2957 · function

```
UPB_INLINE upb_StringView google_protobuf_ServiceDescriptorProto_name(const google_protobuf_ServiceDescriptorProto * msg)
```

AST · строки 2957–2964

```
2958 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
2959 Объявляет — upb_StringView ret;
2960 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2961 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
2963 Возвращает ret
```

<a id="sym-1887528"></a>

## google_protobuf_ServiceDescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2965 · function

```
UPB_INLINE bool google_protobuf_ServiceDescriptorProto_has_name(const google_protobuf_ServiceDescriptorProto * msg)
```

AST · строки 2965–2968

```
2966 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
2967 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887529"></a>

## google_protobuf_ServiceDescriptorProto_clear_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2969 · function

```
UPB_INLINE void google_protobuf_ServiceDescriptorProto_clear_method(google_protobuf_ServiceDescriptorProto * msg)
```

AST · строки 2969–2972

```
2970 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2971 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887530"></a>

## google_protobuf_ServiceDescriptorProto_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2973 · function

```
UPB_INLINE const google_protobuf_MethodDescriptorProto * const * google_protobuf_ServiceDescriptorProto_method(const google_protobuf_ServiceDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 2973–2984

```
2974 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2975 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MethodDescriptorProto_msg_init)
2976 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2977 Если (arr)
2978   Если (size)
2978     Записывает в *size значение arr->UPB_PRIVATE(size)
2979   Возвращает (const google_protobuf_MethodDescriptorProto* const*)upb_Array_DataPtr(arr)
2980 Иначе
2981   Если (size)
2981     Записывает в *size значение 0
2982   Возвращает NULL
```

<a id="sym-1887531"></a>

## _google_protobuf_ServiceDescriptorProto_method_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2985 · function

```
UPB_INLINE const upb_Array * _google_protobuf_ServiceDescriptorProto_method_upb_array(const google_protobuf_ServiceDescriptorProto * msg,size_t * size)
```

AST · строки 2985–2993

```
2986 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2987 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MethodDescriptorProto_msg_init)
2988 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
2989 Если (size)
2990   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
2992 Возвращает arr
```

<a id="sym-1887532"></a>

## _google_protobuf_ServiceDescriptorProto_method_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 2994 · function

```
UPB_INLINE upb_Array * _google_protobuf_ServiceDescriptorProto_method_mutable_upb_array(google_protobuf_ServiceDescriptorProto * msg,size_t * size,upb_Arena * arena)
```

AST · строки 2994–3003

```
2995 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
2996 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MethodDescriptorProto_msg_init)
2997 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
2999 Если (size)
3000   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
3002 Возвращает arr
```

<a id="sym-1887533"></a>

## google_protobuf_ServiceDescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3004 · function

```
UPB_INLINE void google_protobuf_ServiceDescriptorProto_clear_options(google_protobuf_ServiceDescriptorProto * msg)
```

AST · строки 3004–3007

```
3005 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3006 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887534"></a>

## google_protobuf_ServiceDescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3008 · function

```
UPB_INLINE const google_protobuf_ServiceOptions * google_protobuf_ServiceDescriptorProto_options(const google_protobuf_ServiceDescriptorProto * msg)
```

Границы Ctags · строки 3008–3016

```
3009 Объявляет — const google_protobuf_ServiceOptions* default_val = NULL;
3010 Объявляет — const google_protobuf_ServiceOptions* ret;
3011 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3012 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ServiceOptions_msg_init)
3013 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3015 Возвращает ret
```

<a id="sym-1887535"></a>

## google_protobuf_ServiceDescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3017 · function

```
UPB_INLINE bool google_protobuf_ServiceDescriptorProto_has_options(const google_protobuf_ServiceDescriptorProto * msg)
```

AST · строки 3017–3020

```
3018 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3019 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887536"></a>

## google_protobuf_ServiceDescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3022 · function

```
UPB_INLINE void google_protobuf_ServiceDescriptorProto_set_name(google_protobuf_ServiceDescriptorProto * msg,upb_StringView value)
```

AST · строки 3022–3025

```
3023 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(20, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3024 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887537"></a>

## google_protobuf_ServiceDescriptorProto_mutable_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3026 · function

```
UPB_INLINE google_protobuf_MethodDescriptorProto ** google_protobuf_ServiceDescriptorProto_mutable_method(google_protobuf_ServiceDescriptorProto * msg,size_t * size)
```

Границы Ctags · строки 3026–3037

```
3027 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3028 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MethodDescriptorProto_msg_init)
3029 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
3030 Если (arr)
3031   Если (size)
3031     Записывает в *size значение arr->UPB_PRIVATE(size)
3032   Возвращает (google_protobuf_MethodDescriptorProto**)upb_Array_MutableDataPtr(arr)
3033 Иначе
3034   Если (size)
3034     Записывает в *size значение 0
3035   Возвращает NULL
```

<a id="sym-1887538"></a>

## google_protobuf_ServiceDescriptorProto_resize_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3038 · function

```
UPB_INLINE google_protobuf_MethodDescriptorProto ** google_protobuf_ServiceDescriptorProto_resize_method(google_protobuf_ServiceDescriptorProto * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 3038–3042

```
3039 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3040 Возвращает (google_protobuf_MethodDescriptorProto**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887539"></a>

## google_protobuf_ServiceDescriptorProto_add_method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3043 · function

```
UPB_INLINE struct google_protobuf_MethodDescriptorProto * google_protobuf_ServiceDescriptorProto_add_method(google_protobuf_ServiceDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 3043–3057

```
3044 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 32), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3045 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MethodDescriptorProto_msg_init)
3046 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
3048 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
3050   Возвращает NULL
3052 Объявляет — struct google_protobuf_MethodDescriptorProto* sub = (struct google_protobuf_MethodDescriptorProto*)_upb_Message_New(&google__protobuf__MethodDescriptorProto_msg_init, arena);
3053 Если (!arr || !sub)
3053   Возвращает NULL
3054 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
3056 Возвращает sub
```

<a id="sym-1887540"></a>

## google_protobuf_ServiceDescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3058 · function

```
UPB_INLINE void google_protobuf_ServiceDescriptorProto_set_options(google_protobuf_ServiceDescriptorProto * msg,google_protobuf_ServiceOptions * value)
```

AST · строки 3058–3062

```
3059 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(16, 40), 65, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3060 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__ServiceOptions_msg_init)
3061 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887541"></a>

## google_protobuf_ServiceDescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3063 · function

```
UPB_INLINE struct google_protobuf_ServiceOptions * google_protobuf_ServiceDescriptorProto_mutable_options(google_protobuf_ServiceDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 3063–3070

```
3064 Объявляет — struct google_protobuf_ServiceOptions* sub = (struct google_protobuf_ServiceOptions*)google_protobuf_ServiceDescriptorProto_options(msg);
3065 Если (sub == NULL)
3066   Записывает в sub значение (struct google_protobuf_ServiceOptions*)_upb_Message_New(&google__protobuf__ServiceOptions_msg_init, arena)
3067   Если (sub)
3067     Вызывает google_protobuf_ServiceDescriptorProto_set_options(msg, sub)
3069 Возвращает sub
```

<a id="sym-1887542"></a>

## google_protobuf_MethodDescriptorProto_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3074 · function

```
UPB_INLINE google_protobuf_MethodDescriptorProto * google_protobuf_MethodDescriptorProto_new(upb_Arena * arena)
```

Границы Ctags · строки 3074–3076

```
3075 Возвращает (google_protobuf_MethodDescriptorProto*)_upb_Message_New(&google__protobuf__MethodDescriptorProto_msg_init, arena)
```

<a id="sym-1887543"></a>

## google_protobuf_MethodDescriptorProto_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3077 · function

```
UPB_INLINE google_protobuf_MethodDescriptorProto * google_protobuf_MethodDescriptorProto_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 3077–3085

```
3078 Объявляет — google_protobuf_MethodDescriptorProto* ret = google_protobuf_MethodDescriptorProto_new(arena);
3079 Если (!ret)
3079   Возвращает NULL
3080 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__MethodDescriptorProto_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
3082   Возвращает NULL
3084 Возвращает ret
```

<a id="sym-1887544"></a>

## google_protobuf_MethodDescriptorProto_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3086 · function

```
UPB_INLINE google_protobuf_MethodDescriptorProto * google_protobuf_MethodDescriptorProto_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 3086–3096

```
3089 Объявляет — google_protobuf_MethodDescriptorProto* ret = google_protobuf_MethodDescriptorProto_new(arena);
3090 Если (!ret)
3090   Возвращает NULL
3091 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__MethodDescriptorProto_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
3093   Возвращает NULL
3095 Возвращает ret
```

<a id="sym-1887545"></a>

## google_protobuf_MethodDescriptorProto_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3097 · function

```
UPB_INLINE char * google_protobuf_MethodDescriptorProto_serialize(const google_protobuf_MethodDescriptorProto * msg,upb_Arena * arena,size_t * len)
```

AST · строки 3097–3101

```
3098 Объявляет — char* ptr;
3099 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__MethodDescriptorProto_msg_init, 0, arena, &ptr, len)
3100 Возвращает ptr
```

<a id="sym-1887546"></a>

## google_protobuf_MethodDescriptorProto_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3102 · function

```
UPB_INLINE char * google_protobuf_MethodDescriptorProto_serialize_ex(const google_protobuf_MethodDescriptorProto * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 3102–3107

```
3104 Объявляет — char* ptr;
3105 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__MethodDescriptorProto_msg_init, options, arena, &ptr, len)
3106 Возвращает ptr
```

<a id="sym-1887547"></a>

## google_protobuf_MethodDescriptorProto_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3108 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_clear_name(google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3108–3111

```
3109 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3110 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887548"></a>

## google_protobuf_MethodDescriptorProto_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3112 · function

```
UPB_INLINE upb_StringView google_protobuf_MethodDescriptorProto_name(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3112–3119

```
3113 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3114 Объявляет — upb_StringView ret;
3115 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3116 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3118 Возвращает ret
```

<a id="sym-1887549"></a>

## google_protobuf_MethodDescriptorProto_has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3120 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_has_name(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3120–3123

```
3121 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3122 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887550"></a>

## google_protobuf_MethodDescriptorProto_clear_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3124 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_clear_input_type(google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3124–3127

```
3125 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(24, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3126 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887551"></a>

## google_protobuf_MethodDescriptorProto_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3128 · function

```
UPB_INLINE upb_StringView google_protobuf_MethodDescriptorProto_input_type(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3128–3135

```
3129 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3130 Объявляет — upb_StringView ret;
3131 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(24, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3132 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3134 Возвращает ret
```

<a id="sym-1887552"></a>

## google_protobuf_MethodDescriptorProto_has_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3136 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_has_input_type(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3136–3139

```
3137 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(24, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3138 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887553"></a>

## google_protobuf_MethodDescriptorProto_clear_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3140 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_clear_output_type(google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3140–3143

```
3141 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(32, 48), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3142 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887554"></a>

## google_protobuf_MethodDescriptorProto_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3144 · function

```
UPB_INLINE upb_StringView google_protobuf_MethodDescriptorProto_output_type(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3144–3151

```
3145 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3146 Объявляет — upb_StringView ret;
3147 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(32, 48), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3148 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3150 Возвращает ret
```

<a id="sym-1887555"></a>

## google_protobuf_MethodDescriptorProto_has_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3152 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_has_output_type(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3152–3155

```
3153 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(32, 48), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3154 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887556"></a>

## google_protobuf_MethodDescriptorProto_clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3156 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_clear_options(google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3156–3159

```
3157 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(12, 64), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3158 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887557"></a>

## google_protobuf_MethodDescriptorProto_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3160 · function

```
UPB_INLINE const google_protobuf_MethodOptions * google_protobuf_MethodDescriptorProto_options(const google_protobuf_MethodDescriptorProto * msg)
```

Границы Ctags · строки 3160–3168

```
3161 Объявляет — const google_protobuf_MethodOptions* default_val = NULL;
3162 Объявляет — const google_protobuf_MethodOptions* ret;
3163 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(12, 64), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3164 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MethodOptions_msg_init)
3165 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3167 Возвращает ret
```

<a id="sym-1887558"></a>

## google_protobuf_MethodDescriptorProto_has_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3169 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_has_options(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3169–3172

```
3170 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(12, 64), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3171 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887559"></a>

## google_protobuf_MethodDescriptorProto_clear_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3173 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_clear_client_streaming(google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3173–3176

```
3174 Объявляет — const upb_MiniTableField field = {5, 9, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3175 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887560"></a>

## google_protobuf_MethodDescriptorProto_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3177 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_client_streaming(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3177–3184

```
3178 Объявляет — bool default_val = false;
3179 Объявляет — bool ret;
3180 Объявляет — const upb_MiniTableField field = {5, 9, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3181 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3183 Возвращает ret
```

<a id="sym-1887561"></a>

## google_protobuf_MethodDescriptorProto_has_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3185 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_has_client_streaming(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3185–3188

```
3186 Объявляет — const upb_MiniTableField field = {5, 9, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3187 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887562"></a>

## google_protobuf_MethodDescriptorProto_clear_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3189 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_clear_server_streaming(google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3189–3192

```
3190 Объявляет — const upb_MiniTableField field = {6, 10, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3191 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887563"></a>

## google_protobuf_MethodDescriptorProto_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3193 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_server_streaming(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3193–3200

```
3194 Объявляет — bool default_val = false;
3195 Объявляет — bool ret;
3196 Объявляет — const upb_MiniTableField field = {6, 10, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3197 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3199 Возвращает ret
```

<a id="sym-1887564"></a>

## google_protobuf_MethodDescriptorProto_has_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3201 · function

```
UPB_INLINE bool google_protobuf_MethodDescriptorProto_has_server_streaming(const google_protobuf_MethodDescriptorProto * msg)
```

AST · строки 3201–3204

```
3202 Объявляет — const upb_MiniTableField field = {6, 10, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3203 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887565"></a>

## google_protobuf_MethodDescriptorProto_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3206 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_set_name(google_protobuf_MethodDescriptorProto * msg,upb_StringView value)
```

AST · строки 3206–3209

```
3207 Объявляет — const upb_MiniTableField field = {1, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3208 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887566"></a>

## google_protobuf_MethodDescriptorProto_set_input_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3210 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_set_input_type(google_protobuf_MethodDescriptorProto * msg,upb_StringView value)
```

AST · строки 3210–3213

```
3211 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(24, 32), 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3212 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887567"></a>

## google_protobuf_MethodDescriptorProto_set_output_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3214 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_set_output_type(google_protobuf_MethodDescriptorProto * msg,upb_StringView value)
```

AST · строки 3214–3217

```
3215 Объявляет — const upb_MiniTableField field = {3, UPB_SIZE(32, 48), 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3216 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887568"></a>

## google_protobuf_MethodDescriptorProto_set_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3218 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_set_options(google_protobuf_MethodDescriptorProto * msg,google_protobuf_MethodOptions * value)
```

AST · строки 3218–3222

```
3219 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(12, 64), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3220 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__MethodOptions_msg_init)
3221 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887569"></a>

## google_protobuf_MethodDescriptorProto_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3223 · function

```
UPB_INLINE struct google_protobuf_MethodOptions * google_protobuf_MethodDescriptorProto_mutable_options(google_protobuf_MethodDescriptorProto * msg,upb_Arena * arena)
```

AST · строки 3223–3230

```
3224 Объявляет — struct google_protobuf_MethodOptions* sub = (struct google_protobuf_MethodOptions*)google_protobuf_MethodDescriptorProto_options(msg);
3225 Если (sub == NULL)
3226   Записывает в sub значение (struct google_protobuf_MethodOptions*)_upb_Message_New(&google__protobuf__MethodOptions_msg_init, arena)
3227   Если (sub)
3227     Вызывает google_protobuf_MethodDescriptorProto_set_options(msg, sub)
3229 Возвращает sub
```

<a id="sym-1887570"></a>

## google_protobuf_MethodDescriptorProto_set_client_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3231 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_set_client_streaming(google_protobuf_MethodDescriptorProto * msg,bool value)
```

AST · строки 3231–3234

```
3232 Объявляет — const upb_MiniTableField field = {5, 9, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3233 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887571"></a>

## google_protobuf_MethodDescriptorProto_set_server_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3235 · function

```
UPB_INLINE void google_protobuf_MethodDescriptorProto_set_server_streaming(google_protobuf_MethodDescriptorProto * msg,bool value)
```

AST · строки 3235–3238

```
3236 Объявляет — const upb_MiniTableField field = {6, 10, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3237 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887572"></a>

## google_protobuf_FileOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3242 · function

```
UPB_INLINE google_protobuf_FileOptions * google_protobuf_FileOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 3242–3244

```
3243 Возвращает (google_protobuf_FileOptions*)_upb_Message_New(&google__protobuf__FileOptions_msg_init, arena)
```

<a id="sym-1887573"></a>

## google_protobuf_FileOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3245 · function

```
UPB_INLINE google_protobuf_FileOptions * google_protobuf_FileOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 3245–3253

```
3246 Объявляет — google_protobuf_FileOptions* ret = google_protobuf_FileOptions_new(arena);
3247 Если (!ret)
3247   Возвращает NULL
3248 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FileOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
3250   Возвращает NULL
3252 Возвращает ret
```

<a id="sym-1887574"></a>

## google_protobuf_FileOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3254 · function

```
UPB_INLINE google_protobuf_FileOptions * google_protobuf_FileOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 3254–3264

```
3257 Объявляет — google_protobuf_FileOptions* ret = google_protobuf_FileOptions_new(arena);
3258 Если (!ret)
3258   Возвращает NULL
3259 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FileOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
3261   Возвращает NULL
3263 Возвращает ret
```

<a id="sym-1887575"></a>

## google_protobuf_FileOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3265 · function

```
UPB_INLINE char * google_protobuf_FileOptions_serialize(const google_protobuf_FileOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 3265–3269

```
3266 Объявляет — char* ptr;
3267 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FileOptions_msg_init, 0, arena, &ptr, len)
3268 Возвращает ptr
```

<a id="sym-1887576"></a>

## google_protobuf_FileOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3270 · function

```
UPB_INLINE char * google_protobuf_FileOptions_serialize_ex(const google_protobuf_FileOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 3270–3275

```
3272 Объявляет — char* ptr;
3273 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FileOptions_msg_init, options, arena, &ptr, len)
3274 Возвращает ptr
```

<a id="sym-1887577"></a>

## google_protobuf_FileOptions_clear_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3276 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_java_package(google_protobuf_FileOptions * msg)
```

AST · строки 3276–3279

```
3277 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(32, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3278 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887578"></a>

## google_protobuf_FileOptions_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3280 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_java_package(const google_protobuf_FileOptions * msg)
```

AST · строки 3280–3287

```
3281 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3282 Объявляет — upb_StringView ret;
3283 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(32, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3284 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3286 Возвращает ret
```

<a id="sym-1887579"></a>

## google_protobuf_FileOptions_has_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3288 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_java_package(const google_protobuf_FileOptions * msg)
```

AST · строки 3288–3291

```
3289 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(32, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3290 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887580"></a>

## google_protobuf_FileOptions_clear_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3292 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_java_outer_classname(google_protobuf_FileOptions * msg)
```

AST · строки 3292–3295

```
3293 Объявляет — const upb_MiniTableField field = {8, 40, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3294 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887581"></a>

## google_protobuf_FileOptions_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3296 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_java_outer_classname(const google_protobuf_FileOptions * msg)
```

AST · строки 3296–3303

```
3297 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3298 Объявляет — upb_StringView ret;
3299 Объявляет — const upb_MiniTableField field = {8, 40, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3300 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3302 Возвращает ret
```

<a id="sym-1887582"></a>

## google_protobuf_FileOptions_has_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3304 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_java_outer_classname(const google_protobuf_FileOptions * msg)
```

AST · строки 3304–3307

```
3305 Объявляет — const upb_MiniTableField field = {8, 40, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3306 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887583"></a>

## google_protobuf_FileOptions_clear_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3308 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_optimize_for(google_protobuf_FileOptions * msg)
```

AST · строки 3308–3311

```
3309 Объявляет — const upb_MiniTableField field = {9, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
3310 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887584"></a>

## google_protobuf_FileOptions_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3312 · function

```
UPB_INLINE int32_t google_protobuf_FileOptions_optimize_for(const google_protobuf_FileOptions * msg)
```

AST · строки 3312–3319

```
3313 Объявляет — int32_t default_val = 1;
3314 Объявляет — int32_t ret;
3315 Объявляет — const upb_MiniTableField field = {9, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
3316 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3318 Возвращает ret
```

<a id="sym-1887585"></a>

## google_protobuf_FileOptions_has_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3320 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_optimize_for(const google_protobuf_FileOptions * msg)
```

AST · строки 3320–3323

```
3321 Объявляет — const upb_MiniTableField field = {9, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
3322 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887586"></a>

## google_protobuf_FileOptions_clear_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3324 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_java_multiple_files(google_protobuf_FileOptions * msg)
```

AST · строки 3324–3327

```
3325 Объявляет — const upb_MiniTableField field = {10, 11, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3326 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887587"></a>

## google_protobuf_FileOptions_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3328 · function

```
UPB_INLINE bool google_protobuf_FileOptions_java_multiple_files(const google_protobuf_FileOptions * msg)
```

AST · строки 3328–3335

```
3329 Объявляет — bool default_val = false;
3330 Объявляет — bool ret;
3331 Объявляет — const upb_MiniTableField field = {10, 11, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3332 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3334 Возвращает ret
```

<a id="sym-1887588"></a>

## google_protobuf_FileOptions_has_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3336 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_java_multiple_files(const google_protobuf_FileOptions * msg)
```

AST · строки 3336–3339

```
3337 Объявляет — const upb_MiniTableField field = {10, 11, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3338 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887589"></a>

## google_protobuf_FileOptions_clear_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3340 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_go_package(google_protobuf_FileOptions * msg)
```

AST · строки 3340–3343

```
3341 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(48, 56), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3342 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887590"></a>

## google_protobuf_FileOptions_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3344 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_go_package(const google_protobuf_FileOptions * msg)
```

AST · строки 3344–3351

```
3345 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3346 Объявляет — upb_StringView ret;
3347 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(48, 56), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3348 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3350 Возвращает ret
```

<a id="sym-1887591"></a>

## google_protobuf_FileOptions_has_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3352 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_go_package(const google_protobuf_FileOptions * msg)
```

AST · строки 3352–3355

```
3353 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(48, 56), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3354 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887592"></a>

## google_protobuf_FileOptions_clear_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3356 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_cc_generic_services(google_protobuf_FileOptions * msg)
```

AST · строки 3356–3359

```
3357 Объявляет — const upb_MiniTableField field = {16, 12, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3358 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887593"></a>

## google_protobuf_FileOptions_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3360 · function

```
UPB_INLINE bool google_protobuf_FileOptions_cc_generic_services(const google_protobuf_FileOptions * msg)
```

AST · строки 3360–3367

```
3361 Объявляет — bool default_val = false;
3362 Объявляет — bool ret;
3363 Объявляет — const upb_MiniTableField field = {16, 12, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3364 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3366 Возвращает ret
```

<a id="sym-1887594"></a>

## google_protobuf_FileOptions_has_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3368 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_cc_generic_services(const google_protobuf_FileOptions * msg)
```

AST · строки 3368–3371

```
3369 Объявляет — const upb_MiniTableField field = {16, 12, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3370 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887595"></a>

## google_protobuf_FileOptions_clear_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3372 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_java_generic_services(google_protobuf_FileOptions * msg)
```

AST · строки 3372–3375

```
3373 Объявляет — const upb_MiniTableField field = {17, 13, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3374 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887596"></a>

## google_protobuf_FileOptions_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3376 · function

```
UPB_INLINE bool google_protobuf_FileOptions_java_generic_services(const google_protobuf_FileOptions * msg)
```

AST · строки 3376–3383

```
3377 Объявляет — bool default_val = false;
3378 Объявляет — bool ret;
3379 Объявляет — const upb_MiniTableField field = {17, 13, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3380 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3382 Возвращает ret
```

<a id="sym-1887597"></a>

## google_protobuf_FileOptions_has_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3384 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_java_generic_services(const google_protobuf_FileOptions * msg)
```

AST · строки 3384–3387

```
3385 Объявляет — const upb_MiniTableField field = {17, 13, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3386 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887598"></a>

## google_protobuf_FileOptions_clear_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3388 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_py_generic_services(google_protobuf_FileOptions * msg)
```

AST · строки 3388–3391

```
3389 Объявляет — const upb_MiniTableField field = {18, 14, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3390 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887599"></a>

## google_protobuf_FileOptions_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3392 · function

```
UPB_INLINE bool google_protobuf_FileOptions_py_generic_services(const google_protobuf_FileOptions * msg)
```

AST · строки 3392–3399

```
3393 Объявляет — bool default_val = false;
3394 Объявляет — bool ret;
3395 Объявляет — const upb_MiniTableField field = {18, 14, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3396 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3398 Возвращает ret
```

<a id="sym-1887600"></a>

## google_protobuf_FileOptions_has_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3400 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_py_generic_services(const google_protobuf_FileOptions * msg)
```

AST · строки 3400–3403

```
3401 Объявляет — const upb_MiniTableField field = {18, 14, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3402 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887601"></a>

## google_protobuf_FileOptions_clear_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3404 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_java_generate_equals_and_hash(google_protobuf_FileOptions * msg)
```

AST · строки 3404–3407

```
3405 Объявляет — const upb_MiniTableField field = {20, 15, 72, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3406 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887602"></a>

## google_protobuf_FileOptions_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3408 · function

```
UPB_INLINE bool google_protobuf_FileOptions_java_generate_equals_and_hash(const google_protobuf_FileOptions * msg)
```

AST · строки 3408–3415

```
3409 Объявляет — bool default_val = false;
3410 Объявляет — bool ret;
3411 Объявляет — const upb_MiniTableField field = {20, 15, 72, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3412 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3414 Возвращает ret
```

<a id="sym-1887603"></a>

## google_protobuf_FileOptions_has_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3416 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_java_generate_equals_and_hash(const google_protobuf_FileOptions * msg)
```

AST · строки 3416–3419

```
3417 Объявляет — const upb_MiniTableField field = {20, 15, 72, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3418 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887604"></a>

## google_protobuf_FileOptions_clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3420 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_deprecated(google_protobuf_FileOptions * msg)
```

AST · строки 3420–3423

```
3421 Объявляет — const upb_MiniTableField field = {23, 16, 73, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3422 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887605"></a>

## google_protobuf_FileOptions_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3424 · function

```
UPB_INLINE bool google_protobuf_FileOptions_deprecated(const google_protobuf_FileOptions * msg)
```

AST · строки 3424–3431

```
3425 Объявляет — bool default_val = false;
3426 Объявляет — bool ret;
3427 Объявляет — const upb_MiniTableField field = {23, 16, 73, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3428 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3430 Возвращает ret
```

<a id="sym-1887606"></a>

## google_protobuf_FileOptions_has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3432 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_deprecated(const google_protobuf_FileOptions * msg)
```

AST · строки 3432–3435

```
3433 Объявляет — const upb_MiniTableField field = {23, 16, 73, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3434 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887607"></a>

## google_protobuf_FileOptions_clear_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3436 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_java_string_check_utf8(google_protobuf_FileOptions * msg)
```

AST · строки 3436–3439

```
3437 Объявляет — const upb_MiniTableField field = {27, 17, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3438 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887608"></a>

## google_protobuf_FileOptions_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3440 · function

```
UPB_INLINE bool google_protobuf_FileOptions_java_string_check_utf8(const google_protobuf_FileOptions * msg)
```

AST · строки 3440–3447

```
3441 Объявляет — bool default_val = false;
3442 Объявляет — bool ret;
3443 Объявляет — const upb_MiniTableField field = {27, 17, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3444 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3446 Возвращает ret
```

<a id="sym-1887609"></a>

## google_protobuf_FileOptions_has_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3448 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_java_string_check_utf8(const google_protobuf_FileOptions * msg)
```

AST · строки 3448–3451

```
3449 Объявляет — const upb_MiniTableField field = {27, 17, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3450 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887610"></a>

## google_protobuf_FileOptions_clear_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3452 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_cc_enable_arenas(google_protobuf_FileOptions * msg)
```

AST · строки 3452–3455

```
3453 Объявляет — const upb_MiniTableField field = {31, 18, 75, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3454 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887611"></a>

## google_protobuf_FileOptions_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3456 · function

```
UPB_INLINE bool google_protobuf_FileOptions_cc_enable_arenas(const google_protobuf_FileOptions * msg)
```

AST · строки 3456–3463

```
3457 Объявляет — bool default_val = true;
3458 Объявляет — bool ret;
3459 Объявляет — const upb_MiniTableField field = {31, 18, 75, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3460 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3462 Возвращает ret
```

<a id="sym-1887612"></a>

## google_protobuf_FileOptions_has_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3464 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_cc_enable_arenas(const google_protobuf_FileOptions * msg)
```

AST · строки 3464–3467

```
3465 Объявляет — const upb_MiniTableField field = {31, 18, 75, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3466 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887613"></a>

## google_protobuf_FileOptions_clear_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3468 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_objc_class_prefix(google_protobuf_FileOptions * msg)
```

AST · строки 3468–3471

```
3469 Объявляет — const upb_MiniTableField field = {36, UPB_SIZE(56, 72), 76, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3470 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887614"></a>

## google_protobuf_FileOptions_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3472 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_objc_class_prefix(const google_protobuf_FileOptions * msg)
```

AST · строки 3472–3479

```
3473 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3474 Объявляет — upb_StringView ret;
3475 Объявляет — const upb_MiniTableField field = {36, UPB_SIZE(56, 72), 76, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3476 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3478 Возвращает ret
```

<a id="sym-1887615"></a>

## google_protobuf_FileOptions_has_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3480 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_objc_class_prefix(const google_protobuf_FileOptions * msg)
```

AST · строки 3480–3483

```
3481 Объявляет — const upb_MiniTableField field = {36, UPB_SIZE(56, 72), 76, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3482 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887616"></a>

## google_protobuf_FileOptions_clear_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3484 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_csharp_namespace(google_protobuf_FileOptions * msg)
```

AST · строки 3484–3487

```
3485 Объявляет — const upb_MiniTableField field = {37, UPB_SIZE(64, 88), 77, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3486 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887617"></a>

## google_protobuf_FileOptions_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3488 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_csharp_namespace(const google_protobuf_FileOptions * msg)
```

AST · строки 3488–3495

```
3489 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3490 Объявляет — upb_StringView ret;
3491 Объявляет — const upb_MiniTableField field = {37, UPB_SIZE(64, 88), 77, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3492 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3494 Возвращает ret
```

<a id="sym-1887618"></a>

## google_protobuf_FileOptions_has_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3496 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_csharp_namespace(const google_protobuf_FileOptions * msg)
```

AST · строки 3496–3499

```
3497 Объявляет — const upb_MiniTableField field = {37, UPB_SIZE(64, 88), 77, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3498 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887619"></a>

## google_protobuf_FileOptions_clear_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3500 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_swift_prefix(google_protobuf_FileOptions * msg)
```

AST · строки 3500–3503

```
3501 Объявляет — const upb_MiniTableField field = {39, UPB_SIZE(72, 104), 78, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3502 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887620"></a>

## google_protobuf_FileOptions_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3504 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_swift_prefix(const google_protobuf_FileOptions * msg)
```

AST · строки 3504–3511

```
3505 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3506 Объявляет — upb_StringView ret;
3507 Объявляет — const upb_MiniTableField field = {39, UPB_SIZE(72, 104), 78, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3508 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3510 Возвращает ret
```

<a id="sym-1887621"></a>

## google_protobuf_FileOptions_has_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3512 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_swift_prefix(const google_protobuf_FileOptions * msg)
```

AST · строки 3512–3515

```
3513 Объявляет — const upb_MiniTableField field = {39, UPB_SIZE(72, 104), 78, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3514 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887622"></a>

## google_protobuf_FileOptions_clear_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3516 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_php_class_prefix(google_protobuf_FileOptions * msg)
```

AST · строки 3516–3519

```
3517 Объявляет — const upb_MiniTableField field = {40, UPB_SIZE(80, 120), 79, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3518 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887623"></a>

## google_protobuf_FileOptions_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3520 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_php_class_prefix(const google_protobuf_FileOptions * msg)
```

AST · строки 3520–3527

```
3521 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3522 Объявляет — upb_StringView ret;
3523 Объявляет — const upb_MiniTableField field = {40, UPB_SIZE(80, 120), 79, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3524 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3526 Возвращает ret
```

<a id="sym-1887624"></a>

## google_protobuf_FileOptions_has_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3528 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_php_class_prefix(const google_protobuf_FileOptions * msg)
```

AST · строки 3528–3531

```
3529 Объявляет — const upb_MiniTableField field = {40, UPB_SIZE(80, 120), 79, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3530 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887625"></a>

## google_protobuf_FileOptions_clear_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3532 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_php_namespace(google_protobuf_FileOptions * msg)
```

AST · строки 3532–3535

```
3533 Объявляет — const upb_MiniTableField field = {41, UPB_SIZE(88, 136), 80, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3534 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887626"></a>

## google_protobuf_FileOptions_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3536 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_php_namespace(const google_protobuf_FileOptions * msg)
```

AST · строки 3536–3543

```
3537 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3538 Объявляет — upb_StringView ret;
3539 Объявляет — const upb_MiniTableField field = {41, UPB_SIZE(88, 136), 80, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3540 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3542 Возвращает ret
```

<a id="sym-1887627"></a>

## google_protobuf_FileOptions_has_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3544 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_php_namespace(const google_protobuf_FileOptions * msg)
```

AST · строки 3544–3547

```
3545 Объявляет — const upb_MiniTableField field = {41, UPB_SIZE(88, 136), 80, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3546 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887628"></a>

## google_protobuf_FileOptions_clear_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3548 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_php_metadata_namespace(google_protobuf_FileOptions * msg)
```

AST · строки 3548–3551

```
3549 Объявляет — const upb_MiniTableField field = {44, UPB_SIZE(96, 152), 81, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3550 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887629"></a>

## google_protobuf_FileOptions_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3552 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_php_metadata_namespace(const google_protobuf_FileOptions * msg)
```

AST · строки 3552–3559

```
3553 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3554 Объявляет — upb_StringView ret;
3555 Объявляет — const upb_MiniTableField field = {44, UPB_SIZE(96, 152), 81, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3556 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3558 Возвращает ret
```

<a id="sym-1887630"></a>

## google_protobuf_FileOptions_has_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3560 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_php_metadata_namespace(const google_protobuf_FileOptions * msg)
```

AST · строки 3560–3563

```
3561 Объявляет — const upb_MiniTableField field = {44, UPB_SIZE(96, 152), 81, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3562 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887631"></a>

## google_protobuf_FileOptions_clear_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3564 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_ruby_package(google_protobuf_FileOptions * msg)
```

AST · строки 3564–3567

```
3565 Объявляет — const upb_MiniTableField field = {45, UPB_SIZE(104, 168), 82, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3566 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887632"></a>

## google_protobuf_FileOptions_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3568 · function

```
UPB_INLINE upb_StringView google_protobuf_FileOptions_ruby_package(const google_protobuf_FileOptions * msg)
```

AST · строки 3568–3575

```
3569 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
3570 Объявляет — upb_StringView ret;
3571 Объявляет — const upb_MiniTableField field = {45, UPB_SIZE(104, 168), 82, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3572 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3574 Возвращает ret
```

<a id="sym-1887633"></a>

## google_protobuf_FileOptions_has_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3576 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_ruby_package(const google_protobuf_FileOptions * msg)
```

AST · строки 3576–3579

```
3577 Объявляет — const upb_MiniTableField field = {45, UPB_SIZE(104, 168), 82, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3578 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887634"></a>

## google_protobuf_FileOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3580 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_features(google_protobuf_FileOptions * msg)
```

AST · строки 3580–3583

```
3581 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(24, 184), 83, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3582 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887635"></a>

## google_protobuf_FileOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3584 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_FileOptions_features(const google_protobuf_FileOptions * msg)
```

Границы Ctags · строки 3584–3592

```
3585 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
3586 Объявляет — const google_protobuf_FeatureSet* ret;
3587 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(24, 184), 83, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3588 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
3589 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3591 Возвращает ret
```

<a id="sym-1887636"></a>

## google_protobuf_FileOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3593 · function

```
UPB_INLINE bool google_protobuf_FileOptions_has_features(const google_protobuf_FileOptions * msg)
```

AST · строки 3593–3596

```
3594 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(24, 184), 83, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3595 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887637"></a>

## google_protobuf_FileOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3597 · function

```
UPB_INLINE void google_protobuf_FileOptions_clear_uninterpreted_option(google_protobuf_FileOptions * msg)
```

AST · строки 3597–3600

```
3598 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(28, 192), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3599 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887638"></a>

## google_protobuf_FileOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3601 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_FileOptions_uninterpreted_option(const google_protobuf_FileOptions * msg,size_t * size)
```

Границы Ctags · строки 3601–3612

```
3602 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(28, 192), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3603 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3604 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
3605 Если (arr)
3606   Если (size)
3606     Записывает в *size значение arr->UPB_PRIVATE(size)
3607   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
3608 Иначе
3609   Если (size)
3609     Записывает в *size значение 0
3610   Возвращает NULL
```

<a id="sym-1887639"></a>

## _google_protobuf_FileOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3613 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FileOptions_uninterpreted_option_upb_array(const google_protobuf_FileOptions * msg,size_t * size)
```

AST · строки 3613–3621

```
3614 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(28, 192), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3615 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3616 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
3617 Если (size)
3618   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
3620 Возвращает arr
```

<a id="sym-1887640"></a>

## _google_protobuf_FileOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3622 · function

```
UPB_INLINE upb_Array * _google_protobuf_FileOptions_uninterpreted_option_mutable_upb_array(google_protobuf_FileOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 3622–3631

```
3623 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(28, 192), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3624 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3625 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
3627 Если (size)
3628   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
3630 Возвращает arr
```

<a id="sym-1887641"></a>

## google_protobuf_FileOptions_set_java_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3633 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_java_package(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3633–3636

```
3634 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(32, 24), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3635 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887642"></a>

## google_protobuf_FileOptions_set_java_outer_classname

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3637 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_java_outer_classname(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3637–3640

```
3638 Объявляет — const upb_MiniTableField field = {8, 40, 65, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3639 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887643"></a>

## google_protobuf_FileOptions_set_optimize_for

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3641 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_optimize_for(google_protobuf_FileOptions * msg,int32_t value)
```

AST · строки 3641–3644

```
3642 Объявляет — const upb_MiniTableField field = {9, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
3643 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887644"></a>

## google_protobuf_FileOptions_set_java_multiple_files

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3645 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_java_multiple_files(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3645–3648

```
3646 Объявляет — const upb_MiniTableField field = {10, 11, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3647 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887645"></a>

## google_protobuf_FileOptions_set_go_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3649 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_go_package(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3649–3652

```
3650 Объявляет — const upb_MiniTableField field = {11, UPB_SIZE(48, 56), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3651 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887646"></a>

## google_protobuf_FileOptions_set_cc_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3653 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_cc_generic_services(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3653–3656

```
3654 Объявляет — const upb_MiniTableField field = {16, 12, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3655 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887647"></a>

## google_protobuf_FileOptions_set_java_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3657 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_java_generic_services(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3657–3660

```
3658 Объявляет — const upb_MiniTableField field = {17, 13, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3659 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887648"></a>

## google_protobuf_FileOptions_set_py_generic_services

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3661 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_py_generic_services(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3661–3664

```
3662 Объявляет — const upb_MiniTableField field = {18, 14, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3663 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887649"></a>

## google_protobuf_FileOptions_set_java_generate_equals_and_hash

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3665 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_java_generate_equals_and_hash(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3665–3668

```
3666 Объявляет — const upb_MiniTableField field = {20, 15, 72, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3667 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887650"></a>

## google_protobuf_FileOptions_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3669 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_deprecated(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3669–3672

```
3670 Объявляет — const upb_MiniTableField field = {23, 16, 73, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3671 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887651"></a>

## google_protobuf_FileOptions_set_java_string_check_utf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3673 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_java_string_check_utf8(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3673–3676

```
3674 Объявляет — const upb_MiniTableField field = {27, 17, 74, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3675 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887652"></a>

## google_protobuf_FileOptions_set_cc_enable_arenas

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3677 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_cc_enable_arenas(google_protobuf_FileOptions * msg,bool value)
```

AST · строки 3677–3680

```
3678 Объявляет — const upb_MiniTableField field = {31, 18, 75, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3679 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887653"></a>

## google_protobuf_FileOptions_set_objc_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3681 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_objc_class_prefix(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3681–3684

```
3682 Объявляет — const upb_MiniTableField field = {36, UPB_SIZE(56, 72), 76, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3683 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887654"></a>

## google_protobuf_FileOptions_set_csharp_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3685 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_csharp_namespace(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3685–3688

```
3686 Объявляет — const upb_MiniTableField field = {37, UPB_SIZE(64, 88), 77, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3687 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887655"></a>

## google_protobuf_FileOptions_set_swift_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3689 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_swift_prefix(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3689–3692

```
3690 Объявляет — const upb_MiniTableField field = {39, UPB_SIZE(72, 104), 78, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3691 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887656"></a>

## google_protobuf_FileOptions_set_php_class_prefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3693 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_php_class_prefix(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3693–3696

```
3694 Объявляет — const upb_MiniTableField field = {40, UPB_SIZE(80, 120), 79, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3695 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887657"></a>

## google_protobuf_FileOptions_set_php_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3697 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_php_namespace(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3697–3700

```
3698 Объявляет — const upb_MiniTableField field = {41, UPB_SIZE(88, 136), 80, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3699 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887658"></a>

## google_protobuf_FileOptions_set_php_metadata_namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3701 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_php_metadata_namespace(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3701–3704

```
3702 Объявляет — const upb_MiniTableField field = {44, UPB_SIZE(96, 152), 81, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3703 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887659"></a>

## google_protobuf_FileOptions_set_ruby_package

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3705 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_ruby_package(google_protobuf_FileOptions * msg,upb_StringView value)
```

AST · строки 3705–3708

```
3706 Объявляет — const upb_MiniTableField field = {45, UPB_SIZE(104, 168), 82, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
3707 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887660"></a>

## google_protobuf_FileOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3709 · function

```
UPB_INLINE void google_protobuf_FileOptions_set_features(google_protobuf_FileOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 3709–3713

```
3710 Объявляет — const upb_MiniTableField field = {50, UPB_SIZE(24, 184), 83, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3711 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
3712 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887661"></a>

## google_protobuf_FileOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3714 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_FileOptions_mutable_features(google_protobuf_FileOptions * msg,upb_Arena * arena)
```

AST · строки 3714–3721

```
3715 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_FileOptions_features(msg);
3716 Если (sub == NULL)
3717   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
3718   Если (sub)
3718     Вызывает google_protobuf_FileOptions_set_features(msg, sub)
3720 Возвращает sub
```

<a id="sym-1887662"></a>

## google_protobuf_FileOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3722 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_FileOptions_mutable_uninterpreted_option(google_protobuf_FileOptions * msg,size_t * size)
```

Границы Ctags · строки 3722–3733

```
3723 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(28, 192), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3724 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3725 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
3726 Если (arr)
3727   Если (size)
3727     Записывает в *size значение arr->UPB_PRIVATE(size)
3728   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
3729 Иначе
3730   Если (size)
3730     Записывает в *size значение 0
3731   Возвращает NULL
```

<a id="sym-1887663"></a>

## google_protobuf_FileOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3734 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_FileOptions_resize_uninterpreted_option(google_protobuf_FileOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 3734–3738

```
3735 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(28, 192), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3736 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887664"></a>

## google_protobuf_FileOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3739 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_FileOptions_add_uninterpreted_option(google_protobuf_FileOptions * msg,upb_Arena * arena)
```

AST · строки 3739–3753

```
3740 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(28, 192), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3741 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3742 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
3744 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
3746   Возвращает NULL
3748 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
3749 Если (!arr || !sub)
3749   Возвращает NULL
3750 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
3752 Возвращает sub
```

<a id="sym-1887665"></a>

## google_protobuf_MessageOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3757 · function

```
UPB_INLINE google_protobuf_MessageOptions * google_protobuf_MessageOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 3757–3759

```
3758 Возвращает (google_protobuf_MessageOptions*)_upb_Message_New(&google__protobuf__MessageOptions_msg_init, arena)
```

<a id="sym-1887666"></a>

## google_protobuf_MessageOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3760 · function

```
UPB_INLINE google_protobuf_MessageOptions * google_protobuf_MessageOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 3760–3768

```
3761 Объявляет — google_protobuf_MessageOptions* ret = google_protobuf_MessageOptions_new(arena);
3762 Если (!ret)
3762   Возвращает NULL
3763 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__MessageOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
3765   Возвращает NULL
3767 Возвращает ret
```

<a id="sym-1887667"></a>

## google_protobuf_MessageOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3769 · function

```
UPB_INLINE google_protobuf_MessageOptions * google_protobuf_MessageOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 3769–3779

```
3772 Объявляет — google_protobuf_MessageOptions* ret = google_protobuf_MessageOptions_new(arena);
3773 Если (!ret)
3773   Возвращает NULL
3774 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__MessageOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
3776   Возвращает NULL
3778 Возвращает ret
```

<a id="sym-1887668"></a>

## google_protobuf_MessageOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3780 · function

```
UPB_INLINE char * google_protobuf_MessageOptions_serialize(const google_protobuf_MessageOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 3780–3784

```
3781 Объявляет — char* ptr;
3782 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__MessageOptions_msg_init, 0, arena, &ptr, len)
3783 Возвращает ptr
```

<a id="sym-1887669"></a>

## google_protobuf_MessageOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3785 · function

```
UPB_INLINE char * google_protobuf_MessageOptions_serialize_ex(const google_protobuf_MessageOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 3785–3790

```
3787 Объявляет — char* ptr;
3788 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__MessageOptions_msg_init, options, arena, &ptr, len)
3789 Возвращает ptr
```

<a id="sym-1887670"></a>

## google_protobuf_MessageOptions_clear_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3791 · function

```
UPB_INLINE void google_protobuf_MessageOptions_clear_message_set_wire_format(google_protobuf_MessageOptions * msg)
```

AST · строки 3791–3794

```
3792 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3793 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887671"></a>

## google_protobuf_MessageOptions_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3795 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_message_set_wire_format(const google_protobuf_MessageOptions * msg)
```

AST · строки 3795–3802

```
3796 Объявляет — bool default_val = false;
3797 Объявляет — bool ret;
3798 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3799 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3801 Возвращает ret
```

<a id="sym-1887672"></a>

## google_protobuf_MessageOptions_has_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3803 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_has_message_set_wire_format(const google_protobuf_MessageOptions * msg)
```

AST · строки 3803–3806

```
3804 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3805 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887673"></a>

## google_protobuf_MessageOptions_clear_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3807 · function

```
UPB_INLINE void google_protobuf_MessageOptions_clear_no_standard_descriptor_accessor(google_protobuf_MessageOptions * msg)
```

AST · строки 3807–3810

```
3808 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3809 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887674"></a>

## google_protobuf_MessageOptions_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3811 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_no_standard_descriptor_accessor(const google_protobuf_MessageOptions * msg)
```

AST · строки 3811–3818

```
3812 Объявляет — bool default_val = false;
3813 Объявляет — bool ret;
3814 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3815 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3817 Возвращает ret
```

<a id="sym-1887675"></a>

## google_protobuf_MessageOptions_has_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3819 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_has_no_standard_descriptor_accessor(const google_protobuf_MessageOptions * msg)
```

AST · строки 3819–3822

```
3820 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3821 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887676"></a>

## google_protobuf_MessageOptions_clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3823 · function

```
UPB_INLINE void google_protobuf_MessageOptions_clear_deprecated(google_protobuf_MessageOptions * msg)
```

AST · строки 3823–3826

```
3824 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3825 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887677"></a>

## google_protobuf_MessageOptions_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3827 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_deprecated(const google_protobuf_MessageOptions * msg)
```

AST · строки 3827–3834

```
3828 Объявляет — bool default_val = false;
3829 Объявляет — bool ret;
3830 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3831 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3833 Возвращает ret
```

<a id="sym-1887678"></a>

## google_protobuf_MessageOptions_has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3835 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_has_deprecated(const google_protobuf_MessageOptions * msg)
```

AST · строки 3835–3838

```
3836 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3837 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887679"></a>

## google_protobuf_MessageOptions_clear_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3839 · function

```
UPB_INLINE void google_protobuf_MessageOptions_clear_map_entry(google_protobuf_MessageOptions * msg)
```

AST · строки 3839–3842

```
3840 Объявляет — const upb_MiniTableField field = {7, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3841 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887680"></a>

## google_protobuf_MessageOptions_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3843 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_map_entry(const google_protobuf_MessageOptions * msg)
```

AST · строки 3843–3850

```
3844 Объявляет — bool default_val = false;
3845 Объявляет — bool ret;
3846 Объявляет — const upb_MiniTableField field = {7, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3847 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3849 Возвращает ret
```

<a id="sym-1887681"></a>

## google_protobuf_MessageOptions_has_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3851 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_has_map_entry(const google_protobuf_MessageOptions * msg)
```

AST · строки 3851–3854

```
3852 Объявляет — const upb_MiniTableField field = {7, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3853 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887682"></a>

## google_protobuf_MessageOptions_clear_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3855 · function

```
UPB_INLINE void google_protobuf_MessageOptions_clear_deprecated_legacy_json_field_conflicts(google_protobuf_MessageOptions * msg)
```

AST · строки 3855–3858

```
3856 Объявляет — const upb_MiniTableField field = {11, 13, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3857 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887683"></a>

## google_protobuf_MessageOptions_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3859 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_deprecated_legacy_json_field_conflicts(const google_protobuf_MessageOptions * msg)
```

AST · строки 3859–3866

```
3860 Объявляет — bool default_val = false;
3861 Объявляет — bool ret;
3862 Объявляет — const upb_MiniTableField field = {11, 13, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3863 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3865 Возвращает ret
```

<a id="sym-1887684"></a>

## google_protobuf_MessageOptions_has_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3867 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_has_deprecated_legacy_json_field_conflicts(const google_protobuf_MessageOptions * msg)
```

AST · строки 3867–3870

```
3868 Объявляет — const upb_MiniTableField field = {11, 13, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3869 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887685"></a>

## google_protobuf_MessageOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3871 · function

```
UPB_INLINE void google_protobuf_MessageOptions_clear_features(google_protobuf_MessageOptions * msg)
```

AST · строки 3871–3874

```
3872 Объявляет — const upb_MiniTableField field = {12, 16, 69, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3873 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887686"></a>

## google_protobuf_MessageOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3875 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_MessageOptions_features(const google_protobuf_MessageOptions * msg)
```

Границы Ctags · строки 3875–3883

```
3876 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
3877 Объявляет — const google_protobuf_FeatureSet* ret;
3878 Объявляет — const upb_MiniTableField field = {12, 16, 69, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3879 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
3880 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
3882 Возвращает ret
```

<a id="sym-1887687"></a>

## google_protobuf_MessageOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3884 · function

```
UPB_INLINE bool google_protobuf_MessageOptions_has_features(const google_protobuf_MessageOptions * msg)
```

AST · строки 3884–3887

```
3885 Объявляет — const upb_MiniTableField field = {12, 16, 69, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3886 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887688"></a>

## google_protobuf_MessageOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3888 · function

```
UPB_INLINE void google_protobuf_MessageOptions_clear_uninterpreted_option(google_protobuf_MessageOptions * msg)
```

AST · строки 3888–3891

```
3889 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3890 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887689"></a>

## google_protobuf_MessageOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3892 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_MessageOptions_uninterpreted_option(const google_protobuf_MessageOptions * msg,size_t * size)
```

Границы Ctags · строки 3892–3903

```
3893 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3894 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3895 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
3896 Если (arr)
3897   Если (size)
3897     Записывает в *size значение arr->UPB_PRIVATE(size)
3898   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
3899 Иначе
3900   Если (size)
3900     Записывает в *size значение 0
3901   Возвращает NULL
```

<a id="sym-1887690"></a>

## _google_protobuf_MessageOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3904 · function

```
UPB_INLINE const upb_Array * _google_protobuf_MessageOptions_uninterpreted_option_upb_array(const google_protobuf_MessageOptions * msg,size_t * size)
```

AST · строки 3904–3912

```
3905 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3906 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3907 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
3908 Если (size)
3909   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
3911 Возвращает arr
```

<a id="sym-1887691"></a>

## _google_protobuf_MessageOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3913 · function

```
UPB_INLINE upb_Array * _google_protobuf_MessageOptions_uninterpreted_option_mutable_upb_array(google_protobuf_MessageOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 3913–3922

```
3914 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3915 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3916 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
3918 Если (size)
3919   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
3921 Возвращает arr
```

<a id="sym-1887692"></a>

## google_protobuf_MessageOptions_set_message_set_wire_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3924 · function

```
UPB_INLINE void google_protobuf_MessageOptions_set_message_set_wire_format(google_protobuf_MessageOptions * msg,bool value)
```

AST · строки 3924–3927

```
3925 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3926 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887693"></a>

## google_protobuf_MessageOptions_set_no_standard_descriptor_accessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3928 · function

```
UPB_INLINE void google_protobuf_MessageOptions_set_no_standard_descriptor_accessor(google_protobuf_MessageOptions * msg,bool value)
```

AST · строки 3928–3931

```
3929 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3930 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887694"></a>

## google_protobuf_MessageOptions_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3932 · function

```
UPB_INLINE void google_protobuf_MessageOptions_set_deprecated(google_protobuf_MessageOptions * msg,bool value)
```

AST · строки 3932–3935

```
3933 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3934 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887695"></a>

## google_protobuf_MessageOptions_set_map_entry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3936 · function

```
UPB_INLINE void google_protobuf_MessageOptions_set_map_entry(google_protobuf_MessageOptions * msg,bool value)
```

AST · строки 3936–3939

```
3937 Объявляет — const upb_MiniTableField field = {7, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3938 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887696"></a>

## google_protobuf_MessageOptions_set_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3940 · function

```
UPB_INLINE void google_protobuf_MessageOptions_set_deprecated_legacy_json_field_conflicts(google_protobuf_MessageOptions * msg,bool value)
```

AST · строки 3940–3943

```
3941 Объявляет — const upb_MiniTableField field = {11, 13, 68, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
3942 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887697"></a>

## google_protobuf_MessageOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3944 · function

```
UPB_INLINE void google_protobuf_MessageOptions_set_features(google_protobuf_MessageOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 3944–3948

```
3945 Объявляет — const upb_MiniTableField field = {12, 16, 69, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3946 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
3947 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887698"></a>

## google_protobuf_MessageOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3949 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_MessageOptions_mutable_features(google_protobuf_MessageOptions * msg,upb_Arena * arena)
```

AST · строки 3949–3956

```
3950 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_MessageOptions_features(msg);
3951 Если (sub == NULL)
3952   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
3953   Если (sub)
3953     Вызывает google_protobuf_MessageOptions_set_features(msg, sub)
3955 Возвращает sub
```

<a id="sym-1887699"></a>

## google_protobuf_MessageOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3957 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_MessageOptions_mutable_uninterpreted_option(google_protobuf_MessageOptions * msg,size_t * size)
```

Границы Ctags · строки 3957–3968

```
3958 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3959 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3960 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
3961 Если (arr)
3962   Если (size)
3962     Записывает в *size значение arr->UPB_PRIVATE(size)
3963   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
3964 Иначе
3965   Если (size)
3965     Записывает в *size значение 0
3966   Возвращает NULL
```

<a id="sym-1887700"></a>

## google_protobuf_MessageOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3969 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_MessageOptions_resize_uninterpreted_option(google_protobuf_MessageOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 3969–3973

```
3970 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3971 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887701"></a>

## google_protobuf_MessageOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3974 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_MessageOptions_add_uninterpreted_option(google_protobuf_MessageOptions * msg,upb_Arena * arena)
```

AST · строки 3974–3988

```
3975 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
3976 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
3977 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
3979 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
3981   Возвращает NULL
3983 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
3984 Если (!arr || !sub)
3984   Возвращает NULL
3985 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
3987 Возвращает sub
```

<a id="sym-1887702"></a>

## google_protobuf_FieldOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3992 · function

```
UPB_INLINE google_protobuf_FieldOptions * google_protobuf_FieldOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 3992–3994

```
3993 Возвращает (google_protobuf_FieldOptions*)_upb_Message_New(&google__protobuf__FieldOptions_msg_init, arena)
```

<a id="sym-1887703"></a>

## google_protobuf_FieldOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 3995 · function

```
UPB_INLINE google_protobuf_FieldOptions * google_protobuf_FieldOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 3995–4003

```
3996 Объявляет — google_protobuf_FieldOptions* ret = google_protobuf_FieldOptions_new(arena);
3997 Если (!ret)
3997   Возвращает NULL
3998 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
4000   Возвращает NULL
4002 Возвращает ret
```

<a id="sym-1887704"></a>

## google_protobuf_FieldOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4004 · function

```
UPB_INLINE google_protobuf_FieldOptions * google_protobuf_FieldOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 4004–4014

```
4007 Объявляет — google_protobuf_FieldOptions* ret = google_protobuf_FieldOptions_new(arena);
4008 Если (!ret)
4008   Возвращает NULL
4009 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
4011   Возвращает NULL
4013 Возвращает ret
```

<a id="sym-1887705"></a>

## google_protobuf_FieldOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4015 · function

```
UPB_INLINE char * google_protobuf_FieldOptions_serialize(const google_protobuf_FieldOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 4015–4019

```
4016 Объявляет — char* ptr;
4017 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldOptions_msg_init, 0, arena, &ptr, len)
4018 Возвращает ptr
```

<a id="sym-1887706"></a>

## google_protobuf_FieldOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4020 · function

```
UPB_INLINE char * google_protobuf_FieldOptions_serialize_ex(const google_protobuf_FieldOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 4020–4025

```
4022 Объявляет — char* ptr;
4023 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldOptions_msg_init, options, arena, &ptr, len)
4024 Возвращает ptr
```

<a id="sym-1887707"></a>

## google_protobuf_FieldOptions_clear_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4026 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_ctype(google_protobuf_FieldOptions * msg)
```

AST · строки 4026–4029

```
4027 Объявляет — const upb_MiniTableField field = {1, 16, 64, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4028 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887708"></a>

## google_protobuf_FieldOptions_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4030 · function

```
UPB_INLINE int32_t google_protobuf_FieldOptions_ctype(const google_protobuf_FieldOptions * msg)
```

AST · строки 4030–4037

```
4031 Объявляет — int32_t default_val = 0;
4032 Объявляет — int32_t ret;
4033 Объявляет — const upb_MiniTableField field = {1, 16, 64, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4034 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4036 Возвращает ret
```

<a id="sym-1887709"></a>

## google_protobuf_FieldOptions_has_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4038 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_ctype(const google_protobuf_FieldOptions * msg)
```

AST · строки 4038–4041

```
4039 Объявляет — const upb_MiniTableField field = {1, 16, 64, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4040 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887710"></a>

## google_protobuf_FieldOptions_clear_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4042 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_packed(google_protobuf_FieldOptions * msg)
```

AST · строки 4042–4045

```
4043 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4044 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887711"></a>

## google_protobuf_FieldOptions_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4046 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_packed(const google_protobuf_FieldOptions * msg)
```

AST · строки 4046–4053

```
4047 Объявляет — bool default_val = false;
4048 Объявляет — bool ret;
4049 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4050 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4052 Возвращает ret
```

<a id="sym-1887712"></a>

## google_protobuf_FieldOptions_has_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4054 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_packed(const google_protobuf_FieldOptions * msg)
```

AST · строки 4054–4057

```
4055 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4056 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887713"></a>

## google_protobuf_FieldOptions_clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4058 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_deprecated(google_protobuf_FieldOptions * msg)
```

AST · строки 4058–4061

```
4059 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4060 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887714"></a>

## google_protobuf_FieldOptions_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4062 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_deprecated(const google_protobuf_FieldOptions * msg)
```

AST · строки 4062–4069

```
4063 Объявляет — bool default_val = false;
4064 Объявляет — bool ret;
4065 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4066 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4068 Возвращает ret
```

<a id="sym-1887715"></a>

## google_protobuf_FieldOptions_has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4070 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_deprecated(const google_protobuf_FieldOptions * msg)
```

AST · строки 4070–4073

```
4071 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4072 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887716"></a>

## google_protobuf_FieldOptions_clear_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4074 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_lazy(google_protobuf_FieldOptions * msg)
```

AST · строки 4074–4077

```
4075 Объявляет — const upb_MiniTableField field = {5, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4076 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887717"></a>

## google_protobuf_FieldOptions_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4078 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_lazy(const google_protobuf_FieldOptions * msg)
```

AST · строки 4078–4085

```
4079 Объявляет — bool default_val = false;
4080 Объявляет — bool ret;
4081 Объявляет — const upb_MiniTableField field = {5, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4082 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4084 Возвращает ret
```

<a id="sym-1887718"></a>

## google_protobuf_FieldOptions_has_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4086 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_lazy(const google_protobuf_FieldOptions * msg)
```

AST · строки 4086–4089

```
4087 Объявляет — const upb_MiniTableField field = {5, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4088 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887719"></a>

## google_protobuf_FieldOptions_clear_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4090 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_jstype(google_protobuf_FieldOptions * msg)
```

AST · строки 4090–4093

```
4091 Объявляет — const upb_MiniTableField field = {6, 20, 68, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4092 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887720"></a>

## google_protobuf_FieldOptions_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4094 · function

```
UPB_INLINE int32_t google_protobuf_FieldOptions_jstype(const google_protobuf_FieldOptions * msg)
```

AST · строки 4094–4101

```
4095 Объявляет — int32_t default_val = 0;
4096 Объявляет — int32_t ret;
4097 Объявляет — const upb_MiniTableField field = {6, 20, 68, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4098 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4100 Возвращает ret
```

<a id="sym-1887721"></a>

## google_protobuf_FieldOptions_has_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4102 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_jstype(const google_protobuf_FieldOptions * msg)
```

AST · строки 4102–4105

```
4103 Объявляет — const upb_MiniTableField field = {6, 20, 68, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4104 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887722"></a>

## google_protobuf_FieldOptions_clear_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4106 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_weak(google_protobuf_FieldOptions * msg)
```

AST · строки 4106–4109

```
4107 Объявляет — const upb_MiniTableField field = {10, 13, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4108 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887723"></a>

## google_protobuf_FieldOptions_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4110 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_weak(const google_protobuf_FieldOptions * msg)
```

AST · строки 4110–4117

```
4111 Объявляет — bool default_val = false;
4112 Объявляет — bool ret;
4113 Объявляет — const upb_MiniTableField field = {10, 13, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4114 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4116 Возвращает ret
```

<a id="sym-1887724"></a>

## google_protobuf_FieldOptions_has_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4118 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_weak(const google_protobuf_FieldOptions * msg)
```

AST · строки 4118–4121

```
4119 Объявляет — const upb_MiniTableField field = {10, 13, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4120 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887725"></a>

## google_protobuf_FieldOptions_clear_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4122 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_unverified_lazy(google_protobuf_FieldOptions * msg)
```

AST · строки 4122–4125

```
4123 Объявляет — const upb_MiniTableField field = {15, 14, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4124 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887726"></a>

## google_protobuf_FieldOptions_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4126 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_unverified_lazy(const google_protobuf_FieldOptions * msg)
```

AST · строки 4126–4133

```
4127 Объявляет — bool default_val = false;
4128 Объявляет — bool ret;
4129 Объявляет — const upb_MiniTableField field = {15, 14, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4130 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4132 Возвращает ret
```

<a id="sym-1887727"></a>

## google_protobuf_FieldOptions_has_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4134 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_unverified_lazy(const google_protobuf_FieldOptions * msg)
```

AST · строки 4134–4137

```
4135 Объявляет — const upb_MiniTableField field = {15, 14, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4136 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887728"></a>

## google_protobuf_FieldOptions_clear_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4138 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_debug_redact(google_protobuf_FieldOptions * msg)
```

AST · строки 4138–4141

```
4139 Объявляет — const upb_MiniTableField field = {16, 15, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4140 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887729"></a>

## google_protobuf_FieldOptions_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4142 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_debug_redact(const google_protobuf_FieldOptions * msg)
```

AST · строки 4142–4149

```
4143 Объявляет — bool default_val = false;
4144 Объявляет — bool ret;
4145 Объявляет — const upb_MiniTableField field = {16, 15, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4146 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4148 Возвращает ret
```

<a id="sym-1887730"></a>

## google_protobuf_FieldOptions_has_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4150 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_debug_redact(const google_protobuf_FieldOptions * msg)
```

AST · строки 4150–4153

```
4151 Объявляет — const upb_MiniTableField field = {16, 15, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4152 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887731"></a>

## google_protobuf_FieldOptions_clear_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4154 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_retention(google_protobuf_FieldOptions * msg)
```

AST · строки 4154–4157

```
4155 Объявляет — const upb_MiniTableField field = {17, 24, 72, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4156 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887732"></a>

## google_protobuf_FieldOptions_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4158 · function

```
UPB_INLINE int32_t google_protobuf_FieldOptions_retention(const google_protobuf_FieldOptions * msg)
```

AST · строки 4158–4165

```
4159 Объявляет — int32_t default_val = 0;
4160 Объявляет — int32_t ret;
4161 Объявляет — const upb_MiniTableField field = {17, 24, 72, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4162 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4164 Возвращает ret
```

<a id="sym-1887733"></a>

## google_protobuf_FieldOptions_has_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4166 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_retention(const google_protobuf_FieldOptions * msg)
```

AST · строки 4166–4169

```
4167 Объявляет — const upb_MiniTableField field = {17, 24, 72, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4168 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887734"></a>

## google_protobuf_FieldOptions_clear_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4170 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_targets(google_protobuf_FieldOptions * msg)
```

AST · строки 4170–4173

```
4171 Объявляет — const upb_MiniTableField field = {19, UPB_SIZE(28, 32), 0, 7, 14, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4172 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887735"></a>

## google_protobuf_FieldOptions_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4174 · function

```
UPB_INLINE int32_t const * google_protobuf_FieldOptions_targets(const google_protobuf_FieldOptions * msg,size_t * size)
```

AST · строки 4174–4184

```
4175 Объявляет — const upb_MiniTableField field = {19, UPB_SIZE(28, 32), 0, 7, 14, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4176 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4177 Если (arr)
4178   Если (size)
4178     Записывает в *size значение arr->UPB_PRIVATE(size)
4179   Возвращает (int32_t const*)upb_Array_DataPtr(arr)
4180 Иначе
4181   Если (size)
4181     Записывает в *size значение 0
4182   Возвращает NULL
```

<a id="sym-1887736"></a>

## _google_protobuf_FieldOptions_targets_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4185 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FieldOptions_targets_upb_array(const google_protobuf_FieldOptions * msg,size_t * size)
```

AST · строки 4185–4192

```
4186 Объявляет — const upb_MiniTableField field = {19, UPB_SIZE(28, 32), 0, 7, 14, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4187 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4188 Если (size)
4189   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4191 Возвращает arr
```

<a id="sym-1887737"></a>

## _google_protobuf_FieldOptions_targets_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4193 · function

```
UPB_INLINE upb_Array * _google_protobuf_FieldOptions_targets_mutable_upb_array(google_protobuf_FieldOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 4193–4201

```
4194 Объявляет — const upb_MiniTableField field = {19, UPB_SIZE(28, 32), 0, 7, 14, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4195 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
4197 Если (size)
4198   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4200 Возвращает arr
```

<a id="sym-1887738"></a>

## google_protobuf_FieldOptions_clear_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4202 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_edition_defaults(google_protobuf_FieldOptions * msg)
```

AST · строки 4202–4205

```
4203 Объявляет — const upb_MiniTableField field = {20, UPB_SIZE(32, 40), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4204 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887739"></a>

## google_protobuf_FieldOptions_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4206 · function

```
UPB_INLINE const google_protobuf_FieldOptions_EditionDefault * const * google_protobuf_FieldOptions_edition_defaults(const google_protobuf_FieldOptions * msg,size_t * size)
```

Границы Ctags · строки 4206–4217

```
4207 Объявляет — const upb_MiniTableField field = {20, UPB_SIZE(32, 40), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4208 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__EditionDefault_msg_init)
4209 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4210 Если (arr)
4211   Если (size)
4211     Записывает в *size значение arr->UPB_PRIVATE(size)
4212   Возвращает (const google_protobuf_FieldOptions_EditionDefault* const*)upb_Array_DataPtr(arr)
4213 Иначе
4214   Если (size)
4214     Записывает в *size значение 0
4215   Возвращает NULL
```

<a id="sym-1887740"></a>

## _google_protobuf_FieldOptions_edition_defaults_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4218 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FieldOptions_edition_defaults_upb_array(const google_protobuf_FieldOptions * msg,size_t * size)
```

AST · строки 4218–4226

```
4219 Объявляет — const upb_MiniTableField field = {20, UPB_SIZE(32, 40), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4220 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__EditionDefault_msg_init)
4221 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4222 Если (size)
4223   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4225 Возвращает arr
```

<a id="sym-1887741"></a>

## _google_protobuf_FieldOptions_edition_defaults_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4227 · function

```
UPB_INLINE upb_Array * _google_protobuf_FieldOptions_edition_defaults_mutable_upb_array(google_protobuf_FieldOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 4227–4236

```
4228 Объявляет — const upb_MiniTableField field = {20, UPB_SIZE(32, 40), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4229 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__EditionDefault_msg_init)
4230 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
4232 Если (size)
4233   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4235 Возвращает arr
```

<a id="sym-1887742"></a>

## google_protobuf_FieldOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4237 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_features(google_protobuf_FieldOptions * msg)
```

AST · строки 4237–4240

```
4238 Объявляет — const upb_MiniTableField field = {21, UPB_SIZE(36, 48), 73, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4239 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887743"></a>

## google_protobuf_FieldOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4241 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_FieldOptions_features(const google_protobuf_FieldOptions * msg)
```

Границы Ctags · строки 4241–4249

```
4242 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
4243 Объявляет — const google_protobuf_FeatureSet* ret;
4244 Объявляет — const upb_MiniTableField field = {21, UPB_SIZE(36, 48), 73, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4245 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
4246 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4248 Возвращает ret
```

<a id="sym-1887744"></a>

## google_protobuf_FieldOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4250 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_features(const google_protobuf_FieldOptions * msg)
```

AST · строки 4250–4253

```
4251 Объявляет — const upb_MiniTableField field = {21, UPB_SIZE(36, 48), 73, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4252 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887745"></a>

## google_protobuf_FieldOptions_clear_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4254 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_feature_support(google_protobuf_FieldOptions * msg)
```

AST · строки 4254–4257

```
4255 Объявляет — const upb_MiniTableField field = {22, UPB_SIZE(40, 56), 74, 2, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4256 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887746"></a>

## google_protobuf_FieldOptions_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4258 · function

```
UPB_INLINE const google_protobuf_FieldOptions_FeatureSupport * google_protobuf_FieldOptions_feature_support(const google_protobuf_FieldOptions * msg)
```

Границы Ctags · строки 4258–4266

```
4259 Объявляет — const google_protobuf_FieldOptions_FeatureSupport* default_val = NULL;
4260 Объявляет — const google_protobuf_FieldOptions_FeatureSupport* ret;
4261 Объявляет — const upb_MiniTableField field = {22, UPB_SIZE(40, 56), 74, 2, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4262 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__FeatureSupport_msg_init)
4263 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4265 Возвращает ret
```

<a id="sym-1887747"></a>

## google_protobuf_FieldOptions_has_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4267 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_has_feature_support(const google_protobuf_FieldOptions * msg)
```

AST · строки 4267–4270

```
4268 Объявляет — const upb_MiniTableField field = {22, UPB_SIZE(40, 56), 74, 2, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4269 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887748"></a>

## google_protobuf_FieldOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4271 · function

```
UPB_INLINE void google_protobuf_FieldOptions_clear_uninterpreted_option(google_protobuf_FieldOptions * msg)
```

AST · строки 4271–4274

```
4272 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(44, 64), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4273 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887749"></a>

## google_protobuf_FieldOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4275 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_FieldOptions_uninterpreted_option(const google_protobuf_FieldOptions * msg,size_t * size)
```

Границы Ctags · строки 4275–4286

```
4276 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(44, 64), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4277 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4278 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4279 Если (arr)
4280   Если (size)
4280     Записывает в *size значение arr->UPB_PRIVATE(size)
4281   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
4282 Иначе
4283   Если (size)
4283     Записывает в *size значение 0
4284   Возвращает NULL
```

<a id="sym-1887750"></a>

## _google_protobuf_FieldOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4287 · function

```
UPB_INLINE const upb_Array * _google_protobuf_FieldOptions_uninterpreted_option_upb_array(const google_protobuf_FieldOptions * msg,size_t * size)
```

AST · строки 4287–4295

```
4288 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(44, 64), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4289 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4290 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4291 Если (size)
4292   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4294 Возвращает arr
```

<a id="sym-1887751"></a>

## _google_protobuf_FieldOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4296 · function

```
UPB_INLINE upb_Array * _google_protobuf_FieldOptions_uninterpreted_option_mutable_upb_array(google_protobuf_FieldOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 4296–4305

```
4297 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(44, 64), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4298 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4299 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
4301 Если (size)
4302   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4304 Возвращает arr
```

<a id="sym-1887752"></a>

## google_protobuf_FieldOptions_set_ctype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4307 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_ctype(google_protobuf_FieldOptions * msg,int32_t value)
```

AST · строки 4307–4310

```
4308 Объявляет — const upb_MiniTableField field = {1, 16, 64, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4309 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887753"></a>

## google_protobuf_FieldOptions_set_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4311 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_packed(google_protobuf_FieldOptions * msg,bool value)
```

AST · строки 4311–4314

```
4312 Объявляет — const upb_MiniTableField field = {2, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4313 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887754"></a>

## google_protobuf_FieldOptions_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4315 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_deprecated(google_protobuf_FieldOptions * msg,bool value)
```

AST · строки 4315–4318

```
4316 Объявляет — const upb_MiniTableField field = {3, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4317 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887755"></a>

## google_protobuf_FieldOptions_set_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4319 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_lazy(google_protobuf_FieldOptions * msg,bool value)
```

AST · строки 4319–4322

```
4320 Объявляет — const upb_MiniTableField field = {5, 12, 67, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4321 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887756"></a>

## google_protobuf_FieldOptions_set_jstype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4323 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_jstype(google_protobuf_FieldOptions * msg,int32_t value)
```

AST · строки 4323–4326

```
4324 Объявляет — const upb_MiniTableField field = {6, 20, 68, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4325 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887757"></a>

## google_protobuf_FieldOptions_set_weak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4327 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_weak(google_protobuf_FieldOptions * msg,bool value)
```

AST · строки 4327–4330

```
4328 Объявляет — const upb_MiniTableField field = {10, 13, 69, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4329 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887758"></a>

## google_protobuf_FieldOptions_set_unverified_lazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4331 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_unverified_lazy(google_protobuf_FieldOptions * msg,bool value)
```

AST · строки 4331–4334

```
4332 Объявляет — const upb_MiniTableField field = {15, 14, 70, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4333 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887759"></a>

## google_protobuf_FieldOptions_set_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4335 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_debug_redact(google_protobuf_FieldOptions * msg,bool value)
```

AST · строки 4335–4338

```
4336 Объявляет — const upb_MiniTableField field = {16, 15, 71, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4337 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887760"></a>

## google_protobuf_FieldOptions_set_retention

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4339 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_retention(google_protobuf_FieldOptions * msg,int32_t value)
```

AST · строки 4339–4342

```
4340 Объявляет — const upb_MiniTableField field = {17, 24, 72, 6, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4341 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887761"></a>

## google_protobuf_FieldOptions_mutable_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4343 · function

```
UPB_INLINE int32_t * google_protobuf_FieldOptions_mutable_targets(google_protobuf_FieldOptions * msg,size_t * size)
```

AST · строки 4343–4353

```
4344 Объявляет — upb_MiniTableField field = {19, UPB_SIZE(28, 32), 0, 7, 14, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4345 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
4346 Если (arr)
4347   Если (size)
4347     Записывает в *size значение arr->UPB_PRIVATE(size)
4348   Возвращает (int32_t*)upb_Array_MutableDataPtr(arr)
4349 Иначе
4350   Если (size)
4350     Записывает в *size значение 0
4351   Возвращает NULL
```

<a id="sym-1887762"></a>

## google_protobuf_FieldOptions_resize_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4354 · function

```
UPB_INLINE int32_t * google_protobuf_FieldOptions_resize_targets(google_protobuf_FieldOptions * msg,size_t size,upb_Arena * arena)
```

AST · строки 4354–4358

```
4355 Объявляет — upb_MiniTableField field = {19, UPB_SIZE(28, 32), 0, 7, 14, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4356 Возвращает (int32_t*)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887763"></a>

## google_protobuf_FieldOptions_add_targets

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4359 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_add_targets(google_protobuf_FieldOptions * msg,int32_t val,upb_Arena * arena)
```

AST · строки 4359–4370

```
4360 Объявляет — upb_MiniTableField field = {19, UPB_SIZE(28, 32), 0, 7, 14, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4361 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
4363 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
4365   Возвращает false
4367 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &val, sizeof(val))
4369 Возвращает true
```

<a id="sym-1887764"></a>

## google_protobuf_FieldOptions_mutable_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4371 · function

```
UPB_INLINE google_protobuf_FieldOptions_EditionDefault ** google_protobuf_FieldOptions_mutable_edition_defaults(google_protobuf_FieldOptions * msg,size_t * size)
```

Границы Ctags · строки 4371–4382

```
4372 Объявляет — upb_MiniTableField field = {20, UPB_SIZE(32, 40), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4373 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__EditionDefault_msg_init)
4374 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
4375 Если (arr)
4376   Если (size)
4376     Записывает в *size значение arr->UPB_PRIVATE(size)
4377   Возвращает (google_protobuf_FieldOptions_EditionDefault**)upb_Array_MutableDataPtr(arr)
4378 Иначе
4379   Если (size)
4379     Записывает в *size значение 0
4380   Возвращает NULL
```

<a id="sym-1887765"></a>

## google_protobuf_FieldOptions_resize_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4383 · function

```
UPB_INLINE google_protobuf_FieldOptions_EditionDefault ** google_protobuf_FieldOptions_resize_edition_defaults(google_protobuf_FieldOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4383–4387

```
4384 Объявляет — upb_MiniTableField field = {20, UPB_SIZE(32, 40), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4385 Возвращает (google_protobuf_FieldOptions_EditionDefault**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887766"></a>

## google_protobuf_FieldOptions_add_edition_defaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4388 · function

```
UPB_INLINE struct google_protobuf_FieldOptions_EditionDefault * google_protobuf_FieldOptions_add_edition_defaults(google_protobuf_FieldOptions * msg,upb_Arena * arena)
```

AST · строки 4388–4402

```
4389 Объявляет — upb_MiniTableField field = {20, UPB_SIZE(32, 40), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4390 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__EditionDefault_msg_init)
4391 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
4393 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
4395   Возвращает NULL
4397 Объявляет — struct google_protobuf_FieldOptions_EditionDefault* sub = (struct google_protobuf_FieldOptions_EditionDefault*)_upb_Message_New(&google__protobuf__FieldOptions__EditionDefault_msg_init, arena);
4398 Если (!arr || !sub)
4398   Возвращает NULL
4399 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
4401 Возвращает sub
```

<a id="sym-1887767"></a>

## google_protobuf_FieldOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4403 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_features(google_protobuf_FieldOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 4403–4407

```
4404 Объявляет — const upb_MiniTableField field = {21, UPB_SIZE(36, 48), 73, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4405 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
4406 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887768"></a>

## google_protobuf_FieldOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4408 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_FieldOptions_mutable_features(google_protobuf_FieldOptions * msg,upb_Arena * arena)
```

AST · строки 4408–4415

```
4409 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_FieldOptions_features(msg);
4410 Если (sub == NULL)
4411   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
4412   Если (sub)
4412     Вызывает google_protobuf_FieldOptions_set_features(msg, sub)
4414 Возвращает sub
```

<a id="sym-1887769"></a>

## google_protobuf_FieldOptions_set_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4416 · function

```
UPB_INLINE void google_protobuf_FieldOptions_set_feature_support(google_protobuf_FieldOptions * msg,google_protobuf_FieldOptions_FeatureSupport * value)
```

AST · строки 4416–4420

```
4417 Объявляет — const upb_MiniTableField field = {22, UPB_SIZE(40, 56), 74, 2, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4418 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__FeatureSupport_msg_init)
4419 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887770"></a>

## google_protobuf_FieldOptions_mutable_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4421 · function

```
UPB_INLINE struct google_protobuf_FieldOptions_FeatureSupport * google_protobuf_FieldOptions_mutable_feature_support(google_protobuf_FieldOptions * msg,upb_Arena * arena)
```

AST · строки 4421–4428

```
4422 Объявляет — struct google_protobuf_FieldOptions_FeatureSupport* sub = (struct google_protobuf_FieldOptions_FeatureSupport*)google_protobuf_FieldOptions_feature_support(msg);
4423 Если (sub == NULL)
4424   Записывает в sub значение (struct google_protobuf_FieldOptions_FeatureSupport*)_upb_Message_New(&google__protobuf__FieldOptions__FeatureSupport_msg_init, arena)
4425   Если (sub)
4425     Вызывает google_protobuf_FieldOptions_set_feature_support(msg, sub)
4427 Возвращает sub
```

<a id="sym-1887771"></a>

## google_protobuf_FieldOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4429 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_FieldOptions_mutable_uninterpreted_option(google_protobuf_FieldOptions * msg,size_t * size)
```

Границы Ctags · строки 4429–4440

```
4430 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(44, 64), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4431 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4432 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
4433 Если (arr)
4434   Если (size)
4434     Записывает в *size значение arr->UPB_PRIVATE(size)
4435   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
4436 Иначе
4437   Если (size)
4437     Записывает в *size значение 0
4438   Возвращает NULL
```

<a id="sym-1887772"></a>

## google_protobuf_FieldOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4441 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_FieldOptions_resize_uninterpreted_option(google_protobuf_FieldOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4441–4445

```
4442 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(44, 64), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4443 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887773"></a>

## google_protobuf_FieldOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4446 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_FieldOptions_add_uninterpreted_option(google_protobuf_FieldOptions * msg,upb_Arena * arena)
```

AST · строки 4446–4460

```
4447 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(44, 64), 0, 3, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4448 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4449 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
4451 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
4453   Возвращает NULL
4455 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
4456 Если (!arr || !sub)
4456   Возвращает NULL
4457 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
4459 Возвращает sub
```

<a id="sym-1887774"></a>

## google_protobuf_FieldOptions_EditionDefault_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4464 · function

```
UPB_INLINE google_protobuf_FieldOptions_EditionDefault * google_protobuf_FieldOptions_EditionDefault_new(upb_Arena * arena)
```

Границы Ctags · строки 4464–4466

```
4465 Возвращает (google_protobuf_FieldOptions_EditionDefault*)_upb_Message_New(&google__protobuf__FieldOptions__EditionDefault_msg_init, arena)
```

<a id="sym-1887775"></a>

## google_protobuf_FieldOptions_EditionDefault_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4467 · function

```
UPB_INLINE google_protobuf_FieldOptions_EditionDefault * google_protobuf_FieldOptions_EditionDefault_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4467–4475

```
4468 Объявляет — google_protobuf_FieldOptions_EditionDefault* ret = google_protobuf_FieldOptions_EditionDefault_new(arena);
4469 Если (!ret)
4469   Возвращает NULL
4470 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldOptions__EditionDefault_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
4472   Возвращает NULL
4474 Возвращает ret
```

<a id="sym-1887776"></a>

## google_protobuf_FieldOptions_EditionDefault_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4476 · function

```
UPB_INLINE google_protobuf_FieldOptions_EditionDefault * google_protobuf_FieldOptions_EditionDefault_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 4476–4486

```
4479 Объявляет — google_protobuf_FieldOptions_EditionDefault* ret = google_protobuf_FieldOptions_EditionDefault_new(arena);
4480 Если (!ret)
4480   Возвращает NULL
4481 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldOptions__EditionDefault_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
4483   Возвращает NULL
4485 Возвращает ret
```

<a id="sym-1887777"></a>

## google_protobuf_FieldOptions_EditionDefault_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4487 · function

```
UPB_INLINE char * google_protobuf_FieldOptions_EditionDefault_serialize(const google_protobuf_FieldOptions_EditionDefault * msg,upb_Arena * arena,size_t * len)
```

AST · строки 4487–4491

```
4488 Объявляет — char* ptr;
4489 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldOptions__EditionDefault_msg_init, 0, arena, &ptr, len)
4490 Возвращает ptr
```

<a id="sym-1887778"></a>

## google_protobuf_FieldOptions_EditionDefault_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4492 · function

```
UPB_INLINE char * google_protobuf_FieldOptions_EditionDefault_serialize_ex(const google_protobuf_FieldOptions_EditionDefault * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 4492–4497

```
4494 Объявляет — char* ptr;
4495 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldOptions__EditionDefault_msg_init, options, arena, &ptr, len)
4496 Возвращает ptr
```

<a id="sym-1887779"></a>

## google_protobuf_FieldOptions_EditionDefault_clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4498 · function

```
UPB_INLINE void google_protobuf_FieldOptions_EditionDefault_clear_value(google_protobuf_FieldOptions_EditionDefault * msg)
```

AST · строки 4498–4501

```
4499 Объявляет — const upb_MiniTableField field = {2, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4500 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887780"></a>

## google_protobuf_FieldOptions_EditionDefault_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4502 · function

```
UPB_INLINE upb_StringView google_protobuf_FieldOptions_EditionDefault_value(const google_protobuf_FieldOptions_EditionDefault * msg)
```

AST · строки 4502–4509

```
4503 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
4504 Объявляет — upb_StringView ret;
4505 Объявляет — const upb_MiniTableField field = {2, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4506 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4508 Возвращает ret
```

<a id="sym-1887781"></a>

## google_protobuf_FieldOptions_EditionDefault_has_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4510 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_EditionDefault_has_value(const google_protobuf_FieldOptions_EditionDefault * msg)
```

AST · строки 4510–4513

```
4511 Объявляет — const upb_MiniTableField field = {2, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4512 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887782"></a>

## google_protobuf_FieldOptions_EditionDefault_clear_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4514 · function

```
UPB_INLINE void google_protobuf_FieldOptions_EditionDefault_clear_edition(google_protobuf_FieldOptions_EditionDefault * msg)
```

AST · строки 4514–4517

```
4515 Объявляет — const upb_MiniTableField field = {3, 12, 65, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4516 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887783"></a>

## google_protobuf_FieldOptions_EditionDefault_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4518 · function

```
UPB_INLINE int32_t google_protobuf_FieldOptions_EditionDefault_edition(const google_protobuf_FieldOptions_EditionDefault * msg)
```

AST · строки 4518–4525

```
4519 Объявляет — int32_t default_val = 0;
4520 Объявляет — int32_t ret;
4521 Объявляет — const upb_MiniTableField field = {3, 12, 65, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4522 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4524 Возвращает ret
```

<a id="sym-1887784"></a>

## google_protobuf_FieldOptions_EditionDefault_has_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4526 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_EditionDefault_has_edition(const google_protobuf_FieldOptions_EditionDefault * msg)
```

AST · строки 4526–4529

```
4527 Объявляет — const upb_MiniTableField field = {3, 12, 65, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4528 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887785"></a>

## google_protobuf_FieldOptions_EditionDefault_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4531 · function

```
UPB_INLINE void google_protobuf_FieldOptions_EditionDefault_set_value(google_protobuf_FieldOptions_EditionDefault * msg,upb_StringView value)
```

AST · строки 4531–4534

```
4532 Объявляет — const upb_MiniTableField field = {2, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4533 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887786"></a>

## google_protobuf_FieldOptions_EditionDefault_set_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4535 · function

```
UPB_INLINE void google_protobuf_FieldOptions_EditionDefault_set_edition(google_protobuf_FieldOptions_EditionDefault * msg,int32_t value)
```

AST · строки 4535–4538

```
4536 Объявляет — const upb_MiniTableField field = {3, 12, 65, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4537 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887787"></a>

## google_protobuf_FieldOptions_FeatureSupport_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4542 · function

```
UPB_INLINE google_protobuf_FieldOptions_FeatureSupport * google_protobuf_FieldOptions_FeatureSupport_new(upb_Arena * arena)
```

Границы Ctags · строки 4542–4544

```
4543 Возвращает (google_protobuf_FieldOptions_FeatureSupport*)_upb_Message_New(&google__protobuf__FieldOptions__FeatureSupport_msg_init, arena)
```

<a id="sym-1887788"></a>

## google_protobuf_FieldOptions_FeatureSupport_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4545 · function

```
UPB_INLINE google_protobuf_FieldOptions_FeatureSupport * google_protobuf_FieldOptions_FeatureSupport_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4545–4553

```
4546 Объявляет — google_protobuf_FieldOptions_FeatureSupport* ret = google_protobuf_FieldOptions_FeatureSupport_new(arena);
4547 Если (!ret)
4547   Возвращает NULL
4548 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldOptions__FeatureSupport_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
4550   Возвращает NULL
4552 Возвращает ret
```

<a id="sym-1887789"></a>

## google_protobuf_FieldOptions_FeatureSupport_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4554 · function

```
UPB_INLINE google_protobuf_FieldOptions_FeatureSupport * google_protobuf_FieldOptions_FeatureSupport_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 4554–4564

```
4557 Объявляет — google_protobuf_FieldOptions_FeatureSupport* ret = google_protobuf_FieldOptions_FeatureSupport_new(arena);
4558 Если (!ret)
4558   Возвращает NULL
4559 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FieldOptions__FeatureSupport_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
4561   Возвращает NULL
4563 Возвращает ret
```

<a id="sym-1887790"></a>

## google_protobuf_FieldOptions_FeatureSupport_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4565 · function

```
UPB_INLINE char * google_protobuf_FieldOptions_FeatureSupport_serialize(const google_protobuf_FieldOptions_FeatureSupport * msg,upb_Arena * arena,size_t * len)
```

AST · строки 4565–4569

```
4566 Объявляет — char* ptr;
4567 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldOptions__FeatureSupport_msg_init, 0, arena, &ptr, len)
4568 Возвращает ptr
```

<a id="sym-1887791"></a>

## google_protobuf_FieldOptions_FeatureSupport_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4570 · function

```
UPB_INLINE char * google_protobuf_FieldOptions_FeatureSupport_serialize_ex(const google_protobuf_FieldOptions_FeatureSupport * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 4570–4575

```
4572 Объявляет — char* ptr;
4573 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FieldOptions__FeatureSupport_msg_init, options, arena, &ptr, len)
4574 Возвращает ptr
```

<a id="sym-1887792"></a>

## google_protobuf_FieldOptions_FeatureSupport_clear_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4576 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_clear_edition_introduced(google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4576–4579

```
4577 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4578 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887793"></a>

## google_protobuf_FieldOptions_FeatureSupport_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4580 · function

```
UPB_INLINE int32_t google_protobuf_FieldOptions_FeatureSupport_edition_introduced(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4580–4587

```
4581 Объявляет — int32_t default_val = 0;
4582 Объявляет — int32_t ret;
4583 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4584 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4586 Возвращает ret
```

<a id="sym-1887794"></a>

## google_protobuf_FieldOptions_FeatureSupport_has_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4588 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_FeatureSupport_has_edition_introduced(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4588–4591

```
4589 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4590 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887795"></a>

## google_protobuf_FieldOptions_FeatureSupport_clear_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4592 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_clear_edition_deprecated(google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4592–4595

```
4593 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4594 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887796"></a>

## google_protobuf_FieldOptions_FeatureSupport_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4596 · function

```
UPB_INLINE int32_t google_protobuf_FieldOptions_FeatureSupport_edition_deprecated(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4596–4603

```
4597 Объявляет — int32_t default_val = 0;
4598 Объявляет — int32_t ret;
4599 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4600 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4602 Возвращает ret
```

<a id="sym-1887797"></a>

## google_protobuf_FieldOptions_FeatureSupport_has_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4604 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_FeatureSupport_has_edition_deprecated(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4604–4607

```
4605 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4606 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887798"></a>

## google_protobuf_FieldOptions_FeatureSupport_clear_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4608 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_clear_deprecation_warning(google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4608–4611

```
4609 Объявляет — const upb_MiniTableField field = {3, 24, 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4610 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887799"></a>

## google_protobuf_FieldOptions_FeatureSupport_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4612 · function

```
UPB_INLINE upb_StringView google_protobuf_FieldOptions_FeatureSupport_deprecation_warning(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4612–4619

```
4613 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
4614 Объявляет — upb_StringView ret;
4615 Объявляет — const upb_MiniTableField field = {3, 24, 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4616 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4618 Возвращает ret
```

<a id="sym-1887800"></a>

## google_protobuf_FieldOptions_FeatureSupport_has_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4620 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_FeatureSupport_has_deprecation_warning(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4620–4623

```
4621 Объявляет — const upb_MiniTableField field = {3, 24, 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4622 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887801"></a>

## google_protobuf_FieldOptions_FeatureSupport_clear_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4624 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_clear_edition_removed(google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4624–4627

```
4625 Объявляет — const upb_MiniTableField field = {4, 20, 67, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4626 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887802"></a>

## google_protobuf_FieldOptions_FeatureSupport_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4628 · function

```
UPB_INLINE int32_t google_protobuf_FieldOptions_FeatureSupport_edition_removed(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4628–4635

```
4629 Объявляет — int32_t default_val = 0;
4630 Объявляет — int32_t ret;
4631 Объявляет — const upb_MiniTableField field = {4, 20, 67, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4632 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4634 Возвращает ret
```

<a id="sym-1887803"></a>

## google_protobuf_FieldOptions_FeatureSupport_has_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4636 · function

```
UPB_INLINE bool google_protobuf_FieldOptions_FeatureSupport_has_edition_removed(const google_protobuf_FieldOptions_FeatureSupport * msg)
```

AST · строки 4636–4639

```
4637 Объявляет — const upb_MiniTableField field = {4, 20, 67, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4638 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887804"></a>

## google_protobuf_FieldOptions_FeatureSupport_set_edition_introduced

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4641 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_set_edition_introduced(google_protobuf_FieldOptions_FeatureSupport * msg,int32_t value)
```

AST · строки 4641–4644

```
4642 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4643 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887805"></a>

## google_protobuf_FieldOptions_FeatureSupport_set_edition_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4645 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_set_edition_deprecated(google_protobuf_FieldOptions_FeatureSupport * msg,int32_t value)
```

AST · строки 4645–4648

```
4646 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4647 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887806"></a>

## google_protobuf_FieldOptions_FeatureSupport_set_deprecation_warning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4649 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_set_deprecation_warning(google_protobuf_FieldOptions_FeatureSupport * msg,upb_StringView value)
```

AST · строки 4649–4652

```
4650 Объявляет — const upb_MiniTableField field = {3, 24, 66, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
4651 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887807"></a>

## google_protobuf_FieldOptions_FeatureSupport_set_edition_removed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4653 · function

```
UPB_INLINE void google_protobuf_FieldOptions_FeatureSupport_set_edition_removed(google_protobuf_FieldOptions_FeatureSupport * msg,int32_t value)
```

AST · строки 4653–4656

```
4654 Объявляет — const upb_MiniTableField field = {4, 20, 67, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
4655 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887808"></a>

## google_protobuf_OneofOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4660 · function

```
UPB_INLINE google_protobuf_OneofOptions * google_protobuf_OneofOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 4660–4662

```
4661 Возвращает (google_protobuf_OneofOptions*)_upb_Message_New(&google__protobuf__OneofOptions_msg_init, arena)
```

<a id="sym-1887809"></a>

## google_protobuf_OneofOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4663 · function

```
UPB_INLINE google_protobuf_OneofOptions * google_protobuf_OneofOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4663–4671

```
4664 Объявляет — google_protobuf_OneofOptions* ret = google_protobuf_OneofOptions_new(arena);
4665 Если (!ret)
4665   Возвращает NULL
4666 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__OneofOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
4668   Возвращает NULL
4670 Возвращает ret
```

<a id="sym-1887810"></a>

## google_protobuf_OneofOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4672 · function

```
UPB_INLINE google_protobuf_OneofOptions * google_protobuf_OneofOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 4672–4682

```
4675 Объявляет — google_protobuf_OneofOptions* ret = google_protobuf_OneofOptions_new(arena);
4676 Если (!ret)
4676   Возвращает NULL
4677 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__OneofOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
4679   Возвращает NULL
4681 Возвращает ret
```

<a id="sym-1887811"></a>

## google_protobuf_OneofOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4683 · function

```
UPB_INLINE char * google_protobuf_OneofOptions_serialize(const google_protobuf_OneofOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 4683–4687

```
4684 Объявляет — char* ptr;
4685 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__OneofOptions_msg_init, 0, arena, &ptr, len)
4686 Возвращает ptr
```

<a id="sym-1887812"></a>

## google_protobuf_OneofOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4688 · function

```
UPB_INLINE char * google_protobuf_OneofOptions_serialize_ex(const google_protobuf_OneofOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 4688–4693

```
4690 Объявляет — char* ptr;
4691 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__OneofOptions_msg_init, options, arena, &ptr, len)
4692 Возвращает ptr
```

<a id="sym-1887813"></a>

## google_protobuf_OneofOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4694 · function

```
UPB_INLINE void google_protobuf_OneofOptions_clear_features(google_protobuf_OneofOptions * msg)
```

AST · строки 4694–4697

```
4695 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4696 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887814"></a>

## google_protobuf_OneofOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4698 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_OneofOptions_features(const google_protobuf_OneofOptions * msg)
```

Границы Ctags · строки 4698–4706

```
4699 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
4700 Объявляет — const google_protobuf_FeatureSet* ret;
4701 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4702 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
4703 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4705 Возвращает ret
```

<a id="sym-1887815"></a>

## google_protobuf_OneofOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4707 · function

```
UPB_INLINE bool google_protobuf_OneofOptions_has_features(const google_protobuf_OneofOptions * msg)
```

AST · строки 4707–4710

```
4708 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4709 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887816"></a>

## google_protobuf_OneofOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4711 · function

```
UPB_INLINE void google_protobuf_OneofOptions_clear_uninterpreted_option(google_protobuf_OneofOptions * msg)
```

AST · строки 4711–4714

```
4712 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4713 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887817"></a>

## google_protobuf_OneofOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4715 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_OneofOptions_uninterpreted_option(const google_protobuf_OneofOptions * msg,size_t * size)
```

Границы Ctags · строки 4715–4726

```
4716 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4717 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4718 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4719 Если (arr)
4720   Если (size)
4720     Записывает в *size значение arr->UPB_PRIVATE(size)
4721   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
4722 Иначе
4723   Если (size)
4723     Записывает в *size значение 0
4724   Возвращает NULL
```

<a id="sym-1887818"></a>

## _google_protobuf_OneofOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4727 · function

```
UPB_INLINE const upb_Array * _google_protobuf_OneofOptions_uninterpreted_option_upb_array(const google_protobuf_OneofOptions * msg,size_t * size)
```

AST · строки 4727–4735

```
4728 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4729 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4730 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4731 Если (size)
4732   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4734 Возвращает arr
```

<a id="sym-1887819"></a>

## _google_protobuf_OneofOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4736 · function

```
UPB_INLINE upb_Array * _google_protobuf_OneofOptions_uninterpreted_option_mutable_upb_array(google_protobuf_OneofOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 4736–4745

```
4737 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4738 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4739 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
4741 Если (size)
4742   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4744 Возвращает arr
```

<a id="sym-1887820"></a>

## google_protobuf_OneofOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4747 · function

```
UPB_INLINE void google_protobuf_OneofOptions_set_features(google_protobuf_OneofOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 4747–4751

```
4748 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4749 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
4750 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887821"></a>

## google_protobuf_OneofOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4752 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_OneofOptions_mutable_features(google_protobuf_OneofOptions * msg,upb_Arena * arena)
```

AST · строки 4752–4759

```
4753 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_OneofOptions_features(msg);
4754 Если (sub == NULL)
4755   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
4756   Если (sub)
4756     Вызывает google_protobuf_OneofOptions_set_features(msg, sub)
4758 Возвращает sub
```

<a id="sym-1887822"></a>

## google_protobuf_OneofOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4760 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_OneofOptions_mutable_uninterpreted_option(google_protobuf_OneofOptions * msg,size_t * size)
```

Границы Ctags · строки 4760–4771

```
4761 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4762 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4763 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
4764 Если (arr)
4765   Если (size)
4765     Записывает в *size значение arr->UPB_PRIVATE(size)
4766   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
4767 Иначе
4768   Если (size)
4768     Записывает в *size значение 0
4769   Возвращает NULL
```

<a id="sym-1887823"></a>

## google_protobuf_OneofOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4772 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_OneofOptions_resize_uninterpreted_option(google_protobuf_OneofOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4772–4776

```
4773 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4774 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887824"></a>

## google_protobuf_OneofOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4777 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_OneofOptions_add_uninterpreted_option(google_protobuf_OneofOptions * msg,upb_Arena * arena)
```

AST · строки 4777–4791

```
4778 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4779 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4780 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
4782 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
4784   Возвращает NULL
4786 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
4787 Если (!arr || !sub)
4787   Возвращает NULL
4788 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
4790 Возвращает sub
```

<a id="sym-1887825"></a>

## google_protobuf_EnumOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4795 · function

```
UPB_INLINE google_protobuf_EnumOptions * google_protobuf_EnumOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 4795–4797

```
4796 Возвращает (google_protobuf_EnumOptions*)_upb_Message_New(&google__protobuf__EnumOptions_msg_init, arena)
```

<a id="sym-1887826"></a>

## google_protobuf_EnumOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4798 · function

```
UPB_INLINE google_protobuf_EnumOptions * google_protobuf_EnumOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4798–4806

```
4799 Объявляет — google_protobuf_EnumOptions* ret = google_protobuf_EnumOptions_new(arena);
4800 Если (!ret)
4800   Возвращает NULL
4801 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
4803   Возвращает NULL
4805 Возвращает ret
```

<a id="sym-1887827"></a>

## google_protobuf_EnumOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4807 · function

```
UPB_INLINE google_protobuf_EnumOptions * google_protobuf_EnumOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 4807–4817

```
4810 Объявляет — google_protobuf_EnumOptions* ret = google_protobuf_EnumOptions_new(arena);
4811 Если (!ret)
4811   Возвращает NULL
4812 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
4814   Возвращает NULL
4816 Возвращает ret
```

<a id="sym-1887828"></a>

## google_protobuf_EnumOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4818 · function

```
UPB_INLINE char * google_protobuf_EnumOptions_serialize(const google_protobuf_EnumOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 4818–4822

```
4819 Объявляет — char* ptr;
4820 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumOptions_msg_init, 0, arena, &ptr, len)
4821 Возвращает ptr
```

<a id="sym-1887829"></a>

## google_protobuf_EnumOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4823 · function

```
UPB_INLINE char * google_protobuf_EnumOptions_serialize_ex(const google_protobuf_EnumOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 4823–4828

```
4825 Объявляет — char* ptr;
4826 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumOptions_msg_init, options, arena, &ptr, len)
4827 Возвращает ptr
```

<a id="sym-1887830"></a>

## google_protobuf_EnumOptions_clear_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4829 · function

```
UPB_INLINE void google_protobuf_EnumOptions_clear_allow_alias(google_protobuf_EnumOptions * msg)
```

AST · строки 4829–4832

```
4830 Объявляет — const upb_MiniTableField field = {2, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4831 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887831"></a>

## google_protobuf_EnumOptions_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4833 · function

```
UPB_INLINE bool google_protobuf_EnumOptions_allow_alias(const google_protobuf_EnumOptions * msg)
```

AST · строки 4833–4840

```
4834 Объявляет — bool default_val = false;
4835 Объявляет — bool ret;
4836 Объявляет — const upb_MiniTableField field = {2, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4837 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4839 Возвращает ret
```

<a id="sym-1887832"></a>

## google_protobuf_EnumOptions_has_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4841 · function

```
UPB_INLINE bool google_protobuf_EnumOptions_has_allow_alias(const google_protobuf_EnumOptions * msg)
```

AST · строки 4841–4844

```
4842 Объявляет — const upb_MiniTableField field = {2, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4843 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887833"></a>

## google_protobuf_EnumOptions_clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4845 · function

```
UPB_INLINE void google_protobuf_EnumOptions_clear_deprecated(google_protobuf_EnumOptions * msg)
```

AST · строки 4845–4848

```
4846 Объявляет — const upb_MiniTableField field = {3, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4847 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887834"></a>

## google_protobuf_EnumOptions_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4849 · function

```
UPB_INLINE bool google_protobuf_EnumOptions_deprecated(const google_protobuf_EnumOptions * msg)
```

AST · строки 4849–4856

```
4850 Объявляет — bool default_val = false;
4851 Объявляет — bool ret;
4852 Объявляет — const upb_MiniTableField field = {3, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4853 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4855 Возвращает ret
```

<a id="sym-1887835"></a>

## google_protobuf_EnumOptions_has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4857 · function

```
UPB_INLINE bool google_protobuf_EnumOptions_has_deprecated(const google_protobuf_EnumOptions * msg)
```

AST · строки 4857–4860

```
4858 Объявляет — const upb_MiniTableField field = {3, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4859 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887836"></a>

## google_protobuf_EnumOptions_clear_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4861 · function

```
UPB_INLINE void google_protobuf_EnumOptions_clear_deprecated_legacy_json_field_conflicts(google_protobuf_EnumOptions * msg)
```

AST · строки 4861–4864

```
4862 Объявляет — const upb_MiniTableField field = {6, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4863 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887837"></a>

## google_protobuf_EnumOptions_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4865 · function

```
UPB_INLINE bool google_protobuf_EnumOptions_deprecated_legacy_json_field_conflicts(const google_protobuf_EnumOptions * msg)
```

AST · строки 4865–4872

```
4866 Объявляет — bool default_val = false;
4867 Объявляет — bool ret;
4868 Объявляет — const upb_MiniTableField field = {6, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4869 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4871 Возвращает ret
```

<a id="sym-1887838"></a>

## google_protobuf_EnumOptions_has_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4873 · function

```
UPB_INLINE bool google_protobuf_EnumOptions_has_deprecated_legacy_json_field_conflicts(const google_protobuf_EnumOptions * msg)
```

AST · строки 4873–4876

```
4874 Объявляет — const upb_MiniTableField field = {6, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4875 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887839"></a>

## google_protobuf_EnumOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4877 · function

```
UPB_INLINE void google_protobuf_EnumOptions_clear_features(google_protobuf_EnumOptions * msg)
```

AST · строки 4877–4880

```
4878 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(12, 16), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4879 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887840"></a>

## google_protobuf_EnumOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4881 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_EnumOptions_features(const google_protobuf_EnumOptions * msg)
```

Границы Ctags · строки 4881–4889

```
4882 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
4883 Объявляет — const google_protobuf_FeatureSet* ret;
4884 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(12, 16), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4885 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
4886 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
4888 Возвращает ret
```

<a id="sym-1887841"></a>

## google_protobuf_EnumOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4890 · function

```
UPB_INLINE bool google_protobuf_EnumOptions_has_features(const google_protobuf_EnumOptions * msg)
```

AST · строки 4890–4893

```
4891 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(12, 16), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4892 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887842"></a>

## google_protobuf_EnumOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4894 · function

```
UPB_INLINE void google_protobuf_EnumOptions_clear_uninterpreted_option(google_protobuf_EnumOptions * msg)
```

AST · строки 4894–4897

```
4895 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4896 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887843"></a>

## google_protobuf_EnumOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4898 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_EnumOptions_uninterpreted_option(const google_protobuf_EnumOptions * msg,size_t * size)
```

Границы Ctags · строки 4898–4909

```
4899 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4900 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4901 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4902 Если (arr)
4903   Если (size)
4903     Записывает в *size значение arr->UPB_PRIVATE(size)
4904   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
4905 Иначе
4906   Если (size)
4906     Записывает в *size значение 0
4907   Возвращает NULL
```

<a id="sym-1887844"></a>

## _google_protobuf_EnumOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4910 · function

```
UPB_INLINE const upb_Array * _google_protobuf_EnumOptions_uninterpreted_option_upb_array(const google_protobuf_EnumOptions * msg,size_t * size)
```

AST · строки 4910–4918

```
4911 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4912 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4913 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
4914 Если (size)
4915   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4917 Возвращает arr
```

<a id="sym-1887845"></a>

## _google_protobuf_EnumOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4919 · function

```
UPB_INLINE upb_Array * _google_protobuf_EnumOptions_uninterpreted_option_mutable_upb_array(google_protobuf_EnumOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 4919–4928

```
4920 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4921 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4922 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
4924 Если (size)
4925   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
4927 Возвращает arr
```

<a id="sym-1887846"></a>

## google_protobuf_EnumOptions_set_allow_alias

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4930 · function

```
UPB_INLINE void google_protobuf_EnumOptions_set_allow_alias(google_protobuf_EnumOptions * msg,bool value)
```

AST · строки 4930–4933

```
4931 Объявляет — const upb_MiniTableField field = {2, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4932 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887847"></a>

## google_protobuf_EnumOptions_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4934 · function

```
UPB_INLINE void google_protobuf_EnumOptions_set_deprecated(google_protobuf_EnumOptions * msg,bool value)
```

AST · строки 4934–4937

```
4935 Объявляет — const upb_MiniTableField field = {3, 10, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4936 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887848"></a>

## google_protobuf_EnumOptions_set_deprecated_legacy_json_field_conflicts

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4938 · function

```
UPB_INLINE void google_protobuf_EnumOptions_set_deprecated_legacy_json_field_conflicts(google_protobuf_EnumOptions * msg,bool value)
```

AST · строки 4938–4941

```
4939 Объявляет — const upb_MiniTableField field = {6, 11, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
4940 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887849"></a>

## google_protobuf_EnumOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4942 · function

```
UPB_INLINE void google_protobuf_EnumOptions_set_features(google_protobuf_EnumOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 4942–4946

```
4943 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(12, 16), 67, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4944 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
4945 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887850"></a>

## google_protobuf_EnumOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4947 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_EnumOptions_mutable_features(google_protobuf_EnumOptions * msg,upb_Arena * arena)
```

AST · строки 4947–4954

```
4948 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_EnumOptions_features(msg);
4949 Если (sub == NULL)
4950   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
4951   Если (sub)
4951     Вызывает google_protobuf_EnumOptions_set_features(msg, sub)
4953 Возвращает sub
```

<a id="sym-1887851"></a>

## google_protobuf_EnumOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4955 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_EnumOptions_mutable_uninterpreted_option(google_protobuf_EnumOptions * msg,size_t * size)
```

Границы Ctags · строки 4955–4966

```
4956 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4957 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4958 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
4959 Если (arr)
4960   Если (size)
4960     Записывает в *size значение arr->UPB_PRIVATE(size)
4961   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
4962 Иначе
4963   Если (size)
4963     Записывает в *size значение 0
4964   Возвращает NULL
```

<a id="sym-1887852"></a>

## google_protobuf_EnumOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4967 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_EnumOptions_resize_uninterpreted_option(google_protobuf_EnumOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4967–4971

```
4968 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4969 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887853"></a>

## google_protobuf_EnumOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4972 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_EnumOptions_add_uninterpreted_option(google_protobuf_EnumOptions * msg,upb_Arena * arena)
```

AST · строки 4972–4986

```
4973 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
4974 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
4975 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
4977 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
4979   Возвращает NULL
4981 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
4982 Если (!arr || !sub)
4982   Возвращает NULL
4983 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
4985 Возвращает sub
```

<a id="sym-1887854"></a>

## google_protobuf_EnumValueOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4990 · function

```
UPB_INLINE google_protobuf_EnumValueOptions * google_protobuf_EnumValueOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 4990–4992

```
4991 Возвращает (google_protobuf_EnumValueOptions*)_upb_Message_New(&google__protobuf__EnumValueOptions_msg_init, arena)
```

<a id="sym-1887855"></a>

## google_protobuf_EnumValueOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 4993 · function

```
UPB_INLINE google_protobuf_EnumValueOptions * google_protobuf_EnumValueOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 4993–5001

```
4994 Объявляет — google_protobuf_EnumValueOptions* ret = google_protobuf_EnumValueOptions_new(arena);
4995 Если (!ret)
4995   Возвращает NULL
4996 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumValueOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
4998   Возвращает NULL
5000 Возвращает ret
```

<a id="sym-1887856"></a>

## google_protobuf_EnumValueOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5002 · function

```
UPB_INLINE google_protobuf_EnumValueOptions * google_protobuf_EnumValueOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 5002–5012

```
5005 Объявляет — google_protobuf_EnumValueOptions* ret = google_protobuf_EnumValueOptions_new(arena);
5006 Если (!ret)
5006   Возвращает NULL
5007 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__EnumValueOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
5009   Возвращает NULL
5011 Возвращает ret
```

<a id="sym-1887857"></a>

## google_protobuf_EnumValueOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5013 · function

```
UPB_INLINE char * google_protobuf_EnumValueOptions_serialize(const google_protobuf_EnumValueOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 5013–5017

```
5014 Объявляет — char* ptr;
5015 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumValueOptions_msg_init, 0, arena, &ptr, len)
5016 Возвращает ptr
```

<a id="sym-1887858"></a>

## google_protobuf_EnumValueOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5018 · function

```
UPB_INLINE char * google_protobuf_EnumValueOptions_serialize_ex(const google_protobuf_EnumValueOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 5018–5023

```
5020 Объявляет — char* ptr;
5021 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__EnumValueOptions_msg_init, options, arena, &ptr, len)
5022 Возвращает ptr
```

<a id="sym-1887859"></a>

## google_protobuf_EnumValueOptions_clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5024 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_clear_deprecated(google_protobuf_EnumValueOptions * msg)
```

AST · строки 5024–5027

```
5025 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5026 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887860"></a>

## google_protobuf_EnumValueOptions_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5028 · function

```
UPB_INLINE bool google_protobuf_EnumValueOptions_deprecated(const google_protobuf_EnumValueOptions * msg)
```

AST · строки 5028–5035

```
5029 Объявляет — bool default_val = false;
5030 Объявляет — bool ret;
5031 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5032 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5034 Возвращает ret
```

<a id="sym-1887861"></a>

## google_protobuf_EnumValueOptions_has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5036 · function

```
UPB_INLINE bool google_protobuf_EnumValueOptions_has_deprecated(const google_protobuf_EnumValueOptions * msg)
```

AST · строки 5036–5039

```
5037 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5038 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887862"></a>

## google_protobuf_EnumValueOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5040 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_clear_features(google_protobuf_EnumValueOptions * msg)
```

AST · строки 5040–5043

```
5041 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5042 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887863"></a>

## google_protobuf_EnumValueOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5044 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_EnumValueOptions_features(const google_protobuf_EnumValueOptions * msg)
```

Границы Ctags · строки 5044–5052

```
5045 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
5046 Объявляет — const google_protobuf_FeatureSet* ret;
5047 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5048 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
5049 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5051 Возвращает ret
```

<a id="sym-1887864"></a>

## google_protobuf_EnumValueOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5053 · function

```
UPB_INLINE bool google_protobuf_EnumValueOptions_has_features(const google_protobuf_EnumValueOptions * msg)
```

AST · строки 5053–5056

```
5054 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5055 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887865"></a>

## google_protobuf_EnumValueOptions_clear_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5057 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_clear_debug_redact(google_protobuf_EnumValueOptions * msg)
```

AST · строки 5057–5060

```
5058 Объявляет — const upb_MiniTableField field = {3, 10, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5059 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887866"></a>

## google_protobuf_EnumValueOptions_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5061 · function

```
UPB_INLINE bool google_protobuf_EnumValueOptions_debug_redact(const google_protobuf_EnumValueOptions * msg)
```

AST · строки 5061–5068

```
5062 Объявляет — bool default_val = false;
5063 Объявляет — bool ret;
5064 Объявляет — const upb_MiniTableField field = {3, 10, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5065 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5067 Возвращает ret
```

<a id="sym-1887867"></a>

## google_protobuf_EnumValueOptions_has_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5069 · function

```
UPB_INLINE bool google_protobuf_EnumValueOptions_has_debug_redact(const google_protobuf_EnumValueOptions * msg)
```

AST · строки 5069–5072

```
5070 Объявляет — const upb_MiniTableField field = {3, 10, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5071 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887868"></a>

## google_protobuf_EnumValueOptions_clear_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5073 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_clear_feature_support(google_protobuf_EnumValueOptions * msg)
```

AST · строки 5073–5076

```
5074 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 24), 67, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5075 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887869"></a>

## google_protobuf_EnumValueOptions_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5077 · function

```
UPB_INLINE const google_protobuf_FieldOptions_FeatureSupport * google_protobuf_EnumValueOptions_feature_support(const google_protobuf_EnumValueOptions * msg)
```

Границы Ctags · строки 5077–5085

```
5078 Объявляет — const google_protobuf_FieldOptions_FeatureSupport* default_val = NULL;
5079 Объявляет — const google_protobuf_FieldOptions_FeatureSupport* ret;
5080 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 24), 67, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5081 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__FeatureSupport_msg_init)
5082 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5084 Возвращает ret
```

<a id="sym-1887870"></a>

## google_protobuf_EnumValueOptions_has_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5086 · function

```
UPB_INLINE bool google_protobuf_EnumValueOptions_has_feature_support(const google_protobuf_EnumValueOptions * msg)
```

AST · строки 5086–5089

```
5087 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 24), 67, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5088 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887871"></a>

## google_protobuf_EnumValueOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5090 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_clear_uninterpreted_option(google_protobuf_EnumValueOptions * msg)
```

AST · строки 5090–5093

```
5091 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5092 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887872"></a>

## google_protobuf_EnumValueOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5094 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_EnumValueOptions_uninterpreted_option(const google_protobuf_EnumValueOptions * msg,size_t * size)
```

Границы Ctags · строки 5094–5105

```
5095 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5096 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5097 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5098 Если (arr)
5099   Если (size)
5099     Записывает в *size значение arr->UPB_PRIVATE(size)
5100   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
5101 Иначе
5102   Если (size)
5102     Записывает в *size значение 0
5103   Возвращает NULL
```

<a id="sym-1887873"></a>

## _google_protobuf_EnumValueOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5106 · function

```
UPB_INLINE const upb_Array * _google_protobuf_EnumValueOptions_uninterpreted_option_upb_array(const google_protobuf_EnumValueOptions * msg,size_t * size)
```

AST · строки 5106–5114

```
5107 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5108 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5109 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5110 Если (size)
5111   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5113 Возвращает arr
```

<a id="sym-1887874"></a>

## _google_protobuf_EnumValueOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5115 · function

```
UPB_INLINE upb_Array * _google_protobuf_EnumValueOptions_uninterpreted_option_mutable_upb_array(google_protobuf_EnumValueOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 5115–5124

```
5116 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5117 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5118 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
5120 Если (size)
5121   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5123 Возвращает arr
```

<a id="sym-1887875"></a>

## google_protobuf_EnumValueOptions_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5126 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_set_deprecated(google_protobuf_EnumValueOptions * msg,bool value)
```

AST · строки 5126–5129

```
5127 Объявляет — const upb_MiniTableField field = {1, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5128 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887876"></a>

## google_protobuf_EnumValueOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5130 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_set_features(google_protobuf_EnumValueOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 5130–5134

```
5131 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5132 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
5133 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887877"></a>

## google_protobuf_EnumValueOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5135 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_EnumValueOptions_mutable_features(google_protobuf_EnumValueOptions * msg,upb_Arena * arena)
```

AST · строки 5135–5142

```
5136 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_EnumValueOptions_features(msg);
5137 Если (sub == NULL)
5138   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
5139   Если (sub)
5139     Вызывает google_protobuf_EnumValueOptions_set_features(msg, sub)
5141 Возвращает sub
```

<a id="sym-1887878"></a>

## google_protobuf_EnumValueOptions_set_debug_redact

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5143 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_set_debug_redact(google_protobuf_EnumValueOptions * msg,bool value)
```

AST · строки 5143–5146

```
5144 Объявляет — const upb_MiniTableField field = {3, 10, 66, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5145 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887879"></a>

## google_protobuf_EnumValueOptions_set_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5147 · function

```
UPB_INLINE void google_protobuf_EnumValueOptions_set_feature_support(google_protobuf_EnumValueOptions * msg,google_protobuf_FieldOptions_FeatureSupport * value)
```

AST · строки 5147–5151

```
5148 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(16, 24), 67, 1, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5149 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FieldOptions__FeatureSupport_msg_init)
5150 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887880"></a>

## google_protobuf_EnumValueOptions_mutable_feature_support

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5152 · function

```
UPB_INLINE struct google_protobuf_FieldOptions_FeatureSupport * google_protobuf_EnumValueOptions_mutable_feature_support(google_protobuf_EnumValueOptions * msg,upb_Arena * arena)
```

AST · строки 5152–5159

```
5153 Объявляет — struct google_protobuf_FieldOptions_FeatureSupport* sub = (struct google_protobuf_FieldOptions_FeatureSupport*)google_protobuf_EnumValueOptions_feature_support(msg);
5154 Если (sub == NULL)
5155   Записывает в sub значение (struct google_protobuf_FieldOptions_FeatureSupport*)_upb_Message_New(&google__protobuf__FieldOptions__FeatureSupport_msg_init, arena)
5156   Если (sub)
5156     Вызывает google_protobuf_EnumValueOptions_set_feature_support(msg, sub)
5158 Возвращает sub
```

<a id="sym-1887881"></a>

## google_protobuf_EnumValueOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5160 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_EnumValueOptions_mutable_uninterpreted_option(google_protobuf_EnumValueOptions * msg,size_t * size)
```

Границы Ctags · строки 5160–5171

```
5161 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5162 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5163 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
5164 Если (arr)
5165   Если (size)
5165     Записывает в *size значение arr->UPB_PRIVATE(size)
5166   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
5167 Иначе
5168   Если (size)
5168     Записывает в *size значение 0
5169   Возвращает NULL
```

<a id="sym-1887882"></a>

## google_protobuf_EnumValueOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5172 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_EnumValueOptions_resize_uninterpreted_option(google_protobuf_EnumValueOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5172–5176

```
5173 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5174 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887883"></a>

## google_protobuf_EnumValueOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5177 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_EnumValueOptions_add_uninterpreted_option(google_protobuf_EnumValueOptions * msg,upb_Arena * arena)
```

AST · строки 5177–5191

```
5178 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 32), 0, 2, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5179 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5180 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
5182 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
5184   Возвращает NULL
5186 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
5187 Если (!arr || !sub)
5187   Возвращает NULL
5188 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
5190 Возвращает sub
```

<a id="sym-1887884"></a>

## google_protobuf_ServiceOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5195 · function

```
UPB_INLINE google_protobuf_ServiceOptions * google_protobuf_ServiceOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 5195–5197

```
5196 Возвращает (google_protobuf_ServiceOptions*)_upb_Message_New(&google__protobuf__ServiceOptions_msg_init, arena)
```

<a id="sym-1887885"></a>

## google_protobuf_ServiceOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5198 · function

```
UPB_INLINE google_protobuf_ServiceOptions * google_protobuf_ServiceOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5198–5206

```
5199 Объявляет — google_protobuf_ServiceOptions* ret = google_protobuf_ServiceOptions_new(arena);
5200 Если (!ret)
5200   Возвращает NULL
5201 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ServiceOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
5203   Возвращает NULL
5205 Возвращает ret
```

<a id="sym-1887886"></a>

## google_protobuf_ServiceOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5207 · function

```
UPB_INLINE google_protobuf_ServiceOptions * google_protobuf_ServiceOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 5207–5217

```
5210 Объявляет — google_protobuf_ServiceOptions* ret = google_protobuf_ServiceOptions_new(arena);
5211 Если (!ret)
5211   Возвращает NULL
5212 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__ServiceOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
5214   Возвращает NULL
5216 Возвращает ret
```

<a id="sym-1887887"></a>

## google_protobuf_ServiceOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5218 · function

```
UPB_INLINE char * google_protobuf_ServiceOptions_serialize(const google_protobuf_ServiceOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 5218–5222

```
5219 Объявляет — char* ptr;
5220 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ServiceOptions_msg_init, 0, arena, &ptr, len)
5221 Возвращает ptr
```

<a id="sym-1887888"></a>

## google_protobuf_ServiceOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5223 · function

```
UPB_INLINE char * google_protobuf_ServiceOptions_serialize_ex(const google_protobuf_ServiceOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 5223–5228

```
5225 Объявляет — char* ptr;
5226 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__ServiceOptions_msg_init, options, arena, &ptr, len)
5227 Возвращает ptr
```

<a id="sym-1887889"></a>

## google_protobuf_ServiceOptions_clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5229 · function

```
UPB_INLINE void google_protobuf_ServiceOptions_clear_deprecated(google_protobuf_ServiceOptions * msg)
```

AST · строки 5229–5232

```
5230 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5231 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887890"></a>

## google_protobuf_ServiceOptions_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5233 · function

```
UPB_INLINE bool google_protobuf_ServiceOptions_deprecated(const google_protobuf_ServiceOptions * msg)
```

AST · строки 5233–5240

```
5234 Объявляет — bool default_val = false;
5235 Объявляет — bool ret;
5236 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5237 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5239 Возвращает ret
```

<a id="sym-1887891"></a>

## google_protobuf_ServiceOptions_has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5241 · function

```
UPB_INLINE bool google_protobuf_ServiceOptions_has_deprecated(const google_protobuf_ServiceOptions * msg)
```

AST · строки 5241–5244

```
5242 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5243 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887892"></a>

## google_protobuf_ServiceOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5245 · function

```
UPB_INLINE void google_protobuf_ServiceOptions_clear_features(google_protobuf_ServiceOptions * msg)
```

AST · строки 5245–5248

```
5246 Объявляет — const upb_MiniTableField field = {34, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5247 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887893"></a>

## google_protobuf_ServiceOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5249 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_ServiceOptions_features(const google_protobuf_ServiceOptions * msg)
```

Границы Ctags · строки 5249–5257

```
5250 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
5251 Объявляет — const google_protobuf_FeatureSet* ret;
5252 Объявляет — const upb_MiniTableField field = {34, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5253 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
5254 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5256 Возвращает ret
```

<a id="sym-1887894"></a>

## google_protobuf_ServiceOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5258 · function

```
UPB_INLINE bool google_protobuf_ServiceOptions_has_features(const google_protobuf_ServiceOptions * msg)
```

AST · строки 5258–5261

```
5259 Объявляет — const upb_MiniTableField field = {34, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5260 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887895"></a>

## google_protobuf_ServiceOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5262 · function

```
UPB_INLINE void google_protobuf_ServiceOptions_clear_uninterpreted_option(google_protobuf_ServiceOptions * msg)
```

AST · строки 5262–5265

```
5263 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5264 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887896"></a>

## google_protobuf_ServiceOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5266 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_ServiceOptions_uninterpreted_option(const google_protobuf_ServiceOptions * msg,size_t * size)
```

Границы Ctags · строки 5266–5277

```
5267 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5268 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5269 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5270 Если (arr)
5271   Если (size)
5271     Записывает в *size значение arr->UPB_PRIVATE(size)
5272   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
5273 Иначе
5274   Если (size)
5274     Записывает в *size значение 0
5275   Возвращает NULL
```

<a id="sym-1887897"></a>

## _google_protobuf_ServiceOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5278 · function

```
UPB_INLINE const upb_Array * _google_protobuf_ServiceOptions_uninterpreted_option_upb_array(const google_protobuf_ServiceOptions * msg,size_t * size)
```

AST · строки 5278–5286

```
5279 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5280 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5281 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5282 Если (size)
5283   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5285 Возвращает arr
```

<a id="sym-1887898"></a>

## _google_protobuf_ServiceOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5287 · function

```
UPB_INLINE upb_Array * _google_protobuf_ServiceOptions_uninterpreted_option_mutable_upb_array(google_protobuf_ServiceOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 5287–5296

```
5288 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5289 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5290 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
5292 Если (size)
5293   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5295 Возвращает arr
```

<a id="sym-1887899"></a>

## google_protobuf_ServiceOptions_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5298 · function

```
UPB_INLINE void google_protobuf_ServiceOptions_set_deprecated(google_protobuf_ServiceOptions * msg,bool value)
```

AST · строки 5298–5301

```
5299 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5300 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887900"></a>

## google_protobuf_ServiceOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5302 · function

```
UPB_INLINE void google_protobuf_ServiceOptions_set_features(google_protobuf_ServiceOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 5302–5306

```
5303 Объявляет — const upb_MiniTableField field = {34, UPB_SIZE(12, 16), 65, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5304 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
5305 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887901"></a>

## google_protobuf_ServiceOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5307 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_ServiceOptions_mutable_features(google_protobuf_ServiceOptions * msg,upb_Arena * arena)
```

AST · строки 5307–5314

```
5308 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_ServiceOptions_features(msg);
5309 Если (sub == NULL)
5310   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
5311   Если (sub)
5311     Вызывает google_protobuf_ServiceOptions_set_features(msg, sub)
5313 Возвращает sub
```

<a id="sym-1887902"></a>

## google_protobuf_ServiceOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5315 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_ServiceOptions_mutable_uninterpreted_option(google_protobuf_ServiceOptions * msg,size_t * size)
```

Границы Ctags · строки 5315–5326

```
5316 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5317 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5318 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
5319 Если (arr)
5320   Если (size)
5320     Записывает в *size значение arr->UPB_PRIVATE(size)
5321   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
5322 Иначе
5323   Если (size)
5323     Записывает в *size значение 0
5324   Возвращает NULL
```

<a id="sym-1887903"></a>

## google_protobuf_ServiceOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5327 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_ServiceOptions_resize_uninterpreted_option(google_protobuf_ServiceOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5327–5331

```
5328 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5329 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887904"></a>

## google_protobuf_ServiceOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5332 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_ServiceOptions_add_uninterpreted_option(google_protobuf_ServiceOptions * msg,upb_Arena * arena)
```

AST · строки 5332–5346

```
5333 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(16, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5334 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5335 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
5337 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
5339   Возвращает NULL
5341 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
5342 Если (!arr || !sub)
5342   Возвращает NULL
5343 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
5345 Возвращает sub
```

<a id="sym-1887905"></a>

## google_protobuf_MethodOptions_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5350 · function

```
UPB_INLINE google_protobuf_MethodOptions * google_protobuf_MethodOptions_new(upb_Arena * arena)
```

Границы Ctags · строки 5350–5352

```
5351 Возвращает (google_protobuf_MethodOptions*)_upb_Message_New(&google__protobuf__MethodOptions_msg_init, arena)
```

<a id="sym-1887906"></a>

## google_protobuf_MethodOptions_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5353 · function

```
UPB_INLINE google_protobuf_MethodOptions * google_protobuf_MethodOptions_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5353–5361

```
5354 Объявляет — google_protobuf_MethodOptions* ret = google_protobuf_MethodOptions_new(arena);
5355 Если (!ret)
5355   Возвращает NULL
5356 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__MethodOptions_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
5358   Возвращает NULL
5360 Возвращает ret
```

<a id="sym-1887907"></a>

## google_protobuf_MethodOptions_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5362 · function

```
UPB_INLINE google_protobuf_MethodOptions * google_protobuf_MethodOptions_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 5362–5372

```
5365 Объявляет — google_protobuf_MethodOptions* ret = google_protobuf_MethodOptions_new(arena);
5366 Если (!ret)
5366   Возвращает NULL
5367 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__MethodOptions_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
5369   Возвращает NULL
5371 Возвращает ret
```

<a id="sym-1887908"></a>

## google_protobuf_MethodOptions_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5373 · function

```
UPB_INLINE char * google_protobuf_MethodOptions_serialize(const google_protobuf_MethodOptions * msg,upb_Arena * arena,size_t * len)
```

AST · строки 5373–5377

```
5374 Объявляет — char* ptr;
5375 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__MethodOptions_msg_init, 0, arena, &ptr, len)
5376 Возвращает ptr
```

<a id="sym-1887909"></a>

## google_protobuf_MethodOptions_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5378 · function

```
UPB_INLINE char * google_protobuf_MethodOptions_serialize_ex(const google_protobuf_MethodOptions * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 5378–5383

```
5380 Объявляет — char* ptr;
5381 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__MethodOptions_msg_init, options, arena, &ptr, len)
5382 Возвращает ptr
```

<a id="sym-1887910"></a>

## google_protobuf_MethodOptions_clear_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5384 · function

```
UPB_INLINE void google_protobuf_MethodOptions_clear_deprecated(google_protobuf_MethodOptions * msg)
```

AST · строки 5384–5387

```
5385 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5386 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887911"></a>

## google_protobuf_MethodOptions_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5388 · function

```
UPB_INLINE bool google_protobuf_MethodOptions_deprecated(const google_protobuf_MethodOptions * msg)
```

AST · строки 5388–5395

```
5389 Объявляет — bool default_val = false;
5390 Объявляет — bool ret;
5391 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5392 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5394 Возвращает ret
```

<a id="sym-1887912"></a>

## google_protobuf_MethodOptions_has_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5396 · function

```
UPB_INLINE bool google_protobuf_MethodOptions_has_deprecated(const google_protobuf_MethodOptions * msg)
```

AST · строки 5396–5399

```
5397 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5398 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887913"></a>

## google_protobuf_MethodOptions_clear_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5400 · function

```
UPB_INLINE void google_protobuf_MethodOptions_clear_idempotency_level(google_protobuf_MethodOptions * msg)
```

AST · строки 5400–5403

```
5401 Объявляет — const upb_MiniTableField field = {34, 12, 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5402 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887914"></a>

## google_protobuf_MethodOptions_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5404 · function

```
UPB_INLINE int32_t google_protobuf_MethodOptions_idempotency_level(const google_protobuf_MethodOptions * msg)
```

AST · строки 5404–5411

```
5405 Объявляет — int32_t default_val = 0;
5406 Объявляет — int32_t ret;
5407 Объявляет — const upb_MiniTableField field = {34, 12, 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5408 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5410 Возвращает ret
```

<a id="sym-1887915"></a>

## google_protobuf_MethodOptions_has_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5412 · function

```
UPB_INLINE bool google_protobuf_MethodOptions_has_idempotency_level(const google_protobuf_MethodOptions * msg)
```

AST · строки 5412–5415

```
5413 Объявляет — const upb_MiniTableField field = {34, 12, 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5414 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887916"></a>

## google_protobuf_MethodOptions_clear_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5416 · function

```
UPB_INLINE void google_protobuf_MethodOptions_clear_features(google_protobuf_MethodOptions * msg)
```

AST · строки 5416–5419

```
5417 Объявляет — const upb_MiniTableField field = {35, 16, 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5418 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887917"></a>

## google_protobuf_MethodOptions_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5420 · function

```
UPB_INLINE const google_protobuf_FeatureSet * google_protobuf_MethodOptions_features(const google_protobuf_MethodOptions * msg)
```

Границы Ctags · строки 5420–5428

```
5421 Объявляет — const google_protobuf_FeatureSet* default_val = NULL;
5422 Объявляет — const google_protobuf_FeatureSet* ret;
5423 Объявляет — const upb_MiniTableField field = {35, 16, 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5424 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
5425 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5427 Возвращает ret
```

<a id="sym-1887918"></a>

## google_protobuf_MethodOptions_has_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5429 · function

```
UPB_INLINE bool google_protobuf_MethodOptions_has_features(const google_protobuf_MethodOptions * msg)
```

AST · строки 5429–5432

```
5430 Объявляет — const upb_MiniTableField field = {35, 16, 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5431 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887919"></a>

## google_protobuf_MethodOptions_clear_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5433 · function

```
UPB_INLINE void google_protobuf_MethodOptions_clear_uninterpreted_option(google_protobuf_MethodOptions * msg)
```

AST · строки 5433–5436

```
5434 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5435 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887920"></a>

## google_protobuf_MethodOptions_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5437 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption * const * google_protobuf_MethodOptions_uninterpreted_option(const google_protobuf_MethodOptions * msg,size_t * size)
```

Границы Ctags · строки 5437–5448

```
5438 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5439 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5440 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5441 Если (arr)
5442   Если (size)
5442     Записывает в *size значение arr->UPB_PRIVATE(size)
5443   Возвращает (const google_protobuf_UninterpretedOption* const*)upb_Array_DataPtr(arr)
5444 Иначе
5445   Если (size)
5445     Записывает в *size значение 0
5446   Возвращает NULL
```

<a id="sym-1887921"></a>

## _google_protobuf_MethodOptions_uninterpreted_option_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5449 · function

```
UPB_INLINE const upb_Array * _google_protobuf_MethodOptions_uninterpreted_option_upb_array(const google_protobuf_MethodOptions * msg,size_t * size)
```

AST · строки 5449–5457

```
5450 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5451 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5452 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5453 Если (size)
5454   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5456 Возвращает arr
```

<a id="sym-1887922"></a>

## _google_protobuf_MethodOptions_uninterpreted_option_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5458 · function

```
UPB_INLINE upb_Array * _google_protobuf_MethodOptions_uninterpreted_option_mutable_upb_array(google_protobuf_MethodOptions * msg,size_t * size,upb_Arena * arena)
```

AST · строки 5458–5467

```
5459 Объявляет — const upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5460 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5461 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
5463 Если (size)
5464   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5466 Возвращает arr
```

<a id="sym-1887923"></a>

## google_protobuf_MethodOptions_set_deprecated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5469 · function

```
UPB_INLINE void google_protobuf_MethodOptions_set_deprecated(google_protobuf_MethodOptions * msg,bool value)
```

AST · строки 5469–5472

```
5470 Объявляет — const upb_MiniTableField field = {33, 9, 64, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5471 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887924"></a>

## google_protobuf_MethodOptions_set_idempotency_level

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5473 · function

```
UPB_INLINE void google_protobuf_MethodOptions_set_idempotency_level(google_protobuf_MethodOptions * msg,int32_t value)
```

AST · строки 5473–5476

```
5474 Объявляет — const upb_MiniTableField field = {34, 12, 65, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5475 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887925"></a>

## google_protobuf_MethodOptions_set_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5477 · function

```
UPB_INLINE void google_protobuf_MethodOptions_set_features(google_protobuf_MethodOptions * msg,google_protobuf_FeatureSet * value)
```

AST · строки 5477–5481

```
5478 Объявляет — const upb_MiniTableField field = {35, 16, 66, 0, 11, (int)kUpb_FieldMode_Scalar | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5479 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__FeatureSet_msg_init)
5480 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887926"></a>

## google_protobuf_MethodOptions_mutable_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5482 · function

```
UPB_INLINE struct google_protobuf_FeatureSet * google_protobuf_MethodOptions_mutable_features(google_protobuf_MethodOptions * msg,upb_Arena * arena)
```

AST · строки 5482–5489

```
5483 Объявляет — struct google_protobuf_FeatureSet* sub = (struct google_protobuf_FeatureSet*)google_protobuf_MethodOptions_features(msg);
5484 Если (sub == NULL)
5485   Записывает в sub значение (struct google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
5486   Если (sub)
5486     Вызывает google_protobuf_MethodOptions_set_features(msg, sub)
5488 Возвращает sub
```

<a id="sym-1887927"></a>

## google_protobuf_MethodOptions_mutable_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5490 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_MethodOptions_mutable_uninterpreted_option(google_protobuf_MethodOptions * msg,size_t * size)
```

Границы Ctags · строки 5490–5501

```
5491 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5492 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5493 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
5494 Если (arr)
5495   Если (size)
5495     Записывает в *size значение arr->UPB_PRIVATE(size)
5496   Возвращает (google_protobuf_UninterpretedOption**)upb_Array_MutableDataPtr(arr)
5497 Иначе
5498   Если (size)
5498     Записывает в *size значение 0
5499   Возвращает NULL
```

<a id="sym-1887928"></a>

## google_protobuf_MethodOptions_resize_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5502 · function

```
UPB_INLINE google_protobuf_UninterpretedOption ** google_protobuf_MethodOptions_resize_uninterpreted_option(google_protobuf_MethodOptions * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5502–5506

```
5503 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5504 Возвращает (google_protobuf_UninterpretedOption**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887929"></a>

## google_protobuf_MethodOptions_add_uninterpreted_option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5507 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption * google_protobuf_MethodOptions_add_uninterpreted_option(google_protobuf_MethodOptions * msg,upb_Arena * arena)
```

AST · строки 5507–5521

```
5508 Объявляет — upb_MiniTableField field = {999, UPB_SIZE(20, 24), 0, 1, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5509 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption_msg_init)
5510 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
5512 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
5514   Возвращает NULL
5516 Объявляет — struct google_protobuf_UninterpretedOption* sub = (struct google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena);
5517 Если (!arr || !sub)
5517   Возвращает NULL
5518 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
5520 Возвращает sub
```

<a id="sym-1887930"></a>

## google_protobuf_UninterpretedOption_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5525 · function

```
UPB_INLINE google_protobuf_UninterpretedOption * google_protobuf_UninterpretedOption_new(upb_Arena * arena)
```

Границы Ctags · строки 5525–5527

```
5526 Возвращает (google_protobuf_UninterpretedOption*)_upb_Message_New(&google__protobuf__UninterpretedOption_msg_init, arena)
```

<a id="sym-1887931"></a>

## google_protobuf_UninterpretedOption_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5528 · function

```
UPB_INLINE google_protobuf_UninterpretedOption * google_protobuf_UninterpretedOption_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5528–5536

```
5529 Объявляет — google_protobuf_UninterpretedOption* ret = google_protobuf_UninterpretedOption_new(arena);
5530 Если (!ret)
5530   Возвращает NULL
5531 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__UninterpretedOption_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
5533   Возвращает NULL
5535 Возвращает ret
```

<a id="sym-1887932"></a>

## google_protobuf_UninterpretedOption_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5537 · function

```
UPB_INLINE google_protobuf_UninterpretedOption * google_protobuf_UninterpretedOption_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 5537–5547

```
5540 Объявляет — google_protobuf_UninterpretedOption* ret = google_protobuf_UninterpretedOption_new(arena);
5541 Если (!ret)
5541   Возвращает NULL
5542 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__UninterpretedOption_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
5544   Возвращает NULL
5546 Возвращает ret
```

<a id="sym-1887933"></a>

## google_protobuf_UninterpretedOption_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5548 · function

```
UPB_INLINE char * google_protobuf_UninterpretedOption_serialize(const google_protobuf_UninterpretedOption * msg,upb_Arena * arena,size_t * len)
```

AST · строки 5548–5552

```
5549 Объявляет — char* ptr;
5550 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__UninterpretedOption_msg_init, 0, arena, &ptr, len)
5551 Возвращает ptr
```

<a id="sym-1887934"></a>

## google_protobuf_UninterpretedOption_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5553 · function

```
UPB_INLINE char * google_protobuf_UninterpretedOption_serialize_ex(const google_protobuf_UninterpretedOption * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 5553–5558

```
5555 Объявляет — char* ptr;
5556 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__UninterpretedOption_msg_init, options, arena, &ptr, len)
5557 Возвращает ptr
```

<a id="sym-1887935"></a>

## google_protobuf_UninterpretedOption_clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5559 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_clear_name(google_protobuf_UninterpretedOption * msg)
```

AST · строки 5559–5562

```
5560 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 64), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5561 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887936"></a>

## google_protobuf_UninterpretedOption_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5563 · function

```
UPB_INLINE const google_protobuf_UninterpretedOption_NamePart * const * google_protobuf_UninterpretedOption_name(const google_protobuf_UninterpretedOption * msg,size_t * size)
```

Границы Ctags · строки 5563–5574

```
5564 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 64), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5565 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption__NamePart_msg_init)
5566 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5567 Если (arr)
5568   Если (size)
5568     Записывает в *size значение arr->UPB_PRIVATE(size)
5569   Возвращает (const google_protobuf_UninterpretedOption_NamePart* const*)upb_Array_DataPtr(arr)
5570 Иначе
5571   Если (size)
5571     Записывает в *size значение 0
5572   Возвращает NULL
```

<a id="sym-1887937"></a>

## _google_protobuf_UninterpretedOption_name_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5575 · function

```
UPB_INLINE const upb_Array * _google_protobuf_UninterpretedOption_name_upb_array(const google_protobuf_UninterpretedOption * msg,size_t * size)
```

AST · строки 5575–5583

```
5576 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 64), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5577 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption__NamePart_msg_init)
5578 Объявляет — const upb_Array* arr = upb_Message_GetArray(UPB_UPCAST(msg), &field);
5579 Если (size)
5580   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5582 Возвращает arr
```

<a id="sym-1887938"></a>

## _google_protobuf_UninterpretedOption_name_mutable_upb_array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5584 · function

```
UPB_INLINE upb_Array * _google_protobuf_UninterpretedOption_name_mutable_upb_array(google_protobuf_UninterpretedOption * msg,size_t * size,upb_Arena * arena)
```

AST · строки 5584–5593

```
5585 Объявляет — const upb_MiniTableField field = {2, UPB_SIZE(12, 64), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5586 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption__NamePart_msg_init)
5587 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(UPB_UPCAST(msg), &field, arena);
5589 Если (size)
5590   Записывает в *size значение arr ? arr->UPB_PRIVATE(size) : 0
5592 Возвращает arr
```

<a id="sym-1887939"></a>

## google_protobuf_UninterpretedOption_clear_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5594 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_clear_identifier_value(google_protobuf_UninterpretedOption * msg)
```

AST · строки 5594–5597

```
5595 Объявляет — const upb_MiniTableField field = {3, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5596 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887940"></a>

## google_protobuf_UninterpretedOption_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5598 · function

```
UPB_INLINE upb_StringView google_protobuf_UninterpretedOption_identifier_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5598–5605

```
5599 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
5600 Объявляет — upb_StringView ret;
5601 Объявляет — const upb_MiniTableField field = {3, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5602 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5604 Возвращает ret
```

<a id="sym-1887941"></a>

## google_protobuf_UninterpretedOption_has_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5606 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_has_identifier_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5606–5609

```
5607 Объявляет — const upb_MiniTableField field = {3, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5608 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887942"></a>

## google_protobuf_UninterpretedOption_clear_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5610 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_clear_positive_int_value(google_protobuf_UninterpretedOption * msg)
```

AST · строки 5610–5613

```
5611 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(40, 72), 65, kUpb_NoSub, 4, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5612 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887943"></a>

## google_protobuf_UninterpretedOption_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5614 · function

```
UPB_INLINE uint64_t google_protobuf_UninterpretedOption_positive_int_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5614–5621

```
5615 Объявляет — uint64_t default_val = (uint64_t)0ull;
5616 Объявляет — uint64_t ret;
5617 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(40, 72), 65, kUpb_NoSub, 4, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5618 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5620 Возвращает ret
```

<a id="sym-1887944"></a>

## google_protobuf_UninterpretedOption_has_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5622 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_has_positive_int_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5622–5625

```
5623 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(40, 72), 65, kUpb_NoSub, 4, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5624 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887945"></a>

## google_protobuf_UninterpretedOption_clear_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5626 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_clear_negative_int_value(google_protobuf_UninterpretedOption * msg)
```

AST · строки 5626–5629

```
5627 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(48, 80), 66, kUpb_NoSub, 3, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5628 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887946"></a>

## google_protobuf_UninterpretedOption_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5630 · function

```
UPB_INLINE int64_t google_protobuf_UninterpretedOption_negative_int_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5630–5637

```
5631 Объявляет — int64_t default_val = (int64_t)0ll;
5632 Объявляет — int64_t ret;
5633 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(48, 80), 66, kUpb_NoSub, 3, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5634 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5636 Возвращает ret
```

<a id="sym-1887947"></a>

## google_protobuf_UninterpretedOption_has_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5638 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_has_negative_int_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5638–5641

```
5639 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(48, 80), 66, kUpb_NoSub, 3, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5640 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887948"></a>

## google_protobuf_UninterpretedOption_clear_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5642 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_clear_double_value(google_protobuf_UninterpretedOption * msg)
```

AST · строки 5642–5645

```
5643 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(56, 88), 67, kUpb_NoSub, 1, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5644 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887949"></a>

## google_protobuf_UninterpretedOption_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5646 · function

```
UPB_INLINE double google_protobuf_UninterpretedOption_double_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5646–5653

```
5647 Объявляет — double default_val = 0;
5648 Объявляет — double ret;
5649 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(56, 88), 67, kUpb_NoSub, 1, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5650 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5652 Возвращает ret
```

<a id="sym-1887950"></a>

## google_protobuf_UninterpretedOption_has_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5654 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_has_double_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5654–5657

```
5655 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(56, 88), 67, kUpb_NoSub, 1, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5656 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887951"></a>

## google_protobuf_UninterpretedOption_clear_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5658 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_clear_string_value(google_protobuf_UninterpretedOption * msg)
```

AST · строки 5658–5661

```
5659 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(24, 32), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5660 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887952"></a>

## google_protobuf_UninterpretedOption_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5662 · function

```
UPB_INLINE upb_StringView google_protobuf_UninterpretedOption_string_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5662–5669

```
5663 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
5664 Объявляет — upb_StringView ret;
5665 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(24, 32), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5666 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5668 Возвращает ret
```

<a id="sym-1887953"></a>

## google_protobuf_UninterpretedOption_has_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5670 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_has_string_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5670–5673

```
5671 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(24, 32), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5672 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887954"></a>

## google_protobuf_UninterpretedOption_clear_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5674 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_clear_aggregate_value(google_protobuf_UninterpretedOption * msg)
```

AST · строки 5674–5677

```
5675 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 48), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5676 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887955"></a>

## google_protobuf_UninterpretedOption_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5678 · function

```
UPB_INLINE upb_StringView google_protobuf_UninterpretedOption_aggregate_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5678–5685

```
5679 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
5680 Объявляет — upb_StringView ret;
5681 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 48), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5682 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5684 Возвращает ret
```

<a id="sym-1887956"></a>

## google_protobuf_UninterpretedOption_has_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5686 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_has_aggregate_value(const google_protobuf_UninterpretedOption * msg)
```

AST · строки 5686–5689

```
5687 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 48), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5688 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887957"></a>

## google_protobuf_UninterpretedOption_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5691 · function

```
UPB_INLINE google_protobuf_UninterpretedOption_NamePart ** google_protobuf_UninterpretedOption_mutable_name(google_protobuf_UninterpretedOption * msg,size_t * size)
```

Границы Ctags · строки 5691–5702

```
5692 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 64), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5693 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption__NamePart_msg_init)
5694 Объявляет — upb_Array* arr = upb_Message_GetMutableArray(UPB_UPCAST(msg), &field);
5695 Если (arr)
5696   Если (size)
5696     Записывает в *size значение arr->UPB_PRIVATE(size)
5697   Возвращает (google_protobuf_UninterpretedOption_NamePart**)upb_Array_MutableDataPtr(arr)
5698 Иначе
5699   Если (size)
5699     Записывает в *size значение 0
5700   Возвращает NULL
```

<a id="sym-1887958"></a>

## google_protobuf_UninterpretedOption_resize_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5703 · function

```
UPB_INLINE google_protobuf_UninterpretedOption_NamePart ** google_protobuf_UninterpretedOption_resize_name(google_protobuf_UninterpretedOption * msg,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5703–5707

```
5704 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 64), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5705 Возвращает (google_protobuf_UninterpretedOption_NamePart**)upb_Message_ResizeArrayUninitialized(UPB_UPCAST(msg), &field, size, arena)
```

<a id="sym-1887959"></a>

## google_protobuf_UninterpretedOption_add_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5708 · function

```
UPB_INLINE struct google_protobuf_UninterpretedOption_NamePart * google_protobuf_UninterpretedOption_add_name(google_protobuf_UninterpretedOption * msg,upb_Arena * arena)
```

AST · строки 5708–5722

```
5709 Объявляет — upb_MiniTableField field = {2, UPB_SIZE(12, 64), 0, 0, 11, (int)kUpb_FieldMode_Array | ((int)UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte) << kUpb_FieldRep_Shift)};
5710 Вызывает UPB_PRIVATE(_upb_MiniTable_StrongReference)(&google__protobuf__UninterpretedOption__NamePart_msg_init)
5711 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray( UPB_UPCAST(msg), &field, arena);
5713 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)( arr, arr->UPB_PRIVATE(size) + 1, arena))
5715   Возвращает NULL
5717 Объявляет — struct google_protobuf_UninterpretedOption_NamePart* sub = (struct google_protobuf_UninterpretedOption_NamePart*)_upb_Message_New(&google__protobuf__UninterpretedOption__NamePart_msg_init, arena);
5718 Если (!arr || !sub)
5718   Возвращает NULL
5719 Вызывает UPB_PRIVATE(_upb_Array_Set) (arr, arr->UPB_PRIVATE(size) - 1, &sub, sizeof(sub))
5721 Возвращает sub
```

<a id="sym-1887960"></a>

## google_protobuf_UninterpretedOption_set_identifier_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5723 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_set_identifier_value(google_protobuf_UninterpretedOption * msg,upb_StringView value)
```

AST · строки 5723–5726

```
5724 Объявляет — const upb_MiniTableField field = {3, 16, 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5725 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887961"></a>

## google_protobuf_UninterpretedOption_set_positive_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5727 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_set_positive_int_value(google_protobuf_UninterpretedOption * msg,uint64_t value)
```

AST · строки 5727–5730

```
5728 Объявляет — const upb_MiniTableField field = {4, UPB_SIZE(40, 72), 65, kUpb_NoSub, 4, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5729 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887962"></a>

## google_protobuf_UninterpretedOption_set_negative_int_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5731 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_set_negative_int_value(google_protobuf_UninterpretedOption * msg,int64_t value)
```

AST · строки 5731–5734

```
5732 Объявляет — const upb_MiniTableField field = {5, UPB_SIZE(48, 80), 66, kUpb_NoSub, 3, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5733 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887963"></a>

## google_protobuf_UninterpretedOption_set_double_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5735 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_set_double_value(google_protobuf_UninterpretedOption * msg,double value)
```

AST · строки 5735–5738

```
5736 Объявляет — const upb_MiniTableField field = {6, UPB_SIZE(56, 88), 67, kUpb_NoSub, 1, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_8Byte << kUpb_FieldRep_Shift)};
5737 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887964"></a>

## google_protobuf_UninterpretedOption_set_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5739 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_set_string_value(google_protobuf_UninterpretedOption * msg,upb_StringView value)
```

AST · строки 5739–5742

```
5740 Объявляет — const upb_MiniTableField field = {7, UPB_SIZE(24, 32), 68, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5741 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887965"></a>

## google_protobuf_UninterpretedOption_set_aggregate_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5743 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_set_aggregate_value(google_protobuf_UninterpretedOption * msg,upb_StringView value)
```

AST · строки 5743–5746

```
5744 Объявляет — const upb_MiniTableField field = {8, UPB_SIZE(32, 48), 69, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5745 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887966"></a>

## google_protobuf_UninterpretedOption_NamePart_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5750 · function

```
UPB_INLINE google_protobuf_UninterpretedOption_NamePart * google_protobuf_UninterpretedOption_NamePart_new(upb_Arena * arena)
```

Границы Ctags · строки 5750–5752

```
5751 Возвращает (google_protobuf_UninterpretedOption_NamePart*)_upb_Message_New(&google__protobuf__UninterpretedOption__NamePart_msg_init, arena)
```

<a id="sym-1887967"></a>

## google_protobuf_UninterpretedOption_NamePart_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5753 · function

```
UPB_INLINE google_protobuf_UninterpretedOption_NamePart * google_protobuf_UninterpretedOption_NamePart_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5753–5761

```
5754 Объявляет — google_protobuf_UninterpretedOption_NamePart* ret = google_protobuf_UninterpretedOption_NamePart_new(arena);
5755 Если (!ret)
5755   Возвращает NULL
5756 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__UninterpretedOption__NamePart_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
5758   Возвращает NULL
5760 Возвращает ret
```

<a id="sym-1887968"></a>

## google_protobuf_UninterpretedOption_NamePart_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5762 · function

```
UPB_INLINE google_protobuf_UninterpretedOption_NamePart * google_protobuf_UninterpretedOption_NamePart_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 5762–5772

```
5765 Объявляет — google_protobuf_UninterpretedOption_NamePart* ret = google_protobuf_UninterpretedOption_NamePart_new(arena);
5766 Если (!ret)
5766   Возвращает NULL
5767 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__UninterpretedOption__NamePart_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
5769   Возвращает NULL
5771 Возвращает ret
```

<a id="sym-1887969"></a>

## google_protobuf_UninterpretedOption_NamePart_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5773 · function

```
UPB_INLINE char * google_protobuf_UninterpretedOption_NamePart_serialize(const google_protobuf_UninterpretedOption_NamePart * msg,upb_Arena * arena,size_t * len)
```

AST · строки 5773–5777

```
5774 Объявляет — char* ptr;
5775 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__UninterpretedOption__NamePart_msg_init, 0, arena, &ptr, len)
5776 Возвращает ptr
```

<a id="sym-1887970"></a>

## google_protobuf_UninterpretedOption_NamePart_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5778 · function

```
UPB_INLINE char * google_protobuf_UninterpretedOption_NamePart_serialize_ex(const google_protobuf_UninterpretedOption_NamePart * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 5778–5783

```
5780 Объявляет — char* ptr;
5781 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__UninterpretedOption__NamePart_msg_init, options, arena, &ptr, len)
5782 Возвращает ptr
```

<a id="sym-1887971"></a>

## google_protobuf_UninterpretedOption_NamePart_clear_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5784 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_NamePart_clear_name_part(google_protobuf_UninterpretedOption_NamePart * msg)
```

AST · строки 5784–5787

```
5785 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5786 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887972"></a>

## google_protobuf_UninterpretedOption_NamePart_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5788 · function

```
UPB_INLINE upb_StringView google_protobuf_UninterpretedOption_NamePart_name_part(const google_protobuf_UninterpretedOption_NamePart * msg)
```

AST · строки 5788–5795

```
5789 Объявляет — upb_StringView default_val = upb_StringView_FromString("");
5790 Объявляет — upb_StringView ret;
5791 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5792 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5794 Возвращает ret
```

<a id="sym-1887973"></a>

## google_protobuf_UninterpretedOption_NamePart_has_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5796 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_NamePart_has_name_part(const google_protobuf_UninterpretedOption_NamePart * msg)
```

AST · строки 5796–5799

```
5797 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5798 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887974"></a>

## google_protobuf_UninterpretedOption_NamePart_clear_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5800 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_NamePart_clear_is_extension(google_protobuf_UninterpretedOption_NamePart * msg)
```

AST · строки 5800–5803

```
5801 Объявляет — const upb_MiniTableField field = {2, 9, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5802 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887975"></a>

## google_protobuf_UninterpretedOption_NamePart_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5804 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_NamePart_is_extension(const google_protobuf_UninterpretedOption_NamePart * msg)
```

AST · строки 5804–5811

```
5805 Объявляет — bool default_val = false;
5806 Объявляет — bool ret;
5807 Объявляет — const upb_MiniTableField field = {2, 9, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5808 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5810 Возвращает ret
```

<a id="sym-1887976"></a>

## google_protobuf_UninterpretedOption_NamePart_has_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5812 · function

```
UPB_INLINE bool google_protobuf_UninterpretedOption_NamePart_has_is_extension(const google_protobuf_UninterpretedOption_NamePart * msg)
```

AST · строки 5812–5815

```
5813 Объявляет — const upb_MiniTableField field = {2, 9, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5814 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887977"></a>

## google_protobuf_UninterpretedOption_NamePart_set_name_part

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5817 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_NamePart_set_name_part(google_protobuf_UninterpretedOption_NamePart * msg,upb_StringView value)
```

AST · строки 5817–5820

```
5818 Объявляет — const upb_MiniTableField field = {1, UPB_SIZE(12, 16), 64, kUpb_NoSub, 12, (int)kUpb_FieldMode_Scalar | (int)kUpb_LabelFlags_IsAlternate | ((int)kUpb_FieldRep_StringView << kUpb_FieldRep_Shift)};
5819 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887978"></a>

## google_protobuf_UninterpretedOption_NamePart_set_is_extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5821 · function

```
UPB_INLINE void google_protobuf_UninterpretedOption_NamePart_set_is_extension(google_protobuf_UninterpretedOption_NamePart * msg,bool value)
```

AST · строки 5821–5824

```
5822 Объявляет — const upb_MiniTableField field = {2, 9, 65, kUpb_NoSub, 8, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_1Byte << kUpb_FieldRep_Shift)};
5823 Вызывает upb_Message_SetBaseField((upb_Message *)msg, &field, &value)
```

<a id="sym-1887979"></a>

## google_protobuf_FeatureSet_new

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5828 · function

```
UPB_INLINE google_protobuf_FeatureSet * google_protobuf_FeatureSet_new(upb_Arena * arena)
```

Границы Ctags · строки 5828–5830

```
5829 Возвращает (google_protobuf_FeatureSet*)_upb_Message_New(&google__protobuf__FeatureSet_msg_init, arena)
```

<a id="sym-1887980"></a>

## google_protobuf_FeatureSet_parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5831 · function

```
UPB_INLINE google_protobuf_FeatureSet * google_protobuf_FeatureSet_parse(const char * buf,size_t size,upb_Arena * arena)
```

Границы Ctags · строки 5831–5839

```
5832 Объявляет — google_protobuf_FeatureSet* ret = google_protobuf_FeatureSet_new(arena);
5833 Если (!ret)
5833   Возвращает NULL
5834 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FeatureSet_msg_init, NULL, 0, arena) != kUpb_DecodeStatus_Ok)
5836   Возвращает NULL
5838 Возвращает ret
```

<a id="sym-1887981"></a>

## google_protobuf_FeatureSet_parse_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5840 · function

```
UPB_INLINE google_protobuf_FeatureSet * google_protobuf_FeatureSet_parse_ex(const char * buf,size_t size,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Границы Ctags · строки 5840–5850

```
5843 Объявляет — google_protobuf_FeatureSet* ret = google_protobuf_FeatureSet_new(arena);
5844 Если (!ret)
5844   Возвращает NULL
5845 Если (upb_Decode(buf, size, UPB_UPCAST(ret), &google__protobuf__FeatureSet_msg_init, extreg, options, arena) != kUpb_DecodeStatus_Ok)
5847   Возвращает NULL
5849 Возвращает ret
```

<a id="sym-1887982"></a>

## google_protobuf_FeatureSet_serialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5851 · function

```
UPB_INLINE char * google_protobuf_FeatureSet_serialize(const google_protobuf_FeatureSet * msg,upb_Arena * arena,size_t * len)
```

AST · строки 5851–5855

```
5852 Объявляет — char* ptr;
5853 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FeatureSet_msg_init, 0, arena, &ptr, len)
5854 Возвращает ptr
```

<a id="sym-1887983"></a>

## google_protobuf_FeatureSet_serialize_ex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5856 · function

```
UPB_INLINE char * google_protobuf_FeatureSet_serialize_ex(const google_protobuf_FeatureSet * msg,int options,upb_Arena * arena,size_t * len)
```

AST · строки 5856–5861

```
5858 Объявляет — char* ptr;
5859 Операция — (void)upb_Encode(UPB_UPCAST(msg), &google__protobuf__FeatureSet_msg_init, options, arena, &ptr, len)
5860 Возвращает ptr
```

<a id="sym-1887984"></a>

## google_protobuf_FeatureSet_clear_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5862 · function

```
UPB_INLINE void google_protobuf_FeatureSet_clear_field_presence(google_protobuf_FeatureSet * msg)
```

AST · строки 5862–5865

```
5863 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5864 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887985"></a>

## google_protobuf_FeatureSet_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5866 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSet_field_presence(const google_protobuf_FeatureSet * msg)
```

AST · строки 5866–5873

```
5867 Объявляет — int32_t default_val = 0;
5868 Объявляет — int32_t ret;
5869 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5870 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5872 Возвращает ret
```

<a id="sym-1887986"></a>

## google_protobuf_FeatureSet_has_field_presence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5874 · function

```
UPB_INLINE bool google_protobuf_FeatureSet_has_field_presence(const google_protobuf_FeatureSet * msg)
```

AST · строки 5874–5877

```
5875 Объявляет — const upb_MiniTableField field = {1, 12, 64, 0, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5876 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887987"></a>

## google_protobuf_FeatureSet_clear_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5878 · function

```
UPB_INLINE void google_protobuf_FeatureSet_clear_enum_type(google_protobuf_FeatureSet * msg)
```

AST · строки 5878–5881

```
5879 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5880 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887988"></a>

## google_protobuf_FeatureSet_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5882 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSet_enum_type(const google_protobuf_FeatureSet * msg)
```

AST · строки 5882–5889

```
5883 Объявляет — int32_t default_val = 0;
5884 Объявляет — int32_t ret;
5885 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5886 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5888 Возвращает ret
```

<a id="sym-1887989"></a>

## google_protobuf_FeatureSet_has_enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5890 · function

```
UPB_INLINE bool google_protobuf_FeatureSet_has_enum_type(const google_protobuf_FeatureSet * msg)
```

AST · строки 5890–5893

```
5891 Объявляет — const upb_MiniTableField field = {2, 16, 65, 1, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5892 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887990"></a>

## google_protobuf_FeatureSet_clear_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5894 · function

```
UPB_INLINE void google_protobuf_FeatureSet_clear_repeated_field_encoding(google_protobuf_FeatureSet * msg)
```

AST · строки 5894–5897

```
5895 Объявляет — const upb_MiniTableField field = {3, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5896 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887991"></a>

## google_protobuf_FeatureSet_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5898 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSet_repeated_field_encoding(const google_protobuf_FeatureSet * msg)
```

AST · строки 5898–5905

```
5899 Объявляет — int32_t default_val = 0;
5900 Объявляет — int32_t ret;
5901 Объявляет — const upb_MiniTableField field = {3, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5902 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5904 Возвращает ret
```

<a id="sym-1887992"></a>

## google_protobuf_FeatureSet_has_repeated_field_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5906 · function

```
UPB_INLINE bool google_protobuf_FeatureSet_has_repeated_field_encoding(const google_protobuf_FeatureSet * msg)
```

AST · строки 5906–5909

```
5907 Объявляет — const upb_MiniTableField field = {3, 20, 66, 2, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5908 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887993"></a>

## google_protobuf_FeatureSet_clear_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5910 · function

```
UPB_INLINE void google_protobuf_FeatureSet_clear_utf8_validation(google_protobuf_FeatureSet * msg)
```

AST · строки 5910–5913

```
5911 Объявляет — const upb_MiniTableField field = {4, 24, 67, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5912 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887994"></a>

## google_protobuf_FeatureSet_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5914 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSet_utf8_validation(const google_protobuf_FeatureSet * msg)
```

AST · строки 5914–5921

```
5915 Объявляет — int32_t default_val = 0;
5916 Объявляет — int32_t ret;
5917 Объявляет — const upb_MiniTableField field = {4, 24, 67, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5918 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5920 Возвращает ret
```

<a id="sym-1887995"></a>

## google_protobuf_FeatureSet_has_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5922 · function

```
UPB_INLINE bool google_protobuf_FeatureSet_has_utf8_validation(const google_protobuf_FeatureSet * msg)
```

AST · строки 5922–5925

```
5923 Объявляет — const upb_MiniTableField field = {4, 24, 67, 3, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5924 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887996"></a>

## google_protobuf_FeatureSet_clear_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5926 · function

```
UPB_INLINE void google_protobuf_FeatureSet_clear_message_encoding(google_protobuf_FeatureSet * msg)
```

AST · строки 5926–5929

```
5927 Объявляет — const upb_MiniTableField field = {5, 28, 68, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5928 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887997"></a>

## google_protobuf_FeatureSet_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5930 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSet_message_encoding(const google_protobuf_FeatureSet * msg)
```

AST · строки 5930–5937

```
5931 Объявляет — int32_t default_val = 0;
5932 Объявляет — int32_t ret;
5933 Объявляет — const upb_MiniTableField field = {5, 28, 68, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5934 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5936 Возвращает ret
```

<a id="sym-1887998"></a>

## google_protobuf_FeatureSet_has_message_encoding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5938 · function

```
UPB_INLINE bool google_protobuf_FeatureSet_has_message_encoding(const google_protobuf_FeatureSet * msg)
```

AST · строки 5938–5941

```
5939 Объявляет — const upb_MiniTableField field = {5, 28, 68, 4, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5940 Возвращает upb_Message_HasBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1887999"></a>

## google_protobuf_FeatureSet_clear_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5942 · function

```
UPB_INLINE void google_protobuf_FeatureSet_clear_json_format(google_protobuf_FeatureSet * msg)
```

AST · строки 5942–5945

```
5943 Объявляет — const upb_MiniTableField field = {6, 32, 69, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5944 Вызывает upb_Message_ClearBaseField(UPB_UPCAST(msg), &field)
```

<a id="sym-1888000"></a>

## google_protobuf_FeatureSet_json_format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.upb.h, строка 5946 · function

```
UPB_INLINE int32_t google_protobuf_FeatureSet_json_format(const google_protobuf_FeatureSet * msg)
```

AST · строки 5946–5953

```
5947 Объявляет — int32_t default_val = 0;
5948 Объявляет — int32_t ret;
5949 Объявляет — const upb_MiniTableField field = {6, 32, 69, 5, 14, (int)kUpb_FieldMode_Scalar | ((int)kUpb_FieldRep_4Byte << kUpb_FieldRep_Shift)};
5950 Вызывает _upb_Message_GetNonExtensionField(UPB_UPCAST(msg), &field, &default_val, &ret)
5952 Возвращает ret
```

