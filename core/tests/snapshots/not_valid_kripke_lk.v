Module certificate'.
Definition p'2 : Prop := False.
Definition f'2 : ~ p'2 := fun x : p'2 => x.
Definition p'1 : Prop := True.
Definition t'1 : p'1 := I.
Definition p'0 : Prop := (p'2 -> p'1).
Definition t'0 : p'0 := fun _ : p'2 => t'1.
End certificate'.

Lemma certificate : ~ (forall a b : Prop, (a -> b) -> b -> a).
Proof.
  intro H. specialize (H False True).
  exact (certificate'.f'2 (H certificate'.t'0 certificate'.t'1)).
Qed.
