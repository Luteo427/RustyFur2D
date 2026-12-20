# Записи 814001–815000

[По модулям](README.md) · [Предыдущий том](symbols-0814.md) · [Следующий том](symbols-0816.md)

<a id="sym-814001"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 873 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178602()
```

Лямбда AST · строки 873–890

```
872 Захват лямбды — [this]
874 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("B1"));
875 Вызывает Element->Press(EKeys::LeftShift)
876 Вызывает Element->Press(EKeys::LeftControl)
877 Вызывает Element->Press(EKeys::LeftAlt)
878 Вызывает Element->Press(EKeys::RightShift)
879 Вызывает Element->Press(EKeys::RightControl)
880 Вызывает Element->Press(EKeys::RightAlt)
882 Объявляет — FModifierKeysState ModifierKeys = Driver->GetModifierKeys();
883 Вызывает TEST_TRUE(ModifierKeys.IsLeftShiftDown())
884 Вызывает TEST_TRUE(ModifierKeys.IsLeftControlDown())
885 Вызывает TEST_TRUE(ModifierKeys.IsLeftAltDown())
886 Вызывает TEST_TRUE(ModifierKeys.IsRightShiftDown())
887 Вызывает TEST_TRUE(ModifierKeys.IsRightControlDown())
888 Вызывает TEST_TRUE(ModifierKeys.IsRightAltDown())
889 Вызывает TEST_TRUE(Element->HasFocusedDescendants())
```

<a id="sym-814002"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 893 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178702()
```

Лямбда AST · строки 893–915

```
892 Захват лямбды — [this]
894 Объявляет — FDriverElementRef D1 = Driver->FindElement(By::Id("D1"));
895 Вызывает D1->Type(TEXT("12aBc34"))
896 Вызывает D1->Type(EKeys::Home)
897 Вызывает D1->Type(EKeys::Right)
898 Вызывает D1->Type(EKeys::Right)
899 Вызывает D1->Press(EKeys::LeftShift)
900 Вызывает D1->Type(EKeys::Right)
901 Вызывает D1->Type(EKeys::Right)
902 Вызывает D1->Type(EKeys::Right)
903 Вызывает D1->Release(EKeys::LeftShift)
904 Вызывает D1->TypeChord(EKeys::LeftControl, EKeys::X)
905 Вызывает TEST_TRUE(D1->HasFocusedDescendants())
906 Вызывает D1->TypeChord(EKeys::LeftShift, EKeys::Tab)
908 Объявляет — FDriverElementRef C2 = Driver->FindElement(By::Id("C2"));
909 Вызывает C2->TypeChord(EKeys::LeftControl, EKeys::V)
910 Вызывает TEST_TRUE(C2->HasFocusedDescendants())
912 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("1234"))
913 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("aBc"))
914 Вызывает TEST_TRUE(C2->HasFocusedDescendants())
```

<a id="sym-814003"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 918 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178802()
```

Лямбда AST · строки 918–930

```
917 Захват лямбды — [this]
919 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("C2"));
920 Вызывает Element->Press(EKeys::A)
921 Вызывает Element->Release(EKeys::A)
923 Вызывает Element->Press(EKeys::One)
924 Вызывает Element->Release(EKeys::One)
926 Вызывает Element->Press(TEXT('\x00E6'))
927 Вызывает Element->Release(TEXT('\x00E6'))
929 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6"))
```

<a id="sym-814004"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 933 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178502::__anon059a48178902()
```

Лямбда AST · строки 933–939

```
932 Захват лямбды — [this]
934 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyD"));
935 Вызывает Element->Press(EMouseButtons::Left)
936 Вызывает Element->Release(EMouseButtons::Left)
938 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D"))
```

<a id="sym-814005"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 943 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178a02()
```

Лямбда AST · строки 943–989

```
942 Захват лямбды — [this]
944 Вызывает It("should focus the element and simulate a key up event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Press(EKeys::LeftShift); Element->Press(EKeys::LeftControl); Element->Press(EKeys::LeftAlt); Element->Press(EKeys::RightShift); Element->Press(EKeys::RightControl); Element->Press(EKeys::RightAlt); Element->Release(EKeys::LeftShift); Element->Release(EKeys::LeftControl); Element->Release(EKeys::LeftAlt); Element->Release(EKeys::RightShift); Element->Release(EKeys::RightControl); Element->Release(EKeys::RightAlt); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_FALSE(ModifierKeys.IsLeftShiftDown()); TEST_FALSE(ModifierKeys.IsLeftControlDown()); TEST_FALSE(ModifierKeys.IsLeftAltDown()); TEST_FALSE(ModifierKeys.IsRightShiftDown()); TEST_FALSE(ModifierKeys.IsRightControlDown()); TEST_FALSE(ModifierKeys.IsRightAltDown()); Element->Press(EKeys::A); Element->Release(EKeys::A); Element->Press(EKeys::One); Element->Release(EKeys::One); Element->Press(TEXT('\x00E6')); Element->Release(TEXT('\x00E6')); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); })
981 Вызывает It("should focus the element and also simulate a mouse up at the cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Press(EMouseButtons::Left); Element->Release(EMouseButtons::Left); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D")); })
```

<a id="sym-814006"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178a02::__anon059a48178b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 945 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178a02::__anon059a48178b02()
```

Лямбда AST · строки 945–979

```
944 Захват лямбды — [this]
946 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("C2"));
947 Вызывает Element->Press(EKeys::LeftShift)
948 Вызывает Element->Press(EKeys::LeftControl)
949 Вызывает Element->Press(EKeys::LeftAlt)
950 Вызывает Element->Press(EKeys::RightShift)
951 Вызывает Element->Press(EKeys::RightControl)
952 Вызывает Element->Press(EKeys::RightAlt)
954 Вызывает Element->Release(EKeys::LeftShift)
955 Вызывает Element->Release(EKeys::LeftControl)
956 Вызывает Element->Release(EKeys::LeftAlt)
957 Вызывает Element->Release(EKeys::RightShift)
958 Вызывает Element->Release(EKeys::RightControl)
959 Вызывает Element->Release(EKeys::RightAlt)
961 Объявляет — FModifierKeysState ModifierKeys = Driver->GetModifierKeys();
962 Вызывает TEST_FALSE(ModifierKeys.IsLeftShiftDown())
963 Вызывает TEST_FALSE(ModifierKeys.IsLeftControlDown())
964 Вызывает TEST_FALSE(ModifierKeys.IsLeftAltDown())
965 Вызывает TEST_FALSE(ModifierKeys.IsRightShiftDown())
966 Вызывает TEST_FALSE(ModifierKeys.IsRightControlDown())
967 Вызывает TEST_FALSE(ModifierKeys.IsRightAltDown())
969 Вызывает Element->Press(EKeys::A)
970 Вызывает Element->Release(EKeys::A)
972 Вызывает Element->Press(EKeys::One)
973 Вызывает Element->Release(EKeys::One)
975 Вызывает Element->Press(TEXT('\x00E6'))
976 Вызывает Element->Release(TEXT('\x00E6'))
978 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6"))
```

<a id="sym-814007"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178a02::__anon059a48178c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 982 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178a02::__anon059a48178c02()
```

Лямбда AST · строки 982–988

```
981 Захват лямбды — [this]
983 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyD"));
984 Вызывает Element->Press(EMouseButtons::Left)
985 Вызывает Element->Release(EMouseButtons::Left)
987 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("D"))
```

<a id="sym-814008"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 992 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178d02()
```

Лямбда AST · строки 992–1000

```
991 Захват лямбды — [this]
993 Вызывает It("should change the default user focus to the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Focus(); TEST_TRUE(Element->IsFocused()); })
```

<a id="sym-814009"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178d02::__anon059a48178e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 994 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178d02::__anon059a48178e02()
```

Лямбда AST · строки 994–999

```
993 Захват лямбды — [this]
995 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyF"));
996 Вызывает Element->Focus()
998 Вызывает TEST_TRUE(Element->IsFocused())
```

<a id="sym-814010"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1003 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02()
```

Лямбда AST · строки 1003–1018

```
1002 Захват лямбды — [this]
1004 Вызывает It("should return true if the element is a SWidget that can be focused", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("C2"))->CanFocus()); })
1009 Вызывает It("should return false if the element is a SWidget that can not be focused", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("Suite"))->CanFocus()); })
1014 Вызывает It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->CanFocus()); })
```

<a id="sym-814011"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02::__anon059a48179002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1005 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02::__anon059a48179002()
```

Лямбда AST · строки 1005–1007

```
1004 Захват лямбды — [this]
1006 Вызывает TEST_TRUE(Driver->FindElement(By::Id("C2"))->CanFocus())
```

<a id="sym-814012"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02::__anon059a48179102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1010 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02::__anon059a48179102()
```

Лямбда AST · строки 1010–1012

```
1009 Захват лямбды — [this]
1011 Вызывает TEST_FALSE(Driver->FindElement(By::Id("Suite"))->CanFocus())
```

<a id="sym-814013"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02::__anon059a48179202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1015 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48178f02::__anon059a48179202()
```

Лямбда AST · строки 1015–1017

```
1014 Захват лямбды — [this]
1016 Вызывает TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->CanFocus())
```

<a id="sym-814014"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1021 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302()
```

Лямбда AST · строки 1021–1038

```
1020 Захват лямбды — [this]
1022 Вызывает It("should return true if the element is a SWidget that is currently the users focus", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("KeyC"))->Focus(); TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsFocused()); })
1028 Вызывает It("should return false if the element is a SWidget that is not currently the users focus", EAsyncExecution::ThreadPool, [this]() { Driver->FindElement(By::Id("C2"))->Focus(); TEST_FALSE(Driver->FindElement(By::Id("Suite"))->IsFocused()); })
1034 Вызывает It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsFocused()); })
```

<a id="sym-814015"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302::__anon059a48179402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1023 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302::__anon059a48179402()
```

Лямбда AST · строки 1023–1026

```
1022 Захват лямбды — [this]
1024 Вызывает Driver->FindElement(By::Id("KeyC"))->Focus()
1025 Вызывает TEST_TRUE(Driver->FindElement(By::Id("KeyC"))->IsFocused())
```

<a id="sym-814016"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302::__anon059a48179502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1029 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302::__anon059a48179502()
```

Лямбда AST · строки 1029–1032

```
1028 Захват лямбды — [this]
1030 Вызывает Driver->FindElement(By::Id("C2"))->Focus()
1031 Вызывает TEST_FALSE(Driver->FindElement(By::Id("Suite"))->IsFocused())
```

<a id="sym-814017"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302::__anon059a48179602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1035 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179302::__anon059a48179602()
```

Лямбда AST · строки 1035–1037

```
1034 Захват лямбды — [this]
1036 Вызывает TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsFocused())
```

<a id="sym-814018"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1041 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179702()
```

Лямбда AST · строки 1041–1051

```
1040 Захват лямбды — [this]
1042 Вызывает It("should return true if the element can locate a matching SWidget", EAsyncExecution::ThreadPool, [this]() { TEST_TRUE(Driver->FindElement(By::Id("Piano"))->Exists()); })
1047 Вызывает It("should return false if the element can not locate a matching SWidget", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->Exists()); })
```

<a id="sym-814019"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179702::__anon059a48179802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1043 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179702::__anon059a48179802()
```

Лямбда AST · строки 1043–1045

```
1042 Захват лямбды — [this]
1044 Вызывает TEST_TRUE(Driver->FindElement(By::Id("Piano"))->Exists())
```

<a id="sym-814020"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179702::__anon059a48179902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1048 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179702::__anon059a48179902()
```

Лямбда AST · строки 1048–1050

```
1047 Захват лямбды — [this]
1049 Вызывает TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->Exists())
```

<a id="sym-814021"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1054 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02()
```

Лямбда AST · строки 1054–1072

```
1053 Захват лямбды — [this]
1055 Вызывает It("should return true if the element is currently visible in the SWidget DOM being displayed", EAsyncExecution::ThreadPool, [this]() { Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_TRUE(Driver->FindElement(By::Id("Piano"))->IsVisible()); })
1061 Вызывает It("should return false if the element is not currently visible in the SWidget DOM being displayed", EAsyncExecution::ThreadPool, [this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Hidden); Driver->Wait(Until::ElementIsHidden(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_FALSE(Driver->FindElement(By::Id("Piano"))->IsVisible()); })
1068 Вызывает It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsVisible()); })
```

<a id="sym-814022"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02::__anon059a48179b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1056 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02::__anon059a48179b02()
```

Лямбда AST · строки 1056–1059

```
1055 Захват лямбды — [this]
1057 Вызывает Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1)))
1058 Вызывает TEST_TRUE(Driver->FindElement(By::Id("Piano"))->IsVisible())
```

<a id="sym-814023"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02::__anon059a48179c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1062 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02::__anon059a48179c02()
```

Лямбда AST · строки 1062–1066

```
1061 Захват лямбды — [this]
1063 Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Hidden)
1064 Вызывает Driver->Wait(Until::ElementIsHidden(By::Id("Piano"), FWaitTimeout::InSeconds(1)))
1065 Вызывает TEST_FALSE(Driver->FindElement(By::Id("Piano"))->IsVisible())
```

<a id="sym-814024"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02::__anon059a48179d02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1069 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179a02::__anon059a48179d02()
```

Лямбда AST · строки 1069–1071

```
1068 Захват лямбды — [this]
1070 Вызывает TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsVisible())
```

<a id="sym-814025"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1075 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02()
```

Лямбда AST · строки 1075–1093

```
1074 Захват лямбды — [this]
1076 Вызывает It("should return true if the element is a currently enabled SWidget", EAsyncExecution::ThreadPool, [this]() { Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1))); TEST_TRUE(Driver->FindElement(By::Id("KeyB"))->IsInteractable()); })
1082 Вызывает It("should return false if the element is a currently not enabled SWidget", EAsyncExecution::ThreadPool, [this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5)); Driver->FindElement(By::Id("KeyB"))->Click(); TEST_FALSE(Driver->FindElement(By::Id("KeyB"))->IsInteractable()); })
1089 Вызывает It("should return false if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsInteractable()); })
```

<a id="sym-814026"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02::__anon059a48179f02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1077 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02::__anon059a48179f02()
```

Лямбда AST · строки 1077–1080

```
1076 Захват лямбды — [this]
1078 Вызывает Driver->Wait(Until::ElementIsVisible(By::Id("Piano"), FWaitTimeout::InSeconds(1)))
1079 Вызывает TEST_TRUE(Driver->FindElement(By::Id("KeyB"))->IsInteractable())
```

<a id="sym-814027"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02::__anon059a4817a002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1083 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02::__anon059a4817a002()
```

Лямбда AST · строки 1083–1087

```
1082 Захват лямбды — [this]
1084 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5))
1085 Вызывает Driver->FindElement(By::Id("KeyB"))->Click()
1086 Вызывает TEST_FALSE(Driver->FindElement(By::Id("KeyB"))->IsInteractable())
```

<a id="sym-814028"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02::__anon059a4817a102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1090 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a48179e02::__anon059a4817a102()
```

Лямбда AST · строки 1090–1092

```
1089 Захват лямбды — [this]
1091 Вызывает TEST_FALSE(Driver->FindElement(By::Id("NotDefined"))->IsInteractable())
```

<a id="sym-814029"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1096 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202()
```

Лямбда AST · строки 1096–1125

```
1095 Захват лямбды — [this]
1097 Вызывает LatentIt("should return the absolute screen space position of the SWidget element", EAsyncExecution::ThreadPool, [this](const FDoneDelegate& Done) { FVector2D ElementPosition = Driver->FindElement(By::Id("KeyF"))->GetAbsolutePosition(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementPosition, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementPosition, FVector2D(WidgetPath.Widgets.Last().Geometry.LocalToAbsolute(FVector2f::ZeroVector))); } Done.Execute(); } ); })
1121 Вызывает It("should return a ZeroVector if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetAbsolutePosition(), FVector2D::ZeroVector); })
```

<a id="sym-814030"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202::__anon059a4817a302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1098 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202::__anon059a4817a302(const FDoneDelegate& Done)
```

Лямбда AST · строки 1098–1119

```
1097 Захват лямбды — [this]
1099 Объявляет — FVector2D ElementPosition = Driver->FindElement(By::Id("KeyF"))->GetAbsolutePosition();
1101 Объявляет — TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32);
1102 Объявляет — TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker;
1104 Вызывает AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementPosition, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementPosition, FVector2D(WidgetPath.Widgets.Last().Geometry.LocalToAbsolute(FVector2f::ZeroVector))); } Done.Execute(); } )
```

<a id="sym-814031"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202::__anon059a4817a302::__anon059a4817a402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1107 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202::__anon059a4817a302::__anon059a4817a402()
```

Лямбда AST · строки 1107–1117

```
1106 Захват лямбды — [this, WeakExistenceChecker, ElementPosition, Done]
1108 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin();
1109 Если (ExistenceChecker.IsValid())
1111   Объявляет — FWidgetPath WidgetPath;
1112   Вызывает FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath)
1114   Вызывает TEST_EQUAL(ElementPosition, FVector2D(WidgetPath.Widgets.Last().Geometry.LocalToAbsolute(FVector2f::ZeroVector)))
1116 Вызывает Done.Execute()
```

<a id="sym-814032"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202::__anon059a4817a502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1122 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a202::__anon059a4817a502()
```

Лямбда AST · строки 1122–1124

```
1121 Захват лямбды — [this]
1123 Вызывает TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetAbsolutePosition(), FVector2D::ZeroVector)
```

<a id="sym-814033"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1128 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602()
```

Лямбда AST · строки 1128–1157

```
1127 Захват лямбды — [this]
1129 Вызывает LatentIt("should return the screen space size of the SWidget element", EAsyncExecution::ThreadPool, [this](const FDoneDelegate& Done) { FVector2D ElementSize = Driver->FindElement(By::Id("KeyF"))->GetSize(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementSize, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementSize, FVector2D(WidgetPath.Widgets.Last().Geometry.GetLocalSize())); } Done.Execute(); } ); })
1153 Вызывает It("should return a ZeroVector if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetSize(), FVector2D::ZeroVector); })
```

<a id="sym-814034"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602::__anon059a4817a702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1130 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602::__anon059a4817a702(const FDoneDelegate& Done)
```

Лямбда AST · строки 1130–1151

```
1129 Захват лямбды — [this]
1131 Объявляет — FVector2D ElementSize = Driver->FindElement(By::Id("KeyF"))->GetSize();
1133 Объявляет — TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32);
1134 Объявляет — TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker;
1136 Вызывает AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker, ElementSize, Done]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FWidgetPath WidgetPath; FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath); TEST_EQUAL(ElementSize, FVector2D(WidgetPath.Widgets.Last().Geometry.GetLocalSize())); } Done.Execute(); } )
```

<a id="sym-814035"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602::__anon059a4817a702::__anon059a4817a802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1139 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602::__anon059a4817a702::__anon059a4817a802()
```

Лямбда AST · строки 1139–1149

```
1138 Захват лямбды — [this, WeakExistenceChecker, ElementSize, Done]
1140 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin();
1141 Если (ExistenceChecker.IsValid())
1143   Объявляет — FWidgetPath WidgetPath;
1144   Вызывает FSlateApplication::Get().FindPathToWidget(SuiteWidget->GetKeyWidget(EPianoKey::F).ToSharedRef(), WidgetPath)
1146   Вызывает TEST_EQUAL(ElementSize, FVector2D(WidgetPath.Widgets.Last().Geometry.GetLocalSize()))
1148 Вызывает Done.Execute()
```

<a id="sym-814036"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602::__anon059a4817a902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1154 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817a602::__anon059a4817a902()
```

Лямбда AST · строки 1154–1156

```
1153 Захват лямбды — [this]
1155 Вызывает TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetSize(), FVector2D::ZeroVector)
```

<a id="sym-814037"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1160 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02()
```

Лямбда AST с фрагментами · строки 1160–1198

```
1159 Захват лямбды — [this]
1161 Вызывает It("should return the text displayed by a specified STextBlock element", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyG")) .Click(By::Id("KeyF")) .Click(By::Id("KeyE")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->FindElement(By::Id("KeySequence"))->GetText().ToString(), TEXT("GFE")) })
1173 Вызывает It("should return the text displayed by a specified SMultiLineEditableTextBox element", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\r\ndef\r\nghi")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->FindElement(By::Id("D1"))->GetText().ToString(), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi"))) })
1184 Вызывает It("should return a empty text if the element can not be found", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetText().ToString(), FString()); })
1189 Вызывает It("should return all text values if the element displays multiple pieces of text", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("Piano"))->GetText().ToString(), *(FString(TEXT("Ab/G#")) + LINE_TERMINATOR + TEXT("Gb/F#") + LINE_TERMINATOR + TEXT("Fb/E#") + LINE_TERMINATOR + TEXT("Eb/D#") + LINE_TERMINATOR + TEXT("Db/C#") + LINE_TERMINATOR + TEXT("Cb/B#") + LINE_TERMINATOR + TEXT("Bb/A#") + LINE_TERMINATOR + TEXT("G") + LINE_TERMINATOR + TEXT("F") + LINE_TERMINATOR + TEXT("E") + LINE_TERMINATOR + TEXT("D") + LINE_TERMINATOR + TEXT("C") + LINE_TERMINATOR + TEXT("B") + LINE_TERMINATOR + TEXT("A"))); })
1194 Вызывает It("should return the text value of the single child text SWidget of the specified element", EAsyncExecution::ThreadPool, [this]() { TEST_EQUAL(Driver->FindElement(By::Id("KeyA"))->GetText().ToString(), TEXT("A")); })
```

<a id="sym-814038"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ab02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1162 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ab02()
```

Лямбда AST с фрагментами · строки 1162–1171

```
1161 Захват лямбды — [this]
1163 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1164 Вызывает Sequence->Actions() .Click(By::Id("KeyG")) .Click(By::Id("KeyF")) .Click(By::Id("KeyE"))
1169 Вызывает TEST_TRUE(Sequence->Perform())
1170 Вызывает TEST_EQUAL(Driver->FindElement(By::Id("KeySequence"))->GetText().ToString(), TEXT("GFE"))
```

<a id="sym-814039"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ac02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1174 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ac02()
```

Лямбда AST с фрагментами · строки 1174–1182

```
1173 Захват лямбды — [this]
1175 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1176 Вызывает Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\r\ndef\r\nghi"))
1180 Вызывает TEST_TRUE(Sequence->Perform())
1181 Вызывает TEST_EQUAL(Driver->FindElement(By::Id("D1"))->GetText().ToString(), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi")))
```

<a id="sym-814040"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ad02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1185 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ad02()
```

Лямбда AST · строки 1185–1187

```
1184 Захват лямбды — [this]
1186 Вызывает TEST_EQUAL(Driver->FindElement(By::Id("NotDefined"))->GetText().ToString(), FString())
```

<a id="sym-814041"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ae02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1190 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817ae02()
```

Лямбда AST · строки 1190–1192

```
1189 Захват лямбды — [this]
1191 Вызывает TEST_EQUAL(Driver->FindElement(By::Id("Piano"))->GetText().ToString(), *(FString(TEXT("Ab/G#")) + LINE_TERMINATOR + TEXT("Gb/F#") + LINE_TERMINATOR + TEXT("Fb/E#") + LINE_TERMINATOR + TEXT("Eb/D#") + LINE_TERMINATOR + TEXT("Db/C#") + LINE_TERMINATOR + TEXT("Cb/B#") + LINE_TERMINATOR + TEXT("Bb/A#") + LINE_TERMINATOR + TEXT("G") + LINE_TERMINATOR + TEXT("F") + LINE_TERMINATOR + TEXT("E") + LINE_TERMINATOR + TEXT("D") + LINE_TERMINATOR + TEXT("C") + LINE_TERMINATOR + TEXT("B") + LINE_TERMINATOR + TEXT("A")))
```

<a id="sym-814042"></a>

## END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817af02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1195 · function

```
END_DEFINE_SPEC::__anon059a48174002::__anon059a4817aa02::__anon059a4817af02()
```

Лямбда AST · строки 1195–1197

```
1194 Захват лямбды — [this]
1196 Вызывает TEST_EQUAL(Driver->FindElement(By::Id("KeyA"))->GetText().ToString(), TEXT("A"))
```

<a id="sym-814043"></a>

## END_DEFINE_SPEC::__anon059a4817b002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1202 · function

```
END_DEFINE_SPEC::__anon059a4817b002()
```

Лямбда AST · строки 1202–2040

```
1201 Захват лямбды — [this]
1203 Вызывает It("should be able to perform actions across multiple windows", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(By::Id("KeyModifierA#")) .Click(By::Id("KeyA#")) .Click(By::Id("KeyModifierEb")) .Click(By::Id("KeyEb")) .Click(By::Id("KeyModifierB#")) .Click(By::Id("KeyB#")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("A#EbB#")); })
1219 Вызывает It("should be performable multiple times", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC")); FDriverElementRef ElementA = Driver->FindElement(By::Id("A1")); FDriverElementRef ElementB = Driver->FindElement(By::Id("B1")); FDriverElementRef ElementC = Driver->FindElement(By::Id("C1")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(KeyA) .Click(KeyB) .Click(KeyC) .Type(ElementA, TEXT("A")) .Type(ElementB, TEXT("B")) .Type(ElementC, TEXT("C")); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABCABC")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("AA")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("BB")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C1), TEXT("CC")); })
1247 Вызывает It("should be able to perform multiple types of actions in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef TextBox = Driver->FindElement(By::Id("C2")); FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(TextBox) .Type(TEXT("1234567890")) .Click(KeyA) .Focus(TextBox) .Type(EKeys::Home) .Press(EKeys::LeftShift) .Type(EKeys::Right) .Type(EKeys::Right) .Type(EKeys::Right) .Release(EKeys::LeftShift) .Type(EKeys::Delete) .Type(EKeys::End) .Type(EKeys::Left) .Type(EKeys::Left) .Type(TEXT("ABC")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("A")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("45678ABC90")); TEST_TRUE(TextBox->HasFocusedDescendants()); })
1276 Вызывает Describe("Wait", [this]() { Describe("Until::ElementExists", [this]() { It("should pause sequence execution until the specified element exists", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { SuiteWidget->RemoveContents(); FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteWidget->RestoreContents(); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); Async(EAsyncExecution::TaskGraphMainThread, [this]() { // Note that we have to call this method in GameThread to avoid assertions SuiteWidget->RemoveContents(); }).Get(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteWidget->RestoreContents(); }); }); }); Describe("Until::ElementIsVisible", [this]() { It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); }); }); }); Describe("Until::ElementIsInteractable", [this]() { It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(2)); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementB); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementB->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { BeforeEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5.0)); }); It("", EAsyncExecution::ThreadPool, [this]() { Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementB); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementB->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(0.0)); }); }); }); })
1489 Вызывает Describe("MoveToElement", [this]() { It("should simulate a cursor move over the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyG")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); It("should simulate a cursor move over the elements, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementC = Driver->FindElement(By::Id("KeyC")); FDriverElementRef ElementD = Driver->FindElement(By::Id("KeyD")); FDriverElementRef ElementE = Driver->FindElement(By::Id("KeyE")); FDriverElementRef ElementF = Driver->FindElement(By::Id("KeyF")); FDriverElementRef ElementG = Driver->FindElement(By::Id("KeyG")); SuiteViewModel->SetRecordKeyHoverSequence(true); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(ElementA) .MoveToElement(ElementB) .MoveToElement(ElementC) .MoveToElement(ElementD) .MoveToElement(ElementE) .MoveToElement(ElementF) .MoveToElement(ElementG) .MoveToElement(ElementF) .MoveToElement(ElementE) .MoveToElement(ElementD) .MoveToElement(ElementC) .MoveToElement(ElementB) .MoveToElement(ElementA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABCDEFGFEDCBA")); }); Describe("attempt to scroll the element into view (Scrolling Down) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); }); Describe("attempt to scroll the element into view (Scrolling Up) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); }); })
1578 Вызывает Describe("MoveByOffset", [this]() { It("should simulate a cursor move which is an offset of the current cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Hover(); const FVector2D CursorPosition = Driver->GetCursorPosition(); const FVector2D ExpectedPosition(CursorPosition.X + 15, CursorPosition.Y + 15); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveByOffset(0, 10) .MoveByOffset(10, 0) .MoveByOffset(5, 5); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->GetCursorPosition(), ExpectedPosition); }); })
1599 Вызывает Describe("ScrollBy", [this]() { Describe("should simulate a mouse wheel event at the current cursor position by the specified negative delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(-1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToBeginning()); }); }); Describe("should simulate a mouse wheel event at the current cursor position by the specified positive delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToEnd()); }); }); })
1646 Вызывает Describe("ScrollToBeginning", [this]() { Describe("should move the cursor over the element and simulate a positive delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); Describe("should move the cursor over the element and simulate positive delta mouse wheel events until the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); }); }); })
1691 Вызывает Describe("ScrollToBeginningUntil", [this]() { Describe("should move the cursor over the element and simulate positive mouse wheel events until the specified sub-element is visible or the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document150")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the beginning and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_FALSE(Sequence->Perform()); }); }); })
1739 Вызывает Describe("ScrollToEnd", [this]() { Describe("should move the cursor over the element and simulate a negative delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); }); }); Describe("should move the cursor over the element and simulate negative delta mouse wheel events until the end is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); }); }); })
1784 Вызывает Describe("ScrollToEndUntil", [this]() { Describe("should move the cursor over the element and simulate a mouse wheel events until the specified sub-element is visible", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document50")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); }); }); Describe("should fail if scrollable element reaches the end and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_FALSE(Sequence->Perform()); }); }); })
1832 Вызывает Describe("Click", [this]() { It("should simulate a click at the cursors current position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyG")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G")); }); It("should simulate a click at the cursors current position, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyB")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(EMouseButtons::Left) .Click(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB")); }); })
1862 Вызывает Describe("DoubleClick", [this]() { It("should simulate a double click at the cursors current position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FF")); }); It("should simulate a double click at the cursors current position, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(EMouseButtons::Left) .DoubleClick(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FFFF")); }); })
1892 Вызывает Describe("Type", [this]() { It("should type the characters of the specified string into the current focus", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Focus(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(TEXT("abcdefghijklmnopqrstuvwxyz")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("abcdefghijklmnopqrstuvwxyz")); }); It("should type the characters of the specified string even without a valid keyboard focus", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(TEXT("\tABCDEFGHIJKLMNOPQRSTUVWXYZ")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); }); It("should properly handle encoded New Line characters", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\ndef\r\nghi")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi"))); }); })
1929 Вызывает Describe("Press", [this]() { It("should simulate a key down event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt); TEST_TRUE(Sequence->Perform()); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_TRUE(ModifierKeys.IsLeftShiftDown()); TEST_TRUE(ModifierKeys.IsLeftControlDown()); TEST_TRUE(ModifierKeys.IsLeftAltDown()); TEST_TRUE(ModifierKeys.IsRightShiftDown()); TEST_TRUE(ModifierKeys.IsRightControlDown()); TEST_TRUE(ModifierKeys.IsRightAltDown()); }); It("should cause pressed modifier keys to affect subsequent keys", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("C2")) .Type(TEXT("12aBc34")) .Type(EKeys::Home) .Type(EKeys::Right) .Type(EKeys::Right) .Press(EKeys::LeftShift) .Type(EKeys::Right) .Type(EKeys::Right) .Type(EKeys::Right) .Release(EKeys::LeftShift) .TypeChord(EKeys::LeftControl, EKeys::X) .Type(EKeys::Tab) .TypeChord(EKeys::LeftControl, EKeys::V); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("1234")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("aBc")); }); It("should also simulate a new character event when provided a key that maps to a char", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Focus(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(EKeys::A) .Type(EKeys::One) .Type(TEXT('\x00E6')); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); }); })
1992 Вызывает Describe("Release", [this]() { It("should simulate a key up event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef PressSequence = Driver->CreateSequence(); PressSequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt); TEST_TRUE(PressSequence->Perform()); FDriverSequenceRef ReleaseSequence = Driver->CreateSequence(); ReleaseSequence->Actions() .Release(EKeys::LeftShift) .Release(EKeys::LeftControl) .Release(EKeys::LeftAlt) .Release(EKeys::RightShift) .Release(EKeys::RightControl) .Release(EKeys::RightAlt); TEST_TRUE(ReleaseSequence->Perform()); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_FALSE(ModifierKeys.IsLeftShiftDown()); TEST_FALSE(ModifierKeys.IsLeftControlDown()); TEST_FALSE(ModifierKeys.IsLeftAltDown()); TEST_FALSE(ModifierKeys.IsRightShiftDown()); TEST_FALSE(ModifierKeys.IsRightControlDown()); TEST_FALSE(ModifierKeys.IsRightAltDown()); }); })
2026 Вызывает Describe("Focus", [this]() { It("should change the default user focus to the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsFocused()); }); })
```

<a id="sym-814044"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1204 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b102()
```

Лямбда AST · строки 1204–1217

```
1203 Захват лямбды — [this]
1205 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1207 Вызывает Sequence->Actions() .Click(By::Id("KeyModifierA#")) .Click(By::Id("KeyA#")) .Click(By::Id("KeyModifierEb")) .Click(By::Id("KeyEb")) .Click(By::Id("KeyModifierB#")) .Click(By::Id("KeyB#"))
1215 Вызывает TEST_TRUE(Sequence->Perform())
1216 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("A#EbB#"))
```

<a id="sym-814045"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1220 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b202()
```

Лямбда AST · строки 1220–1245

```
1219 Захват лямбды — [this]
1221 Объявляет — FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA"));
1222 Объявляет — FDriverElementRef KeyB = Driver->FindElement(By::Id("KeyB"));
1223 Объявляет — FDriverElementRef KeyC = Driver->FindElement(By::Id("KeyC"));
1225 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("A1"));
1226 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("B1"));
1227 Объявляет — FDriverElementRef ElementC = Driver->FindElement(By::Id("C1"));
1229 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1230 Вызывает Sequence->Actions() .Click(KeyA) .Click(KeyB) .Click(KeyC) .Type(ElementA, TEXT("A")) .Type(ElementB, TEXT("B")) .Type(ElementC, TEXT("C"))
1238 Вызывает TEST_TRUE(Sequence->Perform())
1239 Вызывает TEST_TRUE(Sequence->Perform())
1241 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABCABC"))
1242 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("AA"))
1243 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::B1), TEXT("BB"))
1244 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C1), TEXT("CC"))
```

<a id="sym-814046"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1248 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b302()
```

Лямбда AST · строки 1248–1274

```
1247 Захват лямбды — [this]
1249 Объявляет — FDriverElementRef TextBox = Driver->FindElement(By::Id("C2"));
1250 Объявляет — FDriverElementRef KeyA = Driver->FindElement(By::Id("KeyA"));
1252 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1253 Вызывает Sequence->Actions() .Focus(TextBox) .Type(TEXT("1234567890")) .Click(KeyA) .Focus(TextBox) .Type(EKeys::Home) .Press(EKeys::LeftShift) .Type(EKeys::Right) .Type(EKeys::Right) .Type(EKeys::Right) .Release(EKeys::LeftShift) .Type(EKeys::Delete) .Type(EKeys::End) .Type(EKeys::Left) .Type(EKeys::Left) .Type(TEXT("ABC"))
1270 Вызывает TEST_TRUE(Sequence->Perform())
1271 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("A"))
1272 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("45678ABC90"))
1273 Вызывает TEST_TRUE(TextBox->HasFocusedDescendants())
```

<a id="sym-814047"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1277 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402()
```

Лямбда AST · строки 1277–1487

```
1276 Захват лямбды — [this]
1278 Вызывает Describe("Until::ElementExists", [this]() { It("should pause sequence execution until the specified element exists", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { SuiteWidget->RemoveContents(); FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteWidget->RestoreContents(); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); Async(EAsyncExecution::TaskGraphMainThread, [this]() { // Note that we have to call this method in GameThread to avoid assertions SuiteWidget->RemoveContents(); }).Get(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteWidget->RestoreContents(); }); }); })
1351 Вызывает Describe("Until::ElementIsVisible", [this]() { It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); }); }); })
1419 Вызывает Describe("Until::ElementIsInteractable", [this]() { It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(2)); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementB); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementB->IsFocused()); }); Describe("should cancel further sequence execution after timing out", [this]() { BeforeEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5.0)); }); It("", EAsyncExecution::ThreadPool, [this]() { Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementB); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementB->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(0.0)); }); }); })
```

<a id="sym-814048"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1279 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502()
```

Лямбда AST · строки 1279–1349

```
1278 Захват лямбды — [this]
1280 Вызывает It("should pause sequence execution until the specified element exists", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { SuiteWidget->RemoveContents(); FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteWidget->RestoreContents(); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); })
1319 Вызывает Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); Async(EAsyncExecution::TaskGraphMainThread, [this]() { // Note that we have to call this method in GameThread to avoid assertions SuiteWidget->RemoveContents(); }).Get(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteWidget->RestoreContents(); }); })
```

<a id="sym-814049"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1281 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b602()
```

Лямбда AST · строки 1281–1317

```
1280 Захват лямбды — [this]
1282 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB"));
1283 Вызывает ElementB->Focus()
1285 Объявляет — TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32);
1286 Объявляет — TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker;
1287 Вызывает AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { SuiteWidget->RemoveContents(); FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteWidget->RestoreContents(); } return false; }), 2); } } )
1307 Записывает в Driver->GetConfiguration()->ImplicitWait значение FTimespan::FromSeconds(0.5)
1308 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA"));
1310 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1311 Вызывает Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA)
1315 Вызывает TEST_TRUE(Sequence->Perform())
1316 Вызывает TEST_TRUE(ElementA->IsFocused())
```

<a id="sym-814050"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b602::__anon059a4817b702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1290 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b602::__anon059a4817b702()
```

Лямбда AST · строки 1290–1304

```
1289 Захват лямбды — [this, WeakExistenceChecker]
1291 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin();
1292 Если (ExistenceChecker.IsValid())
1294   Вызывает SuiteWidget->RemoveContents()
1295   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteWidget->RestoreContents(); } return false; }), 2)
```

<a id="sym-814051"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b602::__anon059a4817b702::__anon059a4817b802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1295 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b602::__anon059a4817b702::__anon059a4817b802(float Delta)
```

Лямбда AST · строки 1295–1302

```
1295 Захват лямбды — [this, WeakExistenceChecker]
1296 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin();
1297 Если (TickerExistenceChecker.IsValid())
1299   Вызывает SuiteWidget->RestoreContents()
1301 Возвращает false
```

<a id="sym-814052"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1320 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902()
```

Лямбда AST · строки 1320–1348

```
1319 Захват лямбды — [this]
1321 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); Async(EAsyncExecution::TaskGraphMainThread, [this]() { // Note that we have to call this method in GameThread to avoid assertions SuiteWidget->RemoveContents(); }).Get(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); })
1344 Вызывает AfterEach([this]() { SuiteWidget->RestoreContents(); })
```

<a id="sym-814053"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902::__anon059a4817ba02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1322 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902::__anon059a4817ba02()
```

Лямбда AST · строки 1322–1342

```
1321 Захват лямбды — [this]
1323 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB"));
1324 Вызывает ElementB->Focus()
1326 Записывает в Driver->GetConfiguration()->ImplicitWait значение FTimespan::FromSeconds(0.5)
1327 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA"));
1329 Вызывает Async(EAsyncExecution::TaskGraphMainThread, [this]() { // Note that we have to call this method in GameThread to avoid assertions SuiteWidget->RemoveContents(); }).Get()
1335 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1336 Вызывает Sequence->Actions() .Wait(Until::ElementExists(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA)
1340 Вызывает TEST_FALSE(Sequence->Perform())
1341 Вызывает TEST_FALSE(ElementA->IsFocused())
```

<a id="sym-814054"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902::__anon059a4817ba02::__anon059a4817bb02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1330 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902::__anon059a4817ba02::__anon059a4817bb02()
```

Лямбда AST · строки 1330–1333

```
1329 Захват лямбды — [this]
1332 Вызывает SuiteWidget->RemoveContents()
```

<a id="sym-814055"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902::__anon059a4817bc02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1345 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817b502::__anon059a4817b902::__anon059a4817bc02()
```

Лямбда AST · строки 1345–1347

```
1344 Захват лямбды — [this]
1346 Вызывает SuiteWidget->RestoreContents()
```

<a id="sym-814056"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1352 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02()
```

Лямбда AST · строки 1352–1417

```
1351 Захват лямбды — [this]
1353 Вызывает It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementA->IsFocused()); })
1392 Вызывает Describe("should cancel further sequence execution after timing out", [this]() { It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); }); })
```

<a id="sym-814057"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817be02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1354 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817be02()
```

Лямбда AST · строки 1354–1390

```
1353 Захват лямбды — [this]
1355 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB"));
1356 Вызывает ElementB->Focus()
1358 Объявляет — TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32);
1359 Объявляет — TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker;
1360 Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed)
1361 Вызывает AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 2); } } )
1380 Записывает в Driver->GetConfiguration()->ImplicitWait значение FTimespan::FromSeconds(0.5)
1381 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA"));
1383 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1384 Вызывает Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementA)
1388 Вызывает TEST_TRUE(Sequence->Perform())
1389 Вызывает TEST_TRUE(ElementA->IsFocused())
```

<a id="sym-814058"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817be02::__anon059a4817bf02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1364 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817be02::__anon059a4817bf02()
```

Лямбда AST · строки 1364–1377

```
1363 Захват лямбды — [this, WeakExistenceChecker]
1365 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin();
1366 Если (ExistenceChecker.IsValid())
1368   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); } return false; }), 2)
```

<a id="sym-814059"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817be02::__anon059a4817bf02::__anon059a4817c002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1368 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817be02::__anon059a4817bf02::__anon059a4817c002(float Delta)
```

Лямбда AST · строки 1368–1375

```
1368 Захват лямбды — [this, WeakExistenceChecker]
1369 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin();
1370 Если (TickerExistenceChecker.IsValid())
1372   Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Visible)
1374 Возвращает false
```

<a id="sym-814060"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817c102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1393 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817c102()
```

Лямбда AST · строки 1393–1416

```
1392 Захват лямбды — [this]
1394 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); ElementB->Focus(); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementA->IsFocused()); })
1413 Вызывает AfterEach([this]() { SuiteViewModel->SetPianoVisibility(EVisibility::Visible); })
```

<a id="sym-814061"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817c102::__anon059a4817c202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1395 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817c102::__anon059a4817c202()
```

Лямбда AST · строки 1395–1411

```
1394 Захват лямбды — [this]
1396 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB"));
1397 Вызывает ElementB->Focus()
1399 Записывает в Driver->GetConfiguration()->ImplicitWait значение FTimespan::FromSeconds(0.5)
1400 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA"));
1402 Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Collapsed)
1404 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1405 Вызывает Sequence->Actions() .Wait(Until::ElementIsVisible(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementA)
1409 Вызывает TEST_FALSE(Sequence->Perform())
1410 Вызывает TEST_FALSE(ElementA->IsFocused())
```

<a id="sym-814062"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817c102::__anon059a4817c302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1413 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817bd02::__anon059a4817c102::__anon059a4817c302()
```

Лямбда AST · строки 1413–1415

```
1413 Захват лямбды — [this]
1414 Вызывает SuiteViewModel->SetPianoVisibility(EVisibility::Visible)
```

<a id="sym-814063"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1420 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402()
```

Лямбда AST · строки 1420–1486

```
1419 Захват лямбды — [this]
1421 Вызывает It("should pause sequence execution until the specified element becomes visible", EAsyncExecution::ThreadPool, [this]() { TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32); TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker; SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(2)); AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); } return false; }), 2); } } ); Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementB); TEST_TRUE(Sequence->Perform()); TEST_TRUE(ElementB->IsFocused()); })
1459 Вызывает Describe("should cancel further sequence execution after timing out", [this]() { BeforeEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5.0)); }); It("", EAsyncExecution::ThreadPool, [this]() { Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementB); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementB->IsFocused()); }); AfterEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(0.0)); }); })
```

<a id="sym-814064"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1422 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c502()
```

Лямбда AST · строки 1422–1457

```
1421 Захват лямбды — [this]
1423 Объявляет — TSharedRef<int32, ESPMode::ThreadSafe> OriginalExistenceChecker = MakeShareable(new int32);
1424 Объявляет — TWeakPtr<int32, ESPMode::ThreadSafe> WeakExistenceChecker = OriginalExistenceChecker;
1425 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(2))
1426 Вызывает AsyncTask( ENamedThreads::GameThread, [this, WeakExistenceChecker]() { const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin(); if (ExistenceChecker.IsValid()) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); } return false; }), 2); } } )
1445 Записывает в Driver->GetConfiguration()->ImplicitWait значение FTimespan::FromSeconds(0.5)
1446 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB"));
1447 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA"));
1448 Вызывает ElementA->Click()
1450 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1451 Вызывает Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitTimeout::InSeconds(3))) .Focus(ElementB)
1455 Вызывает TEST_TRUE(Sequence->Perform())
1456 Вызывает TEST_TRUE(ElementB->IsFocused())
```

<a id="sym-814065"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c502::__anon059a4817c602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1429 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c502::__anon059a4817c602()
```

Лямбда AST · строки 1429–1442

```
1428 Захват лямбды — [this, WeakExistenceChecker]
1430 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> ExistenceChecker = WeakExistenceChecker.Pin();
1431 Если (ExistenceChecker.IsValid())
1433   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakExistenceChecker](float Delta){ const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin(); if (TickerExistenceChecker.IsValid()) { SuiteViewModel->SetKeyResetDelay(FTimespan::Zero()); } return false; }), 2)
```

<a id="sym-814066"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c502::__anon059a4817c602::__anon059a4817c702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1433 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c502::__anon059a4817c602::__anon059a4817c702(float Delta)
```

Лямбда AST · строки 1433–1440

```
1433 Захват лямбды — [this, WeakExistenceChecker]
1434 Объявляет — const TSharedPtr<int32, ESPMode::ThreadSafe> TickerExistenceChecker = WeakExistenceChecker.Pin();
1435 Если (TickerExistenceChecker.IsValid())
1437   Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::Zero())
1439 Возвращает false
```

<a id="sym-814067"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1460 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802()
```

Лямбда AST · строки 1460–1485

```
1459 Захват лямбды — [this]
1461 Вызывает BeforeEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5.0)); })
1465 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { Driver->GetConfiguration()->ImplicitWait = FTimespan::FromSeconds(0.5); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); ElementA->Click(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementB); TEST_FALSE(Sequence->Perform()); TEST_FALSE(ElementB->IsFocused()); })
1482 Вызывает AfterEach([this]() { SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(0.0)); })
```

<a id="sym-814068"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802::__anon059a4817c902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1461 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802::__anon059a4817c902()
```

Лямбда AST · строки 1461–1463

```
1461 Захват лямбды — [this]
1462 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(5.0))
```

<a id="sym-814069"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802::__anon059a4817ca02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1466 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802::__anon059a4817ca02()
```

Лямбда AST · строки 1466–1480

```
1465 Захват лямбды — [this]
1467 Записывает в Driver->GetConfiguration()->ImplicitWait значение FTimespan::FromSeconds(0.5)
1468 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB"));
1469 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA"));
1471 Вызывает ElementA->Click()
1473 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1474 Вызывает Sequence->Actions() .Wait(Until::ElementIsInteractable(ElementA, FWaitInterval::InSeconds(0.25), FWaitTimeout::InSeconds(1))) .Focus(ElementB)
1478 Вызывает TEST_FALSE(Sequence->Perform())
1479 Вызывает TEST_FALSE(ElementB->IsFocused())
```

<a id="sym-814070"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802::__anon059a4817cb02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1482 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817b402::__anon059a4817c402::__anon059a4817c802::__anon059a4817cb02()
```

Лямбда AST · строки 1482–1484

```
1482 Захват лямбды — [this]
1483 Вызывает SuiteViewModel->SetKeyResetDelay(FTimespan::FromSeconds(0.0))
```

<a id="sym-814071"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1490 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02()
```

Лямбда AST · строки 1490–1576

```
1489 Захват лямбды — [this]
1491 Вызывает It("should simulate a cursor move over the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyG")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); })
1503 Вызывает It("should simulate a cursor move over the elements, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA")); FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB")); FDriverElementRef ElementC = Driver->FindElement(By::Id("KeyC")); FDriverElementRef ElementD = Driver->FindElement(By::Id("KeyD")); FDriverElementRef ElementE = Driver->FindElement(By::Id("KeyE")); FDriverElementRef ElementF = Driver->FindElement(By::Id("KeyF")); FDriverElementRef ElementG = Driver->FindElement(By::Id("KeyG")); SuiteViewModel->SetRecordKeyHoverSequence(true); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(ElementA) .MoveToElement(ElementB) .MoveToElement(ElementC) .MoveToElement(ElementD) .MoveToElement(ElementE) .MoveToElement(ElementF) .MoveToElement(ElementG) .MoveToElement(ElementF) .MoveToElement(ElementE) .MoveToElement(ElementD) .MoveToElement(ElementC) .MoveToElement(ElementB) .MoveToElement(ElementA); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABCDEFGFEDCBA")); })
1535 Вызывает Describe("attempt to scroll the element into view (Scrolling Down) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); })
1556 Вызывает Describe("attempt to scroll the element into view (Scrolling Up) if it exists but isn't visible and then move the cursor over the element", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); }); })
```

<a id="sym-814072"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cd02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1492 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cd02()
```

Лямбда AST · строки 1492–1501

```
1491 Захват лямбды — [this]
1493 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyG"));
1495 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1496 Вызывает Sequence->Actions() .MoveToElement(Element)
1499 Вызывает TEST_TRUE(Sequence->Perform())
1500 Вызывает TEST_TRUE(Element->IsHovered())
```

<a id="sym-814073"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817ce02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1504 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817ce02()
```

Лямбда AST · строки 1504–1533

```
1503 Захват лямбды — [this]
1505 Объявляет — FDriverElementRef ElementA = Driver->FindElement(By::Id("KeyA"));
1506 Объявляет — FDriverElementRef ElementB = Driver->FindElement(By::Id("KeyB"));
1507 Объявляет — FDriverElementRef ElementC = Driver->FindElement(By::Id("KeyC"));
1508 Объявляет — FDriverElementRef ElementD = Driver->FindElement(By::Id("KeyD"));
1509 Объявляет — FDriverElementRef ElementE = Driver->FindElement(By::Id("KeyE"));
1510 Объявляет — FDriverElementRef ElementF = Driver->FindElement(By::Id("KeyF"));
1511 Объявляет — FDriverElementRef ElementG = Driver->FindElement(By::Id("KeyG"));
1513 Вызывает SuiteViewModel->SetRecordKeyHoverSequence(true)
1515 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1516 Вызывает Sequence->Actions() .MoveToElement(ElementA) .MoveToElement(ElementB) .MoveToElement(ElementC) .MoveToElement(ElementD) .MoveToElement(ElementE) .MoveToElement(ElementF) .MoveToElement(ElementG) .MoveToElement(ElementF) .MoveToElement(ElementE) .MoveToElement(ElementD) .MoveToElement(ElementC) .MoveToElement(ElementB) .MoveToElement(ElementA)
1531 Вызывает TEST_TRUE(Sequence->Perform())
1532 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("ABCDEFGFEDCBA"))
```

<a id="sym-814074"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cf02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1536 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cf02()
```

Лямбда AST · строки 1536–1554

```
1535 Захват лямбды — [this]
1537 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
1541 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); })
```

<a id="sym-814075"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cf02::__anon059a4817d002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1537 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cf02::__anon059a4817d002()
```

Лямбда AST · строки 1537–1539

```
1537 Захват лямбды — [this]
1538 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-814076"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cf02::__anon059a4817d102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1542 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817cf02::__anon059a4817d102()
```

Лямбда AST · строки 1542–1553

```
1541 Захват лямбды — [this]
1543 Объявляет — FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>"));
1544 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(ScrollBox, FWaitTimeout::InSeconds(3)))
1546 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document150"));
1547 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1548 Вызывает Sequence->Actions() .MoveToElement(Element)
1551 Вызывает TEST_TRUE(Sequence->Perform())
1552 Вызывает TEST_TRUE(Element->IsHovered())
```

<a id="sym-814077"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817d202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1557 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817d202()
```

Лямбда AST · строки 1557–1575

```
1556 Захват лямбды — [this]
1558 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
1562 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>")); Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3))); FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveToElement(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsHovered()); })
```

<a id="sym-814078"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817d202::__anon059a4817d302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1558 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817d202::__anon059a4817d302()
```

Лямбда AST · строки 1558–1560

```
1558 Захват лямбды — [this]
1559 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-814079"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817d202::__anon059a4817d402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1563 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817cc02::__anon059a4817d202::__anon059a4817d402()
```

Лямбда AST · строки 1563–1574

```
1562 Захват лямбды — [this]
1564 Объявляет — FDriverElementRef ScrollBox = Driver->FindElement(By::Path("#Documents//<SScrollBox>"));
1565 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(ScrollBox, FWaitTimeout::InSeconds(3)))
1567 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//<SScrollBox>//#Document50"));
1568 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1569 Вызывает Sequence->Actions() .MoveToElement(Element)
1572 Вызывает TEST_TRUE(Sequence->Perform())
1573 Вызывает TEST_TRUE(Element->IsHovered())
```

<a id="sym-814080"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1579 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d502()
```

Лямбда AST · строки 1579–1597

```
1578 Захват лямбды — [this]
1580 Вызывает It("should simulate a cursor move which is an offset of the current cursor position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyD")); Element->Hover(); const FVector2D CursorPosition = Driver->GetCursorPosition(); const FVector2D ExpectedPosition(CursorPosition.X + 15, CursorPosition.Y + 15); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .MoveByOffset(0, 10) .MoveByOffset(10, 0) .MoveByOffset(5, 5); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(Driver->GetCursorPosition(), ExpectedPosition); })
```

<a id="sym-814081"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d502::__anon059a4817d602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1581 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d502::__anon059a4817d602()
```

Лямбда AST · строки 1581–1596

```
1580 Захват лямбды — [this]
1582 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyD"));
1583 Вызывает Element->Hover()
1585 Объявляет — const FVector2D CursorPosition = Driver->GetCursorPosition();
1586 Объявляет — const FVector2D ExpectedPosition(CursorPosition.X + 15, CursorPosition.Y + 15);
1588 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1589 Вызывает Sequence->Actions() .MoveByOffset(0, 10) .MoveByOffset(10, 0) .MoveByOffset(5, 5)
1594 Вызывает TEST_TRUE(Sequence->Perform())
1595 Вызывает TEST_EQUAL(Driver->GetCursorPosition(), ExpectedPosition)
```

<a id="sym-814082"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1600 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702()
```

Лямбда AST · строки 1600–1644

```
1599 Захват лямбды — [this]
1601 Вызывает Describe("should simulate a mouse wheel event at the current cursor position by the specified negative delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(-1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToBeginning()); }); })
1623 Вызывает Describe("should simulate a mouse wheel event at the current cursor position by the specified positive delta", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToEnd()); }); })
```

<a id="sym-814083"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817d802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1602 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817d802()
```

Лямбда AST · строки 1602–1621

```
1601 Захват лямбды — [this]
1603 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
1607 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(-1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToBeginning()); })
```

<a id="sym-814084"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817d802::__anon059a4817d902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1603 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817d802::__anon059a4817d902()
```

Лямбда AST · строки 1603–1605

```
1603 Захват лямбды — [this]
1604 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-814085"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817d802::__anon059a4817da02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1608 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817d802::__anon059a4817da02()
```

Лямбда AST · строки 1608–1620

```
1607 Захват лямбды — [this]
1609 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
1610 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
1611 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
1612 Вызывает Element->Hover()
1614 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1615 Вызывает Sequence->Actions() .ScrollBy(-1)
1618 Вызывает TEST_TRUE(Sequence->Perform())
1619 Вызывает TEST_FALSE(Element->IsScrolledToBeginning())
```

<a id="sym-814086"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817db02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1624 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817db02()
```

Лямбда AST · строки 1624–1643

```
1623 Захват лямбды — [this]
1625 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
1629 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollBy(1); TEST_TRUE(Sequence->Perform()); TEST_FALSE(Element->IsScrolledToEnd()); })
```

<a id="sym-814087"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817db02::__anon059a4817dc02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1625 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817db02::__anon059a4817dc02()
```

Лямбда AST · строки 1625–1627

```
1625 Захват лямбды — [this]
1626 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-814088"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817db02::__anon059a4817dd02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1630 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817d702::__anon059a4817db02::__anon059a4817dd02()
```

Лямбда AST · строки 1630–1642

```
1629 Захват лямбды — [this]
1631 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
1632 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
1633 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
1634 Вызывает Element->Hover()
1636 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1637 Вызывает Sequence->Actions() .ScrollBy(1)
1640 Вызывает TEST_TRUE(Sequence->Perform())
1641 Вызывает TEST_FALSE(Element->IsScrolledToEnd())
```

<a id="sym-814089"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1647 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02()
```

Лямбда AST · строки 1647–1689

```
1646 Захват лямбды — [this]
1648 Вызывает Describe("should move the cursor over the element and simulate a positive delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); }); })
1669 Вызывает Describe("should move the cursor over the element and simulate positive delta mouse wheel events until the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); }); })
```

<a id="sym-814090"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817df02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1649 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817df02()
```

Лямбда AST · строки 1649–1667

```
1648 Захват лямбды — [this]
1650 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
1654 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); })
```

<a id="sym-814091"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817df02::__anon059a4817e002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1650 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817df02::__anon059a4817e002()
```

Лямбда AST · строки 1650–1652

```
1650 Захват лямбды — [this]
1651 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-814092"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817df02::__anon059a4817e102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1655 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817df02::__anon059a4817e102()
```

Лямбда AST · строки 1655–1666

```
1654 Захват лямбды — [this]
1656 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
1657 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
1658 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
1660 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1661 Вызывает Sequence->Actions() .ScrollToBeginning(Element, 1)
1664 Вызывает TEST_TRUE(Sequence->Perform())
1665 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
```

<a id="sym-814093"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817e202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1670 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817e202()
```

Лямбда AST · строки 1670–1688

```
1669 Захват лямбды — [this]
1671 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
1675 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginning(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToBeginning()); })
```

<a id="sym-814094"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817e202::__anon059a4817e302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1671 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817e202::__anon059a4817e302()
```

Лямбда AST · строки 1671–1673

```
1671 Захват лямбды — [this]
1672 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-814095"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817e202::__anon059a4817e402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1676 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817de02::__anon059a4817e202::__anon059a4817e402()
```

Лямбда AST · строки 1676–1687

```
1675 Захват лямбды — [this]
1677 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
1678 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
1679 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
1681 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1682 Вызывает Sequence->Actions() .ScrollToBeginning(Element)
1685 Вызывает TEST_TRUE(Sequence->Perform())
1686 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
```

<a id="sym-814096"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1692 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502()
```

Лямбда AST · строки 1692–1737

```
1691 Захват лямбды — [this]
1693 Вызывает Describe("should move the cursor over the element and simulate positive mouse wheel events until the specified sub-element is visible or the beginning is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document150")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); }); })
1717 Вызывает Describe("should fail if scrollable element reaches the beginning and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_FALSE(Sequence->Perform()); }); })
```

<a id="sym-814097"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1694 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e602()
```

Лямбда AST · строки 1694–1715

```
1693 Захват лямбды — [this]
1695 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
1699 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document150")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); })
```

<a id="sym-814098"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e602::__anon059a4817e702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1695 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e602::__anon059a4817e702()
```

Лямбда AST · строки 1695–1697

```
1695 Захват лямбды — [this]
1696 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-814099"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e602::__anon059a4817e802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1700 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e602::__anon059a4817e802()
```

Лямбда AST · строки 1700–1714

```
1699 Захват лямбды — [this]
1701 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
1702 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
1703 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
1705 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//List//#Document150"));
1706 Вызывает TEST_FALSE(Document->Exists())
1708 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1709 Вызывает Sequence->Actions() .ScrollToBeginningUntil(Element, Document)
1712 Вызывает TEST_TRUE(Sequence->Perform())
1713 Вызывает TEST_TRUE(Document->IsVisible())
```

<a id="sym-814100"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1718 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e902()
```

Лямбда AST · строки 1718–1736

```
1717 Захват лямбды — [this]
1719 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToBottom(); })
1723 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToEnd()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToBeginningUntil(Element, Document); TEST_FALSE(Sequence->Perform()); })
```

<a id="sym-814101"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e902::__anon059a4817ea02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1719 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e902::__anon059a4817ea02()
```

Лямбда AST · строки 1719–1721

```
1719 Захват лямбды — [this]
1720 Вызывает SuiteWidget->ScrollDocumentsToBottom()
```

<a id="sym-814102"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e902::__anon059a4817eb02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1724 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817e502::__anon059a4817e902::__anon059a4817eb02()
```

Лямбда AST · строки 1724–1735

```
1723 Захват лямбды — [this]
1725 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
1726 Вызывает Driver->Wait(Until::ElementIsScrolledToEnd(Element, FWaitTimeout::InSeconds(3)))
1727 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
1729 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined"));
1730 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1731 Вызывает Sequence->Actions() .ScrollToBeginningUntil(Element, Document)
1734 Вызывает TEST_FALSE(Sequence->Perform())
```

<a id="sym-814103"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1740 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02()
```

Лямбда AST · строки 1740–1782

```
1739 Захват лямбды — [this]
1741 Вызывает Describe("should move the cursor over the element and simulate a negative delta mouse wheel event by the specified amount", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); }); })
1762 Вызывает Describe("should move the cursor over the element and simulate negative delta mouse wheel events until the end is reached", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); }); })
```

<a id="sym-814104"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817ed02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1742 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817ed02()
```

Лямбда AST · строки 1742–1760

```
1741 Захват лямбды — [this]
1743 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
1747 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element, 1); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); })
```

<a id="sym-814105"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817ed02::__anon059a4817ee02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1743 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817ed02::__anon059a4817ee02()
```

Лямбда AST · строки 1743–1745

```
1743 Захват лямбды — [this]
1744 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-814106"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817ed02::__anon059a4817ef02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1748 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817ed02::__anon059a4817ef02()
```

Лямбда AST · строки 1748–1759

```
1747 Захват лямбды — [this]
1749 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
1750 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
1751 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
1753 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1754 Вызывает Sequence->Actions() .ScrollToEnd(Element, 1)
1757 Вызывает TEST_TRUE(Sequence->Perform())
1758 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
```

<a id="sym-814107"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817f002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1763 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817f002()
```

Лямбда AST · строки 1763–1781

```
1762 Захват лямбды — [this]
1764 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
1768 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEnd(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsScrolledToEnd()); })
```

<a id="sym-814108"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817f002::__anon059a4817f102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1764 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817f002::__anon059a4817f102()
```

Лямбда AST · строки 1764–1766

```
1764 Захват лямбды — [this]
1765 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-814109"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817f002::__anon059a4817f202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1769 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817ec02::__anon059a4817f002::__anon059a4817f202()
```

Лямбда AST · строки 1769–1780

```
1768 Захват лямбды — [this]
1770 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
1771 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
1772 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
1774 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1775 Вызывает Sequence->Actions() .ScrollToEnd(Element)
1778 Вызывает TEST_TRUE(Sequence->Perform())
1779 Вызывает TEST_TRUE(Element->IsScrolledToEnd())
```

<a id="sym-814110"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1785 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302()
```

Лямбда AST · строки 1785–1830

```
1784 Захват лямбды — [this]
1786 Вызывает Describe("should move the cursor over the element and simulate a mouse wheel events until the specified sub-element is visible", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document50")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); }); })
1810 Вызывает Describe("should fail if scrollable element reaches the end and the desired element hasn't been found", [this]() { BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); }); It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_FALSE(Sequence->Perform()); }); })
```

<a id="sym-814111"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1787 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f402()
```

Лямбда AST · строки 1787–1808

```
1786 Захват лямбды — [this]
1788 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
1792 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document50")); TEST_FALSE(Document->Exists()); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Document->IsVisible()); })
```

<a id="sym-814112"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f402::__anon059a4817f502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1788 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f402::__anon059a4817f502()
```

Лямбда AST · строки 1788–1790

```
1788 Захват лямбды — [this]
1789 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-814113"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f402::__anon059a4817f602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1793 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f402::__anon059a4817f602()
```

Лямбда AST · строки 1793–1807

```
1792 Захват лямбды — [this]
1794 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//Tiles"));
1795 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
1796 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
1798 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Path("#Documents//Tiles//#Document50"));
1799 Вызывает TEST_FALSE(Document->Exists())
1801 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1802 Вызывает Sequence->Actions() .ScrollToEndUntil(Element, Document)
1805 Вызывает TEST_TRUE(Sequence->Perform())
1806 Вызывает TEST_TRUE(Document->IsVisible())
```

<a id="sym-814114"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1811 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f702()
```

Лямбда AST · строки 1811–1829

```
1810 Захват лямбды — [this]
1812 Вызывает BeforeEach([this]() { SuiteWidget->ScrollDocumentsToTop(); })
1816 Вызывает It("", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List")); Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3))); TEST_TRUE(Element->IsScrolledToBeginning()); FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .ScrollToEndUntil(Element, Document); TEST_FALSE(Sequence->Perform()); })
```

<a id="sym-814115"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f702::__anon059a4817f802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1812 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f702::__anon059a4817f802()
```

Лямбда AST · строки 1812–1814

```
1812 Захват лямбды — [this]
1813 Вызывает SuiteWidget->ScrollDocumentsToTop()
```

<a id="sym-814116"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f702::__anon059a4817f902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1817 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817f302::__anon059a4817f702::__anon059a4817f902()
```

Лямбда AST · строки 1817–1828

```
1816 Захват лямбды — [this]
1818 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Path("#Documents//List"));
1819 Вызывает Driver->Wait(Until::ElementIsScrolledToBeginning(Element, FWaitTimeout::InSeconds(3)))
1820 Вызывает TEST_TRUE(Element->IsScrolledToBeginning())
1822 Объявляет — FDriverElementRef Document = Driver->FindElement(By::Id("NotDefined"));
1823 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1824 Вызывает Sequence->Actions() .ScrollToEndUntil(Element, Document)
1827 Вызывает TEST_FALSE(Sequence->Perform())
```

<a id="sym-814117"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fa02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1833 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fa02()
```

Лямбда AST · строки 1833–1860

```
1832 Захват лямбды — [this]
1834 Вызывает It("should simulate a click at the cursors current position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyG")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G")); })
1847 Вызывает It("should simulate a click at the cursors current position, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyB")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(EMouseButtons::Left) .Click(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB")); })
```

<a id="sym-814118"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fa02::__anon059a4817fb02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1835 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fa02::__anon059a4817fb02()
```

Лямбда AST · строки 1835–1845

```
1834 Захват лямбды — [this]
1836 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyG"));
1837 Вызывает Element->Hover()
1839 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1840 Вызывает Sequence->Actions() .Click(EMouseButtons::Left)
1843 Вызывает TEST_TRUE(Sequence->Perform())
1844 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("G"))
```

<a id="sym-814119"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fa02::__anon059a4817fc02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1848 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fa02::__anon059a4817fc02()
```

Лямбда AST · строки 1848–1859

```
1847 Захват лямбды — [this]
1849 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyB"));
1850 Вызывает Element->Hover()
1852 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1853 Вызывает Sequence->Actions() .Click(EMouseButtons::Left) .Click(EMouseButtons::Left)
1857 Вызывает TEST_TRUE(Sequence->Perform())
1858 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("BB"))
```

<a id="sym-814120"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fd02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1863 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fd02()
```

Лямбда AST · строки 1863–1890

```
1862 Захват лямбды — [this]
1864 Вызывает It("should simulate a double click at the cursors current position", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FF")); })
1877 Вызывает It("should simulate a double click at the cursors current position, in sequence", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyF")); Element->Hover(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .DoubleClick(EMouseButtons::Left) .DoubleClick(EMouseButtons::Left); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FFFF")); })
```

<a id="sym-814121"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fd02::__anon059a4817fe02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1865 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fd02::__anon059a4817fe02()
```

Лямбда AST · строки 1865–1875

```
1864 Захват лямбды — [this]
1866 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyF"));
1867 Вызывает Element->Hover()
1869 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1870 Вызывает Sequence->Actions() .DoubleClick(EMouseButtons::Left)
1873 Вызывает TEST_TRUE(Sequence->Perform())
1874 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FF"))
```

<a id="sym-814122"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fd02::__anon059a4817ff02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1878 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a4817fd02::__anon059a4817ff02()
```

Лямбда AST · строки 1878–1889

```
1877 Захват лямбды — [this]
1879 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyF"));
1880 Вызывает Element->Hover()
1882 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1883 Вызывает Sequence->Actions() .DoubleClick(EMouseButtons::Left) .DoubleClick(EMouseButtons::Left)
1887 Вызывает TEST_TRUE(Sequence->Perform())
1888 Вызывает TEST_EQUAL(SuiteViewModel->GetKeySequence(), TEXT("FFFF"))
```

<a id="sym-814123"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1893 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002()
```

Лямбда AST · строки 1893–1927

```
1892 Захват лямбды — [this]
1894 Вызывает It("should type the characters of the specified string into the current focus", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Focus(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(TEXT("abcdefghijklmnopqrstuvwxyz")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("abcdefghijklmnopqrstuvwxyz")); })
1907 Вызывает It("should type the characters of the specified string even without a valid keyboard focus", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(TEXT("\tABCDEFGHIJKLMNOPQRSTUVWXYZ")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); })
1917 Вызывает It("should properly handle encoded New Line characters", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\ndef\r\nghi")); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi"))); })
```

<a id="sym-814124"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002::__anon059a481710102

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1895 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002::__anon059a481710102()
```

Лямбда AST · строки 1895–1905

```
1894 Захват лямбды — [this]
1896 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("C2"));
1897 Вызывает Element->Focus()
1899 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1900 Вызывает Sequence->Actions() .Type(TEXT("abcdefghijklmnopqrstuvwxyz"))
1903 Вызывает TEST_TRUE(Sequence->Perform())
1904 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("abcdefghijklmnopqrstuvwxyz"))
```

<a id="sym-814125"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002::__anon059a481710202

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1908 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002::__anon059a481710202()
```

Лямбда AST · строки 1908–1915

```
1907 Захват лямбды — [this]
1909 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1910 Вызывает Sequence->Actions() .Type(TEXT("\tABCDEFGHIJKLMNOPQRSTUVWXYZ"))
1913 Вызывает TEST_TRUE(Sequence->Perform())
1914 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::A1), TEXT("ABCDEFGHIJKLMNOPQRSTUVWXYZ"))
```

<a id="sym-814126"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002::__anon059a481710302

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1918 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710002::__anon059a481710302()
```

Лямбда AST · строки 1918–1926

```
1917 Захват лямбды — [this]
1919 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1920 Вызывает Sequence->Actions() .Focus(By::Id("D1")) .Type(TEXT("abc\ndef\r\nghi"))
1924 Вызывает TEST_TRUE(Sequence->Perform())
1925 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), *(FString(TEXT("abc")) + LINE_TERMINATOR + TEXT("def") + LINE_TERMINATOR + TEXT("ghi")))
```

<a id="sym-814127"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1930 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402()
```

Лямбда AST · строки 1930–1990

```
1929 Захват лямбды — [this]
1931 Вызывает It("should simulate a key down event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt); TEST_TRUE(Sequence->Perform()); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_TRUE(ModifierKeys.IsLeftShiftDown()); TEST_TRUE(ModifierKeys.IsLeftControlDown()); TEST_TRUE(ModifierKeys.IsLeftAltDown()); TEST_TRUE(ModifierKeys.IsRightShiftDown()); TEST_TRUE(ModifierKeys.IsRightControlDown()); TEST_TRUE(ModifierKeys.IsRightAltDown()); })
1953 Вызывает It("should cause pressed modifier keys to affect subsequent keys", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(By::Id("C2")) .Type(TEXT("12aBc34")) .Type(EKeys::Home) .Type(EKeys::Right) .Type(EKeys::Right) .Press(EKeys::LeftShift) .Type(EKeys::Right) .Type(EKeys::Right) .Type(EKeys::Right) .Release(EKeys::LeftShift) .TypeChord(EKeys::LeftControl, EKeys::X) .Type(EKeys::Tab) .TypeChord(EKeys::LeftControl, EKeys::V); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("1234")); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("aBc")); })
1976 Вызывает It("should also simulate a new character event when provided a key that maps to a char", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("C2")); Element->Focus(); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Type(EKeys::A) .Type(EKeys::One) .Type(TEXT('\x00E6')); TEST_TRUE(Sequence->Perform()); TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6")); })
```

<a id="sym-814128"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402::__anon059a481710502

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1932 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402::__anon059a481710502()
```

Лямбда AST · строки 1932–1951

```
1931 Захват лямбды — [this]
1933 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1934 Вызывает Sequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt)
1942 Вызывает TEST_TRUE(Sequence->Perform())
1944 Объявляет — FModifierKeysState ModifierKeys = Driver->GetModifierKeys();
1945 Вызывает TEST_TRUE(ModifierKeys.IsLeftShiftDown())
1946 Вызывает TEST_TRUE(ModifierKeys.IsLeftControlDown())
1947 Вызывает TEST_TRUE(ModifierKeys.IsLeftAltDown())
1948 Вызывает TEST_TRUE(ModifierKeys.IsRightShiftDown())
1949 Вызывает TEST_TRUE(ModifierKeys.IsRightControlDown())
1950 Вызывает TEST_TRUE(ModifierKeys.IsRightAltDown())
```

<a id="sym-814129"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402::__anon059a481710602

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1954 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402::__anon059a481710602()
```

Лямбда AST · строки 1954–1974

```
1953 Захват лямбды — [this]
1955 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1956 Вызывает Sequence->Actions() .Focus(By::Id("C2")) .Type(TEXT("12aBc34")) .Type(EKeys::Home) .Type(EKeys::Right) .Type(EKeys::Right) .Press(EKeys::LeftShift) .Type(EKeys::Right) .Type(EKeys::Right) .Type(EKeys::Right) .Release(EKeys::LeftShift) .TypeChord(EKeys::LeftControl, EKeys::X) .Type(EKeys::Tab) .TypeChord(EKeys::LeftControl, EKeys::V)
1971 Вызывает TEST_TRUE(Sequence->Perform())
1972 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("1234"))
1973 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::D1), TEXT("aBc"))
```

<a id="sym-814130"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402::__anon059a481710702

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1977 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710402::__anon059a481710702()
```

Лямбда AST · строки 1977–1989

```
1976 Захват лямбды — [this]
1978 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("C2"));
1979 Вызывает Element->Focus()
1981 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
1982 Вызывает Sequence->Actions() .Type(EKeys::A) .Type(EKeys::One) .Type(TEXT('\x00E6'))
1987 Вызывает TEST_TRUE(Sequence->Perform())
1988 Вызывает TEST_EQUAL(SuiteViewModel->GetFormString(EFormElement::C2), TEXT("A1\x00E6"))
```

<a id="sym-814131"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710802

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1993 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710802()
```

Лямбда AST · строки 1993–2024

```
1992 Захват лямбды — [this]
1994 Вызывает It("should simulate a key up event of the specified key", EAsyncExecution::ThreadPool, [this]() { FDriverSequenceRef PressSequence = Driver->CreateSequence(); PressSequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt); TEST_TRUE(PressSequence->Perform()); FDriverSequenceRef ReleaseSequence = Driver->CreateSequence(); ReleaseSequence->Actions() .Release(EKeys::LeftShift) .Release(EKeys::LeftControl) .Release(EKeys::LeftAlt) .Release(EKeys::RightShift) .Release(EKeys::RightControl) .Release(EKeys::RightAlt); TEST_TRUE(ReleaseSequence->Perform()); FModifierKeysState ModifierKeys = Driver->GetModifierKeys(); TEST_FALSE(ModifierKeys.IsLeftShiftDown()); TEST_FALSE(ModifierKeys.IsLeftControlDown()); TEST_FALSE(ModifierKeys.IsLeftAltDown()); TEST_FALSE(ModifierKeys.IsRightShiftDown()); TEST_FALSE(ModifierKeys.IsRightControlDown()); TEST_FALSE(ModifierKeys.IsRightAltDown()); })
```

<a id="sym-814132"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710802::__anon059a481710902

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 1995 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710802::__anon059a481710902()
```

Лямбда AST · строки 1995–2023

```
1994 Захват лямбды — [this]
1996 Объявляет — FDriverSequenceRef PressSequence = Driver->CreateSequence();
1997 Вызывает PressSequence->Actions() .Press(EKeys::LeftShift) .Press(EKeys::LeftControl) .Press(EKeys::LeftAlt) .Press(EKeys::RightShift) .Press(EKeys::RightControl) .Press(EKeys::RightAlt)
2004 Вызывает TEST_TRUE(PressSequence->Perform())
2006 Объявляет — FDriverSequenceRef ReleaseSequence = Driver->CreateSequence();
2007 Вызывает ReleaseSequence->Actions() .Release(EKeys::LeftShift) .Release(EKeys::LeftControl) .Release(EKeys::LeftAlt) .Release(EKeys::RightShift) .Release(EKeys::RightControl) .Release(EKeys::RightAlt)
2014 Вызывает TEST_TRUE(ReleaseSequence->Perform())
2016 Объявляет — FModifierKeysState ModifierKeys = Driver->GetModifierKeys();
2017 Вызывает TEST_FALSE(ModifierKeys.IsLeftShiftDown())
2018 Вызывает TEST_FALSE(ModifierKeys.IsLeftControlDown())
2019 Вызывает TEST_FALSE(ModifierKeys.IsLeftAltDown())
2020 Вызывает TEST_FALSE(ModifierKeys.IsRightShiftDown())
2021 Вызывает TEST_FALSE(ModifierKeys.IsRightControlDown())
2022 Вызывает TEST_FALSE(ModifierKeys.IsRightAltDown())
```

<a id="sym-814133"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710a02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 2027 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710a02()
```

Лямбда AST · строки 2027–2039

```
2026 Захват лямбды — [this]
2028 Вызывает It("should change the default user focus to the element", EAsyncExecution::ThreadPool, [this]() { FDriverElementRef Element = Driver->FindElement(By::Id("KeyA")); FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Focus(Element); TEST_TRUE(Sequence->Perform()); TEST_TRUE(Element->IsFocused()); })
```

<a id="sym-814134"></a>

## END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710a02::__anon059a481710b02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 2029 · function

```
END_DEFINE_SPEC::__anon059a4817b002::__anon059a481710a02::__anon059a481710b02()
```

Лямбда AST · строки 2029–2038

```
2028 Захват лямбды — [this]
2030 Объявляет — FDriverElementRef Element = Driver->FindElement(By::Id("KeyA"));
2032 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
2033 Вызывает Sequence->Actions() .Focus(Element)
2036 Вызывает TEST_TRUE(Sequence->Perform())
2037 Вызывает TEST_TRUE(Element->IsFocused())
```

<a id="sym-814135"></a>

## END_DEFINE_SPEC::__anon059a481710c02

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriver.spec.cpp, строка 2042 · function

```
END_DEFINE_SPEC::__anon059a481710c02()
```

Лямбда AST · строки 2042–2045

```
2042 Захват лямбды — [this]
2043 Вызывает Driver.Reset()
2044 Вызывает IAutomationDriverModule::Get().Disable()
```

<a id="sym-814136"></a>

## FAutomationDriverSpecSuiteViewModel::~FAutomationDriverSpecSuiteViewModel

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 14 · function

```
FAutomationDriverSpecSuiteViewModel::~FAutomationDriverSpecSuiteViewModel()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-814137"></a>

## FAutomationDriverSpecSuiteViewModel::GetFormText

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 17 · function

```
FText FAutomationDriverSpecSuiteViewModel::GetFormText(EFormElement Element) const
```

Возвращает результат FormTextMap.FindOrAdd с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FormTextMap.FindOrAdd(Element)
```

<a id="sym-814138"></a>

## FAutomationDriverSpecSuiteViewModel::GetFormString

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 22 · function

```
FString FAutomationDriverSpecSuiteViewModel::GetFormString(EFormElement Element) const
```

AST · строки 22–25

```
24 Возвращает FormTextMap.FindOrAdd(Element).ToString()
```

<a id="sym-814139"></a>

## FAutomationDriverSpecSuiteViewModel::OnFormTextCommitted

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 27 · function

```
void FAutomationDriverSpecSuiteViewModel::OnFormTextCommitted(const FText & InText,ETextCommit::Type InCommitType,EFormElement Element)
```

Передаёт управление FormTextMap.Add с аргументами Element, InText. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FormTextMap.Add(Element, InText)
```

<a id="sym-814140"></a>

## FAutomationDriverSpecSuiteViewModel::OnFormTextChanged

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 32 · function

```
void FAutomationDriverSpecSuiteViewModel::OnFormTextChanged(const FText & InText,EFormElement Element)
```

Передаёт управление FormTextMap.Add с аргументами Element, InText. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FormTextMap.Add(Element, InText)
```

<a id="sym-814141"></a>

## FAutomationDriverSpecSuiteViewModel::GetDocuments

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 37 · function

```
TArray<TSharedRef<FDocumentInfo>> & FAutomationDriverSpecSuiteViewModel::GetDocuments()
```

Границы Ctags · строки 37–40

```
39 Возвращает Documents
```

<a id="sym-814142"></a>

## FAutomationDriverSpecSuiteViewModel::DocumentButtonClicked

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 42 · function

```
FReply FAutomationDriverSpecSuiteViewModel::DocumentButtonClicked(TSharedRef<FDocumentInfo> Document)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FReply::Handled()
```

<a id="sym-814143"></a>

## FAutomationDriverSpecSuiteViewModel::IsKeyEnabled

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 47 · function

```
bool FAutomationDriverSpecSuiteViewModel::IsKeyEnabled(EPianoKey Key) const
```

AST · строки 47–62

```
49 Если (KeyResetDelay.IsZero())
51   Возвращает true
54 Объявляет — const FDateTime* LastClick = LastKeyClick.Find(Key);
56 Если (LastClick == nullptr)
58   Возвращает true
61 Возвращает FDateTime::Now() - *LastClick > KeyResetDelay
```

<a id="sym-814144"></a>

## FAutomationDriverSpecSuiteViewModel::KeyClicked

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 64 · function

```
FReply FAutomationDriverSpecSuiteViewModel::KeyClicked(EPianoKey Key)
```

AST · строки 64–70

```
66 Обновляет ActionSequence операцией += с FPianoKeyExtensions::ToString(Key)
68 Вызывает LastKeyClick.Add(Key, FDateTime::Now())
69 Возвращает FReply::Handled()
```

<a id="sym-814145"></a>

## FAutomationDriverSpecSuiteViewModel::KeyHovered

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 72 · function

```
void FAutomationDriverSpecSuiteViewModel::KeyHovered(EPianoKey Key)
```

AST · строки 72–78

```
74 Если (bRecordHoverSequence)
76   Обновляет ActionSequence операцией += с FPianoKeyExtensions::ToString(Key)
```

<a id="sym-814146"></a>

## FAutomationDriverSpecSuiteViewModel::GetKeySequence

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 80 · function

```
FString FAutomationDriverSpecSuiteViewModel::GetKeySequence() const
```

AST · строки 80–83

```
82 Возвращает ActionSequence
```

<a id="sym-814147"></a>

## FAutomationDriverSpecSuiteViewModel::GetKeySequenceText

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 85 · function

```
FText FAutomationDriverSpecSuiteViewModel::GetKeySequenceText() const
```

Возвращает результат FText::FromString с аргументами ActionSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FText::FromString(ActionSequence)
```

<a id="sym-814148"></a>

## FAutomationDriverSpecSuiteViewModel::GetKeyResetDelay

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 90 · function

```
FTimespan FAutomationDriverSpecSuiteViewModel::GetKeyResetDelay() const
```

AST · строки 90–93

```
92 Возвращает KeyResetDelay
```

<a id="sym-814149"></a>

## FAutomationDriverSpecSuiteViewModel::SetKeyResetDelay

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 95 · function

```
void FAutomationDriverSpecSuiteViewModel::SetKeyResetDelay(FTimespan Delay)
```

Выполняет присваивание KeyResetDelay из Delay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в KeyResetDelay значение Delay
```

<a id="sym-814150"></a>

## FAutomationDriverSpecSuiteViewModel::SetRecordKeyHoverSequence

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 100 · function

```
void FAutomationDriverSpecSuiteViewModel::SetRecordKeyHoverSequence(bool Value)
```

Выполняет присваивание bRecordHoverSequence из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в bRecordHoverSequence значение Value
```

<a id="sym-814151"></a>

## FAutomationDriverSpecSuiteViewModel::GetRecordKeyHoverSequence

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 105 · function

```
bool FAutomationDriverSpecSuiteViewModel::GetRecordKeyHoverSequence() const
```

AST · строки 105–108

```
107 Возвращает bRecordHoverSequence
```

<a id="sym-814152"></a>

## FAutomationDriverSpecSuiteViewModel::SetPianoVisibility

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 110 · function

```
void FAutomationDriverSpecSuiteViewModel::SetPianoVisibility(EVisibility Value)
```

Выполняет присваивание PianoVisibility из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в PianoVisibility значение Value
```

<a id="sym-814153"></a>

## FAutomationDriverSpecSuiteViewModel::GetPianoVisibility

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 115 · function

```
EVisibility FAutomationDriverSpecSuiteViewModel::GetPianoVisibility() const
```

AST · строки 115–118

```
117 Возвращает PianoVisibility
```

<a id="sym-814154"></a>

## FAutomationDriverSpecSuiteViewModel::Reset

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 120 · function

```
void FAutomationDriverSpecSuiteViewModel::Reset()
```

AST · строки 120–128

```
122 Записывает в PianoVisibility значение EVisibility::Visible
123 Записывает в bRecordHoverSequence значение false
124 Вызывает ActionSequence.Empty()
125 Вызывает LastKeyClick.Empty()
126 Вызывает FormTextMap.Empty()
127 Записывает в KeyResetDelay значение FTimespan::Zero()
```

<a id="sym-814155"></a>

## FAutomationDriverSpecSuiteViewModel::FAutomationDriverSpecSuiteViewModel

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 132 · function

```
FAutomationDriverSpecSuiteViewModel::FAutomationDriverSpecSuiteViewModel()
```

AST · строки 132–136

```
133 Инициализирует — : ActionSequence() , KeyResetDelay() , LastKeyClick()
136 Пустое тело функции.
```

<a id="sym-814156"></a>

## FAutomationDriverSpecSuiteViewModel::Initialize

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 138 · function

```
void FAutomationDriverSpecSuiteViewModel::Initialize()
```

AST · строки 138–147

```
140 Вызывает Documents.Empty(200)
141 Цикл — for (int32 Index = 0; Index < 200; ++Index)
143   Вызывает Documents.Add(MakeShareable(new FDocumentInfo(FText::FromString("Document " + FString::FormatAsNumber(Index + 1)), Index + 1)))
146 Вызывает Reset()
```

<a id="sym-814157"></a>

## FSpecSuiteViewModelFactory::Create

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.cpp, строка 165 · function

```
TSharedRef<IAutomationDriverSpecSuiteViewModel> FSpecSuiteViewModelFactory::Create()
```

AST · строки 165–170

```
167 Объявляет — TSharedRef<FAutomationDriverSpecSuiteViewModel> Instance = MakeShareable(new FAutomationDriverSpecSuiteViewModel());
168 Вызывает Instance->Initialize()
169 Возвращает Instance
```

<a id="sym-814158"></a>

## FPianoKeyExtensions::ToString

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 39 · function

```
FString FPianoKeyExtensions::ToString(EPianoKey Key)
```

AST · строки 39–109

```
41 Выбор ветви — switch (Key)
43   Ветка EPianoKey::AFlat
44     Возвращает TEXT("Ab")
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EPianoKey::A
47     Возвращает TEXT("A")
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EPianoKey::ASharp
50     Возвращает TEXT("A#")
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EPianoKey::BFlat
53     Возвращает TEXT("Bb")
54     Выходит из ближайшего цикла или switch — break;
55   Ветка EPianoKey::B
56     Возвращает TEXT("B")
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EPianoKey::BSharp
59     Возвращает TEXT("B#")
60     Выходит из ближайшего цикла или switch — break;
61   Ветка EPianoKey::CFlat
62     Возвращает TEXT("Cb")
63     Выходит из ближайшего цикла или switch — break;
64   Ветка EPianoKey::C
65     Возвращает TEXT("C")
66     Выходит из ближайшего цикла или switch — break;
67   Ветка EPianoKey::CSharp
68     Возвращает TEXT("C#")
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EPianoKey::DFlat
71     Возвращает TEXT("Db")
72     Выходит из ближайшего цикла или switch — break;
73   Ветка EPianoKey::D
74     Возвращает TEXT("D")
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EPianoKey::DSharp
77     Возвращает TEXT("D#")
78     Выходит из ближайшего цикла или switch — break;
79   Ветка EPianoKey::EFlat
80     Возвращает TEXT("Eb")
81     Выходит из ближайшего цикла или switch — break;
82   Ветка EPianoKey::E
83     Возвращает TEXT("E")
84     Выходит из ближайшего цикла или switch — break;
85   Ветка EPianoKey::ESharp
86     Возвращает TEXT("E#")
87     Выходит из ближайшего цикла или switch — break;
88   Ветка EPianoKey::FFlat
89     Возвращает TEXT("Fb")
90     Выходит из ближайшего цикла или switch — break;
91   Ветка EPianoKey::F
92     Возвращает TEXT("F")
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EPianoKey::FSharp
95     Возвращает TEXT("F#")
96     Выходит из ближайшего цикла или switch — break;
97   Ветка EPianoKey::GFlat
98     Возвращает TEXT("Gb")
99     Выходит из ближайшего цикла или switch — break;
100   Ветка EPianoKey::G
101     Возвращает TEXT("G")
102     Выходит из ближайшего цикла или switch — break;
103   Ветка EPianoKey::GSharp
104     Возвращает TEXT("G#")
105     Выходит из ближайшего цикла или switch — break;
108 Возвращает TEXT("Unknown Key")
```

<a id="sym-814159"></a>

## FPianoKeyExtensions::ToText

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 111 · function

```
FText FPianoKeyExtensions::ToText(EPianoKey Key)
```

AST · строки 111–114

```
113 Возвращает FText::FromString(ToString(Key))
```

<a id="sym-814160"></a>

## FDocumentInfo::FDocumentInfo

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 130 · function

```
FDocumentInfo::FDocumentInfo(const FText & InDisplayName,int32 InNumber)
```

AST · строки 130–133

```
131 Инициализирует — : DisplayName(InDisplayName) , Number(InNumber)
133 Пустое тело функции.
```

<a id="sym-814161"></a>

## IAutomationDriverSpecSuiteViewModel::~IAutomationDriverSpecSuiteViewModel

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 143 · function

```
IAutomationDriverSpecSuiteViewModel::~IAutomationDriverSpecSuiteViewModel()
```

AST · строки 143–144

```
144 Пустое тело функции.
```

<a id="sym-814162"></a>

## IAutomationDriverSpecSuiteViewModel::GetFormText

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 147 · prototype

```
FText IAutomationDriverSpecSuiteViewModel::GetFormText(EFormElement Element) const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814163"></a>

## IAutomationDriverSpecSuiteViewModel::GetFormString

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 150 · prototype

```
FString IAutomationDriverSpecSuiteViewModel::GetFormString(EFormElement Element) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814164"></a>

## IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 153 · prototype

```
void IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted(const FText & InText,ETextCommit::Type InCommitType,EFormElement Element)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814165"></a>

## IAutomationDriverSpecSuiteViewModel::OnFormTextChanged

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 156 · prototype

```
void IAutomationDriverSpecSuiteViewModel::OnFormTextChanged(const FText & InText,EFormElement Element)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814166"></a>

## IAutomationDriverSpecSuiteViewModel::GetDocuments

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 159 · prototype

```
TArray<TSharedRef<FDocumentInfo>> & IAutomationDriverSpecSuiteViewModel::GetDocuments()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814167"></a>

## IAutomationDriverSpecSuiteViewModel::DocumentButtonClicked

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 162 · prototype

```
FReply IAutomationDriverSpecSuiteViewModel::DocumentButtonClicked(TSharedRef<FDocumentInfo> Document)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814168"></a>

## IAutomationDriverSpecSuiteViewModel::IsKeyEnabled

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 165 · prototype

```
bool IAutomationDriverSpecSuiteViewModel::IsKeyEnabled(EPianoKey Key) const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814169"></a>

## IAutomationDriverSpecSuiteViewModel::KeyClicked

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 168 · prototype

```
FReply IAutomationDriverSpecSuiteViewModel::KeyClicked(EPianoKey Key)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814170"></a>

## IAutomationDriverSpecSuiteViewModel::KeyHovered

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 171 · prototype

```
void IAutomationDriverSpecSuiteViewModel::KeyHovered(EPianoKey Key)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814171"></a>

## IAutomationDriverSpecSuiteViewModel::GetKeySequence

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 174 · prototype

```
FString IAutomationDriverSpecSuiteViewModel::GetKeySequence() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814172"></a>

## IAutomationDriverSpecSuiteViewModel::GetKeySequenceText

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 177 · prototype

```
FText IAutomationDriverSpecSuiteViewModel::GetKeySequenceText() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814173"></a>

## IAutomationDriverSpecSuiteViewModel::GetKeyResetDelay

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 180 · prototype

```
FTimespan IAutomationDriverSpecSuiteViewModel::GetKeyResetDelay() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814174"></a>

## IAutomationDriverSpecSuiteViewModel::SetKeyResetDelay

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 183 · prototype

```
void IAutomationDriverSpecSuiteViewModel::SetKeyResetDelay(FTimespan Delay)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814175"></a>

## IAutomationDriverSpecSuiteViewModel::SetRecordKeyHoverSequence

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 186 · prototype

```
void IAutomationDriverSpecSuiteViewModel::SetRecordKeyHoverSequence(bool Value)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814176"></a>

## IAutomationDriverSpecSuiteViewModel::GetRecordKeyHoverSequence

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 189 · prototype

```
bool IAutomationDriverSpecSuiteViewModel::GetRecordKeyHoverSequence() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814177"></a>

## IAutomationDriverSpecSuiteViewModel::SetPianoVisibility

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 192 · prototype

```
void IAutomationDriverSpecSuiteViewModel::SetPianoVisibility(EVisibility Value)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814178"></a>

## IAutomationDriverSpecSuiteViewModel::GetPianoVisibility

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 195 · prototype

```
EVisibility IAutomationDriverSpecSuiteViewModel::GetPianoVisibility() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814179"></a>

## IAutomationDriverSpecSuiteViewModel::Reset

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 198 · prototype

```
void IAutomationDriverSpecSuiteViewModel::Reset()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814180"></a>

## FSpecSuiteViewModelFactory::Create

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverSpecSuiteViewModel.h, строка 204 · prototype

```
TSharedRef<IAutomationDriverSpecSuiteViewModel> FSpecSuiteViewModelFactory::Create()
```

[Разбор связанной реализации](symbols-0815.md#sym-814157)

<a id="sym-814181"></a>

## FAutomationDriverTestsModule::StartupModule

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverTests.cpp, строка 8 · function

```
void FAutomationDriverTestsModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-814182"></a>

## FAutomationDriverTestsModule::ShutdownModule

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/AutomationDriverTests.cpp, строка 12 · function

```
void FAutomationDriverTestsModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-814183"></a>

## SAutomationDriverSpecSuiteImpl::~SAutomationDriverSpecSuiteImpl

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 20 · function

```
SAutomationDriverSpecSuiteImpl::~SAutomationDriverSpecSuiteImpl()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-814184"></a>

## SAutomationDriverSpecSuiteImpl::Construct

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 23 · function

```
void SAutomationDriverSpecSuiteImpl::Construct(const FArguments & InArgs,const TSharedRef<IAutomationDriverSpecSuiteViewModel> & InViewModel)
```

AST · строки 23–282

```
25 Записывает в ViewModel значение InViewModel
26 Вызывает AddMetadata(FDriverMetaData::Id("Suite"))
28 Объявляет — TSharedRef<SScrollBar> TilesScrollbar = SNew(SScrollBar);
30 Операция — SAssignNew(WindowContents, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetKeySequenceText) .AddMetaData(FDriverMetaData::Id("KeySequence")) .Tag("Duplicate") ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) .AddMetaData(FDriverMetaData::Id("UserForm")) .Tag("Form") + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .AddMetaData(FDriverMetaData::Id("RowA")) .Tag("Rows") + SHorizontalBox::Slot() .Padding(5, 5) [ SNew(SEditableTextBox) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetFormText, EFormElement::A1) .OnTextChanged(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextChanged, EFormElement::A1) .OnTextCommitted(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted, EFormElement::A1) .AddMetaData(FDriverMetaData::Id("A1")) .AddMetaData(FDriverMetaData::Id("DuplicateId")) .Tag("TextBox") ] + SHorizontalBox::Slot() .Padding(5, 5) [ SNew(SEditableTextBox) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetFormText, EFormElement::A2) .OnTextChanged(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextChanged, EFormElement::A2) .OnTextCommitted(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted, EFormElement::A2) .AddMetaData(FDriverMetaData::Id("A2")) .Tag("TextBox") ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .AddMetaData(FDriverMetaData::Id("RowB")) .Tag("Rows") + SHorizontalBox::Slot() .Padding(5, 5) [ SNew(SEditableTextBox) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetFormText, EFormElement::B1) .OnTextChanged(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextChanged, EFormElement::B1) .OnTextCommitted(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted, EFormElement::B1) .AddMetaData(FDriverMetaData::Id("B1")) .Tag("TextBox") ] + SHorizontalBox::Slot() .Padding(5, 5) [ SNew(SEditableTextBox) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetFormText, EFormElement::B2) .OnTextChanged(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextChanged, EFormElement::B2) .OnTextCommitted(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted, EFormElement::B2) .AddMetaData(FDriverMetaData::Id("B2")) .Tag("TextBox") ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .AddMetaData(FDriverMetaData::Id("RowC")) .Tag("Rows") + SHorizontalBox::Slot() .Padding(5, 5) [ SNew(SEditableTextBox) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetFormText, EFormElement::C1) .OnTextChanged(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextChanged, EFormElement::C1) .OnTextCommitted(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted, EFormElement::C1) .AddMetaData(FDriverMetaData::Id("C1")) .Tag("TextBox") ] + SHorizontalBox::Slot() .Padding(5, 5) [ SNew(SEditableTextBox) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetFormText, EFormElement::C2) .OnTextChanged(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextChanged, EFormElement::C2) .OnTextCommitted(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted, EFormElement::C2) .AddMetaData(FDriverMetaData::Id("C2")) .Tag("TextBox") ] ] + SVerticalBox::Slot() .Padding(5, 5) [ SNew(SMultiLineEditableTextBox) .Text(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetFormText, EFormElement::D1) .OnTextChanged(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextChanged, EFormElement::D1) .OnTextCommitted(InViewModel, &IAutomationDriverSpecSuiteViewModel::OnFormTextCommitted, EFormElement::D1) .AddMetaData(FDriverMetaData::Id("D1")) .Tag("TextBox") ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) .AddMetaData(FDriverMetaData::Id("Documents")) .Tag("Documents") + SHorizontalBox::Slot() .Padding(5, 5) [ SAssignNew(DocumentList, SListView<TSharedRef<FDocumentInfo>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&InViewModel->GetDocuments()) .OnGenerateRow(this, &SAutomationDriverSpecSuiteImpl::GenerateListRow) .Tag("List") ] + SHorizontalBox::Slot() .Padding(5, 5) [ SNew(SHorizontalBox) .Tag("Tiles") + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) [ TilesScrollbar ] ] + SHorizontalBox::Slot() [ SAssignNew(DocumentTiles, STileView<TSharedRef<FDocumentInfo>>) .ItemHeight(48) .ItemWidth(80) .SelectionMode(ESelectionMode::None) .ListItemsSource(&InViewModel->GetDocuments()) .OnGenerateTile(this, &SAutomationDriverSpecSuiteImpl::GenerateListRow) .ExternalScrollbar(TilesScrollbar) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) [ TilesScrollbar ] ] ] + SHorizontalBox::Slot() .Padding(5, 5) [ SAssignNew(DocumentScrollBox, SScrollBox) ] ] + SVerticalBox::Slot() [ SNew(SOverlay) .AddMetaData(FDriverMetaData::Id("Piano")) .Tag("Keyboard") + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetPianoVisibility) + SHorizontalBox::Slot() [ ConstructPianoKey(EPianoKey::A) ] + SHorizontalBox::Slot() [ ConstructPianoKey(EPianoKey::B) ] + SHorizontalBox::Slot() [ ConstructPianoKey(EPianoKey::C) ] + SHorizontalBox::Slot() [ ConstructPianoKey(EPianoKey::D) ] + SHorizontalBox::Slot() [ ConstructPianoKey(EPianoKey::E) ] + SHorizontalBox::Slot() [ ConstructPianoKey(EPianoKey::F) ] + SHorizontalBox::Slot() [ ConstructPianoKey(EPianoKey::G) ] ] + SOverlay::Slot() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) .Visibility(InViewModel, &IAutomationDriverSpecSuiteViewModel::GetPianoVisibility) + SHorizontalBox::Slot() [ ConstructPianoKeyModifier(EPianoKey::A, EPianoKey::B) ] + SHorizontalBox::Slot() [ ConstructPianoKeyModifier(EPianoKey::B, EPianoKey::C) ] + SHorizontalBox::Slot() [ ConstructPianoKeyModifier(EPianoKey::C, EPianoKey::D) ] + SHorizontalBox::Slot() [ ConstructPianoKeyModifier(EPianoKey::D, EPianoKey::E) ] + SHorizontalBox::Slot() [ ConstructPianoKeyModifier(EPianoKey::E, EPianoKey::F) ] + SHorizontalBox::Slot() [ ConstructPianoKeyModifier(EPianoKey::F, EPianoKey::G) ] + SHorizontalBox::Slot() [ ConstructPianoKeyModifier(EPianoKey::G, EPianoKey::A) ] ] ]
266 Перебор — for (const TSharedRef<FDocumentInfo>& Document : ViewModel->GetDocuments())
268   Операция — DocumentScrollBox->AddSlot() [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(ViewModel.ToSharedRef(), &IAutomationDriverSpecSuiteViewModel::DocumentButtonClicked, Document)) .Text(Document->DisplayName) .Tag("Document") .AddMetaData(FDriverMetaData::Id(*("Document" + FString::FormatAsNumber(Document->Number)))) ]
278 Вызывает RestoreContents()
280 Вызывает GetKeyWidget(EPianoKey::A)->AddMetadata<FTagMetaData>(MakeShareable(new FTagMetaData("Duplicate")))
281 Вызывает GetKeyWidget(EPianoKey::E)->AddMetadata(FDriverMetaData::Id("DuplicateId"))
```

<a id="sym-814185"></a>

## SAutomationDriverSpecSuiteImpl::GenerateListRow

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 284 · function

```
TSharedRef<ITableRow> SAutomationDriverSpecSuiteImpl::GenerateListRow(TSharedRef<FDocumentInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 284–294

```
286 Возвращает SNew(STableRow< TSharedRef<FDocumentInfo> >, OwnerTable) [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(ViewModel.ToSharedRef(), &IAutomationDriverSpecSuiteViewModel::DocumentButtonClicked, InItem)) .Text(InItem->DisplayName) .Tag("Document") .AddMetaData(FDriverMetaData::Id(*("Document" + FString::FormatAsNumber(InItem->Number)))) ]
```

<a id="sym-814186"></a>

## SAutomationDriverSpecSuiteImpl::CreateKeyModifierMenu

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 296 · function

```
TSharedRef<SWidget> SAutomationDriverSpecSuiteImpl::CreateKeyModifierMenu(EPianoKey KeySharp,EPianoKey KeyFlat)
```

AST · строки 296–310

```
298 Возвращает SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ConstructPianoContextMenuKey(KeyFlat) ] + SHorizontalBox::Slot() [ ConstructPianoContextMenuKey(KeySharp) ] ]
```

<a id="sym-814187"></a>

## SAutomationDriverSpecSuiteImpl::ConstructPianoContextMenuKey

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 312 · function

```
TSharedRef<SWidget> SAutomationDriverSpecSuiteImpl::ConstructPianoContextMenuKey(EPianoKey Key)
```

AST · строки 312–315

```
314 Возвращает ConstructPianoKeyImpl(SharedThis(this), &SAutomationDriverSpecSuiteImpl::KeyClicked, Key)
```

<a id="sym-814188"></a>

## SAutomationDriverSpecSuiteImpl::ConstructPianoKey

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 317 · function

```
TSharedRef<SWidget> SAutomationDriverSpecSuiteImpl::ConstructPianoKey(EPianoKey Key)
```

AST · строки 317–320

```
319 Возвращает ConstructPianoKeyImpl(ViewModel.ToSharedRef(), &IAutomationDriverSpecSuiteViewModel::KeyClicked, Key)
```

<a id="sym-814189"></a>

## SAutomationDriverSpecSuiteImpl::KeyClicked

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 322 · function

```
FReply SAutomationDriverSpecSuiteImpl::KeyClicked(EPianoKey Key)
```

AST · строки 322–327

```
324 Вызывает CloseContextMenu(Key)
326 Возвращает ViewModel->KeyClicked(Key)
```

<a id="sym-814190"></a>

## SAutomationDriverSpecSuiteImpl::ConstructPianoKeyModifier

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 329 · function

```
TSharedRef<SWidget> SAutomationDriverSpecSuiteImpl::ConstructPianoKeyModifier(EPianoKey Key1,EPianoKey Key2)
```

AST · строки 329–357

```
331 Объявляет — TSharedPtr<SMenuAnchor> KeyMenuAnchor;
333 Объявляет — const EPianoKey Key1Sharp = (EPianoKey)((int32)Key1 + 1);
334 Объявляет — const EPianoKey Key2Flat = (EPianoKey)((int32)Key2 - 1);
336 Объявляет — const FString Key1SharpStr = FPianoKeyExtensions::ToString((EPianoKey)((int32)Key1 + 1));
337 Объявляет — const FString Key2FlatStr = FPianoKeyExtensions::ToString((EPianoKey)((int32)Key2 - 1));
339 Объявляет — TSharedRef<SWidget> Widget = SAssignNew(KeyMenuAnchor, SMenuAnchor) .Placement(MenuPlacement_Center) .OnGetMenuContent(this, &SAutomationDriverSpecSuiteImpl::CreateKeyModifierMenu, Key1Sharp, Key2Flat) [ SNew(SButton) .Text(FText::FromString(Key2FlatStr + TEXT("/") + Key1SharpStr)) .OnClicked(this, &SAutomationDriverSpecSuiteImpl::OpenContextMenu, Key1Sharp, Key2Flat) .HAlign(HAlign_Center) .AddMetaData(FDriverMetaData::Id(*(FString(TEXT("KeyModifier")) + Key1SharpStr))) .AddMetaData(FDriverMetaData::Id(*(FString(TEXT("KeyModifier")) + Key2FlatStr))) .Tag("KeyModifier") ];
353 Вызывает PianoKeyMenus.Add(Key1Sharp, KeyMenuAnchor)
354 Вызывает PianoKeyMenus.Add(Key2Flat, KeyMenuAnchor)
356 Возвращает Widget
```

<a id="sym-814191"></a>

## SAutomationDriverSpecSuiteImpl::OpenContextMenu

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 359 · function

```
FReply SAutomationDriverSpecSuiteImpl::OpenContextMenu(EPianoKey KeySharp,EPianoKey KeyFlat)
```

AST · строки 359–369

```
361 Объявляет — const TSharedPtr<SMenuAnchor>* Anchor = PianoKeyMenus.Find(KeySharp);
363 Если (Anchor != nullptr)
365   Вызывает (*Anchor)->SetIsOpen(true)
368 Возвращает FReply::Handled()
```

<a id="sym-814192"></a>

## SAutomationDriverSpecSuiteImpl::CloseContextMenu

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 371 · function

```
FReply SAutomationDriverSpecSuiteImpl::CloseContextMenu(EPianoKey KeySharp)
```

AST · строки 371–381

```
373 Объявляет — const TSharedPtr<SMenuAnchor>* Anchor = PianoKeyMenus.Find(KeySharp);
375 Если (Anchor != nullptr)
377   Вызывает (*Anchor)->SetIsOpen(false)
380 Возвращает FReply::Handled()
```

<a id="sym-814193"></a>

## SAutomationDriverSpecSuiteImpl::GetKeyWidget

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 383 · function

```
TSharedPtr<SWidget> SAutomationDriverSpecSuiteImpl::GetKeyWidget(EPianoKey Key) const
```

AST · строки 383–393

```
385 Объявляет — const TSharedPtr<SButton>* Button = PianoKeys.Find(Key);
387 Если (Button == nullptr)
389   Возвращает nullptr
392 Возвращает *Button
```

<a id="sym-814194"></a>

## SAutomationDriverSpecSuiteImpl::RestoreContents

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 395 · function

```
void SAutomationDriverSpecSuiteImpl::RestoreContents()
```

AST · строки 395–404

```
397 Операция — ChildSlot [ WindowContents.ToSharedRef() ]
402 Вызывает DocumentList->ScrollToTop()
403 Вызывает DocumentTiles->ScrollToTop()
```

<a id="sym-814195"></a>

## SAutomationDriverSpecSuiteImpl::RemoveContents

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 406 · function

```
void SAutomationDriverSpecSuiteImpl::RemoveContents()
```

AST · строки 406–412

```
408 Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-814196"></a>

## SAutomationDriverSpecSuiteImpl::ScrollDocumentsToTop

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 414 · function

```
void SAutomationDriverSpecSuiteImpl::ScrollDocumentsToTop()
```

AST · строки 414–419

```
416 Вызывает DocumentList->ScrollToTop()
417 Вызывает DocumentTiles->ScrollToTop()
418 Вызывает DocumentScrollBox->ScrollToStart()
```

<a id="sym-814197"></a>

## SAutomationDriverSpecSuiteImpl::ScrollDocumentsToBottom

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 421 · function

```
void SAutomationDriverSpecSuiteImpl::ScrollDocumentsToBottom()
```

AST · строки 421–426

```
423 Вызывает DocumentList->ScrollToBottom()
424 Вызывает DocumentTiles->ScrollToBottom()
425 Вызывает DocumentScrollBox->ScrollToEnd()
```

<a id="sym-814198"></a>

## SAutomationDriverSpecSuiteImpl::ConstructPianoKeyImpl

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 430 · function

```
TSharedRef<SWidget> SAutomationDriverSpecSuiteImpl::ConstructPianoKeyImpl(TSharedRef<UserClass> InUserObjectPtr,FOnClicked::TMethodPtr<UserClass,EPianoKey> InKeyClickHandler,EPianoKey Key)
```

AST · строки 430–446

```
432 Объявляет — TSharedRef<SButton> Button = SNew(SButton) .Text(FPianoKeyExtensions::ToText(Key)) .OnClicked(InUserObjectPtr, InKeyClickHandler, Key) .IsEnabled(ViewModel.ToSharedRef(), &IAutomationDriverSpecSuiteViewModel::IsKeyEnabled, Key) .OnHovered(ViewModel.ToSharedRef(), &IAutomationDriverSpecSuiteViewModel::KeyHovered, Key) .VAlign(VAlign_Bottom) .HAlign(HAlign_Center) .ContentPadding(FMargin(5, 0, 5, 10)) .Tag("Key") .AddMetaData(FDriverMetaData::Id(*(FString(TEXT("Key")) + FPianoKeyExtensions::ToString(Key))));
443 Вызывает PianoKeys.Add(Key, Button)
445 Возвращает Button
```

<a id="sym-814199"></a>

## SAutomationDriverSpecSuite::New

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.cpp, строка 461 · function

```
TSharedRef<SAutomationDriverSpecSuite> SAutomationDriverSpecSuite::New()
```

AST · строки 461–464

```
463 Возвращает MakeShareable(new SAutomationDriverSpecSuiteImpl())
```

<a id="sym-814200"></a>

## SAutomationDriverSpecSuite::SLATE_USER_ARGS

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.h, строка 15 · function

```
SAutomationDriverSpecSuite::SLATE_USER_ARGS(SAutomationDriverSpecSuite)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-814201"></a>

## SAutomationDriverSpecSuite::SLATE_END_ARGS

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.h, строка 17 · prototype

```
SAutomationDriverSpecSuite::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-814202"></a>

## SAutomationDriverSpecSuite::GetKeyWidget

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.h, строка 21 · prototype

```
TSharedPtr<SWidget> SAutomationDriverSpecSuite::GetKeyWidget(EPianoKey Key) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814203"></a>

## SAutomationDriverSpecSuite::RestoreContents

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.h, строка 23 · prototype

```
void SAutomationDriverSpecSuite::RestoreContents()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814204"></a>

## SAutomationDriverSpecSuite::RemoveContents

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.h, строка 25 · prototype

```
void SAutomationDriverSpecSuite::RemoveContents()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814205"></a>

## SAutomationDriverSpecSuite::ScrollDocumentsToTop

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.h, строка 27 · prototype

```
void SAutomationDriverSpecSuite::ScrollDocumentsToTop()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814206"></a>

## SAutomationDriverSpecSuite::ScrollDocumentsToBottom

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Private/SAutomationDriverSpecSuite.h, строка 29 · prototype

```
void SAutomationDriverSpecSuite::ScrollDocumentsToBottom()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-814207"></a>

## FAutomationDriverTestsModule::StartupModule

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Public/AutomationDriverTests.h, строка 12 · prototype

```
void FAutomationDriverTestsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0815.md#sym-814181)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-814208"></a>

## FAutomationDriverTestsModule::ShutdownModule

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/Public/AutomationDriverTests.h, строка 13 · prototype

```
void FAutomationDriverTestsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0815.md#sym-814182)

<a id="sym-814209"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(AssertionTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-814210"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 16 · function

```
CQTests::TEST_METHOD(AssertFail_WithMessage_AddsError)
```

AST · строки 16–20

```
18 Вызывает Assert.ExpectError(AnyError)
19 Вызывает Assert.Fail(AnyError)
```

<a id="sym-814211"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 23 · function

```
PRAGMA_DISABLE_UNREACHABLE_CODE_WARNINGS CQTests::TEST_METHOD(AssertFail_Macro_AddsErrorAndExits)
```

AST · строки 23–28

```
25 Вызывает Assert.ExpectError(ExpectedError)
26 Вызывает ASSERT_FAIL(ExpectedError)
27 Вызывает ASSERT_FAIL(TEXT("It should not assert after the first expected assert since it exits"))
```

<a id="sym-814212"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 31 · function

```
PRAGMA_RESTORE_UNREACHABLE_CODE_WARNINGS CQTests::TEST_METHOD(Assertions_Accept_RawStrings)
```

AST · строки 31–35

```
33 Вызывает Asserter.ExpectError("Hello World")
34 Вызывает Asserter.Fail("Hello World")
```

<a id="sym-814213"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 37 · function

```
CQTests::TEST_METHOD(Assertions_Accept_TCharArrays)
```

AST · строки 37–41

```
39 Вызывает Asserter.ExpectError(TEXT("Hello World"))
40 Вызывает Asserter.Fail(TEXT("Hello World"))
```

<a id="sym-814214"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 43 · function

```
CQTests::TEST_METHOD(Assertions_Accept_FStrings)
```

AST · строки 43–48

```
45 Объявляет — FString message = TEXT("Hello World");
46 Вызывает Asserter.ExpectError(message)
47 Вызывает Asserter.Fail(message)
```

<a id="sym-814215"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 50 · function

```
CQTests::TEST_METHOD(AssertExpectError_WithMultipleErrors_Succeeds)
```

AST · строки 50–56

```
52 Вызывает Asserter.ExpectError(AnyError, 3)
53 Вызывает Asserter.Fail("One")
54 Вызывает Asserter.Fail("Two")
55 Вызывает Asserter.Fail("Three")
```

<a id="sym-814216"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 58 · function

```
CQTests::TEST_METHOD(AsserterExpectError_WithZeroExpected_AcceptsAnyNumber)
```

AST · строки 58–64

```
60 Вызывает Asserter.ExpectError(AnyError, 0)
61 Вызывает Asserter.Fail("One")
62 Вызывает Asserter.Fail("Two")
63 Вызывает Asserter.Fail("Three")
```

<a id="sym-814217"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 66 · function

```
CQTests::TEST_METHOD(AssertExpectError_WithMatchingError_Succeeds)
```

AST · строки 66–70

```
68 Вызывает Asserter.ExpectError("Hello World")
69 Вызывает Asserter.Fail("Hello World")
```

<a id="sym-814218"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 72 · function

```
CQTests::TEST_METHOD(AssertExpectError_WithRegexSymbols_EscapesRegex)
```

AST · строки 72–76

```
74 Вызывает Asserter.ExpectError("[^abc]")
75 Вызывает Asserter.Fail("[^abc]")
```

<a id="sym-814219"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 78 · function

```
CQTests::TEST_METHOD(AssertExpectErrorRegex_WithRegex_Succeeds)
```

AST · строки 78–82

```
80 Вызывает Asserter.ExpectErrorRegex("\\w+")
81 Вызывает Asserter.Fail("abc")
```

<a id="sym-814220"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 87 · function

```
CQTests::TEST_METHOD(AssertTrue_WithTrue_Succeeds)
```

AST · строки 87–90

```
89 Вызывает ASSERT_THAT(IsTrue(true))
```

<a id="sym-814221"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 91 · function

```
CQTests::TEST_METHOD(AssertTrue_WithTrueAndErrorMessage_DoesNotAddErrorMessage)
```

AST · строки 91–94

```
93 Вызывает ASSERT_THAT(IsTrue(true, "Unexpected"))
```

<a id="sym-814222"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 95 · function

```
CQTests::TEST_METHOD(AssertTrue_WithFalse_AddsError)
```

AST · строки 95–99

```
97 Вызывает Assert.ExpectError(AnyError)
98 Вызывает ASSERT_THAT(IsTrue(false))
```

<a id="sym-814223"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 100 · function

```
CQTests::TEST_METHOD(AssertTrue_WithFalseAndError_AddsSpecificError)
```

AST · строки 100–104

```
102 Вызывает Assert.ExpectError(ExpectedError)
103 Вызывает ASSERT_THAT(IsTrue(false, ExpectedError))
```

<a id="sym-814224"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 106 · function

```
CQTests::TEST_METHOD(AssertFalse_WithFalse_Succeeds)
```

AST · строки 106–109

```
108 Вызывает ASSERT_THAT(IsFalse(false))
```

<a id="sym-814225"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 110 · function

```
CQTests::TEST_METHOD(AssertFalse_WithFalseAndErrorMessage_DoesNotAddErrorMessage)
```

AST · строки 110–113

```
112 Вызывает ASSERT_THAT(IsFalse(false, "Unexpected"))
```

<a id="sym-814226"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 114 · function

```
CQTests::TEST_METHOD(AssertFalse_WithTrue_AddsError)
```

AST · строки 114–118

```
116 Вызывает Assert.ExpectError(AnyError)
117 Вызывает ASSERT_THAT(IsFalse(true))
```

<a id="sym-814227"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 119 · function

```
CQTests::TEST_METHOD(AssertFalse_WithTrueAndError_AddsSpecificError)
```

AST · строки 119–123

```
121 Вызывает Assert.ExpectError(ExpectedError)
122 Вызывает ASSERT_THAT(IsFalse(true, ExpectedError))
```

<a id="sym-814228"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 128 · function

```
CQTests::TEST_METHOD(AssertEqual_WithSameInts_Succeeds)
```

AST · строки 128–131

```
130 Вызывает ASSERT_THAT(AreEqual(42, 42))
```

<a id="sym-814229"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 132 · function

```
CQTests::TEST_METHOD(AssertEqual_WithSameIntsAndErrorMessage_DoesNotAddErrorMessage)
```

AST · строки 132–135

```
134 Вызывает ASSERT_THAT(AreEqual(42, 42, "Unexpected"))
```

<a id="sym-814230"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 136 · function

```
CQTests::TEST_METHOD(AssertEqual_WithDifferentInts_AddsError)
```

AST · строки 136–140

```
138 Вызывает Assert.ExpectError(AnyError)
139 Вызывает ASSERT_THAT(AreEqual(42, 0))
```

<a id="sym-814231"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 141 · function

```
CQTests::TEST_METHOD(AssertEqual_WithDifferentIntsAndErrorMessage_AddsSpecificError)
```

AST · строки 141–145

```
143 Вызывает Assert.ExpectError(ExpectedError)
144 Вызывает ASSERT_THAT(AreEqual(42, 0, ExpectedError))
```

<a id="sym-814232"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 175 · function

```
CQTests::TEST_METHOD(AssertNotEqual_WithDifferentInts_Succeeds)
```

AST · строки 175–178

```
177 Вызывает ASSERT_THAT(AreNotEqual(42, 0))
```

<a id="sym-814233"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 179 · function

```
CQTests::TEST_METHOD(AssertNotEqual_WithDifferentAndErrorMessage_DoesNotAddErrorMessage)
```

AST · строки 179–182

```
181 Вызывает ASSERT_THAT(AreNotEqual(42, 0, "Unexpected"))
```

<a id="sym-814234"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 183 · function

```
CQTests::TEST_METHOD(AssertNotEqual_WithSameInts_AddsError)
```

AST · строки 183–187

```
185 Вызывает Assert.ExpectError(AnyError)
186 Вызывает ASSERT_THAT(AreNotEqual(42, 42))
```

<a id="sym-814235"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 188 · function

```
CQTests::TEST_METHOD(AssertNotEqual_WithSameIntsAndErrorMessage_AddsSpecificError)
```

AST · строки 188–192

```
190 Вызывает Assert.ExpectError(ExpectedError)
191 Вызывает ASSERT_THAT(AreNotEqual(42, 42, ExpectedError))
```

<a id="sym-814236"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 194 · function

```
CQTests::TEST_METHOD(AssertNear_WithSameDoubles_Succeeds)
```

AST · строки 194–197

```
196 Вызывает ASSERT_THAT(IsNear(3.14, 3.14, 0.001))
```

<a id="sym-814237"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 198 · function

```
CQTests::TEST_METHOD(AssertNear_WithSameDoublesAndErrorMessage_DoesNotAddErrorMessage)
```

AST · строки 198–201

```
200 Вызывает ASSERT_THAT(IsNear(3.14, 3.14, 0.001, "Unexpected"))
```

<a id="sym-814238"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 202 · function

```
CQTests::TEST_METHOD(AssertNear_WithSimilarDoubles_Succeeds)
```

AST · строки 202–205

```
204 Вызывает ASSERT_THAT(IsNear(3.0, 3.1, 1.0))
```

<a id="sym-814239"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 206 · function

```
CQTests::TEST_METHOD(AssertNear_WithDifferentDoubles_AddsError)
```

AST · строки 206–210

```
208 Вызывает Assert.ExpectError(AnyError)
209 Вызывает ASSERT_THAT(IsNear(1.0, 2.0, 0.001))
```

<a id="sym-814240"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 211 · function

```
CQTests::TEST_METHOD(AssertNear_WithDifferentDoublesAndError_AddsSpecificError)
```

AST · строки 211–215

```
213 Вызывает Assert.ExpectError(ExpectedError)
214 Вызывает ASSERT_THAT(IsNear(1.0, 2.0, 0.001, ExpectedError))
```

<a id="sym-814241"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 216 · function

```
CQTests::TEST_METHOD(AssertNear_WithSimilarDoubleWithinTolerance_Succeeds)
```

AST · строки 216–219

```
218 Вызывает ASSERT_THAT(IsNear(3.0, 3.001, 0.01))
```

<a id="sym-814242"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 220 · function

```
CQTests::TEST_METHOD(AssertNear_WithSimilarDoubleWithinNegativeTolerance_Succeeds)
```

AST · строки 220–223

```
222 Вызывает ASSERT_THAT(IsNear(3.0, 2.999, 0.01))
```

<a id="sym-814243"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 224 · function

```
CQTests::TEST_METHOD(AssertNear_WithSimilarDoubleOutsideTolerance_AddsError)
```

AST · строки 224–228

```
226 Вызывает Assert.ExpectError(AnyError)
227 Вызывает ASSERT_THAT(IsNear(3.0, 3.1, 0.01))
```

<a id="sym-814244"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 229 · function

```
CQTests::TEST_METHOD(AssertNear_WithSimilarDoubleOutsideNegativeTolerance_AddsError)
```

AST · строки 229–233

```
231 Вызывает Assert.ExpectError(AnyError)
232 Вызывает ASSERT_THAT(IsNear(3.0, 2.9, 0.01))
```

<a id="sym-814245"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 238 · function

```
CQTests::TEST_METHOD(AssertNull_WithNullPtr_Succeeds)
```

AST · строки 238–242

```
240 Объявляет — int* ptr = nullptr;
241 Вызывает ASSERT_THAT(IsNull(ptr))
```

<a id="sym-814246"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 243 · function

```
CQTests::TEST_METHOD(AssertNull_WithNullPtrAndErrorMessage_DoesNotAddError)
```

AST · строки 243–247

```
245 Объявляет — int* ptr = nullptr;
246 Вызывает ASSERT_THAT(IsNull(ptr, "Unexpected"))
```

<a id="sym-814247"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 248 · function

```
CQTests::TEST_METHOD(AssertNull_WithNonNull_AddsError)
```

AST · строки 248–254

```
250 Объявляет — int val = 42;
251 Объявляет — int* ptr = &val;
252 Вызывает Assert.ExpectError(AnyError)
253 Вызывает ASSERT_THAT(IsNull(ptr))
```

<a id="sym-814248"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 255 · function

```
CQTests::TEST_METHOD(AssertNull_WithNonNullAndErrorMessage_AddsSpecificErrorMessage)
```

AST · строки 255–261

```
257 Объявляет — int val = 42;
258 Объявляет — int* ptr = &val;
259 Вызывает Assert.ExpectError(ExpectedError)
260 Вызывает ASSERT_THAT(IsNull(ptr, ExpectedError))
```

<a id="sym-814249"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 262 · function

```
CQTests::TEST_METHOD(AssertNull_WithInvalidSharedPtr_Succeeds)
```

AST · строки 262–266

```
264 Объявляет — auto ptr = TSharedPtr<int>{};
265 Вызывает ASSERT_THAT(IsNull(ptr))
```

<a id="sym-814250"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 267 · function

```
CQTests::TEST_METHOD(AssertNull_WithValidSharedPtr_AddsError)
```

AST · строки 267–272

```
269 Объявляет — TSharedPtr<int> ptr = MakeShared<int>(42);
270 Вызывает Assert.ExpectError(AnyError)
271 Вызывает ASSERT_THAT(IsNull(ptr))
```

<a id="sym-814251"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 273 · function

```
CQTests::TEST_METHOD(AssertNull_WithInvalidUniquePtr_Succeeds)
```

AST · строки 273–277

```
275 Объявляет — TUniquePtr<int> ptr;
276 Вызывает ASSERT_THAT(IsNull(ptr))
```

<a id="sym-814252"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 278 · function

```
CQTests::TEST_METHOD(AssertNull_WithValidUniquePtr_AddsError)
```

AST · строки 278–283

```
280 Объявляет — TUniquePtr<int> ptr = MakeUnique<int>(42);
281 Вызывает Assert.ExpectError(AnyError)
282 Вызывает ASSERT_THAT(IsNull(ptr))
```

<a id="sym-814253"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 285 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithNullPtr_AddsError)
```

AST · строки 285–290

```
287 Объявляет — int* ptr = nullptr;
288 Вызывает Assert.ExpectError(AnyError)
289 Вызывает ASSERT_THAT(IsNotNull(ptr))
```

<a id="sym-814254"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 291 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithNullPtrAndError_AddsSpecificError)
```

AST · строки 291–296

```
293 Объявляет — int* ptr = nullptr;
294 Вызывает Assert.ExpectError(ExpectedError)
295 Вызывает ASSERT_THAT(IsNotNull(ptr, ExpectedError))
```

<a id="sym-814255"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 297 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithNonNull_Succeeds)
```

AST · строки 297–302

```
299 Объявляет — int val = 42;
300 Объявляет — int* ptr = &val;
301 Вызывает ASSERT_THAT(IsNotNull(ptr))
```

<a id="sym-814256"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 303 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithNonNullAndErrorMessage_DoesNotAddErrorMessage)
```

AST · строки 303–308

```
305 Объявляет — int val = 42;
306 Объявляет — int* ptr = &val;
307 Вызывает ASSERT_THAT(IsNotNull(ptr, "Unexpected"))
```

<a id="sym-814257"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 309 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithInvalidSharedPtr_AddsError)
```

AST · строки 309–314

```
311 Объявляет — auto ptr = TSharedPtr<int>{};
312 Вызывает Assert.ExpectError(AnyError)
313 Вызывает ASSERT_THAT(IsNotNull(ptr))
```

<a id="sym-814258"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 315 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithValidSharedPtr_Succeeds)
```

AST · строки 315–319

```
317 Объявляет — TSharedPtr<int> ptr = MakeShared<int>(42);
318 Вызывает ASSERT_THAT(IsNotNull(ptr))
```

<a id="sym-814259"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 320 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithInvalidUniquePtr_AddsError)
```

AST · строки 320–325

```
322 Объявляет — TUniquePtr<int> ptr;
323 Вызывает Assert.ExpectError(AnyError)
324 Вызывает ASSERT_THAT(IsNotNull(ptr))
```

<a id="sym-814260"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 326 · function

```
CQTests::TEST_METHOD(AssertNotNull_WithValidUniquePtr_Succeeds)
```

AST · строки 326–330

```
328 Объявляет — TUniquePtr<int> ptr = MakeUnique<int>(42);
329 Вызывает ASSERT_THAT(IsNotNull(ptr))
```

<a id="sym-814261"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 344 · function

```
CQTests::TEST_METHOD(AssertAreEqual_Text_Matching_Succeeds)
```

AST · строки 344–347

```
346 Вызывает ASSERT_THAT(AreEqual(SomeText, SomeText))
```

<a id="sym-814262"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 348 · function

```
CQTests::TEST_METHOD(AssertAreEqual_Text_Mismatch_AddsError)
```

AST · строки 348–352

```
350 Вызывает Assert.ExpectError(AnyError)
351 Вызывает ASSERT_THAT(AreEqual(SomeText, OtherText))
```

<a id="sym-814263"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 353 · function

```
CQTests::TEST_METHOD(AssertAreEqual_Text_DifferentCases_AddsError)
```

AST · строки 353–357

```
355 Вызывает Assert.ExpectError(AnyError)
356 Вызывает ASSERT_THAT(AreEqual(UpperText, LowerText))
```

<a id="sym-814264"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 358 · function

```
CQTests::TEST_METHOD(AssertAreEqual_Text_MismatchAndError_AddsSpecificError)
```

AST · строки 358–362

```
360 Вызывает Assert.ExpectError(ExpectedError)
361 Вызывает ASSERT_THAT(AreEqual(SomeText, OtherText, ExpectedError))
```

<a id="sym-814265"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 363 · function

```
CQTests::TEST_METHOD(AssertAreEqual_FString_Matching_Succeeds)
```

AST · строки 363–366

```
365 Вызывает ASSERT_THAT(AreEqual(SomeString, SomeString))
```

<a id="sym-814266"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 367 · function

```
CQTests::TEST_METHOD(AssertAreEqual_FString_Mismatch_AddsError)
```

AST · строки 367–371

```
369 Вызывает Assert.ExpectError(AnyError)
370 Вызывает ASSERT_THAT(AreEqual(SomeString, OtherString))
```

<a id="sym-814267"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 372 · function

```
CQTests::TEST_METHOD(AssertAreEqual_FString_MismatchAndError_AddsSpecificError)
```

AST · строки 372–376

```
374 Вызывает Assert.ExpectError(ExpectedError)
375 Вызывает ASSERT_THAT(AreEqual(SomeString, OtherString, ExpectedError))
```

<a id="sym-814268"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 377 · function

```
CQTests::TEST_METHOD(AssertAreEqual_FString_DifferentCases_AddsError)
```

AST · строки 377–381

```
379 Вызывает Assert.ExpectError(AnyError)
380 Вызывает ASSERT_THAT(AreEqual(SomeString.ToLower(), SomeString.ToUpper()))
```

<a id="sym-814269"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 383 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_Text_Matching_Succeeds)
```

AST · строки 383–386

```
385 Вызывает ASSERT_THAT(AreEqualIgnoreCase(SomeText, SomeText))
```

<a id="sym-814270"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 387 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_Text_Mismatch_AddsError)
```

AST · строки 387–391

```
389 Вызывает Assert.ExpectError(AnyError)
390 Вызывает ASSERT_THAT(AreEqualIgnoreCase(SomeText, OtherText))
```

<a id="sym-814271"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 392 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_Text_MismatchAndError_AddsSpecificError)
```

AST · строки 392–396

```
394 Вызывает Assert.ExpectError(ExpectedError)
395 Вызывает ASSERT_THAT(AreEqualIgnoreCase(SomeText, OtherText, ExpectedError))
```

<a id="sym-814272"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 397 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_Text_DifferentCases_Succeeds)
```

AST · строки 397–400

```
399 Вызывает ASSERT_THAT(AreEqualIgnoreCase(UpperText, LowerText))
```

<a id="sym-814273"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 401 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_FString_Matching_Succeeds)
```

AST · строки 401–404

```
403 Вызывает ASSERT_THAT(AreEqualIgnoreCase(SomeString, SomeString))
```

<a id="sym-814274"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 405 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_FString_Mismatch_AddsError)
```

AST · строки 405–409

```
407 Вызывает Assert.ExpectError(AnyError)
408 Вызывает ASSERT_THAT(AreEqualIgnoreCase(SomeString, OtherString))
```

<a id="sym-814275"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 410 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_FString_MismatchAndError_AddsSpecificError)
```

AST · строки 410–414

```
412 Вызывает Assert.ExpectError(ExpectedError)
413 Вызывает ASSERT_THAT(AreEqualIgnoreCase(SomeString, OtherString, ExpectedError))
```

<a id="sym-814276"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 415 · function

```
CQTests::TEST_METHOD(AssertAreEqualIgnoreCase_FString_DifferentCases_Succeeds)
```

AST · строки 415–418

```
417 Вызывает ASSERT_THAT(AreEqualIgnoreCase(SomeString.ToUpper(), SomeString.ToLower()))
```

<a id="sym-814277"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 420 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_Text_Matching_AddsError)
```

AST · строки 420–424

```
422 Вызывает Assert.ExpectError(AnyError)
423 Вызывает ASSERT_THAT(AreNotEqual(SomeText, SomeText))
```

<a id="sym-814278"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 425 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_Text_MatchingWithError_AddsSpecificError)
```

AST · строки 425–429

```
427 Вызывает Assert.ExpectError(ExpectedError)
428 Вызывает ASSERT_THAT(AreNotEqual(SomeText, SomeText, ExpectedError))
```

<a id="sym-814279"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 430 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_Text_Mismatch_Succeeds)
```

AST · строки 430–433

```
432 Вызывает ASSERT_THAT(AreNotEqual(SomeText, OtherText))
```

<a id="sym-814280"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 434 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_Text_MismatchWithError_Succeeds)
```

AST · строки 434–437

```
436 Вызывает ASSERT_THAT(AreNotEqual(SomeText, OtherText, "Unexpected"))
```

<a id="sym-814281"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 438 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_Text_DifferentCases_Succeeds)
```

AST · строки 438–441

```
440 Вызывает ASSERT_THAT(AreNotEqual(UpperText, LowerText))
```

<a id="sym-814282"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 442 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_FString_Matching_AddsError)
```

AST · строки 442–446

```
444 Вызывает Assert.ExpectError(AnyError)
445 Вызывает ASSERT_THAT(AreNotEqual(SomeString, SomeString))
```

<a id="sym-814283"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 447 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_FString_MatchingWithMessage_AddsSpecificError)
```

AST · строки 447–451

```
449 Вызывает Assert.ExpectError(ExpectedError)
450 Вызывает ASSERT_THAT(AreNotEqual(SomeString, SomeString, ExpectedError))
```

<a id="sym-814284"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 452 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_FString_Mismatch_Succeeds)
```

AST · строки 452–455

```
454 Вызывает ASSERT_THAT(AreNotEqual(SomeString, OtherString))
```

<a id="sym-814285"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 456 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_FString_MismatchAndError_Succeeds)
```

AST · строки 456–459

```
458 Вызывает ASSERT_THAT(AreNotEqual(SomeString, OtherString, ExpectedError))
```

<a id="sym-814286"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 460 · function

```
CQTests::TEST_METHOD(AssertAreNotEqual_FString_DifferentCases_Succeeds)
```

AST · строки 460–463

```
462 Вызывает ASSERT_THAT(AreNotEqual(SomeString.ToLower(), SomeString.ToUpper()))
```

<a id="sym-814287"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 465 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_Text_Matching_AddsError)
```

AST · строки 465–469

```
467 Вызывает Assert.ExpectError(AnyError)
468 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeText, SomeText))
```

<a id="sym-814288"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 470 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_Text_MatchingWithError_AddsSpecificError)
```

AST · строки 470–474

```
472 Вызывает Assert.ExpectError(ExpectedError)
473 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeText, SomeText))
```

<a id="sym-814289"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 475 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_Text_Mismatch_Succeeds)
```

AST · строки 475–478

```
477 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeText, OtherText))
```

<a id="sym-814290"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 479 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_Text_MismatchAndError_Succeeds)
```

AST · строки 479–482

```
481 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeText, OtherText, "Unexpected"))
```

<a id="sym-814291"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 483 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_Text_DifferentCases_AddsError)
```

AST · строки 483–487

```
485 Вызывает Assert.ExpectError(AnyError)
486 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(UpperText, LowerText))
```

<a id="sym-814292"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 488 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_FString_Matching_AddsError)
```

AST · строки 488–492

```
490 Вызывает Assert.ExpectError(AnyError)
491 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeString, SomeString))
```

<a id="sym-814293"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 493 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_FString_MatchingWithError_AddsSpecificError)
```

AST · строки 493–497

```
495 Вызывает Assert.ExpectError(ExpectedError)
496 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeString, SomeString, ExpectedError))
```

<a id="sym-814294"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 498 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_FString_Mismatch_Succeeds)
```

AST · строки 498–501

```
500 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeString, OtherString))
```

<a id="sym-814295"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 502 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_FString_MismatchAndError_Succeeds)
```

AST · строки 502–505

```
504 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeString, OtherString, "Unexpected"))
```

<a id="sym-814296"></a>

## CQTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 506 · function

```
CQTests::TEST_METHOD(AssertAreNotEqualIgnoreCase_FString_DifferentCases_AddsError)
```

AST · строки 506–510

```
508 Вызывает Assert.ExpectError(AnyError)
509 Вызывает ASSERT_THAT(AreNotEqualIgnoreCase(SomeString.ToUpper(), SomeString.ToLower()))
```

<a id="sym-814297"></a>

## FCustomType::FCustomType

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 517 · function

```
FCustomType::FCustomType(const FString & InName)
```

AST · строки 517–520

```
518 Инициализирует — : Name(InName)
519 Пустое тело функции.
```

<a id="sym-814298"></a>

## FCustomType::operator ==

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 524 · function

```
bool FCustomType::operator ==(const FCustomType & other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда other.Name.

AST · строки 524–527

```
526 Возвращает Name == other.Name
```

<a id="sym-814299"></a>

## FCustomType::operator !=

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 528 · function

```
bool FCustomType::operator !=(const FCustomType & other) const
```

AST · строки 528–531

```
530 Возвращает !(*this == other)
```

<a id="sym-814300"></a>

## CQTestConvert::ToString

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 535 · function

```
FString CQTestConvert::ToString(const FCustomType & obj)
```

AST · строки 535–538

```
537 Возвращает obj.Name
```

<a id="sym-814301"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 542 · function

```
TEST_METHOD(AssertAreEqual_WithUnequalCustomTypes_PrintObjectNames)
```

AST · строки 542–549

```
544 Объявляет — FCustomType left = { "left" };
545 Объявляет — FCustomType right = { "right" };
547 Вызывает Assert.ExpectError("Expected left to equal right")
548 Вызывает ASSERT_THAT(AreEqual(left, right))
```

<a id="sym-814302"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/AssertionTests.cpp, строка 551 · function

```
TEST_METHOD(AssertAreNotEqual_WithEqualCustomTypes_PrintObjectNames)
```

AST · строки 551–557

```
553 Объявляет — FCustomType obj = { "Object" };
555 Вызывает Assert.ExpectError("Expected Object to not equal Object")
556 Вызывает ASSERT_THAT(AreNotEqual(obj, obj))
```

<a id="sym-814303"></a>

## CQTestConvert::ToString

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 14 · function

```
FString CQTestConvert::ToString(const TypeWithExplicitOverride &)
```

AST · строки 14–17

```
16 Возвращает OverrideStr
```

<a id="sym-814304"></a>

## TypeWithToString::ToString

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 21 · function

```
FString TypeWithToString::ToString() const
```

AST · строки 21–24

```
23 Возвращает ToStringStr
```

<a id="sym-814305"></a>

## operator <<

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 31 · function

```
CQTestConvert::PrintStream & operator <<(CQTestConvert::PrintStream & stream,const TypeWithOStream & obj)
```

Границы Ctags · строки 31–35

```
33 Операция — stream << OStreamStr
34 Возвращает stream
```

<a id="sym-814306"></a>

## TypeWithToStringAndOverride::ToString

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 39 · function

```
FString TypeWithToStringAndOverride::ToString() const
```

AST · строки 39–42

```
41 Возвращает ToStringStr
```

<a id="sym-814307"></a>

## CQTestConvert::ToString

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 46 · function

```
FString CQTestConvert::ToString(const TypeWithToStringAndOverride &)
```

AST · строки 46–49

```
48 Возвращает OverrideStr
```

<a id="sym-814308"></a>

## TypeWithToStringAndOStream::ToString

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 53 · function

```
FString TypeWithToStringAndOStream::ToString() const
```

AST · строки 53–56

```
55 Возвращает ToStringStr
```

<a id="sym-814309"></a>

## TypeWithToStringAndOStream::operator <<

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 57 · function

```
CQTestConvert::PrintStream & TypeWithToStringAndOStream::operator <<(CQTestConvert::PrintStream & stream)
```

Границы Ctags · строки 57–61

```
59 Операция — stream << OStreamStr
60 Возвращает stream
```

<a id="sym-814310"></a>

## operator <<

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 124 · function

```
CQTestConvert::PrintStream & operator <<(CQTestConvert::PrintStream & stream,const UnscopedEnumWithOperator & e)
```

Границы Ctags · строки 124–139

```
126 Выбор ветви — switch (e)
128   Ветка UnscopedEnumWithOperator::Three
129     Операция — stream << "Three"
130     Выходит из ближайшего цикла или switch — break;
131   Ветка UnscopedEnumWithOperator::Four
132     Операция — stream << "Four"
133     Выходит из ближайшего цикла или switch — break;
134   Ветка default
135     Операция — stream << "Unknown"
136     Выходит из ближайшего цикла или switch — break;
138 Возвращает stream
```

<a id="sym-814311"></a>

## operator <<

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 141 · function

```
CQTestConvert::PrintStream & operator <<(CQTestConvert::PrintStream & stream,const ScopedEnumWithOperator & e)
```

Границы Ctags · строки 141–156

```
143 Выбор ветви — switch (e)
145   Ветка ScopedEnumWithOperator::One
146     Операция — stream << "One"
147     Выходит из ближайшего цикла или switch — break;
148   Ветка ScopedEnumWithOperator::Two
149     Операция — stream << "Two"
150     Выходит из ближайшего цикла или switch — break;
151   Ветка default
152     Операция — stream << "Unknown"
153     Выходит из ближайшего цикла или switch — break;
155 Возвращает stream
```

<a id="sym-814312"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 160 · function

```
TEST_METHOD(TypeWithExplicitOverride_ConvertToString_ReturnsOverride)
```

AST · строки 160–164

```
162 Объявляет — TypeWithExplicitOverride obj;
163 Вызывает ASSERT_THAT(AreEqual(OverrideStr, CQTestConvert::ToString(obj)))
```

<a id="sym-814313"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 166 · function

```
TEST_METHOD(TypeWithToString_ConvertToString_ReturnsToString)
```

AST · строки 166–170

```
168 Объявляет — TypeWithToString obj;
169 Вызывает ASSERT_THAT(AreEqual(ToStringStr, CQTestConvert::ToString(obj)))
```

<a id="sym-814314"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 172 · function

```
TEST_METHOD(TypeWithOstream_ConvertToString_ReturnsOStream)
```

AST · строки 172–176

```
174 Объявляет — TypeWithOStream obj;
175 Вызывает ASSERT_THAT(AreEqual(FString(OStreamStr), CQTestConvert::ToString(obj)))
```

<a id="sym-814315"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 178 · function

```
TEST_METHOD(TypeWithToStringAndOverride_ConvertToString_ReturnsOverride)
```

AST · строки 178–182

```
180 Объявляет — TypeWithToStringAndOverride obj;
181 Вызывает ASSERT_THAT(AreEqual(OverrideStr, CQTestConvert::ToString(obj)))
```

<a id="sym-814316"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 184 · function

```
TEST_METHOD(TypeWithToStringAndOStream_ConvertToString_ReturnsToString)
```

AST · строки 184–188

```
186 Объявляет — TypeWithToStringAndOStream obj;
187 Вызывает ASSERT_THAT(AreEqual(ToStringStr, CQTestConvert::ToString(obj)))
```

<a id="sym-814317"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 190 · function

```
TEST_METHOD(UnscopedEnumNoOperator_ConvertToString_ReturnsNumber)
```

AST · строки 190–194

```
192 Объявляет — auto e = UnscopedEnumNoOperator::One;
193 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("1")), CQTestConvert::ToString(e)))
```

<a id="sym-814318"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 196 · function

```
TEST_METHOD(ScopedEnumNoOperator_ConvertToString_ReturnsNumber)
```

AST · строки 196–200

```
198 Объявляет — auto e = ScopedEnumNoOperator::Two;
199 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("2")), CQTestConvert::ToString(e)))
```

<a id="sym-814319"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 202 · function

```
TEST_METHOD(UnscopedEnumWithOperator_ConvertToString_ReturnsString)
```

AST · строки 202–206

```
204 Объявляет — auto e = UnscopedEnumWithOperator::Three;
205 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("Three")), CQTestConvert::ToString(e)))
```

<a id="sym-814320"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 208 · function

```
TEST_METHOD(ScopedEnumWithOperator_ConvertToString_ReturnsString)
```

AST · строки 208–212

```
210 Объявляет — auto e = ScopedEnumWithOperator::Two;
211 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("Two")), CQTestConvert::ToString(e)))
```

<a id="sym-814321"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 214 · function

```
TEST_METHOD(ScopedEnumWithUCharBase_ConverToString_ReturnsNumberAsString)
```

AST · строки 214–218

```
216 Объявляет — auto e = ScopedEnumWithUCharBase::One;
217 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("1")), CQTestConvert::ToString(e)))
```

<a id="sym-814322"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 220 · function

```
TEST_METHOD(UnscopedEnumWithUCharBase_ConvertToString_ReturnsNumberAsString)
```

AST · строки 220–224

```
222 Объявляет — auto e = UnscopedEnumWithUCharBase::First;
223 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("1")), CQTestConvert::ToString(e)))
```

<a id="sym-814323"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 226 · function

```
TEST_METHOD(ScopedEnumWithCharBase_ConverToString_ReturnsNumberAsString)
```

AST · строки 226–230

```
228 Объявляет — auto e = ScopedEnumWithCharBase::One;
229 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("1")), CQTestConvert::ToString(e)))
```

<a id="sym-814324"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 232 · function

```
TEST_METHOD(UnscopedEnumWithCharBase_ConvertToString_ReturnsNumberAsString)
```

AST · строки 232–236

```
234 Объявляет — auto e = UnscopedEnumWithCharBase::Alpha;
235 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("1")), CQTestConvert::ToString(e)))
```

<a id="sym-814325"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 238 · function

```
TEST_METHOD(ScopedEnumWithIntBase_ConverToString_ReturnsNumberAsString)
```

AST · строки 238–242

```
240 Объявляет — auto e = ScopedEnumWithIntBase::One;
241 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("1")), CQTestConvert::ToString(e)))
```

<a id="sym-814326"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 244 · function

```
TEST_METHOD(UnscopedEnumWithIntBase_ConvertToString_ReturnsNumberAsString)
```

AST · строки 244–248

```
246 Объявляет — auto e = UnscopedEnumWithIntBase::Aleph;
247 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("1")), CQTestConvert::ToString(e)))
```

<a id="sym-814327"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 250 · function

```
TEST_METHOD(ArrayOfValues_ConvertToString_ReturnsCommaDelimitedList)
```

AST · строки 250–254

```
252 Объявляет — TArray<int32> values = { 1, 2, 3 };
253 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("[1, 2, 3]")), CQTestConvert::ToString(values)))
```

<a id="sym-814328"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 256 · function

```
TEST_METHOD(SetOfValues_ConvertToString_ReturnsCommaDelimitedList)
```

AST · строки 256–263

```
258 Объявляет — TSet<int32> values = { 1, 2, 3 };
259 Объявляет — auto asStr = CQTestConvert::ToString(values);
260 Вызывает ASSERT_THAT(IsTrue(asStr.Contains(TEXT("1"))))
261 Вызывает ASSERT_THAT(IsTrue(asStr.Contains(TEXT("2"))))
262 Вызывает ASSERT_THAT(IsTrue(asStr.Contains(TEXT("3"))))
```

<a id="sym-814329"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 265 · function

```
TEST_METHOD(MapOfValues_ConvertToString_ReturnsKeysAndValues)
```

AST · строки 265–277

```
267 Объявляет — TMap<int32, FString> values = { { 1, FString(TEXT("One")) }, { 2, FString(TEXT("Two")) }, { 3, FString(TEXT("Three")) } };
273 Объявляет — auto asStr = CQTestConvert::ToString(values);
274 Вызывает ASSERT_THAT(IsTrue(asStr.Contains(TEXT("1:One"))))
275 Вызывает ASSERT_THAT(IsTrue(asStr.Contains(TEXT("2:Two"))))
276 Вызывает ASSERT_THAT(IsTrue(asStr.Contains(TEXT("3:Three"))))
```

<a id="sym-814330"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 279 · function

```
TEST_METHOD(Float_ConvertToString_ReturnsFloatAsString)
```

AST · строки 279–284

```
281 Объявляет — double value = 3.14;
282 Объявляет — auto asStr = CQTestConvert::ToString(value);
283 Вызывает ASSERT_THAT(IsTrue(asStr.Contains(TEXT("3.14"))))
```

<a id="sym-814331"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 286 · function

```
TEST_METHOD(Pointer_ConvertToString_ReturnsPointerAsString)
```

AST · строки 286–291

```
288 Объявляет — int32 Value = 3;
289 Объявляет — int32* PtrToValue = &Value;
290 Вызывает ASSERT_THAT(AreEqual(FString::Printf(TEXT("0x%p"), PtrToValue), CQTestConvert::ToString(PtrToValue)))
```

<a id="sym-814332"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 293 · function

```
TEST_METHOD(OptionalWithValue_ConvertToString_ReturnsValueAsString)
```

AST · строки 293–297

```
295 Объявляет — TOptional<int32> Value(3);
296 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("3")), CQTestConvert::ToString(Value)))
```

<a id="sym-814333"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Assert/CQTestConvertTests.cpp, строка 299 · function

```
TEST_METHOD(OptionalWithoutValue_ConvertToString_ReturnsNotSetAsString)
```

AST · строки 299–303

```
301 Объявляет — TOptional<int32> Value;
302 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("[NotSet]")), CQTestConvert::ToString(Value)))
```

<a id="sym-814334"></a>

## CQTestTests::ASSERT_THAT

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 12 · prototype

```
CQTestTests::ASSERT_THAT(IsTrue (true))
```

[Одноимённые определения макроса](macros.md#macro-33)

Употребления имени в той же области · [строка 20](symbols-0815.md#sym-814335) · [строка 29](symbols-0815.md#sym-814336) · [строка 35](symbols-0815.md#sym-814337) · [строка 41](symbols-0815.md#sym-814338)

<a id="sym-814335"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 17 · function

```
CQTestTests::TEST_METHOD(FolderStructure)
```

AST · строки 17–21

```
19 Объявляет — FString Expected = TEXT("CQTest");
20 Вызывает ASSERT_THAT(IsTrue(TestRunner->TestDir.EndsWith(Expected), FString::Printf(TEXT("TestDir to end with %s but TestDir is %s produced from %s"), *Expected, *TestRunner->TestDir, *TestRunner->GetTestSourceFileName())))
```

<a id="sym-814336"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 26 · function

```
CQTestTests::TEST_METHOD(WithPlugins_AppearsInPlugins)
```

AST · строки 26–30

```
28 Объявляет — FString GeneratedDirectory = TestDirectoryGenerator::Generate(TEXT("Projects/MyProject/Plugins/PluginOne/Source/Test.cpp"));
29 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("MyProject.Plugins.PluginOne")), GeneratedDirectory))
```

<a id="sym-814337"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 32 · function

```
CQTestTests::TEST_METHOD(WithPlatforms_AppearsInPlatforms)
```

AST · строки 32–36

```
34 Объявляет — FString GeneratedDirectory = TestDirectoryGenerator::Generate(TEXT("Projects/MyProject/Platforms/PlatformOne/Source/Test.cpp"));
35 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("MyProject.Platforms.PlatformOne")), GeneratedDirectory))
```

<a id="sym-814338"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 38 · function

```
CQTestTests::TEST_METHOD(WithoutPluginsOrPlatforms_FallsBackToSource)
```

AST · строки 38–42

```
40 Объявляет — FString GeneratedDirectory = TestDirectoryGenerator::Generate(TEXT("Project/MyProject/Source/MyProjectFolder/Test.cpp"));
41 Вызывает ASSERT_THAT(AreEqual(FString(TEXT("MyProject.Source.MyProjectFolder")), GeneratedDirectory))
```

<a id="sym-814339"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 47 · function

```
CQTestTests::TEST_METHOD(SetsSourceFile)
```

AST · строки 47–50

```
49 Вызывает ASSERT_THAT(AreEqual(FString(__FILE__), TestRunner->GetTestSourceFileName()))
```

<a id="sym-814340"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 52 · function

```
CQTestTests::TEST_METHOD(SetsLine_WithLineOfTestClass)
```

AST · строки 52–55

```
54 Вызывает ASSERT_THAT(AreEqual(__LINE__ - 2, TestRunner->GetTestSourceFileLine(TEXT("SetsLine_WithLineOfTestClass"))))
```

<a id="sym-814341"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 60 · function

```
CQTestTests::TEST_METHOD(SetsApplicationContextMask)
```

AST · строки 60–63

```
62 Вызывает ASSERT_THAT(AreEqual(EAutomationTestFlags_ApplicationContextMask, TestRunner->GetTestFlags() & EAutomationTestFlags_ApplicationContextMask))
```

<a id="sym-814342"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 65 · function

```
CQTestTests::TEST_METHOD(SetsProductFilter)
```

AST · строки 65–68

```
67 Вызывает ASSERT_THAT(AreEqual(EAutomationTestFlags::ProductFilter, TestRunner->GetTestFlags() & EAutomationTestFlags::ProductFilter))
```

<a id="sym-814343"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 73 · function

```
CQTestTests::TEST_METHOD(GetTestFlags_ReturnsSetAutomationTestFlags)
```

AST · строки 73–76

```
75 Вызывает ASSERT_THAT(AreEqual(EAutomationTestFlags_ApplicationContextMask | EAutomationTestFlags::EngineFilter, TestRunner->GetTestFlags()))
```

<a id="sym-814344"></a>

## CQTestTests::TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 81 · function

```
CQTestTests::TEST_METHOD(GetTestFlags_ReturnsSetAutomationTestFlags_HasExpectedTags)
```

AST · строки 81–88

```
83 Вызывает ASSERT_THAT(AreEqual(EAutomationTestFlags_ApplicationContextMask | EAutomationTestFlags::EngineFilter, TestRunner->GetTestFlags()))
85 Объявляет — const FString TestTags = TestRunner->GetTestTags();
86 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[CQFlagsTest]"))))
87 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[FlagsExtraTag]"))))
```

<a id="sym-814345"></a>

## CQTestTests::BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 107 · function

```
CQTestTests::BEFORE_EACH()
```

AST · строки 107–111

```
109 Записывает в SetupCalled значение true
110 Операция — SomeNumber++
```

<a id="sym-814346"></a>

## CQTestTests::AFTER_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestTests.cpp, строка 113 · function

```
CQTestTests::AFTER_EACH()
```

AST · строки 113–119

```
115 Если (ShouldAddErrorDuringTearDown)
117   Вызывает Assert.Fail(ExpectedError)
```

<a id="sym-814347"></a>

## DoesEventExist

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.cpp, строка 5 · function

```
bool DoesEventExist(FAutomationTestBase & TestRunner,const FAutomationEvent & Event)
```

AST · строки 5–22

```
7 Объявляет — FAutomationTestExecutionInfo TestInfo;
8 Вызывает TestRunner.GetExecutionInfo(TestInfo)
9 Объявляет — const TArray<FAutomationExecutionEntry>& TestEntries = TestInfo.GetEntries();
10 Если (TestEntries.Num() > 0)
12   Перебор — for (const FAutomationExecutionEntry& Entry : TestEntries)
14     Если (Entry.Event.Type == Event.Type && Entry.Event.Message.Equals(Event.Message))
16       Возвращает true
21 Возвращает false
```

<a id="sym-814348"></a>

## ClearExpectedErrors

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.cpp, строка 24 · function

```
void ClearExpectedErrors(FAutomationTestBase & TestRunner,const TArray<FString> & ExpectedErrors)
```

AST · строки 24–42

```
26 Объявляет — FAutomationTestExecutionInfo testInfo;
27 Вызывает TestRunner.GetExecutionInfo(testInfo)
28 Если (testInfo.GetErrorTotal() == 0)
30   Завершает вызов без значения
32 Перебор — for(auto & ExpectedError : ExpectedErrors)
34   Вызывает testInfo.RemoveAllEvents([&ExpectedError](FAutomationEvent& event) { return event.Message.Contains(ExpectedError); })
38 Если (testInfo.GetErrorTotal() == 0)
40   Вызывает TestRunner.ClearExecutionInfo()
```

<a id="sym-814349"></a>

## ClearExpectedErrors::__anon7928f0400102

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.cpp, строка 34 · function

```
ClearExpectedErrors::__anon7928f0400102(FAutomationEvent& event)
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — [&ExpectedError]
35 Возвращает event.Message.Contains(ExpectedError)
```

<a id="sym-814350"></a>

## ClearExpectedError

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.cpp, строка 44 · function

```
void ClearExpectedError(FAutomationTestBase & TestRunner,const FString & ExpectedError)
```

Передаёт управление ClearExpectedErrors с аргументами TestRunner, { ExpectedError }. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает ClearExpectedErrors(TestRunner, { ExpectedError })
```

<a id="sym-814351"></a>

## ClearExpectedWarnings

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.cpp, строка 49 · function

```
void ClearExpectedWarnings(FAutomationTestBase & TestRunner,const TArray<FString> & ExpectedWarnings)
```

AST · строки 49–67

```
51 Объявляет — FAutomationTestExecutionInfo testInfo;
52 Вызывает TestRunner.GetExecutionInfo(testInfo)
53 Если (testInfo.GetWarningTotal() == 0)
55   Завершает вызов без значения
57 Перебор — for (auto& ExpectedWarning : ExpectedWarnings)
59   Вызывает testInfo.RemoveAllEvents([&ExpectedWarning](FAutomationEvent& event) { return event.Message.Contains(ExpectedWarning); })
63 Если (testInfo.GetWarningTotal() == 0)
65   Вызывает TestRunner.ClearExecutionInfo()
```

<a id="sym-814352"></a>

## ClearExpectedWarnings::__anon7928f0400202

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.cpp, строка 59 · function

```
ClearExpectedWarnings::__anon7928f0400202(FAutomationEvent& event)
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [&ExpectedWarning]
60 Возвращает event.Message.Contains(ExpectedWarning)
```

<a id="sym-814353"></a>

## ClearExpectedWarning

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.cpp, строка 69 · function

```
void ClearExpectedWarning(FAutomationTestBase & TestRunner,const FString & ExpectedWarning)
```

Передаёт управление ClearExpectedWarnings с аргументами TestRunner, { ExpectedWarning }. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает ClearExpectedWarnings(TestRunner, { ExpectedWarning })
```

<a id="sym-814354"></a>

## DoesEventExist

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.h, строка 6 · prototype

```
bool DoesEventExist(FAutomationTestBase & TestRunner,const FAutomationEvent & Event)
```

[Разбор связанной реализации](symbols-0815.md#sym-814347)

<a id="sym-814355"></a>

## ClearExpectedErrors

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.h, строка 11 · prototype

```
void ClearExpectedErrors(FAutomationTestBase & TestRunner,const TArray<FString> & ExpectedErrors)
```

[Разбор связанной реализации](symbols-0815.md#sym-814348)

Комментарий исходника

```
When testing the framework, occasionally we need the error to live on the test framework
for short-circuiting logic.  We use this method to manually clear the error
(Normally from AFTER_EACH) to cause the test to pass
```

<a id="sym-814356"></a>

## ClearExpectedError

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.h, строка 12 · prototype

```
void ClearExpectedError(FAutomationTestBase & TestRunner,const FString & ExpectedError)
```

[Разбор связанной реализации](symbols-0815.md#sym-814350)

<a id="sym-814357"></a>

## ClearExpectedWarnings

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.h, строка 13 · prototype

```
void ClearExpectedWarnings(FAutomationTestBase & TestRunner,const TArray<FString> & ExpectedWarnings)
```

[Разбор связанной реализации](symbols-0815.md#sym-814351)

<a id="sym-814358"></a>

## ClearExpectedWarning

Plugins/Tests/CQTest/Source/CQTestTests/Private/CQTestUnitTestHelper.h, строка 14 · prototype

```
void ClearExpectedWarning(FAutomationTestBase & TestRunner,const FString & ExpectedWarning)
```

[Разбор связанной реализации](symbols-0815.md#sym-814353)

<a id="sym-814359"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 10 · function

```
TEST_METHOD(Do_ThenBuild_IncludesCommand)
```

AST · строки 10–17

```
12 Объявляет — bool invoked = false;
13 Объявляет — auto command = CommandBuilder.Do([&invoked]() { invoked = true; }).Build();
15 Вызывает ASSERT_THAT(IsTrue(command->Update()))
16 Вызывает ASSERT_THAT(IsTrue(invoked))
```

<a id="sym-814360"></a>

## TEST_METHOD::__anon28bc76660102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 13 · function

```
TEST_METHOD::__anon28bc76660102()
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — [&invoked]
13 Записывает в invoked значение true
```

<a id="sym-814361"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 19 · function

```
TEST_METHOD(Build_WithoutCommands_ReturnsNullptr)
```

AST · строки 19–23

```
21 Объявляет — auto command = CommandBuilder.Build();
22 Вызывает ASSERT_THAT(IsNull(command))
```

<a id="sym-814362"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 25 · function

```
TEST_METHOD(StartWhen_CreatesWaitUntilCommand)
```

AST · строки 25–33

```
27 Объявляет — bool done = false;
28 Объявляет — auto command = CommandBuilder.StartWhen([&done]() { return done; }).Build();
30 Вызывает ASSERT_THAT(IsFalse(command->Update()))
31 Записывает в done значение true
32 Вызывает ASSERT_THAT(IsTrue(command->Update()))
```

<a id="sym-814363"></a>

## TEST_METHOD::__anon28bc76660202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 28 · function

```
TEST_METHOD::__anon28bc76660202()
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [&done]
28 Возвращает done
```

<a id="sym-814364"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 35 · function

```
TEST_METHOD(WaitDelay_WaitsUntilDurationElapsed)
```

AST · строки 35–53

```
37 Объявляет — bool done = false;
38 Объявляет — FTimespan Duration = FTimespan::FromMilliseconds(200);
39 Объявляет — FDateTime EndTime = FDateTime::UtcNow() + Duration;
40 Объявляет — auto command = CommandBuilder .WaitDelay(Duration) .Then([this, &EndTime, &done]() { ASSERT_THAT(IsTrue(FDateTime::UtcNow() >= EndTime)); done = true; }).Build();
48 Цикл с условием — while (!done)
50   Вызывает command->Update()
52 Вызывает ASSERT_THAT(IsTrue(done))
```

<a id="sym-814365"></a>

## TEST_METHOD::__anon28bc76660302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 43 · function

```
TEST_METHOD::__anon28bc76660302()
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [this, &EndTime, &done]
44 Вызывает ASSERT_THAT(IsTrue(FDateTime::UtcNow() >= EndTime))
45 Записывает в done значение true
```

<a id="sym-814366"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 55 · function

```
TEST_METHOD(WaitDelay_InterruptOnError)
```

AST · строки 55–70

```
57 Объявляет — const FString ExpectedError = TEXT("Error reported outside WaitDelay");
59 Объявляет — FTimespan Duration = FTimespan::FromSeconds(10);
60 Объявляет — FDateTime EndTime = FDateTime::UtcNow() + Duration;
61 Объявляет — auto command = CommandBuilder .WaitDelay(Duration).Build();
64 Вызывает ASSERT_THAT(IsFalse(command->Update()))
65 Вызывает AddError(ExpectedError)
66 Вызывает ASSERT_THAT(IsTrue(command->Update()))
67 Вызывает ASSERT_THAT(IsTrue(FDateTime::UtcNow() < EndTime))
69 Вызывает ClearExpectedError(*this->TestRunner, ExpectedError)
```

<a id="sym-814367"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 72 · function

```
TEST_METHOD(Build_AfterBuild_ReturnsNullptr)
```

AST · строки 72–79

```
74 Объявляет — auto command = CommandBuilder.Do([]() {}).Build();
75 Объявляет — auto secondTime = CommandBuilder.Build();
77 Вызывает ASSERT_THAT(IsNotNull(command))
78 Вызывает ASSERT_THAT(IsNull(secondTime))
```

<a id="sym-814368"></a>

## TEST_METHOD::__anon28bc76660402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 74 · function

```
TEST_METHOD::__anon28bc76660402()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Пустое тело функции.
```

<a id="sym-814369"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 81 · function

```
TEST_METHOD(DoAsync_ThenBuild_IncludesCommand)
```

AST · строки 81–103

```
83 Объявляет — TPromise<bool> Promise;
84 Объявляет — bool bAsyncActionInvoked = false;
86 Объявляет — auto Command = CommandBuilder.DoAsync<bool>( [&]() { bAsyncActionInvoked = true; return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); } ).Build();
95 Вызывает ASSERT_THAT(IsFalse(bAsyncActionInvoked))
96 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
97 Вызывает ASSERT_THAT(IsTrue(bAsyncActionInvoked))
100 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
101 Вызывает Promise.SetValue(true)
102 Вызывает ASSERT_THAT(IsTrue(Command->Update()))
```

<a id="sym-814370"></a>

## TEST_METHOD::__anon28bc76660502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 88 · function

```
TEST_METHOD::__anon28bc76660502()
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [&]
89 Записывает в bAsyncActionInvoked значение true
90 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814371"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 105 · function

```
TEST_METHOD(DoAsync_WithResultCallback_ThenBuild_IncludesCommand)
```

AST · строки 105–137

```
107 Объявляет — TPromise<bool> Promise;
108 Объявляет — bool bAsyncActionInvoked = false;
109 Объявляет — bool bResultCallbackInvoked = false;
111 Объявляет — auto Command = CommandBuilder.DoAsync<bool>( [&]() { bAsyncActionInvoked = true; return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); }, [&](bool) { bResultCallbackInvoked = true; } ).Build();
124 Вызывает ASSERT_THAT(IsFalse(bAsyncActionInvoked))
125 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
126 Вызывает ASSERT_THAT(IsTrue(bAsyncActionInvoked))
129 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
130 Вызывает Promise.SetValue(true)
131 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
134 Вызывает ASSERT_THAT(IsFalse(bResultCallbackInvoked))
135 Вызывает ASSERT_THAT(IsTrue(Command->Update()))
136 Вызывает ASSERT_THAT(IsTrue(bResultCallbackInvoked))
```

<a id="sym-814372"></a>

## TEST_METHOD::__anon28bc76660602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 113 · function

```
TEST_METHOD::__anon28bc76660602()
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [&]
114 Записывает в bAsyncActionInvoked значение true
115 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814373"></a>

## TEST_METHOD::__anon28bc76660702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 118 · function

```
TEST_METHOD::__anon28bc76660702(bool)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&]
119 Записывает в bResultCallbackInvoked значение true
```

<a id="sym-814374"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 139 · function

```
TEST_METHOD(DoAsync_WaitsAsyncResultForSpecifiedDuration)
```

AST · строки 139–164

```
141 Объявляет — TPromise<bool> Promise;
142 Объявляет — const FTimespan AsyncActionTimeout = FTimespan::FromMilliseconds(200);
143 Объявляет — const FDateTime StartTime = FDateTime::UtcNow();
144 Объявляет — const FDateTime MaxEndTime = StartTime + FTimespan::FromMilliseconds(500);
146 Объявляет — auto Command = CommandBuilder.DoAsync<bool>( [&]() { return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); }, AsyncActionTimeout ).Build();
151 Объявляет — bool bDone = false;
152 Цикл с условием — while (!bDone && FDateTime::UtcNow() < MaxEndTime)
154   Записывает в bDone значение Command->Update()
157 Объявляет — const FDateTime EndTime = FDateTime::UtcNow();
158 Вызывает ClearExpectedError(*TestRunner, "Latent command timed out")
160 Вызывает Promise.SetValue(true)
162 Вызывает ASSERT_THAT(IsTrue(bDone))
163 Вызывает ASSERT_THAT(IsTrue(EndTime >= StartTime + AsyncActionTimeout))
```

<a id="sym-814375"></a>

## TEST_METHOD::__anon28bc76660802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 147 · function

```
TEST_METHOD::__anon28bc76660802()
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [&]
147 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814376"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 166 · function

```
TEST_METHOD(DoAsync_ShouldProcessResultOfType_Void)
```

AST · строки 166–183

```
168 Объявляет — TPromise<void> Promise;
170 Объявляет — auto Command = CommandBuilder.DoAsync<void>( [&]() { return TAsyncResult<void>(Promise.GetFuture(), nullptr, nullptr); } ).Build();
178 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
181 Вызывает Promise.SetValue()
182 Вызывает ASSERT_THAT(IsTrue(Command->Update()))
```

<a id="sym-814377"></a>

## TEST_METHOD::__anon28bc76660902

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 172 · function

```
TEST_METHOD::__anon28bc76660902()
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&]
173 Возвращает TAsyncResult<void>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814378"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 185 · function

```
TEST_METHOD(DoAsync_ShouldProcessResultOfType_Class)
```

AST · строки 185–221

```
187 Операция — class FTestContainer { public: FTestContainer(int32 InValue) : Value(InValue) {} int32 Value; }
194 Объявляет — TPromise<FTestContainer> Promise;
195 Объявляет — FTestContainer Result(0);
197 Объявляет — auto Command = CommandBuilder.DoAsync<FTestContainer>( [&]() { return TAsyncResult<FTestContainer>(Promise.GetFuture(), nullptr, nullptr); }, [&](const FTestContainer& InResult) { Result = InResult; } ).Build();
209 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
211 Объявляет — const FTestContainer ExpectedResult(567);
212 Вызывает Promise.SetValue(ExpectedResult)
214 Объявляет — bool bDone = false;
215 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
217   Записывает в bDone значение Command->Update()
219 Вызывает ASSERT_THAT(IsTrue(bDone))
220 Вызывает ASSERT_THAT(AreEqual(ExpectedResult.Value, Result.Value))
```

<a id="sym-814379"></a>

## TEST_METHOD::FTestContainer::FTestContainer

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 190 · function

```
TEST_METHOD::FTestContainer::FTestContainer(int32 InValue)
```

AST · строки 190–190

```
190 Инициализирует — : Value(InValue)
190 Пустое тело функции.
```

<a id="sym-814380"></a>

## TEST_METHOD::__anon28bc76660a02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 199 · function

```
TEST_METHOD::__anon28bc76660a02()
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [&]
200 Возвращает TAsyncResult<FTestContainer>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814381"></a>

## TEST_METHOD::__anon28bc76660b02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 203 · function

```
TEST_METHOD::__anon28bc76660b02(const FTestContainer& InResult)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [&]
204 Записывает в Result значение InResult
```

<a id="sym-814382"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 223 · function

```
TEST_METHOD(DoAsync_ShouldProcessResultOfType_Reference)
```

AST · строки 223–252

```
225 Объявляет — TPromise<int32&> Promise;
226 Объявляет — int32 Value = 12345;
227 Объявляет — const int32 ExpectedValue = 6789;
229 Объявляет — auto Command = CommandBuilder.DoAsync<int32&>( [&]() { return TAsyncResult<int32&>(Promise.GetFuture(), nullptr, nullptr); }, [&](int32& InResult) { InResult = ExpectedValue; } ).Build();
241 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
243 Вызывает Promise.SetValue(Value)
245 Объявляет — bool bDone = false;
246 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
248   Записывает в bDone значение Command->Update()
250 Вызывает ASSERT_THAT(IsTrue(bDone))
251 Вызывает ASSERT_THAT(AreEqual(ExpectedValue, Value))
```

<a id="sym-814383"></a>

## TEST_METHOD::__anon28bc76660c02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 231 · function

```
TEST_METHOD::__anon28bc76660c02()
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [&]
232 Возвращает TAsyncResult<int32&>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814384"></a>

## TEST_METHOD::__anon28bc76660d02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 235 · function

```
TEST_METHOD::__anon28bc76660d02(int32& InResult)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [&]
236 Записывает в InResult значение ExpectedValue
```

<a id="sym-814385"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 254 · function

```
TEST_METHOD(UntilAsync_ThenBuild_IncludesCommand)
```

AST · строки 254–294

```
256 Объявляет — TPromise<bool> Promise;
257 Объявляет — bool bAsyncActionInvoked = false;
258 Объявляет — bool bConditionChecked = false;
259 Объявляет — bool bConditionResult = false;
261 Объявляет — auto Command = CommandBuilder.UntilAsync<bool>( [&]() { bAsyncActionInvoked = true; return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); }, [&](bool) { bConditionChecked = true; return bConditionResult; } ).Build();
275 Вызывает ASSERT_THAT(IsFalse(bAsyncActionInvoked))
276 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
277 Вызывает ASSERT_THAT(IsTrue(bAsyncActionInvoked))
280 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
281 Вызывает Promise.SetValue(true)
282 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
285 Вызывает ASSERT_THAT(IsFalse(bConditionChecked))
286 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
287 Вызывает ASSERT_THAT(IsTrue(bConditionChecked))
290 Записывает в bConditionResult значение true
291 Записывает в bConditionChecked значение false
292 Вызывает ASSERT_THAT(IsTrue(Command->Update()))
293 Вызывает ASSERT_THAT(IsTrue(bConditionChecked))
```

<a id="sym-814386"></a>

## TEST_METHOD::__anon28bc76660e02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 263 · function

```
TEST_METHOD::__anon28bc76660e02()
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [&]
264 Записывает в bAsyncActionInvoked значение true
265 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814387"></a>

## TEST_METHOD::__anon28bc76660f02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 268 · function

```
TEST_METHOD::__anon28bc76660f02(bool)
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — [&]
269 Записывает в bConditionChecked значение true
270 Возвращает bConditionResult
```

<a id="sym-814388"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 296 · function

```
TEST_METHOD(UntilAsync_WaitsAsyncResultForSpecifiedDuration)
```

AST · строки 296–324

```
298 Объявляет — TPromise<bool> Promise;
299 Объявляет — const FTimespan AsyncActionTimeout = FTimespan::FromMilliseconds(200);
300 Объявляет — const FTimespan ConditionTimeout = FTimespan::FromSeconds(10);
302 Объявляет — auto Command = CommandBuilder.UntilAsync<bool>( [&]() { return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); }, [](bool) { return false; }, AsyncActionTimeout, ConditionTimeout ).Build();
309 Объявляет — bool bDone = false;
310 Объявляет — const FDateTime StartTime = FDateTime::UtcNow();
311 Объявляет — const FDateTime MaxEndTime = StartTime + FTimespan::FromMilliseconds(5000);
312 Цикл с условием — while (!bDone && FDateTime::UtcNow() < MaxEndTime)
314   Записывает в bDone значение Command->Update()
317 Объявляет — const FDateTime EndTime = FDateTime::UtcNow();
318 Вызывает ClearExpectedError(*TestRunner, "Latent command timed out")
320 Вызывает Promise.SetValue(true)
322 Вызывает ASSERT_THAT(IsTrue(bDone))
323 Вызывает ASSERT_THAT(IsTrue(EndTime >= StartTime + AsyncActionTimeout))
```

<a id="sym-814389"></a>

## TEST_METHOD::__anon28bc76661002

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 303 · function

```
TEST_METHOD::__anon28bc76661002()
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [&]
303 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814390"></a>

## TEST_METHOD::__anon28bc76661102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 304 · function

```
TEST_METHOD::__anon28bc76661102(bool)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — []
304 Возвращает false
```

<a id="sym-814391"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 326 · function

```
TEST_METHOD(UntilAsync_WaitsConditionForSpecifiedDuration)
```

AST · строки 326–354

```
328 Объявляет — TPromise<bool> Promise;
329 Объявляет — const FTimespan AsyncActionTimeout = FTimespan::FromSeconds(10);
330 Объявляет — const FTimespan ConditionTimeout = FTimespan::FromMilliseconds(200);
332 Объявляет — auto Command = CommandBuilder.UntilAsync<bool>( [&]() { return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); }, [](bool) { return false; }, AsyncActionTimeout, ConditionTimeout ).Build();
339 Вызывает Promise.SetValue(true)
341 Объявляет — bool bDone = false;
342 Объявляет — const FDateTime StartTime = FDateTime::UtcNow();
343 Объявляет — const FDateTime MaxEndTime = StartTime + FTimespan::FromMilliseconds(5000);
344 Цикл с условием — while (!bDone && FDateTime::UtcNow() < MaxEndTime)
346   Записывает в bDone значение Command->Update()
349 Объявляет — const FDateTime EndTime = FDateTime::UtcNow();
350 Вызывает ClearExpectedError(*TestRunner, "Latent command timed out")
352 Вызывает ASSERT_THAT(IsTrue(bDone))
353 Вызывает ASSERT_THAT(IsTrue(EndTime >= StartTime + ConditionTimeout))
```

<a id="sym-814392"></a>

## TEST_METHOD::__anon28bc76661202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 333 · function

```
TEST_METHOD::__anon28bc76661202()
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [&]
333 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814393"></a>

## TEST_METHOD::__anon28bc76661302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 334 · function

```
TEST_METHOD::__anon28bc76661302(bool)
```

Лямбда AST · строки 334–334

```
334 Захват лямбды — []
334 Возвращает false
```

<a id="sym-814394"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 356 · function

```
TEST_METHOD(UntilAsync_ShouldProcessResultOfType_Class)
```

AST · строки 356–393

```
358 Операция — class FTestContainer { public: FTestContainer(int32 InValue) : Value(InValue) {} int32 Value; }
365 Объявляет — TPromise<FTestContainer> Promise;
366 Объявляет — FTestContainer Result(0);
368 Объявляет — auto Command = CommandBuilder.UntilAsync<FTestContainer>( [&]() { return TAsyncResult<FTestContainer>(Promise.GetFuture(), nullptr, nullptr); }, [&](const FTestContainer& InResult) { Result = InResult; return true; } ).Build();
381 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
383 Объявляет — const FTestContainer ExpectedResult(567);
384 Вызывает Promise.SetValue(ExpectedResult)
386 Объявляет — bool bDone = false;
387 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
389   Записывает в bDone значение Command->Update()
391 Вызывает ASSERT_THAT(IsTrue(bDone))
392 Вызывает ASSERT_THAT(AreEqual(ExpectedResult.Value, Result.Value))
```

<a id="sym-814395"></a>

## TEST_METHOD::FTestContainer::FTestContainer

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 361 · function

```
TEST_METHOD::FTestContainer::FTestContainer(int32 InValue)
```

AST · строки 361–361

```
361 Инициализирует — : Value(InValue)
361 Пустое тело функции.
```

<a id="sym-814396"></a>

## TEST_METHOD::__anon28bc76661402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 370 · function

```
TEST_METHOD::__anon28bc76661402()
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [&]
371 Возвращает TAsyncResult<FTestContainer>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814397"></a>

## TEST_METHOD::__anon28bc76661502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 374 · function

```
TEST_METHOD::__anon28bc76661502(const FTestContainer& InResult)
```

Лямбда AST · строки 374–377

```
373 Захват лямбды — [&]
375 Записывает в Result значение InResult
376 Возвращает true
```

<a id="sym-814398"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 395 · function

```
TEST_METHOD(UntilAsync_ShouldProcessResultOfType_Reference)
```

AST · строки 395–425

```
397 Объявляет — TPromise<int32&> Promise;
398 Объявляет — int32 Value = 12345;
399 Объявляет — const int32 ExpectedValue = 6789;
401 Объявляет — auto Command = CommandBuilder.UntilAsync<int32&>( [&]() { return TAsyncResult<int32&>(Promise.GetFuture(), nullptr, nullptr); }, [&](int32& Result) { Result = ExpectedValue; return true; } ).Build();
414 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
416 Вызывает Promise.SetValue(Value)
418 Объявляет — bool bDone = false;
419 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
421   Записывает в bDone значение Command->Update()
423 Вызывает ASSERT_THAT(IsTrue(bDone))
424 Вызывает ASSERT_THAT(AreEqual(ExpectedValue, Value))
```

<a id="sym-814399"></a>

## TEST_METHOD::__anon28bc76661602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 403 · function

```
TEST_METHOD::__anon28bc76661602()
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [&]
404 Возвращает TAsyncResult<int32&>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814400"></a>

## TEST_METHOD::__anon28bc76661702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 407 · function

```
TEST_METHOD::__anon28bc76661702(int32& Result)
```

Лямбда AST · строки 407–410

```
406 Захват лямбды — [&]
408 Записывает в Result значение ExpectedValue
409 Возвращает true
```

<a id="sym-814401"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 427 · function

```
TEST_METHOD(ThenAsync_ThenBuild_IncludesCommand)
```

AST · строки 427–449

```
429 Объявляет — TPromise<bool> Promise;
430 Объявляет — bool bAsyncActionInvoked = false;
432 Объявляет — auto Command = CommandBuilder.ThenAsync<bool>( [&]() { bAsyncActionInvoked = true; return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); } ).Build();
441 Вызывает ASSERT_THAT(IsFalse(bAsyncActionInvoked))
442 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
443 Вызывает ASSERT_THAT(IsTrue(bAsyncActionInvoked))
446 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
447 Вызывает Promise.SetValue(true)
448 Вызывает ASSERT_THAT(IsTrue(Command->Update()))
```

<a id="sym-814402"></a>

## TEST_METHOD::__anon28bc76661802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 434 · function

```
TEST_METHOD::__anon28bc76661802()
```

Лямбда AST · строки 434–437

```
433 Захват лямбды — [&]
435 Записывает в bAsyncActionInvoked значение true
436 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814403"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 451 · function

```
TEST_METHOD(ThenAsync_WithResultCallback_ThenBuild_IncludesCommand)
```

AST · строки 451–483

```
453 Объявляет — TPromise<bool> Promise;
454 Объявляет — bool bAsyncActionInvoked = false;
455 Объявляет — bool bResultCallbackInvoked = false;
457 Объявляет — auto Command = CommandBuilder.ThenAsync<bool>( [&]() { bAsyncActionInvoked = true; return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); }, [&](bool) { bResultCallbackInvoked = true; } ).Build();
470 Вызывает ASSERT_THAT(IsFalse(bAsyncActionInvoked))
471 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
472 Вызывает ASSERT_THAT(IsTrue(bAsyncActionInvoked))
475 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
476 Вызывает Promise.SetValue(true)
477 Вызывает ASSERT_THAT(IsFalse(Command->Update()))
480 Вызывает ASSERT_THAT(IsFalse(bResultCallbackInvoked))
481 Вызывает ASSERT_THAT(IsTrue(Command->Update()))
482 Вызывает ASSERT_THAT(IsTrue(bResultCallbackInvoked))
```

<a id="sym-814404"></a>

## TEST_METHOD::__anon28bc76661902

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 459 · function

```
TEST_METHOD::__anon28bc76661902()
```

Лямбда AST · строки 459–462

```
458 Захват лямбды — [&]
460 Записывает в bAsyncActionInvoked значение true
461 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814405"></a>

## TEST_METHOD::__anon28bc76661a02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 464 · function

```
TEST_METHOD::__anon28bc76661a02(bool)
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — [&]
465 Записывает в bResultCallbackInvoked значение true
```

<a id="sym-814406"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 485 · function

```
TEST_METHOD(ThenAsync_WaitsAsyncResultForSpecifiedDuration)
```

AST · строки 485–510

```
487 Объявляет — TPromise<bool> Promise;
488 Объявляет — const FTimespan AsyncActionTimeout = FTimespan::FromMilliseconds(200);
489 Объявляет — const FDateTime StartTime = FDateTime::UtcNow();
490 Объявляет — const FDateTime MaxEndTime = StartTime + FTimespan::FromMilliseconds(500);
492 Объявляет — auto Command = CommandBuilder.ThenAsync<bool>( [&]() { return TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr); }, AsyncActionTimeout ).Build();
497 Объявляет — bool bDone = false;
498 Цикл с условием — while (!bDone && FDateTime::UtcNow() < MaxEndTime)
500   Записывает в bDone значение Command->Update()
503 Объявляет — const FDateTime EndTime = FDateTime::UtcNow();
504 Вызывает ClearExpectedError(*TestRunner, "Latent command timed out")
506 Вызывает Promise.SetValue(true)
508 Вызывает ASSERT_THAT(IsTrue(bDone))
509 Вызывает ASSERT_THAT(IsTrue(EndTime >= StartTime + AsyncActionTimeout))
```

<a id="sym-814407"></a>

## TEST_METHOD::__anon28bc76661b02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 493 · function

```
TEST_METHOD::__anon28bc76661b02()
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — [&]
493 Возвращает TAsyncResult<bool>(Promise.GetFuture(), nullptr, nullptr)
```

<a id="sym-814408"></a>

## FFakeAsyncTask::FFakeAsyncTask

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 519 · function

```
FFakeAsyncTask::FFakeAsyncTask(FAutomationTestBase & InTestRunner,int InValue,int32 InDuration)
```

AST · строки 519–525

```
519 Инициализирует — : TestRunner(InTestRunner), Value(InValue), Duration(InDuration)
524 Вызывает check(Duration > 0)
```

<a id="sym-814409"></a>

## FFakeAsyncTask::~FFakeAsyncTask

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 527 · function

```
FFakeAsyncTask::~FFakeAsyncTask()
```

AST · строки 527–530

```
529 Если (IsRunning)
529   Вызывает Promise->SetValue({})
```

<a id="sym-814410"></a>

## FFakeAsyncTask::ProduceValue

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 532 · function

```
TAsyncResult<int> FFakeAsyncTask::ProduceValue()
```

AST · строки 532–541

```
534 Если (TestRunner.AddErrorIfFalse(!IsRunning, TEXT("Async task has already been started")))
536   Записывает в IsRunning значение true
537   Записывает в Promise значение MakeShared<TPromise<int>>()
538   Возвращает TAsyncResult<int>(Promise->GetFuture(), nullptr, nullptr)
540 Возвращает TAsyncResult<int>()
```

<a id="sym-814411"></a>

## FFakeAsyncTask::Update

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 543 · function

```
void FFakeAsyncTask::Update()
```

AST · строки 543–551

```
545 Если (!IsRunning)
545   Завершает вызов без значения
547 Если (--Duration > 0)
547   Завершает вызов без значения
549 Вызывает Promise->SetValue(Value)
550 Записывает в IsRunning значение false
```

<a id="sym-814412"></a>

## FFakeBackgroundTask::FFakeBackgroundTask

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 564 · function

```
FFakeBackgroundTask::FFakeBackgroundTask(FAutomationTestBase & InTestRunner,int InValue,int32 InDuration)
```

AST · строки 564–567

```
564 Инициализирует — : TestRunner(InTestRunner), Value(InValue), Duration(InDuration)
567 Пустое тело функции.
```

<a id="sym-814413"></a>

## FFakeBackgroundTask::IsReady

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 569 · function

```
bool FFakeBackgroundTask::IsReady(int InValue)
```

AST · строки 569–577

```
571 Если (TestRunner.AddErrorIfFalse(Value == InValue, FString::Printf(TEXT("Incorrect value. Expected: %d, actual: %d"), Value, InValue)))
574   Возвращает Duration == 0
576 Возвращает false
```

<a id="sym-814414"></a>

## FFakeBackgroundTask::Update

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 579 · function

```
void FFakeBackgroundTask::Update()
```

AST · строки 579–579

```
579 Если (Duration > 0)
579   Операция — Duration--
```

<a id="sym-814415"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 590 · function

```
TEST_METHOD(Execute_StepByStep)
```

AST · строки 590–611

```
592 Объявляет — const int32 TaskDurationInTicks = 5;
593 Объявляет — FFakeAsyncTask AsyncTask(*TestRunner, 0, TaskDurationInTicks);
595 Объявляет — TAsyncResult<int> AsyncResult;
597 Объявляет — auto Command = CommandBuilder .Do(TEXT("Start producing value"), [&]() { AsyncResult = AsyncTask.ProduceValue(); }) .Until(TEXT("Value produced"), [&]() { return AsyncResult.GetFuture().IsReady(); }) .Build();
602 Объявляет — bool bDone = false;
603 Объявляет — int32 Timeout = TaskDurationInTicks + 1;
604 Цикл с условием — while (!bDone && Timeout--)
606   Записывает в bDone значение Command->Update()
607   Вызывает AsyncTask.Update()
610 Вызывает ASSERT_THAT(IsTrue(bDone))
```

<a id="sym-814416"></a>

## TEST_METHOD::__anon28bc76661c02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 598 · function

```
TEST_METHOD::__anon28bc76661c02()
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — [&]
598 Записывает в AsyncResult значение AsyncTask.ProduceValue()
```

<a id="sym-814417"></a>

## TEST_METHOD::__anon28bc76661d02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 599 · function

```
TEST_METHOD::__anon28bc76661d02()
```

Лямбда AST · строки 599–599

```
599 Захват лямбды — [&]
599 Возвращает AsyncResult.GetFuture().IsReady()
```

<a id="sym-814418"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 614 · function

```
TEST_METHOD(Execute_ByDoAsync)
```

AST · строки 614–632

```
616 Объявляет — const int32 TaskDurationInTicks = 5;
617 Объявляет — FFakeAsyncTask Task(*TestRunner, 0, TaskDurationInTicks);
619 Объявляет — auto Command = CommandBuilder .DoAsync<int>(TEXT("Produce value"), [&]() { return Task.ProduceValue(); }) .Build();
623 Объявляет — bool bDone = false;
624 Объявляет — int32 Timeout = TaskDurationInTicks + 1;
625 Цикл с условием — while (!bDone && Timeout--)
627   Записывает в bDone значение Command->Update()
628   Вызывает Task.Update()
631 Вызывает ASSERT_THAT(IsTrue(bDone))
```

<a id="sym-814419"></a>

## TEST_METHOD::__anon28bc76661e02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 620 · function

```
TEST_METHOD::__anon28bc76661e02()
```

Лямбда AST · строки 620–620

```
620 Захват лямбды — [&]
620 Возвращает Task.ProduceValue()
```

<a id="sym-814420"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 635 · function

```
TEST_METHOD(ExecuteAndGetResult_StepByStep)
```

AST · строки 635–659

```
637 Объявляет — const int ExpectedValue = 123;
638 Объявляет — const int32 TaskDurationInTicks = 5;
639 Объявляет — FFakeAsyncTask AsyncTask(*TestRunner, ExpectedValue, TaskDurationInTicks);
641 Объявляет — TAsyncResult<int> AsyncResult;
642 Объявляет — int Result = 0;
644 Объявляет — auto Command = CommandBuilder .Do(TEXT("Start producing value"), [&]() { AsyncResult = AsyncTask.ProduceValue(); }) .Until(TEXT("Value produced"), [&]() { return AsyncResult.GetFuture().IsReady(); }) .Then(TEXT("Save value"), [&]() { Result = AsyncResult.GetFuture().Get(); }) .Build();
650 Объявляет — bool bDone = false;
651 Объявляет — int32 Timeout = TaskDurationInTicks + 2;
652 Цикл с условием — while (!bDone && Timeout--)
654   Записывает в bDone значение Command->Update()
655   Вызывает AsyncTask.Update()
658 Вызывает ASSERT_THAT(AreEqual(ExpectedValue, Result))
```

<a id="sym-814421"></a>

## TEST_METHOD::__anon28bc76661f02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 645 · function

```
TEST_METHOD::__anon28bc76661f02()
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — [&]
645 Записывает в AsyncResult значение AsyncTask.ProduceValue()
```

<a id="sym-814422"></a>

## TEST_METHOD::__anon28bc76662002

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 646 · function

```
TEST_METHOD::__anon28bc76662002()
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [&]
646 Возвращает AsyncResult.GetFuture().IsReady()
```

<a id="sym-814423"></a>

## TEST_METHOD::__anon28bc76662102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 647 · function

```
TEST_METHOD::__anon28bc76662102()
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [&]
647 Записывает в Result значение AsyncResult.GetFuture().Get()
```

<a id="sym-814424"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 662 · function

```
TEST_METHOD(ExecuteAndGetResult_ByDoAsync)
```

AST · строки 662–686

```
664 Объявляет — const int ExpectedValue = 456;
665 Объявляет — const int32 TaskDurationInTicks = 5;
666 Объявляет — FFakeAsyncTask Task(*TestRunner, ExpectedValue, TaskDurationInTicks);
668 Объявляет — int Result = 0;
670 Объявляет — auto Command = CommandBuilder .DoAsync<int>(TEXT("Produce value"), [&]() { return Task.ProduceValue(); }, [&](int InResult) { Result = InResult; } ) .Build();
677 Объявляет — bool bDone = false;
678 Объявляет — int32 Timeout = TaskDurationInTicks + 2;
679 Цикл с условием — while (!bDone && Timeout--)
681   Записывает в bDone значение Command->Update()
682   Вызывает Task.Update()
685 Вызывает ASSERT_THAT(AreEqual(ExpectedValue, Result))
```

<a id="sym-814425"></a>

## TEST_METHOD::__anon28bc76662202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 672 · function

```
TEST_METHOD::__anon28bc76662202()
```

Лямбда AST · строки 672–672

```
672 Захват лямбды — [&]
672 Возвращает Task.ProduceValue()
```

<a id="sym-814426"></a>

## TEST_METHOD::__anon28bc76662302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 673 · function

```
TEST_METHOD::__anon28bc76662302(int InResult)
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — [&]
673 Записывает в Result значение InResult
```

<a id="sym-814427"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 689 · function

```
TEST_METHOD(ExecuteAndWait_StepByStep)
```

AST · строки 689–717

```
691 Объявляет — const int ProducedValue = 789;
692 Объявляет — const int32 AsyncTaskDuration = 5;
693 Объявляет — const int32 BackgroundTaskDuration = 10;
695 Объявляет — FFakeAsyncTask AsyncTask(*TestRunner, ProducedValue, AsyncTaskDuration);
696 Объявляет — FFakeBackgroundTask BackgroundTask(*TestRunner, ProducedValue, BackgroundTaskDuration);
698 Объявляет — TAsyncResult<int> AsyncResult;
700 Объявляет — auto Command = CommandBuilder .Do(TEXT("Start producing value"), [&]() { AsyncResult = AsyncTask.ProduceValue(); }) .Until(TEXT("Value produced"), [&]() { return AsyncResult.GetFuture().IsReady(); }) .Until(TEXT("Resource is ready"), [&]() { return BackgroundTask.IsReady(AsyncResult.GetFuture().Get()); }) .Build();
706 Объявляет — bool bDone = false;
707 Объявляет — int32 Timeout = BackgroundTaskDuration + 1;
708 Цикл с условием — while (!bDone && Timeout--)
710   Записывает в bDone значение Command->Update()
711   Вызывает AsyncTask.Update()
712   Вызывает BackgroundTask.Update()
715 Вызывает ASSERT_THAT(IsTrue(bDone))
716 Вызывает ASSERT_THAT(IsTrue(BackgroundTask.IsReady(ProducedValue)))
```

<a id="sym-814428"></a>

## TEST_METHOD::__anon28bc76662402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 701 · function

```
TEST_METHOD::__anon28bc76662402()
```

Лямбда AST · строки 701–701

```
701 Захват лямбды — [&]
701 Записывает в AsyncResult значение AsyncTask.ProduceValue()
```

<a id="sym-814429"></a>

## TEST_METHOD::__anon28bc76662502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 702 · function

```
TEST_METHOD::__anon28bc76662502()
```

Лямбда AST · строки 702–702

```
702 Захват лямбды — [&]
702 Возвращает AsyncResult.GetFuture().IsReady()
```

<a id="sym-814430"></a>

## TEST_METHOD::__anon28bc76662602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 703 · function

```
TEST_METHOD::__anon28bc76662602()
```

Лямбда AST · строки 703–703

```
703 Захват лямбды — [&]
703 Возвращает BackgroundTask.IsReady(AsyncResult.GetFuture().Get())
```

<a id="sym-814431"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 720 · function

```
TEST_METHOD(ExecuteAndWait_ByUntilAsync)
```

AST · строки 720–747

```
722 Объявляет — const int ProducedValue = 987;
723 Объявляет — const int32 AsyncTaskDuration = 5;
724 Объявляет — const int32 BackgroundTaskDuration = 10;
726 Объявляет — FFakeAsyncTask AsyncTask(*TestRunner, ProducedValue, AsyncTaskDuration);
727 Объявляет — FFakeBackgroundTask BackgroundTask(*TestRunner, ProducedValue, BackgroundTaskDuration);
729 Объявляет — auto Command = CommandBuilder .UntilAsync<int>(TEXT("Produced resource is ready"), [&]() { return AsyncTask.ProduceValue(); }, [&](int InResult) { return BackgroundTask.IsReady(InResult); } ) .Build();
736 Объявляет — bool bDone = false;
737 Объявляет — int32 Timeout = BackgroundTaskDuration + 1;
738 Цикл с условием — while (!bDone && Timeout--)
740   Записывает в bDone значение Command->Update()
741   Вызывает AsyncTask.Update()
742   Вызывает BackgroundTask.Update()
745 Вызывает ASSERT_THAT(IsTrue(bDone))
746 Вызывает ASSERT_THAT(IsTrue(BackgroundTask.IsReady(ProducedValue)))
```

<a id="sym-814432"></a>

## TEST_METHOD::__anon28bc76662702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 731 · function

```
TEST_METHOD::__anon28bc76662702()
```

Лямбда AST · строки 731–731

```
731 Захват лямбды — [&]
731 Возвращает AsyncTask.ProduceValue()
```

<a id="sym-814433"></a>

## TEST_METHOD::__anon28bc76662802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/CommandBuilderTests.cpp, строка 732 · function

```
TEST_METHOD::__anon28bc76662802(int InResult)
```

Лямбда AST · строки 732–732

```
732 Захват лямбды — [&]
732 Возвращает BackgroundTask.IsReady(InResult)
```

<a id="sym-814434"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 17 · function

```
BEFORE_EACH()
```

AST · строки 17–20

```
18 Записывает в Cmd1 значение MakeShared<FExecute>(*TestRunner, [&]() { Log.Add(Cmd1Name); }, *Cmd1Name)
19 Записывает в Cmd2 значение MakeShared<FExecute>(*TestRunner, [&]() { Log.Add(Cmd2Name); }, *Cmd2Name)
```

<a id="sym-814435"></a>

## BEFORE_EACH::__anonb5ede2d20102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 18 · function

```
BEFORE_EACH::__anonb5ede2d20102()
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — [&]
18 Вызывает Log.Add(Cmd1Name)
```

<a id="sym-814436"></a>

## BEFORE_EACH::__anonb5ede2d20202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 19 · function

```
BEFORE_EACH::__anonb5ede2d20202()
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — [&]
19 Вызывает Log.Add(Cmd2Name)
```

<a id="sym-814437"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 22 · function

```
TEST_METHOD(Update_WithRemainingCommands_ReturnsFalse)
```

AST · строки 22–26

```
24 Объявляет — FRunSequence sequence(Cmd1, Cmd2);
25 Вызывает ASSERT_THAT(IsFalse(sequence.Update()))
```

<a id="sym-814438"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 28 · function

```
TEST_METHOD(Update_OnLastCommand_ReturnTrue)
```

AST · строки 28–32

```
30 Объявляет — FRunSequence sequence(Cmd1);
31 Вызывает ASSERT_THAT(IsTrue(sequence.Update()))
```

<a id="sym-814439"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 34 · function

```
TEST_METHOD(Append_ANewCommand_AddsCommandToEnd)
```

AST · строки 34–45

```
36 Объявляет — FRunSequence sequence{ Cmd1 };
37 Вызывает sequence.Append(Cmd2)
39 Вызывает sequence.Update()
40 Вызывает sequence.Update()
42 Вызывает ASSERT_THAT(AreEqual(2, Log.Num()))
43 Вызывает ASSERT_THAT(AreEqual(Cmd1Name, Log[0]))
44 Вызывает ASSERT_THAT(AreEqual(Cmd2Name, Log[1]))
```

<a id="sym-814440"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 47 · function

```
TEST_METHOD(Prepend_ANewCommand_AddsCommandToBeginning)
```

AST · строки 47–58

```
49 Объявляет — FRunSequence sequence{ Cmd1 };
50 Вызывает sequence.Prepend(Cmd2)
52 Вызывает sequence.Update()
53 Вызывает sequence.Update()
55 Вызывает ASSERT_THAT(AreEqual(2, Log.Num()))
56 Вызывает ASSERT_THAT(AreEqual(Cmd2Name, Log[0]))
57 Вызывает ASSERT_THAT(AreEqual(Cmd1Name, Log[1]))
```

<a id="sym-814441"></a>

## FNamedCommand::FNamedCommand

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 69 · function

```
FNamedCommand::FNamedCommand(TArray<FString> & CommandLog,FString Name)
```

AST · строки 69–70

```
70 Инициализирует — : Log(CommandLog), CommandName(Name)
70 Пустое тело функции.
```

<a id="sym-814442"></a>

## FNamedCommand::Update

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 72 · function

```
bool FNamedCommand::Update()
```

AST · строки 72–76

```
74 Вызывает Log.Add(CommandName)
75 Возвращает true
```

<a id="sym-814443"></a>

## FTickingNamedCommand::FTickingNamedCommand

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 85 · function

```
FTickingNamedCommand::FTickingNamedCommand(TArray<FString> & CommandLog,FString Name,int32 Ticks)
```

AST · строки 85–86

```
86 Инициализирует — : FNamedCommand(CommandLog, Name), ExpectedCount(Ticks)
86 Пустое тело функции.
```

<a id="sym-814444"></a>

## FTickingNamedCommand::Update

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 88 · function

```
bool FTickingNamedCommand::Update()
```

AST · строки 88–98

```
90 Если (CurrentCount == ExpectedCount)
92   Возвращает true
95 Вызывает Log.Add(CommandName)
96 Операция — CurrentCount++
97 Возвращает false
```

<a id="sym-814445"></a>

## AFTER_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 123 · function

```
AFTER_EACH()
```

AST · строки 123–126

```
125 Вызывает ASSERT_THAT(IsTrue(Assertion(this)))
```

<a id="sym-814446"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 128 · function

```
TEST_METHOD(RunSequence_WithZeroCommands_DoesNotFail)
```

AST · строки 128–134

```
130 Вызывает AddCommand(new FRunSequence())
131 Записывает в Assertion значение [](RunSequenceTests* test) { return test->CommandLog.IsEmpty(); }
```

<a id="sym-814447"></a>

## TEST_METHOD::__anonb5ede2d20302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 131 · function

```
TEST_METHOD::__anonb5ede2d20302(RunSequenceTests* test)
```

Лямбда AST · строки 131–133

```
131 Захват лямбды — []
132 Возвращает test->CommandLog.IsEmpty()
```

<a id="sym-814448"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 136 · function

```
TEST_METHOD(RunSequence_WithOneCommand_RunsCommand)
```

AST · строки 136–142

```
138 Вызывает AddCommand(new FRunSequence(MakeShared<FNamedCommand>(CommandLog, Names[0])))
139 Записывает в Assertion значение [](RunSequenceTests* test) { return test->CommandLog.Num() == 1 && test->CommandLog[0] == test->Names[0]; }
```

<a id="sym-814449"></a>

## TEST_METHOD::__anonb5ede2d20402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 139 · function

```
TEST_METHOD::__anonb5ede2d20402(RunSequenceTests* test)
```

Лямбда AST · строки 139–141

```
139 Захват лямбды — []
140 Возвращает test->CommandLog.Num() == 1 && test->CommandLog[0] == test->Names[0]
```

<a id="sym-814450"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 144 · function

```
TEST_METHOD(RunSequence_WithNamedCommands_RunsCommandsInOrder)
```

AST · строки 144–171

```
146 Объявляет — TArray<TSharedPtr<FNamedCommand>> Commands;
147 Вызывает Commands.Add(MakeShared<FNamedCommand>(CommandLog, Names[0]))
148 Вызывает Commands.Add(MakeShared<FNamedCommand>(CommandLog, Names[1]))
149 Вызывает Commands.Add(MakeShared<FNamedCommand>(CommandLog, Names[2]))
150 Вызывает Commands.Add(MakeShared<FNamedCommand>(CommandLog, Names[3]))
151 Вызывает Commands.Add(MakeShared<FNamedCommand>(CommandLog, Names[4]))
153 Вызывает AddCommand(new FRunSequence(Commands))
155 Записывает в Assertion значение [](RunSequenceTests* test) { if (test->CommandLog.Num() != 5) { return false; } for (int32 i = 0; i < 5; i++) { if (test->CommandLog[i] != test->Names[i]) { return false; } } return true; }
```

<a id="sym-814451"></a>

## TEST_METHOD::__anonb5ede2d20502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 155 · function

```
TEST_METHOD::__anonb5ede2d20502(RunSequenceTests* test)
```

Лямбда AST · строки 155–170

```
155 Захват лямбды — []
156 Если (test->CommandLog.Num() != 5)
158   Возвращает false
161 Цикл — for (int32 i = 0; i < 5; i++)
163   Если (test->CommandLog[i] != test->Names[i])
165     Возвращает false
169 Возвращает true
```

<a id="sym-814452"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 173 · function

```
TEST_METHOD(RunSequence_WithTickingCommands_RunsCommandsInOrder)
```

AST · строки 173–206

```
175 Объявляет — TArray<TSharedPtr<FTickingNamedCommand>> Commands;
176 Вызывает Commands.Add(MakeShared<FTickingNamedCommand>(CommandLog, Names[0], 3))
177 Вызывает Commands.Add(MakeShared<FTickingNamedCommand>(CommandLog, Names[1], 3))
178 Вызывает Commands.Add(MakeShared<FTickingNamedCommand>(CommandLog, Names[2], 3))
179 Вызывает Commands.Add(MakeShared<FTickingNamedCommand>(CommandLog, Names[3], 3))
180 Вызывает Commands.Add(MakeShared<FTickingNamedCommand>(CommandLog, Names[4], 3))
182 Вызывает AddCommand(new FRunSequence(Commands))
184 Записывает в Assertion значение [](RunSequenceTests* test) { if (test->CommandLog.Num() != 15) { return false; } int32 NameIndex = -1; for (int32 CommandIndex = 0; CommandIndex < test->CommandLog.Num(); CommandIndex++) { if (CommandIndex % 3 == 0) { NameIndex++; } if (test->CommandLog[CommandIndex] != test->Names[NameIndex]) { return false; } } return true; }
```

<a id="sym-814453"></a>

## TEST_METHOD::__anonb5ede2d20602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 184 · function

```
TEST_METHOD::__anonb5ede2d20602(RunSequenceTests* test)
```

Лямбда AST · строки 184–205

```
184 Захват лямбды — []
185 Если (test->CommandLog.Num() != 15)
187   Возвращает false
190 Объявляет — int32 NameIndex = -1;
191 Цикл — for (int32 CommandIndex = 0; CommandIndex < test->CommandLog.Num(); CommandIndex++)
193   Если (CommandIndex % 3 == 0)
195     Операция — NameIndex++
198   Если (test->CommandLog[CommandIndex] != test->Names[NameIndex])
200     Возвращает false
204 Возвращает true
```

<a id="sym-814454"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 208 · function

```
TEST_METHOD(RunSequence_WithSequences_RunsCommandsInOrder)
```

AST · строки 208–239

```
210 Объявляет — TArray<TSharedPtr<FNamedCommand>> Cmds1;
211 Объявляет — TArray<TSharedPtr<FNamedCommand>> Cmds2;
212 Объявляет — TArray<TSharedPtr<FNamedCommand>> Cmds3;
214 Вызывает Cmds1.Add(MakeShared<FNamedCommand>(CommandLog, Names[0]))
215 Вызывает Cmds1.Add(MakeShared<FNamedCommand>(CommandLog, Names[1]))
216 Вызывает Cmds1.Add(MakeShared<FNamedCommand>(CommandLog, Names[2]))
218 Вызывает Cmds2.Add(MakeShared<FNamedCommand>(CommandLog, Names[3]))
219 Вызывает Cmds2.Add(MakeShared<FNamedCommand>(CommandLog, Names[4]))
220 Вызывает Cmds2.Add(MakeShared<FNamedCommand>(CommandLog, Names[5]))
222 Вызывает Cmds3.Add(MakeShared<FNamedCommand>(CommandLog, Names[6]))
223 Вызывает Cmds3.Add(MakeShared<FNamedCommand>(CommandLog, Names[7]))
224 Вызывает Cmds3.Add(MakeShared<FNamedCommand>(CommandLog, Names[8]))
226 Вызывает AddCommand(new FRunSequence(MakeShared<FRunSequence>(Cmds1), MakeShared<FRunSequence>(Cmds2), MakeShared<FRunSequence>(Cmds3)))
228 Записывает в Assertion значение [](RunSequenceTests* test) { for (int32 i = 0; i < 9; i++) { if (test->CommandLog[i] != test->Names[i]) { return false; } } return true; }
```

<a id="sym-814455"></a>

## TEST_METHOD::__anonb5ede2d20702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 228 · function

```
TEST_METHOD::__anonb5ede2d20702(RunSequenceTests* test)
```

Лямбда AST · строки 228–238

```
228 Захват лямбды — []
229 Цикл — for (int32 i = 0; i < 9; i++)
231   Если (test->CommandLog[i] != test->Names[i])
233     Возвращает false
237 Возвращает true
```

<a id="sym-814456"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 241 · function

```
TEST_METHOD(RunSequence_WithSeparateSequences_RunsCommandsInOrder)
```

AST · строки 241–274

```
243 Объявляет — TArray<TSharedPtr<FNamedCommand>> Cmds1;
244 Объявляет — TArray<TSharedPtr<FNamedCommand>> Cmds2;
245 Объявляет — TArray<TSharedPtr<FNamedCommand>> Cmds3;
247 Вызывает Cmds1.Add(MakeShared<FNamedCommand>(CommandLog, Names[0]))
248 Вызывает Cmds1.Add(MakeShared<FNamedCommand>(CommandLog, Names[1]))
249 Вызывает Cmds1.Add(MakeShared<FNamedCommand>(CommandLog, Names[2]))
251 Вызывает Cmds2.Add(MakeShared<FNamedCommand>(CommandLog, Names[3]))
252 Вызывает Cmds2.Add(MakeShared<FNamedCommand>(CommandLog, Names[4]))
253 Вызывает Cmds2.Add(MakeShared<FNamedCommand>(CommandLog, Names[5]))
255 Вызывает Cmds3.Add(MakeShared<FNamedCommand>(CommandLog, Names[6]))
256 Вызывает Cmds3.Add(MakeShared<FNamedCommand>(CommandLog, Names[7]))
257 Вызывает Cmds3.Add(MakeShared<FNamedCommand>(CommandLog, Names[8]))
259 Вызывает AddCommand(new FRunSequence(Cmds1))
260 Вызывает AddCommand(new FRunSequence(Cmds2))
261 Вызывает AddCommand(new FRunSequence(Cmds3))
263 Записывает в Assertion значение [](RunSequenceTests* test) { for (int32 i = 0; i < 9; i++) { if (test->CommandLog[i] != test->Names[i]) { return false; } } return true; }
```

<a id="sym-814457"></a>

## TEST_METHOD::__anonb5ede2d20802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 263 · function

```
TEST_METHOD::__anonb5ede2d20802(RunSequenceTests* test)
```

Лямбда AST · строки 263–273

```
263 Захват лямбды — []
264 Цикл — for (int32 i = 0; i < 9; i++)
266   Если (test->CommandLog[i] != test->Names[i])
268     Возвращает false
272 Возвращает true
```

<a id="sym-814458"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 276 · function

```
TEST_METHOD(RunSequence_WithUntilCommands_RunsCommandsInOrder)
```

AST · строки 276–305

```
278 Объявляет — TArray<TSharedPtr<IAutomationLatentCommand>> Cmds;
279 Вызывает Cmds.Add(MakeShared<FWaitUntil>(*TestRunner, [&]() { static int32 attempt = 0; CommandLog.Add(Names[0]); if (++attempt > 3) { attempt = 0; return true; } return false; }))
289 Вызывает Cmds.Add(MakeShared<FWaitUntil>(*TestRunner, [&]() { static int32 attempt = 0; CommandLog.Add(Names[1]); if (++attempt > 4) { attempt = 0; return true; } return false; }))
300 Вызывает AddCommand(new FRunSequence(Cmds))
302 Записывает в Assertion значение [](RunSequenceTests* test) { return test->CommandLog.Num() == 9; }
```

<a id="sym-814459"></a>

## TEST_METHOD::__anonb5ede2d20902

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 279 · function

```
TEST_METHOD::__anonb5ede2d20902()
```

Лямбда AST · строки 279–288

```
279 Захват лямбды — [&]
280 Объявляет — static int32 attempt = 0;
281 Вызывает CommandLog.Add(Names[0])
282 Если (++attempt > 3)
284   Записывает в attempt значение 0
285   Возвращает true
287 Возвращает false
```

<a id="sym-814460"></a>

## TEST_METHOD::__anonb5ede2d20a02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 289 · function

```
TEST_METHOD::__anonb5ede2d20a02()
```

Лямбда AST · строки 289–298

```
289 Захват лямбды — [&]
290 Объявляет — static int32 attempt = 0;
291 Вызывает CommandLog.Add(Names[1])
292 Если (++attempt > 4)
294   Записывает в attempt значение 0
295   Возвращает true
297 Возвращает false
```

<a id="sym-814461"></a>

## TEST_METHOD::__anonb5ede2d20b02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 302 · function

```
TEST_METHOD::__anonb5ede2d20b02(RunSequenceTests* test)
```

Лямбда AST · строки 302–304

```
302 Захват лямбды — []
303 Возвращает test->CommandLog.Num() == 9
```

<a id="sym-814462"></a>

## FFakeAsyncTask::FFakeAsyncTask

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 311 · function

```
FFakeAsyncTask::FFakeAsyncTask(FAutomationTestBase & InTestRunner)
```

AST · строки 311–311

```
311 Инициализирует — : TestRunner{ InTestRunner }
311 Пустое тело функции.
```

<a id="sym-814463"></a>

## FFakeAsyncTask::~FFakeAsyncTask

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 313 · function

```
FFakeAsyncTask::~FFakeAsyncTask()
```

AST · строки 313–316

```
315 Если (InProgress())
315   Вызывает Complete(0)
```

<a id="sym-814464"></a>

## FFakeAsyncTask::Start

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 318 · function

```
TAsyncResult<int> FFakeAsyncTask::Start()
```

AST · строки 318–327

```
320 Если (TestRunner.AddErrorIfFalse(!IsRunning, TEXT("Async task has already been started")))
322   Записывает в IsRunning значение true
323   Записывает в Promise значение MakeShared<TPromise<int>>()
324   Возвращает TAsyncResult<int>(Promise->GetFuture(), nullptr, nullptr)
326 Возвращает TAsyncResult<int>()
```

<a id="sym-814465"></a>

## FFakeAsyncTask::Complete

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 329 · function

```
void FFakeAsyncTask::Complete(int Value)
```

AST · строки 329–336

```
331 Если (TestRunner.AddErrorIfFalse(IsRunning, TEXT("Cannot set the async task result if it's not running")))
333   Записывает в IsRunning значение false
334   Вызывает Promise->SetValue(Value)
```

<a id="sym-814466"></a>

## FFakeAsyncTask::InProgress

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 338 · function

```
bool FFakeAsyncTask::InProgress() const
```

AST · строки 338–338

```
338 Возвращает IsRunning
```

<a id="sym-814467"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 348 · function

```
TEST_METHOD(AsyncExecute_InvokesAsyncActionWhenUpdated)
```

AST · строки 348–360

```
350 Объявляет — FFakeAsyncTask Task(*TestRunner);
352 Объявляет — TAsyncExecute<int> AsyncExecute = TAsyncExecute<int>( *TestRunner, [&]() { return Task.Start(); } );
357 Вызывает ASSERT_THAT(IsFalse(Task.InProgress(), TEXT("Default state of async task is invalid")))
358 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
359 Вызывает ASSERT_THAT(IsTrue(Task.InProgress(), TEXT("Async task hasn't been started")))
```

<a id="sym-814468"></a>

## TEST_METHOD::__anonb5ede2d20c02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 354 · function

```
TEST_METHOD::__anonb5ede2d20c02()
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — [&]
354 Возвращает Task.Start()
```

<a id="sym-814469"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 362 · function

```
TEST_METHOD(AsyncExecute_InvokesAsyncActionOnce)
```

AST · строки 362–384

```
364 Объявляет — FFakeAsyncTask Task(*TestRunner);
365 Объявляет — int32 Counter = 0;
367 Объявляет — TAsyncExecute<int> AsyncExecute = TAsyncExecute<int>( *TestRunner, [&]() { Counter++; return Task.Start(); } );
376 Объявляет — int32 Ticks = 3;
377 Объявляет — bool bDone = false;
378 Цикл с условием — while (!bDone && Ticks--)
380   Записывает в bDone значение AsyncExecute.Update()
382 Вызывает ASSERT_THAT(IsFalse(bDone, TEXT("Command stopped execution early")))
383 Вызывает ASSERT_THAT(AreEqual(1, Counter, TEXT("Async action was invoked multiple times")))
```

<a id="sym-814470"></a>

## TEST_METHOD::__anonb5ede2d20d02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 370 · function

```
TEST_METHOD::__anonb5ede2d20d02()
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [&]
371 Операция — Counter++
372 Возвращает Task.Start()
```

<a id="sym-814471"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 386 · function

```
TEST_METHOD(AsyncExecute_WaitsUntilAsyncResultIsReady)
```

AST · строки 386–407

```
388 Объявляет — FFakeAsyncTask Task(*TestRunner);
390 Объявляет — TAsyncExecute<int> AsyncExecute = TAsyncExecute<int>( *TestRunner, [&]() { return Task.Start(); } );
396 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
398 Объявляет — bool bDone = false;
399 Цикл — for (int32 i = 0; !bDone && i < 10; i++)
401   Записывает в bDone значение AsyncExecute.Update()
403 Вызывает ASSERT_THAT(IsFalse(bDone, TEXT("Command stopped execution before the async task was completed")))
405 Вызывает Task.Complete(0)
406 Вызывает ASSERT_THAT(IsTrue(AsyncExecute.Update(), TEXT("Command failed to stop execution after the async task was completed")))
```

<a id="sym-814472"></a>

## TEST_METHOD::__anonb5ede2d20e02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 392 · function

```
TEST_METHOD::__anonb5ede2d20e02()
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [&]
392 Возвращает Task.Start()
```

<a id="sym-814473"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 409 · function

```
TEST_METHOD(AsyncExecute_FExecute_CompletesWhenAsyncActionIsCompleted)
```

AST · строки 409–432

```
411 Объявляет — FFakeAsyncTask Task(*TestRunner);
413 Объявляет — TAsyncExecute<int, FExecute> AsyncExecute = TAsyncExecute<int, FExecute>( *TestRunner, [&]() { return Task.Start(); }, FTimespan::FromSeconds(1), nullptr, [](int) {} );
422 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
424 Вызывает Task.Complete(0)
426 Объявляет — bool bDone = false;
427 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
429   Записывает в bDone значение AsyncExecute.Update()
431 Вызывает ASSERT_THAT(IsTrue(bDone, TEXT("Command failed to stop execution after the async task was completed")))
```

<a id="sym-814474"></a>

## TEST_METHOD::__anonb5ede2d20f02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 415 · function

```
TEST_METHOD::__anonb5ede2d20f02()
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — [&]
415 Возвращает Task.Start()
```

<a id="sym-814475"></a>

## TEST_METHOD::__anonb5ede2d21002

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 418 · function

```
TEST_METHOD::__anonb5ede2d21002(int)
```

Лямбда AST · строки 418–418

```
418 Захват лямбды — []
418 Пустое тело функции.
```

<a id="sym-814476"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 434 · function

```
TEST_METHOD(AsyncExecute_FExecute_InvokesResultCallbackWhenAsyncActionIsCompleted)
```

AST · строки 434–461

```
436 Объявляет — FFakeAsyncTask Task(*TestRunner);
437 Объявляет — bool bInvoked = false;
439 Объявляет — TAsyncExecute<int, FExecute> AsyncExecute = TAsyncExecute<int, FExecute>( *TestRunner, [&]() { return Task.Start(); }, FTimespan::FromSeconds(1), nullptr, [&](int) { bInvoked = true; } );
448 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
450 Вызывает ASSERT_THAT(IsFalse(bInvoked, TEXT("Callback was invoked early")))
451 Вызывает Task.Complete(0)
454 Объявляет — bool bDone = false;
455 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
457   Записывает в bDone значение AsyncExecute.Update()
459 Вызывает ASSERT_THAT(IsTrue(bDone, TEXT("Command did not stop execution")))
460 Вызывает ASSERT_THAT(IsTrue(bInvoked, TEXT("Callback hasn't been invoked")))
```

<a id="sym-814477"></a>

## TEST_METHOD::__anonb5ede2d21102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 441 · function

```
TEST_METHOD::__anonb5ede2d21102()
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [&]
441 Возвращает Task.Start()
```

<a id="sym-814478"></a>

## TEST_METHOD::__anonb5ede2d21202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 444 · function

```
TEST_METHOD::__anonb5ede2d21202(int)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [&]
444 Записывает в bInvoked значение true
```

<a id="sym-814479"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 463 · function

```
TEST_METHOD(AsyncExecute_FExecute_InvokesResultCallbackOnce)
```

AST · строки 463–488

```
465 Объявляет — FFakeAsyncTask Task(*TestRunner);
466 Объявляет — int Counter = 0;
468 Объявляет — TAsyncExecute<int, FExecute> AsyncExecute = TAsyncExecute<int, FExecute>( *TestRunner, [&]() { return Task.Start(); }, FTimespan::FromSeconds(1), nullptr, [&](int) { Counter++; } );
477 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
479 Вызывает Task.Complete(0)
481 Объявляет — bool bDone = false;
482 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
484   Записывает в bDone значение AsyncExecute.Update()
486 Вызывает ASSERT_THAT(IsTrue(bDone, TEXT("Command did not stop execution")))
487 Вызывает ASSERT_THAT(AreEqual(1, Counter, "Callback was invoked multiple times"))
```

<a id="sym-814480"></a>

## TEST_METHOD::__anonb5ede2d21302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 470 · function

```
TEST_METHOD::__anonb5ede2d21302()
```

Лямбда AST · строки 470–470

```
470 Захват лямбды — [&]
470 Возвращает Task.Start()
```

<a id="sym-814481"></a>

## TEST_METHOD::__anonb5ede2d21402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 473 · function

```
TEST_METHOD::__anonb5ede2d21402(int)
```

Лямбда AST · строки 473–473

```
473 Захват лямбды — [&]
473 Операция — Counter++
```

<a id="sym-814482"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 490 · function

```
TEST_METHOD(AsyncExecute_FExecute_PassesValueToResultCallback)
```

AST · строки 490–516

```
492 Объявляет — FFakeAsyncTask Task(*TestRunner);
493 Объявляет — int Result = 0;
495 Объявляет — TAsyncExecute<int, FExecute> AsyncExecute = TAsyncExecute<int, FExecute>( *TestRunner, [&]() { return Task.Start(); }, FTimespan::FromSeconds(1), nullptr, [&](int InResult) { Result = InResult; } );
504 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
506 Объявляет — const int ExpectedResult = 5;
507 Вызывает Task.Complete(ExpectedResult)
509 Объявляет — bool bDone = false;
510 Цикл — for (int32 i = 0; !bDone && i < 2; i++)
512   Записывает в bDone значение AsyncExecute.Update()
514 Вызывает ASSERT_THAT(IsTrue(bDone, TEXT("Command did not stop execution")))
515 Вызывает ASSERT_THAT(AreEqual(ExpectedResult, Result, TEXT("Incorrect value passed to result callback")))
```

<a id="sym-814483"></a>

## TEST_METHOD::__anonb5ede2d21502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 497 · function

```
TEST_METHOD::__anonb5ede2d21502()
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — [&]
497 Возвращает Task.Start()
```

<a id="sym-814484"></a>

## TEST_METHOD::__anonb5ede2d21602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 500 · function

```
TEST_METHOD::__anonb5ede2d21602(int InResult)
```

Лямбда AST · строки 500–500

```
500 Захват лямбды — [&]
500 Записывает в Result значение InResult
```

<a id="sym-814485"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 518 · function

```
TEST_METHOD(AsyncExecute_FWaitUntil_InvokesResultCallbackOnEveryUpdateWhenAsyncActionIsCompleted)
```

AST · строки 518–550

```
520 Объявляет — FFakeAsyncTask Task(*TestRunner);
521 Объявляет — int Counter = 0;
523 Объявляет — TAsyncExecute<int, FWaitUntil> AsyncExecute = TAsyncExecute<int, FWaitUntil>( *TestRunner, [&]() { return Task.Start(); }, FTimespan::FromSeconds(1), nullptr, [&](int) { Counter++; return false; } );
536 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
538 Вызывает ASSERT_THAT(AreEqual(0, Counter, TEXT("Callback was invoked early")))
540 Вызывает Task.Complete(0)
541 Объявляет — const int32 Ticks = 10;
542 Объявляет — bool bDone = false;
543 Цикл — for (int32 i = 0; !bDone && i < Ticks; i++)
545   Записывает в bDone значение AsyncExecute.Update()
547 Вызывает ASSERT_THAT(IsFalse(bDone, TEXT("Command execution stopped before the condition was met")))
549 Вызывает ASSERT_THAT(AreEqual(Ticks - 1, Counter, TEXT("Incorrect number of callback invocations")))
```

<a id="sym-814486"></a>

## TEST_METHOD::__anonb5ede2d21702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 525 · function

```
TEST_METHOD::__anonb5ede2d21702()
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [&]
525 Возвращает Task.Start()
```

<a id="sym-814487"></a>

## TEST_METHOD::__anonb5ede2d21802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 529 · function

```
TEST_METHOD::__anonb5ede2d21802(int)
```

Лямбда AST · строки 529–532

```
528 Захват лямбды — [&]
530 Операция — Counter++
531 Возвращает false
```

<a id="sym-814488"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 552 · function

```
TEST_METHOD(AsyncExecute_FWaitUntil_PassesValueToResultCallback)
```

AST · строки 552–586

```
554 Объявляет — FFakeAsyncTask Task(*TestRunner);
555 Объявляет — const int ExpectedResult = 6;
556 Объявляет — bool bAllValuesAreValid = true;
557 Объявляет — bool bInvoked = false;
559 Объявляет — TAsyncExecute<int, FWaitUntil> AsyncExecute = TAsyncExecute<int, FWaitUntil>( *TestRunner, [&]() { return Task.Start(); }, FTimespan::FromSeconds(1), nullptr, [&](int Value) { bInvoked = true; if (Value != ExpectedResult) { bAllValuesAreValid = false; } return false; } );
576 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
578 Вызывает Task.Complete(ExpectedResult)
579 Объявляет — bool bDone = false;
580 Цикл — for (int32 i = 0; !bDone && i < 10; i++)
582   Записывает в bDone значение AsyncExecute.Update()
584 Вызывает ASSERT_THAT(IsTrue(bInvoked, TEXT("Result callback was not invoked")))
585 Вызывает ASSERT_THAT(IsTrue(bAllValuesAreValid, TEXT("Incorrect value passed to result callback")))
```

<a id="sym-814489"></a>

## TEST_METHOD::__anonb5ede2d21902

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 561 · function

```
TEST_METHOD::__anonb5ede2d21902()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [&]
561 Возвращает Task.Start()
```

<a id="sym-814490"></a>

## TEST_METHOD::__anonb5ede2d21a02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 565 · function

```
TEST_METHOD::__anonb5ede2d21a02(int Value)
```

Лямбда AST · строки 565–572

```
564 Захват лямбды — [&]
566 Записывает в bInvoked значение true
567 Если (Value != ExpectedResult)
569   Записывает в bAllValuesAreValid значение false
571 Возвращает false
```

<a id="sym-814491"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 588 · function

```
TEST_METHOD(AsyncExecute_FWaitUntil_CompletesWhenResultCallbackReturnsTrue)
```

AST · строки 588–614

```
590 Объявляет — FFakeAsyncTask Task(*TestRunner);
591 Объявляет — bool bCallbackReturnValue = false;
593 Объявляет — TAsyncExecute<int, FWaitUntil> AsyncExecute = TAsyncExecute<int, FWaitUntil>( *TestRunner, [&]() { return Task.Start(); }, FTimespan::FromSeconds(1), nullptr, [&](int) { return bCallbackReturnValue; } );
602 Вызывает ASSERT_THAT(IsFalse(AsyncExecute.Update(), TEXT("Command stopped execution early")))
604 Вызывает Task.Complete(0)
605 Объявляет — bool bDone = false;
606 Цикл — for (int i = 0; !bDone && i < 10; i++)
608   Записывает в bDone значение AsyncExecute.Update()
610 Вызывает ASSERT_THAT(IsFalse(bDone, TEXT("Command stopped execution before the condition was met")))
612 Записывает в bCallbackReturnValue значение true
613 Вызывает ASSERT_THAT(IsTrue(AsyncExecute.Update(), TEXT("Command failed to stop execution after the condition was met")))
```

<a id="sym-814492"></a>

## TEST_METHOD::__anonb5ede2d21b02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 595 · function

```
TEST_METHOD::__anonb5ede2d21b02()
```

Лямбда AST · строки 595–595

```
595 Захват лямбды — [&]
595 Возвращает Task.Start()
```

<a id="sym-814493"></a>

## TEST_METHOD::__anonb5ede2d21c02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 598 · function

```
TEST_METHOD::__anonb5ede2d21c02(int)
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — [&]
598 Возвращает bCallbackReturnValue
```

<a id="sym-814494"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 621 · function

```
BEFORE_EACH()
```

AST · строки 621–624

```
623 Записывает в Task значение MakeShared<FFakeAsyncTask>(*TestRunner)
```

<a id="sym-814495"></a>

## AFTER_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 626 · function

```
AFTER_EACH()
```

AST · строки 626–631

```
628 Вызывает ASSERT_THAT(IsTrue(Task->InProgress(), TEXT("Async task hasn't been started")))
629 Вызывает ClearExpectedError(*TestRunner, "Latent command timed out")
630 Вызывает Task.Reset()
```

<a id="sym-814496"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 633 · function

```
TEST_METHOD(AsyncExecute_FExecute_DoesNotInvokeResultCallbackOnTimeout)
```

AST · строки 633–645

```
635 Вызывает AddCommand(MakeShared<TAsyncExecute<int, FExecute>>( *TestRunner, [this]() { return Task->Start(); }, FTimespan::FromMilliseconds(1), nullptr, [this](int) { AddError("Result callback should not be invoked after timeout"); } ))
```

<a id="sym-814497"></a>

## TEST_METHOD::__anonb5ede2d21d02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 637 · function

```
TEST_METHOD::__anonb5ede2d21d02()
```

Лямбда AST · строки 637–637

```
637 Захват лямбды — [this]
637 Возвращает Task->Start()
```

<a id="sym-814498"></a>

## TEST_METHOD::__anonb5ede2d21e02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 641 · function

```
TEST_METHOD::__anonb5ede2d21e02(int)
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [this]
642 Вызывает AddError("Result callback should not be invoked after timeout")
```

<a id="sym-814499"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 647 · function

```
TEST_METHOD(AsyncExecute_FWaitUntil_DoesNotInvokeResultCallbackOnTimeout)
```

AST · строки 647–660

```
649 Вызывает AddCommand(MakeShared<TAsyncExecute<int, FWaitUntil>>( *TestRunner, [this]() { return Task->Start(); }, FTimespan::FromMilliseconds(1), nullptr, [this](int) { AddError("Result callback should not be invoked after timeout"); return true; } ))
```

<a id="sym-814500"></a>

## TEST_METHOD::__anonb5ede2d21f02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 651 · function

```
TEST_METHOD::__anonb5ede2d21f02()
```

Лямбда AST · строки 651–651

```
651 Захват лямбды — [this]
651 Возвращает Task->Start()
```

<a id="sym-814501"></a>

## TEST_METHOD::__anonb5ede2d22002

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 655 · function

```
TEST_METHOD::__anonb5ede2d22002(int)
```

Лямбда AST · строки 655–658

```
654 Захват лямбды — [this]
656 Вызывает AddError("Result callback should not be invoked after timeout")
657 Возвращает true
```

<a id="sym-814502"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 665 · function

```
TEST_METHOD(Timeout_WithNoValueProvided_IsGreaterThanZero)
```

AST · строки 665–669

```
667 Объявляет — FWaitUntil command(*TestRunner, []() { return true; });
668 Вызывает ASSERT_THAT(IsTrue(command.Timeout > FTimespan::Zero()))
```

<a id="sym-814503"></a>

## TEST_METHOD::__anonb5ede2d22102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 667 · function

```
TEST_METHOD::__anonb5ede2d22102()
```

Лямбда AST · строки 667–667

```
667 Захват лямбды — []
667 Возвращает true
```

<a id="sym-814504"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 671 · function

```
TEST_METHOD(Timeout_WithSpecificValue_IsUsed)
```

AST · строки 671–676

```
673 Объявляет — FTimespan Timeout = FTimespan::FromSeconds(100);
674 Объявляет — FWaitUntil command(*TestRunner, []() { return true; }, Timeout);
675 Вызывает ASSERT_THAT(AreEqual(Timeout, command.Timeout))
```

<a id="sym-814505"></a>

## TEST_METHOD::__anonb5ede2d22202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 674 · function

```
TEST_METHOD::__anonb5ede2d22202()
```

Лямбда AST · строки 674–674

```
674 Захват лямбды — []
674 Возвращает true
```

<a id="sym-814506"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 678 · function

```
TEST_METHOD(Timeout_WithDefaultValue_UsesCVar)
```

AST · строки 678–682

```
680 Объявляет — FWaitUntil command(*TestRunner, []() { return true; }, CQTest::DefaultTimeout);
681 Вызывает ASSERT_THAT(IsNear(CQTestConsoleVariables::CommandTimeout, static_cast<float>(command.Timeout.GetTotalSeconds()), SMALL_NUMBER))
```

<a id="sym-814507"></a>

## TEST_METHOD::__anonb5ede2d22302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 680 · function

```
TEST_METHOD::__anonb5ede2d22302()
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — []
680 Возвращает true
```

<a id="sym-814508"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 684 · function

```
TEST_METHOD(Timeout_WithOverriddenCvar_UsesOverriddenValue)
```

AST · строки 684–695

```
686 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(CQTestConsoleVariables::CommandTimeoutName);
687 Вызывает ASSERT_THAT(IsNotNull(ConsoleVariable))
689 Объявляет — const float NewTimeout = ConsoleVariable->GetFloat() + 1;
690 Объявляет — FString NewTimeoutStr = FString::Printf(TEXT("%f"), NewTimeout);
691 Объявляет — TSharedPtr<FScopedTestEnvironment> TestEnvironment = UCQTestSettings::SetTestClassTimeouts(FTimespan::FromSeconds(NewTimeout));
693 Объявляет — FWaitUntil command(*TestRunner, []() { return true; }, CQTest::DefaultTimeout);
694 Вызывает ASSERT_THAT(IsNear(NewTimeout, static_cast<float>(command.Timeout.GetTotalSeconds()), SMALL_NUMBER))
```

<a id="sym-814509"></a>

## TEST_METHOD::__anonb5ede2d22402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 693 · function

```
TEST_METHOD::__anonb5ede2d22402()
```

Лямбда AST · строки 693–693

```
693 Захват лямбды — []
693 Возвращает true
```

<a id="sym-814510"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 700 · function

```
TEST_METHOD(Timeout_SetInBeforeEach_PersistsInTest)
```

AST · строки 700–710

```
702 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(CQTestConsoleVariables::CommandTimeoutName);
703 Вызывает ASSERT_THAT(IsNotNull(ConsoleVariable))
705 Объявляет — const double TimeoutValue = ConsoleVariable->GetFloat() + 1;
706 Объявляет — TSharedPtr<FScopedTestEnvironment> TestEnvironment = UCQTestSettings::SetTestClassTimeouts(FTimespan::FromSeconds(TimeoutValue));
708 Объявляет — FWaitUntil command(*TestRunner, []() { return true; }, CQTest::DefaultTimeout);
709 Вызывает ASSERT_THAT(IsNear(TimeoutValue, command.Timeout.GetTotalSeconds(), 0.01))
```

<a id="sym-814511"></a>

## TEST_METHOD::__anonb5ede2d22502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 708 · function

```
TEST_METHOD::__anonb5ede2d22502()
```

Лямбда AST · строки 708–708

```
708 Захват лямбды — []
708 Возвращает true
```

<a id="sym-814512"></a>

## SetPropertyValue

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 720 · function

```
bool SetPropertyValue(const FName & PropertyName,const FString & PropertyValue,FString & OutError)
```

AST · строки 720–740

```
722 Объявляет — UCQTestSettings* DefaultSettings = GetMutableDefault<UCQTestSettings>();
723 Если (!IsValid(DefaultSettings))
725   Записывает в OutError значение TEXT("Could not load default CQTest Settings.")
726   Возвращает false
729 Если (FProperty* Property = FindFProperty<FFloatProperty>(UCQTestSettings::StaticClass(), PropertyName))
731   Вызывает Property->ImportText_InContainer(*PropertyValue, DefaultSettings, DefaultSettings, PPF_None)
733   Объявляет — FPropertyChangedEvent ChangeEvent(Property, EPropertyChangeType::ValueSet);
734   Вызывает DefaultSettings->PostEditChangeProperty(ChangeEvent)
735   Возвращает true
738 Записывает в OutError значение FString::Format(TEXT("Property '{0}' was not found in the CQTest Settings."), { PropertyName.ToString() })
739 Возвращает false
```

<a id="sym-814513"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 742 · function

```
BEFORE_EACH()
```

AST · строки 742–751

```
744 Объявляет — float DefaultTimeout = GetDefault<UCQTestSettings>()->CommandTimeout;
745 Записывает в ExpectedTimeout значение DefaultTimeout + 1
746 Записывает в OriginalTimeout значение FString::SanitizeFloat(DefaultTimeout)
748 Объявляет — FString ErrorMessage;
749 Объявляет — const bool bWasUpdated = SetPropertyValue(TEXT("CommandTimeout"), FString::SanitizeFloat(ExpectedTimeout), ErrorMessage);
750 Вызывает AddErrorIfFalse(bWasUpdated, ErrorMessage)
```

<a id="sym-814514"></a>

## AFTER_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 753 · function

```
AFTER_EACH()
```

AST · строки 753–758

```
755 Объявляет — FString ErrorMessage;
756 Объявляет — const bool bWasUpdated = SetPropertyValue(TEXT("CommandTimeout"), OriginalTimeout, ErrorMessage);
757 Вызывает AddErrorIfFalse(bWasUpdated, ErrorMessage)
```

<a id="sym-814515"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 760 · function

```
TEST_METHOD(Timeout_SetInBeforeEach_PersistsInTest)
```

AST · строки 760–764

```
762 Объявляет — FWaitUntil command(*TestRunner, []() { return true; }, CQTest::DefaultTimeout);
763 Вызывает ASSERT_THAT(IsNear(ExpectedTimeout, command.Timeout.GetTotalSeconds(), 0.01))
```

<a id="sym-814516"></a>

## TEST_METHOD::__anonb5ede2d22602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Commands/TestCommandsTests.cpp, строка 762 · function

```
TEST_METHOD::__anonb5ede2d22602()
```

Лямбда AST · строки 762–762

```
762 Захват лямбды — []
762 Возвращает true
```

<a id="sym-814517"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 12 · function

```
BEFORE_EACH()
```

AST · строки 12–15

```
14 Записывает в SlateComponent значение MakeUnique<FCQTestSlateComponent>()
```

<a id="sym-814518"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 17 · function

```
TEST_METHOD(HaveTicksElapsed_WithoutTicking_ReturnsFalse)
```

AST · строки 17–20

```
19 Вызывает ASSERT_THAT(IsTrue(SlateComponent->HaveTicksElapsed(0)))
```

<a id="sym-814519"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 22 · function

```
TEST_METHOD(HaveTicksElapsed_AfterTicking_ReturnsTrue)
```

AST · строки 22–27

```
24 Вызывает ASSERT_THAT(IsFalse(SlateComponent->HaveTicksElapsed(1)))
25 Вызывает FSlateApplication::Get().Tick()
26 Вызывает ASSERT_THAT(IsTrue(SlateComponent->HaveTicksElapsed(1)))
```

<a id="sym-814520"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 29 · function

```
TEST_METHOD(HaveTicksElapsed_InUntilCommand_EventuallyReturnsTrue)
```

AST · строки 29–34

```
31 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { ASSERT_THAT(IsTrue(SlateComponent->GetTotalElapsedTicks() >= 3)); })
```

<a id="sym-814521"></a>

## TEST_METHOD::__anoneb2f52740102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 32 · function

```
TEST_METHOD::__anoneb2f52740102()
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-814522"></a>

## TEST_METHOD::__anoneb2f52740202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 33 · function

```
TEST_METHOD::__anoneb2f52740202()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this]
33 Вызывает ASSERT_THAT(IsTrue(SlateComponent->GetTotalElapsedTicks() >= 3))
```

<a id="sym-814523"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 36 · function

```
TEST_METHOD(ElapsedTicks_WhenReused_AwaitsAllTheTicks)
```

AST · строки 36–42

```
38 Вызывает TestCommandBuilder .StartWhen([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Until([this]() { return SlateComponent->HaveTicksElapsed(3); }) .Then([this]() { ASSERT_THAT(IsTrue(SlateComponent->GetTotalElapsedTicks() >= 6)); })
```

<a id="sym-814524"></a>

## TEST_METHOD::__anoneb2f52740302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 39 · function

```
TEST_METHOD::__anoneb2f52740302()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [this]
39 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-814525"></a>

## TEST_METHOD::__anoneb2f52740402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 40 · function

```
TEST_METHOD::__anoneb2f52740402()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Возвращает SlateComponent->HaveTicksElapsed(3)
```

<a id="sym-814526"></a>

## TEST_METHOD::__anoneb2f52740502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/CQTestSlateComponentTests.cpp, строка 41 · function

```
TEST_METHOD::__anoneb2f52740502()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [this]
41 Вызывает ASSERT_THAT(IsTrue(SlateComponent->GetTotalElapsedTicks() >= 6))
```

<a id="sym-814527"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 15 · function

```
BEFORE_EACH()
```

AST · строки 15–24

```
16 Записывает в Spawner значение FMapTestSpawner::CreateFromTempLevel(TestCommandBuilder)
17 Вызывает ASSERT_THAT(IsNotNull(Spawner))
19 Вызывает Spawner->AddWaitUntilLoadedCommand(TestRunner)
20 Вызывает TestCommandBuilder.Do([this]() { // Because we're creating a level for this test, we will also want to populate the level with a Pawn object that can be then tested against Spawner->SpawnActor<APawn>(); })
```

<a id="sym-814528"></a>

## BEFORE_EACH::__anon98a3819b0102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 20 · function

```
BEFORE_EACH::__anon98a3819b0102()
```

Лямбда AST · строки 20–23

```
20 Захват лямбды — [this]
22 Вызывает Spawner->SpawnActor<APawn>()
```

<a id="sym-814529"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 26 · function

```
TEST_METHOD(MapSpawner_FindsPlayerSpawn)
```

AST · строки 26–32

```
28 Вызывает TestCommandBuilder.Do([this]() { APawn* Player = Spawner->FindFirstPlayerPawn(); ASSERT_THAT(IsNotNull(Player)); })
```

<a id="sym-814530"></a>

## TEST_METHOD::__anon98a3819b0202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 28 · function

```
TEST_METHOD::__anon98a3819b0202()
```

Лямбда AST · строки 28–31

```
28 Захват лямбды — [this]
29 Объявляет — APawn* Player = Spawner->FindFirstPlayerPawn();
30 Вызывает ASSERT_THAT(IsNotNull(Player))
```

<a id="sym-814531"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 34 · function

```
TEST_METHOD(MapSpawner_PIEEndsEarly)
```

AST · строки 34–40

```
36 Вызывает TestCommandBuilder.Do([this]() { GEditor->RequestEndPlayMap(); }) .Until([this]() { return !GEditor->IsPlaySessionInProgress(); }) .Until([this]() { return !IsValid(GEditor->PlayWorld); }) .Then([this]() { ASSERT_THAT(IsNull(GEditor->PlayWorld)); })
```

<a id="sym-814532"></a>

## TEST_METHOD::__anon98a3819b0302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 36 · function

```
TEST_METHOD::__anon98a3819b0302()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Вызывает GEditor->RequestEndPlayMap()
```

<a id="sym-814533"></a>

## TEST_METHOD::__anon98a3819b0402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 37 · function

```
TEST_METHOD::__anon98a3819b0402()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Возвращает !GEditor->IsPlaySessionInProgress()
```

<a id="sym-814534"></a>

## TEST_METHOD::__anon98a3819b0502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 38 · function

```
TEST_METHOD::__anon98a3819b0502()
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [this]
38 Возвращает !IsValid(GEditor->PlayWorld)
```

<a id="sym-814535"></a>

## TEST_METHOD::__anon98a3819b0602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/MapSpawnHelperTests.cpp, строка 39 · function

```
TEST_METHOD::__anon98a3819b0602()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [this]
39 Вызывает ASSERT_THAT(IsNull(GEditor->PlayWorld))
```

<a id="sym-814536"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 31 · function

```
BEFORE_ALL()
```

AST · строки 31–35

```
33 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
34 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("0"))
```

<a id="sym-814537"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 37 · function

```
BEFORE_EACH()
```

AST · строки 37–44

```
39 Вызывает FNetworkComponentBuilder<DerivedState>() .WithClients(3) .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(AGameModeBase::StaticClass()) .Build(Network)
```

<a id="sym-814538"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 46 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814539"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 51 · function

```
TEST_METHOD(Network_WithMultipleSteps_TriggersStepsInOrder)
```

AST · строки 51–58

```
53 Вызывает Network .ThenServer([this](DerivedState&) { ASSERT_THAT(AreEqual(0, SharedNumber++)); }) .ThenClient(0, [this](DerivedState&) { ASSERT_THAT(AreEqual(1, SharedNumber++)); }) .ThenServer([this](DerivedState&) { ASSERT_THAT(AreEqual(2, SharedNumber++)); }) .Then([this]() { ASSERT_THAT(AreEqual(3, SharedNumber++)); })
```

<a id="sym-814540"></a>

## TEST_METHOD::__anone620cfaf0102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 54 · function

```
TEST_METHOD::__anone620cfaf0102(DerivedState&)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Вызывает ASSERT_THAT(AreEqual(0, SharedNumber++))
```

<a id="sym-814541"></a>

## TEST_METHOD::__anone620cfaf0202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 55 · function

```
TEST_METHOD::__anone620cfaf0202(DerivedState&)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [this]
55 Вызывает ASSERT_THAT(AreEqual(1, SharedNumber++))
```

<a id="sym-814542"></a>

## TEST_METHOD::__anone620cfaf0302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 56 · function

```
TEST_METHOD::__anone620cfaf0302(DerivedState&)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Вызывает ASSERT_THAT(AreEqual(2, SharedNumber++))
```

<a id="sym-814543"></a>

## TEST_METHOD::__anone620cfaf0402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 57 · function

```
TEST_METHOD::__anone620cfaf0402()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [this]
57 Вызывает ASSERT_THAT(AreEqual(3, SharedNumber++))
```

<a id="sym-814544"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 60 · function

```
TEST_METHOD(Network_WithServerCommands_RetainsStateBetweenCalls)
```

AST · строки 60–65

```
62 Вызывает Network .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(0, State.IndependentNumber++)); }) .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(1, State.IndependentNumber++)); })
```

<a id="sym-814545"></a>

## TEST_METHOD::__anone620cfaf0502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 63 · function

```
TEST_METHOD::__anone620cfaf0502(DerivedState& State)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [this]
63 Вызывает ASSERT_THAT(AreEqual(0, State.IndependentNumber++))
```

<a id="sym-814546"></a>

## TEST_METHOD::__anone620cfaf0602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 64 · function

```
TEST_METHOD::__anone620cfaf0602(DerivedState& State)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [this]
64 Вызывает ASSERT_THAT(AreEqual(1, State.IndependentNumber++))
```

<a id="sym-814547"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 67 · function

```
TEST_METHOD(Network_WithClientCommands_RetainsStateBetweenCalls)
```

AST · строки 67–72

```
69 Вызывает Network .ThenClient(0, [this](DerivedState& State) { ASSERT_THAT(AreEqual(0, State.IndependentNumber++)); }) .ThenClient(0, [this](DerivedState& State) { ASSERT_THAT(AreEqual(1, State.IndependentNumber++)); })
```

<a id="sym-814548"></a>

## TEST_METHOD::__anone620cfaf0702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 70 · function

```
TEST_METHOD::__anone620cfaf0702(DerivedState& State)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [this]
70 Вызывает ASSERT_THAT(AreEqual(0, State.IndependentNumber++))
```

<a id="sym-814549"></a>

## TEST_METHOD::__anone620cfaf0802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 71 · function

```
TEST_METHOD::__anone620cfaf0802(DerivedState& State)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Вызывает ASSERT_THAT(AreEqual(1, State.IndependentNumber++))
```

<a id="sym-814550"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 74 · function

```
TEST_METHOD(Network_WithClientAndServerCommands_DoNotShareState)
```

AST · строки 74–79

```
76 Вызывает Network .ThenServer([this](DerivedState& State) { State.IndependentNumber++; }) .ThenClient(0, [this](DerivedState& State) { ASSERT_THAT(AreEqual(0, State.IndependentNumber)); })
```

<a id="sym-814551"></a>

## TEST_METHOD::__anone620cfaf0902

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 77 · function

```
TEST_METHOD::__anone620cfaf0902(DerivedState& State)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Операция — State.IndependentNumber++
```

<a id="sym-814552"></a>

## TEST_METHOD::__anone620cfaf0a02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 78 · function

```
TEST_METHOD::__anone620cfaf0a02(DerivedState& State)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Вызывает ASSERT_THAT(AreEqual(0, State.IndependentNumber))
```

<a id="sym-814553"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 81 · function

```
TEST_METHOD(Network_WithMultipleClients_DoNotShareState)
```

AST · строки 81–86

```
83 Вызывает Network .ThenClients([this](DerivedState& State) { State.IndependentNumber = State.ClientIndex; }) .ThenClients([this](DerivedState& State) { ASSERT_THAT(AreEqual(State.ClientIndex, State.IndependentNumber)); })
```

<a id="sym-814554"></a>

## TEST_METHOD::__anone620cfaf0b02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 84 · function

```
TEST_METHOD::__anone620cfaf0b02(DerivedState& State)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Записывает в State.IndependentNumber значение State.ClientIndex
```

<a id="sym-814555"></a>

## TEST_METHOD::__anone620cfaf0c02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 85 · function

```
TEST_METHOD::__anone620cfaf0c02(DerivedState& State)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Вызывает ASSERT_THAT(AreEqual(State.ClientIndex, State.IndependentNumber))
```

<a id="sym-814556"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 88 · function

```
TEST_METHOD(Network_WithTickingServerCommand_TicksUntilDone)
```

AST · строки 88–93

```
90 Вызывает Network .UntilServer([this](DerivedState& State) { return ++State.IndependentNumber > 4; }) .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(State.IndependentNumber, 5)); })
```

<a id="sym-814557"></a>

## TEST_METHOD::__anone620cfaf0d02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 91 · function

```
TEST_METHOD::__anone620cfaf0d02(DerivedState& State)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Возвращает ++State.IndependentNumber > 4
```

<a id="sym-814558"></a>

## TEST_METHOD::__anone620cfaf0e02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 92 · function

```
TEST_METHOD::__anone620cfaf0e02(DerivedState& State)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Вызывает ASSERT_THAT(AreEqual(State.IndependentNumber, 5))
```

<a id="sym-814559"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 95 · function

```
TEST_METHOD(Network_WithTickingClientCommands_TicksEachCommand)
```

AST · строки 95–100

```
97 Вызывает Network .UntilClients([this](DerivedState& State) { SharedNumber++; return ++State.IndependentNumber > 4; }) .Then([this]() { ASSERT_THAT(AreEqual(15, SharedNumber)); })
```

<a id="sym-814560"></a>

## TEST_METHOD::__anone620cfaf0f02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 98 · function

```
TEST_METHOD::__anone620cfaf0f02(DerivedState& State)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Операция — SharedNumber++
98 Возвращает ++State.IndependentNumber > 4
```

<a id="sym-814561"></a>

## TEST_METHOD::__anone620cfaf1002

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 99 · function

```
TEST_METHOD::__anone620cfaf1002()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Вызывает ASSERT_THAT(AreEqual(15, SharedNumber))
```

<a id="sym-814562"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 102 · function

```
TEST_METHOD(Network_WithClients_ClientConnectionsAreFilledIn)
```

AST · строки 102–113

```
104 Вызывает Network .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(State.ClientCount, 3)); ASSERT_THAT(AreEqual(State.ClientConnections.Num(), 3)); for (int32 ClientIndex = 0; ClientIndex < State.ClientConnections.Num(); ++ ClientIndex) { ASSERT_THAT(IsNotNull(State.ClientConnections[ClientIndex])); } })
```

<a id="sym-814563"></a>

## TEST_METHOD::__anone620cfaf1102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 105 · function

```
TEST_METHOD::__anone620cfaf1102(DerivedState& State)
```

Лямбда AST · строки 105–112

```
105 Захват лямбды — [this]
106 Вызывает ASSERT_THAT(AreEqual(State.ClientCount, 3))
107 Вызывает ASSERT_THAT(AreEqual(State.ClientConnections.Num(), 3))
108 Цикл — for (int32 ClientIndex = 0; ClientIndex < State.ClientConnections.Num(); ++ ClientIndex)
110   Вызывает ASSERT_THAT(IsNotNull(State.ClientConnections[ClientIndex]))
```

<a id="sym-814564"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 127 · function

```
BEFORE_ALL()
```

AST · строки 127–131

```
129 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
130 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("0"))
```

<a id="sym-814565"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 133 · function

```
BEFORE_EACH()
```

AST · строки 133–139

```
135 Вызывает FNetworkComponentBuilder<DerivedState>() .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(AGameModeBase::StaticClass()) .Build(Network)
```

<a id="sym-814566"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 141 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814567"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 146 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithReplicatedActor_ProvidesActorToClients)
```

AST · строки 146–155

```
148 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor>() .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor)); }) .ThenClients([this](DerivedState& ClientState) { ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor)); })
```

<a id="sym-814568"></a>

## TEST_METHOD::__anone620cfaf1202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 149 · function

```
TEST_METHOD::__anone620cfaf1202(DerivedState& ServerState)
```

Лямбда AST · строки 149–151

```
149 Захват лямбды — [this]
150 Вызывает ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor))
```

<a id="sym-814569"></a>

## TEST_METHOD::__anone620cfaf1302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 152 · function

```
TEST_METHOD::__anone620cfaf1302(DerivedState& ClientState)
```

Лямбда AST · строки 152–154

```
152 Захват лямбды — [this]
153 Вызывает ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor))
```

<a id="sym-814570"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 157 · function

```
TEST_METHOD(SpawnAndReplicateActor_ThenUpdateProperty_UpdatesPropertyOnClients)
```

AST · строки 157–166

```
159 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor>() .ThenServer(TEXT("Server Set Value"), [this](DerivedState& ServerState) { ServerState.ReplicatedActor->ReplicatedInt = ExpectedReplicatedValue; }) .UntilClients(TEXT("Clients Check Value"), [this](DerivedState& ClientState) { return ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue; })
```

<a id="sym-814571"></a>

## TEST_METHOD::__anone620cfaf1402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 160 · function

```
TEST_METHOD::__anone620cfaf1402(DerivedState& ServerState)
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — [this]
161 Записывает в ServerState.ReplicatedActor->ReplicatedInt значение ExpectedReplicatedValue
```

<a id="sym-814572"></a>

## TEST_METHOD::__anone620cfaf1502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 163 · function

```
TEST_METHOD::__anone620cfaf1502(DerivedState& ClientState)
```

Лямбда AST · строки 163–165

```
163 Захват лямбды — [this]
164 Возвращает ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue
```

<a id="sym-814573"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 168 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithSpawnParameters_PassesParametersToSpawnedObject)
```

AST · строки 168–176

```
170 Объявляет — FActorSpawnParameters SpawnParameters;
171 Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
172 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor>(SpawnParameters) .UntilClients([SpawnParameters](DerivedState& ClientState) { return SpawnParameters.SpawnCollisionHandlingOverride == ClientState.ReplicatedActor->SpawnCollisionHandlingMethod; })
```

<a id="sym-814574"></a>

## TEST_METHOD::__anone620cfaf1602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 173 · function

```
TEST_METHOD::__anone620cfaf1602(DerivedState& ClientState)
```

Лямбда AST · строки 173–175

```
173 Захват лямбды — [SpawnParameters]
174 Возвращает SpawnParameters.SpawnCollisionHandlingOverride == ClientState.ReplicatedActor->SpawnCollisionHandlingMethod
```

<a id="sym-814575"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 178 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithBeforeReplicates_InvokesBeforeReplicate)
```

AST · строки 178–187

```
179 Объявляет — auto BeforeReplicate = [this](ATestReplicatedActor& Actor) { Actor.ReplicatedInt = ExpectedReplicatedValue; };
183 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor>(BeforeReplicate) .UntilClients([this](DerivedState& ClientState) { return ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue; })
```

<a id="sym-814576"></a>

## TEST_METHOD::__anone620cfaf1702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 179 · function

```
TEST_METHOD::__anone620cfaf1702(ATestReplicatedActor& Actor)
```

Лямбда AST · строки 179–181

```
179 Захват лямбды — [this]
180 Записывает в Actor.ReplicatedInt значение ExpectedReplicatedValue
```

<a id="sym-814577"></a>

## TEST_METHOD::__anone620cfaf1802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 184 · function

```
TEST_METHOD::__anone620cfaf1802(DerivedState& ClientState)
```

Лямбда AST · строки 184–186

```
184 Захват лямбды — [this]
185 Возвращает ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue
```

<a id="sym-814578"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 189 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithSpawnParametersAndBeforeReplicate_UsesBoth)
```

AST · строки 189–202

```
191 Объявляет — auto BeforeReplicate = [this](ATestReplicatedActor& Actor) { Actor.ReplicatedInt = ExpectedReplicatedValue; };
195 Объявляет — FActorSpawnParameters SpawnParameters;
196 Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
197 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor>(SpawnParameters, BeforeReplicate) .UntilClients([this, SpawnParameters](DerivedState& ClientState) { ATestReplicatedActor& actor = *ClientState.ReplicatedActor; return SpawnParameters.SpawnCollisionHandlingOverride == actor.SpawnCollisionHandlingMethod && actor.ReplicatedInt == ExpectedReplicatedValue; })
```

<a id="sym-814579"></a>

## TEST_METHOD::__anone620cfaf1902

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 191 · function

```
TEST_METHOD::__anone620cfaf1902(ATestReplicatedActor& Actor)
```

Лямбда AST · строки 191–193

```
191 Захват лямбды — [this]
192 Записывает в Actor.ReplicatedInt значение ExpectedReplicatedValue
```

<a id="sym-814580"></a>

## TEST_METHOD::__anone620cfaf1a02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 198 · function

```
TEST_METHOD::__anone620cfaf1a02(DerivedState& ClientState)
```

Лямбда AST · строки 198–201

```
198 Захват лямбды — [this, SpawnParameters]
199 Объявляет — ATestReplicatedActor& actor = *ClientState.ReplicatedActor;
200 Возвращает SpawnParameters.SpawnCollisionHandlingOverride == actor.SpawnCollisionHandlingMethod && actor.ReplicatedInt == ExpectedReplicatedValue
```

<a id="sym-814581"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 219 · function

```
BEFORE_ALL()
```

AST · строки 219–223

```
221 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
222 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("0"))
```

<a id="sym-814582"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 225 · function

```
BEFORE_EACH()
```

AST · строки 225–230

```
227 Вызывает FNetworkComponentBuilder<DerivedState>() .WithClients(1) .Build(Network)
```

<a id="sym-814583"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 232 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814584"></a>

## MakeSetInt

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 237 · function

```
auto MakeSetInt(int32 Value)
```

AST · строки 237–242

```
239 Возвращает [Value](ATestReplicatedActor& Actor) { Actor.ReplicatedInt = Value; }
```

<a id="sym-814585"></a>

## MakeSetInt::__anone620cfaf1b02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 239 · function

```
MakeSetInt::__anone620cfaf1b02(ATestReplicatedActor& Actor)
```

Лямбда AST · строки 239–241

```
239 Захват лямбды — [Value]
240 Записывает в Actor.ReplicatedInt значение Value
```

<a id="sym-814586"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 244 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithMultipleActors_ReplicatesBoth)
```

AST · строки 244–256

```
246 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor1>(MakeSetInt(Actor1ExpectedReplicatedValue)) .SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor2>(MakeSetInt(Actor2ExpectedReplicatedValue)) .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt)); }) .ThenClients([this](DerivedState& ClientState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt)); })
```

<a id="sym-814587"></a>

## TEST_METHOD::__anone620cfaf1c02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 248 · function

```
TEST_METHOD::__anone620cfaf1c02(DerivedState& ServerState)
```

Лямбда AST · строки 248–251

```
248 Захват лямбды — [this]
249 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt))
250 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814588"></a>

## TEST_METHOD::__anone620cfaf1d02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 252 · function

```
TEST_METHOD::__anone620cfaf1d02(DerivedState& ClientState)
```

Лямбда AST · строки 252–255

```
252 Захват лямбды — [this]
253 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt))
254 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814589"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 258 · function

```
TEST_METHOD(SpawnAndReplicate_WithLateJoin_ReplicatesBoth)
```

AST · строки 258–271

```
260 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor1>(MakeSetInt(42)) .SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor2>(MakeSetInt(24)) .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt)); }) .ThenClientJoins() .ThenClients([this](DerivedState& ClientState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt)); })
```

<a id="sym-814590"></a>

## TEST_METHOD::__anone620cfaf1e02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 262 · function

```
TEST_METHOD::__anone620cfaf1e02(DerivedState& ServerState)
```

Лямбда AST · строки 262–265

```
262 Захват лямбды — [this]
263 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt))
264 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814591"></a>

## TEST_METHOD::__anone620cfaf1f02

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 267 · function

```
TEST_METHOD::__anone620cfaf1f02(DerivedState& ClientState)
```

Лямбда AST · строки 267–270

```
267 Захват лямбды — [this]
268 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt))
269 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814592"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 284 · function

```
BEFORE_ALL()
```

AST · строки 284–288

```
286 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
287 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("0"))
```

<a id="sym-814593"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 290 · function

```
BEFORE_EACH()
```

AST · строки 290–297

```
292 Вызывает FNetworkComponentBuilder<DerivedState>() .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(AGameModeBase::StaticClass()) .WithClients(1) .Build(Network)
```

<a id="sym-814594"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 299 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814595"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 304 · function

```
TEST_METHOD(ThenClientJoins_AfterStart_AddsClient)
```

AST · строки 304–327

```
306 Вызывает Network.ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(ServerState.ClientCount, 1)); }) .ThenClientJoins() .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(ServerState.ClientCount, 2)); ASSERT_THAT(AreEqual(ServerState.ClientConnections.Num(), 2)); for (int32 ClientIndex = 0; ClientIndex < ServerState.ClientConnections.Num(); ++ClientIndex) { ASSERT_THAT(IsNotNull(ServerState.ClientConnections[ClientIndex])); } }) .ThenClientJoins() .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(ServerState.ClientCount, 3)); ASSERT_THAT(AreEqual(ServerState.ClientConnections.Num(), 3)); for (int32 ClientIndex = 0; ClientIndex < ServerState.ClientConnections.Num(); ++ClientIndex) { ASSERT_THAT(IsNotNull(ServerState.ClientConnections[ClientIndex])); } })
```

<a id="sym-814596"></a>

## TEST_METHOD::__anone620cfaf2002

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 306 · function

```
TEST_METHOD::__anone620cfaf2002(DerivedState& ServerState)
```

Лямбда AST · строки 306–308

```
306 Захват лямбды — [this]
307 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientCount, 1))
```

<a id="sym-814597"></a>

## TEST_METHOD::__anone620cfaf2102

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 310 · function

```
TEST_METHOD::__anone620cfaf2102(DerivedState& ServerState)
```

Лямбда AST · строки 310–317

```
310 Захват лямбды — [this]
311 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientCount, 2))
312 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientConnections.Num(), 2))
313 Цикл — for (int32 ClientIndex = 0; ClientIndex < ServerState.ClientConnections.Num(); ++ClientIndex)
315   Вызывает ASSERT_THAT(IsNotNull(ServerState.ClientConnections[ClientIndex]))
```

<a id="sym-814598"></a>

## TEST_METHOD::__anone620cfaf2202

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 319 · function

```
TEST_METHOD::__anone620cfaf2202(DerivedState& ServerState)
```

Лямбда AST · строки 319–326

```
319 Захват лямбды — [this]
320 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientCount, 3))
321 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientConnections.Num(), 3))
322 Цикл — for (int32 ClientIndex = 0; ClientIndex < ServerState.ClientConnections.Num(); ++ClientIndex)
324   Вызывает ASSERT_THAT(IsNotNull(ServerState.ClientConnections[ClientIndex]))
```

<a id="sym-814599"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 329 · function

```
TEST_METHOD(ThenClientJoins_AfterStart_ReplicatesState)
```

AST · строки 329–342

```
331 Вызывает Network.SpawnAndReplicate<ATestReplicatedActor, &DerivedState::ReplicatedActor>() .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor)); }) .ThenClient(0, [this](DerivedState& ClientState) { ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor)); }) .ThenClientJoins() .ThenClient(1, [this](DerivedState& ClientState) { ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor)); })
```

<a id="sym-814600"></a>

## TEST_METHOD::__anone620cfaf2302

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 332 · function

```
TEST_METHOD::__anone620cfaf2302(DerivedState& ServerState)
```

Лямбда AST · строки 332–334

```
332 Захват лямбды — [this]
333 Вызывает ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor))
```

<a id="sym-814601"></a>

## TEST_METHOD::__anone620cfaf2402

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 335 · function

```
TEST_METHOD::__anone620cfaf2402(DerivedState& ClientState)
```

Лямбда AST · строки 335–337

```
335 Захват лямбды — [this]
336 Вызывает ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor))
```

<a id="sym-814602"></a>

## TEST_METHOD::__anone620cfaf2502

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 339 · function

```
TEST_METHOD::__anone620cfaf2502(DerivedState& ClientState)
```

Лямбда AST · строки 339–341

```
339 Захват лямбды — [this]
340 Вызывает ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor))
```

<a id="sym-814603"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 352 · function

```
BEFORE_ALL()
```

AST · строки 352–356

```
354 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
355 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("0"))
```

<a id="sym-814604"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 358 · function

```
BEFORE_EACH()
```

AST · строки 358–364

```
360 Вызывает FNetworkComponentBuilder() .WithGameInstanceClass(FSoftClassPath(UCQGameInstanceClass::StaticClass())) .WithGameMode(AGameModeBase::StaticClass()) .Build(Network)
```

<a id="sym-814605"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 366 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–369

```
368 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814606"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 371 · function

```
TEST_METHOD(NetworkComponent_WithGameInstanceClass_BuildsNetworkWithProvidedGameInstance)
```

AST · строки 371–378

```
373 Вызывает Network.ThenServer([this](FBasePIENetworkComponentState& ServerState) { UCQGameInstanceClass* GameInstance = Cast<UCQGameInstanceClass>(ServerState.World->GetGameInstance()); ASSERT_THAT(IsNotNull(GameInstance)); ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameInstance->TestValue)); })
```

<a id="sym-814607"></a>

## TEST_METHOD::__anone620cfaf2602

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 373 · function

```
TEST_METHOD::__anone620cfaf2602(FBasePIENetworkComponentState& ServerState)
```

Лямбда AST · строки 373–377

```
373 Захват лямбды — [this]
374 Объявляет — UCQGameInstanceClass* GameInstance = Cast<UCQGameInstanceClass>(ServerState.World->GetGameInstance());
375 Вызывает ASSERT_THAT(IsNotNull(GameInstance))
376 Вызывает ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameInstance->TestValue))
```

<a id="sym-814608"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 388 · function

```
BEFORE_ALL()
```

AST · строки 388–392

```
390 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
391 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("0"))
```

<a id="sym-814609"></a>

## BEFORE_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 394 · function

```
BEFORE_EACH()
```

AST · строки 394–400

```
396 Вызывает FNetworkComponentBuilder() .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(ACQTestGameMode::StaticClass()) .Build(Network)
```

<a id="sym-814610"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 402 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–405

```
404 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814611"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 407 · function

```
TEST_METHOD(NetworkComponent_WithGameMode_BuildsNetworkWithProvidedGameMode)
```

AST · строки 407–414

```
409 Вызывает Network.ThenServer([this](FBasePIENetworkComponentState& ServerState) { ACQTestGameMode* GameMode = Cast<ACQTestGameMode>(ServerState.World->GetAuthGameMode()); ASSERT_THAT(IsNotNull(GameMode)); ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameMode->TestValue)); })
```

<a id="sym-814612"></a>

## TEST_METHOD::__anone620cfaf2702

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 409 · function

```
TEST_METHOD::__anone620cfaf2702(FBasePIENetworkComponentState& ServerState)
```

Лямбда AST · строки 409–413

```
409 Захват лямбды — [this]
410 Объявляет — ACQTestGameMode* GameMode = Cast<ACQTestGameMode>(ServerState.World->GetAuthGameMode());
411 Вызывает ASSERT_THAT(IsNotNull(GameMode))
412 Вызывает ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameMode->TestValue))
```

<a id="sym-814613"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 422 · function

```
BEFORE_ALL()
```

AST · строки 422–426

```
424 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
425 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("0"))
```

<a id="sym-814614"></a>

## AFTER_EACH

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 428 · function

```
AFTER_EACH()
```

AST · строки 428–431

```
430 Вызывает ClearExpectedError(*TestRunner, TEXT("Failed to initialize Network Component"))
```

<a id="sym-814615"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 433 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–436

```
435 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814616"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 438 · function

```
TEST_METHOD(NetworkComponent_WithoutUsingBuilder_AddsErrorAndDoesNotCrash)
```

AST · строки 438–441

```
440 Вызывает Network.ThenServer([this](FBasePIENetworkComponentState&) { Assert.Fail("Unexpected Error"); })
```

<a id="sym-814617"></a>

## TEST_METHOD::__anone620cfaf2802

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/PIENetworkComponentTests.cpp, строка 440 · function

```
TEST_METHOD::__anone620cfaf2802(FBasePIENetworkComponentState&)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Вызывает Assert.Fail("Unexpected Error")
```

<a id="sym-814618"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/SpawnHelperTests.cpp, строка 10 · function

```
TEST_METHOD(SpawnActor_WithNameParameter_ReturnsActorWithGivenName)
```

AST · строки 10–19

```
12 Объявляет — const FName ExpectedActorName = TEXT("AnyActorName");
13 Объявляет — FActorSpawnParameters SpawnParameters;
14 Записывает в SpawnParameters.Name значение ExpectedActorName
16 Объявляет — AActor& Actor = Spawner.SpawnActor<AActor>(SpawnParameters);
18 Вызывает ASSERT_THAT(AreEqual( Actor.GetFName(), ExpectedActorName ))
```

<a id="sym-814619"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/SpawnHelperTests.cpp, строка 21 · function

```
TEST_METHOD(AddComponentTo_SpawnedActor_SetsActorAsComponentOwner)
```

AST · строки 21–29

```
23 Объявляет — AActor& Owner = Spawner.SpawnActor<AActor>();
24 Объявляет — auto* TestComponent = NewObject<USceneComponent>(&Owner);
25 Вызывает TestComponent->RegisterComponent()
27 Вызывает ASSERT_THAT(IsNotNull(TestComponent))
28 Вызывает ASSERT_THAT(AreEqual(TestComponent->GetOwner(), &Owner ))
```

<a id="sym-814620"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/SpawnHelperTests.cpp, строка 31 · function

```
TEST_METHOD(SpawnObject_WithAnObject_TearsDownCleanly)
```

AST · строки 31–34

```
33 Объявляет — auto& SomeComponent = Spawner.SpawnObject<USceneComponent>();
```

<a id="sym-814621"></a>

## ATestReplicatedActor::ATestReplicatedActor

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/TestReplicatedActor.cpp, строка 11 · function

```
ATestReplicatedActor::ATestReplicatedActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer) , ReplicatedInt(0)
15 Записывает в bReplicates значение true
16 Записывает в bAlwaysRelevant значение true
```

<a id="sym-814622"></a>

## ATestReplicatedActor::GetLifetimeReplicatedProps

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/TestReplicatedActor.cpp, строка 21 · function

```
void ATestReplicatedActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 21–25

```
23 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
24 Вызывает DOREPLIFETIME(ATestReplicatedActor, ReplicatedInt)
```

<a id="sym-814623"></a>

## ATestReplicatedActor::ATestReplicatedActor

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/TestReplicatedActor.h, строка 17 · prototype

```
ATestReplicatedActor::ATestReplicatedActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0815.md#sym-814621)

<a id="sym-814624"></a>

## ATestReplicatedActor::GetLifetimeReplicatedProps

Plugins/Tests/CQTest/Source/CQTestTests/Private/Components/TestReplicatedActor.h, строка 19 · prototype

```
void ATestReplicatedActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0815.md#sym-814622)

<a id="sym-814625"></a>

## FCustomAsserter::FCustomAsserter

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 9 · function

```
FCustomAsserter::FCustomAsserter(FAutomationTestBase & testRunner)
```

AST · строки 9–12

```
10 Инициализирует — : FNoDiscardAsserter(testRunner)
11 Пустое тело функции.
```

<a id="sym-814626"></a>

## FCustomAsserter::Custom

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 14 · function

```
bool FCustomAsserter::Custom(bool In)
```

AST · строки 14–17

```
16 Возвращает In
```

<a id="sym-814627"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 24 · function

```
TEST_METHOD(CustomTestClass_WithCustomAsserter_HasInstanceOfCustomAsserter)
```

AST · строки 24–28

```
26 Вызывает ASSERT_THAT(Custom(true))
27 Вызывает ASSERT_THAT(IsTrue(true))
```

<a id="sym-814628"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 33 · function

```
TEST_METHOD(CustomTestClass_WithCustomAsserter_UsesCustomAsserter_HasExpectedTags)
```

AST · строки 33–40

```
35 Вызывает ASSERT_THAT(Custom(true))
37 Объявляет — const FString TestTags = TestRunner->GetTestTags();
38 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[CQAssertTest]"))))
39 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[AssertExtraTag]"))))
```

<a id="sym-814629"></a>

## TCustomBaseClass::BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 58 · function

```
TCustomBaseClass::BEFORE_ALL()
```

Выполняет присваивание BaseValue из 42. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в BaseValue значение 42
```

<a id="sym-814630"></a>

## TCustomBaseClass::AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 63 · function

```
TCustomBaseClass::AFTER_ALL()
```

Выполняет присваивание BaseValue из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в BaseValue значение 0
```

<a id="sym-814631"></a>

## TCustomBaseClass::AssertInBase

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 68 · function

```
void TCustomBaseClass::AssertInBase()
```

AST · строки 68–71

```
70 Вызывает ASSERT_THAT(AreEqual(42, SpecialValue))
```

<a id="sym-814632"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 80 · function

```
BEFORE_ALL()
```

AST · строки 80–84

```
82 Вызывает TCustomBaseClass::BeforeAll(FString())
83 Записывает в DerivedValue значение BaseValue
```

<a id="sym-814633"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 86 · function

```
AFTER_ALL()
```

AST · строки 86–90

```
88 Записывает в DerivedValue значение 0
89 Вызывает TCustomBaseClass::AfterAll(FString())
```

<a id="sym-814634"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 92 · function

```
TEST_METHOD(DerivedTestClass_WithCustomBase_InheritsFromBaseClass)
```

AST · строки 92–95

```
94 Вызывает ASSERT_THAT(AreEqual(42, SpecialValue))
```

<a id="sym-814635"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 97 · function

```
TEST_METHOD(DerivedTestClass_WithBeforeAll_CanUseBaseBeforeAll)
```

AST · строки 97–101

```
99 Вызывает ASSERT_THAT(AreEqual(42, BaseValue))
100 Вызывает ASSERT_THAT(AreEqual(BaseValue, DerivedValue))
```

<a id="sym-814636"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 103 · function

```
TEST_METHOD(DerivedTestClass_WithFunctionThatAssertsInBase_CanAssertInBase)
```

Передаёт управление AssertInBase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает AssertInBase()
```

<a id="sym-814637"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 111 · function

```
TEST_METHOD(DerivedTestClass_WithCustomBase_InheritsFromBaseClass_HasExpectedFlags)
```

AST · строки 111–116

```
113 Вызывает ASSERT_THAT(AreEqual(42, SpecialValue))
115 Вызывает ASSERT_THAT(AreEqual(EAutomationTestFlags_ApplicationContextMask | EAutomationTestFlags::EngineFilter, TestRunner->GetTestFlags()))
```

<a id="sym-814638"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 121 · function

```
TEST_METHOD(DerivedTestClass_WithCustomBase_InheritsFromBaseClass_HasExpectedTags)
```

AST · строки 121–128

```
123 Вызывает ASSERT_THAT(AreEqual(42, SpecialValue))
125 Объявляет — const FString TestTags = TestRunner->GetTestTags();
126 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[CQBaseTest]"))))
127 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[BaseExtraTag]"))))
```

<a id="sym-814639"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 142 · function

```
TEST_METHOD(DerivedTestClass_WithCustomBase_InheritsFromBaseClass_HasExpectedFlags_HasExpectedTags)
```

AST · строки 142–151

```
144 Вызывает ASSERT_THAT(AreEqual(42, SpecialValue))
146 Вызывает ASSERT_THAT(AreEqual(EAutomationTestFlags_ApplicationContextMask | EAutomationTestFlags::EngineFilter, TestRunner->GetTestFlags()))
148 Объявляет — const FString TestTags = TestRunner->GetTestTags();
149 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[CQBaseFlagsTest]"))))
150 Вызывает ASSERT_THAT(IsTrue(TestTags.Contains(TEXT("[BaseFlagsExtraTag]"))))
```

<a id="sym-814640"></a>

## TBaseWithConstructor::TBaseWithConstructor

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 170 · function

```
TBaseWithConstructor::TBaseWithConstructor()
```

AST · строки 170–180

```
172 Если (this->bInitializing)
174   Записывает в bInitializedCall значение true
176 Иначе
178   Записывает в bNonInitializedCall значение true
```

<a id="sym-814641"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ExtensionTests.cpp, строка 187 · function

```
TEST_METHOD(CustomClassWithCtor_CallsCtorWhenInitializing_AndBeforeEachTest)
```

AST · строки 187–191

```
189 Вызывает ASSERT_THAT(IsTrue(bInitializedCall))
190 Вызывает ASSERT_THAT(IsTrue(bNonInitializedCall))
```

<a id="sym-814642"></a>

## BEFORE_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 31 · function

```
BEFORE_ALL()
```

AST · строки 31–42

```
34 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
35 Объявляет — UObject* TestObject = AssetTools.CreateAsset(AssetNameStr, PackagePathStr, UBlueprint::StaticClass(), nullptr);
37 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
38 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
39 Вызывает AssetRegistry.AssetCreated(TestObject)
41 Записывает в TestAssetData значение FAssetData(TestObject)
```

<a id="sym-814643"></a>

## AFTER_ALL

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 44 · function

```
AFTER_ALL()
```

AST · строки 44–54

```
46 Объявляет — UObject* TestObject = TestAssetData.GetAsset();
47 Вызывает FAutomationEditorCommonUtils::NullReferencesToObject(TestObject)
48 Объявляет — bool bDeleted = ObjectTools::DeleteSingleObject(TestObject, false);
49 Вызывает checkf(bDeleted, TEXT("Could not delete test asset"))
53 Вызывает FEditorDelegates::OnAssetsDeleted.Broadcast({ TestObject->GetClass() })
```

<a id="sym-814644"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 56 · function

```
TEST_METHOD(FindAssetPackageByName_WithPackageName_ReturnsPackagePath)
```

AST · строки 56–65

```
58 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithPackageName(PackageNameStr) .Build();
62 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(Filter, AssetNameStr);
63 Вызывает ASSERT_THAT(IsTrue(PackagePath.IsSet()))
64 Вызывает ASSERT_THAT(AreEqual(PackagePath.GetValue(), TestAssetData.PackagePath))
```

<a id="sym-814645"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 67 · function

```
TEST_METHOD(FindAssetPackageByName_WithPackagePath_ReturnsPackagePath)
```

AST · строки 67–76

```
69 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithPackagePath(PackagePathStr) .Build();
73 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(Filter, AssetNameStr);
74 Вызывает ASSERT_THAT(IsTrue(PackagePath.IsSet()))
75 Вызывает ASSERT_THAT(AreEqual(PackagePath.GetValue(), PackagePathStr))
```

<a id="sym-814646"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 78 · function

```
TEST_METHOD(FindAssetPackageByName_WithClassPath_ReturnsPackagePath)
```

AST · строки 78–87

```
80 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithClassPath(AssetClassPath) .Build();
84 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(Filter, AssetNameStr);
85 Вызывает ASSERT_THAT(IsTrue(PackagePath.IsSet()))
86 Вызывает ASSERT_THAT(AreEqual(PackagePath.GetValue(), PackagePathStr))
```

<a id="sym-814647"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 89 · function

```
TEST_METHOD(FindAssetPackageByName_WithPartialPath_ReturnsPackagePath)
```

AST · строки 89–99

```
91 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithPackagePath(TEXT("/Engine")) .IncludeRecursivePaths() .Build();
96 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(Filter, AssetNameStr);
97 Вызывает ASSERT_THAT(IsTrue(PackagePath.IsSet()))
98 Вызывает ASSERT_THAT(AreEqual(PackagePath.GetValue(), PackagePathStr))
```

<a id="sym-814648"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 101 · function

```
TEST_METHOD(FindAssetPackageByName_WithMissingSlash_ReturnsPackagePath)
```

AST · строки 101–111

```
103 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithPackagePath(TEXT("Engine")) .IncludeRecursivePaths() .Build();
108 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(Filter, AssetNameStr);
109 Вызывает ASSERT_THAT(IsTrue(PackagePath.IsSet()))
110 Вызывает ASSERT_THAT(AreEqual(PackagePath.GetValue(), PackagePathStr))
```

<a id="sym-814649"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 113 · function

```
TEST_METHOD(FindAssetPackageByName_WithoutFilter_ReturnsPackagePath)
```

AST · строки 113–118

```
115 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(AssetNameStr);
116 Вызывает ASSERT_THAT(IsTrue(PackagePath.IsSet()))
117 Вызывает ASSERT_THAT(AreEqual(PackagePath.GetValue(), PackagePathStr))
```

<a id="sym-814650"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 120 · function

```
TEST_METHOD(FindAssetPackageByName_WrongName_ReturnsNullOpt)
```

AST · строки 120–130

```
122 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithPackageName(PackageNameStr) .Build();
126 Объявляет — const FString& BadAssetName = TEXT("RandomAssetName");
127 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(Filter, BadAssetName);
128 Вызывает ClearExpectedWarning(*TestRunner, FString::Printf(TEXT("Asset name %s not found."), *BadAssetName))
129 Вызывает ASSERT_THAT(IsFalse(PackagePath.IsSet()))
```

<a id="sym-814651"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 132 · function

```
TEST_METHOD(FindAssetPackageByName_WrongPackagePath_ReturnsNullOpt)
```

AST · строки 132–143

```
134 Объявляет — const FName IncorrectPackagePath = TEXT("/Wrong/Path");
136 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithPackagePath(IncorrectPackagePath) .Build();
140 Объявляет — const TOptional<FString> PackagePath = CQTestAssetHelper::FindAssetPackagePathByName(Filter, AssetNameStr);
141 Вызывает ClearExpectedWarning(*TestRunner, FString::Printf(TEXT("Asset name %s not found."), AssetNameStr))
142 Вызывает ASSERT_THAT(IsFalse(PackagePath.IsSet()))
```

<a id="sym-814652"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 145 · function

```
TEST_METHOD(GetBlueprintClass_WithFilter_ReturnsBlueprintClass)
```

AST · строки 145–154

```
147 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithClassPath(AssetClassPath) .Build();
151 Объявляет — UClass* Class = CQTestAssetHelper::GetBlueprintClass(Filter, AssetNameStr);
152 Вызывает ASSERT_THAT(IsNotNull(Class))
153 Вызывает ASSERT_THAT(AreEqual(Class->GetClassPathName(), AssetClassPath))
```

<a id="sym-814653"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 156 · function

```
TEST_METHOD(FindDataBlueprint_WithFilter_ReturnsBlueprintObject)
```

AST · строки 156–166

```
158 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithClassPath(AssetClassPath) .Build();
162 Объявляет — UObject* TestObject = CQTestAssetHelper::FindDataBlueprint(Filter, AssetNameStr);
163 Вызывает ASSERT_THAT(IsTrue(IsValid(TestObject)))
164 Объявляет — UBlueprint* TestBlueprint = Cast<UBlueprint>(TestObject);
165 Вызывает ASSERT_THAT(IsNotNull(TestObject))
```

<a id="sym-814654"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/Helpers/CQTestAssetHelperTests.cpp, строка 168 · function

```
TEST_METHOD(FindAssets_WithFilter_ReturnsAssetArray)
```

AST · строки 168–179

```
170 Объявляет — FARFilter Filter = CQTestAssetHelper::FAssetFilterBuilder() .WithPackageName(PackageNameStr) .Build();
174 Объявляет — TArray<FAssetData> Assets = CQTestAssetHelper::FindAssetsByFilter(Filter);
175 Вызывает ASSERT_THAT(IsTrue(Assets.Num() == 1))
177 Объявляет — UObject* TestObject = Assets[0].GetAsset();
178 Вызывает ASSERT_THAT(IsTrue(IsValid(TestObject)))
```

<a id="sym-814655"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 18 · function

```
TEST_METHOD(Spawn_NonActorWithProperties_SetProperties)
```

AST · строки 18–27

```
20 Объявляет — auto& Result = TObjectBuilder<UAnimSequence>() .SetParam<bool>("bEnableRootMotion", true) .SetParam("RefFrameIndex", 321) .Spawn();
25 Вызывает ASSERT_THAT(IsTrue(Result.bEnableRootMotion))
26 Вызывает ASSERT_THAT(AreEqual(Result.RefFrameIndex, 321))
```

<a id="sym-814656"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 28 · function

```
TEST_METHOD(Spawn_ActorWithBool_SetsBooleanValue)
```

AST · строки 28–34

```
30 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner).SetParam("BoolProperty", true).Spawn();
31 Вызывает ASSERT_THAT(IsTrue(Result.BoolProperty))
32 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner).SetParam<const bool>("BoolProperty", true).Spawn();
33 Вызывает ASSERT_THAT(IsTrue(ConstResult.BoolProperty))
```

<a id="sym-814657"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 35 · function

```
TEST_METHOD(Spawn_ActorWithByte_SetsByteValue)
```

AST · строки 35–42

```
37 Объявляет — uint8 Byte = 250;
38 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner).SetParam("ByteProperty", Byte).Spawn();
39 Вызывает ASSERT_THAT(AreEqual(Result.ByteProperty, Byte))
40 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner).SetParam<const uint8>("ByteProperty", Byte).Spawn();
41 Вызывает ASSERT_THAT(AreEqual(ConstResult.ByteProperty, Byte))
```

<a id="sym-814658"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 44 · function

```
TEST_METHOD(Spawn_ActorWithIntegers_SetsIntegers)
```

AST · строки 44–73

```
46 Объявляет — int8 int8Value = -112;
47 Объявляет — int16 int16Value = 10000;
48 Объявляет — int32 int32Value = -1000000;
49 Объявляет — int64 int64Value = -10000000;
50 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("Int8Property", int8Value) .SetParam("Int16Property", int16Value) .SetParam("Int32Property", int32Value) .SetParam("Int64Property", int64Value) .Spawn();
57 Вызывает ASSERT_THAT(AreEqual(Result.Int8Property, int8Value))
58 Вызывает ASSERT_THAT(AreEqual(Result.Int16Property, int16Value))
59 Вызывает ASSERT_THAT(AreEqual(Result.Int32Property, int32Value))
60 Вызывает ASSERT_THAT(AreEqual(Result.Int64Property, int64Value))
62 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const int8>("Int8Property", int8Value) .SetParam<const int16>("Int16Property", int16Value) .SetParam<const int32>("Int32Property", int32Value) .SetParam<const int64>("Int64Property", int64Value) .Spawn();
69 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int8Property, int8Value))
70 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int16Property, int16Value))
71 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int32Property, int32Value))
72 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int64Property, int64Value))
```

<a id="sym-814659"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 75 · function

```
TEST_METHOD(Spawn_ActorWithUnsignedIntegers_SetsUnsignedIntegers)
```

AST · строки 75–100

```
77 Объявляет — uint16 uint16Value = 10000;
78 Объявляет — uint32 uint32Value = 5000000;
79 Объявляет — uint64 uint64Value = 400000000;
81 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("UInt16Property", uint16Value) .SetParam("UInt32Property", uint32Value) .SetParam("UInt64Property", uint64Value) .Spawn();
87 Вызывает ASSERT_THAT(AreEqual(Result.UInt16Property, uint16Value))
88 Вызывает ASSERT_THAT(AreEqual(Result.UInt32Property, uint32Value))
89 Вызывает ASSERT_THAT(AreEqual(Result.UInt64Property, uint64Value))
91 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const uint16>("UInt16Property", uint16Value) .SetParam<const uint32>("UInt32Property", uint32Value) .SetParam<const uint64>("UInt64Property", uint64Value) .Spawn();
97 Вызывает ASSERT_THAT(AreEqual(ConstResult.UInt16Property, uint16Value))
98 Вызывает ASSERT_THAT(AreEqual(ConstResult.UInt32Property, uint32Value))
99 Вызывает ASSERT_THAT(AreEqual(ConstResult.UInt64Property, uint64Value))
```

<a id="sym-814660"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 102 · function

```
TEST_METHOD(Spawn_ActorWithFloats_SetsFloats)
```

AST · строки 102–122

```
104 Объявляет — float floatValue = 1.23f;
105 Объявляет — double doubleValue = 1.23456789;
107 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("FloatProperty", floatValue) .SetParam("DoubleProperty", doubleValue) .Spawn();
112 Вызывает ASSERT_THAT(IsTrue(Result.FloatProperty == floatValue))
113 Вызывает ASSERT_THAT(IsTrue(Result.DoubleProperty == doubleValue))
115 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const float>("FloatProperty", floatValue) .SetParam<const double>("DoubleProperty", doubleValue) .Spawn();
120 Вызывает ASSERT_THAT(IsTrue(Result.FloatProperty == floatValue))
121 Вызывает ASSERT_THAT(IsTrue(Result.DoubleProperty == doubleValue))
```

<a id="sym-814661"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 124 · function

```
TEST_METHOD(Spawn_ActorWithEnums_SetsEnums)
```

AST · строки 124–175

```
126 Объявляет — ETestInt8 s8Enum = ETestInt8::enumone;
127 Объявляет — ETestInt16 s16Enum = ETestInt16::enumtwo;
128 Объявляет — ETestInt32 s32Enum = ETestInt32::enumthree;
129 Объявляет — ETestInt64 s64Enum = ETestInt64::enumtwo;
131 Объявляет — ETestUint8 u8Enum = ETestUint8::enumthree;
132 Объявляет — ETestUint16 u16Enum = ETestUint16::enumone;
133 Объявляет — ETestUint32 u32Enum = ETestUint32::enumtwo;
134 Объявляет — ETestUint64 u64Enum = ETestUint64::enumone;
136 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("Int8EnumProperty", s8Enum) .SetParam("Int16EnumProperty", s16Enum) .SetParam("Int32EnumProperty", s32Enum) .SetParam("Int64EnumProperty", s64Enum) .SetParam("Uint8EnumProperty", u8Enum) .SetParam("Uint16EnumProperty", u16Enum) .SetParam("Uint32EnumProperty", u32Enum) .SetParam("Uint64EnumProperty", u64Enum) .Spawn();
147 Вызывает ASSERT_THAT(AreEqual(Result.Int8EnumProperty, s8Enum))
148 Вызывает ASSERT_THAT(AreEqual(Result.Int16EnumProperty, s16Enum))
149 Вызывает ASSERT_THAT(AreEqual(Result.Int32EnumProperty, s32Enum))
150 Вызывает ASSERT_THAT(AreEqual(Result.Int64EnumProperty, s64Enum))
151 Вызывает ASSERT_THAT(AreEqual(Result.Uint8EnumProperty, u8Enum))
152 Вызывает ASSERT_THAT(AreEqual(Result.Uint16EnumProperty, u16Enum))
153 Вызывает ASSERT_THAT(AreEqual(Result.Uint32EnumProperty, u32Enum))
154 Вызывает ASSERT_THAT(AreEqual(Result.Uint64EnumProperty, u64Enum))
156 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const ETestInt8>("Int8EnumProperty", s8Enum) .SetParam<const ETestInt16>("Int16EnumProperty", s16Enum) .SetParam<const ETestInt32>("Int32EnumProperty", s32Enum) .SetParam<const ETestInt64>("Int64EnumProperty", s64Enum) .SetParam<const ETestUint8>("Uint8EnumProperty", u8Enum) .SetParam<const ETestUint16>("Uint16EnumProperty", u16Enum) .SetParam<const ETestUint32>("Uint32EnumProperty", u32Enum) .SetParam<const ETestUint64>("Uint64EnumProperty", u64Enum) .Spawn();
167 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int8EnumProperty, s8Enum))
168 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int16EnumProperty, s16Enum))
169 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int32EnumProperty, s32Enum))
170 Вызывает ASSERT_THAT(AreEqual(ConstResult.Int64EnumProperty, s64Enum))
171 Вызывает ASSERT_THAT(AreEqual(ConstResult.Uint8EnumProperty, u8Enum))
172 Вызывает ASSERT_THAT(AreEqual(ConstResult.Uint16EnumProperty, u16Enum))
173 Вызывает ASSERT_THAT(AreEqual(ConstResult.Uint32EnumProperty, u32Enum))
174 Вызывает ASSERT_THAT(AreEqual(ConstResult.Uint64EnumProperty, u64Enum))
```

<a id="sym-814662"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 177 · function

```
TEST_METHOD(Spawn_WithFName_SetsFName)
```

AST · строки 177–193

```
179 Объявляет — FName Name = FName(TEXT("TestName"));
181 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("NameProperty", Name) .Spawn();
185 Вызывает ASSERT_THAT(AreEqual(Result.NameProperty, Name))
187 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const FName>("NameProperty", Name) .Spawn();
191 Вызывает ASSERT_THAT(AreEqual(ConstResult.NameProperty, Name))
```

<a id="sym-814663"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 195 · function

```
TEST_METHOD(Spawn_WithTObjectPtrProperty_SetsProperty)
```

AST · строки 195–211

```
197 Объявляет — auto& BuiltObject = TObjectBuilder<UAnimSequence>().Spawn();
198 Объявляет — auto ptr = TObjectPtr<UAnimSequence>(&BuiltObject);
200 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("TestTObjectPtrProperty", ptr) .Spawn();
204 Вызывает ASSERT_THAT(IsTrue(Result.TestTObjectPtrProperty == ptr))
206 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const TObjectPtr<UAnimSequence>>("TestTObjectPtrProperty", ptr) .Spawn();
210 Вызывает ASSERT_THAT(IsTrue(ConstResult.TestTObjectPtrProperty == ptr))
```

<a id="sym-814664"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 213 · function

```
TEST_METHOD(Spawn_WithVectorProperty_SetsProperty)
```

AST · строки 213–227

```
215 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("VectorProperty", FVector::UpVector) .Spawn();
219 Вызывает ASSERT_THAT(AreEqual(Result.VectorProperty, FVector::UpVector))
222 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const FVector>("VectorProperty", FVector::UpVector) .Spawn();
226 Вызывает ASSERT_THAT(AreEqual(ConstResult.VectorProperty, FVector::UpVector))
```

<a id="sym-814665"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 229 · function

```
TEST_METHOD(Spawn_WithStructProperty_SetsProperty)
```

AST · строки 229–254

```
231 Объявляет — TArray<int32> ArrayInStruct;
232 Вызывает ArrayInStruct.Add(123)
233 Вызывает ArrayInStruct.Add(456)
234 Вызывает ArrayInStruct.Add(789)
236 Объявляет — FTestStructWithProperties UnrealStruct;
237 Записывает в UnrealStruct.StructInt32Property значение 321
238 Записывает в UnrealStruct.StructArrayProperty значение ArrayInStruct
240 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("StructProperty", UnrealStruct) .Spawn();
244 Вызывает ASSERT_THAT(AreEqual(Result.StructProperty.StructInt32Property, 321))
245 Вызывает ASSERT_THAT(AreEqual(Result.StructProperty.StructArrayProperty, ArrayInStruct))
248 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const FTestStructWithProperties>("StructProperty", UnrealStruct) .Spawn();
252 Вызывает ASSERT_THAT(AreEqual(ConstResult.StructProperty.StructInt32Property, 321))
253 Вызывает ASSERT_THAT(AreEqual(ConstResult.StructProperty.StructArrayProperty, ArrayInStruct))
```

<a id="sym-814666"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 256 · function

```
TEST_METHOD(Spawn_WithPrimitiveTArray_SetsArray)
```

AST · строки 256–275

```
258 Объявляет — TArray<int32> Array;
259 Вызывает Array.Add(1)
260 Вызывает Array.Add(2)
261 Вызывает Array.Add(3)
262 Вызывает Array.Add(4)
264 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("ArrayProperty", Array) .Spawn();
268 Вызывает ASSERT_THAT(IsTrue(Result.ArrayProperty == Array))
270 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const TArray<int32>>("ArrayProperty", Array) .Spawn();
274 Вызывает ASSERT_THAT(IsTrue(ConstResult.ArrayProperty == Array))
```

<a id="sym-814667"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 277 · function

```
TEST_METHOD(Spawn_WithObjectArray_SetsArray)
```

AST · строки 277–293

```
279 Объявляет — TArray<TObjectPtr<ATestActorWithProperties>> ObjectArray;
280 Вызывает ObjectArray.Add(&TObjectBuilder<ATestActorWithProperties>(Spawner).Spawn())
282 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("ArrayOfObjectsProperty", ObjectArray) .Spawn();
286 Вызывает ASSERT_THAT(IsTrue(Result.ArrayOfObjectsProperty == ObjectArray))
288 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const TArray<ATestActorWithProperties*>>("ArrayOfObjectsProperty", ObjectArray) .Spawn();
292 Вызывает ASSERT_THAT(IsTrue(ConstResult.ArrayOfObjectsProperty == ObjectArray))
```

<a id="sym-814668"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 295 · function

```
TEST_METHOD(Spawn_WithStructArray_SetsProperty)
```

AST · строки 295–338

```
297 Объявляет — TArray<int32> ArrayInStruct;
298 Вызывает ArrayInStruct.Add(123)
299 Вызывает ArrayInStruct.Add(456)
300 Вызывает ArrayInStruct.Add(789)
302 Объявляет — FTestStructWithProperties UnrealStruct;
303 Записывает в UnrealStruct.StructInt32Property значение 321
304 Записывает в UnrealStruct.StructArrayProperty значение ArrayInStruct
306 Объявляет — TArray<int32> Array;
307 Вызывает Array.Add(1)
308 Вызывает Array.Add(2)
309 Вызывает Array.Add(3)
310 Вызывает Array.Add(4)
312 Объявляет — FTestStructWithProperties OtherUnrealStruct;
313 Записывает в OtherUnrealStruct.StructInt32Property значение 426
314 Записывает в OtherUnrealStruct.StructArrayProperty значение Array
316 Объявляет — TArray<FTestStructWithProperties> StructArray;
317 Вызывает StructArray.Add(UnrealStruct)
318 Вызывает StructArray.Add(OtherUnrealStruct)
320 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("ArrayOfStructsProperty", StructArray) .Spawn();
324 Вызывает ASSERT_THAT(AreEqual(Result.ArrayOfStructsProperty.Num(), 2))
325 Вызывает ASSERT_THAT(IsTrue(Result.ArrayOfStructsProperty[0].StructInt32Property == 426 || Result.ArrayOfStructsProperty[1].StructInt32Property == 426))
326 Вызывает ASSERT_THAT(IsTrue(Result.ArrayOfStructsProperty[0].StructInt32Property == 321 || Result.ArrayOfStructsProperty[1].StructInt32Property == 321))
327 Вызывает ASSERT_THAT(AreNotEqual(Result.ArrayOfStructsProperty[0].StructInt32Property, Result.ArrayOfStructsProperty[1].StructInt32Property))
330 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const TArray<FTestStructWithProperties>>("ArrayOfStructsProperty", StructArray) .Spawn();
334 Вызывает ASSERT_THAT(AreEqual(ConstResult.ArrayOfStructsProperty.Num(), 2))
335 Вызывает ASSERT_THAT(IsTrue(ConstResult.ArrayOfStructsProperty[0].StructInt32Property == 426 || Result.ArrayOfStructsProperty[1].StructInt32Property == 426))
336 Вызывает ASSERT_THAT(IsTrue(ConstResult.ArrayOfStructsProperty[0].StructInt32Property == 321 || Result.ArrayOfStructsProperty[1].StructInt32Property == 321))
337 Вызывает ASSERT_THAT(AreNotEqual(ConstResult.ArrayOfStructsProperty[0].StructInt32Property, Result.ArrayOfStructsProperty[1].StructInt32Property))
```

<a id="sym-814669"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 340 · function

```
TEST_METHOD(Spawn_WithVectorArray_SetsArray)
```

AST · строки 340–358

```
342 Объявляет — TArray<FVector> VectorArray;
343 Вызывает VectorArray.Add(FVector::UpVector)
344 Вызывает VectorArray.Add(FVector::LeftVector)
346 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("ArrayOfVectorsProperty", VectorArray) .Spawn();
350 Вызывает ASSERT_THAT(IsTrue(Result.ArrayOfVectorsProperty == VectorArray))
353 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const TArray<FVector>>("ArrayOfVectorsProperty", VectorArray) .Spawn();
357 Вызывает ASSERT_THAT(IsTrue(ConstResult.ArrayOfVectorsProperty == VectorArray))
```

<a id="sym-814670"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 360 · function

```
TEST_METHOD(Spawn_WithSet_SetsSet)
```

AST · строки 360–376

```
362 Объявляет — TSet<int32> Set;
363 Вызывает Set.Add(1)
365 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("SetProperty", Set) .Spawn();
369 Вызывает ASSERT_THAT(IsNotNull(Result.SetProperty.Find(1)))
371 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const TSet<int32>>("SetProperty", Set) .Spawn();
375 Вызывает ASSERT_THAT(IsNotNull(ConstResult.SetProperty.Find(1)))
```

<a id="sym-814671"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 378 · function

```
TEST_METHOD(Spawn_WithMapProperty_SetsMap)
```

AST · строки 378–396

```
380 Объявляет — TMap<int32, int32> Map;
381 Вызывает Map.Add(1, 2)
382 Вызывает Map.Add(3, 4)
383 Вызывает Map.Add(5, 6)
385 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("MapProperty", Map) .Spawn();
389 Вызывает ASSERT_THAT(IsTrue(Result.MapProperty.OrderIndependentCompareEqual(Map)))
391 Объявляет — auto& ConstResult = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam<const TMap<int32, int32>>("MapProperty", Map) .Spawn();
395 Вызывает ASSERT_THAT(IsTrue(ConstResult.MapProperty.OrderIndependentCompareEqual(Map)))
```

<a id="sym-814672"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 398 · function

```
TEST_METHOD(Spawn_WithComponentType_AddsComponent)
```

AST · строки 398–405

```
400 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .AddComponentTo<USceneComponent>() .Spawn();
404 Вызывает ASSERT_THAT(AreEqual(Result.GetComponents().Num(), 1))
```

<a id="sym-814673"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 407 · function

```
TEST_METHOD(Spawn_WithBuiltComponent_AddsComponentInPreBuiltState)
```

AST · строки 407–424

```
409 Объявляет — const FVector Location(1.0f, 2.0f, 3.0f);
410 Объявляет — auto& BuiltComponent = TObjectBuilder<USceneComponent>() .SetParam("RelativeLocation", Location) .Spawn();
414 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .AddComponentTo(&BuiltComponent) .Spawn();
418 Объявляет — auto Index = Result.GetComponents().FindId(&BuiltComponent);
419 Вызывает ASSERT_THAT(IsTrue(Index.IsValidId()))
421 Объявляет — auto* Component = Cast<USceneComponent>(Result.GetComponents()[Index]);
422 Вызывает ASSERT_THAT(IsNotNull(Component))
423 Вызывает ASSERT_THAT(AreEqual(Component->GetRelativeLocation(), Location))
```

<a id="sym-814674"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 426 · function

```
TEST_METHOD(Spawn_WithChildActor_AddsChildActor)
```

AST · строки 426–433

```
428 Объявляет — auto& Result = TObjectBuilder<ATestActorWithProperties>(Spawner) .AddChildActorComponentTo<AActor>() .Spawn();
432 Вызывает ASSERT_THAT(AreEqual(Result.GetComponents().Num(), 1))
```

<a id="sym-814675"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 435 · function

```
TEST_METHOD(SpawnObject_WithNoOwner_MatchesDefaultOwner)
```

AST · строки 435–441

```
437 Объявляет — auto* NormalObject = NewObject<USceneComponent>();
438 Объявляет — auto& BuiltObject = TObjectBuilder<USceneComponent>().Spawn();
440 Вызывает ASSERT_THAT(AreEqual(NormalObject->GetOwner(), BuiltObject.GetOwner()))
```

<a id="sym-814676"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 443 · function

```
TEST_METHOD(SpawnObject_WithOwner_SetsOwner)
```

AST · строки 443–449

```
445 Объявляет — auto* Actor = &Spawner.SpawnActor<AActor>();
446 Объявляет — auto& Component = TObjectBuilder<USceneComponent>(Actor).Spawn();
448 Вызывает ASSERT_THAT(AreEqual(Component.GetOwner(), Actor))
```

<a id="sym-814677"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 456 · function

```
TEST_METHOD(SpawnCalled_AfterSpawn_Actor_Errors)
```

AST · строки 456–463

```
458 Объявляет — auto Builder = TObjectBuilder<ATestActorWithProperties>(Spawner);
459 Объявляет — auto& first = Builder.Spawn();
461 Вызывает Assert.ExpectError("")
462 Вызывает Builder.Spawn()
```

<a id="sym-814678"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 465 · function

```
TEST_METHOD(SpawnCalled_AfterSpawn_Object_Errors)
```

AST · строки 465–472

```
467 Объявляет — auto Builder = TObjectBuilder<UAnimSequence>();
468 Объявляет — auto& BuiltObject = Builder.Spawn();
470 Вызывает Assert.ExpectError("")
471 Вызывает Builder.Spawn()
```

<a id="sym-814679"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 474 · function

```
TEST_METHOD(SetParam_MissingProperty_Errors)
```

AST · строки 474–482

```
476 Вызывает Assert.ExpectError("Failed to find Object* property")
477 Объявляет — UObject* Object = nullptr;
479 Вызывает TObjectBuilder<AActor>(Spawner) .SetParam("MissingParameter", Object) .Spawn()
```

<a id="sym-814680"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 489 · function

```
TEST_METHOD(SetParam_TypeMismatch_Integers_Errors)
```

AST · строки 489–499

```
491 Вызывает Assert.ExpectError("Type mismatch", 4)
493 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("Int8Property", 1.f) .SetParam("Int16Property", 2.f) .SetParam("Int32Property", 3.f) .SetParam("Int64Property", 4.f) .Spawn()
```

<a id="sym-814681"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 501 · function

```
TEST_METHOD(SetParam_TypeMismatch_Unsigned_Errors)
```

AST · строки 501–511

```
503 Вызывает Assert.ExpectError("Type mismatch", 4)
505 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("UInt8Property", 1.f) .SetParam("UInt16Property", 2.f) .SetParam("UInt32Property", 3.f) .SetParam("UInt64Property", 4.f) .Spawn()
```

<a id="sym-814682"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 513 · function

```
TEST_METHOD(SetParam_TypeMismatch_Bool_Errors)
```

AST · строки 513–520

```
515 Вызывает Assert.ExpectError("Type mismatch")
517 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("BoolProperty", 42) .Spawn()
```

<a id="sym-814683"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 522 · function

```
TEST_METHOD(SetParam_TypeMismatch_Byte_Errors)
```

AST · строки 522–529

```
524 Вызывает Assert.ExpectError("Type mismatch")
526 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("ByteProperty", 42) .Spawn()
```

<a id="sym-814684"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 531 · function

```
TEST_METHOD(SetParam_TypeMismatch_FloatingPoint_Errors)
```

AST · строки 531–539

```
533 Вызывает Assert.ExpectError("Type mismatch", 2)
535 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("FloatProperty", 42) .SetParam("DoubleProperty", 42) .Spawn()
```

<a id="sym-814685"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 541 · function

```
TEST_METHOD(SetParam_TypeMismatch_FName_Errors)
```

AST · строки 541–548

```
543 Вызывает Assert.ExpectError("Type mismatch")
545 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("NameProperty", 42) .Spawn()
```

<a id="sym-814686"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 550 · function

```
TEST_METHOD(SetParam_TypeMismatch_Arrays_Errors)
```

AST · строки 550–558

```
552 Вызывает Assert.ExpectError("Type mismatch", 2)
554 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("ArrayProperty", 42) .SetParam("ArrayOfObjectsProperty", 42) .Spawn()
```

<a id="sym-814687"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 560 · function

```
TEST_METHOD(SetParam_TypeMismatch_Map_Errors)
```

AST · строки 560–567

```
562 Вызывает Assert.ExpectError("Type mismatch")
564 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("MapProperty", 42) .Spawn()
```

<a id="sym-814688"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 569 · function

```
TEST_METHOD(SetParam_TypeMismatch_Struct_Errors)
```

AST · строки 569–576

```
571 Вызывает Assert.ExpectError("Type mismatch")
573 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("StructProperty", 42) .Spawn()
```

<a id="sym-814689"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 578 · function

```
TEST_METHOD(SetParam_TypeMismatch_Vector_Errors)
```

AST · строки 578–585

```
580 Вызывает Assert.ExpectError("Type mismatch")
582 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("VectorProperty", 42) .Spawn()
```

<a id="sym-814690"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 587 · function

```
TEST_METHOD(SetParam_TypeMismatch_Enums_Errors)
```

AST · строки 587–596

```
589 Вызывает Assert.ExpectError("Type mismatch", 3)
591 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("Uint8EnumProperty", 0.0) .SetParam("Int16EnumProperty", 1.f) .SetParam("Uint32EnumProperty", FName("Wrong")) .Spawn()
```

<a id="sym-814691"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 598 · function

```
TEST_METHOD(SetParam_TypeMismatch_EnumSize_Errors)
```

AST · строки 598–612

```
600 Вызывает Assert.ExpectError("Type mismatch", 8)
602 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("Uint8EnumProperty", ETestUint16::enumone) .SetParam("Uint16EnumProperty", ETestUint8::enumone) .SetParam("Uint32EnumProperty", ETestUint64::enumone) .SetParam("Uint64EnumProperty", ETestUint32::enumone) .SetParam("Int8EnumProperty", ETestInt16::enumone) .SetParam("Int16EnumProperty", ETestInt8::enumone) .SetParam("Int32EnumProperty", ETestInt64::enumone) .SetParam("Int64EnumProperty", ETestInt32::enumone) .Spawn()
```

<a id="sym-814692"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 614 · function

```
TEST_METHOD(SetParam_TypeMismatch_TestTObjectPtr_Errors)
```

AST · строки 614–621

```
616 Вызывает Assert.ExpectError("Type mismatch")
618 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("TestTObjectPtrProperty", 123) .Spawn()
```

<a id="sym-814693"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 628 · function

```
TEST_METHOD(SetParam_ObjectWithNullPointer_Errors)
```

AST · строки 628–636

```
630 Объявляет — UObject* NullObject = nullptr;
631 Вызывает Assert.ExpectError("Type mismatch")
633 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("TestTObjectPtrProperty", NullObject) .Spawn()
```

<a id="sym-814694"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 638 · function

```
TEST_METHOD(SetParam_UnrelatedObject_Errors)
```

AST · строки 638–646

```
640 Объявляет — UActorComponent* UnrelatedStruct = nullptr;
641 Вызывает Assert.ExpectError("Type mismatch")
643 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("TestTObjectPtrProperty", UnrelatedStruct) .Spawn()
```

<a id="sym-814695"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 648 · function

```
TEST_METHOD(SetParam_UnrelatedStruct_Errors)
```

AST · строки 648–656

```
650 Объявляет — FOtherTestStruct UnrelatedStructType;
651 Вызывает Assert.ExpectError("Type mismatch")
653 Объявляет — auto& BuiltActor = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("StructProperty", UnrelatedStructType) .Spawn();
```

<a id="sym-814696"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 658 · function

```
TEST_METHOD(SetParam_DerivedStruct_Errors)
```

AST · строки 658–666

```
660 Объявляет — FDerivedTestStruct Derived;
661 Вызывает Assert.ExpectError("Type mismatch")
663 Объявляет — auto& BuiltActor = TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("StructProperty", Derived) .Spawn();
```

<a id="sym-814697"></a>

## Try

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 675 · function

```
void Try(T t,bool bIsMap=false)
```

AST · строки 675–685

```
677 Вызывает Assert.ExpectError(bIsMap? "Failed to find" : "Type mismatch", 4)
679 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("ArrayProperty", t) .SetParam("ArrayOfObjectsProperty", t) .SetParam("ArrayOfVectorsProperty", t) .SetParam("ArrayOfStructsProperty", t) .Spawn()
```

<a id="sym-814698"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 687 · function

```
TEST_METHOD(SetParam_WithPrimitive_Errors)
```

Передаёт управление Try с аргументами 123. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает Try(123)
```

<a id="sym-814699"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 692 · function

```
TEST_METHOD(SetParam_WithUnrelatedSimpleArray_Errors)
```

AST · строки 692–696

```
694 Объявляет — TArray<float> Unrelated;
695 Вызывает Try(Unrelated)
```

<a id="sym-814700"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 698 · function

```
TEST_METHOD(SetParam_WithUObjectArray_Errors)
```

AST · строки 698–702

```
700 Объявляет — TArray<TObjectPtr<UActorComponent>> Unrelated;
701 Вызывает Try(Unrelated)
```

<a id="sym-814701"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 704 · function

```
TEST_METHOD(SetParam_WithNestedSimpleArray_Errors)
```

AST · строки 704–708

```
706 Объявляет — TArray<TArray<float>> Unrelated;
707 Вызывает Try(Unrelated)
```

<a id="sym-814702"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 710 · function

```
TEST_METHOD(SetParam_WithNestedUObjectArray_Errors)
```

AST · строки 710–714

```
712 Объявляет — TArray<TArray<TObjectPtr<UActorComponent>>> Unrelated;
713 Вызывает Try(Unrelated)
```

<a id="sym-814703"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 716 · function

```
TEST_METHOD(SetParam_WithArrayOfStructs_Errors)
```

AST · строки 716–720

```
718 Объявляет — TArray<FOtherTestStruct> Unrelated;
719 Вызывает Try(Unrelated)
```

<a id="sym-814704"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 722 · function

```
TEST_METHOD(SetParam_WithArrayOfMaps_Errors)
```

AST · строки 722–726

```
724 Объявляет — TArray<TMap<uint32, uint32>> Unrelated;
725 Вызывает Try(Unrelated)
```

<a id="sym-814705"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 728 · function

```
TEST_METHOD(SetParam_WithArrayOfVectors_Errors)
```

AST · строки 728–732

```
730 Объявляет — TArray<TMap<uint32, uint32>> Unrelated;
731 Вызывает Try(Unrelated)
```

<a id="sym-814706"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 734 · function

```
TEST_METHOD(SetParam_WithMap_Errors)
```

AST · строки 734–738

```
736 Объявляет — TMap<uint32, uint32> Unrelated;
737 Вызывает Try(Unrelated, true)
```

<a id="sym-814707"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 740 · function

```
TEST_METHOD(SetParam_WithObjectIntMap_Errors)
```

AST · строки 740–744

```
742 Объявляет — TMap<UObject*, uint32> Unrelated;
743 Вызывает Try(Unrelated, true)
```

<a id="sym-814708"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 746 · function

```
TEST_METHOD(SetParam_WithIntObjectMap_Errors)
```

AST · строки 746–750

```
748 Объявляет — TMap<uint32, UObject*> Unrelated;
749 Вызывает Try(Unrelated, true)
```

<a id="sym-814709"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 752 · function

```
TEST_METHOD(SetParam_WithObjectObjectMap_Errors)
```

AST · строки 752–756

```
754 Объявляет — TMap<UObject*, UObject*> Unrelated;
755 Вызывает Try(Unrelated, true)
```

<a id="sym-814710"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 758 · function

```
TEST_METHOD(SetParam_WithIntArrayMap_Errors)
```

AST · строки 758–762

```
760 Объявляет — TMap<uint32, TArray<UObject*>> Unrelated;
761 Вызывает Try(Unrelated, true)
```

<a id="sym-814711"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 764 · function

```
TEST_METHOD(SetParam_WithU8Enum_Errors)
```

AST · строки 764–768

```
766 Объявляет — ETestUint8 Unrelated = ETestUint8::enumtwo;
767 Вызывает Try(Unrelated)
```

<a id="sym-814712"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 770 · function

```
TEST_METHOD(SetParam_WithU16Enum_Errors)
```

AST · строки 770–774

```
772 Объявляет — ETestUint16 Unrelated = ETestUint16::enumone;
773 Вызывает Try(Unrelated)
```

<a id="sym-814713"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 776 · function

```
TEST_METHOD(SetParam_WithU32Enum_Errors)
```

AST · строки 776–780

```
778 Объявляет — ETestUint32 Unrelated = ETestUint32::enumtwo;
779 Вызывает Try(Unrelated)
```

<a id="sym-814714"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 782 · function

```
TEST_METHOD(SetParam_WithU64Enum_Errors)
```

AST · строки 782–786

```
784 Объявляет — ETestUint64 Unrelated = ETestUint64::enumone;
785 Вызывает Try(Unrelated)
```

<a id="sym-814715"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 788 · function

```
TEST_METHOD(SetParam_WithS8Enum_Errors)
```

AST · строки 788–792

```
790 Объявляет — ETestInt8 Unrelated = ETestInt8::enumone;
791 Вызывает Try(Unrelated)
```

<a id="sym-814716"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 794 · function

```
TEST_METHOD(SetParam_WithS16Enum_Errors)
```

AST · строки 794–798

```
796 Объявляет — ETestInt16 Unrelated = ETestInt16::enumtwo;
797 Вызывает Try(Unrelated)
```

<a id="sym-814717"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 800 · function

```
TEST_METHOD(SetParam_WithS32Enum_Errors)
```

AST · строки 800–804

```
802 Объявляет — ETestInt32 Unrelated = ETestInt32::enumthree;
803 Вызывает Try(Unrelated)
```

<a id="sym-814718"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 806 · function

```
TEST_METHOD(SetParam_WithS64Enum_Errors)
```

AST · строки 806–810

```
808 Объявляет — ETestInt64 Unrelated = ETestInt64::enumtwo;
809 Вызывает Try(Unrelated)
```

<a id="sym-814719"></a>

## Try

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 818 · function

```
void Try(T t,bool bIsMap=false)
```

AST · строки 818–824

```
820 Вызывает Assert.ExpectError(bIsMap? "Failed to find" : "Type mismatch")
821 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("SetProperty", t) .Spawn()
```

<a id="sym-814720"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 826 · function

```
TEST_METHOD(SetParam_WithPrimitive_Errors)
```

Передаёт управление Try с аргументами 123. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает Try(123)
```

<a id="sym-814721"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 831 · function

```
TEST_METHOD(SetParam_WithUnrelatedSimpleArray_Errors)
```

AST · строки 831–835

```
833 Объявляет — TArray<float> Unrelated;
834 Вызывает Try(Unrelated)
```

<a id="sym-814722"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 837 · function

```
TEST_METHOD(SetParam_WithUObjectArray_Errors)
```

AST · строки 837–841

```
839 Объявляет — TArray<UActorComponent*> Unrelated;
840 Вызывает Try(Unrelated)
```

<a id="sym-814723"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 843 · function

```
TEST_METHOD(SetParam_WithNestedSimpleArray_Errors)
```

AST · строки 843–847

```
845 Объявляет — TArray<TArray<float>> Unrelated;
846 Вызывает Try(Unrelated)
```

<a id="sym-814724"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 849 · function

```
TEST_METHOD(SetParam_WithNestedUObjectArray_Errors)
```

AST · строки 849–853

```
851 Объявляет — TArray<TArray<UActorComponent*>> Unrelated;
852 Вызывает Try(Unrelated)
```

<a id="sym-814725"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 855 · function

```
TEST_METHOD(SetParam_WithArrayOfStructs_Errors)
```

AST · строки 855–859

```
857 Объявляет — TArray<FTestStructWithProperties> Unrelated;
858 Вызывает Try(Unrelated)
```

<a id="sym-814726"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 861 · function

```
TEST_METHOD(SetParam_WithArrayOfMaps_Errors)
```

AST · строки 861–865

```
863 Объявляет — TArray<TMap<uint32, uint32>> Unrelated;
864 Вызывает Try(Unrelated)
```

<a id="sym-814727"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 867 · function

```
TEST_METHOD(SetParam_WithArrayOfVectors_Errors)
```

AST · строки 867–871

```
869 Объявляет — TArray<TMap<uint32, uint32>> Unrelated;
870 Вызывает Try(Unrelated)
```

<a id="sym-814728"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 873 · function

```
TEST_METHOD(SetParam_WithMapWrongKey_Errors)
```

AST · строки 873–877

```
875 Объявляет — TMap<UObject*, int32> Unrelated;
876 Вызывает Try(Unrelated, true)
```

<a id="sym-814729"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 879 · function

```
TEST_METHOD(SetParam_WithMapWrongValue_Errors)
```

AST · строки 879–883

```
881 Объявляет — TMap<int32, UObject*> Unrelated;
882 Вызывает Try(Unrelated, true)
```

<a id="sym-814730"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 885 · function

```
TEST_METHOD(SetParam_WithMapWrongKeyAndValue_Errors)
```

AST · строки 885–889

```
887 Объявляет — TMap<UObject*, UObject*> Unrelated;
888 Вызывает Try(Unrelated, true)
```

<a id="sym-814731"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 891 · function

```
TEST_METHOD(SetParam_WithIntArrayMap_Errors)
```

AST · строки 891–895

```
893 Объявляет — TMap<uint32, TArray<UObject*>> Unrelated;
894 Вызывает Try(Unrelated, true)
```

<a id="sym-814732"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 897 · function

```
TEST_METHOD(SetParam_WithU8Enum_Errors)
```

AST · строки 897–901

```
899 Объявляет — ETestUint8 Unrelated = ETestUint8::enumtwo;
900 Вызывает Try(Unrelated)
```

<a id="sym-814733"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 903 · function

```
TEST_METHOD(SetParam_WithU16Enum_Errors)
```

AST · строки 903–907

```
905 Объявляет — ETestUint16 Unrelated = ETestUint16::enumone;
906 Вызывает Try(Unrelated)
```

<a id="sym-814734"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 909 · function

```
TEST_METHOD(SetParam_WithU32Enum_Errors)
```

AST · строки 909–913

```
911 Объявляет — ETestUint32 Unrelated = ETestUint32::enumtwo;
912 Вызывает Try(Unrelated)
```

<a id="sym-814735"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 915 · function

```
TEST_METHOD(SetParam_WithU64Enum_Errors)
```

AST · строки 915–919

```
917 Объявляет — ETestUint64 Unrelated = ETestUint64::enumone;
918 Вызывает Try(Unrelated)
```

<a id="sym-814736"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 921 · function

```
TEST_METHOD(SetParam_WithS8Enum_Errors)
```

AST · строки 921–925

```
923 Объявляет — ETestInt8 Unrelated = ETestInt8::enumone;
924 Вызывает Try(Unrelated)
```

<a id="sym-814737"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 927 · function

```
TEST_METHOD(SetParam_WithS16Enum_Errors)
```

AST · строки 927–931

```
929 Объявляет — ETestInt16 Unrelated = ETestInt16::enumtwo;
930 Вызывает Try(Unrelated)
```

<a id="sym-814738"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 933 · function

```
TEST_METHOD(SetParam_WithS32Enum_Errors)
```

AST · строки 933–937

```
935 Объявляет — ETestInt32 Unrelated = ETestInt32::enumthree;
936 Вызывает Try(Unrelated)
```

<a id="sym-814739"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 939 · function

```
TEST_METHOD(SetParam_WithS64Enum_Errors)
```

AST · строки 939–943

```
941 Объявляет — ETestInt64 Unrelated = ETestInt64::enumtwo;
942 Вызывает Try(Unrelated)
```

<a id="sym-814740"></a>

## Try

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 951 · function

```
void Try(T t)
```

AST · строки 951–958

```
953 Вызывает Assert.ExpectError("Type mismatch")
955 Вызывает TObjectBuilder<ATestActorWithProperties>(Spawner) .SetParam("MapProperty", t) .Spawn()
```

<a id="sym-814741"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 960 · function

```
TEST_METHOD(SetParam_WithPrimitive_Errors)
```

Передаёт управление Try с аргументами 123. Сам вызов записан как отдельная инструкция.

AST · строки 960–963

```
962 Вызывает Try(123)
```

<a id="sym-814742"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 965 · function

```
TEST_METHOD(SetParam_WithUnrelatedSimpleArray_Errors)
```

AST · строки 965–969

```
967 Объявляет — TArray<float> Unrelated;
968 Вызывает Try(Unrelated)
```

<a id="sym-814743"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 971 · function

```
TEST_METHOD(SetParam_WithUObjectArray_Errors)
```

AST · строки 971–975

```
973 Объявляет — TArray<UActorComponent*> Unrelated;
974 Вызывает Try(Unrelated)
```

<a id="sym-814744"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 977 · function

```
TEST_METHOD(SetParam_WithNestedSimpleArray_Errors)
```

AST · строки 977–981

```
979 Объявляет — TArray<TArray<float>> Unrelated;
980 Вызывает Try(Unrelated)
```

<a id="sym-814745"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 983 · function

```
TEST_METHOD(SetParam_WithNestedUObjectArray_Errors)
```

AST · строки 983–987

```
985 Объявляет — TArray<TArray<UActorComponent*>> Unrelated;
986 Вызывает Try(Unrelated)
```

<a id="sym-814746"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 989 · function

```
TEST_METHOD(SetParam_WithArrayOfStructs_Errors)
```

AST · строки 989–993

```
991 Объявляет — TArray<FTestStructWithProperties> Unrelated;
992 Вызывает Try(Unrelated)
```

<a id="sym-814747"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 995 · function

```
TEST_METHOD(SetParam_WithArrayOfMaps_Errors)
```

AST · строки 995–999

```
997 Объявляет — TArray<TMap<uint32, uint32>> Unrelated;
998 Вызывает Try(Unrelated)
```

<a id="sym-814748"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1001 · function

```
TEST_METHOD(SetParam_WithArrayOfVectors_Errors)
```

AST · строки 1001–1005

```
1003 Объявляет — TArray<TMap<uint32, uint32>> Unrelated;
1004 Вызывает Try(Unrelated)
```

<a id="sym-814749"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1007 · function

```
TEST_METHOD(SetParam_WithMapWrongKey_Errors)
```

AST · строки 1007–1011

```
1009 Объявляет — TMap<UObject*, int32> Unrelated;
1010 Вызывает Try(Unrelated)
```

<a id="sym-814750"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1013 · function

```
TEST_METHOD(SetParam_WithMapWrongValue_Errors)
```

AST · строки 1013–1017

```
1015 Объявляет — TMap<int32, UObject*> Unrelated;
1016 Вызывает Try(Unrelated)
```

<a id="sym-814751"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1019 · function

```
TEST_METHOD(SetParam_WithMapWrongKeyAndValue_Errors)
```

AST · строки 1019–1023

```
1021 Объявляет — TMap<UObject*, UObject*> Unrelated;
1022 Вызывает Try(Unrelated)
```

<a id="sym-814752"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1025 · function

```
TEST_METHOD(SetParam_WithIntArrayMap_Errors)
```

AST · строки 1025–1029

```
1027 Объявляет — TMap<uint32, TArray<UObject*>> Unrelated;
1028 Вызывает Try(Unrelated)
```

<a id="sym-814753"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1031 · function

```
TEST_METHOD(SetParam_WithU8Enum_Errors)
```

AST · строки 1031–1035

```
1033 Объявляет — ETestUint8 Unrelated = ETestUint8::enumtwo;
1034 Вызывает Try(Unrelated)
```

<a id="sym-814754"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1037 · function

```
TEST_METHOD(SetParam_WithU16Enum_Errors)
```

AST · строки 1037–1041

```
1039 Объявляет — ETestUint16 Unrelated = ETestUint16::enumone;
1040 Вызывает Try(Unrelated)
```

<a id="sym-814755"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1043 · function

```
TEST_METHOD(SetParam_WithU32Enum_Errors)
```

AST · строки 1043–1047

```
1045 Объявляет — ETestUint32 Unrelated = ETestUint32::enumtwo;
1046 Вызывает Try(Unrelated)
```

<a id="sym-814756"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1049 · function

```
TEST_METHOD(SetParam_WithU64Enum_Errors)
```

AST · строки 1049–1053

```
1051 Объявляет — ETestUint64 Unrelated = ETestUint64::enumone;
1052 Вызывает Try(Unrelated)
```

<a id="sym-814757"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1055 · function

```
TEST_METHOD(SetParam_WithS8Enum_Errors)
```

AST · строки 1055–1059

```
1057 Объявляет — ETestInt8 Unrelated = ETestInt8::enumone;
1058 Вызывает Try(Unrelated)
```

<a id="sym-814758"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1061 · function

```
TEST_METHOD(SetParam_WithS16Enum_Errors)
```

AST · строки 1061–1065

```
1063 Объявляет — ETestInt16 Unrelated = ETestInt16::enumtwo;
1064 Вызывает Try(Unrelated)
```

<a id="sym-814759"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1067 · function

```
TEST_METHOD(SetParam_WithS32Enum_Errors)
```

AST · строки 1067–1071

```
1069 Объявляет — ETestInt32 Unrelated = ETestInt32::enumthree;
1070 Вызывает Try(Unrelated)
```

<a id="sym-814760"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1073 · function

```
TEST_METHOD(SetParam_WithS64Enum_Errors)
```

AST · строки 1073–1077

```
1075 Объявляет — ETestInt64 Unrelated = ETestInt64::enumtwo;
1076 Вызывает Try(Unrelated)
```

<a id="sym-814761"></a>

## Try

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1085 · function

```
void Try(const FName & Name,T t)
```

AST · строки 1085–1093

```
1087 Объявляет — TObjectBuilder<ATestActorWithProperties> Builder(Spawner);
1088 Вызывает Builder.Spawn()
1090 Вызывает Assert.ExpectError(TEXT("Tried to SetParam"))
1092 Вызывает Builder.SetParam(Name, t)
```

<a id="sym-814762"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1095 · function

```
TEST_METHOD(SetIntProperty_PostSpawn_Errors)
```

Передаёт управление Try с аргументами "IntProperty", 42. Сам вызов записан как отдельная инструкция.

AST · строки 1095–1098

```
1097 Вызывает Try("IntProperty", 42)
```

<a id="sym-814763"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1100 · function

```
TEST_METHOD(SetMapProperty_PostSpawn_Errors)
```

AST · строки 1100–1104

```
1102 Объявляет — TMap<int32, int32> Map;
1103 Вызывает Try("MapProperty", Map)
```

<a id="sym-814764"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1106 · function

```
TEST_METHOD(SetArrayProperty_PostSpawn_Errors)
```

AST · строки 1106–1110

```
1108 Объявляет — TArray<int32> Array;
1109 Вызывает Try("ArrayProperty", Array)
```

<a id="sym-814765"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1112 · function

```
TEST_METHOD(SetObjectProperty_PostSpawn_Errors)
```

AST · строки 1112–1116

```
1114 Объявляет — UObject* Object = nullptr;
1115 Вызывает Try("UObjectProperty", Object)
```

<a id="sym-814766"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1118 · function

```
TEST_METHOD(SetStructProperty_PostSpawn_Errors)
```

AST · строки 1118–1122

```
1120 Объявляет — FTestStructWithProperties Struct;
1121 Вызывает Try("UStructProperty", Struct)
```

<a id="sym-814767"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1124 · function

```
TEST_METHOD(SetEnumProperty_PostSpawn_Errors)
```

AST · строки 1124–1140

```
1126 Объявляет — TObjectBuilder<ATestActorWithProperties> Builder(Spawner);
1127 Вызывает Builder.Spawn()
1129 Вызывает Assert.ExpectError(TEXT("Tried to SetParam"), 8)
1131 Вызывает Builder.SetParam("Uint8EnumProperty", ETestUint8::enumone)
1132 Вызывает Builder.SetParam("Uint16EnumProperty", ETestUint16::enumone)
1133 Вызывает Builder.SetParam("Uint32EnumProperty", ETestUint32::enumone)
1134 Вызывает Builder.SetParam("Uint64EnumProperty", ETestUint64::enumone)
1136 Вызывает Builder.SetParam("Int8EnumProperty", ETestInt8::enumone)
1137 Вызывает Builder.SetParam("Int16EnumProperty", ETestInt16::enumone)
1138 Вызывает Builder.SetParam("Int32EnumProperty", ETestInt32::enumone)
1139 Вызывает Builder.SetParam("Int64EnumProperty", ETestInt64::enumone)
```

<a id="sym-814768"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1142 · function

```
TEST_METHOD(AddComponentTo_PostSpawn_Errors)
```

AST · строки 1142–1149

```
1144 Объявляет — TObjectBuilder<ATestActorWithProperties> Builder(Spawner);
1145 Вызывает Builder.Spawn()
1147 Вызывает Assert.ExpectError(TEXT("Tried to AddComponentTo"))
1148 Вызывает Builder.AddComponentTo<UActorComponent>()
```

<a id="sym-814769"></a>

## TEST_METHOD

Plugins/Tests/CQTest/Source/CQTestTests/Private/ObjectBuilderTests.cpp, строка 1151 · function

```
TEST_METHOD(AddChildActorComponentTo_PostSpawn_Errors)
```

AST · строки 1151–1158

```
1153 Объявляет — TObjectBuilder<ATestActorWithProperties> Builder(Spawner);
1154 Вызывает Builder.Spawn()
1156 Вызывает Assert.ExpectError(TEXT("Tried to AddChildActorComponentTo"))
1157 Вызывает Builder.AddChildActorComponentTo<AActor>()
```

<a id="sym-814770"></a>

## __anon151bf5fb0111::FindInputActionFromComponent

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 13 · function

```
const UInputAction * __anon151bf5fb0111::FindInputActionFromComponent(const UEnhancedInputComponent * InputComponent,const FString & InputActionName)
```

AST · строки 13–29

```
15 Перебор — for (const TUniquePtr<FEnhancedInputActionEventBinding>& Binding : InputComponent->GetActionEventBindings())
17   Объявляет — const UInputAction* Action = Binding->GetAction();
18   Если (!IsValid(Action))
20     Переходит к следующей итерации — continue;
22   Если (Action->GetName().Equals(InputActionName))
24     Возвращает Action
28 Возвращает nullptr
```

<a id="sym-814771"></a>

## FTestAction::operator ()

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 33 · function

```
void FTestAction::operator ()(const APawn * Pawn)
```

AST · строки 33–53

```
35 Вызывает check(IsValid(Pawn))
37 Если (!IsValid(InputAction))
39   Вызывает FindInputAction(Pawn)
40   Вызывает check(InputAction)
43 Объявляет — APlayerController* PlayerController = CastChecked<APlayerController>(Pawn->GetController());
44 Объявляет — const ULocalPlayer* LocalPlayer = PlayerController->GetLocalPlayer();
45 Вызывает check(IsValid(LocalPlayer))
47 Объявляет — UEnhancedInputLocalPlayerSubsystem* EnhancedInputLocalPlayerSubsystem = LocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>();
48 Вызывает check(IsValid(EnhancedInputLocalPlayerSubsystem))
50 Объявляет — UEnhancedPlayerInput* PlayerInput = EnhancedInputLocalPlayerSubsystem->GetPlayerInput();
51 Вызывает check(IsValid(PlayerInput))
52 Вызывает PlayerInput->InjectInputForAction(InputAction, InputActionValue)
```

<a id="sym-814772"></a>

## FTestAction::FindInputAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 55 · function

```
void FTestAction::FindInputAction(const APawn * Pawn)
```

AST · строки 55–70

```
57 Если (const UEnhancedInputComponent* InputComponent = Cast<UEnhancedInputComponent>(Pawn->InputComponent))
59   Записывает в InputAction значение FindInputActionFromComponent(InputComponent, InputActionName)
62 Если (!IsValid(InputAction))
64   Объявляет — APlayerController* PlayerController = CastChecked<APlayerController>(Pawn->GetController());
65   Если (const UEnhancedInputComponent* InputComponent = Cast<UEnhancedInputComponent>(PlayerController->InputComponent))
67     Записывает в InputAction значение FindInputActionFromComponent(InputComponent, InputActionName)
```

<a id="sym-814773"></a>

## FInputTestActions::~FInputTestActions

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 72 · function

```
FInputTestActions::~FInputTestActions()
```

Передаёт управление StopAllActions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает StopAllActions()
```

<a id="sym-814774"></a>

## FInputTestActions::StopAllActions

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 77 · function

```
void FInputTestActions::StopAllActions()
```

AST · строки 77–81

```
79 Вызывает TestActions.Empty()
80 Вызывает Reset()
```

<a id="sym-814775"></a>

## FInputTestActions::PerformAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 83 · function

```
void FInputTestActions::PerformAction(TFunction<void (const APawn * Pawn)> Action,TFunction<bool ()> Predicate)
```

AST · строки 83–98

```
85 Если (Predicate)
87   Если (!TickHandle.IsValid())
89     Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FInputTestActions::Tick))
92   Вызывает TestActions.Add(FTestActionPair(MoveTemp(Action), MoveTemp(Predicate)))
94 Иначе
96   Вызывает Action(Pawn)
```

<a id="sym-814776"></a>

## FInputTestActions::Reset

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 100 · function

```
void FInputTestActions::Reset()
```

AST · строки 100–104

```
102 Вызывает FTSTicker::RemoveTicker(TickHandle)
103 Вызывает TickHandle.Reset()
```

<a id="sym-814777"></a>

## FInputTestActions::Tick

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 106 · function

```
bool FInputTestActions::Tick(float DeltaTime)
```

AST · строки 106–125

```
108 Вызывает TestActions.RemoveAll([&](const FTestActionPair& TestActionItem) { TFunctionRef<bool()> Predicate = TestActionItem.Get<1>(); return Predicate(); })
113 Перебор — for (FTestActionPair& TestActionItem : TestActions)
115   Объявляет — TFunctionRef<void(const APawn* Pawn)> Action = TestActionItem.Get<0>();
116   Вызывает Action(Pawn)
119 Если (TestActions.IsEmpty())
121   Вызывает Reset()
124 Возвращает true
```

<a id="sym-814778"></a>

## FInputTestActions::Tick::__anon151bf5fb0202

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Private/Components/InputTestActions.cpp, строка 108 · function

```
FInputTestActions::Tick::__anon151bf5fb0202(const FTestActionPair& TestActionItem)
```

Лямбда AST · строки 108–111

```
108 Захват лямбды — [&]
109 Объявляет — TFunctionRef<bool()> Predicate = TestActionItem.Get<1>();
110 Возвращает Predicate()
```

<a id="sym-814779"></a>

## FTestAction::~FTestAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 102 · function

```
FTestAction::~FTestAction()
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-814780"></a>

## FTestAction::operator ()

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 111 · prototype

```
UE_API void FTestAction::operator ()(const APawn * Pawn)
```

[Разбор связанной реализации](symbols-0815.md#sym-814771)

Комментарий исходника

```
Custom input functionality to be applied on the provided Pawn.

@param Pawn - Actor which the input logic will be applied to.
```

<a id="sym-814781"></a>

## FTestAction::FindInputAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 122 · prototype

```
UE_API void FTestAction::FindInputAction(const APawn * Pawn)
```

[Разбор связанной реализации](symbols-0815.md#sym-814772)

Комментарий исходника

```
Finds the appropriate InputAction mapping from the Pawn using the name provided from InputActionName.

@param Pawn - Pawn to search for the specified InputAction mapping.
```

<a id="sym-814782"></a>

## FInputTestActions::FInputTestActions

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 136 · function

```
FInputTestActions::FInputTestActions(APawn * InPawn)
```

AST · строки 136–138

```
136 Инициализирует — : Pawn(InPawn)
137 Пустое тело функции.
```

<a id="sym-814783"></a>

## FInputTestActions::~FInputTestActions

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 140 · prototype

```
UE_API FInputTestActions::~FInputTestActions()
```

[Разбор связанной реализации](symbols-0815.md#sym-814773)

<a id="sym-814784"></a>

## FInputTestActions::StopAllActions

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 143 · prototype

```
UE_API void FInputTestActions::StopAllActions()
```

[Разбор связанной реализации](symbols-0815.md#sym-814774)

Комментарий исходника

```
Stops any actively running actions and clears the action queue.
```

<a id="sym-814785"></a>

## FInputTestActions::HasActiveActions

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 146 · function

```
bool FInputTestActions::HasActiveActions() const
```

AST · строки 146–146

```
146 Возвращает !TestActions.IsEmpty()
```

<a id="sym-814786"></a>

## FInputTestActions::PerformAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 155 · prototype

```
UE_API void FInputTestActions::PerformAction(TFunction<void (const APawn * Pawn)> Action,TFunction<bool ()> Predicate=nullptr)
```

[Разбор связанной реализации](symbols-0815.md#sym-814775)

Комментарий исходника

```
Processes the action within the current tick.

@param Action - Function with the logic to be processed on the given Pawn.
@param Predicate - Function used to determine if the Action should be executed.
```

<a id="sym-814787"></a>

## FInputTestActions::Reset

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 158 · prototype

```
UE_API void FInputTestActions::Reset()
```

[Разбор связанной реализации](symbols-0815.md#sym-814776)

Комментарий исходника

```
Clears all active timers.
```

<a id="sym-814788"></a>

## FInputTestActions::Tick

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/Public/Components/InputTestActions.h, строка 170 · prototype

```
UE_API bool FInputTestActions::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0815.md#sym-814777)

Комментарий исходника

```
Processes repeat actions every tick.

@param DeltaTime - Time elapsed since the last tick.

@return true if tick has completed.
```

<a id="sym-814789"></a>

## UTestEnhancedInputSubsystem::Init

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 11 · function

```
void UTestEnhancedInputSubsystem::Init(APlayerController * InPlayerController)
```

AST · строки 11–21

```
13 Вызывает check(InPlayerController)
15 Записывает в PlayerController значение InPlayerController
16 Записывает в InputComponent значение CastChecked<UEnhancedInputComponent>(PlayerController->InputComponent)
17 Записывает в PlayerInput значение CastChecked<UEnhancedPlayerInput>(PlayerController->PlayerInput)
19 Вызывает InitalizeUserSettings()
20 Вызывает SetupTestBindings()
```

<a id="sym-814790"></a>

## UTestEnhancedInputSubsystem::MappingListener

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 23 · function

```
void UTestEnhancedInputSubsystem::MappingListener(const FInputActionInstance & Instance)
```

AST · строки 23–37

```
25 Объявляет — const UInputAction* SourceAction = Instance.GetSourceAction();
26 Вызывает check(SourceAction)
28 Объявляет — ETriggerEvent* TriggerEvent = InputActionTriggerEventMap.Find(SourceAction->GetName());
29 Если (TriggerEvent)
31   Записывает в *TriggerEvent значение Instance.GetTriggerEvent()
33 Иначе
35   Вызывает InputActionTriggerEventMap.Add(SourceAction->GetName(), Instance.GetTriggerEvent())
```

<a id="sym-814791"></a>

## UTestEnhancedInputSubsystem::GetEventForAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 39 · function

```
ETriggerEvent * UTestEnhancedInputSubsystem::GetEventForAction(const FString & InputActionName)
```

Возвращает результат InputActionTriggerEventMap.Find с аргументами InputActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает InputActionTriggerEventMap.Find(InputActionName)
```

<a id="sym-814792"></a>

## UTestEnhancedInputSubsystem::SetupTestBindings

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 44 · function

```
void UTestEnhancedInputSubsystem::SetupTestBindings()
```

AST · строки 44–56

```
46 Записывает в InputMappingContext значение NewObject<UInputMappingContext>(PlayerController, "TestContext")
47 Вызывает AddMappingContext(InputMappingContext, 0)
49 Вызывает BindInputAction(FCQTestInputSubsystemHelper::TestButtonActionName, EInputActionValueType::Boolean, { EKeys::A })
50 Вызывает BindInputAction(FCQTestInputSubsystemHelper::TestAxisActionName, EInputActionValueType::Axis1D, { EKeys::Gamepad_LeftTriggerAxis, EKeys::MouseX })
53 Объявляет — FModifyContextOptions Options;
54 Записывает в Options.bForceImmediately значение true
55 Вызывает RequestRebuildControlMappings(Options)
```

<a id="sym-814793"></a>

## UTestEnhancedInputSubsystem::BindInputAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 58 · function

```
void UTestEnhancedInputSubsystem::BindInputAction(const FString & InputActionName,EInputActionValueType InputActionValueType,const TArray<FKey> & Keys)
```

AST · строки 58–75

```
60 Объявляет — UInputAction* Action = NewObject<UInputAction>(PlayerController, *InputActionName);
61 Записывает в Action->ValueType значение InputActionValueType
64 Вызывает InputComponent->BindAction(Action, ETriggerEvent::Started, this, &UTestEnhancedInputSubsystem::MappingListener)
65 Вызывает InputComponent->BindAction(Action, ETriggerEvent::Ongoing, this, &UTestEnhancedInputSubsystem::MappingListener)
66 Вызывает InputComponent->BindAction(Action, ETriggerEvent::Canceled, this, &UTestEnhancedInputSubsystem::MappingListener)
67 Вызывает InputComponent->BindAction(Action, ETriggerEvent::Completed, this, &UTestEnhancedInputSubsystem::MappingListener)
68 Вызывает InputComponent->BindAction(Action, ETriggerEvent::Triggered, this, &UTestEnhancedInputSubsystem::MappingListener)
71 Перебор — for (const FKey& Key : Keys)
73   Вызывает InputMappingContext->MapKey(Action, Key)
```

<a id="sym-814794"></a>

## FCQTestInputSubsystemHelper::ActionExpectedEvent

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 77 · function

```
bool FCQTestInputSubsystemHelper::ActionExpectedEvent(const FString & InputActionName,ETriggerEvent ExpectedTriggerEvent)
```

AST · строки 77–88

```
79 Вызывает check(InputSubsystem)
81 Объявляет — ETriggerEvent* TriggerEvent = InputSubsystem->GetEventForAction(InputActionName);
82 Если (!TriggerEvent)
84   Возвращает false
87 Возвращает (*TriggerEvent) == ExpectedTriggerEvent
```

<a id="sym-814795"></a>

## FCQTestInputSubsystemHelper::InitializePlayerControllerInput

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 90 · function

```
void FCQTestInputSubsystemHelper::InitializePlayerControllerInput()
```

AST · строки 90–116

```
92 Вызывает check(Pawn)
94 Если (!Pawn->IsPlayerControlled())
96   Объявляет — UWorld* CurrentWorld = Pawn->GetWorld();
97   Вызывает check(CurrentWorld)
99   Записывает в PlayerController значение NewObject<APlayerController>(CurrentWorld)
100   Вызывает PlayerController->Possess(Pawn)
101   Вызывает Pawn->PossessedBy(PlayerController)
103 Иначе
105   Записывает в PlayerController значение CastChecked<APlayerController>(Pawn->GetController())
106   Вызывает check(PlayerController)
109 Записывает в PlayerController->InputComponent значение NewObject<UEnhancedInputComponent>(PlayerController)
110 Записывает в PlayerController->PlayerInput значение NewObject<UEnhancedPlayerInput>(PlayerController)
111 Вызывает PlayerController->InitInputSystem()
114 Записывает в InputSubsystem значение TStrongObjectPtr<UTestEnhancedInputSubsystem>(NewObject<UTestEnhancedInputSubsystem>())
115 Вызывает InputSubsystem->Init(PlayerController)
```

<a id="sym-814796"></a>

## FCQTestPawnTestActions::PressButton

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 118 · function

```
void FCQTestPawnTestActions::PressButton(const FString & ButtonActionName)
```

Передаёт управление PerformAction с аргументами FPressButtonAction{ ButtonActionName }. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает PerformAction(FPressButtonAction{ ButtonActionName })
```

<a id="sym-814797"></a>

## FCQTestPawnTestActions::HoldAxis

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 123 · function

```
void FCQTestPawnTestActions::HoldAxis(const FString & ExampleAxisActionName,const FInputActionValue & ActionValue,FTimespan && Duration)
```

AST · строки 123–134

```
125 Вызывает PerformAction(FHoldAxisAction{ ExampleAxisActionName, ActionValue }, [this, Duration = MoveTemp(Duration)]() -> bool { if (StartTime.GetTicks() == 0) { StartTime = FDateTime::UtcNow(); } FTimespan Elapsed = FDateTime::UtcNow() - StartTime; return Elapsed >= Duration; })
```

<a id="sym-814798"></a>

## FCQTestPawnTestActions::HoldAxis::__anone0e1d59c0102

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 125 · function

```
bool FCQTestPawnTestActions::HoldAxis::__anone0e1d59c0102()
```

Лямбда AST · строки 125–133

```
125 Захват лямбды — [this, Duration = MoveTemp(Duration)]
126 Если (StartTime.GetTicks() == 0)
128   Записывает в StartTime значение FDateTime::UtcNow()
131 Объявляет — FTimespan Elapsed = FDateTime::UtcNow() - StartTime;
132 Возвращает Elapsed >= Duration
```

<a id="sym-814799"></a>

## FCQTestPawnTestActions::IsTriggered

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 136 · function

```
bool FCQTestPawnTestActions::IsTriggered(const FString & InputActionName)
```

Возвращает результат InputSubsystemHelper->ActionExpectedEvent с аргументами InputActionName, ETriggerEvent::Triggered. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает InputSubsystemHelper->ActionExpectedEvent(InputActionName, ETriggerEvent::Triggered)
```

<a id="sym-814800"></a>

## FCQTestPawnTestActions::IsCompleted

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.cpp, строка 141 · function

```
bool FCQTestPawnTestActions::IsCompleted(const FString & InputActionName)
```

Возвращает результат InputSubsystemHelper->ActionExpectedEvent с аргументами InputActionName, ETriggerEvent::Completed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает InputSubsystemHelper->ActionExpectedEvent(InputActionName, ETriggerEvent::Completed)
```

<a id="sym-814801"></a>

## FPressButtonAction::FPressButtonAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 22 · function

```
FPressButtonAction::FPressButtonAction(const FString & ButtonName)
```

AST · строки 22–26

```
24 Записывает в InputActionName значение ButtonName
25 Записывает в InputActionValue значение FInputActionValue(true)
```

<a id="sym-814802"></a>

## FHoldAxisAction::FHoldAxisAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 32 · function

```
FHoldAxisAction::FHoldAxisAction(const FString & AxisName,const FInputActionValue & ActionValue)
```

AST · строки 32–36

```
34 Записывает в InputActionName значение AxisName
35 Записывает в InputActionValue значение ActionValue
```

<a id="sym-814803"></a>

## UTestEnhancedInputSubsystem::Init

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 49 · prototype

```
void UTestEnhancedInputSubsystem::Init(APlayerController * InPlayerController)
```

[Разбор связанной реализации](symbols-0815.md#sym-814789)

<a id="sym-814804"></a>

## UTestEnhancedInputSubsystem::GetPlayerInput

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 50 · function

```
UEnhancedPlayerInput * UTestEnhancedInputSubsystem::GetPlayerInput() const
```

AST · строки 50–50

```
50 Возвращает PlayerInput
```

<a id="sym-814805"></a>

## UTestEnhancedInputSubsystem::MappingListener

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 53 · prototype

```
void UTestEnhancedInputSubsystem::MappingListener(const FInputActionInstance & Instance)
```

[Разбор связанной реализации](symbols-0815.md#sym-814790)

Комментарий исходника

```
Records delegate triggering result, allowing tests to validate that they fired correctly
```

<a id="sym-814806"></a>

## UTestEnhancedInputSubsystem::GetEventForAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 55 · prototype

```
ETriggerEvent * UTestEnhancedInputSubsystem::GetEventForAction(const FString & InputActionName)
```

[Разбор связанной реализации](symbols-0815.md#sym-814791)

<a id="sym-814807"></a>

## UTestEnhancedInputSubsystem::GetContinuouslyInjectedInputs

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 58 · function

```
TMap<TObjectPtr<const UInputAction>,FInjectedInput> & UTestEnhancedInputSubsystem::GetContinuouslyInjectedInputs()
```

Границы Ctags · строки 58–58

```
58 Возвращает ContinuouslyInjectedInputs
```

<a id="sym-814808"></a>

## UTestEnhancedInputSubsystem::SetupTestBindings

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 65 · prototype

```
void UTestEnhancedInputSubsystem::SetupTestBindings()
```

[Разбор связанной реализации](symbols-0815.md#sym-814792)

<a id="sym-814809"></a>

## UTestEnhancedInputSubsystem::BindInputAction

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 66 · prototype

```
void UTestEnhancedInputSubsystem::BindInputAction(const FString & InputActionName,EInputActionValueType InputActionValueType,const TArray<FKey> & Keys)
```

[Разбор связанной реализации](symbols-0815.md#sym-814793)

<a id="sym-814810"></a>

## FCQTestInputSubsystemHelper::FCQTestInputSubsystemHelper

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 78 · function

```
FCQTestInputSubsystemHelper::FCQTestInputSubsystemHelper(APawn * InPawn)
```

AST · строки 78–81

```
78 Инициализирует — : Pawn(InPawn)
80 Вызывает InitializePlayerControllerInput()
```

<a id="sym-814811"></a>

## FCQTestInputSubsystemHelper::ActionExpectedEvent

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 83 · prototype

```
bool FCQTestInputSubsystemHelper::ActionExpectedEvent(const FString & InputActionName,ETriggerEvent ExpectedTriggerEvent)
```

[Разбор связанной реализации](symbols-0815.md#sym-814794)

<a id="sym-814812"></a>

## FCQTestInputSubsystemHelper::InitializePlayerControllerInput

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 89 · prototype

```
void FCQTestInputSubsystemHelper::InitializePlayerControllerInput()
```

[Разбор связанной реализации](symbols-0815.md#sym-814795)

<a id="sym-814813"></a>

## FCQTestPawnTestActions::FCQTestPawnTestActions

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 101 · function

```
FCQTestPawnTestActions::FCQTestPawnTestActions(APawn * Pawn)
```

AST · строки 101–104

```
101 Инициализирует — : FInputTestActions(Pawn)
103 Записывает в InputSubsystemHelper значение MakeUnique<FCQTestInputSubsystemHelper>(Pawn)
```

<a id="sym-814814"></a>

## FCQTestPawnTestActions::PressButton

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 106 · prototype

```
void FCQTestPawnTestActions::PressButton(const FString & ButtonActionName)
```

[Разбор связанной реализации](symbols-0815.md#sym-814796)

<a id="sym-814815"></a>

## FCQTestPawnTestActions::HoldAxis

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 107 · prototype

```
void FCQTestPawnTestActions::HoldAxis(const FString & ExampleAxisActionName,const FInputActionValue & ActionValue,FTimespan && Duration)
```

[Разбор связанной реализации](symbols-0815.md#sym-814797)

<a id="sym-814816"></a>

## FCQTestPawnTestActions::IsTriggered

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 108 · prototype

```
bool FCQTestPawnTestActions::IsTriggered(const FString & InputActionName)
```

[Разбор связанной реализации](symbols-0815.md#sym-814799)

<a id="sym-814817"></a>

## FCQTestPawnTestActions::IsCompleted

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/CQTestInputTestHelper.h, строка 109 · prototype

```
bool FCQTestPawnTestActions::IsCompleted(const FString & InputActionName)
```

[Разбор связанной реализации](symbols-0815.md#sym-814800)

<a id="sym-814818"></a>

## BEFORE_EACH

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 21 · function

```
BEFORE_EACH()
```

AST · строки 21–29

```
22 Записывает в Spawner значение FMapTestSpawner::CreateFromTempLevel(TestCommandBuilder)
23 Вызывает ASSERT_THAT(IsNotNull(Spawner))
25 Вызывает Spawner->AddWaitUntilLoadedCommand(TestRunner)
26 Вызывает TestCommandBuilder .StartWhen([this]() {return nullptr != Spawner->FindFirstPlayerPawn(); }) .Then([this]() { PawnActions = MakeUnique<FCQTestPawnTestActions>(Spawner->FindFirstPlayerPawn()); })
```

<a id="sym-814819"></a>

## BEFORE_EACH::__anon74e9660e0102

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 27 · function

```
BEFORE_EACH::__anon74e9660e0102()
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — [this]
27 Возвращает nullptr != Spawner->FindFirstPlayerPawn()
```

<a id="sym-814820"></a>

## BEFORE_EACH::__anon74e9660e0202

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 28 · function

```
BEFORE_EACH::__anon74e9660e0202()
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [this]
28 Записывает в PawnActions значение MakeUnique<FCQTestPawnTestActions>(Spawner->FindFirstPlayerPawn())
```

<a id="sym-814821"></a>

## TEST_METHOD

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 31 · function

```
TEST_METHOD(PawnAction_TestButtonPressAction)
```

AST · строки 31–37

```
33 Вызывает TestCommandBuilder .Do([this]() { PawnActions->PressButton(FCQTestInputSubsystemHelper::TestButtonActionName); }) .Then([this]() { ASSERT_THAT(IsTrue(PawnActions->IsTriggered(FCQTestInputSubsystemHelper::TestButtonActionName))); }) .Then([this]() { ASSERT_THAT(IsTrue(PawnActions->IsCompleted(FCQTestInputSubsystemHelper::TestButtonActionName))); })
```

<a id="sym-814822"></a>

## TEST_METHOD::__anon74e9660e0302

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 34 · function

```
TEST_METHOD::__anon74e9660e0302()
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Вызывает PawnActions->PressButton(FCQTestInputSubsystemHelper::TestButtonActionName)
```

<a id="sym-814823"></a>

## TEST_METHOD::__anon74e9660e0402

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 35 · function

```
TEST_METHOD::__anon74e9660e0402()
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [this]
35 Вызывает ASSERT_THAT(IsTrue(PawnActions->IsTriggered(FCQTestInputSubsystemHelper::TestButtonActionName)))
```

<a id="sym-814824"></a>

## TEST_METHOD::__anon74e9660e0502

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 36 · function

```
TEST_METHOD::__anon74e9660e0502()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Вызывает ASSERT_THAT(IsTrue(PawnActions->IsCompleted(FCQTestInputSubsystemHelper::TestButtonActionName)))
```

<a id="sym-814825"></a>

## TEST_METHOD

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 39 · function

```
TEST_METHOD(PawnAction_TestHoldAxisAction)
```

AST · строки 39–46

```
41 Вызывает TestCommandBuilder .Do([this]() { PawnActions->HoldAxis(FCQTestInputSubsystemHelper::TestAxisActionName, FInputActionValue(1.0f), FTimespan::FromMilliseconds(500)); }) .Then([this]() { ASSERT_THAT(IsTrue(PawnActions->IsTriggered(FCQTestInputSubsystemHelper::TestAxisActionName))); }) .Then([this]() { ASSERT_THAT(IsFalse(PawnActions->IsCompleted(FCQTestInputSubsystemHelper::TestAxisActionName))); }) .Until([this]() { return PawnActions->IsCompleted(FCQTestInputSubsystemHelper::TestAxisActionName); })
```

<a id="sym-814826"></a>

## TEST_METHOD::__anon74e9660e0602

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 42 · function

```
TEST_METHOD::__anon74e9660e0602()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [this]
42 Вызывает PawnActions->HoldAxis(FCQTestInputSubsystemHelper::TestAxisActionName, FInputActionValue(1.0f), FTimespan::FromMilliseconds(500))
```

<a id="sym-814827"></a>

## TEST_METHOD::__anon74e9660e0702

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 43 · function

```
TEST_METHOD::__anon74e9660e0702()
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [this]
43 Вызывает ASSERT_THAT(IsTrue(PawnActions->IsTriggered(FCQTestInputSubsystemHelper::TestAxisActionName)))
```

<a id="sym-814828"></a>

## TEST_METHOD::__anon74e9660e0802

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 44 · function

```
TEST_METHOD::__anon74e9660e0802()
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Вызывает ASSERT_THAT(IsFalse(PawnActions->IsCompleted(FCQTestInputSubsystemHelper::TestAxisActionName)))
```

<a id="sym-814829"></a>

## TEST_METHOD::__anon74e9660e0902

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 45 · function

```
TEST_METHOD::__anon74e9660e0902()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Возвращает PawnActions->IsCompleted(FCQTestInputSubsystemHelper::TestAxisActionName)
```

<a id="sym-814830"></a>

## TEST_METHOD

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 48 · function

```
TEST_METHOD(PawnAction_CanClearActiveActions)
```

AST · строки 48–55

```
50 Вызывает TestCommandBuilder .Do([this]() { PawnActions->HoldAxis(FCQTestInputSubsystemHelper::TestAxisActionName, FInputActionValue(1.0f), FTimespan::FromSeconds(30)); }) .Then([this]() { ASSERT_THAT(IsTrue(PawnActions->HasActiveActions())); }) .Then([this]() { PawnActions->StopAllActions(); }) .Then([this]() { ASSERT_THAT(IsFalse(PawnActions->HasActiveActions())); })
```

<a id="sym-814831"></a>

## TEST_METHOD::__anon74e9660e0a02

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 51 · function

```
TEST_METHOD::__anon74e9660e0a02()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Вызывает PawnActions->HoldAxis(FCQTestInputSubsystemHelper::TestAxisActionName, FInputActionValue(1.0f), FTimespan::FromSeconds(30))
```

<a id="sym-814832"></a>

## TEST_METHOD::__anon74e9660e0b02

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 52 · function

```
TEST_METHOD::__anon74e9660e0b02()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [this]
52 Вызывает ASSERT_THAT(IsTrue(PawnActions->HasActiveActions()))
```

<a id="sym-814833"></a>

## TEST_METHOD::__anon74e9660e0c02

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 53 · function

```
TEST_METHOD::__anon74e9660e0c02()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Вызывает PawnActions->StopAllActions()
```

<a id="sym-814834"></a>

## TEST_METHOD::__anon74e9660e0d02

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/Private/Components/InputActionTests.cpp, строка 54 · function

```
TEST_METHOD::__anon74e9660e0d02()
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Вызывает ASSERT_THAT(IsFalse(PawnActions->HasActiveActions()))
```

<a id="sym-814835"></a>

## AIrisTestReplicatedActor::AIrisTestReplicatedActor

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/CQTestObjects.cpp, строка 10 · function

```
AIrisTestReplicatedActor::AIrisTestReplicatedActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer) , ReplicatedInt(0)
14 Записывает в bReplicates значение true
15 Записывает в bAlwaysRelevant значение true
```

<a id="sym-814836"></a>

## AIrisTestReplicatedActor::GetLifetimeReplicatedProps

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/CQTestObjects.cpp, строка 18 · function

```
void AIrisTestReplicatedActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 18–22

```
20 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
21 Вызывает DOREPLIFETIME(AIrisTestReplicatedActor, ReplicatedInt)
```

<a id="sym-814837"></a>

## AIrisTestReplicatedActor::AIrisTestReplicatedActor

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/CQTestObjects.h, строка 38 · prototype

```
AIrisTestReplicatedActor::AIrisTestReplicatedActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0815.md#sym-814835)

<a id="sym-814838"></a>

## AIrisTestReplicatedActor::GetLifetimeReplicatedProps

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/CQTestObjects.h, строка 40 · prototype

```
void AIrisTestReplicatedActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0815.md#sym-814836)

<a id="sym-814839"></a>

## BEFORE_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 28 · function

```
BEFORE_ALL()
```

AST · строки 28–32

```
30 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
31 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("1"))
```

<a id="sym-814840"></a>

## BEFORE_EACH

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 34 · function

```
BEFORE_EACH()
```

AST · строки 34–41

```
36 Вызывает FNetworkComponentBuilder<DerivedState>() .WithClients(3) .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(AGameModeBase::StaticClass()) .Build(Network)
```

<a id="sym-814841"></a>

## AFTER_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 43 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814842"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 48 · function

```
TEST_METHOD(Network_WithMultipleSteps_TriggersStepsInOrder)
```

AST · строки 48–55

```
50 Вызывает Network .ThenServer([this](DerivedState&) { ASSERT_THAT(AreEqual(0, SharedNumber++)); }) .ThenClient(0, [this](DerivedState&) { ASSERT_THAT(AreEqual(1, SharedNumber++)); }) .ThenServer([this](DerivedState&) { ASSERT_THAT(AreEqual(2, SharedNumber++)); }) .Then([this]() { ASSERT_THAT(AreEqual(3, SharedNumber++)); })
```

<a id="sym-814843"></a>

## TEST_METHOD::__anon2f83609c0102

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 51 · function

```
TEST_METHOD::__anon2f83609c0102(DerivedState&)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Вызывает ASSERT_THAT(AreEqual(0, SharedNumber++))
```

<a id="sym-814844"></a>

## TEST_METHOD::__anon2f83609c0202

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 52 · function

```
TEST_METHOD::__anon2f83609c0202(DerivedState&)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [this]
52 Вызывает ASSERT_THAT(AreEqual(1, SharedNumber++))
```

<a id="sym-814845"></a>

## TEST_METHOD::__anon2f83609c0302

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 53 · function

```
TEST_METHOD::__anon2f83609c0302(DerivedState&)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Вызывает ASSERT_THAT(AreEqual(2, SharedNumber++))
```

<a id="sym-814846"></a>

## TEST_METHOD::__anon2f83609c0402

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 54 · function

```
TEST_METHOD::__anon2f83609c0402()
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Вызывает ASSERT_THAT(AreEqual(3, SharedNumber++))
```

<a id="sym-814847"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 57 · function

```
TEST_METHOD(Network_WithServerCommands_RetainsStateBetweenCalls)
```

AST · строки 57–62

```
59 Вызывает Network .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(0, State.IndependentNumber++)); }) .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(1, State.IndependentNumber++)); })
```

<a id="sym-814848"></a>

## TEST_METHOD::__anon2f83609c0502

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 60 · function

```
TEST_METHOD::__anon2f83609c0502(DerivedState& State)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Вызывает ASSERT_THAT(AreEqual(0, State.IndependentNumber++))
```

<a id="sym-814849"></a>

## TEST_METHOD::__anon2f83609c0602

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 61 · function

```
TEST_METHOD::__anon2f83609c0602(DerivedState& State)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Вызывает ASSERT_THAT(AreEqual(1, State.IndependentNumber++))
```

<a id="sym-814850"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 64 · function

```
TEST_METHOD(Network_WithClientCommands_RetainsStateBetweenCalls)
```

AST · строки 64–69

```
66 Вызывает Network .ThenClient(0, [this](DerivedState& State) { ASSERT_THAT(AreEqual(0, State.IndependentNumber++)); }) .ThenClient(0, [this](DerivedState& State) { ASSERT_THAT(AreEqual(1, State.IndependentNumber++)); })
```

<a id="sym-814851"></a>

## TEST_METHOD::__anon2f83609c0702

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 67 · function

```
TEST_METHOD::__anon2f83609c0702(DerivedState& State)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Вызывает ASSERT_THAT(AreEqual(0, State.IndependentNumber++))
```

<a id="sym-814852"></a>

## TEST_METHOD::__anon2f83609c0802

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 68 · function

```
TEST_METHOD::__anon2f83609c0802(DerivedState& State)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Вызывает ASSERT_THAT(AreEqual(1, State.IndependentNumber++))
```

<a id="sym-814853"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 71 · function

```
TEST_METHOD(Network_WithClientAndServerCommands_DoNotShareState)
```

AST · строки 71–76

```
73 Вызывает Network .ThenServer([this](DerivedState& State) { State.IndependentNumber++; }) .ThenClient(0, [this](DerivedState& State) { ASSERT_THAT(AreEqual(0, State.IndependentNumber)); })
```

<a id="sym-814854"></a>

## TEST_METHOD::__anon2f83609c0902

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 74 · function

```
TEST_METHOD::__anon2f83609c0902(DerivedState& State)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Операция — State.IndependentNumber++
```

<a id="sym-814855"></a>

## TEST_METHOD::__anon2f83609c0a02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 75 · function

```
TEST_METHOD::__anon2f83609c0a02(DerivedState& State)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [this]
75 Вызывает ASSERT_THAT(AreEqual(0, State.IndependentNumber))
```

<a id="sym-814856"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 78 · function

```
TEST_METHOD(Network_WithMultipleClients_DoNotShareState)
```

AST · строки 78–83

```
80 Вызывает Network .ThenClients([this](DerivedState& State) { State.IndependentNumber = State.ClientIndex; }) .ThenClients([this](DerivedState& State) { ASSERT_THAT(AreEqual(State.ClientIndex, State.IndependentNumber)); })
```

<a id="sym-814857"></a>

## TEST_METHOD::__anon2f83609c0b02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 81 · function

```
TEST_METHOD::__anon2f83609c0b02(DerivedState& State)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [this]
81 Записывает в State.IndependentNumber значение State.ClientIndex
```

<a id="sym-814858"></a>

## TEST_METHOD::__anon2f83609c0c02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 82 · function

```
TEST_METHOD::__anon2f83609c0c02(DerivedState& State)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [this]
82 Вызывает ASSERT_THAT(AreEqual(State.ClientIndex, State.IndependentNumber))
```

<a id="sym-814859"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 85 · function

```
TEST_METHOD(Network_WithTickingServerCommand_TicksUntilDone)
```

AST · строки 85–90

```
87 Вызывает Network .UntilServer([this](DerivedState& State) { return ++State.IndependentNumber > 4; }) .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(State.IndependentNumber, 5)); })
```

<a id="sym-814860"></a>

## TEST_METHOD::__anon2f83609c0d02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 88 · function

```
TEST_METHOD::__anon2f83609c0d02(DerivedState& State)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Возвращает ++State.IndependentNumber > 4
```

<a id="sym-814861"></a>

## TEST_METHOD::__anon2f83609c0e02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 89 · function

```
TEST_METHOD::__anon2f83609c0e02(DerivedState& State)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this]
89 Вызывает ASSERT_THAT(AreEqual(State.IndependentNumber, 5))
```

<a id="sym-814862"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 92 · function

```
TEST_METHOD(Network_WithTickingClientCommands_TicksEachCommand)
```

AST · строки 92–97

```
94 Вызывает Network .UntilClients([this](DerivedState& State) { SharedNumber++; return ++State.IndependentNumber > 4; }) .Then([this]() { ASSERT_THAT(AreEqual(15, SharedNumber)); })
```

<a id="sym-814863"></a>

## TEST_METHOD::__anon2f83609c0f02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 95 · function

```
TEST_METHOD::__anon2f83609c0f02(DerivedState& State)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Операция — SharedNumber++
95 Возвращает ++State.IndependentNumber > 4
```

<a id="sym-814864"></a>

## TEST_METHOD::__anon2f83609c1002

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 96 · function

```
TEST_METHOD::__anon2f83609c1002()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Вызывает ASSERT_THAT(AreEqual(15, SharedNumber))
```

<a id="sym-814865"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 99 · function

```
TEST_METHOD(Network_WithClients_ClientConnectionsAreFilledIn)
```

AST · строки 99–110

```
101 Вызывает Network .ThenServer([this](DerivedState& State) { ASSERT_THAT(AreEqual(State.ClientCount, 3)); ASSERT_THAT(AreEqual(State.ClientConnections.Num(), 3)); for (int32 ClientIndex = 0; ClientIndex < State.ClientConnections.Num(); ++ ClientIndex) { ASSERT_THAT(IsNotNull(State.ClientConnections[ClientIndex])); } })
```

<a id="sym-814866"></a>

## TEST_METHOD::__anon2f83609c1102

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 102 · function

```
TEST_METHOD::__anon2f83609c1102(DerivedState& State)
```

Лямбда AST · строки 102–109

```
102 Захват лямбды — [this]
103 Вызывает ASSERT_THAT(AreEqual(State.ClientCount, 3))
104 Вызывает ASSERT_THAT(AreEqual(State.ClientConnections.Num(), 3))
105 Цикл — for (int32 ClientIndex = 0; ClientIndex < State.ClientConnections.Num(); ++ ClientIndex)
107   Вызывает ASSERT_THAT(IsNotNull(State.ClientConnections[ClientIndex]))
```

<a id="sym-814867"></a>

## BEFORE_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 124 · function

```
BEFORE_ALL()
```

AST · строки 124–128

```
126 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
127 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("1"))
```

<a id="sym-814868"></a>

## BEFORE_EACH

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 130 · function

```
BEFORE_EACH()
```

AST · строки 130–136

```
132 Вызывает FNetworkComponentBuilder<DerivedState>() .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(AGameModeBase::StaticClass()) .Build(Network)
```

<a id="sym-814869"></a>

## AFTER_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 138 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814870"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 143 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithReplicatedActor_ProvidesActorToClients)
```

AST · строки 143–152

```
145 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor>() .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor)); }) .ThenClients([this](DerivedState& ClientState) { ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor)); })
```

<a id="sym-814871"></a>

## TEST_METHOD::__anon2f83609c1202

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 146 · function

```
TEST_METHOD::__anon2f83609c1202(DerivedState& ServerState)
```

Лямбда AST · строки 146–148

```
146 Захват лямбды — [this]
147 Вызывает ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor))
```

<a id="sym-814872"></a>

## TEST_METHOD::__anon2f83609c1302

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 149 · function

```
TEST_METHOD::__anon2f83609c1302(DerivedState& ClientState)
```

Лямбда AST · строки 149–151

```
149 Захват лямбды — [this]
150 Вызывает ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor))
```

<a id="sym-814873"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 154 · function

```
TEST_METHOD(SpawnAndReplicateActor_ThenUpdateProperty_UpdatesPropertyOnClients)
```

AST · строки 154–163

```
156 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor>() .ThenServer(TEXT("Server Set Value"), [this](DerivedState& ServerState) { ServerState.ReplicatedActor->ReplicatedInt = ExpectedReplicatedValue; }) .UntilClients(TEXT("Clients Check Value"), [this](DerivedState& ClientState) { return ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue; })
```

<a id="sym-814874"></a>

## TEST_METHOD::__anon2f83609c1402

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 157 · function

```
TEST_METHOD::__anon2f83609c1402(DerivedState& ServerState)
```

Лямбда AST · строки 157–159

```
157 Захват лямбды — [this]
158 Записывает в ServerState.ReplicatedActor->ReplicatedInt значение ExpectedReplicatedValue
```

<a id="sym-814875"></a>

## TEST_METHOD::__anon2f83609c1502

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 160 · function

```
TEST_METHOD::__anon2f83609c1502(DerivedState& ClientState)
```

Лямбда AST · строки 160–162

```
160 Захват лямбды — [this]
161 Возвращает ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue
```

<a id="sym-814876"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 165 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithSpawnParameters_PassesParametersToSpawnedObject)
```

AST · строки 165–173

```
167 Объявляет — FActorSpawnParameters SpawnParameters;
168 Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
169 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor>(SpawnParameters) .UntilClients([SpawnParameters](DerivedState& ClientState) { return SpawnParameters.SpawnCollisionHandlingOverride == ClientState.ReplicatedActor->SpawnCollisionHandlingMethod; })
```

<a id="sym-814877"></a>

## TEST_METHOD::__anon2f83609c1602

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 170 · function

```
TEST_METHOD::__anon2f83609c1602(DerivedState& ClientState)
```

Лямбда AST · строки 170–172

```
170 Захват лямбды — [SpawnParameters]
171 Возвращает SpawnParameters.SpawnCollisionHandlingOverride == ClientState.ReplicatedActor->SpawnCollisionHandlingMethod
```

<a id="sym-814878"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 175 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithBeforeReplicates_InvokesBeforeReplicate)
```

AST · строки 175–184

```
176 Объявляет — auto BeforeReplicate = [this](AIrisTestReplicatedActor& Actor) { Actor.ReplicatedInt = ExpectedReplicatedValue; };
180 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor>(BeforeReplicate) .UntilClients([this](DerivedState& ClientState) { return ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue; })
```

<a id="sym-814879"></a>

## TEST_METHOD::__anon2f83609c1702

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 176 · function

```
TEST_METHOD::__anon2f83609c1702(AIrisTestReplicatedActor& Actor)
```

Лямбда AST · строки 176–178

```
176 Захват лямбды — [this]
177 Записывает в Actor.ReplicatedInt значение ExpectedReplicatedValue
```

<a id="sym-814880"></a>

## TEST_METHOD::__anon2f83609c1802

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 181 · function

```
TEST_METHOD::__anon2f83609c1802(DerivedState& ClientState)
```

Лямбда AST · строки 181–183

```
181 Захват лямбды — [this]
182 Возвращает ClientState.ReplicatedActor->ReplicatedInt == ExpectedReplicatedValue
```

<a id="sym-814881"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 186 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithSpawnParametersAndBeforeReplicate_UsesBoth)
```

AST · строки 186–199

```
188 Объявляет — auto BeforeReplicate = [this](AIrisTestReplicatedActor& Actor) { Actor.ReplicatedInt = ExpectedReplicatedValue; };
192 Объявляет — FActorSpawnParameters SpawnParameters;
193 Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
194 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor>(SpawnParameters, BeforeReplicate) .UntilClients([this, SpawnParameters](DerivedState& ClientState) { AIrisTestReplicatedActor& actor = *ClientState.ReplicatedActor; return SpawnParameters.SpawnCollisionHandlingOverride == actor.SpawnCollisionHandlingMethod && actor.ReplicatedInt == ExpectedReplicatedValue; })
```

<a id="sym-814882"></a>

## TEST_METHOD::__anon2f83609c1902

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 188 · function

```
TEST_METHOD::__anon2f83609c1902(AIrisTestReplicatedActor& Actor)
```

Лямбда AST · строки 188–190

```
188 Захват лямбды — [this]
189 Записывает в Actor.ReplicatedInt значение ExpectedReplicatedValue
```

<a id="sym-814883"></a>

## TEST_METHOD::__anon2f83609c1a02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 195 · function

```
TEST_METHOD::__anon2f83609c1a02(DerivedState& ClientState)
```

Лямбда AST · строки 195–198

```
195 Захват лямбды — [this, SpawnParameters]
196 Объявляет — AIrisTestReplicatedActor& actor = *ClientState.ReplicatedActor;
197 Возвращает SpawnParameters.SpawnCollisionHandlingOverride == actor.SpawnCollisionHandlingMethod && actor.ReplicatedInt == ExpectedReplicatedValue
```

<a id="sym-814884"></a>

## BEFORE_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 216 · function

```
BEFORE_ALL()
```

AST · строки 216–220

```
218 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
219 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("1"))
```

<a id="sym-814885"></a>

## BEFORE_EACH

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 222 · function

```
BEFORE_EACH()
```

AST · строки 222–227

```
224 Вызывает FNetworkComponentBuilder<DerivedState>() .WithClients(1) .Build(Network)
```

<a id="sym-814886"></a>

## AFTER_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 229 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814887"></a>

## MakeSetInt

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 234 · function

```
auto MakeSetInt(int32 Value)
```

AST · строки 234–239

```
236 Возвращает [Value](AIrisTestReplicatedActor& Actor) { Actor.ReplicatedInt = Value; }
```

<a id="sym-814888"></a>

## MakeSetInt::__anon2f83609c1b02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 236 · function

```
MakeSetInt::__anon2f83609c1b02(AIrisTestReplicatedActor& Actor)
```

Лямбда AST · строки 236–238

```
236 Захват лямбды — [Value]
237 Записывает в Actor.ReplicatedInt значение Value
```

<a id="sym-814889"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 241 · function

```
TEST_METHOD(SpawnAndReplicateActor_WithMultipleActors_ReplicatesBoth)
```

AST · строки 241–253

```
243 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor1>(MakeSetInt(Actor1ExpectedReplicatedValue)) .SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor2>(MakeSetInt(Actor2ExpectedReplicatedValue)) .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt)); }) .ThenClients([this](DerivedState& ClientState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt)); })
```

<a id="sym-814890"></a>

## TEST_METHOD::__anon2f83609c1c02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 245 · function

```
TEST_METHOD::__anon2f83609c1c02(DerivedState& ServerState)
```

Лямбда AST · строки 245–248

```
245 Захват лямбды — [this]
246 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt))
247 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814891"></a>

## TEST_METHOD::__anon2f83609c1d02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 249 · function

```
TEST_METHOD::__anon2f83609c1d02(DerivedState& ClientState)
```

Лямбда AST · строки 249–252

```
249 Захват лямбды — [this]
250 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt))
251 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814892"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 255 · function

```
TEST_METHOD(SpawnAndReplicate_WithLateJoin_ReplicatesBoth)
```

AST · строки 255–268

```
257 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor1>(MakeSetInt(42)) .SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor2>(MakeSetInt(24)) .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt)); }) .ThenClientJoins() .ThenClients([this](DerivedState& ClientState) { ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt)); ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt)); })
```

<a id="sym-814893"></a>

## TEST_METHOD::__anon2f83609c1e02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 259 · function

```
TEST_METHOD::__anon2f83609c1e02(DerivedState& ServerState)
```

Лямбда AST · строки 259–262

```
259 Захват лямбды — [this]
260 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ServerState.ReplicatedActor1->ReplicatedInt))
261 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ServerState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814894"></a>

## TEST_METHOD::__anon2f83609c1f02

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 264 · function

```
TEST_METHOD::__anon2f83609c1f02(DerivedState& ClientState)
```

Лямбда AST · строки 264–267

```
264 Захват лямбды — [this]
265 Вызывает ASSERT_THAT(AreEqual(Actor1ExpectedReplicatedValue, ClientState.ReplicatedActor1->ReplicatedInt))
266 Вызывает ASSERT_THAT(AreEqual(Actor2ExpectedReplicatedValue, ClientState.ReplicatedActor2->ReplicatedInt))
```

<a id="sym-814895"></a>

## BEFORE_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 281 · function

```
BEFORE_ALL()
```

AST · строки 281–285

```
283 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
284 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("1"))
```

<a id="sym-814896"></a>

## BEFORE_EACH

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 287 · function

```
BEFORE_EACH()
```

AST · строки 287–294

```
289 Вызывает FNetworkComponentBuilder<DerivedState>() .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(AGameModeBase::StaticClass()) .WithClients(1) .Build(Network)
```

<a id="sym-814897"></a>

## AFTER_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 296 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814898"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 301 · function

```
TEST_METHOD(ThenClientJoins_AfterStart_AddsClient)
```

AST · строки 301–315

```
303 Вызывает Network.ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(ServerState.ClientCount, 1)); }) .ThenClientJoins() .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(AreEqual(ServerState.ClientCount, 2)); ASSERT_THAT(AreEqual(ServerState.ClientConnections.Num(), 2)); for (int32 ClientIndex = 0; ClientIndex < ServerState.ClientConnections.Num(); ++ClientIndex) { ASSERT_THAT(IsNotNull(ServerState.ClientConnections[ClientIndex])); } })
```

<a id="sym-814899"></a>

## TEST_METHOD::__anon2f83609c2002

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 303 · function

```
TEST_METHOD::__anon2f83609c2002(DerivedState& ServerState)
```

Лямбда AST · строки 303–305

```
303 Захват лямбды — [this]
304 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientCount, 1))
```

<a id="sym-814900"></a>

## TEST_METHOD::__anon2f83609c2102

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 307 · function

```
TEST_METHOD::__anon2f83609c2102(DerivedState& ServerState)
```

Лямбда AST · строки 307–314

```
307 Захват лямбды — [this]
308 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientCount, 2))
309 Вызывает ASSERT_THAT(AreEqual(ServerState.ClientConnections.Num(), 2))
310 Цикл — for (int32 ClientIndex = 0; ClientIndex < ServerState.ClientConnections.Num(); ++ClientIndex)
312   Вызывает ASSERT_THAT(IsNotNull(ServerState.ClientConnections[ClientIndex]))
```

<a id="sym-814901"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 317 · function

```
TEST_METHOD(ThenClientJoins_AfterStart_ReplicatesState)
```

AST · строки 317–330

```
319 Вызывает Network.SpawnAndReplicate<AIrisTestReplicatedActor, &DerivedState::ReplicatedActor>() .ThenServer([this](DerivedState& ServerState) { ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor)); }) .ThenClient(0, [this](DerivedState& ClientState) { ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor)); }) .ThenClientJoins() .ThenClient(1, [this](DerivedState& ClientState) { ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor)); })
```

<a id="sym-814902"></a>

## TEST_METHOD::__anon2f83609c2202

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 320 · function

```
TEST_METHOD::__anon2f83609c2202(DerivedState& ServerState)
```

Лямбда AST · строки 320–322

```
320 Захват лямбды — [this]
321 Вызывает ASSERT_THAT(IsNotNull(ServerState.ReplicatedActor))
```

<a id="sym-814903"></a>

## TEST_METHOD::__anon2f83609c2302

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 323 · function

```
TEST_METHOD::__anon2f83609c2302(DerivedState& ClientState)
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — [this]
324 Вызывает ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor))
```

<a id="sym-814904"></a>

## TEST_METHOD::__anon2f83609c2402

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 327 · function

```
TEST_METHOD::__anon2f83609c2402(DerivedState& ClientState)
```

Лямбда AST · строки 327–329

```
327 Захват лямбды — [this]
328 Вызывает ASSERT_THAT(IsNotNull(ClientState.ReplicatedActor))
```

<a id="sym-814905"></a>

## BEFORE_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 340 · function

```
BEFORE_ALL()
```

AST · строки 340–344

```
342 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
343 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("1"))
```

<a id="sym-814906"></a>

## BEFORE_EACH

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 346 · function

```
BEFORE_EACH()
```

AST · строки 346–352

```
348 Вызывает FNetworkComponentBuilder() .WithGameInstanceClass(FSoftClassPath(UIrisTestGameInstanceClass::StaticClass())) .WithGameMode(AGameModeBase::StaticClass()) .Build(Network)
```

<a id="sym-814907"></a>

## AFTER_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 354 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 354–357

```
356 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814908"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 359 · function

```
TEST_METHOD(NetworkComponent_WithGameInstanceClass_BuildsNetworkWithProvidedGameInstance)
```

AST · строки 359–366

```
361 Вызывает Network.ThenServer([this](FBasePIENetworkComponentState& ServerState) { UIrisTestGameInstanceClass* GameInstance = Cast<UIrisTestGameInstanceClass>(ServerState.World->GetGameInstance()); ASSERT_THAT(IsNotNull(GameInstance)); ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameInstance->TestValue)); })
```

<a id="sym-814909"></a>

## TEST_METHOD::__anon2f83609c2502

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 361 · function

```
TEST_METHOD::__anon2f83609c2502(FBasePIENetworkComponentState& ServerState)
```

Лямбда AST · строки 361–365

```
361 Захват лямбды — [this]
362 Объявляет — UIrisTestGameInstanceClass* GameInstance = Cast<UIrisTestGameInstanceClass>(ServerState.World->GetGameInstance());
363 Вызывает ASSERT_THAT(IsNotNull(GameInstance))
364 Вызывает ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameInstance->TestValue))
```

<a id="sym-814910"></a>

## BEFORE_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 376 · function

```
BEFORE_ALL()
```

AST · строки 376–380

```
378 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
379 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("1"))
```

<a id="sym-814911"></a>

## BEFORE_EACH

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 382 · function

```
BEFORE_EACH()
```

AST · строки 382–388

```
384 Вызывает FNetworkComponentBuilder() .WithGameInstanceClass(UGameInstance::StaticClass()) .WithGameMode(AIrisTestGameMode::StaticClass()) .Build(Network)
```

<a id="sym-814912"></a>

## AFTER_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 390 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–393

```
392 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814913"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 395 · function

```
TEST_METHOD(NetworkComponent_WithGameMode_BuildsNetworkWithProvidedGameMode)
```

AST · строки 395–402

```
397 Вызывает Network.ThenServer([this](FBasePIENetworkComponentState& ServerState) { AIrisTestGameMode* GameMode = Cast<AIrisTestGameMode>(ServerState.World->GetAuthGameMode()); ASSERT_THAT(IsNotNull(GameMode)); ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameMode->TestValue)); })
```

<a id="sym-814914"></a>

## TEST_METHOD::__anon2f83609c2602

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 397 · function

```
TEST_METHOD::__anon2f83609c2602(FBasePIENetworkComponentState& ServerState)
```

Лямбда AST · строки 397–401

```
397 Захват лямбды — [this]
398 Объявляет — AIrisTestGameMode* GameMode = Cast<AIrisTestGameMode>(ServerState.World->GetAuthGameMode());
399 Вызывает ASSERT_THAT(IsNotNull(GameMode))
400 Вызывает ASSERT_THAT(AreEqual(ExpectedReplicatedValue, GameMode->TestValue))
```

<a id="sym-814915"></a>

## BEFORE_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 410 · function

```
BEFORE_ALL()
```

AST · строки 410–414

```
412 Записывает в TestEnvironment значение FScopedTestEnvironment::Get()
413 Вызывает TestEnvironment->SetConsoleVariableValue(TEXT("net.Iris.UseIrisReplication"), TEXT("1"))
```

<a id="sym-814916"></a>

## AFTER_EACH

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 416 · function

```
AFTER_EACH()
```

AST · строки 416–431

```
418 Объявляет — const FString ExpectedError = TEXT("Failed to initialize Network Component");
420 Объявляет — FAutomationTestExecutionInfo TestInfo;
421 Вызывает TestRunner->GetExecutionInfo(TestInfo)
423 Вызывает TestInfo.RemoveAllEvents([&ExpectedError](FAutomationEvent& event) { return event.Message.Contains(ExpectedError); })
427 Если (TestInfo.GetErrorTotal() == 0)
429   Вызывает TestRunner->ClearExecutionInfo()
```

<a id="sym-814917"></a>

## AFTER_EACH::__anon2f83609c2702

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 423 · function

```
AFTER_EACH::__anon2f83609c2702(FAutomationEvent& event)
```

Лямбда AST · строки 423–425

```
423 Захват лямбды — [&ExpectedError]
424 Возвращает event.Message.Contains(ExpectedError)
```

<a id="sym-814918"></a>

## AFTER_ALL

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 433 · function

```
AFTER_ALL()
```

Выполняет присваивание TestEnvironment из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–436

```
435 Записывает в TestEnvironment значение nullptr
```

<a id="sym-814919"></a>

## TEST_METHOD

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 438 · function

```
TEST_METHOD(NetworkComponent_WithoutUsingBuilder_AddsErrorAndDoesNotCrash)
```

AST · строки 438–441

```
440 Вызывает Network.ThenServer([this](FBasePIENetworkComponentState&) { Assert.Fail("Unexpected Error"); })
```

<a id="sym-814920"></a>

## TEST_METHOD::__anon2f83609c2802

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/Private/Iris/PIENetworkComponentTests.cpp, строка 440 · function

```
TEST_METHOD::__anon2f83609c2802(FBasePIENetworkComponentState&)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Вызывает Assert.Fail("Unexpected Error")
```

<a id="sym-814921"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 34 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FEditorUtilityTestEventSignature)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FEditorUtilityTestEventSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-814922"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 35 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FEditorUtilityTestFinishedSignature,EEditorUtilityTestResult,TestState)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FEditorUtilityTestFinishedSignature,EEditorUtilityTestResult,TestState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-814923"></a>

## UEditorUtilityTest::Run

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 79 · prototype

```
void UEditorUtilityTest::Run()
```

[Разбор связанной реализации](symbols-0815.md#sym-814955)

Комментарий исходника

```
Blueprint Utility Editor entry point
```

<a id="sym-814924"></a>

## UEditorUtilityTest::PrepareTest

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 83 · prototype

```
void UEditorUtilityTest::PrepareTest()
```

Явное объявление · строки 83–83

```
83 Событие UEditorUtilityTest::PrepareTest допускает переопределение в Blueprint. Нативная точка реализации — PrepareTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0815.md#sym-814956)

<a id="sym-814925"></a>

## UEditorUtilityTest::FinishPrepareTest

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 87 · prototype

```
void UEditorUtilityTest::FinishPrepareTest()
```

[Разбор связанной реализации](symbols-0815.md#sym-814957)

Комментарий исходника

```
Tell the blueprint VM to start the test (to use at the end of Prepare Test event).
```

<a id="sym-814926"></a>

## UEditorUtilityTest::StartTest

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 91 · prototype

```
void UEditorUtilityTest::StartTest()
```

Явное объявление · строки 91–91

```
91 Событие UEditorUtilityTest::StartTest допускает переопределение в Blueprint. Нативная точка реализации — StartTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0815.md#sym-814958)

<a id="sym-814927"></a>

## UEditorUtilityTest::FinishTest

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 95 · prototype

```
void UEditorUtilityTest::FinishTest(EEditorUtilityTestResult TestState,const FString & Message)
```

[Разбор связанной реализации](symbols-0815.md#sym-814959)

Комментарий исходника

```
Tell the VM the test is finished with specify state.
```

<a id="sym-814928"></a>

## UEditorUtilityTest::ReceiveFinishedTest

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 99 · prototype

```
void UEditorUtilityTest::ReceiveFinishedTest(EEditorUtilityTestResult TestState,EEditorUtilityTestResult & FinalState)
```

Явное объявление · строки 99–99

```
99 Объявляет событие UEditorUtilityTest::ReceiveFinishedTest для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-814929"></a>

## UEditorUtilityTest::AddError

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 103 · prototype

```
void UEditorUtilityTest::AddError(const FString & Message)
```

[Разбор связанной реализации](symbols-0815.md#sym-814963)

Комментарий исходника

```
Add Error
```

<a id="sym-814930"></a>

## UEditorUtilityTest::AddWarning

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 107 · prototype

```
void UEditorUtilityTest::AddWarning(const FString & Message)
```

[Разбор связанной реализации](symbols-0815.md#sym-814964)

Комментарий исходника

```
Add Warning
```

<a id="sym-814931"></a>

## UEditorUtilityTest::AddInfo

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 111 · prototype

```
void UEditorUtilityTest::AddInfo(const FString & Message)
```

[Разбор связанной реализации](symbols-0815.md#sym-814965)

Комментарий исходника

```
Add Info
```

<a id="sym-814932"></a>

## UEditorUtilityTest::ExpectTrue

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 115 · prototype

```
void UEditorUtilityTest::ExpectTrue(bool Condition,const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0815.md#sym-814966)

Комментарий исходника

```
Add error if expected condition is false
```

<a id="sym-814933"></a>

## UEditorUtilityTest::ExpectFalse

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 119 · prototype

```
void UEditorUtilityTest::ExpectFalse(bool Condition,const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0815.md#sym-814967)

Комментарий исходника

```
Add error if expected condition is true
```

<a id="sym-814934"></a>

## UEditorUtilityTest::Tick

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 121 · prototype

```
bool UEditorUtilityTest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0815.md#sym-814962)

<a id="sym-814935"></a>

## UEditorUtilityTest::GetState

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 137 · prototype

```
EEditorUtilityTestResult UEditorUtilityTest::GetState()
```

[Разбор связанной реализации](symbols-0815.md#sym-814960)

Комментарий исходника

```
Get test state
```

<a id="sym-814936"></a>

## UEditorUtilityTest::IsRunning

Plugins/Tests/EditorTests/Source/EditorTests/Classes/EditorUtilityTest.h, строка 141 · prototype

```
bool UEditorUtilityTest::IsRunning()
```

[Разбор связанной реализации](symbols-0815.md#sym-814961)

Комментарий исходника

```
Is test ruuning
```

<a id="sym-814937"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnimBlueprintFastPathTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-814938"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 22 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCompileAnimBlueprintLatentCommand,FString,Filename)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814939"></a>

## FCompileAnimBlueprintLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 24 · function

```
bool FCompileAnimBlueprintLatentCommand::Update()
```

AST · строки 24–41

```
26 Объявляет — UAnimBlueprint* AnimBlueprint = LoadObject<UAnimBlueprint>(nullptr, *Filename);
27 Если (AnimBlueprint != nullptr)
29   Вызывает FKismetEditorUtilities::CompileBlueprint(AnimBlueprint)
30   Если (AnimBlueprint->Status == EBlueprintStatus::BS_UpToDate)
32     Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Display, "Anim blueprint compiled successfully (%ls)", *AnimBlueprint->GetName())
34   Иначе
36     Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Error, "Anim blueprint is in an unexpected state after compiling (%ls)", *AnimBlueprint->GetName())
40 Возвращает true
```

<a id="sym-814940"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 43 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCheckFastPathLatentCommand,FCheckFastPathCommandPayload,Payload)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814941"></a>

## FCheckFastPathLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 45 · function

```
bool FCheckFastPathLatentCommand::Update()
```

AST · строки 45–109

```
47 Объявляет — UAnimBlueprint* AnimBlueprint = LoadObject<UAnimBlueprint>(nullptr, *Payload.Filename);
48 Если (AnimBlueprint != nullptr)
50   Если (AnimBlueprint->GeneratedClass)
52     Объявляет — UAnimInstance* DefaultAnimInstance = Cast<UAnimInstance>(AnimBlueprint->GeneratedClass->GetDefaultObject());
53     Объявляет — IAnimClassInterface* AnimClassInterface = Cast<IAnimClassInterface>(AnimBlueprint->GeneratedClass);
54     Если (AnimClassInterface && DefaultAnimInstance)
56       Перебор — for (const FStructPropertyPath& Property : AnimClassInterface->GetAnimNodeProperties())
58         Если (Property->Struct->IsChildOf(FAnimNode_Base::StaticStruct()) && !Property->Struct->IsChildOf(FAnimNode_Root::StaticStruct()))
60           Объявляет — FAnimNode_Base* AnimNode = Property->ContainerPtrToValuePtr<FAnimNode_Base>(DefaultAnimInstance);
61           Если (AnimNode)
63             Если (AnimNode->GetEvaluateGraphExposedInputs().GetHandlerStruct() == FAnimNodeExposedValueHandler_PropertyAccess::StaticStruct())
65               Объявляет — const FAnimNodeExposedValueHandler_PropertyAccess* Handler = static_cast<const FAnimNodeExposedValueHandler_PropertyAccess*>(AnimNode->GetEvaluateGraphExposedInputs().GetHandler());
67               Если (Payload.bCheckEnabled)
69                 Если (Handler->BoundFunction != NAME_None)
71                   Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Error, "Found blueprint VM call (%ls) in fast-path Anim Blueprint (%ls)", *Handler->BoundFunction.ToString(), *AnimBlueprint->GetName())
73                 Перебор — for (const FExposedValueCopyRecord& CopyRecord : Handler->CopyRecords)
75                   Если (CopyRecord.CopyIndex == INDEX_NONE)
77                     Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Error, "Anim blueprint has an invalid copy index (%ls)", *AnimBlueprint->GetName())
81               Иначе
83                 Если (Handler->BoundFunction == NAME_None)
85                   Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Error, "No function bound for node evaluation (%ls)", *AnimBlueprint->GetName())
87                 Если (Handler->CopyRecords.Num() > 0)
89                   Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Error, "Found copy records in non-fast-path node evaluator (%ls)", *AnimBlueprint->GetName())
97     Иначе
99       Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Error, "Anim blueprint has an invalid generated class or CDO (%ls)", *AnimBlueprint->GetName())
102   Иначе
104     Вызывает UE_LOGF(LogAnimBlueprintFastPathTests, Error, "Anim blueprint has no generated class (%ls)", *AnimBlueprint->GetName())
108 Возвращает true
```

<a id="sym-814942"></a>

## FVerifyFastPathTest::GetTests

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 113 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FVerifyFastPathTest,"System.Engine.Animation.Verify Fast Path",(EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter))void FVerifyFastPathTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 113–138

```
115 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/SingleIntegralType.SingleIntegralType"))
116 Вызывает OutBeautifiedNames.Add(TEXT("IntegralType"))
118 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/MultiIntegralType.MultiIntegralType"))
119 Вызывает OutBeautifiedNames.Add(TEXT("MultiIntegralType"))
121 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/Struct.Struct"))
122 Вызывает OutBeautifiedNames.Add(TEXT("Struct"))
124 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/MultiStruct.MultiStruct"))
125 Вызывает OutBeautifiedNames.Add(TEXT("MultiStruct"))
127 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/SubStructBreak.SubStructBreak"))
128 Вызывает OutBeautifiedNames.Add(TEXT("SubStructBreak"))
130 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/SubStructSplit.SubStructSplit"))
131 Вызывает OutBeautifiedNames.Add(TEXT("SubStructSplit"))
133 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/NegatedBool.NegatedBool"))
134 Вызывает OutBeautifiedNames.Add(TEXT("NegatedBool"))
136 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/MultiPropertyToArray.MultiPropertyToArray"))
137 Вызывает OutBeautifiedNames.Add(TEXT("MultiPropertyToArray"))
```

<a id="sym-814943"></a>

## FVerifyFastPathTest::RunTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 140 · function

```
bool FVerifyFastPathTest::RunTest(const FString & Parameters)
```

AST · строки 140–146

```
142 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCompileAnimBlueprintLatentCommand(Parameters))
143 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckFastPathLatentCommand({ Parameters, true }))
145 Возвращает true
```

<a id="sym-814944"></a>

## FVerifyNotFastPathTest::GetTests

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 150 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FVerifyNotFastPathTest,"System.Engine.Animation.Verify Not Fast Path",(EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter))void FVerifyNotFastPathTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 150–160

```
152 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/BlueprintLogic.BlueprintLogic"))
153 Вызывает OutBeautifiedNames.Add(TEXT("BlueprintLogic"))
155 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/NativeFunctionCall.NativeFunctionCall"))
156 Вызывает OutBeautifiedNames.Add(TEXT("NativeFunctionCall"))
158 Вызывает OutTestCommands.Add(TEXT("/Game/Tests/Animation/FastPath/BlueprintFunctionCall.BlueprintFunctionCall"))
159 Вызывает OutBeautifiedNames.Add(TEXT("BlueprintFunctionCall"))
```

<a id="sym-814945"></a>

## FVerifyNotFastPathTest::RunTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/Animation/AnimationBlueprintFastPathTest.cpp, строка 162 · function

```
bool FVerifyNotFastPathTest::RunTest(const FString & Parameters)
```

AST · строки 162–168

```
164 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCompileAnimBlueprintLatentCommand(Parameters))
165 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckFastPathLatentCommand({ Parameters, false }))
167 Возвращает true
```

<a id="sym-814946"></a>

## FEditorTestsModule::StartupModule

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorTests.cpp, строка 10 · function

```
void FEditorTestsModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-814947"></a>

## FEditorTestsModule::ShutdownModule

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorTests.cpp, строка 14 · function

```
void FEditorTestsModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-814948"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorUtilityTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-814949"></a>

## FBlueprintEditorUtilitiesTestBase::FBlueprintEditorUtilitiesTestBase

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 20 · function

```
FBlueprintEditorUtilitiesTestBase::FBlueprintEditorUtilitiesTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 20–24

```
21 Инициализирует — : FAutomationTestBase(InName, bInComplexTask) , EditorUtility(nullptr)
23 Пустое тело функции.
```

<a id="sym-814950"></a>

## FBlueprintEditorUtilitiesTestBase::SetEditorUtility

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 26 · function

```
void FBlueprintEditorUtilitiesTestBase::SetEditorUtility(UEditorUtilityTest * InEditorUtility)
```

Выполняет присваивание EditorUtility из InEditorUtility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в EditorUtility значение InEditorUtility
```

<a id="sym-814951"></a>

## FBlueprintEditorUtilitiesTestBase::GetEditorUtility

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 31 · function

```
UEditorUtilityTest * FBlueprintEditorUtilitiesTestBase::GetEditorUtility()
```

AST · строки 31–34

```
33 Возвращает EditorUtility
```

<a id="sym-814952"></a>

## FBlueprintEditorUtilitiesTestBase::GetTestOpenCommand

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 36 · function

```
FString FBlueprintEditorUtilitiesTestBase::GetTestOpenCommand(const FString & BlueprintAssetPath) const
```

AST · строки 36–39

```
38 Возвращает FString::Printf(TEXT("Automate.OpenMap %s"), *BlueprintAssetPath)
```

<a id="sym-814953"></a>

## GetTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 45 · function

```
FBlueprintEditorUtilitiesTestBase * GetTest()
```

AST · строки 45–48

```
47 Возвращает static_cast<FBlueprintEditorUtilitiesTestBase*>(FAutomationTestFramework::Get().GetCurrentTest())
```

<a id="sym-814954"></a>

## UEditorUtilityTest::UEditorUtilityTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 50 · function

```
UEditorUtilityTest::UEditorUtilityTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–58

```
51 Инициализирует — : Super(ObjectInitializer) , PreparationTimeLimit(15.0f) , TimeLimit(60.0f) , State(EEditorUtilityTestResult::Invalid) , StartTime(0)
57 Записывает в TickDelegate значение FTickerDelegate::CreateUObject(this, &UEditorUtilityTest::Tick)
```

<a id="sym-814955"></a>

## UEditorUtilityTest::Run

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 60 · function

```
void UEditorUtilityTest::Run()
```

AST · строки 60–87

```
62 Если (State != EEditorUtilityTestResult::Preparing && State != EEditorUtilityTestResult::Running)
64   Записывает в State значение EEditorUtilityTestResult::Preparing
66   Записывает в StartTime значение FDateTime::Now()
67   Если (PreparationTimeLimit || TimeLimit)
69     Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickDelegate, 1.f)
72   Объявляет — FBlueprintEditorUtilitiesTestBase* CurrentTest = GetTest();
73   Если (CurrentTest != nullptr)
75     Вызывает CurrentTest->SetEditorUtility(this)
78   Если (FAutomationTestFramework::NeedLogBPTestMetadata() && GIsAutomationTesting)
80     Вызывает AddInfo(FString::Printf(TEXT("[Owner] %s"), *Owner))
81     Вызывает AddInfo(FString::Printf(TEXT("[Description] %s"), *Description))
84   Вызывает PrepareTest()
85   Вызывает OnTestPrepare.Broadcast()
```

<a id="sym-814956"></a>

## UEditorUtilityTest::PrepareTest_Implementation

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 89 · function

```
void UEditorUtilityTest::PrepareTest_Implementation()
```

Передаёт управление FinishPrepareTest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает FinishPrepareTest()
```

<a id="sym-814957"></a>

## UEditorUtilityTest::FinishPrepareTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 94 · function

```
void UEditorUtilityTest::FinishPrepareTest()
```

AST · строки 94–102

```
96 Если (State == EEditorUtilityTestResult::Preparing)
98   Записывает в State значение EEditorUtilityTestResult::Running
99   Вызывает StartTest()
100   Вызывает OnTestStart.Broadcast()
```

<a id="sym-814958"></a>

## UEditorUtilityTest::StartTest_Implementation

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 104 · function

```
void UEditorUtilityTest::StartTest_Implementation()
```

AST · строки 104–107

```
106 Вызывает FinishTest(EEditorUtilityTestResult::Default, TEXT(""))
```

<a id="sym-814959"></a>

## UEditorUtilityTest::FinishTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 109 · function

```
void UEditorUtilityTest::FinishTest(EEditorUtilityTestResult ProposedState,const FString & Message)
```

AST · строки 109–155

```
111 Если (State == EEditorUtilityTestResult::Running)
113   Если (TickDelegateHandle.IsValid())
115     Вызывает TickDelegateHandle.Reset()
118   Если (ProposedState > EEditorUtilityTestResult::Running)
120     Записывает в State значение ProposedState
122   Иначе
124     Записывает в State значение EEditorUtilityTestResult::Succeeded
127   Объявляет — EEditorUtilityTestResult NewState = EEditorUtilityTestResult::Default;
128   Вызывает ReceiveFinishedTest(State, NewState)
129   Если (NewState > EEditorUtilityTestResult::Running)
131     Записывает в State значение NewState
134   Если (State == EEditorUtilityTestResult::Succeeded && !Message.IsEmpty())
136     Вызывает AddInfo(Message)
138   Иначе
138     Если (State == EEditorUtilityTestResult::Failed)
140       Вызывает AddError(Message.IsEmpty() ? TEXT("Test finished with a Failed state.") : Message)
143   Объявляет — FBlueprintEditorUtilitiesTestBase* CurrentTest = GetTest();
144   Если (CurrentTest != nullptr && CurrentTest->GetEditorUtility() == this)
147     Вызывает CurrentTest->SetEditorUtility(nullptr)
150   Вызывает OnTestFinished.Broadcast(State)
153   Вызывает GEngine->ForceGarbageCollection()
```

<a id="sym-814960"></a>

## UEditorUtilityTest::GetState

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 157 · function

```
EEditorUtilityTestResult UEditorUtilityTest::GetState()
```

AST · строки 157–160

```
159 Возвращает State
```

<a id="sym-814961"></a>

## UEditorUtilityTest::IsRunning

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 162 · function

```
bool UEditorUtilityTest::IsRunning()
```

AST · строки 162–165

```
164 Возвращает State == EEditorUtilityTestResult::Preparing || State == EEditorUtilityTestResult::Running
```

<a id="sym-814962"></a>

## UEditorUtilityTest::Tick

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 167 · function

```
bool UEditorUtilityTest::Tick(float DeltaSeconds)
```

AST · строки 167–178

```
169 Объявляет — float RunTime = (FDateTime::Now() - StartTime).GetTotalSeconds();
170 Если ((State == EEditorUtilityTestResult::Preparing && PreparationTimeLimit && RunTime > PreparationTimeLimit) || (State == EEditorUtilityTestResult::Running && TimeLimit && RunTime > TimeLimit))
173   Объявляет — FString Message = FString::Printf(TEXT("Test reached timeout after %.01f seconds during %s phase."), RunTime, *UEnum::GetDisplayValueAsText(State).ToString());
174   Вызывает FinishTest(EEditorUtilityTestResult::Failed, Message)
177 Возвращает true
```

<a id="sym-814963"></a>

## UEditorUtilityTest::AddError

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 180 · function

```
void UEditorUtilityTest::AddError(const FString & Message)
```

AST · строки 180–191

```
182 Объявляет — FBlueprintEditorUtilitiesTestBase* CurrentTest = GetTest();
183 Если (CurrentTest != nullptr && CurrentTest->GetEditorUtility() == this)
185   Вызывает CurrentTest->AddError(Message)
187 Иначе
189   Вызывает UE_LOGF(LogEditorUtilityTest, Error, "%ls", *Message)
```

<a id="sym-814964"></a>

## UEditorUtilityTest::AddWarning

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 193 · function

```
void UEditorUtilityTest::AddWarning(const FString & Message)
```

AST · строки 193–204

```
195 Объявляет — FBlueprintEditorUtilitiesTestBase* CurrentTest = GetTest();
196 Если (CurrentTest != nullptr && CurrentTest->GetEditorUtility() == this)
198   Вызывает CurrentTest->AddWarning(Message)
200 Иначе
202   Вызывает UE_LOGF(LogEditorUtilityTest, Warning, "%ls", *Message)
```

<a id="sym-814965"></a>

## UEditorUtilityTest::AddInfo

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 206 · function

```
void UEditorUtilityTest::AddInfo(const FString & Message)
```

AST · строки 206–217

```
208 Объявляет — FBlueprintEditorUtilitiesTestBase* CurrentTest = GetTest();
209 Если (CurrentTest != nullptr && CurrentTest->GetEditorUtility() == this)
211   Вызывает CurrentTest->AddInfo(Message)
213 Иначе
215   Вызывает UE_LOGF(LogEditorUtilityTest, Log, "%ls", *Message)
```

<a id="sym-814966"></a>

## UEditorUtilityTest::ExpectTrue

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 219 · function

```
void UEditorUtilityTest::ExpectTrue(bool Condition,const FString & ErrorMessage)
```

AST · строки 219–225

```
221 Если (!Condition)
223   Вызывает AddError(ErrorMessage.IsEmpty() ? TEXT("Expected condition was not True.") : ErrorMessage)
```

<a id="sym-814967"></a>

## UEditorUtilityTest::ExpectFalse

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 227 · function

```
void UEditorUtilityTest::ExpectFalse(bool Condition,const FString & ErrorMessage)
```

AST · строки 227–233

```
229 Если (Condition)
231   Вызывает AddError(ErrorMessage.IsEmpty()? TEXT("Expected condition was not False.") : ErrorMessage)
```

<a id="sym-814968"></a>

## FWaitForBlueprintEditorUtilityTest::FWaitForBlueprintEditorUtilityTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 238 · function

```
FWaitForBlueprintEditorUtilityTest::FWaitForBlueprintEditorUtilityTest()
```

AST · строки 238–239

```
239 Пустое тело функции.
```

<a id="sym-814969"></a>

## FWaitForBlueprintEditorUtilityTest::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 240 · function

```
bool FWaitForBlueprintEditorUtilityTest::Update()
```

AST · строки 240–255

```
242 Объявляет — FBlueprintEditorUtilitiesTestBase* CurrentTest = GetTest();
243 Если (CurrentTest == nullptr)
245   Возвращает true
247 Объявляет — UEditorUtilityTest* EditorUtility = CurrentTest->GetEditorUtility();
249 Если (EditorUtility == nullptr)
251   Возвращает true
254 Возвращает !EditorUtility->IsRunning()
```

<a id="sym-814970"></a>

## FBlueprintEditorUtilitiesTest::GetTests

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 263 · function

```
IMPLEMENT_CUSTOM_COMPLEX_AUTOMATION_TEST (FBlueprintEditorUtilitiesTest,FBlueprintEditorUtilitiesTestBase,"Project.Blueprints.EditorUtilities",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)void FBlueprintEditorUtilitiesTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 263–317

```
265 Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
266 Объявляет — IAutomationControllerManagerPtr AutomationController = AutomationControllerModule.GetAutomationController();
267 Объявляет — bool IsDeveloperDirectoryIncluded = AutomationController->IsDeveloperDirectoryIncluded();
269 Объявляет — FTopLevelAssetPath BaseClassPathName = UEditorUtilityTest::StaticClass()->GetClassPathName();
270 Объявляет — UClass* BlueprintClass = UEditorUtilityBlueprint::StaticClass();
272 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
275 Объявляет — TSet< FTopLevelAssetPath > DerivedPathNames;
277 Объявляет — TArray< FTopLevelAssetPath > BasePathNames;
278 Вызывает BasePathNames.Add(BaseClassPathName)
280 Объявляет — TSet< FTopLevelAssetPath > Excluded;
281 Вызывает AssetRegistryModule.Get().GetDerivedClassNames(BasePathNames, Excluded, DerivedPathNames)
284 Объявляет — TArray<FAssetData> ObjectList;
285 Вызывает AssetRegistryModule.Get().GetAssetsByClass(BlueprintClass->GetClassPathName(), ObjectList)
286 Цикл — for (auto ObjIter = ObjectList.CreateConstIterator(); ObjIter; ++ObjIter)
288   Объявляет — const FAssetData& Asset = *ObjIter;
289   Объявляет — FString Filename = Asset.GetObjectPathString();
292   Объявляет — auto AssetTag = Asset.TagsAndValues.FindTag(TEXT("GeneratedClass"));
293   Если (AssetTag.IsSet())
296     Объявляет — const FTopLevelAssetPath ClassPathName(FPackageName::ExportTextPathToObjectPath(*AssetTag.AsString()));
299     Если (!DerivedPathNames.Contains(ClassPathName))
301       Переходит к следующей итерации — continue;
305     Если (!IsDeveloperDirectoryIncluded && Filename.Find(TEXT("/Game/Developers")) == 0)
305       Переходит к следующей итерации — continue;
309     Объявляет — int32 TrimLength = Filename.Find(TEXT("/Game/")) == 0 ? 6 : 1;
310     Записывает в Filename значение FPaths::GetPath(Filename.RightChop(TrimLength)).Replace(TEXT("/"), TEXT("."))
311     Объявляет — FString BeautifiedFilename = Filename + TEXT(".") + Asset.AssetName.ToString();
313     Вызывает OutBeautifiedNames.Add(BeautifiedFilename)
314     Вызывает OutTestCommands.Add(Asset.GetObjectPathString())
```

<a id="sym-814971"></a>

## FBlueprintEditorUtilitiesTest::RunTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/EditorUtilityTest.cpp, строка 322 · function

```
bool FBlueprintEditorUtilitiesTest::RunTest(const FString & BlueprintAssetPath)
```

AST · строки 322–332

```
324 Объявляет — UObject* Object = StaticLoadObject(UObject::StaticClass(), NULL, *BlueprintAssetPath);
326 Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
327 Вызывает EditorUtilitySubsystem->TryRun(Object)
329 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForBlueprintEditorUtilityTest())
331 Возвращает true
```

<a id="sym-814972"></a>

## GetProviders

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 26 · function

```
void GetProviders(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

AST · строки 26–43

```
28 Объявляет — ISourceControlModule& SourceControlModule = FModuleManager::LoadModuleChecked<ISourceControlModule>( "SourceControl" );
30 Объявляет — TArray<FName> ProviderNames;
31 Вызывает SourceControlModule.GetProviderNames(ProviderNames)
33 Перебор — for ( FName ProviderName : ProviderNames )
35   Если ( ProviderName != TEXT("None") )
37     Вызывает OutBeautifiedNames.Add(ProviderName.ToString())
42 Записывает в OutTestCommands значение OutBeautifiedNames
```

<a id="sym-814973"></a>

## AppendFilename

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 45 · function

```
void AppendFilename(const FString & InFilename,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands)
```

AST · строки 45–58

```
48 Цикл — for(auto Iter(OutBeautifiedNames.CreateIterator()); Iter; Iter++)
50   Записывает в *Iter значение FString::Printf(TEXT("%s (%s)"), *InFilename, **Iter)
53 Цикл — for(auto Iter(OutTestCommands.CreateIterator()); Iter; Iter++)
55   Обновляет *Iter операцией += с TEXT(" ")
56   Обновляет *Iter операцией += с InFilename
```

<a id="sym-814974"></a>

## FReadOnlyState::FReadOnlyState

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 65 · function

```
FReadOnlyState::FReadOnlyState(const FString & InPackageName,bool bInReadOnly)
```

AST · строки 65–69

```
66 Инициализирует — : PackageName(InPackageName) , bReadOnly(bInReadOnly)
68 Пустое тело функции.
```

<a id="sym-814975"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 76 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FSetReadOnlyFlag,FReadOnlyState,ReadOnlyState)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814976"></a>

## FSetReadOnlyFlag::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 78 · function

```
bool FSetReadOnlyFlag::Update()
```

AST · строки 78–82

```
80 Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*SourceControlHelpers::PackageFilename(ReadOnlyState.PackageName), ReadOnlyState.bReadOnly)
81 Возвращает true
```

<a id="sym-814977"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 84 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FSetProviderLatentCommand,FName,ProviderName)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814978"></a>

## FSetProviderLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 86 · function

```
bool FSetProviderLatentCommand::Update()
```

AST · строки 86–97

```
89 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
90 Вызывает SourceControlModule.SetProvider("None")
91 Вызывает SourceControlModule.SetProvider(ProviderName)
92 Если (SourceControlModule.GetProvider().GetName() != ProviderName || !SourceControlModule.IsEnabled())
94   Вызывает UE_LOGF(LogSourceControl, Error, "Could not set provider to '%ls'", *ProviderName.ToString())
96 Возвращает true
```

<a id="sym-814979"></a>

## FSetProviderTest::GetTests

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 101 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FSetProviderTest,"Project.Editor.Revision Control.Set Provider",(EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::RequiresUser|EAutomationTestFlags::EngineFilter))void FSetProviderTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

Передаёт управление GetProviders с аргументами OutBeautifiedNames, OutTestCommands. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает GetProviders(OutBeautifiedNames, OutTestCommands)
```

<a id="sym-814980"></a>

## FSetProviderTest::RunTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 106 · function

```
bool FSetProviderTest::RunTest(const FString & Parameters)
```

AST · строки 106–111

```
109 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSetProviderLatentCommand(FName(*Parameters)))
110 Возвращает true
```

<a id="sym-814981"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 113 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FConnectLatentCommand,SourceControlAutomationCommon::FAsyncCommandHelper,AsyncHelper)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814982"></a>

## FConnectLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 115 · function

```
bool FConnectLatentCommand::Update()
```

AST · строки 115–128

```
118 Если (!AsyncHelper.IsDispatched())
120   Если (ISourceControlModule::Get().GetProvider().Login( FString(), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw( &AsyncHelper, &SourceControlAutomationCommon::FAsyncCommandHelper::SourceControlOperationComplete ) ) != ECommandResult::Succeeded)
122     Возвращает false
124   Вызывает AsyncHelper.SetDispatched()
127 Возвращает AsyncHelper.IsDone()
```

<a id="sym-814983"></a>

## FConnectTest::GetTests

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 132 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FConnectTest,"Project.Editor.Revision Control.Connect",(EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::RequiresUser|EAutomationTestFlags::EngineFilter))void FConnectTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

Передаёт управление GetProviders с аргументами OutBeautifiedNames, OutTestCommands. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает GetProviders(OutBeautifiedNames, OutTestCommands)
```

<a id="sym-814984"></a>

## FConnectTest::RunTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 137 · function

```
bool FConnectTest::RunTest(const FString & Parameters)
```

AST · строки 137–144

```
140 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSetProviderLatentCommand(FName(*Parameters)))
141 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper()))
143 Возвращает true
```

<a id="sym-814985"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 146 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FRevertLatentCommand,SourceControlAutomationCommon::FAsyncCommandHelper,AsyncHelper)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814986"></a>

## FRevertLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 148 · function

```
bool FRevertLatentCommand::Update()
```

AST · строки 148–186

```
150 Если (!AsyncHelper.IsDispatched())
152   Если ( ISourceControlModule::Get().GetProvider().Execute( ISourceControlOperation::Create<FRevert>(), SourceControlHelpers::PackageFilename(AsyncHelper.GetParameter()), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw( &AsyncHelper, &SourceControlAutomationCommon::FAsyncCommandHelper::SourceControlOperationComplete ) ) != ECommandResult::Succeeded)
159     Возвращает true
162   Вызывает AsyncHelper.SetDispatched()
165 Если (AsyncHelper.IsDone())
168   Объявляет — TSharedPtr<ISourceControlState, ESPMode::ThreadSafe> SourceControlState = ISourceControlModule::Get().GetProvider().GetState(SourceControlHelpers::PackageFilename(AsyncHelper.GetParameter()), EStateCacheUsage::Use);
169   Если (!SourceControlState.IsValid())
171     Вызывает UE_LOGF(LogSourceControl, Error, "Could not retrieve state for file '%ls'", *AsyncHelper.GetParameter())
173   Иначе
175     Если (SourceControlState->IsSourceControlled())
177       Если (!SourceControlState->CanCheckout())
179         Вызывает UE_LOGF(LogSourceControl, Error, "Unexpected state following Revert operation for file '%ls'", *AsyncHelper.GetParameter())
185 Возвращает AsyncHelper.IsDone()
```

<a id="sym-814987"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 188 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCheckOutLatentCommand,SourceControlAutomationCommon::FAsyncCommandHelper,AsyncHelper)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814988"></a>

## FCheckOutLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 190 · function

```
bool FCheckOutLatentCommand::Update()
```

AST · строки 190–225

```
192 Если (!AsyncHelper.IsDispatched())
194   Если ( ISourceControlModule::Get().GetProvider().Execute( ISourceControlOperation::Create<FCheckOut>(), SourceControlHelpers::PackageFilename(AsyncHelper.GetParameter()), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw( &AsyncHelper, &SourceControlAutomationCommon::FAsyncCommandHelper::SourceControlOperationComplete ) ) != ECommandResult::Succeeded)
201     Возвращает true
204   Вызывает AsyncHelper.SetDispatched()
207 Если (AsyncHelper.IsDone())
210   Объявляет — TSharedPtr<ISourceControlState, ESPMode::ThreadSafe> SourceControlState = ISourceControlModule::Get().GetProvider().GetState(SourceControlHelpers::PackageFilename(AsyncHelper.GetParameter()), EStateCacheUsage::Use);
211   Если (!SourceControlState.IsValid())
213     Вызывает UE_LOGF(LogSourceControl, Error, "Could not retrieve state for file '%ls'", *AsyncHelper.GetParameter())
215   Иначе
217     Если (!SourceControlState->IsCheckedOut())
219       Вызывает UE_LOGF(LogSourceControl, Error, "Unexpected state following Check Out operation for file '%ls'", *AsyncHelper.GetParameter())
224 Возвращает AsyncHelper.IsDone()
```

<a id="sym-814989"></a>

## FCheckOutTest::GetTests

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 229 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FCheckOutTest,"Project.Editor.Revision Control.Check Out",(EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::RequiresUser|EAutomationTestFlags::EngineFilter))void FCheckOutTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 229–233

```
231 Вызывает GetProviders(OutBeautifiedNames, OutTestCommands)
232 Вызывает AppendFilename(TEXT("/Engine/NotForLicensees/Automation/EditorAutomation/SourceControlTest"), OutBeautifiedNames, OutTestCommands)
```

<a id="sym-814990"></a>

## FCheckOutTest::RunTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 235 · function

```
bool FCheckOutTest::RunTest(const FString & Parameters)
```

AST · строки 235–254

```
238 Объявляет — const FString Delimiter(TEXT(" "));
239 Объявляет — TArray<FString> ParamArray;
240 Вызывает Parameters.ParseIntoArray(ParamArray, *Delimiter, true)
241 Вызывает ensure(ParamArray.Num() == 2)
244 Объявляет — bool bWasReadOnly = IFileManager::Get().IsReadOnly(*SourceControlHelpers::PackageFilename(ParamArray[1]));
246 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSetProviderLatentCommand(FName(*ParamArray[0])))
247 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper()))
248 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckOutLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper(ParamArray[1])))
249 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRevertLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper(ParamArray[1])))
251 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSetReadOnlyFlag(FReadOnlyState(ParamArray[1], bWasReadOnly)))
253 Возвращает true
```

<a id="sym-814991"></a>

## FLatentCommandChain::FLatentCommandChain

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 264 · function

```
FLatentCommandChain::FLatentCommandChain(const FString & InParameter,const FAddLatentCommands & InLatentCommandsDelegate)
```

AST · строки 264–268

```
265 Инициализирует — : Parameter(InParameter) , LatentCommandDelegate(InLatentCommandsDelegate)
267 Пустое тело функции.
```

<a id="sym-814992"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 277 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FCreatePackageLatentCommand,FLatentCommandChain,CommandChain)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814993"></a>

## FCreatePackageLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 279 · function

```
bool FCreatePackageLatentCommand::Update()
```

AST · строки 279–307

```
281 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
282 Объявляет — FString PackageName;
283 Объявляет — FString AssetName;
284 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(CommandChain.Parameter, TEXT("New"), PackageName, AssetName)
286 Объявляет — FString OriginalPackageName = SourceControlHelpers::PackageFilename(CommandChain.Parameter);
287 Объявляет — FString NewPackageName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
289 Если (FPlatformFileManager::Get().GetPlatformFile().CopyFile(*NewPackageName, *OriginalPackageName))
291   Объявляет — UPackage* Package = LoadPackage(NULL, *NewPackageName, LOAD_None);
292   Если (Package != NULL)
294     Вызывает CommandChain.LatentCommandDelegate.ExecuteIfBound(PackageName)
296   Иначе
298     Вызывает UE_LOGF(LogSourceControl, Error, "Could not load temporary package '%ls'", *PackageName)
301 Иначе
303   Вызывает UE_LOGF(LogSourceControl, Error, "Could not create temporary package to add '%ls'", *PackageName)
306 Возвращает true
```

<a id="sym-814994"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 309 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FDeletePackageLatentCommand,FString,Parameter)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814995"></a>

## FDeletePackageLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 311 · function

```
bool FDeletePackageLatentCommand::Update()
```

AST · строки 311–337

```
313 Объявляет — UPackage* Package = FindPackage(NULL, *Parameter);
314 Если (Package != NULL)
316   Объявляет — TArray<UPackage*> Packages;
317   Вызывает Packages.Add(Package)
318   Если (UPackageTools::UnloadPackages(Packages))
320     Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(Parameter);
321     Если (!FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*PackageFileName))
323       Вызывает UE_LOGF(LogSourceControl, Error, "Could not delete temporary package '%ls'", *PackageFileName)
326   Иначе
328     Вызывает UE_LOGF(LogSourceControl, Error, "Could not unload temporary package '%ls'", *Parameter)
331 Иначе
333   Вызывает UE_LOGF(LogSourceControl, Error, "Could not find temporary package '%ls'", *Parameter)
336 Возвращает true
```

<a id="sym-814996"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 339 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FMarkForAddLatentCommand,SourceControlAutomationCommon::FAsyncCommandHelper,AsyncHelper)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-814997"></a>

## FMarkForAddLatentCommand::Update

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 341 · function

```
bool FMarkForAddLatentCommand::Update()
```

AST · строки 341–376

```
343 Если (!AsyncHelper.IsDispatched())
345   Если ( ISourceControlModule::Get().GetProvider().Execute( ISourceControlOperation::Create<FMarkForAdd>(), SourceControlHelpers::PackageFilename(AsyncHelper.GetParameter()), EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateRaw( &AsyncHelper, &SourceControlAutomationCommon::FAsyncCommandHelper::SourceControlOperationComplete ) ) != ECommandResult::Succeeded)
352     Возвращает true
355   Вызывает AsyncHelper.SetDispatched()
358 Если (AsyncHelper.IsDone())
361   Объявляет — TSharedPtr<ISourceControlState, ESPMode::ThreadSafe> SourceControlState = ISourceControlModule::Get().GetProvider().GetState(SourceControlHelpers::PackageFilename(AsyncHelper.GetParameter()), EStateCacheUsage::Use);
362   Если (!SourceControlState.IsValid())
364     Вызывает UE_LOGF(LogSourceControl, Error, "Could not retrieve state for file '%ls'", *AsyncHelper.GetParameter())
366   Иначе
368     Если (!SourceControlState->IsAdded())
370       Вызывает UE_LOGF(LogSourceControl, Error, "Unexpected state following Mark For Add operation for file '%ls'", *AsyncHelper.GetParameter())
375 Возвращает AsyncHelper.IsDone()
```

<a id="sym-814998"></a>

## FMarkForAddTest::GetTests

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 380 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FMarkForAddTest,"Project.Editor.Revision Control.Mark For Add",(EAutomationTestFlags::Disabled|EAutomationTestFlags::EditorContext|EAutomationTestFlags::RequiresUser|EAutomationTestFlags::EngineFilter))void FMarkForAddTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 380–384

```
382 Вызывает GetProviders(OutBeautifiedNames, OutTestCommands)
383 Вызывает AppendFilename(TEXT("/Engine/NotForLicensees/Automation/EditorAutomation/SourceControlTest"), OutBeautifiedNames, OutTestCommands)
```

<a id="sym-814999"></a>

## FMarkForAddTest::RunTest

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 386 · function

```
bool FMarkForAddTest::RunTest(const FString & Parameters)
```

AST · строки 386–410

```
389 Объявляет — const FString Delimiter(TEXT(" "));
390 Объявляет — TArray<FString> ParamArray;
391 Вызывает Parameters.ParseIntoArray(ParamArray, *Delimiter, true)
392 Вызывает ensure(ParamArray.Num() == 2)
394 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FSetProviderLatentCommand(FName(*ParamArray[0])))
395 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FConnectLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper()))
397 Операция — struct Local { static void AddDependentCommands(const FString& InParameter) { ADD_LATENT_AUTOMATION_COMMAND(FMarkForAddLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper(InParameter))); ADD_LATENT_AUTOMATION_COMMAND(FRevertLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper(InParameter))); ADD_LATENT_AUTOMATION_COMMAND(FDeletePackageLatentCommand(InParameter)); } }
407 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCreatePackageLatentCommand(FLatentCommandChain(ParamArray[1], FAddLatentCommands::CreateStatic(&Local::AddDependentCommands))))
409 Возвращает true
```

<a id="sym-815000"></a>

## FMarkForAddTest::RunTest::Local::AddDependentCommands

Plugins/Tests/EditorTests/Source/EditorTests/Private/SourceControl/SourceControlTests.cpp, строка 399 · function

```
void FMarkForAddTest::RunTest::Local::AddDependentCommands(const FString & InParameter)
```

AST · строки 399–404

```
401 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FMarkForAddLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper(InParameter)))
402 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRevertLatentCommand(SourceControlAutomationCommon::FAsyncCommandHelper(InParameter)))
403 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeletePackageLatentCommand(InParameter))
```

