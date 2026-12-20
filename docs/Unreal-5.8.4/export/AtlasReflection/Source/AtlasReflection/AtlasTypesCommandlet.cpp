#include "AtlasTypesCommandlet.h"
#include "HAL/FileManager.h"
#include "Misc/Paths.h"
#include "Serialization/JsonWriter.h"
#include "UObject/UObjectIterator.h"
#include "UObject/UnrealType.h"

int32 UAtlasTypesCommandlet::Main(const FString&) {
    TUniquePtr<FArchive> File(IFileManager::Get().CreateFileWriter(*(FPaths::ProjectSavedDir()/TEXT("types.jsonl"))));
    if (!File) return 1;
    auto Emit = [&](const FString& S) {
        FTCHARToUTF8 Text(*S);
        File->Serialize((void*)Text.Get(),Text.Length());
        uint8 NewLine=10;
        File->Serialize(&NewLine,1);
    };
    for (TObjectIterator<UStruct> It; It; ++It) {
        UStruct* Type=*It;
        if (!Type->IsA<UClass>() && !Type->IsA<UScriptStruct>()) continue;
        FString Text;
        auto J=TJsonWriterFactory<TCHAR,TCondensedJsonPrintPolicy<TCHAR>>::Create(&Text);
        J->WriteObjectStart();
        J->WriteValue(TEXT("kind"),Type->IsA<UClass>() ? TEXT("class") : TEXT("struct"));
        J->WriteValue(TEXT("path"),Type->GetPathName());
        J->WriteValue(TEXT("parent"),GetPathNameSafe(Type->GetSuperStruct()));
        J->WriteValue(TEXT("tooltip"),Type->GetMetaData(TEXT("ToolTip")));
        J->WriteArrayStart(TEXT("properties"));
        for (TFieldIterator<FProperty> Prop(Type,EFieldIteratorFlags::ExcludeSuper); Prop; ++Prop) {
            FProperty* P=*Prop;
            J->WriteObjectStart();
            J->WriteValue(TEXT("name"),P->GetName());
            FString Extended;
            FString CppType=P->GetCPPType(&Extended);
            J->WriteValue(TEXT("type"),CppType+Extended);
            J->WriteValue(TEXT("category"),P->GetMetaData(TEXT("Category")));
            J->WriteValue(TEXT("tooltip"),P->GetMetaData(TEXT("ToolTip")));
            J->WriteValue(TEXT("array_dim"),P->ArrayDim);
            J->WriteValue(TEXT("flags_hex"),FString::Printf(TEXT("%016llx"),(uint64)P->GetPropertyFlags()));
            J->WriteValue(TEXT("editable"),P->HasAnyPropertyFlags(CPF_Edit));
            J->WriteValue(TEXT("blueprint_visible"),P->HasAnyPropertyFlags(CPF_BlueprintVisible));
            J->WriteValue(TEXT("blueprint_read_only"),P->HasAnyPropertyFlags(CPF_BlueprintReadOnly));
            J->WriteValue(TEXT("config"),P->HasAnyPropertyFlags(CPF_Config));
            J->WriteValue(TEXT("net"),P->HasAnyPropertyFlags(CPF_Net));
            J->WriteValue(TEXT("save_game"),P->HasAnyPropertyFlags(CPF_SaveGame));
            J->WriteObjectEnd();
        }
        J->WriteArrayEnd();
        J->WriteObjectEnd();
        J->Close();
        Emit(Text);
    }
    for (TObjectIterator<UEnum> It; It; ++It) {
        UEnum* Enum=*It;
        FString Text;
        auto J=TJsonWriterFactory<TCHAR,TCondensedJsonPrintPolicy<TCHAR>>::Create(&Text);
        J->WriteObjectStart();
        J->WriteValue(TEXT("kind"),TEXT("enum"));
        J->WriteValue(TEXT("path"),Enum->GetPathName());
        J->WriteValue(TEXT("tooltip"),Enum->GetMetaData(TEXT("ToolTip")));
        J->WriteArrayStart(TEXT("values"));
        for (int32 I=0;I<Enum->NumEnums();++I) {
            J->WriteObjectStart();
            J->WriteValue(TEXT("name"),Enum->GetNameStringByIndex(I));
            J->WriteValue(TEXT("value"),LexToString(Enum->GetValueByIndex(I)));
            J->WriteValue(TEXT("hidden"),Enum->HasMetaData(TEXT("Hidden"),I));
            J->WriteValue(TEXT("tooltip"),Enum->GetMetaData(TEXT("ToolTip"),I));
            J->WriteObjectEnd();
        }
        J->WriteArrayEnd();
        J->WriteObjectEnd();
        J->Close();
        Emit(Text);
    }
    File->Close();
    return File->IsError() ? 2 : 0;
}
