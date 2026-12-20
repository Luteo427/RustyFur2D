# Записи 301001–302000

[По модулям](README.md) · [Предыдущий том](symbols-0301.md) · [Следующий том](symbols-0303.md)

<a id="sym-301001"></a>

## google::protobuf::util::MessageDifferencer::AddIgnoreCriteria

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 506 · prototype

```
void google::protobuf::util::MessageDifferencer::AddIgnoreCriteria(IgnoreCriteria * ignore_criteria)
```

Комментарий исходника

```
Add a custom ignore criteria that is evaluated in addition to the
ignored fields added with IgnoreField.
Takes ownership of ignore_criteria.
```

<a id="sym-301002"></a>

## google::protobuf::util::MessageDifferencer::IgnoreField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 519 · prototype

```
void google::protobuf::util::MessageDifferencer::IgnoreField(const FieldDescriptor * field)
```

Комментарий исходника

```
Indicates that any field with the given descriptor should be
ignored for the purposes of comparing two messages. This applies
to fields nested in the message structure as well as top level
ones. When the MessageDifferencer encounters an ignored field,
ReportIgnored is called on the reporter, if one is specified.

The only place where the field's 'ignored' status is not applied is when
it is being used as a key in a field passed to TreatAsMap or is one of
the fields passed to TreatAsMapWithMultipleFieldsAsKey.
In this case it is compared in key matching but after that it's ignored
in value comparison.
```

<a id="sym-301003"></a>

## google::protobuf::util::MessageDifferencer::set_field_comparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 526 · prototype

```
void google::protobuf::util::MessageDifferencer::set_field_comparator(FieldComparator * comparator)
```

Комментарий исходника

```
Sets the field comparator used to determine differences between protocol
buffer fields. By default it's set to a DefaultFieldComparator instance.
MessageDifferencer doesn't take ownership over the passed object.
Note that this method must be called before Compare for the comparator to
be used.
```

<a id="sym-301004"></a>

## google::protobuf::util::MessageDifferencer::set_field_comparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 528 · prototype

```
void google::protobuf::util::MessageDifferencer::set_field_comparator(DefaultFieldComparator * comparator)
```

Реализация для этой записи пока не установлена.

<a id="sym-301005"></a>

## google::protobuf::util::MessageDifferencer::SetFractionAndMargin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 540 · prototype

```
void google::protobuf::util::MessageDifferencer::SetFractionAndMargin(const FieldDescriptor * field,double fraction,double margin)
```

Комментарий исходника

```
DEPRECATED. Pass a DefaultFieldComparator instance instead.
Sets the fraction and margin for the float comparison of a given field.
Uses MathUtil::WithinFractionOrMargin to compare the values.
NOTE: this method does nothing if differencer's field comparator has been
set to a custom object.

REQUIRES: field->cpp_type == FieldDescriptor::CPPTYPE_DOUBLE or
field->cpp_type == FieldDescriptor::CPPTYPE_FLOAT
REQUIRES: float_comparison_ == APPROXIMATE
```

<a id="sym-301006"></a>

## google::protobuf::util::MessageDifferencer::set_message_field_comparison

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 546 · prototype

```
void google::protobuf::util::MessageDifferencer::set_message_field_comparison(MessageFieldComparison comparison)
```

Комментарий исходника

```
Sets the type of comparison (as defined in the MessageFieldComparison
enumeration above) that is used by this differencer when determining how
to compare fields in messages.
```

<a id="sym-301007"></a>

## google::protobuf::util::MessageDifferencer::message_field_comparison

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 549 · prototype

```
MessageFieldComparison google::protobuf::util::MessageDifferencer::message_field_comparison() const
```

Комментарий исходника

```
Returns the current message field comparison used in this differencer.
```

<a id="sym-301008"></a>

## google::protobuf::util::MessageDifferencer::set_report_matches

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 553 · function

```
void google::protobuf::util::MessageDifferencer::set_report_matches(bool report_matches)
```

Выполняет присваивание report_matches_ из report_matches. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 553–555

```
554 Записывает в report_matches_ значение report_matches
```

<a id="sym-301009"></a>

## google::protobuf::util::MessageDifferencer::set_report_moves

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 560 · function

```
void google::protobuf::util::MessageDifferencer::set_report_moves(bool report_moves)
```

Выполняет присваивание report_moves_ из report_moves. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–560

```
560 Записывает в report_moves_ значение report_moves
```

<a id="sym-301010"></a>

## google::protobuf::util::MessageDifferencer::set_report_ignores

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 564 · function

```
void google::protobuf::util::MessageDifferencer::set_report_ignores(bool report_ignores)
```

Выполняет присваивание report_ignores_ из report_ignores. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 564–566

```
565 Записывает в report_ignores_ значение report_ignores
```

<a id="sym-301011"></a>

## google::protobuf::util::MessageDifferencer::set_scope

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 571 · prototype

```
void google::protobuf::util::MessageDifferencer::set_scope(Scope scope)
```

Комментарий исходника

```
Sets the scope of the comparison (as defined in the Scope enumeration
above) that is used by this differencer when determining which fields to
compare between the messages.
```

<a id="sym-301012"></a>

## google::protobuf::util::MessageDifferencer::scope

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 574 · prototype

```
Scope google::protobuf::util::MessageDifferencer::scope() const
```

Комментарий исходника

```
Returns the current scope used by this differencer.
```

<a id="sym-301013"></a>

## google::protobuf::util::MessageDifferencer::set_float_comparison

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 582 · prototype

```
void google::protobuf::util::MessageDifferencer::set_float_comparison(FloatComparison comparison)
```

Комментарий исходника

```
DEPRECATED. Pass a DefaultFieldComparator instance instead.
Sets the type of comparison (as defined in the FloatComparison enumeration
above) that is used by this differencer when comparing float (and double)
fields in messages.
NOTE: this method does nothing if differencer's field comparator has been
set to a custom object.
```

<a id="sym-301014"></a>

## google::protobuf::util::MessageDifferencer::set_repeated_field_comparison

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 587 · prototype

```
void google::protobuf::util::MessageDifferencer::set_repeated_field_comparison(RepeatedFieldComparison comparison)
```

Комментарий исходника

```
Sets the type of comparison for repeated field (as defined in the
RepeatedFieldComparison enumeration above) that is used by this
differencer when compare repeated fields in messages.
```

<a id="sym-301015"></a>

## google::protobuf::util::MessageDifferencer::repeated_field_comparison

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 590 · prototype

```
RepeatedFieldComparison google::protobuf::util::MessageDifferencer::repeated_field_comparison() const
```

Комментарий исходника

```
Returns the current repeated field comparison used by this differencer.
```

<a id="sym-301016"></a>

## google::protobuf::util::MessageDifferencer::Compare

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 599 · prototype

```
bool google::protobuf::util::MessageDifferencer::Compare(const Message & message1,const Message & message2)
```

Комментарий исходника

```
Compares the two specified messages, returning true if they are the same,
false otherwise. If this method returns false, any changes between the
two messages will be reported if a Reporter was specified via
ReportDifferencesTo (see also ReportDifferencesToString).

This method REQUIRES that the two messages have the same
Descriptor (message1.GetDescriptor() == message2.GetDescriptor()).
```

<a id="sym-301017"></a>

