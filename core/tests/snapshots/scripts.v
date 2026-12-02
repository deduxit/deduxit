From NanoYalla Require Import macroll.

Lemma certificate (p₁₂ A_b2_ xᵢⱼ foo₁bar x₁_b2_₃ : formula) : ll [parr (dual p₁₂) (dual A_b2_); parr (dual xᵢⱼ) (dual foo₁bar); dual x₁_b2_₃; tens (tens A_b2_ p₁₂) (tens (tens foo₁bar xᵢⱼ) x₁_b2_₃)].
Proof.
apply (parr_r_ext []); cbn_sequent.
apply (parr_r_ext [dual p₁₂; dual A_b2_]); cbn_sequent.
apply (ex_perm_r [0; 1; 3; 4; 5; 2] [dual p₁₂; dual A_b2_; tens (tens A_b2_ p₁₂) (tens (tens foo₁bar xᵢⱼ) x₁_b2_₃); dual xᵢⱼ; dual foo₁bar; dual x₁_b2_₃]).
apply (tens_r_ext [dual p₁₂; dual A_b2_]); cbn_sequent.
{
  apply (ex_perm_r [2; 0; 1] [dual A_b2_; tens A_b2_ p₁₂; dual p₁₂]).
  apply (tens_r_ext [dual A_b2_]); cbn_sequent.
  {
    ax_expansion.
  }
  {
    ax_expansion.
  }
}
{
  apply (ex_perm_r [2; 0; 1; 3] [dual xᵢⱼ; dual foo₁bar; tens (tens foo₁bar xᵢⱼ) x₁_b2_₃; dual x₁_b2_₃]).
  apply (tens_r_ext [dual xᵢⱼ; dual foo₁bar]); cbn_sequent.
  {
    apply (ex_perm_r [2; 0; 1] [dual foo₁bar; tens foo₁bar xᵢⱼ; dual xᵢⱼ]).
    apply (tens_r_ext [dual foo₁bar]); cbn_sequent.
    {
      ax_expansion.
    }
    {
      ax_expansion.
    }
  }
  {
    ax_expansion.
  }
}
Qed.
