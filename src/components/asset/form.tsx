import { standardSchemaResolver } from "@hookform/resolvers/standard-schema";
import { useForm } from "react-hook-form";
import { z } from "zod";

import type { AssetForm, MetalAsset, WeightUnit } from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { useCreateAsset, useUpdateAsset } from "@/hooks/use-assets";
import { useMetals } from "@/hooks/use-metals";

const assetFormSchema = z.object({
  metal_id: z.string().min(1, "Select a metal"),
  name: z.string().min(1, "Enter a name"),
  form: z.enum(["coin", "bar", "round", "ingot", "jewelry", "raw", "other"]),
  purity: z
    .number({ message: "Enter a purity" })
    .min(0, "Purity must be between 0 and 1")
    .max(1, "Purity must be between 0 and 1"),
  weight: z.number({ message: "Enter a weight" }).positive(),
  weight_unit: z.enum(["ounce", "troy_ounce", "gram", "pennyweight"]),
  notes: z.string().optional(),
});

type AssetFormValues = z.infer<typeof assetFormSchema>;

type AssetFormProps = {
  defaultValue?: MetalAsset;
  onSuccess?: (asset: MetalAsset) => void;
};

const assetFormOptions: { value: AssetForm; label: string }[] = [
  { value: "coin", label: "Coin" },
  { value: "bar", label: "Bar" },
  { value: "round", label: "Round" },
  { value: "ingot", label: "Ingot" },
  { value: "jewelry", label: "Jewelry" },
  { value: "raw", label: "Raw" },
  { value: "other", label: "Other" },
];

const weightUnitOptions: { value: WeightUnit; label: string }[] = [
  { value: "ounce", label: "Ounce" },
  { value: "troy_ounce", label: "Troy ounce" },
  { value: "gram", label: "Gram" },
  { value: "pennyweight", label: "Pennyweight" },
];

function AssetForm({ defaultValue, onSuccess }: AssetFormProps) {
  const { data: metals = [], isLoading: metalsLoading } = useMetals();
  const { mutateAsync: createAsset, isPending: creating } = useCreateAsset();
  const { mutateAsync: updateAsset, isPending: updating } = useUpdateAsset();

  const form = useForm<AssetFormValues>({
    resolver: standardSchemaResolver(assetFormSchema),
    defaultValues: {
      metal_id: defaultValue?.metal_id ?? "",
      name: defaultValue?.name ?? "",
      form: defaultValue?.form ?? "coin",
      purity: defaultValue?.purity ?? 1,
      weight: defaultValue?.weight ?? 1,
      weight_unit: defaultValue?.weight_unit ?? "ounce",
      notes: defaultValue?.notes ?? "",
    },
  });

  const handleSubmit = async (values: AssetFormValues) => {
    const payload: MetalAsset = {
      id: defaultValue?.id ?? crypto.randomUUID(),
      metal_id: values.metal_id,
      name: values.name,
      form: values.form,
      purity: values.purity,
      weight: values.weight,
      weight_unit: values.weight_unit,
      notes: values.notes?.length ? values.notes : null,
    };

    console.log(payload)

    const saved = defaultValue
      ? await updateAsset(payload)
      : await createAsset(payload);

    onSuccess?.(saved);
    form.reset(values);
  };

  return (
    <Form {...form}>
      <form className="space-y-4" onSubmit={form.handleSubmit(handleSubmit)}>
        <FormField
          control={form.control}
          name="metal_id"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Metal</FormLabel>
              <Select onValueChange={field.onChange} value={field.value}>
                <FormControl>
                  <SelectTrigger>
                    <SelectValue
                      placeholder={metalsLoading ? "Loading metals" : "Select a metal"}
                    />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  {metals.map((metal) => (
                    <SelectItem key={metal.id} value={metal.id}>
                      {metal.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <FormMessage />
            </FormItem>
          )}
        />

        <FormField
          control={form.control}
          name="name"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Name</FormLabel>
              <FormControl>
                <Input placeholder="Asset name" {...field} />
              </FormControl>
              <FormMessage />
            </FormItem>
          )}
        />

        <div className="grid gap-4 md:grid-cols-3">
          <FormField
            control={form.control}
            name="form"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Form</FormLabel>
                <Select onValueChange={field.onChange} value={field.value}>
                  <FormControl>
                    <SelectTrigger>
                      <SelectValue placeholder="Select form" />
                    </SelectTrigger>
                  </FormControl>
                  <SelectContent>
                    {assetFormOptions.map((option) => (
                      <SelectItem key={option.value} value={option.value}>
                        {option.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <FormMessage />
              </FormItem>
            )}
          />

          <FormField
            control={form.control}
            name="purity"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Purity</FormLabel>
                <FormControl>
                  <Input
                    type="number"
                    step="0.001"
                    min="0"
                    max="1"
                    placeholder="0.999"
                    value={field.value}
                    onChange={(event) => field.onChange(event.target.valueAsNumber)}
                  />
                </FormControl>
                <FormMessage />
              </FormItem>
            )}
          />

          <FormField
            control={form.control}
            name="weight"
            render={({ field }) => (
              <FormItem>
                <FormLabel>Weight</FormLabel>
                <FormControl>
                  <Input
                    type="number"
                    step="0.01"
                    min="0"
                    placeholder="0"
                    value={field.value}
                    onChange={(event) => field.onChange(event.target.valueAsNumber)}
                  />
                </FormControl>
                <FormMessage />
              </FormItem>
            )}
          />
        </div>

        <FormField
          control={form.control}
          name="weight_unit"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Weight unit</FormLabel>
              <Select onValueChange={field.onChange} value={field.value}>
                <FormControl>
                  <SelectTrigger>
                    <SelectValue placeholder="Select unit" />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  {weightUnitOptions.map((option) => (
                    <SelectItem key={option.value} value={option.value}>
                      {option.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <FormMessage />
            </FormItem>
          )}
        />

        <FormField
          control={form.control}
          name="notes"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Notes</FormLabel>
              <FormControl>
                <Textarea placeholder="Optional notes" {...field} />
              </FormControl>
              <FormMessage />
            </FormItem>
          )}
        />


        <div className="flex items-center justify-end gap-3">
          <Button type="submit" disabled={creating || updating}>
            {defaultValue ? "Update asset" : "Create asset"}
          </Button>
        </div>
      </form>
    </Form>
  );
}

export default AssetForm;