## google::protobuf::util::MessageDifferencer::CompareWithFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 603 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareWithFields(const Message & message1,const Message & message2,const std::vector<const FieldDescriptor * > & message1_fields,const std::vector<const FieldDescriptor * > & message2_fields)
```

Комментарий исходника

```
Same as above, except comparing only the list of fields specified by the
two vectors of FieldDescriptors.
```

<a id="sym-301018"></a>

## google::protobuf::util::MessageDifferencer::ReportDifferencesToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 611 · prototype

```
void google::protobuf::util::MessageDifferencer::ReportDifferencesToString(std::string * output)
```

Комментарий исходника

```
Automatically creates a reporter that will output the differences
found (if any) to the specified output string pointer. Note that this
method must be called before Compare.
```

<a id="sym-301019"></a>

## google::protobuf::util::MessageDifferencer::ReportDifferencesTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 619 · prototype

```
void google::protobuf::util::MessageDifferencer::ReportDifferencesTo(Reporter * reporter)
```

Комментарий исходника

```
Tells the MessageDifferencer to report differences via the specified
reporter. Note that this method must be called before Compare for
the reporter to be used. It is the responsibility of the caller to delete
this object.
If the provided pointer equals NULL, the MessageDifferencer stops reporting
differences to any previously set reporters or output strings.
```

<a id="sym-301020"></a>

## google::protobuf::util::MessageDifferencer::UnpackAnyField::UnpackAnyField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 629 · prototype

```
google::protobuf::util::MessageDifferencer::UnpackAnyField::UnpackAnyField()
```

Явное объявление · строки 629–629

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-301021"></a>

## google::protobuf::util::MessageDifferencer::UnpackAnyField::~UnpackAnyField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 630 · prototype

```
google::protobuf::util::MessageDifferencer::UnpackAnyField::~UnpackAnyField()
```

Явное объявление · строки 630–630

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-301022"></a>

## google::protobuf::util::MessageDifferencer::UnpackAnyField::UnpackAny

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 633 · prototype

```
bool google::protobuf::util::MessageDifferencer::UnpackAnyField::UnpackAny(const Message & any,std::unique_ptr<Message> * data)
```

Комментарий исходника

```
If "any" is of type google.protobuf.Any, extract its payload using
DynamicMessageFactory and store in "data".
```

<a id="sym-301023"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::StreamReporter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 649 · prototype

```
google::protobuf::util::MessageDifferencer::StreamReporter::StreamReporter(io::ZeroCopyOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301024"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::StreamReporter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 650 · prototype

```
google::protobuf::util::MessageDifferencer::StreamReporter::StreamReporter(io::Printer * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-301025"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::set_report_modified_aggregates

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 656 · function

```
void google::protobuf::util::MessageDifferencer::StreamReporter::set_report_modified_aggregates(bool report)
```

Выполняет присваивание report_modified_aggregates_ из report. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 656–658

```
657 Записывает в report_modified_aggregates_ значение report
```

<a id="sym-301026"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::ReportAdded

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 662 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::ReportAdded(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-301027"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::ReportDeleted

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 665 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::ReportDeleted(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-301028"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::ReportModified

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 668 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::ReportModified(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-301029"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::ReportMoved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 671 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::ReportMoved(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-301030"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::ReportMatched

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 674 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::ReportMatched(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-301031"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::ReportIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 677 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::ReportIgnored(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-301032"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::ReportUnknownFieldIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 680 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::ReportUnknownFieldIgnored(const Message & message1,const Message & message2,const std::vector<SpecificField> & field_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-301033"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::SetMessages

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 686 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::SetMessages(const Message & message1,const Message & message2)
```

Комментарий исходника

```
Messages that are being compared must be provided to StreamReporter prior
to processing
```

<a id="sym-301034"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::PrintPath

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 690 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::PrintPath(const std::vector<SpecificField> & field_path,bool left_side)
```

Комментарий исходника

```
Prints the specified path of fields to the buffer.
```

<a id="sym-301035"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::PrintValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 698 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::PrintValue(const Message & message,const std::vector<SpecificField> & field_path,bool left_side)
```

Комментарий исходника

```
Prints the value of fields to the buffer.  left_side is true if the
given message is from the left side of the comparison, false if it
was the right.  This is relevant only to decide whether to follow
unknown_field_index1 or unknown_field_index2 when an unknown field
is encountered in field_path.
```

<a id="sym-301036"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::PrintUnknownFieldValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 703 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::PrintUnknownFieldValue(const UnknownField * unknown_field)
```

Комментарий исходника

```
Prints the specified path of unknown fields to the buffer.
```

<a id="sym-301037"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 706 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::Print(const std::string & str)
```

Комментарий исходника

```
Just print a string
```

<a id="sym-301038"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::PrintMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 710 · prototype

```
void google::protobuf::util::MessageDifferencer::StreamReporter::PrintMapKey(bool left_side,const SpecificField & specific_field)
```

Комментарий исходника

```
helper function for PrintPath that contains logic for printing maps
```

<a id="sym-301039"></a>

## google::protobuf::util::MessageDifferencer::StreamReporter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 718 · prototype

```
google::protobuf::util::MessageDifferencer::StreamReporter::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(StreamReporter)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-301040"></a>

## google::protobuf::util::MessageDifferencer::MapEntryKeyComparator::MapEntryKeyComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 733 · prototype

```
google::protobuf::util::MessageDifferencer::MapEntryKeyComparator::MapEntryKeyComparator(MessageDifferencer * message_differencer)
```

Реализация для этой записи пока не установлена.

<a id="sym-301041"></a>

## google::protobuf::util::MessageDifferencer::MapEntryKeyComparator::IsMatch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 734 · prototype

```
bool google::protobuf::util::MessageDifferencer::MapEntryKeyComparator::IsMatch(const Message & message1,const Message & message2,const std::vector<SpecificField> & parent_fields) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301042"></a>

## google::protobuf::util::MessageDifferencer::FieldBefore

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 743 · prototype

```
bool google::protobuf::util::MessageDifferencer::FieldBefore(const FieldDescriptor * field1,const FieldDescriptor * field2)
```

Комментарий исходника

```
Returns true if field1's number() is less than field2's.
```

<a id="sym-301043"></a>

## google::protobuf::util::MessageDifferencer::RetrieveFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 747 · prototype

```
FieldDescriptorArray google::protobuf::util::MessageDifferencer::RetrieveFields(const Message & message,bool base_message)
```

Комментарий исходника

```
Retrieve all the set fields, including extensions.
```

<a id="sym-301044"></a>

## google::protobuf::util::MessageDifferencer::CombineFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 754 · prototype

```
FieldDescriptorArray google::protobuf::util::MessageDifferencer::CombineFields(const FieldDescriptorArray & fields1,Scope fields1_scope,const FieldDescriptorArray & fields2,Scope fields2_scope)
```

Комментарий исходника

```
Combine the two lists of fields into the combined_fields output vector.
All fields present in both lists will always be included in the combined
list.  Fields only present in one of the lists will only appear in the
combined list if the corresponding fields_scope option is set to FULL.
```

<a id="sym-301045"></a>

## google::protobuf::util::MessageDifferencer::Compare

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 764 · prototype

```
bool google::protobuf::util::MessageDifferencer::Compare(const Message & message1,const Message & message2,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Internal version of the Compare method which performs the actual
comparison. The parent_fields vector is a vector containing field
descriptors of all fields accessed to get to this comparison operation
(i.e. if the current message is an embedded message, the parent_fields
vector will contain the field that has this embedded message).
```

<a id="sym-301046"></a>

## google::protobuf::util::MessageDifferencer::CompareUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 768 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareUnknownFields(const Message & message1,const Message & message2,const UnknownFieldSet &,const UnknownFieldSet &,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Compares all the unknown fields in two messages.
```

<a id="sym-301047"></a>

## google::protobuf::util::MessageDifferencer::CompareRequestedFieldsUsingSettings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 775 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareRequestedFieldsUsingSettings(const Message & message1,const Message & message2,const FieldDescriptorArray & message1_fields,const FieldDescriptorArray & message2_fields,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Compares the specified messages for the requested field lists. The field
lists are modified depending on comparison settings, and then passed to
CompareWithFieldsInternal.
```

<a id="sym-301048"></a>

## google::protobuf::util::MessageDifferencer::CompareWithFieldsInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 782 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareWithFieldsInternal(const Message & message1,const Message & message2,const FieldDescriptorArray & message1_fields,const FieldDescriptorArray & message2_fields,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Compares the specified messages with the specified field lists.
```

<a id="sym-301049"></a>

## google::protobuf::util::MessageDifferencer::CompareRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 789 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareRepeatedField(const Message & message1,const Message & message2,const FieldDescriptor * field,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Compares the repeated fields, and report the error.
```

<a id="sym-301050"></a>

## google::protobuf::util::MessageDifferencer::CompareMapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 794 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareMapField(const Message & message1,const Message & message2,const FieldDescriptor * field,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Compares map fields, and report the error.
```

<a id="sym-301051"></a>

## google::protobuf::util::MessageDifferencer::CompareRepeatedRep

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 801 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareRepeatedRep(const Message & message1,const Message & message2,const FieldDescriptor * field,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Helper for CompareRepeatedField and CompareMapField: compares and reports
differences element-wise. This is the implementation for non-map fields,
and can also compare map fields by using the underlying representation.
```

<a id="sym-301052"></a>

## google::protobuf::util::MessageDifferencer::CompareMapFieldByMapReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 807 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareMapFieldByMapReflection(const Message & message1,const Message & message2,const FieldDescriptor * field,std::vector<SpecificField> * parent_fields,DefaultFieldComparator * comparator)
```

Комментарий исходника

```
Helper for CompareMapField: compare the map fields using map reflection
instead of sync to repeated.
```

<a id="sym-301053"></a>

## google::protobuf::util::MessageDifferencer::CompareFieldValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 814 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareFieldValue(const Message & message1,const Message & message2,const FieldDescriptor * field,int index1,int index2)
```

Комментарий исходника

```
Shorthand for CompareFieldValueUsingParentFields with NULL parent_fields.
```

<a id="sym-301054"></a>

## google::protobuf::util::MessageDifferencer::CompareFieldValueUsingParentFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 826 · prototype

```
bool google::protobuf::util::MessageDifferencer::CompareFieldValueUsingParentFields(const Message & message1,const Message & message2,const FieldDescriptor * field,int index1,int index2,std::vector<SpecificField> * parent_fields)
```

Комментарий исходника

```
Compares the specified field on the two messages, returning
true if they are the same, false otherwise. For repeated fields,
this method only compares the value in the specified index. This method
uses Compare functions to recurse into submessages.
The parent_fields vector is used in calls to a Reporter instance calls.
It can be NULL, in which case the MessageDifferencer will create new
list of parent messages if it needs to recursively compare the given field.
To avoid confusing users you should not set it to NULL unless you modified
Reporter to handle the change of parent_fields correctly.
```

<a id="sym-301055"></a>

## google::protobuf::util::MessageDifferencer::GetFieldComparisonResult

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 833 · prototype

```
FieldComparator::ComparisonResult google::protobuf::util::MessageDifferencer::GetFieldComparisonResult(const Message & message1,const Message & message2,const FieldDescriptor * field,int index1,int index2,const FieldContext * field_context)
```

Комментарий исходника

```
Compares the specified field on the two messages, returning comparison
result, as returned by appropriate FieldComparator.
```

<a id="sym-301056"></a>

## google::protobuf::util::MessageDifferencer::IsMatch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 841 · prototype

```
bool google::protobuf::util::MessageDifferencer::IsMatch(const FieldDescriptor * repeated_field,const MapKeyComparator * key_comparator,const Message * message1,const Message * message2,const std::vector<SpecificField> & parent_fields,Reporter * reporter,int index1,int index2)
```

Комментарий исходника

```
Check if the two elements in the repeated field are match to each other.
if the key_comprator is NULL, this function returns true when the two
elements are equal.
```

<a id="sym-301057"></a>

## google::protobuf::util::MessageDifferencer::IsTreatedAsSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 849 · prototype

```
bool google::protobuf::util::MessageDifferencer::IsTreatedAsSet(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true when this repeated field has been configured to be treated
as a Set / SmartSet / SmartList.
```

<a id="sym-301058"></a>

## google::protobuf::util::MessageDifferencer::IsTreatedAsSmartSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 850 · prototype

```
bool google::protobuf::util::MessageDifferencer::IsTreatedAsSmartSet(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-301059"></a>

## google::protobuf::util::MessageDifferencer::IsTreatedAsSmartList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 852 · prototype

```
bool google::protobuf::util::MessageDifferencer::IsTreatedAsSmartList(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-301060"></a>

## google::protobuf::util::MessageDifferencer::SetMatchIndicesForSmartListCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 857 · prototype

```
void google::protobuf::util::MessageDifferencer::SetMatchIndicesForSmartListCallback(std::function<void (std::vector<int> *,std::vector<int> *)> callback)
```

Комментарий исходника

```
When treating as SMART_LIST, it uses MatchIndicesPostProcessorForSmartList
by default to find the longest matching sequence from the first matching
element. The callback takes two vectors showing the matching indices from
the other vector, where -1 means an unmatch.
```

<a id="sym-301061"></a>

## google::protobuf::util::MessageDifferencer::IsTreatedAsSubset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 863 · prototype

```
bool google::protobuf::util::MessageDifferencer::IsTreatedAsSubset(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true when this repeated field is to be compared as a subset, ie.
has been configured to be treated as a set or map and scope is set to
PARTIAL.
```

<a id="sym-301062"></a>

## google::protobuf::util::MessageDifferencer::IsIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 867 · prototype

```
bool google::protobuf::util::MessageDifferencer::IsIgnored(const Message & message1,const Message & message2,const FieldDescriptor * field,const std::vector<SpecificField> & parent_fields)
```

Комментарий исходника

```
Returns true if this field is to be ignored when this
MessageDifferencer compares messages.
```

<a id="sym-301063"></a>

## google::protobuf::util::MessageDifferencer::IsUnknownFieldIgnored

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 873 · prototype

```
bool google::protobuf::util::MessageDifferencer::IsUnknownFieldIgnored(const Message & message1,const Message & message2,const SpecificField & field,const std::vector<SpecificField> & parent_fields)
```

Комментарий исходника

```
Returns true if this unknown field is to be ignored when this
MessageDifferencer compares messages.
```

<a id="sym-301064"></a>

## google::protobuf::util::MessageDifferencer::GetMapKeyComparator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 879 · prototype

```
const MapKeyComparator * google::protobuf::util::MessageDifferencer::GetMapKeyComparator(const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns MapKeyComparator* when this field has been configured to be treated
as a map or its is_map() return true.  If not, returns NULL.
```

<a id="sym-301065"></a>

## google::protobuf::util::MessageDifferencer::MatchRepeatedFieldIndices

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 890 · prototype

```
bool google::protobuf::util::MessageDifferencer::MatchRepeatedFieldIndices(const Message & message1,const Message & message2,const FieldDescriptor * repeated_field,const MapKeyComparator * key_comparator,const std::vector<SpecificField> & parent_fields,std::vector<int> * match_list1,std::vector<int> * match_list2)
```

Комментарий исходника

```
Attempts to match indices of a repeated field, so that the contained values
match. Clears output vectors and sets their values to indices of paired
messages, ie. if message1[0] matches message2[1], then match_list1[0] == 1
and match_list2[1] == 0. The unmatched indices are indicated by -1.
Assumes the repeated field is not treated as a simple list.
This method returns false if the match failed. However, it doesn't mean
that the comparison succeeds when this method returns true (you need to
double-check in this case).
```

<a id="sym-301066"></a>

## google::protobuf::util::MessageDifferencer::CheckPathChanged

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 898 · prototype

```
bool google::protobuf::util::MessageDifferencer::CheckPathChanged(const std::vector<SpecificField> & parent_fields)
```

Комментарий исходника

```
Checks if index is equal to new_index in all the specific fields.
```

<a id="sym-301067"></a>

## google::protobuf::util::MessageDifferencer::CheckRepeatedFieldComparisons

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 902 · prototype

```
void google::protobuf::util::MessageDifferencer::CheckRepeatedFieldComparisons(const FieldDescriptor * field,const RepeatedFieldComparison & new_comparison)
```

Комментарий исходника

```
CHECKs that the given repeated field can be compared according to
new_comparison.
```

<a id="sym-301068"></a>

## google::protobuf::util::MessageDifferencer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 955 · prototype

```
google::protobuf::util::MessageDifferencer::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MessageDifferencer)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-301069"></a>

## google::protobuf::util::FieldContext::FieldContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 962 · function

```
google::protobuf::util::FieldContext::FieldContext(std::vector<MessageDifferencer::SpecificField> * parent_fields)
```

AST · строки 962–964

```
964 Инициализирует — : parent_fields_(parent_fields)
964 Пустое тело функции.
```

<a id="sym-301070"></a>

## google::protobuf::util::FieldContext::parent_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/message_differencer.h, строка 966 · function

```
std::vector<MessageDifferencer::SpecificField> * google::protobuf::util::FieldContext::parent_fields() const
```

AST · строки 966–968

```
967 Возвращает parent_fields_
```

<a id="sym-301071"></a>

## google::protobuf::util::TimeUtil::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 93 · prototype

```
std::string google::protobuf::util::TimeUtil::ToString(const Timestamp & timestamp)
```

Комментарий исходника

```
Converts Timestamp to/from RFC 3339 date string format.
Generated output will always be Z-normalized and uses 3, 6 or 9
fractional digits as required to represent the exact time. When
parsing, any fractional digits (or none) and any offset are
accepted as long as they fit into nano-seconds precision.
Note that Timestamp can only represent time from
0001-01-01T00:00:00Z to 9999-12-31T23:59:59.999999999Z. Converting
a Timestamp outside of this range is undefined behavior.
See https://www.ietf.org/rfc/rfc3339.txt

Example of generated format:
"1972-01-01T10:00:20.021Z"

Example of accepted format:
"1972-01-01T10:00:20.021-05:00"
```

<a id="sym-301072"></a>

## google::protobuf::util::TimeUtil::FromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 94 · prototype

```
bool google::protobuf::util::TimeUtil::FromString(const std::string & value,Timestamp * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-301073"></a>

## google::protobuf::util::TimeUtil::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 102 · prototype

```
std::string google::protobuf::util::TimeUtil::ToString(const Duration & duration)
```

Комментарий исходника

```
Converts Duration to/from string format. The string format will contains
3, 6, or 9 fractional digits depending on the precision required to
represent the exact Duration value. For example:
"1s", "1.010s", "1.000000100s", "-3.100s"
The range that can be represented by Duration is from -315,576,000,000
to +315,576,000,000 inclusive (in seconds).
```

<a id="sym-301074"></a>

## google::protobuf::util::TimeUtil::FromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 103 · prototype

```
bool google::protobuf::util::TimeUtil::FromString(const std::string & value,Duration * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-301075"></a>

## google::protobuf::util::TimeUtil::GetCurrentTime

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 109 · prototype

```
Timestamp google::protobuf::util::TimeUtil::GetCurrentTime()
```

[Одноимённые определения макроса](macros.md#macro-612)

Комментарий исходника

```
Gets the current UTC time.
```

<a id="sym-301076"></a>

## google::protobuf::util::TimeUtil::GetEpoch

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 111 · prototype

```
Timestamp google::protobuf::util::TimeUtil::GetEpoch()
```

Комментарий исходника

```
Returns the Time representing "1970-01-01 00:00:00".
```

<a id="sym-301077"></a>

## google::protobuf::util::TimeUtil::NanosecondsToDuration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 115 · prototype

```
Duration google::protobuf::util::TimeUtil::NanosecondsToDuration(int64_t nanos)
```

Комментарий исходника

```
Converts between Duration and integer types. The behavior is undefined if
the input value is not in the valid range of Duration.
```

<a id="sym-301078"></a>

## google::protobuf::util::TimeUtil::MicrosecondsToDuration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 116 · prototype

```
Duration google::protobuf::util::TimeUtil::MicrosecondsToDuration(int64_t micros)
```

Реализация для этой записи пока не установлена.

<a id="sym-301079"></a>

## google::protobuf::util::TimeUtil::MillisecondsToDuration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 117 · prototype

```
Duration google::protobuf::util::TimeUtil::MillisecondsToDuration(int64_t millis)
```

Реализация для этой записи пока не установлена.

<a id="sym-301080"></a>

## google::protobuf::util::TimeUtil::SecondsToDuration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 118 · prototype

```
Duration google::protobuf::util::TimeUtil::SecondsToDuration(int64_t seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-301081"></a>

## google::protobuf::util::TimeUtil::MinutesToDuration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 119 · prototype

```
Duration google::protobuf::util::TimeUtil::MinutesToDuration(int64_t minutes)
```

Реализация для этой записи пока не установлена.

<a id="sym-301082"></a>

## google::protobuf::util::TimeUtil::HoursToDuration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 120 · prototype

```
Duration google::protobuf::util::TimeUtil::HoursToDuration(int64_t hours)
```

Реализация для этой записи пока не установлена.

<a id="sym-301083"></a>

## google::protobuf::util::TimeUtil::DurationToNanoseconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 128 · prototype

```
int64_t google::protobuf::util::TimeUtil::DurationToNanoseconds(const Duration & duration)
```

Комментарий исходника

```
Result will be truncated towards zero. For example, "-1.5s" will be
truncated to "-1s", and "1.5s" to "1s" when converting to seconds.
It's undefined behavior if the input duration is not valid or the result
exceeds the range of int64. A duration is not valid if it's not in the
valid range of Duration, or have an invalid nanos value (i.e., larger
than 999999999, less than -999999999, or have a different sign from the
seconds part).
```

<a id="sym-301084"></a>

## google::protobuf::util::TimeUtil::DurationToMicroseconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 129 · prototype

```
int64_t google::protobuf::util::TimeUtil::DurationToMicroseconds(const Duration & duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-301085"></a>

## google::protobuf::util::TimeUtil::DurationToMilliseconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 130 · prototype

```
int64_t google::protobuf::util::TimeUtil::DurationToMilliseconds(const Duration & duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-301086"></a>

## google::protobuf::util::TimeUtil::DurationToSeconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 131 · prototype

```
int64_t google::protobuf::util::TimeUtil::DurationToSeconds(const Duration & duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-301087"></a>

## google::protobuf::util::TimeUtil::DurationToMinutes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 132 · prototype

```
int64_t google::protobuf::util::TimeUtil::DurationToMinutes(const Duration & duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-301088"></a>

## google::protobuf::util::TimeUtil::DurationToHours

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 133 · prototype

```
int64_t google::protobuf::util::TimeUtil::DurationToHours(const Duration & duration)
```

Реализация для этой записи пока не установлена.

<a id="sym-301089"></a>

## google::protobuf::util::TimeUtil::NanosecondsToTimestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 137 · prototype

```
Timestamp google::protobuf::util::TimeUtil::NanosecondsToTimestamp(int64_t nanos)
```

Комментарий исходника

```
Creates Timestamp from integer types. The integer value indicates the
time elapsed from Epoch time. The behavior is undefined if the input
value is not in the valid range of Timestamp.
```

<a id="sym-301090"></a>

## google::protobuf::util::TimeUtil::MicrosecondsToTimestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 138 · prototype

```
Timestamp google::protobuf::util::TimeUtil::MicrosecondsToTimestamp(int64_t micros)
```

Реализация для этой записи пока не установлена.

<a id="sym-301091"></a>

## google::protobuf::util::TimeUtil::MillisecondsToTimestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 139 · prototype

```
Timestamp google::protobuf::util::TimeUtil::MillisecondsToTimestamp(int64_t millis)
```

Реализация для этой записи пока не установлена.

<a id="sym-301092"></a>

## google::protobuf::util::TimeUtil::SecondsToTimestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 140 · prototype

```
Timestamp google::protobuf::util::TimeUtil::SecondsToTimestamp(int64_t seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-301093"></a>

## google::protobuf::util::TimeUtil::TimestampToNanoseconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 146 · prototype

```
int64_t google::protobuf::util::TimeUtil::TimestampToNanoseconds(const Timestamp & timestamp)
```

Комментарий исходника

```
Result will be truncated down to the nearest integer value. For example,
with "1969-12-31T23:59:59.9Z", TimestampToMilliseconds() returns -100
and TimestampToSeconds() returns -1. It's undefined behavior if the input
Timestamp is not valid (i.e., its seconds part or nanos part does not fall
in the valid range) or the return value doesn't fit into int64.
```

<a id="sym-301094"></a>

## google::protobuf::util::TimeUtil::TimestampToMicroseconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 147 · prototype

```
int64_t google::protobuf::util::TimeUtil::TimestampToMicroseconds(const Timestamp & timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-301095"></a>

## google::protobuf::util::TimeUtil::TimestampToMilliseconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 148 · prototype

```
int64_t google::protobuf::util::TimeUtil::TimestampToMilliseconds(const Timestamp & timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-301096"></a>

## google::protobuf::util::TimeUtil::TimestampToSeconds

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 149 · prototype

```
int64_t google::protobuf::util::TimeUtil::TimestampToSeconds(const Timestamp & timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-301097"></a>

## google::protobuf::util::TimeUtil::TimeTToTimestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 158 · prototype

```
Timestamp google::protobuf::util::TimeUtil::TimeTToTimestamp(time_t value)
```

Комментарий исходника

```
Conversion to/from other time/date types. Note that these types may
have a different precision and time range from Timestamp/Duration.
When converting to a lower precision type, the value will be truncated
to the nearest value that can be represented. If the value is
out of the range of the result type, the return value is undefined.

Conversion to/from time_t
```

<a id="sym-301098"></a>

## google::protobuf::util::TimeUtil::TimestampToTimeT

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 159 · prototype

```
time_t google::protobuf::util::TimeUtil::TimestampToTimeT(const Timestamp & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301099"></a>

## google::protobuf::util::TimeUtil::TimevalToTimestamp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 162 · prototype

```
Timestamp google::protobuf::util::TimeUtil::TimevalToTimestamp(const timeval & value)
```

Комментарий исходника

```
Conversion to/from timeval
```

<a id="sym-301100"></a>

## google::protobuf::util::TimeUtil::TimestampToTimeval

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 163 · prototype

```
timeval google::protobuf::util::TimeUtil::TimestampToTimeval(const Timestamp & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301101"></a>

## google::protobuf::util::TimeUtil::TimevalToDuration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 164 · prototype

```
Duration google::protobuf::util::TimeUtil::TimevalToDuration(const timeval & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301102"></a>

## google::protobuf::util::TimeUtil::DurationToTimeval

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 165 · prototype

```
timeval google::protobuf::util::TimeUtil::DurationToTimeval(const Duration & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301103"></a>

## google::protobuf::operator +=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 177 · prototype

```
PROTOBUF_EXPORT Duration & google::protobuf::operator +=(Duration & d1,const Duration & d2)
```

Комментарий исходника

```
Overloaded operators for Duration.

Assignment operators.
```

<a id="sym-301104"></a>

## google::protobuf::operator -=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 179 · prototype

```
PROTOBUF_EXPORT Duration & google::protobuf::operator -=(Duration & d1,const Duration & d2)
```

Реализация для этой записи пока не установлена.

<a id="sym-301105"></a>

## google::protobuf::operator *=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 181 · prototype

```
PROTOBUF_EXPORT Duration & google::protobuf::operator *=(Duration & d,int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-301106"></a>

## google::protobuf::operator *=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 182 · prototype

```
PROTOBUF_EXPORT Duration & google::protobuf::operator *=(Duration & d,double r)
```

Реализация для этой записи пока не установлена.

<a id="sym-301107"></a>

## google::protobuf::operator /=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 183 · prototype

```
PROTOBUF_EXPORT Duration & google::protobuf::operator /=(Duration & d,int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-301108"></a>

## google::protobuf::operator /=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 184 · prototype

```
PROTOBUF_EXPORT Duration & google::protobuf::operator /=(Duration & d,double r)
```

Реализация для этой записи пока не установлена.

<a id="sym-301109"></a>

## google::protobuf::operator *=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 187 · function

```
Duration & google::protobuf::operator *=(Duration & d,T r)
```

Границы Ctags · строки 187–190

```
188 Объявляет — int64_t x = r;
189 Возвращает d *= x
```

<a id="sym-301110"></a>

## google::protobuf::operator /=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 192 · function

```
Duration & google::protobuf::operator /=(Duration & d,T r)
```

Границы Ctags · строки 192–195

```
193 Объявляет — int64_t x = r;
194 Возвращает d /= x
```

<a id="sym-301111"></a>

## google::protobuf::operator %=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 196 · prototype

```
PROTOBUF_EXPORT Duration & google::protobuf::operator %=(Duration & d1,const Duration & d2)
```

Реализация для этой записи пока не установлена.

<a id="sym-301112"></a>

## google::protobuf::operator <

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 199 · function

```
bool google::protobuf::operator <(const Duration & d1,const Duration & d2)
```

AST · строки 199–204

```
200 Если (d1.seconds() == d2.seconds())
201   Возвращает d1.nanos() < d2.nanos()
203 Возвращает d1.seconds() < d2.seconds()
```

<a id="sym-301113"></a>

## google::protobuf::operator >

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 205 · function

```
bool google::protobuf::operator >(const Duration & d1,const Duration & d2)
```

Результат определяет оператор < для левого операнда d2 и правого операнда d1.

AST · строки 205–207

```
206 Возвращает d2 < d1
```

<a id="sym-301114"></a>

## google::protobuf::operator >=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 208 · function

```
bool google::protobuf::operator >=(const Duration & d1,const Duration & d2)
```

AST · строки 208–210

```
209 Возвращает !(d1 < d2)
```

<a id="sym-301115"></a>

## google::protobuf::operator <=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 211 · function

```
bool google::protobuf::operator <=(const Duration & d1,const Duration & d2)
```

AST · строки 211–213

```
212 Возвращает !(d2 < d1)
```

<a id="sym-301116"></a>

## google::protobuf::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 214 · function

```
bool google::protobuf::operator ==(const Duration & d1,const Duration & d2)
```

AST · строки 214–216

```
215 Возвращает d1.seconds() == d2.seconds() && d1.nanos() == d2.nanos()
```

<a id="sym-301117"></a>

## google::protobuf::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 217 · function

```
bool google::protobuf::operator !=(const Duration & d1,const Duration & d2)
```

AST · строки 217–219

```
218 Возвращает !(d1 == d2)
```

<a id="sym-301118"></a>

## google::protobuf::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 221 · function

```
Duration google::protobuf::operator -(const Duration & d)
```

AST · строки 221–226

```
222 Объявляет — Duration result;
223 Вызывает result.set_seconds(-d.seconds())
224 Вызывает result.set_nanos(-d.nanos())
225 Возвращает result
```

<a id="sym-301119"></a>

## google::protobuf::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 227 · function

```
Duration google::protobuf::operator +(const Duration & d1,const Duration & d2)
```

AST · строки 227–230

```
228 Объявляет — Duration result = d1;
229 Возвращает result += d2
```

<a id="sym-301120"></a>

## google::protobuf::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 231 · function

```
Duration google::protobuf::operator -(const Duration & d1,const Duration & d2)
```

AST · строки 231–234

```
232 Объявляет — Duration result = d1;
233 Возвращает result -= d2
```

<a id="sym-301121"></a>

## google::protobuf::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 237 · function

```
Duration google::protobuf::operator *(Duration d,T r)
```

AST · строки 237–239

```
238 Возвращает d *= r
```

<a id="sym-301122"></a>

## google::protobuf::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 241 · function

```
Duration google::protobuf::operator *(T r,Duration d)
```

AST · строки 241–243

```
242 Возвращает d *= r
```

<a id="sym-301123"></a>

## google::protobuf::operator /

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 245 · function

```
Duration google::protobuf::operator /(Duration d,T r)
```

AST · строки 245–247

```
246 Возвращает d /= r
```

<a id="sym-301124"></a>

## google::protobuf::operator /

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 248 · prototype

```
PROTOBUF_EXPORT int64_t google::protobuf::operator /(const Duration & d1,const Duration & d2)
```

Реализация для этой записи пока не установлена.

<a id="sym-301125"></a>

## google::protobuf::operator %

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 250 · function

```
Duration google::protobuf::operator %(const Duration & d1,const Duration & d2)
```

AST · строки 250–253

```
251 Объявляет — Duration result = d1;
252 Возвращает result %= d2
```

<a id="sym-301126"></a>

## google::protobuf::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 255 · function

```
std::ostream & google::protobuf::operator <<(std::ostream & out,const Duration & d)
```

Границы Ctags · строки 255–258

```
256 Операция — out << ::PROTOBUF_NAMESPACE_ID::util::TimeUtil::ToString(d)
257 Возвращает out
```

<a id="sym-301127"></a>

## google::protobuf::operator +=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 263 · prototype

```
PROTOBUF_EXPORT Timestamp & google::protobuf::operator +=(Timestamp & t,const Duration & d)
```

Комментарий исходника

```
Overloaded operators for Timestamp

Assignment operators.
```

<a id="sym-301128"></a>

## google::protobuf::operator -=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 265 · prototype

```
PROTOBUF_EXPORT Timestamp & google::protobuf::operator -=(Timestamp & t,const Duration & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-301129"></a>

## google::protobuf::operator <

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 268 · function

```
bool google::protobuf::operator <(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 268–273

```
269 Если (t1.seconds() == t2.seconds())
270   Возвращает t1.nanos() < t2.nanos()
272 Возвращает t1.seconds() < t2.seconds()
```

<a id="sym-301130"></a>

## google::protobuf::operator >

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 274 · function

```
bool google::protobuf::operator >(const Timestamp & t1,const Timestamp & t2)
```

Результат определяет оператор < для левого операнда t2 и правого операнда t1.

AST · строки 274–276

```
275 Возвращает t2 < t1
```

<a id="sym-301131"></a>

## google::protobuf::operator >=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 277 · function

```
bool google::protobuf::operator >=(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 277–279

```
278 Возвращает !(t1 < t2)
```

<a id="sym-301132"></a>

## google::protobuf::operator <=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 280 · function

```
bool google::protobuf::operator <=(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 280–282

```
281 Возвращает !(t2 < t1)
```

<a id="sym-301133"></a>

## google::protobuf::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 283 · function

```
bool google::protobuf::operator ==(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 283–285

```
284 Возвращает t1.seconds() == t2.seconds() && t1.nanos() == t2.nanos()
```

<a id="sym-301134"></a>

## google::protobuf::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 286 · function

```
bool google::protobuf::operator !=(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 286–288

```
287 Возвращает !(t1 == t2)
```

<a id="sym-301135"></a>

## google::protobuf::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 290 · function

```
Timestamp google::protobuf::operator +(const Timestamp & t,const Duration & d)
```

AST · строки 290–293

```
291 Объявляет — Timestamp result = t;
292 Возвращает result += d
```

<a id="sym-301136"></a>

## google::protobuf::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 294 · function

```
Timestamp google::protobuf::operator +(const Duration & d,const Timestamp & t)
```

AST · строки 294–297

```
295 Объявляет — Timestamp result = t;
296 Возвращает result += d
```

<a id="sym-301137"></a>

## google::protobuf::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 298 · function

```
Timestamp google::protobuf::operator -(const Timestamp & t,const Duration & d)
```

AST · строки 298–301

```
299 Объявляет — Timestamp result = t;
300 Возвращает result -= d
```

<a id="sym-301138"></a>

## google::protobuf::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 302 · prototype

```
PROTOBUF_EXPORT Duration google::protobuf::operator -(const Timestamp & t1,const Timestamp & t2)
```

Реализация для этой записи пока не установлена.

<a id="sym-301139"></a>

## google::protobuf::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/time_util.h, строка 304 · function

```
std::ostream & google::protobuf::operator <<(std::ostream & out,const Timestamp & t)
```

Границы Ctags · строки 304–307

```
305 Операция — out << ::PROTOBUF_NAMESPACE_ID::util::TimeUtil::ToString(t)
306 Возвращает out
```

<a id="sym-301140"></a>

## google::protobuf::util::TypeResolver::TypeResolver

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/type_resolver.h, строка 56 · function

```
google::protobuf::util::TypeResolver::TypeResolver()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-301141"></a>

## google::protobuf::util::TypeResolver::~TypeResolver

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/type_resolver.h, строка 57 · function

```
google::protobuf::util::TypeResolver::~TypeResolver()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-301142"></a>

## google::protobuf::util::TypeResolver::ResolveMessageType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/type_resolver.h, строка 60 · prototype

```
util::Status google::protobuf::util::TypeResolver::ResolveMessageType(const std::string & type_url,google::protobuf::Type * message_type)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-301143"></a>

## google::protobuf::util::TypeResolver::ResolveEnumType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/type_resolver.h, строка 64 · prototype

```
util::Status google::protobuf::util::TypeResolver::ResolveEnumType(const std::string & type_url,google::protobuf::Enum * enum_type)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-301144"></a>

## google::protobuf::util::TypeResolver::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/type_resolver.h, строка 68 · prototype

```
google::protobuf::util::TypeResolver::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(TypeResolver)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-301145"></a>

## google::protobuf::util::NewTypeResolverForDescriptorPool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/util/type_resolver_util.h, строка 49 · prototype

```
PROTOBUF_EXPORT TypeResolver * google::protobuf::util::NewTypeResolverForDescriptorPool(const std::string & url_prefix,const DescriptorPool * pool)
```

Комментарий исходника

```
Creates a TypeResolver that serves type information in the given descriptor
pool. Caller takes ownership of the returned TypeResolver.
```

<a id="sym-301146"></a>

## google::protobuf::internal::WireFormat::WireTypeForField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 85 · prototype

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForField(const FieldDescriptor * field)
```

[Разбор связанной реализации](symbols-0302.md#sym-301186)

Комментарий исходника

```
Given a field return its WireType
```

<a id="sym-301147"></a>

## google::protobuf::internal::WireFormat::WireTypeForFieldType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 89 · prototype

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForFieldType(FieldDescriptor::Type type)
```

[Разбор связанной реализации](symbols-0302.md#sym-301187)

Комментарий исходника

```
Given a FieldDescriptor::Type return its WireType
```

<a id="sym-301148"></a>

## google::protobuf::internal::WireFormat::TagSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 94 · prototype

```
size_t google::protobuf::internal::WireFormat::TagSize(int field_number,FieldDescriptor::Type type)
```

[Разбор связанной реализации](symbols-0302.md#sym-301189)

Комментарий исходника

```
Compute the byte size of a tag.  For groups, this includes both the start
and end tags.
```

<a id="sym-301149"></a>

## google::protobuf::internal::WireFormat::ParseAndMergePartial

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 112 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergePartial(io::CodedInputStream * input,Message * message)
```

Комментарий исходника

```
Read a message in protocol buffer wire format.

This procedure reads either to the end of the input stream or through
a WIRETYPE_END_GROUP tag ending the message, whichever comes first.
It returns false if the input is invalid.

Required fields are NOT checked by this method.  You must call
IsInitialized() on the resulting message yourself.
```

<a id="sym-301150"></a>

## google::protobuf::internal::WireFormat::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 117 · prototype

```
const char * google::protobuf::internal::WireFormat::_InternalParse(Message * msg,const char * ptr,internal::ParseContext * ctx)
```

Комментарий исходника

```
This is meant for internal protobuf use (WireFormat is an internal class).
This is the reflective implementation of the _InternalParse functionality.
```

<a id="sym-301151"></a>

## google::protobuf::internal::WireFormat::SerializeWithCachedSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 127 · function

```
void google::protobuf::internal::WireFormat::SerializeWithCachedSizes(const Message & message,int size,io::CodedOutputStream * output)
```

AST · строки 127–136

```
129 Объявляет — int expected_endpoint = output->ByteCount() + size;
130 Вызывает output->SetCur( _InternalSerialize(message, output->Cur(), output->EpsCopy()))
132 Операция — GOOGLE_CHECK_EQ(output->ByteCount(), expected_endpoint) << ": Protocol message serialized to a size different from what was " "originally expected.  Perhaps it was modified by another thread " "during serialization?"
```

<a id="sym-301152"></a>

## google::protobuf::internal::WireFormat::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 137 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::_InternalSerialize(const Message & message,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-301153"></a>

## google::protobuf::internal::WireFormat::ByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 145 · prototype

```
size_t google::protobuf::internal::WireFormat::ByteSize(const Message & message)
```

Комментарий исходника

```
Implements Message::ByteSize() via reflection.  WARNING:  The result
of this method is *not* cached anywhere.  However, all embedded messages
will have their ByteSize() methods called, so their sizes will be cached.
Therefore, calling this method is sufficient to allow you to call
WireFormat::SerializeWithCachedSizes() on the same object.
```

<a id="sym-301154"></a>

## google::protobuf::internal::WireFormat::SkipField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 153 · prototype

```
bool google::protobuf::internal::WireFormat::SkipField(io::CodedInputStream * input,uint32_t tag,UnknownFieldSet * unknown_fields)
```

Комментарий исходника

```
Skips a field value of the given WireType.  The input should start
positioned immediately after the tag.  If unknown_fields is non-nullptr,
the contents of the field will be added to it.
```

<a id="sym-301155"></a>

## google::protobuf::internal::WireFormat::SkipMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 158 · prototype

```
bool google::protobuf::internal::WireFormat::SkipMessage(io::CodedInputStream * input,UnknownFieldSet * unknown_fields)
```

Комментарий исходника

```
Reads and ignores a message from the input.  If unknown_fields is
non-nullptr, the contents will be added to it.
```

<a id="sym-301156"></a>

## google::protobuf::internal::WireFormat::ReadPackedEnumPreserveUnknowns

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 164 · prototype

```
bool google::protobuf::internal::WireFormat::ReadPackedEnumPreserveUnknowns(io::CodedInputStream * input,uint32_t field_number,bool (* is_valid)(int),UnknownFieldSet * unknown_fields,RepeatedField<int> * values)
```

Комментарий исходника

```
Read a packed enum field. If the is_valid function is not nullptr, values
for which is_valid(value) returns false are appended to
unknown_fields_stream.
```

<a id="sym-301157"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 171 · function

```
void google::protobuf::internal::WireFormat::SerializeUnknownFields(const UnknownFieldSet & unknown_fields,io::CodedOutputStream * output)
```

AST · строки 171–175

```
173 Вызывает output->SetCur(InternalSerializeUnknownFieldsToArray( unknown_fields, output->Cur(), output->EpsCopy()))
```

<a id="sym-301158"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownFieldsToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 181 · function

```
uint8_t * google::protobuf::internal::WireFormat::SerializeUnknownFieldsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target)
```

AST · строки 181–188

```
183 Объявляет — io::EpsCopyOutputStream stream( target, static_cast<int>(ComputeUnknownFieldsSize(unknown_fields)), io::CodedOutputStream::IsDefaultSerializationDeterministic());
186 Возвращает InternalSerializeUnknownFieldsToArray(unknown_fields, target, &stream)
```

<a id="sym-301159"></a>

## google::protobuf::internal::WireFormat::InternalSerializeUnknownFieldsToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 189 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeUnknownFieldsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-0302.md#sym-301158)

<a id="sym-301160"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItems

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 195 · function

```
void google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItems(const UnknownFieldSet & unknown_fields,io::CodedOutputStream * output)
```

AST · строки 195–199

```
197 Вызывает output->SetCur(InternalSerializeUnknownMessageSetItemsToArray( unknown_fields, output->Cur(), output->EpsCopy()))
```

<a id="sym-301161"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItemsToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 205 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItemsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target)
```

Комментарий исходника

```
Same as above, except writing directly to the provided buffer.
Requires that the buffer have sufficient capacity for
ComputeUnknownMessageSetItemsSize(unknown_fields).

Returns a pointer past the last written byte.
```

<a id="sym-301162"></a>

## google::protobuf::internal::WireFormat::InternalSerializeUnknownMessageSetItemsToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 207 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeUnknownMessageSetItemsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-301163"></a>

## google::protobuf::internal::WireFormat::ComputeUnknownFieldsSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 212 · prototype

```
size_t google::protobuf::internal::WireFormat::ComputeUnknownFieldsSize(const UnknownFieldSet & unknown_fields)
```

Комментарий исходника

```
Compute the size of the UnknownFieldSet on the wire.
```

<a id="sym-301164"></a>

## google::protobuf::internal::WireFormat::ComputeUnknownMessageSetItemsSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 216 · prototype

```
size_t google::protobuf::internal::WireFormat::ComputeUnknownMessageSetItemsSize(const UnknownFieldSet & unknown_fields)
```

Комментарий исходника

```
Same thing except for messages that have the message_set_wire_format
option.
```

<a id="sym-301165"></a>

## google::protobuf::internal::WireFormat::MakeTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 224 · prototype

```
uint32_t google::protobuf::internal::WireFormat::MakeTag(const FieldDescriptor * field)
```

[Разбор связанной реализации](symbols-0302.md#sym-301188)

Комментарий исходника

```
Helper functions for encoding and decoding tags.  (Inlined below and in
_inl.h)

This is different from MakeTag(field->number(), field->type()) in the
case of packed repeated fields.
```

<a id="sym-301166"></a>

## google::protobuf::internal::WireFormat::ParseAndMergeField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 228 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergeField(uint32_t tag,const FieldDescriptor * field,Message * message,io::CodedInputStream * input)
```

Комментарий исходника

```
Parse a single field.  The input should start out positioned immediately
after the tag.
```

<a id="sym-301167"></a>

## google::protobuf::internal::WireFormat::SerializeFieldWithCachedSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 234 · function

```
void google::protobuf::internal::WireFormat::SerializeFieldWithCachedSizes(const FieldDescriptor * field,const Message & message,io::CodedOutputStream * output)
```

AST · строки 234–239

```
237 Вызывает output->SetCur(InternalSerializeField(field, message, output->Cur(), output->EpsCopy()))
```

<a id="sym-301168"></a>

## google::protobuf::internal::WireFormat::InternalSerializeField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 240 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeField(const FieldDescriptor * field,const Message & message,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-301169"></a>

## google::protobuf::internal::WireFormat::FieldByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 247 · prototype

```
size_t google::protobuf::internal::WireFormat::FieldByteSize(const FieldDescriptor * field,const Message & message)
```

Комментарий исходника

```
Compute size of a single field.  If the field is a message type, this
will call ByteSize() for the embedded message, insuring that it caches
its size.
```

<a id="sym-301170"></a>

## google::protobuf::internal::WireFormat::ParseAndMergeMessageSetItem

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 252 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergeMessageSetItem(io::CodedInputStream * input,Message * message)
```

Комментарий исходника

```
Parse/serialize a MessageSet::Item group.  Used with messages that use
option message_set_wire_format = true.
```

<a id="sym-301171"></a>

## google::protobuf::internal::WireFormat::SerializeMessageSetItemWithCachedSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 254 · function

```
void google::protobuf::internal::WireFormat::SerializeMessageSetItemWithCachedSizes(const FieldDescriptor * field,const Message & message,io::CodedOutputStream * output)
```

AST · строки 254–259

```
257 Вызывает output->SetCur(InternalSerializeMessageSetItem( field, message, output->Cur(), output->EpsCopy()))
```

<a id="sym-301172"></a>

## google::protobuf::internal::WireFormat::InternalSerializeMessageSetItem

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 260 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeMessageSetItem(const FieldDescriptor * field,const Message & message,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-301173"></a>

## google::protobuf::internal::WireFormat::MessageSetItemByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 263 · prototype

```
size_t google::protobuf::internal::WireFormat::MessageSetItemByteSize(const FieldDescriptor * field,const Message & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-301174"></a>

## google::protobuf::internal::WireFormat::FieldDataOnlyByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 270 · prototype

```
size_t google::protobuf::internal::WireFormat::FieldDataOnlyByteSize(const FieldDescriptor * field,const Message & message)
```

Комментарий исходника

```
Computes the byte size of a field, excluding tags. For packed fields, it
only includes the size of the raw data, and not the size of the total
length, but for other length-delimited types, the size of the length is
included.
```

<a id="sym-301175"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8String

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 282 · prototype

```
void google::protobuf::internal::WireFormat::VerifyUTF8String(const char * data,int size,Operation op)
```

Комментарий исходника

```
Verifies that a string field is valid UTF8, logging an error if not.
This function will not be called by newly generated protobuf code
but remains present to support existing code.
```

<a id="sym-301176"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 285 · prototype

```
void google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField(const char * data,int size,Operation op,const char * field_name)
```

Комментарий исходника

```
The NamedField variant takes a field name in order to produce an
informative error message if verification fails.
```

<a id="sym-301177"></a>

## google::protobuf::internal::WireFormat::SkipMessageSetField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 291 · prototype

```
bool google::protobuf::internal::WireFormat::SkipMessageSetField(io::CodedInputStream * input,uint32_t field_number,UnknownFieldSet * unknown_fields)
```

Комментарий исходника

```
Skip a MessageSet field.
```

<a id="sym-301178"></a>

## google::protobuf::internal::WireFormat::ParseAndMergeMessageSetField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 296 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergeMessageSetField(uint32_t field_number,const FieldDescriptor * field,Message * message,io::CodedInputStream * input)
```

Комментарий исходника

```
Parse a MessageSet field.
```

<a id="sym-301179"></a>

## google::protobuf::internal::WireFormat::_InternalParseAndMergeField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 301 · prototype

```
const char * google::protobuf::internal::WireFormat::_InternalParseAndMergeField(Message * msg,const char * ptr,internal::ParseContext * ctx,uint64_t tag,const Reflection * reflection,const FieldDescriptor * field)
```

Комментарий исходника

```
Parses the value from the wire that belongs to tag.
```

<a id="sym-301180"></a>

## google::protobuf::internal::WireFormat::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 307 · prototype

```
google::protobuf::internal::WireFormat::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(WireFormat)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-301181"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::UnknownFieldSetFieldSkipper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 313 · function

```
google::protobuf::internal::UnknownFieldSetFieldSkipper::UnknownFieldSetFieldSkipper(UnknownFieldSet * unknown_fields)
```

AST · строки 313–314

```
314 Инициализирует — : unknown_fields_(unknown_fields)
314 Пустое тело функции.
```

<a id="sym-301182"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::~UnknownFieldSetFieldSkipper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 315 · function

```
google::protobuf::internal::UnknownFieldSetFieldSkipper::~UnknownFieldSetFieldSkipper()
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-301183"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 318 · prototype

```
bool google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
implements FieldSkipper -----------------------------------------
```

<a id="sym-301184"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 319 · prototype

```
bool google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipMessage(io::CodedInputStream * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-301185"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipUnknownEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 320 · prototype

```
void google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipUnknownEnum(int field_number,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301186"></a>

## google::protobuf::internal::WireFormat::WireTypeForField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 328 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForField(const FieldDescriptor * field)
```

AST · строки 328–335

```
330 Если (field->is_packed())
331   Возвращает WireFormatLite::WIRETYPE_LENGTH_DELIMITED
332 Иначе
333   Возвращает WireTypeForFieldType(field->type())
```

<a id="sym-301187"></a>

## google::protobuf::internal::WireFormat::WireTypeForFieldType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 337 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForFieldType(FieldDescriptor::Type type)
```

AST · строки 337–343

```
341 Возвращает WireFormatLite::WireTypeForFieldType( static_cast<WireFormatLite::FieldType>(implicit_cast<int>(type)))
```

<a id="sym-301188"></a>

## google::protobuf::internal::WireFormat::MakeTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 345 · function

```
uint32_t google::protobuf::internal::WireFormat::MakeTag(const FieldDescriptor * field)
```

AST · строки 345–347

```
346 Возвращает WireFormatLite::MakeTag(field->number(), WireTypeForField(field))
```

<a id="sym-301189"></a>

## google::protobuf::internal::WireFormat::TagSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 349 · function

```
size_t google::protobuf::internal::WireFormat::TagSize(int field_number,FieldDescriptor::Type type)
```

AST · строки 349–356

```
353 Возвращает WireFormatLite::TagSize( field_number, static_cast<WireFormatLite::FieldType>(implicit_cast<int>(type)))
```

<a id="sym-301190"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8String

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 358 · function

```
void google::protobuf::internal::WireFormat::VerifyUTF8String(const char * data,int size,WireFormat::Operation op)
```

AST · строки 358–369

```
360 Ветка препроцессора — #ifdef GOOGLE_PROTOBUF_UTF8_VALIDATION_ENABLED
361   Вызывает WireFormatLite::VerifyUtf8String( data, size, static_cast<WireFormatLite::Operation>(op), nullptr)
363   Ветка препроцессора — #else
365     Операция — (void)data
366     Операция — (void)size
367     Операция — (void)op
```

<a id="sym-301191"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 371 · function

```
void google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField(const char * data,int size,WireFormat::Operation op,const char * field_name)
```

AST · строки 371–384

```
374 Ветка препроцессора — #ifdef GOOGLE_PROTOBUF_UTF8_VALIDATION_ENABLED
375   Вызывает WireFormatLite::VerifyUtf8String( data, size, static_cast<WireFormatLite::Operation>(op), field_name)
377   Ветка препроцессора — #else
379     Операция — (void)data
380     Операция — (void)size
381     Операция — (void)op
382     Операция — (void)field_name
```

<a id="sym-301192"></a>

## google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 387 · function

```
uint8_t * google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Возвращает результат WireFormat::InternalSerializeUnknownMessageSetItemsToArray с аргументами  unknown_fields, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–392

```
390 Возвращает WireFormat::InternalSerializeUnknownMessageSetItemsToArray( unknown_fields, target, stream)
```

<a id="sym-301193"></a>

## google::protobuf::internal::ComputeUnknownMessageSetItemsSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 394 · function

```
size_t google::protobuf::internal::ComputeUnknownMessageSetItemsSize(const UnknownFieldSet & unknown_fields)
```

Возвращает результат WireFormat::ComputeUnknownMessageSetItemsSize с аргументами unknown_fields. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает WireFormat::ComputeUnknownMessageSetItemsSize(unknown_fields)
```

<a id="sym-301194"></a>

## google::protobuf::internal::ComputeUnknownFieldsSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 401 · prototype

```
PROTOBUF_EXPORT size_t google::protobuf::internal::ComputeUnknownFieldsSize(const InternalMetadata & metadata,size_t size,CachedSize * cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-301195"></a>

## google::protobuf::internal::MapKeyDataOnlyByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 404 · prototype

```
size_t google::protobuf::internal::MapKeyDataOnlyByteSize(const FieldDescriptor * field,const MapKey & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301196"></a>

## google::protobuf::internal::SerializeMapKeyWithCachedSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format.h, строка 407 · prototype

```
uint8_t * google::protobuf::internal::SerializeMapKeyWithCachedSizes(const FieldDescriptor * field,const MapKey & value,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-301197"></a>

## google::protobuf::internal::WireFormatLite::FieldTypeToCppType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 152 · prototype

```
CppType google::protobuf::internal::WireFormatLite::FieldTypeToCppType(FieldType type)
```

[Разбор связанной реализации](symbols-0302.md#sym-301387)

Комментарий исходника

```
Helper method to get the CppType for a particular Type.
```

<a id="sym-301198"></a>

## google::protobuf::internal::WireFormatLite::WireTypeForFieldType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 155 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormatLite::WireTypeForFieldType(WireFormatLite::FieldType type)
```

Возвращает результат индексирования kWireTypeForFieldType значением type. Проверка допустимости индекса внутри оператора [] зависит от типа kWireTypeForFieldType.

AST · строки 155–158

```
157 Возвращает kWireTypeForFieldType[type]
```

<a id="sym-301199"></a>

## google::protobuf::internal::WireFormatLite::MakeTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 170 · prototype

```
uint32_t google::protobuf::internal::WireFormatLite::MakeTag(int field_number,WireType type)
```

[Разбор связанной реализации](symbols-0302.md#sym-301388)

Комментарий исходника

```
Helper functions for encoding and decoding tags.  (Inlined below and in
_inl.h)

This is different from MakeTag(field->number(), field->type()) in the
case of packed repeated fields.
```

<a id="sym-301200"></a>

## google::protobuf::internal::WireFormatLite::GetTagWireType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 171 · prototype

```
WireType google::protobuf::internal::WireFormatLite::GetTagWireType(uint32_t tag)
```

[Разбор связанной реализации](symbols-0302.md#sym-301389)

<a id="sym-301201"></a>

## google::protobuf::internal::WireFormatLite::GetTagFieldNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 172 · prototype

```
int google::protobuf::internal::WireFormatLite::GetTagFieldNumber(uint32_t tag)
```

[Разбор связанной реализации](symbols-0302.md#sym-301390)

<a id="sym-301202"></a>

## google::protobuf::internal::WireFormatLite::TagSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 176 · prototype

```
size_t google::protobuf::internal::WireFormatLite::TagSize(int field_number,WireFormatLite::FieldType type)
```

[Разбор связанной реализации](symbols-0302.md#sym-301391)

Комментарий исходника

```
Compute the byte size of a tag.  For groups, this includes both the start
and end tags.
```

<a id="sym-301203"></a>

## google::protobuf::internal::WireFormatLite::SkipField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 183 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
Skips a field value with the given tag.  The input should start
positioned immediately after the tag.  Skipped values are simply
discarded, not recorded anywhere.  See WireFormat::SkipField() for a
version that records to an UnknownFieldSet.
```

<a id="sym-301204"></a>

## google::protobuf::internal::WireFormatLite::SkipField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 188 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipField(io::CodedInputStream * input,uint32_t tag,io::CodedOutputStream * output)
```

Комментарий исходника

```
Skips a field value with the given tag.  The input should start
positioned immediately after the tag. Skipped values are recorded to a
CodedOutputStream.
```

<a id="sym-301205"></a>

## google::protobuf::internal::WireFormatLite::SkipMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 194 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipMessage(io::CodedInputStream * input)
```

Комментарий исходника

```
Reads and ignores a message from the input.  Skipped values are simply
discarded, not recorded anywhere.  See WireFormat::SkipMessage() for a
version that records to an UnknownFieldSet.
```

<a id="sym-301206"></a>

## google::protobuf::internal::WireFormatLite::SkipMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 198 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipMessage(io::CodedInputStream * input,io::CodedOutputStream * output)
```

Комментарий исходника

```
Reads and ignores a message from the input.  Skipped values are recorded
to a CodedOutputStream.
```

<a id="sym-301207"></a>

## google::protobuf::internal::WireFormatLite::EncodeFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 233 · prototype

```
uint32_t google::protobuf::internal::WireFormatLite::EncodeFloat(float value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301392)

Комментарий исходника

```
Helper functions for converting between floats/doubles and IEEE-754
uint32s/uint64s so that they can be written.  (Assumes your platform
uses IEEE-754 floats.)
```

<a id="sym-301208"></a>

## google::protobuf::internal::WireFormatLite::DecodeFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 234 · prototype

```
float google::protobuf::internal::WireFormatLite::DecodeFloat(uint32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301393)

<a id="sym-301209"></a>

## google::protobuf::internal::WireFormatLite::EncodeDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 235 · prototype

```
uint64_t google::protobuf::internal::WireFormatLite::EncodeDouble(double value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301394)

<a id="sym-301210"></a>

## google::protobuf::internal::WireFormatLite::DecodeDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 236 · prototype

```
double google::protobuf::internal::WireFormatLite::DecodeDouble(uint64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301395)

<a id="sym-301211"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 244 · prototype

```
uint32_t google::protobuf::internal::WireFormatLite::ZigZagEncode32(int32_t n)
```

[Разбор связанной реализации](symbols-0302.md#sym-301396)

Комментарий исходника

```
Helper functions for mapping signed integers to unsigned integers in
such a way that numbers with small magnitudes will encode to smaller
varints.  If you simply static_cast a negative number to an unsigned
number and varint-encode it, it will always take 10 bytes, defeating
the purpose of varint.  So, for the "sint32" and "sint64" field types,
we ZigZag-encode the values.
```

<a id="sym-301212"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 245 · prototype

```
int32_t google::protobuf::internal::WireFormatLite::ZigZagDecode32(uint32_t n)
```

[Разбор связанной реализации](symbols-0302.md#sym-301397)

<a id="sym-301213"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 246 · prototype

```
uint64_t google::protobuf::internal::WireFormatLite::ZigZagEncode64(int64_t n)
```

[Разбор связанной реализации](symbols-0302.md#sym-301398)

<a id="sym-301214"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 247 · prototype

```
int64_t google::protobuf::internal::WireFormatLite::ZigZagDecode64(uint64_t n)
```

[Разбор связанной реализации](symbols-0302.md#sym-301399)

<a id="sym-301215"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 259 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,CType * value)
```

Комментарий исходника

```
For primitive fields, we just use a templatized routine parameterized by
the represented type and the FieldType. These are specialized with the
appropriate definition for each declared type.
```

<a id="sym-301216"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 266 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Reads repeated primitive values, with optimizations for repeats.
tag_size and tag should both be compile-time constants provided by the
protocol compiler.
```

<a id="sym-301217"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitiveNoInline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 273 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitiveNoInline(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Identical to ReadRepeatedPrimitive, except will not inline the
implementation.
```

<a id="sym-301218"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 283 · prototype

```
PROTOBUF_NDEBUG_INLINE const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,CType * value)
```

Комментарий исходника

```
Reads a primitive value directly from the provided buffer. It returns a
pointer past the segment of data that was read.

This is only implemented for the types with fixed wire size, e.g.
float, double, and the (s)fixed* types.
```

<a id="sym-301219"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 290 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadPackedPrimitive(io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Reads a primitive packed field.

This is only implemented for packable types.
```

<a id="sym-301220"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedPrimitiveNoInline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 296 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadPackedPrimitiveNoInline(io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Identical to ReadPackedPrimitive, except will not inline the
implementation.
```

<a id="sym-301221"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedEnumNoInline

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 301 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadPackedEnumNoInline(io::CodedInputStream * input,bool (* is_valid)(int),RepeatedField<int> * values)
```

Комментарий исходника

```
Read a packed enum field. If the is_valid function is not nullptr, values
for which is_valid(value) returns false are silently dropped.
```

<a id="sym-301222"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedEnumPreserveUnknowns

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 308 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadPackedEnumPreserveUnknowns(io::CodedInputStream * input,int field_number,bool (* is_valid)(int),io::CodedOutputStream * unknown_fields_stream,RepeatedField<int> * values)
```

Комментарий исходника

```
Read a packed enum field. If the is_valid function is not nullptr, values
for which is_valid(value) returns false are appended to
unknown_fields_stream.
```

<a id="sym-301223"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 314 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string * value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301400)

Комментарий исходника

```
Read a string.  ReadString(..., std::string* value) requires an
existing std::string.
```

<a id="sym-301224"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 321 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string ** p)
```

[Разбор связанной реализации](symbols-0302.md#sym-301401)

Комментарий исходника

```
ReadString(..., std::string** p) is internal-only, and should only be
called from generated code. It starts by setting *p to "new std::string" if
*p == &GetEmptyStringAlreadyInited().  It then invokes
ReadString(io::CodedInputStream* input, *p).  This is useful for reducing
code size.
```

<a id="sym-301225"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 323 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,std::string * value)
```

Употребления имени в той же области · [строка 886](symbols-0302.md#sym-301400) · [строка 891](symbols-0302.md#sym-301401)

Комментарий исходника

```
Analogous to ReadString().
```

<a id="sym-301226"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 324 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,std::string ** p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 886](symbols-0302.md#sym-301400) · [строка 891](symbols-0302.md#sym-301401)

<a id="sym-301227"></a>

## google::protobuf::internal::WireFormatLite::VerifyUtf8String

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 332 · prototype

```
bool google::protobuf::internal::WireFormatLite::VerifyUtf8String(const char * data,int size,Operation op,const char * field_name)
```

Комментарий исходника

```
Returns true if the data is valid UTF-8.
```

<a id="sym-301228"></a>

## google::protobuf::internal::WireFormatLite::ReadGroup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 336 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadGroup(int field_number,io::CodedInputStream * input,MessageType * value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301430)

<a id="sym-301229"></a>

## google::protobuf::internal::WireFormatLite::ReadMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 340 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadMessage(io::CodedInputStream * input,MessageType * value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301431)

<a id="sym-301230"></a>

## google::protobuf::internal::WireFormatLite::ReadMessageNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 344 · function

```
bool google::protobuf::internal::WireFormatLite::ReadMessageNoVirtual(io::CodedInputStream * input,MessageType * value)
```

Возвращает результат ReadMessage с аргументами input, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает ReadMessage(input, value)
```

<a id="sym-301231"></a>

## google::protobuf::internal::WireFormatLite::WriteTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 352 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteTag(int field_number,WireType type,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write a tag.  The Write*() functions typically include the tag, so
normally there's no need to call this unless using the Write*NoTag()
variants.
```

<a id="sym-301232"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 356 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write fields, without tags.
```

<a id="sym-301233"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 358 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301234"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 360 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteUInt32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301235"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 362 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteUInt64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301236"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 364 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301237"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 366 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301238"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 368 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteFixed32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301239"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 370 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteFixed64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301240"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 372 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag(int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301241"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 374 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag(int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301242"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 376 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteFloatNoTag(float value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301243"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 378 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteDoubleNoTag(double value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301244"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 380 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteBoolNoTag(bool value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301245"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 382 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteEnumNoTag(int value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301246"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 386 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFloatArray(const float * a,int n,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write array of primitive fields, without tags
```

<a id="sym-301247"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 388 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteDoubleArray(const double * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301248"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32Array

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 390 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed32Array(const uint32_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301249"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64Array

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 392 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed64Array(const uint64_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301250"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32Array

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 394 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed32Array(const int32_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301251"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64Array

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 396 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed64Array(const int64_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301252"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 398 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBoolArray(const bool * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301253"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 402 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteInt32(int field_number,int32_t value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write fields, including tags.
```

<a id="sym-301254"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 404 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteInt64(int field_number,int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301255"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 406 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteUInt32(int field_number,uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301256"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 408 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteUInt64(int field_number,uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301257"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 410 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSInt32(int field_number,int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301258"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 412 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSInt64(int field_number,int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301259"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 414 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed32(int field_number,uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301260"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 416 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed64(int field_number,uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301261"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 418 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed32(int field_number,int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301262"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 420 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed64(int field_number,int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301263"></a>

## google::protobuf::internal::WireFormatLite::WriteFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 422 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFloat(int field_number,float value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301264"></a>

## google::protobuf::internal::WireFormatLite::WriteDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 424 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteDouble(int field_number,double value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301265"></a>

## google::protobuf::internal::WireFormatLite::WriteBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 426 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBool(int field_number,bool value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301266"></a>

## google::protobuf::internal::WireFormatLite::WriteEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 428 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteEnum(int field_number,int value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301267"></a>

## google::protobuf::internal::WireFormatLite::WriteString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 431 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteString(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301268"></a>

## google::protobuf::internal::WireFormatLite::WriteBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 433 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBytes(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301269"></a>

## google::protobuf::internal::WireFormatLite::WriteStringMaybeAliased

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 435 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteStringMaybeAliased(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301270"></a>

## google::protobuf::internal::WireFormatLite::WriteBytesMaybeAliased

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 438 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBytesMaybeAliased(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301271"></a>

## google::protobuf::internal::WireFormatLite::WriteGroup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 441 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteGroup(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301272"></a>

## google::protobuf::internal::WireFormatLite::WriteMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 443 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteMessage(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301273"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupMaybeToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 447 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteGroupMaybeToArray(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Like above, but these will check if the output stream has enough
space to write directly to a flat array.
```

<a id="sym-301274"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageMaybeToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 449 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteMessageMaybeToArray(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301275"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 457 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual(int field_number,const MessageType & value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Like above, but de-virtualize the call to SerializeWithCachedSizes().  The
pointer must point at an instance of MessageType, *not* a subclass (or
the subclass must not override SerializeWithCachedSizes()).
```

<a id="sym-301276"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 461 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual(int field_number,const MessageType & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301277"></a>

## google::protobuf::internal::WireFormatLite::WriteTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 466 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteTagToArray(int field_number,WireType type,uint8_t * target)
```

Комментарий исходника

```
Like above, but use only *ToArray methods of CodedOutputStream.
```

<a id="sym-301278"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 471 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(int32_t value,uint8_t * target)
```

Употребления имени в той же области · [строка 1536](symbols-0302.md#sym-301480)

Комментарий исходника

```
Write fields, without tags.
```

<a id="sym-301279"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 473 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1542](symbols-0302.md#sym-301481)

<a id="sym-301280"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 475 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1548](symbols-0302.md#sym-301482)

<a id="sym-301281"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 477 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1554](symbols-0302.md#sym-301483)

<a id="sym-301282"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 479 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1560](symbols-0302.md#sym-301484)

<a id="sym-301283"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 481 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1566](symbols-0302.md#sym-301485)

<a id="sym-301284"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 483 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1572](symbols-0302.md#sym-301486)

<a id="sym-301285"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 485 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1578](symbols-0302.md#sym-301487)

<a id="sym-301286"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 487 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1584](symbols-0302.md#sym-301488)

<a id="sym-301287"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 489 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1590](symbols-0302.md#sym-301489)

<a id="sym-301288"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 491 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(float value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1595](symbols-0302.md#sym-301490)

<a id="sym-301289"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 493 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(double value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1601](symbols-0302.md#sym-301491)

<a id="sym-301290"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 495 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(bool value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1606](symbols-0302.md#sym-301492)

<a id="sym-301291"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 497 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(int value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1611](symbols-0302.md#sym-301493)

<a id="sym-301292"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 502 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

Комментарий исходника

```
Write fields, without tags.  These require that value.size() > 0.
```

<a id="sym-301293"></a>

## google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 506 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1501](symbols-0302.md#sym-301472) · [строка 1505](symbols-0302.md#sym-301473) · [строка 1509](symbols-0302.md#sym-301474) · [строка 1513](symbols-0302.md#sym-301475)

<a id="sym-301294"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 510 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1536](symbols-0302.md#sym-301480)

<a id="sym-301295"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 512 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1542](symbols-0302.md#sym-301481)

<a id="sym-301296"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 514 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1548](symbols-0302.md#sym-301482)

<a id="sym-301297"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 516 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1554](symbols-0302.md#sym-301483)

<a id="sym-301298"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 518 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1560](symbols-0302.md#sym-301484)

<a id="sym-301299"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 520 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1566](symbols-0302.md#sym-301485)

<a id="sym-301300"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 522 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1572](symbols-0302.md#sym-301486)

<a id="sym-301301"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 524 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1578](symbols-0302.md#sym-301487)

<a id="sym-301302"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 526 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1584](symbols-0302.md#sym-301488)

<a id="sym-301303"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 528 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1590](symbols-0302.md#sym-301489)

<a id="sym-301304"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 530 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(const RepeatedField<float> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1595](symbols-0302.md#sym-301490)

<a id="sym-301305"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 532 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(const RepeatedField<double> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1601](symbols-0302.md#sym-301491)

<a id="sym-301306"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 534 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(const RepeatedField<bool> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1606](symbols-0302.md#sym-301492)

<a id="sym-301307"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 536 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(const RepeatedField<int> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1611](symbols-0302.md#sym-301493)

<a id="sym-301308"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 540 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

Комментарий исходника

```
Write fields, including tags.
```

<a id="sym-301309"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 543 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301310"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 546 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301311"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 549 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301312"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 552 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301313"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 555 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301314"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 558 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301315"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 561 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301316"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 564 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301317"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 567 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301318"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 570 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,float value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301319"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 573 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,double value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301320"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 576 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,bool value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301321"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 579 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,int value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301322"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 584 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveToArray(int field_number,const RepeatedField<T> & value,uint8_t * (* Writer)(int,T,uint8_t *),uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1634](symbols-0302.md#sym-301495) · [строка 1638](symbols-0302.md#sym-301496) · [строка 1642](symbols-0302.md#sym-301497) · [строка 1646](symbols-0302.md#sym-301498)

<a id="sym-301323"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 588 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301324"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 590 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301325"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 592 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301326"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 594 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301327"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 596 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301328"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 598 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301329"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 600 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301330"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 602 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301331"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 604 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301332"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 606 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301333"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 608 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,const RepeatedField<float> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301334"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 610 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,const RepeatedField<double> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301335"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 612 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,const RepeatedField<bool> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301336"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 614 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,const RepeatedField<int> & value,uint8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301337"></a>

## google::protobuf::internal::WireFormatLite::WriteStringToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 617 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteStringToArray(int field_number,const std::string & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301338"></a>

## google::protobuf::internal::WireFormatLite::WriteBytesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 619 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBytesToArray(int field_number,const std::string & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301339"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteGroup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 627 · prototype

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteGroup(int field_number,const MessageLite & value,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Комментарий исходника

```
Whether to serialize deterministically (e.g., map keys are
sorted) is a property of a CodedOutputStream, and in the process
of serialization, the "ToArray" variants may be invoked.  But they don't
have a CodedOutputStream available, so they get an additional parameter
telling them whether to serialize deterministically.
```

<a id="sym-301340"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 630 · prototype

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteMessage(int field_number,const MessageLite & value,int cached_size,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 666](symbols-0302.md#sym-301344)

<a id="sym-301341"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 639 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray(int field_number,const MessageType & value,uint8_t * target)
```

Комментарий исходника

```
Like above, but de-virtualize the call to SerializeWithCachedSizes().  The
pointer must point at an instance of MessageType, *not* a subclass (or
the subclass must not override SerializeWithCachedSizes()).
```

<a id="sym-301342"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 642 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray(int field_number,const MessageType & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-301343"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 647 · function

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteGroupToArray(int field_number,const MessageLite & value,uint8_t * target)
```

AST · строки 647–656

```
649 Объявляет — io::EpsCopyOutputStream stream( target, value.GetCachedSize() + static_cast<int>(2 * io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(field_number) << 3)), io::CodedOutputStream::IsDefaultSerializationDeterministic());
655 Возвращает InternalWriteGroup(field_number, value, target, &stream)
```

<a id="sym-301344"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 657 · function

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteMessageToArray(int field_number,const MessageLite & value,uint8_t * target)
```

AST · строки 657–668

```
659 Объявляет — int size = value.GetCachedSize();
660 Объявляет — io::EpsCopyOutputStream stream( target, size + static_cast<int>(io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(field_number) << 3) + io::CodedOutputStream::VarintSize32(size)), io::CodedOutputStream::IsDefaultSerializationDeterministic());
666 Возвращает InternalWriteMessage(field_number, value, value.GetCachedSize(), target, &stream)
```

<a id="sym-301345"></a>

## google::protobuf::internal::WireFormatLite::Int32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 674 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int32Size(int32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301513)

Комментарий исходника

```
Compute the byte size of a field.  The XxSize() functions do NOT include
the tag, so you must also call TagSize().  (This is because, for repeated
fields, you should only call TagSize() once and multiply it by the element
count, but you may have to call XxSize() for each individual element.)
```

<a id="sym-301346"></a>

## google::protobuf::internal::WireFormatLite::Int64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 675 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int64Size(int64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301514)

<a id="sym-301347"></a>

## google::protobuf::internal::WireFormatLite::UInt32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 676 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt32Size(uint32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301515)

<a id="sym-301348"></a>

## google::protobuf::internal::WireFormatLite::UInt64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 677 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt64Size(uint64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301516)

<a id="sym-301349"></a>

## google::protobuf::internal::WireFormatLite::SInt32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 678 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt32Size(int32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301517)

<a id="sym-301350"></a>

## google::protobuf::internal::WireFormatLite::SInt64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 679 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt64Size(int64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301518)

<a id="sym-301351"></a>

## google::protobuf::internal::WireFormatLite::EnumSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 680 · prototype

```
size_t google::protobuf::internal::WireFormatLite::EnumSize(int value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301519)

<a id="sym-301352"></a>

## google::protobuf::internal::WireFormatLite::Int32SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 681 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int32SizePlusOne(int32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301520)

<a id="sym-301353"></a>

## google::protobuf::internal::WireFormatLite::Int64SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 682 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int64SizePlusOne(int64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301521)

<a id="sym-301354"></a>

## google::protobuf::internal::WireFormatLite::UInt32SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 683 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt32SizePlusOne(uint32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301522)

<a id="sym-301355"></a>

## google::protobuf::internal::WireFormatLite::UInt64SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 684 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt64SizePlusOne(uint64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301523)

<a id="sym-301356"></a>

## google::protobuf::internal::WireFormatLite::SInt32SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 685 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt32SizePlusOne(int32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301524)

<a id="sym-301357"></a>

## google::protobuf::internal::WireFormatLite::SInt64SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 686 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt64SizePlusOne(int64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301525)

<a id="sym-301358"></a>

## google::protobuf::internal::WireFormatLite::EnumSizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 687 · prototype

```
size_t google::protobuf::internal::WireFormatLite::EnumSizePlusOne(int value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301526)

<a id="sym-301359"></a>

## google::protobuf::internal::WireFormatLite::Int32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 689 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int32Size(const RepeatedField<int32_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301360"></a>

## google::protobuf::internal::WireFormatLite::Int64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 690 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int64Size(const RepeatedField<int64_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301361"></a>

## google::protobuf::internal::WireFormatLite::UInt32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 691 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt32Size(const RepeatedField<uint32_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301362"></a>

## google::protobuf::internal::WireFormatLite::UInt64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 692 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt64Size(const RepeatedField<uint64_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301363"></a>

## google::protobuf::internal::WireFormatLite::SInt32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 693 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt32Size(const RepeatedField<int32_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301364"></a>

## google::protobuf::internal::WireFormatLite::SInt64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 694 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt64Size(const RepeatedField<int64_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301365"></a>

## google::protobuf::internal::WireFormatLite::EnumSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 695 · prototype

```
size_t google::protobuf::internal::WireFormatLite::EnumSize(const RepeatedField<int> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301366"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 706 · prototype

```
size_t google::protobuf::internal::WireFormatLite::StringSize(const std::string & value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301527)

<a id="sym-301367"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 707 · prototype

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(const std::string & value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301528)

<a id="sym-301368"></a>

## google::protobuf::internal::WireFormatLite::GroupSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 710 · prototype

```
size_t google::protobuf::internal::WireFormatLite::GroupSize(const MessageType & value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301529)

<a id="sym-301369"></a>

## google::protobuf::internal::WireFormatLite::MessageSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 712 · prototype

```
size_t google::protobuf::internal::WireFormatLite::MessageSize(const MessageType & value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301530)

<a id="sym-301370"></a>

## google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 718 · prototype

```
size_t google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual(const MessageType & value)
```

Комментарий исходника

```
Like above, but de-virtualize the call to ByteSize().  The
pointer must point at an instance of MessageType, *not* a subclass (or
the subclass must not override ByteSize()).
```

<a id="sym-301371"></a>

## google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 720 · prototype

```
size_t google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual(const MessageType & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301372"></a>

## google::protobuf::internal::WireFormatLite::LengthDelimitedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 724 · prototype

```
size_t google::protobuf::internal::WireFormatLite::LengthDelimitedSize(size_t length)
```

[Разбор связанной реализации](symbols-0302.md#sym-301533)

Комментарий исходника

```
Given the length of data, calculate the byte size of the data on the
wire if we encode the data as a length delimited field.
```

<a id="sym-301373"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 731 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
A helper method for the repeated primitive reader. This method has
optimizations for primitive types that have fixed size on the wire, and
can be read using potentially faster paths.
```

<a id="sym-301374"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 737 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive(io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Like ReadRepeatedFixedSizePrimitive but for packed primitive fields.
```

<a id="sym-301375"></a>

## google::protobuf::internal::WireFormatLite::WriteSubMessageMaybeToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 742 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSubMessageMaybeToArray(int size,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-301376"></a>

## google::protobuf::internal::WireFormatLite::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 745 · prototype

```
google::protobuf::internal::WireFormatLite::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(WireFormatLite)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-301377"></a>

## google::protobuf::internal::FieldSkipper::FieldSkipper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 754 · function

```
google::protobuf::internal::FieldSkipper::FieldSkipper()
```

AST · строки 754–754

```
754 Пустое тело функции.
```

<a id="sym-301378"></a>

## google::protobuf::internal::FieldSkipper::~FieldSkipper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 755 · function

```
google::protobuf::internal::FieldSkipper::~FieldSkipper()
```

AST · строки 755–755

```
755 Пустое тело функции.
```

<a id="sym-301379"></a>

## google::protobuf::internal::FieldSkipper::SkipField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 758 · prototype

```
bool google::protobuf::internal::FieldSkipper::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
Skip a field whose tag has already been consumed.
```

<a id="sym-301380"></a>

## google::protobuf::internal::FieldSkipper::SkipMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 762 · prototype

```
bool google::protobuf::internal::FieldSkipper::SkipMessage(io::CodedInputStream * input)
```

Комментарий исходника

```
Skip an entire message or group, up to an end-group tag (which is consumed)
or end-of-stream.
```

<a id="sym-301381"></a>

## google::protobuf::internal::FieldSkipper::SkipUnknownEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 767 · prototype

```
void google::protobuf::internal::FieldSkipper::SkipUnknownEnum(int field_number,int value)
```

Комментарий исходника

```
Deal with an already-parsed unrecognized enum value.  The default
implementation does nothing, but the UnknownFieldSet-based implementation
saves it as an unknown varint.
```

<a id="sym-301382"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::CodedOutputStreamFieldSkipper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 774 · function

```
google::protobuf::internal::CodedOutputStreamFieldSkipper::CodedOutputStreamFieldSkipper(io::CodedOutputStream * unknown_fields)
```

AST · строки 774–775

```
775 Инициализирует — : unknown_fields_(unknown_fields)
775 Пустое тело функции.
```

<a id="sym-301383"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::~CodedOutputStreamFieldSkipper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 776 · function

```
google::protobuf::internal::CodedOutputStreamFieldSkipper::~CodedOutputStreamFieldSkipper()
```

AST · строки 776–776

```
776 Пустое тело функции.
```

<a id="sym-301384"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 779 · prototype

```
bool google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
implements FieldSkipper -----------------------------------------
```

<a id="sym-301385"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 780 · prototype

```
bool google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipMessage(io::CodedInputStream * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-301386"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipUnknownEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 781 · prototype

```
void google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipUnknownEnum(int field_number,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301387"></a>

## google::protobuf::internal::WireFormatLite::FieldTypeToCppType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 789 · function

```
WireFormatLite::CppType google::protobuf::internal::WireFormatLite::FieldTypeToCppType(FieldType type)
```

Возвращает результат индексирования kFieldTypeToCppTypeMap значением type. Проверка допустимости индекса внутри оператора [] зависит от типа kFieldTypeToCppTypeMap.

AST · строки 789–792

```
791 Возвращает kFieldTypeToCppTypeMap[type]
```

<a id="sym-301388"></a>

## google::protobuf::internal::WireFormatLite::MakeTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 794 · function

```
uint32_t google::protobuf::internal::WireFormatLite::MakeTag(int field_number,WireType type)
```

Возвращает результат GOOGLE_PROTOBUF_WIRE_FORMAT_MAKE_TAG с аргументами field_number, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает GOOGLE_PROTOBUF_WIRE_FORMAT_MAKE_TAG(field_number, type)
```

<a id="sym-301389"></a>

## google::protobuf::internal::WireFormatLite::GetTagWireType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 799 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormatLite::GetTagWireType(uint32_t tag)
```

AST · строки 799–801

```
800 Возвращает static_cast<WireType>(tag & kTagTypeMask)
```

<a id="sym-301390"></a>

## google::protobuf::internal::WireFormatLite::GetTagFieldNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 803 · function

```
int google::protobuf::internal::WireFormatLite::GetTagFieldNumber(uint32_t tag)
```

AST · строки 803–805

```
804 Возвращает static_cast<int>(tag >> kTagTypeBits)
```

<a id="sym-301391"></a>

## google::protobuf::internal::WireFormatLite::TagSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 807 · function

```
size_t google::protobuf::internal::WireFormatLite::TagSize(int field_number,WireFormatLite::FieldType type)
```

AST · строки 807–817

```
809 Объявляет — size_t result = io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(field_number << kTagTypeBits));
811 Если (type == TYPE_GROUP)
813   Возвращает result * 2
814 Иначе
815   Возвращает result
```

<a id="sym-301392"></a>

## google::protobuf::internal::WireFormatLite::EncodeFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 819 · function

```
uint32_t google::protobuf::internal::WireFormatLite::EncodeFloat(float value)
```

AST · строки 819–821

```
820 Возвращает bit_cast<uint32_t>(value)
```

<a id="sym-301393"></a>

## google::protobuf::internal::WireFormatLite::DecodeFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 823 · function

```
float google::protobuf::internal::WireFormatLite::DecodeFloat(uint32_t value)
```

AST · строки 823–825

```
824 Возвращает bit_cast<float>(value)
```

<a id="sym-301394"></a>

## google::protobuf::internal::WireFormatLite::EncodeDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 827 · function

```
uint64_t google::protobuf::internal::WireFormatLite::EncodeDouble(double value)
```

AST · строки 827–829

```
828 Возвращает bit_cast<uint64_t>(value)
```

<a id="sym-301395"></a>

## google::protobuf::internal::WireFormatLite::DecodeDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 831 · function

```
double google::protobuf::internal::WireFormatLite::DecodeDouble(uint64_t value)
```

AST · строки 831–833

```
832 Возвращает bit_cast<double>(value)
```

<a id="sym-301396"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 859 · function

```
uint32_t google::protobuf::internal::WireFormatLite::ZigZagEncode32(int32_t n)
```

AST · строки 859–863

```
862 Возвращает (static_cast<uint32_t>(n) << 1) ^ static_cast<uint32_t>(n >> 31)
```

<a id="sym-301397"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 865 · function

```
int32_t google::protobuf::internal::WireFormatLite::ZigZagDecode32(uint32_t n)
```

AST · строки 865–868

```
867 Возвращает static_cast<int32_t>((n >> 1) ^ (~(n & 1) + 1))
```

<a id="sym-301398"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 870 · function

```
uint64_t google::protobuf::internal::WireFormatLite::ZigZagEncode64(int64_t n)
```

AST · строки 870–874

```
873 Возвращает (static_cast<uint64_t>(n) << 1) ^ static_cast<uint64_t>(n >> 63)
```

<a id="sym-301399"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 876 · function

```
int64_t google::protobuf::internal::WireFormatLite::ZigZagDecode64(uint64_t n)
```

AST · строки 876–879

```
878 Возвращает static_cast<int64_t>((n >> 1) ^ (~(n & 1) + 1))
```

<a id="sym-301400"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 884 · function

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string * value)
```

Возвращает результат ReadBytes с аргументами input, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает ReadBytes(input, value)
```

<a id="sym-301401"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 889 · function

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string ** p)
```

Возвращает результат ReadBytes с аргументами input, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–892

```
891 Возвращает ReadBytes(input, p)
```

<a id="sym-301402"></a>

## google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 894 · function

```
uint8_t * google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray(const std::string & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

AST · строки 894–899

```
897 Возвращает stream->WriteRaw(unknown_fields.data(), static_cast<int>(unknown_fields.size()), target)
```

<a id="sym-301403"></a>

## google::protobuf::internal::ComputeUnknownMessageSetItemsSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 901 · function

```
size_t google::protobuf::internal::ComputeUnknownMessageSetItemsSize(const std::string & unknown_fields)
```

Возвращает результат unknown_fields.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает unknown_fields.size()
```

<a id="sym-301404"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 909 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int32_t * value)
```

Границы Ctags · строки 909–915

```
911 Объявляет — uint32_t temp;
912 Если (!input->ReadVarint32(&temp))
912   Возвращает false
913 Записывает в *value значение static_cast<int32_t>(temp)
914 Возвращает true
```

<a id="sym-301405"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 917 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int64_t * value)
```

Границы Ctags · строки 917–923

```
919 Объявляет — uint64_t temp;
920 Если (!input->ReadVarint64(&temp))
920   Возвращает false
921 Записывает в *value значение static_cast<int64_t>(temp)
922 Возвращает true
```

<a id="sym-301406"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 926 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint32_t * value)
```

Возвращает результат input->ReadVarint32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 926–929

```
928 Возвращает input->ReadVarint32(value)
```

<a id="sym-301407"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 932 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint64_t * value)
```

Возвращает результат input->ReadVarint64 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 932–935

```
934 Возвращает input->ReadVarint64(value)
```

<a id="sym-301408"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 937 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int32_t * value)
```

Границы Ctags · строки 937–943

```
939 Объявляет — uint32_t temp;
940 Если (!input->ReadVarint32(&temp))
940   Возвращает false
941 Записывает в *value значение ZigZagDecode32(temp)
942 Возвращает true
```

<a id="sym-301409"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 945 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int64_t * value)
```

Границы Ctags · строки 945–951

```
947 Объявляет — uint64_t temp;
948 Если (!input->ReadVarint64(&temp))
948   Возвращает false
949 Записывает в *value значение ZigZagDecode64(temp)
950 Возвращает true
```

<a id="sym-301410"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 954 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint32_t * value)
```

Возвращает результат input->ReadLittleEndian32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 954–957

```
956 Возвращает input->ReadLittleEndian32(value)
```

<a id="sym-301411"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 960 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint64_t * value)
```

Возвращает результат input->ReadLittleEndian64 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 960–963

```
962 Возвращает input->ReadLittleEndian64(value)
```

<a id="sym-301412"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 966 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int32_t * value)
```

Границы Ctags · строки 966–972

```
968 Объявляет — uint32_t temp;
969 Если (!input->ReadLittleEndian32(&temp))
969   Возвращает false
970 Записывает в *value значение static_cast<int32_t>(temp)
971 Возвращает true
```

<a id="sym-301413"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 975 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int64_t * value)
```

Границы Ctags · строки 975–981

```
977 Объявляет — uint64_t temp;
978 Если (!input->ReadLittleEndian64(&temp))
978   Возвращает false
979 Записывает в *value значение static_cast<int64_t>(temp)
980 Возвращает true
```

<a id="sym-301414"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 983 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,float * value)
```

Границы Ctags · строки 983–989

```
985 Объявляет — uint32_t temp;
986 Если (!input->ReadLittleEndian32(&temp))
986   Возвращает false
987 Записывает в *value значение DecodeFloat(temp)
988 Возвращает true
```

<a id="sym-301415"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 991 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,double * value)
```

Границы Ctags · строки 991–997

```
993 Объявляет — uint64_t temp;
994 Если (!input->ReadLittleEndian64(&temp))
994   Возвращает false
995 Записывает в *value значение DecodeDouble(temp)
996 Возвращает true
```

<a id="sym-301416"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 999 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,bool * value)
```

Границы Ctags · строки 999–1005

```
1001 Объявляет — uint64_t temp;
1002 Если (!input->ReadVarint64(&temp))
1002   Возвращает false
1003 Записывает в *value значение temp != 0
1004 Возвращает true
```

<a id="sym-301417"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1007 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int * value)
```

Границы Ctags · строки 1007–1013

```
1009 Объявляет — uint32_t temp;
1010 Если (!input->ReadVarint32(&temp))
1010   Возвращает false
1011 Записывает в *value значение static_cast<int>(temp)
1012 Возвращает true
```

<a id="sym-301418"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1017 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,uint32_t * value)
```

Возвращает результат io::CodedInputStream::ReadLittleEndian32FromArray с аргументами buffer, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1017–1020

```
1019 Возвращает io::CodedInputStream::ReadLittleEndian32FromArray(buffer, value)
```

<a id="sym-301419"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1023 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,uint64_t * value)
```

Возвращает результат io::CodedInputStream::ReadLittleEndian64FromArray с аргументами buffer, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1023–1026

```
1025 Возвращает io::CodedInputStream::ReadLittleEndian64FromArray(buffer, value)
```

<a id="sym-301420"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1029 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,int32_t * value)
```

Границы Ctags · строки 1029–1035

```
1031 Объявляет — uint32_t temp;
1032 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian32FromArray(buffer, &temp)
1033 Записывает в *value значение static_cast<int32_t>(temp)
1034 Возвращает buffer
```

<a id="sym-301421"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1038 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,int64_t * value)
```

Границы Ctags · строки 1038–1044

```
1040 Объявляет — uint64_t temp;
1041 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian64FromArray(buffer, &temp)
1042 Записывает в *value значение static_cast<int64_t>(temp)
1043 Возвращает buffer
```

<a id="sym-301422"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1047 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,float * value)
```

Границы Ctags · строки 1047–1053

```
1049 Объявляет — uint32_t temp;
1050 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian32FromArray(buffer, &temp)
1051 Записывает в *value значение DecodeFloat(temp)
1052 Возвращает buffer
```

<a id="sym-301423"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1056 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,double * value)
```

Границы Ctags · строки 1056–1062

```
1058 Объявляет — uint64_t temp;
1059 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian64FromArray(buffer, &temp)
1060 Записывает в *value значение DecodeDouble(temp)
1061 Возвращает buffer
```

<a id="sym-301424"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1065 · function

```
bool google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive(int,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1065–1078

```
1068 Объявляет — CType value;
1069 Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1069   Возвращает false
1070 Вызывает values->Add(value)
1071 Объявляет — int elements_already_reserved = values->Capacity() - values->size();
1072 Цикл с условием — while (elements_already_reserved > 0 && input->ExpectTag(tag))
1073   Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1073     Возвращает false
1074   Вызывает values->AddAlreadyReserved(value)
1075   Операция — elements_already_reserved--
1077 Возвращает true
```

<a id="sym-301425"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1081 · function

```
bool google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1081–1123

```
1084 Вызывает GOOGLE_DCHECK_EQ(UInt32Size(tag), static_cast<size_t>(tag_size))
1085 Объявляет — CType value;
1086 Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1086   Возвращает false
1087 Вызывает values->Add(value)
1098 Объявляет — const void* void_pointer;
1099 Объявляет — int size;
1100 Вызывает input->GetDirectBufferPointerInline(&void_pointer, &size)
1101 Если (size > 0)
1102   Объявляет — const uint8_t* buffer = reinterpret_cast<const uint8_t*>(void_pointer);
1104   Объявляет — const int per_value_size = tag_size + static_cast<int>(sizeof(value));
1107   Объявляет — int elements_available = (std::min)(values->Capacity() - values->size(), size / per_value_size);
1109   Объявляет — int num_read = 0;
1110   Цикл с условием — while (num_read < elements_available && (buffer = io::CodedInputStream::ExpectTagFromArray(buffer, tag)) != nullptr)
1113     Записывает в buffer значение ReadPrimitiveFromArray<CType, DeclaredType>(buffer, &value)
1114     Вызывает values->AddAlreadyReserved(value)
1115     Операция — ++num_read
1117   Объявляет — const int read_bytes = num_read * per_value_size;
1118   Если (read_bytes > 0)
1119     Вызывает input->Skip(read_bytes)
1122 Возвращает true
```

<a id="sym-301426"></a>

## google::protobuf::internal::READ_REPEATED_FIXED_SIZE_PRIMITIVE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1138 · function

```
google::protobuf::internal::READ_REPEATED_FIXED_SIZE_PRIMITIVE(uint32_t,TYPE_FIXED32)
```

Границы Ctags · строки 1138–1153

```
1151 Возвращает ReadRepeatedPrimitive<CType, DeclaredType>(tag_size, tag, input, value)
```

<a id="sym-301427"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedPrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1156 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPackedPrimitive(io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1156–1168

```
1158 Объявляет — int length;
1159 Если (!input->ReadVarintSizeAsInt(&length))
1159   Возвращает false
1160 Объявляет — io::CodedInputStream::Limit limit = input->PushLimit(length);
1161 Цикл с условием — while (input->BytesUntilLimit() > 0)
1162   Объявляет — CType value;
1163   Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1163     Возвращает false
1164   Вызывает values->Add(value)
1166 Вызывает input->PopLimit(limit)
1167 Возвращает true
```

<a id="sym-301428"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1171 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive(io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1171–1228

```
1173 Объявляет — int length;
1174 Если (!input->ReadVarintSizeAsInt(&length))
1174   Возвращает false
1175 Объявляет — const int old_entries = values->size();
1176 Объявляет — const int new_entries = length / static_cast<int>(sizeof(CType));
1177 Объявляет — const int new_bytes = new_entries * static_cast<int>(sizeof(CType));
1178 Если (new_bytes != length)
1178   Возвращает false
1191 Объявляет — int64_t bytes_limit = input->BytesUntilTotalBytesLimit();
1192 Если (bytes_limit == -1)
1193   Записывает в bytes_limit значение input->BytesUntilLimit()
1194 Иначе
1196   Записывает в bytes_limit значение (std::min)(bytes_limit, static_cast<int64_t>(input->BytesUntilLimit()))
1199 Если (bytes_limit >= new_bytes)
1201   Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1202     Вызывает values->Resize(old_entries + new_entries, 0)
1204     Объявляет — void* dest = reinterpret_cast<void*>(values->mutable_data() + old_entries);
1205     Если (!input->ReadRaw(dest, new_bytes))
1206       Вызывает values->Truncate(old_entries)
1207       Возвращает false
1209     Ветка препроцессора — #else
1210       Вызывает values->Reserve(old_entries + new_entries)
1211       Объявляет — CType value;
1212       Цикл — for (int i = 0; i < new_entries; ++i)
1213         Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1213           Возвращает false
1214         Вызывает values->AddAlreadyReserved(value)
1217 Иначе
1221   Объявляет — CType value;
1222   Цикл — for (int i = 0; i < new_entries; ++i)
1223     Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1223       Возвращает false
1224     Вызывает values->Add(value)
1227 Возвращает true
```

<a id="sym-301429"></a>

## google::protobuf::internal::READ_REPEATED_PACKED_FIXED_SIZE_PRIMITIVE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1242 · function

```
google::protobuf::internal::READ_REPEATED_PACKED_FIXED_SIZE_PRIMITIVE(uint32_t,TYPE_FIXED32)
```

Границы Ctags · строки 1242–1255

```
1254 Возвращает ReadPackedPrimitive<CType, DeclaredType>(input, values)
```

<a id="sym-301430"></a>

## google::protobuf::internal::WireFormatLite::ReadGroup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1259 · function

```
bool google::protobuf::internal::WireFormatLite::ReadGroup(int field_number,io::CodedInputStream * input,MessageType * value)
```

AST · строки 1259–1270

```
1262 Если (!input->IncrementRecursionDepth())
1262   Возвращает false
1263 Если (!value->MergePartialFromCodedStream(input))
1263   Возвращает false
1264 Вызывает input->UnsafeDecrementRecursionDepth()
1266 Если (!input->LastTagWas(MakeTag(field_number, WIRETYPE_END_GROUP)))
1267   Возвращает false
1269 Возвращает true
```

<a id="sym-301431"></a>

## google::protobuf::internal::WireFormatLite::ReadMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1272 · function

```
bool google::protobuf::internal::WireFormatLite::ReadMessage(io::CodedInputStream * input,MessageType * value)
```

AST · строки 1272–1282

```
1274 Объявляет — int length;
1275 Если (!input->ReadVarintSizeAsInt(&length))
1275   Возвращает false
1276 Объявляет — std::pair<io::CodedInputStream::Limit, int> p = input->IncrementRecursionDepthAndPushLimit(length);
1278 Если (p.second < 0 || !value->MergePartialFromCodedStream(input))
1278   Возвращает false
1281 Возвращает input->DecrementRecursionDepthAndPopLimit(p.first)
```

<a id="sym-301432"></a>

## google::protobuf::internal::WireFormatLite::WriteTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1286 · function

```
void google::protobuf::internal::WireFormatLite::WriteTag(int field_number,WireType type,io::CodedOutputStream * output)
```

AST · строки 1286–1289

```
1288 Вызывает output->WriteTag(MakeTag(field_number, type))
```

<a id="sym-301433"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1291 · function

```
void google::protobuf::internal::WireFormatLite::WriteInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32SignExtended с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1294

```
1293 Вызывает output->WriteVarint32SignExtended(value)
```

<a id="sym-301434"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1295 · function

```
void google::protobuf::internal::WireFormatLite::WriteInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

AST · строки 1295–1298

```
1297 Вызывает output->WriteVarint64(static_cast<uint64_t>(value))
```

<a id="sym-301435"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1299 · function

```
void google::protobuf::internal::WireFormatLite::WriteUInt32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1299–1302

```
1301 Вызывает output->WriteVarint32(value)
```

<a id="sym-301436"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1303 · function

```
void google::protobuf::internal::WireFormatLite::WriteUInt64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint64 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1303–1306

```
1305 Вызывает output->WriteVarint64(value)
```

<a id="sym-301437"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1307 · function

```
void google::protobuf::internal::WireFormatLite::WriteSInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

AST · строки 1307–1310

```
1309 Вызывает output->WriteVarint32(ZigZagEncode32(value))
```

<a id="sym-301438"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1311 · function

```
void google::protobuf::internal::WireFormatLite::WriteSInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

AST · строки 1311–1314

```
1313 Вызывает output->WriteVarint64(ZigZagEncode64(value))
```

<a id="sym-301439"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1315 · function

```
void google::protobuf::internal::WireFormatLite::WriteFixed32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteLittleEndian32 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1315–1318

```
1317 Вызывает output->WriteLittleEndian32(value)
```

<a id="sym-301440"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1319 · function

```
void google::protobuf::internal::WireFormatLite::WriteFixed64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteLittleEndian64 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1319–1322

```
1321 Вызывает output->WriteLittleEndian64(value)
```

<a id="sym-301441"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1323 · function

```
void google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag(int32_t value,io::CodedOutputStream * output)
```

AST · строки 1323–1326

```
1325 Вызывает output->WriteLittleEndian32(static_cast<uint32_t>(value))
```

<a id="sym-301442"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1327 · function

```
void google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag(int64_t value,io::CodedOutputStream * output)
```

AST · строки 1327–1330

```
1329 Вызывает output->WriteLittleEndian64(static_cast<uint64_t>(value))
```

<a id="sym-301443"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1331 · function

```
void google::protobuf::internal::WireFormatLite::WriteFloatNoTag(float value,io::CodedOutputStream * output)
```

AST · строки 1331–1334

```
1333 Вызывает output->WriteLittleEndian32(EncodeFloat(value))
```

<a id="sym-301444"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1335 · function

```
void google::protobuf::internal::WireFormatLite::WriteDoubleNoTag(double value,io::CodedOutputStream * output)
```

AST · строки 1335–1338

```
1337 Вызывает output->WriteLittleEndian64(EncodeDouble(value))
```

<a id="sym-301445"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1339 · function

```
void google::protobuf::internal::WireFormatLite::WriteBoolNoTag(bool value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32 с аргументами value ? 1 : 0. Сам вызов записан как отдельная инструкция.

AST · строки 1339–1342

```
1341 Вызывает output->WriteVarint32(value ? 1 : 0)
```

<a id="sym-301446"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1343 · function

```
void google::protobuf::internal::WireFormatLite::WriteEnumNoTag(int value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32SignExtended с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1343–1346

```
1345 Вызывает output->WriteVarint32SignExtended(value)
```

<a id="sym-301447"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1351 · function

```
void google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual(int field_number,const MessageType_WorkAroundCppLookupDefect & value,io::CodedOutputStream * output)
```

AST · строки 1351–1357

```
1354 Вызывает WriteTag(field_number, WIRETYPE_START_GROUP, output)
1355 Вызывает value.MessageType_WorkAroundCppLookupDefect::SerializeWithCachedSizes(output)
1356 Вызывает WriteTag(field_number, WIRETYPE_END_GROUP, output)
```

<a id="sym-301448"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1359 · function

```
void google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual(int field_number,const MessageType_WorkAroundCppLookupDefect & value,io::CodedOutputStream * output)
```

AST · строки 1359–1366

```
1362 Вызывает WriteTag(field_number, WIRETYPE_LENGTH_DELIMITED, output)
1363 Вызывает output->WriteVarint32( value.MessageType_WorkAroundCppLookupDefect::GetCachedSize())
1365 Вызывает value.MessageType_WorkAroundCppLookupDefect::SerializeWithCachedSizes(output)
```

<a id="sym-301449"></a>

## google::protobuf::internal::WireFormatLite::WriteTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1370 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteTagToArray(int field_number,WireType type,uint8_t * target)
```

AST · строки 1370–1374

```
1372 Возвращает io::CodedOutputStream::WriteTagToArray(MakeTag(field_number, type), target)
```

<a id="sym-301450"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1376 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(int32_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32SignExtendedToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1376–1379

```
1378 Возвращает io::CodedOutputStream::WriteVarint32SignExtendedToArray(value, target)
```

<a id="sym-301451"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1380 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(int64_t value,uint8_t * target)
```

AST · строки 1380–1384

```
1382 Возвращает io::CodedOutputStream::WriteVarint64ToArray( static_cast<uint64_t>(value), target)
```

<a id="sym-301452"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1385 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(uint32_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1385–1388

```
1387 Возвращает io::CodedOutputStream::WriteVarint32ToArray(value, target)
```

<a id="sym-301453"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1389 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(uint64_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint64ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1389–1392

```
1391 Возвращает io::CodedOutputStream::WriteVarint64ToArray(value, target)
```

<a id="sym-301454"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1393 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(int32_t value,uint8_t * target)
```

AST · строки 1393–1397

```
1395 Возвращает io::CodedOutputStream::WriteVarint32ToArray(ZigZagEncode32(value), target)
```

<a id="sym-301455"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1398 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(int64_t value,uint8_t * target)
```

AST · строки 1398–1402

```
1400 Возвращает io::CodedOutputStream::WriteVarint64ToArray(ZigZagEncode64(value), target)
```

<a id="sym-301456"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1403 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(uint32_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteLittleEndian32ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1406

```
1405 Возвращает io::CodedOutputStream::WriteLittleEndian32ToArray(value, target)
```

<a id="sym-301457"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1407 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(uint64_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteLittleEndian64ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1407–1410

```
1409 Возвращает io::CodedOutputStream::WriteLittleEndian64ToArray(value, target)
```

<a id="sym-301458"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1411 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(int32_t value,uint8_t * target)
```

AST · строки 1411–1415

```
1413 Возвращает io::CodedOutputStream::WriteLittleEndian32ToArray( static_cast<uint32_t>(value), target)
```

<a id="sym-301459"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1416 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(int64_t value,uint8_t * target)
```

AST · строки 1416–1420

```
1418 Возвращает io::CodedOutputStream::WriteLittleEndian64ToArray( static_cast<uint64_t>(value), target)
```

<a id="sym-301460"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1421 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(float value,uint8_t * target)
```

AST · строки 1421–1425

```
1423 Возвращает io::CodedOutputStream::WriteLittleEndian32ToArray(EncodeFloat(value), target)
```

<a id="sym-301461"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1426 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(double value,uint8_t * target)
```

AST · строки 1426–1430

```
1428 Возвращает io::CodedOutputStream::WriteLittleEndian64ToArray(EncodeDouble(value), target)
```

<a id="sym-301462"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1431 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(bool value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32ToArray с аргументами value ? 1 : 0, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1431–1434

```
1433 Возвращает io::CodedOutputStream::WriteVarint32ToArray(value ? 1 : 0, target)
```

<a id="sym-301463"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1435 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(int value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32SignExtendedToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1435–1438

```
1437 Возвращает io::CodedOutputStream::WriteVarint32SignExtendedToArray(value, target)
```

<a id="sym-301464"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1441 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

AST · строки 1441–1454

```
1444 Объявляет — const int n = value.size();
1445 Вызывает GOOGLE_DCHECK_GT(n, 0)
1447 Объявляет — const T* ii = value.data();
1448 Объявляет — int i = 0;
1449 Тело цикла — do
1450   Записывает в target значение Writer(ii[i], target)
1449 Условие продолжения — (++i < n)
1453 Возвращает target
```

<a id="sym-301465"></a>

## google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1457 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

AST · строки 1457–1473

```
1460 Ветка препроцессора — #if defined(PROTOBUF_LITTLE_ENDIAN)
1461   Операция — (void)Writer
1463   Объявляет — const int n = value.size();
1464   Вызывает GOOGLE_DCHECK_GT(n, 0)
1466   Объявляет — const T* ii = value.data();
1467   Объявляет — const int bytes = n * static_cast<int>(sizeof(ii[0]));
1468   Вызывает memcpy(target, ii, static_cast<size_t>(bytes))
1469   Возвращает target + bytes
1470   Ветка препроцессора — #else
1471     Возвращает WritePrimitiveNoTagToArray(value, Writer, target)
```

<a id="sym-301466"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1475 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteInt32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1475–1478

```
1477 Возвращает WritePrimitiveNoTagToArray(value, WriteInt32NoTagToArray, target)
```

<a id="sym-301467"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1479 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteInt64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1479–1482

```
1481 Возвращает WritePrimitiveNoTagToArray(value, WriteInt64NoTagToArray, target)
```

<a id="sym-301468"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1483 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteUInt32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1486

```
1485 Возвращает WritePrimitiveNoTagToArray(value, WriteUInt32NoTagToArray, target)
```

<a id="sym-301469"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1487 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteUInt64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1487–1490

```
1489 Возвращает WritePrimitiveNoTagToArray(value, WriteUInt64NoTagToArray, target)
```

<a id="sym-301470"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1491 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteSInt32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1491–1494

```
1493 Возвращает WritePrimitiveNoTagToArray(value, WriteSInt32NoTagToArray, target)
```

<a id="sym-301471"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1495 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteSInt64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1495–1498

```
1497 Возвращает WritePrimitiveNoTagToArray(value, WriteSInt64NoTagToArray, target)
```

<a id="sym-301472"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1499 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteFixed32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1499–1502

```
1501 Возвращает WriteFixedNoTagToArray(value, WriteFixed32NoTagToArray, target)
```

<a id="sym-301473"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1503 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteFixed64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1503–1506

```
1505 Возвращает WriteFixedNoTagToArray(value, WriteFixed64NoTagToArray, target)
```

<a id="sym-301474"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1507 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteSFixed32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1507–1510

```
1509 Возвращает WriteFixedNoTagToArray(value, WriteSFixed32NoTagToArray, target)
```

<a id="sym-301475"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1511 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteSFixed64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1511–1514

```
1513 Возвращает WriteFixedNoTagToArray(value, WriteSFixed64NoTagToArray, target)
```

<a id="sym-301476"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1515 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(const RepeatedField<float> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteFloatNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1515–1518

```
1517 Возвращает WriteFixedNoTagToArray(value, WriteFloatNoTagToArray, target)
```

<a id="sym-301477"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1519 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(const RepeatedField<double> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteDoubleNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1519–1522

```
1521 Возвращает WriteFixedNoTagToArray(value, WriteDoubleNoTagToArray, target)
```

<a id="sym-301478"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1523 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(const RepeatedField<bool> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteBoolNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1523–1526

```
1525 Возвращает WritePrimitiveNoTagToArray(value, WriteBoolNoTagToArray, target)
```

<a id="sym-301479"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1527 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(const RepeatedField<int> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteEnumNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1527–1530

```
1529 Возвращает WritePrimitiveNoTagToArray(value, WriteEnumNoTagToArray, target)
```

<a id="sym-301480"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1532 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

AST · строки 1532–1537

```
1535 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1536 Возвращает WriteInt32NoTagToArray(value, target)
```

<a id="sym-301481"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1538 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

AST · строки 1538–1543

```
1541 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1542 Возвращает WriteInt64NoTagToArray(value, target)
```

<a id="sym-301482"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1544 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,uint32_t value,uint8_t * target)
```

AST · строки 1544–1549

```
1547 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1548 Возвращает WriteUInt32NoTagToArray(value, target)
```

<a id="sym-301483"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1550 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,uint64_t value,uint8_t * target)
```

AST · строки 1550–1555

```
1553 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1554 Возвращает WriteUInt64NoTagToArray(value, target)
```

<a id="sym-301484"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1556 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

AST · строки 1556–1561

```
1559 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1560 Возвращает WriteSInt32NoTagToArray(value, target)
```

<a id="sym-301485"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1562 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

AST · строки 1562–1567

```
1565 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1566 Возвращает WriteSInt64NoTagToArray(value, target)
```

<a id="sym-301486"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1568 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,uint32_t value,uint8_t * target)
```

AST · строки 1568–1573

```
1571 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED32, target)
1572 Возвращает WriteFixed32NoTagToArray(value, target)
```

<a id="sym-301487"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1574 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,uint64_t value,uint8_t * target)
```

AST · строки 1574–1579

```
1577 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED64, target)
1578 Возвращает WriteFixed64NoTagToArray(value, target)
```

<a id="sym-301488"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1580 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,int32_t value,uint8_t * target)
```

AST · строки 1580–1585

```
1583 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED32, target)
1584 Возвращает WriteSFixed32NoTagToArray(value, target)
```

<a id="sym-301489"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1586 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,int64_t value,uint8_t * target)
```

AST · строки 1586–1591

```
1589 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED64, target)
1590 Возвращает WriteSFixed64NoTagToArray(value, target)
```

<a id="sym-301490"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1592 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,float value,uint8_t * target)
```

AST · строки 1592–1596

```
1594 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED32, target)
1595 Возвращает WriteFloatNoTagToArray(value, target)
```

<a id="sym-301491"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1597 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,double value,uint8_t * target)
```

AST · строки 1597–1602

```
1600 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED64, target)
1601 Возвращает WriteDoubleNoTagToArray(value, target)
```

<a id="sym-301492"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1603 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,bool value,uint8_t * target)
```

AST · строки 1603–1607

```
1605 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1606 Возвращает WriteBoolNoTagToArray(value, target)
```

<a id="sym-301493"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1608 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,int value,uint8_t * target)
```

AST · строки 1608–1612

```
1610 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1611 Возвращает WriteEnumNoTagToArray(value, target)
```

<a id="sym-301494"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1615 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveToArray(int field_number,const RepeatedField<T> & value,uint8_t * (* Writer)(int,T,uint8_t *),uint8_t * target)
```

AST · строки 1615–1630

```
1618 Объявляет — const int n = value.size();
1619 Если (n == 0)
1620   Возвращает target
1623 Объявляет — const T* ii = value.data();
1624 Объявляет — int i = 0;
1625 Тело цикла — do
1626   Записывает в target значение Writer(field_number, ii[i], target)
1625 Условие продолжения — (++i < n)
1629 Возвращает target
```

<a id="sym-301495"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1632 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteInt32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1632–1635

```
1634 Возвращает WritePrimitiveToArray(field_number, value, WriteInt32ToArray, target)
```

<a id="sym-301496"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1636 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteInt64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1636–1639

```
1638 Возвращает WritePrimitiveToArray(field_number, value, WriteInt64ToArray, target)
```

<a id="sym-301497"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1640 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteUInt32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1640–1643

```
1642 Возвращает WritePrimitiveToArray(field_number, value, WriteUInt32ToArray, target)
```

<a id="sym-301498"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1644 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteUInt64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1644–1647

```
1646 Возвращает WritePrimitiveToArray(field_number, value, WriteUInt64ToArray, target)
```

<a id="sym-301499"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1648 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSInt32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1648–1651

```
1650 Возвращает WritePrimitiveToArray(field_number, value, WriteSInt32ToArray, target)
```

<a id="sym-301500"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1652 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSInt64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1655

```
1654 Возвращает WritePrimitiveToArray(field_number, value, WriteSInt64ToArray, target)
```

<a id="sym-301501"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1656 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteFixed32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1656–1660

```
1658 Возвращает WritePrimitiveToArray(field_number, value, WriteFixed32ToArray, target)
```

<a id="sym-301502"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1661 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteFixed64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1661–1665

```
1663 Возвращает WritePrimitiveToArray(field_number, value, WriteFixed64ToArray, target)
```

<a id="sym-301503"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1666 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSFixed32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1666–1670

```
1668 Возвращает WritePrimitiveToArray(field_number, value, WriteSFixed32ToArray, target)
```

<a id="sym-301504"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1671 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSFixed64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1671–1675

```
1673 Возвращает WritePrimitiveToArray(field_number, value, WriteSFixed64ToArray, target)
```

<a id="sym-301505"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1676 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,const RepeatedField<float> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteFloatToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1676–1679

```
1678 Возвращает WritePrimitiveToArray(field_number, value, WriteFloatToArray, target)
```

<a id="sym-301506"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1680 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,const RepeatedField<double> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteDoubleToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1683

```
1682 Возвращает WritePrimitiveToArray(field_number, value, WriteDoubleToArray, target)
```

<a id="sym-301507"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1684 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,const RepeatedField<bool> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteBoolToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1687

```
1686 Возвращает WritePrimitiveToArray(field_number, value, WriteBoolToArray, target)
```

<a id="sym-301508"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1688 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,const RepeatedField<int> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteEnumToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1688–1691

```
1690 Возвращает WritePrimitiveToArray(field_number, value, WriteEnumToArray, target)
```

<a id="sym-301509"></a>

## google::protobuf::internal::WireFormatLite::WriteStringToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1692 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteStringToArray(int field_number,const std::string & value,uint8_t * target)
```

AST · строки 1692–1701

```
1699 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_LENGTH_DELIMITED, target)
1700 Возвращает io::CodedOutputStream::WriteStringWithSizeToArray(value, target)
```

<a id="sym-301510"></a>

## google::protobuf::internal::WireFormatLite::WriteBytesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1702 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBytesToArray(int field_number,const std::string & value,uint8_t * target)
```

AST · строки 1702–1707

```
1705 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_LENGTH_DELIMITED, target)
1706 Возвращает io::CodedOutputStream::WriteStringWithSizeToArray(value, target)
```

<a id="sym-301511"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1713 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray(int field_number,const MessageType_WorkAroundCppLookupDefect & value,uint8_t * target)
```

AST · строки 1713–1720

```
1716 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_START_GROUP, target)
1717 Записывает в target значение value.MessageType_WorkAroundCppLookupDefect:: SerializeWithCachedSizesToArray(target)
1719 Возвращает WriteTagToArray(field_number, WIRETYPE_END_GROUP, target)
```

<a id="sym-301512"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1722 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray(int field_number,const MessageType_WorkAroundCppLookupDefect & value,uint8_t * target)
```

AST · строки 1722–1733

```
1725 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_LENGTH_DELIMITED, target)
1726 Записывает в target значение io::CodedOutputStream::WriteVarint32ToArray( static_cast<uint32_t>( value.MessageType_WorkAroundCppLookupDefect::GetCachedSize()), target)
1730 Возвращает value .MessageType_WorkAroundCppLookupDefect::SerializeWithCachedSizesToArray( target)
```

<a id="sym-301513"></a>

## google::protobuf::internal::WireFormatLite::Int32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1737 · function

```
size_t google::protobuf::internal::WireFormatLite::Int32Size(int32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtended с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1737–1739

```
1738 Возвращает io::CodedOutputStream::VarintSize32SignExtended(value)
```

<a id="sym-301514"></a>

## google::protobuf::internal::WireFormatLite::Int64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1740 · function

```
size_t google::protobuf::internal::WireFormatLite::Int64Size(int64_t value)
```

AST · строки 1740–1742

```
1741 Возвращает io::CodedOutputStream::VarintSize64(static_cast<uint64_t>(value))
```

<a id="sym-301515"></a>

## google::protobuf::internal::WireFormatLite::UInt32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1743 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt32Size(uint32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1743–1745

```
1744 Возвращает io::CodedOutputStream::VarintSize32(value)
```

<a id="sym-301516"></a>

## google::protobuf::internal::WireFormatLite::UInt64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1746 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt64Size(uint64_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize64 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1748

```
1747 Возвращает io::CodedOutputStream::VarintSize64(value)
```

<a id="sym-301517"></a>

## google::protobuf::internal::WireFormatLite::SInt32Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1749 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt32Size(int32_t value)
```

AST · строки 1749–1751

```
1750 Возвращает io::CodedOutputStream::VarintSize32(ZigZagEncode32(value))
```

<a id="sym-301518"></a>

## google::protobuf::internal::WireFormatLite::SInt64Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1752 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt64Size(int64_t value)
```

AST · строки 1752–1754

```
1753 Возвращает io::CodedOutputStream::VarintSize64(ZigZagEncode64(value))
```

<a id="sym-301519"></a>

## google::protobuf::internal::WireFormatLite::EnumSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1755 · function

```
size_t google::protobuf::internal::WireFormatLite::EnumSize(int value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtended с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1755–1757

```
1756 Возвращает io::CodedOutputStream::VarintSize32SignExtended(value)
```

<a id="sym-301520"></a>

## google::protobuf::internal::WireFormatLite::Int32SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1758 · function

```
size_t google::protobuf::internal::WireFormatLite::Int32SizePlusOne(int32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtendedPlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1758–1760

```
1759 Возвращает io::CodedOutputStream::VarintSize32SignExtendedPlusOne(value)
```

<a id="sym-301521"></a>

## google::protobuf::internal::WireFormatLite::Int64SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1761 · function

```
size_t google::protobuf::internal::WireFormatLite::Int64SizePlusOne(int64_t value)
```

AST · строки 1761–1764

```
1762 Возвращает io::CodedOutputStream::VarintSize64PlusOne( static_cast<uint64_t>(value))
```

<a id="sym-301522"></a>

## google::protobuf::internal::WireFormatLite::UInt32SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1765 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt32SizePlusOne(uint32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32PlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1765–1767

```
1766 Возвращает io::CodedOutputStream::VarintSize32PlusOne(value)
```

<a id="sym-301523"></a>

## google::protobuf::internal::WireFormatLite::UInt64SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1768 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt64SizePlusOne(uint64_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize64PlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1768–1770

```
1769 Возвращает io::CodedOutputStream::VarintSize64PlusOne(value)
```

<a id="sym-301524"></a>

## google::protobuf::internal::WireFormatLite::SInt32SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1771 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt32SizePlusOne(int32_t value)
```

AST · строки 1771–1773

```
1772 Возвращает io::CodedOutputStream::VarintSize32PlusOne(ZigZagEncode32(value))
```

<a id="sym-301525"></a>

## google::protobuf::internal::WireFormatLite::SInt64SizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1774 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt64SizePlusOne(int64_t value)
```

AST · строки 1774–1776

```
1775 Возвращает io::CodedOutputStream::VarintSize64PlusOne(ZigZagEncode64(value))
```

<a id="sym-301526"></a>

## google::protobuf::internal::WireFormatLite::EnumSizePlusOne

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1777 · function

```
size_t google::protobuf::internal::WireFormatLite::EnumSizePlusOne(int value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtendedPlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1777–1779

```
1778 Возвращает io::CodedOutputStream::VarintSize32SignExtendedPlusOne(value)
```

<a id="sym-301527"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1781 · function

```
size_t google::protobuf::internal::WireFormatLite::StringSize(const std::string & value)
```

AST · строки 1781–1783

```
1782 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-301528"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1784 · function

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(const std::string & value)
```

AST · строки 1784–1786

```
1785 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-301529"></a>

## google::protobuf::internal::WireFormatLite::GroupSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1790 · function

```
size_t google::protobuf::internal::WireFormatLite::GroupSize(const MessageType & value)
```

Возвращает результат value.ByteSizeLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1790–1792

```
1791 Возвращает value.ByteSizeLong()
```

<a id="sym-301530"></a>

## google::protobuf::internal::WireFormatLite::MessageSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1794 · function

```
size_t google::protobuf::internal::WireFormatLite::MessageSize(const MessageType & value)
```

AST · строки 1794–1796

```
1795 Возвращает LengthDelimitedSize(value.ByteSizeLong())
```

<a id="sym-301531"></a>

## google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1801 · function

```
size_t google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual(const MessageType_WorkAroundCppLookupDefect & value)
```

Возвращает результат value.MessageType_WorkAroundCppLookupDefect::ByteSizeLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1801–1804

```
1803 Возвращает value.MessageType_WorkAroundCppLookupDefect::ByteSizeLong()
```

<a id="sym-301532"></a>

## google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1806 · function

```
size_t google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual(const MessageType_WorkAroundCppLookupDefect & value)
```

AST · строки 1806–1810

```
1808 Возвращает LengthDelimitedSize( value.MessageType_WorkAroundCppLookupDefect::ByteSizeLong())
```

<a id="sym-301533"></a>

## google::protobuf::internal::WireFormatLite::LengthDelimitedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1812 · function

```
size_t google::protobuf::internal::WireFormatLite::LengthDelimitedSize(size_t length)
```

AST · строки 1812–1819

```
1817 Возвращает length + io::CodedOutputStream::VarintSize32(static_cast<uint32_t>(length))
```

<a id="sym-301534"></a>

## google::protobuf::internal::ParseMessageSetItemImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wire_format_lite.h, строка 1822 · function

```
bool google::protobuf::internal::ParseMessageSetItemImpl(io::CodedInputStream * input,MS ms)
```

AST · строки 1822–1899

```
1827 Объявляет — uint32_t last_type_id = 0;
1831 Объявляет — std::string message_data;
1833 Операция — enum class State { kNoTag, kHasType, kHasPayload, kDone }
1834 Объявляет — State state = State::kNoTag;
1836 Цикл с условием — while (true)
1837   Объявляет — const uint32_t tag = input->ReadTagNoLastTag();
1838   Если (tag == 0)
1838     Возвращает false
1840   Выбор ветви — switch (tag)
1841     Ветка WireFormatLite::kMessageSetTypeIdTag
1842       Объявляет — uint32_t type_id;
1843       Если (!input->ReadVarint32(&type_id))
1843         Возвращает false
1844       Если (state == State::kNoTag)
1845         Записывает в last_type_id значение type_id
1846         Записывает в state значение State::kHasType
1847       Иначе
1847         Если (state == State::kHasPayload)
1850           Объявляет — io::CodedInputStream sub_input( reinterpret_cast<const uint8_t*>(message_data.data()), static_cast<int>(message_data.size()));
1853           Вызывает sub_input.SetRecursionLimit(input->RecursionBudget())
1854           Если (!ms.ParseField(type_id, &sub_input))
1855             Возвращает false
1857           Вызывает message_data.clear()
1858           Записывает в state значение State::kDone
1861       Выходит из ближайшего цикла или switch — break;
1864     Ветка WireFormatLite::kMessageSetMessageTag
1865       Если (state == State::kHasType)
1867         Если (!ms.ParseField(last_type_id, input))
1868           Возвращает false
1870         Записывает в state значение State::kDone
1871       Иначе
1871         Если (state == State::kNoTag)
1873           Объявляет — uint32_t length;
1874           Если (!input->ReadVarint32(&length))
1874             Возвращает false
1875           Если (static_cast<int32_t>(length) < 0)
1875             Возвращает false
1876           Объявляет — uint32_t size = static_cast<uint32_t>( length + io::CodedOutputStream::VarintSize32(length));
1878           Вызывает message_data.resize(size)
1879           Объявляет — auto ptr = reinterpret_cast<uint8_t*>(&message_data[0]);
1880           Записывает в ptr значение io::CodedOutputStream::WriteVarint32ToArray(length, ptr)
1881           Если (!input->ReadRaw(ptr, length))
1881             Возвращает false
1882           Записывает в state значение State::kHasPayload
1883         Иначе
1884           Если (!ms.SkipField(tag, input))
1884             Возвращает false
1887       Выходит из ближайшего цикла или switch — break;
1890     Ветка WireFormatLite::kMessageSetItemEndTag
1891       Возвращает true
1894     Ветка default
1895       Если (!ms.SkipField(tag, input))
1895         Возвращает false
```

<a id="sym-301535"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 77 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::BoolValue * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301536"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 78 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::BytesValue * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301537"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 79 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::DoubleValue * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301538"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 80 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::FloatValue * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301539"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 81 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Int32Value * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301540"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 82 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Int64Value * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301541"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 83 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::StringValue * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301542"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 84 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::UInt32Value * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301543"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 85 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::UInt64Value * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-301544"></a>

## DoubleValue::DoubleValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 94 · function

```
DoubleValue::DoubleValue()
```

AST · строки 94–94

```
94 Инициализирует — : DoubleValue(nullptr)
94 Пустое тело функции.
```

<a id="sym-301545"></a>

## DoubleValue::DoubleValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 96 · prototype

```
PROTOBUF_CONSTEXPR DoubleValue::DoubleValue(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301546"></a>

## DoubleValue::DoubleValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 98 · prototype

```
DoubleValue::DoubleValue(const DoubleValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301547"></a>

## DoubleValue::DoubleValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 99 · function

```
DoubleValue::DoubleValue(DoubleValue && from)
```

AST · строки 99–102

```
100 Инициализирует — : DoubleValue()
101 Записывает в *this значение ::std::move(from)
```

<a id="sym-301548"></a>

## DoubleValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 104 · function

```
DoubleValue & DoubleValue::operator =(const DoubleValue & from)
```

Границы Ctags · строки 104–107

```
105 Вызывает CopyFrom(from)
106 Возвращает *this
```

<a id="sym-301549"></a>

## DoubleValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 108 · function

```
DoubleValue & DoubleValue::operator =(DoubleValue && from)
```

Границы Ctags с фрагментами · строки 108–120

```
109 Если (this == &from)
109   Возвращает *this
110 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
115   Вызывает InternalSwap(&from)
116 Иначе
117   Вызывает CopyFrom(from)
119 Возвращает *this
```

<a id="sym-301550"></a>

## DoubleValue::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 122 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * DoubleValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает GetDescriptor()
```

<a id="sym-301551"></a>

## DoubleValue::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 125 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * DoubleValue::GetDescriptor()
```

AST · строки 125–127

```
126 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301552"></a>

## DoubleValue::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 128 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * DoubleValue::GetReflection()
```

AST · строки 128–130

```
129 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301553"></a>

## DoubleValue::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 131 · function

```
const DoubleValue & DoubleValue::default_instance()
```

Границы Ctags · строки 131–133

```
132 Возвращает *internal_default_instance()
```

<a id="sym-301554"></a>

## DoubleValue::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 134 · function

```
const DoubleValue * DoubleValue::internal_default_instance()
```

AST · строки 134–137

```
135 Возвращает reinterpret_cast<const DoubleValue*>( &_DoubleValue_default_instance_)
```

<a id="sym-301555"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 141 · function

```
void swap(DoubleValue & a,DoubleValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 141–143

```
142 Вызывает a.Swap(&b)
```

<a id="sym-301556"></a>

## DoubleValue::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 144 · function

```
void DoubleValue::Swap(DoubleValue * other)
```

Текст тела в диапазоне Ctags · строки 144–156

```
145 Условие в исходнике — if (other == this) return;
146 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
147 Условие в исходнике — if (GetOwningArena() != nullptr &&
148 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
149 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
150 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
151 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
152 Строка реализации — InternalSwap(other);
153 Строка реализации — } else {
154 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301557"></a>

## DoubleValue::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 157 · function

```
void DoubleValue::UnsafeArenaSwap(DoubleValue * other)
```

AST · строки 157–161

```
158 Если (other == this)
158   Завершает вызов без значения
159 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
160 Вызывает InternalSwap(other)
```

<a id="sym-301558"></a>

## DoubleValue::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 165 · function

```
DoubleValue * DoubleValue::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 165–167

```
166 Возвращает CreateMaybeMessage<DoubleValue>(arena)
```

<a id="sym-301559"></a>

## DoubleValue::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 169 · prototype

```
void DoubleValue::CopyFrom(const DoubleValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-0302.md#sym-301548) · [строка 117](symbols-0302.md#sym-301549)

<a id="sym-301560"></a>

## DoubleValue::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 171 · prototype

```
void DoubleValue::MergeFrom(const DoubleValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301561"></a>

## DoubleValue::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 173 · prototype

```
void DoubleValue::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301562"></a>

## DoubleValue::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 175 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void DoubleValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301563"></a>

## DoubleValue::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 176 · prototype

```
bool DoubleValue::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301564"></a>

## DoubleValue::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 178 · prototype

```
size_t DoubleValue::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301565"></a>

## DoubleValue::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 179 · prototype

```
const char * DoubleValue::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301566"></a>

## DoubleValue::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 180 · prototype

```
uint8_t * DoubleValue::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301567"></a>

## DoubleValue::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 182 · function

```
int DoubleValue::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает _cached_size_.Get()
```

<a id="sym-301568"></a>

## DoubleValue::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 185 · prototype

```
void DoubleValue::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301569"></a>

## DoubleValue::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 186 · prototype

```
void DoubleValue::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301570"></a>

## DoubleValue::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 187 · prototype

```
void DoubleValue::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301571"></a>

## DoubleValue::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 188 · prototype

```
void DoubleValue::InternalSwap(DoubleValue * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 115](symbols-0302.md#sym-301549) · [строка 160](symbols-0302.md#sym-301557)

<a id="sym-301572"></a>

## DoubleValue::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 192 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece DoubleValue::FullMessageName()
```

AST · строки 192–194

```
193 Возвращает "google.protobuf.DoubleValue"
```

<a id="sym-301573"></a>

## DoubleValue::DoubleValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 196 · prototype

```
DoubleValue::DoubleValue(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301574"></a>

## DoubleValue::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 201 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * DoubleValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301575"></a>

## DoubleValue::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 203 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata DoubleValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301576"></a>

## DoubleValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 213 · prototype

```
void DoubleValue::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301885)

Комментарий исходника

```
double value = 1;
```

<a id="sym-301577"></a>

## DoubleValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 214 · prototype

```
double DoubleValue::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301887)

<a id="sym-301578"></a>

## DoubleValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 215 · prototype

```
void DoubleValue::set_value(double value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301889)

<a id="sym-301579"></a>

## DoubleValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 217 · prototype

```
double DoubleValue::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301886)

<a id="sym-301580"></a>

## DoubleValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 218 · prototype

```
void DoubleValue::_internal_set_value(double value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301888)

<a id="sym-301581"></a>

## FloatValue::FloatValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 237 · function

```
FloatValue::FloatValue()
```

AST · строки 237–237

```
237 Инициализирует — : FloatValue(nullptr)
237 Пустое тело функции.
```

<a id="sym-301582"></a>

## FloatValue::FloatValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 239 · prototype

```
PROTOBUF_CONSTEXPR FloatValue::FloatValue(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301583"></a>

## FloatValue::FloatValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 241 · prototype

```
FloatValue::FloatValue(const FloatValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301584"></a>

## FloatValue::FloatValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 242 · function

```
FloatValue::FloatValue(FloatValue && from)
```

AST · строки 242–245

```
243 Инициализирует — : FloatValue()
244 Записывает в *this значение ::std::move(from)
```

<a id="sym-301585"></a>

## FloatValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 247 · function

```
FloatValue & FloatValue::operator =(const FloatValue & from)
```

Границы Ctags · строки 247–250

```
248 Вызывает CopyFrom(from)
249 Возвращает *this
```

<a id="sym-301586"></a>

## FloatValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 251 · function

```
FloatValue & FloatValue::operator =(FloatValue && from)
```

Границы Ctags с фрагментами · строки 251–263

```
252 Если (this == &from)
252   Возвращает *this
253 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
258   Вызывает InternalSwap(&from)
259 Иначе
260   Вызывает CopyFrom(from)
262 Возвращает *this
```

<a id="sym-301587"></a>

## FloatValue::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 265 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * FloatValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–267

```
266 Возвращает GetDescriptor()
```

<a id="sym-301588"></a>

## FloatValue::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 268 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * FloatValue::GetDescriptor()
```

AST · строки 268–270

```
269 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301589"></a>

## FloatValue::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 271 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * FloatValue::GetReflection()
```

AST · строки 271–273

```
272 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301590"></a>

## FloatValue::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 274 · function

```
const FloatValue & FloatValue::default_instance()
```

Границы Ctags · строки 274–276

```
275 Возвращает *internal_default_instance()
```

<a id="sym-301591"></a>

## FloatValue::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 277 · function

```
const FloatValue * FloatValue::internal_default_instance()
```

AST · строки 277–280

```
278 Возвращает reinterpret_cast<const FloatValue*>( &_FloatValue_default_instance_)
```

<a id="sym-301592"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 284 · function

```
void swap(FloatValue & a,FloatValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 284–286

```
285 Вызывает a.Swap(&b)
```

<a id="sym-301593"></a>

## FloatValue::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 287 · function

```
void FloatValue::Swap(FloatValue * other)
```

Текст тела в диапазоне Ctags · строки 287–299

```
288 Условие в исходнике — if (other == this) return;
289 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
290 Условие в исходнике — if (GetOwningArena() != nullptr &&
291 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
292 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
293 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
294 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
295 Строка реализации — InternalSwap(other);
296 Строка реализации — } else {
297 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301594"></a>

## FloatValue::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 300 · function

```
void FloatValue::UnsafeArenaSwap(FloatValue * other)
```

AST · строки 300–304

```
301 Если (other == this)
301   Завершает вызов без значения
302 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
303 Вызывает InternalSwap(other)
```

<a id="sym-301595"></a>

## FloatValue::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 308 · function

```
FloatValue * FloatValue::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 308–310

```
309 Возвращает CreateMaybeMessage<FloatValue>(arena)
```

<a id="sym-301596"></a>

## FloatValue::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 312 · prototype

```
void FloatValue::CopyFrom(const FloatValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 248](symbols-0302.md#sym-301585) · [строка 260](symbols-0302.md#sym-301586)

<a id="sym-301597"></a>

## FloatValue::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 314 · prototype

```
void FloatValue::MergeFrom(const FloatValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301598"></a>

## FloatValue::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 316 · prototype

```
void FloatValue::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301599"></a>

## FloatValue::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 318 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void FloatValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301600"></a>

## FloatValue::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 319 · prototype

```
bool FloatValue::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301601"></a>

## FloatValue::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 321 · prototype

```
size_t FloatValue::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301602"></a>

## FloatValue::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 322 · prototype

```
const char * FloatValue::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301603"></a>

## FloatValue::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 323 · prototype

```
uint8_t * FloatValue::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301604"></a>

## FloatValue::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 325 · function

```
int FloatValue::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает _cached_size_.Get()
```

<a id="sym-301605"></a>

## FloatValue::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 328 · prototype

```
void FloatValue::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301606"></a>

## FloatValue::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 329 · prototype

```
void FloatValue::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301607"></a>

## FloatValue::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 330 · prototype

```
void FloatValue::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301608"></a>

## FloatValue::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 331 · prototype

```
void FloatValue::InternalSwap(FloatValue * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 258](symbols-0302.md#sym-301586) · [строка 303](symbols-0302.md#sym-301594)

<a id="sym-301609"></a>

## FloatValue::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 335 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece FloatValue::FullMessageName()
```

AST · строки 335–337

```
336 Возвращает "google.protobuf.FloatValue"
```

<a id="sym-301610"></a>

## FloatValue::FloatValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 339 · prototype

```
FloatValue::FloatValue(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301611"></a>

## FloatValue::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 344 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * FloatValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301612"></a>

## FloatValue::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 346 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata FloatValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301613"></a>

## FloatValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 356 · prototype

```
void FloatValue::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301890)

Комментарий исходника

```
float value = 1;
```

<a id="sym-301614"></a>

## FloatValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 357 · prototype

```
float FloatValue::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301892)

<a id="sym-301615"></a>

## FloatValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 358 · prototype

```
void FloatValue::set_value(float value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301894)

<a id="sym-301616"></a>

## FloatValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 360 · prototype

```
float FloatValue::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301891)

<a id="sym-301617"></a>

## FloatValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 361 · prototype

```
void FloatValue::_internal_set_value(float value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301893)

<a id="sym-301618"></a>

## Int64Value::Int64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 380 · function

```
Int64Value::Int64Value()
```

AST · строки 380–380

```
380 Инициализирует — : Int64Value(nullptr)
380 Пустое тело функции.
```

<a id="sym-301619"></a>

## Int64Value::Int64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 382 · prototype

```
PROTOBUF_CONSTEXPR Int64Value::Int64Value(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301620"></a>

## Int64Value::Int64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 384 · prototype

```
Int64Value::Int64Value(const Int64Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301621"></a>

## Int64Value::Int64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 385 · function

```
Int64Value::Int64Value(Int64Value && from)
```

AST · строки 385–388

```
386 Инициализирует — : Int64Value()
387 Записывает в *this значение ::std::move(from)
```

<a id="sym-301622"></a>

## Int64Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 390 · function

```
Int64Value & Int64Value::operator =(const Int64Value & from)
```

Границы Ctags · строки 390–393

```
391 Вызывает CopyFrom(from)
392 Возвращает *this
```

<a id="sym-301623"></a>

## Int64Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 394 · function

```
Int64Value & Int64Value::operator =(Int64Value && from)
```

Границы Ctags с фрагментами · строки 394–406

```
395 Если (this == &from)
395   Возвращает *this
396 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
401   Вызывает InternalSwap(&from)
402 Иначе
403   Вызывает CopyFrom(from)
405 Возвращает *this
```

<a id="sym-301624"></a>

## Int64Value::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 408 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Int64Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–410

```
409 Возвращает GetDescriptor()
```

<a id="sym-301625"></a>

## Int64Value::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 411 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Int64Value::GetDescriptor()
```

AST · строки 411–413

```
412 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301626"></a>

## Int64Value::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 414 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Int64Value::GetReflection()
```

AST · строки 414–416

```
415 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301627"></a>

## Int64Value::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 417 · function

```
const Int64Value & Int64Value::default_instance()
```

Границы Ctags · строки 417–419

```
418 Возвращает *internal_default_instance()
```

<a id="sym-301628"></a>

## Int64Value::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 420 · function

```
const Int64Value * Int64Value::internal_default_instance()
```

AST · строки 420–423

```
421 Возвращает reinterpret_cast<const Int64Value*>( &_Int64Value_default_instance_)
```

<a id="sym-301629"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 427 · function

```
void swap(Int64Value & a,Int64Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 427–429

```
428 Вызывает a.Swap(&b)
```

<a id="sym-301630"></a>

## Int64Value::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 430 · function

```
void Int64Value::Swap(Int64Value * other)
```

Текст тела в диапазоне Ctags · строки 430–442

```
431 Условие в исходнике — if (other == this) return;
432 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
433 Условие в исходнике — if (GetOwningArena() != nullptr &&
434 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
435 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
436 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
437 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
438 Строка реализации — InternalSwap(other);
439 Строка реализации — } else {
440 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301631"></a>

## Int64Value::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 443 · function

```
void Int64Value::UnsafeArenaSwap(Int64Value * other)
```

AST · строки 443–447

```
444 Если (other == this)
444   Завершает вызов без значения
445 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
446 Вызывает InternalSwap(other)
```

<a id="sym-301632"></a>

## Int64Value::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 451 · function

```
Int64Value * Int64Value::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 451–453

```
452 Возвращает CreateMaybeMessage<Int64Value>(arena)
```

<a id="sym-301633"></a>

## Int64Value::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 455 · prototype

```
void Int64Value::CopyFrom(const Int64Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-0302.md#sym-301622) · [строка 403](symbols-0302.md#sym-301623)

<a id="sym-301634"></a>

## Int64Value::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 457 · prototype

```
void Int64Value::MergeFrom(const Int64Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301635"></a>

## Int64Value::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 459 · prototype

```
void Int64Value::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301636"></a>

## Int64Value::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 461 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Int64Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301637"></a>

## Int64Value::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 462 · prototype

```
bool Int64Value::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301638"></a>

## Int64Value::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 464 · prototype

```
size_t Int64Value::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301639"></a>

## Int64Value::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 465 · prototype

```
const char * Int64Value::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301640"></a>

## Int64Value::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 466 · prototype

```
uint8_t * Int64Value::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301641"></a>

## Int64Value::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 468 · function

```
int Int64Value::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–468

```
468 Возвращает _cached_size_.Get()
```

<a id="sym-301642"></a>

## Int64Value::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 471 · prototype

```
void Int64Value::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301643"></a>

## Int64Value::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 472 · prototype

```
void Int64Value::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301644"></a>

## Int64Value::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 473 · prototype

```
void Int64Value::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301645"></a>

## Int64Value::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 474 · prototype

```
void Int64Value::InternalSwap(Int64Value * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 401](symbols-0302.md#sym-301623) · [строка 446](symbols-0302.md#sym-301631)

<a id="sym-301646"></a>

## Int64Value::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 478 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Int64Value::FullMessageName()
```

AST · строки 478–480

```
479 Возвращает "google.protobuf.Int64Value"
```

<a id="sym-301647"></a>

## Int64Value::Int64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 482 · prototype

```
Int64Value::Int64Value(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301648"></a>

## Int64Value::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 487 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Int64Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301649"></a>

## Int64Value::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 489 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Int64Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301650"></a>

## Int64Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 499 · prototype

```
void Int64Value::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301895)

Комментарий исходника

```
int64 value = 1;
```

<a id="sym-301651"></a>

## Int64Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 500 · prototype

```
int64_t Int64Value::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301897)

<a id="sym-301652"></a>

## Int64Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 501 · prototype

```
void Int64Value::set_value(int64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301899)

<a id="sym-301653"></a>

## Int64Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 503 · prototype

```
int64_t Int64Value::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301896)

<a id="sym-301654"></a>

## Int64Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 504 · prototype

```
void Int64Value::_internal_set_value(int64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301898)

<a id="sym-301655"></a>

## UInt64Value::UInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 523 · function

```
UInt64Value::UInt64Value()
```

AST · строки 523–523

```
523 Инициализирует — : UInt64Value(nullptr)
523 Пустое тело функции.
```

<a id="sym-301656"></a>

## UInt64Value::UInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 525 · prototype

```
PROTOBUF_CONSTEXPR UInt64Value::UInt64Value(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301657"></a>

## UInt64Value::UInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 527 · prototype

```
UInt64Value::UInt64Value(const UInt64Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301658"></a>

## UInt64Value::UInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 528 · function

```
UInt64Value::UInt64Value(UInt64Value && from)
```

AST · строки 528–531

```
529 Инициализирует — : UInt64Value()
530 Записывает в *this значение ::std::move(from)
```

<a id="sym-301659"></a>

## UInt64Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 533 · function

```
UInt64Value & UInt64Value::operator =(const UInt64Value & from)
```

Границы Ctags · строки 533–536

```
534 Вызывает CopyFrom(from)
535 Возвращает *this
```

<a id="sym-301660"></a>

## UInt64Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 537 · function

```
UInt64Value & UInt64Value::operator =(UInt64Value && from)
```

Границы Ctags с фрагментами · строки 537–549

```
538 Если (this == &from)
538   Возвращает *this
539 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
544   Вызывает InternalSwap(&from)
545 Иначе
546   Вызывает CopyFrom(from)
548 Возвращает *this
```

<a id="sym-301661"></a>

## UInt64Value::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 551 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * UInt64Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–553

```
552 Возвращает GetDescriptor()
```

<a id="sym-301662"></a>

## UInt64Value::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 554 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * UInt64Value::GetDescriptor()
```

AST · строки 554–556

```
555 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301663"></a>

## UInt64Value::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 557 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * UInt64Value::GetReflection()
```

AST · строки 557–559

```
558 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301664"></a>

## UInt64Value::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 560 · function

```
const UInt64Value & UInt64Value::default_instance()
```

Границы Ctags · строки 560–562

```
561 Возвращает *internal_default_instance()
```

<a id="sym-301665"></a>

## UInt64Value::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 563 · function

```
const UInt64Value * UInt64Value::internal_default_instance()
```

AST · строки 563–566

```
564 Возвращает reinterpret_cast<const UInt64Value*>( &_UInt64Value_default_instance_)
```

<a id="sym-301666"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 570 · function

```
void swap(UInt64Value & a,UInt64Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 570–572

```
571 Вызывает a.Swap(&b)
```

<a id="sym-301667"></a>

## UInt64Value::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 573 · function

```
void UInt64Value::Swap(UInt64Value * other)
```

Текст тела в диапазоне Ctags · строки 573–585

```
574 Условие в исходнике — if (other == this) return;
575 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
576 Условие в исходнике — if (GetOwningArena() != nullptr &&
577 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
578 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
579 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
580 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
581 Строка реализации — InternalSwap(other);
582 Строка реализации — } else {
583 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301668"></a>

## UInt64Value::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 586 · function

```
void UInt64Value::UnsafeArenaSwap(UInt64Value * other)
```

AST · строки 586–590

```
587 Если (other == this)
587   Завершает вызов без значения
588 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
589 Вызывает InternalSwap(other)
```

<a id="sym-301669"></a>

## UInt64Value::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 594 · function

```
UInt64Value * UInt64Value::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 594–596

```
595 Возвращает CreateMaybeMessage<UInt64Value>(arena)
```

<a id="sym-301670"></a>

## UInt64Value::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 598 · prototype

```
void UInt64Value::CopyFrom(const UInt64Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 534](symbols-0302.md#sym-301659) · [строка 546](symbols-0302.md#sym-301660)

<a id="sym-301671"></a>

## UInt64Value::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 600 · prototype

```
void UInt64Value::MergeFrom(const UInt64Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301672"></a>

## UInt64Value::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 602 · prototype

```
void UInt64Value::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301673"></a>

## UInt64Value::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 604 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void UInt64Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301674"></a>

## UInt64Value::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 605 · prototype

```
bool UInt64Value::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301675"></a>

## UInt64Value::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 607 · prototype

```
size_t UInt64Value::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301676"></a>

## UInt64Value::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 608 · prototype

```
const char * UInt64Value::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301677"></a>

## UInt64Value::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 609 · prototype

```
uint8_t * UInt64Value::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301678"></a>

## UInt64Value::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 611 · function

```
int UInt64Value::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–611

```
611 Возвращает _cached_size_.Get()
```

<a id="sym-301679"></a>

## UInt64Value::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 614 · prototype

```
void UInt64Value::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301680"></a>

## UInt64Value::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 615 · prototype

```
void UInt64Value::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301681"></a>

## UInt64Value::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 616 · prototype

```
void UInt64Value::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301682"></a>

## UInt64Value::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 617 · prototype

```
void UInt64Value::InternalSwap(UInt64Value * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 544](symbols-0302.md#sym-301660) · [строка 589](symbols-0302.md#sym-301668)

<a id="sym-301683"></a>

## UInt64Value::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 621 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece UInt64Value::FullMessageName()
```

AST · строки 621–623

```
622 Возвращает "google.protobuf.UInt64Value"
```

<a id="sym-301684"></a>

## UInt64Value::UInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 625 · prototype

```
UInt64Value::UInt64Value(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301685"></a>

## UInt64Value::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 630 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * UInt64Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301686"></a>

## UInt64Value::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 632 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata UInt64Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301687"></a>

## UInt64Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 642 · prototype

```
void UInt64Value::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301900)

Комментарий исходника

```
uint64 value = 1;
```

<a id="sym-301688"></a>

## UInt64Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 643 · prototype

```
uint64_t UInt64Value::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301902)

<a id="sym-301689"></a>

## UInt64Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 644 · prototype

```
void UInt64Value::set_value(uint64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301904)

<a id="sym-301690"></a>

## UInt64Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 646 · prototype

```
uint64_t UInt64Value::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301901)

<a id="sym-301691"></a>

## UInt64Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 647 · prototype

```
void UInt64Value::_internal_set_value(uint64_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301903)

<a id="sym-301692"></a>

## Int32Value::Int32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 666 · function

```
Int32Value::Int32Value()
```

AST · строки 666–666

```
666 Инициализирует — : Int32Value(nullptr)
666 Пустое тело функции.
```

<a id="sym-301693"></a>

## Int32Value::Int32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 668 · prototype

```
PROTOBUF_CONSTEXPR Int32Value::Int32Value(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301694"></a>

## Int32Value::Int32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 670 · prototype

```
Int32Value::Int32Value(const Int32Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301695"></a>

## Int32Value::Int32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 671 · function

```
Int32Value::Int32Value(Int32Value && from)
```

AST · строки 671–674

```
672 Инициализирует — : Int32Value()
673 Записывает в *this значение ::std::move(from)
```

<a id="sym-301696"></a>

## Int32Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 676 · function

```
Int32Value & Int32Value::operator =(const Int32Value & from)
```

Границы Ctags · строки 676–679

```
677 Вызывает CopyFrom(from)
678 Возвращает *this
```

<a id="sym-301697"></a>

## Int32Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 680 · function

```
Int32Value & Int32Value::operator =(Int32Value && from)
```

Границы Ctags с фрагментами · строки 680–692

```
681 Если (this == &from)
681   Возвращает *this
682 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
687   Вызывает InternalSwap(&from)
688 Иначе
689   Вызывает CopyFrom(from)
691 Возвращает *this
```

<a id="sym-301698"></a>

## Int32Value::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 694 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Int32Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–696

```
695 Возвращает GetDescriptor()
```

<a id="sym-301699"></a>

## Int32Value::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 697 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Int32Value::GetDescriptor()
```

AST · строки 697–699

```
698 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301700"></a>

## Int32Value::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 700 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Int32Value::GetReflection()
```

AST · строки 700–702

```
701 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301701"></a>

## Int32Value::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 703 · function

```
const Int32Value & Int32Value::default_instance()
```

Границы Ctags · строки 703–705

```
704 Возвращает *internal_default_instance()
```

<a id="sym-301702"></a>

## Int32Value::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 706 · function

```
const Int32Value * Int32Value::internal_default_instance()
```

AST · строки 706–709

```
707 Возвращает reinterpret_cast<const Int32Value*>( &_Int32Value_default_instance_)
```

<a id="sym-301703"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 713 · function

```
void swap(Int32Value & a,Int32Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 713–715

```
714 Вызывает a.Swap(&b)
```

<a id="sym-301704"></a>

## Int32Value::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 716 · function

```
void Int32Value::Swap(Int32Value * other)
```

Текст тела в диапазоне Ctags · строки 716–728

```
717 Условие в исходнике — if (other == this) return;
718 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
719 Условие в исходнике — if (GetOwningArena() != nullptr &&
720 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
721 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
722 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
723 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
724 Строка реализации — InternalSwap(other);
725 Строка реализации — } else {
726 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301705"></a>

## Int32Value::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 729 · function

```
void Int32Value::UnsafeArenaSwap(Int32Value * other)
```

AST · строки 729–733

```
730 Если (other == this)
730   Завершает вызов без значения
731 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
732 Вызывает InternalSwap(other)
```

<a id="sym-301706"></a>

## Int32Value::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 737 · function

```
Int32Value * Int32Value::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 737–739

```
738 Возвращает CreateMaybeMessage<Int32Value>(arena)
```

<a id="sym-301707"></a>

## Int32Value::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 741 · prototype

```
void Int32Value::CopyFrom(const Int32Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 677](symbols-0302.md#sym-301696) · [строка 689](symbols-0302.md#sym-301697)

<a id="sym-301708"></a>

## Int32Value::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 743 · prototype

```
void Int32Value::MergeFrom(const Int32Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301709"></a>

## Int32Value::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 745 · prototype

```
void Int32Value::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301710"></a>

## Int32Value::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 747 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Int32Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301711"></a>

## Int32Value::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 748 · prototype

```
bool Int32Value::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301712"></a>

## Int32Value::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 750 · prototype

```
size_t Int32Value::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301713"></a>

## Int32Value::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 751 · prototype

```
const char * Int32Value::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301714"></a>

## Int32Value::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 752 · prototype

```
uint8_t * Int32Value::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301715"></a>

## Int32Value::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 754 · function

```
int Int32Value::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–754

```
754 Возвращает _cached_size_.Get()
```

<a id="sym-301716"></a>

## Int32Value::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 757 · prototype

```
void Int32Value::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301717"></a>

## Int32Value::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 758 · prototype

```
void Int32Value::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301718"></a>

## Int32Value::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 759 · prototype

```
void Int32Value::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301719"></a>

## Int32Value::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 760 · prototype

```
void Int32Value::InternalSwap(Int32Value * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 687](symbols-0302.md#sym-301697) · [строка 732](symbols-0302.md#sym-301705)

<a id="sym-301720"></a>

## Int32Value::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 764 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Int32Value::FullMessageName()
```

AST · строки 764–766

```
765 Возвращает "google.protobuf.Int32Value"
```

<a id="sym-301721"></a>

## Int32Value::Int32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 768 · prototype

```
Int32Value::Int32Value(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301722"></a>

## Int32Value::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 773 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Int32Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301723"></a>

## Int32Value::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 775 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Int32Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301724"></a>

## Int32Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 785 · prototype

```
void Int32Value::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301905)

Комментарий исходника

```
int32 value = 1;
```

<a id="sym-301725"></a>

## Int32Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 786 · prototype

```
int32_t Int32Value::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301907)

<a id="sym-301726"></a>

## Int32Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 787 · prototype

```
void Int32Value::set_value(int32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301909)

<a id="sym-301727"></a>

## Int32Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 789 · prototype

```
int32_t Int32Value::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301906)

<a id="sym-301728"></a>

## Int32Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 790 · prototype

```
void Int32Value::_internal_set_value(int32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301908)

<a id="sym-301729"></a>

## UInt32Value::UInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 809 · function

```
UInt32Value::UInt32Value()
```

AST · строки 809–809

```
809 Инициализирует — : UInt32Value(nullptr)
809 Пустое тело функции.
```

<a id="sym-301730"></a>

## UInt32Value::UInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 811 · prototype

```
PROTOBUF_CONSTEXPR UInt32Value::UInt32Value(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301731"></a>

## UInt32Value::UInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 813 · prototype

```
UInt32Value::UInt32Value(const UInt32Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301732"></a>

## UInt32Value::UInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 814 · function

```
UInt32Value::UInt32Value(UInt32Value && from)
```

AST · строки 814–817

```
815 Инициализирует — : UInt32Value()
816 Записывает в *this значение ::std::move(from)
```

<a id="sym-301733"></a>

## UInt32Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 819 · function

```
UInt32Value & UInt32Value::operator =(const UInt32Value & from)
```

Границы Ctags · строки 819–822

```
820 Вызывает CopyFrom(from)
821 Возвращает *this
```

<a id="sym-301734"></a>

## UInt32Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 823 · function

```
UInt32Value & UInt32Value::operator =(UInt32Value && from)
```

Границы Ctags с фрагментами · строки 823–835

```
824 Если (this == &from)
824   Возвращает *this
825 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
830   Вызывает InternalSwap(&from)
831 Иначе
832   Вызывает CopyFrom(from)
834 Возвращает *this
```

<a id="sym-301735"></a>

## UInt32Value::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 837 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * UInt32Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–839

```
838 Возвращает GetDescriptor()
```

<a id="sym-301736"></a>

## UInt32Value::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 840 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * UInt32Value::GetDescriptor()
```

AST · строки 840–842

```
841 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301737"></a>

## UInt32Value::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 843 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * UInt32Value::GetReflection()
```

AST · строки 843–845

```
844 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301738"></a>

## UInt32Value::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 846 · function

```
const UInt32Value & UInt32Value::default_instance()
```

Границы Ctags · строки 846–848

```
847 Возвращает *internal_default_instance()
```

<a id="sym-301739"></a>

## UInt32Value::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 849 · function

```
const UInt32Value * UInt32Value::internal_default_instance()
```

AST · строки 849–852

```
850 Возвращает reinterpret_cast<const UInt32Value*>( &_UInt32Value_default_instance_)
```

<a id="sym-301740"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 856 · function

```
void swap(UInt32Value & a,UInt32Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 856–858

```
857 Вызывает a.Swap(&b)
```

<a id="sym-301741"></a>

## UInt32Value::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 859 · function

```
void UInt32Value::Swap(UInt32Value * other)
```

Текст тела в диапазоне Ctags · строки 859–871

```
860 Условие в исходнике — if (other == this) return;
861 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
862 Условие в исходнике — if (GetOwningArena() != nullptr &&
863 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
864 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
865 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
866 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
867 Строка реализации — InternalSwap(other);
868 Строка реализации — } else {
869 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301742"></a>

## UInt32Value::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 872 · function

```
void UInt32Value::UnsafeArenaSwap(UInt32Value * other)
```

AST · строки 872–876

```
873 Если (other == this)
873   Завершает вызов без значения
874 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
875 Вызывает InternalSwap(other)
```

<a id="sym-301743"></a>

## UInt32Value::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 880 · function

```
UInt32Value * UInt32Value::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 880–882

```
881 Возвращает CreateMaybeMessage<UInt32Value>(arena)
```

<a id="sym-301744"></a>

## UInt32Value::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 884 · prototype

```
void UInt32Value::CopyFrom(const UInt32Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 820](symbols-0302.md#sym-301733) · [строка 832](symbols-0302.md#sym-301734)

<a id="sym-301745"></a>

## UInt32Value::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 886 · prototype

```
void UInt32Value::MergeFrom(const UInt32Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301746"></a>

## UInt32Value::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 888 · prototype

```
void UInt32Value::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301747"></a>

## UInt32Value::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 890 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void UInt32Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301748"></a>

## UInt32Value::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 891 · prototype

```
bool UInt32Value::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301749"></a>

## UInt32Value::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 893 · prototype

```
size_t UInt32Value::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301750"></a>

## UInt32Value::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 894 · prototype

```
const char * UInt32Value::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301751"></a>

## UInt32Value::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 895 · prototype

```
uint8_t * UInt32Value::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301752"></a>

## UInt32Value::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 897 · function

```
int UInt32Value::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–897

```
897 Возвращает _cached_size_.Get()
```

<a id="sym-301753"></a>

## UInt32Value::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 900 · prototype

```
void UInt32Value::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301754"></a>

## UInt32Value::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 901 · prototype

```
void UInt32Value::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301755"></a>

## UInt32Value::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 902 · prototype

```
void UInt32Value::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301756"></a>

## UInt32Value::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 903 · prototype

```
void UInt32Value::InternalSwap(UInt32Value * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 830](symbols-0302.md#sym-301734) · [строка 875](symbols-0302.md#sym-301742)

<a id="sym-301757"></a>

## UInt32Value::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 907 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece UInt32Value::FullMessageName()
```

AST · строки 907–909

```
908 Возвращает "google.protobuf.UInt32Value"
```

<a id="sym-301758"></a>

## UInt32Value::UInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 911 · prototype

```
UInt32Value::UInt32Value(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301759"></a>

## UInt32Value::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 916 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * UInt32Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301760"></a>

## UInt32Value::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 918 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata UInt32Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301761"></a>

## UInt32Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 928 · prototype

```
void UInt32Value::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301910)

Комментарий исходника

```
uint32 value = 1;
```

<a id="sym-301762"></a>

## UInt32Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 929 · prototype

```
uint32_t UInt32Value::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301912)

<a id="sym-301763"></a>

## UInt32Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 930 · prototype

```
void UInt32Value::set_value(uint32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301914)

<a id="sym-301764"></a>

## UInt32Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 932 · prototype

```
uint32_t UInt32Value::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301911)

<a id="sym-301765"></a>

## UInt32Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 933 · prototype

```
void UInt32Value::_internal_set_value(uint32_t value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301913)

<a id="sym-301766"></a>

## BoolValue::BoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 952 · function

```
BoolValue::BoolValue()
```

AST · строки 952–952

```
952 Инициализирует — : BoolValue(nullptr)
952 Пустое тело функции.
```

<a id="sym-301767"></a>

## BoolValue::BoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 954 · prototype

```
PROTOBUF_CONSTEXPR BoolValue::BoolValue(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301768"></a>

## BoolValue::BoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 956 · prototype

```
BoolValue::BoolValue(const BoolValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301769"></a>

## BoolValue::BoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 957 · function

```
BoolValue::BoolValue(BoolValue && from)
```

AST · строки 957–960

```
958 Инициализирует — : BoolValue()
959 Записывает в *this значение ::std::move(from)
```

<a id="sym-301770"></a>

## BoolValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 962 · function

```
BoolValue & BoolValue::operator =(const BoolValue & from)
```

Границы Ctags · строки 962–965

```
963 Вызывает CopyFrom(from)
964 Возвращает *this
```

<a id="sym-301771"></a>

## BoolValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 966 · function

```
BoolValue & BoolValue::operator =(BoolValue && from)
```

Границы Ctags с фрагментами · строки 966–978

```
967 Если (this == &from)
967   Возвращает *this
968 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
973   Вызывает InternalSwap(&from)
974 Иначе
975   Вызывает CopyFrom(from)
977 Возвращает *this
```

<a id="sym-301772"></a>

## BoolValue::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 980 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * BoolValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–982

```
981 Возвращает GetDescriptor()
```

<a id="sym-301773"></a>

## BoolValue::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 983 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * BoolValue::GetDescriptor()
```

AST · строки 983–985

```
984 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301774"></a>

## BoolValue::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 986 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * BoolValue::GetReflection()
```

AST · строки 986–988

```
987 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301775"></a>

## BoolValue::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 989 · function

```
const BoolValue & BoolValue::default_instance()
```

Границы Ctags · строки 989–991

```
990 Возвращает *internal_default_instance()
```

<a id="sym-301776"></a>

## BoolValue::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 992 · function

```
const BoolValue * BoolValue::internal_default_instance()
```

AST · строки 992–995

```
993 Возвращает reinterpret_cast<const BoolValue*>( &_BoolValue_default_instance_)
```

<a id="sym-301777"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 999 · function

```
void swap(BoolValue & a,BoolValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 999–1001

```
1000 Вызывает a.Swap(&b)
```

<a id="sym-301778"></a>

## BoolValue::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1002 · function

```
void BoolValue::Swap(BoolValue * other)
```

Текст тела в диапазоне Ctags · строки 1002–1014

```
1003 Условие в исходнике — if (other == this) return;
1004 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1005 Условие в исходнике — if (GetOwningArena() != nullptr &&
1006 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1007 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1008 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1009 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1010 Строка реализации — InternalSwap(other);
1011 Строка реализации — } else {
1012 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301779"></a>

## BoolValue::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1015 · function

```
void BoolValue::UnsafeArenaSwap(BoolValue * other)
```

AST · строки 1015–1019

```
1016 Если (other == this)
1016   Завершает вызов без значения
1017 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1018 Вызывает InternalSwap(other)
```

<a id="sym-301780"></a>

## BoolValue::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1023 · function

```
BoolValue * BoolValue::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1023–1025

```
1024 Возвращает CreateMaybeMessage<BoolValue>(arena)
```

<a id="sym-301781"></a>

## BoolValue::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1027 · prototype

```
void BoolValue::CopyFrom(const BoolValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 963](symbols-0302.md#sym-301770) · [строка 975](symbols-0302.md#sym-301771)

<a id="sym-301782"></a>

## BoolValue::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1029 · prototype

```
void BoolValue::MergeFrom(const BoolValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301783"></a>

## BoolValue::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1031 · prototype

```
void BoolValue::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301784"></a>

## BoolValue::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1033 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void BoolValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301785"></a>

## BoolValue::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1034 · prototype

```
bool BoolValue::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301786"></a>

## BoolValue::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1036 · prototype

```
size_t BoolValue::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301787"></a>

## BoolValue::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1037 · prototype

```
const char * BoolValue::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301788"></a>

## BoolValue::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1038 · prototype

```
uint8_t * BoolValue::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301789"></a>

## BoolValue::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1040 · function

```
int BoolValue::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1040

```
1040 Возвращает _cached_size_.Get()
```

<a id="sym-301790"></a>

## BoolValue::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1043 · prototype

```
void BoolValue::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301791"></a>

## BoolValue::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1044 · prototype

```
void BoolValue::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301792"></a>

## BoolValue::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1045 · prototype

```
void BoolValue::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301793"></a>

## BoolValue::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1046 · prototype

```
void BoolValue::InternalSwap(BoolValue * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 973](symbols-0302.md#sym-301771) · [строка 1018](symbols-0302.md#sym-301779)

<a id="sym-301794"></a>

## BoolValue::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1050 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece BoolValue::FullMessageName()
```

AST · строки 1050–1052

```
1051 Возвращает "google.protobuf.BoolValue"
```

<a id="sym-301795"></a>

## BoolValue::BoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1054 · prototype

```
BoolValue::BoolValue(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301796"></a>

## BoolValue::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1059 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * BoolValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301797"></a>

## BoolValue::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1061 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata BoolValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301798"></a>

## BoolValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1071 · prototype

```
void BoolValue::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301915)

Комментарий исходника

```
bool value = 1;
```

<a id="sym-301799"></a>

## BoolValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1072 · prototype

```
bool BoolValue::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301917)

<a id="sym-301800"></a>

## BoolValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1073 · prototype

```
void BoolValue::set_value(bool value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301919)

<a id="sym-301801"></a>

## BoolValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1075 · prototype

```
bool BoolValue::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301916)

<a id="sym-301802"></a>

## BoolValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1076 · prototype

```
void BoolValue::_internal_set_value(bool value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301918)

<a id="sym-301803"></a>

## StringValue::StringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1095 · function

```
StringValue::StringValue()
```

AST · строки 1095–1095

```
1095 Инициализирует — : StringValue(nullptr)
1095 Пустое тело функции.
```

<a id="sym-301804"></a>

## StringValue::StringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1097 · prototype

```
PROTOBUF_CONSTEXPR StringValue::StringValue(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301805"></a>

## StringValue::StringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1099 · prototype

```
StringValue::StringValue(const StringValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301806"></a>

## StringValue::StringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1100 · function

```
StringValue::StringValue(StringValue && from)
```

AST · строки 1100–1103

```
1101 Инициализирует — : StringValue()
1102 Записывает в *this значение ::std::move(from)
```

<a id="sym-301807"></a>

## StringValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1105 · function

```
StringValue & StringValue::operator =(const StringValue & from)
```

Границы Ctags · строки 1105–1108

```
1106 Вызывает CopyFrom(from)
1107 Возвращает *this
```

<a id="sym-301808"></a>

## StringValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1109 · function

```
StringValue & StringValue::operator =(StringValue && from)
```

Границы Ctags с фрагментами · строки 1109–1121

```
1110 Если (this == &from)
1110   Возвращает *this
1111 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1116   Вызывает InternalSwap(&from)
1117 Иначе
1118   Вызывает CopyFrom(from)
1120 Возвращает *this
```

<a id="sym-301809"></a>

## StringValue::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1123 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * StringValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1123–1125

```
1124 Возвращает GetDescriptor()
```

<a id="sym-301810"></a>

## StringValue::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1126 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * StringValue::GetDescriptor()
```

AST · строки 1126–1128

```
1127 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301811"></a>

## StringValue::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1129 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * StringValue::GetReflection()
```

AST · строки 1129–1131

```
1130 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301812"></a>

## StringValue::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1132 · function

```
const StringValue & StringValue::default_instance()
```

Границы Ctags · строки 1132–1134

```
1133 Возвращает *internal_default_instance()
```

<a id="sym-301813"></a>

## StringValue::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1135 · function

```
const StringValue * StringValue::internal_default_instance()
```

AST · строки 1135–1138

```
1136 Возвращает reinterpret_cast<const StringValue*>( &_StringValue_default_instance_)
```

<a id="sym-301814"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1142 · function

```
void swap(StringValue & a,StringValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1142–1144

```
1143 Вызывает a.Swap(&b)
```

<a id="sym-301815"></a>

## StringValue::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1145 · function

```
void StringValue::Swap(StringValue * other)
```

Текст тела в диапазоне Ctags · строки 1145–1157

```
1146 Условие в исходнике — if (other == this) return;
1147 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1148 Условие в исходнике — if (GetOwningArena() != nullptr &&
1149 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1150 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1151 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1152 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1153 Строка реализации — InternalSwap(other);
1154 Строка реализации — } else {
1155 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301816"></a>

## StringValue::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1158 · function

```
void StringValue::UnsafeArenaSwap(StringValue * other)
```

AST · строки 1158–1162

```
1159 Если (other == this)
1159   Завершает вызов без значения
1160 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1161 Вызывает InternalSwap(other)
```

<a id="sym-301817"></a>

## StringValue::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1166 · function

```
StringValue * StringValue::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1166–1168

```
1167 Возвращает CreateMaybeMessage<StringValue>(arena)
```

<a id="sym-301818"></a>

## StringValue::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1170 · prototype

```
void StringValue::CopyFrom(const StringValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1106](symbols-0302.md#sym-301807) · [строка 1118](symbols-0302.md#sym-301808)

<a id="sym-301819"></a>

## StringValue::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1172 · prototype

```
void StringValue::MergeFrom(const StringValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301820"></a>

## StringValue::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1174 · prototype

```
void StringValue::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301821"></a>

## StringValue::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1176 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void StringValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301822"></a>

## StringValue::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1177 · prototype

```
bool StringValue::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301823"></a>

## StringValue::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1179 · prototype

```
size_t StringValue::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301824"></a>

## StringValue::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1180 · prototype

```
const char * StringValue::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301825"></a>

## StringValue::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1181 · prototype

```
uint8_t * StringValue::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301826"></a>

## StringValue::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1183 · function

```
int StringValue::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1183

```
1183 Возвращает _cached_size_.Get()
```

<a id="sym-301827"></a>

## StringValue::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1186 · prototype

```
void StringValue::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301828"></a>

## StringValue::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1187 · prototype

```
void StringValue::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301829"></a>

## StringValue::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1188 · prototype

```
void StringValue::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301830"></a>

## StringValue::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1189 · prototype

```
void StringValue::InternalSwap(StringValue * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1116](symbols-0302.md#sym-301808) · [строка 1161](symbols-0302.md#sym-301816)

<a id="sym-301831"></a>

## StringValue::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1193 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece StringValue::FullMessageName()
```

AST · строки 1193–1195

```
1194 Возвращает "google.protobuf.StringValue"
```

<a id="sym-301832"></a>

## StringValue::StringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1197 · prototype

```
StringValue::StringValue(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301833"></a>

## StringValue::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1202 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * StringValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301834"></a>

## StringValue::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1204 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata StringValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301835"></a>

## StringValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1214 · prototype

```
void StringValue::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301920)

Комментарий исходника

```
string value = 1;
```

<a id="sym-301836"></a>

## StringValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1215 · prototype

```
const std::string & StringValue::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301921)

<a id="sym-301837"></a>

## StringValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1217 · prototype

```
void StringValue::set_value(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-301838"></a>

## StringValue::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1218 · prototype

```
std::string * StringValue::mutable_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301923)

<a id="sym-301839"></a>

## StringValue::release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1219 · prototype

```
PROTOBUF_NODISCARD std::string * StringValue::release_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-301840"></a>

## StringValue::set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1220 · prototype

```
void StringValue::set_allocated_value(std::string * value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301928)

<a id="sym-301841"></a>

## StringValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1222 · prototype

```
const std::string & StringValue::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301924)

<a id="sym-301842"></a>

## StringValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1223 · prototype

```
PROTOBUF_ALWAYS_INLINE void StringValue::_internal_set_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301843"></a>

## StringValue::_internal_mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1224 · prototype

```
std::string * StringValue::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301926)

<a id="sym-301844"></a>

## BytesValue::BytesValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1243 · function

```
BytesValue::BytesValue()
```

AST · строки 1243–1243

```
1243 Инициализирует — : BytesValue(nullptr)
1243 Пустое тело функции.
```

<a id="sym-301845"></a>

## BytesValue::BytesValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1245 · prototype

```
PROTOBUF_CONSTEXPR BytesValue::BytesValue(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-301846"></a>

## BytesValue::BytesValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1247 · prototype

```
BytesValue::BytesValue(const BytesValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301847"></a>

## BytesValue::BytesValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1248 · function

```
BytesValue::BytesValue(BytesValue && from)
```

AST · строки 1248–1251

```
1249 Инициализирует — : BytesValue()
1250 Записывает в *this значение ::std::move(from)
```

<a id="sym-301848"></a>

## BytesValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1253 · function

```
BytesValue & BytesValue::operator =(const BytesValue & from)
```

Границы Ctags · строки 1253–1256

```
1254 Вызывает CopyFrom(from)
1255 Возвращает *this
```

<a id="sym-301849"></a>

## BytesValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1257 · function

```
BytesValue & BytesValue::operator =(BytesValue && from)
```

Границы Ctags с фрагментами · строки 1257–1269

```
1258 Если (this == &from)
1258   Возвращает *this
1259 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1264   Вызывает InternalSwap(&from)
1265 Иначе
1266   Вызывает CopyFrom(from)
1268 Возвращает *this
```

<a id="sym-301850"></a>

## BytesValue::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1271 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * BytesValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1271–1273

```
1272 Возвращает GetDescriptor()
```

<a id="sym-301851"></a>

## BytesValue::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1274 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * BytesValue::GetDescriptor()
```

AST · строки 1274–1276

```
1275 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-301852"></a>

## BytesValue::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1277 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * BytesValue::GetReflection()
```

AST · строки 1277–1279

```
1278 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-301853"></a>

## BytesValue::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1280 · function

```
const BytesValue & BytesValue::default_instance()
```

Границы Ctags · строки 1280–1282

```
1281 Возвращает *internal_default_instance()
```

<a id="sym-301854"></a>

## BytesValue::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1283 · function

```
const BytesValue * BytesValue::internal_default_instance()
```

AST · строки 1283–1286

```
1284 Возвращает reinterpret_cast<const BytesValue*>( &_BytesValue_default_instance_)
```

<a id="sym-301855"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1290 · function

```
void swap(BytesValue & a,BytesValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1290–1292

```
1291 Вызывает a.Swap(&b)
```

<a id="sym-301856"></a>

## BytesValue::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1293 · function

```
void BytesValue::Swap(BytesValue * other)
```

Текст тела в диапазоне Ctags · строки 1293–1305

```
1294 Условие в исходнике — if (other == this) return;
1295 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
1296 Условие в исходнике — if (GetOwningArena() != nullptr &&
1297 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
1298 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
1299 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
1300 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
1301 Строка реализации — InternalSwap(other);
1302 Строка реализации — } else {
1303 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-301857"></a>

## BytesValue::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1306 · function

```
void BytesValue::UnsafeArenaSwap(BytesValue * other)
```

AST · строки 1306–1310

```
1307 Если (other == this)
1307   Завершает вызов без значения
1308 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
1309 Вызывает InternalSwap(other)
```

<a id="sym-301858"></a>

## BytesValue::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1314 · function

```
BytesValue * BytesValue::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 1314–1316

```
1315 Возвращает CreateMaybeMessage<BytesValue>(arena)
```

<a id="sym-301859"></a>

## BytesValue::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1318 · prototype

```
void BytesValue::CopyFrom(const BytesValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1254](symbols-0302.md#sym-301848) · [строка 1266](symbols-0302.md#sym-301849)

<a id="sym-301860"></a>

## BytesValue::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1320 · prototype

```
void BytesValue::MergeFrom(const BytesValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301861"></a>

## BytesValue::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1322 · prototype

```
void BytesValue::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-301862"></a>

## BytesValue::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1324 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void BytesValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-301863"></a>

## BytesValue::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1325 · prototype

```
bool BytesValue::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301864"></a>

## BytesValue::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1327 · prototype

```
size_t BytesValue::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301865"></a>

## BytesValue::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1328 · prototype

```
const char * BytesValue::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-301866"></a>

## BytesValue::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1329 · prototype

```
uint8_t * BytesValue::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301867"></a>

## BytesValue::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1331 · function

```
int BytesValue::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1331–1331

```
1331 Возвращает _cached_size_.Get()
```

<a id="sym-301868"></a>

## BytesValue::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1334 · prototype

```
void BytesValue::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301869"></a>

## BytesValue::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1335 · prototype

```
void BytesValue::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-301870"></a>

## BytesValue::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1336 · prototype

```
void BytesValue::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-301871"></a>

## BytesValue::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1337 · prototype

```
void BytesValue::InternalSwap(BytesValue * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1264](symbols-0302.md#sym-301849) · [строка 1309](symbols-0302.md#sym-301857)

<a id="sym-301872"></a>

## BytesValue::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1341 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece BytesValue::FullMessageName()
```

AST · строки 1341–1343

```
1342 Возвращает "google.protobuf.BytesValue"
```

<a id="sym-301873"></a>

## BytesValue::BytesValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1345 · prototype

```
BytesValue::BytesValue(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-301874"></a>

## BytesValue::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1350 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * BytesValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301875"></a>

## BytesValue::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1352 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata BytesValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-301876"></a>

## BytesValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1362 · prototype

```
void BytesValue::clear_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301929)

Комментарий исходника

```
bytes value = 1;
```

<a id="sym-301877"></a>

## BytesValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1363 · prototype

```
const std::string & BytesValue::value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301930)

<a id="sym-301878"></a>

## BytesValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1365 · prototype

```
void BytesValue::set_value(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-301879"></a>

## BytesValue::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1366 · prototype

```
std::string * BytesValue::mutable_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301932)

<a id="sym-301880"></a>

## BytesValue::release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1367 · prototype

```
PROTOBUF_NODISCARD std::string * BytesValue::release_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-301881"></a>

## BytesValue::set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1368 · prototype

```
void BytesValue::set_allocated_value(std::string * value)
```

[Разбор связанной реализации](symbols-0302.md#sym-301937)

<a id="sym-301882"></a>

## BytesValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1370 · prototype

```
const std::string & BytesValue::_internal_value() const
```

[Разбор связанной реализации](symbols-0302.md#sym-301933)

<a id="sym-301883"></a>

## BytesValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1371 · prototype

```
PROTOBUF_ALWAYS_INLINE void BytesValue::_internal_set_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-301884"></a>

## BytesValue::_internal_mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1372 · prototype

```
std::string * BytesValue::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-0302.md#sym-301935)

<a id="sym-301885"></a>

## DoubleValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1398 · function

```
void DoubleValue::clear_value()
```

Выполняет присваивание value_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1398–1400

```
1399 Записывает в value_ значение 0
```

<a id="sym-301886"></a>

## DoubleValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1401 · function

```
double DoubleValue::_internal_value() const
```

AST · строки 1401–1403

```
1402 Возвращает value_
```

<a id="sym-301887"></a>

## DoubleValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1404 · function

```
double DoubleValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1404–1407

```
1406 Возвращает _internal_value()
```

<a id="sym-301888"></a>

## DoubleValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1408 · function

```
void DoubleValue::_internal_set_value(double value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1408–1411

```
1410 Записывает в value_ значение value
```

<a id="sym-301889"></a>

## DoubleValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1412 · function

```
void DoubleValue::set_value(double value)
```

Передаёт управление _internal_set_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1412–1415

```
1413 Вызывает _internal_set_value(value)
```

<a id="sym-301890"></a>

## FloatValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1422 · function

```
void FloatValue::clear_value()
```

Выполняет присваивание value_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1422–1424

```
1423 Записывает в value_ значение 0
```

<a id="sym-301891"></a>

## FloatValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1425 · function

```
float FloatValue::_internal_value() const
```

AST · строки 1425–1427

```
1426 Возвращает value_
```

<a id="sym-301892"></a>

## FloatValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1428 · function

```
float FloatValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1428–1431

```
1430 Возвращает _internal_value()
```

<a id="sym-301893"></a>

## FloatValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1432 · function

```
void FloatValue::_internal_set_value(float value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1432–1435

```
1434 Записывает в value_ значение value
```

<a id="sym-301894"></a>

## FloatValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1436 · function

```
void FloatValue::set_value(float value)
```

Передаёт управление _internal_set_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1436–1439

```
1437 Вызывает _internal_set_value(value)
```

<a id="sym-301895"></a>

## Int64Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1446 · function

```
void Int64Value::clear_value()
```

AST · строки 1446–1448

```
1447 Записывает в value_ значение int64_t{0}
```

<a id="sym-301896"></a>

## Int64Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1449 · function

```
int64_t Int64Value::_internal_value() const
```

AST · строки 1449–1451

```
1450 Возвращает value_
```

<a id="sym-301897"></a>

## Int64Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1452 · function

```
int64_t Int64Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1452–1455

```
1454 Возвращает _internal_value()
```

<a id="sym-301898"></a>

## Int64Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1456 · function

```
void Int64Value::_internal_set_value(int64_t value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1456–1459

```
1458 Записывает в value_ значение value
```

<a id="sym-301899"></a>

## Int64Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1460 · function

```
void Int64Value::set_value(int64_t value)
```

Передаёт управление _internal_set_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1460–1463

```
1461 Вызывает _internal_set_value(value)
```

<a id="sym-301900"></a>

## UInt64Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1470 · function

```
void UInt64Value::clear_value()
```

AST · строки 1470–1472

```
1471 Записывает в value_ значение uint64_t{0u}
```

<a id="sym-301901"></a>

## UInt64Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1473 · function

```
uint64_t UInt64Value::_internal_value() const
```

AST · строки 1473–1475

```
1474 Возвращает value_
```

<a id="sym-301902"></a>

## UInt64Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1476 · function

```
uint64_t UInt64Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1476–1479

```
1478 Возвращает _internal_value()
```

<a id="sym-301903"></a>

## UInt64Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1480 · function

```
void UInt64Value::_internal_set_value(uint64_t value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1480–1483

```
1482 Записывает в value_ значение value
```

<a id="sym-301904"></a>

## UInt64Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1484 · function

```
void UInt64Value::set_value(uint64_t value)
```

Передаёт управление _internal_set_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1484–1487

```
1485 Вызывает _internal_set_value(value)
```

<a id="sym-301905"></a>

## Int32Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1494 · function

```
void Int32Value::clear_value()
```

Выполняет присваивание value_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1494–1496

```
1495 Записывает в value_ значение 0
```

<a id="sym-301906"></a>

## Int32Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1497 · function

```
int32_t Int32Value::_internal_value() const
```

AST · строки 1497–1499

```
1498 Возвращает value_
```

<a id="sym-301907"></a>

## Int32Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1500 · function

```
int32_t Int32Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1500–1503

```
1502 Возвращает _internal_value()
```

<a id="sym-301908"></a>

## Int32Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1504 · function

```
void Int32Value::_internal_set_value(int32_t value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1504–1507

```
1506 Записывает в value_ значение value
```

<a id="sym-301909"></a>

## Int32Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1508 · function

```
void Int32Value::set_value(int32_t value)
```

Передаёт управление _internal_set_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1508–1511

```
1509 Вызывает _internal_set_value(value)
```

<a id="sym-301910"></a>

## UInt32Value::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1518 · function

```
void UInt32Value::clear_value()
```

Выполняет присваивание value_ из 0u. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1518–1520

```
1519 Записывает в value_ значение 0u
```

<a id="sym-301911"></a>

## UInt32Value::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1521 · function

```
uint32_t UInt32Value::_internal_value() const
```

AST · строки 1521–1523

```
1522 Возвращает value_
```

<a id="sym-301912"></a>

## UInt32Value::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1524 · function

```
uint32_t UInt32Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1524–1527

```
1526 Возвращает _internal_value()
```

<a id="sym-301913"></a>

## UInt32Value::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1528 · function

```
void UInt32Value::_internal_set_value(uint32_t value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1528–1531

```
1530 Записывает в value_ значение value
```

<a id="sym-301914"></a>

## UInt32Value::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1532 · function

```
void UInt32Value::set_value(uint32_t value)
```

Передаёт управление _internal_set_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1532–1535

```
1533 Вызывает _internal_set_value(value)
```

<a id="sym-301915"></a>

## BoolValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1542 · function

```
void BoolValue::clear_value()
```

Выполняет присваивание value_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1542–1544

```
1543 Записывает в value_ значение false
```

<a id="sym-301916"></a>

## BoolValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1545 · function

```
bool BoolValue::_internal_value() const
```

AST · строки 1545–1547

```
1546 Возвращает value_
```

<a id="sym-301917"></a>

## BoolValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1548 · function

```
bool BoolValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1548–1551

```
1550 Возвращает _internal_value()
```

<a id="sym-301918"></a>

## BoolValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1552 · function

```
void BoolValue::_internal_set_value(bool value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1552–1555

```
1554 Записывает в value_ значение value
```

<a id="sym-301919"></a>

## BoolValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1556 · function

```
void BoolValue::set_value(bool value)
```

Передаёт управление _internal_set_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1556–1559

```
1557 Вызывает _internal_set_value(value)
```

<a id="sym-301920"></a>

## StringValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1566 · function

```
void StringValue::clear_value()
```

Передаёт управление value_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1566–1568

```
1567 Вызывает value_.ClearToEmpty()
```

<a id="sym-301921"></a>

## StringValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1569 · function

```
const std::string & StringValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1569–1572

```
1571 Возвращает _internal_value()
```

<a id="sym-301922"></a>

## StringValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1575 · function

```
PROTOBUF_ALWAYS_INLINE void StringValue::set_value(ArgT0 && arg0,ArgT...args)
```

AST · строки 1575–1579

```
1577 Вызывает value_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-301923"></a>

## StringValue::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1580 · function

```
std::string * StringValue::mutable_value()
```

AST · строки 1580–1584

```
1581 Объявляет — std::string* _s = _internal_mutable_value();
1583 Возвращает _s
```

<a id="sym-301924"></a>

## StringValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1585 · function

```
const std::string & StringValue::_internal_value() const
```

Возвращает результат value_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1585–1587

```
1586 Возвращает value_.Get()
```

<a id="sym-301925"></a>

## StringValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1588 · function

```
void StringValue::_internal_set_value(const std::string & value)
```

AST · строки 1588–1591

```
1590 Вызывает value_.Set(value, GetArenaForAllocation())
```

<a id="sym-301926"></a>

## StringValue::_internal_mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1592 · function

```
std::string * StringValue::_internal_mutable_value()
```

AST · строки 1592–1595

```
1594 Возвращает value_.Mutable(GetArenaForAllocation())
```

<a id="sym-301927"></a>

## StringValue::release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1596 · function

```
std::string * StringValue::release_value()
```

Возвращает результат value_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1596–1599

```
1598 Возвращает value_.Release()
```

<a id="sym-301928"></a>

## StringValue::set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1600 · function

```
void StringValue::set_allocated_value(std::string * value)
```

AST · строки 1600–1613

```
1601 Если (value != nullptr)
1603 Иначе
1606 Вызывает value_.SetAllocated(value, GetArenaForAllocation())
1607 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1608   Если (value_.IsDefault())
1609     Вызывает value_.Set("", GetArenaForAllocation())
```

<a id="sym-301929"></a>

## BytesValue::clear_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1620 · function

```
void BytesValue::clear_value()
```

Передаёт управление value_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1620–1622

```
1621 Вызывает value_.ClearToEmpty()
```

<a id="sym-301930"></a>

## BytesValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1623 · function

```
const std::string & BytesValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1623–1626

```
1625 Возвращает _internal_value()
```

<a id="sym-301931"></a>

## BytesValue::set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1629 · function

```
PROTOBUF_ALWAYS_INLINE void BytesValue::set_value(ArgT0 && arg0,ArgT...args)
```

AST · строки 1629–1633

```
1631 Вызывает value_.SetBytes(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-301932"></a>

## BytesValue::mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1634 · function

```
std::string * BytesValue::mutable_value()
```

AST · строки 1634–1638

```
1635 Объявляет — std::string* _s = _internal_mutable_value();
1637 Возвращает _s
```

<a id="sym-301933"></a>

## BytesValue::_internal_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1639 · function

```
const std::string & BytesValue::_internal_value() const
```

Возвращает результат value_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1639–1641

```
1640 Возвращает value_.Get()
```

<a id="sym-301934"></a>

## BytesValue::_internal_set_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1642 · function

```
void BytesValue::_internal_set_value(const std::string & value)
```

AST · строки 1642–1645

```
1644 Вызывает value_.Set(value, GetArenaForAllocation())
```

<a id="sym-301935"></a>

## BytesValue::_internal_mutable_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1646 · function

```
std::string * BytesValue::_internal_mutable_value()
```

AST · строки 1646–1649

```
1648 Возвращает value_.Mutable(GetArenaForAllocation())
```

<a id="sym-301936"></a>

## BytesValue::release_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1650 · function

```
std::string * BytesValue::release_value()
```

Возвращает результат value_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1650–1653

```
1652 Возвращает value_.Release()
```

<a id="sym-301937"></a>

## BytesValue::set_allocated_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/wrappers.pb.h, строка 1654 · function

```
void BytesValue::set_allocated_value(std::string * value)
```

AST · строки 1654–1667

```
1655 Если (value != nullptr)
1657 Иначе
1660 Вызывает value_.SetAllocated(value, GetArenaForAllocation())
1661 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
1662   Если (value_.IsDefault())
1663     Вызывает value_.Set("", GetArenaForAllocation())
```

<a id="sym-301938"></a>

## UNaniteAssemblyBuilder::UNaniteAssemblyBuilder

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 7 · function

```
UNaniteAssemblyBuilder::UNaniteAssemblyBuilder(const FObjectInitializer & Initializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(Initializer)
9 Пустое тело функции.
```

<a id="sym-301939"></a>

## UNaniteAssemblyBuilder::AddMaterialSlot

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 12 · function

```
int32 UNaniteAssemblyBuilder::AddMaterialSlot(UMaterialInterface * Material,int32 MaterialSlotGroup,FName SlotName)
```

AST · строки 12–25

```
18 Если (!Builder.IsValidMaterialSlotGroup(MaterialSlotGroup))
20   Возвращает INDEX_NONE
23 Объявляет — const FNaniteAssemblyDataBuilder::FMaterialSlot NewSlot(Material, SlotName, MaterialSlotGroup);
24 Возвращает Builder.AddMaterialSlot(NewSlot)
```

<a id="sym-301940"></a>

## UNaniteAssemblyBuilder::Reset

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 27 · function

```
void UNaniteAssemblyBuilder::Reset()
```

AST · строки 27–31

```
29 Вызывает Builder.Reset()
30 Вызывает PartMaterialMergeOptions.Reset()
```

<a id="sym-301941"></a>

## UNaniteAssemblyBuilder::FindOrAddPartMesh

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 33 · function

```
UNaniteAssemblyBuilder::FAddPartsResult UNaniteAssemblyBuilder::FindOrAddPartMesh(FSoftObjectPath MeshObjectPath,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

AST · строки 33–59

```
37 Объявляет — const auto& Parts = Builder.GetData().Parts;
38 Вызывает check(Parts.Num() == PartMaterialMergeOptions.Num())
40 Объявляет — int32 PartIndex = INDEX_NONE;
41 Цикл — for (int32 i = 0; i < Parts.Num(); ++i)
43   Если (Parts[i].MeshObjectPath == MeshObjectPath && PartMaterialMergeOptions[i] == MaterialMergeOptions)
46     Записывает в PartIndex значение i
47     Выходит из ближайшего цикла или switch — break;
51 Объявляет — const bool bNewPart = PartIndex == INDEX_NONE;
52 Если (bNewPart)
54   Записывает в PartIndex значение Builder.AddPart(MeshObjectPath, MaterialMergeOptions.MaterialSlotGroup)
55   Вызывает PartMaterialMergeOptions.Emplace(MaterialMergeOptions)
58 Возвращает { PartIndex, INDEX_NONE, bNewPart }
```

<a id="sym-301942"></a>

## UNaniteAssemblyBuilder::AddParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 61 · function

```
UNaniteAssemblyBuilder::FAddPartsResult UNaniteAssemblyBuilder::AddParts(FSoftObjectPath MeshObjectPath,TArrayView<const FTransform> LocalTransforms,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

AST · строки 61–75

```
67 Вызывает check(LocalTransforms.Num() > 0)
68 Объявляет — auto [PartIndex, FirstNodeIndex, bNewPart] = FindOrAddPartMesh(MeshObjectPath, MaterialMergeOptions);
69 Записывает в FirstNodeIndex значение Builder.GetData().Nodes.Num()
70 Перебор — for (const FTransform& Transform : LocalTransforms)
72   Вызывает Builder.AddNode(PartIndex, FTransform3f(Transform))
74 Возвращает { PartIndex, FirstNodeIndex, bNewPart }
```

<a id="sym-301943"></a>

## UNaniteAssemblyBuilder::AddParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 77 · function

```
UNaniteAssemblyBuilder::FAddPartsResult UNaniteAssemblyBuilder::AddParts(FSoftObjectPath MeshObjectPath,TArrayView<const FNaniteAssemblySkeletalMeshPartBinding> Bindings,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

AST · строки 77–91

```
83 Вызывает check(Bindings.Num() > 0)
84 Объявляет — auto [PartIndex, FirstNodeIndex, bNewPart] = FindOrAddPartMesh(MeshObjectPath, MaterialMergeOptions);
85 Записывает в FirstNodeIndex значение Builder.GetData().Nodes.Num()
86 Перебор — for (const auto& Binding : Bindings)
88   Вызывает Builder.AddNode(PartIndex, FTransform3f(Binding.Transform), Binding.TransformSpace, Binding.BoneInfluences)
90 Возвращает { PartIndex, FirstNodeIndex, bNewPart }
```

<a id="sym-301944"></a>

## UNaniteAssemblyBuilder::MergeMaterialSlot

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 93 · function

```
int32 UNaniteAssemblyBuilder::MergeMaterialSlot(int32 SourceSlotIndex,const FNaniteAssemblyDataBuilder::FMaterialSlot & Slot,ENaniteAssemblyPartMaterialMerge MergeOption)
```

AST · строки 93–128

```
99 Объявляет — const TArray<FNaniteAssemblyDataBuilder::FMaterialSlot>& DestSlots = Builder.GetMaterialSlots(Slot.MaterialSlotGroup);
100 Объявляет — int32 DestSlotIndex = INDEX_NONE;
101 Выбор ветви — switch (MergeOption)
103   Ветка ENaniteAssemblyPartMaterialMerge::MergeMaterialIndices
104     Записывает в DestSlotIndex значение SourceSlotIndex
105     Выходит из ближайшего цикла или switch — break;
106   Ветка ENaniteAssemblyPartMaterialMerge::MergeIdenticalSlotNames
107     Записывает в DestSlotIndex значение DestSlots.IndexOfByPredicate([A=Slot.Name] (const auto& B) { return A == B.Name; })
108     Выходит из ближайшего цикла или switch — break;
109   Ветка ENaniteAssemblyPartMaterialMerge::MergeIdenticalMaterials
110     Записывает в DestSlotIndex значение DestSlots.IndexOfByPredicate([A=Slot.Material] (const auto& B) { return A == B.Material; })
111     Выходит из ближайшего цикла или switch — break;
112   Ветка default
113     Вызывает checkf(false, TEXT("Unhandled merge type!"))
114     Выходит из ближайшего цикла или switch — break;
117 Если (DestSlotIndex == INDEX_NONE)
119   Записывает в DestSlotIndex значение Builder.AddMaterialSlot(Slot)
121 Иначе
121   Если (DestSlotIndex >= DestSlots.Num())
123     Вызывает Builder.SetNumMaterialSlots(Slot.MaterialSlotGroup, DestSlotIndex + 1)
124     Вызывает Builder.SetMaterialSlot(DestSlotIndex, Slot)
127 Возвращает DestSlotIndex
```

<a id="sym-301945"></a>

## UNaniteAssemblyBuilder::MergeMaterialSlot::__anona3f3a1a00102

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 107 · function

```
UNaniteAssemblyBuilder::MergeMaterialSlot::__anona3f3a1a00102(const auto& B)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [A=Slot.Name]
107 Возвращает A == B.Name
```

<a id="sym-301946"></a>

## UNaniteAssemblyBuilder::MergeMaterialSlot::__anona3f3a1a00202

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 110 · function

```
UNaniteAssemblyBuilder::MergeMaterialSlot::__anona3f3a1a00202(const auto& B)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [A=Slot.Material]
110 Возвращает A == B.Material
```

<a id="sym-301947"></a>

## UNaniteAssemblyBuilder::ValidateBuildStatus

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 130 · function

```
bool UNaniteAssemblyBuilder::ValidateBuildStatus(const TCHAR * Label,bool bExpectedIsBuilding) const
```

AST · строки 130–142

```
132 Объявляет — const bool bIsBuilding = IsBuildingAssembly();
133 Если (bIsBuilding != bExpectedIsBuilding)
135   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[%ls] This builder is %lscurrently building an assembly.", Label, bIsBuilding ? TEXT("") : TEXT("not "))
138   Возвращает false
141 Возвращает true
```

<a id="sym-301948"></a>

## UNaniteAssemblyBuilder::CreateNewMeshForAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyBuilder.cpp, строка 144 · function

```
UObject * UNaniteAssemblyBuilder::CreateNewMeshForAssemblyBuild(const FNaniteAssemblyCreateNewParameters & Parameters,const UClass * Class,const UObject * ObjectToDuplicate)
```

AST · строки 144–223

```
150 Если (ObjectToDuplicate && !ObjectToDuplicate->IsA(Class))
152   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[CreateNewMeshForAssemblyBuild] Cannot duplicate %ls as a new %ls asset. Incompatible types.", *ObjectToDuplicate->GetName(), *Class->GetName())
156   Возвращает nullptr
159 Объявляет — FString DesiredPackageName = Parameters.TargetDirectory.Path / Parameters.AssetName;
160 Объявляет — FString PackageName;
161 Объявляет — FString AssetName;
162 Если (Parameters.bOverwriteExisting)
164   Записывает в PackageName значение UPackageTools::SanitizePackageName(DesiredPackageName)
165   Записывает в AssetName значение FPaths::GetBaseFilename(PackageName)
167 Иначе
169   Объявляет — static const FString Suffix = TEXT("");
170   Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
171   Вызывает AssetToolsModule.Get().CreateUniqueAssetName( DesiredPackageName, Suffix, PackageName, AssetName )
179 Объявляет — UPackage* Package = CreatePackage(*PackageName);
181 Если (!Package)
183   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[CreateNewMeshForAssemblyBuild] Failed to create new package for Nanite Assembly asset: %ls", *PackageName)
186   Возвращает nullptr
189 Вызывает Package->FullyLoad()
192 Объявляет — UObject* NewMesh = nullptr;
193 Объявляет — const FName NewAssetName { *AssetName };
194 Если (ObjectToDuplicate)
196   Записывает в NewMesh значение DuplicateObject(ObjectToDuplicate, Package, NewAssetName)
197   Если (NewMesh)
199     Вызывает NewMesh->SetFlags(EObjectFlags::RF_Public | EObjectFlags::RF_Standalone)
202 Иначе
204   Записывает в NewMesh значение NewObject<UObject>( Package, Class, NewAssetName, EObjectFlags::RF_Public | EObjectFlags::RF_Standalone )
212 Если (NewMesh == nullptr)
214   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[CreateNewMeshForAssemblyBuild] Failed to create new %ls for Nanite Assembly asset: %ls.%ls", *Class->GetName(), *PackageName, *AssetName)
219   Возвращает nullptr
222 Возвращает NewMesh
```

<a id="sym-301949"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyEditorUtilsModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogNaniteAssemblyBuilder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-301950"></a>

## FNaniteAssemblyEditorUtilsModule::StartupModule

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyEditorUtilsModule.cpp, строка 10 · function

```
void FNaniteAssemblyEditorUtilsModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-301951"></a>

## FNaniteAssemblyEditorUtilsModule::ShutdownModule

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyEditorUtilsModule.cpp, строка 14 · function

```
void FNaniteAssemblyEditorUtilsModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-301952"></a>

## FNaniteAssemblyEditorUtilsModule::GetModule

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyEditorUtilsModule.cpp, строка 18 · function

```
FNaniteAssemblyEditorUtilsModule & FNaniteAssemblyEditorUtilsModule::GetModule()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static const FName ModuleName = "NaniteAssemblyEditorUtils";
21 Возвращает FModuleManager::LoadModuleChecked<FNaniteAssemblyEditorUtilsModule>(ModuleName)
```

<a id="sym-301953"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyEditorUtilsModule.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FNaniteAssemblyEditorUtilsModule,NaniteAssemblyEditorUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-301954"></a>

## ValidateValidMeshAndSkeleton

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 7 · function

```
bool ValidateValidMeshAndSkeleton(const TCHAR * Label,const USkeletalMesh * Mesh)
```

AST · строки 7–26

```
9 Если (Mesh == nullptr)
11   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[%ls] Target Skeletal Mesh is not valid.", Label)
14   Возвращает false
16 Иначе
16   Если (Mesh->GetSkeleton() == nullptr)
18     Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[%ls] Target Skeletal Mesh has no valid skeleton: %ls", Label, *Mesh->GetName())
22     Возвращает false
25 Возвращает true
```

<a id="sym-301955"></a>

## UNaniteAssemblySkeletalMeshBuilder::UNaniteAssemblySkeletalMeshBuilder

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 28 · function

```
UNaniteAssemblySkeletalMeshBuilder::UNaniteAssemblySkeletalMeshBuilder(const FObjectInitializer & Initializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(Initializer)
30 Пустое тело функции.
```

<a id="sym-301956"></a>

## UNaniteAssemblySkeletalMeshBuilder::BeginNewSkeletalMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 33 · function

```
UNaniteAssemblySkeletalMeshBuilder * UNaniteAssemblySkeletalMeshBuilder::BeginNewSkeletalMeshAssemblyBuild(const FNaniteAssemblyCreateNewParameters & Parameters,const USkeletalMesh * BaseMesh)
```

AST · строки 33–49

```
38 Если (!ValidateValidMeshAndSkeleton(TEXT("BeginNewSkeletalMeshAssemblyBuild"), BaseMesh))
40   Возвращает nullptr
43 Если (USkeletalMesh* TargetMesh = CreateNewMeshForAssemblyBuild<USkeletalMesh>(Parameters, BaseMesh))
45   Возвращает BeginEditSkeletalMeshAssemblyBuild(TargetMesh)
48 Возвращает nullptr
```

<a id="sym-301957"></a>

## UNaniteAssemblySkeletalMeshBuilder::BeginEditSkeletalMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 51 · function

```
UNaniteAssemblySkeletalMeshBuilder * UNaniteAssemblySkeletalMeshBuilder::BeginEditSkeletalMeshAssemblyBuild(USkeletalMesh * TargetMesh)
```

AST · строки 51–65

```
53 Если (!ValidateValidMeshAndSkeleton(TEXT("BeginEditSkeletalMeshAssemblyBuild"), TargetMesh))
55   Возвращает nullptr
58 Объявляет — UNaniteAssemblySkeletalMeshBuilder* Builder = NewObject<UNaniteAssemblySkeletalMeshBuilder>();
59 Если (!Builder->BeginAssemblyBuild(TargetMesh))
61   Возвращает nullptr
64 Возвращает Builder
```

<a id="sym-301958"></a>

## UNaniteAssemblySkeletalMeshBuilder::BeginAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 67 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::BeginAssemblyBuild(USkeletalMesh * InTargetMesh)
```

AST · строки 67–87

```
69 Если (!ValidateBuildStatus(TEXT("BeginSkeletalMeshAssemblyBuild"), false))
71   Возвращает false
73 Если (!ValidateValidMeshAndSkeleton(TEXT("BeginSkeletalMeshAssemblyBuild"), InTargetMesh))
75   Возвращает false
78 Записывает в TargetMesh значение InTargetMesh
81 Перебор — for (const auto& Material : TargetMesh->GetMaterials())
83   Вызывает AddMaterialSlot(Material.MaterialInterface.Get(), 0, Material.MaterialSlotName)
86 Возвращает true
```

<a id="sym-301959"></a>

## UNaniteAssemblySkeletalMeshBuilder::FinishAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 89 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::FinishAssemblyBuild(USkeletalMesh * & OutSkeletalMesh)
```

AST · строки 89–113

```
91 Записывает в OutSkeletalMesh значение TargetMesh
92 Если (!ValidateBuildStatus(TEXT("FinishSkeletalMeshAssemblyBuild"), true))
94   Возвращает false
97 Объявляет — USkeletalMesh::FCommitMeshDescriptionParams Params;
98 Записывает в Params.bMarkPackageDirty значение true
99 Если (!Builder.ApplyToSkeletalMesh(*TargetMesh, Params))
101   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Display, "[FinishSkeletalMeshAssemblyBuild] Assembly build failed. No assembly parts were added.")
103   Возвращает false
106 Записывает в TargetMesh->NaniteSettings.bEnabled значение true
107 Вызывает TargetMesh->PostEditChange()
109 Записывает в TargetMesh значение nullptr
110 Вызывает Reset()
112 Возвращает true
```

<a id="sym-301960"></a>

## UNaniteAssemblySkeletalMeshBuilder::AddAssemblyParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 115 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::AddAssemblyParts(const USkeletalMesh * PartMesh,TArrayView<const FNaniteAssemblySkeletalMeshPartBinding> Bindings,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

AST · строки 115–157

```
121 Если (!ValidateCandidatePartMesh(PartMesh))
123   Возвращает false
126 Если (!ValidateBindings(Bindings))
128   Возвращает false
131 Объявляет — auto [PartIndex, FirstNodeIndex, bNewPart] = AddParts(FSoftObjectPath(PartMesh), Bindings, MaterialMergeOptions);
133 Если (bNewPart)
136   Объявляет — int32 SourceMaterialIndex = 0;
137   Перебор — for (const auto& Material : PartMesh->GetMaterials())
139     Объявляет — TObjectPtr<UMaterialInterface> MaterialInterface = Material.MaterialInterface;
140     Если (MaterialMergeOptions.MaterialOverrides.IsValidIndex(SourceMaterialIndex))
142       Записывает в MaterialInterface значение MaterialMergeOptions.MaterialOverrides[SourceMaterialIndex]
144     Объявляет — const FNaniteAssemblyDataBuilder::FMaterialSlot NewSlot( MaterialInterface, Material.MaterialSlotName, MaterialMergeOptions.MaterialSlotGroup );
149     Объявляет — const int32 MaterialIndex = MergeMaterialSlot(SourceMaterialIndex, NewSlot, MaterialMergeOptions.MergeBehavior);
150     Вызывает Builder.RemapPartMaterial(PartIndex, SourceMaterialIndex, MaterialIndex)
152     Операция — ++SourceMaterialIndex
156 Возвращает true
```

<a id="sym-301961"></a>

## UNaniteAssemblySkeletalMeshBuilder::CreateBindingByBoneName

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 159 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::CreateBindingByBoneName(FNaniteAssemblySkeletalMeshPartBinding & OutBinding,FName BoneName,float Weight,const FTransform & Transform,ENaniteAssemblyNodeTransformSpace TransformSpace)
```

AST · строки 159–172

```
167 Вызывает OutBinding.BoneInfluences.Reset(1)
168 Записывает в OutBinding.Transform значение Transform
169 Записывает в OutBinding.TransformSpace значение TransformSpace
171 Возвращает AddBoneInfluenceByName(OutBinding, BoneName, Weight)
```

<a id="sym-301962"></a>

## UNaniteAssemblySkeletalMeshBuilder::CreateBindingBySocketName

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 174 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::CreateBindingBySocketName(FNaniteAssemblySkeletalMeshPartBinding & OutBinding,FName SocketName,const FTransform & Transform,ENaniteAssemblyNodeTransformSpace TransformSpace)
```

AST · строки 174–204

```
181 Если (!ValidateBuildStatus(TEXT("CreateBindingBySocketName"), true))
183   Возвращает false
186 Вызывает OutBinding.BoneInfluences.Reset(1)
188 Объявляет — FTransform SocketTransform;
189 Объявляет — int32 BoneIndex, SocketIndex;
190 Если (TargetMesh->FindSocketInfo(SocketName, SocketTransform, BoneIndex, SocketIndex))
192   Вызывает OutBinding.BoneInfluences.Add({ BoneIndex, 1.0f })
193   Записывает в OutBinding.Transform значение Transform
194   Записывает в OutBinding.TransformSpace значение TransformSpace
196   Если (TransformSpace == ENaniteAssemblyNodeTransformSpace::BoneRelative)
198     Обновляет OutBinding.Transform операцией *= с SocketTransform
200   Возвращает true
203 Возвращает false
```

<a id="sym-301963"></a>

## UNaniteAssemblySkeletalMeshBuilder::AddBoneInfluenceByName

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 206 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::AddBoneInfluenceByName(FNaniteAssemblySkeletalMeshPartBinding & Binding,FName BoneName,float Weight)
```

AST · строки 206–229

```
212 Если (!ValidateBuildStatus(TEXT("AddBoneInfluenceByName"), true))
214   Возвращает false
217 Вызывает check(TargetMesh->GetSkeleton() != nullptr)
219 Объявляет — const FReferenceSkeleton& RefSkel = TargetMesh->GetSkeleton()->GetReferenceSkeleton();
221 Объявляет — int32 BoneIndex = RefSkel.FindBoneIndex(BoneName);
222 Если (BoneIndex == INDEX_NONE)
224   Возвращает false
227 Вызывает Binding.BoneInfluences.Add( { BoneIndex, Weight })
228 Возвращает true
```

<a id="sym-301964"></a>

## UNaniteAssemblySkeletalMeshBuilder::ValidateBindings

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblySkeletalMeshBuilder.cpp, строка 231 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::ValidateBindings(TArrayView<const FNaniteAssemblySkeletalMeshPartBinding> Bindings) const
```

AST · строки 231–259

```
233 Вызывает check(TargetMesh != nullptr)
234 Вызывает check(TargetMesh->GetSkeleton() != nullptr)
236 Объявляет — const FReferenceSkeleton& RefSkel = TargetMesh->GetSkeleton()->GetReferenceSkeleton();
238 Перебор — for (const auto& Binding : Bindings)
240   Если (Binding.BoneInfluences.Num() == 0)
242     Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[AddAssemblyParts] An invalid binding was encountered with 0 bone influences.")
244     Возвращает false
246   Перебор — for (const auto& BoneInfluence : Binding.BoneInfluences)
248     Если (!RefSkel.IsValidIndex(BoneInfluence.BoneIndex))
250       Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[AddAssemblyParts] Binding with invalid bone index %d encountered.", BoneInfluence.BoneIndex)
253       Возвращает false
258 Возвращает true
```

<a id="sym-301965"></a>

## UNaniteAssemblyStaticMeshBuilder::UNaniteAssemblyStaticMeshBuilder

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyStaticMeshBuilder.cpp, строка 9 · function

```
UNaniteAssemblyStaticMeshBuilder::UNaniteAssemblyStaticMeshBuilder(const FObjectInitializer & Initializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(Initializer)
11 Пустое тело функции.
```

<a id="sym-301966"></a>

## UNaniteAssemblyStaticMeshBuilder::BeginNewStaticMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyStaticMeshBuilder.cpp, строка 14 · function

```
UNaniteAssemblyStaticMeshBuilder * UNaniteAssemblyStaticMeshBuilder::BeginNewStaticMeshAssemblyBuild(const FNaniteAssemblyCreateNewParameters & Parameters)
```

AST · строки 14–24

```
18 Если (UStaticMesh* TargetMesh = CreateNewMeshForAssemblyBuild<UStaticMesh>(Parameters))
20   Возвращает BeginEditStaticMeshAssemblyBuild(TargetMesh)
23 Возвращает nullptr
```

<a id="sym-301967"></a>

## UNaniteAssemblyStaticMeshBuilder::BeginEditStaticMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyStaticMeshBuilder.cpp, строка 26 · function

```
UNaniteAssemblyStaticMeshBuilder * UNaniteAssemblyStaticMeshBuilder::BeginEditStaticMeshAssemblyBuild(UStaticMesh * TargetMesh)
```

AST · строки 26–42

```
28 Если (TargetMesh == nullptr)
30   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[BeginEditStaticMeshAssemblyBuild] Target Static Mesh is not valid.")
32   Возвращает nullptr
35 Объявляет — UNaniteAssemblyStaticMeshBuilder* Builder = NewObject<UNaniteAssemblyStaticMeshBuilder>();
36 Если (!Builder->BeginAssemblyBuild(TargetMesh))
38   Возвращает nullptr
41 Возвращает Builder
```

<a id="sym-301968"></a>

## UNaniteAssemblyStaticMeshBuilder::BeginAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyStaticMeshBuilder.cpp, строка 44 · function

```
bool UNaniteAssemblyStaticMeshBuilder::BeginAssemblyBuild(UStaticMesh * InTargetMesh)
```

AST · строки 44–62

```
46 Вызывает check(InTargetMesh != nullptr)
48 Если (!ValidateBuildStatus(TEXT("BeginStaticMeshAssemblyBuild"), false))
50   Возвращает false
53 Записывает в TargetMesh значение InTargetMesh
56 Перебор — for (const auto& Material : TargetMesh->GetStaticMaterials())
58   Вызывает AddMaterialSlot(Material.MaterialInterface.Get(), 0, Material.MaterialSlotName)
61 Возвращает true
```

<a id="sym-301969"></a>

## UNaniteAssemblyStaticMeshBuilder::FinishAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyStaticMeshBuilder.cpp, строка 64 · function

```
bool UNaniteAssemblyStaticMeshBuilder::FinishAssemblyBuild(UStaticMesh * & OutStaticMesh)
```

AST · строки 64–88

```
66 Записывает в OutStaticMesh значение TargetMesh
67 Если (!ValidateBuildStatus(TEXT("FinishStaticMeshAssemblyBuild"), true))
69   Возвращает false
72 Объявляет — UStaticMesh::FCommitMeshDescriptionParams Params;
73 Записывает в Params.bMarkPackageDirty значение true
74 Если (!Builder.ApplyToStaticMesh(*TargetMesh, Params))
76   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Display, "[FinishAssemblyBuild] Assembly build failed. No assembly parts were added.")
78   Возвращает false
81 Записывает в TargetMesh->GetNaniteSettings().bEnabled значение true
82 Вызывает TargetMesh->PostEditChange()
84 Записывает в TargetMesh значение nullptr
85 Вызывает Reset()
87 Возвращает true
```

<a id="sym-301970"></a>

## UNaniteAssemblyStaticMeshBuilder::AddAssemblyParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyStaticMeshBuilder.cpp, строка 90 · function

```
bool UNaniteAssemblyStaticMeshBuilder::AddAssemblyParts(const UStaticMesh * PartMesh,TArrayView<const FTransform> LocalTransforms,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

AST · строки 90–127

```
96 Если (!ValidateCandidatePartMesh(PartMesh))
98   Возвращает false
101 Объявляет — auto [PartIndex, FirstNodeIndex, bNewPart] = AddParts(FSoftObjectPath(PartMesh), LocalTransforms, MaterialMergeOptions);
103 Если (bNewPart)
106   Объявляет — int32 SourceMaterialIndex = 0;
107   Перебор — for (const auto& Material : PartMesh->GetStaticMaterials())
109     Объявляет — TObjectPtr<UMaterialInterface> MaterialInterface = Material.MaterialInterface;
110     Если (MaterialMergeOptions.MaterialOverrides.IsValidIndex(SourceMaterialIndex))
112       Записывает в MaterialInterface значение MaterialMergeOptions.MaterialOverrides[SourceMaterialIndex]
114     Объявляет — const FNaniteAssemblyDataBuilder::FMaterialSlot NewSlot( MaterialInterface, Material.MaterialSlotName, MaterialMergeOptions.MaterialSlotGroup );
119     Объявляет — const int32 MaterialIndex = MergeMaterialSlot(SourceMaterialIndex, NewSlot, MaterialMergeOptions.MergeBehavior);
120     Вызывает Builder.RemapPartMaterial(PartIndex, SourceMaterialIndex, MaterialIndex)
122     Операция — ++SourceMaterialIndex
126 Возвращает true
```

<a id="sym-301971"></a>

## UNaniteAssemblyStaticMeshBuilder::AddAssemblyPartsFromComponent

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Private/NaniteAssemblyStaticMeshBuilder.cpp, строка 129 · function

```
bool UNaniteAssemblyStaticMeshBuilder::AddAssemblyPartsFromComponent(const UStaticMeshComponent * PartComponent,const FTransform & OriginTransform,const USceneComponent * OriginObject,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

AST · строки 129–191

```
136 Объявляет — UStaticMesh* PartMesh = PartComponent->GetStaticMesh();
137 Если (!ValidateCandidatePartMesh(PartMesh))
139   Возвращает false
142 Объявляет — TArray<FTransform, TInlineAllocator<1>> LocalTransforms;
143 Если (const UInstancedStaticMeshComponent* ISM = Cast<UInstancedStaticMeshComponent>(PartComponent))
145   Цикл — for (int32 i = 0; i < ISM->GetInstanceCount(); ++i)
147     Вызывает ISM->GetInstanceTransform(i, LocalTransforms.AddDefaulted_GetRef(), true)
150 Иначе
152   Вызывает LocalTransforms.Add(PartComponent->GetComponentToWorld())
155 Объявляет — FTransform ParentTransform = OriginTransform;
156 Если (OriginObject)
158   Обновляет ParentTransform операцией *= с OriginObject->GetComponentToWorld()
161 Перебор — for (auto& Transform : LocalTransforms)
163   Вызывает Transform.SetToRelativeTransform(ParentTransform)
166 Объявляет — auto [PartIndex, FirstNodeIndex, bNewPart] = AddParts(FSoftObjectPath(PartMesh), LocalTransforms, MaterialMergeOptions);
168 Если (bNewPart)
171   Объявляет — TArray<UMaterialInterface*> Materials = PartComponent->GetMaterials();
172   Объявляет — TArray<FName> MaterialSlotNames = PartComponent->GetMaterialSlotNames();
173   Цикл — for (int32 SourceMaterialIndex = 0; SourceMaterialIndex < Materials.Num(); ++SourceMaterialIndex)
175     Объявляет — TObjectPtr<UMaterialInterface> MaterialInterface = Materials[SourceMaterialIndex];
176     Если (MaterialMergeOptions.MaterialOverrides.IsValidIndex(SourceMaterialIndex))
178       Записывает в MaterialInterface значение MaterialMergeOptions.MaterialOverrides[SourceMaterialIndex]
180     Объявляет — const FNaniteAssemblyDataBuilder::FMaterialSlot NewSlot( MaterialInterface, MaterialSlotNames[SourceMaterialIndex], MaterialMergeOptions.MaterialSlotGroup );
185     Объявляет — const int32 MaterialIndex = MergeMaterialSlot(SourceMaterialIndex, NewSlot, MaterialMergeOptions.MergeBehavior);
186     Вызывает Builder.RemapPartMaterial(PartIndex, SourceMaterialIndex, MaterialIndex)
190 Возвращает true
```

<a id="sym-301972"></a>

## FNaniteAssemblyMaterialMergeOptions::operator ==

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 47 · function

```
bool FNaniteAssemblyMaterialMergeOptions::operator ==(const FNaniteAssemblyMaterialMergeOptions & Other)
```

AST · строки 47–52

```
49 Возвращает MaterialSlotGroup == Other.MaterialSlotGroup && MergeBehavior == Other.MergeBehavior && MaterialOverrides == Other.MaterialOverrides
```

<a id="sym-301973"></a>

## UNaniteAssemblyBuilder::UNaniteAssemblyBuilder

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 100 · prototype

```
UNaniteAssemblyBuilder::UNaniteAssemblyBuilder(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0302.md#sym-301938)

<a id="sym-301974"></a>

## UNaniteAssemblyBuilder::GetTargetMeshObject

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 105 · function

```
UObject * UNaniteAssemblyBuilder::GetTargetMeshObject() const
```

Границы Ctags · строки 105–109

```
109 Возвращает GetTargetMeshObject() != nullptr
```

<a id="sym-301975"></a>

## UNaniteAssemblyBuilder::AddMaterialSlotGroup

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 116 · function

```
int32 UNaniteAssemblyBuilder::AddMaterialSlotGroup()
```

Возвращает результат Builder.AddMaterialSlotGroup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает Builder.AddMaterialSlotGroup()
```

<a id="sym-301976"></a>

## UNaniteAssemblyBuilder::AddMaterialSlot

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 123 · prototype

```
int32 UNaniteAssemblyBuilder::AddMaterialSlot(UMaterialInterface * Material,int32 MaterialSlotGroup=0,FName SlotName=NAME_None)
```

[Разбор связанной реализации](symbols-0302.md#sym-301939)

Комментарий исходника

```
Creates a material slot in the specified material slot group with a given material. If the slot name
provided is "None", the resulting material slot will take the name of the material.
```

<a id="sym-301977"></a>

## UNaniteAssemblyBuilder::Reset

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 133 · prototype

```
void UNaniteAssemblyBuilder::Reset()
```

[Разбор связанной реализации](symbols-0302.md#sym-301940)

<a id="sym-301978"></a>

## UNaniteAssemblyBuilder::FindOrAddPartMesh

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 135 · prototype

```
FAddPartsResult UNaniteAssemblyBuilder::FindOrAddPartMesh(FSoftObjectPath MeshObjectPath,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

[Разбор связанной реализации](symbols-0302.md#sym-301941)

<a id="sym-301979"></a>

## UNaniteAssemblyBuilder::AddParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 137 · prototype

```
FAddPartsResult UNaniteAssemblyBuilder::AddParts(FSoftObjectPath MeshObjectPath,TArrayView<const FTransform> LocalTransforms,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

[Разбор связанной реализации](symbols-0302.md#sym-301942)

<a id="sym-301980"></a>

## UNaniteAssemblyBuilder::AddParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 143 · prototype

```
FAddPartsResult UNaniteAssemblyBuilder::AddParts(FSoftObjectPath MeshObjectPath,TArrayView<const FNaniteAssemblySkeletalMeshPartBinding> Bindings,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions)
```

[Разбор связанной реализации](symbols-0302.md#sym-301943)

<a id="sym-301981"></a>

## UNaniteAssemblyBuilder::MergeMaterialSlot

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 149 · prototype

```
int32 UNaniteAssemblyBuilder::MergeMaterialSlot(int32 SourceSlotIndex,const FNaniteAssemblyDataBuilder::FMaterialSlot & Slot,ENaniteAssemblyPartMaterialMerge MergeOption)
```

[Разбор связанной реализации](symbols-0302.md#sym-301944)

<a id="sym-301982"></a>

## UNaniteAssemblyBuilder::ValidateBuildStatus

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 155 · prototype

```
bool UNaniteAssemblyBuilder::ValidateBuildStatus(const TCHAR * Label,bool bExpectedIsBuilding) const
```

[Разбор связанной реализации](symbols-0302.md#sym-301947)

<a id="sym-301983"></a>

## UNaniteAssemblyBuilder::ValidateCandidatePartMesh

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 157 · prototype

```
bool UNaniteAssemblyBuilder::ValidateCandidatePartMesh(const TMesh * Mesh) const
```

[Разбор связанной реализации](symbols-0302.md#sym-301986)

<a id="sym-301984"></a>

## UNaniteAssemblyBuilder::CreateNewMeshForAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 159 · prototype

```
UObject * UNaniteAssemblyBuilder::CreateNewMeshForAssemblyBuild(const FNaniteAssemblyCreateNewParameters & Parameters,const UClass * Class,const UObject * ObjectToDuplicate=nullptr)
```

[Разбор связанной реализации](symbols-0302.md#sym-301948)

<a id="sym-301985"></a>

## UNaniteAssemblyBuilder::CreateNewMeshForAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 165 · function

```
TMesh * UNaniteAssemblyBuilder::CreateNewMeshForAssemblyBuild(const FNaniteAssemblyCreateNewParameters & Parameters,const TMesh * ObjectToDuplicate=nullptr)
```

AST · строки 165–171

```
170 Возвращает CastChecked<TMesh>(CreateNewMeshForAssemblyBuild(Parameters, TMesh::StaticClass(), ObjectToDuplicate), ECastCheckedType::NullAllowed)
```

<a id="sym-301986"></a>

## UNaniteAssemblyBuilder::ValidateCandidatePartMesh

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyBuilder.h, строка 180 · function

```
bool UNaniteAssemblyBuilder::ValidateCandidatePartMesh(const TMesh * PartMesh) const
```

AST · строки 180–210

```
182 Если (!ValidateBuildStatus(TEXT("AddAssemblyParts"), true))
184   Возвращает false
187 Если (PartMesh == nullptr)
189   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[AddAssemblyParts] Part mesh is not valid.")
191   Возвращает false
194 Если (PartMesh == GetTargetMeshObject())
196   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[AddAssemblyParts] Adding target mesh as a part not supported.")
198   Возвращает false
201 Если (PartMesh->IsNaniteAssembly())
203   Вызывает UE_LOGF(LogNaniteAssemblyBuilder, Error, "[AddAssemblyParts] Adding Nanite Assembly mesh as a part not currently supported. Part Mesh: %ls", *PartMesh->GetPathName())
206   Возвращает false
209 Возвращает true
```

<a id="sym-301987"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyEditorUtilsModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNaniteAssemblyBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-301988"></a>

## FNaniteAssemblyEditorUtilsModule::StartupModule

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyEditorUtilsModule.h, строка 15 · prototype

```
void FNaniteAssemblyEditorUtilsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0302.md#sym-301950)

<a id="sym-301989"></a>

## FNaniteAssemblyEditorUtilsModule::ShutdownModule

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyEditorUtilsModule.h, строка 16 · prototype

```
void FNaniteAssemblyEditorUtilsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0302.md#sym-301951)

<a id="sym-301990"></a>

## FNaniteAssemblyEditorUtilsModule::GetModule

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblyEditorUtilsModule.h, строка 18 · prototype

```
FNaniteAssemblyEditorUtilsModule & FNaniteAssemblyEditorUtilsModule::GetModule()
```

[Разбор связанной реализации](symbols-0302.md#sym-301952)

<a id="sym-301991"></a>

## UNaniteAssemblySkeletalMeshBuilder::UNaniteAssemblySkeletalMeshBuilder

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 19 · prototype

```
UNaniteAssemblySkeletalMeshBuilder::UNaniteAssemblySkeletalMeshBuilder(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0302.md#sym-301955)

<a id="sym-301992"></a>

## UNaniteAssemblySkeletalMeshBuilder::GetTargetMeshObject

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 21 · function

```
UObject * UNaniteAssemblySkeletalMeshBuilder::GetTargetMeshObject() const
```

AST · строки 21–21

```
21 Возвращает TargetMesh
```

<a id="sym-301993"></a>

## UNaniteAssemblySkeletalMeshBuilder::BeginNewSkeletalMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 28 · prototype

```
UNaniteAssemblySkeletalMeshBuilder * UNaniteAssemblySkeletalMeshBuilder::BeginNewSkeletalMeshAssemblyBuild(const FNaniteAssemblyCreateNewParameters & Parameters,const USkeletalMesh * BaseMesh)
```

[Разбор связанной реализации](symbols-0302.md#sym-301956)

Комментарий исходника

```
Creates a Nanite Assembly Skeletal Mesh builder to generate a new Skeletal Mesh asset. Requires a base mesh with a valid
skeleton to be duplicated for the base mesh.
```

<a id="sym-301994"></a>

## UNaniteAssemblySkeletalMeshBuilder::BeginEditSkeletalMeshAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 38 · prototype

```
UNaniteAssemblySkeletalMeshBuilder * UNaniteAssemblySkeletalMeshBuilder::BeginEditSkeletalMeshAssemblyBuild(USkeletalMesh * BaseMesh)
```

[Разбор связанной реализации](symbols-0302.md#sym-301957)

Комментарий исходника

```
Creates a Nanite Assembly Skeletal Mesh builder to add assembly parts to the specified Skeletal Mesh, or overwrite its
assembly parts if it is an existing Nanite Assembly mesh.
```

<a id="sym-301995"></a>

## UNaniteAssemblySkeletalMeshBuilder::BeginAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 40 · prototype

```
bool UNaniteAssemblySkeletalMeshBuilder::BeginAssemblyBuild(USkeletalMesh * InTargetMesh)
```

[Разбор связанной реализации](symbols-0302.md#sym-301958)

<a id="sym-301996"></a>

## UNaniteAssemblySkeletalMeshBuilder::FinishAssemblyBuild

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 44 · prototype

```
bool UNaniteAssemblySkeletalMeshBuilder::FinishAssemblyBuild(USkeletalMesh * & OutSkeletalMesh)
```

[Разбор связанной реализации](symbols-0302.md#sym-301959)

Комментарий исходника

```
Finalizes the assembly build and returns the finished assembly mesh.
```

<a id="sym-301997"></a>

## UNaniteAssemblySkeletalMeshBuilder::AddAssemblyParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 46 · prototype

```
bool UNaniteAssemblySkeletalMeshBuilder::AddAssemblyParts(const USkeletalMesh * PartMesh,TArrayView<const FNaniteAssemblySkeletalMeshPartBinding> Bindings,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions=FNaniteAssemblyMaterialMergeOptions ())
```

[Разбор связанной реализации](symbols-0302.md#sym-301960)

<a id="sym-301998"></a>

## UNaniteAssemblySkeletalMeshBuilder::AddAssemblyParts

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 54 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::AddAssemblyParts(const USkeletalMesh * PartMesh,const TArray<FNaniteAssemblySkeletalMeshPartBinding> & Bindings,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions=FNaniteAssemblyMaterialMergeOptions ())
```

AST · строки 54–61

```
60 Возвращает AddAssemblyParts(PartMesh, TArrayView<const FNaniteAssemblySkeletalMeshPartBinding>(Bindings), MaterialMergeOptions)
```

<a id="sym-301999"></a>

## UNaniteAssemblySkeletalMeshBuilder::AddAssemblyPart

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 65 · function

```
bool UNaniteAssemblySkeletalMeshBuilder::AddAssemblyPart(const USkeletalMesh * PartMesh,const FNaniteAssemblySkeletalMeshPartBinding & Binding,const FNaniteAssemblyMaterialMergeOptions & MaterialMergeOptions=FNaniteAssemblyMaterialMergeOptions ())
```

AST · строки 65–72

```
71 Возвращает AddAssemblyParts(PartMesh, MakeConstArrayView(&Binding, 1), MaterialMergeOptions)
```

<a id="sym-302000"></a>

## UNaniteAssemblySkeletalMeshBuilder::CreateBindingByBoneName

Plugins/Experimental/NaniteAssemblyEditorUtils/Source/NaniteAssemblyEditorUtils/Public/NaniteAssemblySkeletalMeshBuilder.h, строка 79 · prototype

```
bool UNaniteAssemblySkeletalMeshBuilder::CreateBindingByBoneName(FNaniteAssemblySkeletalMeshPartBinding & OutBinding,FName BoneName,float Weight=1.0f,const FTransform & Transform=FTransform (),ENaniteAssemblyNodeTransformSpace TransformSpace=ENaniteAssemblyNodeTransformSpace::BoneRelative)
```

[Разбор связанной реализации](symbols-0302.md#sym-301961)

Комментарий исходника

```
Attempts to create a new skeletal mesh part binding from the specified bone's name. For multiple bone influence, use
`AddBoneInfluenceByName` for each additional bone.
```

