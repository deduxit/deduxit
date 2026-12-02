From Stdlib Require Import List String.
From Deduxit.Linear Require Import Soundness.
Import ListNotations.
Open Scope string_scope.

Lemma certificate : ll (atom := string) classical [parr (covar "p₁₂") (covar "A²"); parr (covar "xᵢⱼ") (covar "foo₁bar"); covar "x₁²₃"; tens (tens (var "A²") (var "p₁₂")) (tens (tens (var "foo₁bar") (var "xᵢⱼ")) (var "x₁²₃"))].
Proof.
  apply (soundness_classical String.eqb String.eqb_spec
    (let f'1 := tens (var "foo₁bar") (var "xᵢⱼ") in
     (Par (covar "p₁₂") (covar "A²") (Par (covar "xᵢⱼ") (covar "foo₁bar") (Tensor (tens (var "A²") (var "p₁₂")) (tens f'1 (var "x₁²₃")) (Tensor (var "A²") (var "p₁₂") (Ax "A²") (Ax "p₁₂")) (Tensor f'1 (var "x₁²₃") (Tensor (var "foo₁bar") (var "xᵢⱼ") (Ax "foo₁bar") (Ax "xᵢⱼ")) (Ax "x₁²₃"))))))).
  vm_compute. reflexivity.
Qed.
